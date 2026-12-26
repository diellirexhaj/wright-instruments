//! Runs a plugin's sound: collects events, moves the controls, adds the effect rack. The same
//! for hosts, for the app and for tests.

use crate::common::{BEATS, C, CONNECTIONS};
use crate::def::{Def, Values};
use crate::engine::{Ctx, Engine, Event, Family, Heavy, Io, ORDER, SLICE, Spec};
use crate::rack::Rack;
use crate::shared::{Shared, ready};
use crate::tuning::Tuning;
use std::any::Any;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use wright_dsp::osc::slow;
use wright_dsp::store::{Post, Work, live};
use wright_dsp::{Rng, db, glide, span};

type Parcel = Option<Box<dyn Any + Send>>;

/// Heavy work beside the sound, on the thread that all plugins of a program share.
struct Desk {
    heavy: Heavy,
    shared: Arc<Shared>,
    rate: f32,
    order: Mutex<[f32; ORDER]>,
    done: Mutex<Parcel>,
    waste: Mutex<Parcel>,
    /// How many orders came and how many were worked on. A call may also be only about the waste.
    number: AtomicU32,
    seen: AtomicU32,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Work for Desk {
    fn work(&self) {
        let old = lock(&self.waste).take();
        drop(old);
        let number = self.number.load(Relaxed);
        if self.seen.swap(number, Relaxed) != number {
            let order = *lock(&self.order);
            let new = (self.heavy)(&order, &self.shared, self.rate);
            let old = lock(&self.done).replace(new);
            drop(old);
        }
    }
}

/// The shortest time between two orders, in seconds: while a knob is turned there is a new one in
/// every slice.
const PAUSE: f32 = 0.012;

/// So many events can wait for memory, and none of them longer than this many seconds.
const LATE: usize = 512;
const LATEST: f32 = 0.1;

pub struct Runner {
    spec: &'static Spec,
    pub defs: Arc<Vec<Def>>,
    own: usize,
    pub ctx: Ctx,
    pub shared: Arc<Shared>,
    engine: Box<dyn Engine>,
    rack: Option<Rack>,
    /// What the host wants, 0 to 1.
    targets: Vec<f32>,
    /// Host value at the time a controller took over.
    taken: Vec<f32>,
    smooth: Vec<f32>,
    values: Values,
    added: Vec<f32>,
    first: bool,
    lfo: [(f32, f32, f32); 2],
    sources: [f32; 14],
    rng: Rng,
    seen: u32,
    key_setup: [f32; 3],
    gain: f32,
    pedal: f32,
    dry: [Vec<f32>; 2],
    dry_at: usize,
    /// The delay that the host knows about.
    told: usize,
    bypass: f32,
    /// Its drop waits until work that is going on has ended, because the host may unload the
    /// plugin right after that.
    helper: Option<(Post, Arc<Desk>)>,
    /// Samples until the next order may go out.
    pause: usize,
    /// Nobody waits for the sound, so it may ask for memory while it runs.
    offline: bool,
    /// Runs heavy work in place, so that tests give the same sound every time.
    now: Option<Heavy>,
    ordered: ([f32; ORDER], u32),
    guard: f32,
    held_from: [u8; 128],
    /// What came before the engine had the memory for it, and for how many samples it waits.
    late: VecDeque<Event>,
    waited: usize,
}

impl Runner {
    pub fn new(spec: &'static Spec, rate: f32, shared: Arc<Shared>, offline: bool) -> Self {
        let defs = spec.shared_defs();
        let engine = (spec.engine)(rate, &shared);
        let latency = engine.latency();
        let most = engine.most_latency().max(latency);
        let helper = spec.heavy.filter(|_| !offline).map(|heavy| {
            let desk = Arc::new(Desk {
                heavy,
                shared: shared.clone(),
                rate,
                order: ready(),
                done: ready(),
                waste: ready(),
                number: AtomicU32::new(0),
                seen: AtomicU32::new(0),
            });
            (Post::new(desk.clone()), desk)
        });
        let n = defs.len();
        let start: Vec<f32> = defs.iter().map(|d| d.norm(d.default(), n)).collect();
        Self {
            spec,
            own: spec.defs.len(),
            ctx: Ctx { watched: offline, ..Ctx::new(rate, shared.clone()) },
            shared,
            engine,
            rack: (spec.family == Family::Instrument).then(|| Rack::new(rate)),
            targets: start.clone(),
            taken: vec![0.0; n],
            smooth: start,
            values: Values(defs.iter().map(Def::default).collect()),
            added: vec![0.0; n],
            first: true,
            lfo: [(0.0, 0.0, 0.0); 2],
            sources: [0.0; 14],
            rng: Rng::new(5),
            seen: 0,
            key_setup: [f32::NAN; 3],
            gain: -1.0,
            pedal: 1.0,
            dry: [vec![0.0; most + 1], vec![0.0; most + 1]],
            dry_at: 0,
            told: latency,
            bypass: 0.0,
            helper,
            pause: 0,
            offline,
            now: spec.heavy.filter(|_| offline),
            ordered: ([f32::NAN; ORDER], 0),
            guard: 1.0,
            held_from: [255; 128],
            late: VecDeque::with_capacity(LATE),
            waited: 0,
            defs,
        }
    }

    pub fn latency(&self) -> usize {
        self.engine.latency()
    }

    /// The delay in samples if it is not the one that was asked for last.
    pub fn new_latency(&mut self) -> Option<usize> {
        let now = self.engine.latency();
        (std::mem::replace(&mut self.told, now) != now).then_some(now)
    }

    /// Tells what the host wants for a parameter, 0 to 1.
    pub fn set(&mut self, i: usize, norm: f32) {
        self.targets[i] = norm;
    }

    /// The same with the value itself.
    pub fn set_plain(&mut self, i: usize, plain: f32) {
        self.targets[i] = self.defs[i].norm(plain, self.defs.len());
    }

    pub fn common(&self, c: C) -> usize {
        self.own + c as usize
    }

    pub fn values(&self) -> &Values {
        &self.values
    }

    /// Takes the values as they are, without gliding there.
    pub fn jump(&mut self) {
        self.first = true;
        self.gain = -1.0;
    }

    /// Does the first heavy work and gets the memory that the setting needs right away, so that the
    /// first note already has both. Takes a moment; for the time before the sound starts.
    pub fn prepare(&mut self) {
        // One silent slice, in which the engine says what it needs.
        self.move_controls(SLICE);
        let mut quiet = [[0f32; SLICE]; 2];
        let [l, r] = &mut quiet;
        self.engine.render(&mut Io { l, r, side: None }, &self.values, &mut self.ctx);
        if let Some(rack) = &mut self.rack {
            rack.prepare(&self.values.0[self.own..], &self.ctx);
        }
        self.first = true;
        let order = self.ctx.ordered();
        if let Some(heavy) = self.spec.heavy
            && order.iter().all(|x| !x.is_nan())
        {
            let changed = self.shared.changed.load(Relaxed);
            self.engine.receive(heavy(&order, &self.shared, self.ctx.rate));
            self.ordered = (order, changed);
        }
    }

    fn move_controls(&mut self, n: usize) {
        let all = self.defs.len();
        let rate = self.ctx.rate;
        let c = |x: C| self.own + x as usize;
        // Movement: two slow oscillators and the player's hands.
        for (k, (r, s, w)) in
            [(C::LFO1_RATE, C::LFO1_SYNC, C::LFO1_SHAPE), (C::LFO2_RATE, C::LFO2_SYNC, C::LFO2_SHAPE)].into_iter().enumerate()
        {
            let beats = BEATS[self.values.pick(c(s)).min(12)];
            let lfo = &mut self.lfo[k];
            let before = lfo.0;
            lfo.0 = if beats > 0.0 {
                (self.ctx.beat / beats as f64).fract() as f32
            } else {
                (lfo.0 + self.values[c(r)] * n as f32 / rate).fract()
            };
            let shape = self.values.pick(c(w));
            if lfo.0 < before {
                lfo.1 = lfo.2;
                lfo.2 = self.rng.both();
            }
            self.sources[1 + k] = match shape {
                5 => lfo.2,
                6 => {
                    let t = lfo.0 * lfo.0 * (3.0 - 2.0 * lfo.0);
                    lfo.1 + (lfo.2 - lfo.1) * t
                }
                s => slow(s, lfo.0),
            };
        }
        for k in 0..4 {
            self.sources[10 + k] = self.values[c(C::MACRO1) + k];
        }
        self.added.fill(0.0);
        for k in 0..CONNECTIONS {
            let at = c(C::M1_FROM) + 3 * k;
            let (from, to) = (self.values.pick(at), self.values.pick(at + 1));
            if from > 0 && to > 0 && to <= all {
                self.added[to - 1] += self.sources[from.min(13)] * self.values[at + 2];
            }
        }
        let quick = if self.first { 1.0 } else { glide(0.012, rate / n as f32) };
        self.first = false;
        for i in 0..all {
            let over = self.shared.over[i].get();
            let wanted = if over.is_nan() {
                self.targets[i]
            } else {
                if self.taken[i] != self.targets[i] && self.taken[i] >= 0.0 {
                    // Somebody turned the knob in the window or the host: that counts again.
                    self.shared.over[i].set(f32::NAN);
                }
                over
            };
            let d = &self.defs[i];
            if d.is_num() {
                let s = &mut self.smooth[i];
                *s += (wanted - *s) * quick;
                if (*s - wanted).abs() < 1e-5 {
                    *s = wanted;
                }
                let norm = (*s + self.added[i]).clamp(0.0, 1.0);
                self.values.0[i] = d.plain(norm, all);
            } else {
                let norm = (wanted + self.added[i]).clamp(0.0, 1.0);
                self.values.0[i] = d.plain(norm, all);
            }
        }
        if self.rack.is_some() {
            let setup = [self.values[c(C::A4)], self.values[c(C::TEMPERAMENT)], self.values[c(C::ROOT)]];
            let changed = self.shared.changed.load(Relaxed);
            if setup != self.key_setup || changed != self.seen {
                let mut scale = [0f32; 128];
                if self.shared.copy("scala", &mut scale) {
                    let count = scale.iter().position(|x| *x == 0.0).unwrap_or(128);
                    self.ctx.tuning = Tuning::new(setup[0], setup[1] as usize, setup[2] as usize, &scale[..count]);
                    self.key_setup = setup;
                    self.seen = changed;
                }
            }
        }
    }

    /// Velocity as the player's keyboard needs it.
    fn touch(&self, vel: f32) -> f32 {
        let c = |x: C| self.values[self.own + x as usize];
        let fixed = c(C::VEL_FIXED);
        if fixed >= 1.0 {
            return fixed / 127.0;
        }
        let (soft, hard) = (c(C::VEL_SOFT), c(C::VEL_HARD));
        let t = span(vel * 127.0, soft, hard.max(soft + 1.0), 0.008, 1.0);
        t.powf(2f32.powf(-c(C::VEL_CURVE) * 1.6))
    }

    fn event(&mut self, mut e: Event) {
        let c = |x: C| self.own + x as usize;
        if self.rack.is_some() {
            let shift = (self.values[c(C::OCTAVE)] * 12.0 + self.values[c(C::TRANSPOSE)]) as i32;
            match &mut e {
                Event::On { key, vel, ch } => {
                    if let Ok(mut t) = self.shared.touched.try_lock() {
                        if t.len() >= crate::shared::TOUCHES {
                            t.remove(0);
                        }
                        t.push(*vel);
                    }
                    *vel = self.touch(*vel);
                    self.sources[5] = *vel;
                    self.sources[7] = (*key as f32 - 60.0) / 48.0;
                    self.sources[9] = self.rng.both();
                    let sounds = (*key as i32 + shift).clamp(0, 127) as u8;
                    self.held_from[*key as usize & 127] = sounds;
                    *key = sounds;
                    if !self.values.on(c(C::MPE)) && !self.spec.channels && self.spec.family == Family::Instrument {
                        *ch = 0;
                    }
                    self.shared.set_held(*key, true);
                }
                Event::Off { key, ch, .. } => {
                    // The key may have been pressed before the octave was changed.
                    let from = std::mem::replace(&mut self.held_from[*key as usize & 127], 255);
                    *key = if from < 128 { from } else { (*key as i32 + shift).clamp(0, 127) as u8 };
                    if !self.values.on(c(C::MPE)) && !self.spec.channels {
                        *ch = 0;
                    }
                    self.shared.set_held(*key, false);
                }
                Event::Bend { ch, semis } => {
                    let mpe = self.values.on(c(C::MPE)) && *ch != 0;
                    *semis *= if mpe { 48.0 } else { self.values[c(C::BEND)] };
                }
                Event::Pressure { value, .. } => self.sources[4] = *value,
                Event::KeyPressure { key, .. } => *key = (*key as i32 + shift).clamp(0, 127) as u8,
                Event::Cc { cc: 1, value, .. } => self.sources[3] = *value,
                Event::Cc { cc: 11, value, .. } => {
                    self.sources[6] = *value;
                    self.pedal = *value;
                }
                Event::Cc { cc: 64, value, .. } if self.values.on(c(C::PEDAL_FLIP)) => *value = 1.0 - *value,
                Event::Cc { ch, cc: 74, value } if self.values.on(c(C::MPE)) => e = Event::Timbre { ch: *ch, value: *value },
                Event::Cc { cc: 120 | 123, .. } => e = Event::Panic,
                Event::Panic => {
                    for h in &self.shared.held {
                        h.store(0, Relaxed);
                    }
                }
                _ => {}
            }
        }
        if self.late.len() == LATE {
            self.waited = usize::MAX;
            self.catch_up();
        }
        if self.late.is_empty() && self.engine.ready(&e, &self.values, &self.ctx) {
            self.engine.event(e, &self.values, &mut self.ctx);
        } else {
            self.late.push_back(e);
        }
    }

    /// Plays what had to wait.
    fn catch_up(&mut self) {
        let longest = (LATEST * self.ctx.rate) as usize;
        while let Some(e) = self.late.front().copied() {
            if !self.engine.ready(&e, &self.values, &self.ctx) && self.waited < longest {
                return;
            }
            self.late.pop_front();
            self.engine.event(e, &self.values, &mut self.ctx);
        }
        self.waited = 0;
    }

    /// Hands a controller to the parameter that waits for it, and moves those it belongs to.
    pub fn controller(&mut self, cc: u8, value: f32) -> bool {
        let waiting = self.shared.learning.load(Relaxed);
        let mut used = false;
        if waiting >= 0 && !(120..=127).contains(&cc) {
            self.shared.learning.store(-1, Relaxed);
            self.shared.set_array("cc", self.cc_with(waiting as usize, cc));
        }
        let mut map = [-1f32; 128];
        self.shared.copy("cc", &mut map);
        let target = map[cc as usize & 127];
        if target >= 0.0 && (target as usize) < self.defs.len() {
            let i = target as usize;
            self.taken[i] = self.targets[i];
            self.shared.over[i].set(value);
            used = true;
        }
        used
    }

    fn cc_with(&self, param: usize, cc: u8) -> Vec<f32> {
        let mut map = vec![-1f32; 128];
        self.shared.copy("cc", &mut map);
        for m in &mut map {
            if *m == param as f32 {
                *m = -1.0;
            }
        }
        map[cc as usize & 127] = param as f32;
        map
    }

    fn deliver(&mut self, n: usize) {
        if self.now.is_none() && self.helper.is_none() {
            return;
        }
        let now = (self.ctx.ordered(), self.shared.changed.load(Relaxed));
        let new = now != self.ordered && now.0.iter().all(|x| !x.is_nan());
        if let Some(heavy) = self.now {
            if new {
                self.ordered = now;
                let new = heavy(&now.0, &self.shared, self.ctx.rate);
                self.engine.receive(new);
            }
            drop(self.engine.waste());
        } else if let Some((post, desk)) = &self.helper {
            self.pause = self.pause.saturating_sub(n);
            if new
                && self.pause == 0
                && let Ok(mut slot) = desk.order.try_lock()
            {
                *slot = now.0;
                drop(slot);
                self.ordered = now;
                self.pause = (PAUSE * self.ctx.rate) as usize;
                desk.number.fetch_add(1, Relaxed);
                post.call();
            }
            if let Ok(mut waste) = desk.waste.try_lock()
                && waste.is_none()
            {
                if let Ok(mut done) = desk.done.try_lock()
                    && let Some(new) = done.take()
                {
                    *waste = self.engine.receive(new);
                } else {
                    *waste = self.engine.waste();
                }
                if waste.is_some() {
                    post.call();
                }
            }
        }
    }

    /// Makes one block. `events` are sorted by their place in the block and get emptied.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], side: Option<(&[f32], &[f32])>, events: &mut Vec<(u32, Event)>) {
        live(!self.offline, || self.block(l, r, side, events));
    }

    fn block(&mut self, l: &mut [f32], r: &mut [f32], side: Option<(&[f32], &[f32])>, events: &mut Vec<(u32, Event)>) {
        let total = l.len();
        self.ctx.out.clear();
        let watch = self.shared.watch.load(Relaxed);
        if watch > 0 {
            self.shared.watch.store(watch.saturating_sub(total as u32), Relaxed);
        }
        self.ctx.watched = self.offline || watch > 0;
        if let Ok(mut clicks) = self.shared.clicks.try_lock() {
            for (key, vel) in clicks.drain(..) {
                events.insert(0, (0, if vel > 0.0 { Event::On { key, ch: 0, vel } } else { Event::Off { key, ch: 0, vel: 0.5 } }));
            }
        }
        if self.shared.panic.swap(false, Relaxed) {
            events.insert(0, (0, Event::Panic));
        }
        let peak = |x: &[f32]| x.iter().fold(0f32, |a, x| a.max(x.abs()));
        let effect = self.rack.is_none();
        if effect {
            self.shared.peaks[0].peak(peak(l));
            self.shared.peaks[1].peak(peak(r));
        }
        let mut next = 0;
        let mut at = 0;
        while at < total {
            let mut end = (at + SLICE).min(total);
            if let Some((when, _)) = events.get(next)
                && (*when as usize) > at
            {
                end = end.min(*when as usize);
            }
            self.ctx.now = at as u32;
            self.move_controls(end - at);
            if !self.late.is_empty() {
                self.waited += end - at;
                self.catch_up();
            }
            while let Some((when, e)) = events.get(next).copied() {
                if when as usize > at {
                    break;
                }
                next += 1;
                self.event(e);
            }
            self.deliver(end - at);
            let (a, b) = (&mut l[at..end], &mut r[at..end]);
            let n = end - at;
            let mut dry = [[0f32; SLICE]; 2];
            if effect {
                let size = self.dry[0].len();
                let late = self.engine.latency().min(size - 1);
                for k in 0..n {
                    self.dry[0][self.dry_at] = a[k];
                    self.dry[1][self.dry_at] = b[k];
                    let from = (self.dry_at + size - late) % size;
                    dry[0][k] = self.dry[0][from];
                    dry[1][k] = self.dry[1][from];
                    self.dry_at = (self.dry_at + 1) % size;
                }
                if size == 1 {
                    dry[0][..n].copy_from_slice(a);
                    dry[1][..n].copy_from_slice(b);
                }
            } else {
                a.fill(0.0);
                b.fill(0.0);
            }
            let mut io = Io { l: &mut *a, r: &mut *b, side: side.map(|(x, y)| (&x[at..end], &y[at..end])) };
            self.engine.render(&mut io, &self.values, &mut self.ctx);
            // One bad number would stay in every filter behind it for ever.
            if !a.iter().chain(b.iter()).all(|x| x.is_finite()) {
                a.fill(0.0);
                b.fill(0.0);
                self.engine = (self.spec.engine)(self.ctx.rate, &self.shared);
                self.ordered = ([f32::NAN; ORDER], 0);
            }
            if let Some(rack) = &mut self.rack {
                rack.process(a, b, &self.values.0[self.own..], &self.ctx);
            }
            let level = a.iter().chain(b.iter()).fold(0f32, |m, x| m.max(x.abs()));
            self.sources[8] += (level.min(1.0) - self.sources[8]) * if level > self.sources[8] { 0.3 } else { 0.02 };
            let volume = self.values[self.own + C::VOLUME as usize];
            let mut target = if volume <= -59.9 { 0.0 } else { db(volume) };
            if !effect && self.spec.swell {
                target *= db((self.pedal - 1.0) * self.values[self.own + C::SWELL as usize]);
            }
            if self.gain < 0.0 {
                self.gain = target;
            }
            let step = (target - self.gain) / n as f32;
            let away = self.values.on(self.own + C::BYPASS as usize) as u8 as f32;
            let away_step = (away - self.bypass).clamp(-0.05, 0.05) / n as f32;
            for k in 0..n {
                self.gain += step;
                self.bypass += away_step;
                a[k] = a[k] * self.gain * (1.0 - self.bypass) + dry[0][k] * self.bypass;
                b[k] = b[k] * self.gain * (1.0 - self.bypass) + dry[1][k] * self.bypass;
                if !effect {
                    // The last line of defence for ears and speakers. Effects leave it to the host.
                    let top = a[k].abs().max(b[k].abs());
                    self.guard += (1.0 - self.guard) * 0.0002;
                    if top * self.guard > 0.966 {
                        self.guard = 0.966 / top;
                        self.shared.limited.set(1.0);
                    }
                    a[k] *= self.guard;
                    b[k] *= self.guard;
                }
            }
            self.gain = target;
            if self.bypass < 1e-4 {
                self.bypass = 0.0;
            } else if self.bypass > 0.9999 {
                self.bypass = 1.0;
            }
            self.ctx.beat += self.ctx.beats_per_sample() * n as f64;
            at = end;
        }
        events.clear();
        self.shared.peaks[2].peak(peak(l));
        self.shared.peaks[3].peak(peak(r));
    }
}

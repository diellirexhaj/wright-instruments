//! What happens on the sound thread: the source, the plugins one after the other, the metronome
//! and the way to the recorder. Nothing here waits, reads files or asks for memory. New things
//! come through a queue, and old ones go back through another one to be thrown away elsewhere.

use crate::board::{Board, Feed};
use crate::plugin::Plugin;
use crate::recorder::Take;
use crate::tape::Tape;
use rtrb::{Consumer, Producer, RingBuffer};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;
use wright_core::{Event, Family, Runner};

/// Samples that are worked on at once.
pub const BLOCK: usize = 512;
/// Most plugins in a chain.
pub const PLACES: usize = 12;
/// Room for plugins that are still fading out.
const ROOM: usize = 64;
const EVENTS: usize = 1024;
/// Plugins come and go in this time.
const FADE_SECONDS: f32 = 0.03;
/// The same for a new order and for starting and stopping a file.
const DUCK_SECONDS: f32 = 0.006;

/// A plugin with its sound.
pub struct Unit {
    pub plugin: Arc<Plugin>,
    run: Runner,
    events: Vec<(u32, Event)>,
    gain: f32,
    leaves: bool,
}

impl Unit {
    pub fn new(plugin: Arc<Plugin>, rate: f32, offline: bool) -> Box<Self> {
        let run = plugin.runner(rate, offline);
        Box::new(Self { plugin, run, events: Vec::with_capacity(4 * EVENTS), gain: 0.0, leaves: false })
    }

    fn is_instrument(&self) -> bool {
        self.plugin.spec.family == Family::Instrument
    }
}

/// What the program tells the sound thread.
pub enum Order {
    /// Comes before the [`Order::Line`] that says where it belongs.
    Put(Box<Unit>),
    /// The plugins that are wanted, in this order. All others leave.
    Line([u32; PLACES], usize),
    Tape(Option<Arc<Tape>>),
    /// Starts the time after this many beats of the metronome.
    Play(f64),
    Stop,
    Record(Box<Take>),
    EndRecord,
    MidiOut(Option<Box<Producer<[u8; 3]>>>),
}

/// What is thrown away outside of the sound thread.
#[allow(dead_code, reason = "it is only dropped")]
pub enum Waste {
    Unit(Box<Unit>),
    Tape(Arc<Tape>),
    Take(Box<Take>),
    MidiOut(Box<Producer<[u8; 3]>>),
}

/// An event and when it came, in nanoseconds of the clock that [`now`] reads.
pub type Stamped = (u64, Event);

/// Nanoseconds since the program first asked.
pub fn now() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// The other ends of what a [`Stage`] listens to.
pub struct Wires {
    pub orders: Producer<Order>,
    pub waste: Consumer<Waste>,
    pub keys: Producer<Stamped>,
}

#[expect(clippy::vec_box, reason = "the box goes back to be thrown away elsewhere; taking a plugin out of it would free memory here")]
pub struct Stage {
    rate: f32,
    board: Arc<Board>,
    orders: Consumer<Order>,
    waste: Producer<Waste>,
    keys: Consumer<Stamped>,
    line: Vec<Box<Unit>>,
    shelf: Vec<Box<Unit>>,
    /// A new order that waits until it is quiet.
    turned: Option<([u32; PLACES], usize)>,
    duck: f32,
    // Scratch space.
    events: Vec<(u32, Event)>,
    clicked: Vec<(u32, Event)>,
    sent: Vec<(u32, Event)>,
    wet: [[f32; BLOCK]; 2],
    /// How the pedals and wheels stand, for plugins that come later.
    hands: [f32; 128],
    bend: f32,
    // Time.
    beat: f64,
    lead: f64,
    playing: bool,
    ticking: bool,
    tick: Tick,
    last_block: u64,
    // Sources.
    tape: Option<Arc<Tape>>,
    tape_at: usize,
    tape_gain: f32,
    live_gain: f32,
    // The end.
    guard: f32,
    volume: f32,
    take: Option<Box<Take>>,
    midi_out: Option<Box<Producer<[u8; 3]>>>,
}

/// The sound of the metronome.
#[derive(Default)]
struct Tick {
    phase: f32,
    step: f32,
    level: f32,
    fall: f32,
}

impl Tick {
    fn hit(&mut self, first: bool, rate: f32) {
        self.phase = 0.0;
        self.step = if first { 1760.0 } else { 1175.0 } / rate;
        self.level = if first { 0.9 } else { 0.6 };
        self.fall = (-1.0 / (0.018 * rate)).exp();
    }

    fn next(&mut self) -> f32 {
        if self.level < 1e-4 {
            return 0.0;
        }
        let x = (self.phase * std::f32::consts::TAU).sin() * self.level;
        self.phase = (self.phase + self.step).fract();
        self.level *= self.fall;
        x
    }
}

/// Puts an event where it belongs without disturbing those at the same moment.
fn insert(list: &mut Vec<(u32, Event)>, at: u32, e: Event) {
    // One place stays free for what the runner adds.
    if list.len() + 2 > list.capacity() {
        return;
    }
    let place = list.iter().rposition(|x| x.0 <= at).map_or(0, |k| k + 1);
    list.insert(place, (at, e));
}

fn is_note(e: &Event) -> bool {
    matches!(e, Event::On { .. } | Event::Off { .. })
}

/// Goes towards a value in steps that nobody hears.
fn walk(x: &mut f32, to: f32, step: f32) -> f32 {
    *x += (to - *x).clamp(-step, step);
    *x
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |a, x| a.max(x.abs()))
}

impl Stage {
    pub fn new(rate: f32, board: Arc<Board>) -> (Self, Wires) {
        let (orders_in, orders) = RingBuffer::new(128);
        let (waste, waste_out) = RingBuffer::new(128);
        let (keys_in, keys) = RingBuffer::new(2048);
        let mut hands = [0.0; 128];
        hands[11] = 1.0;
        let stage = Self {
            rate,
            orders,
            waste,
            keys,
            line: Vec::with_capacity(ROOM),
            shelf: Vec::with_capacity(ROOM),
            turned: None,
            duck: 1.0,
            events: Vec::with_capacity(EVENTS),
            clicked: Vec::with_capacity(EVENTS),
            sent: Vec::with_capacity(EVENTS),
            wet: [[0.0; BLOCK]; 2],
            hands,
            bend: 0.0,
            beat: board.beat(),
            lead: 0.0,
            playing: board.playing.load(Relaxed),
            ticking: false,
            tick: Tick::default(),
            last_block: now(),
            tape: None,
            tape_at: 0,
            tape_gain: 0.0,
            live_gain: 0.0,
            guard: 1.0,
            volume: board.volume.get(),
            take: None,
            midi_out: None,
            board,
        };
        (stage, Wires { orders: orders_in, waste: waste_out, keys: keys_in })
    }

    /// Delay of the plugins in samples.
    pub fn latency(&self) -> usize {
        self.line.iter().filter(|u| !u.leaves).map(|u| u.run.latency()).sum()
    }

    fn throw(&mut self, what: Waste) {
        if let Err(rtrb::PushError::Full(what)) = self.waste.push(what) {
            // Losing a little memory is better than stopping the sound to free it.
            std::mem::forget(what);
        }
    }

    fn take_orders(&mut self) {
        while let Ok(order) = self.orders.pop() {
            match order {
                Order::Put(unit) if self.shelf.len() < ROOM => self.shelf.push(unit),
                Order::Put(unit) => self.throw(Waste::Unit(unit)),
                Order::Line(keys, n) => self.line_up(keys, n),
                Order::Tape(tape) => {
                    let old = std::mem::replace(&mut self.tape, tape);
                    self.tape_at = 0;
                    self.tape_gain = 0.0;
                    if let Some(old) = old {
                        self.throw(Waste::Tape(old));
                    }
                }
                Order::Play(lead) => {
                    self.beat = 0.0;
                    self.lead = lead.max(0.0);
                    self.playing = self.lead == 0.0;
                }
                Order::Stop => {
                    self.playing = false;
                    self.lead = 0.0;
                }
                Order::Record(take) => {
                    if let Some(old) = self.take.replace(take) {
                        self.throw(Waste::Take(old));
                    }
                }
                Order::EndRecord => {
                    if let Some(old) = self.take.take() {
                        self.throw(Waste::Take(old));
                    }
                }
                Order::MidiOut(port) => {
                    let old = std::mem::replace(&mut self.midi_out, port);
                    if let Some(old) = old {
                        self.throw(Waste::MidiOut(old));
                    }
                }
            }
        }
    }

    /// Brings the plugins into the wanted order. What is new comes in, what is missing goes.
    fn line_up(&mut self, keys: [u32; PLACES], n: usize) {
        let wanted = &keys[..n.min(PLACES)];
        for u in &mut self.line {
            u.leaves |= !wanted.contains(&u.plugin.key);
        }
        for k in (0..self.shelf.len()).rev() {
            let mut unit = self.shelf.swap_remove(k);
            if !wanted.contains(&unit.plugin.key) || self.line.len() >= ROOM {
                self.throw(Waste::Unit(unit));
                continue;
            }
            // It has to know how the pedals stand.
            for cc in [1, 11, 64, 66, 67] {
                let at_rest = if cc == 11 { 1.0 } else { 0.0 };
                if self.hands[cc] != at_rest {
                    unit.events.push((0, Event::Cc { ch: 0, cc: cc as u8, value: self.hands[cc] }));
                }
            }
            if self.bend != 0.0 {
                unit.events.push((0, Event::Bend { ch: 0, semis: self.bend }));
            }
            // Behind the last one that comes before it.
            let rank = wanted.iter().position(|k| *k == unit.plugin.key).unwrap_or(0);
            let before = |u: &Unit| wanted[..rank].contains(&u.plugin.key);
            let place = self.line.iter().rposition(|u| before(u)).map_or(0, |k| k + 1);
            self.line.insert(place, unit);
        }
        let rank = |u: &Unit| wanted.iter().position(|k| *k == u.plugin.key);
        let mut last = 0;
        let sorted = self.line.iter().filter_map(|u| rank(u)).all(|r| {
            let fine = r >= last;
            last = r;
            fine
        });
        self.turned = (!sorted).then_some((keys, n));
    }

    /// Changes places while nothing is heard.
    fn turn(&mut self) {
        let Some((keys, n)) = self.turned.take() else {
            return;
        };
        let wanted = &keys[..n.min(PLACES)];
        // Those that leave stay with their neighbour in front.
        for i in 1..self.line.len() {
            let mut k = i;
            let rank = |u: &Unit| wanted.iter().position(|key| *key == u.plugin.key);
            while k > 0
                && let Some(own) = rank(&self.line[k])
                && rank(&self.line[k - 1]).is_none_or(|other| other > own)
            {
                self.line.swap(k, k - 1);
                k -= 1;
            }
        }
    }

    /// Notes and controllers that have come since the last block.
    fn collect(&mut self, n: usize) {
        let time = now();
        // Short steps play a key as soon as possible. In long ones that would make a run of
        // notes uneven, so every note keeps its place at the price of a little more delay.
        let even = n as f32 / self.rate > 0.0055;
        while let Ok((when, e)) = self.keys.pop() {
            let since = when.saturating_sub(self.last_block) as f64 * 1e-9 * self.rate as f64;
            let at = if even { (since as usize).min(n - 1) as u32 } else { 0 };
            insert(&mut self.events, at, e);
            match e {
                Event::Cc { cc, value, .. } => self.hands[cc as usize & 127] = value,
                Event::Bend { semis, .. } => self.bend = semis,
                _ => {}
            }
        }
        self.last_block = time;
        let notes = self.events.iter().filter(|e| matches!(e.1, Event::On { .. })).count();
        if notes > 0 {
            self.board.notes.fetch_add(notes as u32, Relaxed);
        }
    }

    /// Fills a block of at most [`BLOCK`] samples. `live` is what comes from the input.
    pub fn process(&mut self, live: Option<[&[f32]; 2]>, l: &mut [f32], r: &mut [f32]) {
        let started = Instant::now();
        let all = l.len().min(BLOCK);
        self.take_orders();
        self.collect(all);
        let metronome = self.board.metronome.load(Relaxed);
        if metronome && !self.ticking && !self.playing && self.lead == 0.0 {
            // Whoever switches it on wants to hear it now.
            self.beat = 0.0;
        }
        self.ticking = metronome;

        let tempo = self.board.tempo.get().clamp(20.0, 400.0);
        let per_sample = tempo as f64 / 60.0 / self.rate as f64;
        let mut n = all;
        if self.lead > 0.0 {
            // The start is exact: the count ends with a block.
            let left = (self.lead / per_sample).ceil() as usize;
            n = n.min(left.max(1));
        }
        let live_now = live.map(|x| x.map(|x| &x[..n.min(x.len())]));
        self.part(live_now, &mut l[..n], &mut r[..n], tempo, per_sample);
        if n < all {
            let live = live.map(|x| x.map(|x| &x[n.min(x.len())..]));
            self.part(live, &mut l[n..all], &mut r[n..all], tempo, per_sample);
        }

        let seconds = all as f32 / self.rate;
        let load = &self.board.load;
        load.set(load.get() * 0.95 + 0.05 * started.elapsed().as_secs_f32() / seconds.max(1e-6));
        self.board.latency_ms.set(1000.0 * self.latency() as f32 / self.rate);
    }

    fn part(&mut self, live: Option<[&[f32]; 2]>, l: &mut [f32], r: &mut [f32], tempo: f32, per_sample: f64) {
        let n = l.len();
        self.source(live, l, r);
        let recording = self.take.is_some() && self.lead == 0.0;
        self.sent.clear();
        let mut sender = None;
        for k in 0..self.line.len() {
            self.play_unit(k, live, l, r, tempo, &mut sender);
        }
        // What has faded out goes.
        for k in (0..self.line.len()).rev() {
            if self.line[k].leaves && self.line[k].gain == 0.0 {
                let unit = self.line.remove(k);
                self.throw(Waste::Unit(unit));
            }
        }

        let duck_step = 1.0 / (DUCK_SECONDS * self.rate);
        let duck_to = if self.turned.is_some() { 0.0 } else { 1.0 };
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let duck = walk(&mut self.duck, duck_to, duck_step);
            *a *= duck;
            *b *= duck;
            if !a.is_finite() || !b.is_finite() {
                (*a, *b) = (0.0, 0.0);
            }
            // The last line of defence for ears and speakers.
            let top = a.abs().max(b.abs());
            self.guard += (1.0 - self.guard) * 0.0002;
            if top * self.guard > 0.98 {
                self.guard = 0.98 / top;
                self.board.limited.set(1.0);
            }
            // Without this, a sound that never was too loud would still be rounded.
            if self.guard > 0.99999 {
                self.guard = 1.0;
            }
            *a *= self.guard;
            *b *= self.guard;
        }
        if self.turned.is_some() && self.duck == 0.0 {
            self.turn();
        }

        if recording && let Some(take) = &mut self.take {
            for (at, e) in self.events.iter().chain(&self.clicked) {
                take.note(*at as f64 * per_sample, *e);
            }
            take.sound(l, r, per_sample * n as f64);
        }
        self.events.clear();
        self.clicked.clear();

        self.metronome(l, r, per_sample);
        let wanted = self.board.volume.get();
        let step = (wanted - self.volume) / n.max(1) as f32;
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            if step != 0.0 {
                self.volume += step;
            }
            *a = (*a * self.volume).clamp(-1.0, 1.0);
            *b = (*b * self.volume).clamp(-1.0, 1.0);
        }
        self.volume = wanted;
        self.board.out[0].peak(peak(l));
        self.board.out[1].peak(peak(r));

        self.beat += per_sample * n as f64;
        if self.lead > 0.0 {
            self.lead -= per_sample * n as f64;
            if self.lead <= per_sample * 0.5 {
                self.lead = 0.0;
                self.beat = 0.0;
                self.playing = true;
            }
        }
        self.board.set_beat(self.beat);
        self.board.lead.set(self.lead as f32);
        self.board.playing.store(self.playing, Relaxed);
    }

    /// Starts with the input or the file, or with silence.
    fn source(&mut self, live: Option<[&[f32]; 2]>, l: &mut [f32], r: &mut [f32]) {
        l.fill(0.0);
        r.fill(0.0);
        let feed = self.board.feed();
        let step = 1.0 / (FADE_SECONDS * self.rate);
        if let Some([a, b]) = live {
            self.board.live[0].peak(peak(a));
            self.board.live[1].peak(peak(b));
            let open = feed == Feed::Live && self.board.live_open.load(Relaxed);
            let to = if open { self.board.live_level.get() } else { 0.0 };
            for (((l, r), a), b) in l.iter_mut().zip(r.iter_mut()).zip(a).zip(b) {
                let gain = walk(&mut self.live_gain, to, step);
                *l += a * gain;
                *r += b * gain;
            }
        } else {
            self.live_gain = 0.0;
        }
        let Some(tape) = &self.tape else {
            return;
        };
        let length = tape.left.len();
        let seek = self.board.file_seek.get();
        if !seek.is_nan() {
            self.board.file_seek.set(f32::NAN);
            self.tape_at = ((seek.clamp(0.0, 1.0) * length as f32) as usize).min(length.saturating_sub(1));
            self.tape_gain = 0.0;
        }
        let to = if feed == Feed::File && self.playing { self.board.file_level.get() } else { 0.0 };
        let quick = 1.0 / (DUCK_SECONDS * self.rate);
        // Both ends are smooth, so that a loop of any file does not click.
        let edge = (0.004 * self.rate) as usize;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let gain = walk(&mut self.tape_gain, to, quick);
            if gain == 0.0 && to == 0.0 || self.tape_at >= length {
                break;
            }
            let near = self.tape_at.min(length - 1 - self.tape_at);
            let gain = if near < edge { gain * near as f32 / edge as f32 } else { gain };
            *l += tape.left[self.tape_at] * gain;
            *r += tape.right[self.tape_at] * gain;
            self.tape_at += 1;
            if self.tape_at >= length && self.board.file_loops.load(Relaxed) {
                self.tape_at = 0;
            }
        }
        if self.tape_at >= length && length > 0 {
            // Played to its end.
            self.tape_at = 0;
            self.tape_gain = 0.0;
            self.playing = false;
        }
        self.board.file_at.set(self.tape_at as f32 / length.max(1) as f32);
    }

    fn play_unit(&mut self, k: usize, live: Option<[&[f32]; 2]>, l: &mut [f32], r: &mut [f32], tempo: f32, sender: &mut Option<Family>) {
        let n = l.len();
        let unit = &mut self.line[k];
        let plugin = &unit.plugin;
        // Keys that were clicked in its window. They belong to this plugin and to effects behind
        // it that listen to notes.
        let first_click = self.clicked.len();
        if let Ok(mut clicks) = plugin.shared.clicks.try_lock() {
            for (key, vel) in clicks.drain(..) {
                let e = if vel > 0.0 { Event::On { key, ch: 0, vel } } else { Event::Off { key, ch: 0, vel: 0.5 } };
                insert(&mut self.clicked, 0, e);
                if vel > 0.0 {
                    self.board.notes.fetch_add(1, Relaxed);
                }
            }
        }
        let clicked = if unit.is_instrument() { first_click } else { 0 };
        // The notes of a drum machine are for effects that follow a beat. A piano that plays along
        // with it still listens to the keys.
        let follows = match sender {
            Some(Family::Instrument) => !unit.is_instrument(),
            Some(Family::Effect) => true,
            None => false,
        };
        let keys = self.events.iter().filter(|e| !follows || !is_note(&e.1));
        for (at, e) in keys.chain(&self.clicked[clicked..]).chain(self.sent.iter().filter(|_| follows)) {
            if let Event::Cc { cc, value, .. } = e {
                if plugin.shared.learning.load(Relaxed) >= 0 && !(120..=127).contains(cc) {
                    plugin.moved.store(*cc as i32, Relaxed);
                    continue;
                }
                if unit.run.controller(*cc, *value) {
                    continue;
                }
            }
            insert(&mut unit.events, (*at).min(n as u32 - 1), *e);
        }
        for i in 0..plugin.defs.len() {
            unit.run.set(i, plugin.norm(i));
        }
        unit.run.ctx.tempo = tempo;
        unit.run.ctx.beat = self.beat;
        unit.run.ctx.playing = self.playing;

        let to = if unit.leaves || plugin.broken.load(Relaxed) { 0.0 } else { 1.0 };
        let step = 1.0 / (FADE_SECONDS * self.rate);
        let instrument = unit.is_instrument();
        let [wl, wr] = &mut self.wet;
        let (wl, wr) = (&mut wl[..n], &mut wr[..n]);
        if instrument {
            wl.fill(0.0);
            wr.fill(0.0);
        } else {
            wl.copy_from_slice(l);
            wr.copy_from_slice(r);
        }
        let side = live.filter(|_| plugin.spec.side).map(|[a, b]| (a, b)).filter(|(a, _)| a.len() == n);
        if !plugin.broken.load(Relaxed) {
            let started = Instant::now();
            // A mistake in one plugin must not end the sound of all others.
            let done = catch_unwind(AssertUnwindSafe(|| unit.run.process(wl, wr, side, &mut unit.events)));
            if done.is_err() {
                plugin.broken.store(true, Relaxed);
                unit.gain = 0.0;
                unit.run.ctx.out.clear();
            }
            let load = &plugin.shared.load;
            load.set(load.get() * 0.95 + 0.05 * started.elapsed().as_secs_f32() * self.rate / n as f32);
        }
        unit.events.clear();
        for (((l, r), a), b) in l.iter_mut().zip(r.iter_mut()).zip(&*wl).zip(&*wr) {
            let gain = walk(&mut unit.gain, to, step);
            if instrument {
                *l += a * gain;
                *r += b * gain;
            } else if gain == 1.0 {
                (*l, *r) = (*a, *b);
            } else {
                *l += (a - *l) * gain;
                *r += (b - *r) * gain;
            }
        }
        if plugin.spec.sends && !unit.leaves {
            if plugin.is_on() {
                *sender = Some(plugin.spec.family);
            }
            self.sent.clear();
            for (at, e) in &unit.run.ctx.out {
                insert(&mut self.sent, *at, *e);
                if let Some(port) = &mut self.midi_out
                    && let Some(bytes) = crate::midi::to_bytes(e)
                {
                    // A full queue is no reason to stop the sound.
                    let _ = port.push(bytes);
                }
            }
        }
    }

    fn metronome(&mut self, l: &mut [f32], r: &mut [f32], per_sample: f64) {
        let counting = self.lead > 0.0;
        let level = self.board.metronome_level.get();
        let mut beat = if counting { -self.lead } else { self.beat };
        let bar = self.board.bar.load(Relaxed).max(1) as i64;
        if !self.ticking && !counting && self.tick.level < 1e-4 {
            return;
        }
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let next = beat + per_sample;
            // A beat lies in this sample, or right at its start.
            let whole = (beat - per_sample * 0.01).ceil();
            if (self.ticking || counting) && whole < next - per_sample * 0.01 {
                self.tick.hit((whole as i64).rem_euclid(bar) == 0, self.rate);
            }
            beat = next;
            let x = self.tick.next() * level;
            *a += x;
            *b += x;
        }
    }
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;

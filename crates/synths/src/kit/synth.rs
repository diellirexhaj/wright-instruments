//! The part that is the same in every synthesizer here: keys, pedals, bends, arpeggiator, envelopes,
//! slow waves, connections, oversampling and the effects behind. A plugin adds its voice.

use super::arp::{self, A, Arp, Notes};
use super::chain::Chain;
use super::env::{self, Env};
use super::hands::{Hands, Start};
use super::lfo::{self, L, Lfo};
use super::matrix::Matrix;
use super::over::{Half, MOST};
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::common::C;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Values};
use wright_dsp::analyse::Analyser;
use wright_dsp::store::{Later, is_live};
use wright_dsp::{Rng, db, mix};

/// Names of the sources that every plugin has, with its own behind them.
macro_rules! sources {
    ($($own:literal),* $(,)?) => {
        &["Nothing", "Velocity", "Key", "Mod wheel", "Pressure", "Slide", "Bend", "Pedal", "Macro 1", "Macro 2", "Macro 3", "Macro 4", "Chance", "Every other note", "Step lane", "Voice", "Loudness", $($own),*]
    };
}
pub(crate) use sources;

/// Places of the common sources, and of the first own one.
#[allow(dead_code)]
pub mod src {
    pub const VEL: usize = 1;
    pub const KEY: usize = 2;
    pub const WHEEL: usize = 3;
    pub const PRESS: usize = 4;
    pub const SLIDE: usize = 5;
    pub const BEND: usize = 6;
    pub const PEDAL: usize = 7;
    pub const MACRO: usize = 8;
    pub const CHANCE: usize = 12;
    pub const OTHER: usize = 13;
    pub const LANE: usize = 14;
    pub const VOICE: usize = 15;
    pub const LOUD: usize = 16;
    pub const OWN: usize = 17;
}

/// Numbers for the window; a plugin has 16 to 63 and everything from 640 on for itself.
#[allow(dead_code)]
pub mod show {
    pub const TURN: usize = 0;
    pub const ENV: usize = 4;
    pub const STEP: usize = 8;
    pub const BUSY: usize = 9;
    pub const OWN: usize = 16;
    pub const SCOPE: usize = 64;
    pub const SPECTRUM: usize = 384;
    pub const MORE: usize = 640;
}

pub const ENVS: usize = 4;
pub const LFOS: usize = 4;
const FROM: usize = 40;

/// Where the engine finds things in the parameters of a plugin.
pub struct Layout {
    pub defs: &'static [Def],
    /// First connection and how many there are.
    pub links: usize,
    pub slots: usize,
    pub mode: usize,
    pub voices: usize,
    pub glide: usize,
    pub glide_all: usize,
    pub touch: usize,
    pub tune: usize,
    pub level: usize,
    /// First parameters of the envelopes, of which the first is the loudness, and their first source.
    pub envs: &'static [usize],
    pub env_from: usize,
    pub lfos: &'static [usize],
    pub lfo_from: usize,
    pub waves: &'static [&'static str],
    pub arp: usize,
    /// First place of the effects and their number.
    pub chain: usize,
    pub places: usize,
    /// Most voices there can be.
    pub most: usize,
    /// How many times faster than the host the voices run: 1, 2 or 4.
    pub over: fn(&[f32], f32) -> usize,
    /// What the slow work depends on.
    pub order: fn(&[f32]) -> [f32; 12],
    /// Loudness of everything, so that sounds with a level of 0 dB are about right.
    pub gain: f32,
}

/// The key a voice plays.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub on: bool,
    pub key: u8,
    pub ch: u8,
    pub vel: f32,
    /// Where it is on its way to the key.
    pub at: f32,
    goal: f32,
    slide: f32,
}

/// What every voice has.
pub struct Basics {
    pub note: Note,
    pub env: [Env; ENVS],
    pub lfo: [Lfo; LFOS],
    pub from: [f32; FROM],
    /// The values of this voice, after everything that moves them.
    pub x: Vec<f32>,
    /// Loudness at the end of the last slice and of this one.
    pub gain: f32,
    pub goal: f32,
    /// Note number with bends and tuning, and its frequency.
    pub pitch: f32,
    pub hz: f32,
    pub loud: f32,
    /// How many notes have begun so far, with this one.
    pub count: u32,
}

/// What all voices need to know in a slice.
pub struct Moment<'a, D> {
    /// Rate at which the voices run.
    pub fast: f32,
    /// Samples at that rate.
    pub len: usize,
    /// Length of the slice in seconds.
    pub dt: f32,
    pub ctx: &'a Ctx,
    pub data: &'a D,
}

/// Where the song is, for patterns.
#[derive(Clone, Copy, Debug)]
pub struct Time {
    /// Place in the block, for notes that are sent out.
    pub offset: usize,
    pub beat: f64,
    /// Beats in a sample.
    pub per: f64,
}

/// Notes of a pattern come on channels from here on, so that keys do not disturb them.
pub const PATTERN: u8 = 16;

/// The sound of one voice.
pub trait Voice: Send + 'static {
    /// What all voices share.
    type Data: Send + 'static;
    /// Notes of its own pattern are played like keys, so that they can be tied together. Else
    /// each of them gets a voice.
    const TIES_PATTERN: bool = false;
    /// The voice moves from note to note by itself.
    const GLIDES: bool = false;
    fn data(rate: f32) -> Self::Data;
    fn new(rate: f32, k: usize) -> Self;
    /// `fresh` says that the voice was silent.
    fn begin(&mut self, b: &Basics, d: &Self::Data, fresh: bool, rng: &mut Rng);
    /// Adds a slice to `l` and `r`, with the loudness from `b.gain` to `b.goal`.
    fn play(&mut self, b: &mut Basics, m: &Moment<Self::Data>, rng: &mut Rng, l: &mut [f32], r: &mut [f32]);
    /// Work that is quicker for all voices together, after each of them has played. Voices that
    /// were not asked to play may be among them.
    fn finish(_voices: &mut [(Basics, Self)], _m: &Moment<Self::Data>, _l: &mut [f32], _r: &mut [f32])
    where
        Self: Sized,
    {
    }
    /// While the voice is silent: gets the memory that this setting needs, before the first note.
    fn ready(&mut self, _x: &[f32]) {}
    /// The key was let go. For voices with envelopes of their own.
    fn end(&mut self) {}
    /// Whether the voice still sounds, for voices with envelopes of their own. Without an answer
    /// the first envelope of the kit is the loudness.
    fn alive(&self) -> Option<bool> {
        None
    }
    /// Two parameters that say where a voice is between several sounds; `blend` then changes its
    /// values before anything else moves them.
    const PLACE: Option<[usize; 2]> = None;
    fn blend(_d: &Self::Data, _place: [f32; 2], _x: &mut [f32]) {}
    /// Reads the player's tables after a change; false asks to be called again.
    fn read(_d: &mut Self::Data, _shared: &Shared) -> bool {
        true
    }
    /// Adds to the order for the slow work what has turned out while playing.
    fn order(_d: &Self::Data, _order: &mut [f32; 12]) {}
    /// Takes the result of slow work and gives back the same box with the old one in it: swap, do
    /// not make a new box, because this is the sound thread. What is not wanted goes back too.
    fn take(_d: &mut Self::Data, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        Some(new)
    }
    /// What happens to all voices together, before the effects.
    fn after(_d: &mut Self::Data, _l: &mut [f32], _r: &mut [f32], _x: &[f32], _ctx: &Ctx) {}
    /// Hears the keys before anybody else does. True keeps them away from the voices.
    fn hears(_d: &mut Self::Data, _e: Event, _x: &[f32]) -> bool {
        false
    }
    /// A pattern of its own: puts the notes that begin now into `out` and says how many samples
    /// may pass until it has to be asked again.
    fn steps(_d: &mut Self::Data, _x: &[f32], _ctx: &mut Ctx, _t: Time, left: usize, _out: &mut Notes) -> usize {
        left
    }
    /// Numbers for the window, from the newest voice.
    fn show(&self, _b: &Basics, _d: &Self::Data, _ctx: &Ctx, _any: bool) {}
    fn clear(_d: &mut Self::Data) {}
}

pub struct Synth<V: Voice> {
    at: &'static Layout,
    rate: f32,
    voices: Vec<(Basics, V)>,
    hands: Hands,
    waves: [lfo::Wave; LFOS],
    seen: u32,
    matrix: Matrix,
    arp: Arp,
    arp_was: bool,
    chain: Chain,
    down: [[Half; 2]; 2],
    /// Slow waves that run on without notes.
    free: [Lfo; LFOS],
    free_now: [f32; LFOS],
    wheel: f32,
    press: [f32; 16],
    slide: [f32; 16],
    bend: [f32; 16],
    pedal: f32,
    newest: usize,
    count: u32,
    /// Values for what all voices share.
    x: Vec<f32>,
    rng: Rng,
    pub data: V::Data,
    scope: Scope,
    /// The voice that gets ready next.
    turn: usize,
}

impl<V: Voice> Synth<V> {
    pub fn new(at: &'static Layout, rate: f32) -> Self {
        let start: Vec<f32> = at.defs[..at.links].iter().map(Def::default).collect();
        let voice = |k: usize| {
            let note = Note { on: false, key: 60, ch: 0, vel: 0.0, at: 60.0, goal: 60.0, slide: 0.0 };
            let b = Basics {
                note,
                env: Default::default(),
                lfo: std::array::from_fn(|j| Lfo::new((k * 31 + j + 1) as u32)),
                from: [0.0; FROM],
                x: start.clone(),
                gain: 0.0,
                goal: 0.0,
                pitch: 60.0,
                hz: 261.63,
                loud: 0.0,
                count: 0,
            };
            (b, V::new(rate, k))
        };
        Self {
            at,
            rate,
            voices: (0..at.most).map(voice).collect(),
            hands: Hands::new(at.most),
            waves: Default::default(),
            seen: u32::MAX,
            matrix: Matrix::default(),
            arp: Arp::default(),
            arp_was: false,
            chain: Chain::new(at.places, rate),
            down: Default::default(),
            free: std::array::from_fn(|k| Lfo::new(k as u32 + 900)),
            free_now: [0.0; LFOS],
            wheel: 0.0,
            press: [0.0; 16],
            slide: [0.0; 16],
            bend: [0.0; 16],
            pedal: 1.0,
            newest: 0,
            count: 0,
            x: start,
            rng: Rng::new(12),
            data: V::data(rate),
            scope: Scope::new(rate),
            turn: 0,
        }
    }

    fn begin(&mut self, s: Start, v: &Values) {
        let glide = if V::GLIDES { 0.0 } else { v.0[self.at.glide] };
        let (b, voice) = &mut self.voices[s.voice];
        let n = &mut b.note;
        let was = n.on;
        let from = if s.tied { n.at } else { s.before };
        n.goal = s.key as f32;
        if glide > 0.001 && from.is_finite() && (s.tied || v.0[self.at.glide_all] > 0.5) {
            n.at = from;
            n.slide = (n.goal - from) / glide;
        } else {
            n.at = n.goal;
            n.slide = 0.0;
        }
        n.key = s.key;
        n.ch = s.ch;
        n.on = true;
        self.newest = s.voice;
        if s.tied {
            return;
        }
        n.vel = s.vel;
        self.count += 1;
        b.count = self.count;
        b.from[src::VEL] = s.vel;
        b.from[src::CHANCE] = self.rng.both();
        b.from[src::OTHER] = if self.count % 2 == 0 { 1.0 } else { -1.0 };
        b.from[src::VOICE] = 2.0 * s.voice as f32 / (self.at.most - 1).max(1) as f32 - 1.0;
        b.env.iter_mut().for_each(Env::on);
        b.lfo.iter_mut().for_each(Lfo::start);
        if !was {
            b.x.copy_from_slice(&v.0[..self.at.links]);
            if let Some(at) = V::PLACE {
                V::blend(&self.data, at.map(|i| v.0[i]), &mut b.x);
            }
            b.gain = 0.0;
            b.goal = 0.0;
        }
        voice.begin(b, &self.data, !was, &mut self.rng);
    }

    fn end(&mut self, mut which: u64) {
        while which != 0 {
            let i = which.trailing_zeros() as usize;
            let (b, voice) = &mut self.voices[i];
            b.env.iter_mut().for_each(Env::off);
            voice.end();
            which &= which - 1;
        }
    }

    /// A note from the keys or from the arpeggiator.
    fn note(&mut self, e: Event, v: &Values) {
        let mut mode = v.0[self.at.mode] as usize;
        if let Event::On { ch, .. } | Event::Off { ch, .. } = e
            && ch >= PATTERN
            && !V::TIES_PATTERN
        {
            mode = 0;
        }
        match e {
            Event::On { key, ch, vel } => {
                let s = self.hands.on(key, ch, vel, mode, (v.0[self.at.voices] as usize).clamp(1, self.at.most));
                self.begin(s, v);
            }
            Event::Off { key, ch, .. } => {
                let (done, back) = self.hands.off(key, ch, mode);
                self.end(done);
                if let Some(s) = back {
                    self.begin(s, v);
                }
            }
            _ => {}
        }
    }

    fn slice(&mut self, l: &mut [f32], r: &mut [f32], v: &Values, ctx: &Ctx, beat: f64, over: usize) {
        let at = self.at;
        let n = l.len();
        let len = n * over;
        let dt = n as f32 / self.rate;
        for (k, first) in at.lfos.iter().enumerate() {
            let set = lfo::Set::read(&self.x, *first);
            if set.mode == 0 {
                self.free_now[k] = self.free[k].step(&set, &self.waves[k], dt, beat, ctx.tempo);
            }
        }
        let (mut a, mut b) = ([0f32; MOST], [0f32; MOST]);
        let mut any = false;
        let m = Moment { fast: self.rate * over as f32, len, dt, ctx, data: &self.data };
        let macros = at.defs.len() + C::MACRO1 as usize;
        for (i, (q, voice)) in self.voices.iter_mut().enumerate() {
            if !q.note.on {
                continue;
            }
            any = true;
            let ch = q.note.ch as usize & 15;
            let bend = self.bend[0] + if ch > 0 { self.bend[ch] } else { 0.0 };
            q.from[src::KEY] = (q.note.key as f32 - 60.0) / 48.0;
            q.from[src::WHEEL] = self.wheel;
            q.from[src::PRESS] = self.press[ch].max(self.press[0]);
            q.from[src::SLIDE] = self.slide[ch];
            q.from[src::BEND] = (bend / 12.0).clamp(-1.0, 1.0);
            q.from[src::PEDAL] = self.pedal;
            q.from[src::MACRO..src::MACRO + 4].copy_from_slice(&v.0[macros..macros + 4]);
            q.from[src::LANE] = self.arp.lane;
            q.from[src::LOUD] = q.loud;
            for (k, first) in at.envs.iter().enumerate() {
                q.from[at.env_from + k] = q.env[k].step(&env::Set::read(&q.x, *first), dt);
            }
            for (k, first) in at.lfos.iter().enumerate() {
                q.from[at.lfo_from + k] = if q.x[first + L::MODE as usize] < 0.5 {
                    self.free_now[k]
                } else {
                    q.lfo[k].step(&lfo::Set::read(&q.x, *first), &self.waves[k], dt, beat, ctx.tempo)
                };
            }
            // The place as it was moved a moment ago: the matrix can move it like everything else.
            let place = V::PLACE.map(|at| at.map(|i| q.x[i]));
            q.x.copy_from_slice(&v.0[..at.links]);
            if let Some(place) = place {
                V::blend(m.data, place, &mut q.x);
            }
            self.matrix.apply(&q.from, at.defs, &mut q.x);
            let note = &mut q.note;
            if note.slide != 0.0 {
                note.at += note.slide * dt;
                if (note.at - note.goal) * note.slide >= 0.0 {
                    note.at = note.goal;
                    note.slide = 0.0;
                }
            }
            q.pitch = note.at + bend + q.x[at.tune];
            q.hz = ctx.tuning.at(q.pitch);
            let own = voice.alive();
            q.goal = if own.is_some() { 1.0 } else { q.from[at.env_from] * mix(1.0, note.vel * note.vel, q.x[at.touch]) };
            voice.play(q, &m, &mut self.rng, &mut a[..len], &mut b[..len]);
            q.gain = q.goal;
            if voice.alive().map_or(!q.env[0].is_on() && q.gain <= 1e-5, |alive| !alive) {
                q.note.on = false;
                self.hands.slots.done(i);
            }
        }
        if any {
            V::finish(&mut self.voices, &m, &mut a[..len], &mut b[..len]);
        }
        for (c, (fast, slow)) in [(&mut a, &mut *l), (&mut b, &mut *r)].into_iter().enumerate() {
            match over {
                1 => slow.copy_from_slice(&fast[..len]),
                2 => self.down[c][0].down(&fast[..len], slow),
                _ => {
                    let mut half = [0f32; MOST / 2];
                    self.down[c][1].down(&fast[..len], &mut half[..len / 2]);
                    self.down[c][0].down(&half[..len / 2], slow);
                }
            }
        }
        // What all voices share moves with the newest note.
        let (newest, voice) = &self.voices[self.newest];
        self.x.copy_from_slice(&v.0[..at.links]);
        if let Some(at) = V::PLACE {
            V::blend(&self.data, at.map(|i| newest.x[i]), &mut self.x);
        }
        self.matrix.apply(&newest.from, at.defs, &mut self.x);
        V::after(&mut self.data, l, r, &self.x, ctx);
        let level = at.gain * db(self.x[at.level]);
        l.iter_mut().chain(r.iter_mut()).for_each(|y| *y *= level);
        self.chain.run(l, r, &self.x, at.chain, newest.hz, ctx);
        for (k, first) in at.lfos.iter().enumerate() {
            let free = self.x[first + L::MODE as usize] < 0.5;
            ctx.probe(
                show::TURN + k,
                if free {
                    self.free[k].turn
                } else if any {
                    newest.lfo[k].turn
                } else {
                    0.0
                },
            );
        }
        for k in 0..at.envs.len() {
            ctx.probe(show::ENV + k, if any { newest.env[k].value() } else { 0.0 });
        }
        ctx.probe(show::STEP, if self.arp.is_busy() { self.arp.shown as f32 } else { -1.0 });
        ctx.probe(show::BUSY, any as u8 as f32);
        voice.show(newest, &self.data, ctx, any);
        self.scope.run(l, r, ctx);
    }
}

impl<V: Voice> Engine for Synth<V> {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { .. } | Event::Off { .. } => {
                if V::hears(&mut self.data, e, &v.0) {
                    return;
                }
                if v.0[self.at.arp + A::ON as usize] > 0.5 {
                    self.arp.event(e, &arp::Set::read(&v.0, self.at.arp));
                } else {
                    self.note(e, v);
                }
            }
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 11, value, .. } => self.pedal = value,
            Event::Cc { cc: 64, value, .. } => {
                let done = self.hands.sustain(value > 0.5);
                self.end(done);
            }
            Event::Cc { cc: 66, value, .. } => {
                let done = self.hands.sostenuto(value > 0.5);
                self.end(done);
            }
            Event::Pressure { ch, value } => self.press[ch as usize & 15] = value,
            Event::KeyPressure { value, .. } => self.press[0] = value,
            Event::Timbre { ch, value } => self.slide[ch as usize & 15] = value,
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Panic => {
                for (b, _) in &mut self.voices {
                    b.note.on = false;
                    b.env.iter_mut().for_each(Env::kill);
                }
                self.hands.clear();
                self.arp.clear();
                self.chain.clear();
                V::clear(&mut self.data);
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let mut order = (self.at.order)(&v.0);
        V::order(&self.data, &mut order);
        ctx.order(order);
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen
            && self.waves.iter_mut().zip(self.at.waves).all(|(w, name)| w.load(&ctx.shared, name))
            && self.arp.load(&ctx.shared)
            && V::read(&mut self.data, &ctx.shared)
        {
            self.seen = changed;
        }
        self.matrix.read(v, self.at.defs, self.at.links, self.at.slots);
        // One silent voice after the other, or all of them before the sound starts.
        for _ in 0..if is_live() { 1 } else { self.voices.len() } {
            self.turn = (self.turn + 1) % self.voices.len();
            let (b, voice) = &mut self.voices[self.turn];
            if !b.note.on {
                voice.ready(&v.0);
            }
        }
        let n = io.l.len().min(SLICE);
        let set = arp::Set::read(&self.x, self.at.arp);
        let on = v.0[self.at.arp + A::ON as usize] > 0.5;
        if self.arp_was && !on {
            let mut notes = Notes::default();
            self.arp.stop(&mut notes);
            notes.iter().for_each(|e| self.note(e, v));
        }
        self.arp_was = on;
        let over = (self.at.over)(&v.0, self.rate);
        let per = ctx.beats_per_sample();
        let mut at = 0;
        while at < n {
            let beat = ctx.beat + at as f64 * per;
            let mut m = (n - at).min(MOST / over);
            if on {
                let mut notes = Notes::default();
                m = self.arp.next(&set, beat, per, ctx.playing, m, &mut notes);
                notes.iter().for_each(|e| self.note(e, v));
            }
            let mut notes = Notes::default();
            m = V::steps(&mut self.data, &self.x, ctx, Time { offset: at, beat, per }, m, &mut notes);
            notes.iter().for_each(|e| self.note(e, v));
            self.slice(&mut io.l[at..at + m], &mut io.r[at..at + m], v, ctx, beat, over);
            at += m;
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        V::take(&mut self.data, new)
    }
}

/// Copies the newest turns of the sound and its spectrum for the window.
pub struct Scope {
    analyser: Later<Analyser>,
    ring: [f32; 320],
    at: usize,
    open: bool,
    last: f32,
}

impl Scope {
    pub fn new(rate: f32) -> Self {
        Self { analyser: Later::new(move |_| Analyser::new(rate)), ring: [0.0; 320], at: 0, open: false, last: 0.0 }
    }

    pub fn run(&mut self, l: &[f32], r: &[f32], ctx: &Ctx) {
        self.analyser.show(ctx.watched());
        for (a, b) in l.iter().zip(r) {
            let y = 0.5 * (a + b);
            if let Some(a) = self.analyser.get()
                && a.push(y)
            {
                for (k, z) in a.bands.iter().enumerate() {
                    ctx.probe(show::SPECTRUM + k, *z);
                }
            }
            // It starts where the wave goes up, so that the picture stands still.
            if !self.open && self.last <= 0.0 && y > 0.0 {
                self.open = true;
                self.at = 0;
            }
            self.last = y;
            if self.open {
                self.ring[self.at] = y;
                self.at += 1;
                if self.at == self.ring.len() {
                    for (k, y) in self.ring.iter().enumerate() {
                        ctx.probe(show::SCOPE + k, *y);
                    }
                    self.open = false;
                }
            }
        }
    }
}

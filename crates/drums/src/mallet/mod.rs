//! Malletwright: two bodies that touch, struck with a mallet, blown on with noise or bowed.
//! The pair is solved exactly for every note, see [`couple`].

pub mod bodies;
pub mod couple;
mod face;
mod sounds;

use crate::parts::bank::{Bank, Bow, LANES};
use crate::parts::bus::Bus;
use crate::parts::grains::Blows;
use bodies::{MOST, NAMES, OWN, Partial};
use couple::{Alone, BOTH, Joined};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Slots, Spec, Unit, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, pan};

pub const NOISES: &[&str] = &["Low", "Band", "High"];
/// Voices, and the pieces of 32 samples in which one that is needed again falls silent.
const VOICES: usize = 12;
const KILL: u32 = 5;
const MIDDLE_C: f32 = 261.625_58;

params! { P {
    "First body" {
        A_KIND = Def::pick("a_kind", "Body", NAMES, 2),
        A_TUNE = Def::semi("a_tune", "Tuning", -36.0, 36.0, 0.0),
        A_FINE = Def::cents("a_fine", "Fine tuning", -100.0, 100.0, 0.0),
        A_DECAY = Def::secs("a_decay", "Decay", 0.02, 30.0, 1.6),
        A_KEYS = Def::pct("a_keys", "Shorter when higher", 0.6),
        A_SOFT = Def::pct("a_soft", "Softness", 0.35),
        A_STRETCH = Def::both("a_stretch", "Stretch", 0.0),
        A_HIT = Def::pct("a_hit", "Struck at", 0.8),
        A_HEAR = Def::pct("a_hear", "Heard at", 0.3),
        A_COUNT = Def::whole("a_count", "Partials", 1.0, 32.0, 20.0),
        A_DAMP = Def::secs("a_damp", "Damper", 0.01, 10.0, 0.25),
        A_FIX = Def::switch("a_fix", "Same on all keys", false)
    }
    "Second body" {
        B_KIND = Def::pick("b_kind", "Body", NAMES, 11),
        B_TUNE = Def::semi("b_tune", "Tuning", -36.0, 36.0, 0.0),
        B_FINE = Def::cents("b_fine", "Fine tuning", -100.0, 100.0, 0.0),
        B_DECAY = Def::secs("b_decay", "Decay", 0.02, 30.0, 0.7),
        B_KEYS = Def::pct("b_keys", "Shorter when higher", 0.6),
        B_SOFT = Def::pct("b_soft", "Softness", 0.35),
        B_STRETCH = Def::both("b_stretch", "Stretch", 0.0),
        B_HIT = Def::pct("b_hit", "Struck at", 0.5),
        B_HEAR = Def::pct("b_hear", "Heard at", 0.2),
        B_COUNT = Def::whole("b_count", "Partials", 1.0, 32.0, 16.0),
        B_DAMP = Def::secs("b_damp", "Damper", 0.01, 10.0, 0.25),
        B_FIX = Def::switch("b_fix", "Same on all keys", false)
    }
    "Together" {
        COUPLE = Def::pct("couple", "Coupling", 0.35),
        A_TOUCH = Def::pct("a_touch", "First touched at", 0.9),
        B_TOUCH = Def::pct("b_touch", "Second touched at", 0.9),
        WEIGHT = Def::both("weight", "Weight", 0.0),
        SHARE = Def::both("share", "Struck body", -1.0),
        BLEND = Def::both("blend", "Heard body", -0.2),
        SPREAD = Def::pct("spread", "Spread", 0.4)
    }
    "Mallet" {
        MALLET = Def::db("mallet", "Mallet", -48.0, 12.0, 0.0),
        HARD = Def::pct("hard", "Hardness", 0.45),
        HARD_VEL = Def::pct("hard_vel", "Harder when loud", 0.4),
        HARD_KEY = Def::both("hard_key", "Harder when high", 0.3),
        SCRATCH = Def::pct("scratch", "Roughness", 0.1),
        KNOCK = Def::pct("knock", "Knock", 0.15),
        BOUNCE = Def::pct("bounce", "Bounce", 0.0),
        ROLL = Def::num("roll", "Roll", 0.0, 25.0, 0.0, Unit::Hz),
        ROLL_SOFT = Def::pct("roll_soft", "Roll level", 0.6)
    }
    "Air" {
        AIR = Def::db("air", "Air", -48.0, 12.0, -48.0),
        AIR_KIND = Def::pick("air_kind", "Air filter", NOISES, 0),
        AIR_CUT = Def::hz("air_cut", "Air cutoff", 40.0, 16_000.0, 2500.0),
        AIR_PEAK = Def::pct("air_peak", "Air resonance", 0.1),
        AIR_KEY = Def::pct("air_key", "Air follows keys", 0.5),
        GRAINS = Def::pct("grains", "Density", 1.0),
        AIR_ATTACK = Def::secs("air_attack", "Air attack", 0.001, 4.0, 0.02),
        AIR_DECAY = Def::secs("air_decay", "Air decay", 0.01, 10.0, 0.5),
        AIR_SUSTAIN = Def::pct("air_sustain", "Air sustain", 0.7),
        AIR_RELEASE = Def::secs("air_release", "Air release", 0.01, 5.0, 0.2)
    }
    "Bow" {
        BOW = Def::pct("bow", "Bow pressure", 0.0),
        BOW_LEVEL = Def::db("bow_level", "Bow speed", -36.0, 12.0, 0.0),
        BOW_ATTACK = Def::secs("bow_attack", "Bow attack", 0.005, 3.0, 0.15),
        BOW_ROUGH = Def::pct("bow_rough", "Hair", 0.2)
    }
    "Playing" {
        OCTAVE = Def::whole("oct", "Octave", -3.0, 3.0, 0.0),
        MODE = Def::pick("mode", "Notes", &["Chords", "One at a time"], 0),
        SLIDE = Def::secs("slide", "Slide", 0.0, 1.0, 0.0),
        TENSION = Def::pct("tension", "Tension", 0.0),
        WOBBLE = Def::pct("wobble", "Vibrato", 0.0),
        WOBBLE_RATE = Def::num("wobble_rate", "Vibrato rate", 0.2, 12.0, 5.5, Unit::Hz),
        FAN = Def::pct("fan", "Motor", 0.0),
        FAN_RATE = Def::num("fan_rate", "Motor rate", 0.2, 12.0, 4.0, Unit::Hz),
        TOUCH = Def::pct("touch", "Touch", 0.7),
        LEVEL = Def::db("level", "Output", -24.0, 24.0, 0.0)
    }
} }

/// How many knobs a body has: those of the second lie that far behind those of the first.
pub const PER_BODY: usize = P::B_KIND as usize - P::A_KIND as usize;

pub const SPEC: Spec = Spec {
    name: "Malletwright",
    id: "malletwright",
    tagline: "Two bodies that touch, struck, blown or bowed",
    size: (1120.0, 680.0),
    theme: Theme::new(0x14457a, 0x1a528f, 0xf2f7ff, 0xffd166)
        .second(0xffb38a)
        .dim(0xa9c6e6)
        .line(0x5f8fc4)
        .glass(0x0f3b6d)
        .knob(Knob::Sketch, 0x1a528f)
        .surface(Surface::Grid)
        .faces(Face::Mono, Face::Typewriter)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Mallet::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Everything that decides on the partials of a note.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    body: [[f32; PER_BODY]; 2],
    couple: f32,
    touch: [f32; 2],
    weight: f32,
    share: f32,
    blend: f32,
    spread: f32,
}

impl Shape {
    pub fn of(v: &dyn Fn(usize) -> f32) -> Self {
        let body = |b: usize| std::array::from_fn(|k| v(P::A_KIND as usize + b * PER_BODY + k));
        Self {
            body: [body(0), body(1)],
            couple: v(P::COUPLE as usize),
            touch: [v(P::A_TOUCH as usize), v(P::B_TOUCH as usize)],
            weight: v(P::WEIGHT as usize),
            share: v(P::SHARE as usize),
            blend: v(P::BLEND as usize),
            spread: v(P::SPREAD as usize),
        }
    }

    /// Partials of one body for a note of `hz`.
    pub fn partials(&self, b: usize, own: &[f32], out: &mut [Partial; MOST]) -> usize {
        let k = |p: P| self.body[b][p as usize - P::A_KIND as usize];
        let n = bodies::fill(k(P::A_KIND) as usize, k(P::A_STRETCH), [k(P::A_HIT), k(P::A_HEAR), self.touch[b]], own, out);
        n.min(k(P::A_COUNT) as usize).max(1)
    }

    /// The pair, for a note of `hz`.
    pub fn solve(&self, hz: f32, rate: f32, own: &[f32], out: &mut [Joined; BOTH]) -> usize {
        let mut all = [Alone::default(); BOTH];
        let mut n = 0;
        let mut root = (0, f32::MAX);
        let mut note = hz;
        let hard = (self.couple * self.couple * 2.2).min(2.2);
        for b in 0..2 {
            let k = |p: P| self.body[b][p as usize - P::A_KIND as usize];
            let hz = (if k(P::A_FIX) > 0.5 { MIDDLE_C } else { hz }) * ((k(P::A_TUNE) + k(P::A_FINE) / 100.0) / 12.0).exp2();
            if b == 0 {
                note = hz;
            }
            let mut list = [Partial::default(); MOST];
            let count = self.partials(b, own, &mut list);
            // How much faster the high partials die: hardly in metal, at once in felt.
            let soft = 10f32.powf(-4.2 + 4.6 * k(P::A_SOFT));
            let long = k(P::A_DECAY) * (MIDDLE_C / hz).powf(k(P::A_KEYS));
            let turn = std::f32::consts::FRAC_PI_4 * (1.0 + if b == 0 { self.share } else { self.share });
            let hit = if b == 0 { turn.cos() } else { turn.sin() };
            let turn = std::f32::consts::FRAC_PI_4 * (1.0 + self.blend);
            let level = if b == 0 { turn.cos() } else { turn.sin() };
            let heavy = (if b == 0 { self.weight } else { -self.weight } * 1.5).exp2();
            for (i, p) in list[..count].iter().enumerate() {
                let freq = hz * p.ratio;
                if freq > (rate * 0.44).min(17_000.0) || freq < 8.0 {
                    continue;
                }
                let r = p.ratio.max(1.0);
                let t60 = 1.0 / (p.air * (1.0 + soft * (r * r - 1.0)) / long.max(0.004) + 1.2 * (freq / 11_000.0).powi(2));
                let side = if b == 0 { -0.55 } else { 0.55 };
                let (l, r) = pan(self.spread * (side + if i == 0 { 0.0 } else { 0.45 * (1.0 - 2.0 * crate::parts::dice(i as u32, 3, 7)) }));
                // Contacts share the sign of the spring: what pulls one pushes the other.
                all[n] = Alone {
                    freq,
                    t60,
                    touch: p.touch * heavy * if b == 0 { 1.0 } else { -1.0 },
                    hit: p.hit * hit,
                    left: p.hear * level * l,
                    right: p.hear * level * r,
                    second: b == 1,
                };
                if b == 0 && (p.ratio - 1.0).abs() < root.1 {
                    root = (n, (p.ratio - 1.0).abs());
                }
                n += 1;
            }
        }
        if n == 0 {
            return 0;
        }
        let own_place = all[root.0].freq;
        let n = couple::join(&mut all[..n], root.0, hard * note * note, out);
        // The spring pulls the pitch up; the partial that carries the note goes back to it.
        let near = out[..n].iter().max_by(|a, b| a.root.total_cmp(&b.root)).map_or(own_place, |o| o.freq);
        let back = (own_place / near.max(1.0)).clamp(0.2, 1.05);
        out[..n].iter_mut().for_each(|o| o.freq *= back);
        n
    }
}

/// How a body takes the bow.
#[derive(Clone, Copy, Default)]
struct Held {
    /// The partial that carries the note, its share of the grip and its loss in a sample.
    freq: f32,
    first: f32,
    loss: f32,
    /// 1 for a string, whose partials are whole multiples, 0 for a bar or a bowl.
    series: f32,
}

struct Note {
    alive: bool,
    held: bool,
    key: u8,
    vel: f32,
    hz: f32,
    bank: Bank,
    shape: Option<Shape>,
    n: usize,
    t60: [f32; BOTH],
    freq: [f32; BOTH],
    grip: [[f32; LANES]; BOTH / LANES],
    /// How strongly noise has to blow for the usual level, and how fast the bow has to be.
    air: f32,
    speed: f32,
    blows: Blows,
    len: f32,
    air_env: f32,
    air_down: bool,
    filter: Svf,
    bow_env: f32,
    /// What the bow has to know about the body: see [`Note::tune`].
    held_by: Held,
    slide: f32,
    knock: Pole,
    roll: f32,
    damped: bool,
    /// Pieces until it is silent, and what comes then.
    kill: u32,
    next: Option<(u8, f32)>,
}

struct Mallet {
    rate: f32,
    notes: Vec<Note>,
    slots: Slots,
    rng: Rng,
    own: Vec<f32>,
    own_seen: u32,
    bend: f32,
    last: f32,
    newest: usize,
    fresh: f32,
    turn: usize,
    wobble: f32,
    fan: f32,
    bus: Bus,
}

/// Loss per sample for -60 dB in some seconds.
fn fall(seconds: f32, rate: f32) -> f32 {
    (-6.907_755 / (seconds.max(1e-4) * rate)).exp()
}

/// Seconds for which a mallet touches.
fn contact(hard: f32) -> f32 {
    0.009 * (-4.9 * hard.clamp(0.0, 1.15)).exp()
}

impl Note {
    fn new(rate: f32) -> Self {
        Self {
            alive: false,
            held: false,
            key: 60,
            vel: 0.0,
            hz: 261.6,
            bank: Bank::new(BOTH, rate),
            shape: None,
            n: 0,
            t60: [0.0; BOTH],
            freq: [0.0; BOTH],
            grip: [[0.0; LANES]; BOTH / LANES],
            air: 0.0,
            speed: 0.0,
            blows: Blows::default(),
            len: 0.001,
            air_env: 0.0,
            air_down: false,
            filter: Svf::default(),
            bow_env: 0.0,
            held_by: Held::default(),
            slide: 0.0,
            knock: Pole::default(),
            roll: 0.0,
            damped: false,
            kill: 0,
            next: None,
        }
    }

    /// Tunes the bank to a shape. Every note is brought to about the same loudness.
    fn tune(&mut self, s: &Shape, own: &[f32], v: &Values, rate: f32) {
        let mut out = [Joined::default(); BOTH];
        self.n = s.solve(self.hz, rate, own, &mut out);
        self.shape = Some(*s);
        let (mut struck, mut blown, mut grip, mut heard) = (1e-9f32, 1e-9f32, 1e-9f32, 1e-9f32);
        let cut = v[P::AIR_CUT] * (self.hz / MIDDLE_C).powf(v[P::AIR_KEY]);
        for o in &out[..self.n] {
            let size = o.hit * o.hit * (o.left * o.left + o.right * o.right);
            struck += size / (1.0 + (o.freq * self.len * 1.2).powi(4));
            let x = (o.freq / cut).powi(2);
            let pass = match v.pick(P::AIR_KIND) {
                0 => 1.0 / (1.0 + x * x),
                1 => x / (1.0 + x * x),
                _ => x * x / (1.0 + x * x),
            };
            blown += size * o.t60 * pass;
        }
        let norm = 0.42 / struck.sqrt().max(0.02);
        let low = 1.3 * out[..self.n].iter().max_by(|a, b| a.root.total_cmp(&b.root)).map_or(self.hz, |o| o.freq);
        for i in 0..BOTH {
            let o = out[i];
            let on = i < self.n;
            self.t60[i] = if on { o.t60 } else { 0.0 };
            self.freq[i] = if on { o.freq } else { 0.0 };
            // A bow is wide and holds the slow partials best.
            let g = if on { o.hit.signum() * o.hit.abs().sqrt() / (1.0 + (o.freq / low).powi(2)) } else { 0.0 };
            self.grip[i / LANES][i % LANES] = g;
            grip += g * g;
            if on {
                self.bank.set(i, o.freq, o.t60);
                self.bank.drive(i, o.hit);
                self.bank.gain(i, o.left * norm, o.right * norm);
            }
        }
        self.bank.cut(self.n);
        // On a string a corner runs round and frees itself from the bow in every period, however
        // firmly it is held. A bar or a bowl swings in one shape: a firm bow would hold it still
        // and it would sound somewhere between its partials.
        let note = low / 1.3;
        let (mut first, mut next, mut whole, mut loss) = (0f32, 0f32, 0f32, 1f32);
        for i in 0..self.n {
            let share = self.grip[i / LANES][i % LANES].powi(2) / grip;
            let ratio = self.freq[i] / note;
            let near = ratio.round().max(1.0);
            if (ratio / near - 1.0).abs() < 0.015 {
                whole += share;
                if near == 1.0 {
                    first += share;
                    loss = loss.min(6.907_755 / (self.t60[i].max(1e-3) * rate));
                } else if near < 4.0 {
                    next += share;
                }
            }
        }
        let series = ((whole - 0.6) / 0.3).clamp(0.0, 1.0) * ((next / first.max(0.05) - 0.03) / 0.03).clamp(0.0, 1.0);
        // Its hair is wide, too, and finds the finer shapes of a bar moving both ways at once.
        (grip, first) = (1e-9, 0.0);
        for i in 0..self.n {
            let g = &mut self.grip[i / LANES][i % LANES];
            *g *= wright_dsp::mix(1.0 / (1.0 + (self.freq[i] / low).powi(2)), 1.0, series);
            let o = &out[i];
            grip += *g * *g;
            heard += *g * *g * (o.left * o.left + o.right * o.right);
            if (self.freq[i] / note - 1.0).abs() < 0.03 {
                first += *g * *g;
            }
        }
        let first = (first / grip).max(0.05);
        self.held_by = Held { freq: note, first, loss, series };
        self.damped = false;
        self.air = 0.09 / (norm * (blown * rate / 13.8).sqrt().max(1e-4));
        // At the contact the body moves about as fast as the bow.
        self.speed = 0.16 * grip / (norm * heard.sqrt());
        let one = 1.0 / grip.sqrt();
        self.grip.iter_mut().flatten().for_each(|g| *g *= one);
        self.speed *= one;
    }

    /// How fast the body moves where the bow is.
    fn along(&self) -> f32 {
        let one = |i: usize| {
            let g = self.grip[i / LANES][i % LANES];
            if g.abs() > 0.1 { (g * self.bank.level(i)).powi(2) } else { 0.0 }
        };
        (0..self.n).map(one).sum::<f32>().sqrt()
    }

    fn strike(&mut self, level: f32, wait: f32, bounce: f32, rate: f32, rng: &mut Rng) {
        self.blows.add(wait, self.len * rate, level);
        if bounce > 0.01 {
            let (mut at, mut gap, mut level) = (wait, (0.03 + 0.15 * bounce) * rate, level);
            for _ in 0..(1.0 + 5.0 * bounce) as usize {
                at += gap * (1.0 + 0.06 * rng.both());
                gap *= 0.5 + 0.3 * bounce;
                level *= 0.42 + 0.35 * bounce;
                self.blows.add(at, self.len * 1.2 * rate, level);
            }
        }
    }
}

impl Mallet {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        // Calculated here, so that the first note does not have to wait for it.
        crate::parts::head::shapes();
        Self {
            rate,
            notes: (0..VOICES).map(|_| Note::new(rate)).collect(),
            slots: Slots::new(VOICES),
            rng: Rng::new(77),
            own: bodies::drawing(),
            own_seen: u32::MAX,
            bend: 0.0,
            last: 0.0,
            newest: 0,
            fresh: 0.0,
            turn: 0,
            wobble: 0.0,
            fan: 0.0,
            bus: Bus::default(),
        }
    }

    fn begin(&mut self, i: usize, key: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let k = (key as i32 + 12 * v[P::OCTAVE] as i32).clamp(0, 127) as usize;
        let hz = ctx.tuning.hz[k];
        let rate = self.rate;
        let shape = Shape::of(&|p| v[p]);
        let n = &mut self.notes[i];
        let same = n.alive && n.key == key;
        if !same {
            n.bank.silence();
            n.blows.clear();
            n.air_env = 0.0;
            n.bow_env = 0.0;
        }
        n.hz = hz;
        let hard = v[P::HARD] + v[P::HARD_VEL] * 0.6 * (vel - 0.65) + v[P::HARD_KEY] * (key as f32 - 60.0) / 60.0;
        n.len = contact(hard);
        n.tune(&shape, &self.own, v, rate);
        n.alive = true;
        n.held = true;
        n.key = key;
        n.vel = vel;
        n.air_down = false;
        n.roll = 0.0;
        n.kill = 0;
        n.next = None;
        n.slide = if v[P::SLIDE] > 0.004 && self.last > 0.0 { 12.0 * (self.last / hz).log2() } else { 0.0 };
        self.last = hz;
        self.newest = i;
        self.fresh = 1.0;
        let force = wright_dsp::mix(1.0, vel.powf(1.6), v[P::TOUCH]);
        if v[P::MALLET] > -47.5 {
            n.strike(force * db(v[P::MALLET]), 0.0, v[P::BOUNCE], rate, &mut self.rng);
        }
    }
}

impl Engine for Mallet {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        let notes = &mut self.notes;
        match e {
            Event::On { key, ch, vel } => {
                let limit = if v.pick(P::MODE) == 1 { 1 } else { VOICES };
                let i = self.slots.on(key, ch, true, limit);
                let n = &mut notes[i];
                if n.alive && n.key != key && !n.bank.is_quiet() {
                    // Another note still rings here: a few milliseconds to fall silent.
                    n.kill = KILL;
                    n.next = Some((key, vel));
                } else {
                    self.begin(i, key, vel, v, ctx);
                }
            }
            Event::Off { key, ch, .. } => self.slots.off(key, ch, |i| {
                notes[i].held = false;
            }),
            Event::Cc { cc: 64, value, .. } => self.slots.set_sustain(value >= 0.5, |i| notes[i].held = false),
            Event::Cc { cc: 66, value, .. } => self.slots.set_sostenuto(value >= 0.5, |i| notes[i].held = false),
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic => {
                for (i, n) in notes.iter_mut().enumerate() {
                    n.bank.silence();
                    n.blows.clear();
                    n.alive = false;
                    n.next = None;
                    n.kill = 0;
                    self.slots.done(i);
                }
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let dt = n as f32 / rate;
        let seen = ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed);
        if seen != self.own_seen && ctx.shared.copy("own", &mut self.own) {
            self.own_seen = seen;
            if self.own.len() < 2 * OWN {
                self.own = bodies::drawing();
            }
            self.notes.iter_mut().for_each(|n| n.shape = None);
        }
        let shape = Shape::of(&|p| v[p]);
        // Knobs that are turned reach one sounding note after the other: solving takes time.
        self.turn = (self.turn + 1) % (4 * VOICES);
        if self.turn % 4 == 0 {
            let i = self.turn / 4;
            if self.notes[i].alive && self.notes[i].kill == 0 && self.notes[i].shape != Some(shape) {
                self.notes[i].tune(&shape, &self.own, v, rate);
            }
        }
        self.wobble = (self.wobble + v[P::WOBBLE_RATE] * dt).fract();
        let wobble = v[P::WOBBLE] * 0.5 * sine(self.wobble);
        let slide = (-4.0 * dt / v[P::SLIDE].max(0.002)).exp();
        let air = if v[P::AIR] > -47.5 { db(v[P::AIR]) } else { 0.0 };
        let grains = v[P::GRAINS];
        // From a drop now and then to a steady stream.
        let chance = if grains > 0.985 { 1.0 } else { 8.0 * 2000f32.powf(grains) / rate };
        let kind = v.pick(P::AIR_KIND);
        let up = 1.0 / (v[P::AIR_ATTACK] * rate);
        let down = fall(v[P::AIR_DECAY], rate);
        let gone = fall(v[P::AIR_RELEASE], rate);
        let sustain = v[P::AIR_SUSTAIN];
        let bow = v[P::BOW];
        let bow_up = 1.0 - (-3.0 * dt / v[P::BOW_ATTACK]).exp();
        let knock = v[P::KNOCK];
        let scratch = v[P::SCRATCH];
        let roll = v[P::ROLL];
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..VOICES {
            if !self.notes[i].alive {
                continue;
            }
            if self.notes[i].kill == 0
                && let Some((key, vel)) = self.notes[i].next.take()
            {
                self.notes[i].alive = false;
                self.begin(i, key, vel, v, ctx);
                if !self.slots.get(i).down {
                    self.notes[i].held = false;
                }
            }
            let note = &mut self.notes[i];
            let mut hold = 1.0;
            if note.kill > 0 {
                note.kill -= 1;
                hold = fall(KILL as f32 * SLICE as f32 / rate, rate);
            }
            // The damper comes down when the key goes up.
            if !note.held && !note.damped && note.kill == 0 {
                note.damped = true;
                let damp = [v[P::A_DAMP], v[P::B_DAMP]];
                let t60 = note.t60;
                if damp[0].min(damp[1]) < 9.9 {
                    let damp = damp[0].min(damp[1]);
                    note.bank.fade(|k| 1.0 / (1.0 / t60[k].max(1e-4) + 1.0 / damp));
                }
            }
            if note.held && note.damped {
                note.damped = false;
                let t60 = note.t60;
                note.bank.fade(|k| t60[k]);
            }
            if note.held && roll > 0.3 {
                note.roll += dt * roll;
                if note.roll >= 1.0 {
                    note.roll -= 1.0;
                    let level = v[P::ROLL_SOFT]
                        * (0.8 + 0.4 * self.rng.unit())
                        * wright_dsp::mix(1.0, note.vel.powf(1.6), v[P::TOUCH])
                        * db(v[P::MALLET]);
                    let wait = self.rng.unit() * 0.08 / roll * rate;
                    note.strike(level, wait, 0.0, rate, &mut self.rng);
                }
            }
            let mut force = [0f32; SLICE];
            let mut busy = note.blows.fill(&mut force[..n]);
            if busy {
                if scratch > 0.005 {
                    force[..n].iter_mut().for_each(|x| *x *= 1.0 + 5.0 * scratch * self.rng.both());
                }
                if knock > 0.003 {
                    let k = corner(180.0, rate);
                    for t in 0..n {
                        // The mallet itself, so short that it has no pitch.
                        let x = note.knock.high(force[t], k) * knock * knock * (note.len * rate).sqrt() * 0.35;
                        l[t] += x;
                        r[t] += x;
                    }
                }
            }
            if air > 0.0 && (note.held || note.air_env > 1e-4) {
                busy = true;
                let cut = (v[P::AIR_CUT] * (note.hz / MIDDLE_C).powf(v[P::AIR_KEY])).clamp(30.0, rate * 0.42);
                let tune = Tune::new(cut, v[P::AIR_PEAK] * 0.95, rate);
                let level = air * note.air * wright_dsp::mix(1.0, note.vel.powf(1.3), v[P::TOUCH]);
                for x in &mut force[..n] {
                    if !note.held {
                        note.air_env *= gone;
                    } else if !note.air_down {
                        note.air_env += up;
                        if note.air_env >= 1.0 {
                            note.air_env = 1.0;
                            note.air_down = true;
                        }
                    } else {
                        note.air_env = sustain + (note.air_env - sustain) * down;
                    }
                    let noise = if chance >= 1.0 {
                        self.rng.both() * 1.73
                    } else if self.rng.unit() < chance {
                        // Fewer grains have to be stronger.
                        self.rng.both() * 1.73 / chance.sqrt()
                    } else {
                        0.0
                    };
                    let o = note.filter.tick(noise, &tune);
                    *x += [o.low, o.band, o.high][kind.min(2)] * note.air_env * level;
                }
                note.filter.settle();
            }
            note.slide *= slide;
            let swing = if v[P::TENSION] > 0.003 {
                let s = note.bank.swing();
                1.0 + 0.16 * v[P::TENSION] * v[P::TENSION] * s / (0.4 + s)
            } else {
                1.0
            };
            let bend = ((self.bend + note.slide + wobble) / 12.0).exp2() * swing;
            let target = if note.held && bow > 0.003 { 1.0 } else { 0.0 };
            note.bow_env += (target - note.bow_env) * if target > 0.0 { bow_up } else { 0.35 };
            let force = busy.then_some(&force[..n]);
            if note.bow_env > 0.01 {
                let mut rough = [0f32; SLICE];
                let amount = v[P::BOW_ROUGH] * v[P::BOW_ROUGH] * 0.8;
                rough[..n].iter_mut().for_each(|x| *x = amount * self.rng.both());
                let used = note.n.div_ceil(LANES);
                let firm = (0.004 + 0.05 * bow * bow) * (note.hz / 220.0).clamp(0.25, 2.0) * 48_000.0 / rate;
                // Just enough to make up for what the body loses, and far less than would stop it
                // within a period.
                let h = note.held_by;
                let turn = std::f32::consts::TAU * h.freq / rate;
                let light = ((turn * (0.06 + 0.20 * bow * bow)).max((47.0 * h.loss).min(turn)) / (4.663 * h.first)).min(firm);
                let speed = note.speed * db(v[P::BOW_LEVEL]) * wright_dsp::mix(1.0, 0.35 + 0.65 * note.vel, v[P::TOUCH]) * note.bow_env;
                // A player bites to get it going, and lets go as soon as it swings along.
                let going = if h.series < 1.0 { ((note.along() / speed.max(1e-6) - 0.3) / 0.4).clamp(0.0, 1.0) } else { 0.0 };
                let press = wright_dsp::mix(firm, light, going * (1.0 - h.series)) * note.bow_env.min(1.0);
                note.bank.bow(&Bow { grip: &note.grip[..used], press, speed, rough: &rough }, force, bend, hold, &mut l[..n], &mut r[..n]);
            } else {
                note.bank.process(force, bend, hold, &mut l[..n], &mut r[..n]);
            }
            if note.next.is_none()
                && note.bank.is_quiet()
                && !note.blows.busy
                && note.bow_env < 0.01
                && target == 0.0
                && (air == 0.0 || (!note.held && note.air_env < 1e-4))
                && !(note.held && roll > 0.3)
            {
                note.alive = false;
                self.slots.done(i);
            }
        }
        // A fan in the tubes opens and closes them.
        self.fan = (self.fan + v[P::FAN_RATE] * dt).fract();
        let fan = v[P::FAN];
        for t in 0..n {
            let g = if fan > 0.002 {
                1.0 - fan * (0.5 + 0.5 * sine(self.fan + (t as f32 - n as f32) / rate * v[P::FAN_RATE])) * 0.8
            } else {
                1.0
            };
            io.l[t] = l[t] * g;
            io.r[t] = r[t] * g;
        }
        self.bus.process(io.l, io.r, 0.0, 0.0, v[P::LEVEL], rate);

        self.fresh *= (-6.0 * dt).exp();
        ctx.probe(1, self.fresh);
        let note = &self.notes[self.newest];
        ctx.probe(0, if note.alive { note.hz } else { 0.0 });
        ctx.probe(2, note.bow_env);
        ctx.probe(3, note.air_env * air.min(1.0));
        ctx.probe(4, self.notes.iter().filter(|n| n.alive).count() as f32);
        if self.turn % 8 == 0 {
            for k in 0..BOTH {
                ctx.probe(100 + k, if note.alive && k < note.n { note.bank.level(k) } else { 0.0 });
            }
        }
    }
}

//! Beatwright: a drum machine. Sixteen pads that make their sound themselves and a step machine
//! that follows the host.

mod beats;
mod face;
mod sounds;
pub mod steps;
pub mod voice;

use crate::parts::bus::Bus;
use crate::parts::clock::{Clock, RUN, Sent};
use std::sync::Arc;
use steps::{PADS, Steps};
use voice::{MODELS, Voice};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::clip::{KneeClip, SoftClip};
use wright_dsp::delay::Line;
use wright_dsp::osc::sine;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Reach;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan};

pub const ECHOES: &[&str] = &["1/32", "1/16", "1/8 T", "1/8", "3/16", "1/4", "3/8", "1/2"];
const ECHO: [f32; 8] = [0.125, 0.25, 1.0 / 3.0, 0.5, 0.75, 1.0, 1.5, 2.0];
pub const PAD_NAMES: &[&str] = &[
    "Pad 1", "Pad 2", "Pad 3", "Pad 4", "Pad 5", "Pad 6", "Pad 7", "Pad 8", "Pad 9", "Pad 10", "Pad 11", "Pad 12", "Pad 13", "Pad 14",
    "Pad 15", "Pad 16",
];

params! { P {
    "Steps" {
        RUNS = Def::pick("runs", "Play", RUN, 1),
        PATTERN = Def::pick("pattern", "Pattern", &steps::LETTERS, 0),
        ORDER = Def::pick("order", "Order", steps::ORDERS, 0),
        CHAIN = Def::whole("chain", "Chain length", 1.0, 8.0, 2.0),
        WHEN = Def::pick("when", "Change pattern", steps::WHEN, 2),
        RATE = Def::pick("rate", "Step", steps::RATES, 2),
        SWING = Def::num("swing", "Swing", 0.5, 0.75, 0.5, Unit::Percent),
        ACCENT = Def::pct("accent", "Accent", 0.6),
        HUMAN = Def::pct("human", "Looseness", 0.0),
        SAME = Def::switch("same", "Same chances each time", false),
        FILL = Def::switch("fill", "Fill now", false),
        FILL_EVERY = Def::pick("fill_every", "Fill every", &["Never", "2 bars", "4 bars", "8 bars", "16 bars"], 2),
        SENDS = Def::switch("sends", "Send the notes", true),
        WRITE = Def::switch("write", "Write what I play", false).personal()
    }
    "Kit" {
        TUNE_ALL = Def::semi("tune_all", "Tuning of all", -12.0, 12.0, 0.0),
        DECAY_ALL = Def::both("decay_all", "Length of all", 0.0),
        MORPH = Def::pct("morph", "Second kit", 0.0),
        DRIFT = Def::pct("drift", "Drift", 0.1),
        KEYS = Def::pick("keys", "Keys play", &["All pads", "One pad in tune"], 0),
        PLAYED = Def::pick("played", "Pad in tune", PAD_NAMES, 0)
    }
    "Echo" {
        ECHO_TIME = Def::pick("echo_time", "Echo time", ECHOES, 4),
        ECHO_BACK = Def::pct("echo_back", "Echo feedback", 0.4),
        ECHO_TONE = Def::hz("echo_tone", "Echo tone", 300.0, 12_000.0, 3500.0),
        ECHO_WIDE = Def::pct("echo_wide", "Echo width", 0.7),
        ECHO_LEVEL = Def::db("echo_level", "Echo level", -36.0, 6.0, -6.0)
    }
    "Room" {
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.35),
        ROOM_DECAY = Def::secs("room_decay", "Room decay", 0.1, 8.0, 0.9),
        ROOM_TONE = Def::hz("room_tone", "Room tone", 800.0, 14_000.0, 6500.0),
        ROOM_LEVEL = Def::db("room_level", "Room level", -36.0, 6.0, -6.0)
    }
    "Whole machine" {
        DUCK = Def::pct("duck", "Duck", 0.0),
        DUCK_TIME = Def::secs("duck_time", "Duck time", 0.04, 0.8, 0.18),
        DUCK_BY = Def::pick("duck_by", "Duck by", PAD_NAMES, 0),
        PRESS = Def::pct("press", "Press together", 0.2),
        HEAT = Def::pct("heat", "Heat", 0.1),
        KIT_LEVEL = Def::db("kit_level", "Kit", -24.0, 24.0, 0.0)
    }
} }

/// What can be set for each pad.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum K {
    MODEL,
    TUNE,
    DECAY,
    PUNCH,
    COLOR,
    NOISE,
    BEND,
    FADE,
    FILTER,
    CUT,
    PEAK,
    DRIVE,
    KIND,
    LEVEL,
    PAN,
    ECHO,
    ROOM,
    CHOKE,
    FEEL,
    MUTE,
    SOLO,
    NOTE,
}
pub const KNOBS: usize = 22;
pub const FILTERS: &[&str] = &["Off", "Low", "High", "Band"];
pub const DRIVES: &[&str] = &["Soft", "Hard", "Fold", "Crush"];
pub const CHOKES: &[&str] = &["None", "1", "2", "3", "4"];
/// Name of the second kit in the saved sound: all settings of all pads.
pub const OTHER: &str = "kit";

macro_rules! pad {
    ($id:literal, $name:literal, $model:expr, $level:expr, $pan:expr, $choke:expr, $note:expr) => {
        [
            Def::pick(concat!($id, "_model"), "Model", voice::NAMES, $model).on_page($name),
            Def::semi(concat!($id, "_tune"), "Tuning", -36.0, 48.0, 0.0).on_page($name),
            Def::pct(concat!($id, "_decay"), "Decay", 0.4).on_page($name),
            Def::pct(concat!($id, "_punch"), "Punch", 0.4).on_page($name),
            Def::pct(concat!($id, "_color"), "Colour", 0.4).on_page($name),
            Def::pct(concat!($id, "_noise"), "Noise", 0.3).on_page($name),
            Def::pct(concat!($id, "_bend"), "Bend", 0.4).on_page($name),
            Def::pct(concat!($id, "_fade"), "Fade in", 0.0).on_page($name),
            Def::pick(concat!($id, "_filter"), "Filter", FILTERS, 0).on_page($name),
            Def::hz(concat!($id, "_cut"), "Cutoff", 30.0, 16_000.0, 2000.0).on_page($name),
            Def::pct(concat!($id, "_peak"), "Resonance", 0.2).on_page($name),
            Def::pct(concat!($id, "_drive"), "Drive", 0.0).on_page($name),
            Def::pick(concat!($id, "_kind"), "Drive kind", DRIVES, 0).on_page($name),
            Def::db(concat!($id, "_level"), "Level", -36.0, 12.0, $level).on_page($name),
            Def::both(concat!($id, "_pan"), "Left or right", $pan).on_page($name),
            Def::pct(concat!($id, "_echo"), "To the echo", 0.0).on_page($name),
            Def::pct(concat!($id, "_room"), "To the room", 0.0).on_page($name),
            Def::pick(concat!($id, "_choke"), "Choke group", CHOKES, $choke).on_page($name),
            Def::pct(concat!($id, "_feel"), "Touch", 0.7).on_page($name),
            Def::switch(concat!($id, "_mute"), "Mute", false).on_page($name),
            Def::switch(concat!($id, "_solo"), "Solo", false).on_page($name),
            Def::whole(concat!($id, "_note"), "Note sent", 0.0, 127.0, $note).on_page($name),
        ]
    };
}
const PAD_DEFS: [[Def; KNOBS]; PADS] = [
    pad!("a", "Pad 1", 0, 0.0, 0.0, 0, 36.0),
    pad!("b", "Pad 2", 6, -4.0, 0.2, 0, 37.0),
    pad!("c", "Pad 3", 4, -1.0, 0.0, 0, 38.0),
    pad!("d", "Pad 4", 5, -3.0, 0.0, 0, 39.0),
    pad!("e", "Pad 5", 3, -2.0, 0.0, 0, 40.0),
    pad!("f", "Pad 6", 7, -2.0, 0.35, 0, 41.0),
    pad!("g", "Pad 7", 8, -6.0, -0.15, 1, 42.0),
    pad!("h", "Pad 8", 13, -6.0, -0.3, 0, 43.0),
    pad!("i", "Pad 9", 12, -8.0, 0.3, 0, 44.0),
    pad!("j", "Pad 10", 7, -2.0, 0.1, 0, 45.0),
    pad!("k", "Pad 11", 8, -7.0, -0.15, 1, 46.0),
    pad!("l", "Pad 12", 18, -4.0, 0.0, 0, 47.0),
    pad!("m", "Pad 13", 7, -2.0, -0.25, 0, 48.0),
    pad!("n", "Pad 14", 10, -8.0, 0.25, 0, 49.0),
    pad!("o", "Pad 15", 11, -8.0, -0.2, 0, 50.0),
    pad!("p", "Pad 16", 10, -10.0, 0.4, 0, 51.0),
];

pub const OWN: usize = DEFS.len();
const TOTAL: usize = OWN + PADS * KNOBS;
const fn join() -> [Def; TOTAL] {
    let mut out = [DEFS[0]; TOTAL];
    let mut i = 0;
    while i < TOTAL {
        out[i] = if i < OWN { DEFS[i] } else { PAD_DEFS[(i - OWN) / KNOBS][(i - OWN) % KNOBS] };
        i += 1;
    }
    out
}
pub const ALL_DEFS: &[Def] = &join();

/// Number of a setting of a pad.
pub const fn pad(p: usize, k: K) -> usize {
    OWN + p * KNOBS + k as usize
}

pub const SPEC: Spec = Spec {
    name: "Beatwright",
    id: "beatwright",
    tagline: "A drum machine with sixteen pads that make their own sound, and steps with everything",
    size: (1200.0, 700.0),
    theme: Theme::new(0xb9b3a4, 0xcac4b5, 0x1d1b18, 0xe23d18)
        .second(0xf2a01c)
        .dim(0x575247)
        .line(0x8d8778)
        .glass(0x15161a)
        .knob(Knob::Pixel, 0xf1ebdc)
        .faces(Face::Pixel, Face::Pixel)
        .round(0.0),
    defs: ALL_DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Machine::new(rate, shared)),
    face: face::draw,
    sends: true,
    ..Spec::BASE
};

/// The pad that a key plays: 36 to 51 are the sixteen, all others repeat them.
pub fn pad_of(key: u8) -> usize {
    (key as usize + 12) % PADS
}

struct Pad {
    voices: [Voice; 2],
    turn: usize,
    filter: Svf,
    cut: f32,
    cut_shift: f32,
    pan_shift: f32,
    soft: SoftClip,
    knee: KneeClip,
    held: (f32, f32),
    dc: Pole,
    flash: f32,
    level: f32,
    gain: f32,
}

struct Machine {
    rate: f32,
    pads: Vec<Pad>,
    steps: Steps,
    clock: Clock,
    sent: Sent,
    rng: Rng,
    echo: Reach<[Line; 2]>,
    /// The longest echo, in samples.
    echo_most: f32,
    echo_time: f32,
    echo_tone: [Pole; 2],
    echo_low: [Pole; 2],
    space: Space,
    /// Samples that echo and room may still sound after the last pad has been taken off them.
    left: [f32; 2],
    /// Samples since anything was sent to the echo and to the room.
    quiet: u32,
    duck: f32,
    duck_smooth: f32,
    bus: Bus,
    other: [f32; PADS * KNOBS],
    has_other: bool,
    other_seen: u32,
    /// A pattern chosen by key, until the knob is turned.
    picked: Option<(usize, usize)>,
    fill_held: bool,
    taps: u32,
}

impl Machine {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let pads = (0..PADS as u32)
            .map(|k| Pad {
                voices: [Voice::new(rate, k * 2 + 1), Voice::new(rate, k * 2 + 2)],
                turn: 0,
                filter: Svf::default(),
                cut: 0.0,
                cut_shift: 0.0,
                pan_shift: 0.0,
                soft: SoftClip::default(),
                knee: KneeClip::default(),
                held: (0.0, 0.0),
                dc: Pole::default(),
                flash: 0.0,
                level: 0.0,
                gain: 1.0,
            })
            .collect();
        let longest = ((rate * 2.6) as usize + 8).next_power_of_two() - 8;
        Self {
            rate,
            pads,
            steps: Steps::new(),
            clock: Clock::default(),
            sent: Sent::default(),
            rng: Rng::new(4711),
            echo: Reach::new(longest),
            echo_most: longest as f32 - 1.0,
            echo_time: 0.0,
            echo_tone: Default::default(),
            echo_low: Default::default(),
            space: Space::new(rate),
            left: [0.0; 2],
            quiet: u32::MAX / 2,
            duck: 0.0,
            duck_smooth: 0.0,
            bus: Bus::default(),
            other: [0.0; PADS * KNOBS],
            has_other: false,
            other_seen: u32::MAX,
            picked: None,
            fill_held: false,
            taps: 0,
        }
    }

    /// A setting of a pad on its way from the first kit to the second.
    fn val(&self, v: &Values, p: usize, k: K) -> f32 {
        let a = v[pad(p, k)];
        let m = v[P::MORPH];
        if m <= 0.001 || !self.has_other {
            return a;
        }
        let b = self.other[p * KNOBS + k as usize];
        match k {
            K::MODEL | K::FILTER | K::KIND | K::CHOKE | K::MUTE | K::SOLO | K::NOTE => {
                if m < 0.5 {
                    a
                } else {
                    b
                }
            }
            K::CUT => a.max(20.0) * (b.max(20.0) / a.max(20.0)).powf(m),
            _ => mix(a, b, m),
        }
    }

    fn hit(&mut self, p: usize, vel: f32, accent: bool, pitch: f32, shift: [i8; 4], wait: usize, v: &Values) {
        let g = |k| self.val(v, p, k);
        let drift = v[P::DRIFT];
        let mut r = [0f32; 4];
        let mut rng = self.rng;
        r.iter_mut().for_each(|x| *x = rng.bell() * drift);
        let feel = g(K::FEEL);
        let set = voice::Set {
            model: (g(K::MODEL) as usize).min(MODELS.len() - 1),
            tune: g(K::TUNE) + v[P::TUNE_ALL] + pitch + r[0] * 0.35,
            decay: (g(K::DECAY) + v[P::DECAY_ALL] * 0.5 + shift[0] as f32 * 0.04 + r[1] * 0.05).clamp(0.0, 1.0),
            punch: (g(K::PUNCH) + if accent { 0.25 * v[P::ACCENT] } else { 0.0 }).min(1.0),
            colour: (g(K::COLOR) + shift[1] as f32 / 16.0 + r[2] * 0.08).clamp(0.0, 1.0),
            noise: g(K::NOISE),
            bend: g(K::BEND),
            fade: g(K::FADE),
            vel: mix(1.0, vel, feel),
        };
        let gain = mix(1.0, vel.powf(1.5), feel) * db(r[3] * 1.0);
        let choke = g(K::CHOKE);
        if choke > 0.5 {
            for q in 0..PADS {
                if q != p && self.val(v, q, K::CHOKE) == choke {
                    self.pads[q].voices.iter_mut().for_each(|o| o.stop(0.012));
                }
            }
        }
        self.rng = rng;
        let pad = &mut self.pads[p];
        pad.voices[pad.turn].stop(0.008);
        pad.turn ^= 1;
        pad.voices[pad.turn].start(&set, wait);
        pad.cut_shift = shift[2] as f32 * 0.25;
        pad.pan_shift = shift[3] as f32 / 16.0;
        pad.gain = gain;
        pad.flash = vel.max(0.3);
        if p == v.pick(P::DUCK_BY) {
            self.duck = 1.0;
        }
    }

    fn set(&self, v: &Values, ctx: &Ctx) -> steps::Set {
        steps::Set {
            pattern: self.picked.filter(|k| k.1 == v.pick(P::PATTERN)).map_or(v.pick(P::PATTERN), |k| k.0).min(steps::PATTERNS - 1),
            order: v.pick(P::ORDER),
            chain: v[P::CHAIN] as usize,
            step: steps::RATE[v.pick(P::RATE).min(4)],
            swing: v[P::SWING] as f64,
            accent: v[P::ACCENT],
            human: v[P::HUMAN],
            fill: v.on(P::FILL) || self.fill_held,
            fill_every: [0, 2, 4, 8, 16][v.pick(P::FILL_EVERY).min(4)],
            when: v.pick(P::WHEN),
            same: v.on(P::SAME),
            tempo: ctx.tempo,
        }
    }

    fn run(&mut self, v: &Values, ctx: &mut Ctx, n: usize) {
        let Some((from, to, jump)) = self.clock.turn(ctx, v.pick(P::RUNS), n) else {
            if self.steps.active {
                self.steps.active = false;
                self.sent.all_off(ctx);
            }
            ctx.probe(16, -1.0);
            return;
        };
        self.steps.active = true;
        let set = self.set(v, ctx);
        let mut hits = [steps::Hit::default(); 40];
        let count = self.steps.play(&set, from, to, jump, &mut hits);
        let per = ctx.beats_per_sample();
        let solo = (0..PADS).any(|p| self.val(v, p, K::SOLO) > 0.5);
        for h in &hits[..count] {
            let offset = (((h.beat - from) / per).max(0.0) as usize).min(n - 1);
            self.hit(h.pad, h.vel, h.accent, h.pitch, h.shift, offset, v);
            let heard = self.val(v, h.pad, K::MUTE) < 0.5 && (!solo || self.val(v, h.pad, K::SOLO) > 0.5);
            if v.on(P::SENDS) && heard {
                let key = (self.val(v, h.pad, K::NOTE) + h.pitch).clamp(0.0, 127.0) as u8;
                self.sent.on(ctx, key, h.vel, offset, (set.step / per * 0.5) as i64);
            }
        }
        let (pattern, place) = self.steps.place(&set, from);
        ctx.probe(16, place as f32);
        ctx.probe(17, pattern as f32);
    }
}

impl Engine for Machine {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                if v.pick(P::KEYS) == 1 {
                    let pitch = 12.0 * (ctx.tuning.hz[key as usize & 127] / wright_dsp::hz(60.0)).log2();
                    self.hit(v.pick(P::PLAYED).min(PADS - 1), vel, vel > 0.92, pitch, [0; 4], 0, v);
                    return;
                }
                match key {
                    24..=31 => {
                        self.picked = Some((key as usize - 24, v.pick(P::PATTERN)));
                        return;
                    }
                    32 => {
                        self.fill_held = true;
                        return;
                    }
                    _ => {}
                }
                let p = pad_of(key);
                self.hit(p, vel, vel > 0.92, 0.0, [0; 4], 0, v);
                if v.on(P::WRITE) && self.clock.running {
                    // The window writes it into the pattern: the sound must not wait for tables.
                    let set = self.set(v, ctx);
                    let (pattern, place) = self.steps.place(&set, self.clock.now());
                    let near = place.round();
                    let micro = if set.swing > 0.505 { 0.0 } else { ((place - near) * 16.0).round().clamp(-8.0, 7.0) };
                    let bits = p as u32
                        | (near as u64 % 64) as u32 * 16
                        | (micro as i32 + 8) as u32 * 1024
                        | ((vel * 127.0) as u32).clamp(1, 127) * 16_384
                        | pattern as u32 * 2_097_152;
                    ctx.probe(61 + (self.taps % 8) as usize, bits as f32);
                    self.taps = (self.taps + 1) % 4096;
                    ctx.probe(60, self.taps as f32);
                }
            }
            Event::Off { key: 32, .. } => self.fill_held = false,
            Event::Panic => {
                self.pads.iter_mut().for_each(|p| p.voices.iter_mut().for_each(|o| o.stop(0.004)));
                self.echo.clear();
                self.space.clear();
                self.sent.all_off(ctx);
                self.fill_held = false;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        self.steps.learn(&ctx.shared);
        let now = ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed);
        if now != self.other_seen {
            self.other.fill(0.0);
            if ctx.shared.copy(OTHER, &mut self.other) {
                self.other_seen = now;
                self.has_other = self.other.iter().any(|x| *x != 0.0);
            }
        }
        self.sent.pass(ctx, n);
        self.run(v, ctx, n);

        // How far everything but the pad that ducks is held down.
        let amount = v[P::DUCK];
        let mut down = [1f32; SLICE];
        if amount > 0.003 {
            let (fall, smooth) = ((-3.0 / (v[P::DUCK_TIME] * rate)).exp(), glide(0.0015, rate));
            for d in &mut down[..n] {
                self.duck *= fall;
                self.duck_smooth += (self.duck - self.duck_smooth) * smooth;
                *d = 1.0 - amount * self.duck_smooth.min(1.0).sqrt();
            }
        }
        let ducker = v.pick(P::DUCK_BY);
        let solo = (0..PADS).any(|p| self.val(v, p, K::SOLO) > 0.5);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let (mut el, mut er) = ([0f32; SLICE], [0f32; SLICE]);
        let (mut rl, mut rr) = ([0f32; SLICE], [0f32; SLICE]);
        let mut sent = false;
        for p in 0..PADS {
            let sounding = self.pads[p].voices.iter().any(|o| o.alive);
            self.pads[p].flash *= 1.0 - n as f32 / (rate * 0.16);
            if !sounding {
                self.pads[p].level *= 0.9;
                continue;
            }
            let g = |k| self.val(v, p, k);
            let (filter, cut, peak) = (g(K::FILTER) as usize, g(K::CUT), g(K::PEAK));
            let (drive, kind) = (g(K::DRIVE), g(K::KIND) as usize);
            let heard = g(K::MUTE) < 0.5 && (!solo || g(K::SOLO) > 0.5);
            let level = if heard { db(g(K::LEVEL)) * self.pads[p].gain } else { 0.0 };
            let (echo, room, side) = (g(K::ECHO), g(K::ROOM), g(K::PAN));
            let pad = &mut self.pads[p];
            let mut buf = [0f32; SLICE];
            let mut one = [0f32; SLICE];
            for o in &mut pad.voices {
                if o.process(&mut one[..n]) {
                    for t in 0..n {
                        buf[t] += one[t];
                    }
                }
            }
            if filter > 0 {
                let to = (cut * pad.cut_shift.exp2()).clamp(25.0, rate * 0.42);
                pad.cut = if pad.cut < 20.0 { to } else { pad.cut + (to - pad.cut) * 0.25 };
                let tune = Tune::new(pad.cut, peak * 0.94, rate);
                for x in &mut buf[..n] {
                    let o = pad.filter.tick(*x, &tune);
                    *x = match filter {
                        1 => o.low,
                        2 => o.high,
                        _ => o.band * 1.4,
                    };
                }
                pad.filter.settle();
            }
            if drive > 0.004 {
                let push = 1.0 + 26.0 * drive * drive;
                let calm = push.powf(-0.55);
                match kind {
                    0 => buf[..n].iter_mut().for_each(|x| *x = pad.soft.tick((*x * push) as f64, 1.0, 0.85) as f32 * calm),
                    1 => buf[..n].iter_mut().for_each(|x| *x = pad.knee.tick((*x * push) as f64, 0.8, 0.8, 0.08) as f32 * calm),
                    2 => buf[..n].iter_mut().for_each(|x| *x = sine(*x * (0.25 + 2.0 * drive)) * (1.0 - 0.3 * drive)),
                    _ => {
                        // Fewer steps in time and in loudness.
                        let hold = rate / 48_000.0 * (1.0 + 34.0 * drive * drive);
                        let grid = 2f32.powf(9.0 - 6.5 * drive);
                        for x in &mut buf[..n] {
                            pad.held.1 += 1.0;
                            if pad.held.1 >= hold {
                                pad.held.1 -= hold;
                                pad.held.0 = (*x * grid).round() / grid;
                            }
                            *x = pad.held.0;
                        }
                    }
                }
                let k = corner(15.0, rate);
                buf[..n].iter_mut().for_each(|x| *x = pad.dc.high(*x, k));
            }
            let (gl, gr) = pan((side + pad.pan_shift).clamp(-1.0, 1.0));
            let mut top = 0f32;
            for t in 0..n {
                let x = buf[t] * level * if p == ducker { 1.0 } else { down[t] };
                top = top.max(x.abs());
                l[t] += x * gl;
                r[t] += x * gr;
                el[t] += x * gl * echo;
                er[t] += x * gr * echo;
                rl[t] += x * gl * room;
                rr[t] += x * gr * room;
            }
            sent |= (echo > 0.002 || room > 0.002) && top > 1e-5;
            pad.level = top.max(pad.level * 0.95);
        }
        self.quiet = if sent { 0 } else { self.quiet.saturating_add(n as u32) };
        let back = v[P::ECHO_BACK] * 0.95;
        let time = (ECHO[v.pick(P::ECHO_TIME).min(7)] * 60.0 / ctx.tempo.max(20.0) * rate).min(self.echo_most);
        // How long the echoes and the room can still be heard.
        let tail = (v[P::ROOM_DECAY] * 1.2 + 0.5).max(time / rate * (1.0 + 7.0 / (1.0 - back).max(0.05))) * rate;
        // They hold memory only while a pad is on them, and until they have died away.
        let on = [K::ECHO, K::ROOM].map(|k| (0..PADS).any(|p| self.val(v, p, k) > 0.0));
        for (left, on) in self.left.iter_mut().zip(on) {
            *left = if on { tail } else { *left - n as f32 };
        }
        let rings = (self.quiet as f32) < tail;
        let [echoes, rooms] = self.left.map(|x| x > 0.0);
        if !echoes {
            self.echo.rest();
            self.echo_time = time;
        } else if let Some([left, right]) = self.echo.need(time.max(self.echo_time) as usize + 2)
            && rings
        {
            if (self.echo_time - time).abs() > rate * 0.5 || self.echo_time < 1.0 {
                self.echo_time = time;
            }
            let (tone, low) = (corner(v[P::ECHO_TONE], rate), corner(140.0, rate));
            let (wide, level) = (v[P::ECHO_WIDE], db(v[P::ECHO_LEVEL]));
            let follow = glide(0.15, rate);
            for t in 0..n {
                self.echo_time += (time - self.echo_time) * follow;
                let (a, b) = (left.read(self.echo_time), right.read(self.echo_time));
                let a = self.echo_low[0].high(self.echo_tone[0].low(a, tone), low);
                let b = self.echo_low[1].high(self.echo_tone[1].low(b, tone), low);
                // Wide: everything enters on the left and jumps from side to side.
                let mid = 0.7 * (el[t] + er[t]);
                left.push(mix(el[t], mid, wide) + wright_dsp::soft(mix(a, b, wide) * back));
                right.push(er[t] * (1.0 - wide) + wright_dsp::soft(mix(b, a, wide) * back));
                l[t] += a * level * down[t];
                r[t] += b * level * down[t];
            }
        }
        let room = Room {
            size: 0.12 + 1.3 * v[P::ROOM_SIZE],
            decay: v[P::ROOM_DECAY],
            predelay: 0.004 + 0.02 * v[P::ROOM_SIZE],
            damp: v[P::ROOM_TONE],
            low: 160.0,
            diffusion: 0.9,
            motion: 0.15,
            early: 0.5,
            width: 1.1,
            freeze: false,
        };
        if !rooms {
            self.space.rest();
        } else if !rings {
            self.space.keep(&room);
        } else {
            self.space.process(&mut rl[..n], &mut rr[..n], &room);
            let level = db(v[P::ROOM_LEVEL]) * 1.6;
            for t in 0..n {
                l[t] += rl[t] * level * down[t];
                r[t] += rr[t] * level * down[t];
            }
        }
        for t in 0..n {
            io.l[t] = l[t] * 0.6;
            io.r[t] = r[t] * 0.6;
        }
        self.bus.process(io.l, io.r, v[P::PRESS], v[P::HEAT], v[P::KIT_LEVEL], rate);
        for (p, pad) in self.pads.iter().enumerate() {
            ctx.probe(p, pad.flash);
            ctx.probe(20 + p, pad.level);
        }
        ctx.probe(40, 1.0 - down[n - 1]);
    }
}

//! Acidwright: the little silver box for bass lines, with everything that makes it sing: the
//! ladder of diodes, the accent that builds up, the slide, and a pattern of up to 64 steps.

mod face;
pub mod line;
mod sounds;
#[cfg(test)]
mod tests;

use crate::analog::osc::{Osc, shape};
use crate::fm::op::sine;
use crate::kit::arp::{Notes, arp_defs};
use crate::kit::chain::chain_defs;
use crate::kit::circuit::{Diode, Ring2, Row, Scream, Transistors, alike};
use crate::kit::env::env_defs;
use crate::kit::hands::MODES;
use crate::kit::lfo::lfo_defs;
use crate::kit::matrix::connections;
use crate::kit::over::MOST;
use crate::kit::synth::{Basics, Layout, Moment, PATTERN, Synth, Time, Voice, show, sources, src};
use crate::kit::{Last, beats, frac, join, start, total};
use line::{Line, Play};
use wright_core::face::*;
use wright_core::{Ctx, Def, Event, Shared, Spec, params};
use wright_dsp::{Pole, Rng, corner, db, mix, pan, soft};

const VOICES: usize = 6;
pub const KINDS: &[&str] = &["Silver box", "Deep diodes", "Transistors", "Two poles", "Scream"];
pub const DIRTS: &[&str] = &[
    "Clean",
    "Warm",
    "Pedal",
    "Fuzz",
    "Folder",
    "Rectifier",
    "Old converter",
    "Torn cone",
    "Hard edge",
    "Zigzag",
    "Wrapped",
    "Under-octave",
    "Slow amplifier",
    "Cold gap",
    "Half wave",
    "Overtones",
    "Small radio",
    "Mixed bits",
    "Square",
    "Stack",
];
pub const WAYS: &[&str] = &["Forward", "Backward", "There and back", "Any step", "Drunken"];

params! { P {
    "Box" {
        WAVE = Def::pct("wave", "Saw to square", 0.0),
        HZ = Def::hz("hz", "Cutoff", 60.0, 8000.0, 500.0),
        RES = Def::pct("res", "Resonance", 0.6),
        DEPTH = Def::pct("depth", "Env mod", 0.5),
        DECAY = Def::secs("decay", "Decay", 0.03, 4.0, 0.4),
        ACCENT = Def::pct("accent", "Accent", 0.6),
        TUNE = Def::semi("tune", "Tuning", -24.0, 24.0, 0.0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0)
    }
    "Under the lid" {
        KIND = Def::pick("kind", "Filter", KINDS, 0),
        SING = Def::switch("sing", "Let it sing", false),
        WIDTH = Def::pct("pulse", "Square width", 0.5),
        SUB = Def::pct("sub", "Octave below", 0.0),
        NOISE = Def::pct("noise", "Noise", 0.0),
        BITE = Def::pct("bite", "Wave bends filter", 0.0),
        BY_KEY = Def::pct("by_key", "Key", 0.0),
        ATTACK = Def::secs("attack", "Soft attack", 0.0005, 0.2, 0.002),
        FADE = Def::secs("fade", "Fade", 0.05, 10.0, 1.6),
        RELEASE = Def::secs("release", "End", 0.004, 2.0, 0.012),
        SLIDE = Def::secs("slide", "Slide", 0.01, 0.8, 0.06),
        A_DECAY = Def::secs("a_decay", "Accent decay", 0.03, 2.0, 0.2),
        SWEEP = Def::pct("sweep", "Accent sweep", 0.5)
    }
    "Dirt" {
        DIRT = Def::pick("dirt", "Dirt", DIRTS, 0),
        GAIN = Def::pct("gain", "Amount", 0.4),
        TONE = Def::pct("tone", "Tone", 0.6),
        BASS = Def::pct("bass", "Clean bass", 0.0),
        MIX = Def::pct("mix", "Mix", 1.0),
        BEFORE = Def::switch("before", "Before the filter", false)
    }
    "Second box" {
        TWO = Def::switch("two", "On", false),
        T_WAVE = Def::pct("t_wave", "Saw to square", 1.0),
        T_SEMI = Def::whole("t_semi", "Semi", -24.0, 24.0, 0.0),
        T_FINE = Def::cents("t_fine", "Fine", -100.0, 100.0, 6.0),
        T_HZ = Def::both("t_hz", "Cutoff", 0.0),
        T_LAG = Def::whole("t_lag", "Steps behind", 0.0, 16.0, 0.0),
        T_LEVEL = Def::pct("t_level", "Level", 0.8),
        APART = Def::pct("apart", "Apart", 0.3)
    }
    "Pattern" {
        RUN = Def::pick("run", "Pattern runs", &["Never", "With the song", "While a key is down", "Always"], 2),
        ROW = Def::pick("row", "Step", wright_core::common::SYNC, 10),
        LENGTH = Def::whole("length", "Steps", 1.0, 64.0, 16.0),
        SWING = Def::pct("swing", "Swing", 0.0),
        GATE = Def::pct("gate", "Gate", 0.55),
        WAY = Def::pick("way", "Way", WAYS, 0),
        PATTERN_NO = Def::whole("pattern", "Pattern", 1.0, 16.0, 1.0),
        PARTS = Def::whole("parts", "In a row", 1.0, 16.0, 1.0),
        ROOT = Def::whole("root_key", "Root key", 24.0, 60.0, 36.0),
        SEND = Def::switch("send", "Send the notes on", false),
        LATE = Def::pct("late", "Late", 0.0),
        LOOSE = Def::pct("loose", "Loudness", 0.0),
        CHANGE = Def::pct("change", "Changes", 0.0),
        ALL_ACCENT = Def::switch("all_accent", "Every step accented", false),
        ALL_SLIDE = Def::switch("all_slide", "Every step slides", false)
    }
    "Voices" {
        MODE = Def::pick("mode", "Keys", MODES, 2),
        COUNT = Def::whole("count", "Voices", 1.0, 6.0, 4.0),
        GLIDE_ALL = Def::switch("glide_all", "Always slide", false),
        TOUCH = Def::pct("touch", "Touch", 0.2)
    }
} }

pub const SOURCES: &[&str] = sources!["Envelope 1", "LFO 1", "LFO 2", "Accent"];
pub const ENV1: usize = src::OWN;
pub const LFO1: usize = src::OWN + 1;
pub const ACC: usize = src::OWN + 3;
pub const SLOTS: usize = 16;
pub const PLACES: usize = 3;
const LINKS: [[Def; 5]; SLOTS] = connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);

const GROUPS: &[&[Def]] = &[
    DEFS,
    &env_defs!("e1", "Envelope 1"),
    &lfo_defs!("l1", "Own LFO 1"),
    &lfo_defs!("l2", "Own LFO 2"),
    &arp_defs!("arp", "Arpeggiator"),
    &chain_defs!("c1", "Place 1"),
    &chain_defs!("c2", "Place 2"),
    &chain_defs!("c3", "Place 3"),
    LINKS.as_flattened(),
];
pub const ALL: &[Def] = &join::<{ total(GROUPS) }>(GROUPS);
pub const ENV: usize = start(GROUPS, 1);
pub const LFO: usize = start(GROUPS, 2);
pub const ARP: usize = start(GROUPS, 4);
pub const CHAIN: usize = start(GROUPS, 5);
pub const MATRIX: usize = start(GROUPS, 8);
pub const WAVE_TABLES: [&str; 2] = ["lfo 1", "lfo 2"];

pub const fn lfo_at(k: usize) -> usize {
    LFO + k * crate::kit::lfo::L::N
}

static LAYOUT: Layout = Layout {
    defs: ALL,
    links: MATRIX,
    slots: SLOTS,
    mode: P::MODE as usize,
    voices: P::COUNT as usize,
    glide: P::SLIDE as usize,
    glide_all: P::GLIDE_ALL as usize,
    touch: P::TOUCH as usize,
    tune: P::TUNE as usize,
    level: P::LEVEL as usize,
    envs: &[ENV],
    env_from: ENV1,
    lfos: &[lfo_at(0), lfo_at(1)],
    lfo_from: LFO1,
    waves: &WAVE_TABLES,
    arp: ARP,
    chain: CHAIN,
    places: PLACES,
    most: VOICES,
    over: |_, rate| if rate < 64_000.0 { 4 } else { 2 },
    order: |_| [0.0; 12],
    gain: 1.6,
};

pub const SPEC: Spec = Spec {
    name: "Acidwright",
    id: "acidwright",
    tagline: "The silver bass box: singing diodes, accents, slides and patterns",
    size: (1240.0, 720.0),
    theme: Theme::new(0xb4b8bd, 0xced2d6, 0x17181b, 0xd8291c)
        .second(0x1f5f9c)
        .glass(0x1a0b09)
        .dim(0x4c5056)
        .line(0x8d9298)
        .knob(Knob::Plastic, 0x1e2023)
        .surface(Surface::Brushed)
        .faces(Face::Sans, Face::Sans)
        .round(3.0),
    sends: true,
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Synth::<One>::new(&LAYOUT, rate)),
    face: face::draw,
    ..Spec::BASE
};

/// Everything one of the two boxes needs to know in a slice.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub wave: f32,
    pub width: f32,
    pub sub: f32,
    pub noise: f32,
    pub kind: usize,
    pub hz: f32,
    pub res: f32,
    pub sing: bool,
    pub bite: f32,
    pub by_key: f32,
    pub depth: f32,
    pub decay: f32,
    pub accent: f32,
    pub accent_decay: f32,
    pub sweep: f32,
    pub attack: f32,
    pub fade: f32,
    pub release: f32,
    pub slide: f32,
}

impl Set {
    fn read(x: &[f32]) -> Self {
        let p = |p: P| x[p as usize];
        Self {
            wave: p(P::WAVE),
            width: p(P::WIDTH),
            sub: p(P::SUB),
            noise: p(P::NOISE),
            kind: p(P::KIND) as usize,
            hz: p(P::HZ),
            res: p(P::RES),
            sing: p(P::SING) > 0.5,
            bite: p(P::BITE),
            by_key: p(P::BY_KEY),
            depth: p(P::DEPTH),
            decay: p(P::DECAY),
            accent: p(P::ACCENT),
            accent_decay: p(P::A_DECAY),
            sweep: p(P::SWEEP),
            attack: p(P::ATTACK),
            fade: p(P::FADE),
            release: p(P::RELEASE),
            slide: p(P::SLIDE),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Filter {
    diode: Diode,
    ladder: Transistors,
    ring: Ring2,
    scream: Scream,
}

impl Filter {
    /// `block` keeps the bass out of the feedback of the silver box.
    fn tick(&mut self, kind: usize, x: f32, g: f32, res: f32, block: f32) -> f32 {
        match kind {
            0 => diodes(&mut self.diode, x, g, res, block),
            1 => diodes(&mut self.diode, x, g, res, 0.0),
            2 => transistors(&mut self.ladder, x, g, res),
            3 => two_poles(&mut self.ring, x, g, res),
            _ => scream(&mut self.scream, x, g, res),
        }
    }

    fn settle(&mut self) {
        self.diode.settle();
        self.ladder.settle();
        self.ring.settle();
        self.scream.settle();
    }
}

#[inline(always)]
fn diodes(q: &mut Diode, x: f32, g: f32, res: f32, block: f32) -> f32 {
    1.35 * q.tick(x, g, res, block)
}

#[inline(always)]
fn transistors(q: &mut Transistors, x: f32, g: f32, res: f32) -> f32 {
    1.5 * q.tick(x, g, 4.0 * res)[4] * (1.0 + 0.5 * res)
}

#[inline(always)]
fn two_poles(q: &mut Ring2, x: f32, g: f32, res: f32) -> f32 {
    q.tick(x, g, (2.0 - 1.97 * res).max(0.02))[0]
}

#[inline(always)]
fn scream(q: &mut Scream, x: f32, g: f32, res: f32) -> f32 {
    q.tick(x, g, 2.05 * res, false)
}

/// Feedback for a knob from 0 to 1. The old box stops just before it would sing by itself.
fn loop_gain(res: f32, sing: bool) -> f32 {
    let r = res.clamp(0.0, 1.0);
    if sing { 1.12 * r.powf(0.8) } else { 0.965 * r.powf(0.75) }
}

/// One box: a wave, the filter, two envelopes and the accent.
#[derive(Clone, Copy)]
struct Silver {
    saw: Osc,
    square: Osc,
    below: f32,
    filter: Filter,
    /// The pitch on its way.
    at: f32,
    jump: bool,
    main: f32,
    amp: f32,
    up: bool,
    fading: f32,
    gate: bool,
    accent: bool,
    /// Charge of the capacitor that the accents fill. It does not empty between quick accents,
    /// so that several in a row climb higher and higher.
    charge: f32,
    g: f32,
    loud: f32,
    hum: Pole,
    out: Pole,
    times: Last<6, 6>,
    speeds: Last<3, 2>,
    poles: Last<3, 4>,
}

/// What a box hands to its filter: the wave, the corner for each sample, and how the loudness goes.
#[derive(Clone, Copy)]
struct Wait {
    x: [f32; MOST],
    g: [f32; MOST],
    kind: usize,
    res: f32,
    block: f32,
    end: f32,
    loud: [f32; 2],
    on: bool,
}

impl Default for Silver {
    fn default() -> Self {
        Self {
            saw: Osc::default(),
            square: Osc::default(),
            below: 0.0,
            filter: Filter::default(),
            at: 60.0,
            jump: true,
            main: 0.0,
            amp: 0.0,
            up: false,
            fading: 1.0,
            gate: false,
            accent: false,
            charge: 0.0,
            g: 0.0,
            loud: 0.0,
            hum: Pole::default(),
            out: Pole::default(),
            times: Last::default(),
            speeds: Last::default(),
            poles: Last::default(),
        }
    }
}

impl Silver {
    fn on(&mut self, accent: bool, tied: bool) {
        self.gate = true;
        self.accent = accent;
        if tied {
            return;
        }
        self.jump = true;
        self.main = 1.0;
        self.up = true;
        self.fading = 1.0;
    }

    fn sounds(&self) -> bool {
        self.gate || self.loud > 2e-5
    }

    /// A slice up to the filter. `hz_at` gives the frequency of a pitch.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        s: &Set,
        pitch: f32,
        hz_at: impl Fn(f32) -> f32,
        fast: f32,
        dt: f32,
        rng: &mut Rng,
        dirt: Option<(&mut Dirt, &DirtSet)>,
        len: usize,
        out: &mut Wait,
    ) {
        let to = |t: f32| 1.0 - (-dt / t).exp();
        // The envelope of the filter. Accents always use their own short decay.
        let decay = if self.accent { s.accent_decay } else { s.decay };
        let [slide, falls, starts, fades, ends, settles] = self.times.get([dt, s.slide, decay, s.attack, s.fade, s.release], || {
            // At the end of the knob the note stays.
            let fades = if s.fade > 9.9 { 1.0 } else { (-dt / s.fade).exp() };
            [to(0.38 * s.slide), (-dt / decay).exp(), to(s.attack.max(0.0004)), fades, (-dt / (0.35 * s.release)).exp(), to(0.004)]
        });
        if self.jump {
            self.at = pitch;
            self.jump = false;
        } else {
            // A capacitor charges over a resistor: quick at first, then slower.
            self.at += (pitch - self.at) * slide;
        }
        let d = (hz_at(self.at) / fast).min(0.45);
        self.main *= falls;
        let push = if self.accent { self.main * s.accent } else { 0.0 };
        let [fills, empties] =
            self.speeds.get([dt, s.sweep, s.res], || [to(0.012 + 0.09 * s.sweep * (0.35 + 0.65 * s.res)), to(0.06 + 0.25 * s.sweep)]);
        self.charge += (push - self.charge) * if push > self.charge { fills } else { empties };
        // Loudness: a quick start, a slow fade, a short end.
        if self.gate {
            if self.up {
                self.amp += (1.05 - self.amp) * starts;
                self.up = self.amp < 1.0;
            } else {
                self.fading *= fades;
                self.amp = self.amp.min(1.0) + (self.fading - self.amp.min(1.0)) * settles;
            }
        } else {
            self.amp *= ends;
        }
        let loud = self.amp * (1.0 + 1.3 * push + 0.5 * self.charge);
        // The corner in octaves. With more envelope the resting corner sinks a little, as in the box.
        let octaves = 4.6 * s.depth * (self.main - 0.22) + 2.6 * self.charge * (0.55 + 0.45 * s.res) + s.by_key * (self.at - 36.0) / 12.0;
        let g = (std::f32::consts::PI * (s.hz * octaves.exp2()).clamp(20.0, 18_000.0) / fast).tan();
        let (was, before) = (if self.g > 0.0 { self.g } else { g }, self.loud);
        (self.g, self.loud) = (g, loud);
        let [res, block, hum, end] = self.poles.get([s.res, s.sing as u8 as f32, fast], || {
            [loop_gain(s.res, s.sing), corner(150.0, fast), corner(26.0, fast), corner(20.0, fast)]
        });
        (out.kind, out.res, out.block, out.end, out.loud, out.on) = (s.kind.min(4), res, block, end, [before, loud], true);
        // The square of the box comes out of its saw and is a little softer.
        let (a, b) = (1.0 - s.wave, 0.8 * s.wave);
        let w = 0.08 + 0.84 * s.width;
        let (mut y, mut raw) = ([0f32; MOST], [0f32; MOST]);
        let x = &mut out.x[..len];
        x.fill(0.0);
        if a > 0.0 {
            self.saw.run(&shape(2), |_| d, |_| 0.5, None, &mut y[..len], &mut raw, None);
            x.iter_mut().zip(&y).for_each(|(x, y)| *x += a * y);
        }
        if b > 0.0 {
            self.square.run(&shape(3), |_| d, |_| w, None, &mut y[..len], &mut raw, None);
            x.iter_mut().zip(&y).for_each(|(x, y)| *x += b * y);
        }
        if s.sub > 0.0 {
            for y in &mut y[..len] {
                self.below = frac(self.below + 0.5 * d);
                *y = self.below;
            }
            for (x, y) in x.iter_mut().zip(&y) {
                // A sine with bent tops, so that it can be heard on small speakers too.
                let z = 1.6 * sine(*y);
                *x += s.sub * 1.1 * z / (1.0 + 0.35 * z * z);
            }
        }
        if s.noise > 0.0 {
            x.iter_mut().for_each(|x| *x += s.noise * s.noise * rng.both());
        }
        self.hum.highs(x, hum);
        if let Some((q, set)) = dirt {
            x.iter_mut().for_each(|x| *x = 1.3 * q.tick(0.75 * *x, set));
        }
        let step = 1.0 / len as f32;
        for (i, (g_at, x)) in out.g.iter_mut().zip(x).enumerate() {
            *g_at = was + (g - was) * (i as f32 * step);
            if s.bite > 0.0 {
                *g_at *= (1.0 + 1.4 * s.bite * *x).max(0.1);
            }
            *x *= 0.9;
        }
    }
}

/// The filters of up to `W` boxes of one kind, side by side. The sound takes the place of the wave.
#[inline(never)]
fn side_by_side<const W: usize>(voices: &mut [(Basics, One)], list: &[(u8, u8)], kind: usize, len: usize) {
    let (mut xs, mut gs) = ([[0f32; W]; MOST], [[0f32; W]; MOST]);
    let (mut res, mut block) = ([0f32; W], [0f32; W]);
    for (j, (v, c)) in list.iter().enumerate() {
        let w = &voices[*v as usize].1.waits[*c as usize];
        for i in 0..len {
            (xs[i][j], gs[i][j]) = (w.x[i], w.g[i]);
        }
        (res[j], block[j]) = (w.res, w.block);
    }
    macro_rules! through {
        ($C:ty, $part:ident, |$q:ident, $x:ident, $g:ident, $j:ident| $body:expr) => {{
            let mut row = Row::<W>::new();
            for (j, (v, c)) in list.iter().enumerate() {
                row.put(j, &voices[*v as usize].1.boxes[*c as usize].filter.$part);
            }
            for i in 0..len {
                let (x, g) = (xs[i], &gs[i]);
                xs[i] = row.tick::<$C>(|$q, $j| {
                    let ($x, $g) = (x[$j], g[$j]);
                    $body
                });
            }
            for (j, (v, c)) in list.iter().enumerate() {
                voices[*v as usize].1.boxes[*c as usize].filter.$part = row.get::<$C>(j);
            }
        }};
    }
    match kind {
        0 => through!(Diode, diode, |q, x, g, j| diodes(q, x, g, res[j], block[j])),
        1 => through!(Diode, diode, |q, x, g, j| diodes(q, x, g, res[j], 0.0)),
        2 => through!(Transistors, ladder, |q, x, g, j| transistors(q, x, g, res[j])),
        3 => through!(Ring2, ring, |q, x, g, j| two_poles(q, x, g, res[j])),
        _ => through!(Scream, scream, |q, x, g, j| scream(q, x, g, res[j])),
    }
    let step = 1.0 / len as f32;
    for (j, (v, c)) in list.iter().enumerate() {
        let one = &mut voices[*v as usize].1;
        let (w, b) = (&mut one.waits[*c as usize], &mut one.boxes[*c as usize]);
        b.filter.settle();
        let x = &mut w.x[..len];
        x.iter_mut().zip(&xs).for_each(|(x, y)| *x = y[j]);
        b.out.highs(x, w.end);
        let [from, to] = w.loud;
        for (i, x) in x.iter_mut().enumerate() {
            *x *= from + (to - from) * (i as f32 * step);
        }
    }
}

/// The dirt behind the box, or in front of it.
#[derive(Clone, Copy, Default)]
struct Dirt {
    low: Pole,
    tone: Pole,
    block: Pole,
    held: f32,
    at: f32,
    slow: f32,
    more: Pole,
    last: Pole,
}

/// How each kind bends a wave; also drawn in the window. `gain` from 0 to 1.
pub fn bend(kind: usize, x: f32, gain: f32) -> f32 {
    let g = db(gain * 36.0);
    match kind {
        1 => {
            let z = x * g + 0.18 * gain;
            (z / (1.0 + z.abs()) - 0.18 * gain / (1.0 + 0.18 * gain)) * 1.35
        }
        2 => {
            let z = x * g * 1.4;
            let z = if z > 0.0 { z / (1.0 + z.powi(3)).cbrt() } else { z / (1.0 - (0.8 * z).powi(3)).cbrt() };
            0.9 * z
        }
        3 => {
            // It opens only from a certain loudness on, and one side is cut off early.
            let z = x * g * 3.0;
            let z = z.signum() * (z.abs() - 0.06 * gain).max(0.0);
            0.85 * if z > 0.0 { (1.6 * z).min(1.0) } else { (z * 1.2).max(-0.55) - 0.1 * (1.0 + z).max(0.0) * gain }
        }
        4 => 0.95 * sine(x * g * 0.23),
        5 => {
            // Not much louder in front: a rectified square would only be a steady voltage.
            let z = soft(x * db(gain * 12.0));
            mix(z, 1.9 * z.abs() - 0.8, gain.sqrt())
        }
        6 => {
            let steps = (7.0 - 5.0 * gain).exp2();
            (x * steps).round() / steps
        }
        7 => {
            let z = x * g;
            0.9 * (z.clamp(-0.7, 0.9) + 0.25 * sine(1.7 * z).abs() * gain)
        }
        8 => (x * g).clamp(-0.6, 0.6) * 1.3,
        9 => {
            // Straight lines that turn around at the edges.
            let z = 0.25 * x * g + 0.25;
            4.0 * (z - z.floor() - 0.5).abs() - 1.0
        }
        10 => {
            // What is too loud comes in again at the other side.
            let z = 0.5 * x * g + 0.5;
            2.0 * (z - z.floor()) - 1.0
        }
        11 | 12 => soft(x * g),
        13 => {
            // Between the two halves of the amplifier nothing comes through.
            let z = x * db(gain * 12.0);
            1.1 * soft(z.signum() * (z.abs() - 0.45 * gain).max(0.0) * (1.0 + 2.0 * gain))
        }
        14 => 1.2 * soft(x * g).max(0.0),
        15 => {
            // Sums of overtones: the third, the fifth and a little of the second.
            let z = soft(x * db(gain * 14.0));
            let q = z * z;
            mix(z, 0.6 * (4.0 * q - 3.0) * z + 0.45 * ((16.0 * q - 20.0) * q + 5.0) * z + 0.3 * (2.0 * q - 1.0), gain)
        }
        16 => (1.6 * x * g).clamp(-0.8, 0.5),
        17 => {
            // The bits of the number are turned over by a pattern that grows.
            let n = (soft(x * db(gain * 10.0)) * 127.0) as i32;
            (n ^ (n >> 2 & (40.0 * gain) as i32)) as f32 / 127.0
        }
        18 => {
            let z = x * db(gain * 24.0);
            mix(z.clamp(-1.0, 1.0), z.signum() * 0.8 * ((z.abs() - 0.04) * 30.0).clamp(0.0, 1.0), gain.sqrt())
        }
        19 => {
            let z = bend(1, x, 0.8 * gain);
            bend(2, z - 0.1 * gain, 0.55 * gain)
        }
        _ => x,
    }
}

impl Dirt {
    #[inline]
    fn tick(&mut self, x: f32, s: &DirtSet) -> f32 {
        let low = self.low.low(x, s.low);
        let mut z = x - s.bass * low;
        if s.kind == 6 {
            // The old converter also takes fewer samples.
            self.at += s.rate;
            if self.at >= 1.0 {
                self.at -= 1.0;
                self.held = bend(6, z, s.gain);
            }
            z = self.held;
        } else if s.kind == 3 {
            // The supply of the fuzz sinks under loud notes.
            self.slow += (z.abs() - self.slow) * s.sag;
            z = bend(3, z / (1.0 + 1.4 * self.slow * s.gain), s.gain);
        } else if s.kind == 11 {
            // A switch that turns over once in each turn of the wave: half the pitch.
            let deep = self.more.low(z, s.low);
            let side = if deep > 0.003 {
                1.0
            } else if deep < -0.003 {
                -1.0
            } else {
                self.at
            };
            if side > 0.0 && self.at <= 0.0 {
                self.held = if self.held > 0.0 { -1.0 } else { 1.0 };
            }
            self.at = side;
            z = bend(11, z, 0.6 * s.gain) * (1.0 - 0.45 * s.gain) + bend(11, deep * self.held, s.gain) * s.gain;
        } else if s.kind == 12 {
            // It cannot follow quick jumps: every wave leans over until it is a triangle.
            self.held += (bend(12, z, 0.5 * s.gain) - self.held).clamp(-s.crawl, s.crawl);
            z = self.held;
        } else if s.kind == 16 {
            let y = self.more.high(z, s.thin);
            z = self.last.low(bend(16, y, s.gain), s.dull) * 1.6;
        } else if s.kind == 19 {
            // Two amplifiers with a capacitor between them.
            let y = self.more.high(bend(1, z, 0.8 * s.gain), s.low * 0.6);
            z = bend(2, y - 0.1 * s.gain, 0.55 * s.gain);
        } else {
            z = bend(s.kind, z, s.gain);
        }
        let z = self.block.high(z, s.block);
        let z = self.tone.low(z, s.tone);
        mix(x, z * s.make_up + s.bass * low, s.mix)
    }
}

#[derive(Clone, Copy, Default)]
struct DirtSet {
    kind: usize,
    gain: f32,
    bass: f32,
    mix: f32,
    low: f32,
    tone: f32,
    block: f32,
    rate: f32,
    sag: f32,
    crawl: f32,
    thin: f32,
    dull: f32,
    make_up: f32,
}

impl DirtSet {
    fn read(x: &[f32], fast: f32) -> Self {
        let p = |p: P| x[p as usize];
        let (kind, gain) = (p(P::DIRT) as usize, p(P::GAIN));
        if kind == 0 || p(P::MIX) <= 0.0 {
            return Self::default();
        }
        // Louder input is made softer again, so that the knob changes the colour and not the level.
        let make_up = match kind {
            1 | 2 | 7 => db(-7.0 * gain),
            3 => db(-6.0 - 3.0 * gain),
            4 => db(-4.0 * gain),
            6 => 1.0,
            _ => {
                // The others are measured with a wave as it comes out of the box.
                const N: usize = 12;
                let (mut sum, mut all, mut before) = (0.0, 0.0, 0.0);
                for k in 0..N {
                    let x = 0.5 * ((2 * k + 1) as f32 / N as f32 - 1.0);
                    let y = bend(kind, x, gain);
                    (sum, all, before) = (sum + y, all + y * y, before + x * x);
                }
                (before / (all - sum * sum / N as f32).max(1e-4)).sqrt().powf(0.8).clamp(0.1, 3.0)
            }
        };
        Self {
            kind,
            gain,
            bass: p(P::BASS),
            mix: p(P::MIX),
            low: corner(180.0, fast),
            tone: corner(400.0 * (5.4 * p(P::TONE)).exp2(), fast),
            block: corner(18.0, fast),
            rate: (30_000.0 * (-4.2 * gain).exp2() / fast).min(1.0),
            sag: corner(12.0, fast),
            crawl: 50_000.0 * (-6.0 * gain).exp2() / fast,
            thin: corner(420.0, fast),
            dull: corner(2600.0, fast),
            make_up,
        }
    }
}

struct One {
    k: usize,
    boxes: [Silver; 2],
    waits: [Wait; 2],
    /// How loud each box is on each side, before and after the dirt.
    out: [[f32; 3]; 2],
    dirt: [Dirt; 2],
    dirt_set: DirtSet,
    /// The knobs that `dirt_set` was made from.
    dirt_of: [f32; 6],
    seen: u32,
    follows: bool,
}

pub struct Data {
    line: Line,
    /// The key that moves the pattern.
    root: Option<u8>,
    held: u32,
    /// Keys that went to the voices and have to be let go there too.
    through: u128,
}

fn play(x: &[f32], root: Option<u8>) -> Play {
    let p = |p: P| x[p as usize];
    let step = beats(p(P::ROW));
    let one = p(P::MODE) as usize > 0;
    Play {
        step: if step > 0.0 { step } else { 0.25 } as f64,
        length: p(P::LENGTH) as usize,
        parts: p(P::PARTS) as usize,
        pattern: (p(P::PATTERN_NO) as usize).max(1) - 1,
        way: p(P::WAY) as usize,
        swing: p(P::SWING),
        gate: p(P::GATE).clamp(0.05, 0.97),
        late: p(P::LATE),
        loose: p(P::LOOSE),
        change: p(P::CHANGE),
        root: root.map_or(p(P::ROOT) as i32, |r| r as i32),
        lag: if one && p(P::TWO) > 0.5 { p(P::T_LAG) as usize } else { 0 },
        send: p(P::SEND) > 0.5,
        accents: p(P::ALL_ACCENT) > 0.5,
        slides: p(P::ALL_SLIDE) > 0.5,
    }
}

impl Voice for One {
    type Data = Data;
    const TIES_PATTERN: bool = true;
    const GLIDES: bool = true;

    fn data(_: f32) -> Data {
        Data { line: Line::default(), root: None, held: 0, through: 0 }
    }

    fn new(_: f32, k: usize) -> Self {
        let wait = Wait { x: [0.0; MOST], g: [0.0; MOST], kind: 0, res: 0.0, block: 0.0, end: 0.0, loud: [0.0; 2], on: false };
        Self {
            k,
            boxes: Default::default(),
            waits: [wait; 2],
            out: [[0.0; 3]; 2],
            dirt: Default::default(),
            dirt_set: DirtSet::default(),
            dirt_of: [f32::NAN; 6],
            seen: 0,
            follows: false,
        }
    }

    fn read(d: &mut Data, shared: &Shared) -> bool {
        let line = &mut d.line;
        let done = line.patterns.iter_mut().zip(line::TABLES).all(|(p, name)| {
            // A pattern that is gone must not leave its old steps behind.
            for (i, x) in p.iter_mut().enumerate() {
                *x = if i % line::FIELD >= line::field::CHANCE { 1.0 } else { 0.0 };
            }
            shared.copy(name, p)
        });
        line.order = std::array::from_fn(|k| k as f32);
        done && shared.copy(line::ORDER_TABLE, &mut line.order)
    }

    fn begin(&mut self, b: &Basics, d: &Data, fresh: bool, _: &mut Rng) {
        let accent = if b.note.ch >= PATTERN { d.line.accent } else { b.note.vel >= 0.78 };
        let always = b.x[P::GLIDE_ALL as usize] > 0.5 && !fresh;
        for (k, q) in self.boxes.iter_mut().enumerate() {
            if fresh {
                let was = q.at;
                *q = Silver { at: was, ..Silver::default() };
            }
            if k == 0 || !self.follows {
                q.on(accent, false);
                q.jump &= !always;
            }
        }
        if fresh {
            self.dirt = Default::default();
            self.seen = d.line.two.count;
        }
    }

    fn end(&mut self) {
        self.boxes[0].gate = false;
        if !self.follows {
            self.boxes[1].gate = false;
        }
    }

    fn alive(&self) -> Option<bool> {
        Some(self.boxes[0].sounds() || self.boxes[1].sounds() || self.follows)
    }

    fn play(&mut self, b: &mut Basics, m: &Moment<Data>, rng: &mut Rng, _: &mut [f32], _: &mut [f32]) {
        let x = &b.x;
        let p = |p: P| x[p as usize];
        let set = Set::read(x);
        let two = p(P::TWO) > 0.5;
        let line = &m.data.line;
        // With some steps between them the second box has notes of its own.
        let follows = self.k == 0 && two && line.runs() && p(P::MODE) > 0.5 && p(P::T_LAG) > 0.5;
        if follows != self.follows {
            self.follows = follows;
            self.boxes[1].gate = false;
            self.seen = line.two.count;
        }
        if !two {
            self.boxes[1].gate = false;
        }
        if b.note.ch >= PATTERN && self.boxes[0].gate {
            // An accent on a step that is slid into is heard too.
            self.boxes[0].accent = line.accent;
        }
        let hz_at = |pitch: f32| m.ctx.tuning.at(pitch.clamp(-12.0, 135.0));
        let touch = mix(1.0, b.note.vel.max(0.2), p(P::TOUCH));
        let of = [m.fast, p(P::DIRT), p(P::GAIN), p(P::BASS), p(P::MIX), p(P::TONE)];
        if of != self.dirt_of {
            (self.dirt_of, self.dirt_set) = (of, DirtSet::read(x, m.fast));
        }
        let dirt = self.dirt_set;
        let before = p(P::BEFORE) > 0.5 && dirt.mix > 0.0;
        let [dirt_1, dirt_2] = &mut self.dirt;
        let [wait_1, wait_2] = &mut self.waits;
        self.boxes[0].run(&set, b.pitch, hz_at, m.fast, m.dt, rng, before.then_some((dirt_1, &dirt)), m.len, wait_1);
        let mut both = false;
        if two || self.boxes[1].sounds() {
            both = true;
            let mut pitch = b.pitch + p(P::T_SEMI) + 0.01 * p(P::T_FINE);
            if follows {
                pitch += line.two.key as f32 - b.note.at;
                if line.two.count != self.seen {
                    self.seen = line.two.count;
                    self.boxes[1].on(line.two.accent, line.two.tied);
                }
                self.boxes[1].gate = line.two.on;
            }
            let set = Set { wave: p(P::T_WAVE), hz: set.hz * (3.0 * p(P::T_HZ)).exp2(), sub: 0.0, noise: 0.0, ..set };
            self.boxes[1].run(&set, pitch, hz_at, m.fast, m.dt, rng, before.then_some((dirt_2, &dirt)), m.len, wait_2);
        }
        let level = p(P::T_LEVEL).powi(2);
        let far = if both { p(P::APART) } else { 0.0 };
        let (g1, g2) = (pan(-0.8 * far), pan(0.8 * far));
        self.out = [[touch, g1.0, g1.1], [touch * level, g2.0, g2.1]];
        b.from[ACC] = self.boxes[0].charge;
        b.loud = self.boxes[0].loud.max(self.boxes[1].loud * level).min(1.0);
    }

    fn finish(voices: &mut [(Basics, Self)], m: &Moment<Data>, l: &mut [f32], r: &mut [f32]) {
        let mut list = [(0u8, 0u8); 2 * VOICES];
        let mut kinds = [[0usize; 2]; VOICES];
        let mut n = 0;
        for (i, (_, v)) in voices.iter().enumerate() {
            for (c, w) in v.waits.iter().enumerate().filter(|w| w.1.on) {
                list[n] = (i as u8, c as u8);
                kinds[i][c] = w.kind;
                n += 1;
            }
        }
        alike(
            &mut list[..n],
            |(v, c)| kinds[v as usize][c as usize],
            |kind, group| {
                if group.len() > 4 {
                    side_by_side::<8>(voices, group, kind, m.len);
                } else {
                    side_by_side::<4>(voices, group, kind, m.len);
                }
            },
        );
        for (b, v) in voices.iter_mut() {
            let after = v.dirt_set.mix > 0.0 && b.x[P::BEFORE as usize] <= 0.5;
            for ((w, dirt), [gain, gl, gr]) in v.waits.iter_mut().zip(&mut v.dirt).zip(v.out).filter(|w| w.0.0.on) {
                w.on = false;
                let y = &mut w.x[..m.len];
                y.iter_mut().for_each(|y| *y *= gain);
                if after {
                    y.iter_mut().for_each(|y| *y = dirt.tick(*y, &v.dirt_set));
                }
                for ((l, r), y) in l.iter_mut().zip(r.iter_mut()).zip(y) {
                    *l += *y * gl;
                    *r += *y * gr;
                }
            }
        }
    }

    fn hears(d: &mut Data, e: Event, x: &[f32]) -> bool {
        match e {
            Event::On { key, .. } => {
                d.root = Some(key);
                d.held += 1;
                // While a pattern plays, the keys say from where.
                let mine = d.line.runs() || x[P::RUN as usize] as usize == 2;
                if !mine {
                    d.through |= 1 << (key & 127);
                }
                mine
            }
            Event::Off { key, .. } => {
                d.held = d.held.saturating_sub(1);
                let bit = 1u128 << (key & 127);
                let mine = d.through & bit == 0;
                d.through &= !bit;
                mine
            }
            _ => false,
        }
    }

    fn steps(d: &mut Data, x: &[f32], ctx: &mut Ctx, t: Time, left: usize, out: &mut Notes) -> usize {
        let run = match x[P::RUN as usize] as usize {
            0 => false,
            1 => ctx.playing,
            2 => d.held > 0,
            _ => true,
        };
        let set = play(x, d.root);
        if !run {
            d.line.stop(out, ctx, t.offset, set.send);
            return left;
        }
        let song = (x[P::RUN as usize] as usize == 1).then_some(t.beat);
        d.line.next(&set, song, t.per, left, ctx, t.offset, out)
    }

    fn after(d: &mut Data, _: &mut [f32], _: &mut [f32], _: &[f32], ctx: &Ctx) {
        ctx.probe(show::OWN, d.line.shown.0 as f32);
        ctx.probe(show::OWN + 1, d.line.shown.1 as f32);
        ctx.probe(show::OWN + 2, d.root.map_or(-1.0, |r| r as f32));
    }

    fn clear(d: &mut Data) {
        d.line.clear();
        (d.root, d.held, d.through) = (None, 0, 0);
    }

    fn show(&self, _: &Basics, _: &Data, ctx: &Ctx, any: bool) {
        let q = &self.boxes[0];
        ctx.probe(show::OWN + 3, if any { q.g } else { 0.0 });
        ctx.probe(show::OWN + 4, if any { q.charge } else { 0.0 });
        ctx.probe(show::OWN + 5, if any { q.main } else { 0.0 });
        ctx.probe(show::OWN + 6, if any { q.loud } else { 0.0 });
    }
}

/// How loud the filter lets each frequency through, in dB, for its picture.
pub fn response(kind: usize, hz: f32, res: f32, sing: bool, list: &[f32]) -> Vec<f32> {
    let fast = 192_000.0;
    let mut f = Filter::default();
    let g = (std::f32::consts::PI * hz.clamp(16.0, 20_000.0) / fast).tan();
    let gain = loop_gain(res, sing).min(0.985);
    let y: Vec<f32> = (0..6000).map(|k| f.tick(kind, if k == 0 { 0.001 } else { 0.0 }, g, gain, corner(150.0, fast)) * 1000.0).collect();
    list.iter()
        .map(|f| {
            // One turn of a pointer for each sample: the sum is the answer at this frequency.
            let a = std::f32::consts::TAU * f / fast;
            let (c, s) = (a.cos(), a.sin());
            let (mut re, mut im, mut u, mut v) = (0f32, 0f32, 1f32, 0f32);
            for x in &y {
                re += x * u;
                im += x * v;
                (u, v) = (u * c - v * s, u * s + v * c);
            }
            20.0 * re.hypot(im).max(1e-6).log10()
        })
        .collect()
}

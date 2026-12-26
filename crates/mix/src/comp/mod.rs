//! Compwright: a compressor with twelve ways of taking hold of a sound, from invisible to rude.
//! Everything that turns the level runs at up to 32 times the sample rate, together with the
//! colour, and the needle and the paper show what it does.

mod face;
mod sounds;

use crate::kit::design::{Cell, Grid, Shape, Tune, chain, digital};
use crate::kit::lag::{Lag, remember, remembered};
use crate::kit::over::Over;
use crate::kit::paint::Paint;
use crate::kit::scope::Scope;
use std::any::Any;
use std::f32::consts::TAU;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, ORDER, SLICE, Shared, Spec, Values};
use wright_dsp::store::Later;
use wright_dsp::{db, glide, to_db};

pub const STYLES: &[&str] = &["Clean", "Punch", "Voice", "Master", "Bus", "Fast", "Light", "Tube", "Soft", "Pump", "Lift", "Both ways"];
pub const LOOKS: [f32; 7] = [0.0, 0.0005, 0.001, 0.002, 0.005, 0.010, 0.020];

mod global {
    use super::STYLES;
    use wright_core::{Curve, Def, Unit, params};
    params! { P {
        "Compressor" {
            STYLE = Def::pick("style", "Style", STYLES, 0),
            THRESHOLD = Def::db("threshold", "Threshold", -60.0, 0.0, -18.0),
            RATIO = Def::num("ratio", "Ratio", 1.0, 100.0, 4.0, Unit::Ratio).curved(Curve::Log),
            KNEE = Def::db("knee", "Knee", 0.0, 72.0, 9.0),
            RANGE = Def::db("range", "Range", 0.0, 60.0, 60.0),
            ATTACK = Def::secs("attack", "Attack", 0.000_02, 0.3, 0.010),
            HOLD = Def::secs("hold", "Hold", 0.0, 0.5, 0.0),
            RELEASE = Def::secs("release", "Release", 0.005, 5.0, 0.120),
            AUTO_RELEASE = Def::switch("auto_release", "Release by itself", false),
            AUTO_THRESHOLD = Def::switch("auto_threshold", "Threshold follows", false),
            LOOK = Def::pick("look", "Look ahead", &["None", "0.5 ms", "1 ms", "2 ms", "5 ms", "10 ms", "20 ms"], 0),
            GAIN = Def::db("gain", "Gain", -36.0, 36.0, 0.0),
            AUTO_GAIN = Def::switch("auto_gain", "Gain by itself", false),
            MIX = Def::num("mix", "Mix", 0.0, 2.0, 1.0, Unit::Percent),
            LINK = Def::pct("link", "Left and right together", 1.0),
            PLACE = Def::pick("place", "Works on", &["Left and right", "Middle only", "Sides only", "Middle and sides"], 0)
        }
        "Colour" {
            COLOR = Def::pick("color", "Colour", &["None", "Tube", "Diode", "Bright", "Iron"], 0),
            HEAT = Def::db("heat", "Heat", 0.0, 24.0, 6.0),
            COLOR_FIRST = Def::pick("color_place", "Colour is", &["Before", "After"], 1),
            OVER = Def::pick("oversampling", "Inner rate", &["1x", "2x", "4x", "8x", "16x", "32x"], 0)
        }
        "Side" {
            TRIGGER = Def::pick("trigger", "Listens to", &["This sound", "Second input", "The beat", "Notes"], 0),
            BEAT = Def::pick("beat", "Every", &["Bar", "Half", "Quarter", "Eighth", "Sixteenth"], 2),
            SIDE_GAIN = Def::db("side_gain", "Side gain", -24.0, 24.0, 0.0),
            LISTEN = Def::switch("listen", "Hear the side", false).personal()
        }
        "Display" {
            SPEED = Def::pick("speed", "Paper", &["2 s", "5 s", "10 s", "20 s"], 1).personal()
        }
    } }
}
pub use global::P;

/// The six filters that the compressor listens through.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum S {
    ON,
    SHAPE,
    FREQ,
    GAIN,
    Q,
    SLOPE,
    PLACE,
}

pub const FILTERS: usize = 6;
const PER: usize = 7;
const FIRST: usize = global::DEFS.len();

pub const fn at(filter: usize, s: S) -> usize {
    FIRST + filter * PER + s as usize
}

macro_rules! filters {
    ($($n:literal)*) => { [$( [
        Def::switch(concat!("s", $n, "_on"), "On", false).on_page(concat!("Side filter ", $n)),
        Def::pick(concat!("s", $n, "_shape"), "Shape", &["Bell", "Low shelf", "Low cut", "High shelf", "High cut", "Notch", "Band pass"], 0).on_page(concat!("Side filter ", $n)),
        Def::hz(concat!("s", $n, "_freq"), "Frequency", 20.0, 20_000.0, 1000.0).on_page(concat!("Side filter ", $n)),
        Def::db(concat!("s", $n, "_gain"), "Gain", -24.0, 24.0, 0.0).on_page(concat!("Side filter ", $n)),
        Def::hz(concat!("s", $n, "_q"), "Q", 0.1, 20.0, 0.707).on_page(concat!("Side filter ", $n)),
        Def::pick(concat!("s", $n, "_slope"), "Slope", &["6 dB/oct", "12 dB/oct", "18 dB/oct", "24 dB/oct", "36 dB/oct", "48 dB/oct"], 1).on_page(concat!("Side filter ", $n)),
        Def::pick(concat!("s", $n, "_place"), "Place", &["All", "Middle", "Sides"], 0).on_page(concat!("Side filter ", $n)),
    ] ),*] };
}

const ROWS: [[Def; PER]; FILTERS] = filters!(1 2 3 4 5 6);

const fn join() -> [Def; FIRST + FILTERS * PER] {
    let mut all = [global::DEFS[0]; FIRST + FILTERS * PER];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < FIRST { global::DEFS[i] } else { ROWS[(i - FIRST) / PER][(i - FIRST) % PER] };
        i += 1;
    }
    all
}

pub const DEFS: &[Def] = &join();

/// What the window reads.
pub mod cell {
    pub const COLUMNS: usize = 460;
    /// Three rings: level before, level after, and how much is taken away.
    pub const IN: usize = 0;
    pub const OUT: usize = IN + COLUMNS;
    pub const LESS: usize = OUT + COLUMNS;
    pub const HEAD: usize = LESS + COLUMNS;
    pub const NOW: usize = HEAD + 1;
    pub const LEVEL: usize = HEAD + 2;
    pub const THRESHOLD: usize = HEAD + 3;
    pub const MAKEUP: usize = HEAD + 4;
    pub const NEED: usize = HEAD + 5;
    pub const TOLD: usize = HEAD + 6;
    pub const RATE: usize = HEAD + 7;
    pub const SIDE_ON: usize = HEAD + 8;
    pub const LOUD_IN: usize = HEAD + 9;
    pub const LOUD_OUT: usize = HEAD + 10;
    pub const LESS_R: usize = HEAD + 11;
    /// Spectrum of what the compressor hears.
    pub const KEY: usize = HEAD + 16;
}

pub const SPEC: Spec = Spec {
    name: "Compwright",
    id: "compwright",
    tagline: "Compressor with twelve characters, a side filter, colour and a big needle",
    family: wright_core::Family::Effect,
    side: true,
    size: (1120.0, 640.0),
    theme: Theme::new(0xdcd1b4, 0xe9dfc6, 0x2b2620, 0xb8432b)
        .second(0x2f6f73)
        .dim(0x665c4a)
        .line(0xb5a888)
        .glass(0xf6eed8)
        .knob(Knob::Chicken, 0x26231f)
        .surface(Surface::Sheen)
        .faces(Face::Sans, Face::Serif)
        .round(4.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Comp::new(rate, shared)),
    heavy: Some(|order, shared, _| {
        remember(shared, &[order[0], order[1]]);
        Box::new(())
    }),
    face: face::draw,
    ..Spec::BASE
};

/// How the reduction grows above the threshold.
#[derive(Clone, Copy, PartialEq)]
enum Bend {
    /// By the ratio.
    Straight,
    /// Gently at first, by the ratio from some dB on.
    Grow,
    /// By the ratio at first, less and less later.
    Ease,
    /// Turns up what is below the threshold.
    Lift,
    /// Both.
    Both,
}

/// What makes a style.
struct Style {
    bend: Bend,
    /// Length of the average that it hears, in seconds. Zero hears peaks.
    mean: f32,
    /// 1: it hears its own output, so that it is quicker the harder it works.
    back: f32,
    /// A second, short step in the attack lets the first moment pass. As a part of the attack.
    late: f32,
    /// A slow part that holds on: its share, how long it takes to fill and to empty.
    slow: f32,
    fill: f32,
    empty: f32,
    knee: f32,
    /// Lets go by the same number of dB in every moment, which swings audibly.
    even: bool,
}

const fn style(bend: Bend, mean: f32, back: f32, late: f32, slow: [f32; 3], knee: f32) -> Style {
    Style { bend, mean, back, late, slow: slow[0], fill: slow[1], empty: slow[2], knee, even: false }
}

const TABLE: [Style; 12] = [
    style(Bend::Straight, 0.0, 0.0, 0.0, [0.0, 1.0, 1.0], 0.0),
    style(Bend::Straight, 0.0, 0.3, 0.45, [0.0, 1.0, 1.0], 0.0),
    style(Bend::Straight, 0.003, 0.4, 0.0, [0.5, 0.25, 0.7], 6.0),
    style(Bend::Straight, 0.025, 0.0, 0.0, [0.6, 0.4, 1.2], 6.0),
    style(Bend::Straight, 0.005, 1.0, 0.15, [0.35, 0.5, 1.0], 3.0),
    style(Bend::Straight, 0.0, 1.0, 0.0, [0.3, 0.15, 0.4], 0.0),
    style(Bend::Ease, 0.010, 1.0, 0.0, [0.5, 0.6, 2.5], 10.0),
    style(Bend::Grow, 0.004, 1.0, 0.2, [0.45, 0.5, 1.8], 6.0),
    style(Bend::Ease, 0.020, 0.0, 0.0, [0.4, 0.3, 0.9], 18.0),
    Style { even: true, ..style(Bend::Straight, 0.002, 0.0, 0.0, [0.0, 1.0, 1.0], 0.0) },
    style(Bend::Lift, 0.010, 0.0, 0.0, [0.0, 1.0, 1.0], 6.0),
    style(Bend::Both, 0.005, 0.0, 0.0, [0.0, 1.0, 1.0], 3.0),
];

/// The settings that decide about the curve.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Law {
    pub style: usize,
    pub threshold: f32,
    pub ratio: f32,
    pub knee: f32,
    pub range: f32,
}

/// Distance between the two thresholds of the style that works both ways.
const GAP: f32 = 12.0;

/// How far a level lies above a threshold with a soft corner, and how much of it counts there.
#[inline]
fn corner(over: f32, knee: f32) -> (f32, f32) {
    if 2.0 * over <= -knee {
        (0.0, 0.0)
    } else if 2.0 * over < knee {
        let t = over + 0.5 * knee;
        (t * t / (2.0 * knee), t / knee)
    } else {
        (over, 1.0)
    }
}

impl Law {
    pub fn read(v: impl Fn(usize) -> f32) -> Law {
        let style = (v(P::STYLE as usize) as usize).min(11);
        Law {
            style,
            threshold: v(P::THRESHOLD as usize),
            ratio: v(P::RATIO as usize),
            knee: (v(P::KNEE as usize) + TABLE[style].knee).min(72.0),
            range: v(P::RANGE as usize),
        }
    }

    /// Most that the style can add.
    #[inline]
    fn top(&self) -> f32 {
        if matches!(TABLE[self.style].bend, Bend::Lift | Bend::Both) { self.range.min(30.0) } else { 0.0 }
    }

    /// Gain in dB for a level in dB, and how much of the ratio works there.
    #[inline]
    fn gain(&self, level: f32) -> (f32, f32) {
        let slope = 1.0 - 1.0 / self.ratio;
        let bend = TABLE[self.style].bend;
        if bend == Bend::Lift || bend == Bend::Both {
            let low = self.threshold - if bend == Bend::Both { GAP } else { 0.0 };
            let (under, part) = corner(low - level, self.knee);
            // Silence and hiss stay where they are.
            let up = (slope * under).min(self.top()).min((level + 84.0).max(0.0));
            if bend == Bend::Lift {
                return (up, slope * part);
            }
            let (over, part) = corner(level - self.threshold, self.knee);
            return (up - (slope * over).min(self.range), slope * part);
        }
        let (over, part) = corner(level - self.threshold, self.knee);
        let (less, local) = match bend {
            Bend::Grow => {
                let e = (-over / 8.0).exp();
                (slope * (over - 8.0 * (1.0 - e)), slope * (1.0 - e))
            }
            Bend::Ease => {
                let k = 1.0 / (1.0 + over / 60.0);
                (slope * over * k, slope * k * k)
            }
            _ => (slope * over, slope),
        };
        (-less.min(self.range), local * part)
    }

    /// What comes out for a level that goes in, both in dB, without the makeup gain.
    pub fn out(&self, level: f32) -> f32 {
        level + self.gain(level).0
    }

    /// Gain that gives music back the power that it loses: for levels that lie around -14 dB.
    pub fn makeup(&self) -> f32 {
        let (mut before, mut after) = (0.0f32, 0.0f32);
        for k in 0..24 {
            let l = -48.0 + 2.0 * k as f32;
            let w = (-((l + 14.0) / 9.0).powi(2) * 0.5).exp() * 10f32.powf(l / 10.0);
            before += w;
            after += w * 10f32.powf(self.gain(l).0 / 10.0);
        }
        // Not all of it: the first moment of every hit passes before the compressor has it.
        (8.0 * (before / after.max(1e-9)).log10()).clamp(-30.0, 30.0)
    }
}

/// Coefficients per sample at the inner rate.
#[derive(Clone, Copy, Default)]
struct Speed {
    mean: f32,
    attack: f32,
    release: f32,
    hold: f32,
    late: f32,
    fill: f32,
    empty: f32,
    slow: f32,
    back: f32,
    /// In dB per sample, for the style that lets go evenly.
    even: f32,
}

/// The part that follows one level.
#[derive(Clone, Copy, Default)]
struct Hand {
    power: f32,
    /// Reduction with an instant attack.
    peak: f32,
    held: f32,
    grip: f32,
    slow: f32,
    late: f32,
}

impl Hand {
    /// Power of the key in, gain in dB out.
    #[inline]
    fn turn(&mut self, power: f32, law: &Law, top: f32, s: &Speed) -> f32 {
        // A mean of a sine is 3 dB below its peak, and the threshold means peaks.
        let level = if s.mean > 0.0 {
            self.power += (power - self.power) * s.mean;
            4.342_945 * (2.0 * self.power).max(1e-12).ln()
        } else {
            4.342_945 * power.max(1e-12).ln()
        };
        let (gain, local) = law.gain(level);
        let want = top - gain;
        // What hears its own output works faster by the ratio that is at work.
        let quick = 1.0 + s.back * (1.0 / (1.0 - local).max(0.05) - 1.0);
        if want >= self.peak {
            self.peak = want;
            self.held = s.hold;
        } else if self.held > 0.0 {
            self.held -= 1.0;
        } else if s.even > 0.0 {
            self.peak = (self.peak - s.even).max(want);
        } else {
            self.peak += (want - self.peak) * s.release;
        }
        if self.peak > self.grip {
            // What was turned up has to be back before a loud moment is over.
            let quick = if self.grip < top { quick * 8.0 } else { quick };
            self.grip += (self.peak - self.grip) * (s.attack * quick).min(1.0);
        } else {
            self.grip = self.peak;
        }
        let mut out = self.grip;
        if s.slow > 0.0 {
            self.slow += (self.grip - self.slow) * if self.grip > self.slow { s.fill } else { s.empty };
            out = out.max(self.slow * s.slow);
        }
        if s.late < 1.0 {
            self.late += (out - self.late) * s.late;
            out = self.late;
        }
        top - out
    }
}

pub struct Comp {
    rate: f32,
    lag: Lag,
    past: Vec<[f32; 2]>,
    past_at: usize,
    /// For the inner rate (size - 1): both channels, and what the compressor hears.
    overs: Later<[Over; 4]>,
    hands: [Hand; 2],
    paint: Paint,
    filters: [(Tune8, [Cell; 4], usize); FILTERS],
    law: Law,
    makeup: f32,
    makeup_now: f32,
    usual: f32,
    pulse: usize,
    beat: f64,
    scope: Later<Scope>,
    dc: [[f32; 2]; 2],
    column: [f32; 3],
    filled: usize,
    head: usize,
    needle: [f32; 2],
    loud: [f32; 2],
}

/// Settings a side filter was built for.
type Tune8 = [f32; 7];

const SLOPES: [usize; 6] = [1, 2, 3, 4, 6, 8];

/// The curve of the side filter as the window draws it.
pub fn side_chain(i: usize, v: impl Fn(usize) -> f32) -> Option<crate::kit::design::Chain> {
    let get = |s: S| v(at(i, s));
    (get(S::ON) > 0.5).then(|| {
        chain(
            Shape::of(get(S::SHAPE) as usize),
            get(S::FREQ) as f64,
            get(S::GAIN) as f64,
            get(S::Q) as f64,
            SLOPES[(get(S::SLOPE) as usize).min(5)],
        )
    })
}

impl Comp {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let [look, over] = remembered::<2>(shared);
        shared.probe[cell::RATE].set(rate);
        for c in &shared.probe[cell::IN..cell::LESS] {
            c.set(-90.0);
        }
        for c in &shared.probe[cell::LESS..cell::HEAD] {
            c.set(0.0);
        }
        Self {
            rate,
            lag: Lag::new(ahead(look, rate) + Over::latency(over as usize)),
            past: vec![[0.0; 2]; ahead(6.0, rate) + SLICE],
            past_at: 0,
            overs: Later::new(|k| std::array::from_fn(|_| Over::new(k - 1))),
            hands: [Hand::default(); 2],
            paint: Paint::default(),
            filters: [([f32::NAN; 7], [Cell::default(); 4], 0); FILTERS],
            law: Law { ratio: 1.0, ..Law::default() },
            makeup: 0.0,
            makeup_now: f32::NAN,
            usual: -20.0,
            pulse: 0,
            beat: 0.0,
            scope: Later::new(move |_| Scope::new(rate, 0)),
            dc: [[0.0; 2]; 2],
            column: [-90.0, -90.0, 0.0],
            filled: 0,
            head: 0,
            needle: [0.0; 2],
            loud: [0.0; 2],
        }
    }

    /// What the compressor hears, filtered.
    fn listen(&mut self, key: &mut [[f64; 2]], v: &Values) {
        for i in 0..FILTERS {
            let now: Tune8 = std::array::from_fn(|k| v[at(i, S::ON) + k]);
            let (was, cells, used) = &mut self.filters[i];
            if now != *was {
                let fresh = !(was[0] > 0.5);
                *was = now;
                *used = 0;
                if let Some(c) = side_chain(i, |k| v[k]) {
                    let mut t = [Tune::PASS; 8];
                    *used = digital(&c, &Grid::new(now[2] as f64, now[4] as f64, self.rate as f64), false, &mut t).min(4);
                    for (c, t) in cells.iter_mut().zip(t) {
                        if fresh {
                            c.clear();
                            c.jump(t);
                        } else {
                            c.set(t);
                        }
                    }
                }
            }
            if *used == 0 {
                continue;
            }
            let place = now[6] as usize;
            if place == 0 {
                cells[..*used].iter_mut().for_each(|c| c.run(key));
                continue;
            }
            // Middle or sides alone.
            let mut one = [[0f64; 1]; SLICE];
            let n = key.len();
            let sign = if place == 1 { 1.0 } else { -1.0 };
            for (o, k) in one.iter_mut().zip(key.iter()) {
                o[0] = 0.5 * (k[0] + sign * k[1]);
            }
            let was = one;
            cells[..*used].iter_mut().for_each(|c| c.run(&mut one[..n]));
            for ((k, a), b) in key.iter_mut().zip(&one).zip(&was) {
                let d = a[0] - b[0];
                *k = [k[0] + d, k[1] + sign * d];
            }
        }
    }
}

fn ahead(look: f32, rate: f32) -> usize {
    (LOOKS[(look as usize).min(6)] * rate).round() as usize
}

impl Engine for Comp {
    fn event(&mut self, event: Event, v: &Values, _ctx: &mut Ctx) {
        if matches!(event, Event::On { .. }) && v.pick(P::TRIGGER) == 3 {
            self.pulse = (self.rate * 0.01) as usize;
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let slice = rate / n as f32;
        let (look, over) = (v.pick(P::LOOK), v.pick(P::OVER).min(crate::kit::over::MOST));
        // The old one works on until the new one is there.
        self.overs.need(over + 1);
        let mut order = [0.0; ORDER];
        (order[0], order[1]) = (look as f32, over as f32);
        ctx.order(order);
        let over = self.overs.size().max(1) - 1;

        // ---- what it hears ----
        let trigger = v.pick(P::TRIGGER);
        let gain = db(v[P::SIDE_GAIN]) as f64;
        let mut key = [[0f64; 2]; SLICE];
        let step = [4.0, 2.0, 1.0, 0.5, 0.25][v.pick(P::BEAT).min(4)];
        for k in 0..n {
            key[k] = match (trigger, io.side) {
                (0, _) => [io.l[k] as f64 * gain, io.r[k] as f64 * gain],
                (1, Some((l, r))) => [l[k] as f64 * gain, r[k] as f64 * gain],
                (1, None) => [0.0; 2],
                _ => {
                    let beat = (ctx.beat + k as f64 * ctx.beats_per_sample()) / step;
                    if trigger == 2 && beat.floor() != self.beat {
                        self.beat = beat.floor();
                        self.pulse = (rate * 0.01) as usize;
                    }
                    let on = self.pulse > 0;
                    self.pulse = self.pulse.saturating_sub(1);
                    [on as u8 as f64; 2]
                }
            };
        }
        if trigger < 2 {
            self.listen(&mut key[..n], v);
        }
        self.scope.show(ctx.watched());
        if let Some(scope) = self.scope.get() {
            scope.fall = 1.5;
            for k in &key[..n] {
                if scope.push(k[0] as f32, k[1] as f32) {
                    for (i, l) in scope.level.iter().enumerate() {
                        ctx.probe(cell::KEY + i, *l);
                    }
                }
            }
        }
        let loudest = key[..n].iter().fold(0f64, |m, k| m.max(k[0].abs()).max(k[1].abs())) as f32;
        let loudest = to_db(loudest.max(1e-6));
        if loudest > -60.0 {
            self.usual += (loudest - self.usual) * glide(2.0, slice);
        }

        // ---- the law ----
        let mut law = Law::read(|i| v[i]);
        if v.on(P::AUTO_THRESHOLD) {
            law.threshold = (law.threshold + self.usual + 12.0).clamp(-70.0, 6.0);
        }
        if law != self.law {
            self.law = law;
            // The makeup belongs to the settings, not to the music, so that it never moves by itself.
            self.makeup = if v.on(P::AUTO_THRESHOLD) { Law { threshold: v[P::THRESHOLD], ..law }.makeup() } else { law.makeup() };
        }
        let s = &TABLE[law.style];
        let fast = rate * (1 << over) as f32;
        let auto = v.on(P::AUTO_RELEASE);
        let release = v[P::RELEASE] * if auto { 0.5 } else { 1.0 };
        let speed = Speed {
            mean: if s.mean > 0.0 { glide(s.mean, fast) } else { 0.0 },
            attack: glide(v[P::ATTACK], fast),
            release: glide(release, fast),
            hold: v[P::HOLD] * fast,
            late: if s.late > 0.0 { glide(v[P::ATTACK] * s.late, fast) } else { 1.0 },
            fill: glide(s.fill, fast),
            empty: glide(if auto { s.empty.max(release * 6.0).max(1.0) } else { s.empty * (v[P::RELEASE] / 0.12).clamp(0.3, 4.0) }, fast),
            slow: if auto { s.slow.max(0.6) } else { s.slow },
            back: s.back,
            even: if s.even { 12.0 / (release * fast) } else { 0.0 },
        };

        // ---- the sound, late enough to know what comes ----
        let place = v.pick(P::PLACE);
        let ahead = ahead(look as f32, rate);
        let size = self.past.len();
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        let (mut ka, mut kb) = ([0f32; SLICE], [0f32; SLICE]);
        let mut in_peak = 0f32;
        for k in 0..n {
            in_peak = in_peak.max(io.l[k].abs()).max(io.r[k].abs());
            self.past[self.past_at] = [io.l[k], io.r[k]];
            let [l, r] = self.past[(self.past_at + size - ahead) % size];
            self.past_at = (self.past_at + 1) % size;
            let [kl, kr] = key[k].map(|x| x as f32);
            (a[k], b[k], ka[k], kb[k]) =
                if place == 0 { (l, r, kl, kr) } else { (0.5 * (l + r), 0.5 * (l - r), 0.5 * (kl + kr), 0.5 * (kl - kr)) };
        }
        let one_hand = place == 0 && v[P::LINK] > 0.995;
        let link = if place == 3 { 0.0 } else { v[P::LINK] };
        let mix = v[P::MIX];
        let (color, first) = (v.pick(P::COLOR), v.pick(P::COLOR_FIRST) == 0);
        let heat = db(v[P::HEAT]);
        let k = glide(1.0 / (TAU * if color == 3 { 3000.0 } else { 160.0 }), fast);
        let makeup = v[P::GAIN] + if v.on(P::AUTO_GAIN) { self.makeup } else { 0.0 };
        if self.makeup_now.is_nan() {
            self.makeup_now = makeup;
        }
        let from = db(self.makeup_now);
        self.makeup_now += (makeup - self.makeup_now) * glide(0.02, slice);
        let to = db(self.makeup_now);
        let top = law.top();
        let Some([oa, ob, oka, okb]) = self.overs.get() else {
            return;
        };
        let (fa, fb, fka, fkb) = (oa.up(&a[..n]), ob.up(&b[..n]), oka.up(&ka[..n]), okb.up(&kb[..n]));
        let all = fa.len();
        let mut least = [0f32; 2];
        for i in 0..all {
            let (dry_a, dry_b) = (fa[i], fb[i]);
            let (pa, pb) = (fka[i] * fka[i], fkb[i] * fkb[i]);
            let (ga, gb) = if one_hand {
                let g = self.hands[0].turn(pa.max(pb), &law, top, &speed);
                self.hands[1] = self.hands[0];
                (g, g)
            } else {
                let most = if place == 0 { pa.max(pb) } else { 0.0 };
                let (pa, pb) = if place == 0 { (pa + (most - pa) * link, pb + (most - pb) * link) } else { (pa, pb) };
                (self.hands[0].turn(pa, &law, top, &speed), self.hands[1].turn(pb, &law, top, &speed))
            };
            let (ga, gb) = match place {
                1 => (ga, 0.0),
                2 => (0.0, gb),
                _ => (ga, gb),
            };
            least = [if ga.abs() > least[0].abs() { ga } else { least[0] }, if gb.abs() > least[1].abs() { gb } else { least[1] }];
            let (mut x, mut y) = (dry_a, dry_b);
            if color > 0 && first {
                (x, y) = (self.paint.dab(color, x, 0, heat, k), self.paint.dab(color, y, 1, heat, k));
            }
            let up = from + (to - from) * i as f32 / all as f32;
            (x, y) = (x * (ga * 0.115_129_25).exp() * up, y * (gb * 0.115_129_25).exp() * up);
            if color > 0 && !first {
                (x, y) = (self.paint.dab(color, x, 0, heat, k), self.paint.dab(color, y, 1, heat, k));
            }
            fa[i] = dry_a + (x - dry_a) * mix;
            fb[i] = dry_b + (y - dry_b) * mix;
        }
        oa.down(&mut a[..n]);
        ob.down(&mut b[..n]);
        // The keys only go up; their way down is not needed.

        let mut out = [[0f64; 2]; SLICE];
        let listen = v.on(P::LISTEN);
        let block = glide(1.0 / (TAU * 4.0), rate);
        let mut out_peak = 0f32;
        for k in 0..n {
            let (mut l, mut r) = if place == 0 { (a[k], b[k]) } else { (a[k] + b[k], a[k] - b[k]) };
            if color == 1 {
                // A bent wave is not centred any more.
                for (c, x) in [&mut l, &mut r].into_iter().enumerate() {
                    self.dc[c][0] += (*x - self.dc[c][0]) * block;
                    *x -= self.dc[c][0];
                }
            }
            if listen {
                (l, r) = (key[k][0] as f32, key[k][1] as f32);
            }
            out_peak = out_peak.max(l.abs()).max(r.abs());
            out[k] = [l as f64, r as f64];
        }
        self.lag.need(ahead + Over::latency(over));
        self.lag.run(&mut out[..n]);
        for k in 0..n {
            (io.l[k], io.r[k]) = (out[k][0].clamp(-50.0, 50.0) as f32, out[k][1].clamp(-50.0, 50.0) as f32);
        }

        // ---- the instruments ----
        let work = if least[1].abs() > least[0].abs() { least[1] } else { least[0] };
        for c in 0..2 {
            self.needle[c] += (least[c] - self.needle[c]) * glide(0.045, slice);
        }
        for (l, p) in self.loud.iter_mut().zip([in_peak, out_peak]) {
            *l += (p * p - *l) * glide(0.15, slice);
        }
        self.column = [
            self.column[0].max(to_db(in_peak.max(1e-6))),
            self.column[1].max(to_db(out_peak.max(1e-6))),
            if work.abs() > self.column[2].abs() { work } else { self.column[2] },
        ];
        self.filled += n;
        if self.filled as f32 >= [2.0, 5.0, 10.0, 20.0][v.pick(P::SPEED).min(3)] * rate / cell::COLUMNS as f32 {
            for (row, x) in [cell::IN, cell::OUT, cell::LESS].into_iter().zip(self.column) {
                ctx.probe(row + self.head, x);
            }
            self.head = (self.head + 1) % cell::COLUMNS;
            ctx.probe(cell::HEAD, self.head as f32);
            self.column = [-120.0, -120.0, 0.0];
            self.filled = 0;
        }
        for (i, x) in [
            (cell::NOW, self.needle[0]),
            (cell::LESS_R, self.needle[1]),
            (cell::LEVEL, loudest),
            (cell::THRESHOLD, law.threshold),
            (cell::MAKEUP, self.makeup_now),
            (cell::NEED, self.lag.latency() as f32),
            (cell::TOLD, self.lag.told() as f32),
            (cell::SIDE_ON, io.side.is_some() as u8 as f32),
            (cell::LOUD_IN, 0.5 * to_db(self.loud[0].max(1e-9))),
            (cell::LOUD_OUT, 0.5 * to_db(self.loud[1].max(1e-9))),
        ] {
            ctx.probe(i, x);
        }
    }

    fn latency(&self) -> usize {
        self.lag.latency()
    }

    fn receive(&mut self, _new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        None
    }
}

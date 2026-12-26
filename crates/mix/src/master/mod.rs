//! Loudwright: everything that tells how a master stands beside finished records, and the chain
//! that brings it there: equaliser, four bands, width, colour and a limiter, set by hand or by
//! an assistant that listens first.

pub mod assist;
mod face;
pub mod reference;
mod sounds;

use crate::band::{Law, THROUGH};
use crate::eq::Plan;
use crate::kit::bs1770::{Meter, TruePeak, filters};
use crate::kit::design::{Cell, Grid, Shape, Tune, digital};
use crate::kit::limiter::{Limiter, MANNERS, Set};
use crate::kit::over::{Detour, Over};
use crate::kit::paint::Paint;
use crate::kit::scope::{DOTS, FLOOR, Scope, dot_hz};
use crate::kit::split::{MOST, Slice, Tree};
use crate::limit::STYLES;
use reference::{FACTS, LOAD, SLOTS, SOUND, Track};
use std::any::Any;
use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Io, ORDER, SLICE, Shared, Spec, Values};
use wright_dsp::filters::Biquad;
use wright_dsp::store::Later;
use wright_dsp::{db, glide, to_db};

/// Bands of the equaliser, and parts of the spectrum with their own level and width.
pub const BANDS: usize = 8;
pub const PARTS: usize = 4;

const GENRES: &[&str] = &[
    "Pop",
    "Hip-hop",
    "Dance",
    "Drum and bass",
    "Rock",
    "Metal",
    "Rhythm and blues",
    "Singer and guitar",
    "Jazz",
    "Orchestra",
    "Film",
    "Lo-fi",
    "Speech",
    "Even in every octave",
];

mod global {
    use super::{GENRES, STYLES};
    use wright_core::{Curve, Def, Unit, params};
    params! { P {
        "Listening" {
            LISTEN = Def::pick("listen", "Hear", &["Master", "Before", "Reference"], 0).personal(),
            MATCH = Def::switch("match", "Equally loud", true).personal(),
            GOAL = Def::pick("goal", "Goal", &["Streaming", "Streaming, soft", "Streaming, loud", "Broadcast Europe", "Broadcast America", "Podcast", "Club", "Disc", "Film"], 0).personal(),
            AIM = Def::pick("aim", "Kind of music", GENRES, 0).personal(),
            LIKE = Def::switch("like", "Like the reference", false).personal(),
            STRENGTH = Def::pct("strength", "Strength", 0.7).personal(),
            COMPARE = Def::pick("compare", "Compared with", &["Nothing", "Kind of music", "Reference"], 1).personal(),
            SPEED = Def::pick("speed", "Time", &["10 s", "30 s", "1 min", "3 min"], 0).personal()
        }
        "Reference" {
            SLOT = Def::pick("slot", "Reference", &["1", "2", "3", "4"], 0).personal(),
            START = Def::pct("start", "Starts at", 0.0).personal(),
            LENGTH = Def::secs("length", "Loop", 0.5, 16.0, 16.0).personal(),
            FOLLOW = Def::switch("follow", "Runs with the song", false).personal()
        }
        "Equaliser" {
            TONE_ON = Def::switch("tone_on", "Equaliser", true)
        }
        "Four bands" {
            PARTS_ON = Def::switch("parts_on", "Four bands", true),
            X1 = Def::hz("x1", "First border", 40.0, 500.0, 120.0),
            X2 = Def::hz("x2", "Second border", 200.0, 4000.0, 1000.0),
            X3 = Def::hz("x3", "Third border", 1500.0, 16_000.0, 5500.0),
            ATTACK = Def::num("attack", "Attack", 0.1, 10.0, 1.0, Unit::Percent).curved(Curve::Log),
            RELEASE = Def::num("release", "Release", 0.1, 10.0, 1.0, Unit::Percent).curved(Curve::Log)
        }
        "Colour" {
            KIND = Def::pick("color", "Colour", &["None", "Tube", "Diode", "Bright", "Iron"], 0),
            HEAT = Def::db("heat", "Heat", 0.0, 24.0, 6.0),
            COLOR_MIX = Def::pct("color_mix", "Colour mix", 0.5)
        }
        "Limiter" {
            LIMIT_ON = Def::switch("limit_on", "Limiter", true),
            GAIN = Def::db("gain", "Gain", -12.0, 24.0, 0.0),
            CEILING = Def::db("ceiling", "Ceiling", -12.0, 0.0, -1.0),
            STYLE = Def::pick("style", "Style", STYLES, 0),
            LET_GO = Def::secs("let_go", "Limiter release", 0.01, 2.0, 0.250)
        }
    } }
}
pub use global::P;

/// A band of the equaliser.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum T {
    ON,
    SHAPE,
    FREQ,
    GAIN,
    Q,
}

/// One of the four parts.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum D {
    HIGH,
    ABOVE,
    LOW,
    BELOW,
    GAIN,
    WIDE,
}

const TONE: usize = global::DEFS.len();
const PART: usize = TONE + BANDS * 5;
const ALL: usize = PART + PARTS * 6;

pub const fn tone(band: usize, t: T) -> usize {
    TONE + band * 5 + t as usize
}

pub const fn part(k: usize, d: D) -> usize {
    PART + k * 6 + d as usize
}

macro_rules! tones {
    ($($n:literal $f:literal)*) => { [$( [
        Def::switch(concat!("t", $n, "_on"), "On", false).on_page(concat!("Tone ", $n)),
        Def::pick(concat!("t", $n, "_shape"), "Shape", &["Bell", "Low shelf", "Low cut", "High shelf", "High cut"], 0).on_page(concat!("Tone ", $n)),
        Def::hz(concat!("t", $n, "_freq"), "Frequency", 20.0, 20_000.0, $f).on_page(concat!("Tone ", $n)),
        Def::db(concat!("t", $n, "_gain"), "Gain", -15.0, 15.0, 0.0).on_page(concat!("Tone ", $n)),
        Def::hz(concat!("t", $n, "_q"), "Q", 0.2, 12.0, 0.8).on_page(concat!("Tone ", $n)),
    ] ),*] };
}

macro_rules! parts {
    ($($n:literal)*) => { [$( [
        Def::db(concat!("p", $n, "_high"), "Upper line", -60.0, 0.0, -20.0).on_page(concat!("Part ", $n)),
        Def::both(concat!("p", $n, "_above"), "Above it", 0.0).on_page(concat!("Part ", $n)),
        Def::db(concat!("p", $n, "_low"), "Lower line", -80.0, 0.0, -45.0).on_page(concat!("Part ", $n)),
        Def::both(concat!("p", $n, "_below"), "Below it", 0.0).on_page(concat!("Part ", $n)),
        Def::db(concat!("p", $n, "_gain"), "Gain", -12.0, 12.0, 0.0).on_page(concat!("Part ", $n)),
        Def::num(concat!("p", $n, "_wide"), "Width", 0.0, 2.0, 1.0, wright_core::Unit::Percent).on_page(concat!("Part ", $n)),
    ] ),*] };
}

const TONES: [[Def; 5]; BANDS] = tones!(1 60.0 2 120.0 3 300.0 4 800.0 5 2000.0 6 4000.0 7 8000.0 8 12_000.0);
const FOUR: [[Def; 6]; PARTS] = parts!(1 2 3 4);

const fn join() -> [Def; ALL] {
    let mut all = [global::DEFS[0]; ALL];
    let mut i = 0;
    while i < ALL {
        all[i] = if i < TONE {
            global::DEFS[i]
        } else if i < PART {
            TONES[(i - TONE) / 5][(i - TONE) % 5]
        } else {
            FOUR[(i - PART) / 6][(i - PART) % 6]
        };
        i += 1;
    }
    all
}

pub const DEFS: &[Def] = &join();

const SHAPES: [Shape; 5] = [Shape::Bell, Shape::LowShelf, Shape::LowCut, Shape::HighShelf, Shape::HighCut];

/// What a band of the equaliser does.
pub fn plan(k: usize, v: impl Fn(usize) -> f32) -> Plan {
    let get = |t: T| v(tone(k, t));
    let shape = SHAPES[(get(T::SHAPE) as usize).min(4)];
    let cut = matches!(shape, Shape::LowCut | Shape::HighCut);
    Plan {
        on: get(T::ON) > 0.5 && v(P::TONE_ON as usize) > 0.5,
        shape,
        freq: get(T::FREQ),
        gain: if cut { 0.0 } else { get(T::GAIN) },
        q: get(T::Q),
        slope: if cut { 4 } else { 2 },
        place: 0,
    }
}

/// The law of one part.
pub fn law(k: usize, v: impl Fn(usize) -> f32) -> Law {
    let get = |d: D| v(part(k, d));
    Law {
        high: get(D::HIGH),
        above: get(D::ABOVE),
        low: get(D::LOW).min(get(D::HIGH)),
        below: get(D::BELOW),
        knee: 8.0,
        range: 18.0,
        amount: if v(P::PARTS_ON as usize) > 0.5 { 1.0 } else { 0.0 },
    }
}

/// Borders of the parts, in order.
pub fn borders(v: impl Fn(usize) -> f32) -> [f32; PARTS - 1] {
    let a = v(P::X1 as usize);
    let b = v(P::X2 as usize).max(a * 1.3);
    [a, b, v(P::X3 as usize).max(b * 1.3)]
}

/// What the window and the assistant read.
pub mod cell {
    use super::{DOTS, PARTS};
    pub const OUT: usize = 0;
    /// Mean spectrum of what the assistant has heard.
    pub const HEARD: usize = DOTS;
    /// Columns of the waterfall, five steps of 3 dB in one number.
    pub const FALL: usize = 2 * DOTS;
    pub const FALL_COLUMNS: usize = 68;
    pub const FALL_ROWS: usize = 80;
    /// Middle and sides of single samples, twelve bits each in one number.
    pub const XY: usize = FALL + FALL_COLUMNS * FALL_ROWS / 5;
    pub const XY_COUNT: usize = 200;
    /// Momentary, short and what the limiter takes, eight bits each in one number.
    pub const PAST: usize = XY + XY_COUNT;
    pub const PAST_COUNT: usize = 200;
    pub const HEADS: usize = PAST + PAST_COUNT;
    pub const FALL_HEAD: usize = HEADS;
    pub const XY_HEAD: usize = HEADS + 1;
    pub const PAST_HEAD: usize = HEADS + 2;
    pub const MOMENT: usize = HEADS + 3;
    pub const SHORT: usize = HEADS + 4;
    pub const WHOLE: usize = HEADS + 5;
    pub const RANGE: usize = HEADS + 6;
    pub const TOP: usize = HEADS + 7;
    pub const MOST_SHORT: usize = HEADS + 8;
    pub const MOST_MOMENT: usize = HEADS + 9;
    pub const TIME: usize = HEADS + 10;
    pub const PEAK_L: usize = HEADS + 11;
    pub const PEAK_R: usize = HEADS + 12;
    pub const LESS: usize = HEADS + 13;
    /// For all together, then for each part.
    pub const TOGETHER: usize = HEADS + 14;
    pub const BALANCE: usize = TOGETHER + 1 + PARTS;
    pub const LEVEL: usize = BALANCE + 1;
    pub const MOVE: usize = LEVEL + PARTS;
    pub const RATE: usize = MOVE + PARTS;
    pub const REF_ON: usize = RATE + 1;
    pub const REF_AT: usize = RATE + 2;
    pub const MATCHED: usize = RATE + 3;
    /// From the window: starts the measurement again when it changes.
    pub const AGAIN: usize = RATE + 4;
    /// From the window: 1 while the assistant shall listen.
    pub const ASK: usize = RATE + 5;
    pub const ASKED: usize = RATE + 6;
    pub const H_LOUD: usize = RATE + 7;
    pub const H_TOP: usize = RATE + 8;
    pub const H_SIDE: usize = RATE + 9;
    pub const H_HALF: usize = H_SIDE + PARTS;
    pub const H_LOUDEST: usize = H_HALF + PARTS;
}

pub const SPEC: Spec = Spec {
    name: "Loudwright",
    id: "loudwright",
    tagline: "Meters, reference tracks and a mastering chain with an assistant that listens first",
    family: wright_core::Family::Effect,
    size: (1200.0, 700.0),
    theme: Theme::new(0x2c3330, 0x39423d, 0xdfe9e1, 0x74f5a2)
        .second(0xffb545)
        .dim(0x9aaaa0)
        .line(0x55625b)
        .glass(0x06110b)
        .knob(Knob::Metal, 0xaab4ae)
        .faces(Face::Mono, Face::Mono)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Master::new(rate, shared)),
    heavy: Some(heavy),
    face: face::draw,
    ..Spec::BASE
};

/// Measures recordings that were just loaded, and gets the chosen one ready.
fn heavy(order: &[f32; ORDER], shared: &Shared, rate: f32) -> Box<dyn Any + Send> {
    for k in 0..SLOTS {
        if let Some(table) = shared.array(LOAD[k]).filter(|t| !t.is_empty()) {
            shared.set_array(LOAD[k], Vec::new());
            if let Some((sound, facts)) = reference::pack(&table) {
                shared.set_array(SOUND[k], sound);
                shared.set_array(FACTS[k], facts);
            }
        }
    }
    let slot = (order[0] as usize).min(SLOTS - 1);
    let loudness = shared.array(FACTS[slot]).and_then(|t| reference::facts(&t).map(|(f, _)| f.kept));
    let sound = shared.array(SOUND[slot]).and_then(|t| reference::unpack(&t, rate));
    match (loudness, sound) {
        (Some(loudness), Some(sound)) => Box::new(Track { slot, sound, loudness }),
        _ => Box::new(Track { slot, sound: Default::default(), loudness: -70.0 }),
    }
}

/// Inner rate of the colour: four times.
const INNER: usize = 2;

pub fn latency(rate: f32) -> usize {
    Over::latency(INNER) + Limiter::latency(rate)
}

const PIECE: usize = 8;

/// Level of a part, and its gain.
#[derive(Clone, Copy)]
struct Hand {
    power: [f32; 2],
    level: f32,
    gain: f32,
}

impl Hand {
    fn run(&mut self, x: &mut [[f64; 2]], law: &Law, mean: f32, attack: f32, release: f32, hurry: f32) -> f32 {
        let mut change = 0.0;
        for piece in x.chunks_mut(PIECE) {
            for x in piece.iter() {
                for c in 0..2 {
                    let x = x[c] as f32;
                    self.power[c] += (x * x - self.power[c]) * mean;
                }
            }
            let level = 4.342_945 * (2.0 * self.power[0].max(self.power[1])).max(1e-12).ln();
            self.level += (level - self.level)
                * if level <= self.level {
                    release
                } else if level - self.level > THROUGH {
                    attack.max(hurry)
                } else {
                    attack
                }
                * piece.len() as f32
                / PIECE as f32;
            change = law.change(self.level);
            let goal = (change * 0.115_129_25).exp();
            let step = (goal - self.gain) / piece.len() as f32;
            for x in piece {
                self.gain += step;
                *x = x.map(|x| x * self.gain as f64);
            }
            self.gain = goal;
        }
        change
    }
}

/// What the assistant collects.
struct Heard {
    on: bool,
    meter: Meter,
    peaks: [TruePeak; 2],
    top: f32,
    tree: Tree,
    power: [f32; PARTS],
    counts: [[u32; 100]; PARTS],
    ways: [[f64; 2]; PARTS],
}

pub struct Master {
    rate: f32,
    latency: usize,
    past: Vec<[f32; 2]>,
    at: usize,
    tones: [([f32; 5], [Cell; 2], usize); BANDS],
    tree: Tree,
    treed: f32,
    hands: [Hand; PARTS],
    over: [Over; 2],
    detour: Detour,
    paint: Paint,
    dc: [f32; 2],
    limiter: Limiter,
    gain: f32,
    meter: Meter,
    peaks: [TruePeak; 2],
    top: f32,
    again: f32,
    out: Later<Scope>,
    heard: Box<Heard>,
    own: Later<Scope>,
    out_tree: Tree,
    together: [[f64; 3]; PARTS + 1],
    weigh: [[[Biquad; 2]; 2]; 2],
    loud: [f64; 2],
    before_top: f32,
    ways: [f32; 3],
    matched: f32,
    track: Option<Box<Track>>,
    track_at: f64,
    fall: [f32; cell::FALL_ROWS],
    fall_filled: usize,
    fall_head: usize,
    past_filled: usize,
    past_head: usize,
    past_less: f32,
    xy_wait: usize,
    xy_head: usize,
    shown: [f32; 3],
}

impl Master {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let p = &shared.probe;
        for c in &p[cell::OUT..cell::FALL] {
            c.set(FLOOR);
        }
        for c in &p[cell::FALL..cell::HEADS] {
            c.set(0.0);
        }
        for i in [
            cell::MOMENT,
            cell::SHORT,
            cell::WHOLE,
            cell::TOP,
            cell::MOST_SHORT,
            cell::MOST_MOMENT,
            cell::PEAK_L,
            cell::PEAK_R,
            cell::H_LOUD,
            cell::H_TOP,
        ] {
            p[i].set(-70.0);
        }
        for c in &p[cell::TOGETHER..cell::BALANCE] {
            c.set(1.0);
        }
        for c in &p[cell::LEVEL..cell::MOVE] {
            c.set(-120.0);
        }
        p[cell::RATE].set(rate);
        let make = || filters(rate as f64).map(Biquad::new);
        let latency = latency(rate);
        Self {
            rate,
            latency,
            past: vec![[0.0; 2]; latency + SLICE + 1],
            at: 0,
            tones: [([f32::NAN; 5], [Cell::default(); 2], 0); BANDS],
            tree: Tree::new(rate),
            treed: 0.0,
            hands: [Hand { power: [0.0; 2], level: -90.0, gain: 1.0 }; PARTS],
            over: [Over::new(INNER), Over::new(INNER)],
            detour: Detour::default(),
            paint: Paint::default(),
            dc: [0.0; 2],
            limiter: Limiter::new(rate),
            gain: f32::NAN,
            meter: Meter::new(rate),
            peaks: [TruePeak::default(); 2],
            top: 0.0,
            again: 0.0,
            out: Later::new(move |_| Scope::new(rate, 0)),
            heard: Box::new(Heard {
                on: false,
                meter: Meter::new(rate),
                peaks: [TruePeak::default(); 2],
                top: 0.0,
                tree: Tree::new(rate),
                power: [0.0; PARTS],
                counts: [[0; 100]; PARTS],
                ways: [[0.0; 2]; PARTS],
            }),
            own: Later::new(move |_| Scope::new(rate, 1)),
            out_tree: Tree::new(rate),
            together: [[1e-9; 3]; PARTS + 1],
            weigh: [[make(), make()], [make(), make()]],
            loud: [1e-9; 2],
            before_top: 0.0,
            ways: [1.0, 0.0, 0.0],
            matched: 1.0,
            track: None,
            track_at: 0.0,
            fall: [0.0; cell::FALL_ROWS],
            fall_filled: 0,
            fall_head: 0,
            past_filled: 0,
            past_head: 0,
            past_less: 0.0,
            xy_wait: 0,
            xy_head: 0,
            shown: [0.0; 3],
        }
    }

    /// Everything the assistant wants to know about the sound before the chain.
    fn study(&mut self, x: &[[f64; 2]], cuts: &[f32], ctx: &mut Ctx) {
        let ask = ctx.shared.probe[cell::ASK].get() > 0.5;
        let h = &mut *self.heard;
        if ask && !h.on {
            h.meter.reset();
            (h.top, h.power, h.counts, h.ways) = (0.0, [0.0; PARTS], [[0; 100]; PARTS], [[1e-12; 2]; PARTS]);
            if let Some(own) = self.own.get() {
                own.forget();
            }
        }
        h.on = ask;
        self.own.show(ask);
        if let Some(own) = self.own.get() {
            own.adding = ask;
        }
        if !ask {
            return;
        }
        let mut news = false;
        for x in x {
            h.meter.push(x[0], x[1]);
            for c in 0..2 {
                h.top = h.top.max(h.peaks[c].push(x[c] as f32));
            }
            news |= self.own.get().is_some_and(|s| s.push(x[0] as f32, x[1] as f32));
        }
        h.tree.set(cuts, 1);
        let mut parts = [[[0f64; 2]; SLICE]; MOST];
        h.tree.run(x, &mut parts);
        let share = glide(0.010, self.rate / x.len() as f32);
        for (k, p) in parts.iter().enumerate().take(PARTS) {
            let mut most = 0f64;
            let (mut l2, mut r2) = (0f64, 0f64);
            for x in &p[..x.len()] {
                l2 += x[0] * x[0];
                r2 += x[1] * x[1];
                h.ways[k][0] += (0.5 * (x[0] + x[1])).powi(2);
                h.ways[k][1] += (0.5 * (x[0] - x[1])).powi(2);
            }
            most = most.max(l2).max(r2) / x.len() as f64;
            h.power[k] += (most as f32 - h.power[k]) * share;
            let level = 4.342_945 * (2.0 * h.power[k]).max(1e-10).ln();
            h.counts[k][(-level).clamp(0.0, 99.0) as usize] += 1;
        }
        if news && let Some(own) = self.own.peek() {
            let p = &ctx.shared.probe;
            for k in 0..DOTS {
                p[cell::HEARD + k].set(own.mean(k).max(FLOOR));
            }
            for (i, x) in [(cell::ASKED, h.meter.seconds), (cell::H_LOUD, h.meter.integrated()), (cell::H_TOP, to_db(h.top.max(1e-5)))] {
                p[i].set(x);
            }
            for k in 0..PARTS {
                p[cell::H_SIDE + k].set((10.0 * (h.ways[k][1] / h.ways[k][0]).max(1e-9).log10()) as f32);
                // Levels that are passed half of the time and a twentieth of the time, silence left out.
                let all: u32 = h.counts[k][..70].iter().sum();
                for (i, part) in [(cell::H_HALF, 0.5), (cell::H_LOUDEST, 0.05)] {
                    let mut left = (all as f32 * part) as i64;
                    let place = h.counts[k].iter().position(|c| {
                        left -= *c as i64;
                        left < 0
                    });
                    p[i + k].set(place.map_or(-70.0, |x| -(x as f32) - 0.5));
                }
            }
        }
    }
}

impl Engine for Master {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.out.show(ctx.watched());
        let n = io.l.len();
        let rate = self.rate;
        let slice = rate / n as f32;
        let slot = v.pick(P::SLOT).min(SLOTS - 1);
        let mut order = [0.0; ORDER];
        (order[0], order[1]) = (slot as f32, (ctx.shared.changed.load(Relaxed) % 65_536) as f32);
        ctx.order(order);
        let cuts = borders(|i| v[i]);
        let mut x: Slice = [[0.0; 2]; SLICE];
        let size = self.past.len();
        let start = self.at;
        for k in 0..n {
            x[k] = [io.l[k] as f64, io.r[k] as f64];
            self.past[(start + k) % size] = [io.l[k], io.r[k]];
        }
        self.at = (start + n) % size;
        self.study(&x[..n], &cuts, ctx);

        // ---- equaliser ----
        for (b, (was, cells, used)) in self.tones.iter_mut().enumerate() {
            let p = plan(b, |i| v[i]);
            let now = [p.on as u8 as f32, p.shape as usize as f32, p.freq, p.gain, p.q];
            if now != *was {
                let fresh = !(was[0] > 0.5) || was[1] != now[1];
                *was = now;
                *used = 0;
                if p.on {
                    let mut t = [Tune::PASS; crate::kit::design::MOST];
                    *used = digital(&p.chain(0.0), &Grid::new(p.freq as f64, p.q as f64, rate as f64), false, &mut t).min(2);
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
            cells[..*used].iter_mut().for_each(|c| c.run(&mut x[..n]));
        }

        // ---- four parts, only if one of them has something to do ----
        let busy = v.on(P::PARTS_ON)
            && (0..PARTS).any(|k| [D::ABOVE, D::BELOW, D::GAIN].iter().any(|d| v[part(k, *d)] != 0.0) || v[part(k, D::WIDE)] != 1.0);
        if busy || self.treed > 0.0 {
            if self.treed == 0.0 {
                self.tree = Tree::new(rate);
            }
            self.tree.set(&cuts, 1);
            let mut parts = [[[0f64; 2]; SLICE]; MOST];
            self.tree.run(&x[..n], &mut parts);
            let every = rate / PIECE as f32;
            let mut sum = [[0f64; 2]; SLICE];
            for k in 0..PARTS {
                let law = law(k, |i| v[i]);
                let mean = glide([0.008, 0.35 / cuts[0], 0.35 / cuts[1], 0.35 / cuts[2]][k].clamp(0.000_15, 0.008), rate);
                let (attack, release) = (
                    glide([0.030, 0.015, 0.008, 0.004][k] * v[P::ATTACK], every),
                    glide([0.200, 0.150, 0.100, 0.060][k] * v[P::RELEASE], every),
                );
                let change = self.hands[k].run(&mut parts[k][..n], &law, mean, attack, release, glide(0.000_3, every));
                let gain = if busy { db(v[part(k, D::GAIN)]) as f64 } else { 1.0 };
                let wide = if busy { v[part(k, D::WIDE)] as f64 } else { 1.0 };
                for (s, x) in sum.iter_mut().zip(&parts[k][..n]) {
                    let (m, side) = (0.5 * (x[0] + x[1]) * gain, 0.5 * (x[0] - x[1]) * gain * wide);
                    *s = [s[0] + m + side, s[1] + m - side];
                }
                ctx.probe(cell::LEVEL + k, self.hands[k].level);
                ctx.probe(cell::MOVE + k, change);
            }
            let step = if busy { 1.0 } else { -1.0 } / (0.02 * rate);
            for k in 0..n {
                self.treed = (self.treed + step).clamp(0.0, 1.0);
                for c in 0..2 {
                    x[k][c] += (sum[k][c] - x[k][c]) * self.treed as f64;
                }
            }
        }

        // ---- colour ----
        let to = if v.on(P::LIMIT_ON) { db(v[P::GAIN]) } else { 1.0 };
        if self.gain.is_nan() {
            self.gain = to;
        }
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        for k in 0..n {
            (a[k], b[k]) = (x[k][0] as f32, x[k][1] as f32);
        }
        let kind = v.pick(P::KIND);
        let (heat, mix) = (db(v[P::HEAT]), v[P::COLOR_MIX]);
        let speed = glide(1.0 / (TAU * if kind == 3 { 3000.0 } else { 160.0 }), rate * (1 << INNER) as f32);
        let paint = &mut self.paint;
        let work = (kind > 0).then_some(|a: &mut [f32], b: &mut [f32]| {
            for (c, x) in [a, b].into_iter().enumerate() {
                for x in x {
                    *x += (paint.dab(kind, *x, c, heat, speed) - *x) * mix;
                }
            }
        });
        self.detour.run(&mut self.over, INNER, &mut a[..n], &mut b[..n], work);
        let block = glide(1.0 / (TAU * 4.0), rate);
        for k in 0..n {
            self.gain += (to - self.gain) * 0.002;
            for (c, y) in [a[k], b[k]].into_iter().enumerate() {
                self.dc[c] += (if kind == 1 { y } else { 0.0 } - self.dc[c]) * block;
                x[k][c] = ((y - self.dc[c]) * self.gain) as f64;
            }
        }

        // ---- limiter ----
        let on = v.on(P::LIMIT_ON);
        let set = Set {
            manner: MANNERS[v.pick(P::STYLE).min(7)],
            ceiling: if on { v[P::CEILING] } else { 60.0 },
            between: true,
            ahead: 0.002,
            attack: 0.060,
            release: v[P::LET_GO],
            link_fast: 0.75,
            link_slow: 1.0,
        };
        let less = self.limiter.run(&mut x[..n], None, &set);
        let less = -less[0].min(less[1]);

        self.measure(&x[..n], less, &cuts, v, ctx);

        // ---- what one hears ----
        let listen = v.pick(P::LISTEN).min(2);
        let mut power = [0f64; 2];
        let mut before = [[0f32; 2]; SLICE];
        let mut top = 0f32;
        for k in 0..n {
            before[k] = self.past[(start + k + size - self.latency) % size];
            for c in 0..2 {
                top = top.max(before[k][c].abs());
                for (way, y) in [before[k][c] as f64, x[k][c]].into_iter().enumerate() {
                    let f = &mut self.weigh[way][c];
                    let y = f[0].tick(y);
                    let y = f[1].tick(y);
                    power[way] += y * y;
                }
            }
        }
        for f in self.weigh.iter_mut().flatten().flatten() {
            f.settle();
        }
        self.before_top = top.max(self.before_top + (top - self.before_top) * glide(3.0, slice));
        if power[0] / n as f64 > 1e-7 {
            for (l, p) in self.loud.iter_mut().zip(power) {
                *l += (p / n as f64 - *l) * glide(1.5, slice) as f64;
            }
        }
        // The other two become as loud as the master, but never so loud that they clip.
        let same = v.on(P::MATCH);
        let own = -0.691 + 10.0 * self.loud[1].max(1e-9).log10() as f32;
        let goal = match (listen, same) {
            (1, true) => ((self.loud[1] / self.loud[0].max(1e-12)).sqrt() as f32).min(1.0 / self.before_top.max(0.02)).clamp(0.05, 16.0),
            (2, true) => self.track.as_ref().map_or(1.0, |t| db((own - t.loudness).clamp(-24.0, 6.0))),
            _ => 1.0,
        };
        self.matched += (goal - self.matched) * glide(if listen == 0 { 0.02 } else { 0.3 }, slice);
        let step = glide(0.004, rate);
        let has = self.track.as_ref().filter(|t| t.sound[0].len() > 64);
        let mut place = 0f32;
        for k in 0..n {
            for (way, w) in self.ways.iter_mut().enumerate() {
                *w += ((way == listen) as u8 as f32 - *w) * step;
            }
            let mut other = [0f32; 2];
            if let Some(t) = has
                && self.ways[2] > 1e-4
            {
                let len = t.sound[0].len();
                let long = ((v[P::LENGTH] * rate) as usize).clamp(64, len);
                let from = (v[P::START] * (len - long) as f32) as usize;
                if v.on(P::FOLLOW) && ctx.playing {
                    self.track_at = (ctx.beat + k as f64 * ctx.beats_per_sample()) * 60.0 / ctx.tempo.max(1.0) as f64 * rate as f64;
                }
                let i = (self.track_at.max(0.0) as usize) % long;
                // The jump back is hidden in two milliseconds of silence.
                let edge = (i.min(long - 1 - i) as f32 / (0.002 * rate)).min(1.0);
                other = [0, 1].map(|c| t.sound[c][from + i] * edge);
                self.track_at = (i + 1) as f64;
                place = i as f32 / long as f32;
            }
            for (c, o) in [&mut io.l[k], &mut io.r[k]].into_iter().enumerate() {
                let g = if listen == 0 { 1.0 } else { self.matched };
                let y = x[k][c] as f32 * self.ways[0] + (before[k][c] * self.ways[1] + other[c] * self.ways[2]) * g;
                *o = y.clamp(-50.0, 50.0);
            }
        }
        ctx.probe(cell::REF_ON, has.is_some() as u8 as f32);
        ctx.probe(cell::REF_AT, place);
        ctx.probe(cell::MATCHED, to_db(self.matched.max(1e-3)));
    }

    fn latency(&self) -> usize {
        self.latency
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        match new.downcast::<Track>() {
            Ok(t) => self.track.replace(t).map(|t| t as Box<dyn Any + Send>),
            Err(other) => Some(other),
        }
    }
}

impl Master {
    /// The instruments: they always show the master, whatever is heard.
    fn measure(&mut self, x: &[[f64; 2]], less: f32, cuts: &[f32], v: &Values, ctx: &mut Ctx) {
        let n = x.len();
        let slice = self.rate / n as f32;
        let p = &ctx.shared.probe;
        let again = p[cell::AGAIN].get();
        if again != self.again {
            self.again = again;
            self.meter.reset();
            self.top = 0.0;
        }
        let mut news = false;
        let mut seen = false;
        let mut peak = [0f32; 2];
        for x in x {
            news |= self.meter.push(x[0], x[1]);
            seen |= self.out.get().is_some_and(|s| s.push(x[0] as f32, x[1] as f32));
            for c in 0..2 {
                peak[c] = peak[c].max(self.peaks[c].push(x[c] as f32));
            }
            // Silence leaves the last picture on the screen.
            self.xy_wait += (x[0].abs() + x[1].abs() > 1e-3) as usize;
            if self.xy_wait >= 6 {
                self.xy_wait = 0;
                let pack = |x: f64| ((x.clamp(-1.0, 1.0) + 1.0) * 2047.5) as u32;
                p[cell::XY + self.xy_head].set((pack(0.5 * (x[0] + x[1])) * 4096 + pack(0.5 * (x[0] - x[1]))) as f32);
                self.xy_head = (self.xy_head + 1) % cell::XY_COUNT;
                p[cell::XY_HEAD].set(self.xy_head as f32);
            }
        }
        self.top = self.top.max(peak[0]).max(peak[1]);
        for (s, x) in self.shown.iter_mut().zip([peak[0], peak[1], less]) {
            *s = if x > *s { x } else { *s + (x - *s) * glide(0.3, slice) };
        }
        // How much both sides have in common, in each part and in all.
        self.out_tree.set(cuts, 1);
        let mut parts = [[[0f64; 2]; SLICE]; MOST];
        self.out_tree.run(x, &mut parts);
        parts[PARTS][..n].copy_from_slice(x);
        let share = glide(0.4, slice) as f64;
        for k in 0..=PARTS {
            // All together is kept in the first place.
            let to = if k == PARTS { 0 } else { k + 1 };
            let mut now = [0f64; 3];
            for x in &parts[k][..n] {
                now[0] += x[0] * x[1];
                now[1] += x[0] * x[0];
                now[2] += x[1] * x[1];
            }
            for (t, x) in self.together[to].iter_mut().zip(now) {
                *t += (x / n as f64 - *t) * share;
            }
            let [lr, ll, rr] = self.together[to];
            let both = (ll * rr).sqrt();
            p[cell::TOGETHER + to].set(if both < 1e-9 { 1.0 } else { (lr / both).clamp(-1.0, 1.0) as f32 });
            if to == 0 {
                p[cell::BALANCE].set((4.342_945 * ((ll + 1e-9) / (rr + 1e-9)).ln()) as f32);
            }
        }
        if seen && let Some(out) = self.out.peek() {
            for (k, l) in out.level.iter().enumerate() {
                p[cell::OUT + k].set(*l);
            }
            for (k, f) in self.fall.iter_mut().enumerate() {
                let most = out.level[3 * k..3 * k + 3].iter().copied().fold(FLOOR, f32::max);
                // Steps of 3 dB from -78 dB on, tilted, so that music fills the height.
                *f = f.max(((most + 3.5 * (dot_hz(3.0 * k as f32 + 1.0) / 1000.0).log2() + 80.0) / 3.0).clamp(0.0, 26.0).round());
            }
        }
        let seconds = [10.0, 30.0, 60.0, 180.0][v.pick(P::SPEED).min(3)];
        self.fall_filled += n;
        if self.fall_filled as f32 >= seconds * self.rate / cell::FALL_COLUMNS as f32 {
            self.fall_filled = 0;
            let from = cell::FALL + self.fall_head * cell::FALL_ROWS / 5;
            for (k, five) in self.fall.chunks_exact(5).enumerate() {
                p[from + k].set(five.iter().rev().fold(0.0, |s, x| s * 27.0 + x));
            }
            self.fall = [0.0; cell::FALL_ROWS];
            self.fall_head = (self.fall_head + 1) % cell::FALL_COLUMNS;
            p[cell::FALL_HEAD].set(self.fall_head as f32);
        }
        self.past_less = self.past_less.max(less);
        self.past_filled += n;
        if self.past_filled as f32 >= seconds * self.rate / cell::PAST_COUNT as f32 {
            self.past_filled = 0;
            let level = |l: f32| ((l + 60.0) / 60.0 * 255.0).clamp(0.0, 255.0).round();
            p[cell::PAST + self.past_head].set(
                (level(self.meter.momentary()) * 256.0 + level(self.meter.short())) * 256.0
                    + (self.past_less / 18.0 * 255.0).clamp(0.0, 255.0).round(),
            );
            self.past_less = 0.0;
            self.past_head = (self.past_head + 1) % cell::PAST_COUNT;
            p[cell::PAST_HEAD].set(self.past_head as f32);
        }
        for (i, x) in [
            (cell::PEAK_L, to_db(self.shown[0].max(1e-5))),
            (cell::PEAK_R, to_db(self.shown[1].max(1e-5))),
            (cell::LESS, self.shown[2]),
            (cell::TOP, to_db(self.top.max(1e-5))),
        ] {
            p[i].set(x);
        }
        if news {
            let m = &self.meter;
            for (i, x) in [
                (cell::MOMENT, m.momentary()),
                (cell::SHORT, m.short()),
                (cell::WHOLE, m.integrated()),
                (cell::RANGE, m.range()),
                (cell::MOST_SHORT, m.most_short),
                (cell::MOST_MOMENT, m.most_momentary),
                (cell::TIME, m.seconds),
            ] {
                p[i].set(x);
            }
        }
    }
}

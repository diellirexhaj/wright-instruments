//! Bandwright: up to six bands, each with two lines. What is louder than the upper line can be
//! pressed down or pushed further up, what is quieter than the lower one can be lifted or shut
//! away. The bands add up to the whole again, at once or with an untouched phase.

mod face;
mod sounds;

use crate::kit::bs1770::filters;
use crate::kit::lag::{Lag, remember, remembered};
use crate::kit::over::Over;
use crate::kit::paint::Paint;
use crate::kit::scope::{DOTS, Scope};
use crate::kit::split::{Comb, MOST, Slice, Teeth, Tree};
use std::any::Any;
use std::f32::consts::TAU;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Io, ORDER, SLICE, Shared, Spec, Values};
use wright_dsp::filters::Biquad;
use wright_dsp::store::Later;
use wright_dsp::{db, glide};

pub const LOOKS: [f32; 7] = [0.0, 0.0005, 0.001, 0.002, 0.005, 0.010, 0.020];
/// Up to eight times the rate.
const INNER: usize = 3;

mod global {
    use wright_core::{Curve, Def, Unit, params};
    params! { P {
        "Bands" {
            COUNT = Def::pick("count", "Bands", &["1", "2", "3", "4", "5", "6"], 2),
            X1 = Def::hz("x1", "First border", 20.0, 20_000.0, 120.0),
            X2 = Def::hz("x2", "Second border", 20.0, 20_000.0, 2500.0),
            X3 = Def::hz("x3", "Third border", 20.0, 20_000.0, 7000.0),
            X4 = Def::hz("x4", "Fourth border", 20.0, 20_000.0, 11_000.0),
            X5 = Def::hz("x5", "Fifth border", 20.0, 20_000.0, 15_000.0),
            SLOPE = Def::pick("slope", "Borders", &["12 dB/oct", "24 dB/oct", "48 dB/oct"], 1),
            PHASE = Def::pick("phase", "Phase", &["No delay", "Linear"], 0)
        }
        "All bands" {
            AMOUNT = Def::num("amount", "Amount", 0.0, 2.0, 1.0, Unit::Percent),
            TIME = Def::num("time", "Time", 0.1, 10.0, 1.0, Unit::Percent).curved(Curve::Log),
            LOOK = Def::pick("look", "Look ahead", &["None", "0.5 ms", "1 ms", "2 ms", "5 ms", "10 ms", "20 ms"], 0),
            LINK = Def::pct("link", "Left and right together", 1.0),
            INPUT = Def::db("input", "Input", -24.0, 24.0, 0.0),
            OUTPUT = Def::db("output", "Output", -24.0, 24.0, 0.0),
            MIX = Def::pct("mix", "Mix", 1.0),
            KEEP = Def::switch("keep", "Keep loudness", false),
            SOFT_TOP = Def::switch("soft_top", "Soft ceiling", false),
            OVER = Def::pick("oversampling", "Inner rate", &["1x", "2x", "4x", "8x"], 0)
        }
        "Display" {
            SHOW = Def::switch("show", "Spectrum", true).personal()
        }
    } }
}
pub use global::P;

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum B {
    ON,
    SOLO,
    MUTE,
    HIGH,
    ABOVE,
    LOW,
    BELOW,
    KNEE,
    RANGE,
    ATTACK,
    RELEASE,
    GAIN,
    KIND,
    HEAT,
    WIDTH,
    PLACE,
    KEY,
}

pub const PER: usize = 17;
const FIRST: usize = global::DEFS.len();

pub const fn at(band: usize, b: B) -> usize {
    FIRST + band * PER + b as usize
}

macro_rules! bands {
    ($($n:literal $attack:literal $release:literal)*) => { [$( [
        Def::switch(concat!("b", $n, "_on"), "Works", true).on_page(concat!("Band ", $n)),
        Def::switch(concat!("b", $n, "_solo"), "Alone", false).on_page(concat!("Band ", $n)),
        Def::switch(concat!("b", $n, "_mute"), "Silent", false).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_high"), "Upper line", -60.0, 0.0, -20.0).on_page(concat!("Band ", $n)),
        Def::both(concat!("b", $n, "_above"), "Above it", 0.0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_low"), "Lower line", -80.0, 0.0, -45.0).on_page(concat!("Band ", $n)),
        Def::both(concat!("b", $n, "_below"), "Below it", 0.0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_knee"), "Knee", 0.0, 30.0, 6.0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_range"), "Range", 0.0, 48.0, 24.0).on_page(concat!("Band ", $n)),
        Def::secs(concat!("b", $n, "_attack"), "Attack", 0.000_1, 0.5, $attack).on_page(concat!("Band ", $n)),
        Def::secs(concat!("b", $n, "_release"), "Release", 0.005, 3.0, $release).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_gain"), "Gain", -24.0, 24.0, 0.0).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_kind"), "Colour", &["None", "Tube", "Diode", "Bright", "Iron"], 0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_heat"), "Heat", 0.0, 36.0, 12.0).on_page(concat!("Band ", $n)),
        Def::num(concat!("b", $n, "_width"), "Width", 0.0, 2.0, 1.0, wright_core::Unit::Percent).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_place"), "Works on", &["All", "Middle", "Sides"], 0).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_key"), "Listens to", &["Itself", "Second input", "Band 1", "Band 2", "Band 3", "Band 4", "Band 5", "Band 6"], 0).on_page(concat!("Band ", $n)),
    ] ),*] };
}

const ROWS: [[Def; PER]; MOST] = bands!(1 0.030 0.200 2 0.015 0.150 3 0.008 0.100 4 0.005 0.080 5 0.004 0.070 6 0.003 0.060);

const fn join() -> [Def; FIRST + MOST * PER] {
    let mut all = [global::DEFS[0]; FIRST + MOST * PER];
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
    use super::{DOTS, MOST};
    pub const IN: usize = 0;
    pub const OUT: usize = DOTS;
    /// For each band: what it hears, what comes out, the change in dB, the slow mean.
    pub const HEARD: usize = 2 * DOTS;
    pub const LEFT: usize = HEARD + MOST;
    pub const MOVE: usize = LEFT + MOST;
    pub const MEAN: usize = MOVE + MOST;
    pub const NEED: usize = MEAN + MOST;
    pub const TOLD: usize = NEED + 1;
    pub const RATE: usize = NEED + 2;
    pub const SIDE_ON: usize = NEED + 3;
    pub const KEPT: usize = NEED + 4;
}

pub const SPEC: Spec = Spec {
    name: "Bandwright",
    id: "bandwright",
    tagline: "Six bands that are pressed down, lifted, opened and coloured, each on its own",
    family: wright_core::Family::Effect,
    side: true,
    size: (1140.0, 660.0),
    theme: Theme::new(0xf3efe6, 0xffffff, 0x1d1b22, 0x1d1b22)
        .second(0xf0563a)
        .dim(0x6d6975)
        .line(0xd5cfc2)
        .glass(0xffffff)
        .knob(Knob::Dot, 0x1d1b22)
        .faces(Face::Round, Face::Poster)
        .round(6.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Bands::new(rate, shared)),
    heavy: Some(heavy),
    face: face::draw,
    ..Spec::BASE
};

/// Block and length of the filters with a straight phase.
const BLOCK: usize = 512;

fn length(rate: f32) -> usize {
    4096 * ((rate / 50_000.0).ceil() as usize).next_power_of_two()
}

fn delay_of(linear: bool, look: usize, over: usize, rate: f32) -> usize {
    (if linear { Comb::latency(BLOCK, length(rate)) } else { 0 }) + ahead(look, rate) + Over::latency(over.min(INNER))
}

fn ahead(look: usize, rate: f32) -> usize {
    (LOOKS[look.min(6)] * rate).round() as usize
}

fn heavy(order: &[f32; ORDER], shared: &Shared, rate: f32) -> Box<dyn Any + Send> {
    remember(shared, &[order[0], order[1], order[2]]);
    if order[0] < 0.5 {
        return Box::new(());
    }
    let count = (order[4] as usize).clamp(1, MOST);
    Box::new(Teeth::new(rate, length(rate), BLOCK, &order[5..5 + count - 1], order[3] as usize))
}

/// The borders between the bands, in order and not too close to each other. Gives back how many
/// bands there are.
pub fn borders(v: impl Fn(usize) -> f32) -> ([f32; MOST - 1], usize) {
    let count = (v(P::COUNT as usize) as usize).min(MOST - 1) + 1;
    let mut at: [f32; MOST - 1] = std::array::from_fn(|k| v(P::X1 as usize + k));
    let used = &mut at[..count - 1];
    used.sort_by(f32::total_cmp);
    for k in 1..used.len() {
        used[k] = used[k].max(used[k - 1] * 1.15);
    }
    (at, count)
}

/// The settings that decide about the level of one band.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Law {
    pub high: f32,
    pub above: f32,
    pub low: f32,
    pub below: f32,
    pub knee: f32,
    pub range: f32,
    pub amount: f32,
}

/// How far a level lies beyond a line with a round corner.
#[inline]
fn corner(over: f32, knee: f32) -> f32 {
    if 2.0 * over <= -knee {
        0.0
    } else if 2.0 * over < knee {
        let t = over + 0.5 * knee;
        t * t / (2.0 * knee)
    } else {
        over
    }
}

impl Law {
    pub fn read(band: usize, v: impl Fn(usize) -> f32) -> Law {
        let get = |b: B| v(at(band, b));
        Law {
            high: get(B::HIGH),
            above: get(B::ABOVE),
            low: get(B::LOW).min(get(B::HIGH)),
            below: get(B::BELOW),
            knee: get(B::KNEE),
            range: get(B::RANGE),
            amount: if get(B::ON) > 0.5 { v(P::AMOUNT as usize) } else { 0.0 },
        }
    }

    /// Change in dB for a level in dB. Positive settings pull a level towards the space between
    /// the lines: 50 % halves the distance, 100 % puts it on the line. Negative ones push it
    /// away: -33 % doubles the distance, -100 % makes it four times as long.
    #[inline]
    pub fn change(&self, level: f32) -> f32 {
        let over = corner(level - self.high, self.knee);
        let under = corner(self.low - level, self.knee);
        let above = -over * if self.above >= 0.0 { self.above } else { 3.0 * self.above };
        let mut below = under * if self.below >= 0.0 { self.below } else { 3.0 * self.below };
        if below > 0.0 {
            // Hiss and silence stay where they are.
            below *= ((level + 84.0) / 18.0).clamp(0.0, 1.0);
        }
        (above + below).clamp(-self.range, self.range) * self.amount
    }

    /// The slope as a ratio, as it is usually written.
    pub fn ratio(way: f32) -> String {
        if way >= 0.995 {
            "to the line".into()
        } else if way > 0.004 {
            format!("{:.1} : 1", 1.0 / (1.0 - way))
        } else if way < -0.004 {
            format!("1 : {:.1}", 1.0 - 3.0 * way)
        } else {
            "untouched".into()
        }
    }
}

/// By how many dB a beginning may be louder than what follows.
pub const THROUGH: f32 = 10.0;

/// Samples between two looks at the level.
const PIECE: usize = 8;

/// What a band remembers.
struct Hand {
    power: [f32; 2],
    level: [f32; 2],
    gain: [f32; 2],
    open: f32,
    gains: [f32; 2],
    past: Vec<[f32; 2]>,
    paint: Paint,
    /// For the window.
    heard: f32,
    left: f32,
    moved: f32,
    mean: f32,
}

pub struct Bands {
    rate: f32,
    lag: Lag,
    tree: Tree,
    side_tree: Tree,
    comb: Comb,
    linear: bool,
    side_past: Vec<[f64; 2]>,
    side_at: usize,
    hands: [Hand; MOST],
    past_at: usize,
    /// For the inner rate (size - 1).
    overs: Later<[[Over; 2]; MOST]>,
    dc: [f32; 2],
    weigh: [[[Biquad; 2]; 2]; 2],
    loud: [f64; 2],
    seen: f32,
    kept: f32,
    /// How loud the last slices came in, because what comes out belongs to an earlier one.
    came: Vec<f64>,
    came_at: usize,
    scopes: [Later<Scope>; 2],
    input: f32,
    output: f32,
}

impl Bands {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let [linear, look, over] = remembered::<3>(shared);
        let p = &shared.probe;
        p[cell::RATE].set(rate);
        for c in &p[..cell::MOVE] {
            c.set(-120.0);
        }
        for c in &p[cell::MOVE..cell::MEAN] {
            c.set(0.0);
        }
        for c in &p[cell::MEAN..cell::NEED] {
            c.set(-120.0);
        }
        let longest = ahead(6, rate) + (0..=INNER).map(Over::latency).max().unwrap_or(0) + SLICE + 1;
        let make = || filters(rate as f64).map(Biquad::new);
        Self {
            rate,
            lag: Lag::new(delay_of(linear > 0.5, look as usize, over as usize, rate)),
            tree: Tree::new(rate),
            side_tree: Tree::new(rate),
            comb: Comb::new(BLOCK, length(rate)),
            linear: linear > 0.5,
            side_past: vec![[0.0; 2]; Comb::latency(BLOCK, length(rate)) + SLICE],
            side_at: 0,
            hands: std::array::from_fn(|_| Hand {
                power: [0.0; 2],
                level: [-90.0; 2],
                gain: [1.0; 2],
                open: 1.0,
                gains: [0.0; 2],
                past: vec![[0.0; 2]; longest],
                paint: Paint::default(),
                heard: -120.0,
                left: -120.0,
                moved: 0.0,
                mean: -120.0,
            }),
            past_at: 0,
            overs: Later::new(|k| std::array::from_fn(|_| std::array::from_fn(|_| Over::new(k - 1)))),
            dc: [0.0; 2],
            weigh: [[make(), make()], [make(), make()]],
            loud: [0.0; 2],
            seen: 0.0,
            kept: 0.0,
            came: vec![0.0; 1024],
            came_at: 0,
            scopes: [0, 1].map(|turn| Later::new(move |_| Scope::new(rate, turn))),
            input: f32::NAN,
            output: f32::NAN,
        }
    }
}

/// Straight up to -3 dB, then round, never above 0 dB.
#[inline]
fn soft_top(x: f32) -> f32 {
    const FROM: f32 = 0.707;
    let u = x.abs();
    if u <= FROM {
        x
    } else {
        let t = (u - FROM) / (1.0 - FROM);
        (FROM + (1.0 - FROM) * t / (1.0 + t)).copysign(x)
    }
}

impl Engine for Bands {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.scopes.iter_mut().for_each(|s| s.show(ctx.watched()));
        let n = io.l.len();
        let rate = self.rate;
        let slice = rate / n as f32;
        let linear = v.pick(P::PHASE) == 1;
        let (look, over, slope) = (v.pick(P::LOOK), v.pick(P::OVER).min(INNER), v.pick(P::SLOPE));
        let (at_hz, count) = borders(|i| v[i]);
        let mut order = [0.0; ORDER];
        (order[0], order[1], order[2]) = (linear as u8 as f32, look as f32, over as f32);
        if linear {
            (order[3], order[4]) = (slope as f32, count as f32);
            order[5..5 + count - 1].copy_from_slice(&at_hz[..count - 1]);
        }
        ctx.order(order);

        // ---- in, and cut into bands ----
        let (to_in, to_out) = (db(v[P::INPUT]), db(v[P::OUTPUT]));
        if self.input.is_nan() {
            (self.input, self.output) = (to_in, to_out);
        }
        let mut x = [[0f64; 2]; SLICE];
        for k in 0..n {
            self.input += (to_in - self.input) * 0.002;
            x[k] = [(io.l[k] * self.input) as f64, (io.r[k] * self.input) as f64];
            if let Some(s) = self.scopes[0].get()
                && s.push(x[k][0] as f32, x[k][1] as f32)
            {
                for (i, l) in s.level.iter().enumerate() {
                    ctx.probe(cell::IN + i, *l);
                }
            }
        }
        if linear != self.linear {
            self.linear = linear;
            self.comb.clear();
        }
        let mut bands = [[[0f64; 2]; SLICE]; MOST];
        self.tree.set(&at_hz[..count - 1], slope);
        // The other way keeps running, so that changing over is quiet.
        self.tree.run(&x[..n], &mut bands);
        let straight = linear && self.comb.ready();
        if straight {
            self.comb.run(&x[..n], &mut bands, count);
        }
        let mut keys = [[[0f64; 2]; SLICE]; MOST];
        let wants = (0..count).any(|b| v.pick(at(b, B::KEY)) == 1);
        if let Some((l, r)) = io.side
            && wants
        {
            let late = if straight { Comb::latency(BLOCK, length(rate)) } else { 0 };
            let size = self.side_past.len();
            let mut k2 = [[0f64; 2]; SLICE];
            for k in 0..n {
                self.side_past[self.side_at] = [l[k] as f64, r[k] as f64];
                k2[k] = self.side_past[(self.side_at + size - late) % size];
                self.side_at = (self.side_at + 1) % size;
            }
            self.side_tree.set(&at_hz[..count - 1], slope);
            self.side_tree.run(&k2[..n], &mut keys);
        }

        // ---- each band ----
        // The old inner rate works on until the filters of the new one are there.
        self.overs.need(over + 1);
        let over = self.overs.size().max(1) - 1;
        let look_n = ahead(look, rate);
        let over_n = Over::latency(over);
        let time = v[P::TIME];
        let link = v[P::LINK];
        let mix = v[P::MIX];
        let any_solo = (0..count).any(|b| v.on(at(b, B::SOLO)));
        let fast = rate * (1 << over) as f32;
        let mut sum = [[0f32; 2]; SLICE];
        let mut tube = false;
        let size = self.hands[0].past.len();
        let start = self.past_at;
        self.past_at = (start + n) % size;
        for b in 0..count {
            let h = &mut self.hands[b];
            let place = v.pick(at(b, B::PLACE));
            let own: &Slice = &bands[b];
            // Another band can be the one that decides.
            let (key, ear): (&Slice, usize) = match v.pick(at(b, B::KEY)) {
                0 => (own, b),
                1 => (&keys[b], b),
                other => (&bands[(other - 2).min(count - 1)], (other - 2).min(count - 1)),
            };
            let ways = |x: &[f64; 2]| -> [f32; 2] {
                if place == 0 { [x[0] as f32, x[1] as f32] } else { [(0.5 * (x[0] + x[1])) as f32, (0.5 * (x[0] - x[1])) as f32] }
            };
            for k in 0..n {
                h.past[(start + k) % size] = ways(&own[k]);
            }
            let law = Law::read(b, |i| v[i]);
            // A level needs about half a wave to be known.
            let low_edge = if ear == 0 { 45.0 } else { at_hz[ear - 1] };
            let mean = glide((0.35 / low_edge).clamp(0.000_15, 0.008), rate);
            let every = rate / PIECE as f32;
            let (attack, release) = (glide(v[at(b, B::ATTACK)] * time, every), glide(v[at(b, B::RELEASE)] * time, every));
            // An attack lets a beginning through, but not without end: what jumps by more than
            // that is followed at once. And what is lifted because it is quiet must not still be
            // lifted when something loud comes.
            let hurry = attack.max(glide(0.000_3, every));
            let lifts = law.below > 0.0;
            // Peaks of music lie about this far over its level.
            let lift_top = db(law.low + 10.0);
            let held = |x: f32, g: f32, top: f32| if g > 1.0 && x.abs() * g > top { (top / x.abs()).max(1.0) } else { g };
            let (mut wet_l, mut wet_r, mut dry) = ([0f32; SLICE], [0f32; SLICE], [[0f32; 2]; SLICE]);
            let mut from = 0;
            while from < n {
                let to = (from + PIECE).min(n);
                for x in &key[from..to] {
                    let x = ways(x);
                    for c in 0..2 {
                        h.power[c] += (x[c] * x[c] - h.power[c]) * mean;
                    }
                }
                // A full sine reads 0 dB.
                let mut level = h.power.map(|p| 4.342_945 * (2.0 * p).max(1e-12).ln());
                if place == 0 {
                    let most = level[0].max(level[1]);
                    level = level.map(|l| l + (most - l) * link);
                }
                let share = (to - from) as f32 / PIECE as f32;
                let mut goal = [1f32; 2];
                let mut top = [f32::INFINITY; 2];
                for c in 0..2 {
                    // Quiet things are lifted towards the lower line, not past it. The first
                    // samples of a hit come before any level can tell, so they are held here.
                    if lifts && h.level[c] < law.low {
                        top[c] = lift_top;
                    }
                    h.level[c] += (level[c] - h.level[c])
                        * if level[c] <= h.level[c] {
                            release
                        } else if level[c] - h.level[c] > THROUGH || (lifts && h.level[c] < law.low) {
                            hurry
                        } else {
                            attack
                        }
                        * share;
                    let idle = (place == 1 && c == 1) || (place == 2 && c == 0);
                    h.gains[c] = if idle { 0.0 } else { law.change(h.level[c]) };
                    goal[c] = (h.gains[c] * 0.115_129_25).exp();
                }
                for k in from..to {
                    let t = (k - from + 1) as f32 / (to - from) as f32;
                    let x = h.past[(start + k + size - look_n) % size];
                    wet_l[k] = x[0] * held(x[0], h.gain[0] + (goal[0] - h.gain[0]) * t, top[0]);
                    wet_r[k] = x[1] * held(x[1], h.gain[1] + (goal[1] - h.gain[1]) * t, top[1]);
                    dry[k] = h.past[(start + k + 2 * size - look_n - over_n) % size];
                }
                h.gain = goal;
                from = to;
            }
            // ---- colour, at the inner rate ----
            let kind = v.pick(at(b, B::KIND));
            let on = v.on(at(b, B::ON));
            let heat = db(v[at(b, B::HEAT)]);
            let speed = glide(1.0 / (TAU * if kind == 3 { 3000.0 } else { 160.0 }), fast);
            tube |= kind == 1 && on;
            let paint = &mut h.paint;
            if over > 0
                && let Some(all) = self.overs.get()
            {
                let [oa, ob] = &mut all[b];
                let (fa, fb) = (oa.up(&wet_l[..n]), ob.up(&wet_r[..n]));
                if kind > 0 && on {
                    for (a, b) in fa.iter_mut().zip(fb.iter_mut()) {
                        (*a, *b) = (paint.dab(kind, *a, 0, heat, speed), paint.dab(kind, *b, 1, heat, speed));
                    }
                }
                oa.down(&mut wet_l[..n]);
                ob.down(&mut wet_r[..n]);
            } else if kind > 0 && on {
                for (a, b) in wet_l[..n].iter_mut().zip(&mut wet_r[..n]) {
                    (*a, *b) = (paint.dab(kind, *a, 0, heat, speed), paint.dab(kind, *b, 1, heat, speed));
                }
            }
            // ---- gain, width, and into the sum ----
            let gain = if on { db(v[at(b, B::GAIN)]) } else { 1.0 };
            let width = if on { v[at(b, B::WIDTH)] } else { 1.0 };
            let open = if v.on(at(b, B::MUTE)) || (any_solo && !v.on(at(b, B::SOLO))) { 0.0 } else { 1.0 };
            let step = glide(0.005, rate);
            let mut left = 0f32;
            for k in 0..n {
                h.open += (open - h.open) * step;
                let (l, r) = (wet_l[k] * gain, wet_r[k] * gain);
                let (m, s) = if place == 0 { (0.5 * (l + r), 0.5 * (l - r)) } else { (l, r) };
                let s = s * width;
                let [dl, dr] = if place == 0 { dry[k] } else { [dry[k][0] + dry[k][1], dry[k][0] - dry[k][1]] };
                let (l, r) = (dl + (m + s - dl) * mix, dr + (m - s - dr) * mix);
                left += l * l + r * r;
                sum[k][0] += l * h.open;
                sum[k][1] += r * h.open;
            }
            // ---- for the window ----
            let most = |x: [f32; 2]| if x[0].abs() > x[1].abs() { x[0] } else { x[1] };
            let hear = match place {
                1 => h.level[0],
                2 => h.level[1],
                _ => h.level[0].max(h.level[1]),
            };
            h.heard = hear;
            h.moved += (most(h.gains) - h.moved) * glide(0.03, slice);
            let now = 4.342_945 * (left / n as f32).max(1e-12).ln();
            h.left += (now - h.left) * glide(if now > h.left { 0.02 } else { 0.15 }, slice);
            if hear > -70.0 {
                h.mean = if h.mean < -100.0 { hear } else { h.mean + (hear - h.mean) * glide(1.5, slice) };
            }
            for (i, x) in [(cell::HEARD, h.heard), (cell::LEFT, h.left), (cell::MOVE, h.moved), (cell::MEAN, h.mean)] {
                ctx.probe(i + b, x);
            }
        }

        // ---- together again ----
        let block = glide(1.0 / (TAU * 4.0), rate);
        let keep = v.on(P::KEEP);
        let soft = v.on(P::SOFT_TOP);
        let mut power = [0f64; 2];
        let late = db(self.kept);
        for k in 0..n {
            for c in 0..2 {
                self.dc[c] += (if tube { sum[k][c] } else { 0.0 } - self.dc[c]) * block;
                sum[k][c] -= self.dc[c];
                for (way, x) in [x[k][c], sum[k][c] as f64].into_iter().enumerate() {
                    let f = &mut self.weigh[way][c];
                    let y = f[0].tick(x);
                    let y = f[1].tick(y);
                    power[way] += y * y;
                }
            }
        }
        let slices = self.came.len();
        self.came[self.came_at] = power[0];
        power[0] = self.came[(self.came_at + slices - (delay_of(straight, look, over, rate) / n).min(slices - 1)) % slices];
        self.came_at = (self.came_at + 1) % slices;
        // Whoever listens to one band alone wants to hear how loud it is.
        if keep && !any_solo && power[0] / n as f64 > 1e-7 {
            self.seen = (self.seen + 1.0 / slice).min(3.0);
            let share = (1.0 / (self.seen * slice).max(1.0)) as f64;
            for (l, p) in self.loud.iter_mut().zip(power) {
                *l += (p / n as f64 - *l) * share;
            }
            let goal = (4.342_945 * (self.loud[0].max(1e-9) / self.loud[1].max(1e-9)).ln()) as f32;
            self.kept += (goal.clamp(-24.0, 24.0) - self.kept) * glide(0.15, slice);
        } else if !keep {
            (self.loud, self.seen) = ([0.0; 2], 0.0);
            self.kept += (0.0 - self.kept) * glide(0.05, slice);
        }
        let next = db(self.kept);
        let mut out = [[0f64; 2]; SLICE];
        for k in 0..n {
            self.output += (to_out - self.output) * 0.002;
            let g = self.output * (late + (next - late) * (k + 1) as f32 / n as f32);
            for c in 0..2 {
                let y = sum[k][c] * g;
                out[k][c] = if soft { soft_top(y) } else { y }.clamp(-50.0, 50.0) as f64;
            }
            if let Some(s) = self.scopes[1].get()
                && s.push(out[k][0] as f32, out[k][1] as f32)
            {
                for (i, l) in s.level.iter().enumerate() {
                    ctx.probe(cell::OUT + i, *l);
                }
            }
        }
        for f in self.weigh.iter_mut().flatten().flatten() {
            f.settle();
        }
        self.lag.need(delay_of(straight, look, over, rate));
        self.lag.run(&mut out[..n]);
        for k in 0..n {
            (io.l[k], io.r[k]) = (out[k][0] as f32, out[k][1] as f32);
        }
        for (i, x) in [
            (cell::NEED, self.lag.latency() as f32),
            (cell::TOLD, self.lag.told() as f32),
            (cell::SIDE_ON, io.side.is_some() as u8 as f32),
            (cell::KEPT, self.kept),
        ] {
            ctx.probe(i, x);
        }
    }

    fn latency(&self) -> usize {
        self.lag.latency()
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        match new.downcast::<Teeth>() {
            Ok(t) => self.comb.swap(t).map(|t| t as Box<dyn Any + Send>),
            Err(other) => Some(other),
        }
    }
}

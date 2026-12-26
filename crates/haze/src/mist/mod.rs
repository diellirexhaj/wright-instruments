//! Hazewright: puts any track into the mist. Grains out of the last seconds, a blur that hangs in
//! the air, a moment that is kept for as long as one likes, echoes that take longer than what they
//! repeat, and a sky that climbs by octaves.
//!
//! The sound goes round once: into the ring, out of it as grains, through the blur and the valley,
//! and a part of it back into the ring.

mod face;
mod fog;
mod ring;
mod sounds;
#[cfg(test)]
mod tests;
mod valley;

use fog::{Air, BANDS, Fog};
use ring::Ring;
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use valley::Valley;
use wright_core::common::{BEATS, C, SYNC};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Family, Io, ORDER, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::env::Follower;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan, soft, to_db};

pub const GRABS: &[&str] = &["Never", "every 1/8", "every 1/4", "every 1/2", "every bar", "every 2 bars", "every 4 bars"];
const GRAB_BEATS: [f64; 7] = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];
pub const WHENS: &[&str] = &["At once", "On the 1/16", "On the 1/8", "On the beat", "On the 1/2", "On the bar"];
const WHEN_BEATS: [f64; 6] = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0];
pub const STEPS: &[&str] = &["1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32"];
const STEP_BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
pub const HANDS: &[&str] = &["Nothing", "Pitch", "Freeze while held", "Both"];

params! { P {
    "Grains" {
        GRAINS = Def::switch("grains", "Grains", true),
        SIZE = Def::secs("size", "Length", 0.01, 2.0, 0.22),
        COUNT = Def::num("count", "How many", 0.25, 32.0, 6.0, Unit::None).curved(Curve::Log),
        STRAY = Def::secs("stray", "Stray", 0.0, 3.0, 0.12),
        UNEVEN = Def::pct("uneven", "Uneven", 0.5),
        SOFT = Def::pct("soft", "Soft edges", 1.0),
        BACK = Def::pct("back", "Backwards", 0.0),
        SPREAD = Def::pct("spread", "Spread", 0.6),
        BEAT = Def::pick("beat", "In time", SYNC, 0)
    }
    "Place" {
        PLACE = Def::secs("place", "Behind", 0.0, 4.0, 0.05),
        PLACE_BEAT = Def::pick("place_beat", "Behind in beats", SYNC, 0),
        PACE = Def::num("pace", "Pace", -2.0, 2.0, 1.0, Unit::Percent),
        GRAB = Def::pick("grab", "Takes hold", GRABS, 0)
    }
    "Pitch" {
        PITCH = Def::semi("pitch", "Pitch", -24.0, 24.0, 0.0),
        DRIFT = Def::cents("drift", "Drift", 0.0, 100.0, 6.0),
        OTHER = Def::pct("other", "Other heights", 0.0)
    }
    "Freeze" {
        FREEZE = Def::switch("freeze", "Freeze", false),
        WHEN = Def::pick("when", "Catches", WHENS, 0),
        PIECE = Def::secs("piece", "Piece", 0.02, 4.0, 0.5),
        WALK = Def::both("walk", "Walk", 0.0),
        RHYTHM = Def::switch("rhythm", "By itself", false),
        STEP = Def::pick("step", "Step", STEPS, 1),
        KEYS = Def::pick("hands", "Keys play", HANDS, 0)
    }
    "Mist" {
        BLUR = Def::pct("blur", "Blur", 0.0),
        TIME = Def::secs("time", "Hangs for", 0.1, 60.0, 3.0),
        MELT = Def::pct("melt", "Highs first", 0.4),
        GLASS = Def::pct("glass", "Glass", 0.3)
    }
    "Valley" {
        VALLEY = Def::pct("valley", "Valley", 0.15),
        ROOM = Def::pct("room", "Wide", 0.6),
        ECHO = Def::secs("echo", "Echoes for", 0.3, 30.0, 4.0),
        LIGHT = Def::pct("light", "Light", 0.5)
    }
    "Return" {
        FEED = Def::num("feed", "Comes back", 0.0, 1.1, 0.0, Unit::Percent),
        LOW = Def::hz("low", "Low cut", 20.0, 2000.0, 60.0),
        HIGH = Def::hz("high", "High cut", 400.0, 20_000.0, 14_000.0)
    }
    "Out" {
        DUCK = Def::pct("duck", "Steps back", 0.0),
        WIDE = Def::num("wide", "Width", 0.0, 2.0, 1.0, Unit::Percent),
        LEVEL = Def::db("level", "Mist level", -24.0, 24.0, 0.0),
        MIX = Def::pct("mix", "Mix", 0.4)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Hazewright",
    id: "hazewright",
    tagline: "Grains, blur and frozen moments out of whatever plays",
    family: Family::Effect,
    size: (1200.0, 730.0),
    theme: Theme::new(0x0e1c27, 0x173040, 0xe9f1ee, 0xffcd86)
        .second(0x93d6dc)
        .dim(0x9db8bf)
        .line(0x36535f)
        .glass(0x0a1720)
        .knob(Knob::Glass, 0x2b5262)
        .faces(Face::Sans, Face::Light)
        .round(14.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Haze::new(rate)),
    heavy: Some(build),
    face: face::draw,
    ..Spec::BASE
};

/// Heights that grains may jump to, in semitones from the lowest on, each with its share.
pub const HEIGHTS: &str = "heights";
pub const LOWEST: i32 = -12;
pub const COUNT_HEIGHTS: usize = 37;
/// Steps in which the freezing by itself is on.
pub const ICE: &str = "ice";
pub const COUNT_ICE: usize = 16;

pub fn heights(all: &[(i32, f32)]) -> Vec<f32> {
    let mut out = vec![0.0; COUNT_HEIGHTS];
    for (h, share) in all {
        out[(h - LOWEST) as usize] = *share;
    }
    out
}

pub fn first_heights() -> Vec<f32> {
    heights(&[(12, 1.0)])
}

pub fn first_ice() -> Vec<f32> {
    (0..COUNT_ICE).map(|k| (k % 4 == 3) as u8 as f32).collect()
}

/// What the window gets to see.
pub mod show {
    /// Loudness of the last seconds in columns, and how bright they were.
    pub const COLUMNS: usize = 200;
    pub const LOUD: usize = 0;
    pub const BRIGHT: usize = COLUMNS;
    /// Four numbers for each grain: seconds behind, height, loudness (below 0 backwards), side.
    pub const GRAINS: usize = 400;
    pub const FOG: usize = 600;
    pub const HEAD: usize = 700;
    pub const PART: usize = 701;
    pub const SECONDS: usize = 702;
    pub const BYTES: usize = 703;
    pub const FROZEN: usize = 704;
    pub const WAITS: usize = 705;
    pub const DUCK: usize = 706;
    pub const PLACE: usize = 707;
    pub const STEP: usize = 708;
    pub const WET: usize = 709;
    pub const SCROLL: usize = 710;
    pub const REACH: usize = 711;
}

pub const GRAINS_MOST: usize = 40;
/// The ring is never longer than this, whatever is asked for.
const LONGEST: f32 = 12.0;
/// How far the place may run away when nothing calls it back.
const FREE: f32 = 4.0;
const PIECE_MOST: usize = SLICE * 4 + 8;

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    wait: usize,
    at: i64,
    part: f32,
    step: f32,
    t: f32,
    dt: f32,
    /// One over the share of the grain in which it comes and goes.
    edge: f32,
    l: f32,
    r: f32,
    height: f32,
}

/// The parts that need room, made beside the sound and only while they are wanted.
#[derive(Default)]
struct Stores {
    new: [bool; 3],
    ring: Ring,
    fog: Option<Fog>,
    valley: Option<Valley>,
}

fn build(order: &[f32; ORDER], _: &Shared, rate: f32) -> Box<dyn Any + Send> {
    let new = [order[3] > 0.5, order[4] > 0.5, order[5] > 0.5];
    Box::new(Stores {
        new,
        ring: Ring::new(if new[0] { order[0] as usize } else { 0 }),
        fog: (new[1] && order[1] > 0.5).then(|| Fog::new(rate)),
        valley: (new[2] && order[2] > 0.5).then(|| Valley::new(rate)),
    })
}

/// Many grains now and then meet at the same moment: their peaks are rounded, and nothing below is
/// touched.
#[inline]
fn ceiling(x: f32) -> f32 {
    const KNEE: f32 = 0.4;
    const ROOM: f32 = 0.35;
    let over = x.abs() - KNEE;
    if over <= 0.0 { x } else { (KNEE + ROOM * over / (ROOM + over)).copysign(x) }
}

struct Haze {
    rate: f32,
    ring: Ring,
    fog: Option<Fog>,
    valley: Option<Valley>,
    /// Length of the ring, blur and valley as they should be.
    want: (usize, bool, bool),
    /// How long a shorter ring would have been enough, in samples.
    roomy: usize,
    /// How long nobody has needed anything.
    quiet: f32,
    grains: [Grain; GRAINS_MOST],
    next: usize,
    until: f32,
    tick: i64,
    grab: i64,
    /// How far the place of the grains has run away from where it belongs.
    lag: f64,
    frozen: bool,
    walk: f64,
    resume: usize,
    grid: i64,
    heights: [f32; COUNT_HEIGHTS],
    ice: [f32; COUNT_ICE],
    seen: u32,
    keys: [u8; 8],
    held: usize,
    key: f32,
    back: [[f32; SLICE]; 2],
    low: [Svf; 2],
    high: [Svf; 2],
    calm: [Pole; 2],
    loud: Follower,
    duck: f32,
    even: f32,
    rng: Rng,
    // For the window.
    column: usize,
    filled: f32,
    peak: f32,
    sum: [f32; 2],
    shine: Pole,
    count: usize,
    scroll: f32,
}

impl Haze {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            ring: Ring::default(),
            fog: None,
            valley: None,
            want: (0, false, false),
            roomy: 0,
            quiet: 0.0,
            grains: [Grain::default(); GRAINS_MOST],
            next: 0,
            until: 0.0,
            tick: i64::MIN,
            grab: i64::MIN,
            lag: 0.0,
            frozen: false,
            walk: 0.0,
            resume: 0,
            grid: i64::MIN,
            heights: [0.0; COUNT_HEIGHTS],
            ice: [0.0; COUNT_ICE],
            seen: 0,
            keys: [255; 8],
            held: 0,
            key: 0.0,
            back: [[0.0; SLICE]; 2],
            low: Default::default(),
            high: Default::default(),
            calm: Default::default(),
            loud: Follower::default(),
            duck: 1.0,
            even: 1.0,
            rng: Rng::new(17),
            column: 0,
            filled: 0.0,
            peak: 0.0,
            sum: [0.0; 2],
            shine: Pole::default(),
            count: 0,
            scroll: 0.0,
        }
    }

    fn tables(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        let mut heights = [0f32; COUNT_HEIGHTS];
        heights[(12 - LOWEST) as usize] = 1.0;
        let mut ice: [f32; COUNT_ICE] = std::array::from_fn(|k| (k % 4 == 3) as u8 as f32);
        if ctx.shared.copy(HEIGHTS, &mut heights) && ctx.shared.copy(ICE, &mut ice) {
            self.heights = heights;
            self.ice = ice;
            self.seen = changed;
        }
    }

    /// Says how much room the settings need, and asks for it.
    fn room(&mut self, v: &Values, ctx: &mut Ctx, place: f32, n: usize) {
        let used = !self.idle(v, ctx, n);
        let ratio = |semis: f32| (semis / 12.0).exp2();
        let mut top = v[P::PITCH].max(0.0) + if v.pick(P::KEYS) & 1 == 1 { 12.0 } else { 0.0 };
        if v[P::OTHER] > 0.0
            && let Some(k) = self.heights.iter().rposition(|x| *x > 0.0)
        {
            top += (k as i32 + LOWEST).max(0) as f32;
        }
        let pace = v[P::PACE];
        let run = match v.pick(P::GRAB) {
            _ if pace == 1.0 => 0.0,
            0 => FREE,
            k => (GRAB_BEATS[k] as f32 * 60.0 / ctx.tempo * (1.0 - pace).abs()).min(8.0),
        };
        let mut need = place + v[P::STRAY] + run + v[P::SIZE] * (1.0 + ratio(top).min(4.0)) + 0.05;
        if v.on(P::FREEZE) || v.on(P::RHYTHM) || v.pick(P::KEYS) >= 2 {
            need = need.max(place + v[P::PIECE] + v[P::STRAY] + v[P::SIZE] * ratio(top).min(4.0) + 0.05);
        }
        // Whole steps, so that a turning knob does not ask for a new ring all the time.
        let step = if need <= 2.0 {
            0.25
        } else if need <= 4.0 {
            0.5
        } else {
            1.0
        };
        let need = if used && v.on(P::GRAINS) { (((need / step).ceil() * step).min(LONGEST) * self.rate) as usize } else { 0 };
        if need >= self.want.0 || self.ring.is_empty() || !used {
            self.want.0 = need;
            self.roomy = 0;
        } else {
            self.roomy += n;
            if self.roomy as f32 > 2.0 * self.rate && !self.frozen {
                self.want.0 = need;
            }
        }
        self.want.1 = used && v[P::BLUR] > 0.0005;
        self.want.2 = used && (v[P::VALLEY] > 0.0005);
        let w = self.want;
        let new = [w.0 != self.ring.len(), w.1 != self.fog.is_some(), w.2 != self.valley.is_some()].map(|x| x as u8 as f32);
        ctx.order([w.0 as f32, w.1 as u8 as f32, w.2 as u8 as f32, new[0], new[1], new[2], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    }

    /// Nobody hears it: switched off for some seconds, or the song has stood still in silence.
    fn idle(&mut self, v: &Values, ctx: &Ctx, n: usize) -> bool {
        let off = v.on(DEFS.len() + C::BYPASS as usize) || v[P::MIX] < 0.0005;
        let still = !ctx.playing && self.loud.0 < 1e-5 && self.back[0][0].abs() < 1e-5 && !self.frozen && self.held == 0;
        if off || still {
            self.quiet += n as f32 / self.rate;
        } else {
            self.quiet = 0.0;
        }
        self.quiet > if off { 4.0 } else { 30.0 }
    }

    /// Whether the moment is to be kept, and since when.
    fn ice(&mut self, v: &Values, ctx: &Ctx, n: usize) {
        let end = ctx.beat + n as f64 * ctx.beats_per_sample();
        let mut wanted = v.on(P::FREEZE) || v.pick(P::KEYS) >= 2 && self.held > 0;
        let grid = WHEN_BEATS[v.pick(P::WHEN).min(5)];
        let mut now = true;
        let mut waits = 0.0;
        if grid > 0.0 {
            let k = (end / grid).floor() as i64;
            now = k != self.grid;
            self.grid = k;
            if wanted != self.frozen {
                waits = 0.02 + 0.98 * (end / grid).fract() as f32;
            }
        }
        if v.on(P::RHYTHM) {
            let step = (end / STEP_BEATS[v.pick(P::STEP).min(5)]).floor() as i64;
            let step = step.rem_euclid(COUNT_ICE as i64) as usize;
            ctx.probe(show::STEP, step as f32);
            let itself = self.ice[step] > 0.5;
            if !wanted {
                now = true;
            }
            wanted |= itself;
        } else {
            ctx.probe(show::STEP, -1.0);
        }
        ctx.probe(show::WAITS, waits);
        if now && wanted != self.frozen {
            self.frozen = wanted;
            self.walk = 0.0;
            self.lag = 0.0;
            if wanted {
                self.ring.seal(64);
            } else {
                self.resume = 0;
            }
        }
    }

    fn spawn(&mut self, v: &Values, place: f32, wait: usize, n: usize) {
        let Some(slot) = (0..GRAINS_MOST).map(|k| (self.next + k) % GRAINS_MOST).find(|k| !self.grains[*k].on) else {
            return;
        };
        self.next = (slot + 1) % GRAINS_MOST;
        let rng = &mut self.rng;
        let mut semis = v[P::PITCH] + self.key + v[P::DRIFT] * 0.01 * rng.bell();
        if rng.unit() < v[P::OTHER] {
            let all: f32 = self.heights.iter().sum();
            let mut at = rng.unit() * all;
            for (k, share) in self.heights.iter().enumerate() {
                at -= share;
                if at < 0.0 {
                    semis += (k as i32 + LOWEST) as f32;
                    break;
                }
            }
        }
        let same = semis == 0.0;
        let ratio = if same { 1.0 } else { (semis / 12.0).exp2().clamp(0.125, 4.0) };
        let turned = (v[P::PACE] < 0.0 && !self.frozen) || (self.frozen && v[P::WALK] < 0.0);
        let backwards = turned != (rng.unit() < v[P::BACK]);
        let step = if backwards { -ratio } else { ratio };
        // How much further behind it falls with every sample.
        let falls = if self.frozen { -step } else { 1.0 - step };
        let room = self.ring.len() as f32 - 80.0;
        let mut len = (v[P::SIZE] * self.rate).max(32.0);
        if falls.abs() * len > room * 0.9 {
            len = room * 0.9 / falls.abs();
        }
        if len < 32.0 {
            return;
        }
        let run = if self.frozen { self.walk } else { self.lag } as f32;
        let mut lag = place * self.rate + run + v[P::STRAY] * self.rate * rng.unit();
        lag = lag.clamp(6.0 + (-falls * len).max(0.0), room + 40.0 - (falls * len).max(0.0));
        let base = self.ring.now - if self.frozen { 0 } else { n as i64 } + if self.frozen { 0 } else { wait as i64 };
        let edge = 0.012 + 0.488 * v[P::SOFT];
        let (l, r) = pan(v[P::SPREAD] * rng.both());
        self.grains[slot] = Grain {
            on: true,
            wait,
            at: base - lag as i64,
            part: if same { 0.0 } else { rng.unit() },
            step,
            t: 0.0,
            dt: 1.0 / len,
            edge: 1.0 / edge,
            l,
            r,
            height: semis,
        };
    }

    /// Lets new grains fly where it is time for them.
    fn sow(&mut self, v: &Values, ctx: &Ctx, place: f32, n: usize) {
        let beats = BEATS[v.pick(P::BEAT).min(12)] as f64;
        let len = v[P::SIZE] * self.rate;
        let count = v[P::COUNT];
        // How many of them are in the air at once, for the loudness.
        let many;
        if beats > 0.0 {
            let per = ctx.beats_per_sample();
            many = count * 0.25 * len / (beats / per) as f32;
            // The first tick that is not before this slice.
            let k = (ctx.beat / beats - 1e-9).ceil();
            let at = ((k * beats - ctx.beat) / per).max(0.0) as usize;
            if at < n && self.tick != k as i64 {
                self.tick = k as i64;
                let each = count * 0.25;
                let all = each as usize + (self.rng.unit() < each.fract()) as usize;
                for _ in 0..all.min(8) {
                    let late = v[P::UNEVEN] * self.rng.unit() * 0.5 * (beats / per) as f32;
                    self.spawn(v, place, at + late as usize, n);
                }
            }
        } else {
            many = count;
            let step = len / count;
            self.until -= n as f32;
            // After a change of the settings nobody should have to wait for the old distance.
            self.until = self.until.min(step * 3.0);
            let mut guard = 0;
            while self.until < 0.0 && guard < 16 {
                let at = (n as f32 + self.until).max(0.0) as usize;
                self.spawn(v, place, at.min(n - 1), n);
                let chance = -(self.rng.unit().max(0.02)).ln();
                self.until += step * mix(1.0, chance.min(3.0), v[P::UNEVEN]).max(0.05);
                guard += 1;
            }
        }
        // Grains that tell the same story add up fully, others only by their strength.
        let edge = 0.012 + 0.488 * v[P::SOFT];
        let own = (-v[P::STRAY] / 0.004).exp() * (1.0 - v[P::OTHER]) * (1.0 - v[P::BACK]) * if self.key == 0.0 { 1.0 } else { 0.0 };
        let same = many * (1.0 - edge);
        let other = (many * (1.0 - 1.257 * edge)).sqrt();
        let goal = 1.0 / mix(other, same, own).max(1.0);
        self.even += (goal - self.even) * glide(0.02, self.rate / n as f32);
    }

    fn fly(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let ring = &self.ring;
        let even = self.even;
        let mut far = [[0f32; PIECE_MOST]; 2];
        for g in self.grains.iter_mut().filter(|g| g.on) {
            if g.wait >= n {
                g.wait -= n;
                continue;
            }
            let from = std::mem::take(&mut g.wait);
            let m = (n - from).min(((1.0 - g.t) / g.dt) as usize + 1);
            // How loud it is on its way.
            let mut w = [0f32; SLICE];
            for (k, w) in w[..m].iter_mut().enumerate() {
                let t = g.t + k as f32 * g.dt;
                let s = (t.min(1.0 - t) * g.edge).clamp(0.0, 1.0);
                *w = s * s * (3.0 - 2.0 * s);
            }
            let end = g.part + g.step * (m - 1) as f32;
            let low = g.part.min(end).floor() as i64 - 1;
            let high = g.part.max(end).floor() as i64 + 2;
            let count = ((high - low + 1) as usize).min(PIECE_MOST);
            for (side, (y, gain)) in [(&mut *l, g.l * even), (&mut *r, g.r * even)].into_iter().enumerate() {
                let far = &mut far[side][..count];
                ring.read(side, g.at + low, far);
                let y = &mut y[from..from + m];
                if g.step == 1.0 && g.part == 0.0 {
                    for k in 0..m {
                        y[k] += far[k + 1] * w[k] * gain;
                    }
                    continue;
                }
                let first = g.part - low as f32;
                for k in 0..m {
                    let p = first + g.step * k as f32;
                    let i = (p as usize).clamp(1, count - 3);
                    let f = p - i as f32;
                    let (a, b, c, d) = (far[i - 1], far[i], far[i + 1], far[i + 2]);
                    let x = if g.step.abs() > 1.15 {
                        // Rounder than the other one: what would fold back from above is taken away.
                        let e = 1.0 - f;
                        (e * e * e * a
                            + (4.0 + f * f * (3.0 * f - 6.0)) * b
                            + (4.0 + e * e * (3.0 * e - 6.0)) * c
                            + f * f * f * d)
                            * (1.0 / 6.0)
                    } else {
                        let c1 = 0.5 * (c - a);
                        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
                        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
                        ((c3 * f + c2) * f + c1) * f + b
                    };
                    y[k] += x * w[k] * gain;
                }
            }
            g.t += m as f32 * g.dt;
            let p = g.part + g.step * m as f32;
            g.at += p.floor() as i64;
            g.part = p - p.floor();
            if g.t >= 1.0 - 1e-6 {
                g.on = false;
            }
        }
    }

    /// Columns for the hills in the window: what is in the ring.
    fn paint(&mut self, l: &[f32], r: &[f32], v: &Values, ctx: &Ctx, place: f32) {
        let n = l.len();
        let seconds = if self.ring.is_empty() { 2.0 } else { self.ring.len() as f32 / self.rate };
        if !self.frozen {
            let c = corner(1800.0, self.rate);
            for (a, b) in l.iter().zip(r) {
                let x = 0.5 * (a + b);
                self.peak = self.peak.max(a.abs()).max(b.abs());
                let h = self.shine.high(x, c);
                self.sum[0] += x * x;
                self.sum[1] += h * h;
            }
            self.filled += n as f32 / (seconds * self.rate / show::COLUMNS as f32);
            self.scroll = (self.scroll + n as f32 / self.rate).rem_euclid(4096.0);
            if self.filled >= 1.0 {
                self.filled = self.filled.fract();
                ctx.probe(show::LOUD + self.column, self.peak);
                ctx.probe(show::BRIGHT + self.column, (self.sum[1] / self.sum[0].max(1e-9)).sqrt());
                self.column = (self.column + 1) % show::COLUMNS;
                self.peak = 0.0;
                self.sum = [0.0; 2];
            }
        }
        self.count += n;
        if self.count < 512 {
            return;
        }
        self.count = 0;
        ctx.probe(show::HEAD, self.column as f32);
        ctx.probe(show::PART, self.filled);
        ctx.probe(show::SECONDS, seconds);
        ctx.probe(show::SCROLL, self.scroll);
        ctx.probe(show::FROZEN, self.frozen as u8 as f32);
        ctx.probe(show::DUCK, self.duck);
        let run = if self.frozen { self.walk } else { self.lag } as f32 / self.rate;
        ctx.probe(show::PLACE, place + run);
        ctx.probe(show::REACH, v[P::STRAY]);
        let bytes = self.ring.bytes() + self.fog.as_ref().map_or(0, Fog::bytes) + self.valley.as_ref().map_or(0, Valley::bytes);
        ctx.probe(show::BYTES, bytes as f32);
        for (k, g) in self.grains.iter().enumerate() {
            let at = show::GRAINS + 4 * k;
            let s = if g.on && g.wait == 0 { (g.t.min(1.0 - g.t) * g.edge).clamp(0.0, 1.0) } else { 0.0 };
            ctx.probe(at, (self.ring.now - g.at) as f32 / self.rate);
            ctx.probe(at + 1, g.height);
            ctx.probe(at + 2, if g.step < 0.0 { -s } else { s });
            ctx.probe(at + 3, 0.5 * (g.r * g.r - g.l * g.l));
        }
        if let Some(fog) = &self.fog {
            for (k, b) in fog.bands.iter().enumerate() {
                ctx.probe(show::FOG + k, *b);
            }
        } else {
            (0..BANDS).for_each(|k| ctx.probe(show::FOG + k, 0.0));
        }
    }
}

impl Engine for Haze {
    fn event(&mut self, event: Event, v: &Values, _ctx: &mut Ctx) {
        match event {
            Event::On { key, .. } => {
                if self.held < self.keys.len() {
                    self.keys[self.held] = key;
                    self.held += 1;
                }
                if v.pick(P::KEYS) & 1 == 1 {
                    self.key = (key as f32 - 60.0).clamp(-36.0, 36.0);
                }
            }
            Event::Off { key, .. } => {
                if let Some(k) = self.keys[..self.held].iter().position(|x| *x == key) {
                    self.keys.copy_within(k + 1..self.held, k);
                    self.held -= 1;
                }
                if self.held > 0 && v.pick(P::KEYS) & 1 == 1 {
                    self.key = (self.keys[self.held - 1] as f32 - 60.0).clamp(-36.0, 36.0);
                }
            }
            Event::Panic => {
                self.held = 0;
                self.key = 0.0;
                self.grains = [Grain::default(); GRAINS_MOST];
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        self.tables(ctx);
        if v.pick(P::KEYS) & 1 == 0 {
            self.key = 0.0;
        }
        let beats = BEATS[v.pick(P::PLACE_BEAT).min(12)];
        let place = if beats > 0.0 { (beats * 60.0 / ctx.tempo).min(6.0) } else { v[P::PLACE] };
        self.room(v, ctx, place, n);
        self.ice(v, ctx, n);

        // Into the ring goes what comes in, and what comes back.
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let (l, r) = (&mut l[..n], &mut r[..n]);
        let feed = v[P::FEED];
        for k in 0..n {
            l[k] = io.l[k] + soft(self.back[0][k] * feed);
            r[k] = io.r[k] + soft(self.back[1][k] * feed);
        }
        let grains = v.on(P::GRAINS) && !self.ring.is_empty();
        if grains && !self.frozen {
            if self.resume < 256 {
                for k in 0..n {
                    let g = ((self.resume + k) as f32 / 256.0).min(1.0);
                    l[k] *= g;
                    r[k] *= g;
                }
                self.resume += n;
            }
            self.ring.write(l, r);
        }

        // Where the grains read.
        if self.frozen {
            let piece = (v[P::PIECE] * rate) as f64;
            self.walk = (self.walk - v[P::WALK] as f64 * n as f64).rem_euclid(piece.max(1.0));
        } else {
            self.lag += (1.0 - v[P::PACE] as f64) * n as f64;
            let grab = GRAB_BEATS[v.pick(P::GRAB).min(6)];
            if grab > 0.0 {
                let k = ((ctx.beat + n as f64 * ctx.beats_per_sample()) / grab).floor() as i64;
                if k != self.grab {
                    self.grab = k;
                    self.lag = 0.0;
                }
            } else if v[P::PACE] == 1.0 {
                self.lag *= 0.999;
            }
            let most = (self.ring.len() as f64 - place as f64 * rate as f64 - 200.0).max(0.0);
            if grab == 0.0 && self.lag > most.min(FREE as f64 * rate as f64) {
                self.lag = 0.0;
            }
            if self.lag < -(place as f64) * rate as f64 {
                self.lag = if grab == 0.0 { most.min(FREE as f64 * rate as f64) } else { -(place as f64) * rate as f64 };
            }
        }

        if grains {
            self.sow(v, ctx, place, n);
            l.fill(0.0);
            r.fill(0.0);
            self.fly(l, r);
        } else {
            self.grains.iter_mut().for_each(|g| g.on = false);
            if v.on(P::GRAINS) {
                // The ring is on its way.
                l.fill(0.0);
                r.fill(0.0);
            }
        }

        let blur = v[P::BLUR];
        if let Some(fog) = &mut self.fog {
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            a[..n].copy_from_slice(l);
            b[..n].copy_from_slice(r);
            fog.run(&mut a[..n], &mut b[..n], &Air { time: v[P::TIME], melt: v[P::MELT], glass: v[P::GLASS], hold: self.frozen });
            let (dry, wet) = ((1.0 - blur).sqrt(), blur.sqrt());
            for k in 0..n {
                l[k] = l[k] * dry + a[k] * wet;
                r[k] = r[k] * dry + b[k] * wet;
            }
        }
        let hall = v[P::VALLEY];
        if let Some(valley) = &mut self.valley {
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            a[..n].copy_from_slice(l);
            b[..n].copy_from_slice(r);
            valley.run(&mut a[..n], &mut b[..n], v[P::ROOM], v[P::ECHO], v[P::LIGHT]);
            let (dry, wet) = ((1.0 - hall * hall).sqrt(), hall);
            for k in 0..n {
                l[k] = l[k] * dry + a[k] * wet;
                r[k] = r[k] * dry + b[k] * wet;
            }
        }

        // What comes back is thinner than what went out.
        let (cut, top) = (Tune::new(v[P::LOW], 0.3, rate), Tune::new(v[P::HIGH].min(rate * 0.45), 0.3, rate));
        let calm = corner(8.0, rate);
        for (side, x) in [&mut *l, &mut *r].into_iter().enumerate() {
            for (x, back) in x.iter_mut().zip(&mut self.back[side]) {
                let y = self.low[side].tick(*x, &cut).high;
                *x = self.high[side].tick(y, &top).low;
                *back = self.calm[side].high(*x, calm);
            }
            self.low[side].settle();
            self.high[side].settle();
        }

        let level = db(v[P::LEVEL]);
        let wide = v[P::WIDE];
        let (up, down) = (glide(0.004, rate), glide(0.28, rate));
        let m = v[P::MIX];
        let (dry, wet) = ((2.0 * (1.0 - m)).min(1.0), (2.0 * m).min(1.0));
        let duck = v[P::DUCK];
        let mut top = 0f32;
        let step = {
            let e = self.loud.0;
            let goal = db(-26.0 * duck * ((to_db(e) + 42.0) / 36.0).clamp(0.0, 1.0));
            (goal - self.duck) / n as f32
        };
        self.paint(io.l, io.r, v, ctx, place);
        for k in 0..n {
            self.loud.tick(io.l[k].abs().max(io.r[k].abs()), up, down);
            self.duck += step;
            let g = level * self.duck;
            let (mid, side) = (0.5 * (l[k] + r[k]), 0.5 * (l[k] - r[k]) * wide);
            let (a, b) = (ceiling((mid + side) * g) * wet, ceiling((mid - side) * g) * wet);
            top = top.max(a.abs()).max(b.abs());
            io.l[k] = io.l[k] * dry + a;
            io.r[k] = io.r[k] * dry + b;
        }
        ctx.probe(show::WET, top);
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        let mut new = new.downcast::<Stores>().ok()?;
        if new.new[0] && new.ring.len() == self.want.0 && new.ring.len() != self.ring.len() {
            if self.ring.is_empty() {
                self.grains.iter_mut().for_each(|g| g.on = false);
                self.resume = 0;
            } else if !new.ring.is_empty() {
                new.ring.inherit(&self.ring);
            }
            std::mem::swap(&mut self.ring, &mut new.ring);
        }
        if new.new[1] && new.fog.is_some() == self.want.1 && new.fog.is_some() != self.fog.is_some() {
            std::mem::swap(&mut self.fog, &mut new.fog);
        }
        if new.new[2] && new.valley.is_some() == self.want.2 && new.valley.is_some() != self.valley.is_some() {
            std::mem::swap(&mut self.valley, &mut new.valley);
        }
        Some(new)
    }
}

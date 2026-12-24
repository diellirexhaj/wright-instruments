//! Widewright: how wide a sound is, how much of that survives in mono, and where it stands.
//! Everything that makes it wider goes into the difference between left and right only, which is
//! gone when both are added. So the mono sum stays what it was.

mod face;
mod lag;
mod make;
mod sounds;
mod turn;

use crate::bank::{Bank, MOST};
use crate::parts;
use crate::spectral::{WAY_TABLE, Way};
use lag::Lag;
use make::Maker;
use std::sync::Arc;
use turn::{Head, Weights, later};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::{db, glide, mix, to_db};

pub const KINDS: &[&str] = &["Scatter", "Delay", "Detune", "Smear"];
pub const PANS: &[&str] = &["Balance", "Move both", "Around the head"];

const fn wide(id: &'static str, name: &'static str) -> Def {
    Def::num(id, name, 0.0, 2.0, 1.0, Unit::Percent)
}

params! { P {
    "Width" {
        WIDTH = wide("width", "Width"),
        W1 = wide("w1", "Width 1"),
        W2 = wide("w2", "Width 2"),
        W3 = wide("w3", "Width 3"),
        W4 = wide("w4", "Width 4"),
        X1 = Def::hz("x1", "First edge", 60.0, 1000.0, 180.0),
        X2 = Def::hz("x2", "Second edge", 200.0, 6000.0, 1400.0),
        X3 = Def::hz("x3", "Third edge", 1000.0, 16_000.0, 6000.0),
        MONO = Def::hz("mono", "Mono below", 20.0, 600.0, 20.0),
        GUARD = Def::pct("guard", "Mono guard", 0.0)
    }
    "Stereo maker" {
        MAKE = Def::pct("make", "Stereo maker", 0.0),
        KIND = Def::pick("kind", "Made by", KINDS, 0),
        SIZE = Def::pct("size", "Size", 0.4),
        MOTION = Def::pct("motion", "Motion", 0.0),
        MAKE_LOW = Def::hz("make_low", "From", 20.0, 4000.0, 180.0),
        MAKE_HIGH = Def::hz("make_high", "To", 400.0, 20_000.0, 20_000.0),
        ROOM = Def::pct("room", "Room", 0.0),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.4)
    }
    "Place" {
        PAN = Def::both("pan", "Pan", 0.0),
        PAN_KIND = Def::pick("pan_kind", "Pan by", PANS, 0),
        TURN = Def::num("turn", "Turn", -45.0, 45.0, 0.0, Unit::Degrees),
        OFFSET = Def::num("offset", "Left and right apart", -0.03, 0.03, 0.0, Unit::Seconds),
        SWAP = Def::switch("swap", "Swap sides", false),
        FLIP = Def::switch("flip", "Flip right", false)
    }
    "Middle" {
        M_LOW = Def::db("m_low", "Middle low", -18.0, 18.0, 0.0),
        M_LOW_F = Def::hz("m_low_f", "Middle low at", 30.0, 1000.0, 120.0),
        M_BELL = Def::db("m_bell", "Middle bell", -18.0, 18.0, 0.0),
        M_BELL_F = Def::hz("m_bell_f", "Middle bell at", 100.0, 12_000.0, 1500.0),
        M_BELL_Q = Def::num("m_bell_q", "Middle bell narrowness", 0.3, 8.0, 0.8, Unit::None).curved(Curve::Log),
        M_HIGH = Def::db("m_high", "Middle high", -18.0, 18.0, 0.0),
        M_HIGH_F = Def::hz("m_high_f", "Middle high at", 1000.0, 18_000.0, 7000.0)
    }
    "Side" {
        S_LOW = Def::db("s_low", "Side low", -18.0, 18.0, 0.0),
        S_LOW_F = Def::hz("s_low_f", "Side low at", 30.0, 1000.0, 200.0),
        S_BELL = Def::db("s_bell", "Side bell", -18.0, 18.0, 0.0),
        S_BELL_F = Def::hz("s_bell_f", "Side bell at", 100.0, 12_000.0, 2500.0),
        S_BELL_Q = Def::num("s_bell_q", "Side bell narrowness", 0.3, 8.0, 0.8, Unit::None).curved(Curve::Log),
        S_HIGH = Def::db("s_high", "Side high", -18.0, 18.0, 0.0),
        S_HIGH_F = Def::hz("s_high_f", "Side high at", 1000.0, 18_000.0, 9000.0)
    }
    "Output" {
        MIDDLE = Def::db("middle", "Middle", -24.0, 12.0, 0.0),
        SIDES = Def::db("sides", "Sides", -24.0, 12.0, 0.0),
        MATCH = Def::switch("match", "Keeps the loudness", false),
        LISTEN = Def::pick("listen", "Listen to", &["Result", "Mono", "Sides", "Difference"], 0),
        TRIM = Def::db("trim", "Trim", -12.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

/// Pairs of left and right for the picture of the sound.
pub const DOTS: usize = 420;
pub const AT_DOT: usize = 0;
pub const AT_NEXT: usize = 2 * DOTS;
/// Loudness in every direction, from left to right.
pub const RAYS: usize = 60;
pub const AT_RAY: usize = 900;
/// Correlation, mono loss, balance, gain of the match, then share of sides of the four bands and
/// what the guard leaves of them.
pub const AT_NOW: usize = 1000;
/// How much later the right side comes in seconds, and how sure that is.
pub const AT_LAG: usize = 1030;

pub const SPEC: Spec = Spec {
    name: "Widewright",
    id: "widewright",
    tagline: "Width that survives in mono, and a place for every sound",
    family: Family::Effect,
    size: (1060.0, 624.0),
    theme: Theme::new(0x070b1d, 0x0f1631, 0xdfe8ff, 0x5fe0ff)
        .second(0xb48cff)
        .dim(0x7f8db8)
        .line(0x24305c)
        .glass(0x050816)
        .knob(Knob::Arc, 0x18224a)
        .surface(Surface::Stars)
        .faces(Face::Light, Face::Light)
        .round(10.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Wide::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// The curves for the middle (0) and the sides (1): kind, gain, frequency, narrowness.
pub fn curve(v: impl Fn(P) -> f32, which: usize) -> [(usize, f32, f32, f32); 3] {
    if which == 0 {
        [(0, v(P::M_LOW), v(P::M_LOW_F), 0.7), (1, v(P::M_BELL), v(P::M_BELL_F), v(P::M_BELL_Q)), (2, v(P::M_HIGH), v(P::M_HIGH_F), 0.7)]
    } else {
        [(0, v(P::S_LOW), v(P::S_LOW_F), 0.7), (1, v(P::S_BELL), v(P::S_BELL_F), v(P::S_BELL_Q)), (2, v(P::S_HIGH), v(P::S_HIGH_F), 0.7)]
    }
}

pub fn coeffs(p: (usize, f32, f32, f32), rate: f64) -> Coeffs {
    let (gain, f) = (p.1 as f64, (p.2 as f64).min(rate * 0.45));
    match p.0 {
        0 => Coeffs::low_shelf(f, gain, rate),
        1 => Coeffs::peak(f, gain, p.3 as f64, rate),
        _ => Coeffs::high_shelf(f, gain, rate),
    }
}

struct Wide {
    rate: f32,
    way: Way,
    bank: Bank,
    maker: Maker,
    apart: [Line; 2],
    lag: Lag,
    filters: [[Biquad; 3]; 2],
    set: [[(usize, f32, f32, f32); 3]; 2],
    head: Head,
    dry: [Line; 2],
    /// Power of the middle and the sides in every band.
    power: [[f32; 2]; MOST],
    kept: [f32; MOST],
    loud: [f32; 2],
    even: f32,
    /// Sums of l*l, r*r and l*r of what goes out.
    out: [f32; 3],
    rays: [f32; RAYS],
    dot: usize,
    skip: usize,
}

impl Wide {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        // There is no spectrum here, so that natural and live are the same.
        let way = if shared.array(WAY_TABLE).is_some() { Way::read(shared, Way::Linear) } else { Way::Linear };
        let bank = Bank::new(rate, way != Way::Linear);
        let late = bank.latency();
        let nothing = || Biquad::new(Coeffs::peak(1000.0, 0.0, 1.0, rate as f64));
        Self {
            rate,
            way,
            lag: Lag::new(rate),
            maker: Maker::new(rate),
            apart: std::array::from_fn(|_| Line::new((0.031 * rate) as usize + 8)),
            filters: std::array::from_fn(|_| std::array::from_fn(|_| nothing())),
            set: [[(9, 0.0, 0.0, 0.0); 3]; 2],
            head: Head::new(rate),
            dry: std::array::from_fn(|_| Line::new(late + 4)),
            power: [[0.0; 2]; MOST],
            kept: [1.0; MOST],
            loud: [0.0; 2],
            even: 1.0,
            out: [0.0; 3],
            rays: [0.0; RAYS],
            dot: 0,
            skip: 0,
            bank,
        }
    }
}

impl Engine for Wide {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let late = self.bank.latency();
        // The bands and the place below which all is mono, put in one row.
        let x1 = v[P::X1];
        let x2 = v[P::X2].max(x1 * 1.2);
        let edges = [x1, x2, v[P::X3].max(x2 * 1.2)];
        let widths = [v[P::W1], v[P::W2], v[P::W3], v[P::W4]].map(|w| w * v[P::WIDTH]);
        let mono = v[P::MONO];
        let with_mono = mono > 21.0;
        let mut cuts = [0f32; MOST - 1];
        let mut weights = [0f32; MOST];
        let count = if with_mono {
            let mono = mono.max(crate::bank::LOWEST);
            let below = edges.iter().filter(|e| **e < mono).count();
            for k in 0..4 {
                cuts[k] = if k < below {
                    edges[k]
                } else if k == below {
                    mono
                } else {
                    edges[k - 1]
                };
            }
            for (k, w) in weights.iter_mut().enumerate() {
                *w = if k <= below { 0.0 } else { widths[k - 1] };
            }
            4
        } else {
            cuts[..3].copy_from_slice(&edges);
            weights[..4].copy_from_slice(&widths);
            3
        };
        self.bank.tune(&cuts[..count]);
        for which in 0..2 {
            let want = curve(|p| v[p], which);
            for k in 0..3 {
                if want[k] != self.set[which][k] {
                    self.set[which][k] = want[k];
                    self.filters[which][k].c = coeffs(want[k], rate as f64);
                }
            }
        }
        let used: [[bool; 3]; 2] = std::array::from_fn(|w| std::array::from_fn(|k| self.set[w][k].1.abs() > 0.01));
        let (sin, cos) = v[P::TURN].to_radians().sin_cos();
        let offset = v[P::OFFSET] * rate;
        let (swap, flip) = (v.on(P::SWAP), if v.on(P::FLIP) { -1.0 } else { 1.0 });
        let make = make::Settings {
            amount: v[P::MAKE],
            kind: v.pick(P::KIND),
            size: v[P::SIZE],
            motion: v[P::MOTION],
            low: v[P::MAKE_LOW],
            high: v[P::MAKE_HIGH],
            room: v[P::ROOM],
            room_size: v[P::ROOM_SIZE],
        };
        self.maker.set(&make);
        let guard = v[P::GUARD];
        // The guard keeps the correlation of every band above this.
        let least = mix(-0.9, 0.6, guard);
        let allowed = (1.0 - least) / (1.0 + least);
        let slow = glide(0.06, rate);
        let kept_speed = glide(0.03, rate);
        let weights_pan = Weights::new(v.pick(P::PAN_KIND), v[P::PAN]);
        self.head.aim(v[P::PAN]);
        let (middle, sides, trim, part) = (db(v[P::MIDDLE]), db(v[P::SIDES]), db(v[P::TRIM]), v[P::MIX]);
        let (listen, even) = (v.pick(P::LISTEN), v.on(P::MATCH));
        let meter = glide(0.15, rate);
        for i in 0..n {
            let x = [io.l[i], io.r[i]];
            for c in 0..2 {
                self.dry[c].push(x[c]);
            }
            let dry = [self.dry[0].at(late), self.dry[1].at(late)];
            let (mut l, mut r) = (x[0], x[1] * flip);
            if swap {
                (l, r) = (r, l);
            }
            self.lag.push([l, r]);
            self.apart[0].push(l);
            self.apart[1].push(r);
            if offset.abs() > 0.01 {
                l = later(&self.apart[0], offset.max(0.0));
                r = later(&self.apart[1], (-offset).max(0.0));
            }
            if sin != 0.0 {
                (l, r) = (l * cos - r * sin, l * sin + r * cos);
            }
            let (m, s) = ((l + r) * 0.5, (l - r) * 0.5);
            let s = s + self.maker.tick(m);
            let bands = self.bank.tick([m, s], count);
            let (mut m, mut s) = (0.0, 0.0);
            for (k, b) in bands.iter().enumerate().take(count + 1) {
                m += b[0];
                let mut side = b[1] * weights[k];
                let p = &mut self.power[k];
                p[0] += (b[0] * b[0] - p[0]) * slow;
                p[1] += (side * side - p[1]) * slow;
                if guard > 0.0 {
                    let want = (allowed * p[0] / p[1].max(1e-12)).sqrt().min(1.0);
                    self.kept[k] += (want - self.kept[k]) * kept_speed;
                    side *= self.kept[k];
                } else {
                    self.kept[k] = 1.0;
                }
                s += side;
            }
            for k in 0..3 {
                if used[0][k] {
                    m = self.filters[0][k].tick(m as f64) as f32;
                }
                if used[1][k] {
                    s = self.filters[1][k].tick(s as f64) as f32;
                }
            }
            m *= middle;
            s *= sides;
            let mut y = match weights_pan {
                Weights::Head => self.head.tick(m, s),
                Weights::Mix(w) => {
                    let (l, r) = (m + s, m - s);
                    [l * w[0] + r * w[1], l * w[2] + r * w[3]]
                }
            };
            self.loud[0] += (dry[0] * dry[0] + dry[1] * dry[1] - self.loud[0]) * meter * 0.4;
            self.loud[1] += (y[0] * y[0] + y[1] * y[1] - self.loud[1]) * meter * 0.4;
            let want = if even && self.loud[1] > 1e-8 { (self.loud[0] / self.loud[1]).sqrt().clamp(0.25, 4.0) } else { 1.0 };
            self.even += (want - self.even) * meter;
            for c in 0..2 {
                y[c] = mix(dry[c], y[c] * trim * self.even, part);
            }
            self.out[0] += (y[0] * y[0] - self.out[0]) * meter;
            self.out[1] += (y[1] * y[1] - self.out[1]) * meter;
            self.out[2] += (y[0] * y[1] - self.out[2]) * meter;
            self.skip += 1;
            if self.skip >= 7 {
                self.skip = 0;
                self.dot = (self.dot + 1) % DOTS;
                ctx.probe(AT_DOT + 2 * self.dot, y[0]);
                ctx.probe(AT_DOT + 2 * self.dot + 1, y[1]);
                // From the left (0) over the middle to the right (1).
                let (m, s) = (y[0] + y[1], y[1] - y[0]);
                let power = m * m + s * s;
                if power > 1e-7 {
                    let angle = 0.5 + s.atan2(m.abs()) / std::f32::consts::PI;
                    let ray = ((angle * RAYS as f32) as usize).min(RAYS - 1);
                    self.rays[ray] += power * 0.02;
                }
                self.rays.iter_mut().for_each(|r| *r *= 0.9985);
            }
            let to = match listen {
                1 => [(y[0] + y[1]) * 0.5; 2],
                2 => [(y[0] - y[1]) * 0.5, (y[1] - y[0]) * 0.5],
                3 => [dry[0] - y[0], dry[1] - y[1]],
                _ => y,
            };
            io.l[i] = to[0];
            io.r[i] = to[1];
        }
        self.filters.iter_mut().flatten().for_each(Biquad::settle);
        self.lag.work();
        ctx.probe(AT_LAG, self.lag.found.0);
        ctx.probe(AT_LAG + 1, self.lag.found.1);
        ctx.probe(AT_NEXT, self.dot as f32);
        for (k, r) in self.rays.iter().enumerate() {
            ctx.probe(AT_RAY + k, *r);
        }
        let [ll, rr, lr] = self.out;
        let there = ll + rr > 1e-9;
        ctx.probe(AT_NOW, if there { lr / (ll * rr).sqrt().max(1e-12) } else { 0.0 });
        // Loudness of the mono sum compared to both sides together.
        ctx.probe(AT_NOW + 1, if there { 0.5 * to_db(((ll + rr + 2.0 * lr) / (2.0 * (ll + rr))).max(1e-6)) } else { 0.0 });
        ctx.probe(AT_NOW + 2, if there { (rr - ll) / (ll + rr) } else { 0.0 });
        ctx.probe(AT_NOW + 3, self.even);
        for k in 0..4 {
            // The bands of the player, without the part that the mono maker has cut off.
            let shift = if with_mono { cuts[..4].iter().position(|c| *c == mono.max(crate::bank::LOWEST)).unwrap_or(0) } else { 9 };
            let from = if k >= shift { k + 1 } else { k };
            let p = self.power[from.min(MOST - 1)];
            ctx.probe(AT_NOW + 4 + k, if p[0] + p[1] > 1e-10 { p[1] / (p[0] + p[1]) } else { 0.0 });
            ctx.probe(AT_NOW + 8 + k, self.kept[from.min(MOST - 1)]);
        }
        parts::tell_way(ctx, self.way, late);
    }

    fn latency(&self) -> usize {
        self.bank.latency()
    }
}

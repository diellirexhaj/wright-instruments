//! Exciterwright: brings back what a dull sound has lost. New harmonics grow out of four bands,
//! quiet detail in the highs is opened up, and a deep note is rebuilt from its harmonics for
//! speakers that cannot play it. All of it is added to the sound, which itself stays untouched.

mod air;
mod bass;
mod face;
mod grow;
mod sounds;

use air::Air;
use bass::Bass;
use grow::{Grower, Row};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Family, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::analyse::Analyser;
use wright_dsp::delay::Line;
use wright_dsp::store::Later;
use wright_dsp::{db, glide, mix};

pub const KINDS: &[&str] = &["Tube", "Tape", "Iron", "Diode"];
pub const BANDS: usize = 4;

const fn wide(id: &'static str, name: &'static str) -> Def {
    Def::num(id, name, 0.0, 2.0, 1.0, Unit::Percent)
}

params! { P {
    "Harmonics" {
        A1 = Def::pct("a1", "Harmonics 1", 0.0),
        K1 = Def::pick("k1", "Character 1", KINDS, 2),
        E1 = Def::both("e1", "Even or odd 1", 0.0),
        W1 = wide("w1", "Width 1"),
        A2 = Def::pct("a2", "Harmonics 2", 0.15),
        K2 = Def::pick("k2", "Character 2", KINDS, 0),
        E2 = Def::both("e2", "Even or odd 2", 0.0),
        W2 = wide("w2", "Width 2"),
        A3 = Def::pct("a3", "Harmonics 3", 0.25),
        K3 = Def::pick("k3", "Character 3", KINDS, 0),
        E3 = Def::both("e3", "Even or odd 3", 0.0),
        W3 = wide("w3", "Width 3"),
        A4 = Def::pct("a4", "Harmonics 4", 0.25),
        K4 = Def::pick("k4", "Character 4", KINDS, 1),
        E4 = Def::both("e4", "Even or odd 4", 0.0),
        W4 = wide("w4", "Width 4"),
        X1 = Def::hz("x1", "First edge", 60.0, 1000.0, 220.0),
        X2 = Def::hz("x2", "Second edge", 200.0, 6000.0, 1200.0),
        X3 = Def::hz("x3", "Third edge", 1000.0, 14_000.0, 4500.0),
        DENSE = Def::num("dense", "Density", 0.2, 8.0, 1.4, Unit::None).curved(Curve::Log),
        FOLLOW = Def::pct("follow", "Same at every level", 0.8),
        TOP = Def::hz("top", "Up to", 2000.0, 20_000.0, 18_000.0)
    }
    "Air" {
        MID_AIR = Def::pct("mid_air", "Presence", 0.0),
        HIGH_AIR = Def::pct("high_air", "Air", 0.2),
        QUIET = Def::pct("quiet", "Opens the quiet", 0.6),
        AIR_TUNE = Def::semi("air_tune", "Higher or lower", -12.0, 12.0, 0.0),
        CALM = Def::pct("calm", "Calm s", 0.5)
    }
    "Bass" {
        BASS = Def::pct("bass", "Bass harmonics", 0.0),
        BASS_F = Def::hz("bass_f", "Speakers start at", 30.0, 250.0, 90.0),
        BASS_COLOR = Def::pct("bass_color", "Colour", 0.4),
        KEEP = Def::pct("keep", "Deep notes stay", 1.0),
        SUB = Def::pct("sub", "Octave below", 0.0),
        STEADY = Def::pct("steady", "Steady", 0.3)
    }
    "Output" {
        PLACE = Def::pick("place", "Works on", &["Left and right", "Only the middle", "Only the sides"], 0),
        LISTEN = Def::pick("listen", "Listen to", &["Result", "What is new", "Harmonics", "Air", "Bass"], 0),
        MATCH = Def::switch("match", "Keeps the loudness", false),
        TRIM = Def::db("trim", "Trim", -12.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

/// Spectrum of what goes in, of what is new, and of the harmonics alone: 128 places each.
pub const AT_IN: usize = 0;
pub const AT_NEW: usize = 128;
/// Level of the harmonics of each band, lift of both air bands, bass, sub, gain of the match.
pub const AT_NOW: usize = 300;

pub const SPEC: Spec = Spec {
    name: "Exciterwright",
    id: "exciterwright",
    tagline: "Sparkle, air and deep notes for dull sounds",
    family: Family::Effect,
    size: (1040.0, 600.0),
    theme: Theme::new(0xead9b0, 0xf6ebcf, 0x3d2c12, 0xb8862b)
        .second(0x7a4a1e)
        .dim(0x8d7646)
        .line(0xd3bb84)
        .glass(0x2a1d0e)
        .knob(Knob::Metal, 0xe3bd62)
        .faces(Face::Serif, Face::Serif)
        .round(9.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Fizz::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Amount, character, even or odd, width of a band.
pub fn of_band(b: usize) -> [usize; 4] {
    let first = P::A1 as usize + 4 * b;
    [first, first + 1, first + 2, first + 3]
}

struct Fizz {
    rate: f32,
    grow: Grower,
    air: Air,
    bass: Bass,
    dry: [Line; 2],
    loud: [f32; 2],
    even: f32,
    seen: [Later<Analyser>; 2],
    shown: [f32; BANDS],
}

impl Fizz {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let grow = Grower::new(rate);
        let late = grow.latency();
        for k in 0..256 {
            shared.probe[k].set(0.0);
        }
        Self {
            rate,
            air: Air::new(rate),
            bass: Bass::new(rate),
            dry: std::array::from_fn(|_| Line::new(late + SLICE + 4)),
            loud: [0.0; 2],
            even: 1.0,
            seen: [0, 1].map(|_| Later::new(move |_| Analyser::new(rate))),
            shown: [0.0; BANDS],
            grow,
        }
    }
}

impl Engine for Fizz {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.seen.iter_mut().for_each(|s| s.show(ctx.watched()));
        let n = io.l.len();
        let late = self.grow.latency();
        let place = v.pick(P::PLACE);
        let mut x = [[0f32; SLICE]; 2];
        let mut dry = [[0f32; SLICE]; 2];
        for i in 0..n {
            let (l, r) = (io.l[i], io.r[i]);
            for (c, s) in [l, r].into_iter().enumerate() {
                self.dry[c].push(s);
                dry[c][i] = self.dry[c].at(late);
            }
            let (m, s) = ((l + r) * 0.5, (l - r) * 0.5);
            (x[0][i], x[1][i]) = match place {
                1 => (m, m),
                // Even harmonics of a sound and of the same sound upside down are alike, so the
                // sides go in once and are turned around afterwards.
                2 => (s, s),
                _ => (l, r),
            };
        }
        // The harmonics, already as late as the untouched sound.
        let x2 = v[P::X2].max(v[P::X1] * 1.3);
        let edges = [v[P::X1], x2, v[P::X3].max(x2 * 1.3)];
        let rows: [Row; BANDS] = std::array::from_fn(|b| {
            let first = 4 * b;
            Row {
                amount: v.nth(P::A1, first),
                kind: v.nth(P::A1, first + 1).round() as usize,
                even: v.nth(P::A1, first + 2),
                wide: v.nth(P::A1, first + 3),
                low: if b == 0 { 25.0 } else { edges[b - 1] },
                high: if b == 3 { 20_000.0 } else { edges[b] },
            }
        });
        let mut new = [[0f32; SLICE]; 2];
        self.grow.render(&x, n, &rows, v[P::DENSE], v[P::FOLLOW], v[P::TOP], &mut new);
        if place == 2 {
            new[1].iter_mut().for_each(|x| *x = -*x);
        }
        self.air.set(v[P::MID_AIR], v[P::HIGH_AIR], v[P::QUIET], v[P::AIR_TUNE], v[P::CALM]);
        self.bass.set(&bass::Settings {
            amount: v[P::BASS],
            freq: v[P::BASS_F],
            color: v[P::BASS_COLOR],
            keep: v[P::KEEP],
            sub: v[P::SUB],
            steady: v[P::STEADY],
        });
        let (trim, part, even) = (db(v[P::TRIM]), v[P::MIX], v.on(P::MATCH));
        let listen = v.pick(P::LISTEN);
        let speed = glide(0.35, self.rate);
        for i in 0..n {
            let from = match place {
                1 => [(dry[0][i] + dry[1][i]) * 0.5; 2],
                2 => {
                    let s = (dry[0][i] - dry[1][i]) * 0.5;
                    [s, -s]
                }
                _ => [dry[0][i], dry[1][i]],
            };
            let air = self.air.tick(from);
            let bass = self.bass.tick(from);
            let mut y = [0f32; 2];
            for c in 0..2 {
                y[c] = dry[c][i] + new[c][i] + air[c] + bass[c];
            }
            self.loud[0] += (dry[0][i] * dry[0][i] + dry[1][i] * dry[1][i] - self.loud[0]) * speed;
            self.loud[1] += (y[0] * y[0] + y[1] * y[1] - self.loud[1]) * speed;
            let want = if even && self.loud[1] > 1e-8 { (self.loud[0] / self.loud[1]).sqrt().clamp(0.25, 2.0) } else { 1.0 };
            self.even += (want - self.even) * speed;
            for c in 0..2 {
                let out = mix(dry[c][i], y[c] * trim * self.even, part);
                y[c] = match listen {
                    1 => out - dry[c][i],
                    2 => new[c][i],
                    3 => air[c],
                    4 => bass[c],
                    _ => out,
                };
            }
            // The sides alone would be nothing if both were added.
            let turned = if place == 2 { -1.0 } else { 1.0 };
            for (k, s) in [dry[0][i] + turned * dry[1][i], new[0][i] + air[0] + bass[0] + turned * (new[1][i] + air[1] + bass[1])]
                .into_iter()
                .enumerate()
            {
                if let Some(a) = self.seen[k].get()
                    && a.push(0.5 * s)
                {
                    for (b, t) in a.bands.iter().enumerate() {
                        ctx.probe([AT_IN, AT_NEW][k] + b, *t);
                    }
                }
            }
            io.l[i] = y[0];
            io.r[i] = y[1];
        }
        for b in 0..BANDS {
            // Falls by 40 dB in a second, so that it can be read.
            self.shown[b] = self.grow.level[b].max(self.shown[b] * 10f32.powf(-2.0 * n as f32 / self.rate));
            ctx.probe(AT_NOW + b, self.shown[b]);
        }
        for (k, x) in [self.air.lift[0], self.air.lift[1], self.bass.level[0], self.bass.level[1], self.even].into_iter().enumerate() {
            ctx.probe(AT_NOW + 4 + k, x);
        }
        self.air.settle();
        self.bass.settle();
    }

    fn latency(&self) -> usize {
        self.grow.latency()
    }
}

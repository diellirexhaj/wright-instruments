//! Duckwright: makes room for one sound in another. It looks at the second input band by band
//! and moves the first one out of its way, only where and only while it is needed.

mod face;
mod make;
mod sounds;

use crate::parts;
use crate::spectral::{Frame, Shaper, Way};
use make::{BINS, Maker, Settings};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Family, Io, Shared, Spec, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::{db, mix};

pub const COUNTS: [usize; 5] = [16, 32, 64, 128, BINS];

params! { P {
    "Room" {
        AMOUNT = Def::pct("amount", "Amount", 0.5),
        RANGE = Def::db("range", "At most", 1.0, 48.0, 18.0),
        LEVEL = Def::db("level", "Starts at", -60.0, 0.0, -42.0),
        WAY = Def::pick("way", "What it does", &["Makes room", "Lifts along", "Fills the gaps"], 0),
        BANDS = Def::pick("bands", "Bands", &["16", "32", "64", "128", "All"], 1),
        BLUR = Def::pct("blur", "Soft edges", 0.25),
        CLASH = Def::pct("clash", "Only where they clash", 0.0),
        TOGETHER = Def::pct("together", "All bands together", 0.0)
    }
    "Time" {
        ATTACK = Def::secs("attack", "Attack", 0.0005, 0.3, 0.004),
        HOLD = Def::secs("hold", "Hold", 0.0, 0.5, 0.0),
        RELEASE = Def::secs("release", "Release", 0.005, 2.0, 0.11),
        AHEAD = Def::secs("ahead", "Look ahead", 0.0, 0.01, 0.004),
        SLOW = Def::pct("slow", "Slower lows", 0.4),
        FREEZE = Def::switch("freeze", "Freeze", false)
    }
    "Where" {
        LOW = Def::hz("low", "From", 20.0, 20_000.0, 20.0),
        HIGH = Def::hz("high", "To", 20.0, 20_000.0, 20_000.0),
        PLACE = Def::pick("place", "Works on", &["Left and right", "Middle and side"], 0),
        LINK = Def::pct("link", "Link", 1.0),
        FOCUS = Def::both("focus", "Focus", 0.0)
    }
    "Output" {
        GAIN = Def::db("gain", "Side input", -24.0, 24.0, 0.0),
        SELF = Def::switch("self", "Listen to itself if nothing is connected", false),
        LISTEN = Def::pick("listen", "Listen to", &["Result", "Removed part", "Side input"], 0),
        QUALITY = Def::pick("quality", "Quality", &["Normal", "High", "Ultra"], 1).personal(),
        TRIM = Def::db("trim", "Trim", -12.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

/// How much each part of the spectrum counts, drawn by hand: this many bars from 0 to 2.
pub const WEIGHTS: usize = 32;
pub const WEIGHT: &str = "weight";

/// Numbers for the window: levels of both sounds and the change for up to 128 columns.
pub const COLUMNS: usize = 128;
pub const AT_SIDE: usize = 0;
pub const AT_MAIN: usize = 128;
pub const AT_MOVE: usize = 256;
pub const AT_STATE: usize = 640;

pub const SPEC: Spec = Spec {
    name: "Duckwright",
    id: "duckwright",
    tagline: "Moves one track out of the way of another, band by band",
    family: Family::Effect,
    side: true,
    size: (1056.0, 620.0),
    theme: Theme::new(0xf1e7d3, 0xf8f1e2, 0x26221d, 0xe2532f)
        .second(0x14746f)
        .dim(0x7b7163)
        .line(0xd8cbb2)
        .glass(0xfbf6ea)
        .knob(Knob::Dot, 0xfbf6ea)
        .faces(Face::Round, Face::Poster)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Room::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

struct Room {
    rate: f32,
    shaper: Shaper,
    maker: Maker,
    /// The second input waits here if the player wants less look-ahead.
    wait: [Line; 2],
    ahead: f32,
    shown: usize,
    quiet: f32,
}

/// Middle of one of the 32 bands.
#[cfg(test)]
pub fn hz(k: usize) -> f32 {
    make::band_hz(k, 32)
}

/// Longest look-ahead in seconds.
const FARTHEST: f32 = 0.010;

impl Room {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let shaper = Shaper::new(rate, 2048, Way::read(shared, Way::Linear));
        let maker = Maker::new(shaper.size, rate, shaper.spread, shaper.skirt(12));
        let line = || Line::new((2.0 * FARTHEST * rate) as usize + 8);
        (0..256).for_each(|k| shared.probe[k].set(-120.0));
        Self { rate, shaper, maker, wait: [line(), line()], ahead: 0.0, shown: 0, quiet: 9.0 }
    }
}

impl Engine for Room {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let ms = v.pick(P::PLACE) == 1;
        let own = io.side.is_none() && v.on(P::SELF);
        let works = io.side.is_some() || own;
        let hop = self.shaper.size >> (2 + v.pick(P::QUALITY).min(2));
        let set = Settings {
            amount: v[P::AMOUNT],
            range: v[P::RANGE],
            level: v[P::LEVEL],
            way: v.pick(P::WAY),
            count: COUNTS[v.pick(P::BANDS).min(4)],
            blur: v[P::BLUR],
            clash: v[P::CLASH],
            together: v[P::TOGETHER],
            attack: v[P::ATTACK],
            hold: v[P::HOLD],
            release: v[P::RELEASE],
            slow: v[P::SLOW],
            low: v[P::LOW],
            high: v[P::HIGH],
            link: v[P::LINK],
            focus: v[P::FOCUS],
            frozen: v.on(P::FREEZE),
            hop,
            works,
        };
        self.maker.learn(&ctx.shared);
        let (trim, part, gain, listen) = (db(v[P::TRIM]), v[P::MIX], db(v[P::GAIN]), v.pick(P::LISTEN));
        // The windows themselves look ahead a little, which was measured and is taken off here.
        let given = match self.shaper.way {
            Way::Linear => 0.0041,
            Way::Ahead => 0.0019,
            Way::Live => v[P::AHEAD] - FARTHEST,
        };
        self.ahead = (FARTHEST - v[P::AHEAD] + given) * self.rate;
        let wait = self.ahead.round() as usize;
        let mut loud = 0f32;
        for i in 0..n {
            let raw = match io.side {
                Some(s) => [s.0[i], s.1[i]],
                None if own => [io.l[i], io.r[i]],
                None => [0.0; 2],
            };
            loud = loud.max(raw[0].abs()).max(raw[1].abs());
            let side: [f32; 2] = std::array::from_fn(|c| {
                self.wait[c].push(raw[c] * gain);
                self.wait[c].at(wait)
            });
            let maker = &mut self.maker;
            let mut fresh = false;
            let (wet, dry) = self.shaper.tick([io.l[i], io.r[i], side[0], side[1]], Frame { hop, ms, side: works }, |power, gains| {
                maker.look(power, gains, &set);
                fresh = true;
            });
            self.shown += 1;
            if fresh && self.shown as f32 > self.rate / 45.0 {
                self.maker.show(ctx, self.shown as f32 / self.rate);
                parts::tell_way(ctx, self.shaper.way, self.shaper.latency());
                // 0: nothing connected, 1: silent, 2: itself, 3: all is well.
                ctx.probe(
                    AT_STATE,
                    if own {
                        2.0
                    } else if io.side.is_none() {
                        0.0
                    } else if self.quiet > 1.5 {
                        1.0
                    } else {
                        3.0
                    },
                );
                self.shown = 0;
            }
            for (c, out) in [&mut io.l[i], &mut io.r[i]].into_iter().enumerate() {
                *out = match listen {
                    1 => dry[c] - mix(dry[c], wet[c], part),
                    2 => raw[c] * gain,
                    _ => mix(dry[c], wet[c] * trim, part),
                };
            }
        }
        self.quiet = if loud > 0.0003 { 0.0 } else { (self.quiet + n as f32 / self.rate).min(9.0) };
    }

    fn latency(&self) -> usize {
        self.shaper.latency()
    }
}

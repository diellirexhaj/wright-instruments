//! Clearwright: finds the frequencies that stick out and turns down only those, for as long as
//! they do. It can also listen to another sound, and draw how eager it is over the spectrum.

mod detect;
mod face;
mod sounds;

use crate::parts;
use crate::spectral::{Frame, Places, Shaper, Way, show};
use detect::{Detector, Settings};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, mix, to_db};

pub const KINDS: &[&str] = &["Low cut", "Low shelf", "Bell", "High shelf", "High cut", "Only here", "Not here", "Tilt"];
pub const FOR: &[&str] = &["Both", "Left / middle", "Right / side"];
pub const POINTS: usize = 8;
const PER_POINT: usize = 6;

params! { P {
    "Cleaning" {
        MODE = Def::pick("mode", "Mode", &["Soft", "Hard"], 0),
        DEPTH = Def::pct("depth", "Depth", 0.45),
        SHARP = Def::pct("sharp", "Sharpness", 0.55),
        SELECT = Def::pct("select", "Selectivity", 0.45),
        ATTACK = Def::secs("attack", "Attack", 0.0005, 0.3, 0.006),
        RELEASE = Def::secs("release", "Release", 0.005, 1.5, 0.07),
        MAX = Def::db("max", "Deepest cut", 1.0, 40.0, 24.0)
    }
    "Low and high" {
        TILT_SHARP = Def::both("tilt_sharp", "Sharpness", 0.0),
        TILT_ATTACK = Def::both("tilt_attack", "Attack", 0.0),
        TILT_RELEASE = Def::both("tilt_release", "Release", 0.0)
    }
    "Stereo" {
        PLACE = Def::pick("place", "Works on", &["Left and right", "Middle and side"], 0),
        LINK = Def::pct("link", "Link", 1.0),
        FOCUS = Def::both("focus", "Focus", 0.0)
    }
    "Output" {
        LISTEN = Def::pick("listen", "Listen to", &["Result", "Removed part", "Side input"], 0),
        SIDE = Def::switch("side", "Side input steers", false),
        QUALITY = Def::pick("quality", "Quality", &["Normal", "High", "Ultra"], 1).personal(),
        TRIM = Def::db("trim", "Trim", -12.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
    "Point 1" {
        B1_ON = Def::switch("b1_on", "On", false),
        B1_KIND = Def::pick("b1_kind", "Shape", KINDS, 0),
        B1_FREQ = Def::hz("b1_freq", "Frequency", 20.0, 20_000.0, 30.0),
        B1_GAIN = Def::db("b1_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B1_Q = Def::num("b1_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B1_FOR = Def::pick("b1_for", "For", FOR, 0)
    }
    "Point 2" {
        B2_ON = Def::switch("b2_on", "On", false),
        B2_KIND = Def::pick("b2_kind", "Shape", KINDS, 2),
        B2_FREQ = Def::hz("b2_freq", "Frequency", 20.0, 20_000.0, 250.0),
        B2_GAIN = Def::db("b2_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B2_Q = Def::num("b2_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B2_FOR = Def::pick("b2_for", "For", FOR, 0)
    }
    "Point 3" {
        B3_ON = Def::switch("b3_on", "On", false),
        B3_KIND = Def::pick("b3_kind", "Shape", KINDS, 2),
        B3_FREQ = Def::hz("b3_freq", "Frequency", 20.0, 20_000.0, 900.0),
        B3_GAIN = Def::db("b3_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B3_Q = Def::num("b3_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B3_FOR = Def::pick("b3_for", "For", FOR, 0)
    }
    "Point 4" {
        B4_ON = Def::switch("b4_on", "On", false),
        B4_KIND = Def::pick("b4_kind", "Shape", KINDS, 2),
        B4_FREQ = Def::hz("b4_freq", "Frequency", 20.0, 20_000.0, 3000.0),
        B4_GAIN = Def::db("b4_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B4_Q = Def::num("b4_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B4_FOR = Def::pick("b4_for", "For", FOR, 0)
    }
    "Point 5" {
        B5_ON = Def::switch("b5_on", "On", false),
        B5_KIND = Def::pick("b5_kind", "Shape", KINDS, 2),
        B5_FREQ = Def::hz("b5_freq", "Frequency", 20.0, 20_000.0, 6000.0),
        B5_GAIN = Def::db("b5_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B5_Q = Def::num("b5_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B5_FOR = Def::pick("b5_for", "For", FOR, 0)
    }
    "Point 6" {
        B6_ON = Def::switch("b6_on", "On", false),
        B6_KIND = Def::pick("b6_kind", "Shape", KINDS, 2),
        B6_FREQ = Def::hz("b6_freq", "Frequency", 20.0, 20_000.0, 9000.0),
        B6_GAIN = Def::db("b6_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B6_Q = Def::num("b6_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B6_FOR = Def::pick("b6_for", "For", FOR, 0)
    }
    "Point 7" {
        B7_ON = Def::switch("b7_on", "On", false),
        B7_KIND = Def::pick("b7_kind", "Shape", KINDS, 3),
        B7_FREQ = Def::hz("b7_freq", "Frequency", 20.0, 20_000.0, 12000.0),
        B7_GAIN = Def::db("b7_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B7_Q = Def::num("b7_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B7_FOR = Def::pick("b7_for", "For", FOR, 0)
    }
    "Point 8" {
        B8_ON = Def::switch("b8_on", "On", false),
        B8_KIND = Def::pick("b8_kind", "Shape", KINDS, 4),
        B8_FREQ = Def::hz("b8_freq", "Frequency", 20.0, 20_000.0, 18000.0),
        B8_GAIN = Def::db("b8_gain", "Sensitivity", -24.0, 24.0, 0.0),
        B8_Q = Def::num("b8_q", "Narrowness", 0.2, 12.0, 1.0, Unit::None).curved(Curve::Log),
        B8_FOR = Def::pick("b8_for", "For", FOR, 0)
    }
} }

/// Parameter `which` (0 on, 1 shape, 2 frequency, 3 sensitivity, 4 narrowness, 5 for) of a point.
pub fn point(k: usize, which: usize) -> usize {
    P::B1_ON as usize + k * PER_POINT + which
}

/// How much a point adds to the eagerness at a frequency, in dB.
pub fn shape(kind: usize, at: f32, gain: f32, q: f32, f: f32) -> f32 {
    let x = (f.max(1.0) / at).log2();
    let fall = |x: f32| -(12.0 * q.max(0.2).powf(0.9) * 1.4 * x.max(0.0)).min(60.0);
    let step = |x: f32| 1.0 / (1.0 + (-x * 4.5 * q.sqrt()).exp());
    let hill = 1.0 / (1.0 + (q * 1.386 * x).powi(2) * 2.0);
    match kind {
        0 => fall(-x),
        1 => gain * step(-x),
        2 => gain * hill,
        3 => gain * step(x),
        4 => fall(x),
        5 => -60.0 * (1.0 - hill).powi(2),
        6 => -60.0 * hill.powi(2),
        _ => gain * (x / 3.0).clamp(-1.0, 1.0),
    }
}

/// The curve of eagerness for the first (0) or second (1) channel. `get` reads a parameter.
pub fn curve(get: &impl Fn(usize) -> f32, channel: usize, f: f32) -> f32 {
    (0..POINTS)
        .filter(|k| get(point(*k, 0)) > 0.5 && [true, channel == 0, channel == 1][(get(point(*k, 5)) as usize).min(2)])
        .map(|k| shape(get(point(k, 1)) as usize, get(point(k, 2)), get(point(k, 3)), get(point(k, 4)), f))
        .sum::<f32>()
        .clamp(-90.0, 48.0)
}

/// Where the numbers for the window lie.
pub const SHOWN: usize = 200;
pub const AT_SOUND: usize = 0;
pub const AT_CUT: usize = 200;
/// The deepest cuts of the last moments.
pub const AT_HELD: usize = 800;
pub const AT_LEVELS: usize = 600;
/// The window writes the number of the point it wants to hear alone, 0 for none.
pub const AT_SOLO: usize = 700;

pub const SPEC: Spec = Spec {
    name: "Clearwright",
    id: "clearwright",
    tagline: "Takes harshness, mud and ringing out of a sound and leaves the rest alone",
    family: Family::Effect,
    side: true,
    size: (1040.0, 610.0),
    theme: Theme::new(0xe9eff4, 0xf9fbfd, 0x24384a, 0x3f86c6)
        .second(0xe07a5f)
        .dim(0x6d8294)
        .line(0xcfdbe5)
        .glass(0xffffff)
        .knob(Knob::Glass, 0xf4f8fb)
        .faces(Face::Sans, Face::Light)
        .round(12.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Clear::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Window at 48 kHz.
const WINDOW: usize = 2048;

struct Clear {
    rate: f32,
    shaper: Shaper,
    detect: Detector,
    solo: [Svf; 4],
    places: Places,
    shown: usize,
    deepest: f32,
}

impl Clear {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let shaper = Shaper::new(rate, WINDOW, Way::read(shared, Way::Linear));
        let detect = Detector::new(shaper.size, rate);
        let places = Places::new(SHOWN, shaper.size, rate);
        (0..SHOWN).for_each(|k| shared.probe[AT_SOUND + k].set(-120.0));
        Self { rate, shaper, detect, solo: Default::default(), places, shown: 0, deepest: 0.0 }
    }
}

impl Engine for Clear {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let ms = v.pick(P::PLACE) == 1;
        let listen = v.pick(P::LISTEN);
        let steer = v.on(P::SIDE) && io.side.is_some();
        let hop = self.shaper.size >> (2 + v.pick(P::QUALITY).min(2));
        let set = Settings {
            hard: v.pick(P::MODE) == 1,
            depth: v[P::DEPTH],
            sharp: v[P::SHARP],
            select: v[P::SELECT],
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            max: v[P::MAX],
            tilt: [v[P::TILT_SHARP], v[P::TILT_ATTACK], v[P::TILT_RELEASE]],
            link: v[P::LINK],
            focus: v[P::FOCUS],
            steer,
            hop,
        };
        let (trim, wet_part) = (db(v[P::TRIM]), v[P::MIX]);
        // The window has to say again and again that it wants to hear a point alone.
        let alive = ctx.shared.probe[AT_SOLO + 1].get() - n as f32 / self.rate * 2.0;
        ctx.probe(AT_SOLO + 1, alive.max(0.0));
        let solo = if alive > 0.0 { ctx.shared.probe[AT_SOLO].get() as usize } else { 0 };
        let tune =
            (1..=POINTS).contains(&solo).then(|| Tune::q(v.nth(point(solo - 1, 2), 0), v.nth(point(solo - 1, 4), 0).max(0.7), self.rate));
        for i in 0..n {
            let side = io.side.map_or([0.0; 2], |s| [s.0[i], s.1[i]]);
            let detect = &mut self.detect;
            let mut fresh = false;
            let (wet, dry) = self.shaper.tick([io.l[i], io.r[i], side[0], side[1]], Frame { hop, ms, side: steer }, |power, gain| {
                detect.look(power, gain, &set, |k| v.nth(k, 0));
                fresh = true;
            });
            self.shown += 1;
            if fresh && self.shown as f32 > self.rate / 45.0 {
                let past = self.shown as f32 / self.rate;
                self.shown = 0;
                show(&ctx.shared, AT_SOUND, &self.places, &self.detect.level[0], 28.0 * past);
                for c in 0..2 {
                    show(&ctx.shared, AT_CUT + c * SHOWN, &self.places, &self.detect.cut[c], 400.0 * past);
                    show(&ctx.shared, AT_HELD + c * SHOWN, &self.places, &self.detect.cut[c], 9.0 * past);
                }
                self.deepest = self.detect.cut.iter().flatten().fold(0.0, |m, x| m.max(*x));
                ctx.probe(AT_LEVELS, self.deepest);
                parts::tell_way(ctx, self.shaper.way, self.shaper.latency());
                ctx.probe(AT_LEVELS + 1, io.side.is_some() as u8 as f32);
            }
            let out: [f32; 2] = std::array::from_fn(|c| {
                let x = match listen {
                    1 => dry[c] - mix(dry[c], wet[c], wet_part),
                    2 => side[c],
                    _ => mix(dry[c], wet[c] * trim, wet_part),
                };
                match &tune {
                    // One point alone: what is removed around it.
                    Some(t) => {
                        let once = self.solo[c].tick(dry[c] - wet[c], t).band;
                        self.solo[c + 2].tick(once, t).band
                    }
                    None => x,
                }
            });
            io.l[i] = out[0];
            io.r[i] = out[1];
        }
        if tune.is_some() {
            self.solo.iter_mut().for_each(Svf::settle);
        }
    }

    fn latency(&self) -> usize {
        self.shaper.latency()
    }
}

/// Level in dB of a power.
pub(crate) fn level_of(power: f32) -> f32 {
    0.5 * to_db(power.max(1e-12))
}

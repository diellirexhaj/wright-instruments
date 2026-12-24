//! Esswright: makes the sharp s of a voice softer. It knows an s by three things: most of its
//! power is high, it is noise and no tone, and it stands above the voice around it. Breaths,
//! pops and harshness each have a section of their own.

mod face;
mod hear;
mod sounds;

use crate::parts;
use crate::shelf::{Edge, Shelf};
use crate::spectral::{Frame, Shaper, Way, size_for};
use hear::{Hearing, Settings};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Family, Io, SLICE, Shared, Spec, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, glide, mix, to_db};

pub const VOICES: &[&str] = &["Low voice", "Middle voice", "High voice", "Child", "Whisper", "Anything"];
pub const WAYS: &[&str] = &["Whole sound", "Only the highs", "Only the s"];

params! { P {
    "S sounds" {
        THRESHOLD = Def::db("threshold", "Threshold", -60.0, 0.0, -34.0),
        RANGE = Def::db("range", "Range", 0.0, 30.0, 9.0),
        MODE = Def::pick("mode", "Turns down", WAYS, 1),
        VOICE = Def::pick("voice", "Voice", VOICES, 1),
        SURE = Def::pct("sure", "Must be noise", 0.8),
        LOW = Def::hz("low", "From", 1500.0, 16_000.0, 4600.0),
        HIGH = Def::hz("high", "To", 3000.0, 20_000.0, 12_000.0),
        SPLIT = Def::hz("split", "Splits at", 1000.0, 12_000.0, 3800.0),
        FOLLOW = Def::switch("follow", "Follows the voice", true)
    }
    "Time" {
        ATTACK = Def::secs("attack", "Attack", 0.0001, 0.03, 0.001),
        HOLD = Def::secs("hold", "Hold", 0.0, 0.2, 0.0),
        RELEASE = Def::secs("release", "Release", 0.005, 0.4, 0.035),
        AHEAD = Def::secs("ahead", "Look ahead", 0.0, 0.005, 0.002)
    }
    "Harshness" {
        HARSH = Def::switch("harsh", "Harshness", false),
        HARSH_LEVEL = Def::db("harsh_level", "Threshold", -60.0, 0.0, -30.0),
        HARSH_RANGE = Def::db("harsh_range", "Range", 0.0, 24.0, 6.0),
        HARSH_LOW = Def::hz("harsh_low", "From", 800.0, 6000.0, 2200.0),
        HARSH_HIGH = Def::hz("harsh_high", "To", 1500.0, 10_000.0, 4600.0)
    }
    "Breaths" {
        BREATH = Def::switch("breath", "Breaths", false),
        BREATH_FIND = Def::pct("breath_find", "Finds", 0.5),
        BREATH_RANGE = Def::db("breath_range", "Range", 0.0, 48.0, 12.0),
        BREATH_FADE = Def::secs("breath_fade", "Fade", 0.005, 0.2, 0.03)
    }
    "Pops" {
        POP = Def::switch("pop", "Pops", false),
        POP_FIND = Def::pct("pop_find", "Finds", 0.5),
        POP_RANGE = Def::db("pop_range", "Range", 0.0, 36.0, 18.0),
        POP_FREQ = Def::hz("pop_freq", "Below", 60.0, 300.0, 140.0)
    }
    "Output" {
        PLACE = Def::pick("place", "Works on", &["Left and right", "Only the middle", "Only the sides"], 0),
        LINK = Def::pct("link", "Link", 1.0),
        LISTEN = Def::pick("listen", "Listen to", &["Result", "Removed part", "What it hears"], 0),
        SIDE = Def::switch("side", "Side input steers", false),
        TRIM = Def::db("trim", "Trim", -12.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

/// The last seconds, one column after the other: level, s, cut, breath, pop.
pub const COLUMNS: usize = 300;
pub const ROWS: usize = 5;
pub const AT_NEXT: usize = 1500;
/// What it thinks right now: share of highs, noise, sure, cut, harsh, breath, pop, side input.
pub const AT_NOW: usize = 1501;
pub const AT_SOUND: usize = 1520;
pub const SHOWN: usize = 120;
pub const AT_CUT: usize = 1640;

pub const SPEC: Spec = Spec {
    name: "Esswright",
    id: "esswright",
    tagline: "Softens sharp s sounds, breaths and pops of a voice",
    family: Family::Effect,
    side: true,
    size: (1000.0, 590.0),
    theme: Theme::new(0xecd9ee, 0xf5e6f5, 0x4a2a5c, 0xe0559a)
        .second(0x7b57c8)
        .dim(0x8d6d9c)
        .line(0xdcc0e0)
        .glass(0x3a2050)
        .knob(Knob::Plastic, 0xe86bab)
        .faces(Face::Round, Face::Round)
        .round(18.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Ess::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Window at 48 kHz; its length is also the longest delay.
const WINDOW: usize = 512;
/// Half the length of the filter that splits the highs, at 48 kHz.
const HALF: usize = 128;

/// Takes the highs out of a sound without turning their phase.
struct Highs {
    taps: Vec<f32>,
    freq: f32,
    past: [Vec<f32>; 2],
    at: usize,
}

impl Highs {
    fn new(rate: f32) -> Self {
        let n = size_for(rate, HALF) * 2 + 1;
        Self { taps: vec![0.0; n], freq: 0.0, past: std::array::from_fn(|_| vec![0.0; 2 * n]), at: 0 }
    }

    fn half(&self) -> usize {
        self.taps.len() / 2
    }

    fn tune(&mut self, freq: f32, rate: f32) {
        if (freq / self.freq.max(1.0) - 1.0).abs() < 0.0005 {
            return;
        }
        self.freq = freq;
        let (n, half) = (self.taps.len(), self.half() as f32);
        let w = std::f32::consts::TAU * freq / rate;
        let mut sum = 0.0;
        for (k, t) in self.taps.iter_mut().enumerate() {
            let x = k as f32 - half;
            let window = 0.5 - 0.5 * (std::f32::consts::TAU * (k as f32 + 0.5) / n as f32).cos();
            *t = window * if x == 0.0 { w / std::f32::consts::PI } else { (w * x).sin() / (std::f32::consts::PI * x) };
            sum += *t;
        }
        // What is left when the lows are taken away.
        for t in &mut self.taps {
            *t /= -sum;
        }
        self.taps[n / 2] += 1.0;
    }

    /// `x` has to come [`Self::half`] samples early.
    #[inline]
    fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        let n = self.taps.len();
        for c in 0..2 {
            self.past[c][self.at] = x[c];
            self.past[c][self.at + n] = x[c];
        }
        self.at = (self.at + 1) % n;
        std::array::from_fn(|c| crate::spectral::dot(&self.taps, &self.past[c][self.at..self.at + n]))
    }
}

struct Ess {
    rate: f32,
    shaper: Shaper,
    hear: Hearing,
    highs: Highs,
    early: [Line; 2],
    /// Gains in dB on their way: s for both channels, breath, pop. They wait here until the
    /// sound they belong to comes out.
    waits: [Line; 4],
    now: [f32; 4],
    /// Samples that the cut of an s still stays.
    held: [f32; 2],
    /// What turns down the highs without delay, and the pops.
    top: [Shelf; 2],
    lows: [Shelf; 2],
    keys: [[Svf; 2]; 2],
    column: usize,
    row: [f32; ROWS],
    shown: usize,
}

impl Ess {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let shaper = Shaper::new(rate, WINDOW, Way::read(shared, Way::Linear));
        let hear = Hearing::new(shaper.size, rate, shaper.spread);
        let line = || Line::new(shaper.size + 8);
        (0..SHOWN).for_each(|k| shared.probe[AT_SOUND + k].set(-120.0));
        Self {
            rate,
            highs: Highs::new(rate),
            early: [line(), line()],
            waits: std::array::from_fn(|_| line()),
            now: [0.0; 4],
            held: [0.0; 2],
            top: Default::default(),
            lows: Default::default(),
            keys: Default::default(),
            column: 0,
            row: [0.0; ROWS],
            shown: 0,
            hear,
            shaper,
        }
    }
}

impl Engine for Ess {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let live = self.shaper.way == Way::Live;
        let place = v.pick(P::PLACE);
        let steer = v.on(P::SIDE) && io.side.is_some();
        let (mode, listen) = (v.pick(P::MODE), v.pick(P::LISTEN));
        let hop = self.shaper.size / 8;
        let set = Settings {
            threshold: v[P::THRESHOLD],
            range: v[P::RANGE],
            shave: mode == 2,
            voice: v.pick(P::VOICE),
            sure: v[P::SURE],
            low: v[P::LOW],
            high: v[P::HIGH].max(v[P::LOW] * 1.15),
            follow: v.on(P::FOLLOW),
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            harsh: v
                .on(P::HARSH)
                .then(|| (v[P::HARSH_LEVEL], v[P::HARSH_RANGE], v[P::HARSH_LOW], v[P::HARSH_HIGH].max(v[P::HARSH_LOW] * 1.15))),
            breath: v.on(P::BREATH).then(|| (v[P::BREATH_FIND], v[P::BREATH_RANGE])),
            pop: v.on(P::POP).then(|| (v[P::POP_FIND], v[P::POP_RANGE], v[P::POP_FREQ])),
            link: v[P::LINK],
            place,
            steer,
            hop,
        };
        self.highs.tune(v[P::SPLIT], self.rate);
        let (trim, part) = (db(v[P::TRIM]), v[P::MIX]);
        let (up, down) = (glide(v[P::ATTACK], self.rate), glide(v[P::RELEASE], self.rate));
        let fade = glide(v[P::BREATH_FADE], self.rate);
        let (pop_up, pop_down) = (glide(0.002, self.rate), glide(0.04, self.rate));
        // The window looks at what is half its length away from the sound that comes out.
        let late = if live {
            0
        } else {
            (self.shaper.latency() as f32 - self.shaper.size as f32 / 2.0 - v[P::AHEAD] * self.rate).max(0.0) as usize
        };
        let low_edge = Edge::new(v[P::POP_FREQ], self.rate);
        // This filter needs longer to reach its depth than the one with delay, so it starts lower.
        let top_edge = Edge::new(v[P::SPLIT] * 0.85, self.rate);
        let key_tune = [Tune::q(set.low, 0.707, self.rate), Tune::q(set.high.min(self.rate * 0.45), 0.707, self.rate)];
        let mut heard = [[0f32; SLICE]; 2];
        for i in 0..n {
            let x = [io.l[i], io.r[i]];
            let side = if steer { io.side.map_or([0.0; 2], |s| [s.0[i], s.1[i]]) } else { [0.0; 2] };
            let hear = &mut self.hear;
            let mut fresh = false;
            let (wet, dry) = self.shaper.tick([x[0], x[1], side[0], side[1]], Frame { hop, ms: place > 0, side: steer }, |power, gain| {
                hear.look(power, gain, &set);
                fresh = true;
            });
            self.hear.low(0.5 * (x[0] + x[1]));
            for c in 0..2 {
                self.early[c].push(x[c]);
            }
            let want = [self.hear.cut[0], self.hear.cut[1], self.hear.breath, self.hear.pop];
            for (k, (now, want)) in self.now.iter_mut().zip(want).enumerate() {
                let speed = match k {
                    0 | 1 if want >= *now => {
                        self.held[k] = v[P::HOLD] * self.rate;
                        up
                    }
                    0 | 1 if self.held[k] > 0.0 => {
                        self.held[k] -= 1.0;
                        0.0
                    }
                    0 | 1 => down,
                    2 => fade,
                    _ => {
                        if want > *now {
                            pop_up
                        } else {
                            pop_down
                        }
                    }
                };
                *now += (want - *now) * speed;
                self.waits[k].push(*now);
            }
            let cut = [0, 1, 2, 3].map(|k| self.waits[k].at(late));
            let mut y = wet;
            if place > 0 {
                y = [(y[0] + y[1]) * 0.5, (y[0] - y[1]) * 0.5];
            }
            let open = |cut: f32| if cut > 0.0005 { db(-cut) } else { 1.0 };
            match mode {
                0 => (0..2).for_each(|c| y[c] *= open(cut[c])),
                1 if live => (0..2).for_each(|c| y[c] = self.top[c].highs(y[c], &top_edge, open(cut[c]))),
                1 => {
                    let early = {
                        let d = self.shaper.latency() - self.highs.half();
                        [self.early[0].at(d), self.early[1].at(d)]
                    };
                    let early = if place > 0 { [(early[0] + early[1]) * 0.5, (early[0] - early[1]) * 0.5] } else { early };
                    let high = self.highs.tick(early);
                    (0..2).for_each(|c| y[c] -= high[c] * (1.0 - open(cut[c])));
                }
                _ => {}
            }
            if place > 0 {
                y = [y[0] + y[1], y[0] - y[1]];
            }
            let (breath, pop) = (open(cut[2]), open(cut[3]));
            for c in 0..2 {
                y[c] = self.lows[c].lows(y[c], &low_edge, pop) * breath;
            }
            self.row[0] = self.row[0].max(dry[0].abs()).max(dry[1].abs());
            self.row[1] = self.row[1].max(self.hear.sure);
            self.row[2] = self.row[2].max(cut[0].max(cut[1]).max(if mode == 2 { self.hear.shaved } else { 0.0 }));
            self.row[3] = self.row[3].max(cut[2]);
            self.row[4] = self.row[4].max(cut[3]);
            self.shown += 1;
            if self.shown as f32 >= self.rate * 0.009 {
                self.shown = 0;
                for (k, r) in self.row.iter_mut().enumerate() {
                    ctx.probe(self.column + k * COLUMNS, *r);
                    *r = 0.0;
                }
                self.column = (self.column + 1) % COLUMNS;
                ctx.probe(AT_NEXT, self.column as f32);
                self.hear.show(ctx);
                ctx.probe(AT_NOW + 7, io.side.is_some() as u8 as f32);
                parts::tell_way(ctx, self.shaper.way, self.shaper.latency());
            }
            for c in 0..2 {
                heard[c][i] = match listen {
                    1 => part * (dry[c] - y[c]),
                    2 => {
                        let from = if steer { side[c] } else { dry[c] };
                        let high = self.keys[c][0].tick(from, &key_tune[0]).high;
                        self.keys[c][1].tick(high, &key_tune[1]).low
                    }
                    _ => mix(dry[c], y[c] * trim, part),
                };
            }
        }
        io.l.copy_from_slice(&heard[0][..n]);
        io.r.copy_from_slice(&heard[1][..n]);
        self.keys.iter_mut().flatten().for_each(Svf::settle);
        self.lows.iter_mut().chain(&mut self.top).for_each(Shelf::settle);
    }

    fn latency(&self) -> usize {
        self.shaper.latency()
    }
}

/// Level in dB of a power.
pub(crate) fn level_of(power: f32) -> f32 {
    0.5 * to_db(power.max(1e-12))
}

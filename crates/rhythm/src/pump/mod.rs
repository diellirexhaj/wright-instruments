//! Pumpwright: loudness, place, colour and width follow curves that are drawn, in time with the
//! song, with notes, or with what another track plays.

mod face;
mod sounds;

use crate::curve::{self, Curve, Point, TABLE};
use crate::time::{Ear, LENGTHS, Pace, QUARTERS, Run, Soft, length};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Curve as Taper, Def, Engine, Event, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::analyse::Analyser;
use wright_dsp::dynamics::{Bands, Comp};
use wright_dsp::env::Follower;
use wright_dsp::store::Later;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, corner, db, glide, mix, pan, span, to_db};

pub const FILTERS: &[&str] = &["Low-pass", "Low-pass, steep", "High-pass", "High-pass, steep", "Band-pass", "Notch", "Low and high"];
pub const STARTS: &[&str] = &["Beat", "Notes", "Sound", "Side input"];

params! { P {
    "Start" {
        START = Def::pick("start", "Starts with", STARTS, 0),
        PLAY = Def::pick("play", "Then", &["Goes round", "Plays once", "While a key is held"], 0),
        SWING = Def::num("swing", "Swing", 0.5, 0.75, 0.5, Unit::Percent),
        SWING_UNIT = Def::pick("swing_unit", "Swing of", &["1/8", "1/16", "1/32"], 1),
        SMOOTH = Def::secs("smooth", "Smooth", 0.0005, 0.12, 0.004),
        LAW = Def::pick("law", "Curve means", &["Gain", "Loudness"], 0),
        DEPTH = Def::pct("depth", "Depth", 1.0),
        TOUCH = Def::pct("touch", "Velocity", 0.0)
    }
    "Curves" {
        SLOT = Def::pick("slot", "Curves", SLOTS, 0),
        SLOT_BY = Def::pick("slot_by", "Change", &["By hand", "With notes", "Every round"], 0),
        ROUNDS = Def::whole("rounds", "Rounds", 2.0, 8.0, 4.0)
    }
    "Listen" {
        SENSE = Def::db("sense", "Threshold", -60.0, 0.0, -30.0),
        LISTEN_LOW = Def::hz("listen_low", "From", 20.0, 2000.0, 20.0),
        LISTEN_HIGH = Def::hz("listen_high", "To", 60.0, 20_000.0, 20_000.0),
        WAIT = Def::secs("wait", "Not again for", 0.02, 1.0, 0.09),
        FOLLOW = Def::both("follow", "Follow level", 0.0),
        FOLLOW_UP = Def::secs("follow_up", "Attack", 0.0005, 0.2, 0.004),
        FOLLOW_DOWN = Def::secs("follow_down", "Release", 0.01, 2.0, 0.15),
        FOLLOW_FROM = Def::pick("follow_from", "Level of", &["Own sound", "Side input"], 1)
    }
    "Split" {
        COUNT = Def::pick("count", "Bands", &["1", "2", "3", "4", "5", "6"], 0),
        CUT1 = Def::hz("cut1", "Cut 1", 30.0, 16_000.0, 150.0),
        CUT2 = Def::hz("cut2", "Cut 2", 30.0, 16_000.0, 600.0),
        CUT3 = Def::hz("cut3", "Cut 3", 30.0, 16_000.0, 2000.0),
        CUT4 = Def::hz("cut4", "Cut 4", 30.0, 16_000.0, 5000.0),
        CUT5 = Def::hz("cut5", "Cut 5", 30.0, 16_000.0, 10_000.0)
    }
    "Band 1" {
        B1_LEN = Def::pick("b1_len", "Length", LENGTHS, length("1/4")),
        B1_FREE = Def::secs("b1_free", "Free length", 0.01, 20.0, 0.5),
        B1_AMOUNT = Def::pct("b1_amount", "Amount", 1.0),
        B1_SHIFT = Def::both("b1_shift", "Shift", 0.0),
        B1_LEVEL = Def::db("b1_level", "Level", -24.0, 12.0, 0.0),
        B1_SOLO = Def::switch("b1_solo", "Solo", false),
        B1_MUTE = Def::switch("b1_mute", "Mute", false)
    }
    "Band 2" {
        B2_LEN = Def::pick("b2_len", "Length", LENGTHS, length("1/4")),
        B2_FREE = Def::secs("b2_free", "Free length", 0.01, 20.0, 0.5),
        B2_AMOUNT = Def::pct("b2_amount", "Amount", 1.0),
        B2_SHIFT = Def::both("b2_shift", "Shift", 0.0),
        B2_LEVEL = Def::db("b2_level", "Level", -24.0, 12.0, 0.0),
        B2_SOLO = Def::switch("b2_solo", "Solo", false),
        B2_MUTE = Def::switch("b2_mute", "Mute", false)
    }
    "Band 3" {
        B3_LEN = Def::pick("b3_len", "Length", LENGTHS, length("1/4")),
        B3_FREE = Def::secs("b3_free", "Free length", 0.01, 20.0, 0.5),
        B3_AMOUNT = Def::pct("b3_amount", "Amount", 1.0),
        B3_SHIFT = Def::both("b3_shift", "Shift", 0.0),
        B3_LEVEL = Def::db("b3_level", "Level", -24.0, 12.0, 0.0),
        B3_SOLO = Def::switch("b3_solo", "Solo", false),
        B3_MUTE = Def::switch("b3_mute", "Mute", false)
    }
    "Band 4" {
        B4_LEN = Def::pick("b4_len", "Length", LENGTHS, length("1/4")),
        B4_FREE = Def::secs("b4_free", "Free length", 0.01, 20.0, 0.5),
        B4_AMOUNT = Def::pct("b4_amount", "Amount", 1.0),
        B4_SHIFT = Def::both("b4_shift", "Shift", 0.0),
        B4_LEVEL = Def::db("b4_level", "Level", -24.0, 12.0, 0.0),
        B4_SOLO = Def::switch("b4_solo", "Solo", false),
        B4_MUTE = Def::switch("b4_mute", "Mute", false)
    }
    "Band 5" {
        B5_LEN = Def::pick("b5_len", "Length", LENGTHS, length("1/4")),
        B5_FREE = Def::secs("b5_free", "Free length", 0.01, 20.0, 0.5),
        B5_AMOUNT = Def::pct("b5_amount", "Amount", 1.0),
        B5_SHIFT = Def::both("b5_shift", "Shift", 0.0),
        B5_LEVEL = Def::db("b5_level", "Level", -24.0, 12.0, 0.0),
        B5_SOLO = Def::switch("b5_solo", "Solo", false),
        B5_MUTE = Def::switch("b5_mute", "Mute", false)
    }
    "Band 6" {
        B6_LEN = Def::pick("b6_len", "Length", LENGTHS, length("1/4")),
        B6_FREE = Def::secs("b6_free", "Free length", 0.01, 20.0, 0.5),
        B6_AMOUNT = Def::pct("b6_amount", "Amount", 1.0),
        B6_SHIFT = Def::both("b6_shift", "Shift", 0.0),
        B6_LEVEL = Def::db("b6_level", "Level", -24.0, 12.0, 0.0),
        B6_SOLO = Def::switch("b6_solo", "Solo", false),
        B6_MUTE = Def::switch("b6_mute", "Mute", false)
    }
    "Pan" {
        PAN_LEN = Def::pick("pan_len", "Length", LENGTHS, length("1/2")),
        PAN_FREE = Def::secs("pan_free", "Free length", 0.01, 20.0, 1.0),
        PAN_AMOUNT = Def::both("pan_amount", "Amount", 0.6),
        PAN_SHIFT = Def::both("pan_shift", "Shift", 0.0),
        PAN_ON = Def::switch("pan_on", "On", false)
    }
    "Filter" {
        FILTER_LEN = Def::pick("filter_len", "Length", LENGTHS, length("1/4")),
        FILTER_FREE = Def::secs("filter_free", "Free length", 0.01, 20.0, 1.0),
        FILTER_AMOUNT = Def::both("filter_amount", "Amount", 1.0),
        FILTER_SHIFT = Def::both("filter_shift", "Shift", 0.0),
        FILTER_ON = Def::switch("filter_on", "On", false),
        FILTER_KIND = Def::pick("filter_kind", "Kind", FILTERS, 1),
        FILTER_FROM = Def::hz("filter_from", "Low end", 20.0, 20_000.0, 180.0),
        FILTER_TO = Def::hz("filter_to", "High end", 20.0, 20_000.0, 12_000.0),
        FILTER_RES = Def::pct("filter_res", "Resonance", 0.25)
    }
    "Width" {
        WIDTH_LEN = Def::pick("width_len", "Length", LENGTHS, length("1/2")),
        WIDTH_FREE = Def::secs("width_free", "Free length", 0.01, 20.0, 1.0),
        WIDTH_AMOUNT = Def::both("width_amount", "Amount", 0.6),
        WIDTH_SHIFT = Def::both("width_shift", "Shift", 0.0),
        WIDTH_ON = Def::switch("width_on", "On", false)
    }
    "Compressor" {
        COMP = Def::switch("comp_on", "Compressor", false),
        COMP_FROM = Def::pick("comp_from", "Listens to", &["Own sound", "Side input"], 0),
        COMP_AT = Def::db("comp_at", "Threshold", -60.0, 0.0, -24.0),
        COMP_RATIO = Def::num("comp_ratio", "Ratio", 1.0, 100.0, 4.0, Unit::Ratio).curved(Taper::Log),
        COMP_UP = Def::secs("comp_up", "Attack", 0.0001, 0.2, 0.005),
        COMP_DOWN = Def::secs("comp_down", "Release", 0.005, 2.0, 0.12),
        COMP_GAIN = Def::db("comp_gain", "Make-up", -12.0, 24.0, 0.0)
    }
} }

pub const SLOTS: &[&str] = &["A", "B", "C", "D", "E", "F", "G", "H"];
pub const LANES: usize = 9;
pub const BANDS: usize = 6;
/// The first parameter of each lane. Length, free length, amount and shift follow in this order.
pub const LANE: [P; LANES] = [P::B1_LEN, P::B2_LEN, P::B3_LEN, P::B4_LEN, P::B5_LEN, P::B6_LEN, P::PAN_LEN, P::FILTER_LEN, P::WIDTH_LEN];
pub const LANE_NAMES: [&str; LANES] = ["band 1", "band 2", "band 3", "band 4", "band 5", "band 6", "pan", "filter", "width"];

/// Columns of the wave in the window, and where the numbers for it are.
pub const COLUMNS: usize = 256;
pub const SHOW_IN: usize = 0;
pub const SHOW_OUT: usize = COLUMNS;
pub const SHOW_SIDE: usize = 2 * COLUMNS;
pub const SHOW_PHASE: usize = 3 * COLUMNS;
pub const SHOW_GAIN: usize = SHOW_PHASE + LANES;
pub const SHOW_SLOT: usize = SHOW_GAIN + LANES;
pub const SHOW_HIT: usize = SHOW_SLOT + 1;
pub const SHOW_COMP: usize = SHOW_HIT + 1;
pub const SHOW_FOLLOW: usize = SHOW_COMP + 1;
pub const SHOW_SPECTRUM: usize = 1024;
/// The other way round: which lane the window looks at.
pub const LOOKS_AT: usize = 2000;

/// Name of the table with a curve.
pub fn table(slot: usize, lane: usize) -> String {
    format!("{} {}", SLOTS[slot.min(7)], LANE_NAMES[lane.min(LANES - 1)])
}

/// What a lane does as long as nobody has drawn anything.
pub fn at_first(lane: usize) -> Vec<Point> {
    curve::ready(if lane < BANDS { "Classic" } else { "Sine" })
}

pub const SPEC: Spec = Spec {
    name: "Pumpwright",
    id: "pumpwright",
    tagline: "Volume, place, filter and width that follow a drawn curve",
    family: Family::Effect,
    side: true,
    size: (1160.0, 664.0),
    theme: Theme::new(0xffd52e, 0xfff8e1, 0x1c1238, 0xff2f7e)
        .second(0x2a5bff)
        .dim(0x5b4f78)
        .line(0x1c1238)
        .glass(0x1c1238)
        .knob(Knob::Dot, 0xffffff)
        .faces(Face::Sans, Face::Poster)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Pump::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

struct Pump {
    rate: f32,
    /// Slot after slot, nine lanes each.
    curves: Vec<Curve>,
    first: [Curve; 2],
    names: Vec<String>,
    room: Vec<f32>,
    seen: u32,
    soft: Soft<LANES>,
    splits: Vec<[Bands; 2]>,
    count: usize,
    /// The number of bands before, and how much of it is still heard.
    before: (usize, f32),
    /// Quarters and seconds since something has started the curves; none before the first time.
    since: Option<(f64, f64)>,
    free: f64,
    keys: [bool; 128],
    vel: f32,
    /// How often something has started the curves.
    rounds: u32,
    slot: usize,
    ear: Ear,
    listen: [(Pole, Pole); 2],
    follower: Follower,
    comp: Comp,
    filter: [[Svf; 4]; 2],
    filter_mix: f32,
    column: usize,
    peaks: [f32; 3],
    shown: usize,
    analyser: Later<Analyser>,
    hit: f32,
    fresh: bool,
}

impl Pump {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let cuts = [150.0, 600.0, 2000.0, 5000.0, 10_000.0];
        let split = |n: usize| Bands::new(&cuts[..n - 1], rate);
        Self {
            rate,
            first: [Curve::new(&at_first(0)), Curve::new(&at_first(BANDS))],
            curves: (0..SLOTS.len() * LANES).map(|k| Curve::new(&at_first(k % LANES))).collect(),
            names: (0..SLOTS.len() * LANES).map(|k| table(k / LANES, k % LANES)).collect(),
            room: vec![0.0; TABLE],
            seen: 0,
            soft: Soft::new((rate * 0.062) as usize + 2, [1.0; LANES]),
            splits: (2..=BANDS).map(|n| [split(n), split(n)]).collect(),
            count: 1,
            before: (1, 0.0),
            since: None,
            free: 0.0,
            keys: [false; 128],
            vel: 1.0,
            rounds: 0,
            slot: 0,
            ear: Ear::default(),
            listen: Default::default(),
            follower: Follower::default(),
            comp: Comp::default(),
            filter: Default::default(),
            filter_mix: 0.0,
            column: 0,
            peaks: [0.0; 3],
            shown: 0,
            analyser: Later::new(move |_| Analyser::new(rate)),
            hit: 0.0,
            fresh: true,
        }
    }

    /// Takes over what was drawn. A band without a curve of its own follows the first one, a
    /// slot without curves the first slot.
    fn learn(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        let mut own = false;
        for k in 0..self.curves.len() {
            self.room[0] = 0.0;
            if !ctx.shared.copy(&self.names[k], &mut self.room) {
                return;
            }
            let (slot, lane) = (k / LANES, k % LANES);
            let here = self.room[0] >= 2.0;
            if lane == 0 {
                own = here;
            }
            if here {
                self.curves[k].read(&self.room);
            } else if lane > 0 && lane < BANDS && own {
                self.curves[k] = self.curves[slot * LANES].clone();
            } else if slot > 0 {
                self.curves[k] = self.curves[lane].clone();
            } else {
                self.curves[k] = self.first[(lane >= BANDS) as usize].clone();
            }
        }
        self.seen = changed;
    }

    fn strike(&mut self, late: f64, bps: f64, vel: f32) {
        self.since = Some((-late * bps, -late / self.rate as f64));
        self.vel = vel;
        self.rounds = self.rounds.wrapping_add(1);
        self.hit = 1.0;
    }

    /// One moment of all bands put together, each with its gain.
    #[inline]
    fn combine(splits: &mut [[Bands; 2]], count: usize, x: [f32; 2], gains: &[f32; LANES]) -> [f32; 2] {
        if count < 2 {
            return [x[0] * gains[0], x[1] * gains[0]];
        }
        let pair = &mut splits[count - 2];
        let mut out = [0f32; 2];
        for ((y, split), x) in out.iter_mut().zip(pair).zip(x) {
            let mut parts = [0f32; BANDS];
            split.tick(x, &mut parts[..count]);
            *y = parts[..count].iter().zip(gains).map(|(a, g)| a * g).sum();
        }
        out
    }
}

impl Engine for Pump {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                self.keys[key as usize & 127] = true;
                if v.pick(P::SLOT_BY) == 1 && key % 12 < 8 {
                    self.slot = key as usize % 12;
                }
                if v.pick(P::START) == 1 {
                    self.strike(0.0, 0.0, vel);
                }
            }
            Event::Off { key, .. } => self.keys[key as usize & 127] = false,
            Event::Panic => {
                self.keys = [false; 128];
                self.since = None;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.analyser.show(ctx.watched());
        self.learn(ctx);
        let (n, rate) = (io.l.len(), self.rate);
        self.soft.set(((v[P::SMOOTH] * 0.5 * rate) as usize).max(4));
        // The average comes late by this much, so the curves are asked for that much earlier.
        let ahead = (self.soft.len() - 1) as f64;
        let bps = ctx.beats_per_sample();
        let start = v.pick(P::START);
        let count = (v.pick(P::COUNT) + 1).min(BANDS);
        if count != self.count {
            self.before = (self.count, 1.0);
            self.count = count;
        }
        if count > 1 {
            let mut cuts = [0f32; BANDS - 1];
            let mut last = 30.0f32;
            for (k, c) in cuts.iter_mut().enumerate() {
                *c = v.nth(P::CUT1, k).max(last * 1.15);
                last = *c;
            }
            for split in &mut self.splits[count - 2] {
                split.tune(&cuts[..count - 1], rate);
            }
        }
        let mut runs = [Run::default(); LANES];
        for (r, p) in runs.iter_mut().zip(LANE) {
            *r = Run {
                quarters: QUARTERS[v.pick(p).min(QUARTERS.len() - 1)],
                seconds: v.nth(p, 1) as f64,
                amount: v.nth(p, 2),
                shift: v.nth(p, 3) as f64,
            };
        }
        let solo = (0..count).any(|b| v.nth(LANE[b], 5) > 0.5);
        let mut levels = [0f32; BANDS];
        for (b, g) in levels.iter_mut().enumerate().take(count) {
            let heard = v.nth(LANE[b], 6) < 0.5 && (!solo || v.nth(LANE[b], 5) > 0.5);
            *g = if heard { db(v.nth(LANE[b], 4)) } else { 0.0 };
        }
        let on = [v.on(P::PAN_ON), v.on(P::FILTER_ON), v.on(P::WIDTH_ON)];
        let depth = v[P::DEPTH] * if start == 1 { 1.0 - v[P::TOUCH] * (1.0 - self.vel) } else { 1.0 };
        let loud = v.pick(P::LAW) == 1;
        let by = v.pick(P::SLOT_BY);
        let rounds = v[P::ROUNDS] as i64;
        let mut pace = Pace {
            beat: ctx.beat,
            free: self.free,
            since: self.since,
            bps,
            rate: rate as f64,
            start,
            play: v.pick(P::PLAY),
            held: self.keys.iter().any(|k| *k),
            unit: [0.5, 0.25, 0.125][v.pick(P::SWING_UNIT).min(2)],
            share: v[P::SWING] as f64,
        };

        // Who is listened to.
        let (low, high) = (corner(v[P::LISTEN_LOW], rate), corner(v[P::LISTEN_HIGH].min(rate * 0.45), rate));
        let (floor, wait) = (db(v[P::SENSE]), v[P::WAIT]);
        let follow = v[P::FOLLOW] * v[P::DEPTH];
        let (up, down) = (glide(v[P::FOLLOW_UP], rate), glide(v[P::FOLLOW_DOWN], rate));
        let follows_side = v.pick(P::FOLLOW_FROM) == 1;
        let comp_side = v.pick(P::COMP_FROM) == 1;
        let (at, ratio, attack, release) = (v[P::COMP_AT], v[P::COMP_RATIO], v[P::COMP_UP], v[P::COMP_DOWN]);
        let make_up = v[P::COMP_GAIN];

        let kind = v.pick(P::FILTER_KIND);
        let (from, to) = (v[P::FILTER_FROM], v[P::FILTER_TO]);
        let octaves = (to / from).log2();
        let res = v[P::FILTER_RES];
        let filter_step = if on[1] { 1.0 } else { -1.0 } / (0.01 * rate);
        let fade_step = 1.0 / (0.012 * rate);

        if self.fresh {
            self.fresh = false;
            self.filter_mix = on[1] as u8 as f32;
            self.before.1 = 0.0;
            let mut now = [1.0; LANES];
            self.values(&mut now, &pace, &runs, 0.0, ahead, count, &levels, depth, loud, on, by, rounds, v.pick(P::SLOT));
            self.soft.jump(now);
        }

        let mut peaks = [0f32; 3];
        let mut now = [1f32; LANES];
        let mut reduction = 0f32;
        for k in 0..n {
            let x = [io.l[k], io.r[k]];
            let side = io.side.map_or([0.0; 2], |s| [s.0[k], s.1[k]]);
            if start >= 2 {
                let key = if start == 3 { side } else { x };
                let mono = 0.5 * (key[0] + key[1]);
                let mono = self.listen[0].1.high(self.listen[0].0.low(mono, high), low);
                if self.ear.tick(mono, floor, wait, rate).is_some() {
                    self.strike(k as f64, bps, 1.0);
                    pace.since = self.since;
                }
            }
            self.values(&mut now, &pace, &runs, k as f64, ahead, count, &levels, depth, loud, on, by, rounds, v.pick(P::SLOT));
            if follow != 0.0 {
                let key = if follows_side { side } else { x };
                let mono = 0.5 * (key[0] + key[1]);
                let mono = self.listen[1].1.high(self.listen[1].0.low(mono, high), low);
                let e = ((to_db(self.follower.tick(mono, up, down)) - v[P::SENSE]) / 24.0).clamp(0.0, 1.0);
                let g = if follow > 0.0 { 1.0 - follow * e } else { 1.0 + follow * (1.0 - e) };
                for x in &mut now[..count] {
                    *x *= g;
                }
            }
            let lanes = self.soft.tick(now);

            let mut y = x;
            if v.on(P::COMP) {
                let key = if comp_side { side } else { x };
                let less = self.comp.tick(key[0], key[1], at, ratio, attack, release, rate);
                reduction = reduction.min(less);
                let g = db(less + make_up);
                y = [y[0] * g, y[1] * g];
            }
            let whole = y;
            y = Self::combine(&mut self.splits, count, whole, &lanes);
            if self.before.1 > 0.0 {
                let old = Self::combine(&mut self.splits, self.before.0, whole, &lanes);
                for (y, o) in y.iter_mut().zip(old) {
                    *y = mix(*y, o, self.before.1);
                }
                self.before.1 -= fade_step;
            }

            self.filter_mix = (self.filter_mix + filter_step).clamp(0.0, 1.0);
            if self.filter_mix > 0.0 {
                let wet = self.sweep(y, kind, lanes[7], from, to, octaves, res);
                for (y, w) in y.iter_mut().zip(wet) {
                    *y = mix(*y, w, self.filter_mix);
                }
            }
            let wide = lanes[8];
            if (wide - 1.0).abs() > 1e-6 {
                let (m, s) = (0.5 * (y[0] + y[1]), 0.5 * (y[0] - y[1]) * wide);
                y = [m + s, m - s];
            }
            if lanes[6].abs() > 1e-6 {
                let (a, b) = pan(lanes[6]);
                y = [y[0] * a, y[1] * b];
            }
            peaks[0] = peaks[0].max(x[0].abs()).max(x[1].abs());
            peaks[1] = peaks[1].max(y[0].abs()).max(y[1].abs());
            peaks[2] = peaks[2].max(side[0].abs()).max(side[1].abs());
            if let Some(a) = self.analyser.get()
                && a.push(0.5 * (x[0] + x[1]))
            {
                for (k, b) in a.bands.iter().enumerate() {
                    ctx.probe(SHOW_SPECTRUM + k, *b);
                }
            }
            io.l[k] = y[0];
            io.r[k] = y[1];
        }
        for f in self.filter.iter_mut().flatten() {
            f.settle();
        }
        self.free += n as f64 / rate as f64;
        if let Some((q, s)) = &mut self.since {
            *q += n as f64 * bps;
            *s += n as f64 / rate as f64;
        }
        pace.since = self.since;
        self.tell(ctx, &pace, &runs, peaks, &now, n);
        ctx.probe(SHOW_COMP, reduction);
        ctx.probe(SHOW_FOLLOW, self.follower.0);
    }
}

impl Pump {
    /// What every lane wants at one moment, before it is smoothed.
    #[inline]
    fn values(
        &mut self,
        now: &mut [f32; LANES],
        pace: &Pace,
        runs: &[Run; LANES],
        k: f64,
        ahead: f64,
        count: usize,
        levels: &[f32; BANDS],
        depth: f32,
        loud: bool,
        on: [bool; 3],
        by: usize,
        rounds: i64,
        slot: usize,
    ) {
        let slot = match by {
            0 => slot,
            1 => self.slot,
            _ => {
                let turn = if pace.start == 0 { pace.place(&runs[0], k + ahead).1 } else { self.rounds as i64 - 1 };
                turn.rem_euclid(rounds) as usize
            }
        }
        .min(SLOTS.len() - 1);
        self.shown = slot;
        for lane in 0..LANES {
            let used = if lane < BANDS { lane < count } else { on[lane - BANDS] };
            if !used {
                now[lane] = if lane == 6 { 0.0 } else { 1.0 };
                continue;
            }
            let r = &runs[lane];
            let y = self.curves[slot * LANES + lane].at(pace.place(r, k + ahead).0);
            now[lane] = match lane {
                0..BANDS => {
                    let g = if !loud {
                        y
                    } else if y < 0.005 {
                        0.0
                    } else {
                        db(-48.0 * (1.0 - y))
                    };
                    (1.0 - r.amount * depth * (1.0 - g)) * levels[lane]
                }
                6 => (2.0 * y - 1.0) * r.amount * depth,
                7 => {
                    if r.amount >= 0.0 {
                        1.0 - r.amount * depth * (1.0 - y)
                    } else {
                        -r.amount * depth * (1.0 - y)
                    }
                }
                _ => (1.0 + (2.0 * y - 1.0) * r.amount * depth).max(0.0),
            };
        }
    }

    #[inline]
    fn sweep(&mut self, x: [f32; 2], kind: usize, place: f32, from: f32, to: f32, octaves: f32, res: f32) -> [f32; 2] {
        let rate = self.rate;
        let top = rate * 0.47;
        let res = res * 0.96;
        let f = (from * (octaves * place).exp2()).min(top);
        let mut out = x;
        if kind == 6 {
            let low =
                Tune::new((from * (20_000.0 / from).powf((2.0 * place).min(1.0))).min(top), res * span(place, 0.4, 0.5, 1.0, 0.0), rate);
            let high =
                Tune::new((20.0 * (to / 20.0).powf((2.0 * place - 1.0).max(0.0))).min(top), res * span(place, 0.5, 0.6, 0.0, 1.0), rate);
            for (y, s) in out.iter_mut().zip(&mut self.filter) {
                let a = s[0].tick(*y, &low).low;
                *y = s[1].tick(a, &high).high;
            }
            return out;
        }
        let t = Tune::new(f, res, rate);
        let soft = Tune::q(f, 0.62, rate);
        for (y, s) in out.iter_mut().zip(&mut self.filter) {
            let a = s[0].tick(*y, &t);
            *y = match kind {
                0 => a.low,
                1 => s[1].tick(a.low, &soft).low,
                2 => a.high,
                3 => s[1].tick(a.high, &soft).high,
                4 => a.band * (1.0 + res),
                _ => a.low + a.high,
            };
        }
        out
    }

    /// Fills the picture of the wave and the other displays.
    fn tell(&mut self, ctx: &Ctx, pace: &Pace, runs: &[Run; LANES], peaks: [f32; 3], now: &[f32; LANES], n: usize) {
        for (p, x) in self.peaks.iter_mut().zip(peaks) {
            *p = p.max(x);
        }
        let look = (ctx.shared.probe[LOOKS_AT].get() as usize).min(LANES - 1);
        for lane in 0..LANES {
            ctx.probe(SHOW_PHASE + lane, pace.place(&runs[lane], 0.0).0);
            ctx.probe(SHOW_GAIN + lane, now[lane]);
        }
        let column = ((pace.place(&runs[look], 0.0).0 * COLUMNS as f32) as usize).min(COLUMNS - 1);
        if column != self.column {
            // Short loops run through several columns at once.
            let steps = (column + COLUMNS - self.column) % COLUMNS;
            let steps = if steps > COLUMNS / 3 { 1 } else { steps };
            for j in 0..steps {
                let c = (column + COLUMNS - j) % COLUMNS;
                for (k, p) in self.peaks.iter().enumerate() {
                    ctx.probe(k * COLUMNS + c, *p);
                }
            }
            self.column = column;
            self.peaks = [0.0; 3];
        }
        self.hit *= 1.0 - (n as f32 * 9.0 / self.rate).min(1.0);
        ctx.probe(SHOW_HIT, self.hit);
        ctx.probe(SHOW_SLOT, self.shown as f32);
    }
}

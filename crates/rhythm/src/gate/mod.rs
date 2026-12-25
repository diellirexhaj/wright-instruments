//! Gatewright: everything that opens and closes. Steady noise is taken away, a gate decides what
//! gets through, steps cut it in time and strike chords, and a tremolo moves the rest.

pub mod chord;
mod face;
pub mod key;
pub mod noise;
mod sounds;

use crate::curve::{self, Curve};
use crate::glitch::grid::Raster;
use crate::time::{LENGTHS, QUARTERS, Soft, length};
use chord::Chord;
use key::{Drums, Highest};
use noise::{BINS, Hum, POINTS, Quiet, Settings};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Curve as Taper, Def, Engine, Event, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::env::Follower;
use wright_dsp::{Pole, corner, db, glide, mix, to_db};

pub const MODES: &[&str] = &["Gate", "Ducker", "Upwards"];
pub const BYS: &[&str] = &["Level", "Notes", "Level or notes"];
pub const TREMS: &[&str] = &["Loudness", "Side to side", "Lows against highs"];
pub const PARTS: &[&str] = &["Both", "Middle", "Sides"];
pub const LISTENS: &[&str] = &["Result", "What is taken away", "The key signal"];

params! { P {
    "Noise" {
        N_ON = Def::switch("n_on", "Noise", false),
        N_AMOUNT = Def::num("n_amount", "Reduction", 0.0, 40.0, 14.0, Unit::Db),
        N_OVER = Def::num("n_over", "Sensitivity", -6.0, 12.0, 2.0, Unit::Db),
        N_SOFT = Def::pct("n_soft", "Smoothness", 0.5),
        N_FOLLOW = Def::switch("n_follow", "Finds it by itself", true),
        LEARN = Def::switch("learn", "Learn", false).personal(),
        HUM = Def::pick("hum", "Hum", &["Off", "50 Hz", "60 Hz"], 0),
        HUM_N = Def::whole("hum_n", "Harmonics", 1.0, 16.0, 8.0)
    }
    "Gate" {
        G_ON = Def::switch("g_on", "Gate", true),
        MODE = Def::pick("mode", "Kind", MODES, 0),
        THR = Def::db("thr", "Threshold", -80.0, 0.0, -40.0),
        HYST = Def::num("hyst", "Closes below", 0.0, 24.0, 4.0, Unit::Db),
        RATIO = Def::num("ratio", "Ratio", 1.0, 100.0, 100.0, Unit::Ratio).curved(Taper::Log),
        RANGE = Def::num("range", "Range", 0.0, 90.0, 60.0, Unit::Db),
        KNEE = Def::num("knee", "Knee", 0.0, 24.0, 0.0, Unit::Db),
        ATTACK = Def::secs("attack", "Attack", 0.0001, 0.2, 0.001),
        HOLD = Def::secs("hold", "Hold", 0.0, 2.0, 0.04),
        RELEASE = Def::secs("release", "Release", 0.005, 4.0, 0.12),
        AHEAD = Def::secs("ahead", "Look ahead", 0.0, 0.01, 0.002),
        BY = Def::pick("by", "Opened by", BYS, 0),
        KEY_FROM = Def::pick("key_from", "Listens to", &["Own sound", "Side input"], 0),
        PART = Def::pick("part", "Works on", PARTS, 0),
        KEY_LOW = Def::hz("key_low", "Key from", 20.0, 8000.0, 20.0),
        KEY_HIGH = Def::hz("key_high", "Key to", 60.0, 20_000.0, 20_000.0)
    }
    "Drums" {
        D_ON = Def::switch("d_on", "Only some drums", false),
        D_LEFT = Def::pct("d_left", "Darkest", 0.0),
        D_RIGHT = Def::pct("d_right", "Brightest", 0.3),
        D_LOW = Def::pct("d_low", "Softest", 0.3),
        D_HIGH = Def::pct("d_high", "Loudest", 1.0)
    }
    "Steps" {
        S_ON = Def::switch("s_on", "Steps", false),
        S_COUNT = Def::whole("s_count", "Steps", 2.0, 32.0, 16.0),
        S_UNIT = Def::pick("s_unit", "Each step", LENGTHS, length("1/16")),
        S_SWING = Def::pct("s_swing", "Swing", 0.0),
        S_DEPTH = Def::pct("s_depth", "Cut depth", 1.0),
        S_SOFT = Def::secs("s_soft", "Edges", 0.0005, 0.06, 0.004),
        S_SIDES = Def::pct("s_sides", "Sides", 0.0)
    }
    "Chord" {
        C_ON = Def::switch("c_on", "Chord", false),
        C_KIND = Def::pick("c_kind", "Chord kind", chord::KINDS, 0),
        C_ROOT = Def::whole("c_root", "Lowest key", 24.0, 72.0, 45.0),
        C_RING = Def::secs("c_ring", "Ring", 0.03, 8.0, 0.8),
        C_TONE = Def::pct("c_tone", "Bright", 0.6),
        C_MIX = Def::pct("c_mix", "Chord mix", 0.6)
    }
    "Tremolo" {
        T_ON = Def::switch("t_on", "Tremolo", false),
        T_KIND = Def::pick("t_kind", "Moves", TREMS, 0),
        T_LEN = Def::pick("t_len", "Length", LENGTHS, length("Free")),
        T_HZ = Def::num("t_hz", "Speed", 0.05, 30.0, 5.0, Unit::Hz).curved(Taper::Log),
        T_DEPTH = Def::pct("t_depth", "Depth", 0.6),
        T_APART = Def::pct("t_apart", "Right is later", 0.0),
        T_ROUND = Def::secs("t_round", "Round", 0.0005, 0.05, 0.003),
        T_SPLIT = Def::hz("t_split", "Split", 100.0, 4000.0, 700.0),
        T_LEVEL = Def::both("t_level", "By level", 0.0),
        T_SPEED = Def::both("t_speed", "Speed by level", 0.0)
    }
    "All" {
        LISTEN = Def::pick("listen", "Listen to", LISTENS, 0),
        LEVEL = Def::num("level", "Level", -24.0, 12.0, 0.0, Unit::Db),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

pub const STEPS: usize = 32;
pub const LEVELS: &str = "step level";
pub const LENGTH: &str = "step length";
pub const CHORDS: &str = "step chord";
pub const SHAPE: &str = "tremolo";
/// Belongs to the song and not to a preset.
pub const NOISE: &str = "my noise";
/// 1 without any delay, for playing live. It belongs to the player, so no sound changes it.
pub const LIVE: &str = "my live";

/// What the window is told.
pub const SHOW_LEVEL: usize = 0;
pub const SHOW_GAIN: usize = 1;
pub const SHOW_OPEN: usize = 2;
pub const SHOW_COLUMN: usize = 3;
pub const SHOW_STEP: usize = 4;
pub const SHOW_PHASE: usize = 5;
pub const SHOW_HITS: usize = 6;
pub const SHOW_FRAMES: usize = 7;
pub const SHOW_SPACING: usize = 8;
pub const SHOW_SIDES: usize = 9;
pub const HITS: usize = 32;
pub const SHOW_HIT: usize = 64;
pub const COLUMNS: usize = 240;
pub const SHOW_IN: usize = 256;
pub const SHOW_CUT: usize = 512;
pub const SHOW_SPECTRUM: usize = 768;
pub const SHOW_NOISE: usize = 896;
pub const SHOW_LESS: usize = 1024;
pub const SHOW_LEARNED: usize = 1280;
/// Seconds of a column in the picture of the level.
pub const COLUMN: f32 = 0.025;

/// The sound waits this long, so that the key signal can be heard before.
pub const WAIT: f32 = 0.01;

pub const SPEC: Spec = Spec {
    name: "Gatewright",
    id: "gatewright",
    tagline: "Gate, noise, steps and tremolo",
    family: Family::Effect,
    side: true,
    size: (1200.0, 720.0),
    theme: Theme::new(0xffffff, 0xffffff, 0x111111, 0xe30613)
        .second(0x111111)
        .dim(0x6b6b6b)
        .line(0x111111)
        .glass(0xf2f2f2)
        .knob(Knob::Dot, 0x111111)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Sans)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Gate::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Upwards more than this only makes noise loud, whatever the range is.
pub const UP: f32 = 18.0;

/// The gain that a level gets, without time: all three kinds, in dB. `open` moves the threshold
/// down by the hysteresis.
pub fn curve_of(mode: usize, level: f32, thr: f32, ratio: f32, range: f32, knee: f32) -> f32 {
    let slope = if ratio >= 99.0 { 1000.0 } else { ratio - 1.0 };
    // How far on the side where something happens, with a round corner.
    let past = if mode == 0 { thr - level } else { level - thr };
    let half = knee * 0.5;
    let far = if past <= -half {
        0.0
    } else if past < half {
        (past + half) * (past + half) / (2.0 * knee)
    } else {
        past
    };
    let much = (far * slope).min(if mode == 2 { range.min(UP) } else { range });
    if mode == 2 { much } else { -much }
}

struct Gate {
    rate: f32,
    /// How long the sound waits: `reach` in the studio, 0 live.
    wait: usize,
    reach: usize,
    wanted: usize,
    /// Goes down and up again when the delay changes, because the sound jumps then.
    dip: f32,
    ring: Vec<[f32; 2]>,
    at: usize,
    quiet: Quiet,
    hum: Hum,
    noise_table: Vec<f32>,
    /// The key signal while it is filtered.
    keys: [[Pole; 2]; 2],
    late: Vec<f32>,
    highest: Highest,
    drums: Drums,
    passes: bool,
    hits: usize,
    open: bool,
    hold: f32,
    gain: f32,
    held: [bool; 128],
    steps: [Soft<2>; 1],
    tables: [Vec<f32>; 3],
    chord: Chord,
    chord_on: f32,
    turns: f64,
    curve: Curve,
    /// The one without any points of the player.
    first: Curve,
    trem: Soft<3>,
    split: [Pole; 2],
    level: Follower,
    seen: u32,
    /// How much of each part is heard, so that switching does not click.
    ons: [f32; 4],
    column: usize,
    column_time: f32,
    top: f32,
    low: f32,
    learning: bool,
}

impl Gate {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let reach = (WAIT * rate).round() as usize;
        let wait = if is_live(&shared.array(LIVE).unwrap_or_default()) { 0 } else { reach };
        Self {
            rate,
            wait,
            reach,
            wanted: wait,
            dip: 1.0,
            ring: vec![[0.0; 2]; (reach + 1).next_power_of_two()],
            at: 0,
            quiet: Quiet::new(rate),
            hum: Hum::default(),
            noise_table: vec![0.0; noise::TABLE],
            keys: Default::default(),
            late: vec![0.0; (reach + 1).next_power_of_two()],
            highest: Highest::new(reach),
            drums: Drums::new(rate),
            passes: false,
            hits: 0,
            open: false,
            hold: 0.0,
            gain: 1.0,
            held: [false; 128],
            steps: [Soft::new((0.061 * rate) as usize, [1.0; 2])],
            tables: [vec![1.0; STEPS], vec![0.5; STEPS], vec![0.0; STEPS]],
            chord: Chord::new(rate),
            chord_on: 0.0,
            turns: 0.0,
            curve: Curve::new(&shape_first()),
            first: Curve::new(&shape_first()),
            trem: Soft::new((0.051 * rate) as usize, [1.0; 3]),
            split: Default::default(),
            level: Follower::default(),
            seen: u32::MAX,
            ons: [0.0; 4],
            column: 0,
            column_time: 0.0,
            top: 0.0,
            low: 1.0,
            learning: false,
        }
    }

    fn learn(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        for (k, name) in [LEVELS, LENGTH, CHORDS].into_iter().enumerate() {
            let start = [1.0, 0.5, 0.0][k];
            self.tables[k].fill(start);
            if !ctx.shared.copy(name, &mut self.tables[k]) {
                return;
            }
        }
        let mut live = [0f32];
        if !ctx.shared.copy(LIVE, &mut live) {
            return;
        }
        self.wanted = if is_live(&live) { 0 } else { self.reach };
        self.noise_table[0] = 0.0;
        if !ctx.shared.copy(NOISE, &mut self.noise_table) {
            return;
        }
        self.quiet.read(&self.noise_table);
        let mut points = [0f32; curve::TABLE];
        if !ctx.shared.copy(SHAPE, &mut points) {
            return;
        }
        if points[0] >= 2.0 {
            self.curve.read(&points);
        } else {
            self.curve = self.first.clone();
        }
        self.seen = changed;
    }

    /// Level of the steps at a beat, and which step it is.
    fn step(&self, r: &Raster, beat: f64) -> (f32, i64) {
        let count = r.count(beat);
        let k = count.rem_euclid(r.steps as i64) as usize;
        let part = ((beat - r.edge(count)) / (r.edge(count + 1) - r.edge(count))) as f32;
        // Full length goes on into the next step without a gap.
        let on = part < self.tables[1][k] || self.tables[1][k] > 0.995;
        (if on { self.tables[0][k].clamp(0.0, 1.0) } else { 0.0 }, count)
    }
}

pub fn is_live(table: &[f32]) -> bool {
    table.first().is_some_and(|x| *x > 0.5)
}

pub fn shape_first() -> Vec<curve::Point> {
    curve::ready("Sine")
}

impl Engine for Gate {
    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, .. } => self.held[key as usize & 127] = true,
            Event::Off { key, .. } => self.held[key as usize & 127] = false,
            Event::Panic => {
                self.held = [false; 128];
                self.chord.clear();
                self.quiet.clear();
                self.ring.fill([0.0; 2]);
                self.late.fill(0.0);
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        self.wait
    }

    fn most_latency(&self) -> usize {
        self.reach
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.learn(ctx);
        let rate = self.rate;
        let bps = ctx.beats_per_sample();
        let n = io.l.len();
        let mask = self.ring.len() - 1;
        if self.wait != self.wanted && self.dip <= 0.0 {
            self.wait = self.wanted;
        }

        let learning = v.on(P::LEARN);
        if learning && !self.learning {
            self.quiet.frames = 0;
        }
        self.learning = learning;
        let quiet = Settings { amount: v[P::N_AMOUNT], over: v[P::N_OVER], soft: v[P::N_SOFT], follow: v.on(P::N_FOLLOW), learn: learning };
        let works = v.on(P::N_ON) || learning || self.ons[0] > 0.0;
        self.hum.set([0.0, 50.0, 60.0][v.pick(P::HUM).min(2)], v[P::HUM_N] as usize, rate);
        let hums = v.pick(P::HUM) > 0;

        let mode = v.pick(P::MODE);
        let (thr, close) = (v[P::THR], v[P::THR] - v[P::HYST]);
        let (thr_lin, close_lin) = (db(thr), db(close));
        let (ratio, range, knee) = (v[P::RATIO], v[P::RANGE], v[P::KNEE]);
        // The attack ends when 95 % are reached; the release falls by 40 dB in its time.
        let attack = glide(v[P::ATTACK] / 3.0, rate);
        let release = 10f32.powf(-2.0 / (v[P::RELEASE] * rate));
        // Down by 60 dB in 3 ms, for a stroke that is not wanted: it arrives very soon.
        let shut = 0.001f32.powf(1.0 / (0.003 * rate));
        let ahead = ((v[P::AHEAD] * rate) as usize).min(self.wait);
        let later = self.wait - ahead;
        // The window of the level already holds the gate for as long as it lies before the sound.
        let hold = (v[P::HOLD] * rate - (self.reach - ahead) as f32).max(0.0);
        let shown = (self.wait == self.wanted) as u8 as f32;
        let dip_step = 1.0 / (0.004 * rate);
        let by = v.pick(P::BY);
        let notes = by > 0 && self.held.iter().any(|h| *h);
        let from_side = v.pick(P::KEY_FROM) == 1;
        let part = v.pick(P::PART);
        let (low, high) = (v[P::KEY_LOW], v[P::KEY_HIGH]);
        let (low_k, high_k) = (corner(low, rate), corner(high, rate));
        let drums = v.on(P::D_ON);
        let area = [v[P::D_LEFT], v[P::D_RIGHT], v[P::D_LOW], v[P::D_HIGH]];

        let raster = Raster {
            steps: (v[P::S_COUNT] as usize).clamp(1, STEPS),
            unit: QUARTERS[v.pick(P::S_UNIT).clamp(1, 23)],
            share: 0.5 + 0.25 * v[P::S_SWING] as f64,
            origin: 0.0,
        };
        let soft = &mut self.steps[0];
        soft.set((v[P::S_SOFT] * 0.5 * rate) as usize);
        // Two averages are late by their length less one.
        let step_ahead = (soft.len() - 1) as f64 * bps;
        let (step_depth, sides) = (v[P::S_DEPTH], v[P::S_SIDES]);

        self.trem.set((v[P::T_ROUND] * 0.5 * rate) as usize);
        let trem_ahead = (self.trem.len() - 1) as f64;
        let kind = v.pick(P::T_KIND);
        let q = QUARTERS[v.pick(P::T_LEN).min(23)];
        let split = corner(v[P::T_SPLIT], rate);
        let (up, down) = (glide(0.01, rate), glide(0.18, rate));
        let louder = ((to_db(self.level.0) + 45.0) / 45.0).clamp(0.0, 1.0);
        let depth = (v[P::T_DEPTH] + v[P::T_LEVEL] * louder).clamp(0.0, 1.0);
        let speed = v[P::T_HZ] as f64 * (2.0 * v[P::T_SPEED] as f64 * louder as f64).exp2() / rate as f64;
        let apart = 0.5 * v[P::T_APART] as f64;

        let dark = 1.0 - (-std::f32::consts::TAU * 900.0 * 14.0f32.powf(v[P::C_TONE]) / rate).exp();
        let rings = v.on(P::C_ON) || self.chord_on > 0.0;
        if rings {
            let (_, count) = self.step(&raster, ctx.beat - self.wait as f64 * bps);
            let up = if v.on(P::S_ON) { self.tables[2][count.rem_euclid(raster.steps as i64) as usize].round() } else { 0.0 };
            let mut notes = chord::notes(v.pick(P::C_KIND), v[P::C_ROOT]);
            if v.pick(P::C_KIND) == chord::HELD {
                let mut held = (0..128).filter(|k| self.held[*k]);
                if let Some(first) = held.next() {
                    // The five strings share what is held; missing notes are doubled an octave up.
                    let mut all = [first as f32; 5];
                    let mut n = 1;
                    for k in held.take(4) {
                        all[n] = k as f32;
                        n += 1;
                    }
                    for k in n..5 {
                        all[k] = all[k - n] + 12.0;
                    }
                    notes = all;
                }
            }
            let tuning = &ctx.tuning;
            self.chord.set(notes.map(|k| (k + up).clamp(20.0, 120.0)), |k| tuning.at(k), v[P::C_RING], dark, rate);
        }
        let wants = [v.on(P::N_ON), v.on(P::G_ON), v.on(P::S_ON), v.on(P::T_ON)].map(|x| x as u8 as f32);
        let chord_to = v.on(P::C_ON) as u8 as f32;
        let fade = 1.0 / (0.01 * rate);
        let listen = v.pick(P::LISTEN);
        let (amount, loud) = (v[P::MIX], db(v[P::LEVEL]));

        for k in 0..n {
            for (on, to) in self.ons.iter_mut().zip(wants) {
                *on += (to - *on).clamp(-fade, fade);
            }
            self.chord_on += (chord_to - self.chord_on).clamp(-fade, fade);
            let x = [io.l[k], io.r[k]];
            self.at = (self.at + 1) & mask;
            self.ring[self.at] = x;
            let dry = self.ring[self.at.wrapping_sub(self.wait) & mask];
            let mut y = dry;
            if hums {
                self.hum.tick(&mut y);
                y = [mix(dry[0], y[0], self.ons[0]), mix(dry[1], y[1], self.ons[0])];
            }
            if works {
                let before = y;
                if self.quiet.tick(x, &mut y, &quiet) {
                    tell_noise(&self.quiet, ctx, learning);
                }
                y = [mix(before[0], y[0], self.ons[0]), mix(before[1], y[1], self.ons[0])];
            }

            // The key signal.
            let (middle, sides_) = (0.5 * (x[0] + x[1]), 0.5 * (x[0] - x[1]));
            let mut s = match part {
                _ if from_side => io.side.map_or(0.0, |s| 0.5 * (s.0[k] + s.1[k])),
                1 => middle,
                2 => sides_,
                _ if middle.abs() > sides_.abs() => middle,
                _ => sides_,
            };
            if low > 20.5 {
                s = self.keys[0][0].high(s, low_k);
                s = self.keys[0][1].high(s, low_k);
            }
            if high < 19_900.0 {
                s = self.keys[1][0].low(s, high_k);
                s = self.keys[1][1].low(s, high_k);
            }
            if let Some(hit) = self.drums.tick(s, rate) {
                let good = hit.bright >= area[0] && hit.bright <= area[1] && hit.loud >= area[2] && hit.loud <= area[3];
                let at = SHOW_HIT + 2 * (self.hits % HITS);
                ctx.probe(at, hit.bright);
                ctx.probe(at + 1, hit.loud);
                self.hits += 1;
                ctx.probe(SHOW_HITS, self.hits as f32);
                if drums {
                    self.passes = good;
                    if good {
                        self.open = true;
                        // At least until the stroke itself has arrived.
                        self.hold = (v[P::HOLD] * rate).max(self.wait as f32);
                    } else {
                        self.open = false;
                        self.hold = 0.0;
                    }
                }
            }
            self.late[self.at] = s;
            let late = self.late[self.at.wrapping_sub(later) & mask];
            let level = self.highest.tick(late.abs());
            // Between the two thresholds an open gate stays open.
            let stays = self.open && level >= close_lin.max(1e-9) && (!drums || self.passes);
            if stays {
                self.hold = self.hold.max(hold);
            } else {
                self.hold -= 1.0;
            }
            if by != 1 && !drums && level >= thr_lin {
                self.open = true;
                self.hold = hold;
            } else if !stays && self.hold <= 0.0 {
                self.open = false;
            }
            let open = self.open || notes;
            let level_db = to_db(level);
            let target = match mode {
                0 if open => 1.0,
                0 if by == 1 || drums => db(-range),
                0 => db(curve_of(0, level_db.min(thr), thr, ratio, range, knee)),
                _ if notes => db(if mode == 1 { -range } else { range.min(UP) }),
                _ if !open => db(if by == 1 || drums { 0.0 } else { curve_of(mode, level_db.min(thr), thr, ratio, range, knee) }),
                _ if drums => db(if mode == 1 { -range } else { range.min(UP) }),
                // Open: from the lower threshold on, so that the hysteresis works here too.
                _ => db(curve_of(mode, level_db.max(close), close, ratio, range, knee)),
            };
            // Towards what the key signal wants it is the attack, back it is the release.
            let rises = target > self.gain;
            let release = if drums && by != 1 && !self.passes { shut.min(release) } else { release };
            if rises == (mode != 1) {
                self.gain += (target - self.gain) * attack;
            } else if rises {
                self.gain = (self.gain.max(1e-5) / release).min(target);
            } else {
                self.gain = (self.gain * release).max(target);
            }
            let g = 1.0 + (self.gain - 1.0) * self.ons[1];
            let (m, d) = (0.5 * (y[0] + y[1]), 0.5 * (y[0] - y[1]));
            y = match part {
                1 => [m * g + d, m * g - d],
                2 => [m + d * g, m - d * g],
                _ => [y[0] * g, y[1] * g],
            };
            let kept = y;

            // Steps, asked early because their edges are rounded.
            let beat = ctx.beat + (k as f64 - self.wait as f64) * bps;
            let (step, count) = self.step(&raster, beat + step_ahead);
            let s = 1.0 - step_depth * (1.0 - step);
            let turn = if count.rem_euclid(2) == 0 { sides } else { -sides };
            let [sl, sr] = self.steps[0].tick([s * (1.0 + turn).min(1.0), s * (1.0 - turn).min(1.0)]);
            let on = self.ons[2];
            y = [y[0] * (1.0 + (sl - 1.0) * on), y[1] * (1.0 + (sr - 1.0) * on)];

            if rings {
                let z = self.chord.tick([y[0] * self.chord_on, y[1] * self.chord_on], dark, rate);
                let m = v[P::C_MIX] * self.chord_on;
                y = [y[0] * (1.0 - m) + z[0] * m * 1.4, y[1] * (1.0 - m) + z[1] * m * 1.4];
            }

            self.level.tick(0.5 * (y[0] + y[1]), up, down);
            self.turns += speed;
            let t = if q > 0.0 { (beat + trem_ahead * bps) / q } else { self.turns + trem_ahead * speed };
            let wave = |c: &mut Curve, t: f64| c.at((t - t.floor()) as f32);
            let (a, b) = (wave(&mut self.curve, t), wave(&mut self.curve, t + apart));
            let [a, b, d] = self.trem.tick([a, b, depth]);
            let on = self.ons[3] * d;
            if self.ons[3] > 0.0 {
                y = match kind {
                    0 => [y[0] * (1.0 - on * (1.0 - a)), y[1] * (1.0 - on * (1.0 - b))],
                    1 => {
                        // A place between the sides, everywhere equally loud.
                        let p = ((2.0 * a - 1.0) * on + 1.0) * std::f32::consts::FRAC_PI_4;
                        [y[0] * p.cos() * std::f32::consts::SQRT_2, y[1] * p.sin() * std::f32::consts::SQRT_2]
                    }
                    _ => {
                        let mut z = [0f32; 2];
                        for (side, w) in [a, b].into_iter().enumerate() {
                            let low = self.split[side].low(y[side], split);
                            z[side] = low * (1.0 - on * (1.0 - w)) + (y[side] - low) * (1.0 - on * w);
                        }
                        z
                    }
                };
            }

            let out = match listen {
                1 => [dry[0] - kept[0], dry[1] - kept[1]],
                2 => [self.late[self.at.wrapping_sub(self.wait) & mask]; 2],
                _ => [mix(dry[0], y[0] * loud, amount), mix(dry[1], y[1] * loud, amount)],
            };
            self.dip += (shown - self.dip).clamp(-dip_step, dip_step);
            io.l[k] = out[0] * self.dip;
            io.r[k] = out[1] * self.dip;

            self.top = self.top.max(dry[0].abs().max(dry[1].abs()));
            self.low = self.low.min(g);
            self.column_time += 1.0;
            if self.column_time >= COLUMN * rate {
                self.column_time = 0.0;
                ctx.probe(SHOW_IN + self.column, to_db(self.top));
                ctx.probe(SHOW_CUT + self.column, to_db(if mode == 2 { g } else { self.low }));
                self.column = (self.column + 1) % COLUMNS;
                self.top = 0.0;
                self.low = 1.0;
            }
            if k == n - 1 {
                ctx.probe(SHOW_LEVEL, level_db);
                ctx.probe(SHOW_GAIN, to_db(g));
                ctx.probe(SHOW_OPEN, open as u8 as f32);
                ctx.probe(SHOW_COLUMN, self.column as f32);
                let c = raster.count(beat);
                ctx.probe(
                    SHOW_STEP,
                    c.rem_euclid(raster.steps as i64) as f32 + ((beat - raster.edge(c)) / (raster.edge(c + 1) - raster.edge(c))) as f32,
                );
                let t = t - trem_ahead * if q > 0.0 { bps / q } else { speed };
                ctx.probe(SHOW_PHASE, (t - t.floor()) as f32);
                ctx.probe(SHOW_SIDES, a);
                ctx.probe(SHOW_SIDES + 1, b);
            }
        }
    }
}

fn tell_noise(q: &Quiet, ctx: &Ctx, learning: bool) {
    ctx.probe(SHOW_SPACING, q.spacing);
    for k in 0..POINTS {
        ctx.probe(SHOW_SPECTRUM + k, q.point(&q.power, k));
        ctx.probe(SHOW_NOISE + k, q.point(&q.noise, k));
        ctx.probe(SHOW_LESS + k, 2.0 * q.point(&q.gain, k));
    }
    if learning {
        for k in 0..BINS {
            ctx.probe(SHOW_LEARNED + k, q.learned(k));
        }
        ctx.probe(SHOW_FRAMES, q.frames as f32);
    }
}

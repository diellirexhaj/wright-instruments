//! Glitchwright: a grid that cuts the sound into steps, puts them back in another way and sends
//! them through effects, always in time with the song.

mod face;
pub mod grid;
mod sounds;
pub mod tape;

use crate::curve::{self, Curve};
use crate::filter::cell::{self, Cell, Coef};
use crate::phase::machine::{self, Blend, Machine};
use crate::time::{LENGTHS, QUARTERS, Soft, length};
use grid::*;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use tape::{AHEAD, Bend, Heads, Tape, Way};
use wright_core::face::*;
use wright_core::{Ctx, Curve as Taper, Def, Engine, Event, Family, Io, SLICE as MOST, Shared, Spec, Unit, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::space::{Room, Space};
use wright_dsp::{Pole, corner, glide, mix, soft};

pub const NOTES: &[&str] = &["Do nothing", "Pick a scene", "While held", "From its start"];
pub const WHEN: &[&str] = &["At once", "On step", "On quarter", "On bar", "On round"];
pub const ORDERS: &[&str] = &["Stay", "In a row", "To and fro", "By chance"];
pub const COUNTS: &[&str] = &["8", "12", "16", "24", "32", "48", "64"];
pub const COUNT: [usize; 7] = [8, 12, 16, 24, 32, 48, 64];
pub const DECKS: &[&str] = &["Stop", "Start", "Spin back"];

params! { P {
    "Lanes" {
        ON0 = Def::switch("on0", "Stutter on", true), ON1 = Def::switch("on1", "Slice on", true), ON2 = Def::switch("on2", "Reverse on", true), ON3 = Def::switch("on3", "Tape on", true),
        ON4 = Def::switch("on4", "Speed on", true), ON5 = Def::switch("on5", "Scratch on", true), ON6 = Def::switch("on6", "Gate on", true), ON7 = Def::switch("on7", "Pitch on", true),
        ON8 = Def::switch("on8", "Crush on", true), ON9 = Def::switch("on9", "Filter on", true), ON10 = Def::switch("on10", "Swirl on", true), ON11 = Def::switch("on11", "Echo on", true),
        ON12 = Def::switch("on12", "Room on", true)
    }
    "Chance" {
        CH0 = Def::pct("ch0", "Stutter chance", 1.0), CH1 = Def::pct("ch1", "Slice chance", 1.0), CH2 = Def::pct("ch2", "Reverse chance", 1.0), CH3 = Def::pct("ch3", "Tape chance", 1.0),
        CH4 = Def::pct("ch4", "Speed chance", 1.0), CH5 = Def::pct("ch5", "Scratch chance", 1.0), CH6 = Def::pct("ch6", "Gate chance", 1.0), CH7 = Def::pct("ch7", "Pitch chance", 1.0),
        CH8 = Def::pct("ch8", "Crush chance", 1.0), CH9 = Def::pct("ch9", "Filter chance", 1.0), CH10 = Def::pct("ch10", "Swirl chance", 1.0), CH11 = Def::pct("ch11", "Echo chance", 1.0),
        CH12 = Def::pct("ch12", "Room chance", 1.0)
    }
    "Time lanes" {
        ST_PITCH = Def::semi("st_pitch", "Each repeat", -12.0, 12.0, 0.0),
        ST_LESS = Def::pct("st_less", "Quieter", 0.0),
        TA_KIND = Def::pick("ta_kind", "Deck", DECKS, 0),
        SC_REACH = Def::pick("sc_reach", "Reach", LENGTHS, length("1/2"))
    }
    "Sound lanes" {
        GA_CHOPS = Def::whole("ga_chops", "Parts of a step", 1.0, 8.0, 1.0),
        GA_SOFT = Def::secs("ga_soft", "Edge", 0.0005, 0.02, 0.002),
        PI_FINE = Def::cents("pi_fine", "Fine", -100.0, 100.0, 0.0),
        PI_MIX = Def::pct("pi_mix", "Pitch mix", 1.0),
        CR_BITS = Def::whole("cr_bits", "Bits", 2.0, 16.0, 6.0),
        CR_RATE = Def::whole("cr_rate", "Samples in one", 1.0, 64.0, 12.0),
        CR_PUSH = Def::pct("cr_push", "Push", 0.0),
        CR_MIX = Def::pct("cr_mix", "Crush mix", 1.0),
        FI_KIND = Def::pick("fi_kind", "Circuit", cell::KINDS, 0),
        FI_PEAK = Def::pct("fi_peak", "Peak", 0.35),
        FI_SWEEP = Def::both("fi_sweep", "Sweep", 0.0),
        FI_MIX = Def::pct("fi_mix", "Filter mix", 1.0),
        SW_KIND = Def::pick("sw_kind", "Machine", machine::KINDS, 1),
        SW_FEED = Def::both("sw_feed", "Around", 0.5),
        SW_HZ = Def::num("sw_hz", "Turns", 0.05, 12.0, 0.8, Unit::Hz).curved(Taper::Log),
        SW_DEPTH = Def::pct("sw_depth", "Depth", 0.6),
        SW_MIX = Def::pct("sw_mix", "Swirl mix", 0.5),
        EC_TIME = Def::pick("ec_time", "Echo time", LENGTHS, length("1/8 dot")),
        EC_FEED = Def::pct("ec_feed", "Echo repeats", 0.5),
        EC_TONE = Def::pct("ec_tone", "Echo tone", 0.5),
        EC_PING = Def::switch("ec_ping", "Side to side", true),
        EC_MIX = Def::pct("ec_mix", "Echo level", 0.6),
        RO_TIME = Def::secs("ro_time", "Room time", 0.2, 12.0, 2.2),
        RO_SIZE = Def::pct("ro_size", "Room size", 0.5),
        RO_TONE = Def::pct("ro_tone", "Room tone", 0.5),
        RO_MIX = Def::pct("ro_mix", "Room level", 0.5)
    }
    "Pattern" {
        SCENE = Def::whole("scene", "Scene", 1.0, 12.0, 1.0),
        STEPS_ = Def::pick("steps", "Steps", COUNTS, 2),
        UNIT = Def::pick("unit", "Each step", LENGTHS, length("1/16")),
        SWING = Def::pct("swing", "Swing", 0.0),
        FADE = Def::secs("fade", "Fade", 0.0005, 0.02, 0.003),
        MIX = Def::pct("mix", "Mix", 1.0),
        LEVEL = Def::num("level", "Level", -12.0, 24.0, 0.0, Unit::Db),
        SEED = Def::whole("seed", "Dice", 1.0, 999.0, 1.0),
        FRESH = Def::switch("fresh", "New each round", true),
        STRAY = Def::pct("stray", "Stray", 0.0),
        NOTE = Def::pick("note", "Notes", NOTES, 1),
        STARTS = Def::pick("starts", "Change", WHEN, 1),
        ORDER = Def::pick("order", "Scenes", ORDERS, 0),
        LAST = Def::whole("last", "Up to", 1.0, 12.0, 4.0),
        ROUNDS = Def::whole("rounds", "Rounds", 1.0, 16.0, 1.0)
    }
} }

pub const CURVES: [&str; 4] = ["scratch 1", "scratch 2", "scratch 3", "scratch 4"];
/// What the window is told.
pub const SHOW_PLACE: usize = 0;
pub const SHOW_SCENE: usize = 1;
pub const SHOW_ROUND: usize = 2;
pub const SHOW_BACK: usize = 3;
pub const SHOW_DOWN: usize = 4;
pub const SHOW_LANES: usize = 16;
pub const COLUMNS: usize = 256;
pub const SHOW_WAVE: usize = 256;
pub const SHOW_WAY: usize = 512;

pub fn drawn_first(k: usize) -> Vec<curve::Point> {
    use curve::{Point, at, bent};
    match k {
        // Back and forth twice, forth is quicker.
        0 => vec![
            at(0.0, 1.0),
            Point { x: 0.0, y: 1.0, bend: 0.0, kind: 1.0 },
            Point { x: 0.3, y: 0.35, bend: 0.0, kind: 1.0 },
            Point { x: 0.5, y: 0.9, bend: 0.0, kind: 1.0 },
            Point { x: 0.8, y: 0.3, bend: 0.0, kind: 1.0 },
            at(1.0, 1.0),
        ],
        // Stands, then catches up.
        1 => vec![at(0.0, 1.0), bent(0.5, 0.5, -0.4), at(1.0, 1.0)],
        // Stairs into the past.
        2 => vec![at(0.0, 1.0), at(0.25, 1.0), at(0.25, 0.75), at(0.5, 0.75), at(0.5, 0.5), at(0.75, 0.5), at(0.75, 0.25), at(1.0, 0.25)],
        // Four short pushes.
        _ => (0..4)
            .flat_map(|k| {
                let x = k as f32 / 4.0;
                [at(x, 0.75), at(x + 0.125, 0.98)]
            })
            .chain([at(1.0, 0.75)])
            .collect(),
    }
}

pub const SPEC: Spec = Spec {
    name: "Glitchwright",
    id: "glitchwright",
    tagline: "Cuts the sound into steps and puts it back differently",
    family: Family::Effect,
    size: (1240.0, 700.0),
    theme: Theme::new(0x07090d, 0x0d1117, 0xd6f5e3, 0x3dff9e)
        .second(0xff3d9a)
        .dim(0x6f8f86)
        .line(0x1f3a38)
        .glass(0x04060a)
        .knob(Knob::Pixel, 0x3dff9e)
        .surface(Surface::Flat)
        .faces(Face::Pixel, Face::Pixel)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Glitch::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

const TICK: usize = 8;
const NONE: usize = usize::MAX;

/// Where the pattern stands, and the blocks of all lanes there.
#[derive(Clone, Copy, Debug)]
struct Track {
    known: bool,
    count: i64,
    from: f64,
    to: f64,
    scene: usize,
    blocks: [Block; LANES],
}

impl Default for Track {
    fn default() -> Self {
        Self { known: false, count: 0, from: 0.0, to: 0.0, scene: NONE, blocks: [Block::default(); LANES] }
    }
}

/// How the scenes follow each other, read once for each slice.
#[derive(Clone, Copy, Debug, Default)]
struct Plan {
    raster: Raster,
    first: usize,
    order: usize,
    last: usize,
    rounds: i64,
    seed: u32,
    fresh: bool,
    stray: f32,
    on: [bool; LANES],
    chance: [f32; LANES],
}

struct Glitch {
    rate: f32,
    tape: Tape,
    heads: Heads,
    bend: Bend,
    scenes: Vec<[f32; TABLE]>,
    room_for: Vec<f32>,
    curves: Vec<Curve>,
    seen: u32,
    track: Track,
    early: Track,
    expected: f64,
    origin: f64,
    /// Scene that a note chose, and the change that waits for its beat.
    chosen: Option<usize>,
    waiting: Option<(f64, Option<usize>, bool)>,
    keys: [bool; 128],
    newest: usize,
    knob: f32,
    /// Block and lane that the heads play.
    playing: (usize, i64),
    level: [f32; LANES],
    value: [f32; LANES],
    gate: Soft<1>,
    hold: [f32; 2],
    count: f32,
    cells: [Cell; 2],
    coef: Coef,
    kind: usize,
    swirl: [Machine; 2],
    moves: [[f32; 8]; 2],
    blend: Blend,
    swirl_kind: usize,
    turns: f64,
    lines: [Line; 2],
    tone: [Pole; 2],
    thin: [Pole; 2],
    echo: f32,
    space: Space,
    ringing: f32,
    column: usize,
    peak: f32,
}

impl Glitch {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let m = Machine::new(rate);
        Self {
            rate,
            tape: Tape::new(20.0, rate),
            heads: Heads::default(),
            bend: Bend::new(rate),
            scenes: vec![[0.0; TABLE]; SCENES],
            room_for: vec![0.0; curve::TABLE],
            curves: (0..4).map(|k| Curve::new(&drawn_first(k))).collect(),
            seen: u32::MAX,
            track: Track::default(),
            early: Track::default(),
            expected: 0.0,
            origin: 0.0,
            chosen: None,
            waiting: None,
            keys: [false; 128],
            newest: 0,
            knob: 1.0,
            playing: (NONE, 0),
            level: [0.0; LANES],
            value: [0.0; LANES],
            gate: Soft::new((0.021 * rate) as usize, [1.0]),
            hold: [0.0; 2],
            count: 0.0,
            cells: [Cell::new(rate), Cell::new(rate)],
            coef: Coef::new(0, 1000.0, 0.0, rate),
            kind: 0,
            swirl: [m.clone(), m],
            moves: [[0.0; 8]; 2],
            blend: Blend::default(),
            swirl_kind: 0,
            turns: 0.0,
            lines: [Line::new((4.1 * rate) as usize), Line::new((4.1 * rate) as usize)],
            tone: Default::default(),
            thin: Default::default(),
            echo: 0.0,
            space: Space::new(rate),
            ringing: 0.0,
            column: 0,
            peak: 0.0,
        }
    }

    /// Scenes and curves, if anything of them was changed.
    fn learn(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        for (name, scene) in NAMES.iter().zip(&mut self.scenes) {
            // What is not there any more is empty. If somebody is writing, this is done again.
            scene.fill(0.0);
            if !ctx.shared.copy(name, scene) {
                return;
            }
        }
        for (k, name) in CURVES.iter().enumerate() {
            self.room_for[0] = 0.0;
            if !ctx.shared.copy(name, &mut self.room_for) {
                return;
            }
            if self.room_for[0] >= 2.0 {
                self.curves[k].read(&self.room_for);
            }
        }
        self.seen = changed;
        self.track.known = false;
        self.early.known = false;
    }

    fn plan(&self, v: &Values) -> Plan {
        let mut p = Plan {
            raster: Raster {
                steps: COUNT[v.pick(P::STEPS_).min(6)],
                unit: QUARTERS[v.pick(P::UNIT).clamp(1, 23)],
                share: 0.5 + 0.25 * v[P::SWING] as f64,
                origin: self.origin,
            },
            first: (v[P::SCENE] as usize).clamp(1, SCENES) - 1,
            order: v.pick(P::ORDER),
            last: (v[P::LAST] as usize).clamp(1, SCENES),
            rounds: (v[P::ROUNDS] as i64).max(1),
            seed: v[P::SEED] as u32,
            fresh: v.on(P::FRESH),
            stray: v[P::STRAY],
            ..Plan::default()
        };
        for k in 0..LANES {
            p.on[k] = v.on(P::ON0 as usize + k);
            p.chance[k] = v[P::CH0 as usize + k];
        }
        p
    }

    /// Where a change that is asked for now happens.
    fn when(&self, v: &Values, beat: f64, r: &Raster) -> f64 {
        let next = |unit: f64| (beat / unit - 1e-6).ceil() * unit;
        match v.pick(P::STARTS) {
            0 => beat,
            1 => r.edge(r.count(beat - 1e-6) + 1).max(beat),
            2 => next(1.0),
            3 => next(4.0),
            _ => {
                let n = r.steps as i64;
                r.edge((r.count(beat - 1e-6) + n).div_euclid(n) * n).max(beat)
            }
        }
    }
}

impl Plan {
    /// Scene of a round when nobody holds a note.
    fn scene(&self, round: i64) -> usize {
        let k = round.div_euclid(self.rounds);
        let n = self.last as i64;
        match self.order {
            1 => (self.first as i64 + k).rem_euclid(n) as usize,
            2 if n > 1 => {
                let t = k.rem_euclid(2 * n - 2);
                t.min(2 * n - 2 - t) as usize
            }
            3 => (grid::dice(self.seed ^ 0x77, 0, 0, k).unit() * n as f32) as usize % self.last,
            _ => self.first,
        }
    }

    /// Finds out what every lane does at this beat.
    fn look(&self, t: &mut Track, beat: f64, scenes: &[[f32; TABLE]], chosen: Option<usize>, silent: bool) {
        let r = &self.raster;
        t.known = true;
        t.count = r.count(beat);
        t.from = r.edge(t.count);
        t.to = r.edge(t.count + 1);
        let n = r.steps as i64;
        let (round, step) = (t.count.div_euclid(n), t.count.rem_euclid(n) as usize);
        t.scene = if silent { NONE } else { chosen.unwrap_or_else(|| self.scene(round)) };
        for (lane, b) in t.blocks.iter_mut().enumerate() {
            *b = Block::default();
            if t.scene == NONE || !self.on[lane] {
                continue;
            }
            if let Some(mut found) = grid::block(&scenes[t.scene], lane, step, r.steps) {
                let mut dice = grid::dice(self.seed, lane, found.first, if self.fresh { round } else { 0 });
                if dice.unit() >= self.chance[lane] {
                    continue;
                }
                if self.stray > 0.0 {
                    found.value = (found.value + self.stray * dice.both()).clamp(0.0, 1.0);
                }
                found.id = (t.count - (step - found.first) as i64) * 16 + t.scene as i64;
                *b = found;
            }
        }
    }
}

/// What the tape does in a block, in samples.
fn way(lane: usize, b: &Block, v: &Values, unit: f64, len: f64, quarter: f64) -> Way {
    let pick = |n: usize| grid::index(b.value, n);
    match lane {
        STUTTER => {
            Way::Repeat { len: (REPEATS[pick(10)] * quarter).max(32.0), pitch: v[P::ST_PITCH] as f64, less: 1.0 - 0.6 * v[P::ST_LESS] }
        }
        SLICE => Way::Ago { back: BACK[pick(10)] * unit },
        REVERSE => Way::Backwards { len: (len / PARTS[pick(6)]).max(32.0) },
        TAPE => {
            let len = len * (0.1 + 0.9 * b.value as f64);
            match v.pick(P::TA_KIND) {
                0 => Way::Stop { len },
                1 => Way::Start { len },
                _ => Way::Spin { len },
            }
        }
        SPEED => Way::Speed { rate: SPEEDS[pick(10)], len },
        _ => Way::Drawn { curve: pick(4), reach: QUARTERS[v.pick(P::SC_REACH).clamp(1, 23)] * quarter, len },
    }
}

impl Engine for Glitch {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        let mode = v.pick(P::NOTE);
        match e {
            Event::On { key, .. } if mode > 0 => {
                self.keys[key as usize & 127] = true;
                self.newest = key as usize & 127;
                let r = self.plan(v).raster;
                self.waiting = Some((self.when(v, ctx.beat, &r), Some(self.newest % SCENES), mode == 3));
            }
            Event::Off { key, .. } => {
                self.keys[key as usize & 127] = false;
                if mode >= 2 && key as usize & 127 == self.newest {
                    // The one that is still held goes on, otherwise the sound is as it was.
                    let left = (0..128).rev().find(|k| self.keys[*k]);
                    self.newest = left.unwrap_or(0);
                    let r = self.plan(v).raster;
                    let at = if left.is_some() { self.when(v, ctx.beat, &r) } else { ctx.beat };
                    self.waiting = Some((at, left.map(|k| k % SCENES), false));
                }
            }
            Event::Panic => {
                self.keys = [false; 128];
                self.chosen = None;
                self.waiting = None;
                self.tape.clear();
                self.bend.clear();
                self.cells.iter_mut().for_each(Cell::clear);
                self.swirl.iter_mut().for_each(Machine::clear);
                self.lines.iter_mut().for_each(Line::clear);
                self.space.clear();
                self.ringing = 0.0;
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        // Once for the heads, once for the pitch.
        2 * AHEAD
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.learn(ctx);
        let rate = self.rate;
        let bps = ctx.beats_per_sample();
        let mode = v.pick(P::NOTE);
        if v[P::SCENE] != self.knob {
            // Whoever turned the knob last decides.
            self.knob = v[P::SCENE];
            self.chosen = None;
        }
        if mode == 0 {
            self.chosen = None;
            self.waiting = None;
        }
        if mode < 3 && self.origin != 0.0 {
            self.origin = 0.0;
            self.track.known = false;
        }
        if (ctx.beat - self.expected).abs() > 1e-4 + 0.5 * bps {
            // The song is somewhere else.
            self.track.known = false;
            self.early.known = false;
            self.playing = (NONE, -1);
        }
        let n = io.l.len();
        self.expected = ctx.beat + n as f64 * bps;
        let plan = self.plan(v);
        // Swing, chance and other lengths are taken over at once. A block that already plays keeps its
        // number and just goes on.
        self.track.known = false;
        self.early.known = false;
        let quarter = 1.0 / bps;
        let unit = plan.raster.unit * quarter;
        let fade = 1.0 / (v[P::FADE] * rate).max(4.0);
        self.gate.set((v[P::GA_SOFT] * rate) as usize);
        let ahead = (self.gate.len() - 1) as f64 * bps;
        let chops = v[P::GA_CHOPS] as f64;
        let slow = glide(0.004, rate / TICK as f32);

        let echo_to = (QUARTERS[v.pick(P::EC_TIME).clamp(1, 23)] * quarter).min(4.0 * rate as f64) as f32;
        if self.echo == 0.0 || self.ringing <= 0.0 && self.level[ECHO] <= 0.0 {
            self.echo = echo_to;
        }
        let echo_feed = v[P::EC_FEED] * 0.97;
        let bright = corner(900.0 * 16.0f32.powf(v[P::EC_TONE]), rate);
        let thin = corner(60.0 + 240.0 * v[P::EC_TONE], rate);
        let ping = v.on(P::EC_PING);

        let kind = v.pick(P::FI_KIND).min(cell::KINDS.len() - 1);
        let swirl_kind = v.pick(P::SW_KIND).min(machine::KINDS.len() - 1);
        if kind != self.kind && self.level[FILTER] <= 0.0 {
            self.kind = kind;
            self.cells.iter_mut().for_each(Cell::clear);
        }
        if swirl_kind != self.swirl_kind && self.level[SWIRL] <= 0.0 {
            self.swirl_kind = swirl_kind;
            self.swirl.iter_mut().for_each(Machine::clear);
        }
        let blend = Blend::new(self.swirl_kind, v[P::SW_FEED], 0.2, 0.2, 1.0, v[P::SW_MIX], false, rate);
        let bend_to = |b: &Block| ((TONES[grid::index(b.value, 10)] + v[P::PI_FINE] / 100.0) as f64 / 12.0).exp2();
        let bits = v[P::CR_BITS];
        let crush_rate = v[P::CR_RATE];
        let push = 1.0 + 9.0 * v[P::CR_PUSH] * v[P::CR_PUSH];

        let loud = wright_dsp::db(v[P::LEVEL]);

        let mut to_room = [[0f32; MOST]; 2];
        let mut late = 0f32;
        let uses = |scene: usize, lane: usize, scenes: &[[f32; TABLE]]| {
            scene != NONE && plan.on[lane] && scenes[scene][lane * STEPS..(lane + 1) * STEPS].iter().any(|x| *x > 0.0)
        };
        let runs = [uses(self.track.scene, FILTER, &self.scenes), uses(self.track.scene, SWIRL, &self.scenes)];

        let mut at = 0;
        while at < n {
            let count = TICK.min(n - at);
            // Slow things: where filter and swirl are going within these samples.
            let phase = |b: &Block, t: &Track, beat: f64| {
                let start = plan.raster.edge(t.count - (t.count.rem_euclid(plan.raster.steps as i64) - b.first as i64));
                let end = plan.raster.edge(t.count - (t.count.rem_euclid(plan.raster.steps as i64) - (b.first + b.steps) as i64));
                ((beat - start) / (end - start)).clamp(0.0, 1.0) as f32
            };
            let here = ctx.beat + (at as f64 - AHEAD as f64) * bps;
            let mut coef_way = None;
            if runs[0] || self.level[FILTER] > 0.0 {
                let b = &self.track.blocks[FILTER];
                let moved = if b.on { self.value[FILTER] + 0.6 * v[P::FI_SWEEP] * phase(b, &self.track, here) } else { self.value[FILTER] };
                let f = 40.0 * 400.0f32.powf(moved.clamp(0.0, 1.05));
                let to = Coef::new(self.kind, f, v[P::FI_PEAK], rate);
                if self.level[FILTER] <= 0.0 {
                    self.coef = to;
                }
                coef_way = Some(self.coef.toward(&to, count as f32));
            }
            let mut move_way = None;
            if runs[1] || self.level[SWIRL] > 0.0 {
                self.turns += count as f64 * v[P::SW_HZ] as f64 / rate as f64;
                let mut ways = [[0f32; 8]; 2];
                for side in 0..2 {
                    let t = self.turns + 0.25 * side as f64;
                    let to = machine::aim(
                        self.swirl_kind,
                        side,
                        self.value[SWIRL],
                        v[P::SW_DEPTH],
                        &mut |s| wright_dsp::osc::sine((t + s).rem_euclid(1.0) as f32),
                        t,
                        rate,
                    );
                    let first = self.moves[side][6] == 0.0;
                    for ((now, to), way) in self.moves[side].iter_mut().zip(to).zip(&mut ways[side]) {
                        if first {
                            *now = to;
                        }
                        *way = (to - *now) * slow / count as f32;
                    }
                }
                move_way = Some((ways, self.blend.toward(&blend, count as f32)));
            }
            let spin = (self.turns.rem_euclid(1.0) as f32 * std::f32::consts::TAU).sin_cos();
            let spin = (spin.1, spin.0);

            for k in at..at + count {
                self.tape.push([io.l[k], io.r[k]]);
                let beat = ctx.beat + (k as f64 - AHEAD as f64) * bps;
                if let Some((when, scene, restart)) = self.waiting
                    && beat >= when - 1e-9
                {
                    self.waiting = None;
                    self.chosen = scene;
                    if restart {
                        self.origin = when;
                    }
                    self.track.known = false;
                    self.early.known = false;
                }
                let plan = Plan { raster: Raster { origin: self.origin, ..plan.raster }, ..plan };
                let silent = mode >= 2 && self.chosen.is_none();
                if !self.track.known || beat >= self.track.to || beat < self.track.from {
                    plan.look(&mut self.track, beat, &self.scenes, self.chosen, silent);
                    let now = self.tape.now();
                    let t = &self.track;
                    let first = t.blocks[..TIMES].iter().position(|b| b.on);
                    let next = first.map_or((NONE, 0), |lane| (lane, t.blocks[lane].id));
                    if next != self.playing {
                        self.playing = next;
                        match first {
                            Some(lane) => {
                                let b = &t.blocks[lane];
                                let begin = t.count - (t.count.rem_euclid(plan.raster.steps as i64) - b.first as i64);
                                let (from, to) = (plan.raster.edge(begin), plan.raster.edge(begin + b.steps as i64));
                                let start = now - (beat - from) / bps;
                                let way = way(lane, b, v, unit, (to - from) / bps, quarter);
                                self.heads.go(way, start, way.turn(now - start));
                            }
                            None => self.heads.go(Way::Live, 0.0, 0),
                        }
                    }
                    for lane in GATE..LANES {
                        if t.blocks[lane].on && self.level[lane] <= 0.0 {
                            self.value[lane] = t.blocks[lane].value;
                        }
                    }
                    let b = &t.blocks[PITCH];
                    self.bend.set(if b.on { bend_to(b) } else { 1.0 });
                }
                // The gate is asked early, because rounding its edges takes time.
                let soon = beat + ahead;
                if !self.early.known || soon >= self.early.to || soon < self.early.from {
                    plan.look(&mut self.early, soon, &self.scenes, self.chosen, silent);
                }
                let g = &self.early.blocks[GATE];
                let open = if g.on {
                    let part = ((soon - self.early.from) / (self.early.to - self.early.from) * chops).fract();
                    part < 0.05 + 0.9 * g.value as f64
                } else {
                    true
                };
                for lane in GATE..LANES {
                    let b = &self.track.blocks[lane];
                    let to = b.on as u8 as f32;
                    self.level[lane] += (to - self.level[lane]).clamp(-fade, fade);
                    if b.on {
                        self.value[lane] += (b.value - self.value[lane]).clamp(-fade, fade);
                    }
                }

                let x = self.heads.tick(&self.tape, fade, &mut self.curves);
                let [gain] = self.gate.tick([open as u8 as f32]);
                let (still, bent) = self.bend.tick(x.map(|x| x * gain));
                let m = v[P::PI_MIX];
                let mut y = [mix(still[0], bent[0], m), mix(still[1], bent[1], m)];

                let c = self.level[CRUSH];
                if c > 0.0 {
                    let a = self.value[CRUSH];
                    self.count += 1.0;
                    if self.count >= 1.0 + (crush_rate - 1.0) * a * a {
                        self.count = 0.0;
                        let q = (1.0 - (16.0 - (16.0 - bits) * a)).exp2();
                        for (h, y) in self.hold.iter_mut().zip(y) {
                            let y = if push > 1.0 { soft(y * push) * 0.3 / soft(0.3 * push) } else { y };
                            *h = (y / q).round() * q;
                        }
                    }
                    for (y, h) in y.iter_mut().zip(self.hold) {
                        *y = mix(*y, h, c * v[P::CR_MIX]);
                    }
                }
                if let Some(way) = &coef_way {
                    self.coef.step(way);
                    let g = self.level[FILTER] * v[P::FI_MIX];
                    for (y, cell) in y.iter_mut().zip(&mut self.cells) {
                        let z = cell.tick(self.kind, *y, &self.coef);
                        *y = mix(*y, z, g);
                    }
                }
                if let Some((ways, blend)) = &move_way {
                    self.blend.step(blend);
                    let g = self.level[SWIRL];
                    for (side, y) in y.iter_mut().enumerate() {
                        for (now, way) in self.moves[side].iter_mut().zip(&ways[side]) {
                            *now += way;
                        }
                        let z = self.swirl[side].tick(self.swirl_kind, side, 6, *y, &self.moves[side], &self.blend, spin);
                        *y = mix(*y, z, g);
                    }
                }

                let send = self.level[ECHO] * self.value[ECHO];
                late = late.max(send.max(self.level[ROOM] * self.value[ROOM]));
                self.echo += (echo_to - self.echo) * 0.0003;
                let back = [self.lines[0].read(self.echo - 1.0), self.lines[1].read(self.echo - 1.0)];
                let round = [
                    self.thin[0].high(self.tone[0].low(back[0], bright), thin),
                    self.thin[1].high(self.tone[1].low(back[1], bright), thin),
                ];
                let mono = 0.5 * (y[0] + y[1]);
                let into = if ping {
                    [mono * send * 1.3 + round[1] * echo_feed, round[0] * echo_feed]
                } else {
                    [y[0] * send + round[0] * echo_feed, y[1] * send + round[1] * echo_feed]
                };
                for (side, line) in self.lines.iter_mut().enumerate() {
                    line.push(soft(into[side] * 0.5) * 2.0);
                    // The other side is first heard after one more time.
                    to_room[side][k] = y[side] * self.level[ROOM] * self.value[ROOM];
                    y[side] += round[side] * v[P::EC_MIX];
                }
                let dry = self.tape.read(self.tape.now() - AHEAD as f64);
                io.l[k] = mix(dry[0], y[0] * loud, v[P::MIX]);
                io.r[k] = mix(dry[1], y[1] * loud, v[P::MIX]);
            }
            at += count;
        }

        // The room rings on after its blocks.
        if late > 0.0 {
            self.ringing = v[P::RO_TIME] * 1.5 + 5.0;
        }
        if self.ringing > 0.0 {
            self.ringing -= n as f32 / rate;
            let room = Room {
                size: 0.2 + 1.6 * v[P::RO_SIZE],
                decay: v[P::RO_TIME],
                damp: 1500.0 * 10.0f32.powf(v[P::RO_TONE]),
                low: 160.0,
                ..Room::default()
            };
            let [l, r] = &mut to_room;
            self.space.process(&mut l[..n], &mut r[..n], &room);
            let g = v[P::RO_MIX] * v[P::MIX] * loud * 1.4;
            for k in 0..n {
                io.l[k] += l[k] * g;
                io.r[k] += r[k] * g;
            }
        }
        self.cells.iter_mut().for_each(Cell::settle);
        self.swirl.iter_mut().for_each(Machine::settle);
        self.tell(io, ctx, &plan, bps);
    }
}

impl Glitch {
    fn tell(&mut self, io: &Io, ctx: &Ctx, plan: &Plan, bps: f64) {
        let t = &self.track;
        let steps = plan.raster.steps as i64;
        let beat = ctx.beat + (io.l.len() as f64 - AHEAD as f64) * bps;
        let part = ((beat - t.from) / (t.to - t.from).max(1e-9)).clamp(0.0, 0.999);
        let place = t.count.rem_euclid(steps) as f64 + part;
        ctx.probe(SHOW_PLACE, place as f32);
        ctx.probe(SHOW_SCENE, if t.scene == NONE { -1.0 } else { t.scene as f32 });
        ctx.probe(SHOW_ROUND, t.count.div_euclid(steps) as f32);
        let back = (self.heads.back(self.tape.now(), &mut self.curves) * bps / plan.raster.unit) as f32;
        ctx.probe(SHOW_BACK, back);
        ctx.probe(SHOW_DOWN, if self.playing.0 == NONE { -1.0 } else { self.playing.0 as f32 });
        for (k, l) in self.level.iter().enumerate() {
            let on = if k < TIMES { (self.playing.0 == k) as u8 as f32 } else { *l };
            ctx.probe(SHOW_LANES + k, on);
        }
        let column = (place / steps as f64 * COLUMNS as f64) as usize % COLUMNS;
        if column != self.column {
            self.column = column;
            self.peak = 0.0;
        }
        self.peak = io.l.iter().chain(io.r.iter()).fold(self.peak, |a, x| a.max(x.abs()));
        ctx.probe(SHOW_WAVE + column, self.peak);
        ctx.probe(SHOW_WAY + column, back);
    }
}

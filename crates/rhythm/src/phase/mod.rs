//! Phasewright: everything that swirls. Two units, each of them one of 32 phasers, flangers and
//! choruses, and two drawn sweeps that move them.

mod bells;
mod face;
pub mod machine;
mod sounds;
pub mod styles;

use crate::curve::{self, Curve, TABLE};
use crate::over::Over;
use crate::time::{Ear, LENGTHS, QUARTERS, length};
use machine::{Blend, CELL_TIMES, CELLS, KINDS, LAMP, Machine, Moves, is_endless};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Curve as Taper, Def, Engine, Event, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::env::Follower;
use wright_dsp::{Pole, Rng, corner, db, glide, mix, soft, to_db};

pub const STARTS: &[&str] = &["Beat", "Notes", "Strokes", "Side strokes"];
pub const FROMS: &[&str] = &["Sweep 1", "Sweep 2", "Both sweeps", "Sweep 1, turned"];
pub const ROUTES: &[&str] = &["A, then B", "A beside B", "A left, B right", "A middle, B sides"];

params! { P {
    "Unit A" {
        A_ON = Def::switch("a_on", "On", true),
        A_KIND = Def::pick("a_kind", "Machine", KINDS, 0),
        A_STAGES = Def::whole("a_stages", "Stages", 2.0, 24.0, 6.0),
        A_PLACE = Def::pct("a_place", "Place", 0.5),
        A_DEPTH = Def::pct("a_depth", "Depth", 0.5),
        A_FEED = Def::both("a_feed", "Feedback", 0.0),
        A_HEAT = Def::pct("a_heat", "Heat", 0.2),
        A_DARK = Def::pct("a_dark", "Dark", 0.2),
        A_SPREAD = Def::pct("a_spread", "Spread", 0.5),
        A_MIX = Def::pct("a_mix", "Mix", 0.5),
        A_TURN = Def::switch("a_turn", "Turned round", false),
        A_FROM = Def::pick("a_from", "Moved by", FROMS, 0),
        A_ENV = Def::both("a_env", "By level", 0.0)
    }
    "Unit B" {
        B_ON = Def::switch("b_on", "On", false),
        B_KIND = Def::pick("b_kind", "Machine", KINDS, 10),
        B_STAGES = Def::whole("b_stages", "Stages", 2.0, 24.0, 6.0),
        B_PLACE = Def::pct("b_place", "Place", 0.5),
        B_DEPTH = Def::pct("b_depth", "Depth", 0.5),
        B_FEED = Def::both("b_feed", "Feedback", 0.0),
        B_HEAT = Def::pct("b_heat", "Heat", 0.2),
        B_DARK = Def::pct("b_dark", "Dark", 0.2),
        B_SPREAD = Def::pct("b_spread", "Spread", 0.5),
        B_MIX = Def::pct("b_mix", "Mix", 0.5),
        B_TURN = Def::switch("b_turn", "Turned round", false),
        B_FROM = Def::pick("b_from", "Moved by", FROMS, 1),
        B_ENV = Def::both("b_env", "By level", 0.0)
    }
    "Sweep 1" {
        S1_LEN = Def::pick("s1_len", "Length", LENGTHS, length("Free")),
        S1_HZ = Def::num("s1_hz", "Speed", 0.01, 20.0, 0.3, Unit::Hz).curved(Taper::Log),
        S1_BY = Def::pick("s1_by", "Starts with", STARTS, 0),
        S1_WANDER = Def::pct("s1_wander", "Wander", 0.0),
        S1_SHIFT = Def::both("s1_shift", "Shift", 0.0)
    }
    "Sweep 2" {
        S2_LEN = Def::pick("s2_len", "Length", LENGTHS, length("Free")),
        S2_HZ = Def::num("s2_hz", "Speed", 0.01, 20.0, 0.3, Unit::Hz).curved(Taper::Log),
        S2_BY = Def::pick("s2_by", "Starts with", STARTS, 0),
        S2_WANDER = Def::pct("s2_wander", "Wander", 0.0),
        S2_SHIFT = Def::both("s2_shift", "Shift", 0.0)
    }
    "Level" {
        F_FROM = Def::pick("f_from", "Level of", &["Own sound", "Side input"], 0),
        F_SENSE = Def::db("f_sense", "From", -72.0, -6.0, -40.0),
        F_UP = Def::secs("f_up", "Attack", 0.0005, 0.5, 0.01),
        F_DOWN = Def::secs("f_down", "Release", 0.005, 3.0, 0.25),
        F_SPEED = Def::both("f_speed", "Speed by level", 0.0)
    }
    "All" {
        ROUTE = Def::pick("route", "Way", ROUTES, 0),
        KEEP = Def::hz("keep", "Leave below", 10.0, 1200.0, 10.0),
        PUSH = Def::pct("push", "Warmth", 0.0),
        HAND = Def::both("hand", "Hand", 0.0),
        HOLD = Def::switch("hold", "Hold", false),
        SENSE = Def::db("sense", "Stroke from", -60.0, 0.0, -34.0)
    }
} }

pub const UNITS: [P; 2] = [P::A_ON, P::B_ON];
pub const SWEEPS: [P; 2] = [P::S1_LEN, P::S2_LEN];
pub const TABLES: [&str; 2] = ["sweep 1", "sweep 2"];
/// Numbers for the window: 18 for each unit (moves of both sides, turns of both sides).
pub const SHOW_MOVES: usize = 0;
pub const SHOW_PHASE: usize = 40;
pub const SHOW_LEVEL: usize = 42;
pub const SHOW_HIT: usize = 43;
pub const SHOW_RATE: usize = 44;
/// How the machines stood a moment ago, ring after ring, and which ring is the newest.
pub const SHOW_NEWEST: usize = 45;
pub const SHOW_BETWEEN: usize = 46;
pub const RINGS: usize = 40;
pub const RING: usize = 36;
pub const SHOW_RINGS: usize = 512;
/// Seconds from one ring to the next.
const RING_TIME: f32 = 0.08;

pub fn at_first(_: usize) -> Vec<curve::Point> {
    curve::ready("Sine")
}

pub const SPEC: Spec = Spec {
    name: "Phasewright",
    id: "phasewright",
    tagline: "Phasers, flangers and choruses, two at a time",
    family: Family::Effect,
    side: true,
    size: (1180.0, 690.0),
    theme: Theme::new(0x3a1a12, 0x4a2116, 0xfbe9c6, 0xf2772c)
        .second(0xf2b33d)
        .dim(0xd9a878)
        .line(0x8a4a2a)
        .glass(0x24100c)
        .knob(Knob::Plastic, 0xf2b33d)
        .surface(Surface::Flat)
        .faces(Face::Round, Face::Round)
        .round(14.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Swirl::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Samples between two looks at the controls.
const TICK: usize = 8;
/// Seconds that take the edge off every movement. Curves are asked for that much earlier.
const ROUND: f32 = 0.001;

struct One {
    machines: [Machine; 2],
    now: [Moves; 2],
    /// Light of the lamp and of the light cells, which are slower down than up.
    lamp: [[f32; 4]; 2],
    blend: Blend,
    kind: usize,
    stages: usize,
    on: f32,
    /// Seconds in which a new machine already runs but is not heard: its delays fill up.
    warm: f32,
    turns: [f64; 2],
}

/// So little of a machine cannot be heard, but it runs.
const QUIET: f32 = 1e-5;

struct Swirl {
    rate: f32,
    over: Over,
    /// The same way for what is left alone.
    under: Over,
    units: [One; 2],
    curves: [Curve; 2],
    first: Vec<f32>,
    room: Vec<f32>,
    seen: u32,
    /// Rounds of the free sweeps, and where a held sweep stands.
    turns: [f64; 2],
    held: [f64; 2],
    since: [Option<f64>; 3],
    keys: [bool; 128],
    ears: [Ear; 2],
    follower: Follower,
    level: f32,
    low: [[f32; 2]; 2],
    listen: Pole,
    push: f32,
    hit: f32,
    ring: usize,
    ring_time: f32,
    fresh: bool,
}

impl Swirl {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let over = Over::up_to(rate, 2);
        let fast = rate * over.factor as f32;
        let one = || {
            let m = Machine::new(fast);
            One {
                machines: [m.clone(), m],
                now: [[0.0; 8]; 2],
                lamp: [[0.0; 4]; 2],
                blend: Blend::default(),
                kind: 0,
                stages: 4,
                on: 0.0,
                warm: 0.0,
                turns: [0.0; 2],
            }
        };
        Self {
            rate,
            under: over.clone(),
            over,
            units: [one(), one()],
            curves: [Curve::new(&at_first(0)), Curve::new(&at_first(1))],
            first: curve::write(&at_first(0)),
            room: vec![0.0; TABLE],
            seen: 0,
            turns: [0.0; 2],
            held: [0.0; 2],
            since: [None; 3],
            keys: [false; 128],
            ears: [Ear::default(); 2],
            follower: Follower::default(),
            level: 0.0,
            low: [[0.0; 2]; 2],
            listen: Pole::default(),
            push: 0.0,
            hit: 0.0,
            ring: 0,
            ring_time: 0.0,
            fresh: true,
        }
    }

    fn learn(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        for k in 0..2 {
            self.room[0] = 0.0;
            if !ctx.shared.copy(TABLES[k], &mut self.room) {
                return;
            }
            self.curves[k].read(if self.room[0] < 2.0 { &self.first } else { &self.room });
        }
        self.seen = changed;
    }

    fn start(&mut self, by: usize, late: f64, v: &Values) {
        self.since[by] = Some(-late);
        for k in 0..2 {
            if v.nth(SWEEPS[k], 2) as usize == by + 1 {
                self.turns[k] = 0.0;
            }
        }
        self.hit = 1.0;
    }
}

/// A sweep at one moment, -1 to 1. Every round can be a little different.
#[inline]
fn wave(c: &mut Curve, t: f64, wander: f32) -> f32 {
    let whole = t.floor();
    let w = 2.0 * c.at((t - whole) as f32) - 1.0;
    if wander <= 0.0 {
        return w;
    }
    // From round to round, without a jump between them.
    let part = (t - whole) as f32;
    let soft = part * part * (3.0 - 2.0 * part);
    let (a, b) = (chance(whole as i64), chance(whole as i64 + 1));
    let (size, off) = (mix(a.0, b.0, soft), mix(a.1, b.1, soft));
    (w * (1.0 - 0.8 * wander * size) + 0.7 * wander * off).clamp(-1.0, 1.0)
}

fn chance(k: i64) -> (f32, f32) {
    let mut r = Rng::new((k as u32).wrapping_mul(0x9E37_79B1) ^ 0x3c6e_f372);
    r.bits();
    r.bits();
    (r.unit(), r.both())
}

impl Engine for Swirl {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, .. } => {
                self.keys[key as usize & 127] = true;
                self.start(0, 0.0, v);
            }
            Event::Off { key, .. } => self.keys[key as usize & 127] = false,
            Event::Panic => {
                self.keys = [false; 128];
                self.units.iter_mut().flat_map(|u| &mut u.machines).for_each(Machine::clear);
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        self.over.latency()
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.learn(ctx);
        let (rate, bps) = (self.rate, ctx.beats_per_sample());
        let factor = self.over.factor;
        let fast = rate * factor as f32;
        let (up, down) = (glide(v[P::F_UP], rate), glide(v[P::F_DOWN], rate));
        let side_level = v.pick(P::F_FROM) == 1;
        let floor = db(v[P::SENSE]);
        let route = v.pick(P::ROUTE);
        let keep = if v[P::KEEP] <= 10.5 { 0.0 } else { corner(v[P::KEEP], rate) };
        let by = [v.pick(P::S1_BY), v.pick(P::S2_BY)];
        let listens = [by.contains(&2), by.contains(&3)];
        let sense = v[P::F_SENSE];
        let hold = v.on(P::HOLD);
        let total = io.l.len();
        let mut at = 0;
        while at < total {
            let n = TICK.min(total - at);
            for k in at..at + n {
                let own = 0.5 * (io.l[k] + io.r[k]);
                let side = io.side.map_or(0.0, |s| 0.5 * (s.0[k] + s.1[k]));
                self.follower.tick(self.listen.high(if side_level { side } else { own }, 0.004), up, down);
                for (j, x) in [own, side].into_iter().enumerate() {
                    if listens[j] && self.ears[j].tick(x, floor, 0.07, rate).is_some() {
                        self.start(j + 1, (k - at) as f64 * bps, v);
                    }
                }
            }
            let level = ((to_db(self.follower.0) - sense) / -sense).clamp(0.0, 1.0);
            self.level = level;
            // Where the sweeps stand at the end of this tick.
            let ahead = if self.fresh { 0.0 } else { (ROUND * rate) as f64 };
            let mut turns = [0f64; 2];
            for (k, t) in turns.iter_mut().enumerate() {
                let base = SWEEPS[k];
                let q = QUARTERS[v.pick(base).min(23)];
                let shift = v.nth(base, 4) as f64;
                let speed = v.nth(base, 1) as f64 * (3.0 * v[P::F_SPEED] as f64 * level as f64).exp2() / rate as f64;
                if q > 0.0 {
                    let beat = match by[k].checked_sub(1).and_then(|s| self.since[s.min(2)]) {
                        Some(since) => since,
                        None => ctx.beat + at as f64 * bps,
                    };
                    *t = (beat + (n as f64 + ahead) * bps) / q + shift;
                } else {
                    self.turns[k] += if hold { 0.0 } else { n as f64 * speed };
                    *t = self.turns[k] + ahead * speed + shift;
                }
                if hold {
                    *t = self.held[k];
                } else {
                    self.held[k] = *t;
                }
            }
            for s in self.since.iter_mut().flatten() {
                *s += n as f64 * bps;
            }
            let steps = (n * factor) as f32;
            let soften = if self.fresh { 1.0 } else { glide(ROUND, rate / n as f32) };
            let mut ways = [[[0f32; 8]; 2]; 2];
            let mut blends = [Blend::default(); 2];
            let mut fades = [0f32; 2];
            let mut spins = [[(1f32, 0f32); 2]; 2];
            for (j, unit) in self.units.iter_mut().enumerate() {
                let base = UNITS[j] as usize;
                let g = |k: usize| v[base + k];
                let (kind, stages) = (v.pick(base + 1).min(KINDS.len() - 1), (v[base + 2] as usize / 2 * 2).clamp(2, machine::MOST_STAGES));
                let mut wanted = v.on(base) as u8 as f32;
                let mut jump = self.fresh;
                if kind != unit.kind || stages != unit.stages {
                    if unit.on <= 0.0 || self.fresh {
                        unit.kind = kind;
                        unit.stages = stages;
                        unit.machines.iter_mut().for_each(Machine::clear);
                        unit.warm = 0.0;
                        jump = true;
                    } else {
                        wanted = 0.0;
                    }
                }
                let from = v.pick(base + 11);
                let place = (g(3) + v[P::HAND] + g(12) * level).clamp(0.0, 1.0);
                let spread = g(8);
                let wander = [v[P::S1_WANDER], v[P::S2_WANDER]];
                let curves = &mut self.curves;
                for side in 0..2 {
                    // Single voices are spread by half a round at most, several by their places.
                    let apart = if side == 1 && machine::voices(unit.kind) == 1 { 0.5 * spread as f64 } else { 0.0 };
                    let mut sweep = |shift: f64| match from {
                        0 => wave(&mut curves[0], turns[0] + apart + shift, wander[0]),
                        1 => wave(&mut curves[1], turns[1] + apart + shift, wander[1]),
                        2 => {
                            0.5 * (wave(&mut curves[0], turns[0] + apart + shift, wander[0])
                                + wave(&mut curves[1], turns[1] + apart + shift, wander[1]))
                        }
                        _ => -wave(&mut curves[0], turns[0] + apart + shift, wander[0]),
                    };
                    let own = turns[(from == 1) as usize];
                    unit.turns[side] = own + apart;
                    // Turned round, the endless machines fall instead of climbing.
                    let own = if machine::wraps(unit.kind) && v.on(base + 10) { -own } else { own };
                    let to = if unit.kind == LAMP {
                        // A small lamp lights up faster than it goes out, and light cells follow.
                        let light = sweep(0.0);
                        let lamp = &mut unit.lamp[side][0];
                        let time = if light > *lamp { 0.018 } else { 0.05 };
                        *lamp += (light - *lamp) * if jump { 1.0 } else { glide(time, rate / n as f32) };
                        let w = *lamp;
                        machine::aim(unit.kind, side, place, g(4), &mut |_| w, own, fast)
                    } else if unit.kind == CELLS {
                        let light = sweep(0.0);
                        for (cell, time) in unit.lamp[side].iter_mut().zip(CELL_TIMES) {
                            let time = if light > *cell { time } else { 2.0 * time };
                            *cell += (light - *cell) * if jump { 1.0 } else { glide(time, rate / n as f32) };
                        }
                        let cells = unit.lamp[side];
                        machine::aim(unit.kind, side, place, g(4), &mut |k| cells[k as usize & 3], own, fast)
                    } else {
                        machine::aim(unit.kind, side, place, g(4), &mut sweep, own, fast)
                    };
                    if machine::wraps(unit.kind) {
                        // The short way round.
                        let now = &mut unit.now[side][0];
                        *now += (to[0] - *now).round();
                    }
                    for ((now, to), way) in unit.now[side].iter_mut().zip(to).zip(&mut ways[j][side]) {
                        if jump {
                            *now = to;
                        }
                        *way = (to - *now) * soften / steps;
                    }
                    let t = unit.turns[side].rem_euclid(1.0) as f32 * std::f32::consts::TAU;
                    let t = if v.on(base + 10) { -t } else { t };
                    spins[j][side] = (t.cos(), t.sin());
                }
                let turned = v.on(base + 10) && !is_endless(unit.kind);
                let to = Blend::new(unit.kind, g(5), g(6), g(7), spread, g(9), turned, fast);
                if jump {
                    unit.blend = to;
                }
                blends[j] = unit.blend.toward(&to, steps);
                if self.fresh {
                    unit.on = wanted;
                }
                fades[j] = (wanted - unit.on).clamp(-0.0625, 0.0625) / steps;
                if wanted > 0.0 && unit.on <= QUIET {
                    unit.on = QUIET;
                    unit.warm += n as f32 / rate;
                    // The longest delay and what comes round again.
                    if unit.warm < if machine::is_phaser(unit.kind) { 0.01 } else { 0.06 } {
                        fades[j] = 0.0;
                    }
                }
            }
            let push_step = (v[P::PUSH] - self.push) / steps;
            self.fresh = false;

            for k in at..at + n {
                let mut x = [io.l[k], io.r[k]];
                let mut below = [0f32; 2];
                for (side, x) in x.iter_mut().enumerate() {
                    // What stays as it is takes the same way through the oversampling.
                    let l = &mut self.low[side];
                    l[0] += (*x - l[0]) * keep;
                    below[side] = if keep > 0.0 { l[0] } else { 0.0 };
                    *x -= below[side];
                }
                let mut many = self.over.up(x);
                let mut lows = self.under.up(below);
                for (x, low) in many[..factor].iter_mut().zip(&mut lows[..factor]) {
                    self.push += push_step;
                    if self.push > 1e-4 {
                        let up = 1.0 + 7.0 * self.push * self.push;
                        for x in x.iter_mut() {
                            *x = soft(*x * up) * 0.25 / soft(0.25 * up);
                        }
                    }
                    for (j, unit) in self.units.iter_mut().enumerate() {
                        unit.on += fades[j];
                        unit.blend.step(&blends[j]);
                        for side in 0..2 {
                            for (now, way) in unit.now[side].iter_mut().zip(&ways[j][side]) {
                                *now += way;
                            }
                        }
                    }
                    let [a, b] = &mut self.units;
                    let y = pass(a, b, *x, route, &spins);
                    *x = [y[0] + low[0], y[1] + low[1]];
                }
                let y = self.over.down(many);
                io.l[k] = y[0];
                io.r[k] = y[1];
            }
            for unit in &mut self.units {
                if unit.on < QUIET * 0.9 {
                    unit.on = 0.0;
                    unit.warm = 0.0;
                } else if unit.on > 0.999 {
                    unit.on = 1.0;
                }
            }
            at += n;
        }
        self.over.settle();
        self.under.settle();
        self.units.iter_mut().flat_map(|u| &mut u.machines).for_each(Machine::settle);
        self.tell(v, ctx, total);
    }
}

impl One {
    #[inline(always)]
    fn tick(&mut self, side: usize, x: f32, spin: (f32, f32)) -> f32 {
        if self.on <= 0.0 {
            return x;
        }
        let y = self.machines[side].tick(self.kind, side, self.stages, x, &self.now[side], &self.blend, spin);
        mix(x, y, self.on)
    }
}

/// One moment on the fast side.
#[inline(always)]
fn pass(a: &mut One, b: &mut One, x: [f32; 2], route: usize, spins: &[[(f32, f32); 2]; 2]) -> [f32; 2] {
    match route {
        0 => {
            let y = [a.tick(0, x[0], spins[0][0]), a.tick(1, x[1], spins[0][1])];
            [b.tick(0, y[0], spins[1][0]), b.tick(1, y[1], spins[1][1])]
        }
        1 => {
            // Side by side both are heard at half the level, unless one of them is off.
            let (p, q) = (a.on, b.on);
            let all = p + q;
            if all <= 0.0 {
                return x;
            }
            let mut y = [0f32; 2];
            for (side, y) in y.iter_mut().enumerate() {
                let u = a.tick(side, x[side], spins[0][side]);
                let w = b.tick(side, x[side], spins[1][side]);
                *y = (u * p + w * q) / all;
            }
            y
        }
        2 => [a.tick(0, x[0], spins[0][0]), b.tick(1, x[1], spins[1][1])],
        _ => {
            let (m, s) = (0.5 * (x[0] + x[1]), 0.5 * (x[0] - x[1]));
            let (m, s) = (a.tick(0, m, spins[0][0]), b.tick(1, s, spins[1][1]));
            [m + s, m - s]
        }
    }
}

impl Swirl {
    fn tell(&mut self, v: &Values, ctx: &Ctx, n: usize) {
        let mut all = [0f32; RING];
        for (j, unit) in self.units.iter().enumerate() {
            let turned = if v.on(UNITS[j] as usize + 10) { -1.0 } else { 1.0 };
            for side in 0..2 {
                all[18 * j + 8 * side..18 * j + 8 * side + 8].copy_from_slice(&unit.now[side]);
                all[18 * j + 16 + side] = (unit.turns[side].rem_euclid(1.0) * turned) as f32;
            }
        }
        for (k, x) in all.iter().enumerate() {
            ctx.probe(SHOW_MOVES + k, *x);
        }
        for k in 0..2 {
            ctx.probe(SHOW_PHASE + k, self.held[k].rem_euclid(1.0) as f32);
        }
        self.hit *= 1.0 - (n as f32 * 9.0 / self.rate).min(1.0);
        ctx.probe(SHOW_LEVEL, self.level);
        ctx.probe(SHOW_HIT, self.hit);
        ctx.probe(SHOW_RATE, self.rate * self.over.factor as f32);
        self.ring_time += n as f32 / self.rate;
        if self.ring_time >= RING_TIME {
            self.ring_time = (self.ring_time - RING_TIME).min(RING_TIME);
            self.ring = (self.ring + 1) % RINGS;
            for (k, x) in all.iter().enumerate() {
                ctx.probe(SHOW_RINGS + self.ring * RING + k, *x);
            }
            ctx.probe(SHOW_NEWEST, self.ring as f32);
        }
        ctx.probe(SHOW_BETWEEN, self.ring_time / RING_TIME);
    }
}

//! Palmwright: hand percussion from many places. Eight instruments with five strokes each, and
//! a groove player that knows how they are played together.

mod face;
pub mod grooves;
pub mod hands;
mod sounds;
mod world;

use crate::parts::bus::Bus;
use crate::parts::clock::{Clock, RUN, Sent};
use crate::parts::dice;
use grooves::{LANES, LEAD, LEN, SIZE, STEPS, TABLES, UNIT};
use hands::{Hand, NAMES, STROKES, Set};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::{db, glide, mix, pan};

pub const SPEEDS: &[&str] = &["Half", "Normal", "Double"];
pub const TURNS: &[&str] = &["Never", "Every 2nd", "Every 4th", "Every 8th"];
pub const CLAVES: &[&str] = &["Off", "Son 3-2", "Son 2-3", "Rumba 3-2", "Rumba 2-3", "Bossa", "Long bell", "Every beat"];
/// Steps in a beat, and the strokes.
const CLAVE: [(f64, &str); 8] = [
    (2.0, "."),
    (2.0, "x..x..x...x.x..."),
    (2.0, "..x.x...x..x..x."),
    (2.0, "x..x...x..x.x..."),
    (2.0, "..x.x...x..x...x"),
    (2.0, "x..x..x...x..x.."),
    (3.0, "x.x.xx.x.x.x"),
    (1.0, "x"),
];

params! { P {
    "Groove" {
        RUNS = Def::pick("runs", "Play", RUN, 1),
        SPEED = Def::pick("speed", "Speed", SPEEDS, 1),
        TURN = Def::pick("turn", "Change", TURNS, 2),
        SWING = Def::num("swing", "Swing", 0.5, 0.75, 0.5, Unit::Percent),
        HUMAN = Def::pct("human", "Loose timing", 0.3),
        FORCE = Def::pct("force", "Strong and soft", 0.6),
        GHOST = Def::pct("ghost", "Little strokes", 0.15),
        CLAVE_KIND = Def::pick("clave_kind", "Clave", CLAVES, 0),
        CLAVE_LEVEL = Def::db("clave_level", "Clave level", -36.0, 6.0, -10.0),
        SENDS = Def::switch("sends", "Send the notes", false)
    }
    "Hands" {
        HANDS = Def::pct("hands", "Never the same", 0.5),
        TENSION = Def::pct("tension", "Tension", 0.35),
        TOUCH = Def::pct("touch", "Touch", 0.7),
        TUNE_ALL = Def::semi("tune_all", "Tuning of all", -12.0, 12.0, 0.0),
        RING_ALL = Def::both("ring_all", "Ring of all", 0.0),
        WIDE = Def::pct("wide", "Width", 0.8),
        PRESS = Def::pct("press", "Press together", 0.15),
        HEAT = Def::pct("heat", "Heat", 0.25),
        LEVEL = Def::db("level", "Output", -24.0, 24.0, 0.0)
    }
} }

/// What can be set for each instrument.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum K {
    KIND,
    TUNE,
    RING,
    TONE,
    EXTRA,
    HAND,
    GAIN,
    SIDE,
    MUTE,
    SOLO,
}
pub const KNOBS: usize = 10;

macro_rules! place {
    ($id:literal, $name:literal, $kind:expr, $gain:expr, $side:expr) => {
        [
            Def::pick(concat!($id, "_kind"), "Instrument", NAMES, $kind).on_page($name),
            Def::semi(concat!($id, "_tune"), "Tuning", -24.0, 24.0, 0.0).on_page($name),
            Def::pct(concat!($id, "_ring"), "Ring", 0.5).on_page($name),
            Def::pct(concat!($id, "_tone"), "Tone", 0.5).on_page($name),
            Def::pct(concat!($id, "_extra"), "Air and seeds", 0.5).on_page($name),
            Def::pct(concat!($id, "_hand"), "Hand", 0.5).on_page($name),
            Def::db(concat!($id, "_gain"), "Level", -36.0, 12.0, $gain).on_page($name),
            Def::both(concat!($id, "_side"), "Left or right", $side).on_page($name),
            Def::switch(concat!($id, "_mute"), "Mute", false).on_page($name),
            Def::switch(concat!($id, "_solo"), "Solo", false).on_page($name),
        ]
    };
}
const PLACE_DEFS: [[Def; KNOBS]; LANES] = [
    place!("a", "First", 0, 0.0, -0.1),
    place!("b", "Second", 0, -1.0, 0.3),
    place!("c", "Third", 1, -3.0, -0.4),
    place!("d", "Fourth", 5, -1.0, 0.0),
    place!("e", "Fifth", 12, -8.0, 0.5),
    place!("f", "Sixth", 10, -10.0, -0.6),
    place!("g", "Seventh", 16, -8.0, 0.65),
    place!("h", "Eighth", 15, -10.0, -0.75),
];

pub const OWN: usize = DEFS.len();
const TOTAL: usize = OWN + LANES * KNOBS;
const fn join() -> [Def; TOTAL] {
    let mut out = [DEFS[0]; TOTAL];
    let mut i = 0;
    while i < TOTAL {
        out[i] = if i < OWN { DEFS[i] } else { PLACE_DEFS[(i - OWN) / KNOBS][(i - OWN) % KNOBS] };
        i += 1;
    }
    out
}
pub const ALL_DEFS: &[Def] = &join();

/// Number of a setting of an instrument.
pub const fn place(p: usize, k: K) -> usize {
    OWN + p * KNOBS + k as usize
}

pub const SPEC: Spec = Spec {
    name: "Palmwright",
    id: "palmwright",
    tagline: "Hand percussion from many places, and the grooves that belong to it",
    size: (1120.0, 690.0),
    theme: Theme::new(0xd99a2b, 0xf6e7c4, 0x2a1712, 0xb3261e)
        .second(0x17594a)
        .dim(0x7a5a30)
        .line(0x2a1712)
        .glass(0xfbf1d8)
        .knob(Knob::Dot, 0xfbf1d8)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Poster)
        .round(0.0),
    defs: ALL_DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Palms::new(rate, shared)),
    face: face::draw,
    sends: true,
    ..Spec::BASE
};

/// The instrument and the stroke that a key plays. The forty keys from C1 on repeat.
pub fn at_key(key: u8) -> (usize, usize) {
    let k = (key as i32 - 36).rem_euclid((LANES * STROKES) as i32) as usize;
    (k / STROKES, k % STROKES)
}

pub fn key_of(lane: usize, stroke: usize) -> u8 {
    (36 + lane * STROKES + stroke) as u8
}

/// A stroke that waits for its moment.
#[derive(Clone, Copy)]
struct Due {
    lane: usize,
    stroke: usize,
    vel: f32,
    wait: f32,
    /// Samples that its note lasts when it is sent out, 0 if it is not.
    send: i64,
}

const EMPTY: Due = Due { lane: usize::MAX, stroke: 0, vel: 0.0, wait: 0.0, send: 0 };
/// The clave has a place of its own behind the eight.
const CLICK: usize = LANES;

struct Palms {
    rate: f32,
    hands: Vec<Hand>,
    due: [Due; 64],
    clock: Clock,
    sent: Sent,
    tables: [Vec<f32>; 2],
    seen: u32,
    change: bool,
    flash: [f32; LANES + 1],
    last: [usize; LANES + 1],
    /// Loudness of the two sides, which follows its knob in a few milliseconds.
    gain: [(f32, f32); LANES + 1],
    fresh: bool,
    bus: Bus,
}

impl Palms {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let first = grooves::first();
        Self {
            rate,
            hands: (0..=LANES).map(|k| Hand::new(rate, 300 + 7 * k as u32)).collect(),
            due: [EMPTY; 64],
            clock: Clock::default(),
            sent: Sent::default(),
            tables: [first.clone(), first],
            seen: u32::MAX,
            change: false,
            flash: [0.0; LANES + 1],
            last: [0; LANES + 1],
            gain: [(0.0, 0.0); LANES + 1],
            fresh: true,
            bus: Bus::default(),
        }
    }

    fn plan(&mut self, lane: usize, stroke: usize, vel: f32, wait: f32, send: i64) {
        if let Some(d) = self.due.iter_mut().find(|d| d.lane == usize::MAX) {
            *d = Due { lane, stroke, vel, wait, send };
        }
    }

    /// Plans everything that begins within the next samples.
    fn groove(&mut self, v: &Values, ctx: &mut Ctx, n: usize) {
        let Some((from, to, jump)) = self.clock.turn(ctx, v.pick(P::RUNS), n) else {
            ctx.probe(16, -1.0);
            return;
        };
        if jump {
            self.sent.all_off(ctx);
        }
        let per = ctx.beats_per_sample().max(1e-9);
        let speed = [0.5, 1.0, 2.0][v.pick(P::SPEED).min(2)];
        let human = v[P::HUMAN];
        let (clave, line) = CLAVE[v.pick(P::CLAVE_KIND).min(CLAVE.len() - 1)];
        let mut s = (from * clave).ceil();
        while s < to * clave {
            if s >= 0.0 && line.as_bytes()[(s as u64 % line.len() as u64) as usize] == b'x' {
                self.plan(CLICK, 0, 0.8, ((s / clave - from) / per) as f32, 0);
            }
            s += 1.0;
        }
        let unit = (self.tables[0][UNIT] as f64).max(1.0);
        let len = (self.tables[0][LEN] as usize).clamp(1, STEPS);
        let swing = if unit as usize % 2 == 0 { (v[P::SWING] as f64 - 0.5) * 2.0 } else { 0.0 };
        // Steps that are played late for their swing are planned when their straight place comes.
        let grid = unit * speed;
        let mut s = (from * grid).ceil();
        while s < to * grid {
            if s < 0.0 {
                s += 1.0;
                continue;
            }
            let whole = s as u64;
            let (round, at) = (whole / len as u64, (whole % len as u64) as usize);
            let every = [u64::MAX, 2, 4, 8][v.pick(P::TURN).min(3)];
            let part = (self.change || (every != u64::MAX && round % every == every - 1)) as usize;
            let late = if whole % 2 == 1 { swing / grid } else { 0.0 };
            let base = ((s / grid + late - from) / per) as f32;
            ctx.probe(16, at as f32);
            ctx.probe(17, part as f32);
            for lane in 0..LANES {
                let chance = |k: u32| dice(whole as u32, lane as u32, k);
                let mut hit = grooves::read(self.tables[part][lane * STEPS + at]);
                if hit.is_none() && lane == LEAD && chance(1) < v[P::GHOST] * 0.6 {
                    hit = Some((4, 0));
                }
                let Some((stroke, strength)) = hit else {
                    continue;
                };
                let force = v[P::FORCE];
                let beat = if at as f64 % unit == 0.0 { 0.06 } else { 0.0 };
                let vel = 0.72 + force * ([-0.34, 0.0, 0.24][strength] + beat + 0.10 * (chance(2) - 0.5));
                // Hands are late as often as they are early, and that needs a little time ahead.
                let wild = (chance(3) + chance(4) + chance(5)) / 3.0;
                let wait = base + human * wild * 0.022 * self.rate;
                // Its note goes out when the stroke is played, which may be some slices later.
                let send = if v.on(P::SENDS) { ((0.4 / grid / per) as i64).max(1) } else { 0 };
                self.plan(lane, stroke, vel.clamp(0.05, 1.0), wait, send);
            }
            s += 1.0;
        }
    }
}

impl Engine for Palms {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key: 35, .. } => self.change = true,
            Event::Off { key: 35, .. } => self.change = false,
            Event::On { key, vel, .. } => {
                let (lane, stroke) = at_key(key);
                self.plan(lane, stroke, mix(0.8, vel, v[P::TOUCH]).max(0.03), 0.0, 0);
            }
            Event::Panic => {
                self.hands.iter_mut().for_each(Hand::stop);
                self.due = [EMPTY; 64];
                self.sent.all_off(ctx);
                self.change = false;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let seen = ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed);
        if seen != self.seen {
            let [a, b] = &mut self.tables;
            if ctx.shared.copy(TABLES[0], a) && ctx.shared.copy(TABLES[1], b) {
                self.seen = seen;
            }
            a.resize(SIZE, 0.0);
            b.resize(SIZE, 0.0);
        }
        self.sent.pass(ctx, n);
        self.groove(v, ctx, n);

        let any_solo = (0..LANES).any(|p| v.on(place(p, K::SOLO)));
        let tension = v[P::TENSION];
        let human = v[P::HANDS];
        let smooth = glide(0.004, rate / n as f32);
        for p in 0..=LANES {
            let k = |k: K| v[place(p, k)];
            let set = if p == CLICK {
                Set { kind: hands::CLAVES as usize, tune: 2.0, ring: 0.5, tone: 0.5, extra: 0.5, hand: 0.5 }
            } else {
                Set {
                    kind: k(K::KIND) as usize,
                    tune: k(K::TUNE) + v[P::TUNE_ALL],
                    ring: (k(K::RING) + 0.5 * v[P::RING_ALL]).clamp(0.0, 1.0),
                    tone: k(K::TONE),
                    extra: k(K::EXTRA),
                    hand: k(K::HAND),
                }
            };
            self.hands[p].shape(&set);
            let mut from = 0;
            let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
            // Strokes begin where they belong, not at the edge of a slice.
            loop {
                let next = self
                    .due
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.lane == p && d.wait < n as f32)
                    .min_by(|a, b| a.1.wait.total_cmp(&b.1.wait))
                    .map(|(i, _)| i);
                let Some(i) = next else {
                    break;
                };
                let d = std::mem::replace(&mut self.due[i], EMPTY);
                let at = (d.wait.max(0.0) as usize).clamp(from, n - 1);
                if at > from {
                    self.hands[p].process(&mut l[from..at], &mut r[from..at], tension);
                }
                from = at;
                self.hands[p].strike(d.stroke, d.vel, human);
                if d.send > 0 {
                    self.sent.on(ctx, key_of(p, d.stroke), d.vel, at, d.send);
                }
                self.flash[p] = d.vel;
                self.last[p] = d.stroke;
            }
            self.hands[p].process(&mut l[from..n], &mut r[from..n], tension);
            let (gain, side) = if p == CLICK {
                (db(v[P::CLAVE_LEVEL]), 0.15)
            } else {
                (if k(K::MUTE) > 0.5 || (any_solo && k(K::SOLO) < 0.5) { 0.0 } else { db(k(K::GAIN)) }, k(K::SIDE))
            };
            let (gl, gr) = pan(side * v[P::WIDE]);
            let to = (gl * gain, gr * gain);
            let (mut a, mut b) = if self.fresh { to } else { self.gain[p] };
            for t in 0..n {
                a += (to.0 - a) * smooth / n as f32;
                b += (to.1 - b) * smooth / n as f32;
                io.l[t] += l[t] * a;
                io.r[t] += r[t] * b;
            }
            self.gain[p] = (a, b);
            self.flash[p] *= (-7.0 * n as f32 / rate).exp();
            if p < LANES {
                ctx.probe(p, self.flash[p]);
                ctx.probe(8 + p, self.last[p] as f32);
                ctx.probe(20 + p, self.hands[p].swing());
            }
        }
        self.fresh = false;
        self.due.iter_mut().filter(|d| d.lane != usize::MAX).for_each(|d| d.wait -= n as f32);
        self.bus.process(io.l, io.r, v[P::PRESS], v[P::HEAT], v[P::LEVEL], rate);
    }
}

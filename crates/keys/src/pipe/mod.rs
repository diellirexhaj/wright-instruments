//! Pipewright: a church organ with three manuals and pedals. Every pipe stands somewhere, takes
//! wind from the chest of its division and speaks in its own time.

mod face;
pub mod ranks;
pub mod sounds;
#[cfg(test)]
mod tests;
mod trims;

use crate::parts::Thumps;
use ranks::{Kind, LOWEST, NOTHING, RANKS, REGIONS, SIZE, TONES, Waves, row, waves};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::shelf::Shelf;
use wright_dsp::space::{Room, Space};
use wright_dsp::{Pole, Rng, corner, db, mix, span};

pub const DIVISIONS: [&str; 4] = ["Great", "Swell", "Choir", "Pedal"];
/// Places for stops in each division.
pub const PLACES: usize = 14;
pub const STOPS: usize = 4 * PLACES;
/// What stands in the places when nobody has changed them, as numbers of [`RANKS`].
pub const USUAL: [u8; STOPS] = [
    1, 3, 4, 20, 22, 38, 7, 27, 12, 13, 50, 54, 62, 66, //
    18, 15, 21, 39, 43, 8, 29, 32, 53, 64, 67, 70, 74, 77, //
    19, 6, 41, 44, 28, 30, 31, 33, 34, 51, 72, 73, 71, 80, //
    16, 2, 17, 37, 6, 24, 46, 9, 10, 58, 61, 63, 66, 77,
];
pub const PLAYS: &[&str] = &["Great", "Swell", "Choir", "MIDI channels"];
pub const SPACES: &[&str] =
    &["None", "House chapel", "Village church", "Town church", "Abbey", "Cathedral", "Concert hall", "Crypt", "Stairs without end"];
pub const CASES: &[&str] = &["Side by side", "From the middle", "Low to high", "High to low", "All in one place"];
pub const MEMORIES: usize = 128;
/// Couplers and tremulants that a memory keeps besides the stops.
pub const EXTRAS: usize = 15;
pub const MEMORY: usize = STOPS + EXTRAS;

const fn stop(id: &'static str, name: &'static str) -> Def {
    Def::switch(id, name, false)
}

params! { P {
    "Great" {
        G1 = Def::switch("great1", "Great 1", false), G2 = Def::switch("great2", "Great 2", true), G3 = stop("great3", "Great 3"), G4 = stop("great4", "Great 4"), G5 = stop("great5", "Great 5"), G6 = stop("great6", "Great 6"), G7 = stop("great7", "Great 7"),
        G8 = stop("great8", "Great 8"), G9 = stop("great9", "Great 9"), G10 = stop("great10", "Great 10"), G11 = stop("great11", "Great 11"), G12 = stop("great12", "Great 12"), G13 = stop("great13", "Great 13"), G14 = stop("great14", "Great 14")
    }
    "Swell" {
        S1 = stop("swell1", "Swell 1"), S2 = stop("swell2", "Swell 2"), S3 = Def::switch("swell3", "Swell 3", true), S4 = stop("swell4", "Swell 4"), S5 = stop("swell5", "Swell 5"), S6 = stop("swell6", "Swell 6"), S7 = stop("swell7", "Swell 7"),
        S8 = stop("swell8", "Swell 8"), S9 = stop("swell9", "Swell 9"), S10 = stop("swell10", "Swell 10"), S11 = stop("swell11", "Swell 11"), S12 = stop("swell12", "Swell 12"), S13 = stop("swell13", "Swell 13"), S14 = stop("swell14", "Swell 14")
    }
    "Choir" {
        C1 = Def::switch("choir1", "Choir 1", true), C2 = stop("choir2", "Choir 2"), C3 = stop("choir3", "Choir 3"), C4 = stop("choir4", "Choir 4"), C5 = stop("choir5", "Choir 5"), C6 = stop("choir6", "Choir 6"), C7 = stop("choir7", "Choir 7"),
        C8 = stop("choir8", "Choir 8"), C9 = stop("choir9", "Choir 9"), C10 = stop("choir10", "Choir 10"), C11 = stop("choir11", "Choir 11"), C12 = stop("choir12", "Choir 12"), C13 = stop("choir13", "Choir 13"), C14 = stop("choir14", "Choir 14")
    }
    "Pedal" {
        P1 = stop("pedal1", "Pedal 1"), P2 = stop("pedal2", "Pedal 2"), P3 = Def::switch("pedal3", "Pedal 3", true), P4 = stop("pedal4", "Pedal 4"), P5 = stop("pedal5", "Pedal 5"), P6 = stop("pedal6", "Pedal 6"), P7 = stop("pedal7", "Pedal 7"),
        P8 = stop("pedal8", "Pedal 8"), P9 = stop("pedal9", "Pedal 9"), P10 = stop("pedal10", "Pedal 10"), P11 = stop("pedal11", "Pedal 11"), P12 = stop("pedal12", "Pedal 12"), P13 = stop("pedal13", "Pedal 13"), P14 = stop("pedal14", "Pedal 14")
    }
    "Couplers" {
        S_G = stop("s_g", "Swell to Great"), C_G = stop("c_g", "Choir to Great"), C_S = stop("c_s", "Choir to Swell"), G_P = stop("g_p", "Great to Pedal"), S_P = stop("s_p", "Swell to Pedal"), C_P = stop("c_p", "Choir to Pedal"),
        S_G16 = stop("s_g16", "Swell to Great 16"), S_G4 = stop("s_g4", "Swell to Great 4"), S_S16 = stop("s_s16", "Swell 16"), S_S4 = stop("s_s4", "Swell 4"),
        SOLO = stop("solo", "Highest note on Swell"), DEEP = stop("deep", "Lowest note on Pedal"),
        TREM_G = stop("trem_g", "Great tremulant"), TREM_S = stop("trem_s", "Swell tremulant"), TREM_C = stop("trem_c", "Choir tremulant")
    }
    "Playing" {
        PLAY = Def::pick("play", "Keyboard plays", PLAYS, 0),
        FEET_BELOW = Def::whole("feet_below", "Pedal below", 0.0, 72.0, 0.0),
        FEET_UP = Def::whole("feet_up", "Pedal octave", -2.0, 2.0, 0.0),
        MEMORY_NOW = Def::whole("memory", "Memory", 0.0, MEMORIES as f32, 0.0),
        CRESC = Def::pct("cresc", "Crescendo", 0.0),
        TUTTI = stop("tutti", "Tutti"),
        BOX_S = Def::pct("box_s", "Swell box", 1.0),
        BOX_C = Def::pct("box_c", "Choir box", 1.0),
        BOX_THICK = Def::pct("box_thick", "Shutters", 0.6)
    }
    "Wind" {
        WIND = Def::num("wind", "Pressure", 0.7, 1.3, 1.0, Unit::Percent),
        SAG = Def::pct("sag", "Sagging", 0.25),
        SWAY = Def::pct("sway", "Bellows", 0.3),
        TREM_SPEED = Def::hz("trem_speed", "Trem speed", 2.0, 9.0, 5.6),
        TREM_DEEP = Def::pct("trem_deep", "Trem depth", 0.4),
        TREM_SHAPE = Def::pct("trem_shape", "Trem shape", 0.3)
    }
    "Voicing" {
        CHIFF = Def::num("chiff", "Chiff", 0.0, 3.0, 1.0, Unit::Percent),
        BREATH = Def::num("breath", "Breath", 0.0, 3.0, 1.0, Unit::Percent),
        EDGE = Def::both("edge", "Edge", 0.0),
        SPEAK = Def::num("speak", "Speech", 0.3, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        OFF_TUNE = Def::pct("off_tune", "Untuned", 0.2),
        WARM = Def::num("warm", "Temperature", 0.0, 35.0, 18.0, Unit::None),
        TRACKER = Def::pct("tracker", "Key noise", 0.2),
        BLOWER = Def::pct("blower", "Blower", 0.12)
    }
    "Church" {
        SPACE = Def::pick("space", "Church", SPACES, 3),
        SPACE_MIX = Def::pct("space_mix", "Church sound", 0.45),
        SPACE_TIME = Def::num("space_time", "Decay", 0.3, 3.0, 1.0, Unit::Percent).curved(Curve::Log),
        SPACE_TONE = Def::pct("space_tone", "Stone or wood", 0.55),
        FAR = Def::pct("far", "Seat", 0.3),
        CASE = Def::pick("case", "Pipes stand", CASES, 0),
        SPREAD = Def::pct("spread", "Width", 0.7),
        G_LEVEL = Def::db("g_level", "Great", -18.0, 6.0, 0.0), S_LEVEL = Def::db("s_level", "Swell", -18.0, 6.0, 0.0), C_LEVEL = Def::db("c_level", "Choir", -18.0, 6.0, 0.0), P_LEVEL = Def::db("p_level", "Pedal", -18.0, 6.0, 0.0),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

/// Tables with one value for each place: which rank stands there, then how it is voiced.
pub const PLACED: &str = "stops";
pub const VOICED: [(&str, &str, f32, f32); 6] = [
    ("stop level", "Level", -12.0, 12.0),
    ("stop edge", "Edge", -1.0, 1.0),
    ("stop chiff", "Chiff", -1.0, 1.0),
    ("stop speech", "Speech", -1.0, 1.0),
    ("stop tune", "Tuning", -30.0, 30.0),
    ("stop side", "Side", -1.0, 1.0),
];
/// Voicing of single pipes: a table with 61 values for each place, called "pipe level 0" and so on.
pub const SINGLE: [(&str, &str, f32, f32); 3] =
    [("pipe level", "Pipe level", -12.0, 12.0), ("pipe edge", "Pipe edge", -1.0, 1.0), ("pipe tune", "Pipe tuning", -50.0, 50.0)];
/// All memories one after the other, each with its stops and extras. 0 of the parameter is the hand.
pub const MEMORIES_AT: &str = "memories";
/// Keys of a manual, C2 to C7.
pub const KEYS: usize = 61;
pub const LOW_KEY: i32 = 36;

pub fn usual() -> Vec<f32> {
    USUAL.iter().map(|x| *x as f32).collect()
}

pub const SPEC: Spec = Spec {
    name: "Pipewright",
    id: "pipewright",
    tagline: "A church organ whose every pipe takes wind, speaks and stands somewhere",
    size: (1240.0, 716.0),
    theme: Theme::new(0x15161d, 0x1f212b, 0xefe7d2, 0xd8b45a)
        .second(0x7f93c9)
        .glass(0x0b0c11)
        .knob(Knob::Wood, 0x4a3524)
        .surface(Surface::Sheen)
        .faces(Face::Serif, Face::Serif)
        .round(2.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Church::new(rate, shared)),
    face: face::draw,
    swell: false,
    channels: true,
    ..Spec::BASE
};

/// Probes: loudness of the 61 pipes in the front, wind of the divisions, which stops sound, the
/// opening of the boxes.
pub const FRONT: usize = 0;
pub const WIND_AT: usize = 64;
pub const DRAWN: usize = 72;
pub const BOXES: usize = 130;

const PIPES: usize = 1400;
/// Below this a pipe counts as silent.
const QUIET: f32 = 2e-4;

#[derive(Clone, Copy, Default)]
struct Pipe {
    on: bool,
    /// The pallet has closed.
    off: bool,
    stop: u8,
    key: u8,
    tone: u8,
    region: u8,
    reed: bool,
    /// A whole turn is the whole range of the number, so that it wraps by itself.
    phase: u32,
    step: f32,
    body: f32,
    edge: f32,
    /// How quickly body and edge come, and how quickly they go, per sample.
    rise: (f32, f32),
    fall: f32,
    /// Loudness, and how much of it is edge.
    level: f32,
    bright: f32,
    left: f32,
    right: f32,
    chiff: f32,
    chiff_fall: f32,
    y1: f32,
    y2: f32,
    turn: f32,
    air: f32,
}

#[derive(Clone, Copy)]
struct Chest {
    /// Pressure against the wanted one, and how fast it moves.
    p: f32,
    v: f32,
    use_now: f32,
    breath: f32,
    air: [Pole; 2],
    shutter: [Pole; 2],
    open: f32,
}

struct Church {
    rate: f32,
    pipes: Vec<Pipe>,
    live: usize,
    /// Keys that are held on each manual and the pedal, a bit for each.
    down: [u128; 4],
    held: u128,
    ped: bool,
    want: [u128; 4],
    sounding: [u128; STOPS],
    dirty: bool,
    drawn: [bool; STOPS],
    extras: [bool; EXTRAS],
    placed: [u8; STOPS],
    voiced: [[f32; STOPS]; VOICED.len()],
    memories: Box<[f32; MEMORIES * MEMORY]>,
    spare: Box<[f32; MEMORIES * MEMORY]>,
    names: Vec<[String; SINGLE.len()]>,
    single: Box<[[[f32; KEYS]; SINGLE.len()]; STOPS]>,
    /// Stops from the quietest to the loudest, for the crescendo pedal.
    order: [u8; STOPS],
    seen: u32,
    chests: [Chest; 4],
    tables: Shelf<Waves>,
    /// The tones of the pipes that sounded in the last slice.
    heard: u64,
    wave: f32,
    rng: Rng,
    thumps: Thumps,
    space: Space,
    far: [Pole; 2],
    rumble: [Pole; 2],
    foot: f32,
    bend: f32,
    tuning: [f32; 3],
    told: u32,
}

/// Position of a pipe between the towers, from -1 to 1.
pub fn side(case: usize, key: usize, division: usize) -> f32 {
    let t = key as f32 / 60.0;
    let at = match case {
        // C on the left, C sharp on the right, the small ones in the middle.
        0 => (if key % 2 == 0 { -1.0 } else { 1.0 }) * (1.0 - 0.85 * t),
        1 => (if key % 2 == 0 { -1.0 } else { 1.0 }) * (0.1 + 0.9 * t),
        2 => 2.0 * t - 1.0,
        3 => 1.0 - 2.0 * t,
        _ => 0.0,
    };
    let (middle, reach) = [(0.0, 0.75), (0.25, 0.45), (-0.25, 0.45), (0.0, 1.0)][division];
    middle + reach * at
}

/// How loud a stop is meant to be, which orders the crescendo.
fn weight(rank: usize) -> f32 {
    let r = &RANKS[rank];
    let t = &TONES[r.tone as usize];
    r.level
        + match t.kind {
            Kind::Reed => 9.0,
            Kind::Principal => 4.0,
            Kind::Flute => 0.0,
            Kind::String => 1.0,
        }
        + 2.5 * (r.rows.len() as f32 - 1.0)
        + if r.rows[0] < 0.0 { 1.5 } else { 0.0 }
        + if r.cents != 0.0 { 30.0 } else { 0.0 }
}

impl Church {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let chest = Chest { p: 1.0, v: 0.0, use_now: 0.0, breath: 0.0, air: Default::default(), shutter: Default::default(), open: 1.0 };
        let mut c = Self {
            rate,
            pipes: vec![Pipe::default(); PIPES],
            live: 0,
            down: [0; 4],
            held: 0,
            ped: false,
            want: [0; 4],
            sounding: [0; STOPS],
            dirty: true,
            drawn: [false; STOPS],
            extras: [false; EXTRAS],
            placed: USUAL,
            voiced: [[0.0; STOPS]; VOICED.len()],
            memories: Box::new([0.0; MEMORIES * MEMORY]),
            spare: Box::new([0.0; MEMORIES * MEMORY]),
            names: (0..STOPS).map(|k| SINGLE.map(|s| format!("{} {k}", s.0))).collect(),
            single: Box::new([[[0.0; KEYS]; SINGLE.len()]; STOPS]),
            order: [0; STOPS],
            seen: u32::MAX,
            chests: [chest; 4],
            tables: Shelf::new(TONES.len(), waves),
            heard: 0,
            wave: 0.0,
            rng: Rng::new(77),
            thumps: Thumps::new(rate),
            space: Space::new(rate),
            far: Default::default(),
            rumble: Default::default(),
            foot: 1.0,
            bend: 0.0,
            tuning: [0.0; 3],
            told: 0,
        };
        c.sort();
        c
    }

    fn sort(&mut self) {
        for (k, o) in self.order.iter_mut().enumerate() {
            *o = k as u8;
        }
        let placed = self.placed;
        // Sorting in place needs no memory.
        self.order.sort_unstable_by(|a, b| weight(placed[*a as usize] as usize).total_cmp(&weight(placed[*b as usize] as usize)));
    }

    fn read_tables(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        let mut places = [0f32; STOPS];
        for (p, u) in places.iter_mut().zip(USUAL) {
            *p = u as f32;
        }
        let mut voiced = [[0f32; STOPS]; VOICED.len()];
        let mut fine = ctx.shared.copy(PLACED, &mut places);
        for (table, (name, ..)) in voiced.iter_mut().zip(VOICED) {
            fine &= ctx.shared.copy(name, table);
        }
        self.spare.fill(0.0);
        fine &= ctx.shared.copy(MEMORIES_AT, &mut self.spare[..]);
        let mut single = [[0f32; KEYS]; SINGLE.len()];
        for stop in 0..STOPS {
            for (table, name) in single.iter_mut().zip(&self.names[stop]) {
                table.fill(0.0);
                fine &= ctx.shared.copy(name, table);
            }
            if !fine {
                // Somebody else is writing; the next block tries again.
                return;
            }
            // Pipes that sound follow the hand of the voicer at once.
            let was = &self.single[stop];
            for p in self.pipes[..self.live].iter_mut().filter(|p| p.stop as usize == stop) {
                let k = (p.key as i32 - LOW_KEY).clamp(0, KEYS as i32 - 1) as usize;
                let by = |t: usize, all: usize| single[t][k] - was[t][k] + voiced[all][stop] - self.voiced[all][stop];
                let (loud, sharp, up) = (by(0, 0), by(1, 1), by(2, 4));
                if loud != 0.0 || sharp != 0.0 || up != 0.0 {
                    p.level *= db(loud);
                    p.bright *= 2.2f32.powf(1.3 * sharp);
                    p.step *= (up / 1200.0).exp2();
                }
            }
            self.single[stop] = single;
            for (new, old) in voiced.iter().zip(&mut self.voiced) {
                old[stop] = new[stop];
            }
        }
        self.seen = changed;
        std::mem::swap(&mut self.memories, &mut self.spare);
        for k in 0..STOPS {
            let new = (places[k].max(0.0) as usize).min(RANKS.len() - 1) as u8;
            if new != self.placed[k] {
                // Another rank stands here now: the old pipes fall silent.
                self.quiet(k, u128::MAX);
                self.sounding[k] = 0;
                self.placed[k] = new;
            }
        }
        self.sort();
        self.dirty = true;
    }

    /// Closes the pallets of a stop for all keys in the set.
    fn quiet(&mut self, stop: usize, keys: u128) {
        for p in &mut self.pipes[..self.live] {
            if p.on && !p.off && p.stop as usize == stop && keys >> p.key & 1 == 1 {
                p.off = true;
            }
        }
    }

    /// Which stops are drawn now, by hand, by a memory, by the crescendo or by the tutti.
    fn registration(&mut self, v: &Values) {
        let memory = (v[P::MEMORY_NOW] as usize).min(MEMORIES);
        let mut drawn = [false; STOPS];
        let mut extras = [false; EXTRAS];
        if memory == 0 {
            for (k, d) in drawn.iter_mut().enumerate() {
                *d = v.nth(P::G1, k) > 0.5;
            }
            for (k, d) in extras.iter_mut().enumerate() {
                *d = v.nth(P::S_G, k) > 0.5;
            }
        } else {
            let from = &self.memories[(memory - 1) * MEMORY..memory * MEMORY];
            for (d, x) in drawn.iter_mut().chain(&mut extras).zip(from) {
                *d = *x > 0.5;
            }
        }
        let more = (v[P::CRESC] * STOPS as f32 * 0.93).round() as usize;
        for k in &self.order[..more.min(STOPS)] {
            drawn[*k as usize] = true;
        }
        if v[P::CRESC] > 0.55 || v.on(P::TUTTI) {
            for k in [0, 1, 3] {
                extras[k] = true;
            }
        }
        if v.on(P::TUTTI) {
            for (k, d) in drawn.iter_mut().enumerate() {
                let r = &RANKS[self.placed[k] as usize];
                *d |= r.cents == 0.0 && r.tone != 22;
            }
        }
        if drawn != self.drawn || extras != self.extras {
            self.drawn = drawn;
            self.extras = extras;
            self.dirty = true;
        }
    }

    /// Asks for the waves of the stops that are drawn and of the pipes that sound.
    fn fetch(&mut self) -> bool {
        let drawn = self.drawn.iter().zip(&self.placed).filter(|(d, _)| **d);
        self.tables.need(drawn.fold(self.heard, |all, (_, rank)| all | 1 << RANKS[*rank as usize].tone))
    }

    /// Finds out which keys sound in each division, after all couplers.
    fn couple(&mut self) {
        let [great, swell, choir, pedal] = self.down;
        let e = &self.extras;
        let on = |k: usize, keys: u128| if e[k] { keys } else { 0 };
        let mut to = [great, swell, choir, pedal];
        // From the pedal upwards, so that what the pedal takes along can go on to other manuals.
        to[0] |= on(3, pedal);
        to[1] |= on(4, pedal);
        to[2] |= on(5, pedal);
        let g = to[0];
        to[1] |= on(0, g) | on(6, g >> 12) | on(7, g << 12);
        to[2] |= on(1, g);
        to[2] |= on(2, to[1]);
        to[1] |= on(8, to[1] >> 12) | on(9, to[1] << 12);
        if e[10] && great != 0 {
            to[1] |= 1 << (127 - great.leading_zeros());
        }
        if e[11] && great != 0 {
            to[3] |= 1 << great.trailing_zeros();
        }
        self.want = to;
    }

    fn start(&mut self, stop: usize, key: u8, v: &Values, ctx: &Ctx) {
        let division = stop / PLACES;
        let rank = &RANKS[self.placed[stop] as usize];
        let t = &TONES[rank.tone as usize];
        let voice = |k: usize| self.voiced[k][stop];
        let k = (key as i32 - LOW_KEY).clamp(0, KEYS as i32 - 1);
        let own_way = self.single[stop].map(|t| t[k as usize]);
        let case = v.pick(P::CASE);
        let place = (side(case, k as usize, division) * v[P::SPREAD] + voice(5)).clamp(-1.0, 1.0);
        for n in 0..rank.rows.len() {
            let mut at = self.live;
            if at >= PIPES {
                // No more room: the quietest pipe that is already dying gives way.
                let Some(old) =
                    (0..PIPES).filter(|k| self.pipes[*k].off).min_by(|a, b| self.pipes[*a].body.total_cmp(&self.pipes[*b].body))
                else {
                    return;
                };
                at = old;
            } else {
                self.live += 1;
            }
            let up = row(rank, n, k);
            let mut own = Rng::new((stop * 9176 + n * 611 + key as usize * 31) as u32 + 3);
            let reed = t.kind == Kind::Reed;
            // Warm air is thinner, so pipes get sharp; the tongues of the reeds hardly do.
            let warm = 1200.0 * 0.5 * ((273.0 + v[P::WARM]) / 291.0).log2() * if reed { 0.15 } else { 1.0 };
            let cents =
                rank.cents * (1.0 + 0.4 * (60.0 - key as f32) / 48.0) + voice(4) + own_way[2] + warm + v[P::OFF_TUNE] * 6.0 * own.bell();
            let hz = ctx.tuning.at(key as f32 + up) * (cents / 1200.0).exp2();
            if hz > self.rate * 0.45 || hz > 13_000.0 {
                self.live = if at + 1 == self.live { at } else { self.live };
                continue;
            }
            let pitch = key as f32 + up;
            let region = ((pitch - LOWEST) / 6.0).clamp(0.0, (REGIONS - 1) as f32) as u8;
            // Large pipes need longer to fill.
            let speak = t.speak * 0.001 * 2f32.powf((60.0 - pitch) / 30.0) * v[P::SPEAK] * 3f32.powf(voice(3)) * (1.0 + 0.15 * own.bell());
            let level = db(rank.level + voice(0) + own_way[0] - 1.5 * (n as f32)
                + 1.2 * own.bell() * v[P::OFF_TUNE]
                + span(pitch, 84.0, 120.0, 0.0, -7.0));
            let bright = 2.2f32.powf(1.3 * (v[P::EDGE] + voice(1) + own_way[1]));
            let (left, right) = wright_dsp::pan(place);
            let rate = self.rate;
            let per = |seconds: f32| 1.0 / (seconds.max(0.001) * rate);
            let noise = t.chiff * v[P::CHIFF] * 4f32.powf(voice(2)) * (0.75 + 0.5 * own.unit());
            let near = (hz * if t.kind == Kind::Principal { 3.0 } else { 2.0 }).min(rate * 0.4);
            self.pipes[at] = Pipe {
                on: true,
                off: false,
                stop: stop as u8,
                key,
                tone: rank.tone,
                region,
                reed,
                phase: (own.unit() * TURN) as u32,
                step: hz / rate,
                body: 0.0,
                edge: 0.0,
                // The edge comes first in a flue, in a reed all at once.
                rise: (per(speak * 0.5), per(speak * if reed { 0.4 } else { 0.22 })),
                fall: per(0.028 * 2f32.powf((60.0 - pitch) / 24.0)),
                level: level * 0.055,
                bright,
                left,
                right,
                chiff: noise * 0.28,
                chiff_fall: per(speak * 0.75),
                y1: 0.0,
                y2: 0.0,
                turn: near / rate,
                air: t.breath * level * 2f32.powf((60.0 - pitch) / 30.0),
            };
        }
    }

    /// Opens and closes pallets until the pipes do what keys and stops want.
    fn act(&mut self, v: &Values, ctx: &Ctx) {
        self.dirty = false;
        self.couple();
        for stop in 0..STOPS {
            let want = if self.drawn[stop] { self.want[stop / PLACES] } else { 0 };
            let change = want ^ self.sounding[stop];
            if change == 0 {
                continue;
            }
            let ends = change & !want;
            if ends != 0 {
                self.quiet(stop, ends);
            }
            let mut starts = change & want;
            while starts != 0 {
                let key = starts.trailing_zeros() as u8;
                starts &= starts - 1;
                self.start(stop, key, v, ctx);
            }
            self.sounding[stop] = want;
        }
    }

    fn manual(&self, key: u8, ch: u8, v: &Values) -> (usize, u8) {
        let low = |k: u8| (k as i32 + 12 * v[P::FEET_UP] as i32).clamp(0, 127) as u8;
        match v.pick(P::PLAY) {
            3 => match ch {
                1 => (1, key),
                2 => (2, key),
                3 => (3, low(key)),
                _ => (0, key),
            },
            _ if (key as f32) < v[P::FEET_BELOW] => (3, low(key)),
            m => (m, key),
        }
    }

    fn lift(&mut self, manual: usize, key: u8) {
        self.down[manual] &= !(1u128 << key);
        self.dirty = true;
    }
}

const TURN: f32 = 4_294_967_296.0;

impl Engine for Church {
    fn ready(&mut self, e: &Event, v: &Values, ctx: &Ctx) -> bool {
        if !matches!(e, Event::On { .. }) {
            return true;
        }
        self.read_tables(ctx);
        self.registration(v);
        self.fetch()
    }

    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => {
                let (m, k) = self.manual(key & 127, ch, v);
                self.down[m] |= 1 << k;
                self.held &= !(1 << k);
                self.dirty = true;
                let place = (key as f32 - 66.0) / 60.0;
                self.thumps.add(v[P::TRACKER] * (0.5 + 0.6 * vel) * 0.016, 420.0, 0.018, place);
                self.thumps.add(v[P::TRACKER] * 0.006, 1900.0, 0.012, place);
            }
            Event::Off { key, ch, .. } => {
                let (m, k) = self.manual(key & 127, ch, v);
                if self.ped {
                    self.held |= 1 << k;
                } else {
                    self.lift(m, k);
                }
                self.thumps.add(v[P::TRACKER] * 0.010, 300.0, 0.022, (key as f32 - 66.0) / 60.0);
            }
            Event::Cc { cc: 64, value, .. } => {
                self.ped = value > 0.5;
                if !self.ped {
                    let held = std::mem::take(&mut self.held);
                    self.down.iter_mut().for_each(|d| *d &= !held);
                    self.dirty = true;
                }
            }
            Event::Cc { cc: 11, value, .. } => self.foot = value,
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic => {
                self.pipes.iter_mut().for_each(|p| p.on = false);
                self.live = 0;
                self.sounding = [0; STOPS];
                self.down = [0; 4];
                self.held = 0;
                self.ped = false;
                self.dirty = true;
                self.space.clear();
                self.thumps.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let nf = n as f32;
        let rate = self.rate;
        self.read_tables(ctx);
        self.registration(v);
        let tuning = [ctx.tuning.hz[69], ctx.tuning.hz[60], ctx.tuning.hz[64]];
        if tuning != self.tuning {
            // Somebody has tuned the organ: everything that sounds starts again at its new pitch.
            self.tuning = tuning;
            for stop in 0..STOPS {
                self.quiet(stop, u128::MAX);
            }
            self.sounding = [0; STOPS];
            self.dirty = true;
        }
        if self.dirty {
            self.act(v, ctx);
        }

        // The wind: a weight on a bellows, with pipes that take air out of the chest.
        self.wave += v[P::TREM_SPEED] * nf / rate;
        self.wave -= self.wave.floor();
        let w = sine(self.wave);
        let sharp = v[P::TREM_SHAPE];
        let shake = mix(w, if w > 0.0 { 1.0 - (1.0 - w) * (1.0 - w) } else { -(1.0 - (1.0 + w) * (1.0 + w)) }, sharp);
        let mut pitch = [(0f32, 0f32); 4];
        for (d, c) in self.chests.iter_mut().enumerate() {
            let want = v[P::WIND] * (1.0 - v[P::SAG] * 0.16 * c.use_now / (c.use_now + 6.0));
            let (stiff, loss) = (520.0, 2.0 * mix(1.0, 0.16, v[P::SWAY]) * 22.8);
            let dt = nf / rate;
            c.v += ((want - c.p) * stiff - c.v * loss) * dt;
            c.p += c.v * dt;
            let trem = if d < 3 && self.extras[12 + d] { shake * v[P::TREM_DEEP] * 0.16 } else { 0.0 };
            let p = (c.p + trem).clamp(0.4, 1.8);
            // A tenth more pressure makes a flue about four cents sharper.
            pitch[d] = (((p - 1.0) * 42.0 / 1200.0 + self.bend / 12.0).exp2(), p);
            c.use_now = 0.0;
            c.breath = 0.0;
            ctx.probe(WIND_AT + d, p);
        }

        self.fetch();
        self.heard = 0;
        let mut out = [[[0f32; SLICE]; 2]; 4];
        let fast = |x: f32| x / (1.0 + x + 0.5 * x * x) * (1.0 + 0.5 * x);
        self.told += n as u32;
        let tell = self.told > (rate * 0.03) as u32;
        let mut front = [0f32; KEYS];
        if tell {
            self.told = 0;
        }
        let mut at = 0;
        while at < self.live {
            let p = &mut self.pipes[at];
            let d = p.stop as usize / PLACES;
            let (turn, wind) = pitch[d];
            let (to_body, to_edge) = if p.off { (0.0, 0.0) } else { (wind * wind.sqrt(), wind * wind * p.bright) };
            let (k_body, k_edge) =
                if p.off { (fast(p.fall * nf), fast(p.fall * 1.8 * nf)) } else { (fast(p.rise.0 * nf), fast(p.rise.1 * nf)) };
            let (body, edge) = (p.body + (to_body - p.body) * k_body, p.edge + (to_edge - p.edge) * k_edge);
            let (mut b, mut e) = (p.body * p.level, p.edge * p.level);
            let (db_, de) = ((body * p.level - b) / nf, (edge * p.level - e) / nf);
            (p.body, p.edge) = (body, edge);
            let step = p.step * if p.reed { 1.0 + (turn - 1.0) * 0.4 } else { turn };
            self.heard |= 1 << p.tone;
            let table = self.tables.get(p.tone as usize).map_or(&NOTHING, |t| t.get(p.region as usize));
            let mut wave = [0f32; SLICE];
            let (mut phase, step) = (p.phase, (step * TURN) as u32);
            const REST: u32 = 32 - SIZE.trailing_zeros();
            for y in &mut wave[..n] {
                let i = (phase >> REST) as usize;
                let f = (phase & ((1 << REST) - 1)) as f32 * (1.0 / (1u32 << REST) as f32);
                let (u, w) = (table[i], table[i + 1]);
                *y = (u[0] + (w[0] - u[0]) * f) * b + (u[1] + (w[1] - u[1]) * f) * e;
                b += db_;
                e += de;
                phase = phase.wrapping_add(step);
            }
            p.phase = phase;
            if p.chiff > 1e-3 {
                // Air before the pipe has found its tone, loudest near its second partials.
                let r = 0.972f32;
                let (a, r2) = (2.0 * r * sine(p.turn + 0.25), r * r);
                let mut level = p.chiff * p.level * 0.30;
                let fall = 1.0 - p.chiff_fall;
                for y in &mut wave[..n] {
                    let z = self.rng.both() + a * p.y1 - r2 * p.y2;
                    p.y2 = p.y1;
                    p.y1 = z;
                    *y += z * level * 0.12;
                    level *= fall;
                }
                p.chiff *= fall.powi(n as i32);
            }
            let bus = &mut out[d];
            let (left, right) = bus.split_at_mut(1);
            for ((l, r), y) in left[0][..n].iter_mut().zip(&mut right[0][..n]).zip(&wave[..n]) {
                *l += y * p.left;
                *r += y * p.right;
            }
            let c = &mut self.chests[d];
            if !p.off {
                c.use_now += p.air;
                c.breath += p.air * p.level;
            }
            if tell && d < 3 {
                let k = (p.key as i32 - LOW_KEY).clamp(0, KEYS as i32 - 1) as usize;
                front[k] = front[k].max(p.body * p.level * 14.0);
            }
            if p.off && p.body < QUIET && p.edge < QUIET {
                // The last one takes this place.
                self.live -= 1;
                self.pipes[at] = self.pipes[self.live];
                self.pipes[self.live].on = false;
            } else {
                at += 1;
            }
        }
        if tell {
            for (k, x) in front.into_iter().enumerate() {
                ctx.probe(FRONT + k, x);
            }
            for k in 0..STOPS {
                ctx.probe(DRAWN + k, self.drawn[k] as u8 as f32);
            }
        }

        // Noise of the mouths, then the shutters of the two boxes.
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let (thin, thick) = (corner(2600.0, rate), corner(500.0, rate));
        let levels = [P::G_LEVEL, P::S_LEVEL, P::C_LEVEL, P::P_LEVEL];
        for d in 0..4 {
            let c = &mut self.chests[d];
            let breath = c.breath * v[P::BREATH] * 0.022;
            let gain = db(v[levels[d]]);
            let open = match d {
                1 => v[P::BOX_S] * self.foot,
                2 => v[P::BOX_C],
                _ => 1.0,
            };
            c.open += (open - c.open) * (1.0 - (-nf / (0.05 * rate)).exp());
            let shut = (1.0 - c.open) * v[P::BOX_THICK];
            let (cut, down) = (corner(18_000.0 * 0.015f32.powf(shut), rate), db(-15.0 * shut));
            if d == 1 || d == 2 {
                ctx.probe(BOXES + d - 1, c.open);
            }
            for i in 0..n {
                let mut x = [out[d][0][i], out[d][1][i]];
                if breath > 1e-7 {
                    for (x, air) in x.iter_mut().zip(&mut c.air) {
                        let noise = self.rng.both();
                        *x += breath * air.low(noise, thin);
                    }
                }
                if shut > 0.001 {
                    for (x, s) in x.iter_mut().zip(&mut c.shutter) {
                        *x = s.low(*x, cut) * down;
                    }
                }
                l[i] += x[0] * gain;
                r[i] += x[1] * gain;
            }
        }
        self.thumps.process(&mut l[..n], &mut r[..n]);
        let blower = v[P::BLOWER] * v[P::BLOWER] * 0.02;
        if blower > 0.0 {
            for i in 0..n {
                let (a, b) = (self.rng.both(), self.rng.both());
                l[i] += self.rumble[0].low(a, thick) * blower;
                r[i] += self.rumble[1].low(b, thick) * blower;
            }
        }

        let level = db(v[P::LEVEL]);
        let kind = v.pick(P::SPACE);
        if kind > 0 {
            // Size, seconds, diffusion, early sound, bass, delay before the first echo.
            let (size, decay, diffusion, early, low, wait) = [
                (0.30, 0.8, 0.7, 0.9, 150.0, 0.004),
                (0.7, 1.8, 0.8, 0.6, 130.0, 0.012),
                (1.1, 3.2, 0.85, 0.45, 110.0, 0.020),
                (1.6, 5.0, 0.9, 0.3, 95.0, 0.028),
                (2.2, 7.5, 0.9, 0.22, 80.0, 0.040),
                (1.2, 2.1, 0.75, 0.6, 90.0, 0.022),
                (0.45, 3.6, 0.6, 0.8, 170.0, 0.006),
                (2.8, 16.0, 0.95, 0.1, 70.0, 0.060),
            ][(kind - 1).min(7)];
            let room = Room {
                size,
                decay: decay * v[P::SPACE_TIME],
                predelay: wait,
                damp: 1500.0 * 9f32.powf(v[P::SPACE_TONE]),
                low,
                diffusion,
                motion: 0.12,
                early,
                width: 1.0,
                freeze: false,
            };
            let mix_ = v[P::SPACE_MIX];
            let far = v[P::FAR];
            let (mut a, mut b) = (l, r);
            self.space.process(&mut a[..n], &mut b[..n], &room);
            // Far down the nave little is left of the direct sound, and that is dull.
            let direct = db(-14.0 * far) * (1.0 - 0.5 * mix_);
            let cut = corner(16_000.0 * 0.25f32.powf(far), rate);
            for i in 0..n {
                l[i] = self.far[0].low(l[i], cut) * direct + a[i] * mix_ * 1.3;
                r[i] = self.far[1].low(r[i], cut) * direct + b[i] * mix_ * 1.3;
            }
        } else {
            self.space.rest();
        }
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
    }
}

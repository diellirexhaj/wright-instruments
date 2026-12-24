//! The step machine: eight patterns of sixteen lanes with up to 64 steps. Every step has its own
//! force, condition, repeats, timing, pitch, and shifts of four settings of the pad.
//!
//! The place in the pattern is always worked out from the beat of the host, never counted, so
//! that it is right after every jump.

use crate::parts::dice;
use wright_core::Shared;

pub const PADS: usize = 16;
/// The lane after the pads holds the accents of all.
pub const ACCENTS: usize = 16;
pub const LANES: usize = 17;
pub const STEPS: usize = 64;
pub const PATTERNS: usize = 8;
/// After the steps of a pattern: length of each lane (0 is as long as the pattern), length of the
/// pattern, speed of each lane.
pub const LANE_LEN: usize = LANES * STEPS;
pub const LEN: usize = LANE_LEN + PADS;
pub const LANE_SPEED: usize = LEN + 1;
pub const SIZE: usize = LANE_SPEED + PADS;
/// Tables of the steps, and of the shifts that belong to them.
pub const TABLES: [&str; PATTERNS] = ["pa", "pb", "pc", "pd", "pe", "pf", "pg", "ph"];
pub const SHIFTS: [&str; PATTERNS] = ["sa", "sb", "sc", "sd", "se", "sf", "sg", "sh"];
pub const LETTERS: [&str; PATTERNS] = ["A", "B", "C", "D", "E", "F", "G", "H"];
/// The song: pattern and repeats of every part, 0 ends it.
pub const SONG: &str = "song";
pub const PARTS: usize = 32;

pub const CONDITIONS: &[&str] = &[
    "Always",
    "90 %",
    "75 %",
    "60 %",
    "50 %",
    "40 %",
    "25 %",
    "10 %",
    "1st of 2",
    "2nd of 2",
    "1st of 4",
    "2nd of 4",
    "3rd of 4",
    "4th of 4",
    "Only in fills",
    "Not in fills",
];
const CHANCE: [f32; 8] = [1.0, 0.9, 0.75, 0.6, 0.5, 0.4, 0.25, 0.1];
pub const SPEEDS: &[&str] = &["1", "1/2", "2", "3/2", "3/4"];
const SPEED: [f64; 5] = [1.0, 0.5, 2.0, 1.5, 0.75];
pub const RATES: &[&str] = &["1/8", "1/8 T", "1/16", "1/16 T", "1/32"];
pub const RATE: [f64; 5] = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
pub const ORDERS: &[&str] = &["One pattern", "Chain", "Song"];
pub const WHEN: &[&str] = &["At once", "Next beat", "Next bar", "At its end"];

/// One step. It is kept in the 24 bits that a number of a table can hold exactly, and everything
/// but the force is 0 in a plain step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step {
    /// 0 is off, 127 full.
    pub vel: u8,
    pub cond: u8,
    /// Hits within the step, 1 to 8.
    pub repeat: u8,
    /// Sixteenths of a step, -8 to 7.
    pub micro: i8,
    pub pitch: i8,
}

impl Step {
    pub fn plain(vel: u8) -> Self {
        Self { vel, repeat: 1, ..Self::default() }
    }

    pub fn pack(self) -> f32 {
        if self.vel == 0 {
            return 0.0;
        }
        let bits = (self.vel.min(127) as u32)
            | (self.cond as u32 & 15) << 7
            | ((self.repeat.clamp(1, 8) - 1) as u32) << 11
            | (self.micro.clamp(-8, 7) as i32 & 15) as u32 * (1 << 14)
            | (self.pitch.clamp(-24, 24) as i32 & 63) as u32 * (1 << 18);
        bits as f32
    }

    pub fn read(x: f32) -> Self {
        let b = x.clamp(0.0, 16_777_215.0) as u32;
        let signed = |v: u32, size: u32| if v >= size / 2 { v as i32 - size as i32 } else { v as i32 } as i8;
        Self {
            vel: (b & 127) as u8,
            cond: (b >> 7 & 15) as u8,
            repeat: (b >> 11 & 7) as u8 + 1,
            micro: signed(b >> 14 & 15, 16),
            pitch: signed(b >> 18 & 63, 64),
        }
    }
}

/// Shifts of decay, colour, filter and place for one step, each -16 to 15.
pub fn pack_shift(s: [i8; 4]) -> f32 {
    s.iter().enumerate().fold(0u32, |b, (k, x)| b | (((*x).clamp(-16, 15) as i32 & 31) as u32) << (5 * k)) as f32
}
pub fn read_shift(x: f32) -> [i8; 4] {
    let b = x.clamp(0.0, 16_777_215.0) as u32;
    std::array::from_fn(|k| {
        let v = (b >> (5 * k) & 31) as i32;
        (if v >= 16 { v - 32 } else { v }) as i8
    })
}

/// What the player has set.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub pattern: usize,
    pub order: usize,
    /// How many patterns a chain has.
    pub chain: usize,
    /// Beats of one step.
    pub step: f64,
    /// 0.5 is straight, 0.75 the hardest swing.
    pub swing: f64,
    pub accent: f32,
    pub human: f32,
    pub fill: bool,
    pub fill_every: usize,
    pub when: usize,
    /// The same chances in every round.
    pub same: bool,
    pub tempo: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hit {
    pub pad: usize,
    pub vel: f32,
    pub accent: bool,
    pub pitch: f32,
    pub shift: [i8; 4],
    pub beat: f64,
}

pub struct Steps {
    main: Vec<Vec<f32>>,
    shifts: Vec<Vec<f32>>,
    song: [f32; PARTS * 2],
    /// Which patterns are longer than nothing.
    pub seen: u32,
    /// The pattern that plays while another one may already be chosen.
    pub now: usize,
    pub active: bool,
}

/// A stretch of time in which one pattern plays.
#[derive(Clone, Copy, Debug)]
struct Part {
    pattern: usize,
    start: f64,
    end: f64,
    round: u32,
}

impl Steps {
    pub fn new() -> Self {
        Self {
            main: vec![vec![0.0; SIZE]; PATTERNS],
            shifts: vec![vec![0.0; PADS * STEPS]; PATTERNS],
            song: [0.0; PARTS * 2],
            seen: u32::MAX,
            now: 0,
            active: false,
        }
    }

    /// Reads the tables again if they have changed. Tries later if somebody is writing.
    pub fn learn(&mut self, shared: &Shared) {
        let now = shared.changed.load(std::sync::atomic::Ordering::Relaxed);
        if now == self.seen {
            return;
        }
        let mut ok = true;
        for k in 0..PATTERNS {
            self.main[k].fill(0.0);
            self.shifts[k].fill(0.0);
            ok &= shared.copy(TABLES[k], &mut self.main[k]) && shared.copy(SHIFTS[k], &mut self.shifts[k]);
        }
        self.song.fill(0.0);
        ok &= shared.copy(SONG, &mut self.song);
        if ok {
            self.seen = now;
        }
    }

    pub fn len(&self, pattern: usize) -> usize {
        length(&self.main[pattern])
    }

    fn part(&self, s: &Set, beat: f64) -> Option<Part> {
        if beat < 0.0 {
            return None;
        }
        // Pattern and repeats, one after the other.
        let at = |i: usize| -> Option<(usize, usize)> {
            match s.order {
                1 => (i < s.chain.clamp(1, PATTERNS)).then_some((i, 1)),
                _ => {
                    let p = *self.song.get(i * 2)?;
                    (p >= 1.0).then(|| ((p as usize - 1).min(PATTERNS - 1), (self.song[i * 2 + 1] as usize).clamp(1, 64)))
                }
            }
        };
        let total: f64 = (0..PARTS).map_while(at).map(|(p, n)| (self.len(p) * n) as f64 * s.step).sum();
        if s.order == 0 || total <= 0.0 {
            return Some(Part { pattern: self.now, start: 0.0, end: f64::MAX, round: 0 });
        }
        let round = (beat / total + 1e-9).floor();
        let mut start = round * total;
        for (p, n) in (0..PARTS).map_while(at) {
            let end = start + (self.len(p) * n) as f64 * s.step;
            if beat < end - 1e-9 {
                return Some(Part { pattern: p, start, end, round: round as u32 });
            }
            start = end;
        }
        None
    }

    /// The step of a lane that sounds at this beat, for the window.
    pub fn place(&self, s: &Set, beat: f64) -> (usize, f64) {
        self.part(s, beat).map_or((self.now, 0.0), |p| (p.pattern, (beat - p.start) / s.step))
    }

    /// All hits from one beat to another. `jump` says that the time before was not played.
    pub fn play(&mut self, s: &Set, from: f64, to: f64, jump: bool, out: &mut [Hit]) -> usize {
        if self.now != s.pattern {
            let wait = match s.when {
                0 => 0.0,
                1 => 1.0,
                2 => 4.0,
                _ => self.len(self.now) as f64 * s.step,
            };
            if jump || wait <= 0.0 || (to / wait).floor() > (from / wait).floor() || (from / wait).fract() < 1e-6 {
                self.now = s.pattern;
            }
        }
        let mut count = 0;
        // A hit can be early or late, so the parts before and after count too.
        let mut last = f64::NAN;
        for beat in [(from - 2.0 * s.step).max(0.0), from, to + s.step] {
            let Some(part) = self.part(s, beat) else { continue };
            if part.start == last {
                continue;
            }
            last = part.start;
            count = self.part_hits(s, &part, from, to, jump, out, count);
        }
        count
    }

    fn part_hits(&self, s: &Set, part: &Part, from: f64, to: f64, jump: bool, out: &mut [Hit], mut count: usize) -> usize {
        let table = &self.main[part.pattern];
        let len = length(table);
        // Swing moves everything that lies between two steps, also repeats and other speeds.
        let warp = |x: f64| {
            let pair = (x / 2.0).floor();
            let r = x - pair * 2.0;
            pair * 2.0 + if r < 1.0 { r * 2.0 * s.swing } else { 2.0 * s.swing + (r - 1.0) * 2.0 * (1.0 - s.swing) }
        };
        let human = s.human as f64 * 0.010 * s.tempo as f64 / 60.0;
        for lane in 0..PADS {
            let speed = SPEED[(table[LANE_SPEED + lane] as usize).min(4)];
            let own = table[LANE_LEN + lane] as usize;
            let round = if own == 0 { (len as f64 * speed).round().max(1.0) as usize } else { own.min(STEPS) };
            let step = s.step / speed;
            let near = ((from - part.start) / step).floor() as i64;
            for j in (near - 2).max(0)..=((to - part.start) / step).floor() as i64 + 2 {
                let begin = part.start + j as f64 * step;
                if begin >= part.end - 1e-9 {
                    break;
                }
                let place = j as usize % round.min(STEPS);
                let raw = table[lane * STEPS + place];
                if raw == 0.0 {
                    continue;
                }
                let st = Step::read(raw);
                let pass = part.round.wrapping_mul(1021).wrapping_add((j as usize / round) as u32);
                let dice_at = if s.same { place as u32 } else { (j as u32).wrapping_add(part.round.wrapping_mul(7919)) };
                let bar = (begin / 4.0).floor() as usize + 1;
                let fill = s.fill || (s.fill_every > 0 && bar.is_multiple_of(s.fill_every));
                let plays = match st.cond {
                    0 => true,
                    1..8 => dice(dice_at, lane as u32, 77) < CHANCE[st.cond as usize],
                    8 | 9 => pass % 2 == st.cond as u32 - 8,
                    10..14 => pass % 4 == st.cond as u32 - 10,
                    14 => fill,
                    _ => !fill,
                };
                if !plays {
                    continue;
                }
                let late = (dice(j as u32, lane as u32, 5) as f64 - 0.35) * human;
                let accent = Step::read(table[ACCENTS * STEPS + ((begin - part.start) / s.step + 1e-6) as usize % len]).vel > 0;
                let repeat = st.repeat.max(1) as usize;
                for r in 0..repeat {
                    let x = j as f64 / speed + (st.micro as f64 / 16.0 + r as f64 / repeat as f64) / speed;
                    let mut t = part.start + warp(x) * s.step + late;
                    if jump && t < from && begin >= from - 1e-9 {
                        t = from;
                    }
                    if t < from || t >= to || count >= out.len() {
                        continue;
                    }
                    // Repeats fall a little, as with a hand that lets a stick bounce.
                    let fall = 1.0 - 0.28 * r as f32 / repeat as f32;
                    let vary = 1.0 + (dice(j as u32, lane as u32 + 40, r as u32) - 0.5) * 0.5 * s.human;
                    let vel = st.vel as f32 / 127.0
                        * fall
                        * vary
                        * if accent { 1.0 + 0.6 * s.accent } else { 1.0 - 0.25 * s.accent * if table_has(table) { 1.0 } else { 0.0 } };
                    out[count] = Hit {
                        pad: lane,
                        vel: vel.clamp(0.02, 1.0),
                        accent,
                        pitch: st.pitch as f32,
                        shift: read_shift(self.shifts[part.pattern][lane * STEPS + place]),
                        beat: t,
                    };
                    count += 1;
                }
            }
        }
        count
    }
}

/// Whether a pattern uses the accent lane at all. Without it nothing is held back.
fn table_has(table: &[f32]) -> bool {
    table[ACCENTS * STEPS..ACCENTS * STEPS + STEPS].iter().any(|x| *x > 0.0)
}

/// Steps of a pattern, 16 if nothing was said.
pub fn length(table: &[f32]) -> usize {
    match table.get(LEN).copied().unwrap_or(0.0) as usize {
        0 => 16,
        n => n.min(STEPS),
    }
}

/// `hits` spread as evenly as possible over `steps`, turned by `turn`.
pub fn euclid(hits: usize, steps: usize, turn: i32) -> Vec<bool> {
    let steps = steps.max(1);
    let hits = hits.min(steps);
    (0..steps)
        .map(|i| {
            let k = (i as i32 - turn).rem_euclid(steps as i32) as usize;
            (k * hits) % steps < hits
        })
        .collect()
}

/// How likely a style puts something on each of 16 steps, from 0 to 9: kick, snare, clap, closed
/// hat, open hat, rim, percussion, and everything else.
pub const STYLES: [(&str, [&str; 8]); 12] = [
    (
        "House",
        [
            "9000900090009001",
            "0000300000003000",
            "0000900000009000",
            "2050205020502052",
            "0090009000900090",
            "0002000200200020",
            "1003010310031013",
            "0010000000100000",
        ],
    ),
    (
        "Techno",
        [
            "9000900090009000",
            "0000100000001000",
            "0000500000005000",
            "9393939393939393",
            "0070007000700070",
            "0010010000100100",
            "3010031030100310",
            "0000001000000010",
        ],
    ),
    (
        "Electro",
        [
            "9000001000900020",
            "0000900000009000",
            "0000300000003000",
            "9050905090509050",
            "0010000000100010",
            "0010020000100200",
            "2001002001002001",
            "0000100000001000",
        ],
    ),
    (
        "Hip-hop",
        [
            "9000001400920000",
            "0000900000009000",
            "0000200000002000",
            "8080808080808082",
            "0000000100000001",
            "0100000101000001",
            "0010000200100000",
            "0000000000000010",
        ],
    ),
    (
        "Trap",
        [
            "9000002000900300",
            "0000000090000000",
            "0000000090000000",
            "9292929292929294",
            "0000000000100010",
            "0001000000010002",
            "0000100200010000",
            "0000000000000100",
        ],
    ),
    (
        "Drum and bass",
        [
            "9000000000900000",
            "0000900100009001",
            "0000100000001000",
            "8080808080808080",
            "0000000000000010",
            "0101020001010200",
            "1000100010001000",
            "0000001000000100",
        ],
    ),
    (
        "Breakbeat",
        [
            "9090000000990000",
            "0000900101009001",
            "0000000000000000",
            "8080808080808080",
            "0000000000000010",
            "0100010001000100",
            "0000100000000010",
            "0000000000000000",
        ],
    ),
    (
        "Garage",
        [
            "9000000003900010",
            "0000900000009000",
            "0000400000004000",
            "0393039303930393",
            "0040004000400040",
            "0002010000020102",
            "0100300101003001",
            "0000010000000100",
        ],
    ),
    (
        "Dembow",
        [
            "9000900090009000",
            "0009005000090050",
            "0009003000090030",
            "5050505050505050",
            "0000000000000010",
            "0009003000090030",
            "3000300030003000",
            "0010001000100010",
        ],
    ),
    (
        "Footwork",
        [
            "9009009009009000",
            "0000000000009000",
            "0000300000009000",
            "2020202020202020",
            "0010001000100010",
            "0100100100100100",
            "1001001001001001",
            "0020020020020020",
        ],
    ),
    (
        "Latin",
        [
            "9000000390000003",
            "0003000000300000",
            "0000100000001000",
            "7070707070707070",
            "0000001000000010",
            "9009009000909000",
            "0040040400400404",
            "0304030403040304",
        ],
    ),
    (
        "Broken",
        [
            "9001000300900100",
            "0000800300200801",
            "0000200000001000",
            "6162616261626162",
            "0010000100100001",
            "0201002001020010",
            "1020010200102001",
            "0100100010010001",
        ],
    ),
];
/// The row of [`STYLES`] that fits each pad.
pub const ROLE: [usize; PADS] = [0, 5, 1, 2, 5, 7, 3, 6, 6, 7, 4, 7, 7, 7, 6, 7];

/// One lane in a style: `busy` 0 to 1 decides how much of it happens.
pub fn invent(style: usize, pad: usize, busy: f32, seed: u32, len: usize) -> Vec<f32> {
    let row = STYLES[style.min(STYLES.len() - 1)].1[ROLE[pad]].as_bytes();
    let extra = ROLE[pad] >= 5;
    (0..len)
        .map(|i| {
            let weight = (row[i % 16] - b'0') as f32 / 9.0;
            // The pads that nobody expects are dealt out sparsely.
            let chosen = !extra || dice(seed, pad as u32, 900) < 0.15 + 0.55 * busy;
            let want = if weight >= 0.95 { 1.0 } else { weight * (0.3 + 1.7 * busy) };
            if !chosen || dice(seed, pad as u32, i as u32) >= want {
                return 0.0;
            }
            let strong = i % 4 == 0 || weight > 0.9;
            let vel = if strong { 104.0 } else { 58.0 } + 22.0 * dice(seed ^ 0x55, pad as u32, i as u32);
            let repeat = if pad == 6 && dice(seed, 31, i as u32) < 0.10 * busy { 2 + (dice(seed, 32, i as u32) * 2.9) as u8 } else { 1 };
            Step { vel: vel as u8, repeat, ..Step::default() }.pack()
        })
        .collect()
}

/// A neighbour of a pattern: a few steps come, go or change their force. Strong beats of the kick
/// and the snare stay.
pub fn vary(table: &mut [f32], amount: f32, seed: u32) {
    let len = length(table);
    for lane in 0..PADS {
        let used = (0..len).any(|i| table[lane * STEPS + i] > 0.0);
        if !used {
            continue;
        }
        for i in 0..len {
            let slot = &mut table[lane * STEPS + i];
            let d = dice(seed, lane as u32, i as u32);
            let mut s = Step::read(*slot);
            if s.vel > 0 {
                let keep = i % 4 == 0 && (lane == 0 || lane == 2 || lane == 3);
                if d < 0.18 * amount && !keep {
                    s.vel = 0;
                } else if d < 0.55 * amount {
                    s.vel = (s.vel as f32 * (0.65 + 0.7 * dice(seed, lane as u32 + 50, i as u32))).clamp(30.0, 127.0) as u8;
                }
                *slot = s.pack();
            } else if d < 0.10 * amount && i % 4 != 0 {
                *slot = Step::plain((45.0 + 45.0 * dice(seed, lane as u32 + 90, i as u32)) as u8).pack();
            }
        }
    }
}

/// Writes a lane down as text: `x` strong, `X` with accent, `o` normal, `-` soft, `2` to `8`
/// repeats, `?` every second time by chance, `f` only in fills, anything else nothing.
pub fn write(table: &mut [f32], pad: usize, text: &str) {
    for (i, c) in text.chars().filter(|c| *c != ' ').take(STEPS).enumerate() {
        let s = match c {
            'x' => Step::plain(108),
            'X' => Step::plain(127),
            'o' => Step::plain(82),
            '-' => Step::plain(50),
            '2'..='8' => Step { repeat: c as u8 - b'0', ..Step::plain(92) },
            '?' => Step { cond: 4, ..Step::plain(84) },
            'f' => Step { cond: 14, ..Step::plain(100) },
            _ => continue,
        };
        table[pad * STEPS + i] = s.pack();
        if c == 'X' {
            table[ACCENTS * STEPS + i] = Step::plain(100).pack();
        }
    }
}

/// Gives the steps of a lane that sound their pitches, one after the other.
pub fn melody(table: &mut [f32], pad: usize, notes: &[i8]) {
    let mut k = 0;
    for i in 0..STEPS {
        let slot = &mut table[pad * STEPS + i];
        if *slot > 0.0 && !notes.is_empty() {
            *slot = Step { pitch: notes[k % notes.len()], ..Step::read(*slot) }.pack();
            k += 1;
        }
    }
}

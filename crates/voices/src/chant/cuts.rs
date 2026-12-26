//! The cutter: a pattern of up to 32 steps in time with the song.

use super::P;
use wright_core::{Ctx, Shared, Values};

pub const RUNS: &[&str] = &["Off", "Starts with the key", "With the song"];
pub const KINDS: &[&str] = &["Says it again", "Opens and shuts", "Cuts into the word"];
pub const RATES: &[&str] = &["1/2", "1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32"];
/// The same in quarter notes.
pub const BEATS_OF: [f32; 7] = [2.0, 1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
pub const STUTTERS: &[&str] = &["Off", "1/4", "1/8 dotted", "1/8", "1/8 T", "1/16", "1/16 T", "1/32", "1/32 T", "1/64"];
pub const BEATS: [f32; 10] = [0.0, 1.0, 0.75, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125, 1.0 / 12.0, 0.0625];

pub const STEPS: usize = 32;
pub const LANES: usize = 6;
pub const LOUD: usize = 0;
pub const PITCH: usize = 1;
pub const WORD: usize = 2;
pub const LONG: usize = 3;
pub const ROLL: usize = 4;
pub const SIZES: usize = 5;
/// Tables that are saved with the sound: name, what it means, range, and what an empty step has.
pub const TABLES: [(&str, &str, (f32, f32), f32); LANES] = [
    ("cut_loud", "Loud", (0.0, 1.0), 0.8),
    ("cut_pitch", "Pitch", (-12.0, 12.0), 0.0),
    ("cut_word", "Word", (0.0, 32.0), 0.0),
    ("cut_long", "Length", (0.05, 1.0), 1.0),
    ("cut_roll", "Repeats", (1.0, 8.0), 1.0),
    ("cut_size", "Formants", (-12.0, 12.0), 0.0),
];

pub struct Cuts {
    pub table: [[f32; STEPS]; LANES],
    /// Beats since the first key, and the step that was played last.
    local: f64,
    last: i64,
    now: usize,
}

impl Default for Cuts {
    fn default() -> Self {
        Self { table: TABLES.map(|t| [t.3; STEPS]), local: 0.0, last: i64::MIN, now: usize::MAX }
    }
}

impl Cuts {
    /// Copies the pattern of the sound. Returns whether the tables could be read.
    pub fn read(&mut self, shared: &Shared) -> bool {
        self.table.iter_mut().zip(TABLES).all(|(row, t)| {
            row.fill(t.3);
            shared.copy(t.0, row)
        })
    }

    /// Nothing is held: the next key starts from the beginning.
    pub fn rest(&mut self) {
        (self.local, self.last, self.now) = (0.0, i64::MIN, usize::MAX);
    }

    pub fn shown(&self) -> f32 {
        if self.now == usize::MAX { -1.0 } else { self.now as f32 }
    }

    /// Number of the step at a beat, and how far it is gone. Every second one comes late.
    fn place(beat: f64, v: &Values) -> (i64, f32) {
        let x = beat / BEATS_OF[v.pick(P::RATE).min(6)] as f64;
        let (k, part) = (x.floor() as i64, x.fract() as f32);
        let late = 0.5 * v[P::SWING];
        if k.rem_euclid(2) == 1 {
            if part < late { (k - 1, 0.5 + 0.5 * part) } else { (k, (part - late) / (1.0 - late).max(0.01)) }
        } else {
            (k, part)
        }
    }

    /// A key is pressed. Returns the step it plays right away.
    pub fn join(&mut self, song: bool, playing: bool, v: &Values, ctx: &Ctx) -> Option<usize> {
        let count = v[P::COUNT].max(1.0) as i64;
        if !playing {
            self.rest();
        }
        let beat = if song { ctx.beat } else { self.local };
        let (k, part) = Self::place(beat, v);
        if playing && k != self.last {
            // The step comes for everybody in this slice.
            return None;
        }
        self.last = k;
        self.now = k.rem_euclid(count) as usize;
        // Whoever comes a little late still gets the step; later than that waits for the next.
        (!playing && !song || part < 0.45).then_some(self.now)
    }

    /// Time moves on. Returns the step that begins now.
    pub fn pass(&mut self, song: bool, n: usize, v: &Values, ctx: &Ctx) -> Option<usize> {
        let count = v[P::COUNT].max(1.0) as i64;
        let beat = if song { ctx.beat } else { self.local };
        self.local += n as f64 * ctx.beats_per_sample();
        let (k, _) = Self::place(beat, v);
        if k == self.last {
            return None;
        }
        self.last = k;
        self.now = k.rem_euclid(count) as usize;
        Some(self.now)
    }
}

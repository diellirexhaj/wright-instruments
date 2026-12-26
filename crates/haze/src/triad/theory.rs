//! Keys, chords and how to lay them: nothing here knows about time or sound.

pub const NOTES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
pub const ROOTS: &[&str] = &NOTES;

pub const SCALES: &[&str] = &[
    "Major",
    "Minor",
    "Dorian",
    "Phrygian",
    "Lydian",
    "Mixolydian",
    "Locrian",
    "Harmonic minor",
    "Melodic minor",
    "Harmonic major",
    "Hijaz",
    "Double harmonic",
    "Hungarian minor",
    "Dorian, sharp four",
    "Lydian dominant",
    "Whole and half",
];
pub const STEPS: [[u8; 7]; 16] = [
    [0, 2, 4, 5, 7, 9, 11],
    [0, 2, 3, 5, 7, 8, 10],
    [0, 2, 3, 5, 7, 9, 10],
    [0, 1, 3, 5, 7, 8, 10],
    [0, 2, 4, 6, 7, 9, 11],
    [0, 2, 4, 5, 7, 9, 10],
    [0, 1, 3, 5, 6, 8, 10],
    [0, 2, 3, 5, 7, 8, 11],
    [0, 2, 3, 5, 7, 9, 11],
    [0, 2, 4, 5, 7, 8, 11],
    [0, 1, 4, 5, 7, 8, 10],
    [0, 1, 4, 5, 7, 8, 11],
    [0, 2, 3, 6, 7, 8, 11],
    [0, 2, 3, 6, 7, 9, 10],
    [0, 2, 4, 6, 7, 9, 10],
    [0, 1, 3, 4, 6, 8, 10],
];

/// Kinds of chords. Those of the first group take their notes from the key, so they are always
/// right in it; the others are the same everywhere.
pub const KINDS: &[&str] = &[
    "Triad",
    "Sixth",
    "Seventh",
    "Ninth",
    "Eleventh",
    "Thirteenth",
    "Added nine",
    "Second, no third",
    "Fourth, no third",
    "Seventh with fourth",
    "Fourths",
    "Fifths",
    "Cluster",
    "Power",
    "Octaves",
    "Major",
    "Minor",
    "Dominant seventh",
    "Major seventh",
    "Minor seventh",
    "Dominant ninth",
    "Minor ninth",
    "Half diminished",
    "Diminished seventh",
    "Augmented",
    "Dominant, sharp nine",
];
/// Steps of the scale above the root.
const IN_KEY: [&[usize]; 15] = [
    &[0, 2, 4],
    &[0, 2, 4, 5],
    &[0, 2, 4, 6],
    &[0, 2, 4, 6, 8],
    &[0, 2, 6, 8, 10],
    &[0, 2, 6, 8, 12],
    &[0, 2, 4, 8],
    &[0, 1, 4],
    &[0, 3, 4],
    &[0, 3, 4, 6],
    &[0, 3, 6, 9],
    &[0, 4, 8, 12],
    &[0, 1, 2],
    &[0, 4],
    &[0],
];
/// Semitones above the root.
const FIXED: [&[i32]; 11] = [
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 4, 7, 10],
    &[0, 4, 7, 11],
    &[0, 3, 7, 10],
    &[0, 4, 7, 10, 14],
    &[0, 3, 7, 10, 14],
    &[0, 3, 6, 10],
    &[0, 3, 6, 9],
    &[0, 4, 8],
    &[0, 4, 7, 10, 15],
];

pub const LAYS: &[&str] = &["Close", "Open", "Drop two", "Drop three", "Wide", "Without the root", "Both hands"];

/// Most notes of a laid chord.
pub const MOST: usize = 10;

/// Places in a key: 0 to 6 are its own steps, 7 to 11 the chords that songs like to borrow.
pub const BORROWED: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chord {
    /// Pitch class of the root.
    pub root: u8,
    /// Semitones above the root, rising.
    pub notes: [i32; 6],
    pub count: usize,
    /// Which step it stands on, for the window; 255 if none.
    pub step: u8,
}

impl Default for Chord {
    fn default() -> Self {
        Self { root: 0, notes: [0; 6], count: 0, step: 255 }
    }
}

fn steps(scale: usize) -> &'static [u8; 7] {
    &STEPS[scale.min(STEPS.len() - 1)]
}

/// A chord on a step of the key, `kind` out of [`KINDS`].
pub fn chord(tonic: u8, scale: usize, step: usize, kind: usize) -> Chord {
    let own = steps(scale);
    let major = own[2] == 4;
    // Where the root lies, and the scale from which a borrowed chord takes its notes: major with a
    // soft seventh, or a dominant that wants to go home.
    let (root, scale, first) = match step {
        0..=6 => (own[step], own, step),
        7 => (1, &STEPS[4], 0),
        8 if major => (3, &STEPS[4], 0),
        8 => (4, &STEPS[5], 0),
        9 => (2, &STEPS[5], 0),
        10 if major => (8, &STEPS[4], 0),
        10 => (7, &STEPS[5], 0),
        _ if major => (10, &STEPS[4], 0),
        _ => (9, &STEPS[5], 0),
    };
    let mut c = Chord { root: (tonic + root) % 12, step: step as u8, ..Chord::default() };
    let mut add = |x: i32| {
        if c.count < c.notes.len() {
            c.notes[c.count] = x;
            c.count += 1;
        }
    };
    if let Some(all) = IN_KEY.get(kind) {
        for s in *all {
            let at = first + s;
            add(scale[at % 7] as i32 + 12 * (at / 7) as i32 - scale[first] as i32);
        }
    } else {
        for x in FIXED[(kind - IN_KEY.len()).min(FIXED.len() - 1)] {
            add(*x);
        }
    }
    c
}

/// A chord on any root that does not ask the key: `minor` or major.
pub fn free(root: u8, minor: bool, kind: usize) -> Chord {
    let kind = match (minor, kind) {
        // Richer kinds stay rich.
        (false, 2..=5) => 18,
        (true, 2..=5) => 19,
        (false, _) => 15,
        (true, _) => 16,
    };
    let mut c = chord(0, 0, 0, kind);
    c.root = root % 12;
    c.step = 255;
    c
}

/// The step of a chord in the key that has this note, the simpler relation first.
pub fn under(tonic: u8, scale: usize, note: u8, last: usize) -> usize {
    let own = steps(scale);
    let pc = (note + 12 - tonic) % 12;
    // The note itself, or the next lower one of the key.
    let at = (0..7).rev().find(|k| own[*k] <= pc).unwrap_or(0);
    // As root, as fifth or as third: whatever leads on best from the chord before.
    let options = [at, (at + 3) % 7, (at + 5) % 7];
    let cost = |s: usize| {
        let way = (s + 7 - last.min(6)) % 7;
        let motion = match way {
            0 => 2.2,
            3 => 0.0,
            4 => 0.5,
            5 | 1 => 0.8,
            _ => 1.4,
        };
        // Diminished chords only if nothing else fits, home gladly.
        motion + if is_dim(own, s) { 5.0 } else { 0.0 } + if s == 0 { -0.6 } else { 0.0 }
    };
    options.into_iter().min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(at)
}

fn is_dim(own: &[u8; 7], s: usize) -> bool {
    let at = |k: usize| own[k % 7] as i32 + 12 * (k / 7) as i32;
    at(s + 4) - at(s) == 6
}

/// Notes on the keyboard, the lowest first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Laid {
    pub keys: [u8; MOST],
    pub count: usize,
}

impl Laid {
    pub fn all(&self) -> &[u8] {
        &self.keys[..self.count]
    }

    pub fn push(&mut self, key: i32) {
        if self.count < MOST && (0..128).contains(&key) && !self.all().contains(&(key as u8)) {
            self.keys[self.count] = key as u8;
            self.count += 1;
            self.keys[..self.count].sort_unstable();
        }
    }

    pub fn middle(&self) -> f32 {
        self.all().iter().map(|k| *k as f32).sum::<f32>() / self.count.max(1) as f32
    }
}

/// Lays one inversion of a chord, with its lowest note at or above `from`.
fn shape(c: &Chord, lay: usize, turn: usize, from: i32) -> Laid {
    let mut out = Laid::default();
    if c.count == 0 {
        return out;
    }
    // Close position: every note of the chord once, within an octave, from the note `turn` on.
    let mut pcs = [0i32; 6];
    let mut n = 0;
    for x in &c.notes[..c.count] {
        if lay == 5 && *x == 0 && c.count > 3 {
            continue;
        }
        let pc = (c.root as i32 + x).rem_euclid(12);
        if !pcs[..n].contains(&pc) {
            pcs[n] = pc;
            n += 1;
        }
    }
    let first = pcs[turn % n];
    let mut key = from + (first - from).rem_euclid(12);
    let mut close = [0i32; 6];
    pcs[..n].sort_unstable();
    let begin = pcs[..n].iter().position(|p| *p == first).unwrap_or(0);
    for (k, slot) in close[..n].iter_mut().enumerate() {
        let pc = pcs[(begin + k) % n];
        key += (pc - key).rem_euclid(12);
        *slot = key;
    }
    let close = &mut close[..n];
    match lay {
        // Every other note an octave higher.
        1 => close.iter_mut().skip(1).step_by(2).for_each(|k| *k += 12),
        2 if n >= 3 => close[n - 2] -= 12,
        3 if n >= 4 => close[n - 3] -= 12,
        3 if n == 3 => close[0] -= 12,
        4 => {
            close.iter_mut().enumerate().for_each(|(k, x)| *x += 12 * [0, 1, 1, 2, 2, 2][k.min(5)] - 12);
        }
        _ => {}
    }
    for k in close.iter() {
        out.push(*k);
    }
    if lay == 6 {
        // The left hand takes root and fifth.
        let low = close[0].min(from) - 12;
        let root = low + (c.root as i32 - low).rem_euclid(12) - 12;
        out.push(root);
        if c.notes[..c.count].contains(&7) {
            out.push(root + 7);
        }
        out.push(close[0] + 12);
    }
    out
}

/// How far the fingers move between two chords.
pub fn way(a: &Laid, b: &Laid) -> f32 {
    if a.count == 0 || b.count == 0 {
        return 0.0;
    }
    let one = |a: &Laid, b: &Laid| {
        a.all().iter().map(|x| b.all().iter().map(|y| (*x as i32 - *y as i32).abs()).min().unwrap_or(0)).sum::<i32>() as f32 / a.count as f32
    };
    one(a, b) + one(b, a)
}

/// Puts a chord on the keyboard. `smooth` looks for the inversion that lies nearest to the one
/// before, and all of them stay around `centre`.
pub fn lay(c: &Chord, lay: usize, centre: f32, smooth: bool, last: &Laid) -> Laid {
    let mut best = (f32::MAX, Laid::default());
    let turns = if smooth { c.count.max(1) } else { 1 };
    for turn in 0..turns {
        for octave in -1..=2 {
            let from = centre as i32 - 18 + 12 * octave;
            let l = shape(c, lay, turn, from);
            if l.count == 0 {
                continue;
            }
            let off = (l.middle() - centre).abs();
            let moved = if smooth { way(last, &l) } else { 0.0 };
            // Low close chords growl.
            let mud = (l.keys[0] as f32 - 45.0).min(0.0).abs() * if lay == 6 || lay == 4 { 0.0 } else { 0.3 };
            let cost = moved * 3.0 + off * if smooth && last.count > 0 { 0.30 + 0.05 * off } else { 1.0 } + mud + 0.05 * turn as f32;
            if cost < best.0 {
                best = (cost, l);
            }
        }
    }
    best.1
}

/// The name of a chord, for the window.
pub fn name(c: &Chord) -> String {
    if c.count == 0 {
        return String::new();
    }
    let has = |x: i32| c.notes[..c.count].iter().any(|n| n.rem_euclid(12) == x);
    let root = NOTES[c.root as usize % 12];
    let (third, minor) = (has(4), has(3) && !has(4));
    let mut s = String::from(root);
    if minor && has(6) && !has(7) {
        s += if has(9) { "dim7" } else if has(10) { "m7b5" } else { "dim" };
        return s;
    }
    if third && has(8) && !has(7) {
        s += "aug";
        return s;
    }
    if minor {
        s += "m";
    }
    let nine = has(2);
    if has(11) {
        s += if nine { "maj9" } else { "maj7" };
    } else if has(10) {
        s += if has(3) && third {
            "7#9"
        } else if nine {
            "9"
        } else {
            "7"
        };
    } else if has(9) {
        s += if nine { "6/9" } else { "6" };
    } else if nine && (third || minor) {
        s += "add9";
    }
    if !third && !minor {
        if has(5) {
            s += "sus4";
        } else if has(2) {
            s += "sus2";
        } else if c.count > 1 {
            s += "5";
        }
    }
    s
}

/// The Roman number of a step, small letters for minor ones.
pub fn roman(tonic: u8, scale: usize, step: usize) -> String {
    const BIG: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
    if step >= 12 {
        return "–".into();
    }
    let c = chord(tonic, scale, step, 0);
    let above = (c.root + 12 - tonic) % 12;
    if step >= BORROWED {
        let names = ["I", "bII", "II", "bIII", "III", "IV", "#IV", "V", "bVI", "VI", "bVII", "VII"];
        return names[above as usize].into();
    }
    let minor = c.notes[1] == 3;
    let mut s = if minor { BIG[step].to_lowercase() } else { BIG[step].to_string() };
    if minor && c.notes[2] == 6 {
        s += "°";
    }
    s
}

/// Which step of the key a white or black key stands for.
pub fn step_of(key: u8) -> usize {
    [0, 7, 1, 8, 2, 3, 9, 4, 10, 5, 11, 6][key as usize % 12]
}

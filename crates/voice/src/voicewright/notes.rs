//! Notes that were found in the singing, and what the user wants done with them.

use super::track::{FINE, Track};
use wright_core::Shared;

/// Name of the table. What begins with "my" stays when another sound is loaded, because it
/// belongs to the song and not to the sound.
pub const TABLE: &str = "my notes";
/// A line drawn by hand: `count, place, note, place, note…`.
pub const LINE: &str = "my line";
pub const MOST: usize = 2048;
pub const SIZE: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// In quarter notes from the beginning of the song.
    pub from: f64,
    pub to: f64,
    /// What was sung, in the middle.
    pub sung: f32,
    pub target: f32,
    /// Vibrato: 1 as it was sung, 0 none.
    pub wobble: f32,
    /// The slow way up and down within the note, the same way.
    pub drift: f32,
    pub throat: f32,
    pub gain: f32,
    /// Seconds from the last note into this one.
    pub glide: f32,
    pub mute: bool,
    /// Somebody has changed it. Until then the automatic side takes care of it.
    pub mine: bool,
}

impl Note {
    pub fn new(from: f64, to: f64, sung: f32) -> Self {
        Self { from, to, sung, target: sung, wobble: 1.0, drift: 1.0, throat: 0.0, gain: 0.0, glide: 0.06, mute: false, mine: false }
    }

    pub fn write(&self, t: &mut [f32]) {
        let flags = self.mute as u8 as f32 + 2.0 * self.mine as u8 as f32;
        // Places as whole numbers and parts, because these numbers have only seven digits.
        t[..SIZE].copy_from_slice(&[
            self.from.floor() as f32,
            self.from.fract() as f32,
            (self.to - self.from) as f32,
            self.sung,
            self.target,
            self.wobble,
            self.drift,
            self.throat,
            self.gain,
            self.glide,
            flags,
        ]);
    }

    pub fn read(t: &[f32]) -> Self {
        let from = t[0] as f64 + t[1] as f64;
        let flags = t[10] as u8;
        Self {
            from,
            to: from + t[2] as f64,
            sung: t[3],
            target: t[4],
            wobble: t[5],
            drift: t[6],
            throat: t[7],
            gain: t[8],
            glide: t[9],
            mute: flags & 1 == 1,
            mine: flags & 2 == 2,
        }
    }

    /// How far the sound has to move at place `at`, where `now` is sung. `slow` is the pitch
    /// without its vibrato.
    pub fn shift(&self, now: f32, slow: f32) -> f32 {
        self.target - self.sung + (self.wobble - 1.0) * (now - slow) + (self.drift - 1.0) * (slow - self.sung)
    }
}

pub fn load(shared: &Shared) -> Vec<Note> {
    let t = shared.array(TABLE).unwrap_or_default();
    let count = t.first().map_or(0, |c| *c as usize).min(MOST);
    t.get(1..).unwrap_or(&[]).chunks_exact(SIZE).take(count).map(Note::read).collect()
}

/// Sorts and keeps the notes. Notes never overlap.
pub fn save(shared: &Shared, notes: &mut Vec<Note>) {
    notes.retain(|n| n.to - n.from > 0.004);
    notes.sort_by(|a, b| a.from.total_cmp(&b.from));
    for k in 1..notes.len() {
        let from = notes[k].from;
        if notes[k - 1].to > from {
            notes[k - 1].to = from;
        }
    }
    notes.retain(|n| n.to - n.from > 0.004);
    notes.truncate(MOST);
    let mut t = vec![0f32; 1 + notes.len() * SIZE];
    t[0] = notes.len() as f32;
    for (n, part) in notes.iter().zip(t[1..].chunks_exact_mut(SIZE)) {
        n.write(part);
    }
    if shared.array(TABLE).as_ref() != Some(&t) {
        shared.set_array(TABLE, t);
    }
}

/// Finds notes between two places of the track.
pub fn find(track: &Track, from: usize, to: usize) -> Vec<Note> {
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        if track.sung(i).note <= 0.0 {
            i += 1;
            continue;
        }
        // One stretch of singing. Two silent places are still part of it.
        let start = i;
        let mut last = i;
        // Nobody sings longer than this without breath, and the table of ways stays small.
        while i < to && i - last <= 2 && i - start < 8192 {
            if track.sung(i).note > 0.0 {
                last = i;
            }
            i += 1;
        }
        if last + 1 - start >= 5 {
            divide(track, start, last + 1, &mut out);
        }
    }
    out
}

/// The cheapest way through a table of quarter semitones, where every change costs something:
/// vibrato is not worth a change, a new note is.
fn divide(track: &Track, from: usize, to: usize, out: &mut Vec<Note>) {
    const LOW: f32 = 24.0;
    const COUNT: usize = 289;
    let state = |k: usize| LOW + k as f32 * 0.25;
    let n = to - from;
    let mut pitch = vec![0f32; n];
    let mut before = track.sung(from).note;
    for (k, p) in pitch.iter_mut().enumerate() {
        let s = track.sung(from + k).note;
        if s > 0.0 {
            before = s;
        }
        *p = before;
    }
    let mut cost = [0f32; COUNT];
    let mut came: Vec<u16> = Vec::with_capacity(n * COUNT);
    for p in &pitch {
        let best = (0..COUNT).min_by(|a, b| cost[*a].total_cmp(&cost[*b])).unwrap_or(0);
        let change = cost[best] + 4.0;
        for (k, c) in cost.iter_mut().enumerate() {
            let stay = *c <= change;
            came.push(if stay { k } else { best } as u16);
            let d = p - state(k);
            *c = if stay { *c } else { change } + (d * d).min(2.2);
        }
    }
    let mut k = (0..COUNT).min_by(|a, b| cost[*a].total_cmp(&cost[*b])).unwrap_or(0);
    let mut path = vec![0u16; n];
    for i in (0..n).rev() {
        path[i] = k as u16;
        k = came[i * COUNT + k] as usize;
    }
    // The ends slide, so the middle says which note was meant.
    let meant = |a: usize, b: usize| {
        let cut = ((b - a) / 5).min(12);
        let mut middle: Vec<f32> = pitch[a + cut..b - cut].to_vec();
        middle.sort_by(f32::total_cmp);
        let quarter = middle.len() / 4;
        let core = &middle[quarter..(middle.len() - quarter).max(quarter + 1)];
        core.iter().sum::<f32>() / core.len() as f32
    };
    // Beginning, end, and whether the sound was softer before it: then it is a note of its own
    // even if it is the same as the last.
    let mut parts: Vec<(usize, usize, bool)> = Vec::new();
    let (mut start, mut soft) = (0, false);
    for i in 1..=n {
        let dip = i > 4 && i + 5 < n && {
            let l = |j: usize| track.sung(from + j).level;
            let here = l(i);
            here + 0.14 < l(i - 4) && here + 0.14 < l(i + 4) && here <= l(i - 1) && here <= l(i + 1) && i - start > 8
        };
        if i == n || path[i] != path[i - 1] || dip {
            parts.push((start, i, soft));
            (start, soft) = (i, dip);
        }
    }
    // What is too short to be a note is the way to the next one, and what is hardly another
    // pitch is the same note, sung out of tune.
    let mut done: Vec<(usize, usize, bool)> = Vec::new();
    let mut k = 0;
    while k < parts.len() {
        let (a, b, soft) = parts[k];
        if b - a < 9 && k + 1 < parts.len() && !parts[k + 1].2 {
            parts[k + 1] = (a, parts[k + 1].1, soft);
        } else if let Some(last) = done.last_mut().filter(|l| !soft && (b - a < 9 || (meant(l.0, l.1) - meant(a, b)).abs() < 0.45)) {
            last.1 = b;
        } else if b - a >= 5 {
            done.push((a, b, soft));
        }
        k += 1;
    }
    for (a, b, _) in done {
        out.push(Note::new((from + a) as f64 / FINE, (from + b) as f64 / FINE, meant(a, b)));
    }
}

/// Adds notes where something was sung and no note is yet. While somebody still sings (`open`)
/// the last note may go on, so it is left for later.
pub fn fill(track: &Track, notes: &mut Vec<Note>, to: usize, open: bool) -> bool {
    let mut found = find(track, 0, to);
    if open && found.last().is_some_and(|n| (n.to * FINE) as usize + 4 >= to) {
        found.pop();
    }
    let before = notes.len();
    for f in found {
        let covered: f64 = notes.iter().map(|n| (n.to.min(f.to) - n.from.max(f.from)).max(0.0)).sum();
        if covered < 0.3 * (f.to - f.from) {
            // Neighbours keep their ends.
            let mut f = f;
            for n in &notes[..] {
                if n.from <= f.from && n.to > f.from {
                    f.from = n.to;
                }
                if n.from > f.from && n.from < f.to {
                    f.to = n.from;
                }
            }
            if f.to - f.from > 0.05 {
                notes.push(f);
            }
        }
    }
    notes.len() != before
}

/// Cuts a note in two. Each half gets the pitch that was sung in it.
pub fn split(track: &Track, notes: &mut Vec<Note>, k: usize, at: f64) -> bool {
    let n = notes[k];
    if at < n.from + 0.03 || at > n.to - 0.03 {
        return false;
    }
    let mean = |a: f64, b: f64| {
        let all: Vec<f32> = ((a * FINE) as usize..(b * FINE) as usize).map(|i| track.sung(i).note).filter(|p| *p > 0.0).collect();
        if all.is_empty() { n.sung } else { all.iter().sum::<f32>() / all.len() as f32 }
    };
    let move_by = n.target - n.sung;
    let (a, b) = (mean(n.from, at), mean(at, n.to));
    notes[k] = Note { to: at, sung: a, target: a + move_by, mine: true, ..n };
    notes.insert(k + 1, Note { from: at, sung: b, target: b + move_by, mine: true, glide: 0.03, ..n });
    true
}

/// Makes one note of a note and the one after it.
pub fn join(notes: &mut Vec<Note>, k: usize) -> bool {
    if k + 1 >= notes.len() || notes[k + 1].from - notes[k].to > 0.75 {
        return false;
    }
    let b = notes.remove(k + 1);
    let a = &mut notes[k];
    let (la, lb) = ((a.to - a.from) as f32, (b.to - b.from) as f32);
    let sung = (a.sung * la + b.sung * lb) / (la + lb);
    a.target = if la >= lb { a.target } else { b.target };
    a.sung = sung;
    a.to = b.to;
    a.mine = true;
    true
}

#[cfg(test)]
mod tests {
    use super::super::track::Place;
    use super::*;
    use crate::testing::{SONG, song};
    use std::sync::Arc;

    fn sung_track() -> Arc<Track> {
        let t = super::super::track::mine(&Arc::new(Shared::new(1)));
        // At 120 bpm a quarter note is half a second.
        for i in 0..14 * 64 {
            let at = i as f32 / 128.0;
            let note = song(at, false, 0.0);
            t.write(i, Place { note, level: if note > 0.0 { 0.8 } else { 0.1 }, heard: true });
        }
        t
    }

    #[test]
    fn every_note_of_the_song_is_found() {
        let notes = find(&sung_track(), 0, 14 * 64);
        for n in &notes {
            println!("{:.3} to {:.3}: {:.2}", n.from / 2.0, n.to / 2.0, n.sung);
        }
        assert_eq!(notes.len(), SONG.len());
        for (n, s) in notes.iter().zip(SONG) {
            assert!((n.from as f32 / 2.0 - s.0).abs() < 0.045 && (n.to as f32 / 2.0 - s.1).abs() < 0.045, "{n:?} {s:?}");
            assert!((n.sung - s.2 - s.3 / 100.0).abs() < 0.12, "{n:?} {s:?}");
        }
    }

    #[test]
    fn notes_are_split_joined_and_kept() {
        let t = sung_track();
        let shared = Shared::new(1);
        let mut notes = find(&t, 0, 14 * 64);
        let all = notes.clone();
        assert!(split(&t, &mut notes, 5, 6.0));
        assert_eq!(notes.len(), all.len() + 1);
        assert!(notes[5].to == 6.0 && notes[6].from == 6.0);
        assert!(join(&mut notes, 5));
        assert!((notes[5].sung - all[5].sung).abs() < 0.1 && notes[5].to == all[5].to);
        notes[2].target = 65.0;
        save(&shared, &mut notes);
        let back = load(&shared);
        assert_eq!(back.len(), notes.len());
        for (a, b) in back.iter().zip(&notes) {
            assert!((a.from - b.from).abs() < 1e-4 && a.target == b.target && a.mine == b.mine);
        }
        // Listening again does not add the same notes twice.
        assert!(!fill(&t, &mut notes, 14 * 64, false));
        let kept = notes.remove(4);
        assert!(
            fill(&t, &mut notes, 14 * 64, false) && notes.len() == all.len() && notes.iter().any(|n| (n.from - kept.from).abs() < 0.05)
        );
    }
}

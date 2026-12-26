//! What was sung where in the song. The sound writes it down while the host plays, the window
//! draws it, and the helper turns it into notes. Nobody ever waits for anybody.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use wright_core::Shared;

/// Places in one quarter note.
pub const FINE: f64 = 64.0;
/// Room for 512 bars of four quarters.
pub const PLACES: usize = 131_072;
/// Moments that the running display keeps.
pub const LIVE: usize = 1024;

/// What the singer did at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// MIDI note, 0 if no pitch was sung.
    pub note: f32,
    /// 0 to 1, in equal steps of decibels.
    pub level: f32,
    /// Whether anybody listened here.
    pub heard: bool,
}

fn pack(p: Place) -> u32 {
    if !p.heard {
        return 0;
    }
    1 << 31 | ((p.note.clamp(0.0, 127.9) * 128.0) as u32) << 8 | (p.level.clamp(0.0, 1.0) * 255.0) as u32
}

fn unpack(x: u32) -> Place {
    Place { note: (x >> 8 & 0x7fff) as f32 / 128.0, level: (x & 255) as f32 / 255.0, heard: x >> 31 == 1 }
}

pub struct Track {
    sung: Vec<AtomicU32>,
    /// What came out.
    out: Vec<AtomicU32>,
    /// The last seconds, whether the host plays or not.
    live: Vec<(AtomicU32, AtomicU32)>,
    pub head: AtomicUsize,
    /// One past the last place that was heard.
    pub end: AtomicUsize,
}

impl Track {
    fn new() -> Self {
        let empty = |n: usize| (0..n).map(|_| AtomicU32::new(0)).collect::<Vec<_>>();
        Self {
            sung: empty(PLACES),
            out: empty(PLACES),
            live: (0..LIVE).map(|_| Default::default()).collect(),
            head: AtomicUsize::new(0),
            end: AtomicUsize::new(0),
        }
    }

    pub fn sung(&self, i: usize) -> Place {
        self.sung.get(i).map_or(Place::default(), |x| unpack(x.load(Relaxed)))
    }

    pub fn out(&self, i: usize) -> Place {
        self.out.get(i).map_or(Place::default(), |x| unpack(x.load(Relaxed)))
    }

    pub fn write(&self, i: usize, p: Place) {
        if let Some(x) = self.sung.get(i) {
            x.store(pack(p), Relaxed);
            self.end.fetch_max(i + 1, Relaxed);
        }
    }

    pub fn write_out(&self, i: usize, p: Place) {
        if let Some(x) = self.out.get(i) {
            x.store(pack(p), Relaxed);
        }
    }

    pub fn push_live(&self, sung: Place, out: Place) {
        let h = self.head.load(Relaxed);
        let slot = &self.live[h % LIVE];
        slot.0.store(pack(sung), Relaxed);
        slot.1.store(pack(out), Relaxed);
        self.head.store(h + 1, Relaxed);
    }

    /// `ago` moments before now.
    pub fn live(&self, ago: usize) -> (Place, Place) {
        let h = self.head.load(Relaxed);
        if ago >= h.min(LIVE - 1) {
            return Default::default();
        }
        let slot = &self.live[(h - 1 - ago) % LIVE];
        (unpack(slot.0.load(Relaxed)), unpack(slot.1.load(Relaxed)))
    }

    pub fn forget(&self) {
        for x in self.sung.iter().chain(&self.out) {
            x.store(0, Relaxed);
        }
        self.end.store(0, Relaxed);
    }

    /// Average pitch around a place, for telling the drift of a note from its vibrato.
    pub fn slow(&self, i: usize, reach: usize) -> Option<f32> {
        let (mut sum, mut count) = (0.0, 0.0);
        let middle = self.sung(i).note;
        for k in i.saturating_sub(reach)..=i + reach {
            let p = self.sung(k);
            // A neighbour note is not part of the drift.
            if p.note > 0.0 && (middle == 0.0 || (p.note - middle).abs() < 1.4) {
                let w = 1.0 - (k as f32 - i as f32).abs() / (reach + 1) as f32;
                sum += w * p.note;
                count += w;
            }
        }
        (count > 0.0).then(|| sum / count)
    }

    /// As numbers for a table: stretches of `beginning, length, places…`.
    pub fn table(&self) -> Vec<f32> {
        let mut out = Vec::new();
        let end = self.end.load(Relaxed).min(PLACES);
        let mut i = 0;
        while i < end {
            if !self.sung(i).heard {
                i += 1;
                continue;
            }
            let start = i;
            out.extend([start as f32, 0.0]);
            let at = out.len();
            while i < end && self.sung(i).heard {
                let p = self.sung(i);
                // Twentieths of a semitone and 32 levels stay exact in this kind of number.
                out.push((p.note * 20.0).round() * 32.0 + (p.level * 31.0).round());
                i += 1;
            }
            out[at - 1] = (i - start) as f32;
        }
        out
    }

    pub fn read_table(&self, t: &[f32]) {
        let mut k = 0;
        while k + 2 <= t.len() {
            let (start, count) = (t[k] as usize, t[k + 1] as usize);
            for (j, x) in t[k + 2..].iter().take(count).enumerate() {
                let note = (x / 32.0).floor();
                self.write(start + j, Place { note: note / 20.0, level: (x - note * 32.0) / 31.0, heard: true });
            }
            k += 2 + count;
        }
    }
}

/// While nobody plays or looks, only what was heard is kept.
enum Kept {
    Whole(Arc<Track>),
    Heard(Vec<(u32, u32)>),
}

struct Entry {
    place: usize,
    owner: Option<Weak<Shared>>,
    track: Kept,
}

static ALL: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

fn find(place: usize, owner: Option<Weak<Shared>>) -> Arc<Track> {
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    all.retain(|e| e.owner.as_ref().is_none_or(|o| o.strong_count() > 0));
    if let Some(e) = all.iter_mut().find(|e| e.place == place) {
        if e.owner.is_none() {
            e.owner = owner.clone();
        }
        if let Kept::Heard(all) = &e.track {
            let track = Track::new();
            for (k, (sung, out)) in all.iter().enumerate() {
                track.sung[k].store(*sung, Relaxed);
                track.out[k].store(*out, Relaxed);
            }
            track.end.store(all.len(), Relaxed);
            e.track = Kept::Whole(Arc::new(track));
        }
        if let Kept::Whole(track) = &e.track {
            return track.clone();
        }
    }
    let track = Arc::new(Track::new());
    all.push(Entry { place, owner, track: Kept::Whole(track.clone()) });
    track
}

/// The track of this plugin, for its sound.
pub fn mine(shared: &Arc<Shared>) -> Arc<Track> {
    find(Arc::as_ptr(shared) as usize, Some(Arc::downgrade(shared)))
}

/// The sound of this plugin ends. Its track may be wanted again, but not all of its room.
pub fn leave(track: &Arc<Track>) {
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    all.retain(|e| e.owner.as_ref().is_none_or(|o| o.strong_count() > 0));
    if let Some(e) = all.iter_mut().find(|e| matches!(&e.track, Kept::Whole(t) if Arc::ptr_eq(t, track)))
        // Besides this list and the one who leaves there is nobody.
        && Arc::strong_count(track) == 2
    {
        let end = track.end.load(Relaxed).min(PLACES);
        e.track = Kept::Heard((0..end).map(|k| (track.sung[k].load(Relaxed), track.out[k].load(Relaxed))).collect());
    }
    all.shrink_to_fit();
}

/// The same for the window and the helper, who only see what is shared.
pub fn of(shared: &Shared) -> Arc<Track> {
    find(shared as *const Shared as usize, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_survives_being_saved() {
        let t = Track::new();
        for i in 100..400 {
            t.write(i, Place { note: if i % 50 < 40 { 60.0 + (i as f32 * 0.1).sin() } else { 0.0 }, level: 0.5, heard: true });
        }
        t.write(900, Place { note: 72.25, level: 1.0, heard: true });
        let u = Track::new();
        u.read_table(&t.table());
        for i in 0..1000 {
            let (a, b) = (t.sung(i), u.sung(i));
            assert!(a.heard == b.heard && (a.note - b.note).abs() < 0.04 && (a.level - b.level).abs() < 0.04, "{i}: {a:?} {b:?}");
        }
    }

    #[test]
    fn everybody_finds_the_same_track() {
        let s = Arc::new(Shared::new(1));
        let a = mine(&s);
        a.write(5, Place { note: 50.0, level: 1.0, heard: true });
        assert_eq!(of(&s).sung(5).note, 50.0);
    }
}

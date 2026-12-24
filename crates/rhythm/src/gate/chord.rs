//! Strings that ring along: whatever comes through the gate strikes a chord.

use wright_dsp::delay::Line;

pub const KINDS: &[&str] = &["Minor", "Major", "Suspended", "Minor 7", "Major 7", "Minor 9", "Fifths", "Octaves", "Held keys"];
pub const HELD: usize = 8;
const VOICES: usize = 5;
const NOTES: [[f32; VOICES]; 8] = [
    [0.0, 7.0, 12.0, 15.0, 19.0],
    [0.0, 7.0, 12.0, 16.0, 19.0],
    [0.0, 7.0, 12.0, 17.0, 19.0],
    [0.0, 7.0, 10.0, 15.0, 19.0],
    [0.0, 7.0, 11.0, 16.0, 19.0],
    [0.0, 10.0, 14.0, 15.0, 19.0],
    [0.0, 7.0, 12.0, 19.0, 24.0],
    [0.0, 12.0, 12.08, 24.0, 23.93],
];

pub fn notes(kind: usize, root: f32) -> [f32; VOICES] {
    NOTES[kind.min(7)].map(|n| n + root)
}

const BANKS: usize = 3;

#[derive(Clone)]
struct Bank {
    lines: Vec<[Line; 2]>,
    low: [[f32; 2]; VOICES],
    delay: [f32; VOICES],
    feed: [f32; VOICES],
    level: f32,
}

/// Three sets of strings: when the chord changes the next set is struck, and the old one may
/// ring out for a moment.
pub struct Chord {
    banks: Vec<Bank>,
    now: usize,
    notes: [f32; VOICES],
    pub ringing: bool,
}

impl Chord {
    pub fn new(rate: f32) -> Self {
        let longest = (rate / 24.0) as usize + 16;
        let bank = Bank {
            lines: (0..VOICES).map(|_| [Line::new(longest), Line::new(longest)]).collect(),
            low: [[0.0; 2]; VOICES],
            delay: [100.0; VOICES],
            feed: [0.0; VOICES],
            level: 0.0,
        };
        Self { banks: vec![bank; BANKS], now: 0, notes: [-1.0; VOICES], ringing: false }
    }

    pub fn clear(&mut self) {
        for b in &mut self.banks {
            b.lines.iter_mut().flatten().for_each(Line::clear);
            b.low = Default::default();
        }
    }

    /// `ring` in seconds until the strings have lost 60 dB, `dark` the share of the treble that
    /// stays each time around.
    pub fn set(&mut self, notes: [f32; VOICES], tune: impl Fn(f32) -> f32, ring: f32, dark: f32, rate: f32) {
        if notes != self.notes {
            self.notes = notes;
            self.now = (self.now + 1) % BANKS;
            let b = &mut self.banks[self.now];
            b.lines.iter_mut().flatten().for_each(Line::clear);
            b.low = Default::default();
        }
        for (k, b) in self.banks.iter_mut().enumerate() {
            for v in 0..VOICES {
                if k == self.now {
                    // The filter in the loop is late by itself, which would make the string flat.
                    let late = (1.0 - dark) / dark;
                    b.delay[v] = (rate / tune(self.notes[v]) - late).clamp(4.0, b.lines[v][0].longest() - 4.0);
                }
                b.feed[v] = 10f32.powf(-3.0 * b.delay[v] / (ring.max(0.02) * rate)).min(0.9995);
            }
        }
    }

    #[inline]
    pub fn tick(&mut self, x: [f32; 2], dark: f32, rate: f32) -> [f32; 2] {
        let mut out = [0f32; 2];
        let mut loud = 0f32;
        for (k, b) in self.banks.iter_mut().enumerate() {
            let live = k == self.now;
            // The set before goes within a tenth of a second.
            b.level += if live { (1.0 - b.level) * 0.01 } else { -b.level * 30.0 / rate };
            if !live && b.level < 1e-4 {
                continue;
            }
            for v in 0..VOICES {
                for side in 0..2 {
                    let y = b.lines[v][side].curve(b.delay[v] - 1.0);
                    let low = &mut b.low[v][side];
                    *low += (y - *low) * dark;
                    if low.abs() < 1e-18 {
                        *low = 0.0;
                    }
                    b.lines[v][side].push(*low * b.feed[v] + if live { x[side] } else { 0.0 });
                    // As loud as the sound that strikes it, however long it rings.
                    let g = (1.0 - b.feed[v] * b.feed[v]).sqrt() * 0.62;
                    // Neighbours sit a little to each side.
                    let place = if (v + side) % 2 == 0 { 1.12 } else { 0.86 };
                    out[side] += y * g * place * b.level;
                    loud = loud.max(low.abs());
                }
            }
        }
        self.ringing = loud > 1e-5;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_are_in_tune_and_ring_as_long_as_told() {
        let rate = 48_000.0;
        let dark = 0.6;
        let mut c = Chord::new(rate);
        let mut r = wright_dsp::Rng::new(2);
        c.set([57.0; VOICES], wright_dsp::hz, 1.0, dark, rate);
        let mut y = Vec::new();
        for i in 0..96_000 {
            let x = if i < 2400 { 0.3 * r.both() } else { 0.0 };
            y.push(c.tick([x; 2], dark, rate)[0] as f64);
        }
        let near = |f: f64| wright_dsp::spectrum::tone_level(&y[9600..38_400], f, rate as f64);
        let best: i32 = (-60..=60)
            .max_by(|a, b| near(220.0 * (*a as f64 / 1200.0).exp2()).total_cmp(&near(220.0 * (*b as f64 / 1200.0).exp2())))
            .unwrap();
        assert!(best.abs() <= 6, "{best} cents off");
        let level = |a: usize| 10.0 * (y[a..a + 4800].iter().map(|x| x * x).sum::<f64>()).log10();
        let lost = level(9600) - level(33_600);
        // Half a second is 30 dB; the treble goes faster.
        assert!((27.0..40.0).contains(&lost), "{lost}");
    }
}

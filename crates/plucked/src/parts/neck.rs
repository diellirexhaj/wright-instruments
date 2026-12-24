//! A finger on a string: which key it plays, how it slides, ties notes together, shakes and
//! bends. The string itself knows nothing about this.

pub const NO_KEY: u8 = 255;

#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub key: u8,
    pub ch: u8,
    /// Frequency of the note without bends, and of the open string.
    pub base: f32,
    pub open: f32,
    pub fret: f32,
    /// Keys that wait below the one that sounds.
    pub under: [u8; 4],
    pub held: bool,
    pub vel: f32,
    /// Seconds since something happened to it.
    pub age: f32,
    /// Semitones away from the note while it slides, and how fast that goes away.
    slide: f32,
    step: f32,
    to: f32,
    offset: f32,
    /// A string that swings far is a little sharp at first.
    pub tense: f32,
}

/// What happens to a string when a key goes up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Up {
    Nothing,
    /// An older key is still held: the string goes back to it.
    Back(u8),
    Gone,
}

impl Default for Finger {
    fn default() -> Self {
        Self {
            key: NO_KEY,
            ch: 0,
            base: 110.0,
            open: 110.0,
            fret: 0.0,
            under: [NO_KEY; 4],
            held: false,
            vel: 0.0,
            age: 9.0,
            slide: 0.0,
            step: 0.0,
            to: 0.0,
            offset: 0.0,
            tense: 0.0,
        }
    }
}

impl Finger {
    /// A new note that is plucked.
    pub fn put(&mut self, key: u8, ch: u8, fret: f32, base: f32, vel: f32) {
        *self = Self { key, ch, fret, base, vel, held: true, age: 0.0, open: self.open, tense: self.tense, ..Self::default() };
    }

    /// Begins `semis` away and arrives within so many samples.
    pub fn from(&mut self, semis: f32, samples: f32) {
        self.slide = semis;
        self.offset = semis;
        self.to = 0.0;
        self.step = -semis / samples.max(1.0);
    }

    /// Leaves the note.
    pub fn fall(&mut self, semis: f32, samples: f32) {
        self.to = semis;
        self.step = (semis - self.slide) / samples.max(1.0);
    }

    pub fn is_falling(&self) -> bool {
        self.to != 0.0
    }

    /// Goes on to another note on the same string. A slide takes `samples`, a hammer-on none.
    pub fn tie(&mut self, key: u8, base: f32, vel: f32, samples: Option<f32>) {
        self.under.rotate_right(1);
        self.under[0] = self.key;
        let semis = 12.0 * (base / self.base).log2();
        self.fret += semis;
        self.key = key;
        self.base = base;
        self.vel = vel;
        self.age = 0.0;
        self.to = 0.0;
        match samples {
            Some(n) => self.from(self.offset - semis, n),
            None => {
                self.slide = 0.0;
                self.offset = 0.0;
                self.step = 0.0;
            }
        }
    }

    pub fn up(&mut self, key: u8) -> Up {
        if let Some(k) = self.under.iter().position(|u| *u == key) {
            self.under.copy_within(k + 1.., k);
            self.under[3] = NO_KEY;
        }
        if !self.held || self.key != key {
            return Up::Nothing;
        }
        if self.under[0] != NO_KEY { Up::Back(self.under[0]) } else { Up::Gone }
    }

    /// After going back to `key`: forgets the note that was left.
    pub fn came_back(&mut self) {
        self.under.copy_within(2.., 0);
        self.under[2] = NO_KEY;
        self.under[3] = NO_KEY;
    }

    /// Moves on by `n` samples and says what the string has to sound at. Between frets there is
    /// nothing, unless the neck has none.
    pub fn pitch(&mut self, n: usize, rate: f32, semis: f32, frets: bool) -> f32 {
        let seconds = n as f32 / rate;
        self.age += seconds;
        self.tense *= 1.0 - (seconds / 0.11).min(1.0);
        if self.step != 0.0 {
            self.slide += self.step * n as f32;
            if (self.to - self.slide) * self.step <= 0.0 {
                self.slide = self.to;
                self.step = 0.0;
            }
        }
        let goal = if frets { self.slide.round() } else { self.slide };
        self.offset += (goal - self.offset) * if frets { 1.0 - (-seconds / 0.004).exp() } else { 1.0 };
        self.base * ((self.offset + semis) / 12.0).exp2() * (1.0 + self.tense)
    }

    pub fn shown_fret(&self) -> f32 {
        self.fret + self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_wait_below_each_other() {
        let mut f = Finger::default();
        f.put(40, 0, 0.0, 82.0, 0.8);
        f.tie(43, 98.0, 0.8, None);
        f.tie(45, 110.0, 0.8, Some(4800.0));
        assert_eq!(f.up(43), Up::Nothing);
        assert_eq!(f.up(45), Up::Back(40));
        // A slide on a neck without frets passes everything in between.
        let mut last = 0.0;
        for _ in 0..200 {
            let now = f.pitch(32, 48_000.0, 0.0, false);
            assert!(now >= last);
            last = now;
        }
        assert!((last - 110.0).abs() < 0.01);
    }
}

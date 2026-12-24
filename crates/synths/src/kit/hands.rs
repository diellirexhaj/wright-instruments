//! Which voice plays which key: many at once, one at a time, or tied together.

use wright_core::Slots;

pub const MODES: &[&str] = &["Many voices", "One voice", "One, tied"];

/// A note that a voice has to begin.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub voice: usize,
    pub key: u8,
    pub ch: u8,
    pub vel: f32,
    /// The voice goes on sounding and only changes its pitch.
    pub tied: bool,
    /// The key before, or NaN for the very first.
    pub before: f32,
}

pub struct Hands {
    pub slots: Slots,
    stack: [(u8, u8, f32); 32],
    n: usize,
    last: f32,
    voices: usize,
}

impl Hands {
    /// At most 64 voices.
    pub fn new(voices: usize) -> Self {
        Self { slots: Slots::new(voices.min(64)), stack: [(0, 0, 0.0); 32], n: 0, last: f32::NAN, voices: voices.min(64) }
    }

    fn forget(&mut self, key: u8, ch: u8) -> bool {
        let top = self.n > 0 && (self.stack[self.n - 1].0, self.stack[self.n - 1].1) == (key, ch);
        let mut m = 0;
        for k in 0..self.n {
            if (self.stack[k].0, self.stack[k].1) != (key, ch) {
                self.stack[m] = self.stack[k];
                m += 1;
            }
        }
        self.n = m;
        top
    }

    pub fn on(&mut self, key: u8, ch: u8, vel: f32, mode: usize, limit: usize) -> Start {
        let held = self.n > 0;
        self.forget(key, ch);
        if self.n == self.stack.len() {
            self.stack.copy_within(1.., 0);
            self.n -= 1;
        }
        self.stack[self.n] = (key, ch, vel);
        self.n += 1;
        let before = std::mem::replace(&mut self.last, key as f32);
        if mode == 0 {
            let voice = self.slots.on(key, ch, false, limit);
            return Start { voice, key, ch, vel, tied: false, before };
        }
        let sounding = self.slots.get(0).sounding;
        self.slots.on(key, ch, false, 1);
        Start { voice: 0, key, ch, vel, tied: mode >= 2 && held && sounding, before }
    }

    /// Returns the voices that have to fall silent, one bit for each, and the note that comes
    /// back because its key is still down.
    pub fn off(&mut self, key: u8, ch: u8, mode: usize) -> (u64, Option<Start>) {
        let top = self.forget(key, ch);
        let mut done = 0u64;
        if mode > 0 && self.n > 0 {
            if !top {
                return (0, None);
            }
            let (key, ch, vel) = self.stack[self.n - 1];
            let before = std::mem::replace(&mut self.last, key as f32);
            self.slots.on(key, ch, false, 1);
            return (0, Some(Start { voice: 0, key, ch, vel, tied: mode >= 2, before }));
        }
        self.slots.off(key, ch, |i| done |= 1 << i);
        (done, None)
    }

    pub fn sustain(&mut self, on: bool) -> u64 {
        let mut done = 0u64;
        self.slots.set_sustain(on, |i| done |= 1 << i);
        done
    }

    pub fn sostenuto(&mut self, on: bool) -> u64 {
        let mut done = 0u64;
        self.slots.set_sostenuto(on, |i| done |= 1 << i);
        done
    }

    pub fn clear(&mut self) {
        self.n = 0;
        for i in 0..self.voices {
            self.slots.done(i);
        }
        self.slots.sustain = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_voice_goes_back_to_the_key_that_is_still_down() {
        let mut h = Hands::new(8);
        assert!(!h.on(60, 0, 0.8, 2, 8).tied);
        let b = h.on(64, 0, 0.8, 2, 8);
        assert!(b.tied && b.voice == 0 && b.before == 60.0);
        let (done, back) = h.off(64, 0, 2);
        assert_eq!((done, back.map(|b| b.key)), (0, Some(60)));
        assert_eq!(h.off(60, 0, 2).0, 1);
        // It has faded out, which the engine says.
        h.slots.done(0);
        let two = [h.on(50, 0, 0.5, 0, 8).voice, h.on(52, 0, 0.5, 0, 8).voice];
        assert_ne!(two[0], two[1]);
        assert_eq!(h.sustain(true), 0);
        assert_eq!(h.off(50, 0, 0).0, 0);
        assert_eq!(h.sustain(false), 1 << two[0]);
    }
}

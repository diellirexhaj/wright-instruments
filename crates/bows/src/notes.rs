//! Which notes are held, and whether a new key begins a new note or leads a sounding one on.

pub const NOTES: usize = 24;
pub const VOICES: &[&str] = &["Chords", "One line", "Lines and chords"];
pub const PEDALS: &[&str] = &["Holds notes", "Joins notes"];

#[derive(Clone, Copy, Debug, Default)]
pub struct Note {
    pub on: bool,
    pub key: u8,
    pub ch: u8,
    pub vel: f32,
    /// The key is down, or the pedal holds it.
    pub down: bool,
    pub kept: bool,
    pub t: f32,
    /// Loudness it starts from, and how warm the player was then.
    pub from: f32,
    pub heat: f32,
    pub players: u8,
    pub gain: f32,
    pub age: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Begin(usize),
    /// The note goes on from the key it had.
    Lead(usize, u8),
    Finish(usize),
}

/// A few orders without memory from the heap.
#[derive(Clone, Copy, Debug)]
pub struct Orders {
    list: [Order; NOTES + 2],
    n: usize,
}

impl Orders {
    fn none() -> Self {
        Self { list: [Order::Finish(0); NOTES + 2], n: 0 }
    }

    fn add(&mut self, o: Order) {
        if self.n < self.list.len() {
            self.list[self.n] = o;
            self.n += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Order> + '_ {
        self.list[..self.n].iter().copied()
    }
}

/// How keys are understood.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// An entry of [`VOICES`].
    pub voices: usize,
    pub sustain: bool,
    /// The pedal joins notes instead of holding them.
    pub joins: bool,
    /// Seconds since the last key; keys closer than 45 ms are a chord.
    pub since: f32,
    /// Plucked or bounced notes cannot be led on.
    pub leads: bool,
}

pub struct Notes {
    pub all: [Note; NOTES],
    held: Vec<u8>,
    clock: u64,
}

impl Default for Notes {
    fn default() -> Self {
        Self { all: [Note::default(); NOTES], held: Vec::with_capacity(130), clock: 0 }
    }
}

impl Notes {
    pub fn clear(&mut self) {
        self.all = [Note::default(); NOTES];
        self.held.clear();
    }

    pub fn on(&mut self, key: u8, ch: u8, vel: f32, m: &Manner) -> Orders {
        let mut out = Orders::none();
        self.held.retain(|k| *k != key);
        if self.held.len() < 128 {
            self.held.push(key);
        }
        self.clock += 1;
        let reach = match m.voices {
            0 => -1.0,
            1 => 200.0,
            _ if m.since > 0.045 && (m.joins || !m.sustain) => 9.0,
            _ => -1.0,
        };
        let far = |n: &Note| (n.key as f32 - key as f32).abs();
        let from = (0..NOTES)
            .filter(|i| self.all[*i].on && self.all[*i].down && far(&self.all[*i]) <= reach)
            .min_by(|a, b| far(&self.all[*a]).total_cmp(&far(&self.all[*b])));
        if let (Some(i), true) = (from, m.leads) {
            let n = &mut self.all[i];
            let old = std::mem::replace(&mut n.key, key);
            n.ch = ch;
            n.vel = vel;
            n.kept = false;
            n.age = self.clock;
            out.add(Order::Lead(i, old));
            return out;
        }
        if m.voices == 1 {
            for i in 0..NOTES {
                if self.all[i].on && self.all[i].down {
                    self.all[i].down = false;
                    out.add(Order::Finish(i));
                }
            }
        }
        let i =
            (0..NOTES).find(|i| !self.all[*i].on).or_else(|| (0..NOTES).min_by_key(|i| (self.all[*i].down, self.all[*i].age))).unwrap_or(0);
        self.all[i] = Note { on: true, key, ch, vel, down: true, gain: 1.0, age: self.clock, ..Note::default() };
        out.add(Order::Begin(i));
        out
    }

    pub fn off(&mut self, key: u8, m: &Manner) -> Orders {
        let mut out = Orders::none();
        self.held.retain(|k| *k != key);
        for i in 0..NOTES {
            let n = self.all[i];
            if !n.on || !n.down || n.kept || n.key != key {
                continue;
            }
            if m.voices == 1
                && m.leads
                && let Some(back) = self.held.last().copied()
            {
                self.all[i].key = back;
                out.add(Order::Lead(i, key));
            } else if m.sustain && !m.joins {
                self.all[i].kept = true;
            } else {
                self.all[i].down = false;
                out.add(Order::Finish(i));
            }
        }
        out
    }

    /// The pedal went up.
    pub fn release(&mut self) -> Orders {
        let mut out = Orders::none();
        for i in 0..NOTES {
            if self.all[i].on && self.all[i].kept {
                self.all[i].kept = false;
                self.all[i].down = false;
                out.add(Order::Finish(i));
            }
        }
        out
    }

    pub fn sounding(&self) -> usize {
        self.all.iter().filter(|n| n.on && n.down).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Manner = Manner { voices: 2, sustain: false, joins: false, since: 0.5, leads: true };

    #[test]
    fn a_line_goes_on_and_a_chord_begins() {
        let mut n = Notes::default();
        assert_eq!(n.on(60, 0, 0.5, &FREE).iter().next(), Some(Order::Begin(0)));
        assert_eq!(n.on(62, 0, 0.5, &FREE).iter().next(), Some(Order::Lead(0, 60)));
        assert_eq!(n.on(65, 0, 0.5, &Manner { since: 0.01, ..FREE }).iter().next(), Some(Order::Begin(1)));
        assert_eq!(n.on(80, 0, 0.5, &FREE).iter().next(), Some(Order::Begin(2)), "too far for one hand");
        assert_eq!(n.off(60, &FREE).iter().count(), 0, "the first key was left behind");
        assert_eq!(n.off(62, &FREE).iter().next(), Some(Order::Finish(0)));
        assert_eq!(n.sounding(), 2);
    }

    #[test]
    fn one_line_goes_back_to_the_key_that_is_still_down() {
        let mut n = Notes::default();
        let one = Manner { voices: 1, ..FREE };
        n.on(60, 0, 0.5, &one);
        n.on(67, 0, 0.5, &one);
        assert_eq!(n.off(67, &one).iter().next(), Some(Order::Lead(0, 67)));
        assert_eq!(n.all[0].key, 60);
        assert_eq!(n.off(60, &one).iter().next(), Some(Order::Finish(0)));
    }

    #[test]
    fn the_pedal_keeps_notes() {
        let mut n = Notes::default();
        let held = Manner { voices: 0, sustain: true, ..FREE };
        n.on(60, 0, 0.5, &held);
        assert_eq!(n.off(60, &held).iter().count(), 0);
        assert_eq!(n.release().iter().next(), Some(Order::Finish(0)));
    }
}

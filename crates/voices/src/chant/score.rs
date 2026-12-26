//! What a mouth does during one word: a short list of places it moves to. Where it is at any
//! moment can be calculated directly, so a word can start in its middle, stand still, repeat
//! itself or run backwards, and no recording of it is needed.

use super::speech::{self, Kind, PARTS, Pose, Syllable, phone};
use crate::lanes::two_to;

/// What moves. Frequencies are logarithms to the base two, for a man of ordinary size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub f: [f32; 3],
    /// Loudness of the voice, of breath in the throat, of hiss at the lips or teeth.
    pub voice: f32,
    pub air: f32,
    pub hiss: f32,
    pub hiss_hz: f32,
    pub hiss_q: f32,
    pub nose: f32,
    pub zero: f32,
    /// 1 while a vowel sounds, which is when the mouth of the window may take over.
    pub open: f32,
}

pub const REST: Shape =
    Shape { f: [8.96, 10.55, 11.29], voice: 0.0, air: 0.0, hiss: 0.0, hiss_hz: 12.0, hiss_q: 1.0, nose: 0.0, zero: 10.0, open: 0.0 };

#[inline]
fn go(a: f32, b: f32, left: f32) -> f32 {
    b + (a - b) * left
}

impl Shape {
    /// `f` and `a` say how much of the way from `self` to `to` is left, for the places and for
    /// the loudness.
    #[inline]
    fn toward(&self, to: &Shape, f: f32, a: f32) -> Shape {
        Shape {
            f: [go(self.f[0], to.f[0], f), go(self.f[1], to.f[1], f), go(self.f[2], to.f[2], f)],
            voice: go(self.voice, to.voice, a),
            air: go(self.air, to.air, a),
            hiss: go(self.hiss, to.hiss, a),
            hiss_hz: go(self.hiss_hz, to.hiss_hz, a),
            hiss_q: go(self.hiss_q, to.hiss_q, a),
            nose: go(self.nose, to.nose, f),
            zero: go(self.zero, to.zero, f),
            open: go(self.open, to.open, f),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Move {
    at: f32,
    /// Speed of the mouth and of the loudness.
    quick: [f32; 2],
    from: Shape,
    to: Shape,
}

const MOVES: usize = 24;

#[derive(Clone, Debug)]
pub struct Score {
    moves: [Move; MOVES],
    n: usize,
    /// Seconds until everything is said, at normal speed.
    pub end: f32,
    /// While a key is held the word stays between these moments, which are the same for a vowel
    /// and different for a tongue that rolls.
    pub hold: (f32, f32),
    /// Middle of the vowel.
    pub heart: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Say {
    /// Loudness of the consonants.
    pub speak: f32,
    /// Seconds of the vowel when the word is not held.
    pub vowel: f32,
    /// The vowel of the window: tongue, jaw, lips.
    pub own: (f32, f32, f32),
}

/// Formants of a vowel: tongue 0 to 1 from the back, jaw 0 to 1 from closed. The third is a
/// factor for the third of the throat.
pub fn vowel(x: f32, y: f32, round: f32) -> [f32; 3] {
    // 290 Hz times 2.41 to the power of `y`. The second runs from 600 * 1.8^(y^1.3) at the back to
    // 1950 * 0.641^y in front, all as powers of two.
    let f1 = 290.0 * two_to(y * 1.269_033_1);
    let back = 9.228_819 + y.max(0.0).powf(1.3) * 0.847_996_9;
    let front = 10.929_258 - y * 0.641_603_75;
    let f2 = two_to(back + (front - back) * x) * (1.0 - 0.18 * round * x);
    [f1 * (1.0 - 0.04 * round), f2.max(f1 + 180.0), 1.0 + 0.09 * x * (1.0 - y) - 0.10 * round * x]
}

pub fn open_at((x, y, round): (f32, f32, f32)) -> Shape {
    let f = vowel(x, y, round);
    Shape { f: [f[0].log2(), f[1].log2(), (2650.0 * f[2]).log2()], voice: 1.0, open: 1.0, ..REST }
}

/// `before` is where the mouth was, for the formants that a consonant leaves alone.
fn of_pose(p: &Pose, before: &Shape, speak: f32) -> Shape {
    let f = |j: usize| if p.f[j] > 0.0 { p.f[j].log2() } else { before.f[j] };
    Shape {
        f: [f(0), f(1), f(2)],
        voice: p.voice,
        air: p.air * speak,
        hiss: p.hiss * speak,
        hiss_hz: p.hiss_hz.log2(),
        hiss_q: p.hiss_q,
        nose: p.nose,
        zero: p.zero.log2(),
        open: 0.0,
    }
}

impl Default for Score {
    fn default() -> Self {
        Self { moves: [Move { at: 0.0, quick: [50.0; 2], from: REST, to: REST }; MOVES], n: 1, end: 0.0, hold: (0.0, 0.0), heart: 0.0 }
    }
}

impl Score {
    fn put(&mut self, at: f32, to: Shape, slow: [f32; 2]) {
        let from = if self.n == 0 { REST } else { self.at(at) };
        // A list that is full keeps its last place for what comes last.
        let k = self.n.min(MOVES - 1);
        self.moves[k] = Move { at, quick: slow.map(|s| 1.0 / s.max(1e-4)), from, to };
        self.n = k + 1;
    }

    /// Where the mouth is `t` seconds after the beginning.
    #[inline]
    pub fn at(&self, t: f32) -> Shape {
        let mut k = 0;
        while k + 1 < self.n && self.moves[k + 1].at <= t {
            k += 1;
        }
        let m = &self.moves[k];
        let d = (t - m.at).max(0.0);
        m.from.toward(&m.to, two_to(-std::f32::consts::LOG2_E * d * m.quick[0]), two_to(-std::f32::consts::LOG2_E * d * m.quick[1]))
    }

    /// Writes the moves for a syllable.
    pub fn write(&mut self, s: &Syllable, say: &Say) {
        self.n = 0;
        let vowel_of = |id: u8| match phone(id).kind {
            Kind::Vowel(x, y, round) if id > 0 => open_at((x, y, round)),
            _ => open_at(say.own),
        };
        let first = if speech::is_vowel(s[3]) { vowel_of(s[3]) } else { REST };
        // The mouth is ready before the sound begins.
        let mut last = Shape { voice: 0.0, ..first };
        let mut t = 0.0;
        let word: [&[u8]; 2] = [&s[..3], &s[5..PARTS]];
        for id in word[0].iter().filter(|id| **id > 0) {
            t = self.consonant(*id, t, &mut last, say, 1.0);
        }
        // What is held.
        if speech::is_vowel(s[3]) {
            let glides = s[4] > 0;
            if self.n == 0 {
                self.put(0.0, last, [0.02, 0.009]);
                self.moves[0].from = last;
            }
            self.put(t, first, [0.021, 0.008]);
            let long = say.vowel * if glides { 0.52 } else { 1.0 };
            self.heart = t + 0.5 * long;
            self.hold = (t + long.min(0.16), t + long.min(0.16));
            t += long;
            last = first;
            if glides {
                let second = vowel_of(s[4]);
                self.put(t, second, [0.045, 0.02]);
                t += (say.vowel * 0.48).max(0.05);
                last = second;
            }
        } else if let Kind::Consonant(poses) = phone(s[3]).kind {
            let start = t;
            if poses.len() > 3 {
                // A tongue that rolls: whole rounds of it.
                let round: f32 = poses[1..].iter().map(|p| p.secs).sum();
                let rounds = (say.vowel / round).round().clamp(1.0, 3.0) as usize;
                for _ in 0..rounds {
                    for p in &poses[1..] {
                        self.put(t, of_pose(p, &last, say.speak), [0.004, 0.004]);
                        t += p.secs;
                    }
                }
                self.hold = (t - round, t);
            } else {
                let p = &poses[0];
                let mut to = of_pose(p, &last, say.speak);
                if p.voice > 0.0 {
                    to.voice = to.voice.max(0.6);
                }
                self.put(t, to, [0.02, 0.010]);
                last = to;
                t += say.vowel;
                self.hold = (t, t);
            }
            self.heart = 0.5 * (start + t);
        }
        for id in word[1].iter().filter(|id| **id > 0) {
            t = self.consonant(*id, t, &mut last, say, 1.2);
        }
        if s[5] > 0 {
            // Nothing is left of the voice after the last consonant.
            self.put(t, Shape { voice: 0.0, air: 0.0, hiss: 0.0, ..last }, [0.03, 0.022]);
            t += 0.07;
        }
        self.end = t.max(0.02);
        self.hold.1 = self.hold.1.min(self.end);
        self.hold.0 = self.hold.0.min(self.hold.1);
    }

    fn consonant(&mut self, id: u8, start: f32, last: &mut Shape, say: &Say, slow: f32) -> f32 {
        let mut t = start;
        if let Kind::Consonant(poses) = phone(id).kind {
            for p in poses {
                let to = of_pose(p, last, say.speak);
                self.put(t, to, if p.quick { [0.0022, 0.0018] } else { [0.011, 0.008] });
                *last = to;
                t += p.secs * slow;
            }
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAY: Say = Say { speak: 1.0, vowel: 0.2, own: (0.3, 1.0, 0.0) };

    #[test]
    fn a_word_can_be_read_at_any_moment() {
        let mut s = Score::default();
        s.write(&speech::syllable("hey"), &SAY);
        assert!(s.end > 0.25 && s.end < 0.6, "{}", s.end);
        assert!(s.at(0.03).voice < 0.05 && s.at(0.03).air > 0.4, "it begins with breath");
        let e = s.at(s.heart);
        assert!(e.voice > 0.95 && (e.f[1].exp2() - 1700.0).abs() < 250.0, "{e:?}");
        // The same moment gives the same mouth, in whatever order it is asked.
        let a = s.at(0.11);
        let _ = s.at(0.3);
        assert_eq!(s.at(0.11), a);
        assert!(s.at(s.end).voice < 0.1);
    }

    #[test]
    fn nothing_jumps_between_two_moves() {
        for word in ["hey", "skrrt", "yeah", "brr", "strengths", "uh", "mm", "whats"] {
            let mut s = Score::default();
            s.write(&speech::syllable(word), &SAY);
            let mut t = 0.0;
            while t < s.end {
                let (a, b) = (s.at(t), s.at(t + 0.0001));
                assert!((a.voice - b.voice).abs() < 0.08 && (a.f[1] - b.f[1]).abs() < 0.1, "{word} at {t}");
                t += 0.0001;
            }
        }
    }
}

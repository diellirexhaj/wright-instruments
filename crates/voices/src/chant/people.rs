//! One mouth: whose it is, where in the word it is, and what its folds and throat do now.

use super::folds::{Drive, HOLLOW, POLES, SAW, SHAPES, Work, open_part, table};
use super::score::{Score, Shape};
use crate::lanes::{loud, sine, two_to};
use wright_dsp::{Pole, Rng, corner, glide, mix, soft, span};

pub const SOURCES: &[&str] = &["Voice", "Whisper", "Saw wave", "Hollow wave"];

/// Everything a slice needs to know from the window.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub unlike: f32,
    /// Half tones by which the whole throat is smaller.
    pub size: f32,
    pub source: usize,
    pub effort: f32,
    pub breath: f32,
    pub bright: f32,
    pub human: f32,
    /// The mouth of the window, and how much it takes over.
    pub mouth: Shape,
    pub own: f32,
    pub speed: f32,
    pub held: bool,
    pub from: (f32, f32),
    pub ends: (f32, f32),
    pub tuned: f32,
    pub vibrato: (f32, f32, f32),
    pub env: [f32; 4],
    pub touch: f32,
    pub scatter: f32,
    /// The cutter decides when it is silent, so a word does not have to end by itself.
    pub cut: bool,
}

/// What the note tells its mouths.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub key: f32,
    pub vel: f32,
    pub down: bool,
    pub level: f32,
    /// Smaller throat for this word, in half tones, and faster by the same factor.
    pub size: f32,
    pub follow: f32,
    pub first: f32,
    pub back: bool,
    pub shake: f32,
    /// Repeats are still to come.
    pub stays: bool,
}

#[derive(Clone)]
pub struct Mouth {
    pub busy: bool,
    pub note: usize,
    /// Which of the two words of the note is said.
    pub which: usize,
    /// Seconds until the next word begins, 0 if none waits.
    pub wait: f32,
    pub t: f32,
    pub apart: f32,
    pub share: f32,
    pub at: (f32, f32),
    pub late: f32,
    /// -1 is a man, 1 a woman.
    pub sex: f32,
    pub own: [f32; 6],
    press: f32,
    rising: bool,
    ended: f32,
    since: f32,
    pitch: f32,
    phase: f32,
    drift: Pole,
    lean: f32,
    fresh: bool,
    pub level: f32,
    pub shown: Shape,
    pub place: f32,
    pub rng: Rng,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Mouth {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed * 37 + 11);
        Self {
            busy: false,
            note: 0,
            which: 0,
            wait: 0.0,
            t: 0.0,
            apart: 0.0,
            share: 1.0,
            at: (1.0, 1.0),
            late: 0.0,
            sex: 0.0,
            own: std::array::from_fn(|_| rng.bell()),
            press: 0.0,
            rising: true,
            ended: 0.0,
            since: 0.0,
            pitch: 60.0,
            phase: rng.unit(),
            drift: Pole::default(),
            lean: 0.0,
            fresh: true,
            level: 0.0,
            shown: super::score::REST,
            place: 0.0,
            rng,
        }
    }

    pub fn silence(&mut self) {
        self.busy = false;
        self.press = 0.0;
        self.level = 0.0;
        self.wait = 0.0;
        self.fresh = true;
    }

    /// Starts the word of the note from its beginning, now.
    pub fn begin(&mut self, which: usize) {
        self.which = which;
        self.wait = 0.0;
        self.t = 0.0;
        self.since = 0.0;
        self.ended = 0.0;
        self.press *= 0.2;
        self.rising = true;
        self.lean = self.rng.bell();
    }

    /// Fills column `s` of the work of eight mouths. Returns false when nothing is left to say.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn sing(
        &mut self,
        w: &mut Work,
        s: usize,
        n: usize,
        score: &Score,
        told: &Told,
        st: &Style,
        hz: impl Fn(f32) -> f32,
        rate: f32,
    ) -> bool {
        let dt = n as f32 / rate;
        let per = rate / n as f32;
        self.since += dt;

        // Where in the word.
        let hold = st.held && told.down;
        let quick = st.speed * told.follow * (1.0 + 0.09 * st.unlike * self.own[5]);
        let (now, over) = if told.back { (score.end - told.first - self.t, -1.0) } else { (told.first + self.t, 1.0) };
        let gone = if told.back { now <= 0.0 } else { now >= score.end };
        let (h0, h1) = score.hold;
        let there = hold && if told.back { now <= h1 } else { now >= h1 };
        if there && h1 - h0 > 0.01 {
            // The tongue rolls on.
            let inside = (now - h0).rem_euclid(h1 - h0) + h0 + over * dt * quick;
            self.t = if told.back { score.end - told.first - inside } else { inside - told.first };
        } else if there {
            self.t = if told.back { score.end - told.first - h1 } else { h1 - told.first };
        } else if !gone {
            self.t += dt * quick;
        }
        let now = now.clamp(0.0, score.end);
        self.place = now / score.end.max(0.01);
        let mut m = score.at(now);
        self.shown = m;
        let own = st.own * m.open;
        if own > 0.0 {
            for k in 0..3 {
                m.f[k] = mix(m.f[k], st.mouth.f[k], own);
            }
        }

        // Pressure of the breath: rises, falls to what is held, and ends with the word.
        let over = if st.cut { !told.down } else { !hold && gone };
        let [attack, decay, sustain, release] = st.env;
        let was = self.press;
        if over {
            self.ended += dt;
            self.press -= self.press * glide(release * 0.35, per);
        } else if self.rising {
            self.press += (1.12 - self.press) * glide(attack * 0.5, per);
            if self.press >= 1.0 {
                self.press = 1.0;
                self.rising = false;
            }
        } else {
            self.press += (sustain - self.press) * glide(decay * 0.4, per);
        }
        let press = self.press;

        // Pitch: from where it comes, how it shouts, where it ends, and the hand of a human.
        let e = mix(0.85, told.vel, st.touch).clamp(0.02, 1.0);
        let shout = st.effort;
        let at = now / quick.max(0.05);
        let end = if st.held || st.cut {
            smooth(self.ended / st.ends.1.max(0.01))
        } else {
            smooth(1.0 - (score.end - now) / quick.max(0.05) / st.ends.1.max(0.01))
        };
        let come = 1.0 - smooth(at / st.from.1.max(0.004));
        self.drift.0 += -self.drift.0 * glide(0.6, per) + self.rng.bell() * dt.sqrt() * 1.5;
        self.phase = (self.phase + dt * st.vibrato.1 * (1.0 + 0.06 * self.own[4])).fract();
        let sway = st.vibrato.0 * smooth((self.since - st.vibrato.2) / 0.35 + 0.0) * sine(self.phase);
        let natural = st.human * (0.07 * self.drift.0 + (0.05 + 0.45 * shout) * self.lean * told.shake);
        let key = told.key
            + self.apart
            + come * (st.from.0 - 2.6 * shout * (1.0 + 0.3 * self.own[3]))
            + end * (st.ends.0 - 1.6 * shout)
            + sway * (1.0 + 0.2 * self.own[2])
            + natural
            + self.own[3] * st.scatter;
        let wanted = key + (key.round() - key) * st.tuned;
        // The jumps of a corrected voice take a few milliseconds.
        self.pitch = if self.fresh || st.tuned <= 0.0 { wanted } else { self.pitch + (wanted - self.pitch) * glide(0.003, per) };
        self.fresh = false;
        let f0 = hz(self.pitch).clamp(16.0, rate * 0.2);

        // Folds: soft voices are loose and lose air, loud ones snap shut.
        let force = (0.25 + 0.55 * e * (0.5 + 0.5 * press) + 0.55 * (shout - 0.35)).clamp(0.0, 1.2);
        let woman = 0.5 + 0.5 * self.sex;
        let loose = (0.30 + 0.14 * woman + 0.42 * (0.55 - force) + 0.35 * st.breath + 0.05 * self.own[4]).clamp(0.0, 1.0);
        let shape = loose * (SHAPES - 1) as f32;
        let (a, b, blend) = match st.source {
            2 => (SAW, SAW, 0.0),
            3 => (HOLLOW, HOLLOW, 0.0),
            _ => (shape as usize, (shape as usize + 1).min(SHAPES - 1), shape.fract()),
        };
        let turn = f0 / rate;
        let above = mix(0.94, 1.13, woman) * (1.0 + 0.04 * st.unlike * self.own[2]);
        let synth = st.source > 1;
        let dark = 1000.0 * two_to(3.2 * force + 1.6 * st.bright - 0.9 * st.breath) * above * if synth { 2.0 } else { 1.0 };
        let whisper = st.source == 1;
        let airy = if whisper { 1.0 } else { 0.6 * st.breath * st.breath };
        w.drive[s] = Drive {
            waves: [table(a, turn), table(b, turn)],
            blend,
            turn,
            open: open_part(shape),
            cut: corner(dark.min(rate * 0.45), rate),
            voiced: if whisper { 0.0 } else { 1.0 - 0.8 * st.breath.powi(3) } * m.voice,
            air: (0.010 + 0.030 * loose * loose + 0.30 * airy) * m.voice + 0.30 * m.air,
            was,
            step: (press - was) / n as f32,
        };
        w.on[s] = true;

        // Throat, mouth and nose.
        let big = two_to((st.size + told.size + 0.9 * st.unlike * self.own[1]) / 12.0);
        // Whoever shouts opens the jaw.
        let jaw = 1.0 + 0.16 * shout * m.open;
        let mut f = [
            two_to(m.f[0]) * mix(0.95, 1.16, woman) * jaw * (1.0 + 0.05 * st.unlike * self.own[0]),
            two_to(m.f[1]) * mix(0.97, 1.14, woman) * (1.0 + 0.05 * st.unlike * self.own[1]),
            two_to(m.f[2]) * above,
        ];
        let (mut b1, mut b2, b3) = (64.0 + 0.045 * f[0], 74.0 + 0.022 * f[1], 100.0 + 0.012 * f[2]);
        b1 *= 1.0 + 1.2 * loose * st.breath + 0.8 * m.nose;
        b2 *= 1.0 + 0.8 * m.nose;
        // High voices open the mouth until the first resonance meets the note (Sundberg).
        if f0 * 1.04 > f[0] * big && m.nose < 0.5 {
            f[0] = (f0 * 1.04 / big).min(1300.0);
            f[1] = f[1].max(f[0] + 260.0);
        }
        let top = rate * 0.47;
        let places: [(f32, f32); POLES] = [
            (f[0], b1),
            (f[1], b2),
            (f[2], b3),
            (3420.0 * above, 150.0),
            (4350.0 * above, 230.0),
            (5600.0 * above, 420.0),
            (7300.0 * above, 850.0),
            // Pole of the nose; the zero lies on it when the nose is closed.
            (two_to(m.zero), 120.0),
        ];
        for (p, (hz, wide)) in places.into_iter().enumerate() {
            w.places[p][0][s] = (hz * if p == 5 || p == 6 { big.sqrt() } else { big }).clamp(60.0, top);
            w.places[p][1][s] = wide * big.max(0.6);
        }
        w.places[POLES][0][s] = (two_to(m.zero) * big).clamp(60.0, top);
        w.places[POLES][1][s] = mix(120.0, 60.0, m.nose);
        w.dull[s] = mix(1.0, 0.55, m.nose);

        // Vowels with a low first resonance are weaker, and so are high notes of a wave that has
        // few partials left in the mouth.
        let weak = two_to(0.38 * (620.0 / f[0].max(200.0)).log2()) * (260.0 / f0).clamp(0.6, 1.9).powf(0.15);
        let gain = if synth { 0.038 } else { 0.115 } * loud(-(1.0 - e) * 26.0 * st.touch) * weak * self.share * told.level;
        w.gain[0][s] = gain * self.at.0;
        w.gain[1][s] = gain * self.at.1;
        if m.hiss > 1e-4 {
            w.hisses = true;
        }
        w.hiss_hz[s] = (two_to(m.hiss_hz) * mix(0.96, 1.08, woman) * big.sqrt()).min(top);
        w.hiss_k[s] = 1.0 / m.hiss_q.max(0.3);
        w.hiss_level[s] = m.hiss * 5.0 * press.min(1.0) * span(e, 0.0, 1.0, 1.7, 0.75);
        // Falls silent, unless it waits for its turn.
        self.wait > 0.0 || !over || self.press > 5e-4 || told.stays
    }

    /// For the window.
    pub fn loudness(&self) -> f32 {
        soft(self.level * 9.0)
    }
}

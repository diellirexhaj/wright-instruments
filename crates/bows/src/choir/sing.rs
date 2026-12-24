//! One singer: breath, folds, mouth, and words.

use super::kinds::Kind;
use super::speech::{self, PARTS, Pose, Syllable, is_vowel, phone};
use super::tract::{HOLLOW, POLES, SAW, SHAPES, WIDE, Work, open_part, pole, read, table};
use crate::player::{Slide, Sway};
use wright_dsp::osc::sine;
use wright_dsp::{Pole, Rng, corner, db, glide, hz as key_hz, mix, soft, span};

pub const SOURCES: &[&str] = &["Voice", "Saw wave", "Hollow wave", "Whisper"];
pub const MANNERS: &[&str] = &["Long", "Short", "Accent", "Swell", "Slides in", "Falls away"];

#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Vowel of the window: tongue, jaw, lips.
    pub x: f32,
    pub y: f32,
    pub round: f32,
    /// 0 is a closed mouth.
    pub mouth: f32,
    pub opens: f32,
    pub wander: f32,
    pub shift: f32,
    pub breath: f32,
    pub tense: f32,
    pub bright: f32,
    pub ring: f32,
    pub rasp: f32,
    pub throat: f32,
    pub over: f32,
    pub over_n: f32,
    pub source: usize,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vib_delay: f32,
    pub wild: f32,
    pub attack: f32,
    pub release: f32,
    pub short: f32,
    pub scoop: f32,
    pub speak: f32,
    pub haste: f32,
    pub range: f32,
    pub scatter: f32,
    pub unlike: f32,
    pub manner: usize,
    pub even: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Start { key: f32, words: Option<Syllable> },
    Slide { key: f32, time: f32, words: Option<Syllable> },
    Stop,
}

#[derive(Clone, Copy, Debug)]
struct Mouth {
    f: [f32; 3],
    voice: f32,
    air: f32,
    hiss: f32,
    nose: f32,
    zero: f32,
}

#[derive(Clone)]
pub struct Singer {
    pub note: usize,
    pub part: usize,
    pub busy: bool,
    pub down: bool,
    /// Half tones away from the key, for those who sing in octaves, and how loud they are.
    pub apart: f32,
    pub share: f32,
    wait: f32,
    act: Option<Act>,
    t: f32,
    ended: f32,
    e: f32,
    press: f32,
    pub slide: Slide,
    sway: Sway,
    phase: f32,
    shiver: f32,
    amp: f32,
    odd: bool,
    pub rng: Rng,
    own: [f32; 6],
    tilt: [Pole; 2],
    /// Sounds still to be made, where in them the mouth is, and the vowel that is held.
    line: [u8; PARTS + 4],
    lines: (usize, usize),
    pose: (usize, f32),
    vowel: u8,
    last: [u8; 4],
    leaves: bool,
    m: Mouth,
    hiss: (f32, f32),
    fresh: bool,
    pub at: (f32, f32),
    pub level: f32,
    /// What the window shows: tongue and jaw.
    pub shown: (f32, f32),
}

impl Singer {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed * 29 + 7);
        let own = std::array::from_fn(|_| rng.bell());
        Self {
            note: 0,
            part: 0,
            busy: false,
            down: false,
            apart: 0.0,
            share: 1.0,
            wait: 0.0,
            act: None,
            t: 0.0,
            ended: 0.0,
            e: 0.0,
            press: 0.0,
            slide: Slide::default(),
            sway: Sway::new(&mut rng),
            phase: rng.unit(),
            shiver: 0.0,
            amp: 1.0,
            odd: false,
            own,
            tilt: [Pole(0.0); 2],
            line: [0; PARTS + 4],
            lines: (0, 0),
            pose: (0, 0.0),
            vowel: 0,
            last: [0; 4],
            leaves: false,
            m: Mouth { f: [500.0, 1500.0, 2500.0], voice: 0.0, air: 0.0, hiss: 0.0, nose: 0.0, zero: 1000.0 },
            hiss: (5000.0, 1.0),
            fresh: true,
            at: (0.7, 0.7),
            level: 0.0,
            shown: (0.3, 0.9),
            rng,
        }
    }

    pub fn silence(&mut self) {
        self.busy = false;
        self.down = false;
        self.act = None;
        self.press = 0.0;
        self.level = 0.0;
        self.lines = (0, 0);
        self.leaves = false;
        self.tilt = [Pole(0.0); 2];
        self.m.voice = 0.0;
        self.m.air = 0.0;
        self.m.hiss = 0.0;
        self.fresh = true;
    }

    pub fn plan(&mut self, act: Act, wait: f32, st: &Style) {
        if let Some(old) = self.act.take() {
            self.perform(old, st);
        }
        self.busy = true;
        if !matches!(act, Act::Stop) {
            self.down = true;
        }
        if wait <= 0.0005 {
            self.perform(act, st);
        } else {
            self.act = Some(act);
            self.wait = wait;
        }
    }

    /// Puts the end of the old syllable and the beginning of the new one in line.
    fn speak(&mut self, words: Option<Syllable>, joins: bool) {
        let mut n = 0;
        let mut put = |id: u8| {
            if id > 0 && n < self.line.len() {
                self.line[n] = id;
                n += 1;
            }
        };
        if let Some(w) = words {
            if joins {
                self.last.into_iter().for_each(&mut put);
            }
            w[..3].iter().copied().for_each(&mut put);
            self.last = [w[4], w[5], w[6], w[7]];
            self.vowel = w[3];
        } else {
            self.last = [0; 4];
            self.vowel = 0;
        }
        self.lines = (0, n);
        self.pose = (0, 0.0);
    }

    fn perform(&mut self, act: Act, st: &Style) {
        match act {
            Act::Start { key, words } => {
                self.slide.jump(key);
                match st.manner {
                    4 => {
                        self.slide.jump(key - 5.0);
                        self.slide.go(key, 0.22);
                    }
                    _ if st.scoop > 0.0 => {
                        self.slide.jump(key - (0.25 + 1.4 * st.scoop) * (0.6 + 0.4 * self.rng.unit()) * st.scoop.min(1.0));
                        self.slide.go(key, 0.07 + 0.10 * st.scoop);
                    }
                    _ => {}
                }
                self.t = 0.0;
                self.leaves = false;
                self.down = true;
                self.press *= 0.3;
                self.sway.restart(&mut self.rng);
                self.speak(words, false);
            }
            Act::Slide { key, time, words } => {
                self.down = true;
                self.leaves = false;
                self.slide.go(key, time);
                if words.is_some() {
                    self.speak(words, true);
                }
            }
            Act::Stop => {
                self.down = false;
                self.ended = 0.0;
                let mut n = 0;
                for id in self.last {
                    if id > 0 {
                        self.line[n] = id;
                        n += 1;
                    }
                }
                self.last = [0; 4];
                self.lines = (0, n);
                self.pose = (0, 0.0);
                self.leaves = true;
                if st.manner == 5 {
                    self.slide.go(self.slide.now() - 6.0, 0.5 + st.release);
                }
            }
        }
    }

    /// Formants of a vowel for this singer: tongue 0 to 1 from the back, jaw 0 to 1 from closed.
    pub fn vowel(x: f32, y: f32, round: f32) -> [f32; 3] {
        let f1 = 290.0 * 2.41f32.powf(y);
        let back = 600.0 * 1.8f32.powf(y.powf(1.3));
        let front = 1950.0 * 0.641f32.powf(y);
        let f2 = back * (front / back).powf(x) * (1.0 - 0.18 * round * x);
        [f1 * (1.0 - 0.04 * round), f2.max(f1 + 180.0), 1.0 + 0.09 * x * (1.0 - y) - 0.10 * round * x]
    }

    /// Moves the mouth on by `dt`, and returns where it wants to be, and how quickly.
    fn mouth(&mut self, dt: f32, k: &Kind, st: &Style) -> (Mouth, f32) {
        let hurry = 1.0 / st.haste.max(0.2);
        while self.lines.0 < self.lines.1 {
            let id = self.line[self.lines.0];
            let ends = self.lines.0 + 1 == self.lines.1;
            let place = match phone(id).kind {
                speech::Kind::Vowel(x, y, round) => {
                    if self.pose.1 < 0.10 * hurry {
                        self.pose.1 += dt;
                        let f = Self::vowel(x, y, round);
                        self.shown = (x, y);
                        return (self.fits(f, 1.0, k, st), 0.030 * hurry);
                    }
                    None
                }
                speech::Kind::Consonant(poses) => {
                    let p: &Pose = &poses[self.pose.0.min(poses.len() - 1)];
                    // The last sound of a word takes its time.
                    let secs = p.secs * hurry * if self.leaves && ends { 1.35 } else { 1.0 };
                    if self.pose.1 < secs {
                        self.pose.1 += dt;
                        let of = |j: usize| {
                            if p.f[j] > 0.0 {
                                p.f[j] * if j < 2 { k.scale.0.max(k.scale.1).powf(0.7) } else { k.above[0] / 2650.0 }
                            } else {
                                self.m.f[j]
                            }
                        };
                        let level = st.speak;
                        self.hiss = (p.hiss_hz * (k.above[0] / 2650.0).sqrt(), p.hiss_q);
                        let m = Mouth {
                            f: [of(0), of(1), of(2)],
                            voice: p.voice,
                            air: p.air * level,
                            hiss: p.hiss * level,
                            nose: p.nose,
                            zero: p.zero * k.scale.1,
                        };
                        return (m, if p.quick { 0.0022 } else { 0.011 * hurry });
                    }
                    self.pose.1 = 0.0;
                    self.pose.0 += 1;
                    if self.pose.0 < poses.len() { Some(()) } else { None }
                }
            };
            if place.is_none() {
                self.pose = (0, 0.0);
                self.lines.0 += 1;
            }
        }
        // The vowel is held.
        if !is_vowel(self.vowel) {
            if let speech::Kind::Consonant(poses) = phone(self.vowel).kind {
                let p = &poses[0];
                self.shown = (0.4, 0.0);
                self.hiss = (p.hiss_hz, p.hiss_q);
                return (
                    Mouth {
                        f: [p.f[0].max(200.0) * k.scale.0, p.f[1].max(700.0) * k.scale.1, p.f[2].max(2000.0) * k.above[0] / 2650.0],
                        voice: p.voice.max(0.3),
                        air: 0.0,
                        hiss: p.hiss * st.speak,
                        nose: p.nose,
                        zero: p.zero * k.scale.1,
                    },
                    0.030,
                );
            }
        }
        let (x, y, round) = match phone(self.vowel).kind {
            speech::Kind::Vowel(x, y, round) if self.vowel > 0 => (x, y, round),
            _ => (st.x, st.y, st.round),
        };
        let w = st.wander * 0.35;
        let x = (x + w * sine((self.t * (0.11 + 0.03 * self.own[2]) + self.own[3]).rem_euclid(1.0))).clamp(0.0, 1.0);
        let y = (y + w * sine((self.t * (0.083 + 0.02 * self.own[4]) + self.own[5]).rem_euclid(1.0)) + st.opens * (self.e - 0.5) * 0.35)
            .clamp(0.0, 1.0);
        self.shown = (x, y);
        let mut m = self.fits(Self::vowel(x, y, round), 1.0, k, st);
        // Closed lips: the sound goes through the nose.
        let shut = 1.0 - st.mouth;
        if shut > 0.0 {
            m.f[0] = mix(m.f[0], 255.0 * k.scale.0, shut);
            m.f[1] = mix(m.f[1], (m.f[1] * 0.6).max(900.0), shut);
            m.voice *= mix(1.0, 0.62, shut);
            m.nose = shut;
            m.zero = 1150.0 * k.scale.1;
        }
        (m, if self.t < 0.15 { 0.020 } else { 0.040 } * hurry)
    }

    fn fits(&self, f: [f32; 3], voice: f32, k: &Kind, st: &Style) -> Mouth {
        let u = st.unlike;
        Mouth {
            f: [
                f[0] * k.scale.0 * (1.0 + 0.05 * u * self.own[0]),
                f[1] * k.scale.1 * (1.0 + 0.05 * u * self.own[1]),
                f[2] * k.above[0] * (1.0 + 0.04 * u * self.own[2]),
            ],
            voice,
            air: 0.0,
            hiss: 0.0,
            nose: 0.0,
            zero: 1000.0 * k.scale.1,
        }
    }

    /// Fills column `s` of the work of eight singers. Returns false when nothing is left to sing.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn sing(
        &mut self,
        w: &mut Work,
        s: usize,
        n: usize,
        e: f32,
        level: f32,
        bend: f32,
        k: &Kind,
        st: &Style,
        hz: impl Fn(f32) -> f32,
        rate: f32,
    ) -> bool {
        let dt = n as f32 / rate;
        let per = rate / n as f32;
        if self.act.is_some() {
            self.wait -= dt;
            if self.wait <= 0.0
                && let Some(act) = self.act.take()
            {
                self.perform(act, st);
            }
        }
        self.t += dt;
        let t = self.t;
        self.e += (e - self.e) * if t <= dt * 1.5 { 1.0 } else { glide(0.035, per) };
        let e = self.e.clamp(0.0, 1.0);

        // Pitch.
        let depth = if self.down { st.vib_depth * (0.55 + 0.6 * e) } else { self.sway.depth };
        let depth = if t < st.vib_delay * 0.5 && self.down { 0.0 } else { depth };
        let (wave, drift) = self.sway.step(dt, st.vib_rate * k.vibrato.0, depth, 0.12 + 0.6 * st.vib_delay, st.wild, &mut self.rng);
        let now = self.slide.step(dt) + self.apart;
        let cents = wave * k.vibrato.1 + drift * 1.8 + self.own[3] * st.scatter;
        let f0 = (hz(now + bend) * (cents / 1200.0).exp2()).clamp(12.0, rate * 0.2);

        // Mouth.
        let (want, quick) = self.mouth(dt, k, st);
        let q = if self.fresh { 1.0 } else { glide(quick, per) };
        for j in 0..3 {
            self.m.f[j] *= (want.f[j] / self.m.f[j]).powf(q);
        }
        let qa = if self.fresh { 1.0 } else { glide(quick.min(0.009), per) };
        self.m.voice += (want.voice - self.m.voice) * qa;
        self.m.air += (want.air - self.m.air) * qa;
        self.m.hiss += (want.hiss - self.m.hiss) * qa;
        self.m.nose += (want.nose - self.m.nose) * q;
        self.m.zero += (want.zero - self.m.zero) * q;
        self.fresh = false;

        // Breath.
        let speaking = self.lines.0 < self.lines.1;
        let mut target = 1.0;
        let mut rise = 0.012 + 0.9 * st.attack * st.attack;
        match st.manner {
            1 => {
                if t > st.short && !speaking {
                    target = 0.0;
                    rise = 0.035
                }
            }
            2 => {
                rise *= 0.4;
                target = 0.80 + 0.6 * (-t / 0.10).exp();
            }
            3 => target = if t < 0.13 { 1.0 } else { 0.28 + 0.8 * ((t - 0.13) / 1.6).clamp(0.0, 1.0).powi(2) },
            _ => {}
        }
        if !self.down {
            self.ended += dt;
            if !speaking {
                target = 0.0;
                rise = 0.025 + 1.6 * st.release * st.release;
            }
        }
        let was = self.press;
        self.press += (target - self.press) * glide(rise, per);
        let press = self.press;

        // Folds: soft voices are loose and lose air, loud ones snap shut.
        let force = (e * (0.5 + 0.5 * press.min(1.0)) + 0.35 * st.tense).clamp(0.0, 1.2);
        let loose = (k.loose + 0.42 * (0.55 - force) + 0.35 * st.breath + 0.05 * self.own[4]).clamp(0.0, 1.0);
        let shape = loose * (SHAPES - 1) as f32;
        let (a, b, q) = match st.source {
            1 => (SAW, SAW, 0.0),
            2 => (HOLLOW, HOLLOW, 0.0),
            _ => (shape as usize, (shape as usize + 1).min(SHAPES - 1), shape.fract()),
        };
        let turn = f0 / rate;
        let (ta, tb) = (table(a, turn), table(b, turn));
        let open = open_part(shape);
        let dark = 900.0
            * 2f32.powf(3.4 * force + 1.4 * st.bright - 1.1 * st.breath)
            * (k.above[0] / 2650.0)
            * if st.source == 1 || st.source == 2 { 2.0 } else { 1.0 };
        let cut = corner(dark.min(rate * 0.45), rate);
        let whisper = if st.source == 3 { 1.0 } else { st.breath * st.breath * 0.6 };
        let voiced = if st.source == 3 { 0.0 } else { 1.0 - 0.8 * st.breath.powi(3) } * self.m.voice;
        let air = (0.010 + 0.030 * loose * loose + 0.30 * whisper) * self.m.voice + 0.30 * self.m.air;
        let loud = db(-(1.0 - e) * st.range) * k.gain;
        let step = (press - was) / n as f32;
        let rasp = st.rasp;
        for i in 0..n {
            self.phase += turn * (1.0 + self.shiver);
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.odd = !self.odd;
                // No two rounds of the folds are alike.
                self.shiver = (0.0025 + 0.05 * rasp) * self.rng.both();
                let half = if self.odd { 1.0 - 0.72 * st.throat } else { 1.0 };
                self.amp = half * (1.0 + (0.03 + 0.55 * rasp) * self.rng.both());
            }
            let p = self.phase;
            let mut x = read(ta, p);
            if q > 0.0 {
                x += (read(tb, p) - x) * q;
            }
            x *= self.amp * voiced;
            x = self.tilt[0].low(x, cut);
            let gate = if p < open { 1.0 } else { 0.35 };
            let white = self.rng.both();
            x += white * air * gate;
            w.x[i][s] = x * (was + step * (i + 1) as f32);
            w.hiss[i][s] = white;
        }

        // Throat, mouth and nose.
        let big = (-st.shift / 12.0).exp2().recip();
        let mut f = self.m.f;
        let (mut b1, mut b2, mut b3) = (62.0 + 0.045 * f[0], 72.0 + 0.022 * f[1], 95.0 + 0.012 * f[2]);
        b1 *= 1.0 + 1.2 * loose * st.breath + 0.8 * self.m.nose;
        b2 *= 1.0 + 0.8 * self.m.nose;
        // High voices open the mouth until the first resonance meets the note (Sundberg).
        if f0 * 1.04 > f[0] * big && self.m.nose < 0.5 {
            f[0] = (f0 * 1.04 / big).min(1250.0 * k.scale.0);
            f[1] = f[1].max(f[0] + 260.0);
        }
        let mut up = k.above;
        up[0] = f[2];
        // The formants above gather, which carries a voice over an orchestra.
        let gather = (st.ring * k.ring * (0.35 + 0.65 * e)).clamp(0.0, 1.0);
        let heart = (up[0] + up[1]) * 0.5;
        up[0] = mix(up[0], heart, 0.45 * gather);
        up[1] = mix(up[1], heart * 1.03, 0.45 * gather);
        up[2] = mix(up[2], heart * 1.22, 0.45 * gather);
        b3 *= 1.0 - 0.35 * gather;
        let mut whistle = 1.0;
        if st.over > 0.0 {
            // Tongue against the palate: two resonances meet on one partial, which then whistles.
            let goal = f0 * st.over_n.round().max(3.0) / big;
            f[1] = mix(f[1], goal, st.over);
            up[0] = mix(up[0], goal * 1.015, st.over);
            f[0] = mix(f[0], (f0 * 1.5 / big).clamp(220.0, 480.0), 0.8 * st.over);
            b2 = mix(b2, 26.0, st.over);
            b3 = mix(b3, 34.0, st.over);
            // Two narrow resonances on one partial lift it by up to 60 dB, the more the higher it
            // is. No singer gets that much louder, so most of it is taken back.
            let lift = |hz: f32, wide: f32| 0.5 * goal / ((hz - goal).powi(2) + 0.25 * wide * wide).sqrt();
            whistle = (lift(f[1], b2) * lift(up[0], b3)).max(1.0).powf(-0.65 * st.over);
        }
        let top = rate * 0.47;
        let high = (k.above[2] / 3450.0).max(1.0).powf(0.8);
        let poles: [(f32, f32); POLES] = [
            (f[0], b1),
            (f[1], b2),
            (up[0], b3),
            (up[1], 130.0),
            (up[2], 190.0),
            (4350.0 * high, 300.0),
            (5500.0 * high, 480.0),
            (7300.0 * high, 850.0),
            // Pole of the nose; the zero lies on it when the nose is closed.
            (self.m.zero, 120.0),
        ];
        for (p, (hz, wide)) in poles.into_iter().enumerate() {
            let c = pole((hz * if p < 5 || p == 8 { big } else { big.sqrt() }).clamp(60.0, top), wide * big.max(0.6), rate);
            for j in 0..3 {
                w.poles[p][j][s] = c[j];
            }
        }
        // The nose adds a broad pole near 1 kHz and swallows what the closed mouth keeps.
        let deep = pole((self.m.zero * big).clamp(60.0, top), mix(120.0, 60.0, self.m.nose), rate);
        let dull = mix(1.0, 0.55, self.m.nose);
        w.zero[0][s] = dull / deep[0];
        w.zero[1][s] = -dull * deep[1] / deep[0];
        w.zero[2][s] = -dull * deep[2] / deep[0];

        // Vowels with a low first resonance are weaker; a good choir evens that out.
        let weak = (650.0 / f[0].max(200.0)).powf(0.55 * st.even) * (key_hz(60.0) / f0.min(key_hz(60.0))).powf(0.12);
        let gain = 0.115 * loud * weak * whistle;
        w.gain[0][s] = gain * self.at.0 * level;
        w.gain[1][s] = gain * self.at.1 * level;
        let hiss = self.m.hiss;
        if hiss > 1e-4 {
            w.hisses = true;
        }
        let g = (std::f32::consts::PI * (self.hiss.0 * big.sqrt()).min(top) / rate).tan();
        w.hiss_g[s] = g;
        w.hiss_k[s] = 1.0 / self.hiss.1;
        // Hiss does not pass the glottis, so it does not follow the loudness of the voice fully.
        let h = hiss * 5.0 * press.min(1.0) * span(e, 0.0, 1.0, 1.7, 0.75);
        for row in &mut w.hiss[..n] {
            row[s] *= h;
        }
        self.down || self.act.is_some() || self.press > 6e-4
    }

    pub fn is_free(&self) -> bool {
        !self.busy || (!self.down && self.act.is_none())
    }

    /// For the window.
    pub fn loudness(&self) -> f32 {
        soft(self.level * 9.0)
    }
}

/// Eight singers share a lane.
pub fn lane_of(q: usize) -> (usize, usize) {
    (q / WIDE, q % WIDE)
}

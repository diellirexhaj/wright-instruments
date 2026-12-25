//! One player: lips that buzz, a tube in which a loud wave grows steep, and a bell.
//!
//! In a long narrow tube the crest of a loud wave travels faster than its trough. What enters as a
//! round wave leaves with a steep front, and that is why brass blares when it is loud (Hirschberg,
//! Msallam). Here every sample asks where on the lips' wave it left: `x = p + B * lips(x)`.

use super::bank::Aim;
use super::kinds::{Kind, Mute, partial_near};
use crate::lanes::{Moves, Tuned};
use crate::player::{Slide, Sway, TRILL_STEPS, both, sine};
use wright_dsp::{Rng, corner, db, glide, mix, soft, span};

pub const TONGUES: &[&str] = &["By touch", "Long", "Accent", "Short", "Stab", "Swell", "Breath", "Flutter", "Double"];
pub const STARTS: &[&str] = &["Straight", "Scoop", "Rip", "Plop", "Bent up"];
pub const ENDINGS: &[&str] = &["Just ends", "Falls", "Falls far", "Doit", "Drops", "Kiss off"];
pub const SLURS: &[&str] = &["As the instrument", "Valves", "Slide", "Over the partials"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tongue {
    Long,
    Accent,
    Short,
    Stab,
    Swell,
    Breath,
    Flutter,
    Double,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f32,
    pub voice: f32,
    pub bright: f32,
    pub brassy: f32,
    pub attack: f32,
    pub release: f32,
    pub air: f32,
    pub growl: f32,
    pub growl_step: f32,
    pub flutter: f32,
    pub shake: f32,
    pub shake_rate: f32,
    pub repeat: f32,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vib_delay: f32,
    pub wild: f32,
    pub start: usize,
    pub start_size: f32,
    pub ending: usize,
    pub end_time: f32,
    pub slur: usize,
    pub trill: usize,
    pub trill_rate: f32,
    pub range: f32,
    pub scatter: f32,
    pub mute: usize,
    /// Hand or plunger: 0 closed, 1 open.
    pub hand: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Start { key: f32, vel: f32, tongue: Tongue, short: f32 },
    Slide { key: f32, vel: f32, time: f32 },
    Stop,
}

/// What only changes when somebody turns a knob.
#[derive(Clone, Copy, Default)]
pub(super) struct Fixed {
    /// Instrument and mute, and the values that go in.
    key: (usize, usize, [f32; 3]),
    /// How much smaller a mute is here than on a trumpet.
    fit: f32,
    pub(super) bell: f32,
    pub(super) under: f32,
    pub(super) bells: [(Tuned, f32); 3],
    pub(super) mutes: [(Tuned, f32); 3],
    pub(super) cut: f32,
    pub(super) top: f32,
    pub(super) noise: Tuned,
}

#[derive(Clone)]
pub struct Player {
    pub(super) fixed: Fixed,
    pub(super) aim: Aim,
    pub(super) wave: &'static [[f32; 2]; PLACES],
    pub note: usize,
    pub part: usize,
    pub busy: bool,
    pub down: bool,
    wait: f32,
    act: Option<Act>,
    tongue: Tongue,
    /// Seconds a short note lasts.
    short: f32,
    t: f32,
    moved: f32,
    e: f32,
    /// Brightness follows the breath a little later.
    late: f32,
    press: f32,
    ending: Option<f32>,
    pub slide: Slide,
    from_partial: bool,
    sway: Sway,
    upper: bool,
    trill_t: f32,
    beat: f32,
    pub(super) turns: f32,
    pub(super) phase: f32,
    pub(super) shiver: f32,
    pub(super) shimmer: f32,
    pub(super) last: f32,
    pub(super) held: f32,
    pub rng: Rng,
    own: [f32; 4],
    pub(super) form: [Moves; 3],
    pub(super) muted: [Moves; 3],
    pub(super) out: [f32; 7],
    pub(super) under: f32,
    hand: f32,
    pub(super) wah: Moves,
    pub(super) wah_tune: Tuned,
    pub(super) puff: (f32, Moves),
    pub at: (f32, f32),
    pub cents: f32,
    pub level: f32,
}

/// The wave of the lips: a round opening with a short closed time.
#[inline]
fn lips(p: f32) -> f32 {
    let (s, c) = both(p);
    // Second and third partial lean the crest forward.
    s * (1.0 + 0.34 * c) + 0.09 * s * (4.0 * c * c - 1.0)
}

/// Places in the table of the lips' wave.
pub(super) const PLACES: usize = 2048;

/// The wave of the lips in small steps: height in the middle of a step, and how far it rises there. Where a moment
/// left the lips is found by asking for the wave four times, each time with the last answer, and
/// nothing can be done side by side while waiting for it. Reading takes a third of the time of
/// calculating, and between two places a straight line is right to -110 dB.
fn wave_of_lips() -> &'static [[f32; 2]; PLACES] {
    static WAVE: std::sync::OnceLock<Box<[[f32; 2]; PLACES]>> = std::sync::OnceLock::new();
    WAVE.get_or_init(|| {
        let at = |k: usize| lips(k as f32 / PLACES as f32);
        Box::new(std::array::from_fn(|k| [0.5 * (at(k) + at(k + 1)), at(k + 1) - at(k)]))
    })
}

impl Player {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed * 17 + 3);
        let own = [rng.bell(), rng.bell(), rng.bell(), rng.bell()];
        Self {
            fixed: Fixed::default(),
            aim: Aim::default(),
            wave: wave_of_lips(),
            note: 0,
            part: 0,
            busy: false,
            down: false,
            wait: 0.0,
            act: None,
            tongue: Tongue::Long,
            short: 0.1,
            t: 0.0,
            moved: 1.0,
            e: 0.0,
            late: 0.0,
            press: 0.0,
            ending: None,
            slide: Slide::default(),
            from_partial: false,
            sway: Sway::new(&mut rng),
            upper: false,
            trill_t: 0.0,
            beat: 0.0,
            turns: 0.0,
            phase: rng.unit(),
            shiver: 0.0,
            shimmer: 0.0,
            last: 0.0,
            held: 0.0,
            own,
            form: [[0.0; 2]; 3],
            muted: [[0.0; 2]; 3],
            out: [0.0; 7],
            under: 0.0,
            hand: 1.0,
            wah: [0.0; 2],
            wah_tune: Tuned::default(),
            puff: (0.0, [0.0; 2]),
            at: (0.7, 0.7),
            cents: 0.0,
            level: 0.0,
            rng,
        }
    }

    pub fn silence(&mut self) {
        self.form = [[0.0; 2]; 3];
        self.muted = [[0.0; 2]; 3];
        self.wah = [0.0; 2];
        self.out = [0.0; 7];
        self.busy = false;
        self.down = false;
        self.act = None;
        self.press = 0.0;
        self.ending = None;
        self.level = 0.0;
    }

    pub fn plan(&mut self, act: Act, wait: f32, k: &Kind, st: &Style) {
        if let Some(old) = self.act.take() {
            self.perform(old, k, st);
        }
        self.busy = true;
        if !matches!(act, Act::Stop) {
            self.down = true;
        }
        if wait <= 0.0005 {
            self.perform(act, k, st);
        } else {
            self.act = Some(act);
            self.wait = wait;
        }
    }

    fn perform(&mut self, act: Act, k: &Kind, st: &Style) {
        match act {
            Act::Start { key, vel, tongue, short } => {
                self.slide.jump(key);
                self.from_partial = false;
                let size = st.start_size;
                match st.start {
                    1 => {
                        self.slide.jump(key - 2.2 * size);
                        self.slide.go(key, 0.07 + 0.11 * size);
                    }
                    2 => {
                        self.slide.jump(key - 9.0 * size - 1.0);
                        self.slide.go(key, 0.08 + 0.12 * size);
                        self.from_partial = true;
                    }
                    3 => {
                        self.slide.jump(key + 8.0 * size + 1.0);
                        self.slide.go(key, 0.07 + 0.11 * size);
                        self.from_partial = true;
                    }
                    4 => {
                        self.slide.jump(key - 1.0 * size);
                        self.slide.go(key, 0.35 + 0.3 * size);
                    }
                    _ => {}
                }
                self.tongue = tongue;
                self.short = short;
                self.t = 0.0;
                self.moved = 1.0;
                self.beat = 0.0;
                self.ending = None;
                self.upper = false;
                self.trill_t = 0.0;
                self.press *= 0.2;
                self.late = 0.0;
                self.turns = self.rng.unit();
                self.sway.restart(&mut self.rng);
                self.down = true;
                self.puff.0 = match tongue {
                    Tongue::Accent | Tongue::Stab => 1.0,
                    Tongue::Breath => 0.15,
                    _ => 0.45,
                } * (0.3 + 0.7 * vel);
            }
            Act::Slide { key, vel, time } => {
                self.down = true;
                self.ending = None;
                self.upper = false;
                self.moved = 0.0;
                let slur = match st.slur {
                    0 => {
                        if k.slide {
                            2
                        } else {
                            1
                        }
                    }
                    n => n,
                };
                let far = (key - self.slide.now()).abs();
                self.from_partial = slur == 3;
                let time = match slur {
                    // A slide has to travel; the tongue hides most of it.
                    2 => time.max(0.030 + 0.008 * far.min(7.0)),
                    3 => time.max(0.012 * far),
                    _ => time.max(0.011),
                };
                self.slide.go(key, time);
                self.puff.0 = 0.12 * vel;
            }
            Act::Stop => {
                self.down = false;
                self.ending = Some(0.0);
                let (far, time) = Self::end_of(st);
                if far != 0.0 {
                    self.slide.go(self.slide.now() + far, time * 1.05);
                    self.from_partial = st.ending != 4 && !k.slide;
                }
            }
        }
    }

    /// Half tones and seconds of an ending.
    fn end_of(st: &Style) -> (f32, f32) {
        let (far, time) = [(0.0, 0.0), (-7.0, 0.32), (-16.0, 0.85), (8.0, 0.40), (-1.6, 0.13), (3.0, 0.07)][st.ending.min(5)];
        (far, time * st.end_time)
    }

    /// Decides what this player does in the next `n` samples; the bank then plays them. `e` is how
    /// loud it should be, 0 to 1.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn prepare(&mut self, n: usize, e: f32, level: f32, bend: f32, k: &Kind, m: &Mute, st: &Style, hz: impl Fn(f32) -> f32, rate: f32) {
        let dt = n as f32 / rate;
        let per = rate / n as f32;
        if let Some(act) = self.act {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.act = None;
                self.perform(act, k, st);
            }
        }
        self.t += dt;
        self.moved += dt;
        let t = self.t;
        self.e += (e - self.e) * if t <= dt * 1.5 { 1.0 } else { glide(0.022, per) };
        let e = self.e.clamp(0.0, 1.0);

        // Fingers and lips.
        if st.trill > 0 && self.down {
            self.trill_t += dt * st.trill_rate;
            if self.trill_t >= 0.5 {
                self.trill_t -= 0.5 * (1.0 + 0.10 * self.rng.both());
                self.upper = !self.upper;
            }
        }
        let above = if self.upper { TRILL_STEPS[st.trill.min(5)] } else { 0.0 };
        let shake = if self.down {
            span(t, st.vib_delay * 0.6, st.vib_delay * 0.6 + 0.02, 0.0, 1.0) * st.vib_depth * (0.55 + 0.7 * e)
        } else {
            0.0
        };
        let (wave, drift) = self.sway.step(dt, st.vib_rate * k.vibrato.0, shake, 0.10 + st.vib_delay * 0.5, st.wild, &mut self.rng);
        let mut now = self.slide.step(dt);
        if self.from_partial && self.slide.moves() {
            // The lips catch on every partial they pass.
            let tube = k.tube + (self.slide.target() - k.tube).rem_euclid(1.0) - 1.0;
            now = mix(now, partial_near(tube, now), 0.8);
        }
        self.turns += dt;
        if st.shake > 0.0 && self.down {
            // A shake is a trill of the lips to the next partial, wide and never clean.
            let w = (sine((self.turns * st.shake_rate * (1.0 + 0.05 * self.own[1])).fract()) * 1.8).clamp(-1.0, 1.0);
            now += st.shake * (0.5 + 0.5 * w) * (3.4 - 0.05 * (now - 60.0).clamp(-12.0, 24.0)) * span(t, 0.10, 0.30, 0.0, 1.0);
        }
        // Lips search for the note, more so in soft and high ones.
        let settle = -26.0 * (1.0 + 0.5 * self.own[2]) * (-t / (0.55 * k.start)).exp();
        let cents = wave * k.vibrato.1 + drift * 0.8 + self.own[0] * st.scatter + self.cents + settle;
        let f = (hz(now + above + bend) * (cents / 1200.0).exp2()).clamp(12.0, rate * 0.16);

        // Breath and tongue.
        let start = k.start * 2f32.powf(1.5 - 3.0 * st.attack) * (230.0 / f).clamp(0.5, 1.9).sqrt();
        let (mut target, mut rise) = (1.0f32, start);
        let hit = (-t / 0.085).exp();
        match self.tongue {
            Tongue::Long => target = 1.0 + 0.10 * hit,
            Tongue::Accent => {
                rise *= 0.5;
                target = 0.80 + 0.42 * hit;
            }
            Tongue::Short | Tongue::Stab => {
                rise *= if self.tongue == Tongue::Stab { 0.6 } else { 0.95 };
                target = if t < self.short + start { 1.0 + 0.25 * hit } else { 0.0 };
                if target == 0.0 {
                    rise = 0.014;
                }
            }
            Tongue::Swell => {
                // Loud, at once soft, and growing.
                rise *= 0.75;
                target = if t < 0.09 { 1.1 } else { 0.30 + 0.85 * ((t - 0.09) / (1.15 * st.end_time.max(0.3))).clamp(0.0, 1.0).powi(2) };
            }
            Tongue::Breath => rise *= 3.5,
            Tongue::Flutter => {}
            Tongue::Double => {
                self.beat += dt * st.repeat;
                rise *= 0.75;
                target = if self.beat.fract() < 0.70 { if self.beat as u32 % 2 == 0 { 1.08 } else { 0.94 } } else { 0.0 };
                if target == 0.0 {
                    rise = 0.010;
                }
            }
        }
        if let Some(s) = &mut self.ending {
            *s += dt;
            let time = Self::end_of(st).1;
            target *= if time > 0.0 { (1.0 - *s / time).max(0.0).powf(0.7) } else { 0.0 };
            rise = if time > 0.0 && *s < time { 0.02 } else { 0.012 + 0.10 * st.release };
        }
        let was = self.press;
        self.press += (target - self.press) * glide(rise * if target > self.press { 0.55 } else { 1.0 }, per);
        // High partials need a few rounds more (Risset).
        self.late += (self.press - self.late) * glide(if self.press > self.late { 0.012 + 3.0 / f } else { 0.004 }, per);
        let gap = if self.moved < 0.035 && t > 0.05 { 1.0 - 0.38 * (std::f32::consts::PI * self.moved / 0.035).sin() } else { 1.0 };

        // How steep the front has become when it reaches the bell.
        let flutter = if self.tongue == Tongue::Flutter { st.flutter.max(0.7) } else { st.flutter };
        let push = (e * self.late.min(1.25)).clamp(0.0, 1.2);
        let steep = 0.22 + 2.9 * push.powf(1.5) * k.brassy * 2f32.powf(st.brassy * 1.3);
        let steep = 1.0 - (-steep * (330.0 / f).powf(0.55).clamp(0.45, 3.2)).exp();
        let bent = steep * 0.98 / (std::f32::consts::TAU * 1.42);

        // Whoever plays alone, and steep or high waves, are calculated twice as finely.
        let os = if rate < 60_000.0 && (level > 0.99 || f * steep > 350.0) { 2 } else { 1 };
        let fast = rate * os as f32;
        let turn = f / fast;
        let big = st.size;
        let loud = db(-(1.0 - e) * st.range);
        let treble = corner((k.gleam * 2f32.powf(st.bright * 1.5) * mix(0.35, 1.3, e)).min(rate * 0.45), rate);
        let key = (std::ptr::from_ref(k) as usize, std::ptr::from_ref(m) as usize, [big, st.voice, rate]);
        if self.fixed.key != key {
            // Mutes are as large as the bell they fit.
            let fit = (k.bell / 1200.0).powf(0.8) / big;
            self.fixed = Fixed {
                key,
                fit,
                bell: corner(k.bell / big, rate),
                // Long waves turn round at the bell; the first partials of low notes are weak for that reason.
                under: corner(0.5 * k.bell / big, rate),
                bells: std::array::from_fn(|j| {
                    let (hz, d, q) = k.formants[j];
                    (Tuned::q((hz / big * (1.0 + 0.03 * self.own[j])).min(rate * 0.4), q * 1.4, rate), db(d * st.voice) - 1.0)
                }),
                mutes: std::array::from_fn(|j| {
                    let (hz, d, q) = m.bells[j];
                    (Tuned::q((hz * fit).min(rate * 0.4), q * 1.4, rate), db(d) - 1.0)
                }),
                cut: corner(m.cut * fit, rate),
                top: corner((m.top * fit.max(0.6)).min(rate * 0.45), rate),
                noise: Tuned::q((1100.0 * fit.max(0.5)).min(rate * 0.4), 0.9, rate),
            };
        }
        self.hand += (st.hand - self.hand) * glide(0.018, per);
        let wah_mix = if st.mute == 5 || st.mute == 4 { 1.0 - 0.75 * self.hand } else { 0.0 };
        if wah_mix > 0.0 {
            self.wah_tune = Tuned::q((360.0 * 9f32.powf(self.hand) * self.fixed.fit).min(rate * 0.4), 1.5, rate);
        }
        self.aim = Aim {
            fine: os,
            was,
            rise: self.press - was,
            gap,
            growl_f: f * (st.growl_step / 12.0).exp2(),
            flutter,
            beat_f: 25.0 + 2.5 * self.own[1],
            bent,
            most: 0.99 / steep.max(0.05),
            turn,
            nervous: 1.0 + 5.0 * (-t / 0.03).exp(),
            air: st.air * (0.012 + 0.03 * (1.0 - e)),
            gain: loud * k.gain * db(m.level) * 0.42,
            treble,
            wah_mix,
            fade: (-1.0 / (0.010 * rate)).exp(),
            left: self.at.0 * level,
            right: self.at.1 * level,
        };
    }

    /// Ends a slice whose loudest sample was `topmost`.
    pub(super) fn rest(&mut self, topmost: f32) {
        self.level = self.level * 0.9 + 0.1 * topmost;
        if !self.down && self.act.is_none() && self.press < 1e-3 {
            self.silence();
        }
    }

    pub fn is_free(&self) -> bool {
        !self.busy || (!self.down && self.act.is_none())
    }

    pub fn loudness(&self) -> f32 {
        soft(self.level * 3.0)
    }
}

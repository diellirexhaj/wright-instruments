//! Envelopes whose parts take exactly the time they are given, each with a bend of its own.

use super::rows;

rows! { $ E env_defs {
    DELAY = secs("_delay", "Delay", 0.0, 4.0, 0.0),
    ATTACK = secs("_attack", "Attack", 0.0, 12.0, 0.002),
    HOLD = secs("_hold", "Hold", 0.0, 4.0, 0.0),
    DECAY = secs("_decay", "Decay", 0.0, 20.0, 0.4),
    SUSTAIN = pct("_sustain", "Sustain", 0.7),
    RELEASE = secs("_release", "Release", 0.0, 20.0, 0.15),
    RISE = both("_rise", "Rise", 0.35),
    FALL = both("_fall", "Fall", 0.65),
} }

/// 0 to 1 on a bent way. A positive bend is quick at first.
#[inline]
pub fn bend(t: f32, c: f32) -> f32 {
    let k = c * 7.0;
    if k.abs() < 0.02 { t } else { (1.0 - (-k * t).exp()) / (1.0 - (-k).exp()) }
}

#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub delay: f32,
    pub attack: f32,
    pub hold: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub rise: f32,
    pub fall: f32,
}

impl Set {
    /// From the values of one voice, beginning at the first parameter of the group.
    pub fn read(x: &[f32], at: usize) -> Self {
        let g = |k: E| x[at + k as usize];
        Self {
            delay: g(E::DELAY),
            attack: g(E::ATTACK),
            hold: g(E::HOLD),
            decay: g(E::DECAY),
            sustain: g(E::SUSTAIN),
            release: g(E::RELEASE),
            rise: g(E::RISE),
            fall: g(E::FALL),
        }
    }

    /// The usual four, with natural bends.
    #[allow(dead_code)]
    pub fn adsr(attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self { delay: 0.0, attack, hold: 0.0, decay, sustain, release, rise: 0.35, fall: 0.65 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Stage {
    #[default]
    Off,
    Delay,
    Attack,
    Hold,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    stage: Stage,
    /// Seconds since this part began.
    at: f32,
    from: f32,
    value: f32,
}

/// Even a time of zero needs a moment, or it clicks.
const LEAST: f32 = 0.0007;

impl Env {
    /// Starts from where it is, so that a voice can be used again without a click.
    pub fn on(&mut self) {
        *self = Self { stage: Stage::Delay, at: 0.0, from: self.value, value: self.value };
    }

    pub fn off(&mut self) {
        if self.stage != Stage::Off && self.stage != Stage::Release {
            *self = Self { stage: Stage::Release, at: 0.0, from: self.value, value: self.value };
        }
    }

    pub fn kill(&mut self) {
        *self = Self::default();
    }

    pub fn is_on(&self) -> bool {
        self.stage != Stage::Off
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// Moves on by `dt` seconds.
    pub fn step(&mut self, s: &Set, dt: f32) -> f32 {
        if self.stage == Stage::Off {
            return 0.0;
        }
        self.at += dt;
        // A short part may end within the step, then the next one gets the rest of the time.
        for _ in 0..6 {
            let (len, next) = match self.stage {
                Stage::Delay => (s.delay, Stage::Attack),
                Stage::Attack => (s.attack.max(LEAST), Stage::Hold),
                Stage::Hold => (s.hold, Stage::Decay),
                Stage::Decay => (s.decay.max(LEAST), Stage::Sustain),
                Stage::Release => (s.release.max(0.003), Stage::Off),
                Stage::Sustain | Stage::Off => break,
            };
            if self.at < len {
                break;
            }
            self.at -= len;
            self.value = match self.stage {
                Stage::Delay => self.from,
                Stage::Release => 0.0,
                Stage::Decay => s.sustain,
                _ => 1.0,
            };
            self.from = self.value;
            self.stage = next;
        }
        self.value = match self.stage {
            Stage::Off => 0.0,
            Stage::Delay => self.from,
            Stage::Attack => self.from + (1.0 - self.from) * bend(self.at / s.attack.max(LEAST), s.rise),
            Stage::Hold => 1.0,
            Stage::Decay => 1.0 + (s.sustain - 1.0) * bend(self.at / s.decay.max(LEAST), s.fall),
            // The knob for the level may be turned while a note is held.
            Stage::Sustain => self.value + (s.sustain - self.value) * (dt * 80.0).min(1.0),
            Stage::Release => self.from * (1.0 - bend(self.at / s.release.max(0.003), s.fall)),
        };
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_takes_its_time() {
        let s = Set { delay: 0.1, attack: 0.2, hold: 0.1, decay: 0.3, sustain: 0.4, release: 0.5, rise: 0.3, fall: 0.6 };
        let dt = 32.0 / 48_000.0;
        let mut e = Env::default();
        e.on();
        let run = |e: &mut Env, seconds: f32| (0..(seconds / dt).round() as usize).fold(0.0, |_, _| e.step(&s, dt));
        assert_eq!(run(&mut e, 0.099), 0.0);
        assert!(run(&mut e, 0.190) < 1.0);
        assert!((run(&mut e, 0.06) - 1.0).abs() < 1e-3);
        assert!((run(&mut e, 0.37) - 0.4).abs() < 1e-3);
        e.off();
        assert!(run(&mut e, 0.48) > 0.0);
        run(&mut e, 0.03);
        assert!(!e.is_on());
    }
}

//! What everybody who plays here has in common: hands that are never quite still, an idea of how
//! a phrase goes, controllers, and a place on the stage.

use wright_core::{Event, Values};
use wright_dsp::{Pole, Rng, glide, pan, span};

/// The nearest whole number. `f32::floor` and `f32::round` are calls into the system library on
/// ordinary processors, which cost more than the whole sine; this is two additions. Good up to
/// four million.
#[inline]
pub fn whole(x: f32) -> f32 {
    const M: f32 = 12_582_912.0;
    (x + M) - M
}

/// A sine for a phase between -0.25 and 0.25, the same series as in `wright_dsp::osc::sine`.
#[inline]
fn quarter(a: f32) -> f32 {
    let x = a * std::f32::consts::TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_57 + y * (0.008_333_03 + y * (-0.000_198_07 + y * 2.6e-6))))
}

/// Sine and cosine of the same phase, of any size.
#[inline]
pub fn both(t: f32) -> (f32, f32) {
    let t = t - whole(t);
    let a = if t > 0.25 {
        0.5 - t
    } else if t < -0.25 {
        -0.5 - t
    } else {
        t
    };
    (quarter(a), quarter(0.25 - t.abs()))
}

/// The sine of `wright_dsp`, with the same values, without the slow rounding.
#[inline]
pub fn sine(t: f32) -> f32 {
    both(t).0
}

/// Where the loudness of a note comes from.
pub const FROM: &[&str] = &["By itself", "Velocity", "Modulation wheel", "Pedal", "Breath", "Pressure"];
/// Where the lowest of the keys lies that choose how to play.
pub const SWITCHES: &[&str] = &["Off", "From C-1", "From C0", "From C1", "From C2", "From C7"];
pub const TRILLS: &[&str] = &["Off", "Half tone", "Whole tone", "Minor third", "Major third", "Fourth"];
pub const TRILL_STEPS: [f32; 6] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];

/// First key of [`SWITCHES`].
pub fn switch_base(pick: usize) -> Option<u8> {
    [None, Some(0), Some(12), Some(24), Some(36), Some(96)][pick.min(5)]
}

/// The controllers as they stand.
#[derive(Clone, Copy, Debug)]
pub struct Hands {
    pub wheel: f32,
    pub pedal: f32,
    pub breath: f32,
    pub pressure: f32,
    pub sustain: bool,
    pub bend: f32,
    /// Wheel, pedal, breath and pressure have been used at least once. Until then the instrument
    /// plays by itself, so that nobody sits in front of silent keys.
    pub used: [bool; 4],
    /// For players with an expressive keyboard: every finger has its own.
    pub each: [Finger; 16],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Finger {
    pub bend: f32,
    pub pressure: f32,
    pub slide: f32,
}

impl Default for Hands {
    fn default() -> Self {
        Self {
            wheel: 0.0,
            pedal: 1.0,
            breath: 0.0,
            pressure: 0.0,
            sustain: false,
            bend: 0.0,
            used: [false; 4],
            each: [Finger::default(); 16],
        }
    }
}

impl Hands {
    pub fn event(&mut self, e: &Event) {
        match *e {
            Event::Cc { cc: 1, .. } => self.used[0] = true,
            Event::Cc { cc: 11, .. } => self.used[1] = true,
            Event::Cc { cc: 2, .. } => self.used[2] = true,
            Event::Pressure { .. } | Event::KeyPressure { .. } => self.used[3] = true,
            _ => {}
        }
        match *e {
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 2, value, .. } => self.breath = value,
            Event::Cc { cc: 11, value, .. } => self.pedal = value,
            Event::Cc { cc: 64, value, .. } => self.sustain = value > 0.5,
            Event::Bend { ch: 0, semis } => self.bend = semis,
            Event::Bend { ch, semis } => self.each[ch as usize & 15].bend = semis,
            Event::Pressure { ch: 0, value } => self.pressure = value,
            Event::Pressure { ch, value } => self.each[ch as usize & 15].pressure = value,
            Event::KeyPressure { value, .. } => self.pressure = value,
            Event::Timbre { ch, value } => self.each[ch as usize & 15].slide = value,
            _ => {}
        }
    }

    pub fn bend_of(&self, ch: u8) -> f32 {
        self.bend + if ch > 0 { self.each[ch as usize & 15].bend } else { 0.0 }
    }

    /// How far down anything is bent.
    pub fn lowest_bend(&self) -> f32 {
        self.bend + self.each.iter().fold(0f32, |a, f| a.min(f.bend))
    }

    pub fn pressure_of(&self, ch: u8) -> f32 {
        self.pressure.max(if ch > 0 { self.each[ch as usize & 15].pressure } else { 0.0 })
    }
}

/// How the player feels about the music: gets warm when a phrase goes up or gets busy, and cools
/// down in rests. Everything that is not written in the notes comes from here.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub heat: f32,
    last_key: f32,
    /// Seconds since the last note began, and since the last one ended.
    pub since_on: f32,
    pub since_off: f32,
    /// Usual time between notes.
    pub pace: f32,
    wander: Pole,
    rng: Rng,
}

impl Default for Mood {
    fn default() -> Self {
        Self { heat: 0.3, last_key: 60.0, since_on: 9.0, since_off: 9.0, pace: 0.6, wander: Pole(0.0), rng: Rng::new(17) }
    }
}

impl Mood {
    pub fn pass(&mut self, seconds: f32) {
        self.since_on += seconds;
        self.since_off += seconds;
        self.heat += (0.3 - self.heat) * glide(4.0, 1.0 / seconds.max(1e-6));
        self.wander.low(self.rng.both(), glide(0.9, 1.0 / seconds.max(1e-6)));
    }

    /// A slow hand on the volume, about -1 to 1.
    pub fn breath(&self) -> f32 {
        (self.wander.0 * 14.0).clamp(-1.0, 1.0)
    }

    pub fn note(&mut self, key: f32, vel: f32) {
        let gap = self.since_on.min(2.0);
        if gap > 0.03 {
            self.pace += (gap - self.pace) * 0.4;
        }
        let up = ((key - self.last_key) / 12.0).clamp(-1.0, 1.0);
        self.heat = (self.heat + 0.16 * up + 0.22 * (vel - 0.5) + 0.05 * (0.4 - self.pace).max(0.0)).clamp(0.0, 1.0);
        self.last_key = key;
        self.since_on = 0.0;
    }

    pub fn end(&mut self) {
        self.since_off = 0.0;
    }
}

/// The shape a player gives to one long note.
#[derive(Clone, Copy, Debug)]
pub struct Swell {
    /// 0 keeps the note straight.
    pub feeling: f32,
    /// Loudness it starts from.
    pub from: f32,
    pub heat: f32,
}

impl Swell {
    /// Loudness after `t` seconds, 0 to 1.
    pub fn at(&self, t: f32) -> f32 {
        // Leans in, opens during the first second, and gives way slowly.
        let lean = 0.10 * (-t / 0.09).exp();
        let open = 1.0 - (-t / 0.55).exp();
        let tire = 1.0 - (-(t - 2.2).max(0.0) / 3.5).exp();
        let room = 1.0 - self.from;
        (self.from + self.feeling * (lean - 0.10 + (0.10 + 0.34 * room * (0.4 + self.heat)) * open - 0.16 * tire)).clamp(0.0, 1.0)
    }
}

/// The left hand, or the breath: vibrato that starts late, never repeats itself exactly, and a
/// pitch that is searched for rather than set.
#[derive(Clone, Copy, Debug)]
pub struct Sway {
    phase: f32,
    speed: Pole,
    width: Pole,
    drift: Pole,
    tremble: Pole,
    pub depth: f32,
    /// Speed of this player compared with the others.
    pub own: f32,
    /// The length of a slice and the rise of the depth, and what follows from them.
    pace: ([f32; 2], f32, [f32; 4]),
}

impl Sway {
    pub fn new(rng: &mut Rng) -> Self {
        Self {
            phase: rng.unit(),
            speed: Pole(0.0),
            width: Pole(0.0),
            drift: Pole(0.0),
            tremble: Pole(0.0),
            depth: 0.0,
            own: 1.0 + 0.07 * rng.bell(),
            pace: ([0.0; 2], 0.0, [0.0; 4]),
        }
    }

    pub fn restart(&mut self, rng: &mut Rng) {
        self.depth = 0.0;
        // Most begin by leaning back.
        self.phase = 0.45 + 0.1 * rng.both();
    }

    /// Advances by `dt` seconds. `wild` is how irregular the player is. Returns the vibrato from
    /// -1 to 1 times its depth, and how far the pitch has drifted in cents.
    pub fn step(&mut self, dt: f32, rate: f32, depth: f32, rise: f32, wild: f32, rng: &mut Rng) -> (f32, f32) {
        const SECONDS: [f32; 4] = [0.5, 0.35, 0.9, 0.035];
        if self.pace.0 != [dt, rise] {
            let per = 1.0 / dt.max(1e-6);
            self.pace = ([dt, rise], glide(rise, per), SECONDS.map(|s| glide(s, per)));
        }
        let (_, follow, slow) = self.pace;
        self.depth += (depth - self.depth) * follow;
        let root = dt.sqrt();
        let mut walk = |p: &mut Pole, j: usize| {
            // Scaled so that the size does not depend on the length of a slice.
            p.0 += -p.0 * slow[j] + rng.bell() * root * 1.7 / SECONDS[j].sqrt();
            p.0
        };
        let s = walk(&mut self.speed, 0);
        let w = walk(&mut self.width, 1);
        let d = walk(&mut self.drift, 2);
        let j = walk(&mut self.tremble, 3);
        self.phase = (self.phase + dt * rate * self.own * (1.0 + 0.09 * wild * s)).fract();
        // A hand moves a little rounder on one side.
        let wave = sine(self.phase) + 0.07 * sine(2.0 * self.phase + 0.2);
        (wave * self.depth * (1.0 + 0.25 * wild * w).max(0.0), wild * (2.4 * d + 1.1 * j))
    }
}

/// A pitch on its way, in half tones.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slide {
    from: f32,
    to: f32,
    t: f32,
    pub time: f32,
}

impl Slide {
    pub fn jump(&mut self, to: f32) {
        *self = Self { from: to, to, t: 1.0, time: 0.0 };
    }

    pub fn go(&mut self, to: f32, time: f32) {
        self.from = self.now();
        self.to = to;
        self.t = if time > 0.0 { 0.0 } else { 1.0 };
        self.time = time.max(1e-4);
    }

    pub fn now(&self) -> f32 {
        // Hands start and stop gently, but arrive a bit faster than they leave.
        let t = self.t.clamp(0.0, 1.0);
        let s = t * t * (3.0 - 2.0 * t);
        self.from + (self.to - self.from) * (0.75 * s + 0.25 * t)
    }

    pub fn moves(&self) -> bool {
        self.t < 1.0
    }

    pub fn step(&mut self, dt: f32) -> f32 {
        if self.t < 1.0 {
            self.t += dt / self.time;
        }
        self.now()
    }

    pub fn target(&self) -> f32 {
        self.to
    }
}

/// Time for a slide: `amount` from 0 to 1 is the knob; soft overlapping notes slide longer.
pub fn slide_time(amount: f32, by_velocity: bool, vel: f32, interval: f32) -> f32 {
    let long = 0.6 * amount * amount * (0.55 + 0.45 * (interval.abs() / 7.0).min(2.0));
    let touch = if by_velocity { span(vel, 0.15, 0.85, 1.6, 0.12) } else { 1.0 };
    0.012 + 0.0009 * interval.abs().min(12.0) + long * touch
}

/// Gains for a place between -1 and 1 at a distance from 0 (close) to 1 (far).
pub fn place(at: f32, distance: f32) -> (f32, f32) {
    let (l, r) = pan(at * 0.9);
    let g = 1.0 / (1.0 + 0.9 * distance);
    (l * g, r * g)
}

/// Turns a loudness parameter into the intensity of one note. `by` is an entry of [`FROM`].
pub fn intensity(by: usize, hands: &Hands, ch: u8, vel: f32, swell: &Swell, t: f32) -> f32 {
    match by {
        2..=5 if !hands.used[by - 2] => swell.at(t),
        0 => swell.at(t),
        1 => vel,
        2 => hands.wheel,
        3 => hands.pedal,
        4 => hands.breath,
        _ => hands.pressure_of(ch),
    }
}

/// Reads a row of parameters that stand behind each other.
pub fn row<const N: usize>(v: &Values, first: usize) -> [f32; N] {
    std::array::from_fn(|k| v.0[first + k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vibrato_has_its_speed_and_depth_at_any_step() {
        for dt in [0.0005f32, 0.002] {
            let mut rng = Rng::new(4);
            let mut s = Sway::new(&mut rng);
            s.own = 1.0;
            let n = (20.0 / dt) as usize;
            let (mut turns, mut last, mut top) = (0, 0.0, 0f32);
            for _ in 0..n {
                let (x, _) = s.step(dt, 5.5, 20.0, 0.1, 0.0, &mut rng);
                if last < 0.0 && x >= 0.0 {
                    turns += 1;
                }
                last = x;
                top = top.max(x);
            }
            assert!((turns as f32 / 20.0 - 5.5).abs() < 0.1, "{turns}");
            assert!((top - 20.0).abs() < 2.5, "{top}");
        }
    }

    #[test]
    fn a_player_drifts_only_a_little() {
        let mut rng = Rng::new(5);
        let mut s = Sway::new(&mut rng);
        let all: Vec<f32> = (0..40_000).map(|_| s.step(0.000_67, 5.5, 0.0, 0.1, 1.0, &mut rng).1).collect();
        let rms = (all.iter().map(|x| x * x).sum::<f32>() / all.len() as f32).sqrt();
        assert!((1.0..6.0).contains(&rms), "{rms}");
    }

    #[test]
    fn slides_arrive() {
        let mut s = Slide::default();
        s.jump(60.0);
        s.go(67.0, 0.2);
        let mut last = 60.0;
        for _ in 0..100 {
            let x = s.step(0.0025);
            assert!(x >= last - 1e-4);
            last = x;
        }
        assert_eq!(last, 67.0);
    }
}

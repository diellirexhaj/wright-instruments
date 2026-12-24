//! Tube amplifiers for guitar and bass: gain stages that clip lopsidedly and shift their working
//! point, the passive tone network, and a power stage whose supply gives way.
//!
//! Everything that bends the wave runs at eight times the usual rate. A signal of 1 stands for a
//! loud pickup.

use super::knee::Knee;
use wright_dsp::clip::{KneeClip, SoftClip};
use wright_dsp::filters::{BUTTERWORTH_Q, Biquad, Coeffs, FirstOrder};
use wright_dsp::oversample::Oversampler;
use wright_dsp::{audio_taper, db_to_gain, flush, one_pole_coeff};

/// One tube, or one transistor stage if `knee` is not zero.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub gain: f64,
    /// The coupling capacitor in front of it.
    pub low: f64,
    /// Below this corner the gain falls to `thin`, where the cathode capacitor is small.
    pub shelf: f64,
    pub thin: f64,
    pub high: f64,
    /// Room for the two half waves.
    pub up: f64,
    pub down: f64,
    /// How far overdrive moves the working point.
    pub shift: f64,
    pub knee: f64,
}

const TUBE: Stage = Stage { gain: 1.0, low: 12.0, shelf: 0.0, thin: 1.0, high: 13_000.0, up: 0.9, down: 1.25, shift: 0.12, knee: 0.0 };
const CHIP: Stage = Stage { gain: 1.0, low: 6.0, shelf: 0.0, thin: 1.0, high: 20_000.0, up: 1.0, down: 1.0, shift: 0.0, knee: 0.15 };

#[derive(Clone, Copy, Debug)]
pub enum Tone {
    /// Three controls that share one network, as in most guitar amps: treble, bass and middle
    /// controls and the slope resistor in ohm, three capacitors in farad.
    Network([f64; 7]),
    /// Separate controls: corners of bass and treble, place of the middle, and their range in dB.
    Apart { bass: f64, middle: f64, treble: f64, range: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub name: &'static str,
    pub first: Stage,
    /// The tones sit in front of the gain control.
    pub tone_first: bool,
    /// Treble that goes round the gain control while it is turned down, in dB.
    pub bright: f64,
    pub then: &'static [Stage],
    pub tone: Tone,
    /// Power stage: drive, softness of its limit, sag of the supply, and corner of the presence.
    pub drive: f64,
    pub knee: f64,
    pub sag: f64,
    pub presence: f64,
    /// How much the loudspeaker shapes the answer.
    pub load: f64,
    /// Brings all kinds to about the same loudness.
    pub trim: f64,
}

const LEAD: [Stage; 3] = [
    Stage { gain: 26.0, low: 60.0, high: 11_000.0, shift: 0.16, ..TUBE },
    Stage { gain: 7.0, low: 90.0, high: 8500.0, up: 1.0, down: 0.45, ..TUBE },
    Stage { gain: 6.0, low: 40.0, high: 7000.0, shift: 0.1, ..TUBE },
];

pub const KINDS: &[Kind] = &[
    Kind {
        name: "American clean",
        first: Stage { gain: 0.6, high: 17_000.0, shift: 0.0, ..TUBE },
        tone_first: true,
        bright: 5.0,
        then: &[Stage { gain: 22.0, high: 14_000.0, shift: 0.08, ..TUBE }],
        tone: Tone::Network([250e3, 250e3, 10e3, 100e3, 250e-12, 100e-9, 47e-9]),
        drive: 7.0,
        knee: 0.55,
        sag: 0.16,
        presence: 2800.0,
        load: 0.35,
        trim: 0.75,
    },
    Kind {
        name: "Tweed",
        first: Stage { gain: 0.6, low: 7.0, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 3.0,
        then: &[Stage { gain: 24.0, high: 9000.0, shift: 0.18, ..TUBE }],
        tone: Tone::Network([250e3, 1e6, 25e3, 56e3, 250e-12, 20e-9, 20e-9]),
        drive: 14.0,
        knee: 0.9,
        sag: 0.32,
        presence: 2000.0,
        load: 0.6,
        trim: 0.5,
    },
    Kind {
        name: "British chime",
        first: Stage { gain: 0.6, low: 45.0, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 6.0,
        then: &[Stage { gain: 23.0, low: 45.0, high: 15_000.0, shift: 0.14, ..TUBE }],
        tone: Tone::Network([1e6, 1e6, 25e3, 100e3, 56e-12, 22e-9, 22e-9]),
        drive: 14.0,
        knee: 0.95,
        sag: 0.26,
        presence: 3600.0,
        load: 0.9,
        trim: 0.42,
    },
    Kind {
        name: "British crunch",
        first: Stage { gain: 0.7, shelf: 170.0, thin: 0.45, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 7.0,
        then: &[
            Stage { gain: 9.0, low: 35.0, up: 1.0, down: 0.45, shift: 0.05, ..TUBE },
            Stage { gain: 13.0, low: 30.0, shelf: 170.0, thin: 0.6, high: 8500.0, shift: 0.14, ..TUBE },
        ],
        tone: Tone::Network([220e3, 1e6, 22e3, 33e3, 470e-12, 22e-9, 22e-9]),
        drive: 9.0,
        knee: 0.55,
        sag: 0.18,
        presence: 2300.0,
        load: 0.5,
        trim: 0.4,
    },
    Kind {
        name: "High gain",
        first: Stage { gain: 0.7, shelf: 200.0, thin: 0.55, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 4.0,
        then: &LEAD,
        tone: Tone::Network([250e3, 1e6, 25e3, 47e3, 500e-12, 20e-9, 20e-9]),
        drive: 6.0,
        knee: 0.6,
        sag: 0.2,
        presence: 3000.0,
        load: 0.9,
        trim: 0.42,
    },
    Kind {
        name: "Bass stack",
        first: Stage { gain: 0.6, low: 8.0, high: 15_000.0, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 3.0,
        then: &[
            Stage { gain: 9.0, low: 10.0, high: 9000.0, shift: 0.12, ..TUBE },
            Stage { gain: 1.6, low: 12.0, high: 12_000.0, up: 1.2, down: 1.0, ..TUBE },
        ],
        tone: Tone::Apart { bass: 90.0, middle: 700.0, treble: 2600.0, range: 15.0 },
        drive: 9.0,
        knee: 0.7,
        sag: 0.2,
        presence: 2600.0,
        load: 0.45,
        trim: 0.62,
    },
    Kind {
        name: "Studio combo",
        first: Stage { gain: 0.6, low: 14.0, high: 11_000.0, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 1.0,
        then: &[Stage { gain: 13.0, low: 16.0, high: 7000.0, shift: 0.2, ..TUBE }],
        tone: Tone::Apart { bass: 110.0, middle: 450.0, treble: 1900.0, range: 12.0 },
        drive: 12.0,
        knee: 0.95,
        sag: 0.34,
        presence: 2000.0,
        load: 0.7,
        trim: 0.62,
    },
    Kind {
        name: "British bass",
        first: Stage { gain: 0.65, low: 9.0, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 5.0,
        then: &[Stage { gain: 20.0, low: 12.0, high: 11_000.0, shift: 0.16, ..TUBE }],
        tone: Tone::Network([220e3, 1e6, 22e3, 47e3, 330e-12, 47e-9, 47e-9]),
        drive: 11.0,
        knee: 0.7,
        sag: 0.22,
        presence: 2200.0,
        load: 0.5,
        trim: 0.5,
    },
    Kind {
        name: "Transistor",
        first: Stage { gain: 0.6, ..CHIP },
        tone_first: false,
        bright: 0.0,
        then: &[Stage { gain: 10.0, ..CHIP }],
        tone: Tone::Apart { bass: 70.0, middle: 800.0, treble: 3500.0, range: 15.0 },
        drive: 9.0,
        knee: 0.1,
        sag: 0.0,
        presence: 5000.0,
        load: 0.05,
        trim: 0.75,
    },
    Kind {
        name: "Modern drive",
        first: Stage { gain: 0.8, low: 20.0, shelf: 250.0, thin: 0.6, shift: 0.0, ..TUBE },
        tone_first: false,
        bright: 0.0,
        then: &[
            Stage { gain: 20.0, low: 50.0, high: 9000.0, up: 0.8, down: 1.0, knee: 0.3, shift: 0.0, ..CHIP },
            Stage { gain: 6.0, low: 60.0, high: 8000.0, shift: 0.1, ..TUBE },
        ],
        tone: Tone::Apart { bass: 90.0, middle: 900.0, treble: 3200.0, range: 15.0 },
        drive: 6.0,
        knee: 0.35,
        sag: 0.08,
        presence: 4000.0,
        load: 0.3,
        trim: 0.55,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Knobs {
    pub gain: f32,
    pub bass: f32,
    pub middle: f32,
    pub treble: f32,
    pub presence: f32,
    pub master: f32,
}

#[derive(Clone, Copy)]
struct Run {
    s: Stage,
    low: FirstOrder,
    shelf: FirstOrder,
    high: FirstOrder,
    soft: SoftClip,
    hard: Knee,
    shift: f64,
    up: f64,
    down: f64,
}

impl Run {
    fn new(s: Stage, rate: f64) -> Self {
        Self {
            s,
            low: FirstOrder::new(Coeffs::highpass1(s.low, rate)),
            shelf: FirstOrder::new(if s.shelf > 0.0 { Coeffs::shelf1(s.thin, 1.0, s.shelf, rate) } else { Coeffs::UNITY }),
            high: FirstOrder::new(Coeffs::lowpass1(s.high, rate)),
            soft: SoftClip::default(),
            hard: Knee::default(),
            shift: 0.0,
            up: one_pole_coeff(0.003, rate),
            down: one_pole_coeff(0.035, rate),
        }
    }

    fn process(&mut self, buf: &mut [f64], gain: f64) {
        let s = self.s;
        let gain = gain * s.gain;
        for x in buf {
            let v = self.shelf.tick(self.low.tick(*x)) * gain;
            let y = if s.knee > 0.0 {
                self.hard.tick(v, s.up, s.down, s.knee)
            } else {
                // The grid draws current on loud half waves and charges the capacitor in front of it.
                let over = (v - s.up).max(0.0);
                let to = s.shift * over / (1.0 + 0.25 * over);
                self.shift += (to - self.shift) * if to > self.shift { self.up } else { self.down };
                self.soft.tick(v - self.shift, s.up, s.down)
            };
            // Every stage turns the wave over, so that the next one bends the other half.
            *x = -self.high.tick(y);
        }
        self.low.settle();
        self.shelf.settle();
        self.high.settle();
        self.shift = flush(self.shift);
    }
}

/// The network with three controls, solved by Yeh and Smith (DAFx 2006).
#[derive(Clone, Copy)]
struct Network {
    b: [f64; 4],
    a: [f64; 4],
    s: [f64; 3],
}

impl Network {
    fn set(&mut self, p: &[f64; 7], bass: f64, middle: f64, treble: f64, rate: f64) {
        let [r1, r2, r3, r4, c1, c2, c3] = *p;
        let (t, m, l) = (treble.clamp(0.005, 0.995), middle.clamp(0.005, 0.995), audio_taper(bass.clamp(0.005, 0.995)));
        let c = c1 * c2 * c3;
        let b1 = t * c1 * r1 + m * c3 * r3 + l * (c1 * r2 + c2 * r2) + (c1 * r3 + c2 * r3);
        let b2 = t * (c1 * c2 * r1 * r4 + c1 * c3 * r1 * r4) - m * m * (c1 * c3 + c2 * c3) * r3 * r3
            + m * (c1 * c3 * r1 * r3 + (c1 * c3 + c2 * c3) * r3 * r3)
            + l * (c1 * c2 * r1 * r2 + c1 * c2 * r2 * r4 + c1 * c3 * r2 * r4)
            + l * m * (c1 * c3 + c2 * c3) * r2 * r3
            + (c1 * c2 * r1 * r3 + c1 * c2 * r3 * r4 + c1 * c3 * r3 * r4);
        let b3 = l * m * c * (r1 * r2 * r3 + r2 * r3 * r4) - m * m * c * (r1 + r4) * r3 * r3
            + m * c * (r1 + r4) * r3 * r3
            + t * c * r1 * r3 * r4
            - t * m * c * r1 * r3 * r4
            + t * l * c * r1 * r2 * r4;
        let a1 = (c1 * r1 + c1 * r3 + c2 * r3 + c2 * r4 + c3 * r4) + m * c3 * r3 + l * (c1 * r2 + c2 * r2);
        let a2 = m * (c1 * c3 * r1 * r3 - c2 * c3 * r3 * r4 + (c1 * c3 + c2 * c3) * r3 * r3) + l * m * (c1 * c3 + c2 * c3) * r2 * r3
            - m * m * (c1 * c3 + c2 * c3) * r3 * r3
            + l * (c1 * c2 * r2 * r4 + c1 * c2 * r1 * r2 + c1 * c3 * r2 * r4 + c2 * c3 * r2 * r4)
            + (c1 * c2 * r1 * r4 + c1 * c3 * r1 * r4 + c1 * c2 * r3 * r4 + c1 * c2 * r1 * r3 + c1 * c3 * r3 * r4 + c2 * c3 * r3 * r4);
        let a3 = l * m * c * (r1 * r2 * r3 + r2 * r3 * r4) - m * m * c * (r1 + r4) * r3 * r3
            + m * c * ((r1 + r4) * r3 * r3 - r1 * r3 * r4)
            + l * c * r1 * r2 * r4
            + c * r1 * r3 * r4;
        let k = 2.0 * rate;
        let map = |x: [f64; 4]| {
            let (p, q, r, s) = (x[0], x[1] * k, x[2] * k * k, x[3] * k * k * k);
            [p + q + r + s, 3.0 * p + q - r - 3.0 * s, 3.0 * p - q - r + 3.0 * s, p - q + r - s]
        };
        let (b, a) = (map([0.0, b1, b2, b3]), map([1.0, a1, a2, a3]));
        self.b = b.map(|x| x / a[0]);
        self.a = a.map(|x| x / a[0]);
    }

    fn process(&mut self, buf: &mut [f64]) {
        let (b, a) = (self.b, self.a);
        let [mut s0, mut s1, mut s2] = self.s;
        for x in buf {
            let y = b[0] * *x + s0;
            s0 = b[1] * *x - a[1] * y + s1;
            s1 = b[2] * *x - a[2] * y + s2;
            s2 = b[3] * *x - a[3] * y;
            *x = y;
        }
        self.s = [flush(s0), flush(s1), flush(s2)];
    }
}

const MOST: usize = 4;

struct Circuit {
    rate: f64,
    kind: usize,
    knobs: Knobs,
    stages: [Run; MOST],
    bright: FirstOrder,
    net: Network,
    apart: [Biquad; 3],
    /// Smoothed gain and master, so that turning them does not crackle.
    gain: f64,
    master: f64,
    power_in: FirstOrder,
    presence: Biquad,
    clip: KneeClip,
    current: f64,
    current_up: f64,
    current_down: f64,
}

pub struct Amp {
    over: Oversampler,
    c: Circuit,
    rate: f64,
    /// Behind the last tube nothing bends any more, so these run at the rate of the host: the
    /// transformer, and what the loudspeaker does to the amp.
    iron: [FirstOrder; 2],
    speaker: [Biquad; 2],
}

impl Amp {
    pub fn new(rate: f32) -> Self {
        let over = Oversampler::new(rate as f64, wright_core::SLICE);
        let r = rate as f64 * over.factor() as f64;
        let flat = Biquad::new(Coeffs::UNITY);
        let mut c = Circuit {
            rate: r,
            kind: usize::MAX,
            knobs: Knobs::default(),
            stages: [Run::new(TUBE, r); MOST],
            bright: FirstOrder::new(Coeffs::UNITY),
            net: Network { b: [0.0; 4], a: [0.0; 4], s: [0.0; 3] },
            apart: [flat; 3],
            gain: 0.0,
            master: 0.0,
            power_in: FirstOrder::new(Coeffs::highpass1(14.0, r)),
            presence: flat,
            clip: KneeClip::default(),
            current: 0.0,
            current_up: one_pole_coeff(0.018, r),
            current_down: one_pole_coeff(0.14, r),
        };
        c.choose(0);
        let h = rate as f64;
        let mut all = Self {
            over,
            c,
            rate: h,
            iron: [FirstOrder::new(Coeffs::highpass1(24.0, h)), FirstOrder::new(Coeffs::UNITY)],
            speaker: [flat; 2],
        };
        all.load();
        all
    }

    pub fn latency(&self) -> usize {
        self.over.latency()
    }

    /// Runs up to one slice through the amp.
    pub fn process(&mut self, buf: &mut [f64], kind: usize, knobs: &Knobs) {
        if kind != self.c.kind {
            self.c.choose(kind);
            self.load();
        }
        let c = &mut self.c;
        if *knobs != c.knobs {
            c.turn(*knobs);
        }
        self.over.process(buf, |fast| c.run(fast));
        for x in buf.iter_mut() {
            let y = self.iron[0].tick(*x);
            *x = self.iron[1].tick(y);
        }
        for f in &mut self.iron {
            f.settle();
        }
        for f in &mut self.speaker {
            f.process(buf);
            f.settle();
        }
    }

    fn load(&mut self) {
        let k = &KINDS[self.c.kind];
        self.speaker[0].c = Coeffs::peak(95.0, 5.0 * k.load, 1.1, self.rate);
        self.speaker[1].c = Coeffs::high_shelf(2200.0, 5.0 * k.load, self.rate);
        self.iron[1] = FirstOrder::new(Coeffs::lowpass1(if k.knee < 0.2 { 20_000.0 } else { 11_500.0 }, self.rate));
    }
}

impl Circuit {
    fn choose(&mut self, kind: usize) {
        let kind = kind.min(KINDS.len() - 1);
        self.kind = kind;
        let k = &KINDS[kind];
        self.stages[0] = Run::new(k.first, self.rate);
        for (s, t) in self.stages[1..].iter_mut().zip(k.then) {
            *s = Run::new(*t, self.rate);
        }
        self.net.s = [0.0; 3];
        self.turn(self.knobs);
    }

    fn turn(&mut self, knobs: Knobs) {
        self.knobs = knobs;
        let k = &KINDS[self.kind];
        let (bass, middle, treble) = (knobs.bass as f64, knobs.middle as f64, knobs.treble as f64);
        match &k.tone {
            Tone::Network(parts) => self.net.set(parts, bass, middle, treble, self.rate),
            Tone::Apart { bass: b, middle: m, treble: t, range } => {
                self.apart[0].c = Coeffs::low_shelf(*b, range * (2.0 * bass - 1.0), self.rate);
                self.apart[1].c = Coeffs::peak(*m, range * 0.8 * (2.0 * middle - 1.0), 0.7, self.rate);
                self.apart[2].c = Coeffs::high_shelf(*t, range * (2.0 * treble - 1.0), self.rate);
            }
        }
        let down = 1.0 - knobs.gain as f64;
        self.bright = FirstOrder::new(Coeffs::shelf1(1.0, db_to_gain(k.bright * down), 1500.0, self.rate));
        self.presence.c = Coeffs::high_shelf(k.presence, 9.0 * (knobs.presence as f64 - 0.35), self.rate);
    }

    fn tones(&mut self, buf: &mut [f64]) {
        if let Tone::Network(_) = KINDS[self.kind].tone {
            self.net.process(buf);
            // The network takes about 12 dB away.
            buf.iter_mut().for_each(|x| *x *= 3.2);
        } else {
            for f in &mut self.apart {
                f.process(buf);
                f.settle();
            }
        }
    }

    fn run(&mut self, buf: &mut [f64]) {
        let k = &KINDS[self.kind];
        self.stages[0].process(buf, 1.0);
        if k.tone_first {
            self.tones(buf);
        }
        let to = audio_taper((self.knobs.gain as f64).max(0.02));
        if self.gain == 0.0 {
            self.gain = to;
            self.master = audio_taper(self.knobs.master as f64) * k.drive;
        }
        // An eighth of the way in every slice.
        let step = (to - self.gain) / (buf.len() as f64 * 8.0);
        for x in buf.iter_mut() {
            self.gain += step;
            *x = self.bright.tick(*x) * self.gain;
        }
        self.bright.settle();
        for s in self.stages[1..].iter_mut().take(k.then.len()) {
            s.process(buf, 1.0);
        }
        if !k.tone_first {
            self.tones(buf);
        }
        let to = audio_taper(self.knobs.master as f64) * k.drive;
        let step = (to - self.master) / (buf.len() as f64 * 8.0);
        // Turned down, the power stage is quiet; the player wants to compare sounds and not levels.
        let even = k.trim / (0.10 + 0.90 * (self.master / k.drive).clamp(0.0, 1.0).sqrt());
        for x in buf.iter_mut() {
            self.master += step;
            let v = self.presence.tick(self.power_in.tick(*x * self.master));
            let supply = 1.0 - k.sag * self.current.min(1.0);
            let y = self.clip.tick(v * (0.6 + 0.4 * supply), supply, supply * 0.94, k.knee);
            let level = y.abs();
            self.current += (level - self.current) * if level > self.current { self.current_up } else { self.current_down };
            *x = y * even;
        }
        self.power_in.settle();
        self.presence.settle();
        self.current = flush(self.current);
    }
}

/// A coil with the capacity of its cable: what makes one pickup sound unlike another.
pub fn pickup(peak: f32, q: f32, rate: f32) -> Coeffs {
    Coeffs::lowpass(peak as f64, q as f64, rate as f64)
}

/// The tone control of the instrument, from closed (0) to open (1).
pub fn tone_pot(x: f32, rate: f32) -> Coeffs {
    Coeffs::lowpass((380.0 * 40f64.powf(x as f64)).min(rate as f64 * 0.45), BUTTERWORTH_Q, rate as f64)
}

/// A box with springs: the echo starts late, comes back in steps, and its bass is slower than its
/// treble, which is the drip everybody knows.
pub struct Springs {
    lines: [wright_dsp::delay::Line; 2],
    chains: [[f32; 60]; 2],
    low: [wright_dsp::Pole; 2],
    high: [wright_dsp::Pole; 2],
    rate: f32,
}

impl Springs {
    pub fn new(rate: f32) -> Self {
        let line = || wright_dsp::delay::Line::new((0.08 * rate) as usize);
        Self { lines: [line(), line()], chains: [[0.0; 60]; 2], low: Default::default(), high: Default::default(), rate }
    }

    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0; 2];
        let top = wright_dsp::corner(4200.0, self.rate);
        let bottom = wright_dsp::corner(160.0, self.rate);
        for k in 0..2 {
            let ms = [37.3, 43.9][k];
            let mut y = self.lines[k].read(ms * self.rate / 1000.0);
            y = self.low[k].low(y, top);
            y = self.high[k].high(y, bottom);
            self.lines[k].push(x + y * -0.72);
            for s in &mut self.chains[k] {
                let c = 0.62;
                let z = c * y + *s;
                *s = y - c * z;
                y = z;
            }
            out[k] = y;
        }
        (0.8 * out[0] + 0.35 * out[1], 0.35 * out[0] + 0.8 * out[1])
    }

    pub fn settle(&mut self) {
        for s in self.chains.iter_mut().flatten() {
            if s.abs() < 1e-18 {
                *s = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    pub fn through(kind: usize, knobs: &Knobs, freq: f64, level: f64) -> Vec<f64> {
        let rate = 48_000.0;
        let mut a = Amp::new(rate);
        let mut x: Vec<f64> = (0..48_000).map(|n| level * (std::f64::consts::TAU * freq * n as f64 / rate as f64).sin()).collect();
        for b in x.chunks_mut(32) {
            a.process(b, kind, knobs);
        }
        x[24_000..].to_vec()
    }

    #[test]
    fn every_amp_is_cleaner_when_it_is_turned_down_and_does_not_fold_back() {
        let half = Knobs { gain: 0.5, bass: 0.5, middle: 0.5, treble: 0.5, presence: 0.4, master: 0.5 };
        for (k, kind) in KINDS.iter().enumerate() {
            let dirt = |gain: f32| {
                let x = through(k, &Knobs { gain, ..half }, 220.0, 0.35);
                let one = tone_level(&x, 220.0, 48_000.0);
                let more = (2..12).map(|h| 10f64.powf(tone_level(&x, 220.0 * h as f64, 48_000.0) / 10.0)).sum::<f64>();
                (10.0 * more.log10() - one, one)
            };
            let (low, high) = (dirt(0.15), dirt(0.95));
            // A tone at 5 kHz makes overtones far above hearing; nothing of them may come back.
            let x = through(k, &Knobs { gain: 0.9, ..half }, 5000.0, 0.35);
            let back = [2000.0, 3000.0, 7000.0].into_iter().map(|f| tone_level(&x, f, 48_000.0)).fold(-200.0, f64::max)
                - tone_level(&x, 5000.0, 48_000.0);
            println!(
                "{:<16} overtones {:>6.1} dB turned down ({:>5.1} dB), {:>6.1} dB turned up ({:>5.1} dB); folded {back:.0} dB",
                kind.name, low.0, low.1, high.0, high.1
            );
            assert!(low.0 < high.0 - 3.0 && low.0 < -10.0, "{}", kind.name);
            assert!(back < -70.0, "{}: {back}", kind.name);
        }
    }
}

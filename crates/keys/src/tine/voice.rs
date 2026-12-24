//! The physics of one key: something that swings (a tine, a reed, a string or a bar), what sets it
//! moving, the felt that stops it, and the pickup that listens to it.

use std::f32::consts::{PI, TAU};

const LANES: usize = 8;
type Eight = [f32; LANES];
/// Groups of eight modes that a key can have.
const GROUPS: usize = 8;
pub const MODES: usize = LANES * GROUPS;

/// What swings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body {
    /// A bar held at one end. The number says how much a coil or a lump of solder at its tip
    /// pushes the higher modes up.
    Tine(f32),
    /// Held at both ends; the number is its stiffness.
    Wire(f32),
    /// Free bars, plates and tubes with these partials.
    Free(&'static [f32]),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    /// A tip of rubber or felt flies against it and bounces back.
    Hammer,
    /// The key presses it down onto a post and keeps it there.
    Tangent,
    /// A sticky pad pulls it and lets go.
    Pad,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pickup {
    /// A magnet and a coil: the voltage follows the speed, bent by the shape of the field.
    Coil,
    /// The reed is one half of a capacitor and dips into a slot.
    Plate,
    /// Two coils under strings.
    Bridge,
    /// Under the bridge, hears everything alike.
    Crystal,
}

#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub body: Body,
    pub start: Start,
    pub pickup: Pickup,
    /// Where it is struck, from the clamp (0) to the tip (1).
    pub hit: f32,
    /// How long the tip touches at middle C, in milliseconds, and how much shorter per octave.
    pub contact: (f32, f32),
    /// Weight of the hammer against what it strikes.
    pub mass: f32,
    /// Swing at the tip in millimetres for the strongest blow at E1 and at E7.
    pub swing: (f32, f32),
    /// Distance and height of the pickup in millimetres for the same two keys.
    pub gap: (f32, f32),
    pub height: f32,
    /// Seconds until 60 dB are lost at C2 and at C6.
    pub decay: (f32, f32),
    /// How much faster the higher modes fade.
    pub dull: f32,
    /// Level of the higher modes at the pickup.
    pub bell: f32,
    /// Share of the second, heavy half of the fork.
    pub bar: f32,
    pub damper: f32,
    pub knock: f32,
    pub thud: f32,
    /// Bass and treble of its own preamp.
    pub tone: (f32, f32),
    pub level: f32,
}

const TINE: Model = Model {
    body: Body::Tine(0.13),
    start: Start::Hammer,
    pickup: Pickup::Coil,
    hit: 0.62,
    contact: (0.95, 0.60),
    mass: 0.55,
    swing: (3.6, 0.20),
    gap: (2.1, 0.62),
    height: 0.42,
    decay: (15.0, 5.5),
    dull: 0.30,
    bell: 0.55,
    bar: 0.5,
    damper: 1.0,
    knock: 1.0,
    thud: 1.0,
    tone: (0.0, 0.0),
    level: 1.0,
};
const REED: Model = Model {
    body: Body::Tine(-0.06),
    pickup: Pickup::Plate,
    hit: 0.80,
    contact: (1.3, 0.55),
    mass: 0.45,
    swing: (2.6, 0.24),
    gap: (0.95, 0.24),
    height: 0.30,
    decay: (6.0, 2.2),
    dull: 0.5,
    bell: 0.30,
    bar: 0.0,
    damper: 0.7,
    knock: 1.3,
    ..TINE
};
const STRINGS: Model = Model {
    body: Body::Wire(0.5),
    start: Start::Tangent,
    pickup: Pickup::Bridge,
    hit: 0.02,
    contact: (0.42, 0.35),
    swing: (1.0, 0.4),
    gap: (3.0, 2.4),
    height: 1.2,
    decay: (9.0, 2.6),
    dull: 1.0,
    bell: 1.0,
    bar: 0.0,
    damper: 0.7,
    knock: 0.7,
    thud: 1.4,
    ..TINE
};
const GRAND: Model = Model {
    body: Body::Wire(4.0),
    pickup: Pickup::Crystal,
    hit: 0.12,
    contact: (0.80, 0.70),
    mass: 0.5,
    swing: (1.0, 0.25),
    gap: (9.0, 9.0),
    height: 0.0,
    decay: (16.0, 5.0),
    dull: 1.0,
    bell: 1.0,
    bar: 0.0,
    knock: 0.7,
    ..TINE
};

pub const NAMES: &[&str] = &[
    "Suitcase tines",
    "Stage tines",
    "Late tines",
    "First tines, felt",
    "Reed piano",
    "Valve reed piano",
    "Plucked reeds",
    "Funky strings",
    "Funky strings, worn",
    "Electric grand",
    "Electric upright",
    "Toy rods",
    "Glass tines",
    "Bell plates",
    "Rubber bars",
    "Tine choir",
];

pub const MODELS: [Model; 16] = [
    TINE,
    Model { height: 0.62, contact: (0.72, 0.58), bell: 0.7, tone: (-1.5, 2.0), ..TINE },
    Model {
        height: 0.80,
        contact: (0.58, 0.56),
        bell: 1.05,
        swing: (3.0, 0.18),
        gap: (2.3, 0.72),
        decay: (17.0, 6.0),
        tone: (-1.0, 3.0),
        ..TINE
    },
    Model {
        height: 0.20,
        contact: (1.7, 0.65),
        bell: 0.30,
        mass: 0.8,
        swing: (4.4, 0.24),
        decay: (11.0, 4.0),
        knock: 1.5,
        tone: (2.0, -2.0),
        ..TINE
    },
    REED,
    Model { contact: (2.0, 0.55), swing: (2.1, 0.22), height: 0.15, bell: 0.18, decay: (5.0, 1.9), knock: 1.8, tone: (1.0, -3.0), ..REED },
    Model {
        start: Start::Pad,
        hit: 0.9,
        swing: (2.0, 0.22),
        height: 0.5,
        bell: 0.10,
        decay: (4.0, 1.6),
        damper: 0.45,
        knock: 0.6,
        thud: 0.6,
        tone: (0.0, -1.5),
        ..REED
    },
    STRINGS,
    Model { contact: (0.75, 0.35), decay: (5.5, 1.6), dull: 1.8, damper: 1.5, thud: 2.2, tone: (1.0, -2.0), ..STRINGS },
    GRAND,
    Model { body: Body::Wire(7.0), contact: (1.15, 0.65), decay: (9.0, 3.4), hit: 0.13, dull: 1.6, knock: 1.4, tone: (1.0, -1.0), ..GRAND },
    Model {
        body: Body::Tine(0.0),
        contact: (0.55, 0.3),
        mass: 0.3,
        swing: (0.8, 0.14),
        hit: 0.4,
        gap: (2.6, 0.9),
        height: 0.9,
        decay: (3.4, 1.6),
        dull: 0.10,
        bell: 1.0,
        bar: 0.0,
        damper: 0.0,
        knock: 2.4,
        thud: 0.3,
        tone: (-2.0, 1.0),
        ..TINE
    },
    Model {
        body: Body::Tine(0.32),
        contact: (0.45, 0.45),
        swing: (1.5, 0.14),
        gap: (2.6, 0.9),
        height: 0.95,
        decay: (20.0, 8.0),
        dull: 0.10,
        bell: 0.9,
        bar: 0.7,
        knock: 0.4,
        tone: (-1.0, 2.0),
        ..TINE
    },
    Model {
        body: Body::Free(&[1.0, 2.0, 2.4, 3.01, 4.17, 5.43, 6.80, 8.21]),
        contact: (0.5, 0.5),
        swing: (1.4, 0.14),
        gap: (3.0, 1.0),
        height: 1.2,
        decay: (16.0, 7.0),
        dull: 0.22,
        bell: 0.55,
        bar: 0.25,
        knock: 0.5,
        ..TINE
    },
    Model {
        body: Body::Free(&[1.0, 3.98, 9.4, 16.9]),
        contact: (1.6, 0.5),
        swing: (2.6, 0.24),
        gap: (1.8, 0.6),
        height: 0.5,
        decay: (2.4, 0.8),
        dull: 0.9,
        bell: 0.5,
        bar: 0.0,
        damper: 0.0,
        knock: 1.6,
        ..TINE
    },
    Model {
        body: Body::Tine(0.13),
        contact: (1.3, 0.6),
        height: 0.7,
        bell: 0.35,
        bar: 1.0,
        swing: (2.0, 0.16),
        decay: (22.0, 9.0),
        tone: (0.0, 1.0),
        ..TINE
    },
];

/// What the player asked for, for one key.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub freq: f32,
    pub vel: f32,
    /// Decibels between the softest and the strongest key.
    pub dynamics: f32,
    /// Octaves of contact time: harder is shorter.
    pub hard: f32,
    pub strike: f32,
    pub decay: f32,
    pub bell: f32,
    pub bell_decay: f32,
    pub bar: f32,
    pub damper: f32,
    pub mute: f32,
    pub volume: f32,
    pub place: f32,
    /// Weights of the two coils under strings.
    pub coils: (f32, f32),
}

#[derive(Clone, Copy)]
struct Group {
    freq: Eight,
    t60: Eight,
    cos: Eight,
    sin: Eight,
    /// Speed, and place times frequency, of every mode.
    x: Eight,
    y: Eight,
    hit: Eight,
    hit_at: Eight,
    tip: Eight,
    tip_at: Eight,
    damp: Eight,
    awake: bool,
}

const REST: Group = Group {
    freq: [0.0; LANES],
    t60: [1.0; LANES],
    cos: [0.0; LANES],
    sin: [0.0; LANES],
    x: [0.0; LANES],
    y: [0.0; LANES],
    hit: [0.0; LANES],
    hit_at: [0.0; LANES],
    tip: [0.0; LANES],
    tip_at: [0.0; LANES],
    damp: [1.0; LANES],
    awake: false,
};

/// The rubber tip while it is on its way and while it touches.
#[derive(Clone, Copy, Default)]
struct Hammer {
    at: f32,
    speed: f32,
    stiff: f32,
    mass: f32,
    /// No single step may turn the tip round, or the sum would run away.
    most: f32,
    left: u32,
    touched: bool,
}

pub struct Voice {
    all: Box<[Group; GROUPS]>,
    used: usize,
    hammer: Hammer,
    pub key: f32,
    pub model: usize,
    pub awake: bool,
    pub down: bool,
    pub kept: bool,
    pub damped: bool,
    /// Whether this voice runs at twice the rate.
    pub fast: bool,
    pub ch: u8,
    pub gain: f32,
    pub sides: (f32, f32),
    pub bend: f32,
    pub press: f32,
    pub loud: f32,
    gap: f32,
    height: f32,
    seen: (f32, f32),
    norm: f32,
    swing: f32,
    freq: f32,
    leak: f32,
    dc: f32,
}

/// Shape of the first modes of a bar that is held at one end, at the place `s`, 1 is the tip.
/// The tip itself swings by 2.
pub fn shape(mode: usize, s: f32) -> f32 {
    let (b, k) =
        [(1.875_104, 0.734_096), (4.694_091, 1.018_467), (7.854_757, 0.999_225), (10.995_54, 1.000_034), (14.137_17, 0.999_998_55)]
            [mode.min(4)];
    let q = b * s;
    let e = (-q).exp();
    // cosh - k sinh, written so that large numbers do not cancel.
    let grow = 0.5 * (1.0 - k) * q.exp() + 0.5 * (1.0 + k) * e;
    grow - q.cos() + k * q.sin()
}

const RATIOS: [f32; 5] = [1.0, 6.266_9, 17.547, 34.386, 56.843];

/// Between the values at E1 and E7, evenly in octaves.
fn course(pair: (f32, f32), key: f32, low: f32, high: f32) -> f32 {
    pair.0 * (pair.1 / pair.0).powf(((key - low) / (high - low)).clamp(-0.25, 1.2))
}

/// How steep the field is at a distance from the middle of the pole: the voltage for each
/// millimetre per second.
#[inline]
fn slope(kind: Pickup, u: f32, gap: f32) -> f32 {
    let q = u / gap;
    match kind {
        Pickup::Plate => 0.5 + 0.5 * q / (1.0 + q * q).sqrt(),
        _ => {
            let r = 1.0 / (1.0 + q * q);
            // Three halves of a power, times the way: the field of a small magnet.
            2.0 * q * r * r
        }
    }
}

impl Voice {
    pub fn new() -> Self {
        Self {
            all: Box::new([REST; GROUPS]),
            used: 0,
            hammer: Hammer::default(),
            key: 60.0,
            model: 0,
            awake: false,
            down: false,
            kept: false,
            damped: true,
            fast: true,
            ch: 0,
            gain: 0.0,
            sides: (1.0, 1.0),
            bend: 0.0,
            press: 0.0,
            loud: 0.0,
            gap: 1.0,
            height: 0.0,
            seen: (0.0, 0.0),
            norm: 0.0,
            swing: 1.0,
            freq: 440.0,
            leak: 0.0,
            dc: 0.0,
        }
    }

    pub fn silence(&mut self) {
        for g in self.all.iter_mut() {
            g.x = [0.0; LANES];
            g.y = [0.0; LANES];
            g.awake = false;
        }
        self.hammer = Hammer::default();
        self.awake = false;
        self.down = false;
        self.kept = false;
        self.loud = 0.0;
        self.leak = 0.0;
    }

    /// Swing of the tip in millimetres that a key at full strength causes.
    pub fn reach(m: &Model, key: f32) -> f32 {
        course(m.swing, key, 28.0, 100.0)
    }

    /// Distance of the pickup before anyone has moved it.
    pub fn own_gap(m: &Model, key: f32) -> f32 {
        course(m.gap, key, 28.0, 100.0)
    }

    pub fn strike(&mut self, m: &Model, model: usize, key: f32, s: &Set, rate: f32) {
        let fresh = !self.awake || self.model != model;
        if fresh {
            self.all.fill(REST);
            self.leak = 0.0;
            self.dc = 0.0;
        }
        self.key = key;
        self.model = model;
        self.freq = s.freq;
        self.fast = !matches!(m.body, Body::Wire(_)) && rate < 80_000.0;
        let rate = if self.fast { rate * 2.0 } else { rate };
        let hit = (m.hit * s.strike).clamp(0.01, 0.97);
        let up = (key - 60.0) / 12.0;
        let t0 = course(m.decay, key, 36.0, 84.0) * s.decay;
        let top = (rate * 0.45).min(16_000.0);
        let mut count = 0;
        let mut add = |all: &mut [Group; GROUPS], freq: f32, t60: f32, hit: f32, tip: f32| {
            if count >= MODES {
                return;
            }
            let (g, k) = (&mut all[count / LANES], count % LANES);
            let on = (freq < top) as u8 as f32;
            let w = TAU * freq;
            g.freq[k] = freq;
            g.t60[k] = t60;
            g.hit[k] = hit * on;
            g.hit_at[k] = hit * on / w;
            g.tip[k] = tip * on;
            g.tip_at[k] = tip * on / w;
            g.awake = true;
            count += 1;
        };
        let mut wire = 0.0;
        match m.body {
            Body::Tine(spring) => {
                let quick = 1.0 / (1.0 + 0.6 * s.bar * m.bar);
                for (n, r) in RATIOS.iter().enumerate() {
                    let r =
                        if n == 0 { 1.0 } else { r * (1.0 + spring * (1.0 + 0.25 * n as f32) + 0.012 * ((key * 1.7 + n as f32).sin())) };
                    let t = if n == 0 { t0 * quick } else { t0 * s.bell_decay * m.dull.recip().min(4.0) * 0.16 / (r * 0.16).powf(0.7) };
                    let tip = if n == 0 { 1.0 } else { m.bell * s.bell * [1.0, -1.0][n % 2] };
                    add(&mut self.all, s.freq * r, t, shape(n, hit), 2.0 * tip);
                }
                if m.bar * s.bar > 0.0 {
                    // The heavy half of the fork takes part of the blow and gives it back slowly.
                    let b = m.bar * s.bar;
                    add(&mut self.all, s.freq * (1.0 + 0.0009 + 0.10 / s.freq), t0 * 1.6, 0.42 * b * shape(0, hit), 1.1);
                    add(&mut self.all, s.freq * (1.0 - 0.0007 - 0.07 / s.freq), t0 * 1.3, 0.20 * b * shape(0, hit), -0.9);
                }
            }
            Body::Free(ratios) => {
                for (n, r) in ratios.iter().enumerate() {
                    let nf = n as f32;
                    let t = t0 / (1.0 + m.dull * (r - 1.0) * 1.2).powf(0.9) * if n == 0 { 1.0 } else { s.bell_decay };
                    let hit = if n == 0 { 1.4 } else { 1.4 * (PI * (0.5 - 0.42 * hit) * (nf + 1.0)).cos().abs().max(0.15) };
                    add(&mut self.all, s.freq * r, t, hit, if n == 0 { 1.4 } else { 1.4 * m.bell * s.bell });
                }
                if m.bar * s.bar > 0.0 {
                    add(&mut self.all, s.freq * 1.0013, t0 * 1.2, 0.6 * m.bar * s.bar, 0.8);
                }
            }
            Body::Wire(stiff) => {
                let b = stiff * ((-0.055 * key - 7.4).exp() * 0.4 + (0.080 * key - 14.6).exp());
                let first = (1.0 + b).sqrt();
                let b1 = 6.9 / t0;
                let b3 = 2.2e-8 * m.dull / s.decay.sqrt() / s.bell_decay;
                let twice = m.pickup == Pickup::Crystal && key > 40.0;
                let each = if twice { MODES / 2 } else { MODES };
                for n in 1..=each {
                    let nf = n as f32;
                    let f = s.freq * nf * (1.0 + b * nf * nf).sqrt() / first;
                    if f > top {
                        break;
                    }
                    let w = TAU * f;
                    let t = 6.9 / (b1 * (1.0 + 0.10 * nf.sqrt()) + b3 * w * w);
                    let x = PI * nf;
                    let tip = match m.pickup {
                        Pickup::Bridge => (s.coils.0 * (x * 0.115).sin() + s.coils.1 * (x * 0.235).sin()) * 1.2,
                        _ => [1.0, -1.0][n % 2] / (1.0 + (nf / 26.0).powi(2)),
                    } * if n == 1 { 1.0 } else { s.bell.powf(0.5) };
                    // The tip is about a centimetre wide.
                    let h = 1.414 * (x * hit).sin() / (1.0 + (nf * 0.010 * 2f32.powf(0.5 * up.max(-2.0))).powi(2));
                    add(&mut self.all, f, t, h, tip);
                    if twice {
                        add(&mut self.all, f * (1.0 + 0.00035 * (1.0 + s.bar)), t * 1.25, h * 0.8, tip * 0.85);
                    }
                }
                wire = b;
            }
        }
        let used = count.div_ceil(LANES);
        for k in count..used * LANES {
            let g = &mut self.all[k / LANES];
            g.freq[k % LANES] = 0.0;
            g.hit[k % LANES] = 0.0;
            g.tip[k % LANES] = 0.0;
            g.tip_at[k % LANES] = 0.0;
            g.hit_at[k % LANES] = 0.0;
            g.x[k % LANES] = 0.0;
            g.y[k % LANES] = 0.0;
        }
        self.used = used;
        let _ = wire;
        self.tune(rate);
        self.lift(s.mute, rate);
        self.gap = Self::own_gap(m, key);
        self.height = m.height;
        self.swing = Self::reach(m, key);
        self.gain = m.level * s.volume * wright_dsp::db(super::even::lift(model, key));
        self.sides = wright_dsp::pan(s.place);
        self.seen = (f32::NAN, f32::NAN);

        let force = wright_dsp::db((s.vel - 1.0) * s.dynamics);
        let contact = (m.contact.0 * 0.001 * 2f32.powf(-m.contact.1 * up - s.hard)).clamp(0.00012, 0.02);
        match m.start {
            Start::Hammer => {
                let w = TAU * s.freq;
                let phi = self.all[0].hit[0];
                let tip = self.all[0].tip[0].abs().max(0.3);
                // A heavy hammer would stay, and the bar would give the blow back to it.
                let mass = m.mass.min(0.35 / (phi * phi).max(0.1));
                let light = 1.0 / (1.0 / mass + phi * phi);
                // How fast the hammer has to fly, so that the first mode swings as far as wanted.
                // The softer the blow, the longer the tip stays; on high keys never longer than
                // half a swing, or it would stop the note that it starts.
                let contact = contact * (force * 2.5).powf(-0.28);
                let contact = contact / (1.0 + (contact * s.freq * 2.1).powi(2)).sqrt();
                let q = w * contact;
                let pulse = if (q / PI - 1.0).abs() < 0.02 { 0.785 } else { ((q * 0.5).cos() / (1.0 - (q / PI).powi(2))).abs() }.max(0.2);
                let speed = self.swing * w / tip / (2.0 * phi.abs().max(0.08) * light * pulse) * force;
                const P: f32 = 2.3;
                let usual = speed;
                self.hammer = Hammer {
                    speed,
                    stiff: light * (3.1 / contact).powf(P + 1.0) / usual.powf(P - 1.0),
                    mass: 1.0 / mass,
                    most: speed * rate * mass,
                    left: (0.030 * rate) as u32,
                    touched: false,
                    // It starts at the bar, wherever that is just now.
                    at: self.place_at_hammer(),
                };
            }
            Start::Tangent => {
                // The post lifts the end of the string: every mode gets the same speed, up to
                // the point where the rubber is too soft for it.
                let edge = 0.55 / contact * 2f32.powf(1.1 * (s.vel - 0.6));
                let v = self.swing * TAU * s.freq * 0.5 * force;
                self.kick(|_, f| v / (1.0 + (f / edge).powi(2)));
                self.hammer.left = 0;
            }
            Start::Pad => {
                let soft = 3.5 / contact;
                let first = s.freq;
                let v = self.swing * TAU * first * 0.5 * force;
                self.kick(|h, f| v * h * first / f / (1.0 + (f / soft).powi(2)));
                self.hammer.left = 0;
            }
        }
        self.awake = true;
        self.down = true;
        self.damped = false;
    }

    fn kick(&mut self, f: impl Fn(f32, f32) -> f32) {
        for g in &mut self.all[..self.used] {
            for k in 0..LANES {
                if g.freq[k] > 0.0 && g.tip[k] != 0.0 {
                    g.x[k] += f(g.hit[k], g.freq[k]);
                }
            }
        }
    }

    fn place_at_hammer(&self) -> f32 {
        self.all[..self.used].iter().map(|g| (0..LANES).map(|k| g.hit_at[k] * g.y[k]).sum::<f32>()).sum()
    }

    fn tune(&mut self, rate: f32) {
        let ratio = (self.bend / 12.0).exp2();
        for g in &mut self.all[..self.used] {
            for k in 0..LANES {
                let f = g.freq[k] * ratio;
                let on = f > 1.0 && f < rate * 0.47;
                let loss = if on { (-6.907_755 / (g.t60[k].max(1e-3) * rate)).exp() } else { 0.0 };
                let w = std::f64::consts::TAU * (f / rate) as f64;
                g.cos[k] = w.cos() as f32 * loss;
                g.sin[k] = w.sin() as f32 * loss;
            }
        }
    }

    pub fn set_bend(&mut self, semis: f32, rate: f32) {
        if semis != self.bend {
            self.bend = semis;
            self.tune(if self.fast { rate * 2.0 } else { rate });
        }
    }

    fn lift(&mut self, mute: f32, rate: f32) {
        let base = self.freq;
        for g in &mut self.all[..self.used] {
            for k in 0..LANES {
                // A strip of felt at the bridge takes the high partials first.
                g.damp[k] =
                    if mute > 0.0 { (-6.907_755 * mute * mute * (6.0 + 14.0 * (g.freq[k] / base).sqrt()) / rate).exp() } else { 1.0 };
            }
        }
    }

    pub fn undamp(&mut self, mute: f32, rate: f32) {
        self.damped = false;
        self.lift(mute, if self.fast { rate * 2.0 } else { rate });
    }

    /// The felt lands: `seconds` until the first mode has lost 60 dB.
    pub fn damp(&mut self, seconds: f32, rate: f32) {
        let rate = if self.fast { rate * 2.0 } else { rate };
        self.damped = true;
        let base = self.freq;
        for g in &mut self.all[..self.used] {
            for k in 0..LANES {
                let t = seconds / (1.0 + 0.35 * (g.freq[k] / base - 1.0).max(0.0).sqrt());
                g.damp[k] = (-6.907_755 / (t.max(1e-3) * rate)).exp();
            }
        }
    }

    /// The key has let go of a string: all of it swings now, a good deal lower.
    pub fn let_go(&mut self, rate: f32) {
        if self.hammer.left == 0 {
            for f in self.all[..self.used].iter_mut().flat_map(|g| g.freq.iter_mut()) {
                *f *= 0.79;
            }
            self.tune(rate);
        }
    }

    pub fn is_low(&self) -> bool {
        self.loud < 1e-5
    }

    /// Adds `out.0.len()` samples at the rate of this voice. `near` multiplies the distance of the
    /// pickup, `lift` shifts its height in distances, `even` is how much of the level that a
    /// moved pickup would change is made up for.
    pub fn render(&mut self, m: &Model, l: &mut [f32], r: &mut [f32], near: f32, lift: f32, rate: f32) {
        let n = l.len();
        let rate = if self.fast { rate * 2.0 } else { rate };
        let gap = self.gap * near * (1.0 - 0.55 * self.press);
        let height = (self.height + lift) * gap;
        if (gap, height) != self.seen {
            self.seen = (gap, height);
            // Loudness of a full swing with this place of the pickup.
            let mut sum = 0.0;
            for k in 0..24 {
                let (s, c) = ((k as f32 + 0.5) / 24.0 * TAU).sin_cos();
                let v = slope(m.pickup, self.swing * 0.55 * s + height, gap) * c;
                sum += v * v;
            }
            let speed = self.swing * 0.55 * TAU * self.freq;
            self.norm = if m.pickup == Pickup::Crystal {
                1.0 / (self.swing * TAU * self.freq)
            } else {
                1.0 / ((sum / 12.0).sqrt() * speed).max(1e-9)
            } * 0.16;
        }
        let mut at = [0f32; 2 * wright_core::SLICE];
        let mut speed = [0f32; 2 * wright_core::SLICE];
        let used = self.used;
        if self.hammer.left > 0 {
            let h = &mut self.hammer;
            let dt = 1.0 / rate;
            for t in 0..n {
                let mut place = 0.0;
                for g in &self.all[..used] {
                    for k in 0..LANES {
                        place += g.hit_at[k] * g.y[k];
                    }
                }
                let deep = h.at - place;
                let force = if deep > 0.0 && h.left > 0 { (h.stiff * deep.powf(2.3)).min(h.most) } else { 0.0 };
                h.speed -= force * h.mass * dt;
                h.at += h.speed * dt;
                h.touched |= force > 0.0;
                h.left = if h.touched && deep < -1e-4 && force == 0.0 { 0 } else { h.left.saturating_sub(1) };
                let push = force * dt;
                let (mut a, mut v) = (0.0, 0.0);
                for g in &mut self.all[..used] {
                    let mut sa = [0f32; LANES];
                    let mut sv = [0f32; LANES];
                    for k in 0..LANES {
                        let x = (g.cos[k] * g.x[k] - g.sin[k] * g.y[k]) * g.damp[k] + g.hit[k] * push;
                        let y = (g.sin[k] * g.x[k] + g.cos[k] * g.y[k]) * g.damp[k];
                        g.x[k] = x;
                        g.y[k] = y;
                        sa[k] = y * g.tip_at[k];
                        sv[k] = x * g.tip[k];
                    }
                    a += sa.iter().sum::<f32>();
                    v += sv.iter().sum::<f32>();
                    g.awake = true;
                }
                at[t] = a;
                speed[t] = v;
            }
        } else {
            let scale = self.norm * self.gain;
            for g in self.all[..used].iter_mut().filter(|g| g.awake) {
                let (mut cos, mut sin) = (g.cos, g.sin);
                for k in 0..LANES {
                    cos[k] *= g.damp[k];
                    sin[k] *= g.damp[k];
                }
                let (mut x, mut y) = (g.x, g.y);
                for t in 0..n {
                    let mut sa = [0f32; LANES];
                    let mut sv = [0f32; LANES];
                    for k in 0..LANES {
                        let nx = cos[k] * x[k] - sin[k] * y[k];
                        y[k] = sin[k] * x[k] + cos[k] * y[k];
                        x[k] = nx;
                        sa[k] = y[k] * g.tip_at[k];
                        sv[k] = nx * g.tip[k];
                    }
                    at[t] += sa.iter().sum::<f32>();
                    speed[t] += sv.iter().sum::<f32>();
                }
                let mut most = 0f32;
                for k in 0..LANES {
                    most = most.max((x[k] * x[k] + y[k] * y[k]) * g.tip[k] * g.tip[k]);
                }
                g.awake = most.sqrt() * scale > 2e-6;
                if g.awake {
                    (g.x, g.y) = (x, y);
                } else {
                    (g.x, g.y) = ([0.0; LANES], [0.0; LANES]);
                }
            }
        }
        let gain = self.norm * self.gain;
        let (gl, gr) = (gain * self.sides.0, gain * self.sides.1);
        let mut loud = 0f32;
        match m.pickup {
            Pickup::Crystal => {
                for t in 0..n {
                    let y = speed[t];
                    loud = loud.max(y.abs());
                    l[t] += y * gl;
                    r[t] += y * gr;
                }
            }
            Pickup::Plate => {
                // The plate hears the place and not the speed, above the corner of its resistor.
                let c = wright_dsp::corner(900.0, rate);
                for t in 0..n {
                    let y = slope(m.pickup, at[t] + height, gap) * speed[t];
                    self.leak += (y - self.leak) * c;
                    let y = 0.35 * y + self.leak * (1.0 + 0.4 * (self.freq / 900.0).min(4.0));
                    loud = loud.max(y.abs());
                    l[t] += y * gl;
                    r[t] += y * gr;
                }
            }
            _ => {
                for t in 0..n {
                    let y = slope(m.pickup, at[t] + height, gap) * speed[t];
                    loud = loud.max(y.abs());
                    l[t] += y * gl;
                    r[t] += y * gr;
                }
            }
        }
        let loud = loud * gain;
        self.loud = if loud > self.loud { loud } else { self.loud * 0.985 + 0.015 * loud };
        if self.hammer.left == 0 && self.all[..used].iter().all(|g| !g.awake) {
            self.awake = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shapes_of_a_clamped_bar_are_right() {
        for n in 0..5 {
            assert!(shape(n, 0.0).abs() < 1e-3);
            assert!((shape(n, 1.0).abs() - 2.0).abs() < 0.02, "{n}: {}", shape(n, 1.0));
        }
        // The second mode stands still at 78 % of the length.
        assert!(shape(1, 0.7834).abs() < 0.01, "{}", shape(1, 0.7834));
    }

    #[test]
    fn a_centred_pickup_doubles_the_pitch() {
        let sum = |height: f32, h: f32| -> f32 {
            (0..256)
                .map(|k| {
                    let a = k as f32 / 256.0 * TAU;
                    slope(Pickup::Coil, 0.4 * a.sin() + height, 1.0) * a.cos() * (a * h).cos()
                })
                .sum::<f32>()
                .abs()
                + (0..256)
                    .map(|k| {
                        let a = k as f32 / 256.0 * TAU;
                        slope(Pickup::Coil, 0.4 * a.sin() + height, 1.0) * a.cos() * (a * h).sin()
                    })
                    .sum::<f32>()
                    .abs()
        };
        assert!(sum(0.0, 1.0) < 1e-3 * sum(0.0, 2.0));
        assert!(sum(0.6, 1.0) > 3.0 * sum(0.6, 2.0));
    }

    /// Swing after the blow against the swing that was asked for: prints a row for each key.
    #[test]
    #[ignore]
    fn print_the_blow() {
        for model in [0usize, 2, 9] {
            for key in (24..=108).step_by(6) {
                let key = key as f32;
                let m = &MODELS[model];
                let mut v = Voice::new();
                let set = Set {
                    freq: wright_dsp::hz(key),
                    vel: 1.0,
                    dynamics: 26.0,
                    hard: 0.0,
                    strike: 1.0,
                    decay: 1.0,
                    bell: 1.0,
                    bell_decay: 1.0,
                    bar: 1.0,
                    damper: 1.0,
                    mute: 0.0,
                    volume: 1.0,
                    place: 0.0,
                    coils: (1.0, 0.0),
                };
                v.strike(m, model, key, &set, 48_000.0);
                let (speed, stiff) = (v.hammer.speed, v.hammer.stiff);
                let mut blocks = 0;
                let (mut l, mut r) = ([0f32; 64], [0f32; 64]);
                while v.hammer.left > 0 {
                    v.render(m, &mut l, &mut r, 1.0, 0.0, 48_000.0);
                    blocks += 1;
                }
                let g = &v.all[0];
                let of = |k: usize| (g.x[k] * g.x[k] + g.y[k] * g.y[k]).sqrt() * g.tip[k].abs() / (v.swing * TAU * g.freq[0].max(1.0));
                println!(
                    "{model} {key} got {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} speed {speed:.0} stiff {stiff:.2e} blocks {blocks} leaves {:.1} gap {:.2} swing {:.2}",
                    of(0),
                    of(1),
                    of(2),
                    of(3),
                    of(4),
                    of(5),
                    of(6),
                    v.hammer.speed,
                    v.gap,
                    v.swing
                );
            }
        }
    }
}

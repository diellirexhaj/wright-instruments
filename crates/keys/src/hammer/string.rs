//! The physics of one key: which partials its strings have, how long they ring, and what the
//! felt of the hammer does in the few thousandths of a second in which it touches them.

use wright_dsp::Rng;

/// How the strings are set in motion.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    Felt,
    /// Quill, finger or plectrum.
    Pluck,
    /// A bar, a tine or a bell is struck: the partials are not those of a string.
    Bar(&'static [f32]),
}

/// What makes one instrument different from another.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub start: Start,
    /// Length in metres, which decides on the length of the bass strings.
    pub size: f32,
    /// Hardness and weight of the hammers, 1 is a concert grand.
    pub hard: f32,
    pub mass: f32,
    /// Cents between the strings of one key.
    pub unison: f32,
    /// Loss of all partials, and of the high ones.
    pub loss: f32,
    pub dull: f32,
    pub stiff: f32,
    /// Where the hammer hits, as a part of the length.
    pub strike: f32,
    /// How quickly the dampers work; 0 for instruments without any.
    pub damper: f32,
    pub knock: f32,
    /// Size, brightness and decay of the sound board.
    pub board: (f32, f32, f32),
    pub level: f32,
}

impl Model {
    /// An instrument between two others. Strings and bars don't mix: the nearer one decides.
    pub fn blend(&self, to: &Model, t: f32) -> Model {
        let near = if t < 0.5 { self } else { to };
        let line = |a: f32, b: f32| a + (b - a) * t;
        // Zero means that there is none of it, which has no place on a scale of ratios.
        let ratio = |a: f32, b: f32| if a > 0.0 && b > 0.0 { a * (b / a).powf(t) } else { line(a, b) };
        Model {
            start: near.start,
            size: ratio(self.size, to.size),
            hard: ratio(self.hard, to.hard),
            mass: ratio(self.mass, to.mass),
            unison: line(self.unison, to.unison),
            loss: ratio(self.loss, to.loss),
            dull: ratio(self.dull, to.dull),
            stiff: ratio(self.stiff, to.stiff),
            strike: ratio(self.strike, to.strike),
            damper: near.damper,
            knock: line(self.knock, to.knock),
            board: (line(self.board.0, to.board.0), line(self.board.1, to.board.1), line(self.board.2, to.board.2)),
            level: ratio(self.level, to.level),
        }
    }
}

const GRAND: Model = Model {
    start: Start::Felt,
    size: 2.74,
    hard: 1.0,
    mass: 1.0,
    unison: 0.55,
    loss: 1.0,
    dull: 1.0,
    stiff: 1.0,
    strike: 0.122,
    damper: 1.0,
    knock: 1.0,
    board: (1.0, 0.0, 1.0),
    level: 1.0,
};

/// Bars that are cut so that their second partial is two octaves up, as on a marimba.
const MARIMBA: Start = Start::Bar(&[1.0, 3.98, 9.4, 16.9]);
const STEEL: Start = Start::Bar(&[1.0, 2.756, 5.404, 8.933, 13.34]);
const TINES: Start = Start::Bar(&[1.0, 6.27, 17.55]);
const TUBES: Start = Start::Bar(&[0.5, 1.0, 1.505, 2.0, 2.61, 3.31, 4.06, 4.9]);

pub const NAMES: &[&str] = &[
    "Concert grand",
    "Studio grand",
    "Baby grand",
    "Upright",
    "Saloon upright",
    "Felt upright",
    "Fortepiano 1795",
    "Square piano 1840",
    "Electric grand",
    "Harpsichord",
    "Clavichord",
    "Concert harp",
    "Cimbalom",
    "Toy piano",
    "Celesta",
    "Tubular bells",
    "Marimba",
    "Vibraphone",
    "Thumb piano",
    "Glockenspiel",
];

pub const MODELS: [Model; 20] = [
    GRAND,
    Model { size: 2.11, hard: 1.1, unison: 0.7, board: (0.85, 0.05, 0.95), ..GRAND },
    Model { size: 1.55, hard: 0.95, unison: 0.9, stiff: 1.2, board: (0.65, -0.05, 0.85), ..GRAND },
    Model {
        size: 1.25,
        hard: 0.85,
        unison: 1.2,
        loss: 1.25,
        stiff: 1.35,
        strike: 0.13,
        damper: 1.6,
        knock: 1.4,
        board: (0.5, -0.15, 0.7),
        ..GRAND
    },
    Model {
        size: 1.2,
        hard: 3.2,
        unison: 9.0,
        loss: 1.5,
        stiff: 1.5,
        strike: 0.11,
        damper: 2.0,
        knock: 1.6,
        board: (0.42, 0.10, 0.6),
        ..GRAND
    },
    Model {
        size: 1.25,
        hard: 0.045,
        mass: 1.25,
        unison: 1.3,
        loss: 1.1,
        dull: 1.6,
        stiff: 1.2,
        damper: 1.5,
        knock: 3.2,
        board: (0.55, -0.35, 0.8),
        ..GRAND
    },
    Model {
        size: 2.2,
        hard: 1.7,
        mass: 0.32,
        unison: 0.9,
        loss: 2.0,
        dull: 1.5,
        stiff: 0.6,
        strike: 0.10,
        damper: 0.6,
        knock: 0.7,
        board: (0.55, 0.10, 0.6),
        ..GRAND
    },
    Model {
        size: 1.7,
        hard: 1.2,
        mass: 0.5,
        unison: 1.4,
        loss: 1.7,
        dull: 1.4,
        stiff: 0.8,
        strike: 0.11,
        damper: 1.8,
        knock: 1.1,
        board: (0.5, 0.0, 0.6),
        ..GRAND
    },
    Model { size: 1.35, hard: 1.4, unison: 0.5, loss: 0.6, stiff: 1.6, strike: 0.12, knock: 0.15, board: (0.0, 0.0, 0.3), ..GRAND },
    Model {
        start: Start::Pluck,
        size: 2.4,
        hard: 4.0,
        unison: 0.7,
        loss: 1.7,
        dull: 1.0,
        stiff: 0.35,
        strike: 0.14,
        damper: 0.55,
        knock: 0.8,
        board: (0.45, 0.25, 0.6),
        ..GRAND
    },
    Model {
        size: 1.2,
        hard: 7.0,
        mass: 0.10,
        unison: 0.8,
        loss: 3.2,
        dull: 1.3,
        stiff: 0.4,
        strike: 0.03,
        damper: 0.4,
        knock: 0.6,
        board: (0.25, 0.15, 0.4),
        ..GRAND
    },
    Model {
        start: Start::Pluck,
        size: 1.8,
        hard: 0.16,
        unison: 0.0,
        loss: 1.5,
        dull: 1.8,
        stiff: 0.25,
        strike: 0.36,
        damper: 0.0,
        knock: 0.25,
        board: (0.6, -0.15, 0.7),
        ..GRAND
    },
    Model {
        size: 1.3,
        hard: 5.5,
        mass: 0.35,
        unison: 2.6,
        loss: 0.9,
        stiff: 0.6,
        strike: 0.10,
        damper: 0.0,
        knock: 0.8,
        board: (0.45, 0.15, 0.7),
        ..GRAND
    },
    Model { start: STEEL, hard: 6.0, mass: 0.25, loss: 1.6, strike: 0.2, damper: 0.0, knock: 2.0, board: (0.25, 0.1, 0.4), ..GRAND },
    Model { start: STEEL, hard: 0.25, mass: 0.5, loss: 0.9, strike: 0.5, damper: 1.2, knock: 0.7, board: (0.4, 0.0, 0.7), ..GRAND },
    Model {
        start: TUBES,
        hard: 1.2,
        mass: 1.6,
        loss: 0.35,
        dull: 0.7,
        strike: 0.02,
        damper: 1.8,
        knock: 0.6,
        board: (0.3, 0.1, 0.4),
        ..GRAND
    },
    Model {
        start: MARIMBA,
        hard: 0.10,
        mass: 1.1,
        loss: 5.2,
        dull: 6.0,
        strike: 0.5,
        damper: 0.0,
        knock: 1.5,
        board: (0.35, -0.1, 0.4),
        ..GRAND
    },
    Model {
        start: MARIMBA,
        hard: 0.35,
        mass: 1.0,
        loss: 0.55,
        dull: 1.2,
        strike: 0.5,
        damper: 0.8,
        knock: 0.5,
        board: (0.3, 0.1, 0.5),
        ..GRAND
    },
    Model {
        start: TINES,
        hard: 0.30,
        mass: 0.5,
        loss: 2.4,
        dull: 1.5,
        strike: 0.9,
        damper: 0.0,
        knock: 2.0,
        board: (0.22, 0.0, 0.5),
        ..GRAND
    },
    Model {
        start: STEEL,
        hard: 8.0,
        mass: 0.4,
        loss: 0.5,
        dull: 0.8,
        strike: 0.5,
        damper: 0.0,
        knock: 0.8,
        board: (0.2, 0.25, 0.4),
        ..GRAND
    },
];

/// What the player has changed, for one key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub size: f32,
    pub unison: f32,
    pub decay: f32,
    pub after: f32,
    pub stiff: f32,
    pub strike: f32,
    pub character: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Partial {
    pub freq: f32,
    pub t60: f32,
    pub drive: f32,
    /// Left and right share of what is heard, before the place of the key.
    pub side: f32,
}

/// Stiffness of the strings of one key, from the measured course in real pianos: it falls
/// towards the tenor and rises again to the top.
pub fn stiffness(key: f32, m: &Model, size: f32, amount: f32) -> f32 {
    let shorter = (2.74 / (m.size * size)).powf(1.5);
    let bass = (-0.0847 * key - 5.82).exp() * shorter;
    let treble = (0.0926 * key - 13.64).exp() * shorter.sqrt();
    (bass + treble) * m.stiff * amount
}

/// How far each key is off the plain scale so that octaves sound clean, in cents. Tuners do the
/// same by ear: they match the partials, and those of stiff strings lie too high.
pub fn stretch(m: &Model, size: f32, amount: f32) -> [f32; 128] {
    let mut out = [0f32; 128];
    if matches!(m.start, Start::Bar(_)) {
        return out;
    }
    let step = |low: usize| {
        let b = |k: usize| stiffness(k as f32, m, size, amount);
        // In the bass one listens to the sixth partial against the third, higher up to the
        // fourth against the second.
        let r = 2.0 + 1.0 / (1.0 + ((low as f32 - 48.0) / 7.0).exp());
        let (l, u) = (b(low), b((low + 12).min(127)));
        1200.0 * 0.5 * ((1.0 + 4.0 * r * r * l) / (1.0 + r * r * u)).log2() / 12.0
    };
    for k in 70..128 {
        out[k] = out[k - 1] + step(k.saturating_sub(12)).clamp(0.0, 8.0);
    }
    for k in (0..69).rev() {
        out[k] = out[k + 1] - step(k).clamp(0.0, 8.0);
    }
    out
}

pub const FAST: usize = 112;
pub const SLOW: usize = 48;
pub const PARTIALS: usize = FAST + 2 * SLOW;

/// All partials of a key. The first ones carry the blow and lose their energy to the sound
/// board; the others stay behind, a little out of tune, and make the long singing tail.
pub fn partials(key: u8, freq: f32, m: &Model, s: &Setting, rate: f32, out: &mut Vec<Partial>) {
    out.clear();
    let k = key as f32;
    let mut rng = Rng::new(key as u32 * 7919 + 13);
    let top = (rate * 0.45).min(15_000.0);
    let b1 = (0.32 + 0.78 * 2f32.powf((k - 60.0) * 0.1)) * m.loss / s.decay;
    let b3 = 2.7e-9 * (1.0 + ((k - 84.0) / 10.0).exp()) * m.dull / s.decay.sqrt();
    let mut wild = |spread: f32| (rng.bell() * spread * (0.3 + s.character)).exp();
    let place = (m.strike * (1.0 - 0.35 * ((k - 60.0) / 48.0).clamp(0.0, 1.0)) * s.strike).clamp(0.005, 0.5);
    if let Start::Bar(ratios) = m.start {
        for (n, r) in ratios.iter().enumerate() {
            let f = freq * r;
            if f > top {
                break;
            }
            let w = std::f32::consts::TAU * f;
            // Struck in the middle, a bar has less of its overtones.
            let drive = if n == 0 { 1.0 } else { 0.62 / (n as f32).sqrt() * (1.0 - place * (1.0 - 0.5 * (n % 2) as f32)) };
            let t60 = 6.9 / (b1 * (0.55 + 0.45 * r) + b3 * w * w);
            out.push(Partial { freq: f, t60, drive, side: 0.0 });
            if s.unison > 0.0 && n < 3 {
                out.push(Partial { freq: f * (1.0 + 0.0006 * s.unison * wild(0.3)), t60: t60 * 0.9, drive: drive * 0.22, side: 0.6 });
            }
        }
        return;
    }
    let b = stiffness(k, m, s.size, s.stiff);
    let first = (1.0 + b).sqrt();
    // The contact is about a centimetre wide and cannot move waves that are shorter.
    let length = (1.0 / (1.0 / (0.09 * 2f32.powf((96.0 - k) / 12.0 * 0.927)).powi(4) + 1.0 / (m.size * s.size * 0.72).powi(4))).powf(0.25);
    let width = 0.011 / length;
    let strings = if m.unison == 0.0 {
        1
    } else if k < 32.0 {
        1
    } else if k < 46.0 {
        2
    } else {
        3
    };
    for n in 1..=FAST {
        let nf = n as f32;
        let f = freq * nf * (1.0 + b * nf * nf).sqrt() / first;
        if f > top {
            break;
        }
        let x = std::f32::consts::PI * nf;
        let hit = ((x * place).sin().powi(2) + 0.012).sqrt();
        let w = x * width;
        let blur = if w < 0.01 { 1.0 } else { (w.sin() / w).abs().max(0.05) };
        let omega = std::f32::consts::TAU * f;
        let loss = b1 * wild(0.35) + b3 * omega * omega;
        let mut drive = hit * blur;
        if n % 2 == 0 {
            // Both ends push the bridge against each other.
            drive = -drive;
        }
        let fast = Partial { freq: f, t60: 6.9 / (loss * if strings > 1 { 1.35 } else { 1.0 }), drive, side: 0.0 };
        out.push(fast);
        if n <= SLOW && s.after > 0.0 {
            for j in 1..=2 {
                if j as usize >= strings && strings > 1 {
                    continue;
                }
                let away = if strings > 1 { m.unison * s.unison * (if j == 1 { 1.0 } else { -0.7 }) * wild(0.5) } else { 0.12 * j as f32 };
                out.push(Partial {
                    freq: f * (away / 1200.0).exp2(),
                    t60: 6.9 / (0.42 * loss),
                    drive: drive * 0.17 * s.after * wild(0.6),
                    side: if j == 1 { 0.7 } else { -0.7 },
                });
            }
        }
    }
}

/// Steps per second of the hammer model.
const FINE: f32 = 192_000.0;

/// Longer than a blow at any usual rate of the sound card.
const RING: usize = 4096;

/// What travels along the string while the hammer touches it.
pub struct Waves {
    to_left: Vec<f32>,
    to_right: Vec<f32>,
}

impl Default for Waves {
    fn default() -> Self {
        Self { to_left: vec![0.0; RING], to_right: vec![0.0; RING] }
    }
}

/// Force of the hammer on the strings over time, at the rate of the sound. `speed` in metres per
/// second, `hard` 1 for normal felt. Returns the momentum it has given away.
pub fn blow(key: u8, freq: f32, m: &Model, speed: f32, hard: f32, place: f32, rate: f32, waves: &mut Waves, out: &mut Vec<f32>) {
    out.clear();
    let Waves { to_left, to_right } = waves;
    let k = key as f32;
    let up = (k - 60.0) / 12.0;
    // Mass in grams, stiffness and exponent of the felt, and the resistance of the strings.
    let top = (up - 1.8).max(0.0);
    let mass = 0.0030 * 2f32.powf(-0.42 * up - 0.5 * top) * m.mass;
    let p = (2.5 + 0.14 * up).clamp(2.1, 3.1);
    let felt = 4.5e9 * 10f32.powf(0.62 * up + 0.45 * top) * m.hard * hard;
    let z = if k < 32.0 {
        4.2
    } else if k < 46.0 {
        5.6
    } else {
        6.2
    };
    let factor = (FINE / rate).round().max(1.0);
    let dt = 1.0 / (rate * factor);
    let round_trip = 1.0 / (freq * dt);
    let (near, far) = ((round_trip * place).max(1.0) as usize, (round_trip * (1.0 - place)).max(1.0) as usize);
    let (mut depth, mut v, mut memory) = (0f32, speed, 0f32);
    let most = (0.014 * rate * factor) as usize;
    let (mut sum, mut count) = (0f32, 0);
    let mut touched = false;
    for i in 0..most {
        let from = |line: &[f32], d: usize| if i >= d && d < RING { line[(i - d) & (RING - 1)] } else { 0.0 };
        let back = -0.97 * from(to_left, near) - 0.90 * from(to_right, far);
        // Felt gives back less than it takes.
        let squeezed = if depth > 0.0 { felt * depth.powf(p) } else { 0.0 };
        memory += (squeezed - memory) * (dt / 9e-6).min(1.0);
        let force = (squeezed - 0.12 * memory).max(0.0).min(4000.0);
        let string = back + force / (2.0 * z);
        to_left[i & (RING - 1)] = from(to_right, far) * -0.90 + force / (2.0 * z);
        to_right[i & (RING - 1)] = from(to_left, near) * -0.97 + force / (2.0 * z);
        v -= force / mass * dt;
        depth += (v - string) * dt;
        touched |= force > 0.0;
        sum += force;
        count += 1;
        if count == factor as usize {
            out.push(sum / factor);
            sum = 0.0;
            count = 0;
        }
        if touched && depth < -2e-4 {
            break;
        }
    }
    out.push(sum / factor);
    // In the treble the hammer still pushes when the string is already swinging. The slow part of
    // the push moves nothing that one could hear, but it would take up all the room.
    if key >= 66 {
        let c = wright_dsp::corner(freq * 0.45, rate);
        let (mut a, mut b) = (wright_dsp::Pole::default(), wright_dsp::Pole::default());
        for f in out.iter_mut() {
            *f = b.high(a.high(*f, c), c);
        }
    }
    // Cutting it off would click.
    let n = out.len();
    let fade = (n / 6).max(1);
    for j in 0..fade {
        out[n - 1 - j] *= j as f32 / fade as f32;
    }
}

/// Strength of the first partials after such a blow, weighted like the ear does it.
pub fn effect(force: &[f32], partials: &[Partial], rate: f32) -> f32 {
    let mut sum = 0.0;
    for p in partials.iter().filter(|p| p.side == 0.0).take(24) {
        let w = std::f32::consts::TAU * p.freq / rate;
        let (cos, sin) = (w.cos(), w.sin());
        let (mut x, mut y) = (0f32, 0f32);
        for f in force {
            (x, y) = (cos * x - sin * y + f, sin * x + cos * y);
        }
        sum += (x * x + y * y) * p.drive * p.drive * ear(p.freq);
    }
    sum.sqrt()
}

/// Low tones are heard less.
pub fn ear(freq: f32) -> f32 {
    1.0 / (1.0 + (130.0 / freq).powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_is_shorter_and_harder_when_it_is_stronger() {
        let (mut soft, mut loud) = (Vec::new(), Vec::new());
        blow(60, 261.6, &GRAND, 0.6, 1.0, 0.12, 48_000.0, &mut Waves::default(), &mut soft);
        blow(60, 261.6, &GRAND, 5.0, 1.0, 0.12, 48_000.0, &mut Waves::default(), &mut loud);
        let peak = |x: &[f32]| x.iter().fold(0f32, |a, b| a.max(*b));
        let length = |x: &[f32]| x.iter().filter(|v| **v > 0.1 * peak(x)).count() as f32 / 48.0;
        assert!(peak(&loud) > 7.0 * peak(&soft), "{} {}", peak(&soft), peak(&loud));
        assert!(length(&loud) < length(&soft), "{} {}", length(&soft), length(&loud));
        assert!((0.6..4.5).contains(&length(&loud)), "{} ms", length(&loud));
    }

    #[test]
    fn the_scale_is_stretched_like_a_tuned_piano() {
        let s = stretch(&GRAND, 1.0, 1.0);
        assert_eq!(s[69], 0.0);
        assert!((-30.0..-3.0).contains(&s[21]), "{}", s[21]);
        assert!((8.0..45.0).contains(&s[108]), "{}", s[108]);
        assert!(s[60].abs() < 2.5, "{}", s[60]);
    }
}

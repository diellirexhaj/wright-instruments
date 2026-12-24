//! Things a sound can be sent through: speakers, boxes, pipes, tins. Each is calculated from its
//! modes, its edges and the first reflections inside it.

use crate::eq::Band;
use crate::long::Long;
use wright_dsp::{Rng, db};

/// How the modes of a thing lie above the first one.
#[derive(Clone, Copy)]
enum Ladder {
    /// Whole multiples, as in an open pipe.
    Pipe,
    /// Odd multiples: a pipe with one closed end.
    Closed,
    /// Three lengths of a box.
    Chest,
    /// A stiff plate.
    Plate,
    /// A bar or rod.
    Bar,
    /// A shell, as a tin or a bell.
    Shell,
}

struct Body {
    name: &'static str,
    /// First mode in Hz, how many, how long the first rings in seconds, loudness of all in dB.
    modes: (Ladder, f32, usize, f32, f32),
    /// Edges of what it can carry, and how sharp they are.
    low: (f32, f32),
    high: (f32, f32),
    bells: [(f32, f32, f32); 3],
    /// First reflection in seconds and its loudness; more follow.
    inside: (f32, f32),
}

const NO: (f32, f32, f32) = (1000.0, 0.0, 1.0);
use Ladder::*;
const BODIES: [Body; 26] = [
    Body {
        name: "One small speaker",
        modes: (Chest, 210.0, 14, 0.012, -9.0),
        low: (110.0, 1.1),
        high: (4900.0, 1.0),
        bells: [(2600.0, 6.0, 1.2), (420.0, -3.0, 0.9), (4100.0, 4.0, 2.5)],
        inside: (0.0011, 0.25),
    },
    Body {
        name: "Two speakers, open back",
        modes: (Chest, 130.0, 18, 0.014, -10.0),
        low: (82.0, 0.9),
        high: (5400.0, 0.9),
        bells: [(2300.0, 5.0, 1.0), (480.0, -4.0, 0.8), (3800.0, 3.0, 2.0)],
        inside: (0.0017, 0.35),
    },
    Body {
        name: "Four speakers, closed box",
        modes: (Chest, 95.0, 22, 0.018, -8.0),
        low: (72.0, 1.4),
        high: (4700.0, 1.1),
        bells: [(110.0, 4.0, 1.4), (650.0, -5.0, 0.8), (2900.0, 6.0, 1.1)],
        inside: (0.0014, 0.30),
    },
    Body {
        name: "Bass cabinet",
        modes: (Chest, 62.0, 16, 0.025, -9.0),
        low: (42.0, 1.2),
        high: (3300.0, 0.8),
        bells: [(85.0, 4.0, 1.2), (400.0, -5.0, 0.8), (1700.0, 4.0, 1.2)],
        inside: (0.0021, 0.25),
    },
    Body {
        name: "Horn speaker",
        modes: (Closed, 390.0, 12, 0.008, -8.0),
        low: (420.0, 1.5),
        high: (6200.0, 1.2),
        bells: [(1500.0, 7.0, 1.4), (3400.0, 5.0, 2.2), NO],
        inside: (0.0024, 0.45),
    },
    Body {
        name: "Megaphone",
        modes: (Closed, 520.0, 9, 0.006, -5.0),
        low: (560.0, 2.2),
        high: (3600.0, 1.8),
        bells: [(1250.0, 8.0, 2.0), (2500.0, 7.0, 2.6), NO],
        inside: (0.0016, 0.5),
    },
    Body {
        name: "Telephone",
        modes: (Chest, 800.0, 6, 0.004, -12.0),
        low: (340.0, 1.4),
        high: (3300.0, 1.6),
        bells: [(1900.0, 5.0, 1.0), (900.0, -3.0, 1.0), NO],
        inside: (0.0003, 0.2),
    },
    Body {
        name: "Kitchen radio",
        modes: (Chest, 260.0, 16, 0.020, -5.0),
        low: (190.0, 1.8),
        high: (5200.0, 0.9),
        bells: [(330.0, 5.0, 2.0), (1400.0, 3.0, 0.9), (3100.0, 5.0, 2.4)],
        inside: (0.0008, 0.4),
    },
    Body {
        name: "Television of long ago",
        modes: (Chest, 170.0, 16, 0.016, -7.0),
        low: (150.0, 1.2),
        high: (7200.0, 0.8),
        bells: [(700.0, 4.0, 1.1), (2700.0, 4.0, 1.6), NO],
        inside: (0.0013, 0.35),
    },
    Body {
        name: "Laptop",
        modes: (Plate, 640.0, 12, 0.006, -7.0),
        low: (420.0, 1.0),
        high: (13_000.0, 0.9),
        bells: [(1100.0, 6.0, 1.6), (4200.0, 4.0, 1.5), (7800.0, 5.0, 2.5)],
        inside: (0.0004, 0.4),
    },
    Body {
        name: "Toy with a battery",
        modes: (Shell, 710.0, 9, 0.012, -3.0),
        low: (600.0, 1.6),
        high: (5000.0, 1.7),
        bells: [(1700.0, 7.0, 2.2), (3600.0, 6.0, 3.0), NO],
        inside: (0.0005, 0.5),
    },
    Body {
        name: "Car door",
        modes: (Plate, 88.0, 20, 0.045, -7.0),
        low: (55.0, 1.1),
        high: (6800.0, 0.8),
        bells: [(120.0, 5.0, 1.3), (900.0, -4.0, 0.7), (2600.0, 3.0, 1.5)],
        inside: (0.0033, 0.35),
    },
    Body {
        name: "Headphones on the table",
        modes: (Chest, 900.0, 8, 0.005, -8.0),
        low: (700.0, 0.8),
        high: (11_000.0, 0.9),
        bells: [(3100.0, 7.0, 1.6), (6500.0, 4.0, 2.0), NO],
        inside: (0.0007, 0.35),
    },
    Body {
        name: "Tin can",
        modes: (Shell, 920.0, 16, 0.060, -1.0),
        low: (380.0, 0.9),
        high: (9800.0, 0.9),
        bells: [(1300.0, 5.0, 2.0), (4700.0, 4.0, 2.2), NO],
        inside: (0.0006, 0.6),
    },
    Body {
        name: "Bucket",
        modes: (Shell, 240.0, 20, 0.090, -2.0),
        low: (140.0, 0.8),
        high: (7000.0, 0.7),
        bells: [(520.0, 5.0, 1.8), NO, NO],
        inside: (0.0019, 0.55),
    },
    Body {
        name: "Oil drum",
        modes: (Shell, 96.0, 26, 0.260, -3.0),
        low: (60.0, 0.8),
        high: (5600.0, 0.7),
        bells: [(190.0, 5.0, 1.6), (1100.0, 3.0, 1.2), NO],
        inside: (0.0049, 0.6),
    },
    Body {
        name: "Glass jar",
        modes: (Shell, 1480.0, 14, 0.120, -3.0),
        low: (320.0, 0.8),
        high: (14_000.0, 0.8),
        bells: [(2900.0, 5.0, 2.2), (820.0, 6.0, 3.0), NO],
        inside: (0.0009, 0.5),
    },
    Body {
        name: "Cardboard box",
        modes: (Chest, 230.0, 20, 0.010, -4.0),
        low: (120.0, 0.8),
        high: (3400.0, 0.7),
        bells: [(310.0, 5.0, 1.5), (1100.0, -3.0, 0.9), NO],
        inside: (0.0015, 0.4),
    },
    Body {
        name: "Wooden drawer",
        modes: (Chest, 185.0, 22, 0.030, -3.0),
        low: (110.0, 0.8),
        high: (5200.0, 0.7),
        bells: [(260.0, 4.0, 1.6), (780.0, 3.0, 1.2), NO],
        inside: (0.0023, 0.45),
    },
    Body {
        name: "Wardrobe with coats",
        modes: (Chest, 78.0, 18, 0.022, -6.0),
        low: (45.0, 0.8),
        high: (2100.0, 0.6),
        bells: [(150.0, 5.0, 1.0), NO, NO],
        inside: (0.0042, 0.30),
    },
    Body {
        name: "Garden hose",
        modes: (Pipe, 86.0, 30, 0.060, 0.0),
        low: (90.0, 0.8),
        high: (3900.0, 0.8),
        bells: [(1500.0, 4.0, 1.5), NO, NO],
        inside: (0.0116, 0.7),
    },
    Body {
        name: "Drain pipe",
        modes: (Closed, 43.0, 40, 0.140, 0.0),
        low: (50.0, 0.8),
        high: (4200.0, 0.7),
        bells: [(300.0, 3.0, 1.0), NO, NO],
        inside: (0.0232, 0.75),
    },
    Body {
        name: "Radiator",
        modes: (Bar, 210.0, 18, 0.420, -3.0),
        low: (120.0, 0.8),
        high: (8800.0, 0.7),
        bells: [(1700.0, 4.0, 1.5), NO, NO],
        inside: (0.0029, 0.5),
    },
    Body {
        name: "Sheet of steel",
        modes: (Plate, 72.0, 40, 0.500, -2.0),
        low: (90.0, 0.8),
        high: (12_000.0, 0.7),
        bells: [(3200.0, 4.0, 0.9), NO, NO],
        inside: (0.0061, 0.4),
    },
    Body {
        name: "Belly of a guitar",
        modes: (Chest, 98.0, 26, 0.060, -3.0),
        low: (75.0, 0.9),
        high: (6500.0, 0.6),
        bells: [(105.0, 5.0, 2.4), (215.0, 4.0, 2.2), (2400.0, 3.0, 1.1)],
        inside: (0.0012, 0.3),
    },
    Body {
        name: "Under water",
        modes: (Chest, 40.0, 12, 0.080, -8.0),
        low: (30.0, 0.8),
        high: (420.0, 1.3),
        bells: [(180.0, 6.0, 1.2), (320.0, 5.0, 2.0), NO],
        inside: (0.0071, 0.4),
    },
];

pub const NAMES: &[&str] = &{
    let mut out = ["None"; BODIES.len() + 1];
    let mut k = 0;
    while k < BODIES.len() {
        out[k + 1] = BODIES[k].name;
        k += 1;
    }
    out
};

pub struct Ready {
    pub ears: Option<Box<[Long; 2]>>,
}

/// Loudness of a response for sound that has equal power in every octave.
fn loudness(x: &[f32]) -> f32 {
    // After Paul Kellet's filter for pink noise, written down on the music-dsp list.
    let mut s = [0f32; 3];
    x.iter()
        .map(|x| {
            s[0] = 0.99765 * s[0] + x * 0.099_046;
            s[1] = 0.963 * s[1] + x * 0.296_516_4;
            s[2] = 0.57 * s[2] + x * 1.052_691_3;
            let y = s[0] + s[1] + s[2] + x * 0.1848;
            y * y
        })
        .sum::<f32>()
        .sqrt()
}

pub fn calculate(which: usize, size: f32, rate: f32) -> [Vec<f32>; 2] {
    let b = &BODIES[which.min(BODIES.len() - 1)];
    let (ladder, first, count, ring, loud) = b.modes;
    let long = ((ring * size * 2.2 + 0.03) * rate) as usize;
    let mut ears: [Vec<f32>; 2] = std::array::from_fn(|ear| {
        let mut x = vec![0f32; long];
        x[0] = 1.0;
        // Reflections between the walls, a little apart for the two ears.
        let (gap, back) = b.inside;
        let mut g = back;
        let mut t = gap * size * if ear == 0 { 1.0 } else { 1.07 };
        for k in 0..14 {
            let i = (t * rate) as usize;
            if i + 1 < long {
                x[i] += if k % 2 == 0 { -g } else { g };
            }
            t += gap * size * (0.83 + 0.11 * (k % 4) as f32);
            g *= back.sqrt();
        }
        let mut rng = Rng::new(400 + which as u32);
        let level = db(loud) / (count as f32).sqrt();
        for m in 0..count {
            let k = m as f32;
            let ratio = match ladder {
                Pipe => k + 1.0,
                Closed => 2.0 * k + 1.0,
                Bar => ((2.0 * k + 3.0) / 3.0).powi(2),
                Plate => (1.0 + (m % 6) as f32 * 0.61).powi(2) + 0.7 * (m / 6) as f32 * (1.0 + m as f32 * 0.13),
                Shell => 1.0 + 0.57 * k + 0.11 * k * k * 0.3,
                Chest => ((1.0 + (m % 4) as f32).powi(2) + 1.9 * ((m / 2 % 3) as f32).powi(2) + 3.1 * ((m / 5) as f32).powi(2)).sqrt(),
            };
            let f = first / size * ratio * (1.0 + 0.012 * rng.both() * if ear == 0 { 1.0 } else { -1.0 });
            let strength = level * (0.45 + 0.55 * rng.unit()) * if rng.unit() > 0.5 { 1.0 } else { -1.0 };
            if f > 0.42 * rate || f > 15_000.0 {
                continue;
            }
            let time = ring * size / (1.0 + 0.35 * (ratio - 1.0).max(0.0).sqrt());
            let (w, fall) = (std::f64::consts::TAU * f as f64 / rate as f64, (-6.9 / (time * rate).max(1.0)).exp());
            // A damped sine by turning a pointer; loud modes that ring shortly count as much as long ones.
            let mut g = strength * (w as f32 * 2.0).min(0.7);
            for (i, x) in x.iter_mut().enumerate() {
                *x += g * (w * i as f64).sin() as f32;
                g *= fall;
                if g.abs() < 1e-7 {
                    break;
                }
            }
        }
        x
    });
    let [l, r] = &mut ears;
    let mut band = |kind: usize, f: f32, g: f32, q: f32| {
        let mut e = Band::default();
        e.tune(kind, (f / size.powf(0.6)).clamp(20.0, 0.45 * rate), g, q, rate);
        e.run(l, r);
    };
    band(4, b.low.0, 0.0, b.low.1 * 0.7);
    band(5, b.high.0, 0.0, b.high.1 * 0.7);
    for (f, g, q) in b.bells {
        if g != 0.0 {
            band(1, f, g, q);
        }
    }
    for x in &mut ears {
        let n = x.len();
        let tail = n / 8;
        for (i, v) in x[n - tail..].iter_mut().enumerate() {
            *v *= 1.0 - i as f32 / tail as f32;
        }
    }
    let mut one = vec![0f32; 4800];
    one[0] = 1.0;
    let g = loudness(&one) / (0.5 * (loudness(&ears[0]) + loudness(&ears[1]))).max(1e-9);
    ears.iter_mut().flatten().for_each(|x| *x *= g);
    ears
}

/// `order`: which body (0 none), its size.
pub fn build(order: &[f32; 12], rate: f32) -> Ready {
    if order[0] < 0.5 {
        return Ready { ears: None };
    }
    let [l, r] = calculate(order[0] as usize - 1, order[1].clamp(0.4, 2.5), rate);
    Ready { ears: Some(Box::new([Long::new(&l), Long::new(&r)])) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_carry_what_they_say_and_differ() {
        let rate = 48_000.0;
        let bands: Vec<Vec<f32>> = (0..BODIES.len())
            .map(|k| {
                let [l, _] = calculate(k, 1.0, rate);
                (0..10)
                    .map(|b| {
                        // Mean over a few places, because the modes are narrow.
                        let sum: f64 = (0..9)
                            .map(|j| {
                                let g = wright_dsp::spectrum::response_at(&l, 40.0 * ((b * 9 + j) as f64 / 10.0).exp2(), rate as f64);
                                g * g
                            })
                            .sum();
                        (10.0 * (sum / 9.0).log10()).max(-60.0) as f32
                    })
                    .collect()
            })
            .collect();
        for a in 0..bands.len() {
            println!("{:<26} {}", BODIES[a].name, bands[a].iter().map(|b| format!("{b:5.0}")).collect::<String>());
            for b in 0..a {
                let far = (bands[a].iter().zip(&bands[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 10.0).sqrt();
                assert!(far > 2.0, "{} and {}: {far} dB", BODIES[a].name, BODIES[b].name);
            }
        }
    }
}

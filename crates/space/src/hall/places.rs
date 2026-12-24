//! Responses of whole spaces: calculated ones, and what the player loads. This is slow work for
//! the helper thread.

use super::first::Shape;
use super::tank::{BANDS, CENTRES};
use crate::long::Long;
use std::f32::consts::TAU;
use wright_core::Shared;
use wright_dsp::realfft::RealFftPlanner;
use wright_dsp::{Rng, db, mix};

pub struct Place {
    pub name: &'static str,
    /// Metres: wide, high, deep.
    pub room: [f32; 3],
    /// Seconds until 60 dB are gone, in the nine bands.
    decay: [f32; BANDS],
    walls: f32,
    /// Seconds until the echo is a dense cloud, and how much of the sound is in the cloud.
    dense: f32,
    cloud: f32,
    /// Resonances: number, lowest, highest frequency, decay in seconds, level.
    ringing: Option<(usize, f32, f32, f32, f32)>,
    /// Single echoes: seconds and level, repeated with this loss.
    echoes: &'static [(f32, f32)],
}

const fn place(name: &'static str, room: [f32; 3], decay: [f32; BANDS], walls: f32, dense: f32, cloud: f32) -> Place {
    Place { name, room, decay, walls, dense, cloud, ringing: None, echoes: &[] }
}

pub const PLACES: &[Place] = &[
    place("Recording room", [7.0, 3.6, 9.0], [0.55, 0.5, 0.42, 0.38, 0.36, 0.36, 0.34, 0.31, 0.26], 0.72, 0.03, 0.9),
    place("Wooden stage", [14.0, 8.0, 18.0], [1.1, 1.15, 1.2, 1.25, 1.2, 1.1, 0.95, 0.75, 0.5], 0.82, 0.05, 1.0),
    place("Chamber music hall", [13.0, 9.0, 24.0], [1.5, 1.6, 1.7, 1.75, 1.7, 1.6, 1.4, 1.1, 0.7], 0.85, 0.06, 1.0),
    place("Shoebox concert hall", [21.0, 18.0, 46.0], [2.4, 2.4, 2.3, 2.2, 2.1, 2.0, 1.75, 1.3, 0.8], 0.88, 0.09, 1.0),
    place("Vineyard concert hall", [44.0, 20.0, 52.0], [2.5, 2.4, 2.2, 2.1, 2.05, 1.95, 1.7, 1.2, 0.7], 0.7, 0.07, 1.2),
    place("Opera box", [24.0, 16.0, 30.0], [1.7, 1.6, 1.4, 1.3, 1.2, 1.1, 0.95, 0.75, 0.5], 0.62, 0.07, 0.9),
    place("Village church", [11.0, 10.0, 22.0], [2.4, 2.6, 2.8, 2.9, 2.8, 2.5, 2.0, 1.4, 0.8], 0.92, 0.07, 1.1),
    place("Stone cathedral", [32.0, 34.0, 110.0], [9.0, 8.8, 8.2, 7.6, 6.6, 5.2, 3.6, 2.0, 1.0], 0.93, 0.16, 1.5),
    place("Crypt", [9.0, 3.2, 16.0], [3.4, 3.4, 3.3, 3.2, 3.0, 2.6, 2.0, 1.4, 0.8], 0.95, 0.04, 1.3),
    Place {
        ringing: Some((26, 62.0, 420.0, 1.6, 0.18)),
        ..place("Stairwell", [3.2, 19.0, 5.0], [2.2, 2.4, 2.6, 2.8, 2.7, 2.4, 1.9, 1.4, 0.9], 0.95, 0.05, 1.1)
    },
    Place {
        ringing: Some((40, 48.0, 520.0, 5.0, 0.16)),
        ..place("Water tank", [12.0, 9.0, 12.0], [14.0, 14.0, 13.0, 11.0, 9.0, 6.5, 4.0, 2.2, 1.1], 0.97, 0.10, 1.6)
    },
    Place {
        ringing: Some((14, 90.0, 900.0, 0.35, 0.15)),
        ..place("Tiled bathroom", [2.4, 2.5, 3.1], [0.7, 0.8, 0.95, 1.1, 1.15, 1.1, 0.95, 0.75, 0.55], 0.93, 0.012, 1.0)
    },
    Place {
        ringing: Some((10, 110.0, 1500.0, 0.12, 0.8)),
        ..place("Telephone box", [0.9, 2.2, 0.9], [0.2, 0.22, 0.24, 0.24, 0.22, 0.2, 0.17, 0.14, 0.1], 0.8, 0.006, 0.5)
    },
    Place {
        ringing: Some((8, 55.0, 330.0, 0.14, 0.5)),
        ..place("Inside a car", [1.4, 1.1, 2.3], [0.16, 0.13, 0.1, 0.085, 0.075, 0.07, 0.065, 0.06, 0.05], 0.55, 0.006, 0.4)
    },
    Place {
        echoes: &[(0.071, 0.5), (0.142, 0.4), (0.213, 0.32), (0.284, 0.26), (0.355, 0.2), (0.426, 0.16), (0.497, 0.13), (0.568, 0.1)],
        ..place("Railway tunnel", [8.0, 6.0, 160.0], [5.0, 4.6, 4.2, 3.8, 3.3, 2.8, 2.1, 1.3, 0.7], 0.93, 0.12, 1.2)
    },
    Place {
        echoes: &[(0.38, 0.42), (0.61, 0.3), (0.87, 0.27), (1.31, 0.17), (1.74, 0.11), (2.3, 0.07)],
        ..place("Mountain valley", [160.0, 90.0, 260.0], [2.8, 2.7, 2.6, 2.5, 2.2, 1.7, 1.1, 0.6, 0.3], 0.35, 0.5, 0.5)
    },
    place("Pine forest", [60.0, 40.0, 60.0], [0.7, 0.8, 1.0, 1.2, 1.3, 1.25, 1.1, 0.9, 0.6], 0.10, 0.35, 0.5),
    Place {
        ringing: Some((88, 27.5, 4186.0, 5.5, 1.5)),
        ..place("Into an open piano", [1.5, 0.4, 2.7], [0.5, 0.6, 0.7, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2], 0.7, 0.004, 0.25)
    },
    Place {
        ringing: Some((120, 41.0, 6200.0, 4.2, 1.1)),
        ..place("Hanging gong", [1.0, 1.0, 1.0], [3.0, 3.2, 3.2, 3.0, 2.6, 2.2, 1.7, 1.2, 0.8], 0.4, 0.004, 0.5)
    },
    Place {
        ringing: Some((5, 190.0, 1700.0, 0.10, 2.2)),
        ..place("Cardboard tube", [0.1, 0.1, 0.9], [0.12, 0.12, 0.12, 0.12, 0.11, 0.1, 0.08, 0.06, 0.04], 0.85, 0.004, 0.25)
    },
];

pub const NAMES: &[&str] = &{
    let mut out = [""; PLACES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = PLACES[i].name;
        i += 1;
    }
    out
};

/// The longest response in seconds.
pub const MOST: f32 = 9.0;

const FRAME: usize = 1024;
const HOP: usize = 256;

/// Goes through a sound in short frames and multiplies its spectrum: `gain(seconds, band)`.
fn paint(x: &mut Vec<f32>, rate: f32, gain: impl Fn(f32) -> [f32; BANDS]) {
    let mut plan = RealFftPlanner::<f32>::new();
    let (fft, ifft) = (plan.plan_fft_forward(FRAME), plan.plan_fft_inverse(FRAME));
    let (mut time, mut freq) = (fft.make_input_vec(), fft.make_output_vec());
    let window: Vec<f32> = (0..FRAME).map(|i| (0.5 - 0.5 * (TAU * i as f32 / FRAME as f32).cos()).sqrt()).collect();
    // Between the bands the course is a straight line in the logarithm.
    let place: Vec<(usize, f32)> = (0..=FRAME / 2)
        .map(|k| {
            let f = (k as f32 * rate / FRAME as f32).max(1.0);
            let b = (0..BANDS - 1).rfind(|b| CENTRES[*b] <= f).unwrap_or(0);
            (b, ((f / CENTRES[b]).ln() / (CENTRES[b + 1] / CENTRES[b]).ln()).clamp(0.0, 1.0))
        })
        .collect();
    let n = x.len();
    let mut out = vec![0f32; n + FRAME];
    let mut at = 0isize - (FRAME - HOP) as isize;
    while at < n as isize {
        for (i, t) in time.iter_mut().enumerate() {
            let k = at + i as isize;
            *t = if k >= 0 && (k as usize) < n { x[k as usize] * window[i] } else { 0.0 };
        }
        if fft.process(&mut time, &mut freq).is_ok() {
            let g = gain(((at + FRAME as isize / 2).max(0)) as f32 / rate).map(|x| x.max(1e-7).ln());
            for (c, (b, t)) in freq.iter_mut().zip(&place) {
                *c *= mix(g[*b], g[(b + 1).min(BANDS - 1)], *t).exp();
            }
            freq[0].im = 0.0;
            freq[FRAME / 2].im = 0.0;
            if ifft.process(&mut freq, &mut time).is_ok() {
                // Four frames overlap, whose squared windows add up to 2.
                let norm = 0.5 / FRAME as f32;
                for (i, t) in time.iter().enumerate() {
                    let k = at + i as isize;
                    if k >= 0 {
                        out[k as usize] += t * window[i] * norm;
                    }
                }
            }
        }
        at += HOP as isize;
    }
    out.truncate(n);
    *x = out;
}

fn fade_out(x: &mut [f32], n: usize) {
    let start = x.len().saturating_sub(n);
    let m = (x.len() - start).max(1) as f32;
    for (i, v) in x[start..].iter_mut().enumerate() {
        *v *= 0.5 + 0.5 * (std::f32::consts::PI * i as f32 / m).cos();
    }
}

/// Response of a calculated space. `size` stretches it, `times` multiplies the decay per band.
pub fn calculate(which: usize, rate: f32, size: f32, times: &[f32; BANDS]) -> [Vec<f32>; 2] {
    let p = &PLACES[which.min(PLACES.len() - 1)];
    // Larger rooms ring longer, but less than in proportion.
    let grow = size.powf(0.6);
    let t60: [f32; BANDS] = std::array::from_fn(|b| (p.decay[b] * times[b] * grow).clamp(0.03, 40.0));
    let longest = t60.iter().fold(0f32, |a, x| a.max(*x)).max(p.echoes.last().map_or(0.0, |e| e.0 * size)) * 0.92 + p.dense * size;
    let n = ((longest.min(MOST)) * rate) as usize + 256;
    let shape = Shape { wide: p.room[0] * size, high: p.room[1] * size, deep: p.room[2] * size, walls: p.walls, distance: 0.6 };
    let mut rng = Rng::new(which as u32 * 31 + 7);
    [0, 1].map(|ear| {
        // The cloud: noise that thickens, coloured and faded band by band.
        let dense = p.dense * size;
        let mut late: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / rate;
                let full = (t / dense).min(1.0);
                // At first few and strong echoes, later many weak ones.
                if rng.unit() < 0.03 + 0.97 * full * full {
                    rng.bell() * (full * 0.9 + 0.1) / (0.03 + 0.97 * full * full).sqrt()
                } else {
                    0.0
                }
            })
            .collect();
        paint(&mut late, rate, |t| t60.map(|d| db(-60.0 * t / d)));
        let power: f32 = late.iter().map(|x| x * x).sum();
        let g = p.cloud / power.max(1e-9).sqrt();
        late.iter_mut().for_each(|x| *x *= g);
        // Single reflections, duller with every wall.
        let mut trains = [vec![0f32; n], vec![0f32; n], vec![0f32; n]];
        shape.images(|time, level, side, order| {
            let to = if ear == 0 { -side } else { side };
            let at = ((time + 0.0003 * (1.0 - to)) * rate) as usize;
            if at < n {
                let sign = if (time * 77_000.0) as u32 & 1 == 0 { 1.0 } else { -1.0 };
                trains[order - 1][at] += 0.55 * level * (0.62 + 0.38 * to) * sign;
            }
        });
        for (k, (time, level)) in p.echoes.iter().enumerate() {
            let at = ((time * size + 0.004 * if (k + ear) % 2 == 0 { 1.0 } else { 0.0 }) * rate) as usize;
            // An echo from far away is a short cloud of its own.
            let len = (0.02 * size * rate) as usize;
            for i in 0..len.min(n.saturating_sub(at)) {
                trains[1][at + i] += level * 2.2 * rng.bell() * (1.0 - i as f32 / len as f32).powi(2) / (len as f32 / 5.0).sqrt();
            }
        }
        for (order, train) in trains.iter_mut().enumerate() {
            let k = wright_dsp::corner([12_000.0, 6500.0, 4000.0][order], rate);
            let mut pole = wright_dsp::Pole::default();
            for (o, x) in late.iter_mut().zip(train.iter()) {
                *o += pole.low(*x, k);
            }
        }
        if let Some((count, low, high, t, level)) = p.ringing {
            for k in 0..count {
                // The piano has its tempered strings, everything else is irregular.
                let q = k as f32 / (count - 1).max(1) as f32;
                let f = low * (high / low).powf(q) / if count == 88 { 1.0 } else { size }
                    * if count == 88 { 1.0 } else { 1.0 + 0.05 * rng.both() };
                if f > rate * 0.42 {
                    continue;
                }
                let fall = (t * times[super::first::band_at(f)] * (1.0 - 0.75 * q)).max(0.02);
                let a = level * (0.35 + 0.65 * rng.unit()) * 0.16 / (count as f32).sqrt() / (fall * 8.0).sqrt().max(0.4);
                let phase = rng.unit() * TAU;
                let w = TAU * f / rate;
                let per = (-6.907_755 / (fall * rate)).exp();
                // A turning pointer is quicker than a sine for every sample.
                let (mut x, mut y) = (a * phase.cos(), a * phase.sin());
                let (c, s) = (w.cos() * per, w.sin() * per);
                for o in late.iter_mut().take(((fall * 1.1 * rate) as usize).min(n)) {
                    *o += y;
                    (x, y) = (x * c - y * s, x * s + y * c);
                }
            }
        }
        fade_out(&mut late, (0.08 * rate) as usize);
        late
    })
}

/// Seconds that a response needs to lose 60 dB in each band, from its fall between -5 and -25 dB.
pub fn decay_of(ir: &[f32], rate: f32) -> [f32; BANDS] {
    std::array::from_fn(|b| {
        let mut x = ir.to_vec();
        for _ in 0..2 {
            let t = wright_dsp::svf::Tune::q(CENTRES[b].min(rate * 0.4), 1.6, rate);
            let mut f = wright_dsp::svf::Svf::default();
            x.iter_mut().for_each(|v| *v = f.tick(*v, &t).band);
        }
        // Adding up from the end gives a smooth fall.
        let mut sum = 0f64;
        for v in x.iter_mut().rev() {
            sum += (*v as f64).powi(2);
            *v = sum as f32;
        }
        let top = x.first().copied().unwrap_or(0.0).max(1e-20);
        let when = |level: f32| x.iter().position(|v| *v < top * 10f32.powf(level / 10.0)).unwrap_or(x.len()) as f32 / rate;
        ((when(-25.0) - when(-5.0)) * 3.0).max(0.01)
    })
}

/// Cuts silence at both ends and brings a loaded response to a common level.
pub fn tidy(table: &[f32]) -> Vec<f32> {
    let Some((rate, data)) = table.split_first() else {
        return Vec::new();
    };
    let peak = data.iter().fold(0f32, |a, x| a.max(x.abs())).max(1e-9);
    let first = data.iter().position(|x| x.abs() > peak * 0.05).unwrap_or(0) / 2;
    let first = first.saturating_sub((rate * 0.001) as usize);
    let last = data.iter().rposition(|x| x.abs() > peak * 0.0002).unwrap_or(0) / 2 + 1;
    let mut out = vec![*rate];
    // Five digits are enough and keep the project small.
    out.extend(data[2 * first..(2 * last).min(data.len())].iter().map(|x| (x / peak * 1e5).round() / 1e5));
    out
}

/// The table with the player's own response.
pub const OWN: &str = "response";

/// What the helper makes: both ears, ready to play.
pub struct Ready {
    pub ears: Option<Box<[Long; 2]>>,
    pub picture: [f32; 96],
}

/// How much louder music gets than noise, because a small space lifts a few tones: the strongest
/// third of an octave against the mean, 1 if it stays below 5 dB.
fn booms(ir: &[f32], rate: f32) -> f32 {
    let n = 32_768usize.min(ir.len().next_power_of_two());
    let mut x: Vec<f64> = ir.iter().take(n).map(|v| *v as f64).collect();
    x.resize(n, 0.0);
    let s = wright_dsp::spectrum::amplitude_spectrum(&x);
    let power = |lo: f32, hi: f32| {
        let at = |f: f32| ((f * n as f32 / rate) as usize).clamp(1, s.len() - 1);
        let (a, b) = (at(lo), at(hi).max(at(lo) + 1).min(s.len()));
        s[a..b].iter().map(|v| v * v).sum::<f64>() / (b - a).max(1) as f64
    };
    let mean = power(60.0, 8000.0).max(1e-30);
    let top = (0..27).map(|k| 60.0 * (k as f32 / 4.0).exp2()).take_while(|f| *f < 6000.0).map(|f| power(f, f * 1.26)).fold(0.0, f64::max);
    ((top / mean).sqrt() as f32 / 1.8).max(1.0)
}

/// `order`: what (0 nothing, 1 + place, or -1 for the own response), size, and the decay per band.
pub fn build(order: &[f32; 12], shared: &Shared, rate: f32) -> Ready {
    let times: [f32; BANDS] = std::array::from_fn(|b| order[3 + b]);
    let size = order[1];
    let mut ir = if order[0] > 0.0 {
        calculate(order[0] as usize - 1, rate, size, &times)
    } else if order[0] < 0.0 {
        let Some(table) = shared.array(OWN).filter(|t| t.len() > 64) else {
            return Ready { ears: None, picture: [0.0; 96] };
        };
        // Reading faster or slower makes the space smaller or larger.
        let mut ears = wright_core::audio::at_rate(&table, rate * size);
        let changes = times.iter().any(|t| (t - 1.0).abs() > 0.01);
        for ear in &mut ears {
            ear.truncate((MOST * rate) as usize);
            if changes {
                let own = decay_of(ear, rate);
                paint(ear, rate, |t| std::array::from_fn(|b| db((-60.0 * t / own[b] * (1.0 / times[b] - 1.0)).clamp(-120.0, 40.0))));
            }
            let n = ear.len() / 10;
            fade_out(ear, n);
        }
        ears
    } else {
        return Ready { ears: None, picture: [0.0; 96] };
    };
    let power: f32 = ir.iter().flatten().map(|x| x * x).sum::<f32>() * 0.5;
    let long = ir[0].len() as f32 / rate;
    // Longer responses may be a little louder in sum, as in the other algorithms.
    let g = 0.62 * (long / 2.0).clamp(0.05, 4.0).powf(0.12) / power.max(1e-12).sqrt() / booms(&ir[0], rate);
    ir.iter_mut().flatten().for_each(|x| *x *= g);
    let mut picture = [0f32; 96];
    let step = (ir[0].len() / 96).max(1);
    for (k, p) in picture.iter_mut().enumerate() {
        let part = ir[0].iter().skip(k * step).take(step);
        *p = part.fold(0f32, |a, x| a.max(x.abs()));
    }
    Ready { ears: Some(Box::new([Long::new(&ir[0]), Long::new(&ir[1])])), picture }
}

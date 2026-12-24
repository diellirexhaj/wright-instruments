//! Finds a few bands that together make a wanted curve: for matching two sounds and for curves
//! that are drawn by hand.

use super::Plan;
use crate::kit::design::Shape;
use crate::kit::scope::{DOTS, dot_hz};

const FROM: f32 = 24.0;
const TO: f32 = 18_000.0;

fn curve(p: &Plan, dots: &[(usize, f64)]) -> Vec<f64> {
    let c = p.chain(0.0);
    dots.iter().map(|(_, f)| 10.0 * c.power(*f).max(1e-12).log10()).collect()
}

/// Gauss with a pivot, for a handful of unknowns.
fn solve(m: &mut [Vec<f64>], y: &mut [f64]) -> bool {
    let n = y.len();
    for i in 0..n {
        let p = (i..n).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap_or(i);
        m.swap(i, p);
        y.swap(i, p);
        if m[i][i].abs() < 1e-12 {
            return false;
        }
        for j in i + 1..n {
            let r = m[j][i] / m[i][i];
            for k in i..n {
                m[j][k] -= r * m[i][k];
            }
            y[j] -= r * y[i];
        }
    }
    for i in (0..n).rev() {
        let sum: f64 = (i + 1..n).map(|k| m[i][k] * y[k]).sum();
        y[i] = (y[i] - sum) / m[i][i];
    }
    true
}

/// At most `most` bands for a curve in dB over the points of the scope; fewer if they are
/// enough. Returns the bands from low to high.
pub fn bands_for(want: &[f32], most: usize) -> Vec<Plan> {
    let dots: Vec<(usize, f64)> =
        (0..DOTS).step_by(2).map(|k| (k, dot_hz(k as f32) as f64)).filter(|(_, f)| (FROM as f64..TO as f64).contains(f)).collect();
    let goal: Vec<f64> = dots.iter().map(|(k, _)| want.get(*k).copied().unwrap_or(0.0).clamp(-30.0, 30.0) as f64).collect();
    let mut all: Vec<Plan> = Vec::new();
    let mut made = vec![0.0; dots.len()];
    let error = |made: &[f64]| (made.iter().zip(&goal).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / made.len() as f64).sqrt();
    while all.len() < most && error(&made) > 0.25 {
        // The one band that takes away most of what is left.
        let left: Vec<f64> = goal.iter().zip(&made).map(|(a, b)| a - b).collect();
        let mut best = (0.0, None);
        for shape in [Shape::Bell, Shape::LowShelf, Shape::HighShelf] {
            for q in if shape == Shape::Bell { &[0.4f32, 0.8, 1.6, 3.2, 6.0][..] } else { &[0.707f32][..] } {
                for (_, f) in dots.iter().step_by(3) {
                    let unit = Plan { on: true, shape, freq: *f as f32, gain: 3.0, q: *q, slope: 2, place: 0 };
                    let b = curve(&unit, &dots);
                    let (dot, own) = b.iter().zip(&left).fold((0.0, 1e-9), |s, (b, l)| (s.0 + b * l, s.1 + b * b));
                    let gained = dot * dot / own;
                    let gain = (3.0 * dot / own).clamp(-20.0, 20.0) as f32;
                    if gained > best.0 {
                        best = (gained, Some(Plan { gain, ..unit }));
                    }
                }
            }
        }
        let Some(next) = best.1 else { break };
        all.push(next);
        tighten(&mut all, &dots, &goal);
        made = sum(&all, &dots);
    }
    all.retain(|p| p.gain.abs() > 0.15);
    all.sort_by(|a, b| a.freq.total_cmp(&b.freq));
    all
}

fn sum(all: &[Plan], dots: &[(usize, f64)]) -> Vec<f64> {
    let mut out = vec![0.0; dots.len()];
    for p in all {
        out.iter_mut().zip(curve(p, dots)).for_each(|(o, x)| *o += x);
    }
    out
}

fn moved(p: &Plan, which: usize, by: f64) -> Plan {
    let mut p = *p;
    match which {
        0 => p.freq = (p.freq * (by as f32).exp()).clamp(FROM, TO),
        1 => p.gain = (p.gain + by as f32 * 6.0).clamp(-24.0, 24.0),
        _ => p.q = (p.q * (by as f32).exp()).clamp(0.3, if p.shape == Shape::Bell { 12.0 } else { 1.2 }),
    }
    p
}

/// Least squares over all bands together.
fn tighten(all: &mut [Plan], dots: &[(usize, f64)], goal: &[f64]) {
    let n = all.len() * 3;
    let mut damp = 1e-2;
    let cost = |all: &[Plan]| sum(all, dots).iter().zip(goal).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
    let mut now = cost(all);
    for _ in 0..14 {
        let made = sum(all, dots);
        let slopes: Vec<Vec<f64>> = (0..n)
            .map(|k| {
                let (p, h) = (&all[k / 3], 0.02);
                let (a, b) = (curve(&moved(p, k % 3, h), dots), curve(&moved(p, k % 3, -h), dots));
                a.iter().zip(b).map(|(a, b)| (a - b) / (2.0 * h)).collect()
            })
            .collect();
        let mut m = vec![vec![0.0; n]; n];
        let mut y = vec![0.0; n];
        for i in 0..n {
            for j in 0..n {
                m[i][j] = slopes[i].iter().zip(&slopes[j]).map(|(a, b)| a * b).sum();
            }
            m[i][i] = m[i][i] * (1.0 + damp) + 1e-3;
            y[i] = slopes[i].iter().zip(goal.iter().zip(&made)).map(|(s, (g, m))| s * (g - m)).sum();
        }
        if !solve(&mut m, &mut y) {
            return;
        }
        let next: Vec<Plan> =
            all.iter().enumerate().map(|(k, p)| (0..3).fold(*p, |p, w| moved(&p, w, y[3 * k + w].clamp(-0.5, 0.5)))).collect();
        let then = cost(&next);
        if then < now {
            all.copy_from_slice(&next);
            damp *= 0.3;
            if now - then < 1e-3 * now {
                break;
            }
            now = then;
        } else {
            damp *= 8.0;
        }
    }
}

/// What an equaliser has to do so that `own` sounds like `other`. Both are mean spectra in dB;
/// how loud they are does not matter.
pub fn difference(own: &[f32], other: &[f32], strength: f32) -> Vec<f32> {
    use crate::kit::targets::smooth;
    let (a, b) = (smooth(own, 6), smooth(other, 6));
    let inside: Vec<usize> = (0..DOTS).filter(|k| (60.0..12_000.0).contains(&dot_hz(*k as f32)) && a[*k] > -100.0).collect();
    let mean = inside.iter().map(|k| b[*k] - a[*k]).sum::<f32>() / inside.len().max(1) as f32;
    (0..DOTS)
        .map(|k| {
            let f = dot_hz(k as f32);
            // Where there is nothing to hear there is nothing to correct.
            let sure =
                ((a[k] + 105.0) / 20.0).clamp(0.0, 1.0) * ((f - 18.0) / 15.0).clamp(0.0, 1.0) * ((20_000.0 - f) / 5000.0).clamp(0.0, 1.0);
            ((b[k] - a[k] - mean) * strength * sure).clamp(-18.0, 18.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawn_curve_is_found_again() {
        let truth = [
            Plan { on: true, shape: Shape::LowShelf, freq: 90.0, gain: 4.0, q: 0.707, slope: 2, place: 0 },
            Plan { on: true, shape: Shape::Bell, freq: 420.0, gain: -5.0, q: 1.4, slope: 2, place: 0 },
            Plan { on: true, shape: Shape::Bell, freq: 3100.0, gain: 6.0, q: 2.5, slope: 2, place: 0 },
        ];
        let want: Vec<f32> =
            (0..DOTS).map(|k| truth.iter().map(|p| 10.0 * p.chain(0.0).power(dot_hz(k as f32) as f64).log10() as f32).sum()).collect();
        let found = bands_for(&want, 8);
        assert!(found.len() <= 5, "{found:?}");
        for k in (10..DOTS).step_by(3).filter(|k| (30.0..16_000.0).contains(&dot_hz(*k as f32))) {
            let got: f32 = found.iter().map(|p| 10.0 * p.chain(0.0).power(dot_hz(k as f32) as f64).log10() as f32).sum();
            assert!((got - want[k]).abs() < 0.6, "{} Hz: {got} instead of {}", dot_hz(k as f32), want[k]);
        }
    }
}

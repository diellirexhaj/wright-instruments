//! Two bodies that touch. Each alone swings in its own partials; a spring between them makes one
//! thing out of both, with partials that belong to neither. They are solved for once per note,
//! exactly, so that the pair can never run away, however hard the spring is.

use super::bodies::MOST;

pub const BOTH: usize = 2 * MOST;

/// A partial of one body before the spring is there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Alone {
    pub freq: f32,
    /// Seconds until 60 dB are lost.
    pub t60: f32,
    /// Swing where the spring is fixed. The sign tells the bodies apart.
    pub touch: f32,
    /// What it is struck with, and how well the two sides hear it.
    pub hit: f32,
    pub left: f32,
    pub right: f32,
    pub second: bool,
}

/// A partial of the pair.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joined {
    pub freq: f32,
    pub t60: f32,
    pub hit: f32,
    pub left: f32,
    pub right: f32,
    /// How much of it is in the second body, 0 to 1.
    pub second: f32,
    /// How much of the partial `root` is in it.
    pub root: f32,
}

/// Joins the partials with a spring of the strength `k`, in squared Hz. `root` is the partial
/// that carries the note. The order of `all` is changed. Returns how many partials there are.
pub fn join(all: &mut [Alone], root: usize, k: f32, out: &mut [Joined; BOTH]) -> usize {
    let n = all.len().min(BOTH);
    let all = &mut all[..n];
    if n == 0 {
        return 0;
    }
    let mark = all[root.min(n - 1)];
    if k <= 0.0 {
        for (a, o) in all.iter().zip(out.iter_mut()) {
            *o = Joined { freq: a.freq, t60: a.t60, hit: a.hit, left: a.left, right: a.right, second: a.second as u8 as f32, root: 0.0 };
        }
        out[root.min(n - 1)].root = 1.0;
        return n;
    }
    all.sort_unstable_by(|a, b| a.freq.total_cmp(&b.freq));
    let root = all.iter().position(|a| a.freq == mark.freq && a.second == mark.second).unwrap_or(0);
    let mut d = [0f64; BOTH];
    let mut v = [0f64; BOTH];
    for i in 0..n {
        d[i] = (all[i].freq as f64).powi(2);
        if i > 0 {
            // Two that are exactly the same would leave no room for a partial between them.
            d[i] = d[i].max(d[i - 1] * (1.0 + 2e-6));
        }
        let t = all[i].touch as f64;
        v[i] = if t.abs() < 1e-3 { 1e-3 } else { t };
    }
    let k = k as f64;
    let whole: f64 = v[..n].iter().map(|x| x * x).sum();
    for j in 0..n {
        // The new partial lies between this one and the next. Everything is measured from the
        // nearer of the two, or nothing would be left of the difference.
        let wide = if j + 1 < n { d[j + 1] - d[j] } else { k * whole };
        let f = |from: usize, mu: f64| 1.0 + k * (0..n).map(|i| v[i] * v[i] / ((d[i] - d[from]) - mu)).sum::<f64>();
        let from = if j + 1 < n && f(j, 0.5 * wide) < 0.0 { j + 1 } else { j };
        let (mut a, mut b) = if from == j { (0.0, if j + 1 < n { 0.5 * wide } else { wide }) } else { (-0.5 * wide, 0.0) };
        // Without its poles the function is smooth: a line through both ends finds the zero fast.
        let g = |mu: f64| {
            let near = -mu;
            let far = if j + 1 < n { d[if from == j { j + 1 } else { j }] - d[from] - mu } else { -1.0 };
            f(from, mu) * near * far * if from == j { -1.0 } else { 1.0 }
        };
        let end = |mu: f64, inside: f64| if mu == 0.0 { g(inside * 1e-9) } else { g(mu) };
        let (mut fa, mut fb) = (end(a, b), end(b, a));
        let mut mu = 0.5 * (a + b);
        for round in 0..24 {
            let line = (a * fb - b * fa) / (fb - fa);
            mu = if round % 4 == 3 || !line.is_finite() || line <= a || line >= b { 0.5 * (a + b) } else { line };
            let y = g(mu);
            if y == 0.0 || (b - a) < 1e-9 * wide {
                break;
            }
            if (y > 0.0) == (fa > 0.0) {
                if (mu - a).abs() < 1e-10 * wide {
                    break;
                }
                a = mu;
                fa = y;
                fb *= 0.5;
            } else {
                if (mu - b).abs() < 1e-10 * wide {
                    break;
                }
                b = mu;
                fb = y;
                fa *= 0.5;
            }
        }
        let mut o = Joined::default();
        let (mut size, mut loss) = (0f64, 0f64);
        let (mut hit, mut left, mut right, mut second) = (0f64, 0f64, 0f64, 0f64);
        let mut near = 0f64;
        for i in 0..n {
            let gap = (d[i] - d[from]) - mu;
            let q = v[i] / if gap.abs() < 1e-30 { 1e-30 } else { gap };
            size += q * q;
            loss += q * q / all[i].t60.max(1e-4) as f64;
            hit += q * all[i].hit as f64;
            left += q * all[i].left as f64;
            right += q * all[i].right as f64;
            if all[i].second {
                second += q * q;
            }
            if i == root {
                near = q * q;
            }
        }
        let one = 1.0 / size.sqrt();
        o.freq = (d[from] + mu).max(1.0).sqrt() as f32;
        o.t60 = (size / loss) as f32;
        o.hit = (hit * one) as f32;
        o.left = (left * one) as f32;
        o.right = (right * one) as f32;
        o.second = (second / size) as f32;
        o.root = (near / size) as f32;
        out[j] = o;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(n: usize) -> Vec<Alone> {
        (0..n)
            .map(|i| Alone {
                freq: 100.0 * (1.0 + i as f32 * 0.73),
                t60: 1.0 + i as f32 * 0.1,
                touch: if i % 2 == 0 { 0.8 } else { -1.1 },
                hit: if i % 2 == 0 { 1.0 } else { 0.0 },
                left: 0.7,
                right: 0.2,
                second: i % 2 == 1,
            })
            .collect()
    }

    #[test]
    fn a_pair_keeps_what_a_rotation_keeps() {
        for k in [1.0f32, 3e3, 1e6] {
            let mut a = set(40);
            let before: f64 = a.iter().map(|x| (x.freq as f64).powi(2) + k as f64 * (x.touch as f64).powi(2)).sum();
            let hit: f32 = a.iter().map(|x| x.hit * x.hit).sum();
            let mut o = [Joined::default(); BOTH];
            let n = join(&mut a, 0, k, &mut o);
            let after: f64 = o[..n].iter().map(|x| (x.freq as f64).powi(2)).sum();
            assert!((after / before - 1.0).abs() < 1e-3, "sum of the squares, k {k}: {before} {after}");
            let sum: f32 = o[..n].iter().map(|x| x.hit * x.hit).sum();
            assert!((sum / hit - 1.0).abs() < 1e-2, "strength of the blow, k {k}: {hit} {sum}");
            let all: f32 = o[..n].iter().map(|x| x.second).sum();
            assert!((all - 20.0).abs() < 0.1, "shares of the second body, k {k}: {all}");
            assert!(o[..n].windows(2).all(|w| w[0].freq < w[1].freq));
        }
    }

    #[test]
    fn two_equal_bodies_split_in_two() {
        // Two of 100 Hz with a spring: one stays, the other is sqrt(100² + 2k).
        let mut a: Vec<Alone> = [false, true]
            .map(|s| Alone { freq: 100.0, t60: 1.0, touch: if s { -1.0 } else { 1.0 }, hit: 1.0, second: s, ..Default::default() })
            .to_vec();
        let mut o = [Joined::default(); BOTH];
        assert_eq!(join(&mut a, 0, 200.0, &mut o), 2);
        assert!((o[0].freq - 100.0).abs() < 0.01 && (o[1].freq - 10_400f32.sqrt()).abs() < 0.01, "{} {}", o[0].freq, o[1].freq);
        assert!((o[0].second - 0.5).abs() < 0.01);
    }
}

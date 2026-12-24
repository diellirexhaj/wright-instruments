//! Learning from a microphone: the same playing is heard through the pickup and through a
//! microphone, and the difference between the two becomes a filter.

use wright_dsp::db_to_gain;
use wright_dsp::spectrum::minimum_phase_ir;
use wright_dsp::stft::{Bins, Stft};

/// Places on the scale of frequencies, twenty in an octave, and its ends.
pub const BANDS: usize = 192;
const LOW: f32 = 28.0;
const HIGH: f32 = 18_500.0;

/// Frequency in the middle of a band.
pub fn band_hz(k: f32) -> f32 {
    LOW * (HIGH / LOW).powf(k / (BANDS - 1) as f32)
}

fn band_of(f: f32) -> f32 {
    (f / LOW).ln() / (HIGH / LOW).ln() * (BANDS - 1) as f32
}

/// Sums over all that was heard so far.
pub struct Listener {
    rate: f32,
    size: usize,
    stft: Stft,
    /// Power of the pickup, of the microphone, and what both have in common.
    pickup: Vec<f32>,
    mic: Vec<f32>,
    both: Vec<(f32, f32)>,
    pub frames: u32,
}

/// What a listener has found, band by band: power of the pickup, of the microphone, and the part
/// of the microphone that comes from what the pickup hears.
pub type Heard = [[f32; BANDS]; 3];

impl Listener {
    pub fn new(rate: f32) -> Self {
        let size = ((rate * 0.17) as usize).next_power_of_two();
        let n = size / 2 + 1;
        Self { rate, size, stft: Stft::new(size, 2, 2, 0), pickup: vec![0.0; n], mic: vec![0.0; n], both: vec![(0.0, 0.0); n], frames: 0 }
    }

    pub fn clear(&mut self) {
        self.pickup.fill(0.0);
        self.mic.fill(0.0);
        self.both.fill((0.0, 0.0));
        self.frames = 0;
    }

    /// Returns true when a new window was added.
    #[inline]
    pub fn tick(&mut self, pickup: f32, mic: f32) -> bool {
        let mut new = false;
        let (a, b, c) = (&mut self.pickup, &mut self.mic, &mut self.both);
        self.stft.tick(&[pickup, mic], &mut [], |bins: &mut [Bins]| {
            let [p, m] = bins else { return };
            // Silence between the notes teaches nothing but noise.
            let loud: f32 = p.iter().map(|x| x.norm_sqr()).sum();
            if loud < 1e-3 {
                return;
            }
            for k in 0..p.len() {
                a[k] += p[k].norm_sqr();
                b[k] += m[k].norm_sqr();
                let x = m[k] * p[k].conj();
                c[k].0 += x.re;
                c[k].1 += x.im;
            }
            new = true;
        });
        self.frames += new as u32;
        new
    }

    pub fn heard(&self) -> Heard {
        let mut out = [[0f32; BANDS]; 3];
        let step = self.rate / self.size as f32;
        for k in 0..BANDS {
            let (low, high) = (band_hz(k as f32 - 0.5) / step, band_hz(k as f32 + 0.5) / step);
            // Deep bands are narrower than the distance between two lines of the spectrum.
            let (first, last) = if high - low < 1.0 {
                let c = (0.5 * (low + high)).round();
                (c as usize, c as usize)
            } else {
                (low.ceil() as usize, high.floor() as usize)
            };
            for i in first..=last.max(first).min(self.pickup.len() - 1) {
                let Some(p) = self.pickup.get(i).copied() else { break };
                out[0][k] += p;
                out[1][k] += self.mic[i];
                out[2][k] += (self.both[i].0.powi(2) + self.both[i].1.powi(2)) / p.max(1e-12);
            }
        }
        out
    }
}

/// How much of the microphone is explained by the pickup, 0 to 1.
pub fn agreement(h: &Heard) -> f32 {
    let (mut a, mut b) = (0.0, 0.0);
    for k in 0..BANDS {
        // Every band counts the same, or the bass would decide alone.
        if h[1][k] > 0.0 {
            a += (h[2][k] / h[1][k]).min(1.0);
            b += 1.0;
        }
    }
    a / f32::max(b, 1.0)
}

/// The correction in dB for every band. Its mean is zero.
pub fn correction(h: &Heard) -> [f32; BANDS] {
    let same = agreement(h) > 0.3;
    let most = h[0].iter().fold(0f32, |a, x| a.max(*x)).max(1e-12);
    let raw: Vec<Option<f32>> = (0..BANDS)
        .map(|k| {
            let p = h[0][k];
            // Where the pickup hears nothing, there is nothing to correct.
            (p > most * 1e-8).then(|| {
                let whole = h[1][k] / p;
                // Taken together, only what both have in common counts: noise in the room does not.
                let part = h[2][k] / p;
                10.0 * (if same { part.max(whole * 0.02) } else { whole }).max(1e-9).log10()
            })
        })
        .collect();
    let mut out = [0f32; BANDS];
    let known: Vec<(usize, f32)> = raw.iter().enumerate().filter_map(|(k, x)| x.map(|x| (k, x))).collect();
    if known.is_empty() {
        return out;
    }
    for (k, x) in out.iter_mut().enumerate() {
        // Gaps are filled from their neighbours.
        *x = raw[k].unwrap_or_else(|| known.iter().min_by_key(|(j, _)| j.abs_diff(k)).map_or(0.0, |(_, x)| *x));
    }
    // A little smoothing: a twentieth of an octave is finer than such a recording can tell.
    let rough = out;
    for (k, x) in out.iter_mut().enumerate() {
        let (mut a, mut b) = (0.0, 0.0);
        for (j, w) in [(-2i32, 0.25), (-1, 0.75), (0, 1.0), (1, 0.75), (2, 0.25)] {
            if let Some(y) = rough.get((k as i32 + j) as usize) {
                a += y * w;
                b += w;
            }
        }
        *x = a / b;
    }
    // The mean of what matters most is left at zero.
    let (from, to) = (band_of(90.0) as usize, band_of(5000.0) as usize);
    let mean = out[from..to].iter().sum::<f32>() / (to - from) as f32;
    out.iter_mut().for_each(|x| *x = (*x - mean).clamp(-30.0, 30.0));
    out
}

/// Turns a correction into a filter without delay. `detail` 0 keeps only broad strokes.
pub fn filter(curve: &[f32], detail: f32, rate: f32) -> Vec<f32> {
    let wide = ((1.0 - detail.clamp(0.0, 1.0)) * 14.0) as i32;
    let smooth: Vec<f32> = (0..curve.len() as i32)
        .map(|k| {
            let (a, b) = ((k - wide).max(0), (k + wide).min(curve.len() as i32 - 1));
            curve[a as usize..=b as usize].iter().sum::<f32>() / (b - a + 1) as f32
        })
        .collect();
    let at = |f: f64| {
        let p = band_of((f as f32).clamp(LOW, HIGH)).clamp(0.0, (smooth.len() - 1) as f32 - 0.001);
        let (i, t) = (p as usize, p.fract());
        let y = smooth[i] * (1.0 - t) + smooth[i + 1] * t;
        // Nothing is gained below the lowest string.
        db_to_gain(y as f64) * if f < 28.0 { (f / 28.0).powi(2) } else { 1.0 }
    };
    minimum_phase_ir(rate as f64, (0.09 * rate) as usize, at)
}

/// Learns from two recordings, given as `[rate, left, right, left, …]`. If they are not of the
/// same playing, only their mean spectra are compared.
pub fn from_files(pickup: &[f32], mic: &[f32]) -> Option<([f32; BANDS], f32)> {
    let (rate, n) = (*pickup.first()?, (pickup.len().min(mic.len()) - 1) / 2);
    if n < rate as usize || (mic[0] - rate).abs() > 1.0 {
        return None;
    }
    let mono = |x: &[f32], i: usize| 0.5 * (x[1 + 2 * i] + x[2 + 2 * i]);
    let mut l = Listener::new(rate);
    for i in 0..n {
        l.tick(mono(pickup, i), mono(mic, i));
    }
    let h = l.heard();
    (l.frames > 3).then(|| (correction(&h), agreement(&h)))
}

/// Learns from one recording with the pickup on the left and the microphone on the right.
pub fn from_one(file: &[f32]) -> Option<([f32; BANDS], f32)> {
    let rate = *file.first()?;
    if file.len() < 2 * rate as usize {
        return None;
    }
    let mut l = Listener::new(rate);
    for x in file[1..].as_chunks::<2>().0 {
        l.tick(x[0], x[1]);
    }
    let h = l.heard();
    (l.frames > 3).then(|| (correction(&h), agreement(&h)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;
    use wright_dsp::convolver::Convolver;
    use wright_dsp::filters::{Biquad, Coeffs};
    use wright_dsp::spectrum::response_at;

    /// A microphone with known bumps and some noise of the room.
    fn takes(rate: f32, late: usize, noise: f32) -> (Vec<f32>, Vec<f32>, [Coeffs; 3]) {
        let r = rate as f64;
        let c = [Coeffs::peak(190.0, 9.0, 3.0, r), Coeffs::peak(1500.0, -8.0, 1.0, r), Coeffs::high_shelf(6000.0, -6.0, r)];
        let mut f = c.map(Biquad::new);
        let mut rng = Rng::new(5);
        let n = (rate * 12.0) as usize;
        let (mut a, mut b) = (vec![rate], vec![rate]);
        let mut old = vec![0f32; late + 1];
        for i in 0..n {
            // Bursts like plucked strings.
            let x = rng.bell() * 0.2 * (-((i % 9600) as f32) / 4000.0).exp();
            old[i % (late + 1)] = x;
            let y = f.iter_mut().fold(old[(i + 1) % (late + 1)] as f64, |y, f| f.tick(y)) as f32 + noise * rng.bell();
            a.extend([x, x]);
            b.extend([y, y]);
        }
        (a, b, c)
    }

    #[test]
    fn it_finds_the_difference_between_two_recordings() {
        let rate = 48_000.0;
        for (late, noise) in [(0, 0.0), (60, 0.0), (60, 0.004)] {
            let (a, b, c) = takes(rate, late, noise);
            let (curve, agree) = from_files(&a, &b).expect("long enough");
            let ir = filter(&curve, 1.0, rate);
            let real = |f: f64| c.iter().map(|c| 20.0 * c.magnitude(f, rate as f64).log10()).sum::<f64>();
            let ours = |f: f64| 20.0 * response_at(&ir, f, rate as f64).log10();
            let places: Vec<f64> = (0..60).map(|k| 80.0 * 100f64.powf(k as f64 / 59.0)).collect();
            let shift = places.iter().map(|f| real(*f) - ours(*f)).sum::<f64>() / 60.0;
            let worst =
                places.iter().map(|f| ((real(*f) - ours(*f) - shift).abs(), *f)).fold((0.0, 0.0), |a, x| if x.0 > a.0 { x } else { a });
            println!("late {late}, noise {noise}: agreement {agree:.2}, furthest off {:.2} dB at {:.0} Hz", worst.0, worst.1);
            assert!(worst.0 < 2.5, "{worst:?}");
            assert!(agree > 0.6);
        }
    }

    #[test]
    fn different_takes_are_compared_by_their_spectra() {
        let rate = 48_000.0;
        let (a, _, _) = takes(rate, 0, 0.0);
        let (_, mut b, c) = takes(rate, 0, 0.0);
        // Half a second later nothing fits together any more.
        b.splice(1..1, vec![0.0; rate as usize]);
        let (curve, agree) = from_files(&a, &b).expect("long enough");
        println!("agreement {agree:.2}");
        assert!(agree < 0.3);
        let at = |f: f32| curve[band_of(f).round() as usize];
        let real = |f: f64| c.iter().map(|c| 20.0 * c.magnitude(f, rate as f64).log10()).sum::<f64>() as f32;
        let (x, y) = (at(190.0) - at(700.0), real(190.0) - real(700.0));
        assert!((x - y).abs() < 3.0, "{x} {y}");
    }

    #[test]
    fn a_filter_answers_at_once() {
        let mut curve = [0f32; BANDS];
        curve[60..70].fill(9.0);
        let ir = filter(&curve, 1.0, 48_000.0);
        let (at, _) = ir.iter().enumerate().fold((0, 0f32), |a, (k, x)| if x.abs() > a.1 { (k, x.abs()) } else { a });
        assert!(at < 3, "{at}");
        let mut c = Convolver::new(&ir);
        let mut x = [0f64; 32];
        x[0] = 1.0;
        c.process(&mut x);
        assert!(x[at].abs() > 0.3);
    }
}

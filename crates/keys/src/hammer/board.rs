//! The sound board: a wooden plate with a few hundred resonances of its own, and where the
//! microphones stand.

use wright_dsp::Rng;
use wright_dsp::convolver::Convolver;
use wright_dsp::spectrum::fade_tail;

pub const VIEWS: &[&str] = &["Player", "Audience", "Close", "Under the lid", "Mono room", "Spaced pair"];

#[derive(Clone, Copy, Debug)]
pub struct Board {
    /// 1 is a concert grand, 0 is none.
    pub size: f32,
    pub bright: f32,
    pub decay: f32,
    pub body: f32,
    pub lid: f32,
    pub view: usize,
    pub distance: f32,
    pub width: f32,
    pub seed: u32,
}

/// Both responses, for the left and the right microphone.
pub fn responses(b: &Board, rate: f32) -> [Vec<f32>; 2] {
    let len = (0.36 * rate) as usize;
    let mut out = [vec![0f32; len], vec![0f32; len]];
    let mut rng = Rng::new(b.seed * 31 + 7);
    // How much the two microphones hear the same.
    let same = match b.view {
        0 => 0.35,
        1 => 0.6,
        2 => 0.15,
        3 => 0.5,
        4 => 1.0,
        _ => -0.1,
    };
    let same = 1.0 - (1.0 - same) * b.width.clamp(0.0, 1.0);
    let apart = (1.0 - same * same).max(0.0).sqrt();
    let rate64 = rate as f64;
    if b.size > 0.0 && b.body > 0.0 {
        let low = 48.0 / b.size.max(0.2).powf(0.7);
        let mut f = low;
        let mut total = 0f32;
        let start: Vec<(f32, f32, f32, f32)> = std::iter::from_fn(|| {
            if f > 9000.0f32.min(rate * 0.42) {
                return None;
            }
            // Resonances lie about evenly at first and get further apart in the treble, where the ribs
            // cut the board into strips.
            let gap = 13.0 / b.size.max(0.2).powf(0.8) * (1.0 + (f / 1300.0).powi(2)).sqrt();
            let here = f;
            f += gap * (0.35 + 1.3 * rng.unit());
            let radiates = (here / (low * 1.9)).powi(2) / (1.0 + (here / (low * 1.9)).powi(2));
            let falls = 1.0 / (1.0 + (here / 1700.0).powf(1.25));
            let tilt = 2f32.powf(b.bright * (here / 800.0).log2() * 0.5);
            let size = radiates * falls * tilt * (gap / 13.0).sqrt();
            let t60 = (2.2 / (0.021 * here) * (0.85 + 0.3 * rng.unit()) * b.decay).clamp(0.02, 1.1);
            // A resonance that rings longer builds up more, so it gets less to begin with.
            let size = size * (1.0 / t60).sqrt();
            let a = rng.bell() * size;
            let c = rng.bell() * size;
            total += size * size * t60 * rate / 27.6 * rate / 48_000.0;
            Some((here, a, same * a + apart * c, t60))
        })
        .collect();
        let scale = b.body * 0.85 / total.max(1e-9).sqrt();
        for (freq, a, c, t60) in start {
            let w = std::f64::consts::TAU * freq as f64 / rate64;
            let loss = (-6.907 / (t60 as f64 * rate64)).exp();
            let (cos, sin) = (w.cos() * loss, w.sin() * loss);
            let (mut x, mut y) = (1f64, 0f64);
            let n = ((t60 * 1.2 * rate) as usize).min(len);
            for i in 0..n {
                (x, y) = (cos * x - sin * y, sin * x + cos * y);
                out[0][i] += y as f32 * a * scale;
                out[1][i] += y as f32 * c * scale;
            }
        }
    }
    // The way from the strings to the microphones, and by way of the lid.
    let metres = [0.7, 2.6, 0.3, 0.5, 3.5, 1.6][b.view.min(5)] * (0.5 + b.distance);
    let ms = rate / 1000.0;
    let skew = if b.view == 4 { 0.0 } else { 0.21 * b.width };
    for (side, ir) in out.iter_mut().enumerate() {
        ir[0] += 1.0;
        let off = if side == 0 { 1.0 - skew } else { 1.0 + skew };
        let mut bounce = |after: f32, gain: f32, dull: f32| {
            let at = (after * ms * off) as usize;
            let n = (dull * rate / 48_000.0).max(1.0) as usize;
            for i in 0..n {
                if let Some(x) = ir.get_mut(at + i) {
                    *x += gain * 2.0 / n as f32 * (1.0 - i as f32 / n as f32);
                }
            }
        };
        bounce(1.35 + 0.8 * metres, 0.34 * b.lid, 5.0);
        bounce(2.7 + 0.6 * metres, -0.17 * b.lid, 9.0);
        bounce(3.1 + 2.1 / (0.4 + metres), 0.13 * metres.min(2.5), 7.0);
        bounce(7.9 + 1.2 * metres, 0.075 * metres.min(3.0), 12.0);
        bounce(12.6 + 1.9 * metres, 0.055 * metres.min(3.0), 16.0);
        fade_tail(ir, len / 5);
    }
    out
}

/// What the helper thread builds.
pub struct Wood(pub [Convolver; 2]);

pub fn build(b: &Board, rate: f32) -> Wood {
    let [l, r] = responses(b, rate);
    Wood([Convolver::new(&l), Convolver::new(&r)])
}

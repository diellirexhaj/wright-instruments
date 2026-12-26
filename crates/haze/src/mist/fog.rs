//! The blur: the sound loses its edges and hangs in the air. Every place of the spectrum keeps the
//! strength it had and lets go of it slowly, the high ones first if one wants.

use wright_dsp::Rng;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::stft::Stft;

/// How many bands the window gets to see.
pub const BANDS: usize = 64;
const TURNS: usize = 1024;

/// What the blur is asked to do.
#[derive(Clone, Copy)]
pub struct Air {
    /// Seconds until it has lost 60 dB.
    pub time: f32,
    /// How much sooner the highs are gone, 0 to 1.
    pub melt: f32,
    /// 0 is mist without any edge, 1 is glass: every tone goes on turning as it did.
    pub glass: f32,
    pub hold: bool,
}

#[derive(Clone, Copy, Default)]
struct Bin {
    size: f32,
    /// How far the wave turns from one window to the next.
    step: Complex32,
    turn: Complex32,
    last: Complex32,
}

pub struct Fog {
    stft: Stft,
    bins: [Vec<Bin>; 2],
    turns: Vec<Complex32>,
    fall: Vec<f32>,
    known: (f32, f32),
    rate: f32,
    rng: Rng,
    pub bands: [f32; BANDS],
}

impl Fog {
    pub fn new(rate: f32) -> Self {
        let size = if rate < 60_000.0 {
            4096
        } else if rate < 120_000.0 {
            8192
        } else {
            16_384
        };
        let one = Complex32::new(1.0, 0.0);
        let bin = Bin { size: 0.0, step: one, turn: one, last: Complex32::default() };
        Self {
            stft: Stft::new(size, 4, 2, 2),
            bins: [vec![bin; size / 2 + 1], vec![bin; size / 2 + 1]],
            turns: (0..TURNS).map(|k| Complex32::from_polar(1.0, std::f32::consts::TAU * k as f32 / TURNS as f32)).collect(),
            fall: vec![0.0; size / 2 + 1],
            known: (-1.0, -1.0),
            rate,
            rng: Rng::new(71),
            bands: [0.0; BANDS],
        }
    }

    pub fn bytes(&self) -> usize {
        let bins = self.bins[0].len();
        // Four rings, the window, two spectra and the tables of the transform, about.
        2 * bins * size_of::<Bin>() + 2 * bins * (4 * 4 + 8 + 4 + 8) + TURNS * 8
    }

    /// Replaces the sound by its blur.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], air: &Air) {
        let Self { stft, bins, turns, fall, known, rate, rng, bands } = self;
        let hop = stft.hop();
        if *known != (air.time, air.melt) {
            *known = (air.time, air.melt);
            let width = *rate / (hop * 4) as f32;
            for (k, f) in fall.iter_mut().enumerate() {
                // At 1 kHz and with all of the melting, a third of the time is left.
                let time = air.time / (1.0 + air.melt * 2.0 * (k as f32 * width / 1000.0).powf(0.8));
                *f = (-6.9078 * hop as f32 / (*rate * time.max(0.02))).exp();
            }
        }
        // Waves in step with each other are louder than those that are not.
        let loose = 1.0 - air.glass;
        let even = 1.0 + 0.66 * loose.min(0.5) * 2.0;
        let reach = (loose * TURNS as f32) as u32;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let mut out = [0f32; 2];
            stft.tick(&[*l, *r], &mut out, |spectra| {
                bands.fill(0.0);
                for (side, (spectrum, bins)) in spectra.iter_mut().zip(bins.iter_mut()).enumerate() {
                    let count = bins.len();
                    for (k, (x, b)) in spectrum.iter_mut().zip(bins.iter_mut()).enumerate() {
                        if !air.hold {
                            let size = (x.re * x.re + x.im * x.im).sqrt();
                            let kept = b.size * fall[k];
                            if size >= kept * 0.5 && size > 1e-7 {
                                let s = *x * b.last.conj();
                                let n = (s.re * s.re + s.im * s.im).sqrt();
                                if n > 1e-20 {
                                    b.step = s / n;
                                }
                            }
                            b.size = if size > kept { kept + (size - kept) * 0.75 } else { kept };
                            if b.size < 1e-9 {
                                b.size = 0.0;
                            }
                            b.last = *x;
                        }
                        let mut t = b.turn * b.step;
                        if reach > 0 {
                            let k = ((rng.bits() >> 12) * reach >> 20) as usize + TURNS - reach as usize / 2;
                            t *= turns[k & (TURNS - 1)];
                        }
                        // Rounding would let it grow or shrink over the hours.
                        t *= 1.5 - 0.5 * (t.re * t.re + t.im * t.im);
                        b.turn = t;
                        *x = t * (b.size * even);
                        if side == 0 && k > 0 {
                            let band = (((k as f32).ln() / (count as f32).ln()) * BANDS as f32) as usize;
                            let band = &mut bands[band.min(BANDS - 1)];
                            *band = band.max(b.size);
                        }
                    }
                }
            });
            [*l, *r] = out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_hangs_in_the_air_as_long_as_asked() {
        let rate = 48_000.0;
        let mut fog = Fog::new(rate);
        let air = Air { time: 2.0, melt: 0.0, glass: 1.0, hold: false };
        let mut out = Vec::new();
        for k in 0..3000 {
            let mut l: Vec<f32> = (0..32)
                .map(|i| if k < 1000 { 0.3 * (std::f32::consts::TAU * 440.0 * (k * 32 + i) as f32 / rate).sin() } else { 0.0 })
                .collect();
            let mut r = l.clone();
            fog.run(&mut l, &mut r, &air);
            out.extend(l);
        }
        let level = |t: f32| {
            let a = (t * rate) as usize;
            wright_dsp::to_db((out[a..a + 9600].iter().map(|x| x * x).sum::<f32>() / 9600.0).sqrt())
        };
        assert!((level(0.4) + 13.5).abs() < 2.0, "{}", level(0.4));
        let lost = level(0.8) - level(1.6);
        assert!((lost - 24.0).abs() < 2.5, "{lost} dB in 0.8 s");
    }
}

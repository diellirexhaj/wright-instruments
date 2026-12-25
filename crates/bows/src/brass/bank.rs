//! Up to eight brass players at once. One player alone spends the time waiting: every sample needs
//! four looks at the wave of the lips, each at the place that the one before has found. Eight wait
//! no longer than one.

use super::kinds::Mute;
use super::play::{PLACES, Player};
use crate::lanes::{Bells, Poles, each, less, more, noises, quiet, sines};
use wright_core::SLICE;
use wright_dsp::Rng;

pub const WIDE: usize = 8;

/// What the hands and the breath of one player do during a slice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aim {
    /// Times the lips are calculated per sample.
    pub fine: usize,
    pub was: f32,
    pub rise: f32,
    pub gap: f32,
    pub growl_f: f32,
    pub flutter: f32,
    pub beat_f: f32,
    pub bent: f32,
    pub most: f32,
    pub turn: f32,
    pub nervous: f32,
    pub air: f32,
    pub gain: f32,
    pub treble: f32,
    pub wah_mix: f32,
    pub fade: f32,
    pub left: f32,
    pub right: f32,
}

/// Reads the wave of the lips; `x` counts in steps from the middle of the first one.
#[inline(always)]
fn reads<const W: usize>(wave: &[[f32; 2]; PLACES], x: &[f32; W]) -> [f32; W] {
    // Added to a small number, it leaves the nearest whole number in the lowest bits.
    const M: f32 = 12_582_912.0;
    let (mut near, mut y, mut rise) = ([0f32; W], [0f32; W], [0f32; W]);
    for k in 0..W {
        near[k] = x[k] + M;
    }
    for k in 0..W {
        [y[k], rise[k]] = wave[near[k].to_bits() as usize & (PLACES - 1)];
    }
    for k in 0..W {
        y[k] += rise[k] * (x[k] - (near[k] - M));
    }
    y
}

/// Everybody in `players` plays `l.len()` samples. All of them must have the same `fine`.
pub fn together(players: &mut [Option<&mut Player>], growl: f32, mute: Option<&Mute>, l: &mut [f32], r: &mut [f32], rate: f32) {
    if players.len() > WIDE / 2 {
        play::<WIDE>(players, growl, mute, l, r, rate);
    } else {
        play::<{ WIDE / 2 }>(players, growl, mute, l, r, rate);
    }
}

#[allow(clippy::too_many_lines)]
fn play<const W: usize>(players: &mut [Option<&mut Player>], growl: f32, mute: Option<&Mute>, l: &mut [f32], r: &mut [f32], rate: f32) {
    let Some(Some(first)) = players.first() else { return };
    let (n, fine, wave) = (l.len(), first.aim.fine, first.wave);
    macro_rules! rows {
        ($($name:ident),*) => { $(let $name: [f32; W] = each(players, |p| p.aim.$name);)* };
    }
    rows!(was, rise, gap, growl_f, flutter, beat_f, bent, most, turn, nervous, air, gain, wah_mix, left, right);
    let fade = first.aim.fade;
    let turns: [f32; W] = each(players, |p| p.turns);
    let (mut phase, mut shiver, mut shimmer): ([f32; W], [f32; W], [f32; W]) =
        (each(players, |p| p.phase), each(players, |p| p.shiver), each(players, |p| p.shimmer));
    let (mut last, mut held): ([f32; W], [f32; W]) = (each(players, |p| p.last), each(players, |p| p.held));
    let mut rng: [Rng; W] = std::array::from_fn(|k| players.get(k).and_then(Option::as_ref).map_or(Rng::new(1), |p| p.rng));
    let mut form: [Bells<W>; 3] = std::array::from_fn(|j| Bells::new(players, |p| &p.fixed.bells[j].0, |p| &p.form[j]));
    let form_gain: [[f32; W]; 3] = std::array::from_fn(|j| each(players, |p| p.fixed.bells[j].1));
    let mut muted: [Bells<W>; 3] = std::array::from_fn(|j| Bells::new(players, |p| &p.fixed.mutes[j].0, |p| &p.muted[j]));
    let muted_gain: [[f32; W]; 3] = std::array::from_fn(|j| each(players, |p| p.fixed.mutes[j].1));
    let mut under = Poles::<W> { y: each(players, |p| p.under), k: each(players, |p| p.fixed.under) };
    let mut out: [Poles<W>; 7] = std::array::from_fn(|j| Poles {
        y: each(players, |p| p.out[j]),
        k: each(players, |p| match j {
            0 => p.fixed.bell,
            1 | 6 => p.fixed.cut,
            2 | 3 => p.fixed.top,
            4 => 0.35,
            _ => p.aim.treble,
        }),
    });
    let mut wah = Bells::<W>::new(players, |p| &p.wah_tune, |p| &p.wah);
    let mut noise = Bells::<W>::new(players, |p| &p.fixed.noise, |p| &p.puff.1);
    let mut puff: [f32; W] = each(players, |p| p.puff.0);
    let puffs = puff.iter().any(|x| *x > 1e-4);
    let flutters = flutter.iter().any(|x| *x > 0.0);
    let mut topmost = [0f32; W];

    for i in 0..n {
        let (part, now) = ((i + 1) as f32 / n as f32, i as f32 / rate);
        let (mut p, mut cut_in, mut from, mut far) = ([0f32; W], [1f32; W], [0f32; W], [0f32; W]);
        if growl > 0.0 {
            let mut t = [0f32; W];
            for k in 0..W {
                t[k] = (turns[k] + now) * growl_f[k];
            }
            let v = sines(&t);
            for k in 0..W {
                cut_in[k] *= 1.0 + growl * (0.5 * v[k] + 0.35 * v[k] * v[k] * v[k] - 0.2);
            }
        }
        if flutters {
            let mut t = [0f32; W];
            for k in 0..W {
                t[k] = (turns[k] + now) * beat_f[k];
            }
            let v = sines(&t);
            for k in 0..W {
                let w = 0.5 - 0.5 * v[k];
                cut_in[k] *= 1.0 - flutter[k] * 0.8 * (w * w);
            }
        }
        for k in 0..W {
            p[k] = (was[k] + rise[k] * part) * gap[k];
            far[k] = bent[k] * less(less(0.75 + 0.25 * cut_in[k], 1.15), most[k]) * PLACES as f32;
        }
        let mut sum = [0f32; W];
        for _ in 0..fine {
            let mut round = false;
            for k in 0..W {
                phase[k] += turn[k] * (1.0 + shiver[k]);
                round |= phase[k] >= 1.0;
            }
            if round {
                for k in 0..W {
                    if phase[k] >= 1.0 {
                        phase[k] -= 1.0;
                        shiver[k] = 0.0010 * nervous[k] * rng[k].both();
                        shimmer[k] = 0.035 * nervous[k].min(3.0) * rng[k].both();
                    }
                }
            }
            // Where on the lips' wave did this moment leave? Three steps are enough because the
            // last answer is a good guess.
            for k in 0..W {
                from[k] = phase[k] * PLACES as f32 - 0.5;
            }
            for _ in 0..3 {
                let mut x = [0f32; W];
                for k in 0..W {
                    x[k] = from[k] + far[k] * held[k];
                }
                held = reads(wave, &x);
            }
            let mut x = [0f32; W];
            for k in 0..W {
                x[k] = from[k] + far[k] * held[k];
            }
            held = reads(wave, &x);
            for k in 0..W {
                let new = held[k] * (1.0 + shimmer[k]);
                sum[k] += if fine == 2 { 0.25 * (new + last[k]) } else { new };
                last[k] = new;
            }
        }
        let white = noises(&mut rng);
        let mut x = [0f32; W];
        for k in 0..W {
            // Air rushes while the lips are open.
            let rush = white[k] * air[k] * more(0.5 + 0.5 * sum[k], 0.0);
            x[k] = (sum[k] + rush * 3.0) * p[k] * cut_in[k];
        }
        // Only what is above its corner leaves the bell easily.
        let high = out[0].high(&x);
        for k in 0..W {
            x[k] = 0.16 * x[k] + high[k];
        }
        let low = under.low(&x);
        for k in 0..W {
            x[k] -= 0.6 * low[k];
        }
        let dry = x;
        for (s, g) in form.iter_mut().zip(&form_gain) {
            let (_, band) = s.tick(&dry);
            for k in 0..W {
                x[k] += g[k] * band[k];
            }
        }
        if let Some(m) = mute {
            x = out[1].high(&x);
            if m.cut > 1000.0 {
                // A mute that seals the bell except for a slit lets the bottom through hardly at
                // all: 12 dB less for every octave below its corner.
                x = out[6].high(&x);
            }
            let dry = x;
            for (s, g) in muted.iter_mut().zip(&muted_gain) {
                let (_, band) = s.tick(&dry);
                for k in 0..W {
                    x[k] += g[k] * band[k];
                }
            }
            x = out[2].low(&x);
            x = out[3].low(&x);
            if m.buzz > 0.0 {
                // Metal rattles along.
                let mut y = [0f32; W];
                for k in 0..W {
                    y[k] = less((x[k] * 3.0).abs(), 2.0) * x[k];
                }
                let y = out[4].high(&y);
                for k in 0..W {
                    x[k] += m.buzz * 0.5 * y[k];
                }
            }
            if wah_mix[0] > 0.0 {
                let (low, band) = wah.tick(&x);
                for k in 0..W {
                    x[k] += ((low[k] * 0.7 + band[k] * 1.1) - x[k]) * wah_mix[k];
                }
            }
        }
        x = out[5].low(&x);
        if puffs {
            let (mut on, mut y) = ([false; W], [0f32; W]);
            for k in 0..W {
                on[k] = puff[k] > 1e-4;
                y[k] = white[k] * puff[k];
            }
            let y = noise.band_of(&y, &on);
            for k in 0..W {
                x[k] += y[k] * 0.10;
                puff[k] = if on[k] { puff[k] * fade } else { puff[k] };
            }
        }
        let (mut a, mut b) = ([0f32; W], [0f32; W]);
        for k in 0..W {
            let y = x[k] * gain[k];
            topmost[k] = more(topmost[k], y.abs());
            a[k] = y * left[k];
            b[k] = y * right[k];
        }
        l[i] += a.iter().sum::<f32>();
        r[i] += b.iter().sum::<f32>();
    }
    for (k, p) in players.iter_mut().enumerate() {
        let Some(p) = p else { continue };
        (p.phase, p.shiver, p.shimmer, p.last, p.held, p.rng) = (phase[k], shiver[k], shimmer[k], last[k], held[k], rng[k]);
        p.form = std::array::from_fn(|j| form[j].moves(k));
        p.muted = std::array::from_fn(|j| muted[j].moves(k));
        p.out = std::array::from_fn(|j| quiet(out[j].y[k]));
        p.under = quiet(under.y[k]);
        p.wah = wah.moves(k);
        p.puff = (puff[k], noise.moves(k));
        p.rest(topmost[k]);
    }
}

/// Collects players until a bank is full.
pub struct Queue<'a> {
    seats: [Option<&'a mut Player>; WIDE],
    used: usize,
}

impl<'a> Queue<'a> {
    pub fn new() -> Self {
        Self { seats: [const { None }; WIDE], used: 0 }
    }

    /// Takes one more, and tells whether there is no room for another.
    pub fn push(&mut self, p: &'a mut Player) -> bool {
        self.seats[self.used] = Some(p);
        self.used += 1;
        self.used == WIDE
    }

    pub fn play(&mut self, growl: f32, mute: Option<&Mute>, l: &mut [f32], r: &mut [f32], rate: f32) {
        debug_assert!(l.len() <= SLICE);
        together(&mut self.seats[..self.used], growl, mute, l, r, rate);
        self.seats = [const { None }; WIDE];
        self.used = 0;
    }
}

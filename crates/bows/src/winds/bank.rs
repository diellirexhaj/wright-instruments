//! Up to eight wind players at once. In a tube every sample waits for the one before, so one player
//! alone leaves most of the processor idle; eight of the same family take hardly longer than one.

use super::pipe::{Blow, Family, Pipe};
use super::play::Player;
use crate::lanes::{Bells, Poles, Tuned, each, less, more, noises, quiet, sines};
use wright_core::SLICE;
use wright_dsp::Rng;

pub const WIDE: usize = 8;
/// How loud the reed paper of a flute is.
const PAPER: f32 = 6.0;

/// What breath, lips and fingers of one player do during a slice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aim {
    /// Times the tube is calculated per sample.
    pub fine: usize,
    pub was: f32,
    pub rise: f32,
    pub gap: f32,
    pub growl_f: f32,
    pub flutter: f32,
    pub beat_f: f32,
    /// What should be heard, in samples, and the delay of the open end.
    pub period: f32,
    pub delay: f32,
    pub blow: Blow,
    /// Low-passes for the hiss and for what is slower than any tone.
    pub wide: (f32, f32),
    /// Whether the player stands still enough to hear if the tone is in tune.
    pub listens: bool,
    pub bells: [(Tuned, f32); 3],
    pub body: f32,
    pub treble: f32,
    pub wind: Tuned,
    pub blown: f32,
    pub paper: f32,
    pub moving: f32,
    pub click: Tuned,
    pub keys: f32,
    pub fade: f32,
    pub gain: f32,
    pub left: f32,
    pub right: f32,
}

/// The rings in which the waves travel.
struct Rings<'a, const W: usize> {
    data: [&'a mut [f32]; W],
    at: [usize; W],
}

impl<const W: usize> Rings<'_, W> {
    /// The same as `Line::read`.
    #[inline(always)]
    fn read(&self, d: &[f32; W]) -> [f32; W] {
        let (mut a, mut b, mut c, mut e) = ([0f32; W], [0f32; W], [0f32; W], [0f32; W]);
        let (mut f, mut y) = ([0f32; W], [0f32; W]);
        for k in 0..W {
            // Cut to the ring first: then no index can lie outside and nothing has to be checked.
            let (ring, n) = (&*self.data[k], d[k] as i32);
            if ring.is_empty() {
                continue;
            }
            let (m, i) = (ring.len() - 1, self.at[k].wrapping_sub(n as usize).wrapping_add(1));
            (a[k], b[k]) = (ring[i & m], ring[i.wrapping_sub(1) & m]);
            (c[k], e[k]) = (ring[i.wrapping_sub(2) & m], ring[i.wrapping_sub(3) & m]);
            f[k] = d[k] - n as f32;
        }
        for k in 0..W {
            let f = f[k];
            let (p, q, r) = (f + 1.0, f - 1.0, f - 2.0);
            y[k] = -a[k] * f * q * r * (1.0 / 6.0) + b[k] * p * q * r * 0.5 - c[k] * p * f * r * 0.5 + e[k] * p * f * q * (1.0 / 6.0);
        }
        y
    }

    #[inline(always)]
    fn push(&mut self, x: &[f32; W]) {
        for k in 0..W {
            let ring = &mut *self.data[k];
            if ring.is_empty() {
                continue;
            }
            let m = ring.len() - 1;
            self.at[k] = (self.at[k] + 1) & m;
            ring[self.at[k] & m] = x[k];
        }
    }
}

#[inline(always)]
fn ease(t: f32) -> f32 {
    let t = less(more(t, 0.0), 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Everybody in `players` plays `l.len()` samples. All must have the same family and `fine`.
pub fn together(players: &mut [Option<&mut Player>], family: Family, growl: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
    if players.len() > WIDE / 2 {
        play::<WIDE>(players, family, growl, l, r, rate);
    } else {
        play::<{ WIDE / 2 }>(players, family, growl, l, r, rate);
    }
}

#[allow(clippy::too_many_lines)]
fn play<const W: usize>(players: &mut [Option<&mut Player>], family: Family, growl: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
    let Some(Some(first)) = players.first() else { return };
    let n = l.len();
    // Empty seats play what the first one plays, and nobody hears it.
    let aims: [Aim; W] = std::array::from_fn(|k| players.get(k).and_then(Option::as_ref).map_or(first.aim, |p| p.aim));
    let pipes: [Pipe; W] = std::array::from_fn(|k| players.get(k).and_then(Option::as_ref).map_or(first.pipe, |p| p.pipe));
    let mut rng: [Rng; W] = std::array::from_fn(|k| players.get(k).and_then(Option::as_ref).map_or(Rng::new(1), |p| p.rng));
    let (mut spare, mut at) = ([[0f32; 64]; W], [0usize; W]);
    let mut raw = [[0f32; W]; SLICE];
    let (mut sung, mut last) = (each(players, |p| p.growl), each(players, |p| p.last));
    let pipes = {
        let (mut spare, mut seats) = (spare.iter_mut(), players.iter_mut());
        let data = std::array::from_fn(|k| match (seats.next().and_then(Option::as_deref_mut), spare.next()) {
            (Some(p), _) => {
                let (ring, now) = p.line.ring();
                at[k] = now;
                ring
            }
            (None, Some(s)) => &mut s[..],
            (None, None) => &mut [],
        });
        let mut rings = Rings { data, at };
        let pipes = match family {
            Family::Jet => blow::<W, 0>(&aims, pipes, &mut rings, &mut rng, growl, rate, &mut sung, &mut last, &mut raw[..n]),
            Family::Closed => blow::<W, 1>(&aims, pipes, &mut rings, &mut rng, growl, rate, &mut sung, &mut last, &mut raw[..n]),
            Family::Reed => blow::<W, 2>(&aims, pipes, &mut rings, &mut rng, growl, rate, &mut sung, &mut last, &mut raw[..n]),
            Family::Cone => blow::<W, 3>(&aims, pipes, &mut rings, &mut rng, growl, rate, &mut sung, &mut last, &mut raw[..n]),
        };
        at = rings.at;
        pipes
    };

    // What leaves the tubes: treble rather than bass, coloured by the shape of the instrument.
    let mut form: [Bells<W>; 3] = std::array::from_fn(|j| Bells::new(players, |p| &p.aim.bells[j].0, |p| &p.form[j]));
    let form_gain: [[f32; W]; 3] = std::array::from_fn(|j| each(players, |p| p.aim.bells[j].1));
    let mut out: [Poles<W>; 3] = std::array::from_fn(|j| Poles {
        y: each(players, |p| p.out[j]),
        k: each(players, |p| match j {
            0 if matches!(family, Family::Cone | Family::Reed) => p.aim.body,
            0 | 1 => p.aim.treble,
            _ => p.aim.treble.max(0.5),
        }),
    });
    let mut wind = Bells::<W>::new(players, |p| &p.aim.wind, |p| &p.wind);
    let mut click = Bells::<W>::new(players, |p| &p.aim.click, |p| &p.click.1);
    let mut hit: [f32; W] = each(players, |p| p.click.0);
    let (gain, blown, keys): ([f32; W], [f32; W], [f32; W]) =
        (each(players, |p| p.aim.gain), each(players, |p| p.aim.blown), each(players, |p| p.aim.keys));
    let (left, right): ([f32; W], [f32; W]) = (each(players, |p| p.aim.left), each(players, |p| p.aim.right));
    let (clicks, fade) = (hit.iter().any(|x| *x > 1e-4), aims[0].fade);
    let paper: [f32; W] = each(players, |p| p.aim.paper);
    let moving: [f32; W] = each(players, |p| p.aim.moving);
    let buzzes = paper.iter().any(|x| *x > 0.0);
    let mut top = [0f32; W];
    for (i, raw) in raw[..n].iter().enumerate() {
        let white = noises(&mut rng);
        let mut x = match family {
            // Radiation rises with the pitch until the corner of the open holes.
            Family::Cone => out[0].high(raw),
            Family::Reed => {
                let (high, mut x) = (out[0].high(raw), *raw);
                for k in 0..W {
                    x[k] += moving[k] * (high[k] - x[k]);
                }
                x
            }
            _ => {
                let high = out[0].high(raw);
                let mut x = *raw;
                for k in 0..W {
                    x[k] += 0.6 * high[k];
                }
                x
            }
        };
        let mut dry = x;
        if buzzes {
            // The paper is pressed out by one half of the wave and flutters while it is. Only its
            // resonances sound: they let nothing steady through.
            let mut out = [0f32; W];
            for k in 0..W {
                out[k] = less(more(x[k], 0.0) * 0.2, 1.2);
            }
            let flutter = sines(&out.map(|u| 1.5 * u));
            for k in 0..W {
                dry[k] += paper[k] * PAPER * out[k] * flutter[k];
            }
        }
        for (s, g) in form.iter_mut().zip(&form_gain) {
            let (_, band) = s.tick(&dry);
            for k in 0..W {
                x[k] += g[k] * band[k];
            }
        }
        x = out[1].low(&x);
        x = out[2].low(&x);
        let (_, breath) = wind.tick(&white);
        let mut y = [0f32; W];
        for k in 0..W {
            y[k] = x[k] * gain[k] + breath[k] * blown[k];
        }
        if clicks {
            let (mut on, mut x) = ([false; W], [0f32; W]);
            for k in 0..W {
                on[k] = hit[k] > 1e-4;
                x[k] = white[k] * hit[k];
            }
            let x = click.band_of(&x, &on);
            for k in 0..W {
                y[k] += x[k] * keys[k];
                hit[k] = if on[k] { hit[k] * fade } else { hit[k] };
            }
        }
        let (mut a, mut b) = ([0f32; W], [0f32; W]);
        for k in 0..W {
            top[k] = more(top[k], y[k].abs());
            a[k] = y[k] * left[k];
            b[k] = y[k] * right[k];
        }
        l[i] += a.iter().sum::<f32>();
        r[i] += b.iter().sum::<f32>();
    }
    for (k, p) in players.iter_mut().enumerate() {
        let Some(p) = p else { continue };
        p.line.at = at[k];
        (p.pipe, p.rng, p.growl, p.last) = (pipes[k], rng[k], sung[k], last[k]);
        p.form = std::array::from_fn(|j| form[j].moves(k));
        p.out = std::array::from_fn(|j| quiet(out[j].y[k]));
        p.wind = wind.moves(k);
        p.click = (hit[k], click.moves(k));
        p.rest(top[k]);
    }
}

/// The tubes. `KIND` is the family, so that everything that belongs to another one falls away.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
#[inline(never)]
fn blow<const W: usize, const KIND: usize>(
    aims: &[Aim; W],
    mut pipes: [Pipe; W],
    rings: &mut Rings<W>,
    rng: &mut [Rng; W],
    growl: f32,
    rate: f32,
    sung: &mut [f32; W],
    last: &mut [f32; W],
    raw: &mut [[f32; W]],
) -> [Pipe; W] {
    let (jet, closed, reed, cone) = (KIND == 0, KIND == 1, KIND == 2, KIND == 3);
    let (n, fine, wide) = (raw.len(), aims[0].fine, aims[0].wide);
    let step = n as f32 / rate / n as f32;
    macro_rules! rows {
        ($($name:ident = $from:expr;)*) => { $(let $name: [f32; W] = std::array::from_fn(|k| { let f: fn(&Aim) -> f32 = $from; f(&aims[k]) });)* };
    }
    rows! {
        was = |a| a.was;
        rise = |a| a.rise;
        gap = |a| a.gap;
        growl_f = |a| a.growl_f;
        flutter = |a| a.flutter;
        beat_f = |a| a.beat_f;
        turn = |a| 1.0 / a.period;
        follow = |a| (9.0 / a.period).min(1.0);
        press = |a| a.blow.press;
        noise = |a| a.blow.noise;
        drive = |a| a.blow.drive;
        offset = |a| a.blow.offset;
        over = |a| a.blow.over;
        seed = |a| a.blow.seed;
        lips = |a| a.blow.lips;
        first = |a| a.blow.edges.0;
        second = |a| a.blow.edges.1;
        cut = |a| a.blow.cut;
        keep = |a| a.blow.keep;
    }
    macro_rules! state {
        ($($name:ident),*) => { $(let mut $name: [f32; W] = std::array::from_fn(|k| pipes[k].$name);)* };
    }
    state!(low, dc, hiss, phase, shiver, swing, heard, smooth, since);
    let (mut open, mut speed): ([f32; W], [f32; W]) = (std::array::from_fn(|k| pipes[k].reed.0), std::array::from_fn(|k| pipes[k].reed.1));
    // Nothing changes these lengths within a slice.
    let round: [f32; W] = std::array::from_fn(|k| aims[k].period * pipes[k].ear);
    let far: [f32; W] = std::array::from_fn(|k| {
        let whole = if cone {
            aims[k].period
        } else if jet {
            round[k]
        } else {
            round[k] * 0.5
        };
        (whole - aims[k].delay - 1.0).max(1.0)
    });
    let near: [f32; W] = std::array::from_fn(|k| ((if closed { round[k] / 6.0 } else { round[k] * 0.5 }) - aims[k].delay - 1.0).max(1.0));
    let taps: [bool; W] = std::array::from_fn(|k| over[k] > 0.0 || (over[k] < 0.0 && !closed));
    let (some_tap, some_seed) = (taps.contains(&true), seed.iter().any(|x| *x > 0.0));
    let some_flutter = flutter.iter().any(|x| *x > 0.0);

    for (i, raw) in raw.iter_mut().enumerate() {
        // The voice of the player, and the tip of the tongue, cut into the air stream.
        let part = (i + 1) as f32;
        let (mut p, mut slit, mut force) = ([0f32; W], [1f32; W], [0f32; W]);
        for k in 0..W {
            p[k] = was[k] + rise[k] * part / n as f32;
            sung[k] += step;
        }
        if growl > 0.0 {
            let mut t = [0f32; W];
            for k in 0..W {
                t[k] = sung[k] * growl_f[k];
            }
            let v = sines(&t);
            for k in 0..W {
                slit[k] *= 1.0 + growl * (0.55 * v[k] + 0.35 * v[k] * v[k] * v[k] - 0.2);
            }
        }
        if some_flutter {
            let mut t = [0f32; W];
            for k in 0..W {
                t[k] = sung[k] * beat_f[k];
            }
            let v = sines(&t);
            for k in 0..W {
                let w = 0.5 - 0.5 * v[k];
                slit[k] *= 1.0 - flutter[k] * 0.75 * (w * w);
            }
        }
        for k in 0..W {
            force[k] = if reed {
                press[k] * (less(p[k] * gap[k], 1.3).sqrt() * (0.6 + 0.4 * slit[k]))
            } else {
                press[k] * (p[k] * gap[k] * (0.5 + 0.5 * slit[k]))
            };
        }
        let mut sum = [0f32; W];
        for _ in 0..fine {
            let white = noises(rng);
            for k in 0..W {
                hiss[k] += (white[k] - hiss[k]) * wide.0;
            }
            let mut x = rings.read(&far);
            let (mut push, mut out) = ([0f32; W], [0f32; W]);
            if jet || closed {
                if closed {
                    x = x.map(|x| -x);
                }
                let mut tap = x;
                if some_tap {
                    let mut short = rings.read(&near);
                    if closed {
                        short = short.map(|x| -x);
                    }
                    for k in 0..W {
                        tap[k] = if taps[k] { x[k] + (short[k] - x[k]) * over[k] } else { x[k] };
                    }
                }
                let mut own = [0f32; W];
                if some_seed {
                    for k in 0..W {
                        let next = phase[k] + turn[k];
                        let next = if next >= 1.0 { next - 1.0 } else { next };
                        phase[k] = if seed[k] > 0.0 { next } else { phase[k] };
                    }
                    own = sines(&phase);
                }
                for k in 0..W {
                    low[k] += (x[k] - low[k]) * cut[k];
                    let mut at = tap[k] + noise[k] * hiss[k];
                    at = if seed[k] > 0.0 { at + seed[k] * own[k] } else { at };
                    at *= drive[k];
                    // The lips aim beside the edge by a share of the swing. That makes the even
                    // partials and keeps them at every loudness. The jet cannot swing further than
                    // all the way in or out.
                    swing[k] += (at.abs() - swing[k]) * wide.1;
                    at += offset[k] * 1.57 * swing[k];
                    let s = at / (1.0 + at * at).sqrt();
                    dc[k] += (s - dc[k]) * wide.1;
                    let new = (s - dc[k]) * lips[k] * force[k];
                    let still = keep[k] * low[k];
                    push[k] = if still.abs() + new.abs() < 1e-15 { 0.0 } else { still + new };
                }
                out = x;
            } else if reed {
                for k in 0..W {
                    low[k] += (x[k] - low[k]) * cut[k];
                    let from = -low[k] * keep[k];
                    let mouth = force[k] * (1.0 + noise[k] * hiss[k]);
                    let d = mouth - 2.0 * from;
                    let zh = lips[k] * more(open[k], 0.0);
                    let w = 0.5 * ((zh * zh + 4.0 * d.abs()).sqrt() - zh);
                    let (flow, drop) = (zh * w, w * w);
                    let (flow, drop) = if d >= 0.0 { (flow, drop) } else { (-flow, -drop) };
                    // The reed follows the pressure with its own weight.
                    let (w, damp) = (first[k], second[k]);
                    speed[k] += w * w * ((1.0 - drop) - open[k]) - damp * w * speed[k];
                    open[k] = less(open[k] + speed[k], 3.0);
                    speed[k] = if open[k] < 0.0 { more(speed[k], 0.0) } else { speed[k] };
                    open[k] = more(open[k], 0.0);
                    push[k] = from + flow;
                    out[k] = x[k] - low[k] * keep[k];
                }
            } else {
                let mut wraps = false;
                for k in 0..W {
                    phase[k] += turn[k] * (1.0 + shiver[k]);
                    wraps |= phase[k] >= 1.0;
                }
                if wraps {
                    for k in 0..W {
                        if phase[k] >= 1.0 {
                            phase[k] -= 1.0;
                            // No two rounds are quite the same.
                            shiver[k] = 0.0035 * noise[k].min(2.0) * rng[k].both();
                        }
                    }
                }
                for k in 0..W {
                    let shut = lips[k];
                    let dip = ease(phase[k] / (shut * first[k])) - ease((phase[k] - shut) / (shut * second[k]));
                    let open = 1.0 - dip;
                    let new = force[k] * (shut * (1.0 + 0.5 * (second[k] - first[k])) - dip) + noise[k] * hiss[k] * open * open * force[k];
                    low[k] += (x[k] - low[k]) * cut[k];
                    let y = new + keep[k] * low[k];
                    push[k] = if y.abs() < 1e-15 { 0.0 } else { y };
                    out[k] = y;
                }
            }
            rings.push(&push);
            if !cone {
                // Listens for the moments in which its own wave rises through the middle.
                let mut rises = false;
                for k in 0..W {
                    smooth[k] += (out[k] - smooth[k]) * follow[k];
                    since[k] += 1.0;
                    rises |= heard[k] < 0.0 && smooth[k] >= 0.0;
                }
                if rises {
                    for k in 0..W {
                        if heard[k] < 0.0 && smooth[k] >= 0.0 {
                            pipes[k].hear(heard[k], smooth[k], &mut since[k], aims[k].period);
                        }
                    }
                }
                heard = smooth;
            }
            for k in 0..W {
                sum[k] += if fine == 2 { 0.25 * (out[k] + last[k]) } else { out[k] };
                last[k] = out[k];
            }
        }
        for k in 0..W {
            raw[k] = sum[k] * (0.35 + 0.65 * slit[k]) * if reed { less(p[k], 1.4) } else { 1.0 };
        }
    }
    for (k, p) in pipes.iter_mut().enumerate() {
        (p.low, p.dc, p.hiss, p.phase, p.shiver) = (low[k], dc[k], hiss[k], phase[k], shiver[k]);
        (p.swing, p.heard, p.smooth, p.since, p.reed) = (swing[k], heard[k], smooth[k], since[k], (open[k], speed[k]));
    }
    pipes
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

    pub fn play(&mut self, family: Family, growl: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        together(&mut self.seats[..self.used], family, growl, l, r, rate);
        self.seats = [const { None }; WIDE];
        self.used = 0;
    }
}

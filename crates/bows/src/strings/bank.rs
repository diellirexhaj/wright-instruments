//! Eight bowed strings at once. The sums are those of `BowedString::tick`, written so that the
//! processor can do them side by side: nothing here asks a question that only one string answers.
//! A full orchestra costs a good half less this way.

use super::play::{Bell, Player};
use wright_core::SLICE;

pub const WIDE: usize = 8;
type Lane = [f32; WIDE];
const ZERO: Lane = [0.0; WIDE];

/// One string of the bank: its two pieces, how it moves, and what the hands do.
pub struct Seat<'a> {
    pub nut: Ring<'a>,
    pub bridge: Ring<'a>,
    pub s: Swing,
    pub aim: Aim,
}

/// Everything that changes with every sample.
#[derive(Clone, Copy, Default)]
pub struct Swing {
    pub low: [f32; 2],
    pub sticks: bool,
    pub noise: f32,
    pub wound: f32,
    pub since: f32,
    pub seed: u32,
    pub dull: f32,
    pub soft: f32,
    pub hair: f32,
    pub body: Bell,
    pub gain: f32,
    /// Samples between slips that were found in this slice and how many it should have been: at
    /// most a few in 32 samples.
    pub slips: [(f32, f32); 4],
    pub slipped: usize,
    pub top: f32,
}

/// The part of it that does not change within the slice, or changes evenly.
#[derive(Clone, Copy, Default)]
pub struct Aim {
    pub from: f32,
    pub step: f32,
    pub ear: f32,
    pub delay: f32,
    pub place: f32,
    pub speed: f32,
    pub speed_step: f32,
    pub force: f32,
    pub force_step: f32,
    pub rough: f32,
    pub stick: f32,
    pub slip: f32,
    pub turn: f32,
    pub keep: f32,
    pub bridge: f32,
    pub finger: f32,
    pub roll: f32,
    pub stiff: f32,
    pub unwind: f32,
    pub gain_step: f32,
    pub bright: f32,
    pub hiss: f32,
    pub nose: f32,
    pub left: f32,
    pub right: f32,
}

pub struct Ring<'a> {
    pub data: &'a mut [f32],
    pub at: usize,
}

impl Ring<'_> {
    #[inline(always)]
    fn taps(&self, n: usize) -> [f32; 4] {
        let ring = &*self.data;
        if ring.is_empty() {
            return [0.0; 4];
        }
        let m = ring.len() - 1;
        let i = self.at.wrapping_sub(n.wrapping_sub(1));
        [ring[i & m], ring[i.wrapping_sub(1) & m], ring[i.wrapping_sub(2) & m], ring[i.wrapping_sub(3) & m]]
    }

    #[inline(always)]
    fn push(&mut self, x: f32) {
        let m = self.data.len().wrapping_sub(1);
        self.at = self.at.wrapping_add(1) & m;
        if let Some(d) = self.data.get_mut(self.at) {
            *d = x;
        }
    }
}

#[inline(always)]
fn each(f: impl Fn(usize) -> f32) -> Lane {
    std::array::from_fn(f)
}

/// Third-order interpolation for all lanes, as in `Line::read`.
#[inline(always)]
fn between(t: &[[f32; 4]; WIDE], f: &Lane) -> Lane {
    // Turned around first, so that the sums run over the lanes.
    let (mut a, mut b, mut c, mut e) = (ZERO, ZERO, ZERO, ZERO);
    for k in 0..WIDE {
        (a[k], b[k], c[k], e[k]) = (t[k][0], t[k][1], t[k][2], t[k][3]);
    }
    each(|k| {
        let f = f[k];
        let (p, q, r) = (f + 1.0, f - 1.0, f - 2.0);
        let (fq, pr) = (f * q, p * r);
        (e[k] * p - a[k] * r) * fq * (1.0 / 6.0) + (b[k] * q - c[k] * f) * pr * 0.5
    })
}

/// Plays `n` samples; the sound of seat `k` comes out in `out[k]`, before its place on the stage.
/// `more` is what already sounds of each player, such as the string left behind.
#[allow(clippy::too_many_lines)]
pub fn play(seats: &mut [Seat; WIDE], more: &[[f32; SLICE]; WIDE], out: &mut [[f32; SLICE]; WIDE], n: usize) {
    macro_rules! lanes {
        ($($name:ident),*) => { $(let $name: Lane = each(|k| seats[k].aim.$name);)* };
    }
    lanes!(
        step, ear, delay, place, speed_step, force_step, rough, stick, slip, turn, keep, bridge, finger, roll, stiff, unwind, gain_step,
        bright, hiss, nose
    );
    let (mut p, mut speed, mut force) = (each(|k| seats[k].aim.from), each(|k| seats[k].aim.speed), each(|k| seats[k].aim.force));
    let (mut low0, mut low1) = (each(|k| seats[k].s.low[0]), each(|k| seats[k].s.low[1]));
    let mut sticks = each(|k| seats[k].s.sticks as u8 as f32);
    let (mut noise, mut wound, mut since) = (each(|k| seats[k].s.noise), each(|k| seats[k].s.wound), each(|k| seats[k].s.since));
    let mut seed: [u32; WIDE] = std::array::from_fn(|k| seats[k].s.seed);
    let (mut dull, mut soft, mut hair) = (each(|k| seats[k].s.dull), each(|k| seats[k].s.soft), each(|k| seats[k].s.hair));
    let (mut ba, mut bb) = (each(|k| seats[k].s.body.a), each(|k| seats[k].s.body.b));
    let (a1, a2, a3, bk) =
        (each(|k| seats[k].s.body.a1), each(|k| seats[k].s.body.a2), each(|k| seats[k].s.body.a3), each(|k| seats[k].s.body.k));
    let (mut gain, mut top) = (each(|k| seats[k].s.gain), ZERO);
    let mut taps_a = [[0f32; 4]; WIDE];
    let mut taps_b = [[0f32; 4]; WIDE];
    let full = each(|k| 1.0 + roll[k]);

    for i in 0..n {
        let (mut fa, mut fb) = (ZERO, ZERO);
        let (mut na, mut nb) = ([0u32; WIDE], [0u32; WIDE]);
        // Adding 2^23 leaves the whole part in the lowest bits. Where it rounds the other way, the
        // rest is 1 instead of 0, which means the same place.
        let whole = |x: f32| {
            let y = x - 0.5 + 8_388_608.0;
            (y.to_bits() & 0x7F_FFFF, x - (y - 8_388_608.0))
        };
        for k in 0..WIDE {
            p[k] += step[k];
            let period = p[k] * ear[k] - delay[k];
            let near = (period * place[k]).max(2.0);
            let far = (period - near).max(2.0) - 1.0;
            let near = near - 1.0;
            (na[k], fa[k]) = whole(near);
            (nb[k], fb[k]) = whole(far);
        }
        for k in 0..WIDE {
            taps_a[k] = seats[k].bridge.taps(na[k] as usize);
            taps_b[k] = seats[k].nut.taps(nb[k] as usize);
        }
        let (a, b) = (between(&taps_a, &fa), between(&taps_b, &fb));
        let (mut to_nut, mut to_bridge, mut let_go) = (ZERO, ZERO, ZERO);
        let mut white = ZERO;
        for k in 0..WIDE {
            seed[k] ^= seed[k] << 13;
            seed[k] ^= seed[k] >> 17;
            seed[k] ^= seed[k] << 5;
            white[k] = (seed[k] >> 8) as i32 as f32 * (2.0 / 16_777_216.0) - 1.0;
        }
        for k in 0..WIDE {
            low0[k] += (a[k] - low0[k]) * bridge[k];
            low1[k] += (b[k] - low1[k]) * finger[k];
            let from_bridge = -low0[k] * keep[k];
            let from_nut = -low1[k] * keep[k];
            noise[k] += (white[k] - noise[k]) * 0.35;
            let f = force[k].max(1e-6) * (1.0 + rough[k] * noise[k]) * full[k];
            let want = speed[k] - from_bridge - from_nut + roll[k] * wound[k];
            let w = want.abs();
            let holds = f * stick[k];
            // The slipping speed that fits both the string and the rubbing.
            let half = 0.5 * (w - f * slip[k] - turn[k]);
            let d = half * half + turn[k] * (w - holds);
            let slides = half + d.max(0.0).sqrt();
            let still = if w <= holds { sticks[k] } else { 0.0 };
            let caught = if d < 0.0 {
                1.0
            } else if slides <= 0.0 {
                1.0
            } else {
                0.0
            };
            let now = still.max(caught);
            let moved = w - slides * (1.0 - now);
            let push = if want < 0.0 { -moved } else { moved } * stiff[k];
            wound[k] += (push - wound[k]) * unwind[k];
            since[k] += 1.0;
            let_go[k] = sticks[k] * (1.0 - now);
            sticks[k] = now;
            to_nut[k] = from_bridge + push;
            to_bridge[k] = from_nut + push;
            speed[k] += speed_step[k];
            force[k] += force_step[k];
        }
        for k in 0..WIDE {
            seats[k].nut.push(to_nut[k]);
            seats[k].bridge.push(to_bridge[k]);
        }
        if let_go.iter().sum::<f32>() > 0.0 {
            for k in 0..WIDE {
                let s = &mut seats[k].s;
                // A second slip within one round belongs to the first.
                if let_go[k] > 0.0 && since[k] >= 0.6 * p[k] && s.slipped < s.slips.len() {
                    s.slips[s.slipped] = (since[k], p[k]);
                    s.slipped += 1;
                    since[k] = 0.0;
                }
            }
        }
        let extra = each(|k| more[k][i]);
        let mut y = ZERO;
        for k in 0..WIDE {
            gain[k] += gain_step[k];
            let s = low0[k] * gain[k];
            top[k] = top[k].max(s.abs());
            dull[k] += (s + extra[k] - dull[k]) * bright[k];
            soft[k] += (dull[k] - soft[k]) * bright[k];
            hair[k] += (white[k] - hair[k]) * super::play::HAIR;
            let x = soft[k] + (white[k] - hair[k]) * hiss[k];
            let v3 = x - bb[k];
            let v1 = a1[k] * ba[k] + a2[k] * v3;
            let v2 = bb[k] + a2[k] * ba[k] + a3[k] * v3;
            ba[k] = 2.0 * v1 - ba[k];
            bb[k] = 2.0 * v2 - bb[k];
            y[k] = x + nose[k] * bk[k] * v1;
        }
        for k in 0..WIDE {
            out[k][i] = y[k];
        }
    }
    let quiet = |x: f32| if x.abs() < 1e-15 { 0.0 } else { x };
    for (k, seat) in seats.iter_mut().enumerate() {
        let s = &mut seat.s;
        s.low = [quiet(low0[k]), quiet(low1[k])];
        s.sticks = sticks[k] > 0.5;
        s.noise = noise[k];
        s.wound = quiet(wound[k]);
        s.since = since[k];
        s.seed = seed[k];
        (s.dull, s.soft, s.hair) = (quiet(dull[k]), quiet(soft[k]), hair[k]);
        (s.body.a, s.body.b) = (quiet(ba[k]), quiet(bb[k]));
        s.gain = gain[k];
        s.top = top[k];
    }
}

/// Lets up to eight players play together and adds each to both sides of its bus.
pub fn together(players: &mut [Option<&mut Player>; WIDE], buses: &mut [[[f32; SLICE]; 2]], slots: &[usize; WIDE], n: usize) {
    let mut more = [[0f32; SLICE]; WIDE];
    for (p, more) in players.iter_mut().zip(&mut more) {
        if let Some(p) = p {
            p.others(&mut more[..n]);
        }
    }
    // An empty seat gets a string that nobody hears.
    let mut spare = [[[0f32; 64]; 2]; WIDE];
    let mut out = [[0f32; SLICE]; WIDE];
    let mut swings = [(Swing::default(), [0usize; 2], [0f32; 2]); WIDE];
    {
        let (mut all, mut spare) = (players.iter_mut(), spare.iter_mut());
        let mut seats: [Seat; WIDE] = std::array::from_fn(|_| match (all.next(), spare.next()) {
            (Some(Some(p)), _) => p.sit_down(),
            (_, Some([a, b])) => Seat {
                nut: Ring { data: a, at: 0 },
                bridge: Ring { data: b, at: 0 },
                s: Swing { sticks: true, seed: 1, ..Swing::default() },
                aim: Aim {
                    from: 40.0,
                    ear: 1.0,
                    place: 0.2,
                    stick: 0.8,
                    slip: 0.3,
                    turn: 0.1,
                    keep: 0.9,
                    bridge: 0.5,
                    finger: 0.5,
                    stiff: 1.0,
                    bright: 0.5,
                    ..Aim::default()
                },
            },
            _ => {
                Seat { nut: Ring { data: &mut [], at: 0 }, bridge: Ring { data: &mut [], at: 0 }, s: Swing::default(), aim: Aim::default() }
            }
        });
        play(&mut seats, &more, &mut out, n);
        for (kept, seat) in swings.iter_mut().zip(&seats) {
            *kept = (seat.s, [seat.nut.at, seat.bridge.at], [seat.aim.left, seat.aim.right]);
        }
    }
    for (k, (p, (swing, at, side))) in players.iter_mut().zip(&swings).enumerate() {
        let (Some(p), Some(bus)) = (p, buses.get_mut(slots[k])) else { continue };
        p.stand_up(swing, *at);
        for (bus, side) in bus.iter_mut().zip(side) {
            for (b, x) in bus[..n].iter_mut().zip(&out[k]) {
                *b += x * side;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::string::{BowedString, Loss, Rosin, Touch};
    use wright_dsp::Rng;

    #[test]
    fn a_bank_plays_what_each_string_plays_alone() {
        let rosin = Rosin { stick: 0.8, slip: 0.3, speed: 0.12 };
        let loss = Loss { keep: 0.996, bridge: 0.55, finger: 0.4, roll: 0.25, unwind: 0.02, stiff: 0.8 };
        let period = |k: usize| 90.0 + 37.3 * k as f32;
        let place = |k: usize| 0.07 + 0.011 * k as f32;
        let force = |k: usize| 0.9 + 0.1 * k as f32;
        let mut alone: Vec<BowedString> = (0..WIDE).map(|_| BowedString::new(2000)).collect();
        for (k, s) in alone.iter_mut().enumerate() {
            s.fit(period(k), place(k));
        }
        let mut bank = alone.clone();
        let mut rng = Rng::new(1);
        let (mut furthest, mut loudest) = (0f32, 0f32);
        for _ in 0..150 {
            let mut out = [[0f32; SLICE]; WIDE];
            let mut strings = bank.iter_mut().enumerate();
            let mut seats: [Seat; WIDE] = std::array::from_fn(|_| {
                let (k, string) = strings.next().unwrap();
                let (nut, bridge, s) = string.lend();
                let aim = Aim {
                    from: period(k),
                    ear: 1.0,
                    delay: 1.5,
                    place: place(k),
                    speed: 0.3,
                    force: force(k),
                    stick: rosin.stick,
                    slip: rosin.slip,
                    turn: rosin.speed,
                    keep: loss.keep,
                    bridge: loss.bridge,
                    finger: loss.finger,
                    roll: loss.roll,
                    stiff: loss.stiff,
                    unwind: loss.unwind,
                    bright: 1.0,
                    ..Aim::default()
                };
                Seat { nut, bridge, s: Swing { gain: 1.0, seed: 5, ..s }, aim }
            });
            play(&mut seats, &[[0.0; SLICE]; WIDE], &mut out, SLICE);
            let kept: Vec<_> = seats.iter().map(|s| (s.s, [s.nut.at, s.bridge.at])).collect();
            for (string, (s, at)) in bank.iter_mut().zip(&kept) {
                string.take_back(s, *at);
            }
            for (k, string) in alone.iter_mut().enumerate() {
                for x in &out[k] {
                    let y = string.tick(
                        period(k) - 1.5,
                        period(k),
                        place(k),
                        &Touch { speed: 0.3, force: force(k), rough: 0.0 },
                        &rosin,
                        &loss,
                        &mut rng,
                    );
                    furthest = furthest.max((x - y).abs());
                    loudest = loudest.max(y.abs());
                }
            }
        }
        assert!(loudest > 0.1 && furthest < 0.01 * loudest, "{furthest} of {loudest}");
    }
}

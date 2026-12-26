//! The effects at the end of every instrument.

use crate::common::{BEATS, C};
use crate::engine::{Ctx, SLICE};
use wright_dsp::delay::Line;
use wright_dsp::dynamics::Comp;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::osc::{sine, slow};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Reach;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan, soft};

/// Fades an effect in and out, so that switching does not click.
#[derive(Clone, Copy, Default)]
struct Fade(f32);

impl Fade {
    /// True if there is anything to do in this slice.
    fn step(&mut self, on: bool) -> bool {
        let target = on as u8 as f32;
        self.0 += (target - self.0) * 0.12;
        if (self.0 - target).abs() < 0.002 {
            self.0 = target;
        }
        self.0 > 0.0
    }
}

pub struct Rack {
    fades: [Fade; 8],
    eq: [[Biquad; 4]; 2],
    eq_seen: [f32; 5],
    comp: Comp,
    drive: [(Pole, Pole, Svf); 2],
    crush: [(f32, f32); 2],
    phaser: [[f32; 8]; 2],
    phaser_back: [f32; 2],
    phaser_phase: f32,
    chorus: [Reach; 2],
    chorus_phase: f32,
    trem_phase: f32,
    trem_filter: [Svf; 2],
    delay: [Reach; 2],
    delay_time: f32,
    delay_tone: [(Pole, Pole); 2],
    wow: f32,
    space: Space,
    rng: Rng,
}

/// Loudness and colour of the kinds of drive; all of them keep about the level they get.
#[inline]
pub fn shape(kind: usize, x: f32, amount: f32) -> f32 {
    let push = 1.0 + amount * amount * 40.0;
    let y = x * push;
    let out = match kind {
        // The upper half bends earlier than the lower one, which gives even overtones.
        0 => {
            let bias = 0.25 * amount;
            soft(y + bias) - soft(bias)
        }
        1 => y / (1.0 + y * y * 0.8).sqrt(),
        2 => (y * 3.0).clamp(-1.0, 0.8) * 0.8,
        _ => sine(y * 0.18),
    };
    out / push.powf(0.72)
}

/// The longest delay of each kind of chorus, in milliseconds, with a little room.
fn chorus_ms(kind: usize, depth: f32) -> f32 {
    match kind {
        0 => 11.0 + 4.5 * depth,
        1 => 13.0 + 4.6 * depth,
        2 => 1.2 + 5.0 * depth,
        _ => (6.0 + 14.0 * depth) * 1.37,
    }
}

/// Seconds between two echoes.
fn delay_time(v: &[f32], tempo: f32) -> f32 {
    let b = BEATS[(v[C::DELAY_SYNC as usize] as usize).min(12)];
    if b > 0.0 { (b * 60.0 / tempo).min(2.1) } else { v[C::DELAY_TIME as usize] }
}

/// Room for an echo, in samples. The tape kinds sway by a little more than a thousandth.
fn delay_room(seconds: f32, rate: f32) -> usize {
    (seconds * rate * 1.002) as usize + 16
}

/// Both lines, if both are there.
fn both(lines: &mut [Reach; 2], samples: usize) -> Option<[&mut Line; 2]> {
    let [a, b] = lines.each_mut().map(|line| line.need(samples));
    Some([a?, b?])
}

fn room(v: &[f32]) -> Room {
    let get = |c: C| v[c as usize];
    let (size, diffusion, early, low, motion) = [
        (0.28, 0.6, 0.9, 140.0, 0.1),
        (0.45, 0.85, 0.5, 130.0, 0.2),
        (0.95, 0.8, 0.35, 110.0, 0.3),
        (0.40, 1.0, 0.0, 180.0, 0.35),
        (1.6, 0.9, 0.2, 90.0, 0.25),
        (2.4, 0.5, 0.5, 60.0, 0.5),
    ][(get(C::REVERB_KIND) as usize).min(5)];
    Room {
        size,
        diffusion,
        early,
        low,
        motion,
        decay: get(C::REVERB_DECAY),
        predelay: get(C::REVERB_PRE),
        damp: 1200.0 * 13f32.powf(get(C::REVERB_TONE)),
        width: 1.0,
        freeze: false,
    }
}

impl Rack {
    pub fn new(rate: f32) -> Self {
        // These and the room take memory only while their effect is on.
        let line = |s: f32| Reach::new((s * rate) as usize);
        Self {
            fades: Default::default(),
            eq: [[Biquad::new(Coeffs::UNITY); 4]; 2],
            eq_seen: [f32::NAN; 5],
            comp: Comp::default(),
            drive: Default::default(),
            crush: Default::default(),
            phaser: Default::default(),
            phaser_back: [0.0; 2],
            phaser_phase: 0.0,
            chorus: [line(0.06), line(0.06)],
            chorus_phase: 0.0,
            trem_phase: 0.0,
            trem_filter: Default::default(),
            delay: [line(2.2), line(2.2)],
            delay_time: 0.35,
            delay_tone: Default::default(),
            wow: 0.0,
            space: Space::new(rate),
            rng: Rng::new(77),
        }
    }

    fn chorus_room(v: &[f32], rate: f32) -> usize {
        (chorus_ms(v[C::CHORUS_KIND as usize] as usize, v[C::CHORUS_DEPTH as usize]) * rate / 1000.0) as usize + 16
    }

    /// Gets the memory for the effects that are on, before the sound starts.
    pub fn prepare(&mut self, v: &[f32], ctx: &Ctx) {
        let on = |c: C| v[c as usize] > 0.5;
        if on(C::CHORUS) {
            both(&mut self.chorus, Self::chorus_room(v, ctx.rate));
        }
        if on(C::DELAY) {
            both(&mut self.delay, delay_room(self.delay_time.max(delay_time(v, ctx.tempo)), ctx.rate));
        }
        if on(C::REVERB) {
            let [mut a, mut b] = [[0f32; SLICE]; 2];
            self.space.process(&mut a, &mut b, &room(v));
        }
    }

    /// `v` are the common parameters.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], v: &[f32], ctx: &Ctx) {
        let rate = ctx.rate;
        let on = |c: C| v[c as usize] > 0.5;
        let get = |c: C| v[c as usize];
        let synced = |hz: f32, sync: C| {
            let b = BEATS[(v[sync as usize] as usize).min(12)];
            if b > 0.0 { ctx.tempo / 60.0 / b } else { hz }
        };
        let n = l.len();
        debug_assert!(n <= SLICE);

        if self.fades[0].step(on(C::EQ)) {
            let now = [get(C::EQ_LOW), get(C::EQ_MID), get(C::EQ_FREQ), get(C::EQ_HIGH), get(C::EQ_CUT)];
            if now != self.eq_seen {
                self.eq_seen = now;
                let s = rate as f64;
                let c = [
                    Coeffs::low_shelf(140.0, now[0] as f64, s),
                    Coeffs::peak(now[2] as f64, now[1] as f64, 0.8, s),
                    Coeffs::high_shelf(5200.0, now[3] as f64, s),
                    Coeffs::highpass((now[4] as f64).max(5.0), 0.707, s),
                ];
                for side in &mut self.eq {
                    for (b, c) in side.iter_mut().zip(c) {
                        b.c = c;
                    }
                }
            }
            for (buf, filters) in [&mut *l, &mut *r].into_iter().zip(&mut self.eq) {
                for x in buf {
                    let y = filters.iter_mut().fold(*x as f64, |y, f| f.tick(y)) as f32;
                    *x = mix(*x, y, self.fades[0].0);
                }
            }
        }

        if self.fades[1].step(on(C::COMP)) {
            let (amount, speed) = (get(C::COMP_AMOUNT), get(C::COMP_SPEED));
            let threshold = -8.0 - 26.0 * amount;
            let (attack, release) = (0.030 * (1.0 - speed) + 0.001, 0.5 * (1.0 - speed) + 0.05);
            let ratio = 2.0 + 4.0 * amount;
            let make_up = -threshold * (1.0 - 1.0 / ratio) * 0.45;
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                let g = db(self.comp.tick(*a, *b, threshold, ratio, attack, release, rate) + make_up);
                let g = mix(1.0, g, self.fades[1].0);
                *a *= g;
                *b *= g;
            }
        }

        if self.fades[2].step(on(C::DRIVE)) {
            let (kind, amount, m) = (get(C::DRIVE_KIND) as usize, get(C::DRIVE_AMOUNT), get(C::DRIVE_MIX) * self.fades[2].0);
            let tone = Tune::new(600.0 * 25f32.powf(get(C::DRIVE_TONE)), 0.0, rate);
            let dc = corner(18.0, rate);
            let hold = 1.0 + amount * amount * 24.0 * rate / 48_000.0;
            let steps = (2.0f32).powf(12.0 - amount * 9.0);
            for (k, buf) in [&mut *l, &mut *r].into_iter().enumerate() {
                let (pre, post, filter) = &mut self.drive[k];
                for x in buf {
                    let y = if kind == 4 {
                        let c = &mut self.crush[k];
                        c.0 += 1.0;
                        if c.0 >= hold {
                            c.0 -= hold;
                            c.1 = (*x * steps).round() / steps;
                        }
                        c.1
                    } else {
                        // Half a step in between calms the worst aliasing.
                        let last = pre.0;
                        pre.0 = *x;
                        0.5 * (shape(kind, 0.5 * (last + *x), amount) + shape(kind, *x, amount))
                    };
                    let y = filter.tick(post.high(y, dc), &tone).low;
                    *x = mix(*x, y, m);
                }
                filter.settle();
            }
        }

        if self.fades[3].step(on(C::PHASER)) {
            let (depth, back, m) = (get(C::PHASER_DEPTH), get(C::PHASER_BACK) * 0.85, get(C::PHASER_MIX) * self.fades[3].0);
            self.phaser_phase = (self.phaser_phase + get(C::PHASER_RATE) * n as f32 / rate).fract();
            for (k, buf) in [&mut *l, &mut *r].into_iter().enumerate() {
                let sweep = 0.5 + 0.5 * sine(self.phaser_phase + k as f32 * 0.18);
                let f = 220.0 * (18.0f32).powf(sweep * depth);
                let t = (std::f32::consts::PI * f / rate).tan();
                let a = (t - 1.0) / (t + 1.0);
                for x in buf {
                    let mut y = *x + self.phaser_back[k] * back;
                    for s in self.phaser[k].iter_mut().take(6) {
                        let out = a * y + *s;
                        *s = y - a * out;
                        y = out;
                    }
                    self.phaser_back[k] = if y.abs() < 1e-15 { 0.0 } else { y };
                    *x += (y - *x * 0.2) * m;
                }
            }
        }

        let there = self.fades[4].step(on(C::CHORUS));
        if !there {
            self.chorus.iter_mut().for_each(Reach::rest);
        } else if let Some([one, two]) = both(&mut self.chorus, Self::chorus_room(v, rate)) {
            let (kind, depth, m) = (get(C::CHORUS_KIND) as usize, get(C::CHORUS_DEPTH), get(C::CHORUS_MIX) * self.fades[4].0);
            let speed = if kind == 3 { 0.0 } else { get(C::CHORUS_RATE) } / rate;
            let ms = rate / 1000.0;
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.chorus_phase += speed;
                self.chorus_phase -= self.chorus_phase.floor();
                let p = self.chorus_phase;
                let (dry_a, dry_b) = (*a, *b);
                let back = if kind == 2 { 0.55 } else { 0.0 };
                let (wet_a, wet_b) = match kind {
                    0 => {
                        let d = |s: f32| (11.0 + 4.5 * depth * sine(p + s)) * ms;
                        (one.curve(d(0.0)), two.curve(d(0.25)))
                    }
                    1 => {
                        // Three voices with a fast shimmer on a slow swing, as string machines do.
                        let d = |s: f32| (13.0 + depth * (4.0 * sine(p + s) + 0.6 * sine(p * 9.0 + s))) * ms;
                        let v = [one.curve(d(0.0)), two.curve(d(0.333)), one.curve(d(0.667))];
                        (v[0] * 0.8 + v[1] * 0.5, v[2] * 0.8 + v[1] * 0.5)
                    }
                    2 => {
                        let d = |s: f32| (1.2 + 5.0 * depth * (0.5 + 0.5 * sine(p + s))) * ms;
                        (one.curve(d(0.0)), two.curve(d(0.1)))
                    }
                    _ => {
                        let d = 6.0 + 14.0 * depth;
                        (two.curve(d * ms), one.curve(d * 1.37 * ms))
                    }
                };
                one.push(dry_a + wet_a * back);
                two.push(dry_b + wet_b * back);
                *a = dry_a * (1.0 - 0.35 * m) + wet_a * m;
                *b = dry_b * (1.0 - 0.35 * m) + wet_b * m;
            }
        } else {
            // The memory is on its way. The effect fades in when it is there.
            self.fades[4].0 = 0.0;
        }

        if self.fades[5].step(on(C::TREM)) {
            let (kind, depth) = (get(C::TREM_KIND) as usize, get(C::TREM_DEPTH) * self.fades[5].0);
            let step = synced(get(C::TREM_RATE), C::TREM_SYNC) / rate;
            let tune = Tune::new(300.0 * 30f32.powf(0.5 + 0.5 * slow(0, self.trem_phase)), 0.35, rate);
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.trem_phase += step;
                self.trem_phase -= self.trem_phase.floor();
                let w = sine(self.trem_phase);
                match kind {
                    0 => {
                        let (gl, gr) = pan(w * depth);
                        *a *= gl;
                        *b *= gr;
                    }
                    1 => {
                        let g = 1.0 - depth * (0.5 + 0.5 * w);
                        *a *= g;
                        *b *= g;
                    }
                    _ => {
                        *a = mix(*a, self.trem_filter[0].tick(*a, &tune).low, depth);
                        *b = mix(*b, self.trem_filter[1].tick(*b, &tune).low, depth);
                    }
                }
            }
        }

        let time = delay_time(v, ctx.tempo);
        let there = self.fades[6].step(on(C::DELAY));
        if !there {
            self.delay.iter_mut().for_each(Reach::rest);
        } else if let Some([one, two]) = both(&mut self.delay, delay_room(self.delay_time.max(time), rate)) {
            let kind = get(C::DELAY_KIND) as usize;
            // While longer lines are on their way, the time goes only as far as the old ones reach.
            let time = time.min((one.longest().min(two.longest()) - 16.0) / (rate * 1.002));
            let (back, m) = (get(C::DELAY_BACK) * if kind == 3 { 1.08 } else { 0.96 }, get(C::DELAY_MIX) * self.fades[6].0);
            let high = corner(900.0 * 18f32.powf(get(C::DELAY_TONE)), rate);
            let low = corner(if kind == 3 { 260.0 } else { 70.0 }, rate);
            let slide = glide(if kind == 0 { 0.05 } else { 0.18 }, rate);
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.delay_time += (time - self.delay_time) * slide;
                self.wow += 0.7 / rate;
                self.wow -= self.wow.floor();
                let sway = if kind == 1 || kind == 3 { 1.0 + 0.0011 * sine(self.wow) + 0.00025 * sine(self.wow * 9.0) } else { 1.0 };
                let d = self.delay_time * rate * sway;
                let (mut x, mut y) = (one.curve(d), two.curve(d));
                let t = &mut self.delay_tone;
                x = t[0].1.high(t[0].0.low(x, high), low);
                y = t[1].1.high(t[1].0.low(y, high), low);
                if kind != 0 {
                    (x, y) = (soft(x), soft(y));
                }
                match kind {
                    2 => {
                        one.push(0.5 * (*a + *b) + y * back);
                        two.push(x);
                    }
                    _ => {
                        one.push(*a + x * back);
                        two.push(*b + y * back);
                    }
                }
                *a += x * m * 1.2;
                *b += y * m * 1.2;
            }
        } else {
            self.fades[6].0 = 0.0;
        }

        if self.fades[7].step(on(C::REVERB)) {
            let m = get(C::REVERB_MIX) * self.fades[7].0;
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            for k in 0..n {
                a[k] = l[k] * m;
                b[k] = r[k] * m;
            }
            self.space.process(&mut a[..n], &mut b[..n], &room(v));
            let dry = 1.0 - 0.45 * m;
            for k in 0..n {
                l[k] = l[k] * dry + a[k] * 1.5;
                r[k] = r[k] * dry + b[k] * 1.5;
            }
        } else {
            self.space.rest();
        }

        let width = get(C::WIDTH);
        if width != 1.0 {
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                let (m, s) = (0.5 * (*a + *b), 0.5 * (*a - *b) * width);
                *a = m + s;
                *b = m - s;
            }
        }
        let _ = self.rng.bits();
    }
}

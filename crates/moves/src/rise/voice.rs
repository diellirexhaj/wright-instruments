//! One move, from its start over the landing to its last echo.

use super::{GAP, Move, P};
use crate::kit::hit::{Blow, Hit};
use crate::kit::swell::Swell;
use crate::kit::tap::Tap;
use crate::kit::time::{EVERY, Plan, beats, rush};
use crate::kit::{bow, dice, left, way};
use wright_core::{Ctx, SLICE, shape};
use wright_dsp::delay::Line;
use wright_dsp::osc::{pulse, saw, sine, slow};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, db, glide, mix, soft};

const OSCS: usize = 14;
/// Octaves of the stairs that never end.
const STAIRS: usize = 9;

const CHORDS: [&[f32]; 8] = [
    &[0.0],
    &[0.0, 7.02],
    &[0.0, 12.0, -12.0],
    &[0.0, 3.86, 7.02],
    &[0.0, 3.16, 7.02],
    &[0.0, 4.98, 9.96],
    &[0.0, 1.0, 2.0],
    &[0.0, 4.0, 7.0, 10.0],
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Off,
    Wait,
    Climb,
    /// Has arrived and waits for the hand.
    Top,
    Fall,
    Ring,
}

pub struct Voice {
    stage: Stage,
    pub key: u8,
    held: bool,
    pub lib: Option<usize>,
    /// Another key goes to the same line and brings the drums and the hit.
    pub only_tones: bool,
    pub number: u32,
    note: f32,
    vel: f32,
    start: f64,
    land: f64,
    /// The beat and the place from which the way is counted.
    base: (f64, f32),
    rate: f32,
    rng: Rng,
    /// Place on the climb and on the fall, 0 to 1.
    pub p: f32,
    pub u: f32,
    pub beats_left: f64,
    pub semis: f32,
    pub loud: f32,
    pub shock: f32,
    pub low: f32,
    pub tapped: f32,
    pub has_landed: bool,

    gain: f32,
    gate: f32,
    chop: f32,
    fade: f32,
    fading: f32,
    wob: f32,
    glide: f32,
    fresh: bool,
    phase: [f32; OSCS],
    other: [f32; OSCS],
    step: [f32; OSCS],
    drift: [f32; OSCS],
    clock: f32,
    stairs: f32,
    throat: [[Svf; 2]; 3],
    wind: [[Svf; 2]; 3],
    wander: [f32; 3],
    flutter: [f32; 2],
    spark: [f32; 2],
    turbine: f32,
    main: [[Svf; 2]; 2],
    jet: [Line; 2],
    jet_at: f32,
    taps: [Tap; 5],
    next_tap: usize,
    roll: f64,
    swell: Swell,
    swelling: bool,
    hit: Hit,
    sub: (f32, f32),
    sub_env: f32,
}

impl Voice {
    pub fn new(rate: f32) -> Self {
        let line = || Line::new((0.014 * rate) as usize);
        Self {
            stage: Stage::Off,
            key: 60,
            held: false,
            lib: None,
            only_tones: false,
            number: 0,
            note: 60.0,
            vel: 1.0,
            start: 0.0,
            land: 0.0,
            base: (0.0, 0.0),
            rate,
            rng: Rng::new(1),
            p: 0.0,
            u: 0.0,
            beats_left: 0.0,
            semis: 0.0,
            loud: 0.0,
            shock: 0.0,
            low: 0.0,
            tapped: 0.0,
            has_landed: false,
            gain: 0.0,
            gate: 0.0,
            chop: 1.0,
            fade: 1.0,
            fading: 0.0,
            wob: 0.0,
            glide: 0.0,
            fresh: true,
            phase: [0.0; OSCS],
            other: [0.0; OSCS],
            step: [0.0; OSCS],
            drift: [0.0; OSCS],
            clock: 0.0,
            stairs: 0.0,
            throat: Default::default(),
            wind: Default::default(),
            wander: [0.0; 3],
            flutter: [0.0; 2],
            spark: [0.0; 2],
            turbine: 0.0,
            main: Default::default(),
            jet: [line(), line()],
            jet_at: 0.0,
            taps: [Tap::default(); 5],
            next_tap: 0,
            roll: 0.0,
            swell: Swell::new(rate),
            swelling: false,
            hit: Hit::new(rate),
            sub: (0.0, 0.0),
            sub_env: 0.0,
        }
    }

    pub fn is_off(&self) -> bool {
        self.stage == Stage::Off
    }

    /// Sounds and is not on its way out.
    pub fn is_busy(&self) -> bool {
        self.stage != Stage::Off && self.fading == 0.0
    }

    pub fn is_held(&self, key: u8) -> bool {
        self.stage != Stage::Off && self.held && self.key == key
    }

    pub fn goes_to(&self, land: f64) -> bool {
        self.is_busy() && (self.land - land).abs() < 0.02 && !matches!(self.stage, Stage::Fall | Stage::Ring)
    }

    pub fn climb_beats(&self) -> f32 {
        (self.land - self.start) as f32
    }

    pub fn stage_number(&self) -> f32 {
        self.stage as usize as f32
    }

    /// The song has jumped, and the move goes along.
    pub fn shift(&mut self, by: f64) {
        self.start += by;
        self.land += by;
        self.base.0 += by;
    }

    pub fn fade_out(&mut self) {
        if self.stage != Stage::Off {
            self.fading = left(0.02, self.rate);
        }
    }

    pub fn start(&mut self, key: u8, note: f32, vel: f32, plan: Plan, lib: Option<usize>, only_tones: bool, number: u32) {
        self.stage = Stage::Wait;
        self.key = key;
        self.held = true;
        self.lib = lib;
        self.only_tones = only_tones;
        self.number = number;
        self.note = note;
        self.vel = vel;
        self.start = plan.start;
        self.land = plan.land;
        self.base = (plan.start, 0.0);
        self.rng = Rng::new(number.wrapping_mul(7919));
        (self.p, self.u, self.gain, self.gate) = (0.0, 0.0, 0.0, 1.0);
        (self.fade, self.fading) = (1.0, 0.0);
        (self.wob, self.chop, self.clock) = (0.0, 1.0, 0.0);
        self.fresh = true;
        self.step = [0.0; OSCS];
        for k in 0..OSCS {
            self.phase[k] = dice(number, k as u32);
            self.other[k] = dice(number, k as u32 + 40);
        }
        self.main = Default::default();
        self.throat = Default::default();
        self.wind = Default::default();
        self.wander = [0.5; 3];
        self.spark = [0.0; 2];
        self.jet.iter_mut().for_each(Line::clear);
        self.taps.iter_mut().for_each(|t| t.on = false);
        self.roll = 0.0;
        self.swelling = false;
        self.hit.stop();
        self.sub_env = 0.0;
        (self.shock, self.low, self.tapped, self.loud) = (0.0, 0.0, 0.0, 0.0);
    }

    pub fn let_go(&mut self, mv: &Move, ctx: &Ctx) {
        self.held = false;
        let before = matches!(self.stage, Stage::Wait | Stage::Climb | Stage::Top);
        match mv.pick(P::ENDS_LIKE) {
            1 if before => self.fading = left(0.12, self.rate),
            1 if self.stage == Stage::Fall => self.stage = Stage::Ring,
            2 if before => {
                // The next beat, or at once if nothing holds it to the song.
                let free = !ctx.playing || mv.pick(P::LANDS) == 0;
                self.base = (ctx.beat, self.p);
                self.land = if free { ctx.beat } else { ((ctx.beat + 0.08).floor() + 1.0).max(ctx.beat) };
                self.stage = Stage::Climb;
            }
            3 if before => {
                self.base = (ctx.beat, self.p);
                self.land = ctx.beat;
                self.stage = Stage::Climb;
            }
            _ => {}
        }
    }

    pub fn render(&mut self, l: &mut [f32], r: &mut [f32], mv: &Move, ctx: &Ctx, bar: f64, wheel: f32, bend: f32) {
        let n = l.len();
        let per = ctx.beats_per_sample();
        let long = beats(mv.pick(P::FALL), bar);
        let by_hand = mv.pick(P::ENDS_LIKE) == 3;
        let waits = matches!(mv.pick(P::ENDS_LIKE), 2 | 3);
        let mut at = 0;
        self.tapped *= 0.96;
        while at < n && self.stage != Stage::Off {
            let now = ctx.beat + at as f64 * per;
            let edge = match self.stage {
                Stage::Wait => self.start,
                Stage::Climb if by_hand && self.held => f64::MAX,
                Stage::Climb => self.land,
                Stage::Fall => self.land + long,
                _ => f64::MAX,
            };
            let until = (edge - now) / per;
            let k = if until > (n - at) as f64 { n - at } else { (until - 1e-6).ceil().max(0.0) as usize };
            if k == 0 {
                match self.stage {
                    Stage::Wait => {
                        self.stage = Stage::Climb;
                        self.base = (self.start, 0.0);
                    }
                    Stage::Climb if waits && self.held => self.stage = Stage::Top,
                    Stage::Climb => self.arrive(mv, long),
                    _ => self.stage = Stage::Ring,
                }
                continue;
            }
            let k = k.min(n - at);
            self.piece(&mut l[at..at + k], &mut r[at..at + k], mv, ctx, now, now + k as f64 * per, long, wheel, bend);
            at += k;
        }
    }

    fn arrive(&mut self, mv: &Move, fall: f64) {
        self.stage = if fall > 0.0 { Stage::Fall } else { Stage::Ring };
        self.p = 1.0;
        self.has_landed = true;
        if self.only_tones {
            return;
        }
        let pitch_class = self.note.rem_euclid(12.0);
        if mv.gain(P::HIT) > 0.0 {
            let follow = if mv.on(P::HIT_KEY) { self.note - 60.0 } else { 0.0 };
            self.hit.strike(Blow {
                kind: mv.pick(P::HIT_KIND),
                tune: mv[P::HIT_TUNE] + follow.clamp(-36.0, 36.0),
                note: 36.0 + pitch_class,
                long: mv[P::HIT_LEN],
                color: mv[P::HIT_COLOR],
                seed: self.number,
            });
            self.shock = 1.0;
        }
        if mv.gain(P::SUB) > 0.0 {
            self.sub = (0.0, 0.0);
            self.sub_env = 1.0;
            self.low = 1.0;
        }
    }

    fn piece(&mut self, l: &mut [f32], r: &mut [f32], mv: &Move, ctx: &Ctx, from: f64, to: f64, fall: f64, wheel: f32, bend: f32) {
        let n = l.len();
        let rate = self.rate;
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        // A move of the library brings its own level.
        let own = if self.lib.is_some() { db(mv[P::LEVEL]) } else { 1.0 };
        let touch = mix(1.0, self.vel.powf(1.4) * 1.3, mv[P::TOUCH]) * own;
        let seconds = 60.0 / ctx.tempo;
        self.beats_left = self.land - to;
        let gap = GAP[mv.pick(P::GAP_LEN).min(5)];
        let climbing = matches!(self.stage, Stage::Climb | Stage::Top);
        if climbing {
            self.p = if mv.pick(P::ENDS_LIKE) == 3 && self.held {
                wheel
            } else if self.stage == Stage::Top {
                1.0
            } else {
                let way = self.land - self.base.0;
                if way > 1e-9 { self.base.1 + (1.0 - self.base.1) * ((to - self.base.0) / way).clamp(0.0, 1.0) as f32 } else { 1.0 }
            };
        } else if self.stage == Stage::Fall {
            self.u = ((to - self.land) / fall.max(1e-6)).clamp(0.0, 1.0) as f32;
        }
        let q = bow(self.p, mv[P::BOW]);
        let down = bow(self.u, mv[P::FALL_BOW]);
        let quiet = self.stage == Stage::Ring || self.stage == Stage::Wait || (self.stage == Stage::Climb && self.beats_left < gap);

        if self.stage != Stage::Wait && !(quiet && self.gate < 1e-4) {
            self.sources(&mut a[..n], &mut b[..n], mv, ctx, q, down, bend);
            // Loudness of the way.
            let went = ((to - self.start) * seconds as f64) as f32;
            let whole = ((self.land - self.start) * seconds as f64) as f32;
            let rise = (went / (0.08 * whole).clamp(0.004, 0.25)).clamp(0.0, 1.0);
            let wanted = if self.stage == Stage::Fall || (self.stage == Stage::Ring && self.u > 0.0) {
                db(-mv[P::GROW].max(16.0) * down) * (1.0 - self.u).powf(0.6)
            } else {
                db(-mv[P::GROW] * (1.0 - q)) * rise
            };
            let step = (wanted - self.gain) / n as f32;
            // Where it is: left or right, narrow or wide.
            let climb = self.land - self.start;
            let part = if climb + fall > 1e-6 { ((to - self.start) / (climb + fall)).clamp(0.0, 1.0) as f32 } else { 0.5 };
            let (gl, gr) = wright_dsp::pan(mix(mv[P::PAN_FROM], mv[P::PAN_TO], part));
            let side = 1.0 - mv[P::WIDE] * (1.0 - if self.stage == Stage::Climb { q } else { 1.0 });
            let every = match mv.pick(P::CHOP) {
                0 => 0.0,
                1 => 1.0,
                2 => 0.5,
                3 => 1.0 / 3.0,
                4 => 0.25,
                5 => 1.0 / 6.0,
                6 => 0.125,
                _ => rush(mv.pick(P::ROLL_FROM), mv.pick(P::ROLL_TO), self.p as f64),
            };
            let deep = 1.0 - mv[P::CHOP_DEPTH];
            let (shut, chop) = (glide(0.0011, rate), glide(0.0016, rate));
            let open = if quiet { 0.0 } else { 1.0 };
            let per = (to - from) / n as f64;
            // Counted from the landing, so that the last beat is whole.
            let (mut place, pace) =
                if every > 0.0 { (((from - self.land) / every).rem_euclid(1.0) as f32, (per / every) as f32) } else { (0.0, 0.0) };
            let mut loud = 0f32;
            for k in 0..n {
                self.gain += step;
                self.gate += (open - self.gate) * shut;
                let mut g = self.gain * self.gate;
                if every > 0.0 {
                    self.chop += (if place < 0.55 { 1.0 } else { deep } - self.chop) * chop;
                    g *= self.chop;
                    place += pace;
                    if place >= 1.0 {
                        place -= 1.0;
                    }
                }
                let (m, s) = (0.5 * (a[k] + b[k]), 0.5 * (a[k] - b[k]) * side);
                a[k] = (m + s) * g * gl;
                b[k] = (m - s) * g * gr;
                loud = loud.max(a[k].abs()).max(b[k].abs());
            }
            self.loud += (loud - self.loud) * 0.2;
        } else {
            self.gate = if quiet { 0.0 } else { self.gate };
            a[..n].fill(0.0);
            b[..n].fill(0.0);
            self.loud *= 0.9;
        }
        if self.stage == Stage::Ring && self.gate < 1e-4 {
            self.gate = 0.0;
        }

        if !self.only_tones {
            let (mut c, mut d) = ([0f32; SLICE], [0f32; SLICE]);
            self.drums(&mut c[..n], &mut d[..n], mv, from, to, gap, q);
            self.backwards(&mut c[..n], &mut d[..n], mv, gap, seconds);
            // Both end with the climb.
            let g = if quiet && self.stage != Stage::Wait { self.gate } else { 1.0 };
            for k in 0..n {
                a[k] += c[k] * g;
                b[k] += d[k] * g;
            }
            if self.hit.on {
                self.hit.render(mv.gain(P::HIT) * 0.9, &mut a[..n], &mut b[..n]);
                self.shock *= (-(n as f32) / rate / 0.35).exp();
            }
            self.deep(&mut a[..n], &mut b[..n], mv, ctx);
        }

        for k in 0..n {
            if self.fading > 0.0 {
                self.fade *= self.fading;
            }
            let g = touch * self.fade;
            l[k] += a[k] * g;
            r[k] += b[k] * g;
        }
        let ended = self.stage == Stage::Ring && self.gate < 1e-4 && !self.hit.on && self.sub_env < 1e-4;
        if self.fade < 1e-3 || ended {
            self.stage = Stage::Off;
            self.hit.stop();
            self.loud = 0.0;
            self.shock = 0.0;
            self.low = 0.0;
        }
    }

    /// Tones and air through the filter, the jet and the dirt.
    fn sources(&mut self, a: &mut [f32], b: &mut [f32], mv: &Move, ctx: &Ctx, q: f32, down: f32, bend: f32) {
        let n = a.len();
        let rate = self.rate;
        let falls = self.stage == Stage::Fall || self.u > 0.0;
        // The curve of the pitch.
        let mut s = if falls { mix(mv[P::TO], mv[P::SINK], down) } else { mix(mv[P::FROM], mv[P::TO], q) };
        s = stepped(mv.pick(P::STEP), s);
        if self.fresh {
            self.glide = s;
        }
        self.glide += (s - self.glide) * if mv.pick(P::STEP) == 0 { 1.0 } else { glide(0.007, rate / n as f32) };
        let speed = if falls { way(mv[P::WOB_TO], mv[P::WOB_FROM], down) } else { way(mv[P::WOB_FROM], mv[P::WOB_TO], q) };
        self.wob = (self.wob + speed * n as f32 / rate).fract();
        self.semis = self.glide + mv[P::WOBBLE] * slow(mv.pick(P::WOB_KIND), self.wob);
        self.clock += n as f32 / rate;
        let key = ctx.tuning.at((self.note + self.semis + bend).clamp(0.0, 126.0));

        let tone = mv.gain(P::TONE);
        if tone > 0.0 {
            let (mut x, mut y) = ([0f32; SLICE], [0f32; SLICE]);
            if mv.pick(P::WAVE) == 4 {
                self.endless(&mut x[..n], &mut y[..n], ctx);
            } else {
                self.tones(&mut x[..n], &mut y[..n], mv, key, q);
            }
            for k in 0..n {
                a[k] += x[k] * tone;
                b[k] += y[k] * tone;
            }
        }
        let air = if self.only_tones { 0.0 } else { mv.gain(P::AIR) };
        if air > 0.0 {
            self.air(a, b, mv.pick(P::AIR_KIND), air, key, q);
        }
        self.fresh = false;

        let kind = mv.pick(P::FILTER);
        if kind > 0 {
            let cut = if falls { way(mv[P::CUT_TO], mv[P::CUT_END], down) } else { way(mv[P::CUT_FROM], mv[P::CUT_TO], q) };
            let peak = mv[P::PEAK];
            let tune = Tune::new(cut.min(rate * 0.42), 0.29 + 0.66 * peak, rate);
            let next =
                if kind == 4 { Tune::new((cut * 2.6).min(rate * 0.42), 0.5, rate) } else { Tune::new(cut.min(rate * 0.42), 0.29, rate) };
            let calm = 1.0 - 0.45 * peak;
            for (side, x) in [&mut *a, &mut *b].into_iter().enumerate() {
                let [first, second] = &mut self.main;
                for x in x.iter_mut() {
                    let o = first[side].tick(*x, &tune);
                    *x = match kind {
                        1 => second[side].tick(o.low, &next).low * calm,
                        2 => second[side].tick(o.high, &next).high * calm,
                        3 => o.band * (1.5 + 1.8 * peak),
                        _ => {
                            let w = o.low + o.high;
                            let p = second[side].tick(w, &next);
                            p.low + p.high
                        }
                    };
                }
            }
            self.main.iter_mut().flatten().for_each(Svf::settle);
        }

        let jet = mv[P::JET];
        if jet.abs() > 0.01 {
            // The sign says which way the comb goes.
            let t = if falls { 1.0 - down } else { q };
            let t = if jet < 0.0 { 1.0 - t } else { t };
            let to = way(0.0095, 0.00022, t) * rate;
            let step = if self.jet_at == 0.0 { 0.0 } else { (to - self.jet_at) / n as f32 };
            let mut at = to - step * n as f32;
            let (wet, back) = (jet.abs(), mv[P::JET_BACK] * 0.88);
            for k in 0..n {
                at += step;
                for ((x, line), off) in [&mut a[k], &mut b[k]].into_iter().zip(&mut self.jet).zip([1.0, 1.035]) {
                    let late = line.curve(at * off);
                    line.push(soft(*x + late * back));
                    *x = (*x + late * wet) / (1.0 + 0.6 * wet);
                }
            }
            self.jet_at = to;
        }

        let dirt = mv[P::DIRT] * if falls { 1.0 - 0.6 * down } else { 0.35 + 0.65 * q };
        if dirt > 0.005 {
            for x in a.iter_mut().chain(b.iter_mut()) {
                *x = shape(1, *x * 1.4, dirt);
            }
        }
    }

    fn tones(&mut self, a: &mut [f32], b: &mut [f32], mv: &Move, key: f32, q: f32) {
        let n = a.len();
        let rate = self.rate;
        let chord = CHORDS[mv.pick(P::CHORD).min(7)];
        let copies = mv[P::COPIES] as usize;
        let count = (chord.len() * copies).clamp(1, OSCS);
        let wave = mv.pick(P::WAVE);
        let level = 0.55 / (count as f32).powf(0.55);
        let (mut top, mut at, mut place_of, mut other) = ([0f32; SLICE], [0f32; SLICE], [0f32; SLICE], [0f32; SLICE]);
        let steps: [f32; SLICE] = std::array::from_fn(|k| (k as f32 + 1.0) / n as f32);
        for j in 0..count {
            let (note, copy) = (chord[j % chord.len()], j / chord.len());
            let place = if copies > 1 { 2.0 * copy as f32 / (copies - 1) as f32 - 1.0 } else { 0.0 };
            let mut cents = place * mv[P::SPREAD] + 3.0 * (dice(j as u32, 9) - 0.5);
            let mut loud = level;
            if wave == 3 {
                // Every insect has a will of its own.
                self.drift[j] += (self.rng.both() * 260.0 - self.drift[j]) * 0.022 * n as f32 / 32.0;
                cents += self.drift[j] * (1.0 + 0.4 * q);
                loud *= 1.0 + 0.55 * sine(self.clock * (15.0 + 2.3 * j as f32)) * sine(self.clock * (1.1 + 0.37 * j as f32));
            }
            let dt = (key * ((note * 100.0 + cents) / 1200.0).exp2() / rate).min(0.42);
            let from = if self.step[j] > 0.0 { self.step[j] } else { dt };
            self.step[j] = dt;
            let (gl, gr) = wright_dsp::pan(if j % 2 == 0 { place } else { -place } * 0.9);
            let (gl, gr) = (gl * loud, gr * loud);
            let mut p = self.phase[j];
            let mut o = self.other[j];
            let torn = (1.0 + 9.0 * q).min(0.42 / dt);
            // The average of a torn wave, which must not push the loudspeaker to one side.
            let w = std::f32::consts::TAU * torn;
            let middle = 1.0 / w - w.sin() / (w * w);
            // Phases first and the wave after them: like this the compiler can do several samples at once.
            for k in 0..n {
                at[k] = from + (dt - from) * steps[k];
                p = turn(p + at[k]);
                place_of[k] = p;
            }
            let (t, d) = (&place_of[..n], &at[..n]);
            let top = &mut top[..n];
            match wave {
                1 => {
                    let wide = 0.5 - 0.36 * q;
                    (0..n).for_each(|k| top[k] = pulse(t[k], d[k], wide));
                }
                2 => (0..n).for_each(|k| top[k] = sine(t[k]) + 0.22 * sine(2.0 * t[k]) + 0.10 * sine(3.0 * t[k])),
                5 => {
                    let (ratio, deep) = (std::f32::consts::SQRT_2 * if j % 2 == 0 { 1.0 } else { 2.51 }, 0.06 + 0.42 * q);
                    for k in 0..n {
                        o = turn(o + d[k] * ratio);
                        other[k] = o;
                    }
                    (0..n).for_each(|k| top[k] = 1.1 * sine(t[k] + deep * sine(other[k])));
                }
                // The slave restarts with its master, and its last wave is let out softly.
                7 => (0..n).for_each(|k| top[k] = 1.7 * ((1.0 - t[k]) * sine(t[k] * torn) - middle)),
                _ => (0..n).for_each(|k| top[k] = saw(t[k], d[k])),
            }
            self.phase[j] = p;
            self.other[j] = o;
            for k in 0..n {
                a[k] += top[k] * gl;
                b[k] += top[k] * gr;
            }
        }
        if wave == 6 {
            // A mouth that goes from oo over ah to ee.
            const OO: [f32; 3] = [340.0, 760.0, 2400.0];
            const AH: [f32; 3] = [760.0, 1220.0, 2700.0];
            const EE: [f32; 3] = [330.0, 2150.0, 2950.0];
            let at = |k: usize| if q < 0.6 { mix(OO[k], AH[k], q / 0.6) } else { mix(AH[k], EE[k], (q - 0.6) / 0.4) };
            let tunes = [0, 1, 2].map(|k| Tune::q(at(k), 5.0 + 2.5 * k as f32, rate));
            for (side, x) in [a, b].into_iter().enumerate() {
                for x in x.iter_mut() {
                    let (u, mut y) = (*x, 0.10 * *x);
                    for (k, loud) in [2.6, 2.1, 1.3].into_iter().enumerate() {
                        y += self.throat[k][side].tick(u, &tunes[k]).band * loud;
                    }
                    *x = y;
                }
            }
            self.throat.iter_mut().flatten().for_each(Svf::settle);
        }
    }

    /// Octaves that climb together: the highest fades out while a new one fades in below.
    fn endless(&mut self, a: &mut [f32], b: &mut [f32], ctx: &Ctx) {
        let n = a.len();
        let rate = self.rate;
        let now = (self.semis / 12.0).rem_euclid(1.0);
        if !self.fresh {
            if self.stairs - now > 0.5 {
                for j in (1..STAIRS).rev() {
                    (self.phase[j], self.step[j]) = (self.phase[j - 1], self.step[j - 1]);
                }
                self.step[0] = 0.0;
            } else if now - self.stairs > 0.5 {
                for j in 1..STAIRS {
                    (self.phase[j - 1], self.step[j - 1]) = (self.phase[j], self.step[j]);
                }
                self.step[STAIRS - 1] = 0.0;
            }
        }
        self.stairs = now;
        // The lowest one starts five octaves below a middle that only follows the key.
        let low = ctx.tuning.at((self.note.rem_euclid(12.0) + 12.0).clamp(0.0, 126.0));
        for j in 0..STAIRS {
            let place = j as f32 + now;
            let t = place / STAIRS as f32;
            let loud = 0.30 * (std::f32::consts::PI * t).sin().powi(2) / (1.0 + 0.16 * place);
            let dt = low * place.exp2() / rate;
            if dt > 0.4 {
                continue;
            }
            let from = if self.step[j] > 0.0 { self.step[j] } else { dt };
            self.step[j] = dt;
            let (gl, gr) = wright_dsp::pan(if j % 2 == 0 { 0.45 } else { -0.45 });
            let mut p = self.phase[j];
            let tops = if dt * 3.0 < 0.45 { 1.0 } else { 0.0 };
            let mut place = [0f32; SLICE];
            let bend = (dt - from) / n as f32;
            for (k, x) in place[..n].iter_mut().enumerate() {
                p = turn(p + from + bend * (k as f32 + 1.0));
                *x = p;
            }
            for x in &mut place[..n] {
                // Sine and its second and third partial, from one sine and one cosine.
                let (s, c) = (sine(*x), sine(*x + 0.25));
                *x = (s + tops * (0.68 * s * c + 0.17 * s * (4.0 * c * c - 1.0))) * loud;
            }
            for k in 0..n {
                a[k] += place[k] * gl;
                b[k] += place[k] * gr;
            }
            self.phase[j] = p;
        }
    }

    fn air(&mut self, a: &mut [f32], b: &mut [f32], kind: usize, level: f32, key: f32, q: f32) {
        let n = a.len();
        let rate = self.rate;
        let whole = (rate / 48_000.0).sqrt() * level;
        for w in &mut self.wander {
            *w += (self.rng.unit() - *w) * 0.03 * n as f32 / 32.0;
        }
        let tunes = match kind {
            1 => [0, 1, 2].map(|k| {
                let f = [420.0, 980.0, 2300.0][k] * (3.4 * (self.wander[k] - 0.5) + 0.8 * q).exp2();
                Tune::q(f, 3.2, rate)
            }),
            2 => [Tune::q(3300.0, 0.7, rate); 3],
            4 => [1.0, 2.0, 3.0].map(|k| Tune::q((key * k).min(rate * 0.4), 38.0, rate)),
            _ => [Tune::default(); 3],
        };
        let shiver = glide(0.006, rate);
        for k in 0..n {
            let (x, y) = (self.rng.both(), self.rng.both());
            let (x, y) = match kind {
                0 => (x * 0.62, y * 0.62),
                1 | 4 => {
                    let (mut u, mut v) = (0.0, 0.0);
                    for (j, t) in tunes.iter().enumerate() {
                        let loud = if kind == 1 { [1.9, 1.5, 0.8][j] } else { [6.4, 3.0, 1.7][j] };
                        u += self.wind[j][0].tick(x, t).band * loud;
                        v += self.wind[j][1].tick(y, t).band * loud;
                    }
                    (u, v)
                }
                2 => {
                    self.flutter[0] += (self.rng.unit() - self.flutter[0]) * shiver;
                    self.flutter[1] += (self.rng.unit() - self.flutter[1]) * shiver;
                    let g = self.flutter.map(|f| (0.55 + 5.0 * (f - 0.5)).max(0.05));
                    (self.wind[0][0].tick(x, &tunes[0]).high * g[0], self.wind[0][1].tick(y, &tunes[0]).high * g[1])
                }
                3 => {
                    let chance = way(240.0, 9000.0, q) / rate;
                    let fade = (-1.0 / (0.00032 * rate)).exp();
                    for s in &mut self.spark {
                        *s *= fade;
                        if self.rng.unit() < chance {
                            *s = 0.25 + 1.3 * self.rng.unit().powi(3);
                        }
                    }
                    (x * self.spark[0] * 1.2, y * self.spark[1] * 1.2)
                }
                _ => {
                    // Blades that pass a hole.
                    self.turbine += key * 0.25 / rate;
                    self.turbine = turn(self.turbine);
                    let blade = (0.5 + 0.5 * sine(self.turbine)).powi(3);
                    let hum = 0.22 * sine(4.0 * self.turbine);
                    ((x * (0.10 + 1.1 * blade) + hum) * 0.75, (y * (0.10 + 1.1 * blade) + hum) * 0.75)
                }
            };
            a[k] += x * whole;
            b[k] += y * whole;
        }
        self.wind.iter_mut().flatten().for_each(Svf::settle);
    }

    /// The roll. Its strokes are counted back from the landing, so that the last one is a whole step
    /// away from it.
    fn drums(&mut self, a: &mut [f32], b: &mut [f32], mv: &Move, from: f64, to: f64, gap: f64, q: f32) {
        let level = mv.gain(P::ROLL);
        let n = a.len();
        let ring = mv[P::ROLL_RING];
        if level > 0.0 && matches!(self.stage, Stage::Climb | Stage::Top) {
            let (first, last) = (mv.pick(P::ROLL_FROM), mv.pick(P::ROLL_TO));
            let per = (to - from) / n as f64;
            let mut place = None;
            let every;
            if mv.on(P::ROLL_EVEN) {
                every = way(EVERY[first.min(8)] as f32, EVERY[last.min(8)] as f32, self.p) as f64;
                if self.roll <= 0.0 {
                    place = Some(0);
                    self.roll += 1.0;
                }
                self.roll -= (to - from) / every;
            } else {
                every = rush(first, last, self.p as f64);
                let (x, y) = ((self.land - from) / every, (self.land - to) / every);
                // A stroke belongs to the first sample at or after its place.
                let k = (x + 1e-7).floor();
                if k > y + 1e-7 {
                    place = Some((((x - k) * every / per).max(0.0) as usize).min(n - 1));
                }
            }
            if let Some(wait) = place
                && (self.stage == Stage::Top || self.land - from > gap + 1e-6)
            {
                self.roll_stroke(mv, wait, level, q, every);
            }
        }
        for t in &mut self.taps {
            t.render(&mut self.rng, ring, self.rate, a, b);
        }
    }

    fn roll_stroke(&mut self, mv: &Move, wait: usize, level: f32, q: f32, every: f64) {
        let loud = db(-mv[P::GROW] * 0.75 * (1.0 - q)) * level * (0.9 + 0.2 * self.rng.unit());
        // Close strokes would pile up.
        let loud = loud * (every as f32 / 0.5).clamp(0.3, 1.0).powf(0.3);
        let semis = mv[P::ROLL_TUNE] + mv[P::ROLL_BEND] * q + if mv.pick(P::DRUM) == 7 { self.note.rem_euclid(12.0) } else { 0.0 };
        let pan = (self.rng.unit() - 0.5) * 0.5 * mv[P::WIDE];
        self.taps[self.next_tap].strike(mv.pick(P::DRUM), wait, loud, semis, mv[P::ROLL_RING], pan, self.rate);
        self.next_tap = (self.next_tap + 1) % self.taps.len();
        self.tapped = 1.0;
    }

    fn backwards(&mut self, a: &mut [f32], b: &mut [f32], mv: &Move, gap: f64, seconds: f32) {
        let level = mv.gain(P::BACK);
        if level == 0.0 || !matches!(self.stage, Stage::Climb | Stage::Top) {
            return;
        }
        let long = [0.5, 1.0, 2.0, 4.0, 8.0, f64::MAX][mv.pick(P::BACK_LEN).min(5)];
        let by_hand = mv.pick(P::ENDS_LIKE) == 3 && self.held;
        let until = if by_hand { (1.0 - self.p) as f64 * 8.0 } else { (self.beats_left - gap).max(0.0) };
        if until > long {
            return;
        }
        if !self.swelling {
            self.swelling = true;
            self.swell.aim(mv.pick(P::BACK_KIND), 60.0 + mv[P::BACK_TUNE], self.number);
        }
        self.swell.render(until as f32 * seconds, mv[P::BACK_SLOW], level, a, b);
    }

    fn deep(&mut self, a: &mut [f32], b: &mut [f32], mv: &Move, ctx: &Ctx) {
        if self.sub_env < 1e-4 {
            self.sub_env = 0.0;
            self.low = 0.0;
            return;
        }
        let level = mv.gain(P::SUB) * 0.85;
        let rate = self.rate;
        let end = if mv.on(P::SUB_KEY) {
            // The octave in which a big loudspeaker is at home.
            let f = ctx.tuning.at(24.0 + self.note.rem_euclid(12.0));
            if f < 34.0 { f * 2.0 } else { f }
        } else {
            mv[P::SUB_HZ]
        };
        let fall = 3.2 / (mv[P::SUB_TIME] * rate);
        let keep = left(mv[P::SUB_LEN], rate);
        let rise = 1.0 / (0.004 * rate);
        let heat = 1.0 + 3.0 * mv[P::SUB_HEAT];
        let high = mv[P::SUB_FROM] / 12.0;
        for k in 0..a.len() {
            let t = self.sub.1;
            self.sub.1 += 1.0;
            // The curve is flat only at its end, as a drum that calms down.
            let f = end * (high * (-t * fall).exp()).exp2();
            self.sub.0 += f / rate;
            self.sub.0 = turn(self.sub.0);
            self.sub_env *= keep;
            let x = soft(sine(self.sub.0) * self.sub_env * heat) / heat.powf(0.6) * (t * rise).min(1.0) * level;
            a[k] += x;
            b[k] += x;
        }
        self.low = self.sub_env;
    }
}

/// The nearest step of a ladder.
fn stepped(kind: usize, s: f32) -> f32 {
    const MAJOR: &[f32] = &[0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0];
    const MINOR: &[f32] = &[0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0, 12.0];
    const OPEN: &[f32] = &[0.0, 7.0, 12.0];
    let near = |all: &[f32]| {
        let octave = (s / 12.0).floor() * 12.0;
        let x = s - octave;
        octave + all.iter().copied().min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())).unwrap_or(0.0)
    };
    match kind {
        0 => s,
        1 => s.round(),
        2 => (s * 0.5).round() * 2.0,
        3 => near(MAJOR),
        4 => near(MINOR),
        _ => near(OPEN),
    }
}

/// The rest of a phase that is not below zero, without a call of a function.
#[inline]
fn turn(p: f32) -> f32 {
    p - (p as i32) as f32
}

//! Rotorwright: a cabinet with a turning horn and a turning drum, cut open. The way from every
//! mouth to every microphone is worked out, also over the walls, and from that come the pitch,
//! the swell and the colour.

pub mod before;
pub mod cabinets;
mod face;
mod sounds;
#[cfg(test)]
mod tests;

use crate::eq::{Band, HIGH_CUT, LOW_CUT};
use crate::fast::{Fast, Lanes};
use crate::kit::{Match, Pad, Ring, balance, fuse};
use crate::sat::styles::{self, STYLES};
use crate::shape::{Bender, Shape};
use before::{Glow, SCANS, Scanner, Shake, TREMS, Tremolo, Vibe};
use cabinets::{CABS, Cab};
use std::sync::Arc;
use wright_core::common::{BEATS, SYNC};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::dynamics::Split;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Later;
use wright_dsp::{Pole, Rng, corner, db, glide, mix};

pub const SPEEDS: &[&str] = &["Slow", "Stop", "Fast"];
pub const HANDS: &[&str] = &["Lever only", "Mod wheel", "Pedal switches"];
pub const MICS: &[&str] = &["Flat", "Stage", "Ribbon", "Old carbon"];
pub const AMPS: &[&str] =
    &["Clean", "Forty watts", "Forty hot watts", "Small valves", "Transistors", "Iron only", "Loud stack", "Fuzz box"];
/// The curves behind them.
const AMP_STYLES: [&str; 8] =
    ["Clean tube", "Warm tube", "Hot tube", "Small combo", "Mixing desk", "Output iron", "Loud stack", "Round fuzz"];

params! { P {
    "Speed" {
        SPEED = Def::pick("speed", "Speed", SPEEDS, 0),
        HAND = Def::pick("hand", "Switched by", HANDS, 1),
        H_SLOW = Def::num("h_slow", "Horn, slow", 10.0, 150.0, 48.0, Unit::None),
        H_FAST = Def::num("h_fast", "Horn, fast", 150.0, 700.0, 400.0, Unit::None),
        D_SLOW = Def::num("d_slow", "Drum, slow", 10.0, 150.0, 40.0, Unit::None),
        D_FAST = Def::num("d_fast", "Drum, fast", 150.0, 700.0, 342.0, Unit::None),
        H_UP = Def::secs("h_up", "Horn speeds up", 0.05, 10.0, 1.0),
        H_DOWN = Def::secs("h_down", "Horn slows down", 0.05, 10.0, 1.6),
        D_UP = Def::secs("d_up", "Drum speeds up", 0.05, 15.0, 4.5),
        D_DOWN = Def::secs("d_down", "Drum slows down", 0.05, 15.0, 5.5),
        BEAT = Def::switch("beat", "In beats", false),
        BEAT_SLOW = Def::pick("beat_slow", "Slow turn", SYNC, 3),
        BEAT_FAST = Def::pick("beat_fast", "Fast turn", SYNC, 9),
        D_BACK = Def::switch("d_back", "Drum the other way", true)
    }
    "Cabinet" {
        ROTOR = Def::switch("rotor", "Rotor", true),
        CAB = Def::pick("cab", "Cabinet", cabinets::NAMES, 0),
        CROSS = Def::num("cross", "Border", 0.4, 2.5, 1.0, Unit::Percent).curved(wright_core::Curve::Log),
        BALANCE = Def::both("balance", "Drum or horn", 0.0),
        DOPPLER = Def::num("doppler", "Pitch swing", 0.0, 2.0, 1.0, Unit::Percent),
        SWELL = Def::num("swell_", "Volume swing", 0.0, 2.0, 1.0, Unit::Percent),
        BEAM = Def::num("beam", "Colour swing", 0.0, 2.0, 1.0, Unit::Percent),
        WALLS = Def::num("walls", "Walls", 0.0, 2.0, 1.0, Unit::Percent),
        DOORS = Def::pct("doors", "Doors open", 0.6),
        CONE = Def::switch("cone", "Cones on the horn", true),
        MOTOR = Def::db("motor", "Motor and wind", -60.0, 0.0, -60.0)
    }
    "Microphones" {
        MIC = Def::pick("mic", "Microphones", MICS, 0),
        H1_A = Def::num("h1_a", "Horn left, angle", -180.0, 180.0, -50.0, Unit::Degrees),
        H1_D = Def::num("h1_d", "Horn left, distance", 0.3, 3.0, 0.75, Unit::None).curved(wright_core::Curve::Log),
        H2_A = Def::num("h2_a", "Horn right, angle", -180.0, 180.0, 50.0, Unit::Degrees),
        H2_D = Def::num("h2_d", "Horn right, distance", 0.3, 3.0, 0.75, Unit::None).curved(wright_core::Curve::Log),
        D1_A = Def::num("d1_a", "Drum left, angle", -180.0, 180.0, -35.0, Unit::Degrees),
        D1_D = Def::num("d1_d", "Drum left, distance", 0.3, 3.0, 0.7, Unit::None).curved(wright_core::Curve::Log),
        D2_A = Def::num("d2_a", "Drum right, angle", -180.0, 180.0, 35.0, Unit::Degrees),
        D2_D = Def::num("d2_d", "Drum right, distance", 0.3, 3.0, 0.7, Unit::None).curved(wright_core::Curve::Log),
        SPREAD = Def::num("spread", "Width", 0.0, 1.5, 1.0, Unit::Percent),
        ROOM = Def::pct("room", "Room", 0.12),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.3)
    }
    "Amplifier" {
        IN = Def::db("in", "Input", -24.0, 24.0, 0.0),
        AMP = Def::pick("amp", "Amplifier", AMPS, 1),
        PUSH = Def::db("push", "Drive", 0.0, 40.0, 4.0),
        AMP_TONE = Def::both("amp_tone", "Amplifier tone", 0.0),
        BACK = Def::pct("amp_back", "Drive follows level", 0.0)
    }
    "Vibrato" {
        SCAN = Def::pick("scan", "Scanner", SCANS, 0),
        SCAN_RATE = Def::hz("scan_rate", "Scanner speed", 2.0, 12.0, 6.9),
        VIBE = Def::switch("vibe", "Lamp phaser", false),
        V_RATE = Def::hz("v_rate", "Lamp speed", 0.1, 12.0, 1.4),
        V_SYNC = Def::pick("v_sync", "Lamp in beats", SYNC, 0),
        V_DEPTH = Def::pct("v_depth", "Lamp depth", 0.75),
        V_ONLY = Def::switch("v_only", "Vibrato only", false),
        V_BACK = Def::pct("v_back", "Lamp feedback", 0.0),
        V_APART = Def::pct("v_apart", "Lamp left to right", 0.0),
        TREM = Def::pick("tremolo", "Tremolo", TREMS, 0),
        T_RATE = Def::hz("t_rate", "Tremolo speed", 0.2, 20.0, 5.2),
        T_SYNC = Def::pick("t_sync", "Tremolo in beats", SYNC, 0),
        T_DEPTH = Def::pct("t_depth", "Tremolo depth", 0.6)
    }
    "Output" {
        SIDES = Def::pct("sides", "Sides of the input", 0.0),
        LOW = Def::hz("low", "Low cut", 20.0, 1000.0, 20.0),
        HIGH = Def::hz("high", "High cut", 1000.0, 20_000.0, 20_000.0),
        MIX = Def::pct("mix", "Mix", 1.0),
        LEVEL = Def::db("level", "Level", -24.0, 12.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Rotorwright",
    id: "rotorwright",
    tagline: "A turning horn and a turning drum, cut open",
    family: Family::Effect,
    size: (1120.0, 640.0),
    theme: Theme::new(0x2a1710, 0x3a2116, 0xf3e3c3, 0xe0a94a)
        .second(0xd8583a)
        .dim(0xb39474)
        .line(0x5b3a26)
        .glass(0x160c08)
        .knob(Knob::Wood, 0x5a3320)
        .surface(Surface::Flat)
        .faces(Face::Serif, Face::Serif)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Rotor::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// Metres in a second.
const SOUND: f32 = 343.0;
/// Straight, and over the left, right, back and front wall.
const WAYS: usize = 5;
/// Samples that a way needs at least, for reading between samples.
const LEAST: f32 = 6.0;

/// One way from a turning mouth to a microphone.
#[derive(Clone, Copy, Debug, Default)]
struct Way {
    late: f32,
    gain: f32,
    c: f32,
    low: f32,
}

/// Something that turns with a weight.
#[derive(Clone, Copy, Debug, Default)]
struct Wheel {
    /// Turns, 0 to 1, and turns per second.
    place: f32,
    speed: f32,
}

impl Wheel {
    /// `up` and `down`: seconds until most of the way to the new speed is done.
    fn step(&mut self, goal: f32, up: f32, down: f32, now: f32) {
        let time = if goal.abs() > self.speed.abs() { up } else { down };
        // A motor on a belt: steady at first, then it creeps to its speed.
        let far = goal - self.speed;
        let most = 1.25 * (now / time.max(0.01)) * 7.0f32.max(goal.abs());
        self.speed += (far * (now * 3.2 / time.max(0.01)).min(1.0)).clamp(-most, most);
        self.place = (self.place + self.speed * now).rem_euclid(1.0);
    }
}

/// The mouths of one rotor and all ways from it.
struct Mouth {
    ring: Ring,
    ways: [[Way; WAYS]; 2],
    begun: bool,
}

/// What decides how a mouth sounds from a direction.
struct Throw {
    arm: f32,
    doppler: f32,
    swell: f32,
    beam: f32,
    /// Lowest and highest end of the treble, from behind and from the front.
    dark: f32,
    bright: f32,
    blades: f32,
    walls: f32,
    doors: f32,
    half: (f32, f32),
}

impl Mouth {
    fn new(rate: f32) -> Self {
        Self { ring: Ring::new((0.06 * rate) as usize), ways: Default::default(), begun: false }
    }

    /// Adds what both microphones hear. `mics`: angle in turns from the front and distance.
    fn run(&mut self, x: &[f32], place: f32, t: &Throw, mics: [(f32, f32); 2], base: f32, out: &mut [[f32; SLICE]; 2], rate: f32) {
        let n = x.len();
        self.ring.push(x);
        let (s, c) = (place * std::f32::consts::TAU).sin_cos();
        // x to the right, y to the front.
        let mouth = (s * t.arm, c * t.arm);
        for (ear, (turn, far)) in mics.into_iter().enumerate() {
            let (ms, mc) = (turn * std::f32::consts::TAU).sin_cos();
            let mic = (ms * far, mc * far);
            for way in 0..WAYS {
                // Over a wall the microphone seems to stand behind it.
                let (to, share) = match way {
                    0 => (mic, 1.0 - 0.25 * (1.0 - t.doors)),
                    1 => ((-2.0 * t.half.0 - mic.0, mic.1), 0.42),
                    2 => ((2.0 * t.half.0 - mic.0, mic.1), 0.42),
                    3 => ((mic.0, -2.0 * t.half.1 - mic.1), 0.36),
                    _ => ((mic.0, 2.0 * t.half.1 - mic.1), 0.42 * (1.0 - t.doors)),
                };
                // A microphone that stands beyond a wall hears nothing over it.
                let inside = match way {
                    0 => 1.0,
                    1 => t.half.0 + mic.0,
                    2 => t.half.0 - mic.0,
                    3 => t.half.1 + mic.1,
                    _ => t.half.1 - mic.1,
                };
                let share = if way == 0 { share } else { share * t.walls * (0.6 + 4.0 * inside).clamp(0.0, 1.0) };
                let (dx, dy) = (to.0 - mouth.0, to.1 - mouth.1);
                let real = dx.hypot(dy).max(0.05);
                let rest = to.0.hypot(to.1).max(0.05);
                // How much the mouth looks at it: 1 straight, 0 away.
                let look = if t.blades > 1.5 {
                    0.5 + 0.5 * (t.blades * (place - turn) * std::f32::consts::TAU).cos()
                } else {
                    0.5 + 0.5 * (dx * s + dy * c) / real
                };
                let near = (rest / real).powf(1.0f32.min(t.swell));
                let gain = share * (far / rest).min(1.0) * near * (1.0 - (0.62 * t.swell * (1.0 - look)).min(0.98));
                let high = t.dark
                    * (t.bright / t.dark).powf(mix(0.72, look, t.beam.min(1.0)))
                    * (1.0 - 0.5 * (t.beam - 1.0).max(0.0) * (1.0 - look));
                let high = if way == 0 { high * (0.55 + 0.45 * t.doors) } else { high * 0.8 };
                let late = ((rest + (real - rest) * t.doppler - base).max(0.0) / SOUND * rate + LEAST).min(0.055 * rate);
                let w = &mut self.ways[ear][way];
                let goal = Way { late, gain, c: corner(high.clamp(80.0, 0.45 * rate), rate), low: w.low };
                if !self.begun {
                    *w = Way { low: 0.0, ..goal };
                }
                if gain < 1e-4 && w.gain < 1e-4 {
                    *w = goal;
                    continue;
                }
                // Microphones that are moved must not tear the sound.
                let next = w.late + (goal.late - w.late).clamp(-0.3 * n as f32, 0.3 * n as f32);
                let mut y = [0f32; SLICE];
                self.ring.bend(w.late + n as f32, next + n as f32, &mut y[..n]);
                let (step_g, step_c) = ((goal.gain - w.gain) / n as f32, (goal.c - w.c) / n as f32);
                for (o, y) in out[ear][..n].iter_mut().zip(&y) {
                    w.gain += step_g;
                    w.c += step_c;
                    w.low += (y - w.low) * w.c;
                    *o += w.low * w.gain;
                }
                w.late = next;
                w.low = if w.low.abs() < 1e-18 { 0.0 } else { w.low };
            }
        }
        self.begun = true;
    }
}

struct Rotor {
    rate: f32,
    scanner: Scanner,
    vibe: Vibe,
    tremolo: Tremolo,
    fast: Fast,
    bend: [Bender; 2],
    shape: Later<Arc<Shape>>,
    /// The shape that `bend` was settled for.
    bent: usize,
    amp: usize,
    amp_swap: f32,
    amp_eq: [Band; 5],
    calm: [Pole; 2],
    sag: [f32; 2],
    push: f32,
    level: f32,
    even: Match,
    split: Split,
    wheels: [Wheel; 2],
    mouths: [Mouth; 2],
    horn_eq: [Band; 3],
    drum_eq: [Band; 3],
    mic_eq: [Band; 3],
    gains: (f32, f32),
    on: f32,
    space: Box<Space>,
    room: f32,
    dry: Pad,
    ends: [Band; 2],
    wheel: f32,
    lever: usize,
    flipped: bool,
    pedal: bool,
    fast_now: f32,
    out: (f32, f32),
    rng: Rng,
    wind: [Pole; 3],
    seen: [f32; 3],
}

impl Rotor {
    fn new(rate: f32) -> Self {
        let fast = Fast::new();
        let late = fast.late();
        Self {
            rate,
            scanner: Scanner::new(rate),
            vibe: Vibe::new(),
            tremolo: Tremolo::default(),
            fast,
            bend: Default::default(),
            shape: styles::shape(),
            bent: usize::MAX,
            amp: usize::MAX,
            amp_swap: 1.0,
            amp_eq: Default::default(),
            calm: Default::default(),
            sag: [0.0; 2],
            push: 1.0,
            level: 0.0,
            even: Match::default(),
            split: Split::new(800.0, rate),
            wheels: Default::default(),
            mouths: [Mouth::new(rate), Mouth::new(rate)],
            horn_eq: Default::default(),
            drum_eq: Default::default(),
            mic_eq: Default::default(),
            gains: (1.0, 1.0),
            on: -1.0,
            space: Box::new(Space::new(rate)),
            room: 0.0,
            dry: Pad::new(late),
            ends: Default::default(),
            wheel: -1.0,
            lever: 0,
            flipped: false,
            pedal: false,
            fast_now: 0.0,
            out: (1.0, 0.0),
            rng: Rng::new(77),
            wind: Default::default(),
            seen: [0.0; 3],
        }
    }

    /// Turns per second of a time in beats.
    fn turns(sync: usize, tempo: f32) -> f32 {
        tempo / 60.0 / BEATS[sync.min(12)].max(0.05)
    }

    /// Place in a beat setting while the song runs, `None` if it runs free.
    fn fixed(sync: usize, ctx: &Ctx) -> Option<f32> {
        (sync > 0 && ctx.playing).then(|| (ctx.beat / BEATS[sync.min(12)] as f64).rem_euclid(1.0) as f32)
    }

    fn amplify(&mut self, v: &Values, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let rate = self.rate;
        let now = n as f32 / rate;
        let wanted = v.pick(P::AMP).min(AMPS.len() - 1);
        if self.amp == usize::MAX {
            self.amp = wanted;
        }
        let was = self.amp_swap;
        let new = self.amp != wanted;
        if new {
            self.amp_swap = (was - now / 0.006).max(0.0);
            if self.amp_swap == 0.0 {
                self.amp = wanted;
            }
        }
        let which = STYLES.iter().position(|s| s.name == AMP_STYLES[self.amp]).unwrap_or(0);
        self.shape.need(which + 1);
        let Some(shape) = self.shape.peek().filter(|_| self.shape.size() == which + 1) else {
            // The curve of a new amplifier needs a moment.
            self.amp_swap = 0.0;
            l.fill(0.0);
            r.fill(0.0);
            return;
        };
        if !new {
            self.amp_swap = (was + now / 0.006).min(1.0);
        }
        let s = &STYLES[which];
        if self.bent != which {
            // Otherwise the first step is measured from the area of another curve, or of none.
            self.bent = which;
            self.bend.iter_mut().for_each(|b| b.settle(shape));
        }
        let energy = |a: &[f32], b: &[f32]| a.iter().chain(b).map(|x| x * x).sum::<f32>() / n as f32;
        let before = energy(l, r);
        let peak = l.iter().chain(r.iter()).fold(0f32, |a, x| a.max(x.abs()));
        self.level += (peak - self.level) * if peak > self.level { glide(0.004, rate / n as f32) } else { glide(0.15, rate / n as f32) };
        if s.low > 0.0 {
            self.amp_eq[0].tune(LOW_CUT, s.low * 0.5, 0.0, 0.7, rate);
            self.amp_eq[0].run(l, r);
        }
        if s.before.1 != 0.0 {
            self.amp_eq[1].tune(1, s.before.0, s.before.1, s.before.2, rate);
            self.amp_eq[1].run(l, r);
        }
        let from = self.push;
        let follow = 24.0 * v[P::BACK] * ((wright_dsp::to_db(self.level.max(1e-4)) + 30.0) / 30.0).clamp(-0.5, 1.0);
        self.push = db(s.push * 0.6 + v[P::PUSH] + follow);
        let mut lanes: [Lanes; SLICE] = [[0.0; 4]; SLICE];
        for i in 0..n {
            let g = mix(from, self.push, i as f32 / n as f32);
            lanes[i] = [l[i] * g, r[i] * g, 0.0, 0.0];
        }
        let clock = if rate > 120_000.0 {
            0
        } else if rate > 60_000.0 {
            1
        } else {
            2
        };
        let high = rate * (1 << clock) as f32;
        let (quick, slow, deep) = (glide(0.002, high), glide(0.07, high), 0.45 * s.sag);
        let (bend, sag) = (&mut self.bend, &mut self.sag);
        self.fast.process(&mut lanes[..n], clock, |top| {
            for lane in top {
                for ear in 0..2 {
                    let u = lane[ear];
                    let far = u.abs().min(3.0);
                    sag[ear] += (far - sag[ear]) * if far > sag[ear] { quick } else { slow };
                    lane[ear] = bend[ear].tick(shape, (u + deep * sag[ear]) as f64) as f32;
                }
            }
        });
        let c = corner(10.0, rate);
        for i in 0..n {
            l[i] = self.calm[0].high(lanes[i][0], c);
            r[i] = self.calm[1].high(lanes[i][1], c);
        }
        if s.after.1 != 0.0 {
            self.amp_eq[2].tune(1, s.after.0, s.after.1, s.after.2, rate);
            self.amp_eq[2].run(l, r);
        }
        if s.high > 0.0 {
            self.amp_eq[3].tune(HIGH_CUT, (s.high * 1.5).min(rate * 0.45), 0.0, 0.7, rate);
            self.amp_eq[3].run(l, r);
        }
        let tone = v[P::AMP_TONE];
        if tone.abs() > 0.01 {
            self.amp_eq[4].tune(3, 900.0, 18.0 * tone, 0.5, rate);
            self.amp_eq[4].run(l, r);
        }
        let after = energy(l, r);
        let (a, b) = self.even.step(before, after, 1.0 / self.push, n, rate);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let g = mix(a, b, t) * mix(was, self.amp_swap, t);
            l[i] *= g;
            r[i] *= g;
        }
    }

    /// Both rotors and their microphones. `l` and `r` become what the microphones hear.
    fn turn(&mut self, v: &Values, cab: &Cab, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let rate = self.rate;
        let per = rate / n as f32;
        let mut horn = [0f32; SLICE];
        let mut drum = [0f32; SLICE];
        if cab.horn {
            self.split.tune(cab.cross * v[P::CROSS], rate);
            for i in 0..n {
                (drum[i], horn[i]) = self.split.tick(0.5 * (l[i] + r[i]));
            }
        } else {
            for i in 0..n {
                drum[i] = 0.5 * (l[i] + r[i]);
            }
        }
        let motor = v[P::MOTOR];
        if motor > -59.5 {
            // Wind at the mouths grows with the speed, the belt hums.
            let turns = self.wheels[0].speed.abs() / 6.7;
            let (g, h) = (db(motor) * 0.10 * turns * turns.min(1.4), db(motor) * 0.05 * (0.3 + 0.7 * turns.min(1.0)));
            let (a, b, c) = (corner(2600.0, rate), corner(500.0, rate), corner(110.0, rate));
            for i in 0..n {
                let x = self.rng.both();
                horn[i] += g * (self.wind[0].low(x, a) - self.wind[1].low(x, b)) * 2.0;
                drum[i] += h * self.wind[2].low(x, c) * 9.0;
            }
        }
        let mut idle = [0f32; SLICE];
        for (k, (f, g, q)) in cab.voice.into_iter().enumerate() {
            self.horn_eq[k].tune(1, f, g, q, rate);
            self.horn_eq[k].run(&mut horn[..n], &mut idle[..n]);
        }
        self.horn_eq[2].tune(HIGH_CUT, cab.top.min(0.45 * rate), 0.0, 0.8, rate);
        self.horn_eq[2].run(&mut horn[..n], &mut idle[..n]);
        self.drum_eq[0].tune(1, cab.belly.0, cab.belly.1, cab.belly.2, rate);
        self.drum_eq[0].run(&mut drum[..n], &mut idle[..n]);
        self.drum_eq[1].tune(HIGH_CUT, cab.end, 0.0, 0.7, rate);
        self.drum_eq[1].run(&mut drum[..n], &mut idle[..n]);
        self.drum_eq[2].tune(LOW_CUT, cab.low, 0.0, 0.8, rate);
        self.drum_eq[2].run(&mut drum[..n], &mut idle[..n]);
        let b = v[P::BALANCE];
        let from = self.gains;
        self.gains = (
            db(cab.balance + 9.0 * b.min(0.0) * 2.0 + 3.0 * b.max(0.0)) * 0.94,
            db(-18.0 * b.max(0.0) - 3.0 * b.min(0.0) + cab.louder) * 0.94,
        );
        for i in 0..n {
            let t = i as f32 / n as f32;
            horn[i] *= mix(from.0, self.gains.0, t);
            drum[i] *= mix(from.1, self.gains.1, t);
        }
        let turns = |a: P, d: P| (v[a] / 360.0, v[d]);
        let mics = [[turns(P::H1_A, P::H1_D), turns(P::H2_A, P::H2_D)], [turns(P::D1_A, P::D1_D), turns(P::D2_A, P::D2_D)]];
        // The nearest microphone hears it at once.
        let near = mics.iter().flatten().fold(9f32, |a, m| a.min(m.1));
        let cone = v.on(P::CONE);
        let throw = |arm: f32, dark: f32, bright: f32, beam: f32, swell: f32| Throw {
            arm,
            doppler: v[P::DOPPLER],
            swell: v[P::SWELL] * swell,
            beam: v[P::BEAM] * beam,
            dark,
            bright,
            blades: cab.blades,
            walls: v[P::WALLS] * cab.walls,
            doors: v[P::DOORS],
            half: cab.half,
        };
        let horns = if cone {
            throw(cab.arm.0, 1500.0, 13_000.0, cab.beam, 0.85 * cab.beam)
        } else {
            throw(cab.arm.0, 750.0, 19_000.0, 1.3 * cab.beam, 1.2 * cab.beam)
        };
        // Long waves go round the drum: it moves the volume more than the pitch or the colour.
        let drums = if cab.horn {
            throw(cab.arm.1, 420.0, 4200.0, 0.8 * cab.beam, 0.95)
        } else {
            throw(cab.arm.1, 700.0, 9000.0, cab.beam, cab.beam)
        };
        let mut heard = [[0f32; SLICE]; 2];
        let base = (near - 0.35).max(0.0);
        if cab.horn {
            self.mouths[0].run(&horn[..n], self.wheels[0].place, &horns, mics[0], base, &mut heard, rate);
        }
        self.mouths[1].run(&drum[..n], self.wheels[1].place, &drums, mics[1], base, &mut heard, rate);
        let [a, b] = &mut heard;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        // Close to a microphone the bass grows.
        let bass = (20.0 * (0.55 - near)).clamp(0.0, 4.5);
        let set: [(usize, f32, f32, f32); 3] = match v.pick(P::MIC) {
            1 => [(LOW_CUT, 90.0, 0.0, 0.7), (1, 5200.0, 5.0, 0.9), (HIGH_CUT, 14_000.0, 0.0, 0.7)],
            2 => [(2, 160.0, 2.5 + bass, 0.7), (3, 6000.0, -5.0, 0.7), (HIGH_CUT, 13_000.0, 0.0, 0.7)],
            3 => [(LOW_CUT, 260.0, 0.0, 0.9), (1, 2100.0, 6.0, 1.1), (HIGH_CUT, 4300.0, 0.0, 1.0)],
            _ => [(2, 160.0, bass, 0.7), (0, 100.0, 0.0, 0.7), (0, 100.0, 0.0, 0.7)],
        };
        for (e, (kind, f, g, q)) in self.mic_eq.iter_mut().zip(set) {
            e.tune(kind, f.min(0.45 * rate), g, q, rate);
            e.run(a, b);
        }
        // The room around the cabinet.
        let wet = v[P::ROOM];
        let was = self.room;
        self.room += (wet - was) * glide(0.02, per);
        if self.room > 1e-4 {
            let size = v[P::ROOM_SIZE];
            let room = Room {
                size: 0.18 + 1.3 * size,
                decay: 0.35 + 3.2 * size * size,
                predelay: 0.004 + 0.02 * size,
                damp: 5200.0,
                low: 140.0,
                diffusion: 0.8,
                motion: 0.15,
                early: 0.6 - 0.4 * size,
                width: 1.0,
                freeze: false,
            };
            let mut x = [[0f32; SLICE]; 2];
            x[0][..n].copy_from_slice(a);
            x[1][..n].copy_from_slice(b);
            let [p, q] = &mut x;
            self.space.process(&mut p[..n], &mut q[..n], &room);
            for i in 0..n {
                let g = 1.3 * mix(was, self.room, i as f32 / n as f32);
                a[i] += p[i] * g;
                b[i] += q[i] * g;
            }
        } else {
            self.space.rest();
        }
        let wide = v[P::SPREAD];
        for i in 0..n {
            let (m, d) = (0.5 * (a[i] + b[i]), 0.5 * (a[i] - b[i]) * wide);
            l[i] = m + d;
            r[i] = m - d;
        }
    }
}

impl Engine for Rotor {
    fn latency(&self) -> usize {
        self.dry.late
    }

    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::Panic => {
                self.mouths.iter_mut().for_each(|m| m.ring.clear());
                self.space.clear();
            }
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 64, value, .. } => {
                let down = value > 0.5;
                if down && !self.pedal {
                    self.flipped = !self.flipped;
                }
                self.pedal = down;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let now = n as f32 / rate;
        let mut dry = [[0f32; SLICE]; 2];
        dry[0][..n].copy_from_slice(io.l);
        dry[1][..n].copy_from_slice(io.r);
        {
            let [a, b] = &mut dry;
            self.dry.run(&mut a[..n], &mut b[..n]);
        }
        let gain = db(v[P::IN]);
        io.l.iter_mut().chain(io.r.iter_mut()).for_each(|x| *x *= gain);

        // How fast: the lever, the wheel or the pedal.
        let lever = v.pick(P::SPEED);
        if lever != self.lever {
            // Whoever moved last decides.
            self.lever = lever;
            self.wheel = -1.0;
            self.flipped = false;
        }
        let state = match v.pick(P::HAND) {
            1 if self.wheel >= 0.0 => {
                if self.wheel > 0.62 {
                    2
                } else if self.wheel > 0.30 {
                    1
                } else {
                    0
                }
            }
            2 if self.flipped => 2 - lever.min(2),
            _ => lever.min(2),
        };
        let beat = v.on(P::BEAT);
        let goal = |slow: P, fast: P| match state {
            1 => 0.0,
            0 => {
                if beat && v.pick(P::BEAT_SLOW) > 0 {
                    Self::turns(v.pick(P::BEAT_SLOW), ctx.tempo)
                } else {
                    v[slow] / 60.0
                }
            }
            _ => {
                if beat && v.pick(P::BEAT_FAST) > 0 {
                    Self::turns(v.pick(P::BEAT_FAST), ctx.tempo)
                } else {
                    v[fast] / 60.0
                }
            }
        };
        let (horn, drum) = (goal(P::H_SLOW, P::H_FAST), goal(P::D_SLOW, P::D_FAST));
        if self.on < 0.0 {
            // It already runs when the song begins.
            self.wheels[0].speed = horn;
            self.wheels[1].speed = drum;
        }
        self.fast_now += (state as f32 - self.fast_now) * glide(0.05, rate / n as f32);
        self.wheels[0].step(horn, v[P::H_UP], v[P::H_DOWN], now);
        let mut lower = Wheel { place: self.wheels[1].place, speed: self.wheels[1].speed.abs() };
        let from = lower.place;
        lower.step(drum, v[P::D_UP], v[P::D_DOWN], now);
        if v.on(P::D_BACK) {
            lower.place = (from - lower.speed * now).rem_euclid(1.0);
        }
        self.wheels[1] = lower;

        self.scanner.run(v.pick(P::SCAN), v[P::SCAN_RATE], io.l, io.r, rate);
        let sync = v.pick(P::V_SYNC);
        let glow = Glow {
            on: v.on(P::VIBE),
            turns: if sync > 0 { Self::turns(sync, ctx.tempo) } else { v[P::V_RATE] },
            fixed: Self::fixed(sync, ctx),
            depth: v[P::V_DEPTH],
            vibrato: v.on(P::V_ONLY),
            back: v[P::V_BACK],
            apart: v[P::V_APART],
        };
        self.seen[0] = self.vibe.run(&glow, io.l, io.r, rate);
        self.amplify(v, io.l, io.r);
        let sync = v.pick(P::T_SYNC);
        let shake = Shake {
            kind: v.pick(P::TREM),
            turns: if sync > 0 { Self::turns(sync, ctx.tempo) } else { v[P::T_RATE] },
            fixed: Self::fixed(sync, ctx),
            depth: v[P::T_DEPTH],
        };
        self.seen[1] = self.tremolo.run(&shake, io.l, io.r, rate);

        let goal = if v.on(P::ROTOR) { 1.0 } else { 0.0 };
        if self.on < 0.0 {
            self.on = goal;
        }
        let was = self.on;
        self.on += (goal - was).clamp(-now / 0.03, now / 0.03);
        if was > 0.0 || self.on > 0.0 {
            let mut past = [[0f32; SLICE]; 2];
            past[0][..n].copy_from_slice(io.l);
            past[1][..n].copy_from_slice(io.r);
            self.turn(v, &CABS[v.pick(P::CAB).min(CABS.len() - 1)], io.l, io.r);
            let sides = v[P::SIDES];
            for i in 0..n {
                let t = mix(was, self.on, i as f32 / n as f32);
                let d = 0.5 * (past[0][i] - past[1][i]) * sides;
                io.l[i] = mix(past[0][i], io.l[i] + d, t);
                io.r[i] = mix(past[1][i], io.r[i] - d, t);
            }
        }
        let (l, r) = (&mut *io.l, &mut *io.r);
        if v[P::LOW] > 21.0 {
            self.ends[0].tune(LOW_CUT, v[P::LOW], 0.0, 0.7, rate);
            self.ends[0].run(l, r);
        }
        if v[P::HIGH] < 19_500.0 {
            self.ends[1].tune(HIGH_CUT, v[P::HIGH].min(0.45 * rate), 0.0, 0.7, rate);
            self.ends[1].run(l, r);
        }
        let (straight, wet) = balance(v[P::MIX]);
        let from = self.out;
        self.out = (db(v[P::LEVEL]) * wet, db(v[P::LEVEL]) * straight);
        let mut top = [0f32; 2];
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (g, h) = (mix(from.0, self.out.0, t), mix(from.1, self.out.1, t));
            l[i] = fuse(l[i] * g + dry[0][i] * h);
            r[i] = fuse(r[i] * g + dry[1][i] * h);
            top = [top[0].max(l[i].abs()), top[1].max(r[i].abs())];
        }
        self.seen[2] = self.seen[2].max(top[0].max(top[1])) * (1.0 - glide(0.2, rate / n as f32));
        for (k, w) in self.wheels.iter().enumerate() {
            ctx.probe(k, w.place);
            ctx.probe(2 + k, w.speed * 60.0);
        }
        ctx.probe(4, self.fast_now);
        ctx.probe(5, self.level);
        ctx.probe(6, self.seen[2]);
        ctx.probe(7, self.scanner.place);
        ctx.probe(8, self.seen[0]);
        ctx.probe(9, self.seen[1]);
        ctx.probe(10, state as f32);
        ctx.probe(11, top[0]);
        ctx.probe(12, top[1]);
    }
}

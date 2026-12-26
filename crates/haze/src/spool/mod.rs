//! Spoolwright: the keyboard with a tape under every key. Each key pulls its own strip of tape
//! over its own head, all of them moved by one long axle. A strip lasts some seconds, then it is
//! over, and a spring pulls it back. What is on the tapes is played by calculated players while the
//! tape runs, so forty sets of tapes take no room at all.
//!
//! Everything that a real machine does to pitch it does by the speed of the tape. That is why
//! resonances, vibrato and time move along, here as there.

mod face;
mod play;
mod sounds;
mod takes;
#[cfg(test)]
mod tests;

use play::{Run, Track, fate, wander};

use takes::{NAMES, TAKES};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan, soft};

pub const SPEEDS: &[&str] = &["Quarter", "Half", "Normal", "Double"];
pub const BEDS: &[&str] = &["35 tapes, G to F", "A tape for each key", "A tape for five keys", "One tape for all"];

params! { P {
    "Tapes" {
        A = Def::pick("a", "Track A", NAMES, 9),
        B = Def::pick("b", "Track B", NAMES, 1),
        C = Def::pick("c", "Track C", NAMES, 12),
        HEAD = Def::num("head", "Head", 0.0, 2.0, 0.0, Unit::None),
        GAP = Def::pct("gap", "Head width", 0.0),
        CROSS = Def::pct("cross", "Neighbours", 0.12)
    }
    "Motor" {
        SPEED = Def::pick("speed", "Speed", SPEEDS, 2),
        PITCH = Def::semi("pitch", "Pitch", -12.0, 12.0, 0.0),
        START = Def::secs("start", "Gets going", 0.0, 1.0, 0.045),
        WOW = Def::cents("wow", "Wow", 0.0, 120.0, 6.0),
        WOW_RATE = Def::hz("wow_rate", "Wow speed", 0.1, 4.0, 0.8),
        FLUT = Def::cents("flutter", "Flutter", 0.0, 60.0, 3.0),
        FLUT_RATE = Def::hz("flutter_rate", "Flutter speed", 4.0, 30.0, 9.0),
        SAG = Def::pct("sag", "Tired motor", 0.25),
        SLIP = Def::pct("slip", "Belt slips", 0.0)
    }
    "Tape" {
        LENGTH = Def::secs("length", "Length", 1.0, 20.0, 8.0),
        REWIND = Def::secs("rewind", "Way back", 0.0, 4.0, 0.5),
        ENDLESS = Def::switch("endless", "Endless", false),
        BACK = Def::switch("back", "Backwards", false),
        FROM = Def::pct("from", "Begins at", 0.0)
    }
    "Age" {
        DULL = Def::pct("dull", "Dull head", 0.15),
        HOLES = Def::pct("holes", "Holes", 0.05),
        SPLICE = Def::pct("splice", "Splices", 0.1),
        UNEVEN = Def::pct("uneven", "Uneven keys", 0.15),
        HISS = Def::pct("hiss", "Hiss", 0.12),
        HUM = Def::pct("hum", "Hum", 0.0),
        MECH = Def::pct("mech", "Machine", 0.12)
    }
    "Keys" {
        BED = Def::pick("bed", "Keyboard", BEDS, 0),
        TOUCH = Def::pct("touch", "Touch", 0.35),
        PRESS = Def::pct("press", "Pressure", 0.3),
        FADE = Def::secs("fade", "Fades in", 0.0, 3.0, 0.0),
        RELEASE = Def::secs("release", "Fades out", 0.01, 5.0, 0.06),
        STOP = Def::pct("stop", "Tape stops", 0.2)
    }
    "Out" {
        TWIN = Def::pct("twin", "Second machine", 0.0),
        SPREAD = Def::pct("spread", "Spread", 0.35),
        TONE = Def::both("tone", "Tone", 0.0),
        AMP = Def::pct("amp", "Small amp", 0.0),
        LEVEL = Def::db("level", "Loudness", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Spoolwright",
    id: "spoolwright",
    tagline: "A strip of tape under every key: strings, flutes, choir and stranger things",
    family: Family::Instrument,
    size: (1200.0, 760.0),
    theme: Theme::new(0xe9e4d8, 0xf5f1e8, 0x2a2420, 0xc2452d)
        .second(0x2f6f70)
        .dim(0x80766a)
        .line(0xc9c0ae)
        .glass(0x1b1511)
        .knob(Knob::Metal, 0xd8d3c8)
        .faces(Face::Sans, Face::Serif)
        .round(6.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Machine::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// The real one has 35 keys.
pub const LOW_KEY: u8 = 43;
pub const HIGH_KEY: u8 = 77;

/// What the window gets to see.
pub mod show {
    /// For each key how much of its tape has run, 0 to 1.
    pub const RUN: usize = 0;
    /// How loud each key is.
    pub const LOUD: usize = 128;
    /// Turns of the long axle.
    pub const AXLE: usize = 256;
    /// Speed as a factor, with everything that is wrong with it.
    pub const NOW: usize = 257;
    pub const DOWN: usize = 258;
    pub const OUT: usize = 259;
}

const VOICES: usize = 12;

#[derive(Clone)]
struct Voice {
    on: bool,
    down: bool,
    /// Only the pedal holds it.
    kept: bool,
    key: u8,
    vel: f32,
    /// Seconds since the key went down, and since it was let go.
    t: f32,
    gone: f32,
    /// How much of the tape has gone by, in seconds.
    run: f32,
    /// Loudness of the last slice, so that nothing jumps.
    gain: f32,
    press: f32,
    age: u32,
    /// The tape is over.
    over: bool,
    shut: f32,
    tick: f32,
    joins: u32,
    tracks: [[Track; 3]; 2],
    dull: [Pole; 2],
    rng: Rng,
}

struct Machine {
    rate: f32,
    voices: Vec<Voice>,
    count: u32,
    /// Seconds since the machine was switched on.
    clock: f32,
    /// Where each tape was let go, and when.
    left: [(f32, f32); 128],
    bend: f32,
    pedal: bool,
    pressure: f32,
    sag: f32,
    axle: f32,
    awake: f32,
    phase: [f32; 2],
    hum: f32,
    rng: Rng,
    knock: [f32; 2],
    knocks: [Svf; 2],
    whirr: f32,
    whirrs: Svf,
    hiss: [Pole; 4],
    dull: [[Pole; 2]; 2],
    bump: [Svf; 2],
    tilt: [Pole; 2],
    amp: [(Pole, Svf, Svf); 2],
    rumble: [Pole; 2],
    loud: f32,
    since: usize,
}

impl Machine {
    fn new(rate: f32) -> Self {
        play::prepare();
        let track = || Track::new();
        let voice = Voice {
            on: false,
            down: false,
            kept: false,
            key: 0,
            vel: 0.0,
            t: 0.0,
            gone: 0.0,
            run: 0.0,
            gain: 0.0,
            press: 0.0,
            age: 0,
            over: false,
            shut: 1.0,
            tick: 0.0,
            joins: 0,
            tracks: std::array::from_fn(|_| std::array::from_fn(|_| track())),
            dull: Default::default(),
            rng: Rng::new(5),
        };
        Self {
            rate,
            voices: vec![voice; VOICES],
            count: 0,
            clock: 0.0,
            left: [(0.0, -100.0); 128],
            bend: 0.0,
            pedal: false,
            pressure: 0.0,
            sag: 0.0,
            axle: 0.0,
            awake: 0.0,
            phase: [0.1, 0.6],
            hum: 0.0,
            rng: Rng::new(77),
            knock: [0.0; 2],
            knocks: Default::default(),
            whirr: 0.0,
            whirrs: Svf::default(),
            hiss: Default::default(),
            dull: Default::default(),
            bump: Default::default(),
            tilt: Default::default(),
            amp: Default::default(),
            rumble: Default::default(),
            loud: 0.0,
            since: usize::MAX / 2,
        }
    }

    /// Where the tape of a key stands: the spring needs its time to pull it back.
    fn rest(&self, key: u8, v: &Values) -> f32 {
        let (run, when) = self.left[key as usize & 127];
        if run <= 0.0 {
            return 0.0;
        }
        let back = v[P::REWIND];
        if back < 0.01 {
            return 0.0;
        }
        (run - (self.clock - when) * v[P::LENGTH] / back).max(0.0)
    }

    fn press(&mut self, key: u8, vel: f32, v: &Values) {
        let from = self.rest(key, v);
        self.count += 1;
        let age = self.count;
        let k = self
            .voices
            .iter()
            .position(|q| q.on && q.key == key)
            .or_else(|| self.voices.iter().position(|q| !q.on))
            .unwrap_or_else(|| {
                let old = |q: &(usize, &Voice)| (q.1.down, q.1.age);
                self.voices.iter().enumerate().min_by_key(old).map_or(0, |q| q.0)
            });
        let again = self.voices[k].on;
        let q = &mut self.voices[k];
        // A key that is struck again while its tape still runs goes on from where it is.
        let goes_on = again && q.key == key && !q.over && v[P::REWIND] >= 0.01;
        let run = if goes_on { q.run } else { from };
        q.on = true;
        q.down = true;
        q.kept = false;
        q.key = key;
        q.vel = vel;
        q.t = 0.0;
        q.gone = 0.0;
        q.run = run;
        q.press = 0.0;
        q.age = age;
        q.over = false;
        q.shut = 1.0;
        q.tick = 0.0;
        q.joins = 99;
        self.knock[0] += v[P::MECH] * (0.35 + 0.9 * vel);
        self.left[key as usize & 127] = (0.0, self.clock);
        if goes_on {
            return;
        }
        q.gain = 0.0;
        let takes = [v.pick(P::A), v.pick(P::B), v.pick(P::C)];
        for (side, tracks) in q.tracks.iter_mut().enumerate() {
            for (track, take) in tracks.iter_mut().zip(takes) {
                track.start(take, key, side as u32);
            }
        }
    }

    fn release(&mut self, key: u8, v: &Values) {
        for q in self.voices.iter_mut().filter(|q| q.on && q.down && q.key == key) {
            if self.pedal {
                q.kept = true;
                continue;
            }
            q.down = false;
            q.gone = 0.0;
            self.knock[1] += 0.5 * v[P::MECH];
            self.whirr = self.whirr.max(v[P::MECH] * (q.run / v[P::LENGTH]).clamp(0.05, 1.0));
        }
    }
}

/// Which tape a key pulls, and how much faster than it was recorded.
fn tape_of(key: u8, bed: usize) -> u8 {
    match bed {
        0 => key.clamp(LOW_KEY, HIGH_KEY),
        1 => key.clamp(24, 100),
        2 => ((key as i32 - 45 + 2).div_euclid(5) * 5 + 45).clamp(35, 90) as u8,
        _ => 60,
    }
}

impl Engine for Machine {
    fn event(&mut self, event: Event, v: &Values, _ctx: &mut Ctx) {
        match event {
            Event::On { key, vel, .. } => self.press(key, vel, v),
            Event::Off { key, .. } => self.release(key, v),
            Event::Cc { cc: 64, value, .. } => {
                self.pedal = value > 0.5;
                if !self.pedal {
                    for key in 0..128u8 {
                        if self.voices.iter().any(|q| q.on && q.down && q.kept && q.key == key) {
                            self.release(key, v);
                        }
                    }
                }
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Pressure { value, .. } => self.pressure = value,
            Event::KeyPressure { key, value, .. } => {
                for q in self.voices.iter_mut().filter(|q| q.key == key) {
                    q.press = value;
                }
            }
            Event::Panic => {
                self.voices.iter_mut().for_each(|q| q.on = false);
                self.left = [(0.0, -100.0); 128];
                self.awake = 0.0;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let dt = n as f32 / rate;
        self.clock += dt;
        let downs = self.voices.iter().filter(|q| q.on && q.down && !q.over).count();
        let busy = self.voices.iter().any(|q| q.on);
        // The machine is heard as long as somebody plays and a little longer.
        self.awake = if busy { 1.0 } else { (self.awake - dt / 1.5).max(0.0) };
        self.show(v, ctx, n, downs);
        if self.awake <= 0.0 {
            self.loud *= 0.9;
            return;
        }

        // The long axle.
        self.sag += (v[P::SAG] * 11.0 * (downs as f32 - 1.0).max(0.0) - self.sag) * (1.0 - (-dt / 0.25).exp());
        let motor = [0.25, 0.5, 1.0, 2.0][v.pick(P::SPEED).min(3)] * ((v[P::PITCH] + self.bend) / 12.0).exp2();
        let mut speeds = [0f32; 2];
        for (side, s) in speeds.iter_mut().enumerate() {
            let seed = 900 + 7 * side as u32;
            // Two machines never run alike.
            let t = self.clock * if side == 0 { 1.0 } else { 0.913 } + side as f32 * 3.1;
            let wow = 0.65 * sine((t * v[P::WOW_RATE]).fract()) + 0.7 * wander(seed, t * v[P::WOW_RATE] * 1.7);
            let flut = 0.5 * sine((t * v[P::FLUT_RATE]).fract()) + 0.8 * wander(seed + 1, t * v[P::FLUT_RATE] * 2.0);
            let mut cents = v[P::WOW] * wow + v[P::FLUT] * flut - self.sag + if side == 1 { 7.0 } else { 0.0 };
            if v[P::SLIP] > 0.0 {
                let k = (t * 1.4).floor();
                let u = (t * 1.4 - k) / 0.32;
                if u < 1.0 && fate(seed + 2, k as i32) < 0.15 + 0.6 * v[P::SLIP] {
                    cents -= v[P::SLIP] * (120.0 + 420.0 * fate(seed + 3, k as i32)) * (std::f32::consts::PI * u).sin().powi(2);
                }
            }
            *s = motor * (cents / 1200.0).exp2();
        }
        self.axle = (self.axle + speeds[0] * dt * 2.4).fract();
        ctx.probe(show::NOW, speeds[0]);

        // Which tracks are under the head.
        let head = v[P::HEAD];
        let wide = 1.0 + 1.4 * v[P::GAP];
        let cross = v[P::CROSS] * v[P::CROSS] * 0.22;
        let mut heads = [0f32; 3];
        for (k, h) in heads.iter_mut().enumerate() {
            let near = (1.0 - (head - k as f32).abs() / wide).clamp(0.0, 1.0);
            // Equally loud on the way from one to the next.
            *h = (near * std::f32::consts::FRAC_PI_2).sin();
        }
        let all = heads.iter().map(|h| h * h).sum::<f32>().sqrt().max(0.5);
        heads.iter_mut().for_each(|h| *h /= all);
        let near: [f32; 3] = std::array::from_fn(|k| {
            let l = if k > 0 { heads[k - 1] } else { 0.0 };
            let r = if k < 2 { heads[k + 1] } else { 0.0 };
            cross * (l + r)
        });

        let twin = v[P::TWIN];
        let length = v[P::LENGTH];
        let endless = v.on(P::ENDLESS);
        let back = v.on(P::BACK);
        let bed = v.pick(P::BED);
        let takes = [v.pick(P::A), v.pick(P::B), v.pick(P::C)];
        let mut bus = [[0f32; SLICE]; 2];
        let pressure = self.pressure;
        for q in self.voices.iter_mut().filter(|q| q.on) {
            q.t += dt;
            if !q.down {
                q.gone += dt;
            }
            let root = tape_of(q.key, bed);
            let own = 440.0 * ((root as f32 - 69.0) / 12.0).exp2();
            let seed = root as u32 * 37 + 5;
            // Each strip has its own story.
            let off = |k: i32| 2.0 * fate(seed, k) - 1.0;
            let uneven = v[P::UNEVEN];
            let mut cents = uneven * 38.0 * off(1);
            let mut level = db(uneven * uneven * 9.0 * off(2) - uneven * 2.0);
            let at = if back { length - q.run } else { q.run } + v[P::FROM] * length;
            // Splices: from there on it is another piece of tape.
            if v[P::SPLICE] > 0.0 {
                let mut joins = 0;
                for k in 0..4 {
                    let place = 0.5 + 7.5 * fate(seed, 10 + k);
                    if at > place && fate(seed, 30 + k) < 0.3 + 0.7 * v[P::SPLICE] {
                        joins += 1;
                        cents += v[P::SPLICE] * 26.0 * off(20 + k);
                        level *= db(v[P::SPLICE] * 4.0 * off(24 + k));
                    }
                }
                if q.joins != 99 && joins != q.joins {
                    q.tick = 1.0;
                }
                q.joins = joins;
            }
            if v[P::HOLES] > 0.0 {
                let k = (at * 6.0).floor();
                if fate(seed + 1, k as i32) < v[P::HOLES] * 0.55 {
                    let u = at * 6.0 - k;
                    let deep = (0.45 + 0.55 * fate(seed + 2, k as i32)) * (0.4 + 0.6 * v[P::HOLES]);
                    level *= 1.0 - deep * (1.0 - (2.0 * u - 1.0).powi(4));
                }
            }
            // The roller grips the tape, and lets it go.
            let mut grip = 1.0;
            if v[P::START] > 0.001 {
                grip = 1.0 - (-3.2 * q.t / v[P::START]).exp();
            }
            let release = v[P::RELEASE];
            if !q.down {
                grip *= mix(1.0, (-1.6 * q.gone / release).exp(), v[P::STOP]);
            }
            let ratio = ctx.tuning.at(q.key as f32) / own * (cents / 1200.0).exp2() * grip;
            let press = q.press.max(pressure);
            let fade = if v[P::FADE] > 0.001 { (q.t / v[P::FADE]).min(1.0).powf(1.5) } else { 1.0 };
            let mut goal = level * fade * mix(1.0, 0.18 + 1.0 * q.vel, v[P::TOUCH]) * mix(1.0, 0.75 + 0.7 * press, v[P::PRESS]);
            if !q.down {
                goal *= (-4.6 * q.gone / release).exp();
            }
            // The end of the tape.
            if !endless && !q.over && (q.run >= length || back && q.run >= length * (1.0 + v[P::FROM])) {
                q.over = true;
                self.knock[1] += v[P::MECH];
            }
            if q.over {
                q.shut = (q.shut - dt / 0.02).max(0.0);
            }
            goal *= q.shut;
            let from = q.gain;
            q.gain = goal;

            let centre = v[P::SPREAD] * ((q.key as f32 - 60.0) / 20.0).clamp(-1.0, 1.0);
            for side in 0..2 {
                if side == 1 && twin < 0.001 {
                    continue;
                }
                let speed = ratio * speeds[side];
                let run = Run { at, speed: if back { -speed } else { speed }, hz: own, rate, faint: false };
                let mut buf = [0f32; SLICE];
                let buf = &mut buf[..n];
                for k in 0..3 {
                    let gain = heads[k] + near[k];
                    if gain < 0.0015 {
                        continue;
                    }
                    let track = &mut q.tracks[side][k];
                    if !track.is(takes[k]) {
                        track.start(takes[k], q.key, side as u32);
                    }
                    track.run(&Run { faint: heads[k] < 0.02, ..run }, gain, buf);
                }
                // Lightly pressed keys do not reach the head with the whole width of the tape.
                let touch = mix(1.0, (0.35 + 0.65 * q.vel).max(press), v[P::TOUCH]);
                let c = corner((mix(2600.0, 19_000.0, touch) * (1.0 - 0.6 * uneven * fate(seed, 5))).min(0.45 * rate), rate);
                q.dull[side].lows(buf, c);
                if q.tick > 0.001 {
                    let k = glide(0.002, rate);
                    for x in buf.iter_mut() {
                        *x += 0.35 * v[P::SPLICE] * q.tick * q.rng.both();
                        q.tick *= 1.0 - k;
                    }
                }
                let place = if side == 0 { mix(centre, -0.85, twin) } else { 0.85 };
                let share = if side == 0 { 1.0 - 0.25 * twin } else { 0.75 * twin };
                let (l, r) = pan(place);
                for (k, x) in buf.iter().enumerate() {
                    let g = share * (from + (goal - from) * (k as f32 + 1.0) / n as f32);
                    bus[0][k] += l * g * x;
                    bus[1][k] += r * g * x;
                }
            }
            let forth = if q.over { 0.0 } else { ratio * speeds[0] * dt };
            q.run += forth;
            ctx.probe(show::LOUD + (q.key as usize & 127), q.gain);
            if !q.down && (q.gone > release || q.gain < 1e-5) || q.over && !q.down {
                q.on = false;
                self.left[q.key as usize & 127] = (q.run.min(length), self.clock);
                ctx.probe(show::LOUD + (q.key as usize & 127), 0.0);
            }
        }
        self.finish(io, v, &mut bus, downs);
    }
}

impl Machine {
    /// What all tapes have in common: motor, head, wires, amplifier.
    fn finish(&mut self, io: &mut Io, v: &Values, bus: &mut [[f32; SLICE]; 2], downs: usize) {
        let n = io.l.len();
        let rate = self.rate;
        let awake = self.awake;
        // Noises of the machine.
        if v[P::MECH] > 0.0 && (self.knock[0] + self.knock[1] > 1e-5 || self.whirr > 1e-4) {
            let low = Tune::q(150.0, 5.0, rate);
            let high = Tune::q(520.0, 3.5, rate);
            let spin = Tune::q(1500.0 + 900.0 * self.whirr, 2.0, rate);
            let (fall, slow) = (glide(0.006, rate), glide(0.16, rate));
            for k in 0..n {
                let hit = self.knock[0] + 0.6 * self.knock[1];
                let x = hit * self.rng.both();
                self.knock[0] -= fall * self.knock[0];
                self.knock[1] -= 1.8 * fall * self.knock[1];
                self.whirr -= slow * self.whirr;
                let y = 0.8 * self.knocks[0].tick(x, &low).band
                    + 0.35 * self.knocks[1].tick(x, &high).band
                    + 0.012 * self.whirr * self.whirrs.tick(self.rng.both(), &spin).band;
                bus[0][k] += y;
                bus[1][k] += 0.8 * y;
            }
        }
        if v[P::HISS] > 0.0 {
            // More tapes on their heads, more hiss.
            let a = 0.011 * v[P::HISS] * v[P::HISS] * awake * (0.35 + 0.65 * (downs as f32 / 5.0).min(1.0)).sqrt();
            let (low, high) = (corner(900.0, rate), corner(9000.0_f32.min(0.4 * rate), rate));
            for side in 0..2 {
                for x in bus[side][..n].iter_mut() {
                    let w = self.hiss[side].high(self.rng.both(), low);
                    *x += a * self.hiss[side + 2].low(w, high);
                }
            }
        }
        if v[P::HUM] > 0.0 {
            let a = 0.03 * v[P::HUM] * v[P::HUM] * awake;
            for k in 0..n {
                self.hum = (self.hum + 50.0 / rate).fract();
                let h = self.hum;
                let y = a * (sine(h) + 0.6 * sine((2.0 * h).fract()) + 0.45 * sine((3.0 * h).fract()) + 0.15 * sine((7.0 * h).fract()));
                bus[0][k] += y;
                bus[1][k] += y;
            }
        }
        // The heads: a little warmth, less and less treble.
        let dull = v[P::DULL];
        let cut = corner((16_000.0 * (-3.0 * dull).exp()).min(0.45 * rate), rate);
        let bump = Tune::q(95.0, 0.8, rate);
        let tone = v[P::TONE];
        let split = corner(750.0, rate);
        let (low, high) = (db(-7.0 * tone), db(9.0 * tone));
        let amp = v[P::AMP];
        let level = db(v[P::LEVEL]);
        let drive = 1.0 + 7.0 * amp;
        let box_low = corner(130.0, rate);
        let (cone, bite) = (Tune::q(3900.0_f32.min(0.4 * rate), 1.1, rate), Tune::q(1900.0, 1.2, rate));
        let floor = corner(18.0, rate);
        let mut peak = 0f32;
        for (side, out) in [&mut *io.l, &mut *io.r].into_iter().enumerate() {
            let x = &mut bus[side][..n];
            self.dull[side][0].lows(x, cut);
            self.dull[side][1].lows(x, cut);
            for (y, out) in x.iter_mut().zip(out.iter_mut()) {
                let b = self.bump[side].tick(*y, &bump).band;
                let mut z = soft(*y + 0.25 * dull * b);
                let bass = self.tilt[side].low(z, split);
                z = bass * low + (z - bass) * high;
                if amp > 0.0 {
                    let (rumble, cones, bites) = &mut self.amp[side];
                    let w = rumble.high(z, box_low) * drive;
                    // Not the same up and down, as small tubes are.
                    let w = soft(w + 0.22 * w * w / (1.0 + w * w));
                    let w = w + 0.7 * bites.tick(w, &bite).band;
                    let w = cones.tick(w, &cone).low * (0.75 / (1.0 + 1.6 * amp));
                    z = mix(z, w, amp.sqrt());
                }
                z = self.rumble[side].high(z, floor) * level;
                peak = peak.max(z.abs());
                *out = z;
            }
        }
        self.loud = peak.max(self.loud * 0.985);
    }

    fn show(&mut self, v: &Values, ctx: &Ctx, n: usize, downs: usize) {
        self.since += n;
        if self.since < 700 {
            return;
        }
        self.since = 0;
        let length = v[P::LENGTH];
        for key in 0..128u8 {
            ctx.probe(show::RUN + key as usize, self.rest(key, v) / length);
        }
        for q in self.voices.iter().filter(|q| q.on) {
            let run = if v.on(P::ENDLESS) { q.run % length } else { q.run };
            ctx.probe(show::RUN + (q.key as usize & 127), (run / length).min(1.0));
        }
        ctx.probe(show::AXLE, self.axle);
        ctx.probe(show::DOWN, downs as f32);
        ctx.probe(show::OUT, self.loud);
    }
}

/// How the names of the sets are coloured in the window.
fn label(take: usize) -> Color32 {
    rgb(TAKES[take.min(TAKES.len() - 1)].color)
}

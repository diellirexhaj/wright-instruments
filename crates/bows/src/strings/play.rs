//! One player: a left hand that finds, shakes and slides, and a right arm that leads the bow.

use super::bank::{Aim, Seat, Swing};
use super::parts::Kind;
use super::string::{BowedString, Loss, Rosin, Touch, low};
use crate::player::{Slide, Sway, TRILL_STEPS};
use wright_core::SLICE;
use wright_dsp::crew::Member;
use wright_dsp::{Pole, Rng, corner, db, glide, mix, soft, span};

pub const STROKES: &[&str] = &[
    "By touch",
    "Long",
    "Accented",
    "Staccato",
    "Spiccato",
    "Thrown",
    "Tremolo",
    "Plucked",
    "Snapped",
    "Struck with the wood",
    "Rubbed with the wood",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Long,
    Accent,
    Staccato,
    Spiccato,
    Thrown,
    Tremolo,
    Pluck,
    Snap,
    Strike,
    Scrape,
}

impl Stroke {
    pub fn is_bowed(self) -> bool {
        !matches!(self, Stroke::Pluck | Stroke::Snap | Stroke::Strike)
    }
}

/// How everybody plays at this moment: the knobs, once per slice.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub place: f32,
    pub press: f32,
    pub safe: f32,
    pub speed: f32,
    pub rosin: Rosin,
    pub rough: f32,
    pub hiss: f32,
    pub attack: f32,
    pub release: f32,
    pub on_string: bool,
    pub hair: f32,
    pub ring: f32,
    pub gleam: f32,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vib_delay: f32,
    pub wild: f32,
    pub trem_rate: f32,
    pub trill: usize,
    pub trill_rate: f32,
    pub harmonic: usize,
    pub range: f32,
    pub scatter: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Start { key: f32, vel: f32, stroke: Stroke, up: bool, string: usize, join: bool },
    Slide { key: f32, vel: f32, time: f32, string: usize, cross: bool },
    Turn,
    Stop,
}

#[derive(Clone)]
struct Cord {
    s: BowedString,
    loss: Loss,
    string: usize,
    period: f32,
    gain: f32,
    gain_to: f32,
    os: usize,
    /// Seconds in which a free string fades.
    fade: f32,
    last: f32,
    awake: bool,
    /// For the present slice: length at its start and its change per sample, delay of the losses,
    /// change of the loudness.
    from: f32,
    step: f32,
    delay: f32,
    gain_step: f32,
}

/// What the hands have decided for one slice.
#[derive(Clone, Copy)]
struct Work {
    n: usize,
    bowed: bool,
    steady: bool,
    place: f32,
    rosin: Rosin,
    rough: f32,
    level: f32,
    speed: f32,
    speed_step: f32,
    force: f32,
    force_step: f32,
    nose: f32,
    bright: f32,
    hiss: f32,
}

const REST: Work = Work {
    n: 0,
    bowed: false,
    steady: false,
    place: 0.1,
    rosin: Rosin { stick: 0.8, slip: 0.3, speed: 0.1 },
    rough: 0.0,
    level: 0.0,
    speed: 0.0,
    speed_step: 0.0,
    force: 0.0,
    force_step: 0.0,
    nose: 0.0,
    bright: 1.0,
    hiss: 0.0,
};

/// A resonance with its movement, so that eight of them can be laid side by side.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bell {
    pub a: f32,
    pub b: f32,
    pub a1: f32,
    pub a2: f32,
    pub a3: f32,
    pub k: f32,
}

impl Bell {
    fn tune(&mut self, freq: f32, q: f32, rate: f32) {
        let g = (std::f32::consts::PI * (freq / rate).min(0.45)).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let v3 = x - self.b;
        let v1 = self.a1 * self.a + self.a2 * v3;
        let v2 = self.b + self.a2 * self.a + self.a3 * v3;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        v1 * self.k
    }

    fn settle(&mut self) {
        if self.a.abs() < 1e-18 && self.b.abs() < 1e-18 {
            (self.a, self.b) = (0.0, 0.0);
        }
    }
}

/// Corner of the hiss of the hair.
pub const HAIR: f32 = 0.12;

#[derive(Clone)]
pub struct Player {
    cords: [Cord; 2],
    cur: usize,
    pub note: usize,
    pub part: usize,
    pub busy: bool,
    pub down: bool,
    wait: f32,
    act: Option<Act>,
    stroke: Stroke,
    t: f32,
    vel: f32,
    dir: f32,
    speed: f32,
    force: f32,
    travel: f32,
    turning: f32,
    beat: f32,
    stopping: Option<f32>,
    e: f32,
    pub slide: Slide,
    sway: Sway,
    upper: bool,
    trill_t: f32,
    pub rng: Rng,
    /// What makes this player different: pitch, bow force, bow place, voice of the instrument.
    own: [f32; 4],
    /// Colour of this instrument alone, for the kind with this lowest string.
    voice: Option<u8>,
    work: Work,
    /// The plan of the last slice reaches over the next one.
    ahead: bool,
    grain: u32,
    body: Bell,
    hiss: Pole,
    dull: Pole,
    soft: Pole,
    click: (f32, f32, Pole),
    pub at: (f32, f32),
    pub cents: f32,
    /// For the window.
    pub level: f32,
    /// The longest wave on its strings, in samples.
    pub round: f32,
}

impl Member for Player {
    fn follow(&mut self, old: &Self) {
        for (new, old) in self.cords.iter_mut().zip(&old.cords) {
            let Cord { s, loss, string, period, gain, gain_to, os, fade, last, awake, from, step, delay, gain_step } = old;
            new.s.follow(s);
            (new.loss, new.string, new.period, new.gain, new.gain_to, new.os) = (*loss, *string, *period, *gain, *gain_to, *os);
            (new.fade, new.last, new.awake, new.from, new.step) = (*fade, *last, *awake, *from, *step);
            (new.delay, new.gain_step) = (*delay, *gain_step);
        }
        macro_rules! same {
            ($($name:ident),*) => {
                let Self { cords: _, $($name),* } = old;
                $(self.$name = *$name;)*
            };
        }
        same!(
            cur, note, part, busy, down, wait, act, stroke, t, vel, dir, speed, force, travel, turning, beat, stopping, e, slide, sway,
            upper, trill_t, rng, own, voice, work, ahead, grain, body, hiss, dull, soft, click, at, cents, level, round
        );
    }
}

impl Player {
    pub fn new(seed: u32, longest: usize) -> Self {
        let mut rng = Rng::new(seed * 7 + 3);
        let own = [rng.bell(), rng.bell(), rng.bell(), rng.bell()];
        let loss = Loss { keep: 0.99, bridge: 0.5, finger: 0.5, roll: 0.25, unwind: 0.1, stiff: 0.8 };
        let cord = Cord {
            s: BowedString::new(longest),
            loss,
            string: 0,
            period: 200.0,
            gain: 0.0,
            gain_to: 0.0,
            os: 1,
            fade: 0.3,
            last: 0.0,
            awake: false,
            from: 200.0,
            step: 0.0,
            delay: 0.0,
            gain_step: 0.0,
        };
        Self {
            cords: [cord.clone(), cord],
            cur: 0,
            note: 0,
            part: 0,
            busy: false,
            down: false,
            wait: 0.0,
            act: None,
            stroke: Stroke::Long,
            t: 0.0,
            vel: 0.5,
            dir: 1.0,
            speed: 0.0,
            force: 0.0,
            travel: 0.0,
            turning: 0.0,
            beat: 0.0,
            stopping: None,
            e: 0.0,
            slide: Slide::default(),
            sway: Sway::new(&mut rng),
            upper: false,
            trill_t: 0.0,
            own,
            voice: None,
            work: REST,
            ahead: false,
            grain: rng.bits() | 1,
            body: Bell::default(),
            hiss: Pole(0.0),
            dull: Pole(0.0),
            soft: Pole(0.0),
            click: (0.0, 0.0, Pole(0.0)),
            at: (0.7, 0.7),
            cents: 0.0,
            level: 0.0,
            round: 0.0,
            rng,
        }
    }

    pub fn silence(&mut self) {
        for c in &mut self.cords {
            c.s.clear();
            c.awake = false;
        }
        self.busy = false;
        self.down = false;
        self.act = None;
        self.ahead = false;
        self.force = 0.0;
        self.speed = 0.0;
        self.stopping = None;
        self.level = 0.0;
    }

    /// The string under the bow, its speed and how strongly it moves, for the window.
    pub fn shown(&self) -> (usize, f32, f32) {
        (self.cords[self.cur].string, self.speed, self.level)
    }

    pub fn strings_in_use(&self) -> u8 {
        if self.busy && self.down { 1 << self.cords[self.cur].string } else { 0 }
    }

    pub fn string(&self) -> usize {
        self.cords[self.cur].string
    }

    /// Does something after `wait` seconds.
    pub fn plan(&mut self, act: Act, wait: f32, k: &Kind, st: &Style, rate: f32, solo: bool, learned: &mut [f32; 128]) {
        if let Some(old) = self.act.take() {
            self.perform(old, k, st, rate, solo, learned);
        }
        self.busy = true;
        if let Act::Start { .. } = act {
            self.down = true;
        }
        if wait <= 0.0005 {
            self.perform(act, k, st, rate, solo, learned);
        } else {
            self.act = Some(act);
            self.wait = wait;
        }
    }

    fn perform(&mut self, act: Act, k: &Kind, st: &Style, rate: f32, solo: bool, learned: &mut [f32; 128]) {
        match act {
            Act::Start { key, vel, stroke, up, string, join } => {
                let f = wright_dsp::hz(key) * st.harmonic.max(1) as f32;
                let os = if rate < 60_000.0 && (solo || f > 560.0) { 2 } else { 1 };
                let c = &self.cords[self.cur];
                if c.awake && c.string != string {
                    self.leave();
                    self.cur ^= 1;
                }
                let c = &mut self.cords[self.cur];
                if c.os != os || !c.awake {
                    c.s.clear();
                }
                c.os = os;
                c.string = string;
                c.awake = true;
                c.s.ear = learned[(key as usize).min(127)];
                c.s.forget();
                self.slide.jump(key);
                self.upper = false;
                self.trill_t = 0.0;
                self.stroke = stroke;
                self.vel = vel;
                self.t = 0.0;
                self.beat = 0.0;
                self.stopping = None;
                self.turning = 0.0;
                self.travel = 0.0;
                self.dir = if up { -1.0 } else { 1.0 };
                if !join {
                    self.speed = 0.0;
                    self.force = 0.0;
                }
                self.sway.restart(&mut self.rng);
                self.down = true;
                if !stroke.is_bowed() {
                    self.finger(k, st, rate);
                }
            }
            Act::Slide { key, vel, time, string, cross } => {
                self.down = true;
                self.stopping = None;
                self.vel = vel;
                self.upper = false;
                self.trill_t = 0.0;
                if !self.stroke.is_bowed() {
                    let stroke = self.stroke;
                    self.perform(Act::Start { key, vel, stroke, up: false, string, join: false }, k, st, rate, solo, learned);
                    return;
                }
                if cross && string != self.cords[self.cur].string {
                    let os = self.cords[self.cur].os;
                    let (gain, to) = (self.cords[self.cur].gain, self.cords[self.cur].gain_to);
                    self.leave();
                    self.cur ^= 1;
                    let c = &mut self.cords[self.cur];
                    c.s.clear();
                    c.os = os;
                    c.string = string;
                    c.gain = gain;
                    c.gain_to = to;
                    c.awake = true;
                    c.s.ear = learned[(key as usize).min(127)];
                    self.slide.jump(key);
                    self.force *= 0.4;
                } else {
                    self.cords[self.cur].string = string;
                    self.slide.go(key, time);
                }
                self.t = self.t.max(0.05);
            }
            Act::Turn => {
                self.dir = -self.dir;
                self.travel = 0.0;
                self.turning = 1.0;
            }
            Act::Stop => {
                self.down = false;
                if self.stroke.is_bowed() {
                    self.stopping = Some(0.0);
                } else {
                    self.cords[self.cur].fade = 0.09 * st.release.max(0.3);
                }
                let key = (self.slide.target() as usize).min(127);
                learned[key] += (self.cords[self.cur].s.ear - learned[key]) * 0.7;
            }
        }
    }

    /// The bow leaves this string, and the finger soon after.
    fn leave(&mut self) {
        let c = &mut self.cords[self.cur];
        c.fade = 0.16;
        c.gain_to = c.gain;
    }

    /// Plucks or strikes.
    fn finger(&mut self, k: &Kind, st: &Style, rate: f32) {
        let f = wright_dsp::hz(self.slide.now()) * st.harmonic.max(1) as f32;
        let open =
            (self.slide.now() - k.strings[self.cords[self.cur].string.min(k.strings.len() - 1)] as f32).abs() < 0.3 || st.harmonic > 1;
        let vel = self.vel;
        let c = &mut self.cords[self.cur];
        let fast = rate * c.os as f32;
        let period = fast / f;
        c.period = period;
        c.fade = if open { k.ring.1 } else { k.ring.0 } * (220.0 / f).powf(0.35).clamp(0.5, 2.2) * st.ring;
        let level = db(-(1.0 - vel) * st.range * 0.8);
        let press = 2f32.powf(st.press * 0.7);
        match self.stroke {
            Stroke::Strike => {
                c.s.clear();
                c.s.strike(1.5, fast * 0.0007);
                c.fade *= 0.25;
                c.gain = level * 0.9;
                self.click = (level * 1.1, (-1.0 / (0.004 * rate)).exp(), Pole(0.0));
            }
            _ => {
                let place = (0.16 + st.place * 0.9 + 0.02 * self.own[2]).clamp(0.08, 0.48);
                // Loud notes are pulled with the tip, soft ones with the flesh.
                let flesh = fast * mix(0.00085, 0.00030, vel) / press * (220.0 / f).powf(0.45).clamp(0.4, 2.0);
                c.s.pluck(period, place, 1.0, flesh.max(1.5), 0.15);
                c.gain = level * 1.15;
                self.click = (level * 0.05, (-1.0 / (0.005 * rate)).exp(), Pole(0.0));
                if self.stroke == Stroke::Snap {
                    c.gain *= 1.25;
                    self.click = (level * 1.3, (-1.0 / (0.0045 * rate)).exp(), Pole(0.0));
                }
            }
        }
        c.gain_to = c.gain;
    }

    /// Decides what hands and bow do during the next `n` samples. `e` is how loud it should be, 0 to
    /// 1; `level` what the group makes of it. With `far` 2 the plan is good for the next slice too,
    /// see `coast`. Returns whether the string can be played in a bank of eight; if not, `play` has
    /// to follow.
    #[allow(clippy::too_many_lines)]
    pub fn aim(
        &mut self,
        slice: usize,
        far: usize,
        e: f32,
        level: f32,
        bend: f32,
        k: &Kind,
        st: &Style,
        hz: impl Fn(f32) -> f32,
        rate: f32,
        solo: bool,
        learned: &mut [f32; 128],
    ) -> bool {
        let n = slice * far;
        let dt = n as f32 / rate;
        if let Some(act) = self.act {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.act = None;
                self.perform(act, k, st, rate, solo, learned);
            }
        }
        let per = rate / n as f32;
        self.e += (e - self.e) * if self.t < 0.02 { 1.0 } else { glide(0.018, per) };
        let e = self.e.clamp(0.0, 1.0);

        // Left hand.
        if st.trill > 0 && self.down {
            self.trill_t += dt * st.trill_rate * (1.0 + 0.05 * self.own[1]);
            if self.trill_t >= 0.5 {
                self.trill_t -= 0.5 * (1.0 + 0.12 * self.rng.both());
                self.upper = !self.upper;
            }
        }
        let above = if self.upper { TRILL_STEPS[st.trill.min(5)] } else { 0.0 };
        let string = &self.cords[self.cur].string;
        let open = (self.slide.now() - k.strings[(*string).min(k.strings.len() - 1)] as f32).abs() < 0.2;
        let shake = if open || st.harmonic > 1 || !self.down {
            0.0
        } else {
            span(self.t, st.vib_delay * 0.6, st.vib_delay * 0.6 + 0.02, 0.0, 1.0) * st.vib_depth * k.vibrato.1 * (0.55 + 0.7 * e)
        };
        let rise = 0.09 + st.vib_delay * 0.5;
        let (wave, drift) = self.sway.step(dt, st.vib_rate * k.vibrato.0, shake, rise, st.wild, &mut self.rng);
        let cents = wave + drift * if open { 0.2 } else { 1.0 } + self.own[0] * st.scatter + self.cents;
        self.slide.step(dt);
        let f = hz(self.slide.now() + above + bend) * (cents / 1200.0).exp2() * st.harmonic.max(1) as f32;
        let f = f.clamp(8.0, rate * 0.12 * self.cords[self.cur].os as f32);

        // Right arm. `x` is the force compared with the most a clean tone bears.
        self.t += dt;
        let t = self.t;
        let place = (st.place * (1.32 - 0.5 * e) * (1.0 + 0.10 * self.own[2])).clamp(0.022, 0.42);
        let speed_to = 0.06 * 12f32.powf(e) * st.speed;
        let press = 2f32.powf(st.press) * (0.80 + 0.42 * e) * (1.0 + 0.07 * self.own[1]);
        // High and short strings bear less.
        let press = press * span(f, 500.0, 2500.0, 1.0, 0.80);
        let mut x = mix(press, press.clamp(0.80, 1.38), st.safe);
        let on = (k.start.0 / f * st.harmonic.max(1) as f32 + k.start.1 * 0.7) * 2f32.powf(1.3 - 2.2 * st.attack - 0.7 * (self.vel - 0.5));
        // A string answers at once only if speed and force grow together: the quicker the bow, the more
        // it has to press for the first rounds (after Guettler).
        let rounds = on * f / st.harmonic.max(1) as f32;
        let begin = 1.0 + 0.36 * ((11.0 - rounds) / 5.5).clamp(0.0, 1.0);
        if t < 1.2 * on {
            x = mix(x, begin.max(x * 0.9), st.safe);
        }
        let turn_time = 0.032 + 5.0 / f.max(40.0);
        let mut target = self.dir * speed_to;
        let mut way = speed_to / on;
        let mut lifted = false;
        match self.stroke {
            Stroke::Long | Stroke::Scrape => {}
            Stroke::Accent => {
                let hit = (-(t - on).max(0.0) / 0.10).exp();
                target *= 0.72 + 0.65 * hit;
                x *= 1.0 + 0.30 * hit;
                way *= 1.7;
            }
            Stroke::Staccato => {
                let long = on + 0.055 + 0.03 * (1.0 - self.vel);
                way *= 1.8;
                x *= 1.18;
                if t > long {
                    target = 0.0;
                    way = speed_to / 0.012;
                    lifted = t > long + 0.09;
                }
            }
            Stroke::Spiccato | Stroke::Thrown => {
                let contact = (on * 1.15 + 0.030) * if self.stroke == Stroke::Thrown { 0.75 } else { 1.0 };
                let gap = [0.0, 0.115, 0.215, 0.300, 0.372, 0.432, 0.482];
                let bounces = if self.stroke == Stroke::Thrown { 5 } else { 1 };
                let mut inside = None;
                for g in &gap[..bounces] {
                    if t >= *g && t < g + contact {
                        inside = Some((t - g) / contact);
                    }
                }
                if let Some(q) = inside {
                    x *= 1.35 * (std::f32::consts::PI * (0.12 + 0.88 * q)).sin().max(0.0).sqrt();
                    way *= 1.8;
                } else {
                    x = 0.0;
                    lifted = t > gap[bounces - 1];
                }
            }
            Stroke::Tremolo => {
                self.beat += dt * st.trem_rate * (1.0 + 0.10 * self.own[1]) * 2.0;
                if self.beat >= 1.0 {
                    self.beat -= 1.0 + 0.16 * self.rng.both();
                    self.dir = -self.dir;
                }
                way = speed_to * 2.0 * st.trem_rate.max(3.0) * 2.4;
                target *= 1.25;
            }
            Stroke::Pluck | Stroke::Snap | Stroke::Strike => x = 0.0,
        }
        if self.turning > 0.0 {
            self.turning -= dt / turn_time;
            way = 2.0 * speed_to / turn_time;
            x *= 0.85;
        }
        if let Some(s) = &mut self.stopping {
            *s += dt;
            let time = if st.on_string { 0.018 } else { (0.05 + 3.0 / f) * (0.4 + st.release) };
            target = 0.0;
            way = speed_to / time;
            if st.on_string {
                lifted = *s > 0.07;
            } else {
                x *= (1.0 - *s / time).max(0.0);
                lifted = *s >= time;
            }
        }
        if !lifted && self.stroke.is_bowed() {
            self.travel += self.speed.abs() * dt;
            if self.stroke == Stroke::Long && st.hair > 0.0 && self.travel > k.bow * st.hair * (1.0 + 0.2 * self.own[3]) && self.down {
                self.dir = -self.dir;
                self.travel = 0.0;
                self.turning = 1.0;
            }
        }
        if lifted {
            x = 0.0;
        }
        let speed_was = self.speed;
        self.speed += (target - self.speed).clamp(-way * dt, way * dt);
        let force_was = self.force;
        let rub = (st.rosin.stick - st.rosin.slip).max(0.1) * 2.0;
        let full = if self.stroke == Stroke::Scrape { 0.45 } else { 1.0 } * x * speed_to / place / rub;
        if t <= dt * 1.5 && self.force == 0.0 && self.stroke.is_bowed() {
            self.force = 0.4 * full;
        }
        self.force += (full - self.force) * glide(if full < self.force { 0.012 } else { (on * 0.5).max(0.002) }, per);
        if x == 0.0 && self.force < 0.02 * speed_to / place {
            self.force = 0.0;
        }
        let bowed = self.force > 0.0;
        let rosin = Rosin {
            speed: 0.02 + 0.4 * speed_to,
            stick: if self.stroke == Stroke::Scrape { mix(st.rosin.slip, st.rosin.stick, 0.45) } else { st.rosin.stick },
            ..st.rosin
        };

        // The bow makes a fast but thin string loud or not: only the ratio of speed and place counts.
        let loud = db(-(1.0 - e) * st.range) * place / speed_to;
        self.round = 0.0;
        let sliding = self.slide.moves();
        for (j, c) in self.cords.iter_mut().enumerate() {
            if !c.awake {
                continue;
            }
            let mine = j == self.cur;
            let fast = rate * c.os as f32;
            let wanted = if mine { fast / f } else { c.period };
            if c.period <= 0.0 || (mine && self.t <= dt * 1.5) {
                c.period = wanted;
            }
            let bow = mine && bowed;
            // A touched harmonic and a sliding finger let less treble through.
            let veil = if mine && st.harmonic > 1 {
                0.45
            } else if mine && sliding && self.slide.time > 0.05 {
                0.75
            } else {
                1.0
            };
            let edge = k.gleam
                * st.gleam
                * (f / 440.0).max(0.02).sqrt()
                * veil
                * (1.0 - 0.06 * (k.strings.len() - 1 - c.string.min(k.strings.len() - 1)) as f32);
            let seconds = c.period / fast;
            let keep = if bow { 0.996 } else { 10f32.powf(-1.5 * seconds / c.fade.max(0.01)) };
            c.loss = Loss {
                keep,
                bridge: low(edge * 1.25, fast),
                finger: low(edge * 0.8, fast),
                roll: 0.25,
                unwind: glide(0.08 * seconds, fast),
                stiff: 0.8,
            };
            if bow && self.stroke.is_bowed() {
                c.gain_to = loud;
                if self.t <= dt * 1.5 {
                    c.gain = loud;
                }
                // What rings when the bow has gone.
                c.fade = if self.down {
                    (if open { k.ring.1 } else { k.ring.0 }) * st.ring
                } else if open {
                    0.5 * st.ring.min(2.0)
                } else {
                    0.13 * (0.5 + st.release)
                } * (300.0 / f).powf(0.3).clamp(0.6, 2.0);
            }
            c.delay = BowedString::filter_delay(&c.loss, wanted);
            c.from = c.period;
            c.step = (wanted - c.from) / (n * c.os) as f32;
            c.period = wanted;
            c.gain_step = (c.gain_to - c.gain) * glide(0.02, per) / n as f32;
            let round = 1.05 * c.from.max(wanted);
            c.s.fit(round, place);
            self.round = self.round.max(round);
        }

        // The hair itself hisses, and every instrument has its own voice.
        if self.voice != Some(k.strings[0]) {
            self.voice = Some(k.strings[0]);
            self.body.tune((900.0 + 260.0 * self.own[3]) * (wright_dsp::hz(k.strings[0] as f32) / 196.0).sqrt(), 1.6, rate);
        }
        let main = &self.cords[self.cur];
        self.work = Work {
            n: slice,
            bowed,
            place,
            rosin,
            rough: st.rough,
            level,
            speed: speed_was,
            speed_step: (self.speed - speed_was) / n as f32,
            force: force_was,
            force_step: (self.force - force_was) / n as f32,
            steady: bowed
                && t > 0.12 + 8.0 / f
                && !sliding
                && st.trill == 0
                && self.turning <= 0.0
                && self.stopping.is_none()
                && self.speed.abs() > 0.4 * speed_to,
            nose: 0.55 * self.own[0].clamp(-0.6, 0.9),
            bright: corner((k.gleam * 0.17 * 11f32.powf(e)).min(rate * 0.45), rate),
            hiss: if bowed {
                st.hiss * k.noise * self.speed.abs() / speed_to.max(1e-3) * db(-(1.0 - e) * st.range * 0.8) * 0.018
            } else {
                0.0
            },
        };
        let bank = bowed && main.awake && main.os == 1 && self.click.0 <= 1e-5;
        self.ahead = far > 1 && bank;
        bank
    }

    /// Whether this player can plan two slices at once: nothing new begins or ends just now.
    pub fn is_settled(&self) -> bool {
        self.act.is_none() && self.t > 0.04 && self.stopping.is_none() && self.work.bowed
    }

    /// Goes on with the plan of the slice before, if it was made for two. Hands are slow, and in a
    /// large group this saves almost half of the thinking.
    pub fn coast(&mut self, n: usize, level: f32) -> bool {
        if !self.ahead || self.act.is_some() {
            return false;
        }
        self.ahead = false;
        let w = &mut self.work;
        w.speed += w.speed_step * w.n as f32;
        w.force += w.force_step * w.n as f32;
        for c in self.cords.iter_mut().filter(|c| c.awake) {
            c.from += c.step * (w.n * c.os) as f32;
        }
        (w.n, w.level) = (n, level);
        true
    }

    /// Lets the strings swing one after the other; the one under the bow only if `all`.
    fn pull(&mut self, sum: &mut [f32], all: bool) -> bool {
        let w = self.work;
        let mut any = false;
        for (j, c) in self.cords.iter_mut().enumerate() {
            let mine = j == self.cur;
            if !c.awake || (mine && !all) {
                continue;
            }
            let bow = mine && w.bowed;
            let mut p = c.from;
            let mut top = 0f32;
            for (i, out) in sum.iter_mut().enumerate() {
                let touch = if bow {
                    Touch { speed: w.speed + w.speed_step * i as f32, force: (w.force + w.force_step * i as f32).max(1e-6), rough: w.rough }
                } else {
                    Touch::default()
                };
                let mut y = 0.0;
                for _ in 0..c.os {
                    p += c.step;
                    let new = c.s.tick(p * c.s.ear - c.delay, p, w.place, &touch, &w.rosin, &c.loss, &mut self.rng);
                    // Halving the rate: a short average takes away what would fold back.
                    y += if c.os == 2 { 0.25 * (new + c.last) } else { new };
                    c.last = new;
                }
                c.gain += c.gain_step;
                let y = y * c.gain;
                top = top.max(y.abs());
                *out += y;
            }
            if bow && w.steady {
                c.s.tune((5.0 * c.period).max(700.0));
            } else {
                c.s.forget();
            }
            any |= top > 3e-6;
            if top < 3e-6 && !bow && c.s.is_quiet() {
                c.awake = false;
                c.s.clear();
            }
            if mine {
                self.level = self.level * 0.9 + 0.1 * top;
            }
        }
        any
    }

    /// The string that rings on after the bow has crossed over.
    pub fn others(&mut self, sum: &mut [f32]) {
        self.pull(sum, false);
    }

    /// Gives the string under the bow to a bank of eight.
    pub fn sit_down(&mut self) -> Seat<'_> {
        let w = self.work;
        let c = &mut self.cords[self.cur];
        let l = c.loss;
        let aim = Aim {
            from: c.from,
            step: c.step,
            ear: c.s.ear,
            delay: c.delay,
            place: w.place,
            speed: w.speed,
            speed_step: w.speed_step,
            force: w.force,
            force_step: w.force_step,
            rough: w.rough,
            stick: w.rosin.stick,
            slip: w.rosin.slip,
            turn: w.rosin.speed,
            keep: l.keep,
            bridge: l.bridge,
            finger: l.finger,
            roll: l.roll,
            stiff: l.stiff,
            unwind: l.unwind,
            gain_step: c.gain_step,
            bright: w.bright,
            hiss: w.hiss,
            nose: w.nose,
            left: self.at.0 * w.level,
            right: self.at.1 * w.level,
        };
        let gain = c.gain;
        let (nut, bridge, mut s) = c.s.lend();
        (s.gain, s.seed, s.dull, s.soft, s.hair, s.body) = (gain, self.grain, self.dull.0, self.soft.0, self.hiss.0, self.body);
        Seat { nut, bridge, s, aim }
    }

    pub fn stand_up(&mut self, s: &Swing, at: [usize; 2]) {
        let steady = self.work.steady;
        let c = &mut self.cords[self.cur];
        c.s.take_back(s, at);
        c.gain = s.gain;
        c.last = s.low[0];
        if steady {
            c.s.tune((5.0 * c.period).max(700.0));
        } else {
            c.s.forget();
        }
        (self.grain, self.dull.0, self.soft.0, self.hiss.0, self.body) = (s.seed, s.dull, s.soft, s.hair, s.body);
        self.level = self.level * 0.9 + 0.1 * s.top;
    }

    /// Plays what was aimed at and adds it to both sides.
    pub fn play(&mut self, l: &mut [f32], r: &mut [f32]) {
        let w = self.work;
        let mut sum = [0f32; SLICE];
        let any = self.pull(&mut sum[..w.n], true);
        for i in 0..w.n {
            let white = self.rng.both();
            let mut x = self.dull.low(sum[i], w.bright);
            x = self.soft.low(x, w.bright);
            x += self.hiss.high(white, HAIR) * w.hiss;
            if self.click.0 > 1e-5 {
                x += self.click.2.low(white, 0.30) * self.click.0;
                self.click.0 *= self.click.1;
            }
            let y = x + w.nose * self.body.tick(x);
            l[i] += y * self.at.0 * w.level;
            r[i] += y * self.at.1 * w.level;
        }
        self.body.settle();
        if !any && !w.bowed && self.act.is_none() && !(self.down && self.stroke.is_bowed() && self.t < 0.5) {
            self.busy = false;
            self.down = false;
            self.stopping = None;
            self.level = 0.0;
        }
    }

    /// Whether this player would hardly be missed.
    pub fn is_free(&self) -> bool {
        !self.busy || (!self.down && self.act.is_none())
    }

    pub fn loudness(&self) -> f32 {
        soft(self.level * 3.0)
    }
}

//! One player: breath, tongue, lips and fingers.

use super::bank::Aim;
use super::kinds::Kind;
use super::pipe::{Blow, Family, Pipe, low};
use crate::lanes::{Moves, Tuned};
use crate::line::Line;
use crate::player::{Slide, Sway, TRILL_STEPS};
use wright_dsp::crew::Member;
use wright_dsp::{Rng, corner, db, glide, mix, soft, span};

pub const TONGUES: &[&str] = &["By touch", "Soft", "Firm", "Short", "Breath alone", "Slap", "Flutter", "Repeated", "Only air"];
pub const ENDINGS: &[&str] = &["Just ends", "Falls", "Falls far", "Rises", "Drops"];

/// Trills as in the other plugins of this crate, and behind them what fingers add by themselves.
pub const TRILLS: &[&str] = &[
    "Off",
    "Half tone",
    "Whole tone",
    "Minor third",
    "Major third",
    "Fourth",
    "Grace from above",
    "Grace from below",
    "Mordent",
    "Turn",
    "Roll",
    "Wedding shake",
    "Slow swing",
];
const SWING: usize = 12;

/// Lengths and half tones of the little notes, before the tone stands on its own key.
fn little(trill: usize) -> &'static [(f32, f32)] {
    match trill {
        6 => &[(1.0, 2.0)],
        7 => &[(1.0, -2.0)],
        8 => &[(1.0, 0.0), (1.0, 2.0)],
        9 => &[(1.0, 2.0), (1.0, 0.0), (1.0, -1.0)],
        10 => &[(2.6, 0.0), (0.6, 3.0), (2.6, 0.0), (0.6, -2.0)],
        11 => &[(0.8, 1.0), (0.8, 0.0), (0.8, 1.0), (0.8, 0.0), (0.8, 1.0), (0.8, 0.0), (1.2, -2.0)],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tongue {
    Soft,
    Firm,
    Short,
    Breath,
    Slap,
    Flutter,
    Repeat,
    Air,
}

/// The knobs, read once per slice for all players.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f32,
    pub voice: f32,
    pub bright: f32,
    pub reed: f32,
    pub bore: f32,
    pub attack: f32,
    pub release: f32,
    pub air: f32,
    pub growl: f32,
    pub growl_step: f32,
    pub flutter: f32,
    pub over: f32,
    pub keys: f32,
    pub repeat: f32,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vib_delay: f32,
    pub vib_kind: f32,
    pub wild: f32,
    pub scoop: f32,
    pub ending: usize,
    pub end_time: f32,
    pub trill: usize,
    pub trill_rate: f32,
    /// Whether there is time for little notes.
    pub adorn: bool,
    pub range: f32,
    pub scatter: f32,
    pub near: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Start { key: f32, vel: f32, tongue: Tongue },
    Slide { key: f32, vel: f32, time: f32 },
    Stop,
}

#[derive(Clone)]
pub struct Player {
    pub(super) aim: Aim,
    pub(super) line: Line,
    pub(super) pipe: Pipe,
    pub note: usize,
    pub busy: bool,
    pub down: bool,
    wait: f32,
    act: Option<Act>,
    tongue: Tongue,
    t: f32,
    /// Seconds since the fingers moved.
    moved: f32,
    vel: f32,
    e: f32,
    press: f32,
    ending: Option<f32>,
    pub slide: Slide,
    sway: Sway,
    upper: bool,
    trill_t: f32,
    /// Little notes are played before this one, and how many of them have been.
    adorn: bool,
    step: u8,
    beat: f32,
    pub(super) growl: f32,
    pub rng: Rng,
    own: [f32; 4],
    pub(super) form: [Moves; 3],
    pub(super) out: [f32; 3],
    pub(super) wind: Moves,
    pub(super) click: (f32, Moves),
    pub(super) last: f32,
    /// Times the tube is calculated per sample, and whether that is to be chosen anew.
    os: usize,
    choose: bool,
    pub at: (f32, f32),
    pub cents: f32,
    pub level: f32,
    /// The wave in the tube, in samples.
    pub round: f32,
}

impl Member for Player {
    fn follow(&mut self, old: &Self) {
        macro_rules! same {
            ($($name:ident),*) => {
                let Self { line, $($name),* } = old;
                self.line.follow(line);
                $(self.$name = *$name;)*
            };
        }
        same!(
            aim, pipe, note, busy, down, wait, act, tongue, t, moved, vel, e, press, ending, slide, sway, upper, trill_t, adorn, step,
            beat, growl, rng, own, form, out, wind, click, last, os, choose, at, cents, level, round
        );
    }
}

impl Player {
    pub fn new(seed: u32, longest: usize) -> Self {
        let mut rng = Rng::new(seed * 13 + 5);
        let own = [rng.bell(), rng.bell(), rng.bell(), rng.bell()];
        Self {
            aim: Aim::default(),
            line: Line::new(longest),
            pipe: Pipe::new(),
            note: 0,
            busy: false,
            down: false,
            wait: 0.0,
            act: None,
            tongue: Tongue::Soft,
            t: 0.0,
            moved: 1.0,
            vel: 0.5,
            e: 0.0,
            press: 0.0,
            ending: None,
            slide: Slide::default(),
            sway: Sway::new(&mut rng),
            upper: false,
            trill_t: 0.0,
            adorn: false,
            step: 0,
            beat: 0.0,
            growl: 0.0,
            own,
            form: [[0.0; 2]; 3],
            out: [0.0; 3],
            wind: [0.0; 2],
            click: (0.0, [0.0; 2]),
            last: 0.0,
            os: 1,
            choose: true,
            at: (0.7, 0.7),
            cents: 0.0,
            level: 0.0,
            round: 0.0,
            rng,
        }
    }

    pub fn silence(&mut self) {
        self.line.clear();
        self.pipe.clear();
        self.form = [[0.0; 2]; 3];
        self.busy = false;
        self.down = false;
        self.act = None;
        self.press = 0.0;
        self.ending = None;
        self.level = 0.0;
        self.click.0 = 0.0;
    }

    pub fn plan(&mut self, act: Act, wait: f32, st: &Style, learned: &mut [f32; 128]) {
        if let Some(old) = self.act.take() {
            self.perform(old, st, learned);
        }
        self.busy = true;
        if !matches!(act, Act::Stop) {
            self.down = true;
        }
        if wait <= 0.0005 {
            self.perform(act, st, learned);
        } else {
            self.act = Some(act);
            self.wait = wait;
        }
    }

    fn perform(&mut self, act: Act, st: &Style, learned: &mut [f32; 128]) {
        match act {
            Act::Start { key, vel, tongue } => {
                self.slide.jump(key - 2.0 * st.scoop);
                if st.scoop != 0.0 {
                    self.slide.go(key, 0.06 + 0.15 * st.scoop.abs());
                }
                self.pipe.ear = learned[(key as usize).min(127)];
                self.pipe.forget();
                self.tongue = tongue;
                self.vel = vel;
                self.t = 0.0;
                self.moved = 0.0;
                self.beat = 0.0;
                self.choose = true;
                self.ending = None;
                self.upper = false;
                self.trill_t = 0.0;
                (self.adorn, self.step) = (st.adorn, 0);
                self.press *= if self.level > 0.001 { 0.25 } else { 0.0 };
                self.sway.restart(&mut self.rng);
                self.down = true;
                let hit = match tongue {
                    Tongue::Slap => 2.6,
                    Tongue::Firm | Tongue::Short => 0.35,
                    _ => 0.22,
                };
                self.click.0 = hit * (0.4 + 0.6 * vel);
            }
            Act::Slide { key, vel, time } => {
                self.down = true;
                self.ending = None;
                self.vel = vel;
                self.upper = false;
                (self.adorn, self.step) = (st.adorn, 0);
                self.moved = 0.0;
                self.pipe.forget();
                self.slide.go(key, time);
                self.click.0 = 0.35 * (0.5 + 0.5 * vel);
            }
            Act::Stop => {
                self.down = false;
                self.ending = Some(0.0);
                let key = (self.slide.target() as usize).min(127);
                learned[key] += (self.pipe.ear - learned[key]) * 0.7;
                let (far, time) = [(0.0, 0.0), (-6.0, 0.30), (-13.0, 0.75), (5.0, 0.35), (-1.5, 0.12)][st.ending.min(4)];
                if far != 0.0 {
                    self.slide.go(self.slide.now() + far, time * st.end_time);
                } else {
                    self.click.0 = 0.15;
                }
            }
        }
    }

    /// Decides what this player does in the next `n` samples; the bank then plays them. `e` is how
    /// loud it should be, 0 to 1.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn prepare(
        &mut self,
        n: usize,
        e: f32,
        level: f32,
        bend: f32,
        k: &Kind,
        st: &Style,
        hz: impl Fn(f32) -> f32,
        rate: f32,
        learned: &mut [f32; 128],
    ) {
        let dt = n as f32 / rate;
        let per = rate / n as f32;
        if let Some(act) = self.act {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.act = None;
                self.perform(act, st, learned);
            }
        }
        self.t += dt;
        self.moved += dt;
        let t = self.t;
        self.e += (e - self.e) * if t <= dt * 1.5 { 1.0 } else { glide(0.022, per) };
        let e = self.e.clamp(0.0, 1.0);

        // Fingers.
        let mut above = 0.0;
        // Whether the tone stands on its key, so that the player can hear if it is in tune.
        let mut stands = st.trill == 0;
        if st.trill >= TRILL_STEPS.len() {
            let (mut left, mut step) = (self.moved * st.trill_rate / 0.42, 0);
            if st.trill == SWING {
                let t = self.moved - 0.25;
                above = span(t, 0.0, 0.5, 0.0, 0.6) * (std::f32::consts::TAU * 0.32 * st.trill_rate * t.max(0.0)).sin();
            } else if self.adorn {
                for (long, half) in little(st.trill) {
                    if left < *long {
                        above = *half;
                        break;
                    }
                    left -= long;
                    step += 1;
                }
                stands = step as usize == little(st.trill).len() && left > 0.5;
            } else {
                stands = true;
            }
            if step != self.step {
                self.step = step;
                self.click.0 = self.click.0.max(0.18);
            }
        } else if st.trill > 0 && self.down {
            self.trill_t += dt * st.trill_rate;
            if self.trill_t >= 0.5 {
                self.trill_t -= 0.5 * (1.0 + 0.10 * self.rng.both());
                self.upper = !self.upper;
                self.click.0 = self.click.0.max(0.18);
            }
        }
        if self.upper {
            above = TRILL_STEPS[st.trill.min(5)];
        }
        let shake = if !self.down {
            0.0
        } else {
            span(t, st.vib_delay * 0.6, st.vib_delay * 0.6 + 0.02, 0.0, 1.0) * st.vib_depth * (0.55 + 0.7 * e)
        };
        let (wave, drift) = self.sway.step(dt, st.vib_rate * k.vibrato.0, shake, 0.10 + st.vib_delay * 0.5, st.wild, &mut self.rng);
        let mut now = self.slide.step(dt);
        if self.ending.is_some() && st.ending > 0 && st.ending < 4 {
            // Falls run down over the keys.
            now = mix(now, now.round(), 0.7);
        }
        // Breath and lips share the vibrato.
        let lips = mix(1.3, 0.25, st.vib_kind.max(k.vibrato.2 * (1.0 - st.vib_kind)));
        // A tone is a little low until it stands.
        let settle = -14.0 * (-t / (0.6 * k.start)).exp();
        let cents = wave * k.vibrato.1 * lips + drift * 0.8 + self.own[0] * st.scatter + self.cents + settle + 2.0 * (e - 0.5);
        let f = (hz(now + above + bend) * (cents / 1200.0).exp2()).clamp(12.0, rate * 0.16);
        let breath = wave * mix(0.35, 1.5, st.vib_kind) * k.vibrato.2;

        // Breath and tongue.
        let start = k.start * 2f32.powf(1.6 - 3.2 * st.attack) * (300.0 / f).clamp(0.55, 1.8).sqrt();
        let (mut target, mut rise) = (1.0f32, start);
        // A tongue lets go of a reed, which then needs a few rounds; the tube of a flute is slow itself.
        let quick = if matches!(k.family, Family::Reed | Family::Cone) { 0.9 } else { 0.4 };
        let mut chiff = 0.0;
        match self.tongue {
            Tongue::Soft => chiff = 0.5,
            Tongue::Firm => {
                rise *= quick;
                chiff = 1.2;
                target = 1.0 + 0.45 * (-t / 0.07).exp();
            }
            Tongue::Short => {
                rise *= quick;
                chiff = 1.0;
                target = if t < 0.075 + 1.2 * start { 1.15 } else { 0.0 };
                if target == 0.0 {
                    rise = 0.018;
                }
            }
            Tongue::Breath => {
                rise *= 3.2;
                chiff = 0.8;
            }
            Tongue::Slap => {
                rise *= 0.25;
                chiff = 0.4;
                target = (-t / 0.11).exp() * 1.3;
            }
            Tongue::Flutter => {}
            Tongue::Repeat => {
                self.beat += dt * st.repeat;
                let b = self.beat.fract();
                rise *= 0.45;
                chiff = 0.8;
                target = if b < 0.72 { 1.05 } else { 0.0 };
                if target == 0.0 {
                    rise = 0.010;
                }
            }
            Tongue::Air => {}
        }
        if let Some(s) = &mut self.ending {
            *s += dt;
            let time = if st.ending > 0 { [0.0, 0.30, 0.75, 0.35, 0.12][st.ending.min(4)] * st.end_time } else { 0.0 };
            target *= if time > 0.0 { (1.0 - *s / time).max(0.0).powf(0.8) } else { 0.0 };
            rise = if time > 0.0 && *s < time { 0.02 } else { 0.012 + 0.11 * st.release };
        }
        let was = self.press;
        self.press += (target - self.press) * glide(rise * if target > self.press { 0.55 } else { 1.0 }, per);
        let flutter = if self.tongue == Tongue::Flutter { st.flutter.max(0.75) } else { st.flutter };
        // While fingers change, the tube has two lengths for a moment.
        let gap = if self.moved < 0.03 && t > 0.05 { 1.0 - 0.45 * (std::f32::consts::PI * (self.moved / 0.03)).sin() } else { 1.0 };

        if self.choose {
            // Whoever plays alone, and high notes, are calculated twice as finely. Low notes in a
            // section have so many samples in a round that nobody hears the difference.
            self.choose = false;
            let limit = match k.family {
                Family::Jet | Family::Closed => 600.0,
                Family::Reed => 350.0,
                Family::Cone => 560.0,
            };
            let os = if rate < 60_000.0 && (level > 0.99 || f > limit) { 2 } else { 1 };
            if os != self.os && self.level < 0.002 {
                self.line.clear();
                self.pipe.clear();
                self.os = os;
            }
        }
        let os = self.os;
        let fast = rate * os as f32;
        let period = fast / f;
        let up = (f / 440.0).max(0.05);
        let loud = db(-(1.0 - e) * st.range);
        let air = st.air * k.air;
        let over = (st.over
            + if matches!(k.family, Family::Jet | Family::Closed) { 0.40 * chiff * (-t / 0.018).exp() * k.jump } else { 0.0 })
        .clamp(0.0, 1.0);
        let only_air = self.tongue == Tongue::Air;
        let hissy = air * (1.0 + 2.5 * chiff * (-t / 0.03).exp());
        let hard = 2f32.powf(st.reed);
        let (mut blow, delay, scale) = match k.family {
            Family::Jet | Family::Closed => {
                let end = low(k.end * st.bore * up.powf(0.55) * (0.75 + 0.6 * e), fast);
                let keep = if self.down { 0.90 } else { 0.84 };
                // The tongue sets the tone off, and so do the fingers in a slur.
                let fresh = 1.2 * (-t / 0.03).exp() + if t > 0.05 { 0.5 * (-self.moved / 0.03).exp() } else { 0.0 };
                let b = Blow {
                    press: 1.0,
                    noise: hissy * mix(0.10, 0.045, e),
                    drive: mix(1.0, 2.6, e) * hard,
                    offset: k.shape * mix(0.75, 1.0, e),
                    over: over - 0.6 * (1.0 - over),
                    seed: if fresh > 0.01 { fresh } else { 0.0 },
                    lips: 0.80,
                    edges: (0.0, 0.0),
                    cut: end,
                    keep,
                };
                (b, Pipe::end_delay(end, period), 0.030)
            }
            Family::Reed => {
                let end = low(k.end * st.bore * up.powf(0.35), fast);
                let first = 0.35 * (-t / 0.035).exp();
                // In high notes the lips press harder, or the reed would come too late for them.
                let reed = 2300.0 * hard.sqrt() + 3.0 * (f - 600.0).max(0.0);
                let b = Blow {
                    press: (mix(0.46, 0.92, e) + first) * mix(1.0, 0.92, 1.0 - gap),
                    noise: hissy * 0.05,
                    drive: 0.0,
                    offset: 0.0,
                    over,
                    seed: 0.0,
                    lips: k.shape * mix(0.85, 1.2, e) * hard.sqrt(),
                    edges: ((std::f32::consts::TAU * reed / fast).min(0.9), 1.0),
                    cut: end,
                    keep: if self.down { 0.95 } else { 0.8 },
                };
                (b, Pipe::end_delay(end, period) + 0.062 / reed * fast, 4.4 / (0.5 + b.press))
            }
            Family::Cone => {
                let end = low(k.end * 1.4 * st.bore * up.powf(0.3), fast);
                let shut = (k.shape * 0.001 / st.size * f).clamp(0.05, 0.46);
                let soft_edge = mix(0.95, 0.16, e.powf(0.8)) / hard;
                let least = 2.2 / (shut * period);
                let b = Blow {
                    press: 1.0,
                    noise: hissy * 0.10,
                    drive: 0.0,
                    offset: 0.0,
                    over,
                    seed: 0.0,
                    lips: shut,
                    edges: ((soft_edge * 0.75).clamp(least, 1.0), (soft_edge * 1.25).clamp(least, 1.3)),
                    cut: end,
                    keep: 0.45,
                };
                (b, Pipe::end_delay(end, period), 0.40 / shut.sqrt())
            }
        };
        if only_air {
            blow.drive *= 0.25;
            blow.lips *= if k.family == Family::Cone { 1.0 } else { 0.35 };
        }
        self.round = period * 1.12;
        self.line.fit(self.round as usize + 2);
        let size = st.size;
        let blown = air
            * self.press.min(1.5)
            * if matches!(k.family, Family::Jet | Family::Closed) { mix(0.007, 0.035, e) } else { mix(0.016, 0.070, e) }
            * (0.5 + 0.8 * st.near)
            * if only_air { 3.0 } else { 1.0 }
            * (1.0 + 1.6 * chiff * (-t / 0.035).exp());
        let shine = db(breath * 2.6);
        self.aim = Aim {
            fine: os,
            was,
            rise: self.press - was,
            gap,
            growl_f: f * (st.growl_step / 12.0).exp2(),
            flutter,
            beat_f: 24.0 + 2.5 * self.own[1],
            period,
            delay,
            blow,
            wide: (low(5400.0, fast), low(14.0, fast)),
            listens: self.down
                && !self.slide.moves()
                && stands
                && st.growl < 0.05
                && over < 0.05
                && t > 0.12
                && !only_air
                && self.press > 0.6,
            bells: std::array::from_fn(|j| {
                let (hz, d, q) = k.formants[j];
                (
                    Tuned::q((hz / size * (1.0 + 0.02 * self.own[j])).min(rate * 0.4), q * 1.4, rate),
                    db(d * st.voice * (0.6 + 0.6 * e)) - 1.0,
                )
            }),
            body: corner(if k.family == Family::Cone { k.end } else { 60.0 }, rate),
            treble: corner((mix(k.gleam.0, k.gleam.1, e.powf(1.2)) * 2f32.powf(st.bright * 1.5) * up.powf(0.25)).min(rate * 0.45), rate),
            wind: Tuned::q((k.hiss / size).min(rate * 0.4), 0.8, rate),
            blown,
            paper: k.paper,
            moving: k.moving,
            click: Tuned::q((1500.0 / size * (1.0 + 0.2 * self.own[2])).min(rate * 0.4), 2.2, rate),
            keys: k.keys * st.keys * (0.3 + 0.9 * st.near) * 0.12 + if self.tongue == Tongue::Slap && t < 0.05 { 0.25 } else { 0.0 },
            fade: (-1.0 / (0.007 * rate)).exp(),
            gain: scale * k.gain * loud * shine * if only_air { 0.5 } else { 1.0 },
            left: self.at.0 * level,
            right: self.at.1 * level,
        };
    }

    /// Ends a slice whose loudest sample was `top`.
    pub(super) fn rest(&mut self, top: f32) {
        if self.aim.listens {
            self.pipe.tune((8.0 * self.aim.period).max(900.0));
        } else {
            self.pipe.forget();
        }
        self.level = self.level * 0.9 + 0.1 * top;
        if !self.down && self.act.is_none() && self.press < 1e-3 && top < 2e-5 {
            self.silence();
        }
    }

    pub fn is_free(&self) -> bool {
        !self.busy || (!self.down && self.act.is_none())
    }

    pub fn loudness(&self) -> f32 {
        soft(self.level * 3.0)
    }

    pub fn pressure(&self) -> f32 {
        self.press
    }
}

//! One player: breath, tongue, lips and fingers.

use super::kinds::Kind;
use super::pipe::{Blow, Family, Pipe, low};
use crate::player::sine;
use crate::player::{Slide, Sway, TRILL_STEPS};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, soft, span};

pub const TONGUES: &[&str] = &["By touch", "Soft", "Firm", "Short", "Breath alone", "Slap", "Flutter", "Repeated", "Only air"];
pub const ENDINGS: &[&str] = &["Just ends", "Falls", "Falls far", "Rises", "Drops"];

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
    pipe: Pipe,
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
    beat: f32,
    growl: f32,
    pub rng: Rng,
    own: [f32; 4],
    form: [Svf; 3],
    out: [Pole; 3],
    wind: (Svf, Pole),
    click: (f32, f32, Svf),
    last: f32,
    /// Times the tube is calculated per sample, and whether that is to be chosen anew.
    os: usize,
    choose: bool,
    pub at: (f32, f32),
    pub cents: f32,
    pub level: f32,
}

impl Player {
    pub fn new(seed: u32, longest: usize) -> Self {
        let mut rng = Rng::new(seed * 13 + 5);
        let own = [rng.bell(), rng.bell(), rng.bell(), rng.bell()];
        Self {
            pipe: Pipe::new(longest),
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
            beat: 0.0,
            growl: 0.0,
            own,
            form: [Svf::default(); 3],
            out: [Pole(0.0); 3],
            wind: (Svf::default(), Pole(0.0)),
            click: (0.0, 0.0, Svf::default()),
            last: 0.0,
            os: 1,
            choose: true,
            at: (0.7, 0.7),
            cents: 0.0,
            level: 0.0,
            rng,
        }
    }

    pub fn silence(&mut self) {
        self.pipe.clear();
        self.form = [Svf::default(); 3];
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

    /// Adds this player to both sides. `e` is how loud it should be, 0 to 1.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn render(
        &mut self,
        l: &mut [f32],
        r: &mut [f32],
        e: f32,
        level: f32,
        bend: f32,
        k: &Kind,
        st: &Style,
        hz: impl Fn(f32) -> f32,
        rate: f32,
        learned: &mut [f32; 128],
    ) {
        let n = l.len();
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
        if st.trill > 0 && self.down {
            self.trill_t += dt * st.trill_rate;
            if self.trill_t >= 0.5 {
                self.trill_t -= 0.5 * (1.0 + 0.10 * self.rng.both());
                self.upper = !self.upper;
                self.click.0 = self.click.0.max(0.18);
            }
        }
        let above = if self.upper { TRILL_STEPS[st.trill.min(5)] } else { 0.0 };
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
        let over = (st.over + if matches!(k.family, Family::Jet | Family::Closed) { 0.40 * chiff * (-t / 0.018).exp() } else { 0.0 })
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
        let mut raw = [0f32; wright_core::SLICE];
        let growl_f = f * (st.growl_step / 12.0).exp2();
        let beat_f = 24.0 + 2.5 * self.own[1];
        self.pipe.fit(period);
        let wide = (low(5400.0, fast), low(14.0, fast));
        for (i, y) in raw[..n].iter_mut().enumerate() {
            let p = was + (self.press - was) * (i + 1) as f32 / n as f32;
            // The voice of the player, and the tip of the tongue, cut into the air stream.
            self.growl += dt / n as f32;
            let mut cut = 1.0;
            if st.growl > 0.0 {
                let v = sine((self.growl * growl_f).fract());
                cut *= 1.0 + st.growl * (0.55 * v + 0.35 * v * v * v - 0.2);
            }
            if flutter > 0.0 {
                let v = sine((self.growl * beat_f).fract());
                cut *= 1.0 - flutter * 0.75 * (0.5 - 0.5 * v).powi(2);
            }
            let mut b = blow;
            if k.family == Family::Reed {
                b.press *= (p * gap).min(1.3).sqrt() * (0.6 + 0.4 * cut);
            } else {
                b.press *= p * gap * (0.5 + 0.5 * cut);
            }
            let mut sum = 0.0;
            for _ in 0..os {
                let new = self.pipe.tick(k.family, period, delay, &b, wide, &mut self.rng);
                sum += if os == 2 { 0.25 * (new + self.last) } else { new };
                self.last = new;
            }
            *y = sum * (0.35 + 0.65 * cut) * if k.family == Family::Reed { p.min(1.4) } else { 1.0 };
        }
        if self.down && !self.slide.moves() && st.trill == 0 && st.growl < 0.05 && over < 0.05 && t > 0.12 && !only_air && self.press > 0.6
        {
            self.pipe.tune((8.0 * period).max(900.0));
        } else {
            self.pipe.forget();
        }

        // What leaves the tube: treble rather than bass, coloured by the shape of the instrument.
        let size = st.size;
        let treble = corner((mix(k.gleam.0, k.gleam.1, e.powf(1.2)) * 2f32.powf(st.bright * 1.5) * up.powf(0.25)).min(rate * 0.45), rate);
        let bells: [(Tune, f32); 3] = std::array::from_fn(|j| {
            let (hz, d, q) = k.formants[j];
            (Tune::q((hz / size * (1.0 + 0.02 * self.own[j])).min(rate * 0.4), q * 1.4, rate), db(d * st.voice * (0.6 + 0.6 * e)) - 1.0)
        });
        let body = corner(if k.family == Family::Cone { k.end } else { 60.0 }, rate);
        let wind = Tune::q((k.hiss / size).min(rate * 0.4), 0.8, rate);
        let blown = air
            * self.press.min(1.5)
            * if matches!(k.family, Family::Jet | Family::Closed) { mix(0.007, 0.035, e) } else { mix(0.016, 0.070, e) }
            * (0.5 + 0.8 * st.near)
            * if only_air { 3.0 } else { 1.0 }
            * (1.0 + 1.6 * chiff * (-t / 0.035).exp());
        let click = Tune::q((1500.0 / size * (1.0 + 0.2 * self.own[2])).min(rate * 0.4), 2.2, rate);
        let fade = (-1.0 / (0.007 * rate)).exp();
        let keys = k.keys * st.keys * (0.3 + 0.9 * st.near) * 0.12 + if self.tongue == Tongue::Slap && t < 0.05 { 0.25 } else { 0.0 };
        let shine = db(breath * 2.6);
        let g = scale * k.gain * loud * shine * if only_air { 0.5 } else { 1.0 };
        let mut top = 0f32;
        for i in 0..n {
            let white = self.rng.both();
            let mut x = raw[i];
            x = match k.family {
                // Radiation rises with the pitch until the corner of the open holes.
                Family::Cone => self.out[0].high(x, body),
                Family::Reed => x * 1.0,
                _ => x + 0.6 * self.out[0].high(x, treble),
            };
            let dry = x;
            for (s, (t, g)) in self.form.iter_mut().zip(&bells) {
                x += g * s.tick(dry, t).band;
            }
            x = self.out[1].low(x, treble);
            x = self.out[2].low(x, treble.max(0.5));
            let mut y = x * g;
            y += self.wind.0.tick(white, &wind).band * blown;
            if self.click.0 > 1e-4 {
                y += self.click.2.tick(white * self.click.0, &click).band * keys;
                self.click.0 *= fade;
            }
            top = top.max(y.abs());
            l[i] += y * self.at.0 * level;
            r[i] += y * self.at.1 * level;
        }
        for s in &mut self.form {
            s.settle();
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

//! Woodwright: makes the pickup of an acoustic instrument sound like a microphone in front of it,
//! with calculated wood or with a correction learned from a real microphone.

pub mod bodies;
mod face;
pub mod howl;
pub mod learn;
mod sounds;

use crate::parts::shift::Shifter;
use crate::parts::wood::{self, Place, Wood};
use bodies::{KINDS, PICKUPS};
use howl::{Guard, Manner};
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::analyse::Analyser;
use wright_dsp::delay::Line;
use wright_dsp::dynamics::{Ballistics, squeeze};
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Later;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, glide, mix, to_db};

pub const SLOTS: [&str; 8] = ["learn1", "learn2", "learn3", "learn4", "learn5", "learn6", "learn7", "learn8"];
pub const ROOMS: &[&str] = &["Workshop", "Studio", "Chamber", "Hall", "Church"];

params! { P {
    "Pickup" {
        INPUT = Def::db("input", "Input", -24.0, 24.0, 0.0),
        PICKUP = Def::pick("pickup", "Pickup", bodies::PICKUP_NAMES, 0),
        COLOUR = Def::pct("colour", "Take its colour out", 0.7),
        QUACK = Def::pct("quack", "Quack", 0.5),
        SOFT = Def::pct("soft", "Softer attack", 0.15),
        TURN = Def::switch("turn", "Turn the phase", false),
        LOW_CUT = Def::hz("low_cut", "Low cut", 20.0, 300.0, 45.0)
    }
    "Wood" {
        SOURCE = Def::pick("source", "Wood", &["Calculated", "Learned"], 0),
        BODY = Def::pick("body", "Instrument", bodies::NAMES, 0),
        BLEND = Def::pct("blend", "Pickup or microphone", 0.75),
        SIZE = Def::num("size", "Size", 0.7, 1.4, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Bright", 0.0),
        RING = Def::num("ring", "Ringing", 0.3, 2.0, 1.0, Unit::Percent),
        MIC = Def::pick("mic", "Microphone", wood::MICS, 0),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        MIC_WIDTH = Def::pct("mic_width", "Stereo", 0.5),
        SLOT = Def::pick("slot", "Learned one", &["1", "2", "3", "4", "5", "6", "7", "8"], 0),
        DETAIL = Def::pct("detail", "Detail", 0.85),
        LEARN = Def::switch("learn", "Listen to both", false)
    }
    "Feedback" {
        GUARD = Def::pick("guard", "Finds feedback", &["Off", "At once", "With patience"], 0),
        DEEP = Def::db("deep", "Notches down to", -36.0, -6.0, -24.0),
        KEEP = Def::pick("keep", "They stay", &["For good", "Ten seconds", "One minute"], 1),
        NOTCH_AT = Def::hz("notch_at", "Own notch at", 40.0, 1000.0, 196.0),
        NOTCH = Def::db("notch", "Own notch", -24.0, 0.0, 0.0)
    }
    "Tone" {
        LOWS = Def::db("lows", "Bass", -15.0, 15.0, 0.0),
        MIDS = Def::db("mids", "Middle", -15.0, 15.0, 0.0),
        MIDS_AT = Def::hz("mids_at", "Middle at", 150.0, 4000.0, 700.0),
        HIGHS = Def::db("highs", "Treble", -15.0, 15.0, 0.0),
        AIR = Def::db("air", "Air", -12.0, 12.0, 0.0),
        PRESS = Def::pct("press", "Compressor", 0.0),
        PRESS_TIME = Def::pct("press_time", "Its speed", 0.4)
    }
    "Behind it" {
        DOUBLE = Def::pct("double", "Second player", 0.0),
        DOUBLE_LATE = Def::secs("double_late", "Plays later by", 0.005, 0.06, 0.018),
        DOUBLE_LOOSE = Def::pct("double_loose", "How loosely", 0.4),
        ROOM = Def::pct("room", "Room", 0.12),
        ROOM_KIND = Def::pick("room_kind", "It is a", ROOMS, 1),
        ROOM_SIZE = Def::num("room_size", "Room size", 0.5, 2.0, 1.0, Unit::Percent),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0),
        TUNE_A = Def::num("tune_a", "Concert A", 415.0, 466.0, 440.0, Unit::Hz),
        MUTE = Def::switch("mute", "Silent while tuning", false)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Woodwright",
    id: "woodwright",
    tagline: "Gives the pickup of an acoustic instrument the wood, the air and the microphone back",
    family: Family::Effect,
    side: true,
    size: (1140.0, 660.0),
    theme: Theme::new(0xe9ebe6, 0xf6f7f2, 0x27303a, 0x2b62a8)
        .second(0xc8452f)
        .glass(0xfbfcf8)
        .dim(0x6b7680)
        .line(0xb9c2c6)
        .knob(Knob::Sketch, 0xf6f7f2)
        .faces(Face::Sans, Face::Typewriter)
        .round(1.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Bench::new(rate)),
    heavy: Some(|order, shared, rate| Box::new(build(order, shared, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

/// Where the listener puts what it has heard, three times as many places as there are bands, and
/// the number of the take that waits to be turned into a filter.
pub const HEARD: usize = 400;
pub const TAKE: usize = 399;
pub const BEFORE: usize = 1000;
pub const AFTER: usize = 1200;
/// How much the wood that is loaded gives and takes, in dB, at [`CURVE_POINTS`] places from 20 Hz to
/// 20 kHz.
pub const CURVE: usize = 1500;
pub const CURVE_POINTS: usize = 120;

/// Writes down the curve of a response for the window.
fn show(ir: &[f32], shared: &Shared, rate: f32) {
    for k in 0..CURVE_POINTS {
        let f = (20.0 * 1000f64.powf(k as f64 / (CURVE_POINTS - 1) as f64)).min(rate as f64 * 0.49);
        // A pointer that turns with the tone, so that no sine has to be calculated for each sample.
        let (sin, cos) = (std::f64::consts::TAU * f / rate as f64).sin_cos();
        let (mut x, mut y, mut re, mut im) = (1f64, 0f64, 0f64, 0f64);
        for h in ir {
            re += *h as f64 * x;
            im += *h as f64 * y;
            (x, y) = (x * cos - y * sin, x * sin + y * cos);
        }
        shared.probe[CURVE + k].set(to_db(re.hypot(im) as f32));
    }
}

pub fn heard(shared: &Shared) -> learn::Heard {
    std::array::from_fn(|j| std::array::from_fn(|k| shared.probe[HEARD + j * learn::BANDS + k].get()))
}

fn build(o: &[f32; 12], shared: &Shared, rate: f32) -> Wood {
    let slot = SLOTS[(o[8] as usize).min(7)];
    if o[11] > 0.0 && shared.probe[TAKE].get() == o[11] {
        // The player has stopped listening: what was heard becomes the correction of this slot.
        shared.probe[TAKE].set(0.0);
        let h = heard(shared);
        shared.set_array(slot, learn::correction(&h).to_vec());
        shared.say(format!("Learned. The two agree by {:.0} %", 100.0 * learn::agreement(&h)));
    }
    if o[0] > 0.0 {
        return match shared.array(slot).filter(|c| c.len() == learn::BANDS) {
            Some(curve) => {
                let ir = learn::filter(&curve, o[10], rate);
                show(&ir, shared, rate);
                Wood::of(&ir, &ir)
            }
            None => {
                show(&[1.0], shared, rate);
                Wood::none()
            }
        };
    }
    let k = &KINDS[(o[1] as usize).min(KINDS.len() - 1)];
    let place = Place {
        size: k.size * o[2],
        bright: k.bright + o[3],
        ring: k.ring * o[4],
        mic: o[5] as usize,
        distance: o[6],
        width: o[7],
        seed: 300 + o[1] as u32,
    };
    let [l, r] = wood::responses(&k.body, &place, rate);
    show(&l, shared, rate);
    Wood::of(&l, &r)
}

struct Bench {
    rate: f32,
    wood: Wood,
    /// Only there while somebody looks at the tuner.
    tuner: Later<Shifter>,
    colour: [Biquad; 4],
    tone: [Biquad; 5],
    side_tone: [Biquad; 5],
    cut: Biquad,
    set_for: [f32; 10],
    // Quack: a wide band, how loud it is right now and usually.
    band: Svf,
    fast: f32,
    slow: f32,
    down: f32,
    soft: (f32, f32),
    guard: Guard,
    /// Only there while the player teaches it something.
    listener: Later<learn::Listener>,
    listening: bool,
    /// Windows that the listener has heard.
    frames: u32,
    take: f32,
    level: f32,
    gain: Ballistics,
    second: Line,
    wander: [(f32, f32); 2],
    rng: wright_dsp::Rng,
    space: Space,
    /// Spectra before and after, for the window.
    seen: Later<[Analyser; 2]>,
}

impl Bench {
    fn new(rate: f32) -> Self {
        let flat = Biquad::new(Coeffs::UNITY);
        Self {
            rate,
            wood: Wood::none(),
            tuner: Later::new(move |_| Shifter::new(rate)),
            colour: [flat; 4],
            tone: [flat; 5],
            side_tone: [flat; 5],
            cut: flat,
            set_for: [f32::NAN; 10],
            band: Svf::default(),
            fast: 0.0,
            slow: 0.0,
            down: 0.0,
            soft: (0.0, 0.0),
            guard: Guard::new(rate),
            listener: Later::new(move |_| learn::Listener::new(rate)),
            listening: false,
            frames: 0,
            take: 0.0,
            level: 0.0,
            gain: Ballistics::default(),
            second: Line::new((rate * 0.12) as usize),
            wander: [(0.0, 0.0); 2],
            rng: wright_dsp::Rng::new(77),
            space: Space::new(rate),
            seen: Later::new(move |_| [Analyser::new(rate), Analyser::new(rate)]),
        }
    }

    fn filters(&mut self, v: &Values) {
        let p = &PICKUPS[v.pick(P::PICKUP).min(PICKUPS.len() - 1)].1;
        // A learned correction knows the pickup already.
        let colour = if v.pick(P::SOURCE) == 0 { v[P::COLOUR] } else { 0.0 };
        let now = [
            v[P::PICKUP],
            colour,
            v[P::LOW_CUT],
            v[P::LOWS],
            v[P::MIDS],
            v[P::MIDS_AT],
            v[P::HIGHS],
            v[P::AIR],
            v[P::NOTCH_AT],
            v[P::NOTCH],
        ];
        if now == self.set_for {
            return;
        }
        self.set_for = now;
        let r = self.rate as f64;
        let c = |k: usize| (p[k].0 as f64, (p[k].1 * colour) as f64, p[k].2 as f64);
        // All the way down it is off, so that it does not turn the phase of the deepest notes.
        self.cut.c = if v[P::LOW_CUT] < 20.5 { Coeffs::UNITY } else { Coeffs::highpass(v[P::LOW_CUT] as f64, 0.7, r) };
        self.colour[0].c = Coeffs::low_shelf(c(0).0, c(0).1, r);
        self.colour[1].c = Coeffs::peak(c(1).0, c(1).1, c(1).2, r);
        self.colour[2].c = Coeffs::peak(c(2).0, c(2).1, c(2).2, r);
        self.colour[3].c = Coeffs::high_shelf(c(3).0, c(3).1, r);
        let set = [
            Coeffs::low_shelf(130.0, v[P::LOWS] as f64, r),
            Coeffs::peak(v[P::MIDS_AT] as f64, v[P::MIDS] as f64, 0.8, r),
            Coeffs::high_shelf(3500.0, v[P::HIGHS] as f64, r),
            Coeffs::high_shelf(10_000.0, v[P::AIR] as f64, r),
            Coeffs::peak(v[P::NOTCH_AT] as f64, v[P::NOTCH] as f64, 7.0, r),
        ];
        for k in 0..5 {
            self.tone[k].c = set[k];
            self.side_tone[k].c = set[k];
        }
    }
}

impl Engine for Bench {
    fn event(&mut self, e: Event, _: &Values, _: &mut Ctx) {
        if matches!(e, Event::Panic) {
            self.guard.clear();
            self.space.clear();
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let learned = v.pick(P::SOURCE) == 1;
        let seen = if learned { (ctx.shared.changed.load(Relaxed) % 65_536) as f32 } else { 0.0 };
        // The take is ordered again as long as it waits.
        ctx.order([
            v[P::SOURCE],
            v[P::BODY],
            v[P::SIZE],
            v[P::BRIGHT],
            v[P::RING],
            v[P::MIC],
            v[P::DISTANCE],
            v[P::MIC_WIDTH],
            v[P::SLOT],
            seen,
            v[P::DETAIL],
            self.take,
        ]);
        self.filters(v);

        let input = db(v[P::INPUT]) * if v.on(P::TURN) { -1.0 } else { 1.0 };
        let mut x = [0f64; SLICE];
        let mut heard = Default::default();
        let mut loudest = 0f32;
        for i in 0..n {
            let s = 0.5 * (io.l[i] + io.r[i]) * input;
            loudest = loudest.max(s.abs());
            x[i] = s as f64;
        }
        if !ctx.watched() {
            self.tuner.rest();
        } else if let Some(tuner) = self.tuner.need(1) {
            x[..n].iter().for_each(|s| heard = tuner.listen(*s as f32));
        }
        ctx.probe(0, loudest);
        ctx.probe(1, if heard.clarity > 0.8 && heard.level > 6e-4 { heard.freq } else { 0.0 });

        // Learning: the pickup comes in here, the microphone through the side input.
        let listen = v.on(P::LEARN);
        let mut news = false;
        let mut mic = 0f32;
        if listen {
            if let Some(listener) = self.listener.need(1) {
                if !self.listening {
                    listener.clear();
                }
                self.listening = true;
                if let Some((l, r)) = &io.side {
                    for i in 0..n {
                        let m = 0.5 * (l[i] + r[i]);
                        mic = mic.max(m.abs());
                        news |= listener.tick(x[i] as f32, m);
                    }
                }
                self.frames = listener.frames;
            }
        } else {
            self.listener.rest();
        }
        ctx.probe(2, mic);
        ctx.probe(3, self.frames as f32 * 0.5 * self.listener_window());
        let done = !listen && self.listening && self.frames > 8;
        if let Some(listener) = self.listener.peek().filter(|_| (news && self.frames % 2 == 0) || done) {
            let h = listener.heard();
            for (j, part) in h.iter().enumerate() {
                for (k, y) in part.iter().enumerate() {
                    ctx.probe(HEARD + j * learn::BANDS + k, *y);
                }
            }
        }
        if done {
            self.take = (self.take + 1.0) % 1000.0 + if self.take >= 999.0 { 1.0 } else { 0.0 };
            ctx.probe(TAKE, self.take);
        }
        self.listening &= listen;

        if ctx.watched() {
            if let Some([before, _]) = self.seen.need(1) {
                for s in &x[..n] {
                    if before.push(*s as f32) {
                        for (k, b) in before.bands.iter().enumerate() {
                            ctx.probe(BEFORE + k, *b);
                        }
                    }
                }
            }
        } else {
            self.seen.rest();
        }

        // Feedback is looked for in what comes in.
        let guard = v.pick(P::GUARD);
        if guard > 0 {
            let m = Manner { patience: [0.3, 0.9][guard - 1], deepest: v[P::DEEP], keep: [0.0, 10.0, 60.0][v.pick(P::KEEP).min(2)] };
            for s in &x[..n] {
                self.guard.listen(*s as f32, &m);
            }
        } else {
            self.guard.rest();
            if self.guard.notches.iter().any(|n| n.depth < 0.0) {
                self.guard.clear();
            }
        }

        let x = &mut x[..n];
        for f in self.colour.iter_mut().chain([&mut self.cut]) {
            f.process(x);
            f.settle();
        }
        // Quack: a saddle pickup is loudest in the middle at the moment of the attack.
        let (quack, soft) = (v[P::QUACK], v[P::SOFT]);
        if quack > 0.0 || soft > 0.0 {
            let t = Tune::q(1900.0, 0.55, rate);
            let (up, fall, lazy, back) = (glide(0.0012, rate), glide(0.05, rate), glide(0.16, rate), glide(0.012, rate));
            let gentle = glide(0.004, rate);
            for s in x.iter_mut() {
                let band = self.band.tick(*s as f32, &t).band;
                let a = band.abs();
                self.fast += (a - self.fast) * if a > self.fast { up } else { fall };
                self.slow += (a - self.slow) * lazy;
                let over =
                    (to_db(self.fast) - to_db(self.slow) - 5.0).clamp(0.0, 14.0) * ((to_db(self.fast) + 62.0) / 14.0).clamp(0.0, 1.0);
                let goal = -quack * (1.0 + 1.1 * over);
                self.down += (goal - self.down) * if goal < self.down { gentle } else { back };
                *s += (band * (db(self.down) - 1.0)) as f64;
                // The very first moment, all of it.
                let b = s.abs() as f32;
                self.soft.0 += (b - self.soft.0) * if b > self.soft.0 { glide(0.0004, rate) } else { fall };
                self.soft.1 += (b - self.soft.1) * glide(0.018, rate);
                let sharp =
                    (to_db(self.soft.0) - to_db(self.soft.1) - 3.0).clamp(0.0, 12.0) * ((to_db(self.soft.0) + 62.0) / 14.0).clamp(0.0, 1.0);
                *s *= db(-0.75 * soft * sharp) as f64;
            }
        }
        ctx.probe(4, self.down);

        self.guard.process(x, guard > 0);
        for (k, n) in self.guard.notches.iter().enumerate() {
            ctx.probe(10 + 2 * k, n.freq);
            ctx.probe(11 + 2 * k, n.depth);
        }

        // The wood.
        let blend = v[P::BLEND];
        let (mut l, mut r) = ([0f64; SLICE], [0f64; SLICE]);
        l[..n].copy_from_slice(x);
        r[..n].copy_from_slice(x);
        if blend > 0.0 {
            self.wood.process(&mut l[..n], &mut r[..n]);
            let (a, b) = ((1.0 - blend) as f64, blend as f64);
            for i in 0..n {
                l[i] = a * x[i] + b * l[i];
                r[i] = a * x[i] + b * r[i];
            }
        }

        // Tone, in middle and side.
        let (mut m, mut s) = ([0f64; SLICE], [0f64; SLICE]);
        for i in 0..n {
            m[i] = 0.5 * (l[i] + r[i]);
            s[i] = 0.5 * (l[i] - r[i]);
        }
        for f in &mut self.tone {
            f.process(&mut m[..n]);
            f.settle();
        }
        for f in &mut self.side_tone {
            f.process(&mut s[..n]);
            f.settle();
        }
        let press = v[P::PRESS];
        if press > 0.0 {
            let speed = v[P::PRESS_TIME];
            let threshold = -14.0 - 24.0 * press;
            let back = db(-squeeze(-14.0, threshold, 3.0, 9.0) * 0.8);
            let (up, down, fall) = (glide(mix(0.030, 0.002, speed), rate), glide(mix(0.5, 0.06, speed), rate), glide(0.012, rate));
            let mut g = 0.0;
            for i in 0..n {
                let a = m[i].abs() as f32;
                self.level = if a > self.level { a } else { self.level + (a - self.level) * fall };
                g = self.gain.tick(squeeze(to_db(self.level), threshold, 3.0, 9.0), up, down, 0.4);
                let g = (db(g) * back) as f64;
                m[i] *= g;
                s[i] *= g;
            }
            ctx.probe(5, g);
        } else {
            ctx.probe(5, 0.0);
        }

        let double = v[P::DOUBLE];
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        let (late, loose) = (v[P::DOUBLE_LATE] * rate, v[P::DOUBLE_LOOSE]);
        let slow = glide(0.35, rate);
        for i in 0..n {
            let (mut left, mut right) = ((m[i] + s[i]) as f32, (m[i] - s[i]) as f32);
            self.second.push(0.5 * (left + right));
            if double > 0.0 {
                // The second player wanders around the beat and is never quite as loud.
                for w in &mut self.wander {
                    if self.rng.unit() < 3.0 / rate {
                        w.1 = self.rng.both();
                    }
                    w.0 += (w.1 - w.0) * slow;
                }
                let at = |w: f32, k: f32| (late * k * (1.0 + 0.45 * loose * w)).max(4.0);
                let (one, two) = (self.second.curve(at(self.wander[0].0, 1.0)), self.second.curve(at(self.wander[1].0, 1.55)));
                left = left * (1.0 - 0.25 * double) + double * 0.7 * one;
                right = right * (1.0 - 0.25 * double) + double * 0.7 * two;
            }
            a[i] = left;
            b[i] = right;
        }
        let room = v[P::ROOM];
        if room > 0.0 {
            let (dl, dr) = (a, b);
            let kind = v.pick(P::ROOM_KIND).min(4);
            let size = v[P::ROOM_SIZE];
            let (s, decay, pre, damp, early) = [
                (0.14, 0.35, 0.002, 3600.0, 0.8),
                (0.3, 0.7, 0.006, 5200.0, 0.6),
                (0.5, 1.3, 0.010, 5600.0, 0.4),
                (1.0, 2.4, 0.022, 5000.0, 0.25),
                (1.6, 5.0, 0.035, 3800.0, 0.15),
            ][kind];
            let what = Room { size: s * size, decay: decay * size, predelay: pre * size, damp, low: 150.0, early, ..Room::default() };
            self.space.process(&mut a[..n], &mut b[..n], &what);
            for i in 0..n {
                a[i] = dl[i] + room * a[i];
                b[i] = dr[i] + room * b[i];
            }
        } else {
            self.space.rest();
        }
        let level = db(v[P::LEVEL]) * if v.on(P::MUTE) { 0.0 } else { 1.0 };
        for i in 0..n {
            io.l[i] = a[i] * level;
            io.r[i] = b[i] * level;
        }
        if let Some([_, after]) = self.seen.get().filter(|_| ctx.watched()) {
            for i in 0..n {
                if after.push(0.5 * (io.l[i] + io.r[i])) {
                    for (k, y) in after.bands.iter().enumerate() {
                        ctx.probe(AFTER + k, *y);
                    }
                }
            }
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // Swapped inside its box: the sound must neither ask for memory nor give it back.
        let mut new = new.downcast::<Wood>().ok()?;
        std::mem::swap(&mut self.wood, &mut *new);
        Some(new)
    }
}

impl Bench {
    /// Seconds of one window of the listener.
    fn listener_window(&self) -> f32 {
        ((self.rate * 0.17) as usize).next_power_of_two() as f32 / self.rate
    }
}

//! Basswright: an amplifier for bass. The low end stays clean and firm while the upper bands go
//! through their own distortion, then come a tube amp, a loudspeaker with two microphones that can
//! be moved, and the usual pedals.

mod face;
mod sounds;

use crate::parts::amp::{Amp, Knobs};
use crate::parts::cab::{self, Spot};
use crate::parts::dirt::{self, Dirt, Pedal};
use crate::parts::pedals::{Follow, Follower, Octaver};
use crate::parts::shift::Shifter;
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::convolver::Convolver;
use wright_dsp::delay::Line;
use wright_dsp::dynamics::{Ballistics, Bands, Gate, squeeze};
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::{Later, Reach};
use wright_dsp::{db, glide, mix, to_db};

pub const AMPS: &[&str] = &[
    "No amp",
    "Bass stack",
    "Studio combo",
    "British bass",
    "Transistor",
    "Modern drive",
    "American clean",
    "Tweed",
    "British crunch",
    "High gain",
];
/// Where they stand in the list of all amps.
const AMP_KINDS: [usize; 10] = [0, 5, 6, 7, 8, 9, 0, 1, 3, 4];
/// How much louder than a bass at its input every amp is, in dB, with its gain at 0, 20, 40, 60, 80
/// and 100 %, measured without `even`; the test `amps_are_as_loud_as_what_goes_in` shows what is
/// left. At 0 % they are much quieter than it says here, so that a gain turned down is a gain turned
/// down.
const LOUD: [[f32; 6]; 10] = [
    [0.0; 6],
    [-19.7, -15.7, -5.2, 2.8, 9.0, 13.3],
    [-17.7, -13.7, -3.2, 4.7, 10.8, 15.2],
    [-13.9, -9.9, 0.4, 7.8, 13.0, 16.3],
    [-21.8, -17.8, -7.2, 1.5, 9.2, 14.9],
    [-7.3, -3.3, 5.1, 10.1, 13.1, 14.7],
    [-21.4, -17.4, -7.2, 0.7, 7.1, 12.0],
    [-9.3, -5.3, 4.7, 11.3, 15.6, 18.3],
    [-2.4, 1.6, 9.6, 14.1, 16.7, 18.1],
    [7.2, 11.2, 14.6, 15.8, 16.5, 16.8],
];

/// What brings the amp back to the level of its input, so that the gain changes the sound and not
/// the level. A fifth of the difference stays: a gain that does nothing to the level feels dead.
fn even(amp: usize, gain: f32) -> f32 {
    let at = gain.clamp(0.0, 1.0) * 5.0;
    let k = (at as usize).min(4);
    -0.8 * mix(LOUD[amp][k], LOUD[amp][k + 1], at - k as f32)
}

pub const CABS: &[&str] = &[
    "No loudspeaker",
    "Eight 10",
    "Four 10",
    "Four 10 and horn",
    "Two 10 and horn",
    "Two 12",
    "One 15",
    "One 18",
    "Four 12",
    "Your own response",
];
/// Where the second microphone stands.
pub const BESIDE: &[&str] =
    &["The same box", "Eight 10", "Four 10", "Four 10 and horn", "Two 10 and horn", "Two 12", "One 15", "One 18", "Four 12"];
const MICS: &[&str] = &["Dynamic", "Large dynamic", "Wide dynamic", "Ribbon", "Condenser", "Measuring"];
pub const BANDS: [f32; 9] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

params! { P {
    "Input" {
        INPUT = Def::db("input", "Input", -24.0, 24.0, 0.0),
        GATE = Def::db("gate", "Gate", -90.0, -20.0, -90.0),
        GATE_TIME = Def::secs("gate_time", "Gate closes in", 0.02, 1.0, 0.12),
        COMP = Def::pct("press", "Compressor", 0.0),
        COMP_KIND = Def::pick("press_kind", "It is", &["Optical", "Studio", "Fast"], 0),
        COMP_MIX = Def::pct("press_mix", "Its mix", 1.0),
        TRANSPOSE = Def::semi("transpose_by", "Transpose", -12.0, 12.0, 0.0)
    }
    "Pedals" {
        OCT_DRY = Def::pct("oct_dry", "Dry", 1.0),
        OCT_ONE = Def::pct("oct_one", "One down", 0.0),
        OCT_TWO = Def::pct("oct_two", "Two down", 0.0),
        OCT_UP = Def::pct("oct_up", "One up", 0.0),
        FOLLOW = Def::pct("follow", "Touch filter", 0.0),
        FOLLOW_TOUCH = Def::pct("follow_touch", "Touch", 0.5),
        FOLLOW_FROM = Def::hz("follow_from", "It rests at", 60.0, 3000.0, 170.0),
        FOLLOW_RANGE = Def::num("follow_range", "Octaves", -5.0, 5.0, 3.5, Unit::None),
        FOLLOW_SHARP = Def::pct("follow_sharp", "Sharpness", 0.45),
        FOLLOW_BACK = Def::secs("follow_back", "Way back", 0.03, 0.8, 0.14),
        FOLLOW_KIND = Def::pick("follow_kind", "Passes", &["The low end", "Something of both", "Only the band"], 0)
    }
    "Three bands" {
        SPLIT = Def::switch("split", "Split", true),
        CROSS = Def::hz("cross", "Low end up to", 60.0, 1000.0, 220.0),
        CROSS_TOP = Def::hz("cross_top", "Middle up to", 500.0, 6000.0, 1600.0),
        LOW_COMP = Def::pct("low_comp", "Hold it firm", 0.4),
        LOW_WARM = Def::pct("low_warm", "Warmth", 0.1),
        LOW_LEVEL = Def::db("low_level", "Low end", -36.0, 12.0, 0.0),
        MID_KIND = Def::pick("mid_kind", "Middle through", dirt::KINDS, 0),
        MID_DRIVE = Def::pct("mid_drive", "Its drive", 0.4),
        MID_TONE = Def::pct("mid_tone", "Its tone", 0.5),
        MID_BLEND = Def::pct("mid_blend", "Its blend", 1.0),
        MID_LEVEL = Def::db("mid_level", "Middle", -36.0, 12.0, 0.0),
        TOP_KIND = Def::pick("top_kind", "Treble through", dirt::KINDS, 0),
        TOP_DRIVE = Def::pct("top_drive", "Its drive", 0.3),
        TOP_TONE = Def::pct("top_tone", "Its tone", 0.5),
        TOP_BLEND = Def::pct("top_blend", "Its blend", 1.0),
        TOP_LEVEL = Def::db("top_level", "Treble", -36.0, 12.0, 0.0),
        ATTACK = Def::pick("attack", "Attack", &["Less", "Flat", "More"], 1),
        GRUNT = Def::pick("grunt", "Grunt", &["Less", "Flat", "More"], 1)
    }
    "Amplifier" {
        AMP = Def::pick("amp", "Amp", AMPS, 1),
        AMP_GETS = Def::pick("amp_gets", "It gets", &["Everything", "Middle and treble"], 0),
        GAIN = Def::pct("gain", "Gain", 0.35),
        BASS = Def::pct("bass", "Bass", 0.5),
        MIDDLE = Def::pct("middle", "Middle", 0.5),
        TREBLE = Def::pct("treble", "Treble", 0.5),
        PRESENCE = Def::pct("presence", "Presence", 0.35),
        MASTER = Def::pct("master", "Master", 0.4),
        DI = Def::pct("di", "Straight wire", 0.0)
    }
    "Loudspeaker" {
        CAB = Def::pick("cab", "Loudspeaker", CABS, 1),
        CAB_GETS = Def::pick("cab_gets", "It gets", &["Everything", "Middle and treble"], 0),
        MIC1 = Def::pick("mic1", "First microphone", MICS, 1),
        OFF1 = Def::pct("off1", "Off the centre", 0.35),
        FAR1 = Def::pct("far1", "Away", 0.15),
        MIC2 = Def::pick("mic2", "Second microphone", MICS, 3),
        OFF2 = Def::pct("off2", "Off the centre", 0.6),
        FAR2 = Def::pct("far2", "Away", 0.4),
        BESIDE_IT = Def::pick("cab2", "Second box", BESIDE, 0),
        BLEND = Def::pct("blend", "First or second", 0.3),
        APART = Def::pct("apart", "Left and right", 0.0),
        HORN = Def::pct("horn", "Horn", 0.3),
        SUB = Def::pct("sub", "Deep microphone", 0.0)
    }
    "Equaliser" {
        EQ1 = Def::db("eq1", "31", -15.0, 15.0, 0.0),
        EQ2 = Def::db("eq2", "62", -15.0, 15.0, 0.0),
        EQ3 = Def::db("eq3", "125", -15.0, 15.0, 0.0),
        EQ4 = Def::db("eq4", "250", -15.0, 15.0, 0.0),
        EQ5 = Def::db("eq5", "500", -15.0, 15.0, 0.0),
        EQ6 = Def::db("eq6", "1k", -15.0, 15.0, 0.0),
        EQ7 = Def::db("eq7", "2k", -15.0, 15.0, 0.0),
        EQ8 = Def::db("eq8", "4k", -15.0, 15.0, 0.0),
        EQ9 = Def::db("eq9", "8k", -15.0, 15.0, 0.0),
        LOW_CUT = Def::hz("low_cut", "Low cut", 15.0, 200.0, 15.0),
        HIGH_CUT = Def::hz("high_cut", "High cut", 1500.0, 20_000.0, 20_000.0)
    }
    "Behind it" {
        CHORUS = Def::pct("wide", "Chorus", 0.0),
        CHORUS_RATE = Def::hz("wide_rate", "Chorus speed", 0.05, 6.0, 0.6),
        CHORUS_DEPTH = Def::pct("wide_depth", "Chorus depth", 0.4),
        ECHO = Def::pct("echo", "Echo", 0.0),
        ECHO_TIME = Def::secs("echo_time", "Echo time", 0.04, 1.2, 0.38),
        ECHO_BACK = Def::pct("echo_back", "Echoes again", 0.3),
        ROOM = Def::pct("room", "Room", 0.0),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.35),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0),
        TUNE_A = Def::num("tune_a", "Concert A", 415.0, 466.0, 440.0, Unit::Hz),
        MUTE = Def::switch("mute", "Silent while tuning", false)
    }
    "Metronome" {
        CLICK = Def::pct("click", "Metronome", 0.0),
        CLICK_TEMPO = Def::num("click_tempo", "Its tempo", 40.0, 240.0, 100.0, Unit::None),
        CLICK_BAR = Def::whole("click_bar", "Beats", 1.0, 9.0, 4.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Basswright",
    id: "basswright",
    tagline: "Bass amplifier: a clean low end under its own distortions, tubes, loudspeakers and pedals",
    family: Family::Effect,
    size: (1180.0, 660.0),
    theme: Theme::new(0x141416, 0x232327, 0xeeeae0, 0xff9a3c)
        .second(0xe23b2e)
        .glass(0x0b0b0d)
        .dim(0x9c988e)
        .line(0x3a3a40)
        .knob(Knob::Chicken, 0x18181a)
        .faces(Face::Sans, Face::Poster)
        .round(4.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Stack::new(rate)),
    heavy: Some(|order, shared, rate| Box::new(build(order, shared, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

/// A metronome: it goes with the song while the song runs, and by its own tempo otherwise.
#[derive(Default)]
struct Clock {
    beat: f64,
    phase: f32,
    turn: f32,
    level: f32,
}

impl Clock {
    fn process(&mut self, out: &mut [f32], bar: f32, tempo: f32, rate: f32, ctx: &Ctx) {
        let step = if ctx.playing { ctx.tempo } else { tempo }.max(1.0) as f64 / 60.0 / rate as f64;
        if ctx.playing {
            self.beat = ctx.beat;
        }
        let next = self.beat.ceil();
        let at = ((next - self.beat) / step) as usize;
        let fall = (-1.0 / (0.011 * rate)).exp();
        for (i, y) in out.iter_mut().enumerate() {
            if i == at {
                self.level = 1.0;
                self.phase = 0.0;
                // The first beat of a bar is higher.
                self.turn = if next.rem_euclid(bar.max(1.0) as f64) < 0.5 { 1760.0 } else { 1175.0 } / rate;
            }
            *y = self.level * (std::f32::consts::TAU * self.phase).sin();
            self.phase = (self.phase + self.turn).fract();
            self.level *= fall;
        }
        self.beat += step * out.len() as f64;
        if self.level < 1e-6 {
            self.level = 0.0;
        }
    }
}

/// Loudspeaker and microphones as one response for each side.
struct Boxes {
    cab: [Convolver; 2],
    /// Both sides are the same.
    one: bool,
}

/// Pan of the two microphones: how loud each is on the left and on the right.
fn sides(blend: f32, apart: f32) -> [[f32; 2]; 2] {
    let (a, b) = (((1.0 - blend) * 2.0).min(1.0), (blend * 2.0).min(1.0));
    let away = 1.0 - apart;
    [[a, b * away], [a * away, b]]
}

pub fn responses(o: &[f32; 12], own: Option<&[f32]>, rate: f32) -> [Vec<f32>; 2] {
    let which = o[0] as usize;
    let gains = sides(o[7], o[8]);
    let box_of = |k: usize| &cab::BASS[(k.max(1) - 1).min(cab::BASS.len() - 1)];
    let spot = |k: usize, mic: f32, off: f32, far: f32| {
        cab::response(box_of(k), &Spot { mic: mic as usize, off: off as f64, far: far as f64, horn: o[9] as f64 }, rate)
    };
    // The second microphone may stand in front of another box.
    let beside = o[11] as usize;
    let (a, b) = if which == CABS.len() - 1 {
        let Some(own) = own.filter(|o| o.len() > 65) else {
            return [vec![1.0], vec![1.0]];
        };
        // A stereo response stands for the two microphones.
        let part = |side: usize| -> Vec<f32> {
            let step = own[0] / rate;
            let n = (((own.len() - 1) / 2) as f32 / step) as usize;
            let mut ir: Vec<f32> = (0..n.min((rate * 0.25) as usize))
                .map(|i| {
                    let at = i as f32 * step;
                    let (k, f) = (at as usize, at.fract());
                    let g = |k: usize| own.get(1 + 2 * k + side).copied().unwrap_or(0.0);
                    mix(g(k), g(k + 1), f)
                })
                .collect();
            cab::level(&mut ir, rate);
            ir
        };
        if beside > 0 {
            let (mut a, b) = (part(0), part(1));
            for (a, b) in a.iter_mut().zip(&b) {
                *a = 0.5 * (*a + b);
            }
            (a, spot(beside, o[4], o[5], o[6]))
        } else {
            (part(0), part(1))
        }
    } else {
        (spot(which, o[1], o[2], o[3]), spot(if beside > 0 { beside } else { which }, o[4], o[5], o[6]))
    };
    let n = a.len().max(b.len());
    let g = |v: &[f32], i: usize| v.get(i).copied().unwrap_or(0.0);
    let mut both = gains.map(|[ga, gb]| (0..n).map(|i| ga * g(&a, i) + gb * g(&b, i)).collect::<Vec<f32>>());
    for ir in &mut both {
        cab::level(ir, rate);
    }
    both
}

fn build(o: &[f32; 12], shared: &Shared, rate: f32) -> Boxes {
    let own = shared.array("own");
    let [l, r] = responses(o, own.as_deref(), rate);
    Boxes { cab: [Convolver::new(&l), Convolver::new(&r)], one: o[8] <= 0.0 && o[0] as usize != CABS.len() - 1 }
}

/// Compressor with one knob: the level stays where it was.
#[derive(Default)]
struct Hold {
    level: f32,
    gain: Ballistics,
    shown: f32,
}

impl Hold {
    /// Attack and release in seconds, `auto` is how much of a slow release is mixed in.
    fn process(&mut self, x: &mut [f64], amount: f32, times: (f32, f32, f32, f32), blend: f32, rate: f32) {
        let (attack, release, auto, ratio) = times;
        let threshold = -12.0 - 26.0 * amount;
        // Pays back what a usual note loses.
        let back = db(-squeeze(-14.0, threshold, ratio, 9.0) * 0.8);
        let (up, down, fall) = (glide(attack, rate), glide(release, rate), glide(0.012, rate));
        let mut g = 0.0;
        for v in x.iter_mut() {
            let a = v.abs() as f32;
            self.level = if a > self.level { a } else { self.level + (a - self.level) * fall };
            g = self.gain.tick(squeeze(to_db(self.level), threshold, ratio, 9.0), up, down, auto);
            *v *= mix(1.0, db(g) * back, blend) as f64;
        }
        self.shown = g;
    }
}

struct Late {
    line: Vec<f64>,
    at: usize,
}

impl Late {
    fn new() -> Self {
        Self { line: vec![0.0; 512], at: 0 }
    }

    fn tick(&mut self, x: f64, by: usize) -> f64 {
        self.line[self.at] = x;
        let y = self.line[(self.at + 512 - by.min(511)) & 511];
        self.at = (self.at + 1) & 511;
        y
    }
}

struct Stack {
    rate: f32,
    gate: Gate,
    comp: Hold,
    low_comp: Hold,
    /// Only there while somebody looks at the tuner or plays in another key.
    shifter: Later<Shifter>,
    octaver: Octaver,
    follower: Follower,
    bands: Bands,
    cross: (f32, f32),
    pedals: [Pedal; 2],
    amp: Amp,
    boxes: Boxes,
    sub: [Biquad; 2],
    eq: [Biquad; 9],
    cuts: [Biquad; 4],
    eq_for: [f32; 11],
    late: [Late; 6],
    line: Line,
    low_part: [f32; 2],
    wave: f32,
    echo: Reach,
    echo_low: f32,
    echo_len: f32,
    space: Space,
    clock: Clock,
}

impl Stack {
    fn new(rate: f32) -> Self {
        let flat = Biquad::new(Coeffs::UNITY);
        Self {
            rate,
            gate: Gate::default(),
            comp: Hold::default(),
            low_comp: Hold::default(),
            shifter: Later::new(move |_| Shifter::new(rate)),
            octaver: Octaver::new(rate),
            follower: Follower::new(rate),
            bands: Bands::new(&[220.0, 1600.0], rate),
            cross: (220.0, 1600.0),
            pedals: [Pedal::new(rate), Pedal::new(rate)],
            amp: Amp::new(rate),
            boxes: Boxes { cab: [Convolver::new(&[1.0]), Convolver::new(&[1.0])], one: true },
            sub: [Biquad::new(Coeffs::peak(62.0, 9.0, 1.2, rate as f64)), Biquad::new(Coeffs::lowpass(140.0, 0.7, rate as f64))],
            eq: [flat; 9],
            cuts: [flat; 4],
            eq_for: [f32::NAN; 11],
            late: std::array::from_fn(|_| Late::new()),
            line: Line::new((rate * 0.05) as usize),
            low_part: [0.0; 2],
            wave: 0.0,
            echo: Reach::new((rate * 1.3) as usize),
            echo_low: 0.0,
            echo_len: rate * 0.38,
            space: Space::new(rate),
            clock: Clock::default(),
        }
    }

    /// The pedals, the amp and their delays: everything that waits for something else waits here.
    fn delays(&self) -> (usize, usize) {
        (self.pedals[0].latency(), self.amp.latency())
    }
}

/// The room it stands in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.12 + 0.9 * size,
        decay: 0.25 * 8f32.powf(size),
        predelay: 0.004 + 0.02 * size,
        damp: 4000.0,
        low: 160.0,
        early: 0.6,
        ..Room::default()
    }
}

impl Engine for Stack {
    fn event(&mut self, _: Event, _: &Values, _: &mut Ctx) {}

    fn latency(&self) -> usize {
        let (a, b) = self.delays();
        a + b
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let r = rate as f64;
        let which = v.pick(P::CAB);
        let own = if which == CABS.len() - 1 { (ctx.shared.changed.load(Relaxed) % 65_536) as f32 } else { 0.0 };
        ctx.order([
            which as f32,
            v[P::MIC1],
            v[P::OFF1],
            v[P::FAR1],
            v[P::MIC2],
            v[P::OFF2],
            v[P::FAR2],
            v[P::BLEND],
            v[P::APART],
            v[P::HORN],
            own,
            v[P::BESIDE_IT],
        ]);

        let mut x = [0f64; SLICE];
        let input = db(v[P::INPUT]);
        let (threshold, closes) = (v[P::GATE], v[P::GATE_TIME]);
        let mut loudest = 0f32;
        for i in 0..n {
            let s = 0.5 * (io.l[i] + io.r[i]) * input;
            loudest = loudest.max(s.abs());
            let g = if threshold > -89.0 { self.gate.tick(s, threshold, -80.0, 0.001, 0.05, closes, rate) } else { 1.0 };
            x[i] = (s * g) as f64;
        }
        // Tuner and transposing listen to the same tracker.
        let semis = v[P::TRANSPOSE].round();
        let ratio = (semis / 12.0).exp2();
        let mut heard = Default::default();
        if semis != 0.0 || ctx.watched() {
            if let Some(shifter) = self.shifter.need(1) {
                for s in &mut x[..n] {
                    heard = shifter.listen(*s as f32);
                    if semis != 0.0 {
                        *s = shifter.tick(*s as f32, ratio) as f64;
                    }
                }
            }
        } else {
            self.shifter.rest();
        }
        ctx.probe(0, loudest);
        ctx.probe(1, if heard.clarity > 0.8 && heard.level > 6e-4 { heard.freq } else { 0.0 });
        ctx.probe(2, if threshold > -89.0 { self.gate.gain } else { 1.0 });
        let x = &mut x[..n];
        let comp = v[P::COMP];
        if comp > 0.0 {
            // Attack, release, slow part of it, ratio.
            let times = [(0.012, 0.22, 0.6, 3.5), (0.004, 0.11, 0.25, 4.0), (0.0008, 0.05, 0.0, 8.0)][v.pick(P::COMP_KIND).min(2)];
            self.comp.process(x, comp, times, v[P::COMP_MIX], rate);
        } else {
            self.comp.shown = 0.0;
        }
        ctx.probe(3, self.comp.shown);
        let (a, b, c, dry) = (v[P::OCT_ONE], v[P::OCT_TWO], v[P::OCT_UP], v[P::OCT_DRY]);
        if a + b + c > 0.0 || dry < 1.0 {
            self.octaver.process(x, dry, a, b, c);
        }
        if v[P::FOLLOW] > 0.0 {
            let band = [0.0, 0.5, 1.0][v.pick(P::FOLLOW_KIND).min(2)];
            self.follower.process(
                x,
                &Follow {
                    touch: v[P::FOLLOW_TOUCH],
                    from: v[P::FOLLOW_FROM],
                    range: v[P::FOLLOW_RANGE],
                    sharp: 0.7 * 12f32.powf(v[P::FOLLOW_SHARP]),
                    back: v[P::FOLLOW_BACK],
                    band,
                    mix: v[P::FOLLOW],
                },
            );
        }
        ctx.probe(4, self.follower.place);

        let (wait_pedal, wait_amp) = self.delays();
        let mut wire = [0f64; SLICE];
        for i in 0..n {
            wire[i] = self.late[0].tick(x[i], wait_pedal + wait_amp);
        }

        // Three bands.
        let split = v.on(P::SPLIT);
        let (mut low, mut upper) = ([0f64; SLICE], [0f64; SLICE]);
        if split {
            let cross = (v[P::CROSS], v[P::CROSS_TOP].max(v[P::CROSS] * 1.6));
            if (cross.0 / self.cross.0 - 1.0).abs() > 1e-4 || (cross.1 / self.cross.1 - 1.0).abs() > 1e-4 {
                self.cross = cross;
                self.bands.tune(&[cross.0, cross.1], rate);
            }
            let mut part = [[0f64; SLICE]; 2];
            for i in 0..n {
                let mut out = [0f32; 3];
                self.bands.tick(x[i] as f32, &mut out);
                low[i] = out[0] as f64;
                part[0][i] = out[1] as f64;
                part[1][i] = out[2] as f64;
            }
            let firm = v[P::LOW_COMP];
            if firm > 0.0 {
                self.low_comp.process(&mut low[..n], firm, (0.008, 0.13, 0.3, 4.5), 1.0, rate);
            } else {
                self.low_comp.shown = 0.0;
            }
            let (warm, level) = (v[P::LOW_WARM] as f64, db(v[P::LOW_LEVEL]) as f64);
            for x in &mut low[..n] {
                if warm > 0.0 {
                    let k = 1.0 + 5.0 * warm;
                    // Rounder on one side: the second partial makes it warm.
                    let y = (k * *x + 0.12 * warm).tanh() - (0.12 * warm).tanh();
                    *x = y / k.sqrt();
                }
                *x = self.late[1].tick(*x * level, wait_pedal);
            }
            let (attack, grunt) = (v[P::ATTACK] - 1.0, v[P::GRUNT] - 1.0);
            let set = [
                (P::MID_KIND, P::MID_DRIVE, P::MID_TONE, P::MID_BLEND, P::MID_LEVEL),
                (P::TOP_KIND, P::TOP_DRIVE, P::TOP_TONE, P::TOP_BLEND, P::TOP_LEVEL),
            ];
            for (k, (kind, drive, tone, blend, level)) in set.into_iter().enumerate() {
                let p = &mut part[k][..n];
                let (blend, level) = (v[blend] as f64, db(v[level]) as f64);
                let mut clean = [0f64; SLICE];
                for i in 0..n {
                    clean[i] = self.late[2 + k].tick(p[i], wait_pedal);
                }
                if blend > 0.0 {
                    self.pedals[k].process(p, v.pick(kind), &Dirt { drive: v[drive], tone: v[tone], attack, grunt });
                }
                let mut peak = 0f64;
                for i in 0..n {
                    let y = (clean[i] * (1.0 - blend) + if blend > 0.0 { p[i] * blend } else { 0.0 }) * level;
                    peak = peak.max(y.abs());
                    upper[i] += y;
                }
                ctx.probe(6 + k, peak as f32);
            }
            ctx.probe(5, low[..n].iter().fold(0f64, |a, x| a.max(x.abs())) as f32);
            ctx.probe(8, self.low_comp.shown);
        } else {
            for i in 0..n {
                upper[i] = self.late[1].tick(x[i], wait_pedal);
            }
            for k in 5..9 {
                ctx.probe(k, 0.0);
            }
        }

        // The amp.
        let amp = v.pick(P::AMP).min(AMPS.len() - 1);
        let apart = split && v.pick(P::AMP_GETS) == 1;
        let mut main = [0f64; SLICE];
        let mut aside = [0f64; SLICE];
        for i in 0..n {
            main[i] = upper[i] + if apart { 0.0 } else { low[i] };
            aside[i] = self.late[4].tick(if apart { low[i] } else { 0.0 }, wait_amp);
        }
        let main = &mut main[..n];
        if amp > 0 {
            let knobs = Knobs {
                gain: v[P::GAIN],
                bass: v[P::BASS],
                middle: v[P::MIDDLE],
                treble: v[P::TREBLE],
                presence: v[P::PRESENCE],
                master: v[P::MASTER],
            };
            self.amp.process(main, AMP_KINDS[amp], &knobs);
            let back = db(even(amp, v[P::GAIN])) as f64;
            for x in main.iter_mut() {
                *x *= back;
            }
        } else {
            // Without tubes there is nothing to wait for, but the time must stay the same.
            for x in main.iter_mut() {
                *x = self.late[5].tick(*x, wait_amp);
            }
        }
        ctx.probe(9, main.iter().fold(0f64, |a, x| a.max(x.abs())) as f32);

        // The loudspeaker.
        let cab_apart = apart && v.pick(P::CAB_GETS) == 1;
        if !cab_apart {
            for i in 0..n {
                main[i] += aside[i];
            }
        }
        let (mut l, mut r_) = ([0f64; SLICE], [0f64; SLICE]);
        l[..n].copy_from_slice(main);
        r_[..n].copy_from_slice(main);
        if which > 0 {
            let sub = v[P::SUB] as f64;
            let mut deep = [0f64; SLICE];
            if sub > 0.0 {
                for i in 0..n {
                    let y = self.sub[0].tick(main[i]);
                    deep[i] = 0.8 * sub * self.sub[1].tick(y);
                }
            }
            self.boxes.cab[0].process(&mut l[..n]);
            if self.boxes.one {
                r_ = l;
            } else {
                self.boxes.cab[1].process(&mut r_[..n]);
            }
            for i in 0..n {
                l[i] += deep[i];
                r_[i] += deep[i];
            }
        }
        let di = v[P::DI] as f64;
        for i in 0..n {
            let more = if cab_apart { aside[i] } else { 0.0 };
            l[i] = (l[i] + more) * (1.0 - di) + wire[i] * di;
            r_[i] = (r_[i] + more) * (1.0 - di) + wire[i] * di;
        }

        // The equaliser works on both sides alike, one after the other.
        let mut now = [0f32; 11];
        for (k, x) in now.iter_mut().enumerate() {
            *x = v[P::EQ1 as usize + k];
        }
        if now != self.eq_for {
            self.eq_for = now;
            for (k, f) in self.eq.iter_mut().enumerate() {
                f.c = Coeffs::peak(BANDS[k] as f64, now[k] as f64, 1.1, r);
            }
            for k in 0..2 {
                self.cuts[2 * k].c = if now[9] > 15.5 { Coeffs::highpass(now[9] as f64, 0.7, r) } else { Coeffs::UNITY };
                self.cuts[2 * k + 1].c =
                    if now[10] < 19_900.0 { Coeffs::lowpass((now[10] as f64).min(r * 0.45), 0.7, r) } else { Coeffs::UNITY };
            }
        }
        // Mid and side: the side is silent while both are the same.
        let (mut m, mut s) = ([0f64; SLICE], [0f64; SLICE]);
        for i in 0..n {
            m[i] = 0.5 * (l[i] + r_[i]);
            s[i] = 0.5 * (l[i] - r_[i]);
        }
        for f in &mut self.eq {
            f.process(&mut m[..n]);
            f.settle();
        }
        for (k, part) in [&mut m, &mut s].into_iter().enumerate() {
            for f in &mut self.cuts[2 * k..2 * k + 2] {
                f.process(&mut part[..n]);
                f.settle();
            }
        }

        // Chorus on everything above the low end, so that it stays in the middle.
        let level = db(v[P::LEVEL]) * if v.on(P::MUTE) { 0.0 } else { 1.0 };
        let (chorus, depth) = (v[P::CHORUS], v[P::CHORUS_DEPTH]);
        let (echo, back) = (v[P::ECHO], v[P::ECHO_BACK]);
        let k = glide(0.0009, rate);
        let goal = v[P::ECHO_TIME] * rate;
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        let mut echoes = if echo > 0.0 {
            self.echo.need(goal.max(self.echo_len) as usize + SLICE)
        } else {
            self.echo.rest();
            None
        };
        for i in 0..n {
            let (mut left, mut right) = ((m[i] + s[i]) as f32, (m[i] - s[i]) as f32);
            if chorus > 0.0 {
                let x = m[i] as f32;
                self.low_part[0] += (x - self.low_part[0]) * k;
                self.low_part[1] += (self.low_part[0] - self.low_part[1]) * k;
                self.line.push(x - self.low_part[1]);
                self.wave = (self.wave + v[P::CHORUS_RATE] / rate).fract();
                let tau = std::f32::consts::TAU;
                let at = |p: f32| (0.0075 + 0.0045 * depth * (tau * (self.wave + p)).sin()) * rate;
                left += 0.8 * chorus * self.line.curve(at(0.0));
                right += 0.8 * chorus * self.line.curve(at(0.25));
            }
            if let Some(line) = &mut echoes {
                self.echo_len += (goal - self.echo_len) * 0.0004;
                let e = line.curve(self.echo_len);
                self.echo_low += (e - self.echo_low) * 0.35;
                line.push(0.5 * (left + right) + back * 0.92 * self.echo_low);
                left += echo * self.echo_low;
                right += echo * self.echo_low;
            }
            a[i] = left;
            b[i] = right;
        }
        let room = v[P::ROOM];
        if room > 0.0 {
            let (dl, dr) = (a, b);
            self.space.process(&mut a[..n], &mut b[..n], &hall(v));
            for i in 0..n {
                a[i] = dl[i] + room * a[i];
                b[i] = dr[i] + room * b[i];
            }
        } else {
            self.space.rest();
        }
        // Every knob at its end can add up to a level that harms ears and loudspeakers. Above
        // +6 dB it is rounded, and +12 dB is never passed.
        let guard = |x: f32| if x.abs() < 2.0 { x } else { x.signum() * (2.0 + 2.0 * ((x.abs() - 2.0) * 0.5).tanh()) };
        for i in 0..n {
            io.l[i] = guard(a[i] * level);
            io.r[i] = guard(b[i] * level);
        }
        let click = v[P::CLICK];
        if click > 0.0 {
            self.clock.process(&mut a[..n], v[P::CLICK_BAR], v[P::CLICK_TEMPO], rate, ctx);
            for i in 0..n {
                io.l[i] += 0.5 * click * a[i];
                io.r[i] += 0.5 * click * a[i];
            }
        } else {
            self.clock = Clock::default();
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // Swapped inside its box: the sound must neither ask for memory nor give it back.
        let mut new = new.downcast::<Boxes>().ok()?;
        std::mem::swap(&mut self.boxes, &mut *new);
        Some(new)
    }
}

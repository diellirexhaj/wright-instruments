//! Cloudwright: clouds of short grains out of calculated choirs, strings, glass and bells or out of
//! the player's own recordings, with weather that moves them, a drone that goes on by itself, a
//! blur over the spectrum and a sky that climbs in octaves.

mod face;
mod sounds;
pub mod source;
#[cfg(test)]
mod tests;

use crate::kit::arp::{Notes, arp_defs};
use crate::kit::chain::chain_defs;
use crate::kit::env::env_defs;
use crate::kit::filter::{self, Filter};
use crate::kit::hands::MODES;
use crate::kit::lfo::lfo_defs;
use crate::kit::matrix::{X, connections};
use crate::kit::over::MOST;
use crate::kit::sine;
use crate::kit::synth::{Basics, Layout, Moment, PATTERN, Synth, Time, Voice, show, sources, src};
use crate::kit::{beats, join, rows, start, total};
use source::{Source, Zone};
use std::any::Any;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Event, SLICE, Spec, params};
use wright_dsp::grain::Shift;
use wright_dsp::space::{Room, Space};
use wright_dsp::stft::Stft;
use wright_dsp::store::Later;
use wright_dsp::{Pole, Rng, corner, mix, pan};

const VOICES: usize = 8;
/// Grains that a voice can have in the air.
const GRAINS: usize = 44;
/// The first ones are shown in the window: place, pitch and loudness.
pub const SEEN: usize = 14;
pub const GRAINS_SHOWN: usize = SEEN;
pub const VOICES_SHOWN: usize = VOICES;
pub const SHAPES: &[&str] = &["Round", "Bell", "Wide", "Triangle", "Pluck", "Swell", "Two waves", "Hard edges"];
pub const SCALES: &[&str] =
    &["Any pitch", "Octaves", "Fifths", "Five notes", "Major", "Minor", "Dorian", "Whole tones", "Desert", "Keys you hold"];
pub const NOTES: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
pub const DRONES: &[&str] = &["Off", "Keeps the last keys", "Plays by itself"];
pub const CHORDS: &[(&str, &[i32])] = &[
    ("One note", &[0]),
    ("Octaves", &[0, 12, 24]),
    ("Fifth", &[0, 7, 12]),
    ("Two fifths", &[0, 7, 14, 24]),
    ("Fourth", &[0, 5, 12, 17]),
    ("Minor", &[0, 7, 12, 15, 19]),
    ("Major", &[0, 7, 12, 16, 19]),
    ("Minor and nine", &[0, 7, 14, 15, 22]),
    ("Major and seven", &[0, 7, 16, 19, 23]),
    ("Six and nine", &[0, 7, 14, 16, 21]),
    ("Floating", &[0, 7, 14, 17, 21]),
    ("Lydian", &[0, 7, 16, 18, 23]),
    ("Dark", &[0, 7, 13, 15, 19]),
    ("Whole tones", &[0, 8, 14, 18, 22]),
];
const CHORD_NAMES: &[&str] = &{
    let mut out = [""; CHORDS.len()];
    let mut k = 0;
    while k < out.len() {
        out[k] = CHORDS[k].0;
        k += 1;
    }
    out
};
pub const INTERVALS: &[&str] = &["Octave", "Fifth", "Octave and fifth", "Two octaves", "Fourth", "Octave below"];
const STEPS: [[f32; 2]; 6] = [[12.0, 12.0], [7.0, 7.0], [12.0, 19.0], [24.0, 12.0], [5.0, 5.0], [-12.0, -12.0]];

rows! { $ Y layer_defs {
    SOURCE = pick("_source", "Made of", crate::cloud::source::NAMES, 0),
    PLACE = pct("_place", "Place", 0.1),
    SPEED = both("_speed", "Travel", 0.25),
    SPRAY = pct("_spray", "Spray", 0.12),
    SIZE = secs("_size", "Size", 0.005, 3.0, 0.3),
    DENSITY = hz("_density", "Grains", 0.5, 200.0, 24.0),
    SYNC = pick("_sync", "In time", wright_core::common::SYNC, 0),
    JITTER = pct("_jitter", "Uneven", 0.6),
    SHAPE = pick("_shape", "Shape", crate::cloud::SHAPES, 0),
    SEMI = whole("_semi", "Semi", -36.0, 36.0, 0.0),
    FINE = cents("_fine", "Fine", -100.0, 100.0, 0.0),
    DETUNE = pct("_detune", "Detune", 0.2),
    SCATTER = whole("_scatter", "Reach", 0.0, 36.0, 0.0),
    OFTEN = pct("_often", "How often", 0.5),
    REVERSE = pct("_reverse", "Backward", 0.0),
    SPREAD = pct("_spread", "Spread", 0.8),
    DARK = pct("_dark", "Colours", 0.0),
    LEVEL = pct("_level", "Level", 0.8),
    FOLLOW = switch("_follow", "Follow the keys", true),
} }
crate::kit::sound::places!(Y);

params! { P {
    "Cloud" {
        BALANCE = Def::both("balance", "First to second", -1.0),
        FREEZE = Def::switch("still", "Stand still", false),
        SCALE = Def::pick("scale", "Pitches", SCALES, 1),
        KEY = Def::pick("in_key", "Key", NOTES, 0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0)
    }
    "Filter" {
        KIND = Def::pick("f_kind", "Filter", filter::KINDS, filter::kind::LOW12),
        HZ = Def::hz("f_hz", "Cutoff", 20.0, 20_000.0, 20_000.0),
        RES = Def::pct("f_res", "Resonance", 0.1),
        PUSH = Def::pct("f_push", "Push", 0.0),
        MORE = Def::pct("f_more", "Third knob", 0.3),
        BY_KEY = Def::pct("f_key", "Key", 0.0),
        BY_ENV = Def::both("f_env", "Envelope 2", 0.0)
    }
    "Weather" {
        W_SPEED = Def::hz("w_speed", "Wind", 0.01, 8.0, 0.12),
        W_PLACE = Def::pct("w_place", "Place", 0.2),
        W_SIZE = Def::pct("w_size", "Size", 0.0),
        W_COLOUR = Def::pct("w_colour", "Light", 0.0),
        W_BALANCE = Def::pct("w_balance", "Balance", 0.0),
        W_PITCH = Def::pct("w_pitch", "Pitch", 0.0)
    }
    "Drone" {
        DRONE = Def::pick("drone", "Drone", DRONES, 0),
        D_KEY = Def::whole("d_key", "Lowest key", 24.0, 72.0, 36.0),
        D_CHORD = Def::pick("d_chord", "Chord", CHORD_NAMES, 2),
        D_WANDER = Def::pct("d_wander", "Wanders", 0.3)
    }
    "Blur" {
        BLUR = Def::pct("blur", "Blur", 0.0),
        B_TIME = Def::secs("b_time", "Time", 0.1, 30.0, 2.0),
        B_WIDE = Def::pct("b_wide", "Smear", 0.0),
        B_HOLD = Def::switch("b_hold", "Hold", false)
    }
    "Sky" {
        SKY = Def::pct("sky", "Sky", 0.25),
        S_SIZE = Def::pct("s_size", "Height", 0.6),
        S_DECAY = Def::secs("s_decay", "Decay", 0.3, 60.0, 5.0),
        S_TONE = Def::pct("s_tone", "Light", 0.6),
        SHIMMER = Def::pct("shimmer", "Climb", 0.0),
        INTERVAL = Def::pick("interval", "Climbs by", INTERVALS, 0),
        S_HOLD = Def::switch("s_hold", "Hold", false)
    }
    "Voices" {
        MODE = Def::pick("mode", "Keys", MODES, 0),
        COUNT = Def::whole("count", "Voices", 1.0, 8.0, 6.0),
        GLIDE = Def::secs("glide", "Glide", 0.0, 4.0, 0.0),
        GLIDE_ALL = Def::switch("glide_all", "Always glide", false),
        TOUCH = Def::pct("touch", "Touch", 0.4),
        TUNE = Def::semi("tune", "Tuning", -24.0, 24.0, 0.0)
    }
} }

pub const SOURCES: &[&str] =
    sources!["Envelope 1", "Envelope 2", "Envelope 3", "LFO 1", "LFO 2", "LFO 3", "LFO 4", "Gust 1", "Gust 2", "Gust 3"];
pub const ENV1: usize = src::OWN;
pub const LFO1: usize = src::OWN + 3;
pub const WEATHER: usize = src::OWN + 7;
pub const SLOTS: usize = 24;
pub const PLACES: usize = 3;
const LINKS: [[Def; 5]; SLOTS] = connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24);

const GROUPS: &[&[Def]] = &[
    DEFS,
    &layer_defs!("a", "First cloud"),
    &layer_defs!("b", "Second cloud"),
    &env_defs!("e1", "Envelope 1"),
    &env_defs!("e2", "Envelope 2"),
    &env_defs!("e3", "Envelope 3"),
    &lfo_defs!("l1", "Own LFO 1"),
    &lfo_defs!("l2", "Own LFO 2"),
    &lfo_defs!("l3", "Own LFO 3"),
    &lfo_defs!("l4", "Own LFO 4"),
    &arp_defs!("arp", "Arpeggiator"),
    &chain_defs!("c1", "Place 1"),
    &chain_defs!("c2", "Place 2"),
    &chain_defs!("c3", "Place 3"),
    LINKS.as_flattened(),
];
pub const ALL: &[Def] = &join::<{ total(GROUPS) }>(GROUPS);
pub const ENV: usize = start(GROUPS, 3);
pub const LFO: usize = start(GROUPS, 6);
pub const ARP: usize = start(GROUPS, 10);
pub const CHAIN: usize = start(GROUPS, 11);
pub const MATRIX: usize = start(GROUPS, 14);
pub const WAVE_TABLES: [&str; 4] = ["lfo 1", "lfo 2", "lfo 3", "lfo 4"];

pub const fn cloud_at(k: usize) -> usize {
    start(GROUPS, 1) + k * Y::N
}
pub const fn env_at(k: usize) -> usize {
    ENV + k * crate::kit::env::E::N
}
pub const fn lfo_at(k: usize) -> usize {
    LFO + k * crate::kit::lfo::L::N
}

static LAYOUT: Layout = Layout {
    defs: ALL,
    links: MATRIX,
    slots: SLOTS,
    mode: P::MODE as usize,
    voices: P::COUNT as usize,
    glide: P::GLIDE as usize,
    glide_all: P::GLIDE_ALL as usize,
    touch: P::TOUCH as usize,
    tune: P::TUNE as usize,
    level: P::LEVEL as usize,
    envs: &[env_at(0), env_at(1), env_at(2)],
    env_from: ENV1,
    lfos: &[lfo_at(0), lfo_at(1), lfo_at(2), lfo_at(3)],
    lfo_from: LFO1,
    waves: &WAVE_TABLES,
    arp: ARP,
    chain: CHAIN,
    places: PLACES,
    most: VOICES,
    over: |_, _| 1,
    order,
    gain: 0.6,
};

/// For both clouds what they are made of, the first zone that is needed and those that notes have
/// missed, which [`Mist::order`] adds.
fn order(x: &[f32]) -> [f32; 12] {
    // A cloud that is turned down all the way, and that nothing can turn up, needs no sound.
    let balance = P::BALANCE as usize;
    let moves = x[P::W_BALANCE as usize] != 0.0
        || (0..SLOTS).map(|k| MATRIX + k * X::N).any(|at| x[at + X::FROM as usize] > 0.0 && x[at + X::TO as usize] as usize == balance + 1);
    let mut out = [0.0; 12];
    for k in 0..2 {
        let p = |y: Y| x[cloud_at(k) + y as usize];
        let off = !moves && if k == 0 { x[balance] > 0.9999 } else { x[balance] < -0.9999 };
        out[3 * k] = if off { source::unheard(p(Y::SOURCE)) } else { p(Y::SOURCE) };
        out[3 * k + 1] = source::first_zone(p(Y::SEMI) + x[P::TUNE as usize]);
    }
    out
}

pub const SPEC: Spec = Spec {
    name: "Cloudwright",
    id: "cloudwright",
    tagline: "Clouds of grains from choirs, strings, glass and your own recordings",
    size: (1240.0, 740.0),
    theme: Theme::new(0xcfd9ec, 0xf3f1f7, 0x2f3a5c, 0xe07a6e)
        .second(0x5a86c8)
        .glass(0xdfe7f5)
        .dim(0x5f6b8c)
        .line(0xb4bfd8)
        .knob(Knob::Arc, 0xffffff)
        .surface(Surface::Flat)
        .faces(Face::Round, Face::Light)
        .round(14.0),
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Synth::<Mist>::new(&LAYOUT, rate)),
    heavy: Some(|order, shared, _| {
        Box::new([0, 3].map(|k| source::get(order[k], order[k + 1], order[k + 2], shared))) as Box<dyn Any + Send>
    }),
    face: face::draw,
    ..Spec::BASE
};

/// How loud a grain is on its way from 0 to 1.
pub fn shape(kind: usize, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let hann = |t: f32| 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
    match kind {
        0 => hann(t),
        1 => (hann(t).powi(2) * 1.15).min(1.0),
        2 => {
            if t < 0.25 {
                hann(2.0 * t)
            } else if t > 0.75 {
                hann(2.0 * t)
            } else {
                1.0
            }
        }
        3 => 1.0 - (2.0 * t - 1.0).abs(),
        4 => (t * 50.0).min(1.0) * (-5.0 * t).exp() * (1.0 - t).min(0.2) * 5.0,
        5 => shape(4, 1.0 - t),
        6 => hann((2.0 * t).fract()) * if t < 0.5 { 1.0 } else { 0.7 },
        _ => (t * 40.0).min((1.0 - t) * 40.0).min(1.0),
    }
}

const FINE: usize = 256;

/// Snaps a note to the nearest one of a scale.
fn snap(note: i32, scale: &[i32], key: i32) -> i32 {
    (0..12).flat_map(|d| [note + d, note - d]).find(|n| scale.contains(&(n - key).rem_euclid(12))).unwrap_or(note)
}

const TONES: [&[i32]; 5] =
    [&[0, 2, 4, 7, 9], &[0, 2, 4, 5, 7, 9, 11], &[0, 2, 3, 5, 7, 8, 10], &[0, 2, 3, 5, 7, 9, 10], &[0, 2, 4, 6, 8, 10]];
const DESERT: &[i32] = &[0, 1, 4, 5, 7, 8, 11];

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    layer: bool,
    zone: usize,
    wait: usize,
    at: f64,
    step: f32,
    turn: f32,
    by: f32,
    shape: usize,
    l: f32,
    r: f32,
    /// How far the treble comes through, 1 for all of it.
    open: f32,
    low: Pole,
    place: f32,
    pitch: f32,
}

#[derive(Clone, Copy, Default)]
struct Layer {
    /// Samples until the next grain.
    wait: f32,
    travel: f32,
    /// Loudness of the grains, moves gently when the number of them changes.
    even: f32,
}

/// A value that wanders smoothly from one chance to the next.
#[derive(Clone, Copy, Default)]
struct Wind {
    t: f32,
    a: f32,
    b: f32,
}

impl Wind {
    fn step(&mut self, by: f32, rng: &mut Rng) -> f32 {
        self.t += by;
        if self.t >= 1.0 {
            self.t = self.t.fract();
            self.a = self.b;
            self.b = rng.both();
        }
        let t = self.t * self.t * (3.0 - 2.0 * self.t);
        mix(self.a, self.b, t)
    }
}

pub struct Mist {
    k: usize,
    grains: [Grain; GRAINS],
    layers: [Layer; 2],
    filter: Filter,
    winds: [Wind; 5],
    shown: bool,
    /// The sum of the grains, which waits for the filter, and how loud it is at both ends.
    sound: [[f32; MOST]; 2],
    set: filter::Set,
    gain: [f32; 2],
    waits: bool,
    /// Whether the filter changes anything.
    filters: bool,
}

/// Reads `y.len()` samples of a zone from `at` on and returns the next place.
fn read(z: &Zone, at: f64, step: f64, y: &mut [f32]) -> f64 {
    let whole = z.len as f64;
    let end = at + step * y.len() as f64;
    if end >= whole || end < 0.0 || !z.is_whole() {
        return around(z, at, step, y);
    }
    // Added to a small number, it leaves the nearest whole number, also as the lowest bits.
    const ROUND: f32 = 12_582_912.0;
    let n = y.len();
    let first = at as usize;
    let (from, by) = ((at - first as f64) as f32, step as f32);
    let (mut spot, mut f) = ([0i32; MOST], [0f32; MOST]);
    for (i, (spot, f)) in spot[..n].iter_mut().zip(&mut f).enumerate() {
        let x = from + by * i as f32;
        let near = (x + ROUND) - ROUND;
        let whole = near - if near > x { 1.0 } else { 0.0 };
        *spot = (whole + ROUND).to_bits() as i32 - ROUND.to_bits() as i32;
        *f = x - whole;
    }
    let gain = z.gain();
    // Four samples at once, whose neighbours are turned from rows into columns.
    for (i, y) in y.chunks_mut(4).enumerate() {
        let [a, b, c, d] = z.columns(std::array::from_fn(|k| (first as i32 + spot[4 * i + k]) as usize));
        let f = &f[4 * i..4 * i + 4];
        let four: [f32; 4] = std::array::from_fn(|k| gain * spline([a[k], b[k], c[k], d[k]], f[k]));
        y.copy_from_slice(&four[..y.len()]);
    }
    end
}

/// The cubic spline whose weights a zone holds.
#[inline(always)]
fn spline([p0, p1, p2, p3]: [f32; 4], f: f32) -> f32 {
    let (c0, c1, c2, c3) =
        ((p0 + 4.0 * p1 + p2) * (1.0 / 6.0), 0.5 * (p2 - p0), 0.5 * (p0 + p2) - p1, (p3 - p0) * (1.0 / 6.0) + 0.5 * (p1 - p2));
    ((c3 * f + c2) * f + c1) * f + c0
}

/// [`read`] where it passes the end of the zone.
#[inline(never)]
fn around(z: &Zone, mut at: f64, step: f64, y: &mut [f32]) -> f64 {
    let whole = z.len as f64;
    let gain = z.gain();
    for y in y {
        let i = at as usize;
        *y = gain * spline(z.four(i), (at - i as f64) as f32);
        at += step;
        if at >= whole {
            at -= whole;
        } else if at < 0.0 {
            at += whole;
        }
    }
    at
}

pub struct Data {
    sources: [Arc<Source>; 2],
    shapes: Box<[[f32; FINE + 2]; 8]>,
    held: [u8; 16],
    count: usize,
    drone: Drone,
    blur: Blur,
    sky: Sky,
}

impl Data {
    /// [`shape`] from a table.
    #[inline]
    fn height(&self, kind: usize, t: f32) -> f32 {
        let y = t.clamp(0.0, 1.0) * FINE as f32;
        let i = y as usize;
        let s = &self.shapes[kind.min(7)];
        mix(s[i], s[i + 1], y - i as f32)
    }
}

impl Mist {
    /// Lets a grain go at `wait` samples from now.
    #[allow(clippy::too_many_arguments)]
    fn throw(&mut self, second: bool, wait: usize, x: &[f32], b: &Basics, m: &Moment<Data>, wind: &[f32; 5], rng: &mut Rng) {
        let Some(g) = self.grains.iter_mut().find(|g| !g.on) else {
            return;
        };
        let p = |y: Y| x[cloud_at(second as usize) + y as usize];
        let shared = |p: P| x[p as usize];
        let source = &m.data.sources[second as usize];
        let base = if p(Y::FOLLOW) > 0.5 { b.pitch } else { 60.0 + shared(P::TUNE) };
        let mut pitch =
            base + p(Y::SEMI) + 0.01 * p(Y::FINE) + 0.6 * p(Y::DETUNE).powi(2) * rng.both() + 0.5 * shared(P::W_PITCH).powi(2) * wind[4];
        let reach = p(Y::SCATTER);
        if reach > 0.5 && rng.unit() < p(Y::OFTEN) {
            let far = reach * rng.both();
            let note = b.note.key as i32;
            pitch += match shared(P::SCALE) as usize {
                0 => far,
                1 => 12.0 * (far / 12.0).round(),
                2 => {
                    let k = (far / 6.0).round() as i32;
                    (12 * k.div_euclid(2) + 7 * k.rem_euclid(2)) as f32
                }
                9 if m.data.count > 0 => m.data.held[(rng.bits() >> 8) as usize % m.data.count] as f32 - note as f32,
                9 => 0.0,
                k => {
                    let scale = if k == 8 { DESERT } else { TONES[(k - 3).min(4)] };
                    (snap(note + far.round() as i32, scale, shared(P::KEY) as i32) - note) as f32
                }
            };
        }
        let (zone, speed) = source.at(pitch);
        let long = source.len(zone) as f64;
        let place =
            (p(Y::PLACE) + self.layers[second as usize].travel + 0.35 * shared(P::W_PLACE) * wind[0] + p(Y::SPRAY).powf(1.5) * rng.both())
                .rem_euclid(1.0);
        let size = (p(Y::SIZE) * (1.5 * shared(P::W_SIZE) * wind[1]).exp2() * (1.0 + 0.3 * p(Y::JITTER) * rng.both())).clamp(0.004, 4.0);
        let samples = size * m.fast;
        let mut step = speed / m.fast;
        let mut at = place as f64 * long;
        if rng.unit() < p(Y::REVERSE) {
            at = (at + (samples * step) as f64).rem_euclid(long);
            step = -step;
        }
        let (l, r) = pan(p(Y::SPREAD) * rng.both());
        let dark = p(Y::DARK) * rng.unit();
        *g = Grain {
            on: true,
            layer: second,
            zone,
            wait,
            at: at.min(long - 1.0),
            step,
            turn: 0.0,
            by: 1.0 / samples,
            shape: p(Y::SHAPE) as usize,
            l,
            r,
            open: if dark > 0.01 { corner(18_000.0 * (-6.5 * dark).exp2(), m.fast) } else { 1.0 },
            low: Pole::default(),
            place,
            pitch,
        };
    }
}

impl Voice for Mist {
    type Data = Data;

    fn data(rate: f32) -> Data {
        let mut shapes = Box::new([[0f32; FINE + 2]; 8]);
        for (k, s) in shapes.iter_mut().enumerate() {
            for (i, y) in s.iter_mut().enumerate() {
                *y = if i >= FINE { 0.0 } else { shape(k, i as f32 / FINE as f32) };
            }
        }
        let none = source::nothing();
        Data {
            sources: [none.clone(), none],
            shapes,
            held: [0; 16],
            count: 0,
            drone: Drone::default(),
            blur: Blur::new(),
            sky: Sky::new(rate),
        }
    }

    fn new(rate: f32, k: usize) -> Self {
        Self {
            k,
            grains: [Grain::default(); GRAINS],
            layers: Default::default(),
            filter: Filter::new(rate),
            winds: Default::default(),
            shown: false,
            sound: [[0.0; MOST]; 2],
            set: filter::Set::default(),
            gain: [0.0; 2],
            waits: false,
            filters: false,
        }
    }

    fn take(d: &mut Data, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        match new.downcast::<[Arc<Source>; 2]>() {
            Ok(mut new) => {
                // Grains look up their zone in every slice, so another sound may come at any time.
                std::mem::swap(&mut d.sources, &mut *new);
                Some(new)
            }
            Err(new) => Some(new),
        }
    }

    fn order(d: &Data, order: &mut [f32; 12]) {
        for (k, s) in d.sources.iter().enumerate() {
            order[3 * k + 2] = s.wanted();
        }
    }

    fn ready(&mut self, x: &[f32]) {
        self.filter.ready(x[P::KIND as usize] as usize);
    }

    fn begin(&mut self, _: &Basics, _: &Data, fresh: bool, rng: &mut Rng) {
        if fresh {
            self.grains = [Grain::default(); GRAINS];
            self.filter.clear();
            self.winds.iter_mut().for_each(|w| *w = Wind { t: rng.unit(), a: rng.both(), b: rng.both() });
        }
        self.layers = Default::default();
    }

    fn play(&mut self, b: &mut Basics, m: &Moment<Data>, rng: &mut Rng, _: &mut [f32], _: &mut [f32]) {
        let speed = b.x[P::W_SPEED as usize] * m.dt;
        // Every wind has its own pace, else all of them would turn together.
        let wind: [f32; 5] = std::array::from_fn(|k| self.winds[k].step(speed * [1.0, 0.83, 1.21, 0.67, 1.43][k], rng));
        b.from[WEATHER..WEATHER + 3].copy_from_slice(&[wind[0], wind[2], wind[3]]);
        let len = m.len;
        let balance = (b.x[P::BALANCE as usize] + b.x[P::W_BALANCE as usize] * wind[3]).clamp(-1.0, 1.0);
        let sides = [(0.5 * (1.0 - balance)).sqrt(), (0.5 * (1.0 + balance)).sqrt()];
        let mut gains = [0f32; 2];
        for (k, side) in sides.into_iter().enumerate() {
            let x = &b.x;
            let p = |y: Y| x[cloud_at(k) + y as usize];
            let v = p(Y::SPEED);
            if x[P::FREEZE as usize] < 0.5 {
                // At a quarter of the way it goes as fast as the sound itself.
                let whole = m.data.sources[k].seconds;
                self.layers[k].travel = (self.layers[k].travel + 4.0 * v * v.abs() * m.dt / whole).rem_euclid(1.0);
            }
            if side < 0.01 {
                continue;
            }
            let size = p(Y::SIZE).clamp(0.004, 4.0);
            let step = beats(p(Y::SYNC));
            let wanted = if step > 0.0 { m.ctx.tempo / 60.0 / step } else { p(Y::DENSITY) };
            // No more grains than there is room for.
            let density = wanted.min(0.42 * GRAINS as f32 / size);
            let even = 1.0 / (1.0 + 0.45 * density * size).sqrt();
            let q = &mut self.layers[k];
            q.even = if q.even == 0.0 { even } else { q.even + (even - q.even) * (m.dt * 12.0).min(1.0) };
            gains[k] = 1.6 * side * p(Y::LEVEL).powi(2) * q.even;
            while self.layers[k].wait < len as f32 {
                let wait = self.layers[k].wait.max(0.0) as usize;
                self.throw(k == 1, wait, &b.x, b, m, &wind, rng);
                let uneven = 1.0 + b.x[cloud_at(k) + Y::JITTER as usize] * 0.95 * rng.both();
                self.layers[k].wait += (m.fast / density * uneven).max(1.0);
            }
            self.layers[k].wait -= len as f32;
        }
        self.sound = [[0.0; MOST]; 2];
        let [a, c] = &mut self.sound;
        for g in self.grains.iter_mut().filter(|g| g.on) {
            let source = &m.data.sources[g.layer as usize];
            let from = g.wait;
            g.wait = 0;
            let n = ((1.0 - g.turn) / g.by).ceil().clamp(1.0, (len - from) as f32) as usize;
            let window = |t: f32| m.data.height(g.shape, t);
            let next = g.turn + g.by * n as f32;
            let w = window(g.turn);
            let dw = (window(next) - w) / n as f32;
            g.turn = next;
            let Some(z) = source.zone(g.zone) else {
                // Its sound is only planned. The grain goes on, for the case that it comes.
                g.at = (g.at + g.step as f64 * n as f64).rem_euclid(source.len(g.zone) as f64);
                g.on = g.turn < 1.0;
                continue;
            };
            let gain = gains[g.layer as usize];
            let (gl, gr) = (g.l * gain, g.r * gain);
            // Another sound may have come in the meantime, which can be shorter.
            let at = if g.at < z.len as f64 { g.at } else { 0.0 };
            let mut y = [0f32; MOST];
            let y = &mut y[..n];
            g.at = read(z, at, g.step as f64, y);
            if g.open < 1.0 {
                g.low.lows(y, g.open);
            }
            for (i, ((y, y1), y2)) in y.iter().zip(&mut a[from..from + n]).zip(&mut c[from..from + n]).enumerate() {
                let y = y * (w + dw * i as f32);
                *y1 += y * gl;
                *y2 += y * gr;
            }
            g.on = g.turn < 1.0;
        }
        let x = &b.x;
        let p = |p: P| x[p as usize];
        let hz = p(P::HZ)
            * (p(P::BY_KEY) * (b.pitch - 60.0) / 12.0 + 6.0 * p(P::BY_ENV) * b.from[ENV1 + 1] + 2.5 * p(P::W_COLOUR) * wind[2]).exp2();
        self.set = filter::Set { kind: p(P::KIND) as usize, hz, res: p(P::RES), drive: p(P::PUSH), more: p(P::MORE) };
        // An open low-pass that does nothing need not be calculated.
        self.filters = hz < 19_000.0 || self.set.drive > 0.0 || !(8..=10).contains(&self.set.kind);
        self.gain = [b.gain, b.goal];
        self.waits = true;
        b.loud = b.goal.min(1.0);
        // The window draws every grain as a drop of light.
        let ends = !b.env[0].is_on() && b.goal <= 1e-5;
        let from = show::MORE + self.k * SEEN * 3;
        for (i, g) in self.grains.iter().take(SEEN).enumerate() {
            let on = g.on && !ends;
            let place = g.place + if g.layer { 2.0 } else { 0.0 };
            m.ctx.probe(from + 3 * i, place);
            m.ctx.probe(from + 3 * i + 1, g.pitch);
            m.ctx.probe(from + 3 * i + 2, if on { m.data.height(g.shape, g.turn) * (0.25 + 0.75 * b.goal.min(1.0)) } else { 0.0 });
        }
        self.shown = !ends;
    }

    fn finish(voices: &mut [(Basics, Self)], m: &Moment<Data>, l: &mut [f32], r: &mut [f32]) {
        let jobs = voices.iter_mut().filter(|(_, v)| v.waits && v.filters).map(|(_, v)| {
            let [l, r] = &mut v.sound;
            filter::Job { filter: &mut v.filter, l: &mut l[..m.len], r: &mut r[..m.len], set: v.set }
        });
        filter::run_all(jobs, m.fast);
        let step = 1.0 / m.len as f32;
        for (_, v) in voices.iter_mut().filter(|v| v.1.waits) {
            v.waits = false;
            let ([a, c], [from, to]) = (&v.sound, v.gain);
            for (i, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                let g = from + (to - from) * ((i + 1) as f32 * step);
                *l += a[i] * g;
                *r += c[i] * g;
            }
        }
    }

    fn show(&self, _: &Basics, _: &Data, ctx: &Ctx, any: bool) {
        for (k, q) in self.layers.iter().enumerate() {
            ctx.probe(show::OWN + k, if any { q.travel } else { 0.0 });
        }
        for (k, w) in self.winds.iter().enumerate() {
            let t = w.t * w.t * (3.0 - 2.0 * w.t);
            ctx.probe(show::OWN + 2 + k, mix(w.a, w.b, t));
        }
    }

    fn after(d: &mut Data, l: &mut [f32], r: &mut [f32], x: &[f32], ctx: &Ctx) {
        d.blur.run(l, r, x, ctx.rate);
        d.sky.run(l, r, x);
        ctx.probe(show::OWN + 8, d.drone.wanted.count_ones() as f32);
    }

    fn hears(d: &mut Data, e: Event, x: &[f32]) -> bool {
        match e {
            Event::On { key, .. } => {
                if d.count < d.held.len() {
                    d.held[d.count] = key;
                    d.count += 1;
                }
            }
            Event::Off { key, .. } => {
                if let Some(i) = d.held[..d.count].iter().position(|k| *k == key) {
                    d.held.copy_within(i + 1..d.count, i);
                    d.count -= 1;
                }
            }
            _ => {}
        }
        d.drone.hears(e, x[P::DRONE as usize] as usize, d.count)
    }

    fn steps(d: &mut Data, x: &[f32], ctx: &mut Ctx, _: Time, left: usize, out: &mut Notes) -> usize {
        d.drone.run(x, left as f32 / ctx.rate, out);
        left
    }

    fn clear(d: &mut Data) {
        d.count = 0;
        d.drone = Drone { quiet: true, ..Drone::default() };
        d.blur.clear();
        d.sky.space.clear();
    }
}

/// Holds notes without hands: the last ones that were played, or a chord that changes slowly.
struct Drone {
    wanted: u128,
    sounds: u128,
    vel: f32,
    root: i32,
    tones: [i32; 6],
    count: usize,
    chord: (usize, i32),
    wait: f32,
    /// After everything was stopped it waits for a key.
    quiet: bool,
    /// What the drone was set to when a key came since the last slice. The values of the slice
    /// are one slice old: a key right after the drone was switched on would be forgotten.
    heard: Option<usize>,
    rng: Rng,
}

impl Default for Drone {
    fn default() -> Self {
        Self {
            wanted: 0,
            sounds: 0,
            vel: 0.7,
            root: -1,
            tones: [0; 6],
            count: 0,
            chord: (usize::MAX, 0),
            wait: 0.0,
            quiet: false,
            heard: None,
            rng: Rng::new(99),
        }
    }
}

impl Drone {
    /// `held` keys are down after this event. True keeps the event away from the voices.
    fn hears(&mut self, e: Event, mode: usize, held: usize) -> bool {
        if mode == 0 {
            // Whatever began while the drone was off must also end.
            return false;
        }
        if let Event::On { key, vel, .. } = e {
            self.quiet = false;
            self.heard = Some(mode);
            self.vel = vel;
            if mode == 1 {
                if held <= 1 {
                    self.wanted = 0;
                }
                self.wanted |= 1 << (key & 127);
            } else {
                self.root = key as i32;
            }
        }
        // Ends go through, so that no key hangs that began before the drone.
        matches!(e, Event::On { .. })
    }

    fn run(&mut self, x: &[f32], seconds: f32, out: &mut Notes) {
        let p = |p: P| x[p as usize];
        match self.heard.take().unwrap_or(p(P::DRONE) as usize) {
            0 => self.wanted = 0,
            2 if !self.quiet => {
                let root = if self.root >= 0 { self.root } else { p(P::D_KEY) as i32 };
                let chord = (p(P::D_CHORD) as usize).min(CHORDS.len() - 1);
                let intervals = CHORDS[chord].1;
                if self.chord != (chord, root) {
                    self.chord = (chord, root);
                    self.count = intervals.len();
                    self.tones[..self.count].copy_from_slice(intervals);
                    self.wait = 4.0;
                }
                let wander = p(P::D_WANDER);
                self.wait -= seconds * wander * 1.5;
                if self.wait < 0.0 {
                    self.wait = 1.0 + 4.0 * self.rng.unit();
                    // One of the upper tones goes to another place in the chord. The lowest stays.
                    if self.count > 1 {
                        let which = 1 + (self.rng.bits() >> 8) as usize % (self.count - 1);
                        let tone = intervals[(self.rng.bits() >> 8) as usize % intervals.len()] + 12 * ((self.rng.bits() >> 8) as i32 % 2);
                        if !self.tones[..self.count].contains(&tone) {
                            self.tones[which] = tone;
                        }
                    }
                }
                self.wanted = self.tones[..self.count].iter().fold(0, |w, t| w | 1u128 << (root + t).clamp(0, 127));
            }
            2 => self.wanted = 0,
            _ => {}
        }
        // A few at a time: the list has only so much room.
        for _ in 0..4 {
            let gone = self.sounds & !self.wanted;
            let new = self.wanted & !self.sounds;
            if gone != 0 {
                let key = gone.trailing_zeros() as u8;
                self.sounds &= !(1 << key);
                out.push(Event::Off { key, ch: PATTERN, vel: 0.0 });
            } else if new != 0 {
                let key = new.trailing_zeros() as u8;
                self.sounds |= 1 << key;
                out.push(Event::On { key, ch: PATTERN, vel: self.vel });
            }
        }
    }
}

const WINDOW: usize = 4096;

/// Smears the spectrum over time: every line fades slowly and gets a new phase in every window.
struct Blur {
    lines: Later<Lines>,
    rng: Rng,
    was: f32,
    idle: usize,
}

struct Lines {
    stft: Stft,
    level: [Vec<f32>; 2],
    sum: Vec<f32>,
}

impl Blur {
    fn new() -> Self {
        let lines = WINDOW / 2 + 1;
        Self {
            lines: Later::new(move |_| Lines {
                stft: Stft::new(WINDOW, 4, 2, 2),
                level: [vec![0.0; lines], vec![0.0; lines]],
                sum: vec![0.0; lines + 1],
            }),
            rng: Rng::new(5),
            was: 0.0,
            idle: 0,
        }
    }

    fn clear(&mut self) {
        if let Some(l) = self.lines.get() {
            l.level.iter_mut().for_each(|l| l.fill(0.0));
        }
    }

    fn run(&mut self, l: &mut [f32], r: &mut [f32], x: &[f32], rate: f32) {
        let p = |p: P| x[p as usize];
        let to = p(P::BLUR);
        if to <= 0.0 && self.was <= 0.0 {
            if self.idle == 0 {
                self.clear();
            }
            self.idle = 1;
            self.lines.rest();
            return;
        }
        let Some(Lines { stft, level, sum }) = self.lines.need(1) else {
            return;
        };
        self.idle = 0;
        let hop = stft.hop() as f32 / rate;
        let keep = (-hop / (0.3 * p(P::B_TIME))).exp();
        let hold = p(P::B_HOLD) > 0.5;
        let reach = (p(P::B_WIDE).powi(2) * 60.0) as usize;
        let n = l.len() as f32;
        let rng = &mut self.rng;
        for (i, (a, b)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            let mut out = [0f32; 2];
            stft.tick(&[*a, *b], &mut out, |bins| {
                for (bins, level) in bins.iter_mut().zip(level.iter_mut()) {
                    if !hold {
                        for (m, x) in level.iter_mut().zip(bins.iter()) {
                            let now = (x.re * x.re + x.im * x.im).sqrt();
                            // Up quickly, down as slowly as asked.
                            *m = if now > *m { *m + (now - *m) * (1.0 - keep).max(0.35) } else { now + (*m - now) * keep };
                        }
                    }
                    if reach > 0 {
                        let mut s = 0.0;
                        for (y, m) in sum[1..].iter_mut().zip(level.iter()) {
                            s += m * m;
                            *y = s;
                        }
                    }
                    let last = level.len() - 1;
                    for (k, x) in bins.iter_mut().enumerate() {
                        let m = if reach > 0 {
                            // Wider at the top, as the ear hears it.
                            let far = 1 + reach * k / (k + 200);
                            let (a, b) = (k.saturating_sub(far), (k + far).min(last));
                            ((sum[b + 1] - sum[a]).max(0.0) / (b + 1 - a) as f32).sqrt()
                        } else {
                            level[k]
                        };
                        let t = rng.unit();
                        // Windows that know nothing of each other add up more softly.
                        (x.re, x.im) = (1.6 * m * sine(t), 1.6 * m * sine((t + 0.25).fract()));
                    }
                }
            });
            let m = self.was + (to - self.was) * (i as f32 + 1.0) / n;
            let (dry, wet) = ((1.0 - m).sqrt(), m.sqrt());
            *a = *a * dry + out[0] * wet;
            *b = *b * dry + out[1] * wet;
        }
        self.was = to;
    }
}

/// A large room in which the echo climbs.
struct Sky {
    space: Space,
    shift: Later<[[Shift; 2]; 2]>,
    soft: [Pole; 2],
    back: [[f32; SLICE]; 2],
    rate: f32,
    was: f32,
}

impl Sky {
    fn new(rate: f32) -> Self {
        let s = move |ms: f32| Shift::new(rate, ms);
        Self {
            space: Space::new(rate),
            shift: Later::new(move |_| [[s(94.0), s(121.0)], [s(103.0), s(113.0)]]),
            soft: Default::default(),
            back: [[0.0; SLICE]; 2],
            rate,
            was: 0.0,
        }
    }

    fn run(&mut self, l: &mut [f32], r: &mut [f32], x: &[f32]) {
        let p = |p: P| x[p as usize];
        let to = p(P::SKY);
        if to <= 0.0 && self.was <= 0.0 {
            self.space.rest();
            self.shift.rest();
            return;
        }
        let size = p(P::S_SIZE);
        let hold = p(P::S_HOLD) > 0.5;
        let room = Room {
            size: 0.3 + 2.2 * size * size,
            decay: p(P::S_DECAY),
            predelay: 0.004 + 0.05 * size,
            damp: 900.0 * 18f32.powf(p(P::S_TONE)),
            low: 120.0,
            diffusion: 0.9,
            motion: 0.45,
            early: 0.25 * (1.0 - size),
            width: 1.0,
            freeze: hold,
        };
        let climb = if hold { 0.0 } else { p(P::SHIMMER) };
        let ratio = STEPS[(p(P::INTERVAL) as usize).min(5)].map(|s| (s / 12.0).exp2());
        let n = l.len();
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..n {
            a[i] = l[i] + self.back[0][i];
            b[i] = r[i] + self.back[1][i];
        }
        self.back = [[0.0; SLICE]; 2];
        self.space.process(&mut a[..n], &mut b[..n], &room);
        if climb <= 0.0 {
            self.shift.rest();
        } else if let Some(shift) = self.shift.need(1) {
            // What comes back is higher and goes through the room again, so it climbs on and on.
            // It is bent softly, so that it can never grow without end.
            let k = corner(5500.0, self.rate);
            for (c, wet) in [&a, &b].into_iter().enumerate() {
                for i in 0..n {
                    let up = 0.7 * (shift[c][0].tick(wet[i], ratio[0]) + shift[c][1].tick(wet[i], ratio[1]));
                    let up = self.soft[c].low(up, k) * climb * 0.62;
                    self.back[c][i] = 0.8 * (1.25 * up).tanh();
                }
            }
        }
        for i in 0..n {
            let m = self.was + (to - self.was) * (i as f32 + 1.0) / n as f32;
            let (dry, wet) = ((1.0 - 0.75 * m * m).sqrt(), 1.5 * m);
            l[i] = l[i] * dry + a[i] * wet;
            r[i] = r[i] * dry + b[i] * wet;
        }
        self.was = to;
    }
}

#[cfg(test)]
mod reading {
    use super::*;

    #[test]
    fn many_samples_at_once_are_the_same_as_one_by_one() {
        let mut rng = Rng::new(4);
        let mut data: Vec<f32> = (0..5000).map(|i| (i as f32 * 0.3).sin() + 0.1 * rng.both()).collect();
        data.extend_from_within(..4);
        let z = Zone::test(data, 5000);
        let mut far = 0f32;
        for step in [0.37, 1.0, 2.9, -0.61, -1.7] {
            let (mut at, mut old) = (13.7, 13.7);
            for round in 0..900 {
                let n = 1 + round % MOST;
                let (mut x, mut y) = ([0f32; MOST], [0f32; MOST]);
                at = read(&z, at, step, &mut x[..n]);
                old = around(&z, old, step, &mut y[..n]);
                assert!((at - old).abs() < 1e-6, "{step}: {at} {old}");
                far = x.iter().zip(&y).fold(far, |m, (x, y)| m.max((x - y).abs()));
            }
        }
        assert!(far < 3e-5, "{far}");
    }
}

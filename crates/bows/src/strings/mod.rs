//! Stringwright: bowed strings that are calculated. Hair and rosin stick to the string and slip,
//! as measured by those who study it; bodies come from their resonances; and the players have
//! hands, ears and a place on the stage.

mod bank;
mod body;
pub mod face;
pub mod parts;
mod play;
mod sounds;
mod string;
mod tail;
#[cfg(test)]
mod tests;

use crate::line::Length;
use crate::player::{self, FROM, Hands, Mood, SWITCHES, Swell, TRILLS, intensity, place, slide_time, switch_base};
use body::{Seat, Shape};
use parts::{GROUPS, KINDS, MOST_PARTS, NAMES, POSITIONS, Part, SEATS, parts, string_for};
use play::{Act, Player, STROKES, Stroke, Style};
use std::any::Any;
use std::sync::Arc;
use string::Rosin;
use tail::Pair;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::crew::Crew;
use wright_dsp::modal::{Modal, Mode};
use wright_dsp::space::{Room, Space};
use wright_dsp::{db, glide, mix};

pub const VOICES: &[&str] = &["Chords", "One line", "Lines and chords", "Double stops"];
pub const STRINGS: &[&str] = &["Synthetic core", "Gut", "Steel", "Wound silk"];
pub const MUTES: &[&str] = &["None", "Mute", "Practice mute"];
pub const TOUCHES: &[&str] = &["Off", "Octave", "Twelfth", "Two octaves"];
pub const PEDALS: &[&str] = &["Holds notes", "Changes the bow", "Joins notes"];
/// The first six as for everybody; the last two draw the bow by hand.
pub const LEAD: &[&str] = &[FROM[0], FROM[1], FROM[2], FROM[3], FROM[4], FROM[5], "Wheel is the bow", "Pedal is the bow"];
pub const BEATS: &[&str] = wright_core::common::SYNC;

params! { P {
    "Instrument" {
        KIND = Def::pick("kind", "Instrument", NAMES, 0),
        GROUP = Def::pick("group", "Who plays", GROUPS, 0),
        PLAYERS = Def::whole("players", "Players", 2.0, 16.0, 8.0),
        STRING = Def::pick("string", "Strings", STRINGS, 0),
        POSITION = Def::pick("position", "Left hand", POSITIONS, 0),
        SIZE = Def::num("size", "Size", 0.75, 1.4, 1.0, Unit::Percent),
        AIR = Def::both("air", "Air", 0.0),
        HILL = Def::both("hill", "Bridge", 0.0),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        RING = Def::num("wood_ring", "Wood rings", 0.4, 2.5, 1.0, Unit::Percent),
        MUTE = Def::pick("mute", "Mute", MUTES, 0),
        SYMPATHY = Def::num("sympathy", "Free strings", 0.0, 2.0, 1.0, Unit::Percent),
        LETRING = Def::num("let_ring", "Plucks ring", 0.3, 4.0, 1.0, Unit::Percent)
    }
    "Bow" {
        STROKE = Def::pick("stroke", "Stroke", STROKES, 0),
        PRESS = Def::both("press", "Pressure", 0.0),
        PLACE = Def::pct("place", "Place", 0.40),
        SPEED = Def::both("bow_speed", "Speed", 0.0),
        SAFE = Def::pct("safe", "Keeps it singing", 0.85),
        ATTACK = Def::pct("attack", "Attack", 0.5),
        BITE = Def::pct("bite", "Bite", 0.5),
        RELEASE = Def::pct("release", "Release", 0.4),
        LIFT = Def::switch("lift", "Stays on the string", false),
        ROSIN = Def::pct("rosin", "Rosin", 0.5),
        NOISE = Def::pct("noise", "Bow noise", 0.4),
        HAIR = Def::num("hair", "Bow length", 0.0, 3.0, 1.4, Unit::Percent),
        TREM_RATE = Def::hz("trem_speed", "Tremolo", 3.0, 16.0, 7.5),
        TREM_BEAT = Def::pick("trem_beat", "Tremolo beat", BEATS, 0)
    }
    "Left hand" {
        VIBRATO = Def::num("vibrato", "Vibrato", 0.0, 2.5, 1.0, Unit::Percent),
        VIB_RATE = Def::num("vib_rate", "Vibrato speed", 0.5, 1.6, 1.0, Unit::Percent),
        VIB_DELAY = Def::secs("vib_delay", "Starts after", 0.0, 1.5, 0.22),
        WILD = Def::num("wild", "Human", 0.0, 2.0, 1.0, Unit::Percent),
        GLIDE = Def::pct("glide", "Slides", 0.22),
        GLIDE_TOUCH = Def::switch("glide_touch", "Softer slides longer", true),
        SCOOP = Def::both("scoop", "Starts below", 0.0),
        HARMONIC = Def::pick("harmonic", "Harmonics", TOUCHES, 0),
        TRILL = Def::pick("trill", "Trill", TRILLS, 0),
        TRILL_RATE = Def::hz("trill_rate", "Trill speed", 3.0, 14.0, 6.6)
    }
    "Expression" {
        FROM_ = Def::pick("from", "Loudness from", LEAD, 0),
        DYNAMICS = Def::pct("dynamics", "Loudness", 0.55),
        RANGE = Def::num("range", "Range", 6.0, 48.0, 28.0, Unit::Db),
        FEELING = Def::pct("feeling", "Feeling", 0.6),
        WHEEL = Def::pct("wheel", "Wheel adds vibrato", 0.5),
        VOICES_ = Def::pick("voices", "Playing", VOICES, 2),
        SWITCH = Def::pick("switch", "Key switches", SWITCHES, 0),
        PEDAL = Def::pick("pedal", "Sustain pedal", PEDALS, 0),
        LEVEL = Def::db("level", "Level", -18.0, 12.0, 0.0)
    }
    "Stage" {
        SEATS_ = Def::pick("seats", "Seats", SEATS, 0),
        DIVISI = Def::switch("divisi", "Chords are divided", true),
        TIMING = Def::pct("timing", "Not together", 0.35),
        TUNE = Def::pct("tune", "Not in tune", 0.35),
        FIRST = Def::db("first", "Violins I", -24.0, 6.0, 0.0),
        SECOND = Def::db("second", "Violins II", -24.0, 6.0, 0.0),
        VIOLAS = Def::db("violas", "Violas", -24.0, 6.0, 0.0),
        CELLOS = Def::db("cellos", "Cellos", -24.0, 6.0, 0.0),
        BASSES = Def::db("basses", "Basses", -24.0, 6.0, 0.0),
        DISTANCE = Def::pct("distance", "Distance", 0.25),
        WIDE = Def::pct("wide", "Width", 0.7),
        ROOM = Def::pct("room", "Room", 0.25),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.5)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Stringwright",
    id: "stringwright",
    tagline: "Bowed strings from one violin to a full string orchestra",
    size: (1180.0, 660.0),
    theme: Theme::new(0x101f19, 0x1a3028, 0xf4ead2, 0xe59c3c)
        .second(0xc04a2c)
        .glass(0x0a1410)
        .dim(0x9db5a6)
        .line(0x35523f)
        .knob(Knob::Wood, 0x6b3216)
        .faces(Face::Serif, Face::Serif)
        .round(4.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Orchestra::new(rate, shared)),
    heavy: Some(|order, shared, rate| Box::new(build(order, shared, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    swell: false,
    ..Spec::BASE
};

const SLOTS: usize = 4;
pub const POOL: usize = 56;
const NOTES: usize = 24;

/// First probe of the players' lights and of the curve of the body.
pub const LIGHTS: usize = 32;
/// How strongly each string moves, and the key that sounds on it.
pub const SWING: usize = 8;
pub const NOTE_OF: usize = 16;
pub const CURVE: usize = 256;
pub const CURVE_POINTS: usize = 160;

/// Which body a kind of instrument uses in a group.
fn slot_of(group: usize, kind: usize) -> usize {
    if group < 2 { 0 } else { kind.min(SLOTS - 1) }
}

/// All bodies on the stage.
#[derive(Default)]
pub struct Bodies {
    pairs: [Option<Box<Pair>>; SLOTS],
}

fn shape_of(o: &[f32; 12], slot: usize) -> Shape {
    Shape { size: o[2], ring: o[3], air: o[4], hill: o[5], bright: o[6], mute: o[7] as usize, seed: 1 + o[1] as u32 * 3 + slot as u32 }
}

fn build(o: &[f32; 12], shared: &Shared, rate: f32) -> Bodies {
    let group = o[0] as usize;
    let seats = o[11] as usize;
    let (all, n) = parts(group, o[1] as usize, seats % 8);
    let mut pairs = [None, None, None, None];
    for p in &all[..n] {
        let slot = slot_of(group, p.kind);
        if pairs[slot].is_some() {
            continue;
        }
        let kind = &KINDS[p.kind];
        let low = kind.shell.low[0].0 / o[2];
        let seconds = (22.0 / low).clamp(0.07, 0.30) * (0.6 + 0.4 * o[3]) + 0.05 * o[10].min(1.0);
        let ir = body::responses(kind.shell, &shape_of(o, slot), rate, (seconds * rate) as usize);
        let first = wright_dsp::hz(kind.strings[0] as f32);
        let weight = body::weight(&ir, first * 1.2, first * 6.0, rate);
        if slot == 0 || (group >= 2 && slot == 2) {
            // The window shows the body of the instrument, or of the cellos in a group.
            for k in 0..CURVE_POINTS {
                let f = 40.0 * 250f64.powf(k as f64 / (CURVE_POINTS - 1) as f64);
                let g = wright_dsp::spectrum::response_at(&ir[0], f, rate as f64) as f32 / weight.max(1e-9);
                shared.probe[CURVE + k].set(g);
            }
        }
        let seat = Seat {
            x: p.seat.0 * 0.5 * (p.kind > 0) as u8 as f32,
            y: (p.seat.1 * (0.35 + 2.0 * o[9])).max(0.8),
            stage: o[8],
            echo: o[10],
            width: (seats / 8) as f32 / 20.0,
        };
        let mut ir = body::staged(ir, &seat, rate);
        for side in &mut ir {
            for x in side.iter_mut() {
                *x /= weight.max(1e-9);
            }
        }
        pairs[slot] = Some(Box::new(Pair::new(&ir, slot)));
    }
    Bodies { pairs }
}

#[derive(Clone, Copy, Default)]
struct Note {
    on: bool,
    key: u8,
    ch: u8,
    vel: f32,
    down: bool,
    kept: bool,
    t: f32,
    from: f32,
    heat: f32,
    count: [u8; MOST_PARTS],
    gain: f32,
    age: u64,
    up: bool,
}

struct Orchestra {
    rate: f32,
    players: Crew<Player>,
    length: Length,
    /// How far the wheel bends everything down, in semitones.
    bent: f32,
    /// Even and odd slices.
    turn: usize,
    notes: [Note; NOTES],
    held: Vec<u8>,
    clock: u64,
    hands: Hands,
    mood: Mood,
    learned: Vec<[f32; 128]>,
    bodies: Bodies,
    /// The ones before them, which still fade out.
    leaving: Option<Box<Bodies>>,
    fade: f32,
    under: Vec<Modal>,
    under_for: [f32; 6],
    space: Space,
    bow_up: bool,
    /// Chosen with the key switches: stroke, harmonics, mute, trill.
    switched: [Option<usize>; 4],
    seen: [f32; 4],
    arm: (f32, f32),
    gliding: [f32; 3],
    silence: f32,
    waited: f32,
    layout: [f32; 3],
}

/// The room everybody plays in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.25 + 1.0 * size,
        decay: 0.5 + 2.4 * size * size,
        predelay: 0.006 + 0.022 * size,
        damp: 5600.0,
        low: 110.0,
        diffusion: 0.85,
        motion: 0.12,
        early: 0.25,
        width: 1.0,
        freeze: false,
    }
}

impl Orchestra {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        Self {
            rate,
            turn: 0,
            players: Crew::new(POOL, 8, |k, longest| Player::new(k as u32 + 1, longest)),
            length: Length::default(),
            bent: 0.0,
            notes: [Note::default(); NOTES],
            held: Vec::with_capacity(128),
            clock: 0,
            hands: Hands::default(),
            mood: Mood::default(),
            learned: vec![[1.0; 128]; KINDS.len()],
            bodies: Bodies::default(),
            leaving: None,
            fade: 1.0,
            under: (0..SLOTS).map(|_| Modal::new(160, rate)).collect(),
            under_for: [f32::NAN; 6],
            space: Space::new(rate),
            bow_up: false,
            switched: [None; 4],
            seen: [f32::NAN; 4],
            arm: (0.0, 0.0),
            gliding: [0.0; 3],
            silence: 9.0,
            waited: 0.0,
            layout: [f32::NAN; 3],
        }
    }

    fn style(&self, v: &Values, ctx: &Ctx) -> Style {
        let (stick, slip) = (0.55 + 0.5 * v[P::ROSIN], 0.30);
        let (gleam, rough) = [(1.0, 1.0), (0.62, 1.7), (1.45, 0.8), (0.78, 1.3)][v.pick(P::STRING).min(3)];
        let beat = wright_core::common::BEATS[v.pick(P::TREM_BEAT).min(12)];
        let wheel = if v.pick(P::FROM_) == 2 || v.pick(P::FROM_) == 6 { 0.0 } else { self.hands.wheel };
        Style {
            // From 2 % of the string, where it whistles, to a third, over the fingerboard.
            place: 0.035 * 7.0f32.powf(v[P::PLACE]),
            press: v[P::PRESS] * 1.15,
            safe: v[P::SAFE],
            speed: 2f32.powf(v[P::SPEED] * 1.3),
            rosin: Rosin { stick, slip, speed: 0.1 },
            rough: 0.03 + 0.22 * v[P::NOISE] * v[P::NOISE] * rough,
            hiss: v[P::NOISE] * v[P::NOISE] * 6.0 * rough,
            attack: v[P::ATTACK],
            release: v[P::RELEASE] * 2.0,
            on_string: v.on(P::LIFT),
            hair: v[P::HAIR],
            ring: v[P::LETRING],
            gleam,
            vib_rate: v[P::VIB_RATE] * (0.96 + 0.10 * self.mood.heat),
            vib_depth: v[P::VIBRATO] + 2.0 * wheel * v[P::WHEEL],
            vib_delay: v[P::VIB_DELAY],
            wild: v[P::WILD],
            trem_rate: if beat > 0.0 { ctx.tempo / 60.0 / beat * 0.5 } else { v[P::TREM_RATE] },
            trill: self.switched[3].unwrap_or(v.pick(P::TRILL)),
            trill_rate: v[P::TRILL_RATE],
            harmonic: [0, 2, 3, 4][self.switched[1].unwrap_or(v.pick(P::HARMONIC)).min(3)],
            range: v[P::RANGE],
            scatter: 16.0 * v[P::TUNE] * v[P::TUNE] * if v.pick(P::GROUP) == 0 { 0.0 } else { 1.0 } + 0.5,
        }
    }

    fn stroke(&self, v: &Values, vel: f32) -> Stroke {
        match self.switched[0].unwrap_or(v.pick(P::STROKE)) {
            0 => {
                // What a player would do: hits get an accent, quick separate notes bounce.
                let quick = self.mood.pace < 0.19 && self.mood.since_on < 0.3 && self.mood.since_off < 0.2;
                if vel > 0.86 - 0.25 * (v[P::BITE] - 0.5) {
                    Stroke::Accent
                } else if quick && vel < 0.8 {
                    Stroke::Spiccato
                } else {
                    Stroke::Long
                }
            }
            1 => Stroke::Long,
            2 => Stroke::Accent,
            3 => Stroke::Staccato,
            4 => Stroke::Spiccato,
            5 => Stroke::Thrown,
            6 => Stroke::Tremolo,
            7 => Stroke::Pluck,
            8 => Stroke::Snap,
            9 => Stroke::Strike,
            _ => Stroke::Scrape,
        }
    }

    fn layout(v: &Values) -> ([Part; MOST_PARTS], usize) {
        parts(v.pick(P::GROUP), v.pick(P::KIND), v.pick(P::SEATS_))
    }

    /// How many of a part play a new note.
    fn count(&self, v: &Values, part: &Part, index: usize) -> usize {
        let group = v.pick(P::GROUP);
        if group == 0 || group == 2 {
            return 1;
        }
        let whole = (v[P::PLAYERS] * part.share).round().max(1.0);
        let others = self.notes.iter().filter(|n| n.on && n.down && n.count[index] > 0).count();
        if v.on(P::DIVISI) {
            (whole / (1 + others) as f32).ceil().max(if whole > 3.0 { 2.0 } else { 1.0 }) as usize
        } else {
            whole as usize
        }
    }

    fn begin(&mut self, key: u8, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, n) = Self::layout(v);
        self.clock += 1;
        let i = (0..NOTES)
            .find(|i| !self.notes[*i].on)
            .unwrap_or_else(|| (0..NOTES).min_by_key(|i| (self.notes[*i].down, self.notes[*i].age)).unwrap_or(0));
        let stroke = self.stroke(v, vel);
        let gap = self.mood.since_off;
        // Down-bow after a rest, otherwise the bow goes back and forth.
        self.bow_up = if gap > 0.7 && self.mood.since_on > 0.7 { key > 40 && vel < 0.3 } else { !self.bow_up };
        self.mood.note(key as f32, vel);
        let mut note = Note {
            on: true,
            key,
            ch,
            vel,
            down: true,
            kept: false,
            t: 0.0,
            from: 0.0,
            heat: self.mood.heat,
            count: [0; MOST_PARTS],
            gain: 1.0,
            age: self.clock,
            up: self.bow_up,
        };
        note.from = self.start_level(v, vel);
        for p in self.players.iter_mut() {
            if p.busy && p.note == i {
                p.note = NOTES;
            }
        }
        let group = v.pick(P::GROUP);
        // A quartet gives each note to one player, larger groups to all who have it in their hands.
        let suits = |p: &Part| (p.keys.0..=p.keys.1).contains(&key);
        let mut chosen = [false; MOST_PARTS];
        if group == 2 {
            let free = |j: usize| !self.players.iter().any(|q| q.busy && q.down && q.part == j);
            let middle = |p: &Part| (key as f32 - (p.keys.0 as f32 + p.keys.1 as f32) * 0.5).abs();
            let best = (0..n).filter(|j| suits(&all[*j])).min_by(|a, b| {
                (!free(*a), middle(&all[*a])).partial_cmp(&(!free(*b), middle(&all[*b]))).unwrap_or(std::cmp::Ordering::Equal)
            });
            chosen[best.unwrap_or(if key < 60 { 3 } else { 0 })] = true;
        } else {
            for j in 0..n {
                chosen[j] = suits(&all[j]);
            }
            if !chosen.iter().any(|c| *c) {
                chosen[if n == 1 {
                    0
                } else if key < 40 {
                    4
                } else {
                    0
                }] = true;
            }
        }
        let mut total = 0;
        for j in 0..n {
            if !chosen[j] {
                continue;
            }
            let kind = &KINDS[all[j].kind];
            let many = self.count(v, &all[j], j);
            let solo = many == 1;
            let mut taken = 0u8;
            if n == 1 && group == 0 {
                for p in self.players.iter() {
                    taken |= p.strings_in_use();
                }
            }
            let string = string_for(kind, key as f32, v.pick(P::POSITION), st.vib_depth > 0.0, taken);
            for m in 0..many {
                let Some(q) = self.free_player() else { break };
                let (x, y) = all[j].seat;
                let wide = v[P::WIDE];
                let p = &mut self.players[q];
                p.note = i;
                p.part = j;
                let spread =
                    if many > 1 { (0.35 + 0.5 * (n == 1) as u8 as f32) * ((m as f32 + 0.5) / many as f32 * 2.0 - 1.0) } else { 0.0 };
                p.at = place(((x / 4.6 + spread) * wide).clamp(-1.0, 1.0), if n > 1 { y / 12.0 } else { 0.0 });
                p.cents = 0.0;
                let late = if many > 1 || group >= 2 {
                    (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.16
                } else {
                    0.0
                };
                let scoop = v[P::SCOOP];
                let act = Act::Start { key: key as f32, vel, stroke, up: note.up, string, join: gap < 0.03 && self.waited < 0.06 };
                p.plan(act, late, kind, &st, self.rate, solo, &mut self.learned[all[j].kind]);
                if scoop != 0.0 {
                    p.slide.jump(key as f32 - 2.0 * scoop);
                    p.slide.go(key as f32, 0.05 + 0.13 * scoop.abs());
                }
                total += 1;
                note.count[j] += 1;
            }
        }
        note.gain = 1.0 / (total.max(1) as f32).sqrt() * (1.0 + 0.10 * (total.max(1) as f32).log2());
        self.notes[i] = note;
        self.silence = 0.0;
    }

    /// A wave of a key in samples, with some room for a hand that slides or shakes.
    fn round(&self, key: f32) -> f32 {
        let fast = if self.rate < 60_000.0 { 2.0 } else { 1.0 };
        // Below that no string is long enough.
        (1.05 * self.rate * fast / wright_dsp::hz(key - 3.0 + self.bent.min(0.0)) + 8.0).min(self.rate * fast / 15.0)
    }

    /// Calls for players: those who play now and `more`, with strings long enough for a wave of
    /// `round` samples. Says whether they are there.
    fn gather(&mut self, more: usize, round: f32) -> bool {
        let (mut busy, mut last, mut longest) = (0, 0, round);
        for (k, p) in self.players.iter().enumerate().filter(|(_, p)| p.busy) {
            (busy, last, longest) = (busy + 1, k + 1, longest.max(p.round));
        }
        self.players.need(last.max(busy + more), self.length.at_least(longest))
    }

    fn start_level(&self, v: &Values, vel: f32) -> f32 {
        (v[P::DYNAMICS] + (vel - 0.6) * 0.95).clamp(0.02, 1.0)
    }

    fn free_player(&self) -> Option<usize> {
        let quiet = self.players.iter().position(|p| !p.busy);
        quiet
            .or_else(|| {
                (0..self.players.len())
                    .filter(|k| self.players[*k].is_free())
                    .min_by(|a, b| self.players[*a].level.total_cmp(&self.players[*b].level))
            })
            .or_else(|| (0..self.players.len()).min_by_key(|k| self.notes.get(self.players[*k].note).map_or(0, |n| n.age)))
    }

    /// The same players go on to another key.
    fn lead_to(&mut self, i: usize, key: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, _) = Self::layout(v);
        let old = self.notes[i].key;
        let interval = key as f32 - old as f32;
        self.mood.note(key as f32, vel);
        self.clock += 1;
        let start = self.start_level(v, vel);
        let n = &mut self.notes[i];
        n.key = key;
        n.down = true;
        n.kept = false;
        n.age = self.clock;
        n.heat = self.mood.heat;
        n.from = mix(n.from, start, 0.6);
        n.t = n.t.min(0.35);
        n.vel = vel;
        let time = slide_time(v[P::GLIDE], v.on(P::GLIDE_TOUCH), vel, interval);
        let first = self.players.iter().find(|p| p.busy && p.note == i).map(|p| (p.part, p.string()));
        let Some((part, now)) = first else { return };
        let kind = &KINDS[all[part].kind];
        let open = kind.strings[now.min(kind.strings.len() - 1)] as f32;
        let natural = string_for(kind, key as f32, v.pick(P::POSITION), st.vib_depth > 0.0, 0);
        let reach = key as f32 - open;
        // A real slide stays on its string if it can; without one the hand crosses over.
        let stay = (0.0..=26.0).contains(&reach) && (time > 0.05 || (interval.abs() < 4.5 && reach < 13.0));
        let string = if stay { now } else { natural };
        for k in 0..self.players.len() {
            if self.players[k].busy && self.players[k].note == i {
                let p = &mut self.players[k];
                let kind_index = all[p.part].kind;
                let late = if self.notes[i].count.iter().sum::<u8>() > 1 {
                    (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.11
                } else {
                    0.0
                };
                let time = time * (1.0 + 0.25 * p.rng.bell());
                p.plan(
                    Act::Slide { key: key as f32, vel, time, string, cross: !stay && time < 0.09 },
                    late,
                    &KINDS[kind_index],
                    &st,
                    self.rate,
                    late == 0.0,
                    &mut self.learned[kind_index],
                );
            }
        }
        self.silence = 0.0;
    }

    fn finish(&mut self, i: usize, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, _) = Self::layout(v);
        self.notes[i].down = false;
        self.notes[i].kept = false;
        for p in self.players.iter_mut() {
            if p.busy && p.note == i {
                let late = if self.notes[i].count.iter().sum::<u8>() > 1 { p.rng.unit() * v[P::TIMING] * 0.05 } else { 0.0 };
                let kind = all[p.part.min(MOST_PARTS - 1)].kind;
                p.plan(Act::Stop, late, &KINDS[kind], &st, self.rate, late == 0.0, &mut self.learned[kind]);
            }
        }
    }

    fn turn_bows(&mut self, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, _) = Self::layout(v);
        for p in self.players.iter_mut() {
            if p.busy && p.down {
                let late = p.rng.unit() * v[P::TIMING] * 0.04;
                let kind = all[p.part.min(MOST_PARTS - 1)].kind;
                p.plan(Act::Turn, late, &KINDS[kind], &st, self.rate, true, &mut self.learned[kind]);
            }
        }
    }

    /// Keys below the instrument choose how it is played. Returns whether this was one.
    fn switch_key(&mut self, key: u8, v: &Values, ctx: &Ctx) -> bool {
        let Some(base) = switch_base(v.pick(P::SWITCH)) else { return false };
        if !(base..base + 12).contains(&key) {
            return false;
        }
        let toggle = |s: &mut Option<usize>, knob: usize, to: usize| *s = if s.unwrap_or(knob) == to { Some(0) } else { Some(to) };
        match key - base {
            0 => self.switched[0] = Some(0),
            1 => self.switched[0] = Some(3),
            2 => self.switched[0] = Some(4),
            3 => self.switched[0] = Some(2),
            4 => self.switched[0] = Some(6),
            5 => self.switched[0] = Some(7),
            6 => self.switched[0] = Some(8),
            7 => self.switched[0] = Some(9),
            8 => toggle(&mut self.switched[1], v.pick(P::HARMONIC), 1),
            9 => toggle(&mut self.switched[2], v.pick(P::MUTE), 1),
            10 => self.turn_bows(v, ctx),
            _ => toggle(&mut self.switched[3], v.pick(P::TRILL), 2),
        }
        true
    }

    fn tune_under(&mut self, v: &Values, ctx: &Ctx) {
        let now = [v[P::GROUP], v[P::KIND], ctx.tuning.hz[69], v[P::SEATS_], v[P::LETRING], 0.0];
        if now == self.under_for {
            return;
        }
        self.under_for = now;
        let (all, n) = Self::layout(v);
        for m in &mut self.under {
            m.clear();
        }
        let mut done = [false; SLOTS];
        for p in &all[..n] {
            let slot = slot_of(v.pick(P::GROUP), p.kind);
            if std::mem::replace(&mut done[slot], true) {
                continue;
            }
            let kind = &KINDS[p.kind];
            let mut i = 0;
            let count = if kind.under.is_empty() { 8 } else { 6 };
            for (s, key) in kind.strings.iter().chain(kind.under).enumerate() {
                let f = ctx.tuning.hz[*key as usize];
                let own = s < kind.strings.len();
                for h in 1..=count {
                    let hf = h as f32;
                    let t60 = (kind.ring.1 * if own { 1.0 } else { 2.2 } * v[P::LETRING] / hf.sqrt()).min(9.0);
                    let g = if own { 0.055 } else { 0.16 } / hf.powf(0.3);
                    let side = (s as f32 / 8.0 - 0.4).clamp(-0.5, 0.5);
                    self.under[slot].set(
                        i,
                        Mode {
                            freq: f * hf * (1.0 + 0.0002 * hf * hf),
                            t60,
                            drive: 6.9 / (self.rate * t60) * 2.0,
                            left: g * (1.0 - side),
                            right: g * (1.0 + side),
                        },
                    );
                    i += 1;
                }
            }
        }
    }
}

impl Engine for Orchestra {
    fn ready(&mut self, e: &Event, v: &Values, _: &Ctx) -> bool {
        match *e {
            Event::On { key, .. } => {
                let (all, n) = Self::layout(v);
                let who = |(_, p): &(usize, &Part)| n == 1 || (p.keys.0..=p.keys.1).contains(&key);
                let more = all[..n].iter().enumerate().filter(who).map(|(j, p)| self.count(v, p, j)).sum::<usize>();
                self.gather(more.max(1), self.round(key as f32))
            }
            Event::Bend { semis, .. } if semis < self.bent => {
                let deeper = ((self.bent - semis) / 12.0).exp2();
                self.bent = semis;
                let longest = self.players.iter().filter(|p| p.busy).fold(0f32, |a, p| a.max(p.round));
                self.gather(0, longest * deeper)
            }
            _ => true,
        }
    }

    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        let sustained = self.hands.sustain;
        self.hands.event(&e);
        match e {
            Event::On { key, ch, vel } => {
                if self.switch_key(key, v, ctx) {
                    return;
                }
                let vel = vel.clamp(0.01, 1.0);
                self.held.retain(|k| *k != key);
                self.held.push(key);
                let joins = v.pick(P::PEDAL) == 2 && self.hands.sustain;
                let near = |o: &Self, far: f32| {
                    (0..NOTES)
                        .filter(|i| {
                            o.notes[*i].on && (o.notes[*i].down || o.notes[*i].kept) && (o.notes[*i].key as f32 - key as f32).abs() <= far
                        })
                        .min_by(|a, b| {
                            let d = |i: usize| (o.notes[i].key as f32 - key as f32).abs();
                            d(*a).total_cmp(&d(*b))
                        })
                };
                let count = self.notes.iter().filter(|n| n.on && n.down).count();
                let from = match v.pick(P::VOICES_) {
                    0 => None,
                    1 => near(self, 200.0),
                    2 if self.mood.since_on > 0.05 && !(self.hands.sustain && !joins) => near(self, 9.0),
                    3 if count >= 2 => near(self, 200.0),
                    3 if joins => near(self, 200.0),
                    _ => None,
                };
                // Plucks and bounces are always new.
                let bowed = matches!(self.stroke(v, 0.5), Stroke::Long | Stroke::Accent | Stroke::Scrape | Stroke::Tremolo);
                match from.filter(|_| bowed || v.pick(P::VOICES_) == 1) {
                    Some(i) if bowed => self.lead_to(i, key, vel, v, ctx),
                    Some(i) => {
                        self.finish(i, v, ctx);
                        self.begin(key, ch, vel, v, ctx);
                    }
                    None => {
                        // One line: what still sounds makes room.
                        if v.pick(P::VOICES_) == 1 {
                            for i in 0..NOTES {
                                if self.notes[i].on && (self.notes[i].down || self.notes[i].kept) {
                                    self.finish(i, v, ctx);
                                }
                            }
                        }
                        self.begin(key, ch, vel, v, ctx);
                    }
                }
            }
            Event::Off { key, vel, .. } => {
                self.held.retain(|k| *k != key);
                self.mood.end();
                self.waited = 0.0;
                let holds = self.hands.sustain && v.pick(P::PEDAL) == 0;
                for i in 0..NOTES {
                    let n = self.notes[i];
                    if !n.on || !n.down || n.key != key {
                        continue;
                    }
                    let one = v.pick(P::VOICES_) == 1;
                    if one && let Some(back) = self.held.last().copied() {
                        self.lead_to(i, back, vel.max(0.4), v, ctx);
                    } else if holds {
                        self.notes[i].kept = true;
                        self.notes[i].down = false;
                    } else {
                        self.finish(i, v, ctx);
                    }
                }
            }
            Event::Cc { cc: 64, .. } => {
                if v.pick(P::PEDAL) == 1 && sustained != self.hands.sustain {
                    self.turn_bows(v, ctx);
                }
                if sustained && !self.hands.sustain {
                    for i in 0..NOTES {
                        if self.notes[i].on && self.notes[i].kept {
                            self.finish(i, v, ctx);
                        }
                    }
                }
            }
            Event::Panic => {
                self.players.iter_mut().for_each(Player::silence);
                self.notes = [Note::default(); NOTES];
                self.held.clear();
                self.under.iter_mut().for_each(Modal::silence);
                self.space.clear();
                self.hands.sustain = false;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let dt = n as f32 / self.rate;
        let (all, parts) = Self::layout(v);
        self.bent = self.hands.lowest_bend();
        // Enough for the next note, so that it does not have to wait: half of a large orchestra.
        let more = all[..parts].iter().enumerate().map(|(j, p)| self.count(v, p, j)).sum::<usize>();
        let lowest = all[..parts].iter().map(|p| KINDS[p.kind].strings[0]).min().unwrap_or(24);
        self.gather(if parts > 1 { more / 2 } else { more } + 8, self.round(lowest as f32));
        // A knob that is turned counts again, whatever the key switches said.
        let knobs = [v[P::STROKE], v[P::HARMONIC], v[P::MUTE], v[P::TRILL]];
        for k in 0..4 {
            if knobs[k] != self.seen[k] {
                // The first look at the knobs is not a change.
                if !self.seen[k].is_nan() {
                    self.switched[k] = None;
                }
                self.seen[k] = knobs[k];
            }
        }
        let layout = [v[P::GROUP], v[P::KIND], v[P::SEATS_]];
        if layout != self.layout {
            let first = self.layout[0].is_nan();
            self.layout = layout;
            if !first {
                self.players.iter_mut().for_each(Player::silence);
                self.notes = [Note::default(); NOTES];
            }
        }
        let mute = self.switched[2].unwrap_or(v.pick(P::MUTE)) as f32;
        let width = (v[P::WIDE] * 20.0).round();
        let round = |x: f32, s: f32| (x * s).round() / s;
        ctx.order([
            v[P::GROUP],
            v[P::KIND],
            round(v[P::SIZE], 100.0),
            round(v[P::RING], 40.0),
            round(v[P::AIR], 40.0),
            round(v[P::HILL], 40.0),
            round(v[P::BRIGHT], 40.0),
            mute,
            round(v[P::ROOM_SIZE], 20.0),
            round(v[P::DISTANCE], 20.0),
            round(v[P::ROOM] * 1.6, 20.0),
            v[P::SEATS_] + 8.0 * width,
        ]);
        self.mood.pass(dt);
        self.waited += dt;
        ctx.probe(4, self.switched[0].unwrap_or(v.pick(P::STROKE)) as f32);
        ctx.probe(6, mute);
        ctx.probe(7, self.switched[1].unwrap_or(v.pick(P::HARMONIC)) as f32);
        if self.silence > 3.0 {
            // The next note finds its room ready, and nobody hears a body fade.
            self.fade = 1.0;
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            return;
        }
        let st = self.style(v, ctx);
        let (all, _) = Self::layout(v);
        let group = v.pick(P::GROUP);
        let feeling = v[P::FEELING];
        // The bow that is drawn by hand: its speed is how fast the controller moves.
        let mut by = v.pick(P::FROM_);
        let arm = if by == 7 { self.hands.pedal } else { self.hands.wheel };
        let moved = (arm - self.arm.0) / dt.max(1e-5);
        self.arm.0 = arm;
        self.arm.1 += ((moved.abs() * 0.55).min(1.0) - self.arm.1) * glide(0.06, 1.0 / dt);
        if by >= 6 && moved != 0.0 && (moved < 0.0) != self.bow_up {
            self.bow_up = moved < 0.0;
            self.turn_bows(v, ctx);
        }
        if by >= 6 && !self.hands.used[by - 6] || (2..6).contains(&by) && !self.hands.used[by - 2] {
            by = 0;
        }
        let breath = self.mood.breath() * 0.05 * feeling;
        let mut levels = [(0f32, 0f32); NOTES];
        for (i, note) in self.notes.iter_mut().enumerate() {
            if !note.on {
                continue;
            }
            note.t += dt;
            let swell = Swell { feeling, from: note.from, heat: note.heat };
            let mut e = if by >= 6 { self.arm.1 } else { intensity(by, &self.hands, note.ch, note.from, &swell, note.t) };
            if by != 1 && by < 6 && by != 0 {
                // A controller has the whole way, the knob moves it.
                e = (e + v[P::DYNAMICS] - 0.55).clamp(0.0, 1.0);
            }
            levels[i] = ((e + breath).clamp(0.0, 1.0), note.gain);
        }
        let part_gain = player::row::<MOST_PARTS>(v, P::FIRST as usize).map(db);
        let mut buses = [[[0f32; SLICE]; 2]; SLOTS];
        let mut busy = false;
        let mut alive = [false; NOTES];
        let mut lead = (0.0, None);
        let (mut swing, mut note_of) = ([0f32; 8], [0f32; 8]);
        let (mut waiting, mut many) = ([None; POOL], 0usize);
        self.turn ^= 1;
        let crowd = self.players.iter().filter(|p| p.busy).count() > 12;
        for (q, p) in self.players.iter_mut().enumerate() {
            if !p.busy {
                continue;
            }
            busy = true;
            let (e, gain) = levels.get(p.note).copied().unwrap_or((0.3, 0.2));
            if let Some(a) = alive.get_mut(p.note) {
                *a = true;
            }
            let bend = self.hands.bend_of(self.notes.get(p.note).map_or(0, |n| n.ch));
            let kind = all[p.part.min(MOST_PARTS - 1)].kind;
            let slot = slot_of(group, kind);
            let [l, r] = &mut buses[slot];
            let level = gain * if group < 2 { 1.0 } else { part_gain[p.part.min(MOST_PARTS - 1)] };
            let tuning = &ctx.tuning;
            let solo = self.notes.get(p.note).is_some_and(|n| n.count.iter().sum::<u8>() == 1);
            // In a large group everybody plans every second slice, one half now and the other next time.
            let far = if crowd && (q + self.turn) % 2 == 0 && p.is_settled() { 2 } else { 1 };
            if p.coast(n, level)
                || p.aim(n, far, e, level, bend, &KINDS[kind], &st, |note| tuning.at(note), self.rate, solo, &mut self.learned[kind])
            {
                waiting[q] = Some(slot);
                many += 1;
            } else {
                p.play(&mut l[..n], &mut r[..n]);
            }
        }
        // Eight at a time; one or two are quicker alone.
        let mut line = self.players.iter_mut().zip(&waiting).filter_map(|(p, slot)| slot.map(|slot| (p, slot)));
        while many > 0 {
            if many < 3 {
                for (p, slot) in line.by_ref() {
                    let [l, r] = &mut buses[slot];
                    p.play(&mut l[..n], &mut r[..n]);
                }
                break;
            }
            let mut slots = [0; bank::WIDE];
            let mut bench: [Option<&mut Player>; bank::WIDE] = Default::default();
            for (seat, slot) in bench.iter_mut().zip(&mut slots) {
                if let Some((p, s)) = line.next() {
                    (*seat, *slot) = (Some(p), s);
                }
            }
            bank::together(&mut bench, &mut buses, &slots, n);
            many = many.saturating_sub(bank::WIDE);
        }
        drop(line);
        for (q, p) in self.players.iter().enumerate() {
            if !p.busy {
                if q < 64 {
                    ctx.probe(LIGHTS + q, 0.0);
                }
                continue;
            }
            if q < 64 {
                ctx.probe(LIGHTS + q, p.loudness() + 0.001 + 2.0 * p.part as f32);
            }
            if p.level > lead.0 {
                lead = (p.level, Some(q));
            }
            let s = p.string().min(7);
            if p.level > swing[s] && (group < 2 || p.part < 2) {
                (swing[s], note_of[s]) = (p.level, p.slide.now());
            }
        }
        for (note, alive) in self.notes.iter_mut().zip(alive) {
            if note.on && !alive && note.t > 0.3 {
                note.on = false;
            }
        }
        for s in 0..8 {
            ctx.probe(SWING + s, swing[s]);
            if swing[s] > 0.0 {
                ctx.probe(NOTE_OF + s, note_of[s]);
            }
        }
        if let Some(q) = lead.1 {
            let (string, speed, level) = self.players[q].shown();
            let travel = self.gliding[0] + speed * dt;
            self.gliding[0] = travel.clamp(-0.33, 0.33);
            ctx.probe(0, self.gliding[0]);
            ctx.probe(1, string as f32);
            ctx.probe(2, level);
            ctx.probe(3, self.notes.get(self.players[q].note).map_or(0.0, |_| levels[self.players[q].note].0));
            ctx.probe(5, self.players[q].slide.now());
        } else {
            ctx.probe(2, 0.0);
        }

        self.tune_under(v, ctx);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let fading = self.fade < 1.0;
        let fade_step = 1.0 / (0.03 * self.rate);
        for (slot, bus) in buses.iter_mut().enumerate() {
            if self.bodies.pairs[slot].is_none() {
                continue;
            }
            if v[P::SYMPATHY] > 0.0 {
                let mut drive = [0f32; SLICE];
                for i in 0..n {
                    drive[i] = (bus[0][i] + bus[1][i]) * v[P::SYMPATHY];
                }
                let [a, b] = bus;
                self.under[slot].process(busy.then_some(&drive[..n]), &mut a[..n], &mut b[..n]);
            }
            let mut x = bus.map(|b| b.map(f64::from));
            let mut before = x;
            if let Some(pair) = &mut self.bodies.pairs[slot] {
                let [a, b] = &mut x;
                pair.process(&mut a[..n], &mut b[..n]);
            }
            if fading {
                if let Some(pair) = self.leaving.as_mut().and_then(|b| b.pairs[slot].as_mut()) {
                    let [a, b] = &mut before;
                    pair.process(&mut a[..n], &mut b[..n]);
                } else {
                    before = [[0.0; SLICE]; 2];
                }
                for (x, before) in x.iter_mut().zip(&before) {
                    for i in 0..n {
                        let t = (self.fade + fade_step * i as f32).min(1.0) as f64;
                        x[i] = before[i] + (x[i] - before[i]) * t;
                    }
                }
            }
            for i in 0..n {
                l[i] += x[0][i] as f32;
                r[i] += x[1][i] as f32;
            }
        }
        if fading {
            self.fade += fade_step * n as f32;
        }
        let room = v[P::ROOM];
        let size = v[P::ROOM_SIZE];
        let dry = 1.25 / (1.0 + 0.7 * v[P::DISTANCE]) * db(v[P::LEVEL]);
        if room > 0.0 {
            let (mut a, mut b) = (l, r);
            self.space.process(&mut a[..n], &mut b[..n], &hall(v));
            let wet = room * (0.5 + 0.9 * v[P::DISTANCE]) * db(v[P::LEVEL]);
            for i in 0..n {
                l[i] = l[i] * dry + a[i] * wet;
                r[i] = r[i] * dry + b[i] * wet;
            }
        } else {
            self.space.rest();
            for i in 0..n {
                l[i] *= dry;
                r[i] *= dry;
            }
        }
        self.silence = if busy { 0.0 } else { self.silence + dt / (1.0 + 2.0 * size * room.min(1.0)) };
        io.l.copy_from_slice(&l[..n]);
        io.r.copy_from_slice(&r[..n]);
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        let mut new = match new.downcast::<Bodies>() {
            Ok(new) => new,
            Err(other) => return Some(other),
        };
        let first = self.bodies.pairs.iter().all(Option::is_none);
        // The new ones begin, and the present ones fade out in the box in which the new ones came:
        // here nothing may be allocated or freed.
        std::mem::swap(&mut self.bodies.pairs, &mut new.pairs);
        self.fade = if first { 1.0 } else { 0.0 };
        self.leaving.replace(new).map(|old| old as Box<dyn Any + Send>)
    }

    fn waste(&mut self) -> Option<Box<dyn Any + Send>> {
        if self.fade < 1.0 { None } else { self.leaving.take().map(|old| old as Box<dyn Any + Send>) }
    }
}

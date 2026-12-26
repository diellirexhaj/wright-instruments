//! Windwright: forty-three instruments that are blown, from piccolo to zurna. The tubes are calculated;
//! breath, tongue, lips and fingers belong to players who follow the music.

mod bank;
pub mod face;
pub mod kinds;
mod pipe;
mod play;
mod sounds;
#[cfg(test)]
mod tests;
mod world;

use crate::line::Length;
use crate::notes::{Manner, NOTES, Notes, Order, Orders, PEDALS, VOICES};
use crate::player::{FROM, Hands, Mood, SWITCHES, Swell, intensity, place, slide_time, switch_base};
use bank::Queue;
use kinds::{KINDS, Kind, NAMES};
use play::{Act, ENDINGS, Player, Style, TONGUES, TRILLS, Tongue};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::crew::Crew;
use wright_dsp::space::{Room, Space};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, db, glide, mix};

pub const BEATS: &[&str] = wright_core::common::SYNC;
pub const GROWLS: &[&str] = &["Octave below", "Fifth below", "Same note", "Third above", "Fifth above"];

params! { P {
    "Instrument" {
        KIND = Def::pick("kind", "Instrument", NAMES, 0),
        PLAYERS = Def::whole("players", "Players", 1.0, 6.0, 1.0),
        SIZE = Def::num("size", "Size", 0.6, 1.6, 1.0, Unit::Percent),
        VOICE = Def::num("voice", "Character", 0.0, 2.0, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        REED = Def::both("reed", "Reed and lips", 0.0),
        BORE = Def::num("bore", "Bore", 0.4, 2.0, 1.0, Unit::Percent),
        DRONES = Def::pct("drones", "Drones", 0.5),
        DRONE_KEY = Def::whole("drone_key", "Drone key", -12.0, 12.0, 0.0)
    }
    "Breath" {
        TONGUE = Def::pick("tongue", "Tongue", TONGUES, 0),
        ATTACK = Def::pct("attack", "Attack", 0.5),
        RELEASE = Def::pct("release", "Release", 0.3),
        AIR = Def::num("air", "Air", 0.0, 3.0, 1.0, Unit::Percent),
        GROWL = Def::pct("growl", "Growl", 0.0),
        GROWL_STEP = Def::pick("growl_step", "Voice sings", GROWLS, 1),
        FLUTTER = Def::pct("flutter", "Flutter", 0.0),
        OVER = Def::pct("over", "Overblow", 0.0),
        INHALE = Def::pct("inhale", "Breathing in", 0.25),
        REPEAT = Def::hz("repeat", "Repeat speed", 2.0, 16.0, 8.0),
        REPEAT_BEAT = Def::pick("repeat_beat", "Repeat beat", BEATS, 0)
    }
    "Fingers" {
        KEYS = Def::num("keys", "Key noise", 0.0, 3.0, 0.8, Unit::Percent),
        VIBRATO = Def::num("vibrato", "Vibrato", 0.0, 2.5, 1.0, Unit::Percent),
        VIB_RATE = Def::num("vib_rate", "Vibrato speed", 0.5, 1.6, 1.0, Unit::Percent),
        VIB_DELAY = Def::secs("vib_delay", "Starts after", 0.0, 1.5, 0.30),
        VIB_KIND = Def::pct("vib_kind", "Lips or breath", 0.5),
        WILD = Def::num("wild", "Human", 0.0, 2.0, 1.0, Unit::Percent),
        GLIDE = Def::pct("glide", "Slides", 0.10),
        GLIDE_TOUCH = Def::switch("glide_touch", "Softer slides longer", true),
        SCOOP = Def::both("scoop", "Starts below", 0.0),
        ENDING = Def::pick("ending", "Ending", ENDINGS, 0),
        END_TIME = Def::num("end_time", "Ending takes", 0.3, 3.0, 1.0, Unit::Percent),
        TRILL = Def::pick("trill", "Trill", TRILLS, 0),
        TRILL_RATE = Def::hz("trill_rate", "Trill speed", 3.0, 14.0, 7.0)
    }
    "Expression" {
        FROM_ = Def::pick("from", "Loudness from", FROM, 0),
        DYNAMICS = Def::pct("dynamics", "Loudness", 0.55),
        RANGE = Def::num("range", "Range", 6.0, 42.0, 22.0, Unit::Db),
        FEELING = Def::pct("feeling", "Feeling", 0.6),
        WHEEL = Def::pct("wheel", "Wheel adds vibrato", 0.5),
        VOICES_ = Def::pick("voices", "Playing", VOICES, 2),
        SWITCH = Def::pick("switch", "Key switches", SWITCHES, 0),
        PEDAL = Def::pick("pedal", "Sustain pedal", PEDALS, 0),
        LEVEL = Def::db("level", "Level", -18.0, 12.0, 0.0)
    }
    "Room" {
        TIMING = Def::pct("timing", "Not together", 0.35),
        TUNE = Def::pct("tune", "Not in tune", 0.35),
        WIDE = Def::pct("wide", "Width", 0.6),
        DISTANCE = Def::pct("distance", "Distance", 0.25),
        ROOM = Def::pct("room", "Room", 0.25),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.5)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Windwright",
    id: "windwright",
    tagline: "Forty-three wind instruments that breathe",
    size: (1160.0, 650.0),
    theme: Theme::new(0xe9efe8, 0xf6f7ef, 0x1d3a44, 0x1f8a8a)
        .second(0xc98a2b)
        .glass(0xdde9e2)
        .dim(0x5d7a80)
        .line(0xb4c9c2)
        .knob(Knob::Metal, 0xc9d2d4)
        .faces(Face::Light, Face::Serif)
        .round(12.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Winds::new(rate)),
    face: face::draw,
    swell: false,
    ..Spec::BASE
};

const POOL: usize = 24;
/// Lamps of the players in the window.
pub const LIGHTS: usize = 32;
/// Shape of the sound, a round of it.
pub const WAVE: usize = 128;
pub const WAVE_POINTS: usize = 128;

/// The wave of a key in the tube in samples, with some room for a pitch that slides or shakes.
fn wave(rate: f32, key: f32) -> f32 {
    let fast = if rate < 60_000.0 { 2.0 } else { 1.0 };
    // The lowest pitch there is has 12 Hz.
    1.12 * rate * fast / wright_dsp::hz(key - 3.0).max(12.0) + 8.0
}

struct Winds {
    rate: f32,
    players: Crew<Player>,
    length: Length,
    /// How far the wheel bends everything down, in semitones.
    bent: f32,
    drones: Vec<Player>,
    droning: f32,
    notes: Notes,
    hands: Hands,
    mood: Mood,
    learned: Vec<[f32; 128]>,
    space: Space,
    rng: Rng,
    /// Chosen with the key switches: tongue, growl, overblow, ending, trill.
    switched: [Option<f32>; 5],
    seen: [f32; 5],
    kind: f32,
    silence: f32,
    /// Seconds until the player breathes in, and how loud.
    gasp: (f32, f32),
    lung: [Svf; 2],
    phrase: f32,
    wave: ([f32; WAVE_POINTS], usize),
}

impl Winds {
    fn new(rate: f32) -> Self {
        let lowest = Length::default().at_least(wave(rate, 45.0 - 12.0));
        Self {
            rate,
            players: Crew::new(POOL, 8, |k, longest| Player::new(k as u32 + 1, longest)),
            length: Length::default(),
            bent: 0.0,
            drones: (0..3).map(|k| Player::new(k as u32 + 90, lowest)).collect(),
            droning: 0.0,
            notes: Notes::default(),
            hands: Hands::default(),
            mood: Mood::default(),
            learned: vec![[1.0; 128]; KINDS.len()],
            space: Space::new(rate),
            rng: Rng::new(11),
            switched: [None; 5],
            seen: [f32::NAN; 5],
            kind: f32::NAN,
            silence: 9.0,
            gasp: (0.0, 0.0),
            lung: [Svf::default(); 2],
            phrase: 0.0,
            wave: ([0.0; WAVE_POINTS], 0),
        }
    }

    fn style(&self, v: &Values, ctx: &Ctx) -> Style {
        let beat = wright_core::common::BEATS[v.pick(P::REPEAT_BEAT).min(12)];
        let wheel = if v.pick(P::FROM_) == 2 { 0.0 } else { self.hands.wheel };
        Style {
            size: v[P::SIZE],
            voice: v[P::VOICE],
            bright: v[P::BRIGHT],
            reed: v[P::REED],
            bore: v[P::BORE],
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            air: v[P::AIR],
            growl: self.switched[1].unwrap_or(v[P::GROWL]),
            growl_step: [-12.0, -5.0, 0.0, 4.0, 7.0][v.pick(P::GROWL_STEP).min(4)],
            flutter: v[P::FLUTTER],
            over: self.switched[2].unwrap_or(v[P::OVER]),
            keys: v[P::KEYS],
            repeat: if beat > 0.0 { ctx.tempo / 60.0 / beat } else { v[P::REPEAT] },
            vib_rate: v[P::VIB_RATE] * (0.96 + 0.10 * self.mood.heat),
            vib_depth: v[P::VIBRATO] + 2.0 * wheel * v[P::WHEEL],
            vib_delay: v[P::VIB_DELAY],
            vib_kind: v[P::VIB_KIND],
            wild: v[P::WILD],
            scoop: v[P::SCOOP],
            ending: self.switched[3].unwrap_or(v[P::ENDING]) as usize,
            end_time: v[P::END_TIME],
            trill: self.switched[4].unwrap_or(v[P::TRILL]) as usize,
            trill_rate: v[P::TRILL_RATE],
            adorn: self.mood.pace > 0.17,
            range: v[P::RANGE],
            scatter: if v[P::PLAYERS] > 1.5 { 16.0 * v[P::TUNE] * v[P::TUNE] } else { 0.0 } + 0.5,
            near: 1.0 - 0.75 * v[P::DISTANCE],
        }
    }

    fn tongue(&self, v: &Values, vel: f32) -> Tongue {
        match self.switched[0].unwrap_or(v[P::TONGUE]) as usize {
            0 => {
                let quick = self.mood.pace < 0.16 && self.mood.since_on < 0.25;
                if vel > 0.80 {
                    Tongue::Firm
                } else if vel < 0.22 && !quick {
                    Tongue::Breath
                } else {
                    Tongue::Soft
                }
            }
            1 => Tongue::Soft,
            2 => Tongue::Firm,
            3 => Tongue::Short,
            4 => Tongue::Breath,
            5 => Tongue::Slap,
            6 => Tongue::Flutter,
            7 => Tongue::Repeat,
            _ => Tongue::Air,
        }
    }

    fn manner(&self, v: &Values) -> Manner {
        let tongue = self.tongue(v, 0.5);
        // The chanter of a bagpipe never stops, whatever the fingers do.
        let pipes = kind_of(v).steady;
        Manner {
            voices: if pipes && v.pick(P::VOICES_) == 2 { 1 } else { v.pick(P::VOICES_) },
            sustain: self.hands.sustain,
            joins: v.pick(P::PEDAL) == 1,
            since: self.mood.since_on,
            leads: !matches!(tongue, Tongue::Short | Tongue::Slap),
        }
    }

    fn start_level(v: &Values, vel: f32) -> f32 {
        (v[P::DYNAMICS] + (vel - 0.6) * 0.95).clamp(0.02, 1.0)
    }

    fn obey(&mut self, orders: &Orders, v: &Values, ctx: &Ctx) {
        for o in orders.iter() {
            match o {
                Order::Begin(i) => self.begin(i, v, ctx),
                Order::Lead(i, old) => self.lead(i, old, v, ctx),
                Order::Finish(i) => self.finish(i, v, ctx),
            }
        }
    }

    /// Calls for players: those who play now and `more`, with tubes long enough for a wave of
    /// `round` samples. Says whether they are there.
    fn gather(&mut self, more: usize, round: f32) -> bool {
        let (mut busy, mut last, mut longest) = (0, 0, round);
        for (k, p) in self.players.iter().enumerate().filter(|(_, p)| p.busy) {
            (busy, last, longest) = (busy + 1, k + 1, longest.max(p.round));
        }
        self.players.need(last.max(busy + more), self.length.at_least(longest))
    }

    fn free_player(&self) -> Option<usize> {
        let quiet = self.players.iter().position(|p| !p.busy);
        quiet
            .or_else(|| {
                (0..self.players.len())
                    .filter(|k| self.players[*k].is_free())
                    .min_by(|a, b| self.players[*a].level.total_cmp(&self.players[*b].level))
            })
            .or_else(|| (0..self.players.len()).min_by_key(|k| self.notes.all.get(self.players[*k].note).map_or(0, |n| n.age)))
    }

    fn begin(&mut self, i: usize, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let kind = v.pick(P::KIND).min(KINDS.len() - 1);
        let vel = self.notes.all[i].vel;
        let key = self.notes.all[i].key as f32;
        let tongue = self.tongue(v, vel);
        self.mood.note(key, vel);
        for p in self.players.iter_mut() {
            if p.busy && p.note == i {
                p.note = NOTES;
            }
        }
        // A new note of the line takes the place of the one that dies away.
        let many = crowd(v);
        let wide = v[P::WIDE];
        for m in 0..many {
            let Some(q) = self.free_player() else { break };
            let p = &mut self.players[q];
            p.note = i;
            let spread = if many > 1 { (m as f32 + 0.5) / many as f32 * 2.0 - 1.0 } else { 0.0 };
            p.at = place(spread * wide, 0.0);
            // The two pipes of a pair stand on both sides of the pitch, and one breath starts them.
            let twin = KINDS[kind].twin;
            p.cents = if twin > 0.0 { twin * (m % 2) as f32 - 0.5 * twin } else { 0.0 };
            let late =
                if v[P::PLAYERS] > 1.5 { (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.13 } else { 0.0 };
            p.plan(Act::Start { key, vel, tongue }, late, &st, &mut self.learned[kind]);
        }
        let from = Self::start_level(v, vel);
        let n = &mut self.notes.all[i];
        n.from = from;
        n.heat = self.mood.heat;
        n.players = many as u8;
        n.gain = 1.0 / (many as f32).sqrt();
        self.silence = 0.0;
        self.gasp.0 = 0.0;
    }

    fn lead(&mut self, i: usize, old: u8, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let kind = v.pick(P::KIND).min(KINDS.len() - 1);
        let n = self.notes.all[i];
        let interval = n.key as f32 - old as f32;
        self.mood.note(n.key as f32, n.vel);
        let start = Self::start_level(v, n.vel);
        let note = &mut self.notes.all[i];
        note.heat = self.mood.heat;
        note.from = mix(note.from, start, 0.6);
        note.t = note.t.min(0.35);
        let time = slide_time(v[P::GLIDE], v.on(P::GLIDE_TOUCH), n.vel, interval).max(0.008);
        let time = if v[P::GLIDE] < 0.02 { 0.007 } else { time };
        for p in self.players.iter_mut() {
            if p.busy && p.note == i {
                let late = if n.players > 1 && !alone(v) {
                    (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.09
                } else {
                    0.0
                };
                p.plan(Act::Slide { key: n.key as f32, vel: n.vel, time }, late, &st, &mut self.learned[kind]);
            }
        }
        self.silence = 0.0;
    }

    fn finish(&mut self, i: usize, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let kind = v.pick(P::KIND).min(KINDS.len() - 1);
        for p in self.players.iter_mut() {
            if p.busy && p.note == i {
                let late = if self.notes.all[i].players > 1 && !alone(v) { p.rng.unit() * v[P::TIMING] * 0.05 } else { 0.0 };
                p.plan(Act::Stop, late, &st, &mut self.learned[kind]);
            }
        }
        if self.notes.sounding() == 0 && self.phrase > 0.9 {
            self.gasp = (0.16, (self.phrase / 5.0).min(1.0));
            self.phrase = 0.0;
        }
    }

    fn switch_key(&mut self, key: u8, v: &Values) -> bool {
        let Some(base) = switch_base(v.pick(P::SWITCH)) else { return false };
        if !(base..base + 12).contains(&key) {
            return false;
        }
        let toggle = |s: &mut Option<f32>, knob: f32, to: f32| *s = if s.unwrap_or(knob) == to { Some(0.0) } else { Some(to) };
        match key - base {
            k @ 0..=7 => self.switched[0] = Some([0.0, 3.0, 1.0, 2.0, 4.0, 5.0, 6.0, 7.0][k as usize]),
            8 => toggle(&mut self.switched[1], v[P::GROWL], 0.7),
            9 => toggle(&mut self.switched[2], v[P::OVER], 0.75),
            10 => toggle(&mut self.switched[3], v[P::ENDING], 1.0),
            _ => toggle(&mut self.switched[4], v[P::TRILL], 2.0),
        }
        true
    }
}

fn kind_of(v: &Values) -> &'static Kind {
    &KINDS[v.pick(P::KIND).min(KINDS.len() - 1)]
}

/// Tubes that one key needs.
fn crowd(v: &Values) -> usize {
    let pipes = if kind_of(v).twin > 0.0 { 2 } else { 1 };
    ((v[P::PLAYERS] as usize).clamp(1, 6) * pipes).min(6)
}

/// One player with two pipes: the same fingers close the holes of both.
fn alone(v: &Values) -> bool {
    kind_of(v).twin > 0.0 && v[P::PLAYERS] < 1.5
}

/// The room everybody plays in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.25 + 1.0 * size,
        decay: 0.45 + 2.4 * size * size,
        predelay: 0.005 + 0.022 * size,
        damp: 5800.0,
        low: 120.0,
        diffusion: 0.85,
        motion: 0.12,
        early: 0.45,
        width: 1.0,
        freeze: false,
    }
}

impl Engine for Winds {
    fn ready(&mut self, e: &Event, v: &Values, _: &Ctx) -> bool {
        match *e {
            Event::On { key, .. } => {
                let round = wave(self.rate, key as f32 + self.bent.min(0.0));
                self.gather(crowd(v), round)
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
                if self.switch_key(key, v) {
                    return;
                }
                let m = self.manner(v);
                let orders = self.notes.on(key, ch, vel.clamp(0.01, 1.0), &m);
                self.obey(&orders, v, ctx);
            }
            Event::Off { key, .. } => {
                self.mood.end();
                let m = self.manner(v);
                let orders = self.notes.off(key, &m);
                self.obey(&orders, v, ctx);
            }
            Event::Cc { cc: 64, .. } if sustained && !self.hands.sustain => {
                let orders = self.notes.release();
                self.obey(&orders, v, ctx);
            }
            Event::Panic => {
                self.players.iter_mut().chain(self.drones.iter_mut()).for_each(Player::silence);
                self.notes.clear();
                self.space.clear();
                self.droning = 0.0;
                self.gasp.0 = 0.0;
                self.hands.sustain = false;
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_lines)]
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let dt = n as f32 / self.rate;
        let knobs = [v[P::TONGUE], v[P::GROWL], v[P::OVER], v[P::ENDING], v[P::TRILL]];
        for k in 0..5 {
            if knobs[k] != self.seen[k] {
                // The first look at the knobs is not a change.
                if !self.seen[k].is_nan() {
                    self.switched[k] = None;
                }
                self.seen[k] = knobs[k];
            }
        }
        self.bent = self.hands.lowest_bend();
        // Enough for the next notes, so that they do not have to wait.
        let lowest = KINDS[v.pick(P::KIND).min(KINDS.len() - 1)].low as f32 + self.bent.min(0.0);
        self.gather(crowd(v) + 4, wave(self.rate, lowest));
        if v[P::KIND] != self.kind {
            if !self.kind.is_nan() {
                self.players.iter_mut().chain(self.drones.iter_mut()).for_each(Player::silence);
                self.notes.clear();
            }
            self.kind = v[P::KIND];
        }
        self.mood.pass(dt);
        ctx.probe(4, self.switched[0].unwrap_or(v[P::TONGUE]));
        if self.silence > 3.0 {
            // The next note finds its room ready.
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            ctx.probe(2, 0.0);
            return;
        }
        let kind = v.pick(P::KIND).min(KINDS.len() - 1);
        let k = &KINDS[kind];
        let st = self.style(v, ctx);
        let by = v.pick(P::FROM_);
        let feeling = v[P::FEELING];
        let breath = self.mood.breath() * 0.05 * feeling;
        let mut levels = [(0f32, 0f32); NOTES];
        for (i, note) in self.notes.all.iter_mut().enumerate() {
            if !note.on {
                continue;
            }
            note.t += dt;
            let swell = Swell { feeling, from: note.from, heat: note.heat };
            let mut e = intensity(by, &self.hands, note.ch, note.from, &swell, note.t);
            if by > 1 && self.hands.used[by - 2] {
                e = (e + v[P::DYNAMICS] - 0.55).clamp(0.0, 1.0);
            }
            if k.steady {
                // The bag keeps the pressure steady.
                e = v[P::DYNAMICS].max(0.5);
            }
            levels[i] = ((e + breath).clamp(0.0, 1.0), note.gain);
        }
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let mut busy = false;
        let mut alive = [false; NOTES];
        let mut lead = (0.0, None);
        let mut played = [false; POOL];
        for (q, p) in self.players.iter_mut().enumerate() {
            if !p.busy {
                ctx.probe(LIGHTS + q, 0.0);
                continue;
            }
            busy = true;
            let (e, gain) = levels.get(p.note).copied().unwrap_or((0.3, 0.3));
            if let Some(a) = alive.get_mut(p.note) {
                *a = true;
            }
            let bend = self.hands.bend_of(self.notes.all.get(p.note).map_or(0, |n| n.ch));
            let tuning = &ctx.tuning;
            p.prepare(n, e, gain, bend, k, &st, |note| tuning.at(note), self.rate, &mut self.learned[kind]);
            played[q] = true;
        }
        for fine in [1, 2] {
            let mut bank = Queue::new();
            for (p, _) in self.players.iter_mut().zip(&played).filter(|(p, played)| **played && p.aim.fine == fine) {
                if bank.push(p) {
                    bank.play(k.family, st.growl, &mut l[..n], &mut r[..n], self.rate);
                }
            }
            bank.play(k.family, st.growl, &mut l[..n], &mut r[..n], self.rate);
        }
        for (q, p) in self.players.iter().enumerate().filter(|(q, _)| played[*q]) {
            ctx.probe(LIGHTS + q, p.loudness() + 0.001);
            if p.level > lead.0 {
                lead = (p.level, Some(q));
            }
        }
        for (note, alive) in self.notes.all.iter_mut().zip(alive) {
            if note.on && !alive && note.t > 0.25 {
                note.on = false;
            }
        }
        if self.notes.sounding() > 0 {
            self.phrase += dt;
        }

        // The drones of a bagpipe sound as long as anything is played.
        if !k.drones.is_empty() {
            let want = if self.notes.sounding() > 0 { v[P::DRONES] } else { 0.0 };
            if want > 0.0 && !self.drones[0].down {
                for (j, (p, (key, side))) in self.drones.iter_mut().zip(k.drones).enumerate() {
                    p.note = 0;
                    p.at = place(side * v[P::WIDE], 0.0);
                    p.plan(
                        Act::Start { key: key + v[P::DRONE_KEY], vel: 0.6, tongue: Tongue::Soft },
                        0.02 * j as f32,
                        &st,
                        &mut [1.0; 128],
                    );
                }
            } else if want == 0.0 && self.drones[0].down {
                for p in self.drones.iter_mut().filter(|p| p.busy) {
                    p.plan(Act::Stop, 0.0, &Style { ending: 0, ..st }, &mut [1.0; 128]);
                }
            }
            self.droning += (want - self.droning) * glide(0.05, 1.0 / dt);
            let tuning = &ctx.tuning;
            let quiet = Style { vib_depth: 0.0, scoop: 0.0, trill: 0, growl: 0.0, over: 0.0, ending: 0, scatter: 3.0, ..st };
            let drone = &KINDS[13];
            for p in self.drones.iter_mut().filter(|p| p.busy) {
                busy = true;
                let level = 0.55 * self.droning.max(if p.down { 0.0 } else { v[P::DRONES] });
                p.prepare(n, 0.6, level, 0.0, drone, &quiet, |note| tuning.at(note), self.rate, &mut [1.0; 128]);
            }
            for fine in [1, 2] {
                let mut bank = Queue::new();
                for p in self.drones.iter_mut().filter(|p| p.busy && p.aim.fine == fine) {
                    bank.push(p);
                }
                bank.play(drone.family, 0.0, &mut l[..n], &mut r[..n], self.rate);
            }
        }

        // Before the next phrase the lungs fill again.
        if self.gasp.0 > 0.0 && v[P::INHALE] > 0.0 {
            self.gasp.0 += dt;
            let t = self.gasp.0 - 0.30;
            if t > 0.42 {
                self.gasp.0 = 0.0;
            } else if t > 0.0 {
                let q = t / 0.42;
                let shape = (std::f32::consts::PI * q.powf(0.7)).sin().max(0.0);
                let (a, b) = (Tune::q(900.0 + 900.0 * q, 1.4, self.rate), Tune::q(2600.0 + 700.0 * q, 1.8, self.rate));
                let g = 0.05 * self.gasp.1 * v[P::INHALE] * v[P::INHALE] * 4.0 * st.near * shape;
                for i in 0..n {
                    let w = self.rng.both() * g;
                    let y = self.lung[0].tick(w, &a).band + 0.6 * self.lung[1].tick(w, &b).band;
                    l[i] += y;
                    r[i] += y;
                }
            }
            busy = true;
        }

        if let Some(q) = lead.1 {
            let p = &self.players[q];
            ctx.probe(2, p.level);
            ctx.probe(3, levels.get(p.note).map_or(0.0, |x| x.0));
            ctx.probe(5, p.slide.now());
            ctx.probe(6, p.pressure());
            let hz = ctx.tuning.at(p.slide.now());
            // One round of the sound for the window.
            for i in 0..n {
                let (w, at) = (&mut self.wave.0, &mut self.wave.1);
                if *at < WAVE_POINTS {
                    w[*at] = l[i] + r[i];
                }
                *at += 1;
                if *at as f32 > (3.0 * self.rate / hz).max(WAVE_POINTS as f32)
                    && l[i] + r[i] >= 0.0
                    && (i == 0 || l[i - 1] + r[i - 1] < 0.0)
                {
                    for (k, x) in w.iter().enumerate() {
                        ctx.probe(WAVE + k, *x);
                    }
                    *at = 0;
                }
            }
        } else {
            ctx.probe(2, 0.0);
        }

        let far = v[P::DISTANCE];
        let out = db(v[P::LEVEL]);
        let dry = 1.1 / (1.0 + 0.9 * far) * out;
        let (room, size) = (v[P::ROOM], v[P::ROOM_SIZE]);
        if room > 0.0 {
            let (mut a, mut b) = (l, r);
            self.space.process(&mut a[..n], &mut b[..n], &hall(v));
            let wet = room * (0.45 + 0.9 * far) * out;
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
}

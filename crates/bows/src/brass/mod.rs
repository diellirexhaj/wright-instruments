//! Brasswright: twelve brass instruments, alone or as sections up to a big band and the brass of an
//! orchestra. The wave of the lips grows steep in the tube, so loud is not only louder.

mod bank;
pub mod face;
pub mod kinds;
mod play;
mod sounds;
#[cfg(test)]
mod tests;

use crate::notes::{Manner, NOTES, Notes, Order, Orders, PEDALS, VOICES};
use crate::player::{FROM, Hands, Mood, SWITCHES, Swell, TRILLS, intensity, place, slide_time, switch_base};
use bank::Queue;
use kinds::{GROUPS, KINDS, MOST_PARTS, MUTE, MUTES, NAMES, Part, parts};
use play::{Act, ENDINGS, Player, SLURS, STARTS, Style, TONGUES, Tongue};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::space::{Room, Space};
use wright_dsp::{db, mix};

pub const BEATS: &[&str] = wright_core::common::SYNC;
pub const GROWLS: &[&str] = &["Octave below", "Fifth below", "Same note", "Third above", "Fifth above"];
pub const HANDS: &[&str] = &["Stays open", "Stays closed", "Every note", "Wheel", "Loudness", "In the beat"];
pub const RIFFS: &[&str] = &["Off", "While keys are held"];
/// Steps of the pattern: 0 is a rest, then short, stab, long, accent, fall.
pub const STEPS: usize = 16;
pub const STEP_NAMES: [&str; 6] = ["", "short", "stab", "long", "accent", "fall"];

params! { P {
    "Instrument" {
        KIND = Def::pick("kind", "Instrument", NAMES, 0),
        GROUP = Def::pick("group", "Who plays", GROUPS, 0),
        PLAYERS = Def::whole("players", "Players", 2.0, 12.0, 8.0),
        DIVISI = Def::switch("divisi", "Chords are divided", true),
        SIZE = Def::num("size", "Size", 0.7, 1.5, 1.0, Unit::Percent),
        VOICE = Def::num("voice", "Character", 0.0, 2.0, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        BRASSY = Def::both("brassy", "Blare", 0.0),
        MUTE_ = Def::pick("mute", "Mute", MUTES, 0),
        HAND = Def::pick("hand", "Hand", HANDS, 2),
        HAND_BEAT = Def::pick("hand_beat", "Hand beat", BEATS, 5)
    }
    "Playing" {
        TONGUE = Def::pick("tongue", "Tongue", TONGUES, 0),
        ATTACK = Def::pct("attack", "Attack", 0.5),
        RELEASE = Def::pct("release", "Release", 0.3),
        SHORT = Def::secs("short", "Short notes", 0.03, 0.5, 0.10),
        AIR = Def::num("air", "Air", 0.0, 3.0, 1.0, Unit::Percent),
        START = Def::pick("start", "Beginning", STARTS, 0),
        START_SIZE = Def::pct("start_size", "How far", 0.5),
        ENDING = Def::pick("ending", "Ending", ENDINGS, 0),
        END_TIME = Def::num("end_time", "Ending takes", 0.3, 3.0, 1.0, Unit::Percent),
        SLUR = Def::pick("slur", "Slurs", SLURS, 0),
        GLIDE = Def::pct("glide", "Slides", 0.10),
        GLIDE_TOUCH = Def::switch("glide_touch", "Softer slides longer", true),
        REPEAT = Def::hz("repeat", "Tongue speed", 2.0, 16.0, 9.0),
        REPEAT_BEAT = Def::pick("repeat_beat", "Tongue beat", BEATS, 0)
    }
    "Lips" {
        VIBRATO = Def::num("vibrato", "Vibrato", 0.0, 2.5, 1.0, Unit::Percent),
        VIB_RATE = Def::num("vib_rate", "Vibrato speed", 0.5, 1.6, 1.0, Unit::Percent),
        VIB_DELAY = Def::secs("vib_delay", "Starts after", 0.0, 1.5, 0.35),
        WILD = Def::num("wild", "Human", 0.0, 2.0, 1.0, Unit::Percent),
        GROWL = Def::pct("growl", "Growl", 0.0),
        GROWL_STEP = Def::pick("growl_step", "Voice sings", GROWLS, 1),
        FLUTTER = Def::pct("flutter", "Flutter", 0.0),
        SHAKE = Def::pct("shake", "Shake", 0.0),
        SHAKE_RATE = Def::hz("shake_rate", "Shake speed", 3.0, 9.0, 5.8),
        TRILL = Def::pick("trill", "Trill", TRILLS, 0),
        TRILL_RATE = Def::hz("trill_rate", "Trill speed", 3.0, 14.0, 7.0)
    }
    "Expression" {
        FROM_ = Def::pick("from", "Loudness from", FROM, 0),
        DYNAMICS = Def::pct("dynamics", "Loudness", 0.55),
        RANGE = Def::num("range", "Range", 6.0, 42.0, 24.0, Unit::Db),
        FEELING = Def::pct("feeling", "Feeling", 0.6),
        WHEEL = Def::pct("wheel", "Wheel adds vibrato", 0.5),
        VOICES_ = Def::pick("voices", "Playing", VOICES, 2),
        SWITCH = Def::pick("switch", "Key switches", SWITCHES, 0),
        PEDAL = Def::pick("pedal", "Sustain pedal", PEDALS, 0),
        LEVEL = Def::db("level", "Level", -18.0, 12.0, 0.0),
        RIFF = Def::pick("riff", "Pattern", RIFFS, 0),
        RIFF_BEAT = Def::pick("riff_beat", "Step", BEATS, 10),
        RIFF_STEPS = Def::whole("riff_steps", "Steps", 2.0, 16.0, 16.0),
        RIFF_SWING = Def::pct("riff_swing", "Swing", 0.0)
    }
    "Stage" {
        TIMING = Def::pct("timing", "Not together", 0.3),
        TUNE = Def::pct("tune", "Not in tune", 0.35),
        WIDE = Def::pct("wide", "Width", 0.65),
        DISTANCE = Def::pct("distance", "Distance", 0.25),
        ROOM = Def::pct("room", "Room", 0.25),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.5)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Brasswright",
    id: "brasswright",
    tagline: "Brass from one muted trumpet to a big band",
    size: (1180.0, 660.0),
    theme: Theme::new(0xf2dfb8, 0xfaf0d8, 0x1a1512, 0xd8361f)
        .second(0x17627a)
        .glass(0x1a1512)
        .dim(0x7c6a50)
        .line(0x1a1512)
        .knob(Knob::Plastic, 0xd8361f)
        .faces(Face::Sans, Face::Poster)
        .round(0.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Brass::new(rate)),
    face: face::draw,
    swell: false,
    ..Spec::BASE
};

pub const POOL: usize = 40;
pub const LIGHTS: usize = 32;
/// Probe that tells which step of the pattern sounds.
pub const STEP: usize = 8;

struct Brass {
    rate: f32,
    players: Vec<Player>,
    notes: Notes,
    hands: Hands,
    mood: Mood,
    space: Space,
    /// Chosen with the key switches: tongue, ending, mute, shake, growl.
    switched: [Option<f32>; 5],
    seen: [f32; 5],
    layout: [f32; 2],
    silence: f32,
    hand: f32,
    hand_t: f32,
    steps: [f32; STEPS],
    step: usize,
    /// Beats until the next step, and whether the pattern runs.
    wait: f32,
    runs: bool,
}

impl Brass {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            players: (0..POOL).map(|k| Player::new(k as u32 + 1)).collect(),
            notes: Notes::default(),
            hands: Hands::default(),
            mood: Mood::default(),
            space: Space::new(rate),
            switched: [None; 5],
            seen: [f32::NAN; 5],
            layout: [f32::NAN; 2],
            silence: 9.0,
            hand: 1.0,
            hand_t: 9.0,
            steps: sounds::RIFF,
            step: 0,
            wait: 0.0,
            runs: false,
        }
    }

    fn style(&self, v: &Values, ctx: &Ctx) -> Style {
        let beat = wright_core::common::BEATS[v.pick(P::REPEAT_BEAT).min(12)];
        let wheel = if v.pick(P::FROM_) == 2 || v.pick(P::HAND) == 3 && v.pick(P::MUTE_) >= 4 { 0.0 } else { self.hands.wheel };
        Style {
            size: v[P::SIZE],
            voice: v[P::VOICE],
            bright: v[P::BRIGHT],
            brassy: v[P::BRASSY],
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            air: v[P::AIR],
            growl: self.switched[4].unwrap_or(v[P::GROWL]),
            growl_step: [-12.0, -5.0, 0.0, 4.0, 7.0][v.pick(P::GROWL_STEP).min(4)],
            flutter: v[P::FLUTTER],
            shake: self.switched[3].unwrap_or(v[P::SHAKE]),
            shake_rate: v[P::SHAKE_RATE],
            repeat: if beat > 0.0 { ctx.tempo / 60.0 / beat } else { v[P::REPEAT] },
            vib_rate: v[P::VIB_RATE] * (0.96 + 0.10 * self.mood.heat),
            vib_depth: v[P::VIBRATO] + 2.0 * wheel * v[P::WHEEL],
            vib_delay: v[P::VIB_DELAY],
            wild: v[P::WILD],
            start: v.pick(P::START),
            start_size: v[P::START_SIZE],
            ending: self.switched[1].unwrap_or(v[P::ENDING]) as usize,
            end_time: v[P::END_TIME],
            slur: v.pick(P::SLUR),
            trill: v.pick(P::TRILL),
            trill_rate: v[P::TRILL_RATE],
            range: v[P::RANGE],
            scatter: if v.pick(P::GROUP) > 0 { 15.0 * v[P::TUNE] * v[P::TUNE] } else { 0.0 } + 0.5,
            mute: self.mute(v),
            hand: self.hand,
        }
    }

    fn mute(&self, v: &Values) -> usize {
        (self.switched[2].unwrap_or(v[P::MUTE_]) as usize).min(MUTE.len() - 1)
    }

    fn tongue(&self, v: &Values, vel: f32) -> Tongue {
        match self.switched[0].unwrap_or(v[P::TONGUE]) as usize {
            0 => {
                if vel > 0.82 {
                    Tongue::Accent
                } else if vel < 0.18 {
                    Tongue::Breath
                } else {
                    Tongue::Long
                }
            }
            1 => Tongue::Long,
            2 => Tongue::Accent,
            3 => Tongue::Short,
            4 => Tongue::Stab,
            5 => Tongue::Swell,
            6 => Tongue::Breath,
            7 => Tongue::Flutter,
            _ => Tongue::Double,
        }
    }

    fn manner(&self, v: &Values) -> Manner {
        let short = matches!(self.tongue(v, 0.5), Tongue::Short | Tongue::Stab);
        Manner {
            voices: v.pick(P::VOICES_),
            sustain: self.hands.sustain,
            joins: v.pick(P::PEDAL) == 1,
            since: self.mood.since_on,
            leads: !short && v.pick(P::RIFF) == 0,
        }
    }

    fn layout(v: &Values) -> ([Part; MOST_PARTS], usize) {
        parts(v.pick(P::GROUP), v.pick(P::KIND))
    }

    fn start_level(v: &Values, vel: f32) -> f32 {
        (v[P::DYNAMICS] + (vel - 0.6) * 0.95).clamp(0.02, 1.0)
    }

    fn obey(&mut self, orders: &Orders, v: &Values, ctx: &Ctx) {
        for o in orders.iter() {
            match o {
                Order::Begin(i) => {
                    self.mood.note(self.notes.all[i].key as f32, self.notes.all[i].vel);
                    self.cast(i, v);
                    // With a pattern the notes wait for their step.
                    if v.pick(P::RIFF) == 0 {
                        self.begin(i, self.tongue(v, self.notes.all[i].vel), v[P::SHORT], v, ctx);
                    }
                }
                Order::Lead(i, old) => self.lead(i, old, v, ctx),
                Order::Finish(i) => {
                    self.finish(i, v, ctx);
                    if v.pick(P::RIFF) > 0 {
                        self.notes.all[i].on = false;
                    }
                }
            }
        }
    }

    fn free_player(&self) -> usize {
        let quiet = self.players.iter().position(|p| !p.busy);
        quiet
            .or_else(|| {
                (0..POOL).filter(|k| self.players[*k].is_free()).min_by(|a, b| self.players[*a].level.total_cmp(&self.players[*b].level))
            })
            .or_else(|| (0..POOL).min_by_key(|k| self.notes.all.get(self.players[*k].note).map_or(0, |n| n.age)))
            .unwrap_or(0)
    }

    /// Prepares a note: loudness and mood.
    fn cast(&mut self, i: usize, v: &Values) {
        let from = Self::start_level(v, self.notes.all[i].vel);
        let n = &mut self.notes.all[i];
        n.from = from;
        n.heat = self.mood.heat;
        for p in &mut self.players {
            if p.busy && p.note == i {
                p.note = NOTES;
            }
        }
        self.silence = 0.0;
    }

    fn begin(&mut self, i: usize, tongue: Tongue, short: f32, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, n) = Self::layout(v);
        let group = v.pick(P::GROUP);
        let (key, vel) = (self.notes.all[i].key, self.notes.all[i].vel);
        let suits = |p: &Part| (p.keys.0..=p.keys.1).contains(&key);
        let mut chosen = [false; MOST_PARTS];
        if group == 2 {
            let free = |j: usize| !self.players.iter().any(|q| q.busy && q.down && q.part == j);
            let middle = |p: &Part| (key as f32 - (p.keys.0 as f32 + p.keys.1 as f32) * 0.5).abs();
            let best = (0..n).filter(|j| suits(&all[*j])).min_by(|a, b| {
                (!free(*a), middle(&all[*a])).partial_cmp(&(!free(*b), middle(&all[*b]))).unwrap_or(std::cmp::Ordering::Equal)
            });
            chosen[best.unwrap_or(if key < 45 { 4 } else { 0 })] = true;
        } else {
            for j in 0..n {
                chosen[j] = suits(&all[j]);
            }
            if !chosen.iter().any(|c| *c) {
                chosen[if n == 1 || key > 60 { 0 } else { n - 1 }] = true;
            }
        }
        let others = self.notes.all.iter().enumerate().filter(|(j, n)| *j != i && n.on && n.down).count();
        let mut total = 0;
        for j in (0..n).filter(|j| chosen[*j]) {
            let whole = if group == 0 || group == 2 { 1.0 } else { (v[P::PLAYERS] * all[j].share).round().max(1.0) };
            let many = if v.on(P::DIVISI) && whole > 1.0 { (whole / (1 + others) as f32).ceil() as usize } else { whole as usize };
            let kind = &KINDS[all[j].kind];
            for m in 0..many {
                let q = self.free_player();
                let p = &mut self.players[q];
                p.note = i;
                p.part = j;
                let spread = if many > 1 { (if n == 1 { 0.9 } else { 0.28 }) * ((m as f32 + 0.5) / many as f32 * 2.0 - 1.0) } else { 0.0 };
                p.at =
                    place(((all[j].seat.0 / 4.6 + spread) * v[P::WIDE]).clamp(-1.0, 1.0), if n > 1 { all[j].seat.1 / 12.0 } else { 0.0 });
                let late = if many > 1 || group > 0 {
                    (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.12
                } else {
                    0.0
                };
                p.plan(Act::Start { key: key as f32, vel, tongue, short }, late, kind, &st);
                total += 1;
            }
        }
        let note = &mut self.notes.all[i];
        note.players = total as u8;
        note.t = 0.0;
        note.gain = 1.0 / (total.max(1) as f32).sqrt() * (1.0 + 0.08 * (total.max(1) as f32).log2());
        self.hand_t = 0.0;
        self.silence = 0.0;
    }

    fn lead(&mut self, i: usize, old: u8, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        let (all, _) = Self::layout(v);
        let n = self.notes.all[i];
        self.mood.note(n.key as f32, n.vel);
        let start = Self::start_level(v, n.vel);
        let note = &mut self.notes.all[i];
        note.heat = self.mood.heat;
        note.from = mix(note.from, start, 0.6);
        note.t = note.t.min(0.35);
        let time = slide_time(v[P::GLIDE], v.on(P::GLIDE_TOUCH), n.vel, n.key as f32 - old as f32);
        for p in &mut self.players {
            if p.busy && p.note == i {
                let late =
                    if n.players > 1 { (0.5 + 0.5 * p.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.08 } else { 0.0 };
                p.plan(Act::Slide { key: n.key as f32, vel: n.vel, time }, late, &KINDS[all[p.part.min(MOST_PARTS - 1)].kind], &st);
            }
        }
        self.hand_t = 0.0;
        self.silence = 0.0;
    }

    fn finish(&mut self, i: usize, v: &Values, ctx: &Ctx) {
        let st = self.style(v, ctx);
        self.stop(i, &st, v);
    }

    fn stop(&mut self, i: usize, st: &Style, v: &Values) {
        let (all, _) = Self::layout(v);
        for p in &mut self.players {
            if p.busy && p.down && p.note == i {
                let late = if self.notes.all[i].players > 1 { p.rng.unit() * v[P::TIMING] * 0.04 } else { 0.0 };
                p.plan(Act::Stop, late, &KINDS[all[p.part.min(MOST_PARTS - 1)].kind], st);
            }
        }
    }

    /// The pattern: every step starts the held notes anew.
    fn riff(&mut self, beats: f32, v: &Values, ctx: &Ctx) {
        let length = wright_core::common::BEATS[v.pick(P::RIFF_BEAT).min(12)];
        let length = if length > 0.0 { length } else { 0.25 };
        if self.notes.sounding() == 0 {
            self.runs = false;
            return;
        }
        if !self.runs {
            // Waits a moment for the rest of the chord.
            self.runs = true;
            self.step = 0;
            self.wait = 0.02 * ctx.tempo / 60.0;
        }
        self.wait -= beats;
        if self.wait > 0.0 {
            return;
        }
        let steps = v[P::RIFF_STEPS].max(2.0) as usize;
        let now = self.step % steps;
        let swing = v[P::RIFF_SWING] * 0.33 * length * if now % 2 == 0 { 1.0 } else { -1.0 };
        self.wait += length + swing;
        self.step = (now + 1) % steps;
        let what = self.steps[now].round() as usize;
        ctx.probe(STEP, now as f32);
        let st = self.style(v, ctx);
        let seconds = length * 60.0 / ctx.tempo.max(20.0);
        let ends = Style { ending: 1, ..st };
        for i in 0..NOTES {
            let n = self.notes.all[i];
            if !n.on || !n.down {
                continue;
            }
            // A long step sounds until something else comes.
            let tongue = match what {
                0 => {
                    if self.steps[(now + steps - 1) % steps].round() as usize != 5 {
                        self.stop(i, &Style { ending: 0, ..st }, v);
                    }
                    continue;
                }
                1 => Tongue::Short,
                2 => Tongue::Stab,
                3 => Tongue::Long,
                4 => Tongue::Accent,
                _ => Tongue::Accent,
            };
            for p in &mut self.players {
                if p.busy && p.note == i {
                    p.note = NOTES;
                }
            }
            self.release_loose(&st, v);
            self.begin(i, tongue, if what == 1 { v[P::SHORT] } else { seconds * 0.55 }, v, ctx);
            if what == 5 {
                self.stop(i, &ends, v);
            }
        }
    }

    /// Players whose note was taken away stop.
    fn release_loose(&mut self, st: &Style, v: &Values) {
        let (all, _) = Self::layout(v);
        for p in &mut self.players {
            if p.busy && p.down && p.note >= NOTES {
                p.plan(Act::Stop, 0.0, &KINDS[all[p.part.min(MOST_PARTS - 1)].kind], &Style { ending: 0, release: 0.0, ..*st });
            }
        }
    }

    fn switch_key(&mut self, key: u8, v: &Values) -> bool {
        let Some(base) = switch_base(v.pick(P::SWITCH)) else { return false };
        if !(base..base + 12).contains(&key) {
            return false;
        }
        let toggle = |s: &mut Option<f32>, knob: f32, to: f32| *s = if s.unwrap_or(knob) == to { Some(0.0) } else { Some(to) };
        match key - base {
            k @ 0..=6 => self.switched[0] = Some([0.0, 3.0, 4.0, 2.0, 5.0, 7.0, 8.0][k as usize]),
            7 => toggle(&mut self.switched[1], v[P::ENDING], 1.0),
            8 => toggle(&mut self.switched[1], v[P::ENDING], 3.0),
            9 => toggle(&mut self.switched[2], v[P::MUTE_], if v[P::MUTE_] > 0.5 { v[P::MUTE_] } else { 1.0 }),
            10 => toggle(&mut self.switched[3], v[P::SHAKE], 1.0),
            _ => toggle(&mut self.switched[4], v[P::GROWL], 0.7),
        }
        true
    }

    /// Where the hand or the plunger is.
    fn wave_hand(&mut self, v: &Values, e: f32, dt: f32, beats: f32) {
        self.hand_t += dt;
        let beat = wright_core::common::BEATS[v.pick(P::HAND_BEAT).min(12)].max(0.0);
        self.hand = match v.pick(P::HAND) {
            0 => 1.0,
            1 => 0.0,
            2 => {
                // "Wah": closed at first, then it opens.
                let t = self.hand_t;
                let open = 1.0 - (-(t - 0.05).max(0.0) / 0.09).exp();
                open * (1.0 - 0.35 * (1.0 - (-(t - 0.45).max(0.0) / 0.5).exp()))
            }
            3 => self.hands.wheel,
            4 => e,
            _ => {
                let long = if beat > 0.0 { beat } else { 0.5 };
                0.5 - 0.5 * wright_dsp::osc::sine((beats / long).fract() + 0.25)
            }
        };
    }
}

/// The room everybody plays in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.25 + 1.0 * size,
        decay: 0.45 + 2.4 * size * size,
        predelay: 0.005 + 0.022 * size,
        damp: 6200.0,
        low: 120.0,
        diffusion: 0.85,
        motion: 0.12,
        early: 0.5,
        width: 1.0,
        freeze: false,
    }
}

impl Engine for Brass {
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
                self.players.iter_mut().for_each(Player::silence);
                self.notes.clear();
                self.space.clear();
                self.hands.sustain = false;
                self.runs = false;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let dt = n as f32 / self.rate;
        let knobs = [v[P::TONGUE], v[P::ENDING], v[P::MUTE_], v[P::SHAKE], v[P::GROWL]];
        for k in 0..5 {
            if knobs[k] != self.seen[k] {
                // The first look at the knobs is not a change.
                if !self.seen[k].is_nan() {
                    self.switched[k] = None;
                }
                self.seen[k] = knobs[k];
            }
        }
        let layout = [v[P::GROUP], v[P::KIND]];
        if layout != self.layout {
            if !self.layout[0].is_nan() {
                self.players.iter_mut().for_each(Player::silence);
                self.notes.clear();
            }
            self.layout = layout;
        }
        self.mood.pass(dt);
        ctx.probe(4, self.switched[0].unwrap_or(v[P::TONGUE]));
        ctx.probe(7, self.mute(v) as f32);
        if v.pick(P::RIFF) > 0 {
            // Every preset brings its own table; while the window writes, the last one stays.
            ctx.shared.copy("riff", &mut self.steps);
            let beats = ctx.beats_per_sample() as f32 * n as f32;
            self.riff(beats, v, ctx);
        }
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
        let by = v.pick(P::FROM_);
        let feeling = v[P::FEELING];
        let breath = self.mood.breath() * 0.05 * feeling;
        let mut levels = [(0f32, 0f32); NOTES];
        let mut loudest = 0f32;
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
            levels[i] = ((e + breath).clamp(0.0, 1.0), note.gain);
            loudest = loudest.max(levels[i].0);
        }
        self.wave_hand(v, loudest, dt, ctx.beat as f32);
        let st = self.style(v, ctx);
        let mute = &MUTE[st.mute];
        let (all, _) = Self::layout(v);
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
            let kind = &KINDS[all[p.part.min(MOST_PARTS - 1)].kind];
            p.prepare(n, e, gain, bend, kind, mute, &st, |note| tuning.at(note), self.rate);
            played[q] = true;
        }
        for fine in [1, 2] {
            let mut bank = Queue::new();
            for (p, _) in self.players.iter_mut().zip(&played).filter(|(p, played)| **played && p.aim.fine == fine) {
                if bank.push(p) {
                    bank.play(st.growl, (st.mute > 0).then_some(mute), &mut l[..n], &mut r[..n], self.rate);
                }
            }
            bank.play(st.growl, (st.mute > 0).then_some(mute), &mut l[..n], &mut r[..n], self.rate);
        }
        for (q, p) in self.players.iter().enumerate().filter(|(q, _)| played[*q]) {
            ctx.probe(LIGHTS + q, p.loudness() + 0.001 + 2.0 * p.part.min(MOST_PARTS - 1) as f32);
            if p.level > lead.0 {
                lead = (p.level, Some(q));
            }
        }
        let riff = v.pick(P::RIFF) > 0;
        for (note, alive) in self.notes.all.iter_mut().zip(alive) {
            if note.on && !alive && note.t > 0.25 && !(riff && note.down) {
                note.on = false;
            }
        }
        if let Some(q) = lead.1 {
            let p = &self.players[q];
            ctx.probe(2, p.level);
            ctx.probe(3, levels.get(p.note).map_or(0.0, |x| x.0));
            ctx.probe(5, p.slide.now());
            ctx.probe(6, self.hand);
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

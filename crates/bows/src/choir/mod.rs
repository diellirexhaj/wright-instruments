//! Choirwright: one singer or sixty, with vowels that melt into each other and words that are typed.

pub mod face;
pub mod kinds;
mod sing;
mod sounds;
pub mod speech;
#[cfg(test)]
mod tests;
mod tract;

use crate::notes::{Manner, NOTES, Notes, Order, Orders, PEDALS, VOICES};
use crate::player::{FROM, Hands, Mood, SWITCHES, Swell, intensity, place, slide_time, switch_base};
use kinds::{GROUPS, KINDS, MOST_PARTS, NAMES, Part, parts};
use sing::{Act, MANNERS, SOURCES, Singer, Style, breathe, lane_of};
use speech::{Syllable, TABLE, take};
use std::sync::Arc;
use tract::{Lane, WIDE, Work};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::space::{Room, Space};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, db, mix};

pub const STEPS: &[&str] = &["Vowel pad only", "Every note", "New phrases", "One syllable"];

params! { P {
    "Voice" {
        KIND = Def::pick("kind", "Voice", NAMES, 0),
        GROUP = Def::pick("group", "Who sings", GROUPS, 4),
        SINGERS = Def::whole("singers", "Singers", 2.0, 60.0, 32.0),
        DIVISI = Def::switch("divisi", "Chords are divided", true),
        SHIFT = Def::semi("shift", "Size of mouth", -12.0, 12.0, 0.0),
        SOURCE = Def::pick("source", "Made of", SOURCES, 0),
        BREATH = Def::pct("breath", "Breath", 0.15),
        TENSE = Def::both("tense", "Tension", 0.0),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        RING = Def::num("ring", "Ring", 0.0, 2.0, 1.0, Unit::Percent),
        EVEN = Def::pct("even", "Even vowels", 0.7)
    }
    "Vowel" {
        TONGUE = Def::pct("tongue", "Tongue", 0.30),
        JAW = Def::pct("jaw", "Jaw", 0.95),
        LIPS = Def::pct("lips", "Round lips", 0.0),
        MOUTH = Def::pct("mouth", "Mouth open", 1.0),
        OPENS = Def::pct("opens", "Louder opens", 0.3),
        WANDER = Def::pct("wander", "Vowels wander", 0.0)
    }
    "Words" {
        STEP = Def::pick("step", "Next syllable", STEPS, 1),
        AGAIN = Def::secs("again", "Start over", 0.0, 10.0, 2.0),
        SPEAK = Def::num("speak", "Consonants", 0.0, 2.0, 1.0, Unit::Percent),
        HASTE = Def::num("haste", "Speed", 0.4, 2.5, 1.0, Unit::Percent)
    }
    "Singing" {
        MANNER = Def::pick("manner", "Manner", MANNERS, 0),
        ATTACK = Def::pct("attack", "Attack", 0.25),
        RELEASE = Def::pct("release", "Release", 0.35),
        SHORT = Def::secs("short", "Short notes", 0.05, 0.8, 0.18),
        SCOOP = Def::pct("scoop", "Starts below", 0.15),
        GLIDE = Def::pct("glide", "Slides", 0.25),
        GLIDE_TOUCH = Def::switch("glide_touch", "Softer slides longer", true),
        VIBRATO = Def::num("vibrato", "Vibrato", 0.0, 2.5, 0.5, Unit::Percent),
        VIB_RATE = Def::num("vib_rate", "Vibrato speed", 0.5, 1.6, 1.0, Unit::Percent),
        VIB_DELAY = Def::secs("vib_delay", "Starts after", 0.0, 2.0, 0.35),
        WILD = Def::num("wild", "Human", 0.0, 2.0, 1.0, Unit::Percent),
        RASP = Def::pct("rasp", "Rasp", 0.0)
    }
    "Throat" {
        THROAT = Def::pct("throat", "False folds", 0.0),
        OVER = Def::pct("over", "Overtone", 0.0),
        OVER_N = Def::whole("over_n", "Which overtone", 4.0, 16.0, 8.0),
        OVER_BY = Def::pick("over_by", "Overtone by", &["Knob", "Wheel", "Keys above"], 0),
        LOW_ALSO = Def::pct("low_also", "Octave below", 0.0),
        HIGH_ALSO = Def::pct("high_also", "Octave above", 0.0)
    }
    "Expression" {
        FROM_ = Def::pick("from", "Loudness from", FROM, 0),
        DYNAMICS = Def::pct("dynamics", "Loudness", 0.5),
        RANGE = Def::num("range", "Range", 6.0, 40.0, 24.0, Unit::Db),
        FEELING = Def::pct("feeling", "Feeling", 0.6),
        WHEEL = Def::pct("wheel", "Wheel adds vibrato", 0.4),
        VOICES_ = Def::pick("voices", "Playing", VOICES, 0),
        SWITCH = Def::pick("switch", "Key switches", SWITCHES, 0),
        PEDAL = Def::pick("pedal", "Sustain pedal", PEDALS, 0),
        LEVEL = Def::db("level", "Level", -18.0, 12.0, 0.0)
    }
    "Church" {
        TIMING = Def::pct("timing", "Not together", 0.35),
        TUNE = Def::pct("tune", "Not in tune", 0.35),
        UNLIKE = Def::pct("unlike", "Unlike voices", 0.5),
        WIDE = Def::pct("wide", "Width", 0.8),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        ROOM = Def::pct("room", "Room", 0.35),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.7)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Choirwright",
    id: "choirwright",
    tagline: "A choir that sings what you type",
    size: (1180.0, 680.0),
    theme: Theme::new(0x17151d, 0x221f2b, 0xefe6d2, 0xe9b44c)
        .second(0x4f8fd0)
        .glass(0x0c0b12)
        .dim(0x9d93a4)
        .line(0x3a3446)
        .knob(Knob::Metal, 0x6d6677)
        .faces(Face::Light, Face::Serif)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Choir::new(rate)),
    face: face::draw,
    swell: false,
    ..Spec::BASE
};

pub const POOL: usize = 64;
pub const LIGHTS: usize = 32;

struct Choir {
    rate: f32,
    singers: Vec<Singer>,
    lanes: Vec<Lane>,
    waves: Arc<Vec<f32>>,
    work: Box<Work>,
    notes: Notes,
    hands: Hands,
    mood: Mood,
    space: Space,
    rng: Rng,
    words: [f32; TABLE],
    /// The syllable that comes next, and the one that is sung.
    next: usize,
    now: usize,
    said: Syllable,
    /// Chosen with the key switches: a vowel (tongue, jaw, mouth), a manner, and no words.
    vowel: Option<(f32, f32, f32)>,
    manner: Option<usize>,
    mute: bool,
    seen: [f32; 5],
    layout: [f32; 2],
    silence: f32,
    overtone: Option<f32>,
    phrase: f32,
    gasp: (f32, f32),
    lung: [Svf; 2],
}

impl Choir {
    fn new(rate: f32) -> Self {
        let mut words = [0.0; TABLE];
        words.copy_from_slice(&speech::read(sounds::TEXT));
        Self {
            rate,
            singers: (0..POOL).map(|k| Singer::new(k as u32 + 1)).collect(),
            lanes: vec![Lane::default(); POOL / WIDE],
            waves: tract::waves(),
            work: Box::default(),
            notes: Notes::default(),
            hands: Hands::default(),
            mood: Mood::default(),
            space: Space::new(rate),
            rng: Rng::new(5),
            words,
            next: 0,
            now: 0,
            said: [0; 8],
            vowel: None,
            manner: None,
            mute: false,
            seen: [f32::NAN; 5],
            layout: [f32::NAN; 2],
            silence: 9.0,
            overtone: None,
            phrase: 0.0,
            gasp: (0.0, 0.0),
            lung: [Svf::default(); 2],
        }
    }

    fn style(&self, v: &Values) -> Style {
        let by = v.pick(P::OVER_BY);
        let wheel = if v.pick(P::FROM_) == 2 || by == 1 { 0.0 } else { self.hands.wheel };
        let (x, y, mouth) = self.vowel.unwrap_or((v[P::TONGUE], v[P::JAW], v[P::MOUTH]));
        let alone = matches!(v.pick(P::GROUP), 0 | 7);
        Style {
            x,
            y,
            mouth,
            round: v[P::LIPS],
            opens: v[P::OPENS],
            wander: v[P::WANDER],
            breath: v[P::BREATH],
            tense: v[P::TENSE],
            bright: v[P::BRIGHT],
            ring: v[P::RING] * if alone { 1.0 } else { 0.5 },
            rasp: v[P::RASP],
            throat: v[P::THROAT],
            over: v[P::OVER],
            over_n: match by {
                // Until the wheel moves for the first time, the knob counts.
                1 if self.hands.used[0] => 4.0 + 12.0 * self.hands.wheel,
                2 => self.overtone.unwrap_or(v[P::OVER_N]),
                _ => v[P::OVER_N],
            },
            source: v.pick(P::SOURCE),
            vib_rate: v[P::VIB_RATE] * (0.97 + 0.06 * self.mood.heat),
            vib_depth: v[P::VIBRATO] + 1.5 * wheel * v[P::WHEEL],
            vib_delay: v[P::VIB_DELAY],
            wild: v[P::WILD],
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            short: v[P::SHORT],
            scoop: v[P::SCOOP],
            speak: v[P::SPEAK],
            haste: v[P::HASTE],
            range: v[P::RANGE],
            scatter: if alone { 0.5 } else { 26.0 * v[P::TUNE] * v[P::TUNE] + 0.5 },
            unlike: if alone { 0.0 } else { v[P::UNLIKE] * 1.4 },
            manner: self.manner.unwrap_or(v.pick(P::MANNER)),
            even: v[P::EVEN],
            big: (-v[P::SHIFT] / 12.0).exp2().recip(),
        }
    }

    fn manner_of(&self, v: &Values) -> Manner {
        let manner = self.manner.unwrap_or(v.pick(P::MANNER));
        Manner {
            voices: v.pick(P::VOICES_),
            sustain: self.hands.sustain,
            joins: v.pick(P::PEDAL) == 1,
            since: self.mood.since_on,
            leads: manner != 1,
        }
    }

    fn layout(v: &Values) -> ([Part; MOST_PARTS], usize) {
        parts(v.pick(P::GROUP), v.pick(P::KIND))
    }

    fn start_level(v: &Values, vel: f32) -> f32 {
        (v[P::DYNAMICS] + (vel - 0.6) * 0.95).clamp(0.02, 1.0)
    }

    /// The syllable for a new note. Notes that begin together sing the same one.
    fn syllable(&mut self, v: &Values, chord: bool, slurred: bool, rest: f32) -> Option<Syllable> {
        let count = (self.words[0] as usize).min(speech::SYLLABLES);
        let step = v.pick(P::STEP);
        if step == 0 || count == 0 || self.mute {
            return None;
        }
        if chord {
            return Some(self.said);
        }
        if v[P::AGAIN] > 0.0 && rest > v[P::AGAIN] {
            self.next = 0;
        }
        match step {
            2 if slurred => return None,
            3 => self.next = 0,
            _ => {}
        }
        self.now = self.next % count;
        self.next = (self.now + 1) % count;
        self.said = take(&self.words, self.now);
        Some(self.said)
    }

    fn obey(&mut self, orders: &Orders, v: &Values) {
        for o in orders.iter() {
            match o {
                Order::Begin(i) => self.begin(i, v),
                Order::Lead(i, old) => self.lead(i, old, v),
                Order::Finish(i) => self.finish(i, v),
            }
        }
    }

    /// Somebody who is silent, or can be spared: first those who fade away, then one from the note
    /// with the most singers.
    fn free_singer(&self) -> usize {
        if let Some(q) = self.singers.iter().position(|s| !s.busy) {
            return q;
        }
        if let Some(q) =
            (0..POOL).filter(|q| self.singers[*q].is_free()).min_by(|a, b| self.singers[*a].level.total_cmp(&self.singers[*b].level))
        {
            return q;
        }
        let mut many = [0u8; NOTES + 1];
        for s in &self.singers {
            many[s.note.min(NOTES)] += 1;
        }
        let most = (0..NOTES).max_by_key(|i| many[*i]).unwrap_or(0);
        self.singers.iter().rposition(|s| s.note == most).unwrap_or(0)
    }

    fn begin(&mut self, i: usize, v: &Values) {
        let st = self.style(v);
        let (all, n) = Self::layout(v);
        let (key, vel) = (self.notes.all[i].key, self.notes.all[i].vel);
        let group = v.pick(P::GROUP);
        let chord = self.mood.since_on < 0.045;
        let words = self.syllable(v, chord, false, self.mood.since_off.min(self.mood.since_on));
        self.mood.note(key as f32, vel);
        for s in &mut self.singers {
            if s.busy && s.note == i {
                s.note = NOTES;
            }
        }
        let suits = |p: &Part| (p.keys.0..=p.keys.1).contains(&key);
        let mut chosen = [false; MOST_PARTS];
        if group == 7 {
            let free = |j: usize| !self.singers.iter().any(|q| q.busy && q.down && q.part == j);
            let middle = |j: usize| (key as f32 - [71.0, 64.0, 57.0, 48.0, 60.0][j]).abs();
            let best = (0..n)
                .filter(|j| suits(&all[*j]))
                .min_by(|a, b| (!free(*a), middle(*a)).partial_cmp(&(!free(*b), middle(*b))).unwrap_or(std::cmp::Ordering::Equal));
            chosen[best.unwrap_or(0)] = true;
        } else {
            for j in 0..n {
                chosen[j] = suits(&all[j]);
            }
            if !chosen.iter().any(|c| *c) {
                chosen[0] = true;
            }
        }
        let others = self.notes.all.iter().enumerate().filter(|(j, n)| *j != i && n.on && n.down).count();
        let alone = matches!(group, 0 | 7);
        let shares: f32 = (0..n).filter(|j| chosen[*j]).map(|j| all[j].share).sum();
        let crowd = if alone { 1.0 } else { v[P::SINGERS] };
        let crowd = if v.on(P::DIVISI) && !alone { (crowd / (1 + others) as f32).max(2.0) } else { crowd };
        let (low, high) = (v[P::LOW_ALSO], v[P::HIGH_ALSO]);
        let mut total = 0;
        for j in (0..n).filter(|j| chosen[*j]) {
            let many = (crowd * all[j].share / shares.max(0.01)).round().max(1.0) as usize;
            // One singer can take the octaves along only with helpers.
            let extra = if alone { (low > 0.02) as usize + (high > 0.02) as usize } else { 0 };
            for m in 0..many + extra {
                let q = self.free_singer();
                let (lane, slot) = lane_of(q);
                let s = &mut self.singers[q];
                if !s.busy {
                    self.lanes[lane].forget(slot);
                    s.silence();
                }
                s.note = i;
                s.part = j;
                let turn = (m as f32 * 0.618_034 + 0.31).fract();
                s.apart = if alone {
                    if m < many {
                        0.0
                    } else if m == many && low > 0.02 {
                        -12.0
                    } else {
                        12.0
                    }
                } else if turn < 0.5 * low {
                    -12.0
                } else if turn > 1.0 - 0.5 * high {
                    12.0
                } else {
                    0.0
                };
                s.share = if alone && m >= many { if s.apart < 0.0 { low } else { high } } else { 1.0 };
                let spread = if many > 1 { (if n == 1 { 0.95 } else { 0.38 }) * ((m as f32 + 0.5) / many as f32 * 2.0 - 1.0) } else { 0.0 };
                s.at = place(((all[j].seat.0 + spread) * v[P::WIDE]).clamp(-1.0, 1.0), all[j].seat.1 * 0.4 * (group > 1) as u8 as f32);
                let late = if alone { 0.0 } else { (0.5 + 0.5 * s.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.16 };
                s.plan(Act::Start { key: key as f32, words }, late, &st);
                total += 1;
            }
        }
        let from = Self::start_level(v, vel);
        let note = &mut self.notes.all[i];
        note.from = from;
        note.heat = self.mood.heat;
        note.players = total.min(255) as u8;
        note.gain = 1.0 / (total.max(1) as f32).sqrt() * (1.0 + 0.05 * (total.max(1) as f32).log2());
        self.silence = 0.0;
        self.gasp.0 = 0.0;
    }

    fn lead(&mut self, i: usize, old: u8, v: &Values) {
        let st = self.style(v);
        let (_, _) = Self::layout(v);
        let n = self.notes.all[i];
        let words = self.syllable(v, false, true, 0.0);
        self.mood.note(n.key as f32, n.vel);
        let start = Self::start_level(v, n.vel);
        let note = &mut self.notes.all[i];
        note.heat = self.mood.heat;
        note.from = mix(note.from, start, 0.6);
        note.t = note.t.min(0.35);
        let time = slide_time(v[P::GLIDE], v.on(P::GLIDE_TOUCH), n.vel, n.key as f32 - old as f32).max(0.030);
        for s in &mut self.singers {
            if s.busy && s.note == i {
                let late =
                    if n.players > 1 { (0.5 + 0.5 * s.rng.bell()).clamp(0.0, 1.0) * v[P::TIMING] * v[P::TIMING] * 0.11 } else { 0.0 };
                let time = time * (1.0 + 0.2 * s.rng.bell());
                s.plan(Act::Slide { key: n.key as f32, time, words }, late, &st);
            }
        }
        self.silence = 0.0;
    }

    fn finish(&mut self, i: usize, v: &Values) {
        let st = self.style(v);
        let (_, _) = Self::layout(v);
        for s in &mut self.singers {
            if s.busy && s.down && s.note == i {
                let late = if self.notes.all[i].players > 1 { s.rng.unit() * v[P::TIMING] * 0.06 } else { 0.0 };
                s.plan(Act::Stop, late, &st);
            }
        }
        if self.notes.sounding() == 0 && self.phrase > 1.2 {
            self.gasp = (0.25, (self.phrase / 6.0).min(1.0));
            self.phrase = 0.0;
        }
    }

    fn switch_key(&mut self, key: u8, v: &Values) -> bool {
        let Some(base) = switch_base(v.pick(P::SWITCH)) else { return false };
        if !(base..base + 12).contains(&key) {
            return false;
        }
        let manner = |now: Option<usize>, to: usize| if now == Some(to) { None } else { Some(to) };
        match key - base {
            // a, e, i, o, u, and a closed mouth.
            k @ 0..=5 => {
                self.vowel = Some(
                    [(0.30, 1.0, 1.0), (0.95, 0.36, 1.0), (1.0, 0.0, 1.0), (0.08, 0.38, 1.0), (0.0, 0.10, 1.0), (0.2, 0.3, 0.0)]
                        [k as usize],
                );
                self.mute = true;
            }
            // Back to the pad and the words.
            6 => {
                self.vowel = None;
                self.mute = false;
            }
            7 => self.next = 0,
            // The same syllable once more.
            8 => self.next = self.now,
            9 => self.manner = manner(self.manner, 1),
            10 => self.manner = manner(self.manner, 2),
            _ => self.manner = manner(self.manner, 3),
        }
        true
    }

    /// In throat singing the right hand can choose the overtone that whistles.
    fn overtone_key(&mut self, key: u8, v: &Values) -> bool {
        if v.pick(P::OVER_BY) != 2 || v[P::OVER] < 0.05 {
            return false;
        }
        let Some(low) = self.notes.all.iter().filter(|n| n.on && n.down).map(|n| n.key).min() else { return false };
        let up = key as f32 - low as f32;
        if up < 22.0 {
            return false;
        }
        self.overtone = Some((up / 12.0).exp2().round().clamp(4.0, 16.0));
        true
    }
}

/// The room everybody plays in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.3 + 1.1 * size,
        decay: 0.6 + 4.2 * size * size,
        predelay: 0.006 + 0.026 * size,
        damp: 5200.0,
        low: 130.0,
        diffusion: 0.9,
        motion: 0.15,
        early: 0.4,
        width: 1.0,
        freeze: false,
    }
}

impl Engine for Choir {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        let sustained = self.hands.sustain;
        self.hands.event(&e);
        match e {
            Event::On { key, ch, vel } => {
                if self.switch_key(key, v) || self.overtone_key(key, v) {
                    return;
                }
                ctx.shared.copy("words", &mut self.words);
                let m = self.manner_of(v);
                let orders = self.notes.on(key, ch, vel.clamp(0.01, 1.0), &m);
                self.obey(&orders, v);
            }
            Event::Off { key, .. } => {
                self.mood.end();
                let m = self.manner_of(v);
                let orders = self.notes.off(key, &m);
                self.obey(&orders, v);
            }
            Event::Cc { cc: 64, .. } if sustained && !self.hands.sustain => {
                let orders = self.notes.release();
                self.obey(&orders, v);
            }
            Event::Panic => {
                self.singers.iter_mut().for_each(Singer::silence);
                self.lanes.iter_mut().for_each(Lane::clear);
                self.notes.clear();
                self.space.clear();
                self.hands.sustain = false;
                self.gasp.0 = 0.0;
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_lines)]
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let dt = n as f32 / self.rate;
        let knobs = [v[P::TONGUE], v[P::JAW], v[P::MOUTH], v[P::MANNER], v[P::STEP]];
        for k in 0..5 {
            if knobs[k] != self.seen[k] {
                // The first look at the knobs is not a change.
                if !self.seen[k].is_nan() {
                    match k {
                        0..=2 => self.vowel = None,
                        3 => self.manner = None,
                        _ => self.mute = false,
                    }
                }
                self.seen[k] = knobs[k];
            }
        }
        let layout = [v[P::GROUP], v[P::KIND]];
        if layout != self.layout {
            if !self.layout[0].is_nan() {
                self.singers.iter_mut().for_each(Singer::silence);
                self.lanes.iter_mut().for_each(Lane::clear);
                self.notes.clear();
            }
            self.layout = layout;
        }
        self.mood.pass(dt);
        ctx.probe(4, self.now as f32);
        ctx.probe(9, self.manner.unwrap_or(v.pick(P::MANNER)) as f32);
        if self.silence > 3.5 {
            // The next note finds its room ready.
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            ctx.probe(2, 0.0);
            return;
        }
        let st = self.style(v);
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
                e = (e + v[P::DYNAMICS] - 0.5).clamp(0.0, 1.0);
            }
            levels[i] = ((e + breath).clamp(0.0, 1.0), note.gain);
        }
        let (all, _) = Self::layout(v);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let mut alive = [false; NOTES];
        let mut busy = false;
        let mut lead = (0.0, None);
        for (j, lane) in self.lanes.iter_mut().enumerate() {
            let eight = &mut self.singers[j * WIDE..(j + 1) * WIDE];
            if !eight.iter().any(|s| s.busy) {
                for s in 0..WIDE {
                    ctx.probe(LIGHTS + j * WIDE + s, 0.0);
                }
                continue;
            }
            busy = true;
            let w = &mut *self.work;
            w.hisses = false;
            let mut over = [false; WIDE];
            for (s, p) in eight.iter_mut().enumerate() {
                if !p.busy {
                    w.rest(s);
                    continue;
                }
                let (e, gain) = levels.get(p.note).copied().unwrap_or((0.3, 0.2));
                if let Some(a) = alive.get_mut(p.note) {
                    *a = true;
                }
                let bend = self.hands.bend_of(self.notes.all.get(p.note).map_or(0, |n| n.ch));
                let tuning = &ctx.tuning;
                let kind = &KINDS[all[p.part.min(MOST_PARTS - 1)].kind];
                over[s] = !p.sing(w, s, n, e, gain * p.share, bend, kind, &st, |note| tuning.at(note), self.rate);
            }
            breathe(eight, w, n, &st, &self.waves);
            w.tune(self.rate);
            let top = lane.run(w, &mut l[..n], &mut r[..n]);
            for (s, p) in eight.iter_mut().enumerate() {
                if !p.busy {
                    ctx.probe(LIGHTS + j * WIDE + s, 0.0);
                    continue;
                }
                p.level = p.level * 0.9 + 0.1 * top[s] * (w.gain[0][s] + w.gain[1][s]);
                ctx.probe(LIGHTS + j * WIDE + s, p.loudness() + 0.001 + 2.0 * p.part as f32);
                if p.level > lead.0 {
                    lead = (p.level, Some(j * WIDE + s));
                }
                if over[s] {
                    p.silence();
                    lane.forget(s);
                }
            }
        }
        for (note, alive) in self.notes.all.iter_mut().zip(alive) {
            if note.on && !alive && note.t > 0.35 {
                note.on = false;
            }
        }
        if self.notes.sounding() > 0 {
            self.phrase += dt;
        }
        if let Some(q) = lead.1 {
            let s = &self.singers[q];
            ctx.probe(2, s.level);
            ctx.probe(3, levels.get(s.note).map_or(0.0, |x| x.0));
            ctx.probe(5, s.slide.now());
            ctx.probe(6, s.shown.0);
            ctx.probe(7, s.shown.1);
        } else {
            ctx.probe(2, 0.0);
        }
        // Everybody breathes in after a phrase.
        if self.gasp.0 > 0.0 {
            self.gasp.0 -= dt;
            let t = 1.0 - self.gasp.0 / 0.25;
            let g = self.gasp.1
                * 0.010
                * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin().powi(2)
                * (0.4 + v[P::BREATH])
                * (1.0 - v[P::DISTANCE]);
            let tunes = [Tune::q(900.0, 1.2, self.rate), Tune::q(2300.0 + 900.0 * t, 1.4, self.rate)];
            for i in 0..n {
                let (a, b) = (self.rng.both(), self.rng.both());
                let x = self.lung[0].tick(a, &tunes[0]).band + 0.7 * self.lung[1].tick(b, &tunes[1]).band;
                l[i] += x * g;
                r[i] += x * g;
            }
            busy = true;
        }

        let far = v[P::DISTANCE];
        let out = db(v[P::LEVEL]);
        let dry = 1.1 / (1.0 + 0.9 * far) * out;
        let (room, size) = (v[P::ROOM], v[P::ROOM_SIZE]);
        if room > 0.0 {
            let (mut a, mut b) = (l, r);
            self.space.process(&mut a[..n], &mut b[..n], &hall(v));
            let wet = room * (0.5 + 0.9 * far) * out;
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
        self.silence = if busy { 0.0 } else { self.silence + dt / (1.0 + 2.5 * size * room.min(1.0)) };
        io.l.copy_from_slice(&l[..n]);
        io.r.copy_from_slice(&r[..n]);
    }
}

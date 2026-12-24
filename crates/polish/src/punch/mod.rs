//! Punchwright: shapes how hits begin and how they ring, band by band. It measures by how many
//! dB a sound jumps and falls, not how loud it is, so that quiet hits are shaped like loud ones.
//! Clicks of single frequencies, a gate for bleed, drums of its own and a clipper come after it.

mod clicks;
mod face;
mod hits;
mod shape;
mod sounds;

use crate::bank::Bank;
use crate::crest::Crest;
use crate::parts;
use crate::spectral::{Frame, Shaper, Way, size_for};
use clicks::Clicks;
use hits::Drum;
use shape::{Follow, Times};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Shared, Spec, Values, params};
use wright_dsp::clip::KneeClip;
use wright_dsp::delay::Line;
use wright_dsp::oversample::Oversampler;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, glide, mix, span, to_db};

pub const HITS: &[&str] = &["None", "Kick", "Snare", "Clap", "Tom", "Rim", "Hat", "Click", "Sub"];
pub const LISTEN_TO: &[&str] = &["Result", "Difference", "Key", "Band 1", "Band 2", "Band 3", "Band 4"];

params! { P {
    "Bands" {
        BANDS_USED = Def::pick("bands", "Bands", &["1", "2", "3", "4"], 2),
        X1 = Def::hz("x1", "First edge", 60.0, 1000.0, 150.0),
        X2 = Def::hz("x2", "Second edge", 200.0, 6000.0, 1800.0),
        X3 = Def::hz("x3", "Third edge", 1000.0, 16_000.0, 6500.0),
        A1 = Def::db("a1", "Attack 1", -24.0, 24.0, 0.0),
        S1 = Def::db("s1", "Sustain 1", -24.0, 24.0, 0.0),
        G1 = Def::db("g1", "Level 1", -18.0, 12.0, 0.0),
        A2 = Def::db("a2", "Attack 2", -24.0, 24.0, 0.0),
        S2 = Def::db("s2", "Sustain 2", -24.0, 24.0, 0.0),
        G2 = Def::db("g2", "Level 2", -18.0, 12.0, 0.0),
        A3 = Def::db("a3", "Attack 3", -24.0, 24.0, 0.0),
        S3 = Def::db("s3", "Sustain 3", -24.0, 24.0, 0.0),
        G3 = Def::db("g3", "Level 3", -18.0, 12.0, 0.0),
        A4 = Def::db("a4", "Attack 4", -24.0, 24.0, 0.0),
        S4 = Def::db("s4", "Sustain 4", -24.0, 24.0, 0.0),
        G4 = Def::db("g4", "Level 4", -18.0, 12.0, 0.0)
    }
    "Shape" {
        ATTACK = Def::db("attack", "Attack", -24.0, 24.0, 6.0),
        SUSTAIN = Def::db("sustain", "Sustain", -24.0, 24.0, 0.0),
        LENGTH = Def::secs("length", "Attack length", 0.001, 0.1, 0.012),
        TAIL = Def::secs("tail", "Sustain length", 0.03, 1.5, 0.25),
        FIND = Def::pct("find", "Finds", 0.5),
        LINK = Def::pct("link", "Link", 1.0),
        AHEAD = Def::secs("ahead", "Look ahead", 0.0, 0.0025, 0.001)
    }
    "Clicks" {
        CLICK = Def::db("click", "Clicks", -24.0, 24.0, 0.0),
        CLICK_FIND = Def::pct("click_find", "Finds", 0.5),
        CLICK_FINE = Def::pct("click_fine", "Fine", 0.5),
        CLICK_DECAY = Def::secs("click_decay", "Decay", 0.001, 0.3, 0.015),
        CLICK_LOW = Def::hz("click_low", "From", 40.0, 16_000.0, 300.0),
        CLICK_HIGH = Def::hz("click_high", "To", 200.0, 20_000.0, 20_000.0)
    }
    "Gate" {
        GATE = Def::switch("gate", "Gate", false),
        GATE_LEVEL = Def::db("gate_level", "Opens at", -70.0, 0.0, -30.0),
        GATE_RANGE = Def::db("gate_range", "Closes by", 0.0, 80.0, 24.0),
        GATE_ATTACK = Def::secs("gate_attack", "Attack", 0.0001, 0.05, 0.0005),
        GATE_HOLD = Def::secs("gate_hold", "Hold", 0.0, 0.5, 0.06),
        GATE_RELEASE = Def::secs("gate_release", "Release", 0.005, 1.5, 0.12),
        KEY_LOW = Def::hz("key_low", "Hears from", 20.0, 8000.0, 20.0),
        KEY_HIGH = Def::hz("key_high", "Hears up to", 60.0, 20_000.0, 20_000.0),
        SIDE = Def::switch("side", "Side input is the key", false)
    }
    "Trigger" {
        TRIG_LEVEL = Def::db("trig_level", "Hits above", -60.0, 0.0, -26.0),
        TRIG_REST = Def::secs("trig_rest", "Waits", 0.01, 0.5, 0.06),
        TRIG_SPREAD = Def::pct("trig_spread", "Feels level", 0.7),
        NOTES = Def::switch("notes", "Sends notes", false),
        NOTE = Def::whole("note", "Note", 0.0, 127.0, 36.0),
        HIT = Def::pick("hit", "Own drum", HITS, 0),
        HIT_LEVEL = Def::db("hit_level", "Drum level", -36.0, 12.0, -6.0),
        LAYER = Def::pick("layer", "Second drum", HITS, 0),
        LAYER_LEVEL = Def::db("layer_level", "Second level", -36.0, 12.0, -10.0),
        HIT_PITCH = Def::semi("hit_pitch", "Pitch", -24.0, 24.0, 0.0),
        HIT_DECAY = Def::pct("hit_decay", "Length", 0.5),
        HIT_TONE = Def::pct("hit_tone", "Brightness", 0.5),
        HIT_VARY = Def::pct("hit_vary", "Alive", 0.3),
        KEEP = Def::pct("keep", "Original", 1.0)
    }
    "Clipper" {
        CLIP = Def::switch("clip", "Clipper", false),
        DRIVE = Def::db("drive", "Drive", 0.0, 24.0, 3.0),
        CEILING = Def::db("ceiling", "Ceiling", -24.0, 0.0, -1.0),
        SOFT = Def::pct("soft", "Soft", 0.3)
    }
    "Output" {
        PLACE = Def::pick("place", "Works on", &["Left and right", "Only the middle", "Only the sides"], 0),
        LISTEN = Def::pick("listen", "Listen to", LISTEN_TO, 0),
        VIEW = Def::pick("view", "Shows", &["Running", "Hit by hit"], 0).personal(),
        TRIM = Def::db("trim", "Trim", -18.0, 12.0, 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
} }

pub const BANDS: usize = 4;

/// Attack, sustain and level of a band.
pub fn of_band(b: usize) -> [usize; 3] {
    let first = P::A1 as usize + 3 * b;
    [first, first + 1, first + 2]
}

/// Columns of the picture: before, after, and where the hits were.
pub const COLUMNS: usize = 420;
pub const AT_BEFORE: usize = 0;
pub const AT_AFTER: usize = COLUMNS;
pub const AT_HIT: usize = 2 * COLUMNS;
pub const AT_NEXT: usize = 3 * COLUMNS;
/// Gain of the four bands, clicks, gate, clipper, side input, number of hits, level of the key.
pub const AT_NOW: usize = AT_NEXT + 1;

pub const SPEC: Spec = Spec {
    name: "Punchwright",
    id: "punchwright",
    tagline: "Shapes the beginning and the tail of every hit",
    family: Family::Effect,
    side: true,
    sends: true,
    size: (1060.0, 620.0),
    // The yellow is painted by the face: fields and lists take their colour from the back.
    theme: Theme::new(0x3a382f, 0x141414, 0xf7f3e6, 0xffd400)
        .second(0xffffff)
        .dim(0x9b9680)
        .line(0x3a382f)
        .glass(0x141414)
        .knob(Knob::Studio, 0x1c1c1c)
        .faces(Face::Sans, Face::Poster)
        .round(2.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Punch::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Window for the clicks at 48 kHz.
const WINDOW: usize = 512;
/// Longest look-ahead at 48 kHz, in samples.
const FARTHEST: usize = 128;

struct Punch {
    rate: f32,
    shaper: Shaper,
    clicks: Clicks,
    bank: Bank,
    late: [[Line; 2]; BANDS],
    gains: [[Line; 2]; BANDS],
    follow: [[Follow; 2]; BANDS],
    most: usize,
    key_filter: [[Svf; 2]; 2],
    key: Key,
    gate_wait: Line,
    gate: f32,
    hold: f32,
    open: bool,
    drum: Drum,
    clip: [Oversampler; 2],
    knees: [KneeClip; 2],
    /// Holds the ceiling after the clipper.
    crest: Crest,
    tame: f32,
    shaved: f32,
    /// The untouched sound, and what goes past the clipper.
    dry: [Line; 2],
    past: [Line; 2],
    keys_heard: Line,
    column: usize,
    row: [f32; 3],
    shown: usize,
    count: f32,
    off: Option<(usize, u8)>,
}

/// Finds the hits.
struct Key {
    level: f32,
    slow: f32,
    armed: bool,
    rest: usize,
    /// Samples since the start of a hit that is still being measured.
    rising: Option<usize>,
    top: f32,
    /// Hits on their way: samples to go and strength.
    waiting: [(usize, f32); 8],
}

impl Key {
    /// Returns true in the moment a hit starts.
    fn tick(&mut self, x: f32, rate: f32, line: f32, wait: f32, measure: usize, delay: usize, spread: f32) -> bool {
        let x = x.abs();
        self.level = if x > self.level { x } else { self.level * (1.0 - 1.0 / (0.02 * rate)) };
        let now = to_db(self.level.max(1e-6));
        self.slow = if now > self.slow {
            let from = self.slow.max(now - 24.0);
            from + (now - from) * (1.0 / (0.008 * rate))
        } else {
            now
        };
        let jump = now - self.slow;
        self.rest = self.rest.saturating_sub(1);
        if jump < 3.0 {
            self.armed = true;
        }
        let mut start = false;
        if self.armed && jump > 8.0 && now > line && self.rest == 0 && self.rising.is_none() {
            self.armed = false;
            self.rest = (wait * rate) as usize;
            self.rising = Some(0);
            self.top = 0.0;
            start = true;
        }
        if let Some(n) = self.rising {
            self.top = self.top.max(x);
            self.rising = Some(n + 1);
            if n >= measure {
                self.rising = None;
                let strength = mix(1.0, ((to_db(self.top.max(1e-6)) + 40.0) / 40.0).clamp(0.03, 1.0), spread);
                if let Some(free) = self.waiting.iter_mut().find(|w| w.1 == 0.0) {
                    *free = (delay.saturating_sub(measure), strength);
                }
            }
        }
        start
    }

    /// The strength of a hit that sounds now.
    fn due(&mut self) -> Option<f32> {
        let mut out = None;
        for w in &mut self.waiting {
            if w.1 > 0.0 {
                if w.0 == 0 {
                    out = Some(w.1);
                    w.1 = 0.0;
                } else {
                    w.0 -= 1;
                }
            }
        }
        out
    }
}

impl Punch {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let way = Way::read(shared, Way::Linear);
        let shaper = Shaper::new(rate, WINDOW, way);
        // The sharp filters of the bands need as long as the clicks; the natural way does without.
        let bank = Bank::new(rate, way != Way::Linear);
        let most = if way == Way::Live { 0 } else { size_for(rate, FARTHEST) };
        let whole = shaper.latency() + bank.latency() + most;
        let clip = std::array::from_fn(|_| Oversampler::new(rate as f64, SLICE));
        let extra = clip.first().map_or(0, Oversampler::latency);
        let line = |n: usize| Line::new(n + 4);
        Self {
            rate,
            clicks: Clicks::new(shaper.size, rate),
            bank,
            late: std::array::from_fn(|_| [line(most), line(most)]),
            gains: std::array::from_fn(|_| [line(most), line(most)]),
            follow: Default::default(),
            most,
            key_filter: Default::default(),
            key: Key { level: 0.0, slow: -120.0, armed: true, rest: 0, rising: None, top: 0.0, waiting: [(0, 0.0); 8] },
            gate_wait: line(whole),
            gate: 0.0,
            hold: 0.0,
            open: false,
            drum: Drum::new(rate),
            clip,
            knees: Default::default(),
            crest: Crest::default(),
            tame: 1.0,
            shaved: 0.0,
            dry: [line(whole + extra), line(whole + extra)],
            past: [line(extra), line(extra)],
            keys_heard: line(whole + extra),
            column: 0,
            row: [0.0; 3],
            shown: 0,
            count: 0.0,
            off: None,
            shaper,
        }
    }

    /// Delay before the clipper.
    fn whole(&self) -> usize {
        self.shaper.latency() + self.bank.latency() + self.most
    }
}

impl Engine for Punch {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let cuts = v.pick(P::BANDS_USED).min(BANDS - 1);
        let x2 = v[P::X2].max(v[P::X1] * 1.2);
        let edges = [v[P::X1], x2, v[P::X3].max(x2 * 1.2)];
        self.bank.tune(&edges[..cuts]);
        let place = v.pick(P::PLACE);
        let whole = self.whole();
        let extra = self.clip[0].latency();
        let ahead = (v[P::AHEAD] * rate).min(self.most as f32) as usize;
        let times: [Times; BANDS] =
            std::array::from_fn(|b| Times::new(if b == 0 { 40.0 } else { edges[b - 1] }, v[P::LENGTH], v[P::TAIL], v[P::FIND], rate));
        let want: [[f32; 3]; BANDS] = std::array::from_fn(|b| {
            let [a, s, g] = of_band(b).map(|i| v.nth(P::A1, i - P::A1 as usize));
            [(a + v[P::ATTACK]).clamp(-30.0, 30.0), (s + v[P::SUSTAIN]).clamp(-30.0, 30.0), g]
        });
        let set = clicks::Settings {
            amount: v[P::CLICK],
            find: v[P::CLICK_FIND],
            fine: v[P::CLICK_FINE],
            decay: v[P::CLICK_DECAY],
            low: v[P::CLICK_LOW],
            high: v[P::CLICK_HIGH],
            hop: self.shaper.size / 8,
        };
        let key_tune = [Tune::q(v[P::KEY_LOW], 0.707, rate), Tune::q(v[P::KEY_HIGH].min(rate * 0.45), 0.707, rate)];
        let steer = v.on(P::SIDE) && io.side.is_some();
        let (gate_on, line, range) = (v.on(P::GATE), v[P::GATE_LEVEL], v[P::GATE_RANGE]);
        let (gate_up, gate_down) = (glide(v[P::GATE_ATTACK], rate), glide(v[P::GATE_RELEASE], rate));
        let gate_late = whole.saturating_sub((v[P::GATE_ATTACK] * 3.0 * rate) as usize + ahead);
        let measure = (if whole == 0 { 0.0007 } else { 0.0015 } * rate) as usize;
        let (hit, notes) = (v.pick(P::HIT), v.on(P::NOTES));
        let listen = v.pick(P::LISTEN);
        let frozen = v.pick(P::VIEW) == 1;
        let per_column = rate * if frozen { 0.0007 } else { 0.007 };
        let mut dry = [[0f32; SLICE]; 2];
        let mut keyed = [0f32; SLICE];
        let mut fast = [[0f64; SLICE]; 2];
        let mut own = [[0f32; SLICE]; 2];
        for i in 0..n {
            let x = [io.l[i], io.r[i]];
            // Which hits are there?
            let from = match io.side {
                Some(s) if steer => [s.0[i], s.1[i]],
                _ => x,
            };
            let heard: [f32; 2] = std::array::from_fn(|c| {
                let y = if v[P::KEY_LOW] > 21.0 { self.key_filter[c][0].tick(from[c], &key_tune[0]).high } else { from[c] };
                if v[P::KEY_HIGH] < 19_900.0 { self.key_filter[c][1].tick(y, &key_tune[1]).low } else { y }
            });
            let key = if heard[0].abs() > heard[1].abs() { heard[0] } else { heard[1] };
            let start = self.key.tick(key, rate, v[P::TRIG_LEVEL], v[P::TRIG_REST], measure, whole, v[P::TRIG_SPREAD]);
            if start && frozen {
                self.column = 0;
                self.shown = 0;
            }
            self.keys_heard.push(key);
            keyed[i] = self.keys_heard.at(whole + extra);
            // The gate.
            let level = to_db(self.key.level.max(1e-6));
            if level > line {
                self.open = true;
                self.hold = v[P::GATE_HOLD] * rate;
            } else if level < line - 4.0 {
                self.hold -= 1.0;
                self.open &= self.hold > 0.0;
            }
            let closed = if gate_on && !self.open { range } else { 0.0 };
            self.gate += (closed - self.gate) * if closed < self.gate { gate_up } else { gate_down };
            self.gate_wait.push(self.gate);

            let clicks = &mut self.clicks;
            let hop = set.hop;
            let (wet, _) = self
                .shaper
                .tick([x[0], x[1], 0.0, 0.0], Frame { hop, ms: place > 0, side: false }, |power, gain| clicks.look(power, gain, &set));
            for c in 0..2 {
                self.dry[c].push(x[c]);
                dry[c][i] = self.dry[c].at(whole + extra);
            }
            let wet = if place > 0 { [(wet[0] + wet[1]) * 0.5, (wet[0] - wet[1]) * 0.5] } else { wet };
            let bands = self.bank.tick(wet, cuts);
            let mut y = [0f32; 2];
            for b in 0..=cuts {
                let look = [0, 1].map(|c| {
                    let floor = if b > 0 { 0.1 * self.follow[b - 1][c].peak() } else { 0.0 };
                    self.follow[b][c].look(bands[b][c], floor, &times[b])
                });
                for c in 0..2 {
                    let link = if place == 0 { v[P::LINK] * 0.5 } else { 0.0 };
                    let (a, s) = (mix(look[c].0, look[1 - c].0, link), mix(look[c].1, look[1 - c].1, link));
                    let on = place == 0 || place == c + 1;
                    let gain = if on { self.follow[b][c].gain(a * want[b][0] + s * want[b][1] + want[b][2], a, &times[b]) } else { 0.0 };
                    self.gains[b][c].push(gain);
                    self.late[b][c].push(bands[b][c]);
                    let gain = self.gains[b][c].at(self.most - ahead);
                    let mut part = self.late[b][c].at(self.most);
                    if gain != 0.0 {
                        part *= db(gain);
                    }
                    if listen < 3 || listen - 3 == b {
                        y[c] += part;
                    }
                }
            }
            if place > 0 {
                y = [y[0] + y[1], y[0] - y[1]];
            }
            let shut = self.gate_wait.at(gate_late);
            let gate = if shut > 0.01 { db(-shut) } else { 1.0 };
            let mut hits = 0.0;
            if let Some(vel) = self.key.due() {
                hits = vel;
                self.count = (self.count + 1.0) % 1000.0;
                for (kind, level) in [(hit, v[P::HIT_LEVEL]), (v.pick(P::LAYER), v[P::LAYER_LEVEL])] {
                    if kind > 0 {
                        self.drum.strike(kind, vel, db(level), v[P::HIT_PITCH], v[P::HIT_DECAY], v[P::HIT_TONE], v[P::HIT_VARY]);
                    }
                }
                if notes && ctx.out.len() < 200 {
                    if let Some((_, key)) = self.off.take() {
                        ctx.out.push((ctx.now + i as u32, Event::Off { key, ch: 0, vel: 0.0 }));
                    }
                    let key = v[P::NOTE].round() as u8;
                    ctx.out.push((ctx.now + i as u32, Event::On { key, ch: 0, vel }));
                    self.off = Some(((0.05 * rate) as usize, key));
                }
            }
            if let Some((left, key)) = &mut self.off {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    if ctx.out.len() < 250 {
                        ctx.out.push((ctx.now + i as u32, Event::Off { key: *key, ch: 0, vel: 0.0 }));
                    }
                    self.off = None;
                }
            }
            let drum = self.drum.tick();
            for c in 0..2 {
                own[c][i] = drum[c];
                fast[c][i] = (y[c] * gate * v[P::KEEP] + own[c][i]) as f64;
            }
            self.row[2] = self.row[2].max(hits);
        }

        let clip = v.on(P::CLIP);
        // A knee of exactly nothing divides by nothing in `KneeClip`.
        let (drive, top, knee) = (db(v[P::DRIVE]) as f64, db(v[P::CEILING]) as f64, v[P::SOFT].max(0.005) as f64);
        let mut out = [[0f32; SLICE]; 2];
        for c in 0..2 {
            let mut buf = fast[c];
            for i in 0..n {
                buf[i] *= if clip { drive } else { 1.0 };
                self.past[c].push(buf[i] as f32);
                out[c][i] = self.past[c].at(extra);
            }
            let k = &mut self.knees[c];
            // It runs along when it is off, so that switching it on makes no click.
            self.clip[c].process(&mut buf[..n], |fast| {
                if clip {
                    fast.iter_mut().for_each(|x| *x = k.tick(*x, top, top, knee));
                }
            });
            if clip {
                for i in 0..n {
                    self.shaved = self.shaved.max(out[c][i].abs() - top as f32);
                    out[c][i] = buf[i] as f32;
                }
            }
        }
        if clip {
            // Without the harmonics above 24 kHz the tips stand out a little. Cutting them again
            // would fold tones back, so the level gives way for a moment instead.
            let span = (0.03 * rate) as u32;
            let back = glide(0.1, rate);
            for i in 0..n {
                let over = out[0][i].abs().max(out[1][i].abs()) / top as f32;
                let want = 1.0 / self.crest.tick(over, 1, span).max(1.0);
                self.tame = if want < self.tame { want } else { self.tame + (want - self.tame) * back };
                out[0][i] *= self.tame;
                out[1][i] *= self.tame;
            }
        }
        let (trim, part) = (db(v[P::TRIM]), v[P::MIX]);
        for i in 0..n {
            let y = [0, 1].map(|c| mix(dry[c][i], out[c][i] * trim, part));
            let to = match listen {
                1 => [dry[0][i] - y[0], dry[1][i] - y[1]],
                2 => [keyed[i]; 2],
                _ => y,
            };
            io.l[i] = to[0];
            io.r[i] = to[1];
            self.row[0] = self.row[0].max(dry[0][i].abs()).max(dry[1][i].abs());
            self.row[1] = self.row[1].max(y[0].abs()).max(y[1].abs());
            self.shown += 1;
            if self.shown as f32 >= per_column {
                self.shown = 0;
                if self.column < COLUMNS {
                    for (k, r) in self.row.iter().enumerate() {
                        ctx.probe(self.column + k * COLUMNS, *r);
                    }
                    self.column += 1;
                }
                if !frozen {
                    self.column %= COLUMNS;
                }
                self.row = [0.0; 3];
                ctx.probe(AT_NEXT, self.column as f32);
            }
        }
        for b in 0..BANDS {
            ctx.probe(AT_NOW + b, if b <= cuts { self.gains[b][0].at(self.most) } else { 0.0 });
        }
        for (k, x) in [
            self.clicks.most,
            self.gate,
            to_db(1.0 + self.shaved / top as f32),
            io.side.is_some() as u8 as f32,
            self.count,
            to_db(self.key.level.max(1e-6)),
        ]
        .into_iter()
        .enumerate()
        {
            ctx.probe(AT_NOW + 4 + k, x);
        }
        self.shaved = 0.0;
        parts::tell_way(ctx, self.shaper.way, whole + extra);
        self.key_filter.iter_mut().flatten().for_each(Svf::settle);
    }

    fn latency(&self) -> usize {
        self.whole() + self.clip[0].latency()
    }
}

/// How full a jump of so many dB counts, from 0 to 1.
pub(crate) fn full(jump: f32, need: f32) -> f32 {
    span(jump, 0.0, need, 0.0, 1.0).powi(2) * (3.0 - 2.0 * span(jump, 0.0, need, 0.0, 1.0))
}

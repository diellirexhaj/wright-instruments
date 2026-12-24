//! Tinewright: electric pianos. Hammers strike tines, reeds, strings and bars, a pickup beside
//! them bends the wave, and behind it stand a preamp, pedals, an amp and a cabinet.

mod even;
mod face;
pub mod sounds;
mod trims;
pub mod voice;

use crate::parts::Thumps;
use crate::parts::amp::{self, Amp, CABINETS};
use crate::parts::half::Half;
use crate::parts::pedals::{DIRTS, Dirt, Phaser, STAGES, WAHS, WAVERS, Wah, Waver};
use crate::parts::rotary::{Rotary, Spin};
use std::sync::atomic::Ordering::Relaxed;
use voice::{MODELS, NAMES, Set, Start, Voice};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::{Rng, db, mix, soft, span};

const LAYERS: &[&str] = &[
    "Nothing",
    "Suitcase tines",
    "Stage tines",
    "Late tines",
    "First tines, felt",
    "Reed piano",
    "Valve reed piano",
    "Plucked reeds",
    "Funky strings",
    "Funky strings, worn",
    "Electric grand",
    "Electric upright",
    "Toy rods",
    "Glass tines",
    "Bell plates",
    "Rubber bars",
    "Tine choir",
];
pub const COILS: &[&str] = &["Neck", "Bridge", "Both", "Out of phase"];
pub const ORDERS: &[&str] = &[
    "Wah, dirt, phaser, chorus",
    "Dirt, wah, phaser, chorus",
    "Phaser, chorus, wah, dirt",
    "Wah, phaser, dirt, chorus",
    "Chorus, dirt, phaser, wah",
];
const ORDER_OF: [[u8; 4]; 5] = [[0, 1, 2, 3], [1, 0, 2, 3], [2, 3, 0, 1], [0, 2, 1, 3], [3, 1, 2, 0]];

params! { P {
    "Instrument" {
        MODEL = Def::pick("model", "Instrument", NAMES, 0),
        LAYER = Def::pick("layer", "Second instrument", LAYERS, 0),
        LAYER_LEVEL = Def::pct("layer_level", "Its level", 0.5),
        LAYER_TUNE = Def::whole("layer_tune", "Its pitch", -12.0, 12.0, 0.0),
        LAYER_FINE = Def::cents("layer_fine", "Detuned", -30.0, 30.0, 4.0)
    }
    "Hammers" {
        HARD = Def::both("hard", "Hardness", 0.0),
        HARD_TOUCH = Def::both("hard_touch", "By touch", 0.0),
        HARD_KEYS = Def::both("hard_keys", "By keys", 0.0),
        STRIKE = Def::num("strike", "Strike place", 0.4, 1.6, 1.0, Unit::Percent),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 50.0, 26.0, Unit::Db),
        KNOCK = Def::pct("knock", "Hammer noise", 0.25)
    }
    "Tines" {
        DECAY = Def::num("decay", "Decay", 0.15, 5.0, 1.0, Unit::Percent).curved(Curve::Log),
        BAR = Def::num("bar", "Tone bar", 0.0, 2.0, 1.0, Unit::Percent),
        BELL = Def::num("bell", "Bell", 0.0, 3.0, 1.0, Unit::Percent),
        BELL_DECAY = Def::num("bell_decay", "Bell decay", 0.2, 5.0, 1.0, Unit::Percent).curved(Curve::Log),
        STRETCH = Def::num("stretch", "Stretch", 0.0, 2.0, 0.5, Unit::Percent),
        WEAR = Def::pct("wear", "Wear", 0.2)
    }
    "Pickups" {
        GAP = Def::num("gap", "Distance", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        HEIGHT = Def::both("height", "Height", 0.0),
        GAP_KEYS = Def::both("gap_keys", "By keys", 0.0),
        COIL = Def::pick("coil", "Coils", COILS, 0),
        MUTE = Def::pct("mute", "Felt strip", 0.0)
    }
    "Dampers" {
        DAMPER = Def::num("damper", "Release", 0.1, 10.0, 1.0, Unit::Percent).curved(Curve::Log),
        LIFT = Def::pct("lift", "Damper noise", 0.25),
        PEDAL = Def::pct("pedal", "Pedal noise", 0.15)
    }
    "Preamp" {
        BASS = Def::db("bass", "Bass", -15.0, 15.0, 0.0),
        MIDDLE = Def::db("middle", "Middle", -15.0, 15.0, 0.0),
        TREBLE = Def::db("treble", "Treble", -15.0, 15.0, 0.0),
        SPREAD = Def::pct("spread", "Width", 0.35),
        SHAKE = Def::switch("shake", "Vibrato", false),
        SHAKE_KIND = Def::pick("shake_kind", "Vibrato goes", &["Left and right", "Up and down"], 0),
        SHAKE_SPEED = Def::hz("shake_speed", "Speed", 0.3, 14.0, 5.2),
        SHAKE_DEPTH = Def::pct("shake_depth", "Depth", 0.6),
        SHAKE_SHAPE = Def::pct("shake_shape", "Edge", 0.3)
    }
    "Pedals" {
        ORDER = Def::pick("order", "Order", ORDERS, 0),
        WAH = Def::switch("wah", "Wah", false),
        WAH_KIND = Def::pick("wah_kind", "Moved by", WAHS, 0),
        WAH_DEPTH = Def::pct("wah_depth", "Depth", 0.6),
        WAH_PEAK = Def::pct("wah_peak", "Peak", 0.45),
        WAH_SPEED = Def::hz("wah_speed", "Speed", 0.05, 10.0, 1.2),
        DIRT = Def::switch("dirt", "Dirt", false),
        DIRT_KIND = Def::pick("dirt_kind", "Colour", DIRTS, 0),
        DIRT_AMOUNT = Def::pct("dirt_amount", "Amount", 0.35),
        DIRT_TONE = Def::pct("dirt_tone", "Tone", 0.55),
        PHASE = Def::switch("phase", "Phaser", false),
        PHASE_KIND = Def::pick("phase_kind", "Circuit", STAGES, 0),
        PHASE_SPEED = Def::hz("phase_speed", "Speed", 0.05, 9.0, 0.45),
        PHASE_DEPTH = Def::pct("phase_depth", "Depth", 0.8),
        PHASE_BACK = Def::pct("phase_back", "Feedback", 0.25),
        WAVE = Def::switch("wave", "Chorus", false),
        WAVE_KIND = Def::pick("wave_kind", "Circuit", WAVERS, 0),
        WAVE_SPEED = Def::hz("wave_speed", "Speed", 0.05, 9.0, 0.6),
        WAVE_DEPTH = Def::pct("wave_depth", "Depth", 0.5),
        WAVE_MIX = Def::pct("wave_mix", "Share", 0.6)
    }
    "Amp" {
        CABINET = Def::pick("cabinet", "Cabinet", CABINETS, 1),
        GAIN = Def::pct("gain", "Gain", 0.12),
        AMP_BASS = Def::db("amp_bass", "Bass", -15.0, 15.0, 0.0),
        AMP_MIDDLE = Def::db("amp_middle", "Middle", -15.0, 15.0, 0.0),
        AMP_TREBLE = Def::db("amp_treble", "Treble", -15.0, 15.0, 0.0),
        MIC = Def::pct("mic", "Microphone", 0.2),
        BLEND = Def::pct("blend", "Amp or line", 1.0),
        TURN = Def::pick("turn", "Turning speaker", &["Off", "Slow", "Fast"], 0),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

/// Tables with a value for each key from A0 to C8, all in the middle at first.
pub const PER_KEY: [(&str, &str, f32, f32); 8] = [
    ("key volume", "Volume", -18.0, 18.0),
    ("key tune", "Tuning", -50.0, 50.0),
    ("key hard", "Hardness", -1.0, 1.0),
    ("key gap", "Distance", -1.0, 1.0),
    ("key height", "Height", -1.0, 1.0),
    ("key bell", "Bell", -1.0, 1.0),
    ("key decay", "Decay", -1.0, 1.0),
    ("key damper", "Release", -1.0, 1.0),
];

pub const SPEC: Spec = Spec {
    name: "Tinewright",
    id: "tinewright",
    tagline: "Electric pianos with tines, reeds, strings and bars, pedals, amps and cabinets",
    size: (1180.0, 668.0),
    theme: Theme::new(0x17191c, 0x23262a, 0xf2efe8, 0xf08a24)
        .second(0x35b5a8)
        .glass(0x0c0d0f)
        .knob(Knob::Studio, 0x1d1f22)
        .surface(Surface::Sheen)
        .faces(Face::Round, Face::Poster)
        .round(4.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Tines::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// First probe with a picture of the wave, and how many there are.
pub const WAVE_AT: usize = 256;
pub const WAVE_LEN: usize = 200;
/// Which key was struck last, and where the filter of the wah stands.
pub const LAST: usize = 200;
pub const FOOT: usize = 201;

const KEYS: usize = 128;

struct Tines {
    rate: f32,
    /// The first instrument, then the second one.
    keys: Vec<Voice>,
    tables: [[f32; 88]; PER_KEY.len()],
    seen: u32,
    half: Half,
    thumps: Thumps,
    wah: Wah,
    dirt: Dirt,
    phaser: Phaser,
    waver: Waver,
    amp: Amp,
    line: Amp,
    rotary: Rotary,
    shake: f32,
    pedal: f32,
    pedal_was: f32,
    sostenuto: bool,
    bend: [f32; 16],
    press: [f32; 16],
    timbre: [f32; 16],
    silence: u32,
    last: usize,
    scope: usize,
    scope_wait: usize,
    rising: f32,
}

impl Tines {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            keys: (0..2 * KEYS).map(|_| Voice::new()).collect(),
            tables: [[0.0; 88]; PER_KEY.len()],
            seen: 0,
            half: Half::default(),
            thumps: Thumps::new(rate),
            wah: Wah::default(),
            dirt: Dirt::default(),
            phaser: Phaser::default(),
            waver: Waver::new(rate),
            amp: Amp::new(rate),
            line: Amp::new(rate),
            rotary: Rotary::new(rate),
            shake: 0.0,
            pedal: 0.0,
            pedal_was: 0.0,
            sostenuto: false,
            bend: [0.0; 16],
            press: [0.0; 16],
            timbre: [0.0; 16],
            silence: 1 << 24,
            last: 60,
            scope: 0,
            scope_wait: 0,
            rising: 0.0,
        }
    }

    fn table(&self, which: usize, key: usize) -> f32 {
        self.tables[which][key.clamp(21, 108) - 21]
    }

    fn read_tables(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        let mut all = true;
        for (table, (name, ..)) in self.tables.iter_mut().zip(PER_KEY) {
            let mut new = [0f32; 88];
            all &= ctx.shared.copy(name, &mut new);
            if all {
                *table = new;
            }
        }
        if all {
            self.seen = changed;
        }
    }

    /// How far the parts of this key are off, the same each time.
    fn odd(key: usize, which: u32) -> f32 {
        Rng::new(key as u32 * 31 + which * 977 + 5).bell()
    }

    fn strike(&mut self, key: usize, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        self.read_tables(ctx);
        let wear = v[P::WEAR];
        let k = key as f32;
        let from_middle = (k - 60.0) / 44.0;
        for part in 0..2 {
            let model = if part == 0 { v.pick(P::MODEL) } else { v.pick(P::LAYER).wrapping_sub(1) };
            if model >= MODELS.len() {
                continue;
            }
            let m = &MODELS[model];
            let mut freq = ctx.tuning.hz[key];
            let cents = v[P::STRETCH] * 18.0 * from_middle * from_middle * from_middle
                + self.table(1, key)
                + wear * 5.0 * Self::odd(key, part as u32 + 1);
            if part == 1 {
                freq = ctx.tuning.at(k + v[P::LAYER_TUNE]) * (v[P::LAYER_FINE] / 1200.0).exp2();
            }
            let volume = db(self.table(0, key) + wear * 2.0 * Self::odd(key, 3))
                * if part == 1 { v[P::LAYER_LEVEL] * 1.4 } else { 1.0 }
                * db(span(k, 72.0, 108.0, 0.0, -4.0));
            let set = Set {
                freq: freq * (cents / 1200.0).exp2(),
                vel,
                dynamics: v[P::DYNAMICS],
                hard: 1.6
                    * (v[P::HARD]
                        + self.table(2, key)
                        + v[P::HARD_TOUCH] * 1.5 * (vel - 0.6)
                        + v[P::HARD_KEYS] * from_middle
                        + 0.12 * wear * Self::odd(key, 4)),
                strike: v[P::STRIKE],
                decay: v[P::DECAY] * 5f32.powf(self.table(6, key)) * (1.0 + 0.3 * wear * Self::odd(key, 5)),
                bell: v[P::BELL] * 4f32.powf(self.table(5, key)),
                bell_decay: v[P::BELL_DECAY],
                bar: v[P::BAR],
                damper: 1.0,
                mute: v[P::MUTE],
                volume,
                place: (from_middle * v[P::SPREAD]).clamp(-1.0, 1.0),
                coils: [(1.0, 0.0), (0.0, 0.85), (0.7, 0.6), (0.95, -0.85)][v.pick(P::COIL).min(3)],
            };
            let bend = self.bend[ch as usize & 15];
            let voice = &mut self.keys[part * KEYS + key];
            voice.ch = ch & 15;
            voice.bend = bend;
            voice.strike(m, model, k, &set, self.rate);
            let side = from_middle * 0.5;
            let loud = v[P::KNOCK] * m.knock * db((vel - 1.0) * 22.0) * volume;
            self.thumps.add(loud * 0.050, 150.0 + 1.5 * k, 0.030, side);
            self.thumps.add(loud * 0.016, 1500.0 + 14.0 * k, 0.010, side);
        }
        self.silence = 0;
        self.last = key;
        ctx.probe(LAST, k);
    }

    fn open(&self, i: usize) -> bool {
        let k = &self.keys[i];
        k.down || k.kept || self.pedal > 0.7 || MODELS[k.model.min(15)].damper == 0.0
    }

    /// Lets every felt fall or rise as the keys and the pedal say.
    fn settle(&mut self, v: &Values) {
        for i in 0..2 * KEYS {
            if !self.keys[i].awake {
                continue;
            }
            let free = self.open(i);
            let k = &self.keys[i];
            if free {
                if k.damped {
                    self.keys[i].undamp(v[P::MUTE], self.rate);
                }
            } else {
                let m = &MODELS[k.model.min(15)];
                let key = i % KEYS;
                let base = 0.17
                    * 2f32.powf((60.0 - key as f32) / 26.0)
                    * m.damper
                    * v[P::DAMPER]
                    * 6f32.powf(self.table(7, key))
                    * (1.0 + 0.5 * v[P::WEAR] * Self::odd(key, 6)).max(0.3);
                // Half way down the pedal, the felt only brushes the tines.
                let half = span(self.pedal, 0.25, 0.7, 0.0, 1.0);
                let seconds = if half > 0.0 { base * (12.0 / base).max(1.0).powf(half) } else { base };
                self.keys[i].damp(seconds, self.rate);
            }
        }
    }
}

impl Engine for Tines {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => self.strike(key as usize & 127, ch, vel.clamp(0.005, 1.0), v, ctx),
            Event::Off { key, vel, .. } => {
                for part in 0..2 {
                    let i = part * KEYS + (key as usize & 127);
                    if !self.keys[i].down {
                        continue;
                    }
                    self.keys[i].down = false;
                    if !self.keys[i].awake {
                        continue;
                    }
                    let m = &MODELS[self.keys[i].model.min(15)];
                    let ringing = (self.keys[i].loud * 12.0).min(1.0);
                    if !self.open(i) {
                        if m.start == Start::Tangent {
                            self.keys[i].let_go(self.rate);
                        }
                        let side = (key as f32 - 60.0) / 88.0;
                        self.thumps.add(v[P::LIFT] * m.thud * (0.006 + 0.03 * ringing) * (0.6 + 0.8 * vel), 380.0, 0.028, side);
                        self.thumps.add(v[P::LIFT] * m.thud * 0.012 * ringing, 2600.0, 0.045, side);
                    }
                }
                self.settle(v);
            }
            Event::Cc { cc: 64, value, .. } => {
                if (self.pedal < 0.5) != (value < 0.5) {
                    self.thumps.add(v[P::PEDAL] * if value > 0.5 { 0.045 } else { 0.03 }, 190.0, 0.09, 0.0);
                    self.thumps.add(v[P::PEDAL] * 0.006, 2200.0, 0.14, 0.0);
                    self.silence = 0;
                }
                self.pedal = value;
            }
            Event::Cc { cc: 66, value, .. } => {
                let on = value > 0.5;
                if on != self.sostenuto {
                    self.sostenuto = on;
                    for k in &mut self.keys {
                        k.kept = on && k.down;
                    }
                    self.settle(v);
                }
            }
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Pressure { ch, value } => self.press[ch as usize & 15] = value,
            Event::KeyPressure { key, value, .. } => self.keys[key as usize & 127].press = value,
            Event::Timbre { ch, value } => self.timbre[ch as usize & 15] = value - 0.5,
            Event::Panic => {
                self.keys.iter_mut().for_each(Voice::silence);
                self.thumps.clear();
                self.pedal = 0.0;
                self.sostenuto = false;
                self.amp.clear();
                self.rotary.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        if (self.pedal - self.pedal_was).abs() > 0.004 {
            self.pedal_was = self.pedal;
            self.settle(v);
        }
        if self.silence > (rate * 1.2) as u32 {
            return;
        }
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let (mut fl, mut fr) = ([0f32; 2 * SLICE], [0f32; 2 * SLICE]);
        let mut busy = self.thumps.is_on();
        let mut fast = false;
        for i in 0..2 * KEYS {
            let key = i % KEYS;
            if !self.keys[i].awake {
                if self.keys[i].loud != 0.0 {
                    self.keys[i].loud = 0.0;
                    ctx.probe(key, 0.0);
                }
                continue;
            }
            busy = true;
            let wear = v[P::WEAR];
            let near =
                v[P::GAP] * 3f32.powf(self.table(3, key) + v[P::GAP_KEYS] * (key as f32 - 60.0) / 60.0 + 0.10 * wear * Self::odd(key, 7));
            let k = &mut self.keys[i];
            let ch = k.ch as usize & 15;
            let lift = 1.6 * (v[P::HEIGHT] + self.tables[4][key.clamp(21, 108) - 21] + self.timbre[ch] + 0.09 * wear * Self::odd(key, 8));
            k.set_bend(self.bend[ch], rate);
            k.press += (self.press[ch] - k.press) * 0.05;
            let m = &MODELS[k.model.min(15)];
            if k.fast {
                fast = true;
                k.render(m, &mut fl[..2 * n], &mut fr[..2 * n], near, lift, rate);
            } else {
                k.render(m, &mut l[..n], &mut r[..n], near, lift, rate);
            }
            if i < KEYS || k.loud > 0.01 {
                ctx.probe(key, k.loud);
            }
        }
        if fast || self.silence < 64 {
            for i in 0..n {
                let (a, b) = self.half.down((fl[2 * i], fr[2 * i]), (fl[2 * i + 1], fr[2 * i + 1]));
                l[i] += a;
                r[i] += b;
            }
        }
        self.half.settle();
        // A picture of the wave, started where it rises through zero.
        for i in 0..n {
            let x = l[i] + r[i];
            if self.scope >= WAVE_LEN {
                self.scope_wait += 1;
                if (self.rising < 0.0 && x >= 0.0 && self.scope_wait > 1500) || self.scope_wait > 9000 {
                    self.scope = 0;
                    self.scope_wait = 0;
                }
            }
            if self.scope < WAVE_LEN {
                ctx.probe(WAVE_AT + self.scope, x);
                self.scope += 1;
            }
            self.rising = x;
        }
        self.thumps.process(&mut l[..n], &mut r[..n]);

        // The preamp in the piano, then what lies on the floor.
        let m = &MODELS[v.pick(P::MODEL).min(15)];
        let pre = amp::Setting {
            cabinet: 0,
            gain: 0.02,
            bass: v[P::BASS] + m.tone.0,
            middle: v[P::MIDDLE],
            treble: v[P::TREBLE] + m.tone.1,
            distance: 0.0,
        };
        self.line.process(&mut l[..n], &mut r[..n], &pre);
        for which in ORDER_OF[v.pick(P::ORDER).min(4)] {
            let (a, b) = (&mut l[..n], &mut r[..n]);
            match which {
                0 => {
                    let at =
                        self.wah.process(a, b, v.on(P::WAH), v.pick(P::WAH_KIND), v[P::WAH_DEPTH], v[P::WAH_PEAK], v[P::WAH_SPEED], rate);
                    ctx.probe(FOOT, at);
                }
                1 => self.dirt.process(a, b, v.on(P::DIRT), v.pick(P::DIRT_KIND), v[P::DIRT_AMOUNT], v[P::DIRT_TONE], rate),
                2 => self.phaser.process(
                    a,
                    b,
                    v.on(P::PHASE),
                    v.pick(P::PHASE_KIND),
                    v[P::PHASE_SPEED],
                    v[P::PHASE_DEPTH],
                    v[P::PHASE_BACK],
                    rate,
                ),
                _ => {
                    self.waver.process(a, b, v.on(P::WAVE), v.pick(P::WAVE_KIND), v[P::WAVE_SPEED], v[P::WAVE_DEPTH], v[P::WAVE_MIX], rate)
                }
            }
        }
        if v.on(P::SHAKE) {
            let (depth, edge) = (v[P::SHAKE_DEPTH], 1.0 + 9.0 * v[P::SHAKE_SHAPE] * v[P::SHAKE_SHAPE]);
            let side = v.pick(P::SHAKE_KIND) == 0;
            let top = soft(edge);
            for i in 0..n {
                self.shake += v[P::SHAKE_SPEED] / rate;
                self.shake -= self.shake.floor();
                let w = soft(sine(self.shake) * edge) / top;
                if side {
                    let (a, b) = (1.0 + depth * w.min(0.0), 1.0 - depth * w.max(0.0));
                    let mid = 0.5 * (l[i] + r[i]);
                    // Both channels get the whole piano, or the ends of the keys would vanish.
                    l[i] = mix(l[i], mid, 0.6 * depth) * a * (1.0 + 0.25 * depth);
                    r[i] = mix(r[i], mid, 0.6 * depth) * b * (1.0 + 0.25 * depth);
                } else {
                    let g = (1.0 - depth * (0.5 - 0.5 * w)) * (1.0 + 0.3 * depth);
                    l[i] *= g;
                    r[i] *= g;
                }
            }
        }
        let blend = v[P::BLEND];
        if blend > 0.0 {
            let (mut a, mut b) = (l, r);
            let set = amp::Setting {
                cabinet: v.pick(P::CABINET),
                gain: v[P::GAIN],
                bass: v[P::AMP_BASS],
                middle: v[P::AMP_MIDDLE],
                treble: v[P::AMP_TREBLE],
                distance: v[P::MIC],
            };
            self.amp.process(&mut a[..n], &mut b[..n], &set);
            for i in 0..n {
                l[i] = mix(l[i], a[i], blend);
                r[i] = mix(r[i], b[i], blend);
            }
        }
        let turn = v.pick(P::TURN);
        if turn > 0 {
            let mut mono = [0f32; SLICE];
            for i in 0..n {
                mono[i] = 0.55 * (l[i] + r[i]);
            }
            let spin = Spin {
                kind: 0,
                speed: turn,
                turns: [0.8, 6.7, 0.7, 5.9],
                inertia: 1.0,
                distance: 0.25 + 1.2 * v[P::MIC],
                angle: 130.0,
                balance: 0.0,
                wood: 0.5,
                width: 1.0,
            };
            self.rotary.process(&mono[..n], &mut l[..n], &mut r[..n], &spin);
        }
        self.silence = if busy { 0 } else { self.silence.saturating_add(n as u32) };
        let level = db(v[P::LEVEL]);
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
    }
}

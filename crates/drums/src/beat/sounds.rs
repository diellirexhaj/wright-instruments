//! The kits of Beatwright, each with two patterns that suit it.

use super::P::{self, *};
use super::beats::{self, *};
use super::steps::{ACCENTS, LEN, PADS, SIZE, STEPS, Step, TABLES, melody, write};
use super::voice::{
    BAR, BASS as LINE, CHIP, CLAP as HANDS, COWBELL, CYMBAL, DEEP, DIGITAL, FM, GLASS, HARD, HAT as METAL, MOUTH, NOISE as HISS,
    RIM as STICK, ROUND, SHAKER, SNARE as SNARES, TOM, ZAP,
};
use super::{K, pad};
use crate::parts::dice;
use wright_core::Preset;

const LOW: f32 = 1.0;
const HIGH: f32 = 2.0;
const BAND: f32 = 3.0;
const TIGHT: f32 = 1.0;
const FOLD: f32 = 2.0;
const CRUSH: f32 = 3.0;

/// Collects the settings of a kit.
#[derive(Clone)]
struct Kit(Vec<(usize, f32)>, &'static str, usize);

impl Kit {
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    /// Model, tuning, decay, then the four free knobs.
    fn v(mut self, p: usize, model: f32, [tune, decay, punch, color, noise, bend]: [f32; 6]) -> Self {
        for (k, x) in [
            (K::MODEL, model),
            (K::TUNE, tune),
            (K::DECAY, decay),
            (K::PUNCH, punch),
            (K::COLOR, color),
            (K::NOISE, noise),
            (K::BEND, bend),
        ] {
            self.0.push((pad(p, k), x));
        }
        self
    }
    fn on(mut self, p: usize, all: &[(K, f32)]) -> Self {
        self.0.extend(all.iter().map(|(k, x)| (pad(p, *k), *x)));
        self
    }
    fn every(mut self, all: &[(K, f32)]) -> Self {
        for p in 0..16 {
            self = self.on(p, all);
        }
        self
    }
    fn some(mut self, pads: &[usize], all: &[(K, f32)]) -> Self {
        for p in pads {
            self = self.on(*p, all);
        }
        self
    }
    fn beat(mut self, name: &'static str) -> Self {
        self.1 = name;
        self
    }
    /// Ends a base: everything after this belongs to one kit alone.
    fn base(mut self) -> Self {
        self.2 = self.0.len();
        self
    }
    /// Pads that a kit has taken over from its base are tuned and shaped anew for each kit, as
    /// a drummer tunes the toms for each song. Those that the kit has set itself stay.
    fn own_pads(mut self, name: &str) -> Self {
        let seed = name.bytes().fold(17u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        for p in 0..PADS {
            if self.0[self.2..].iter().any(|x| x.0 == pad(p, K::MODEL)) {
                continue;
            }
            let last = |k: K| self.0.iter().rev().find(|x| x.0 == pad(p, k)).map(|x| x.1);
            let mut new = Vec::new();
            for (n, (k, most)) in
                [(K::DECAY, 0.15), (K::PUNCH, 0.2), (K::COLOR, 0.24), (K::NOISE, 0.18), (K::BEND, 0.12)].into_iter().enumerate()
            {
                if let Some(x) = last(k) {
                    new.push((pad(p, k), (x + most * (2.0 * dice(seed, p as u32, n as u32) - 1.0)).clamp(0.0, 1.0)));
                }
            }
            // The three toms move together, and the bass stays in its key.
            let group = if [beats::LOW, MID, beats::HIGH].contains(&p) { 99 } else { p as u32 };
            let most = if p == KICK { 2.0 } else { 4.0 };
            if p != BASS
                && let Some(x) = last(K::TUNE)
            {
                new.push((pad(p, K::TUNE), x + (most * (2.0 * dice(seed, group, 50) - 1.0)).round()));
            }
            self.0.extend(new);
        }
        self
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let beat = self.1;
        let all = self.own_pads(name).set(&[(KIT_LEVEL, level)]);
        let (a, b) = both_parts(beat);
        Preset::new(bank, name).with(&all.0).array(TABLES[0], a).array(TABLES[1], b)
    }
}

const DRUMS: [usize; 4] = [KICK, SNARE, CLAP, SNARE2];
const TOMS: [usize; 3] = [super::beats::LOW, MID, super::beats::HIGH];
const METALS: [usize; 5] = [HAT, OPEN, CRASH, RIDE, SHAKE];

/// Round, soft and low: resonators and squares.
fn round() -> Kit {
    Kit(vec![], "first", 0)
        .v(KICK, DEEP, [0.0, 0.50, 0.35, 0.10, 0.05, 0.25])
        .v(RIM, STICK, [0.0, 0.35, 0.4, 0.4, 0.1, 0.2])
        .v(SNARE, ROUND, [0.0, 0.42, 0.4, 0.45, 0.5, 0.2])
        .v(CLAP, HANDS, [0.0, 0.45, 0.35, 0.4, 0.4, 0.4])
        .v(SNARE2, ROUND, [4.0, 0.25, 0.3, 0.7, 0.35, 0.3])
        .v(beats::LOW, TOM, [-7.0, 0.52, 0.2, 0.05, 0.15, 0.12])
        .v(HAT, METAL, [0.0, 0.14, 0.2, 0.45, 0.0, 0.5])
        .v(BLIP, FM, [12.0, 0.35, 0.25, 0.25, 0.0, 0.0])
        .v(SHAKE, SHAKER, [0.0, 0.25, 0.2, 0.5, 0.3, 0.0])
        .v(MID, TOM, [-2.0, 0.48, 0.2, 0.05, 0.15, 0.12])
        .v(OPEN, METAL, [0.0, 0.62, 0.1, 0.45, 0.0, 0.5])
        .v(BASS, LINE, [-12.0, 0.35, 0.2, 0.25, 0.1, 0.6])
        .v(beats::HIGH, TOM, [5.0, 0.42, 0.2, 0.05, 0.15, 0.12])
        .v(CRASH, CYMBAL, [0.0, 0.55, 0.4, 0.4, 0.1, 0.5])
        .v(BELL, COWBELL, [0.0, 0.40, 0.4, 0.35, 0.0, 0.5])
        .v(RIDE, CYMBAL, [5.0, 0.42, 0.7, 0.7, 0.0, 0.45])
        .base()
}

/// Hard and dry: swept sines, noise, sharp metal.
fn hard() -> Kit {
    round()
        .v(KICK, HARD, [0.0, 0.45, 0.55, 0.30, 0.10, 0.35])
        .v(SNARE, SNARES, [0.0, 0.40, 0.55, 0.55, 0.55, 0.35])
        .v(CLAP, HANDS, [2.0, 0.40, 0.45, 0.5, 0.35, 0.3])
        .v(SNARE2, SNARES, [5.0, 0.25, 0.4, 0.7, 0.45, 0.4])
        .v(RIM, STICK, [5.0, 0.2, 0.7, 0.2, 0.2, 0.1])
        .v(HAT, GLASS, [0.0, 0.20, 0.4, 0.55, 0.45, 0.6])
        .v(OPEN, GLASS, [0.0, 0.62, 0.2, 0.5, 0.45, 0.6])
        .v(CRASH, CYMBAL, [3.0, 0.60, 0.6, 0.5, 0.55, 0.6])
        .v(RIDE, GLASS, [3.0, 0.70, 0.8, 0.4, 0.15, 0.3])
        .v(beats::LOW, TOM, [-8.0, 0.40, 0.4, 0.15, 0.2, 0.45])
        .v(MID, TOM, [-3.0, 0.38, 0.4, 0.15, 0.2, 0.45])
        .v(beats::HIGH, TOM, [4.0, 0.35, 0.4, 0.15, 0.2, 0.45])
        .base()
}

/// Short, thin and exact: sines, bars, clicks.
fn small() -> Kit {
    hard()
        .v(KICK, DEEP, [5.0, 0.22, 0.6, 0.05, 0.0, 0.35])
        .v(RIM, STICK, [12.0, 0.15, 0.5, 0.0, 0.0, 0.0])
        .v(SNARE, HISS, [6.0, 0.22, 0.0, 0.6, 0.1, 0.35])
        .v(CLAP, HANDS, [9.0, 0.10, 0.0, 0.8, 0.1, 0.0])
        .v(SNARE2, STICK, [7.0, 0.1, 0.2, 0.6, 0.4, 0.0])
        .v(HAT, SHAKER, [10.0, 0.0, 0.0, 0.9, 0.1, 0.0])
        .v(OPEN, HISS, [18.0, 0.35, 0.0, 0.8, 0.25, 0.6])
        .v(BLIP, FM, [24.0, 0.2, 0.1, 0.12, 0.0, 0.0])
        .v(beats::HIGH, BAR, [24.0, 0.15, 0.5, 0.0, 0.0, 0.5])
        .v(MID, BAR, [12.0, 0.2, 0.4, 0.0, 0.0, 0.5])
        .v(beats::LOW, TOM, [-5.0, 0.2, 0.3, 0.0, 0.0, 0.1])
        .v(SHAKE, SHAKER, [4.0, 0.12, 0.4, 0.7, 0.75, 0.2])
        .v(RIDE, GLASS, [12.0, 0.4, 0.5, 0.7, 0.0, 0.15])
        .v(BELL, BAR, [19.0, 0.3, 0.6, 0.35, 0.0, 0.5])
        .base()
}

/// Like a worn record: short, dull, a little dirty.
fn worn() -> Kit {
    hard()
        .v(KICK, DEEP, [3.0, 0.32, 0.5, 0.55, 0.4, 0.3])
        .v(SNARE, SNARES, [-2.0, 0.38, 0.4, 0.25, 0.6, 0.15])
        .v(HAT, METAL, [2.0, 0.18, 0.3, 0.2, 0.7, 0.5])
        .v(OPEN, METAL, [2.0, 0.5, 0.2, 0.2, 0.7, 0.5])
        .v(RIDE, CYMBAL, [0.0, 0.5, 0.6, 0.2, 0.4, 0.4])
        .some(&DRUMS, &[(K::DRIVE, 0.35), (K::KIND, CRUSH)])
        .every(&[(K::FILTER, LOW), (K::CUT, 7500.0), (K::PEAK, 0.05)])
        .on(KICK, &[(K::CUT, 1800.0)])
        .set(&[(HEAT, 0.45), (DRIFT, 0.45)])
        .base()
}

/// Everything from two sines or a bit of old game logic.
fn digital() -> Kit {
    hard()
        .v(KICK, DIGITAL, [0.0, 0.42, 0.45, 0.25, 0.05, 0.35])
        .v(SNARE, FM, [7.0, 0.30, 0.95, 0.9, 1.0, 0.4])
        .v(CLAP, CHIP, [12.0, 0.35, 0.0, 0.3, 1.0, 0.0])
        .v(SNARE2, CHIP, [0.0, 0.25, 0.0, 0.3, 0.85, 0.7])
        .v(HAT, GLASS, [7.0, 0.15, 0.5, 0.7, 0.1, 0.9])
        .v(OPEN, GLASS, [7.0, 0.55, 0.3, 0.7, 0.1, 0.9])
        .v(beats::LOW, FM, [-5.0, 0.4, 0.4, 0.12, 0.1, 0.35])
        .v(MID, FM, [0.0, 0.4, 0.4, 0.12, 0.1, 0.35])
        .v(beats::HIGH, FM, [7.0, 0.38, 0.4, 0.12, 0.1, 0.35])
        .v(BELL, FM, [24.0, 0.5, 0.6, 0.6, 0.0, 0.0])
        .v(CRASH, FM, [17.0, 0.75, 0.95, 1.0, 1.0, 0.0])
        .v(RIDE, FM, [31.0, 0.5, 0.6, 0.5, 0.3, 0.0])
        .base()
}

fn chip() -> Kit {
    digital()
        .v(KICK, CHIP, [-12.0, 0.45, 0.0, 0.0, 0.0, 1.0])
        .v(SNARE, CHIP, [5.0, 0.4, 0.0, 0.0, 0.92, 0.5])
        .v(CLAP, CHIP, [14.0, 0.3, 0.0, 0.0, 1.0, 0.2])
        .v(RIM, CHIP, [19.0, 0.1, 0.0, 0.5, 0.2, 0.3])
        .v(HAT, CHIP, [36.0, 0.1, 0.0, 0.0, 1.0, 0.0])
        .v(OPEN, CHIP, [36.0, 0.45, 0.0, 0.0, 1.0, 0.0])
        .v(SHAKE, CHIP, [30.0, 0.05, 0.0, 0.0, 1.0, 0.0])
        .v(beats::LOW, CHIP, [-7.0, 0.4, 0.0, 0.0, 0.1, 0.8])
        .v(MID, CHIP, [0.0, 0.4, 0.0, 0.0, 0.1, 0.8])
        .v(beats::HIGH, CHIP, [7.0, 0.4, 0.0, 0.0, 0.1, 0.8])
        .v(BLIP, CHIP, [12.0, 0.45, 0.7, 0.5, 0.0, 0.0])
        .v(BASS, CHIP, [-12.0, 0.4, 0.0, 0.3, 0.0, 0.0])
        .v(BELL, CHIP, [24.0, 0.4, 0.35, 0.9, 0.0, 0.0])
        .v(CRASH, CHIP, [20.0, 0.85, 0.0, 0.0, 1.0, 0.0])
        .v(RIDE, CHIP, [40.0, 0.4, 0.0, 0.2, 0.8, 0.0])
        .base()
}

/// Skins, bars and shakers: no machine in it.
fn hands() -> Kit {
    round()
        .v(KICK, TOM, [-14.0, 0.42, 0.5, 0.2, 0.35, 0.25])
        .v(RIM, BAR, [22.0, 0.12, 0.8, 0.0, 0.1, 0.5])
        .v(SNARE, TOM, [9.0, 0.18, 1.0, 0.8, 0.8, 0.1])
        .v(CLAP, HANDS, [0.0, 0.3, 0.1, 0.3, 0.3, 0.2])
        .v(SNARE2, STICK, [2.0, 0.18, 0.5, 0.9, 0.3, 0.1])
        .v(beats::LOW, TOM, [2.0, 0.3, 0.5, 0.45, 0.3, 0.1])
        .v(MID, TOM, [7.0, 0.27, 0.5, 0.45, 0.3, 0.1])
        .v(beats::HIGH, TOM, [12.0, 0.24, 0.7, 0.5, 0.3, 0.08])
        .v(HAT, SHAKER, [3.0, 0.15, 0.3, 0.6, 0.6, 0.0])
        .v(OPEN, SHAKER, [0.0, 0.45, 0.6, 0.5, 0.6, 0.5])
        .v(SHAKE, SHAKER, [-4.0, 0.3, 0.5, 0.4, 0.8, 0.2])
        .v(BELL, COWBELL, [3.0, 0.3, 0.6, 0.5, 0.05, 0.35])
        .v(BLIP, BAR, [12.0, 0.4, 0.5, 0.05, 0.1, 0.5])
        .v(RIDE, BAR, [29.0, 0.4, 0.8, 0.45, 0.05, 0.6])
        .v(CRASH, CYMBAL, [-4.0, 0.5, 0.4, 0.3, 0.3, 0.5])
        .base()
}

/// Iron, steam and stone.
fn iron() -> Kit {
    hard()
        .v(KICK, HARD, [-3.0, 0.5, 0.9, 0.9, 0.6, 0.45])
        .v(SNARE, HISS, [-4.0, 0.42, 0.0, 0.45, 0.45, 0.25])
        .v(CLAP, BAR, [-5.0, 0.35, 1.0, 0.4, 0.9, 0.9])
        .v(SNARE2, STICK, [-9.0, 0.6, 1.0, 0.7, 0.8, 0.5])
        .v(beats::LOW, BAR, [-22.0, 0.55, 0.9, 0.36, 0.6, 0.85])
        .v(MID, BAR, [-15.0, 0.5, 0.9, 0.5, 0.5, 0.8])
        .v(beats::HIGH, BAR, [-3.0, 0.45, 1.0, 0.45, 0.4, 1.0])
        .v(SHAKE, HISS, [8.0, 0.35, 0.35, 0.5, 0.35, 0.7])
        .v(BELL, BAR, [8.0, 0.55, 1.0, 0.7, 0.2, 0.9])
        .v(BLIP, ZAP, [0.0, 0.4, 0.6, 0.8, 0.5, 0.4])
        .v(RIDE, FM, [20.0, 0.55, 0.9, 0.85, 0.7, 0.0])
        .v(CRASH, CYMBAL, [-7.0, 0.7, 0.8, 0.3, 0.4, 0.95])
        .some(&DRUMS, &[(K::DRIVE, 0.4), (K::KIND, TIGHT)])
        .set(&[(PRESS, 0.5), (HEAT, 0.3)])
        .base()
}

fn echo(k: Kit, pads: &[usize], x: f32) -> Kit {
    k.some(pads, &[(K::ECHO, x)])
}
fn room(k: Kit, pads: &[usize], x: f32) -> Kit {
    k.some(pads, &[(K::ROOM, x)])
}

pub fn all() -> Vec<Preset> {
    let mut out = analogue();
    out.extend(house());
    out.extend(streets());
    out.extend(breaks());
    out.extend(world());
    out.extend(digits());
    out.extend(dirt());
    out.extend(strange());
    out.extend(more());
    together(out)
}

fn analogue() -> Vec<Preset> {
    let b = "Analogue";
    vec![
        room(round(), &[CLAP, SNARE], 0.15).beat("first").named(b, "Round corners", 5.2),
        room(hard(), &[CLAP, SNARE, CRASH], 0.15).beat("jacking").named(b, "Sharp corners", 7.7),
        round()
            .on(KICK, &[(K::DECAY, 0.80), (K::COLOR, 0.3)])
            .on(BELL, &[(K::LEVEL, -4.0)])
            .beat("robots")
            .set(&[(PRESS, 0.35)])
            .named(b, "Long sub", 1.9),
        room(round(), &[SNARE, CLAP, RIM], 0.3)
            .every(&[(K::FILTER, LOW), (K::CUT, 5200.0)])
            .beat("dub pressure")
            .set(&[(HEAT, 0.5), (DRIFT, 0.4), (ROOM_DECAY, 1.6)])
            .named(b, "Under a blanket", 2.9),
        hard()
            .v(KICK, HARD, [2.0, 0.3, 0.9, 0.1, 0.3, 0.2])
            .some(&TOMS, &[(K::DECAY, 0.6), (K::BEND, 0.75)])
            .beat("night drive")
            .v(BASS, LINE, [0.0, 0.25, 0.35, 0.35, 0.25, 0.2])
            .named(b, "Night drive", 6.6),
        room(hard(), &[SNARE], 0.75)
            .v(SNARE, SNARES, [-3.0, 0.5, 0.6, 0.45, 0.6, 0.3])
            .some(&TOMS, &[(K::ROOM, 0.5), (K::DECAY, 0.55)])
            .set(&[(ROOM_SIZE, 0.6), (ROOM_DECAY, 0.55), (PRESS, 0.4)])
            .beat("motorway")
            .v(BASS, LINE, [0.0, 0.2, 0.3, 0.4, 0.3, 0.3])
            .named(b, "Big hair", 5.5),
        round()
            .v(KICK, TOM, [-12.0, 0.35, 0.3, 0.0, 0.1, 0.35])
            .v(SNARE, HISS, [3.0, 0.3, 0.0, 0.5, 0.1, 0.4])
            .v(HAT, HISS, [16.0, 0.1, 0.0, 0.9, 0.2, 0.5])
            .v(OPEN, HISS, [16.0, 0.4, 0.0, 0.9, 0.2, 0.5])
            .beat("disco street")
            .named(b, "Organ player's box", 5.8),
        echo(round(), &[RIM, BLIP, CLAP], 0.45).beat("lazy sunday").set(&[(DRIFT, 0.6), (ECHO_TIME, 4.0), (HUMAN, 0.3)]).named(
            b,
            "Warm and late",
            6.1,
        ),
    ]
}

fn house() -> Vec<Preset> {
    let b = "House and techno";
    vec![
        room(hard(), &[CLAP, RIM, BLIP], 0.3)
            .v(BASS, LINE, [-5.0, 0.3, 0.25, 0.2, 0.05, 0.6])
            .beat("deep house")
            .set(&[(DUCK, 0.35), (SWING, 0.56), (HUMAN, 0.15)])
            .named(b, "Deep and blue", 7.0),
        hard()
            .on(KICK, &[(K::DRIVE, 0.25)])
            .v(BLIP, FM, [12.0, 0.45, 0.45, 0.12, 0.2, 0.0])
            .beat("piano hour")
            .set(&[(PRESS, 0.45), (DUCK, 0.4)])
            .on(BLIP, &[(K::ROOM, 0.35)])
            .named(b, "Hands up", 7.2),
        small().v(KICK, HARD, [-1.0, 0.35, 0.35, 0.1, 0.0, 0.25]).beat("ticking").named(b, "Small clicks", 9.1),
        echo(small(), &[RIM, BLIP, beats::HIGH], 0.4)
            .v(KICK, DEEP, [2.0, 0.4, 0.3, 0.15, 0.0, 0.3])
            .beat("straight four")
            .set(&[(ECHO_TIME, 2.0), (ECHO_BACK, 0.6)])
            .named(b, "White room", 4.8),
        iron()
            .v(KICK, HARD, [-1.0, 0.55, 0.6, 0.6, 0.1, 0.5])
            .v(BASS, DEEP, [-1.0, 0.35, 0.0, 0.5, 0.1, 0.0])
            .on(BASS, &[(K::LEVEL, -9.0), (K::ROOM, 0.5), (K::FILTER, LOW), (K::CUT, 220.0)])
            .beat("warehouse")
            .set(&[(DUCK, 0.6), (ROOM_DECAY, 2.5)])
            .named(b, "Rumbling hall", 3.9),
        echo(round(), &[BLIP, RIM], 0.7)
            .v(BLIP, MOUTH, [12.0, 0.3, 0.2, 0.1, 0.2, 0.5])
            .v(KICK, DEEP, [2.0, 0.35, 0.2, 0.2, 0.0, 0.2])
            .beat("dub pressure")
            .set(&[(ECHO_BACK, 0.72), (ECHO_TONE, 1800.0), (ROOM_DECAY, 3.5)])
            .on(BLIP, &[(K::ROOM, 0.5)])
            .named(b, "Chord in the fog", 5.2),
        hard()
            .v(KICK, HARD, [1.0, 0.5, 0.8, 0.8, 0.1, 0.5])
            .on(KICK, &[(K::DRIVE, 0.45), (K::KIND, TIGHT)])
            .v(OPEN, GLASS, [2.0, 0.55, 0.4, 0.4, 0.8, 0.6])
            .beat("peak time")
            .set(&[(PRESS, 0.6), (DUCK, 0.35)])
            .named(b, "Half past three", 6.8),
        iron()
            .v(KICK, HARD, [2.0, 0.62, 1.0, 1.0, 0.3, 0.7])
            .on(KICK, &[(K::DRIVE, 0.85), (K::KIND, TIGHT)])
            .beat("bunker")
            .set(&[(PRESS, 0.7)])
            .named(b, "Concrete bunker", 5.9),
        hard().v(BASS, LINE, [0.0, 0.3, 0.6, 0.2, 0.75, 0.0]).on(BASS, &[(K::DRIVE, 0.4)]).beat("disco street").set(&[(DUCK, 0.3)]).named(
            b,
            "Squeaky line",
            5.2,
        ),
        hands()
            .v(KICK, HARD, [0.0, 0.4, 0.4, 0.2, 0.0, 0.3])
            .beat("deep house")
            .set(&[(SWING, 0.58), (HUMAN, 0.4)])
            .v(BASS, LINE, [-5.0, 0.3, 0.1, 0.15, 0.0, 0.8])
            .named(b, "Terrace in June", 7.3),
    ]
}

fn streets() -> Vec<Preset> {
    let b = "Hip-hop and trap";
    vec![
        worn().beat("head nod").set(&[(SWING, 0.59)]).named(b, "Head nod", 2.4),
        worn()
            .every(&[(K::CUT, 3800.0)])
            .on(KICK, &[(K::CUT, 900.0)])
            .v(BASS, LINE, [-3.0, 0.4, 0.1, 0.15, 0.0, 0.7])
            .beat("dusty")
            .set(&[(SWING, 0.62), (HUMAN, 0.5), (HEAT, 0.7)])
            .named(b, "Dust on the needle", 5.1),
        round()
            .v(KICK, DEEP, [-1.0, 0.74, 0.7, 0.45, 0.0, 0.35])
            .v(CLAP, HANDS, [3.0, 0.35, 0.6, 0.6, 0.2, 0.15])
            .v(HAT, METAL, [4.0, 0.10, 0.5, 0.8, 0.2, 0.6])
            .v(SNARE, SNARES, [6.0, 0.3, 0.8, 0.8, 0.5, 0.4])
            .beat("long eights")
            .set(&[(PRESS, 0.4)])
            .named(b, "Long eights", 1.6),
        round()
            .v(KICK, DEEP, [-3.0, 0.7, 0.9, 0.85, 0.1, 0.4])
            .v(HAT, GLASS, [9.0, 0.08, 0.7, 0.8, 0.5, 0.6])
            .v(CLAP, HANDS, [5.0, 0.3, 0.2, 0.8, 0.2, 0.0])
            .v(BELL, BAR, [12.0, 0.6, 0.3, 0.95, 0.0, 0.5])
            .beat("rolling hats")
            .on(BELL, &[(K::ROOM, 0.6)])
            .set(&[(ROOM_DECAY, 2.4)])
            .named(b, "Rolling hats", -1.3),
        round()
            .v(KICK, DEEP, [0.0, 0.66, 0.8, 0.6, 0.0, 0.8])
            .v(SNARE, FM, [12.0, 0.25, 0.9, 0.75, 0.9, 0.5])
            .v(HAT, SHAKER, [8.0, 0.02, 0.0, 0.9, 0.0, 0.0])
            .v(BLIP, BAR, [12.0, 0.5, 0.2, 0.7, 0.0, 0.5])
            .beat("cold slide")
            .on(BLIP, &[(K::ECHO, 0.4), (K::ROOM, 0.4)])
            .named(b, "Cold slide", -0.7),
        round()
            .v(KICK, DEEP, [1.0, 0.6, 0.6, 0.3, 0.0, 0.3])
            .v(CLAP, HANDS, [0.0, 0.5, 0.9, 0.5, 0.6, 0.7])
            .v(BELL, COWBELL, [5.0, 0.25, 0.7, 0.6, 0.0, 0.5])
            .beat("back seat")
            .on(CLAP, &[(K::DRIVE, 0.4)])
            .set(&[(PRESS, 0.55)])
            .named(b, "Back seat", 3.7),
        worn()
            .v(KICK, HARD, [-2.0, 0.3, 0.8, 0.4, 0.5, 0.2])
            .v(SNARE, SNARES, [2.0, 0.3, 0.9, 0.5, 0.7, 0.2])
            .some(&[SNARE], &[(K::DRIVE, 0.6), (K::KIND, CRUSH)])
            .beat("dusty")
            .set(&[(SWING, 0.57), (PRESS, 0.75)])
            .named(b, "Twelve bits", 7.8),
        room(small(), &[SNARE, CLAP, BLIP], 0.5)
            .v(KICK, DEEP, [-2.0, 0.55, 0.2, 0.1, 0.0, 0.15])
            .v(SNARE, HANDS, [7.0, 0.3, 0.0, 0.7, 0.6, 0.0])
            .beat("lazy sunday")
            .set(&[(SWING, 0.6), (HUMAN, 0.45), (ROOM_DECAY, 2.0)])
            .named(b, "After rain", 5.1),
    ]
}

fn breaks() -> Vec<Preset> {
    let b = "Breaks and bass";
    vec![
        room(hard(), &[SNARE, SNARE2], 0.12)
            .v(KICK, HARD, [3.0, 0.28, 0.8, 0.4, 0.2, 0.2])
            .v(SNARE, SNARES, [3.0, 0.34, 0.9, 0.7, 0.55, 0.3])
            .v(RIDE, CYMBAL, [3.0, 0.35, 0.8, 0.6, 0.3, 0.5])
            .beat("two step")
            .set(&[(PRESS, 0.6)])
            .named(b, "Two step", 9.3),
        worn()
            .v(SNARE, SNARES, [4.0, 0.32, 0.8, 0.35, 0.65, 0.1])
            .v(SNARE2, SNARES, [6.0, 0.18, 0.3, 0.35, 0.6, 0.1])
            .every(&[(K::CUT, 9500.0)])
            .beat("long break")
            .set(&[(PRESS, 0.8), (HUMAN, 0.35)])
            .named(b, "Long break", 5.8),
        hard()
            .v(KICK, DEEP, [2.0, 0.45, 0.8, 0.4, 0.1, 0.4])
            .v(SNARE, SNARES, [6.0, 0.28, 0.9, 0.8, 0.6, 0.5])
            .v(BASS, DEEP, [0.0, 0.6, 0.0, 0.4, 0.0, 0.0])
            .beat("jungle floor")
            .set(&[(PRESS, 0.6)])
            .named(b, "Jungle floor", 4.2),
        room(hard(), &[SNARE], 0.45)
            .v(KICK, HARD, [-2.0, 0.45, 0.9, 0.8, 0.1, 0.5])
            .v(SNARE, SNARES, [-2.0, 0.55, 1.0, 0.7, 0.6, 0.5])
            .v(BASS, LINE, [-12.0, 0.45, 0.8, 0.35, 0.5, 0.8])
            .on(BASS, &[(K::DRIVE, 0.8), (K::KIND, FOLD)])
            .beat("half time")
            .set(&[(PRESS, 0.6), (DUCK, 0.3)])
            .named(b, "Half time monster", 5.9),
        small()
            .v(KICK, HARD, [1.0, 0.25, 0.6, 0.1, 0.0, 0.25])
            .v(SNARE, SNARES, [8.0, 0.22, 0.6, 0.8, 0.5, 0.3])
            .v(BASS, LINE, [-7.0, 0.35, 0.3, 0.2, 0.0, 0.9])
            .beat("skippy")
            .set(&[(SWING, 0.61)])
            .named(b, "Skippy", 9.6),
        room(round(), &[SNARE, HAT, OPEN], 0.35)
            .v(SNARE, SNARES, [-4.0, 0.45, 0.5, 0.3, 0.6, 0.1])
            .beat("limping")
            .set(&[(HUMAN, 0.5), (HEAT, 0.5)])
            .named(b, "Limping home", 3.6),
        digital()
            .beat("runner")
            .v(KICK, DEEP, [4.0, 0.35, 0.8, 0.7, 0.0, 0.5])
            .v(CLAP, HANDS, [4.0, 0.25, 0.6, 0.7, 0.1, 0.1])
            .named(b, "Runner", 0.9),
        iron()
            .v(SNARE, SNARES, [0.0, 0.5, 1.0, 0.9, 0.8, 0.6])
            .beat("skippy")
            .set(&[(SWING, 0.57), (DUCK, 0.4)])
            .v(BASS, DIGITAL, [0.0, 0.55, 0.3, 0.6, 0.2, 0.0])
            .named(b, "Rusty steps", 6.8),
    ]
}

fn world() -> Vec<Preset> {
    let b = "Around the world";
    vec![
        hands()
            .v(KICK, DEEP, [4.0, 0.4, 0.5, 0.3, 0.0, 0.3])
            .v(SNARE, SNARES, [9.0, 0.18, 0.8, 0.6, 0.4, 0.3])
            .beat("sunset riddim")
            .named(b, "Sunset riddim", 4.2),
        hands()
            .v(BASS, BAR, [-24.0, 0.4, 0.55, 0.0, 0.1, 0.4])
            .on(BASS, &[(K::DRIVE, 0.45), (K::LEVEL, 0.0)])
            .v(KICK, HARD, [-1.0, 0.35, 0.3, 0.1, 0.0, 0.25])
            .beat("log drum")
            .set(&[(DUCK, 0.25), (SWING, 0.54)])
            .named(b, "Hollow log", 6.6),
        room(hands(), &[SNARE, SHAKE, BELL, beats::LOW], 0.25).beat("carnival").set(&[(HUMAN, 0.35), (SWING, 0.53)]).named(
            b,
            "Street in February",
            4.5,
        ),
        room(hands(), &TOMS, 0.3)
            .v(BELL, COWBELL, [-3.0, 0.45, 0.7, 0.6, 0.05, 0.3])
            .beat("three over two")
            .set(&[(RATE, 3.0), (HUMAN, 0.3)])
            .named(b, "Three over two", 5.6),
        hands()
            .v(KICK, TOM, [-9.0, 0.35, 0.6, 0.1, 0.2, 0.8])
            .v(SNARE, BAR, [5.0, 0.2, 1.0, 0.0, 0.3, 0.3])
            .v(beats::LOW, TOM, [0.0, 0.35, 0.3, 0.6, 0.1, 0.9])
            .v(beats::HIGH, BAR, [14.0, 0.25, 0.9, 0.3, 0.0, 0.2])
            .beat("orbits")
            .named(b, "Village clock", 9.3),
        hands()
            .v(BLIP, BAR, [7.0, 0.55, 0.4, 0.05, 0.05, 0.5])
            .v(BELL, BAR, [19.0, 0.6, 0.4, 0.33, 0.0, 0.5])
            .v(RIDE, BAR, [12.0, 0.7, 0.5, 0.95, 0.0, 0.5])
            .beat("sparse")
            .set(&[(ROOM_DECAY, 3.2), (HUMAN, 0.3)])
            .some(&[BLIP, BELL, RIDE, RIM], &[(K::ROOM, 0.5)])
            .named(b, "Bamboo garden", 7.8),
        hands().v(KICK, TOM, [-16.0, 0.5, 0.7, 0.3, 0.6, 0.2]).beat("sevens").set(&[(PRESS, 0.5)]).named(b, "Seven steps down", 8.5),
        round()
            .v(SNARE, SNARES, [2.0, 0.26, 0.3, 0.3, 0.7, 0.1])
            .v(BASS, LINE, [0.0, 0.3, 0.1, 0.2, 0.0, 0.5])
            .beat("waltz")
            .set(&[(HUMAN, 0.4), (HEAT, 0.3)])
            .named(b, "Tea dance", 5.0),
    ]
}

fn digits() -> Vec<Preset> {
    let b = "Digital";
    vec![
        chip().beat("arcade").named(b, "One coin left", 7.7),
        chip().every(&[(K::DRIVE, 0.45), (K::KIND, CRUSH)]).beat("boss level").set(&[(PRESS, 0.5)]).named(b, "Boss level", 7.1),
        digital().beat("robots").named(b, "Two sines only", 5.7),
        room(digital(), &[BELL, CRASH, RIDE, SNARE], 0.45).beat("far planet").set(&[(ROOM_DECAY, 2.6), (ROOM_SIZE, 0.7)]).named(
            b,
            "Far planet",
            6.9,
        ),
        echo(digital(), &[BLIP, BELL, beats::HIGH], 0.5)
            .v(BLIP, FM, [19.0, 0.6, 0.35, 0.5, 0.0, 0.0])
            .beat("orbits")
            .set(&[(ECHO_TIME, 6.0), (ECHO_BACK, 0.6)])
            .named(b, "Orbits", 6.1),
        small().every(&[(K::DECAY, 0.12)]).on(KICK, &[(K::DECAY, 0.2)]).beat("ticking").set(&[(SAME, 0.0)]).named(b, "Broken printer", 9.7),
        digital()
            .v(KICK, DIGITAL, [-2.0, 0.6, 1.0, 0.8, 0.5, 0.7])
            .v(SNARE, ZAP, [12.0, 0.3, 0.9, 0.9, 1.0, 0.7])
            .beat("breakdance")
            .set(&[(PRESS, 0.55)])
            .named(b, "Glass cutter", 4.8),
        small()
            .v(BLIP, FM, [12.0, 0.75, 0.15, 0.25, 0.0, 0.0])
            .v(RIDE, FM, [24.0, 0.8, 0.2, 0.4, 0.0, 0.0])
            .some(&[BLIP, RIDE], &[(K::FADE, 0.25), (K::ROOM, 0.7)])
            .beat("sparse")
            .set(&[(ROOM_DECAY, 5.0), (ROOM_SIZE, 0.9)])
            .named(b, "Weightless", 7.8),
    ]
}

fn dirt() -> Vec<Preset> {
    let b = "Dirty";
    vec![
        iron().beat("machines").named(b, "Night shift", 5.0),
        hard().every(&[(K::DRIVE, 0.6), (K::KIND, FOLD)]).beat("breakdance").set(&[(PRESS, 0.4)]).named(b, "Folded paper", 1.8),
        round().every(&[(K::DRIVE, 0.72), (K::KIND, CRUSH)]).beat("robots").named(b, "Cheap toy", 5.4),
        hard().every(&[(K::DRIVE, 0.7)]).beat("bunker").set(&[(HEAT, 0.9), (PRESS, 0.8)]).named(b, "Everything in the red", 4.0),
        iron()
            .every(&[(K::FILTER, BAND), (K::CUT, 900.0), (K::PEAK, 0.45)])
            .on(KICK, &[(K::CUT, 90.0)])
            .some(&METALS, &[(K::CUT, 3200.0)])
            .beat("head nod")
            .named(b, "Next door's radio", 7.3),
        worn().every(&[(K::FILTER, HIGH), (K::CUT, 320.0)]).on(KICK, &[(K::FILTER, 0.0)]).beat("long break").set(&[(HEAT, 0.8)]).named(
            b,
            "Megaphone",
            3.7,
        ),
        iron()
            .v(KICK, HARD, [5.0, 0.7, 1.0, 1.0, 0.8, 1.0])
            .on(KICK, &[(K::DRIVE, 1.0), (K::KIND, TIGHT), (K::LEVEL, -3.0)])
            .beat("peak time")
            .set(&[(PRESS, 0.7), (DUCK, 0.5)])
            .named(b, "Too fast, too hard", 4.7),
    ]
}

fn strange() -> Vec<Preset> {
    let b = "Strange";
    vec![
        round()
            .v(SNARE, MOUTH, [5.0, 0.3, 1.0, 0.3, 0.7, 0.2])
            .v(CLAP, MOUTH, [12.0, 0.4, 1.0, 0.0, 0.5, 0.8])
            .v(BLIP, MOUTH, [0.0, 0.5, 0.2, 0.5, 0.2, 0.9])
            .v(beats::HIGH, MOUTH, [7.0, 0.45, 0.4, 0.1, 0.1, 0.1])
            .v(RIDE, MOUTH, [19.0, 0.35, 0.8, 0.9, 0.4, 0.3])
            .v(HAT, HISS, [17.0, 0.12, 0.05, 0.7, 0.3, 0.5])
            .beat("talk back")
            .named(b, "Talk back", 4.4),
        hands()
            .every(&[(K::TUNE, -12.0)])
            .some(&TOMS, &[(K::DECAY, 0.7)])
            .beat("limping")
            .set(&[(ROOM_DECAY, 5.0), (ROOM_SIZE, 1.0)])
            .every(&[(K::ROOM, 0.35)])
            .named(b, "Giant asleep", 6.2),
        small()
            .v(KICK, ZAP, [0.0, 0.3, 0.8, 0.0, 0.0, 0.5])
            .v(SNARE, ZAP, [19.0, 0.25, 0.7, 0.3, 0.8, 0.8])
            .v(CLAP, ZAP, [24.0, 0.35, 0.3, 0.7, 0.2, 0.9])
            .v(beats::HIGH, ZAP, [12.0, 0.4, 0.2, 0.0, 0.0, 0.7])
            .v(SHAKE, ZAP, [30.0, 0.1, 0.9, 0.0, 0.3, 0.5])
            .beat("breakdance")
            .named(b, "Ray gun shop", 10.8),
        echo(iron(), &[BELL, beats::LOW, CLAP, SHAKE], 0.55)
            .every(&[(K::FADE, 0.18)])
            .on(KICK, &[(K::FADE, 0.0)])
            .beat("sparse")
            .set(&[(ECHO_TIME, 5.0), (ECHO_BACK, 0.75), (ROOM_DECAY, 4.0)])
            .named(b, "Empty shipyard", 7.5),
        hands()
            .v(KICK, BAR, [-24.0, 0.5, 0.2, 0.0, 0.0, 0.5])
            .v(SNARE, BAR, [0.0, 0.6, 0.6, 0.95, 0.0, 0.5])
            .v(CLAP, BAR, [7.0, 0.6, 0.6, 0.95, 0.0, 0.5])
            .v(HAT, BAR, [36.0, 0.25, 0.8, 0.66, 0.0, 0.5])
            .v(beats::LOW, BAR, [-5.0, 0.6, 0.6, 0.95, 0.0, 0.5])
            .v(beats::HIGH, BAR, [12.0, 0.6, 0.6, 0.95, 0.0, 0.5])
            .v(SHAKE, BAR, [31.0, 0.3, 0.5, 0.7, 0.0, 0.5])
            .beat("three over two")
            .set(&[(ROOM_DECAY, 3.0)])
            .every(&[(K::ROOM, 0.25)])
            .named(b, "Bell foundry", 5.9),
        digital()
            .v(KICK, HISS, [-30.0, 0.35, 0.0, 0.1, 0.7, 0.1])
            .every(&[(K::FILTER, LOW), (K::CUT, 1400.0), (K::PEAK, 0.75)])
            .beat("half time")
            .named(b, "Under the ice", 8.3),
        hard()
            .every(&[(K::FADE, 0.75), (K::DECAY, 0.6)])
            .on(KICK, &[(K::FADE, 0.0), (K::DECAY, 0.4)])
            .on(HAT, &[(K::DECAY, 0.4)])
            .beat("limping")
            .set(&[(PRESS, 0.5)])
            .named(b, "Backwards", 9.0),
    ]
}

/// A beat of a kit of the second round, laid out like those in `beats.rs`.
struct Own {
    name: &'static str,
    steps: usize,
    a: &'static [(usize, &'static str)],
    /// Lanes that are different in part B.
    b: &'static [(usize, &'static str)],
    /// Pitches of the bass and of the blip, one for each of their steps.
    bass: &'static [i8],
    blip: &'static [i8],
}

const fn own(
    name: &'static str,
    steps: usize,
    a: &'static [(usize, &'static str)],
    b: &'static [(usize, &'static str)],
    bass: &'static [i8],
    blip: &'static [i8],
) -> Own {
    Own { name, steps, a, b, bass, blip }
}

const T_LOW: usize = beats::LOW;
const T_HIGH: usize = beats::HIGH;

const OWN: &[Own] = &[
    own(
        "hard trap",
        32,
        &[
            (KICK, "X......x..x.....X..x......x..x.."),
            (BASS, "X......x..x.....X..x......x....."),
            (CLAP, "........X...............X......."),
            (SNARE, "........x...............x.....--"),
            (HAT, "o.oo.o.oo33.o.oooo.o.oo4.o.o6.oo"),
            (OPEN, "..............x................."),
        ],
        &[(HAT, "o.o.33o.o.oo8.o.o.o.o.o466oo33.o"), (RIM, "...x..x....x..x....x..x...x..x.."), (OPEN, "......x...............x.........")],
        &[0, 0, 0, 3, 3, -2],
        &[],
    ),
    own(
        "soft trap",
        32,
        &[
            (KICK, "X.........x..x....x.......x....."),
            (BASS, "x.........x..x....x.......x....."),
            (SNARE, "........x...............x......."),
            (HAT, "o.o.o.o.o.ooo.o.o.o.o33.o.o.o.oo"),
            (BLIP, "x..x..x.x..x..x.x..x..x.....x..."),
        ],
        &[(CLAP, "........x...............x..o..o."), (HAT, "ooo.ooo.o33.o.o.ooo.ooo.o.o4o.oo"), (RIM, "....x.....x.........x.....x.x...")],
        &[0, 5, 5, -4, 0],
        &[0, 7, 10, 12, 10, 7, -4, 3, 7, 5],
    ),
    own(
        "rage",
        32,
        &[
            (KICK, "X..x..x...x..x..X..x..x...x.x.x."),
            (BASS, "X..x..x...x..x..X..x..x...x....."),
            (CLAP, "........X...............X.....x."),
            (HAT, "xxxxxxxxxxxxxxxxxxxx33xxxxxxxx44"),
            (CRASH, "X..............................."),
        ],
        &[(SNARE, "....x..x....x.......x..x....x.22"), (HAT, "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.")],
        &[0, 0, 0, 1, 1, 0, 0, 0, -2],
        &[],
    ),
    own(
        "drill",
        32,
        &[
            (KICK, "X..x......x......x.....x..x....."),
            (BASS, "X..x......x......x.....x..x....."),
            (SNARE, "........X...................X..."),
            (HAT, "x..x..x.x..x.33.x..x..x.x..x3..."),
            (RIM, "......o.....o........o....o....."),
        ],
        &[
            (SNARE2, "...........-..o........-..-....o"),
            (HAT, "x..x..x.x..x..x.x.33..x.x..x.55."),
            (OPEN, "..............x...............x."),
        ],
        &[0, 0, -5, 3, 3, 1],
        &[],
    ),
    own(
        "drill two",
        32,
        &[
            (KICK, "X.....x..x.......X....x...x..x.."),
            (BASS, "X.....x..x.......X....x...x....."),
            (CLAP, "........X.................X....."),
            (SNARE, "...........o..-............o..22"),
            (SHAKE, "x-ox-ox-x-ox-ox-"),
            (BLIP, "x.....x.....x...x.....x.....x..."),
        ],
        &[(HAT, "x..x..x.x..33.x.x..x..x.x..x55.."), (BELL, "....x..............x...........x")],
        &[0, 8, 7, 0, -4, -5],
        &[0, 3, 7, 8, 7, 3],
    ),
    own(
        "phonk",
        32,
        &[
            (KICK, "X..x..x...x..x..X..x..x...x....."),
            (CLAP, "....X.......X...X.......X......."),
            (SNARE, "....x.......x.......x.......x..o"),
            (HAT, "x.x.x.x.x.x.x.xx"),
            (BLIP, "x..x..x.x.x..x.xx..x..x.x.x.x..."),
        ],
        &[(CLAP, "....X.......X.......X.......X..."), (BASS, "x..x..x...x..x..x..x..x...x....."), (OPEN, "..x...x...x...x.")],
        &[0, 0, 0, 0, 3, 5, 5, 5, 3],
        &[0, 0, 3, 0, 5, 3, 0, 0, 0, 3, 0, 7, 5, 3],
    ),
    own(
        "slow phonk",
        32,
        &[
            (KICK, "X.....x...x.....X..x......x..x.."),
            (SNARE, "....X.......X.......X.......X.o."),
            (HAT, "o.oo.oo.o.oo.o3."),
            (BLIP, "x...x.x...x...x.x...x.x.x..x...."),
            (BASS, "x.....x...x.....x..x............"),
        ],
        &[(KICK, "X.....x...x..x..X..x....x.x....."), (OPEN, "......x...............x.......x."), (CLAP, "....x.......x...")],
        &[0, 0, -4, -4, -2],
        &[0, 7, 6, 3, 0, 0, 7, 8, 6, 3],
    ),
    own(
        "phonk house",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (BASS, "..xx..x...xx..x."),
            (CLAP, "....X.......X..."),
            (OPEN, "..x...x...x...x."),
            (BLIP, "x..x..x.x..x.xx."),
        ],
        &[(SNARE, "....x.......x.xx"), (RIDE, "x.x.x.x.x.x.x.x.")],
        &[0, 0, 0, 3, 3, -2],
        &[0, 0, 12, 10, 7, 3, 5],
    ),
    own(
        "jersey",
        16,
        &[
            (KICK, "X...X...X..X..X."),
            (CLAP, "....x.......x..."),
            (HAT, "..x...x...x...x."),
            (BLIP, "x..x..x.....x.x."),
            (SHAKE, "o-o-o-o-o-o-o-o-"),
        ],
        &[(SNARE, "...x..x...x..x.."), (HAT, "x.xxx.xxx.xxx.xx"), (BLIP, "x.x..x..x.x..x4.")],
        &[],
        &[0, 0, 3, 5, 3],
    ),
    own(
        "jersey two",
        32,
        &[
            (KICK, "X...X...X..X..X.X...X...X..X..X."),
            (SNARE, "........X...................X..."),
            (BASS, "x.......x.....x.x.......x..x...."),
            (HAT, "x..x..x.x..x..x."),
            (BELL, "............x...............x.x."),
        ],
        &[(CLAP, "....x.......x..."), (RIM, "..x..x..x..x..x."), (HAT, "x..x..x.x..33.x.x..x..x.x.5.5.x.")],
        &[0, 0, 3, -4, -4, -2],
        &[],
    ),
    own(
        "midwest",
        16,
        &[
            (KICK, "X.x...x.X..x..x."),
            (CLAP, "....X.......X..."),
            (SNARE, "....x..x....x.xx"),
            (HAT, "xxxxxxxxxxxxxxxx"),
            (BASS, "x.x...x.x..x..x."),
            (BLIP, "x.xx.xx.x.xx.x.."),
        ],
        &[(KICK, "X.x..x..X.x..xx."), (CLAP, "....X..x.x..X..x"), (OPEN, "..x...x...x...x.")],
        &[0, 0, 0, -2, -2, 3, 1],
        &[0, 0, 3, 3, 1, 0, 0, -2],
    ),
    own(
        "cloud",
        32,
        &[
            (KICK, "X............x..x.....x........."),
            (SNARE, "........x...............x......."),
            (HAT, "o...o...o...o.o.o...o...o.3.o..."),
            (BLIP, "....x.....x.........x.....x.x..."),
            (SHAKE, "--o---o---o---o-"),
        ],
        &[
            (RIM, "..............x........x......x."),
            (BASS, "x............x..x.....x........."),
            (CRASH, "o..............................."),
        ],
        &[0, -4, -4, -2],
        &[0, 7, 12, 14, 10],
    ),
    own(
        "afro house",
        32,
        &[
            (KICK, "X...x...X...x..."),
            (RIM, "x..x..x...x.x..."),
            (T_LOW, "......x.......xx......x...x..xx."),
            (T_HIGH, "..x..x....x..x.."),
            (SHAKE, "x-oox-oox-oox-oo"),
            (BLIP, "x.....x.....x.....x.....x......."),
        ],
        &[(OPEN, "..x...x...x...x."), (CLAP, "....x.......x..."), (MID, "...o..o.o..o..oo")],
        &[],
        &[0, 3, 7, 10, 7],
    ),
    own(
        "filter house",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (CLAP, "....x.......x..."),
            (OPEN, "..x...x...x...x."),
            (HAT, "x-ox-ox-x-ox-oxo"),
            (BASS, "x.xx..x..x.x..x."),
        ],
        &[(BLIP, "x.....x...x....."), (SHAKE, "xoxoxoxoxoxoxoxo"), (KICK, "X...X...X...X..x")],
        &[0, 0, 3, 5, 5, 7, 10],
        &[0, 3, 5],
    ),
    own(
        "acid house",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (BASS, "x.xxx.xx.xxx.xxx"),
            (CLAP, "....X.......X..."),
            (HAT, "xoxoxoxoxoxoxoxo"),
            (OPEN, "..x...x...x...x."),
        ],
        &[(T_LOW, "......x..x......"), (SNARE, "...............f"), (BELL, "x..x..x..x..x.x.")],
        &[0, 12, 0, 0, 3, 0, 12, 10, 0, 0, -2, 0],
        &[],
    ),
    own(
        "trance",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (BASS, ".xxx.xxx.xxx.xxx"),
            (OPEN, "..X...X...X...X."),
            (CLAP, "....x.......x..."),
            (BLIP, "x..x..x..x..x.x."),
        ],
        &[(RIDE, "x.x.x.x.x.x.x.x."), (SNARE, "............xxxx"), (HAT, "xoxoxoxoxoxoxoxo")],
        &[0],
        &[0, 7, 12, 3, 7, 10],
    ),
    own(
        "hard dance",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (BASS, "..x...x...x...x."),
            (CLAP, "....x.......x..."),
            (OPEN, "..x...x...x...x."),
            (BLIP, "x..xx..xx..xx.x."),
        ],
        &[(SNARE, "x...x...x.x.xxxx"), (CRASH, "X...............")],
        &[0, 0, 0, 3],
        &[0, 0, 3, 3, 5, 5, 7, 3],
    ),
    own(
        "broken four",
        16,
        &[
            (KICK, "X..x..X...x..x.."),
            (T_LOW, "...x..x..x......"),
            (RIM, "x..x..x..x..x..x"),
            (BLIP, "......x......x.."),
            (SHAKE, "x.xxx.xxx.xxx.xx"),
        ],
        &[(CLAP, "......x.......x."), (BASS, "x..x..x...x..x.."), (CRASH, "x...............")],
        &[0, 0, -1, 0, 3],
        &[0, 1],
    ),
    own(
        "minimal",
        32,
        &[
            (KICK, "x...x...x...x..."),
            (HAT, "..o...o...o...o."),
            (RIM, ".......x.....x.........x......x."),
            (BLIP, "...x..........x.....x..........."),
            (SHAKE, "-?-?-?-?-?-?-?-?"),
        ],
        &[(CLAP, "....x.......x..."), (T_HIGH, "..........x..x............x....."), (BASS, "..x..x....x..x..")],
        &[0, 0, 3, -2],
        &[0, 7, 12],
    ),
    own(
        "liquid",
        32,
        &[
            (KICK, "X.........x.....X.....x...x....."),
            (SNARE, "....X.......X.......X.......X..."),
            (SNARE2, ".......-..-....-.......-..-....."),
            (HAT, "x.xox.xox.xox.xo"),
            (BASS, "x.........x.....x.....x...x....."),
            (BLIP, "x.....x.........x..........x...."),
        ],
        &[(RIDE, "x...x...x...x..."), (SHAKE, "o-o-o-o-o-o-o-o-"), (KICK, "X..x......x.....X.........x....x")],
        &[0, 0, -4, -4, 3, -2],
        &[0, 7, 3, 10],
    ),
    own(
        "roller",
        16,
        &[
            (KICK, "X.........x....."),
            (SNARE, "....X.......X..."),
            (HAT, "xxoxxxoxxxoxxxox"),
            (BASS, "xx.xx.xx.xx.xx.x"),
            (RIM, "......o..o......"),
        ],
        &[(OPEN, "..x.......x....."), (SNARE2, ".......o.o.....o"), (KICK, "X..x......x....x")],
        &[0, 0, 0, 1, 1, 0, -2, 0],
        &[],
    ),
    own(
        "cut break",
        32,
        &[
            (KICK, "X..x..x...X..x....x..X....x.X..."),
            (SNARE, "....X..-..x.-...X..-..X..-x.2..3"),
            (HAT, "x.x.x.x.x.x.x.x.x.x.xxx.x.x.x.xx"),
            (CRASH, "X..............................."),
        ],
        &[(SNARE, "....X..x....X..x.x..X..-..X.4.6."), (RIDE, "x.x.x.x.x.x.x.x."), (BASS, "x.....x.........x.....x.....x...")],
        &[0, 0, -5, -5, 3],
        &[],
    ),
    own(
        "garage four",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (CLAP, "....x.......x..."),
            (HAT, "x-.ox-.ox-.ox-.o"),
            (OPEN, "..x...x...x...x."),
            (BASS, "x..x..x..x.x..x."),
            (RIM, "...o..o....o...."),
        ],
        &[(SNARE2, ".......o.o.....o"), (BLIP, "......x..x......")],
        &[0, 0, 12, 0, 3, 10, 7],
        &[0, 3],
    ),
    own(
        "broken garage",
        32,
        &[
            (KICK, "X.........x.....X..x......x....."),
            (SNARE, "....X.......X.......X.......X..o"),
            (HAT, "x-xox-x.x-xo.-x."),
            (BASS, "x..x......x..x..x.....x...x....."),
            (RIM, ".......o..............o..o......"),
            (BLIP, "..x...x...........x.......x....."),
        ],
        &[(KICK, "X.....x...x.....X..x......x..x.."), (SHAKE, "o-oxo-oxo-oxo-ox"), (OPEN, "..............x...............x.")],
        &[0, 12, 0, -4, 8, -2, 10],
        &[0, 3, 7, 5],
    ),
    own(
        "splinters",
        32,
        &[
            (KICK, "X.xx..X.x..X....X.X..xx...X.x..."),
            (SNARE, "....X.4...X..x.8..X...X.X.33X..6"),
            (HAT, "x2x3x.x4x.x2x.x.x3x.x.x5x.x.x8x."),
            (BLIP, "...4.........6......8..........2"),
        ],
        &[(CLAP, "....X...2...X...4...X...6...X..."), (OPEN, "..x...x...x...x."), (HAT, "8.4.8.4.6.3.6.3.")],
        &[],
        &[0, 12, 7, -12],
    ),
    own(
        "hall step",
        32,
        &[
            (KICK, "X.....x............x......x....."),
            (SNARE, "........X...............X......."),
            (BASS, "x.x.x...x..x..x.x.x.x...x..x..xx"),
            (RIM, "...o.....o...o.....o.....o...o.."),
            (HAT, "x..o..x..o..x.o."),
        ],
        &[(BLIP, "........x...............x......."), (OPEN, "....x.......x..."), (SHAKE, "o.oo.oo.o.oo.oo.")],
        &[0, 0, 0, -2, 1, 0],
        &[0, 7],
    ),
    own(
        "boom bap",
        32,
        &[
            (KICK, "X..x....x.x....xX.......x.x....."),
            (SNARE, "....X..-....X.......X..-....X..."),
            (HAT, "x.x.x.x.x.xxx.x.x.x.x.x.x.x.x.xo"),
            (BASS, "x..x....x.x.....x.......x.x....."),
        ],
        &[
            (KICK, "X..x....x.x....xX.......xxx..x.."),
            (OPEN, "......x...............x........."),
            (BLIP, "x..................x............"),
        ],
        &[0, 0, 3, 5, -5, -2, 0],
        &[0, 5],
    ),
    own(
        "lofi",
        32,
        &[
            (KICK, "X......xx.......X..x....x......."),
            (SNARE, "....x.......x..-....x.......x..."),
            (HAT, "o.o-o.o-o.o-o.oo"),
            (BLIP, "x.......x.....x...x.....x......."),
            (SHAKE, "--------"),
        ],
        &[(RIM, "....x.....-.x..."), (BASS, "x......x........x..x....x......."), (RIDE, "o...o...o...o...")],
        &[0, 0, 5, 3, -2],
        &[0, 10, 7, 3, 5],
    ),
    own(
        "slow tape",
        32,
        &[
            (KICK, "X.......x.x.......x.x.....x....."),
            (CLAP, "....x.......x..."),
            (HAT, "o-o-o-ooo-o-o-o-o-o-ooo.o-o-3-o-"),
            (BASS, "x.......x.x.......x.x..........."),
            (BELL, "............o...............o.o."),
        ],
        &[(SNARE, "....o..-....o..-....o.......o22."), (OPEN, "......o.........")],
        &[0, 3, 5, 7, 5],
        &[],
    ),
    own(
        "new swing",
        16,
        &[
            (KICK, "X..x..x..x.x...."),
            (SNARE, "....X.......X..o"),
            (CLAP, "....x.......x..."),
            (HAT, "xoxoxoxoxoxoxoxo"),
            (BLIP, "x.....x...x..x.."),
            (BASS, "x..x..x..x.x...."),
        ],
        &[(KICK, "X.x...x..x.x..x."), (OPEN, "......x.......x."), (T_HIGH, ".............xx.")],
        &[0, 0, 3, 5, 0],
        &[0, 7, 5, 3],
    ),
    own(
        "bounce",
        32,
        &[
            (KICK, "X.....x.x......xX..x..x.x......."),
            (CLAP, "....X.......X..."),
            (HAT, "x.xxx.x.x.xxx.x."),
            (BASS, "x.....x.x......xx..x..x.x......."),
            (BLIP, "x...............x......x........"),
            (BELL, "..x...x...x...x."),
        ],
        &[(SNARE2, "..............oo.............o3."), (OPEN, "......x.......x.")],
        &[0, 0, 0, -2, -4, -4, -2, 0],
        &[12, 12, 10],
    ),
    own(
        "afrobeats",
        32,
        &[
            (KICK, "X..x..x...x.....X.....x...x....."),
            (RIM, "x..x..x...x.x..."),
            (SNARE, "......o.....x.........o.....x..o"),
            (SHAKE, "x-ox-ox-ox-ox-ox"),
            (BASS, "x..x......x..x..x.....x...x....."),
            (BLIP, "..x...x...............x.....x..."),
        ],
        &[(T_HIGH, "..........x.xx............x..x.."), (HAT, "..x...x...x...x."), (OPEN, "......x.......x.")],
        &[0, 0, 5, 3, -4, -4, -2],
        &[0, 3, 7, 5],
    ),
    own(
        "log piano",
        32,
        &[
            (KICK, "x...x...x...x..."),
            (BASS, "......x..x.x..x.......x..x..x.xx"),
            (SHAKE, "x-xox-xox-xox-xo"),
            (RIM, "..x...x....x..x."),
            (BLIP, "x.....x..........x.....x........"),
        ],
        &[(CLAP, "....x.......x..."), (OPEN, "..x...x...x...x."), (BASS, "x..x..x..x.x..x.....x.x..x..xxxx")],
        &[0, 0, 12, 7, 0, 0, -2, 3, 3, 0, 5],
        &[0, 7, 10, 3],
    ),
    own(
        "dembow",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (SNARE, "...x..x....x..x."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (BASS, "x..x..x.x..x..x."),
            (RIM, "...o..o....o..oo"),
        ],
        &[(CLAP, "...x..x....x..x."), (T_LOW, "............x.xx"), (BLIP, "x.....x.........")],
        &[0, 0, 0, -4, -4, -2],
        &[0, 7],
    ),
    own(
        "fast dembow",
        16,
        &[
            (KICK, "X..xX...X..xX..."),
            (SNARE, "...X..X....X..X."),
            (BLIP, "x.x...x.x.x...x."),
            (T_HIGH, "..x..x....x..x.."),
            (SHAKE, "xxxxxxxxxxxxxxxx"),
        ],
        &[(SNARE2, "...x..x.4..x..6."), (CRASH, "X..............."), (BASS, "x...x...x...x...")],
        &[0, 0, 3, -2],
        &[0, 0, 12, 0, 7, 12],
    ),
    own(
        "baile",
        16,
        &[
            (KICK, "X..x..X...x.x..."),
            (CLAP, "...x..x....x.x.."),
            (BLIP, "x..x..x.x..x.x.."),
            (T_LOW, "x..x..x...x.x..x"),
            (HAT, "..x...x...x...x."),
        ],
        &[(SNARE, "...X..X....X.X.."), (T_HIGH, "..xx..xx..x.x.x."), (KICK, "X..x..X...x.x.xx")],
        &[],
        &[0, 0, 5, 0, 3, 0],
    ),
    own(
        "slow couples",
        16,
        &[
            (KICK, "X...x...x...x..."),
            (RIM, "...x..x....x..x."),
            (SHAKE, "o--oo--oo--oo--o"),
            (BASS, "x..x..x.x..x..x."),
            (T_HIGH, "..............xx"),
            (BLIP, "x.....x......x.."),
        ],
        &[(CLAP, "....x.......x..."), (HAT, "..x...x...x...x."), (T_LOW, "......x.......x.")],
        &[0, 0, 7, 5, 5, 3],
        &[0, 7, 10],
    ),
    own(
        "nine eighths",
        18,
        &[
            (KICK, "X...x...x...X....."),
            (SNARE, "..o...o...o...x.xx"),
            (T_HIGH, "..xx..xx..xx..x.x."),
            (SHAKE, "x.x.x.x.x.x.x.x.x."),
            (BLIP, "x...x.x...x.x..x.."),
        ],
        &[(CLAP, "............X..X.."), (HAT, "xxxxxxxxxxxxxxxxxx"), (KICK, "X...x...x.x.X..x..")],
        &[],
        &[0, 1, 4, 5, 4, 1, 0],
    ),
    own(
        "soca",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (SNARE, "...x..x.x.x...x."),
            (HAT, "..x...x...x...x."),
            (BELL, "x.xx.xx.x.xx.xx."),
            (BASS, "x..x..x.x..x..x."),
        ],
        &[(CLAP, "....x.......x..."), (T_LOW, "..............xx"), (T_HIGH, "..........xx....")],
        &[0, 0, 5, 7, 7, 5],
        &[],
    ),
    own(
        "tabla loop",
        32,
        &[
            (KICK, "X.....x.......x.X......."),
            (T_LOW, "x..x......x...x...x....."),
            (T_HIGH, "..xx.xx.x..xx.xx.x2x..xx"),
            (RIM, "....x.x.....x..x"),
            (BLIP, "x.......x.......x...x..."),
            (SHAKE, "o.oo"),
        ],
        &[(CLAP, "....x.......x..."), (MID, "x..x..x..x..x..x3.x.x.4.x.x.6.8.")],
        &[],
        &[0, 1, 4, 7],
    ),
    own(
        "slow love",
        32,
        &[
            (KICK, "X......x..x.....X.....x...x..x.."),
            (SNARE, "........X...............X......."),
            (CLAP, "....o.......o..."),
            (HAT, "o-o-o-oo-o-o3-o-o-o-oo33o-o-o-6-"),
            (BASS, "x......x..x.....x.....x........."),
            (BLIP, "x.....x.....x..........x........"),
        ],
        &[(RIM, "..x..x....x..x.."), (SHAKE, "--o---o---o---o-"), (OPEN, "..............x.")],
        &[0, 0, -2, -4, 3],
        &[14, 10, 7, 3],
    ),
    own(
        "snaps",
        32,
        &[
            (KICK, "X.........x.....X..x............"),
            (CLAP, "....x.......x..."),
            (BASS, "x.........x.....x..x............"),
            (HAT, "................o.o.o.o.o.o.3.o."),
        ],
        &[(RIM, "..o..o......o..o"), (BLIP, "x.....x...x.....x.....x..x......")],
        &[0, 7, 5, 3],
        &[0, 7, 12, 10, 3, 7],
    ),
    own(
        "glossy",
        32,
        &[
            (KICK, "X...X...X...X..."),
            (CLAP, "....X.......X..."),
            (HAT, "x.xxx.xxx.xxx.xx"),
            (BASS, "x.xx.x.xx.xx.x.x"),
            (BLIP, "x..x..x.x..x..x....x..x.x..x...."),
            (OPEN, "..............x."),
        ],
        &[(SNARE, "....x.......x.......x.......x2x4"), (CRASH, "X..............................."), (T_HIGH, "......x...x.....")],
        &[0, 0, 0, 5, 5, 5, 7, 7, 3],
        &[0, 7, 12, 3, 7, 10],
    ),
    own(
        "neon",
        16,
        &[
            (KICK, "X.......X.x....."),
            (SNARE, "....X.......X..."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (BASS, "x.x.x.x.x.x.x.x."),
            (BLIP, "x.x.xx.x.x.xx.x."),
        ],
        &[(T_LOW, "..............xx"), (T_HIGH, "............xx.."), (CRASH, "x...............")],
        &[0, 0, 12, 0, 0, 0, 12, 10],
        &[0, 3, 7, 10, 12, 10, 7, 3],
    ),
    own(
        "machine rock",
        32,
        &[
            (KICK, "X.x.....X.x.....X.x...x.X......."),
            (SNARE, "....X.......X..."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (CRASH, "X..............................."),
            (BASS, "x.x.x.x.x.x.x.x."),
        ],
        &[(RIDE, "x.x.x.x.x.x.x.x."), (HAT, ""), (T_HIGH, "........................xx......"), (T_LOW, "............................xxxx")],
        &[0, 0, 0, 0, 3, 3, 5, 5],
        &[],
    ),
    own(
        "machine funk",
        32,
        &[
            (KICK, "X.x...x...x..x..X.x....x..x....."),
            (SNARE, "....X..-.-..X..-....X..-.o..X-.-"),
            (HAT, "xoxoxoxxxoxoxoxo"),
            (OPEN, "..............x."),
            (BASS, "x.x..x....x..xx.x.x....x..x..x.."),
            (BELL, "x...x...x...x..."),
        ],
        &[(CLAP, "....x.......x..."), (T_HIGH, ".........x.x....")],
        &[0, 0, 12, 10, 0, 3, 5, 0, 12, 7],
        &[],
    ),
    own(
        "big drums",
        32,
        &[
            (KICK, "X.......x.......X.......x.x....."),
            (T_LOW, "X..x..x.x..x..x.X..x..x.x.x.xxxx"),
            (MID, "..x.x..x..x.x..x"),
            (CRASH, "X..............................."),
        ],
        &[(T_HIGH, ".xx..xx..xx..xx.xx.xx.xx.x.xxxxx"), (SNARE, "....x.......x..."), (BASS, "x...............x...............")],
        &[0, -2],
        &[],
    ),
    own(
        "clockwork",
        32,
        &[
            (KICK, "x...............x..........x...."),
            (RIM, "x...o...x...o..."),
            (HAT, "o-o-o-o-o-o-o-o-"),
            (BLIP, "x..x..x..x..x...x..x..x..x..x..."),
        ],
        &[(T_LOW, "x.......x.......x.......x...x.x."), (SHAKE, "xoooxoooxoooxooo"), (CRASH, "................x...............")],
        &[],
        &[0, 0, 0, 0, 0, 1, 1, 1, 1, 0],
    ),
    own(
        "heartbeat",
        32,
        &[
            (KICK, "X..x............X..x............"),
            (BASS, "x..............................."),
            (SHAKE, "........o...............o......."),
            (BELL, "................o..............."),
        ],
        &[
            (T_LOW, "........x..x............x..x...."),
            (BLIP, "....x.......x.......x.......x..."),
            (RIDE, "x...............x..............."),
        ],
        &[0],
        &[0, 1, 0, -1],
    ),
    own(
        "march",
        32,
        &[
            (KICK, "X.......X.......X.......X...X..."),
            (SNARE, "x.33x.x.x.33x.33x.33x.x.x.x.4.6."),
            (T_LOW, "X.....x.X.....x."),
            (CLAP, "....x.......x..."),
        ],
        &[(CRASH, "X...............X..............."), (MID, "..x.xx.x..x.xx.x"), (BELL, "x.......x.......")],
        &[],
        &[],
    ),
    own(
        "data",
        24,
        &[
            (KICK, "X.....x..x..X..x......x."),
            (SNARE, "......X...........X....2"),
            (HAT, "x?x?x3x?x?x5"),
            (BLIP, "x.xx.x.xxx.x.xx.x.x4.x.x"),
            (RIM, "..?.?..?..??.?..?"),
        ],
        &[(CLAP, "......x.....4.....x...6."), (OPEN, "...x.....x.....x.....x..")],
        &[],
        &[0, 12, 24, 7, -12, 19, 3, 0],
    ),
    own(
        "drips",
        20,
        &[
            (KICK, "x.......x...x......."),
            (BLIP, "x..x....x.x....x..x."),
            (T_HIGH, "..x...x..x......x..."),
            (SNARE, "..........x........."),
            (SHAKE, "-.-.-"),
        ],
        &[(BELL, "x.........x........."), (T_LOW, ".....x.........x....")],
        &[],
        &[0, 7, 14, 5, 12, 19, 2],
    ),
    own(
        "breathing",
        16,
        &[
            (KICK, "X.....x...x....."),
            (SNARE, "....X.......X..."),
            (HAT, "x.x.xxx.x.x.x.xx"),
            (OPEN, "..x.......x....."),
            (BLIP, "x.....x........."),
        ],
        &[(CLAP, "....x..x....x..."), (T_HIGH, "...x..x..x....x.")],
        &[],
        &[0, 5],
    ),
];

/// Both parts of a beat, from the list above or from `beats.rs`.
fn both_parts(name: &str) -> (Vec<f32>, Vec<f32>) {
    let Some(b) = OWN.iter().find(|b| b.name == name) else { return beats::tables(name) };
    let lay = |t: &mut Vec<f32>, lanes: &[(usize, &str)]| {
        for (pad, text) in lanes {
            t[pad * STEPS..(pad + 1) * STEPS].fill(0.0);
            // A short line goes on until the pattern ends.
            write(t, *pad, &text.chars().cycle().take(if text.is_empty() { 0 } else { b.steps }).collect::<String>());
        }
    };
    let mut first = vec![0.0; SIZE];
    first[LEN] = b.steps as f32;
    lay(&mut first, b.a);
    let mut second = first.clone();
    lay(&mut second, b.b);
    for t in [&mut first, &mut second] {
        melody(t, BASS, b.bass);
        melody(t, BLIP, b.blip);
        // Accents of steps that part B has taken away.
        for i in 0..STEPS {
            if (0..PADS).all(|p| Step::read(t[p * STEPS + i]).vel != 127) {
                t[ACCENTS * STEPS + i] = 0.0;
            }
        }
    }
    (first, second)
}

/// A long low drum on the pad of the bass, which plays the line of the beat.
const EIGHT: [f32; 6] = [0.0, 0.72, 0.35, 0.35, 0.0, 0.15];

/// Short punch, snapping snare, thin metal and a long low drum for the line.
fn trap() -> Kit {
    round()
        .v(KICK, HARD, [1.0, 0.30, 0.85, 0.35, 0.1, 0.35])
        .v(BASS, DEEP, EIGHT)
        .v(SNARE, SNARES, [5.0, 0.28, 0.85, 0.7, 0.5, 0.35])
        .v(CLAP, HANDS, [3.0, 0.38, 0.6, 0.6, 0.25, 0.2])
        .v(SNARE2, STICK, [9.0, 0.2, 0.8, 0.5, 0.3, 0.2])
        .v(HAT, METAL, [5.0, 0.08, 0.55, 0.75, 0.15, 0.6])
        .v(OPEN, METAL, [5.0, 0.42, 0.3, 0.7, 0.15, 0.6])
        .v(RIM, BAR, [17.0, 0.18, 0.9, 0.2, 0.05, 0.5])
        .v(BLIP, BAR, [12.0, 0.45, 0.35, 0.3, 0.0, 0.5])
        .v(BELL, FM, [19.0, 0.45, 0.5, 0.4, 0.0, 0.0])
        .v(T_LOW, DEEP, [7.0, 0.35, 0.4, 0.3, 0.0, 0.6])
        .v(MID, DEEP, [12.0, 0.3, 0.4, 0.3, 0.0, 0.6])
        .v(T_HIGH, DEEP, [19.0, 0.25, 0.4, 0.3, 0.0, 0.6])
        .v(SHAKE, SHAKER, [6.0, 0.1, 0.3, 0.7, 0.3, 0.0])
        .set(&[(PRESS, 0.35)])
        .base()
}

/// Bright and exact, like a record of today: click, layered clap, airy metal.
fn clean() -> Kit {
    hard()
        .v(KICK, HARD, [0.0, 0.34, 0.6, 0.15, 0.05, 0.4])
        .v(SNARE, SNARES, [1.0, 0.34, 0.7, 0.6, 0.5, 0.2])
        .v(CLAP, HANDS, [1.0, 0.42, 0.7, 0.7, 0.3, 0.3])
        .v(HAT, HISS, [22.0, 0.10, 0.4, 0.8, 0.3, 0.6])
        .v(OPEN, HISS, [20.0, 0.38, 0.2, 0.75, 0.3, 0.6])
        .v(SHAKE, SHAKER, [2.0, 0.2, 0.4, 0.6, 0.5, 0.1])
        .v(BASS, LINE, [0.0, 0.3, 0.25, 0.3, 0.05, 0.4])
        .v(BLIP, FM, [12.0, 0.4, 0.3, 0.2, 0.0, 0.0])
        .v(CRASH, CYMBAL, [1.0, 0.7, 0.5, 0.6, 0.3, 0.6])
        .base()
}

/// Large skins in a large room.
fn giant() -> Kit {
    hands()
        .v(KICK, TOM, [-17.0, 0.62, 0.8, 0.3, 0.3, 0.3])
        .v(T_LOW, TOM, [-9.0, 0.58, 0.8, 0.25, 0.35, 0.2])
        .v(MID, TOM, [-4.0, 0.52, 0.8, 0.25, 0.35, 0.2])
        .v(T_HIGH, TOM, [2.0, 0.46, 0.85, 0.3, 0.35, 0.2])
        .v(SNARE, SNARES, [-7.0, 0.5, 0.8, 0.3, 0.7, 0.1])
        .v(CLAP, STICK, [-12.0, 0.4, 1.0, 0.8, 0.6, 0.2])
        .v(CRASH, CYMBAL, [-9.0, 0.9, 0.3, 0.3, 0.5, 0.4])
        .every(&[(K::ROOM, 0.4)])
        .set(&[(ROOM_SIZE, 0.95), (ROOM_DECAY, 3.6), (PRESS, 0.5), (HUMAN, 0.25)])
        .base()
}

/// The kits of the second round.
fn more() -> Vec<Preset> {
    let mut out = Vec::new();

    let b = "Trap, drill and phonk";
    out.extend([
        trap().beat("hard trap").named(b, "Trap kit", 3.3),
        room(trap(), &[SNARE, BLIP, RIM], 0.4)
            .v(KICK, ROUND, [-10.0, 0.4, 0.4, 0.2, 0.1, 0.4])
            .v(BASS, DEEP, [0.0, 0.6, 0.1, 0.05, 0.0, 0.05])
            .v(SNARE, STICK, [4.0, 0.25, 0.4, 0.5, 0.5, 0.1])
            .v(HAT, SHAKER, [12.0, 0.03, 0.1, 0.9, 0.2, 0.0])
            .v(BLIP, FM, [12.0, 0.65, 0.2, 0.35, 0.0, 0.0])
            .beat("soft trap")
            .set(&[(ROOM_DECAY, 1.8)])
            .named(b, "Soft bells", 5.2),
        trap()
            .v(KICK, HARD, [0.0, 0.4, 1.0, 0.8, 0.2, 0.5])
            .v(BASS, DEEP, [0.0, 0.7, 0.8, 1.0, 0.1, 0.2])
            .v(CLAP, CHIP, [7.0, 0.4, 0.0, 0.2, 0.95, 0.4])
            .v(HAT, GLASS, [10.0, 0.06, 0.8, 0.9, 0.7, 0.7])
            .some(&[KICK, BASS, CLAP], &[(K::DRIVE, 0.85), (K::KIND, TIGHT)])
            .set(&[(HEAT, 0.7), (PRESS, 0.7), (DUCK, 0.5), (DUCK_TIME, 0.12)])
            .beat("rage")
            .named(b, "Rage kit", 4.5),
        room(trap(), &[SNARE, RIM], 0.22)
            .v(BASS, DEEP, [0.0, 0.74, 0.5, 0.6, 0.0, 0.5])
            .v(SNARE, STICK, [-1.0, 0.4, 0.9, 0.7, 0.6, 0.4])
            .v(SNARE2, SNARES, [9.0, 0.18, 0.5, 0.6, 0.4, 0.2])
            .v(RIM, BAR, [10.0, 0.25, 0.7, 0.4, 0.1, 0.3])
            .v(HAT, METAL, [9.0, 0.05, 0.7, 0.9, 0.1, 0.7])
            .beat("drill")
            .named(b, "Drill kit", 2.2),
        room(trap(), &[CLAP, BLIP, BELL], 0.55)
            .v(KICK, DEEP, [3.0, 0.3, 0.9, 0.5, 0.2, 0.7])
            .v(BASS, DIGITAL, [-2.0, 0.75, 0.2, 0.5, 0.0, 0.1])
            .v(CLAP, SNARES, [-3.0, 0.42, 0.7, 0.4, 0.7, 0.2])
            .v(SNARE, STICK, [7.0, 0.15, 0.9, 0.6, 0.4, 0.2])
            .v(BLIP, BAR, [0.0, 0.7, 0.3, 0.9, 0.0, 0.5])
            .v(SHAKE, HISS, [15.0, 0.06, 0.0, 0.7, 0.4, 0.3])
            .every(&[(K::FILTER, LOW), (K::CUT, 6800.0)])
            .set(&[(ROOM_DECAY, 2.8), (ROOM_TONE, 2600.0)])
            .beat("drill two")
            .named(b, "Drill after midnight", 4.9),
        trap()
            .v(KICK, DEEP, [0.0, 0.6, 1.0, 0.9, 0.2, 0.5])
            .v(BLIP, COWBELL, [0.0, 0.35, 0.7, 0.6, 0.05, 0.5])
            .v(HAT, METAL, [0.0, 0.12, 0.5, 0.5, 0.4, 0.5])
            .v(BASS, DEEP, [0.0, 0.55, 0.3, 0.9, 0.0, 0.1])
            .some(&[KICK, CLAP, BLIP, SNARE], &[(K::DRIVE, 0.55), (K::KIND, CRUSH)])
            .set(&[(HEAT, 0.8), (PRESS, 0.6)])
            .beat("phonk")
            .named(b, "Phonk kit", 1.0),
        worn()
            .v(BLIP, COWBELL, [-5.0, 0.5, 0.4, 0.3, 0.2, 0.3])
            .v(BASS, DEEP, [0.0, 0.75, 0.2, 0.4, 0.1, 0.1])
            .v(CLAP, HANDS, [-3.0, 0.5, 0.5, 0.3, 0.6, 0.6])
            .every(&[(K::CUT, 3000.0)])
            .on(BLIP, &[(K::ROOM, 0.4)])
            .set(&[(SWING, 0.56), (DRIFT, 0.9), (HEAT, 0.6), (ROOM_DECAY, 1.5)])
            .beat("slow phonk")
            .named(b, "Cassette from the trunk", 1.4),
        trap()
            .v(KICK, HARD, [0.0, 0.5, 1.0, 0.9, 0.2, 0.6])
            .v(BLIP, COWBELL, [7.0, 0.22, 0.9, 0.9, 0.1, 0.6])
            .v(BASS, LINE, [0.0, 0.3, 0.7, 0.5, 0.3, 0.3])
            .some(&[KICK, BASS, BLIP], &[(K::DRIVE, 0.75), (K::KIND, TIGHT)])
            .set(&[(DUCK, 0.6), (PRESS, 0.7), (HEAT, 0.6)])
            .beat("phonk house")
            .named(b, "Phonk at full speed", 4.6),
        trap()
            .v(KICK, HARD, [3.0, 0.32, 0.9, 0.5, 0.2, 0.3])
            .v(BLIP, MOUTH, [12.0, 0.15, 0.9, 0.7, 0.3, 0.4])
            .v(HAT, SHAKER, [7.0, 0.08, 0.6, 0.8, 0.4, 0.0])
            .on(KICK, &[(K::DRIVE, 0.35)])
            .set(&[(PRESS, 0.6), (SWING, 0.53)])
            .beat("jersey")
            .named(b, "Jersey club kit", 6.1),
        room(trap(), &[SNARE, BELL], 0.35)
            .v(KICK, DEEP, [5.0, 0.32, 0.9, 0.5, 0.1, 0.5])
            .v(SNARE, STICK, [-4.0, 0.45, 1.0, 0.5, 0.7, 0.3])
            .v(BELL, GLASS, [0.0, 0.6, 0.5, 0.2, 0.0, 0.2])
            .v(RIM, STICK, [14.0, 0.08, 0.9, 0.2, 0.1, 0.0])
            .set(&[(PRESS, 0.5), (DUCK, 0.3)])
            .beat("jersey two")
            .named(b, "Club with sliding lows", 2.9),
        trap()
            .v(KICK, HARD, [2.0, 0.24, 0.9, 0.6, 0.3, 0.2])
            .v(CLAP, HANDS, [6.0, 0.26, 0.9, 0.8, 0.2, 0.0])
            .v(BASS, LINE, [0.0, 0.35, 0.2, 0.1, 0.0, 0.7])
            .v(BLIP, CHIP, [12.0, 0.2, 0.3, 0.6, 0.0, 0.0])
            .v(HAT, METAL, [7.0, 0.04, 0.9, 0.6, 0.1, 0.6])
            .beat("midwest")
            .named(b, "Midwest bounce", 5.1),
        room(trap(), &[SNARE, HAT, BLIP, RIM, OPEN, SHAKE], 0.6)
            .v(KICK, DEEP, [0.0, 0.68, 0.2, 0.1, 0.0, 0.2])
            .v(SNARE, HISS, [1.0, 0.4, 0.1, 0.4, 0.3, 0.3])
            .v(BLIP, GLASS, [-12.0, 0.75, 0.3, 0.15, 0.0, 0.1])
            .set(&[(ROOM_DECAY, 5.0), (ROOM_SIZE, 0.85), (ROOM_TONE, 4000.0), (DRIFT, 0.5)])
            .beat("cloud")
            .named(b, "Kit in a cloud", 4.6),
    ]);

    let b = "House and techno";
    out.extend([
        room(hands(), &[RIM, T_LOW, MID, T_HIGH, BLIP], 0.3)
            .v(KICK, HARD, [-2.0, 0.42, 0.3, 0.1, 0.0, 0.3])
            .v(BLIP, BAR, [0.0, 0.5, 0.3, 0.15, 0.0, 0.5])
            .v(OPEN, METAL, [3.0, 0.4, 0.1, 0.4, 0.2, 0.5])
            .set(&[(HUMAN, 0.3), (DUCK, 0.2), (SWING, 0.54), (ROOM_DECAY, 1.8)])
            .beat("afro house")
            .named(b, "Drums before sunrise", 7.0),
        clean()
            .every(&[(K::FILTER, LOW), (K::CUT, 2200.0), (K::PEAK, 0.6)])
            .on(KICK, &[(K::CUT, 900.0), (K::PEAK, 0.1)])
            .v(BASS, LINE, [0.0, 0.32, 0.6, 0.5, 0.1, 0.4])
            .v(BLIP, FM, [12.0, 0.5, 0.6, 0.5, 0.1, 0.0])
            .set(&[(DUCK, 0.7), (DUCK_TIME, 0.22), (PRESS, 0.6), (HEAT, 0.5)])
            .beat("filter house")
            .named(b, "Behind the filter", 6.5),
        hard()
            .v(BASS, LINE, [0.0, 0.25, 0.95, 0.1, 0.85, 0.3])
            .on(BASS, &[(K::DRIVE, 0.6), (K::KIND, TIGHT)])
            .v(KICK, DEEP, [2.0, 0.42, 0.7, 0.3, 0.05, 0.4])
            .v(HAT, METAL, [2.0, 0.1, 0.4, 0.5, 0.0, 0.5])
            .set(&[(SWING, 0.53)])
            .beat("acid house")
            .named(b, "Acid basement", 3.2),
        echo(clean(), &[BLIP, CLAP], 0.45)
            .v(BASS, LINE, [0.0, 0.18, 0.4, 0.4, 0.2, 0.2])
            .v(BLIP, CHIP, [12.0, 0.35, 0.2, 0.7, 0.0, 0.0])
            .v(KICK, HARD, [1.0, 0.36, 0.7, 0.4, 0.0, 0.5])
            .set(&[(ECHO_TIME, 4.0), (ECHO_BACK, 0.5), (DUCK, 0.6), (PRESS, 0.5)])
            .beat("trance")
            .named(b, "Lasers at two", 6.4),
        iron()
            .v(KICK, HARD, [4.0, 0.55, 1.0, 1.0, 0.4, 0.9])
            .on(KICK, &[(K::DRIVE, 1.0), (K::KIND, FOLD)])
            .v(BASS, DEEP, [0.0, 0.4, 0.0, 1.0, 0.1, 0.0])
            .on(BASS, &[(K::DRIVE, 0.8), (K::KIND, TIGHT), (K::FADE, 0.35)])
            .v(BLIP, CHIP, [0.0, 0.3, 0.2, 0.9, 0.0, 0.0])
            .v(OPEN, HISS, [16.0, 0.35, 0.3, 0.7, 0.3, 0.5])
            .set(&[(PRESS, 0.8), (DUCK, 0.6)])
            .beat("hard dance")
            .named(b, "Hard dance hall", 4.3),
        room(hands(), &[BLIP, CRASH, CLAP], 0.6)
            .v(KICK, HARD, [-4.0, 0.5, 0.9, 0.7, 0.1, 0.6])
            .v(T_LOW, DEEP, [5.0, 0.3, 0.6, 0.5, 0.1, 0.8])
            .v(BLIP, MOUTH, [-5.0, 0.5, 0.4, 0.2, 0.3, 0.8])
            .v(BASS, DIGITAL, [-1.0, 0.5, 0.0, 0.7, 0.1, 0.2])
            .set(&[(ROOM_DECAY, 3.4), (ROOM_TONE, 1800.0), (PRESS, 0.6)])
            .beat("broken four")
            .named(b, "Broken four", 6.5),
        echo(small(), &[BLIP, RIM], 0.35)
            .v(KICK, ROUND, [-9.0, 0.3, 0.5, 0.0, 0.0, 0.4])
            .v(BLIP, ZAP, [12.0, 0.2, 0.4, 0.3, 0.1, 0.3])
            .v(CLAP, HISS, [9.0, 0.12, 0.3, 0.6, 0.0, 0.2])
            .v(BASS, FM, [-12.0, 0.25, 0.3, 0.1, 0.0, 0.0])
            .set(&[(ECHO_TIME, 1.0), (ECHO_BACK, 0.45), (SAME, 0.0)])
            .beat("minimal")
            .named(b, "Tin and thread", 14.0),
    ]);

    let b = "Hip-hop and trap";
    out.extend([
        worn()
            .v(KICK, DEEP, [1.0, 0.3, 0.9, 0.6, 0.5, 0.2])
            .v(SNARE, SNARES, [1.0, 0.33, 1.0, 0.45, 0.6, 0.1])
            .v(BASS, LINE, [0.0, 0.35, 0.05, 0.1, 0.0, 0.5])
            .every(&[(K::CUT, 11_000.0)])
            .set(&[(SWING, 0.58), (PRESS, 0.7), (HUMAN, 0.2)])
            .beat("boom bap")
            .named(b, "Boom bap kit", 4.9),
        room(worn(), &[SNARE, RIM, BLIP], 0.3)
            .v(KICK, TOM, [-13.0, 0.25, 0.3, 0.1, 0.4, 0.3])
            .v(SNARE, HISS, [-1.0, 0.25, 0.2, 0.3, 0.5, 0.1])
            .v(BLIP, BAR, [0.0, 0.6, 0.15, 0.25, 0.0, 0.5])
            .v(SHAKE, HISS, [10.0, 0.5, 0.0, 0.2, 0.9, 0.0])
            .on(SHAKE, &[(K::LEVEL, -14.0)])
            .every(&[(K::CUT, 2600.0)])
            .set(&[(SWING, 0.61), (HUMAN, 0.6), (DRIFT, 1.0), (HEAT, 0.6)])
            .beat("lofi")
            .named(b, "Rain on the window", 7.8),
        worn()
            .v(KICK, DEEP, [-1.0, 0.5, 0.4, 0.5, 0.3, 0.2])
            .v(CLAP, HANDS, [-5.0, 0.55, 0.2, 0.2, 0.7, 0.8])
            .v(BELL, GLASS, [-7.0, 0.5, 0.2, 0.2, 0.1, 0.1])
            .some(&METALS, &[(K::DRIVE, 0.6), (K::KIND, CRUSH), (K::CUT, 5000.0)])
            .set(&[(SWING, 0.63), (HUMAN, 0.5), (HEAT, 0.8), (DRIFT, 0.8)])
            .beat("slow tape")
            .named(b, "Loop on worn tape", 3.5),
        room(clean(), &[SNARE, CLAP, T_HIGH], 0.5)
            .v(SNARE, SNARES, [2.0, 0.42, 1.0, 0.7, 0.7, 0.3])
            .v(BLIP, FM, [0.0, 0.4, 0.8, 0.5, 0.2, 0.0])
            .v(HAT, METAL, [3.0, 0.1, 0.6, 0.6, 0.1, 0.5])
            .set(&[(SWING, 0.64), (ROOM_DECAY, 0.5), (ROOM_SIZE, 0.6), (PRESS, 0.5)])
            .beat("new swing")
            .named(b, "Swing with a gated snare", 7.3),
        round()
            .v(KICK, DEEP, [2.0, 0.48, 0.7, 0.4, 0.0, 0.4])
            .v(CLAP, HANDS, [1.0, 0.45, 0.9, 0.6, 0.4, 0.4])
            .v(BASS, LINE, [0.0, 0.5, 0.15, 0.05, 0.0, 1.0])
            .v(BLIP, ZAP, [12.0, 0.7, 0.0, 0.0, 0.0, 0.05])
            .v(BELL, SHAKER, [0.0, 0.25, 0.7, 0.9, 0.2, 0.0])
            .on(BLIP, &[(K::LEVEL, -8.0), (K::ECHO, 0.25)])
            .set(&[(SWING, 0.55)])
            .beat("bounce")
            .named(b, "Low rider", 3.3),
    ]);

    let b = "Breaks and bass";
    out.extend([
        room(clean(), &[SNARE, BLIP, RIDE], 0.3)
            .v(KICK, HARD, [3.0, 0.24, 0.7, 0.2, 0.15, 0.2])
            .v(SNARE, SNARES, [4.0, 0.3, 0.8, 0.55, 0.6, 0.15])
            .v(BASS, DEEP, [0.0, 0.55, 0.0, 0.15, 0.0, 0.0])
            .v(BLIP, FM, [12.0, 0.7, 0.25, 0.3, 0.0, 0.0])
            .set(&[(PRESS, 0.5), (ROOM_DECAY, 2.0), (HUMAN, 0.15)])
            .beat("liquid")
            .named(b, "Liquid drums", 7.5),
        hard()
            .v(KICK, HARD, [2.0, 0.25, 0.95, 0.6, 0.2, 0.2])
            .v(SNARE, SNARES, [3.0, 0.26, 1.0, 0.8, 0.55, 0.35])
            .v(BASS, LINE, [0.0, 0.25, 0.3, 0.6, 0.2, 0.1])
            .on(BASS, &[(K::DRIVE, 0.7), (K::KIND, FOLD)])
            .v(HAT, GLASS, [5.0, 0.07, 0.7, 0.6, 0.5, 0.6])
            .set(&[(PRESS, 0.75), (DUCK, 0.35)])
            .beat("roller")
            .named(b, "Roller", 5.9),
        room(worn(), &DRUMS, 0.15)
            .v(KICK, TOM, [-9.0, 0.28, 1.0, 0.4, 0.5, 0.2])
            .v(SNARE, SNARES, [1.0, 0.36, 0.7, 0.2, 0.8, 0.05])
            .v(RIDE, CYMBAL, [2.0, 0.45, 0.9, 0.4, 0.4, 0.4])
            .v(BASS, DEEP, [0.0, 0.6, 0.0, 0.5, 0.0, 0.0])
            .every(&[(K::CUT, 14_000.0)])
            .set(&[(PRESS, 0.9), (HEAT, 0.6), (HUMAN, 0.3)])
            .beat("cut break")
            .named(b, "Cut to pieces", 7.9),
        clean()
            .v(KICK, HARD, [2.0, 0.3, 0.7, 0.3, 0.0, 0.3])
            .v(BASS, LINE, [0.0, 0.3, 0.5, 0.7, 0.0, 0.6])
            .on(BASS, &[(K::DRIVE, 0.35)])
            .v(CLAP, SNARES, [6.0, 0.25, 0.7, 0.8, 0.5, 0.2])
            .set(&[(SWING, 0.62), (DUCK, 0.4), (PRESS, 0.4)])
            .beat("garage four")
            .named(b, "Speed garage", 7.4),
        echo(small(), &[RIM, BLIP], 0.3)
            .v(KICK, DEEP, [4.0, 0.26, 0.7, 0.2, 0.0, 0.3])
            .v(SNARE, STICK, [2.0, 0.3, 0.7, 0.8, 0.5, 0.2])
            .v(BASS, DIGITAL, [0.0, 0.45, 0.1, 0.3, 0.0, 0.0])
            .v(BLIP, MOUTH, [7.0, 0.3, 0.3, 0.6, 0.1, 0.3])
            .v(HAT, METAL, [6.0, 0.06, 0.4, 0.7, 0.1, 0.6])
            .set(&[(SWING, 0.63), (ECHO_TIME, 4.0), (ECHO_BACK, 0.4)])
            .beat("broken garage")
            .named(b, "Broken garage", 8.3),
        digital()
            .v(KICK, HARD, [2.0, 0.22, 1.0, 0.9, 0.4, 0.3])
            .v(SNARE, SNARES, [5.0, 0.24, 1.0, 0.8, 0.8, 0.5])
            .v(BLIP, ZAP, [24.0, 0.15, 0.7, 0.8, 0.4, 0.6])
            .every(&[(K::DRIVE, 0.45), (K::KIND, TIGHT)])
            .set(&[(PRESS, 0.8), (HEAT, 0.5)])
            .beat("splinters")
            .named(b, "Splinters", 5.1),
        room(hard(), &[SNARE, RIM, BLIP], 0.7)
            .v(KICK, DEEP, [1.0, 0.5, 0.8, 0.4, 0.0, 0.5])
            .v(SNARE, SNARES, [-1.0, 0.45, 0.9, 0.6, 0.5, 0.3])
            .v(BASS, LINE, [0.0, 0.5, 0.9, 0.8, 0.2, 0.6])
            .v(BLIP, FM, [0.0, 0.7, 0.3, 0.5, 0.0, 0.0])
            .v(RIM, BAR, [15.0, 0.12, 0.9, 0.1, 0.0, 0.5])
            .set(&[(ROOM_DECAY, 2.6), (ROOM_SIZE, 0.8), (DUCK, 0.2)])
            .beat("hall step")
            .named(b, "Steps in a hall", 4.1),
    ]);

    let b = "Around the world";
    out.extend([
        room(hands(), &[RIM, SNARE, BLIP], 0.2)
            .v(KICK, DEEP, [3.0, 0.36, 0.5, 0.25, 0.0, 0.3])
            .v(BASS, LINE, [0.0, 0.4, 0.1, 0.05, 0.0, 0.8])
            .v(BLIP, BAR, [12.0, 0.5, 0.2, 0.1, 0.0, 0.5])
            .v(HAT, METAL, [4.0, 0.08, 0.3, 0.5, 0.1, 0.5])
            .set(&[(SWING, 0.55), (HUMAN, 0.25)])
            .beat("afrobeats")
            .named(b, "Afrobeats kit", 5.8),
        room(hands(), &[RIM, BLIP, CLAP], 0.35)
            .v(KICK, ROUND, [-9.0, 0.35, 0.3, 0.1, 0.0, 0.3])
            .v(BASS, FM, [-12.0, 0.45, 0.6, 0.25, 0.05, 0.5])
            .on(BASS, &[(K::DRIVE, 0.5), (K::LEVEL, 1.0)])
            .v(BLIP, FM, [12.0, 0.6, 0.3, 0.15, 0.0, 0.0])
            .v(SHAKE, SHAKER, [3.0, 0.18, 0.6, 0.7, 0.6, 0.1])
            .set(&[(SWING, 0.56), (DUCK, 0.2), (ROOM_DECAY, 1.6)])
            .beat("log piano")
            .named(b, "Log drum and shaker", 7.0),
        clean()
            .v(KICK, DEEP, [3.0, 0.4, 0.7, 0.3, 0.0, 0.4])
            .v(SNARE, STICK, [-2.0, 0.3, 0.8, 0.6, 0.6, 0.2])
            .v(BASS, DEEP, [0.0, 0.5, 0.0, 0.3, 0.0, 0.0])
            .set(&[(PRESS, 0.5)])
            .beat("dembow")
            .named(b, "Dembow kit", 3.6),
        hard()
            .v(KICK, HARD, [4.0, 0.25, 0.9, 0.5, 0.2, 0.3])
            .v(SNARE, SNARES, [9.0, 0.16, 1.0, 0.9, 0.5, 0.3])
            .v(BLIP, MOUTH, [5.0, 0.12, 1.0, 0.3, 0.6, 0.2])
            .v(T_HIGH, BAR, [16.0, 0.15, 0.9, 0.3, 0.0, 0.3])
            .every(&[(K::DRIVE, 0.3), (K::KIND, CRUSH)])
            .set(&[(PRESS, 0.7), (HEAT, 0.5)])
            .beat("fast dembow")
            .named(b, "Dembow, twice as fast", 6.5),
        digital()
            .v(KICK, DIGITAL, [0.0, 0.5, 0.9, 0.7, 0.1, 0.8])
            .v(CLAP, HANDS, [2.0, 0.3, 0.6, 0.6, 0.4, 0.2])
            .v(BLIP, MOUTH, [12.0, 0.2, 0.8, 0.9, 0.2, 0.6])
            .v(T_LOW, DEEP, [10.0, 0.25, 0.5, 0.7, 0.0, 0.9])
            .some(&[KICK, T_LOW], &[(K::DRIVE, 0.6)])
            .set(&[(PRESS, 0.6), (HEAT, 0.6)])
            .beat("baile")
            .named(b, "Street party on the hill", 4.7),
        room(hands(), &[RIM, BLIP, T_HIGH], 0.45)
            .v(KICK, DEEP, [1.0, 0.45, 0.3, 0.1, 0.0, 0.2])
            .v(BASS, LINE, [0.0, 0.45, 0.05, 0.0, 0.0, 0.9])
            .v(BLIP, FM, [12.0, 0.7, 0.2, 0.2, 0.0, 0.0])
            .v(HAT, METAL, [6.0, 0.05, 0.2, 0.6, 0.0, 0.5])
            .set(&[(ROOM_DECAY, 2.2)])
            .beat("slow couples")
            .named(b, "Slow couples", 4.4),
        hands()
            .v(KICK, TOM, [-13.0, 0.5, 0.9, 0.4, 0.4, 0.3])
            .v(SNARE, TOM, [14.0, 0.1, 1.0, 0.9, 0.6, 0.1])
            .v(T_HIGH, TOM, [17.0, 0.2, 0.9, 0.7, 0.2, 0.15])
            .v(CLAP, HANDS, [5.0, 0.25, 0.8, 0.5, 0.3, 0.1])
            .v(BLIP, FM, [0.0, 0.35, 0.6, 0.4, 0.1, 0.0])
            .set(&[(PRESS, 0.4), (HUMAN, 0.2)])
            .beat("nine eighths")
            .named(b, "Wedding in nine", 7.0),
        hands()
            .v(KICK, HARD, [3.0, 0.3, 0.7, 0.3, 0.1, 0.3])
            .v(SNARE, SNARES, [7.0, 0.22, 0.9, 0.7, 0.6, 0.2])
            .v(BELL, COWBELL, [7.0, 0.2, 0.9, 0.7, 0.1, 0.4])
            .v(BASS, LINE, [0.0, 0.25, 0.2, 0.3, 0.0, 0.3])
            .set(&[(PRESS, 0.5)])
            .beat("soca")
            .named(b, "Road march", 7.9),
        room(hands(), &[BLIP], 0.6)
            .v(KICK, TOM, [-11.0, 0.5, 0.2, 0.0, 0.1, 0.9])
            .v(T_LOW, DEEP, [9.0, 0.4, 0.2, 0.1, 0.0, 0.5])
            .v(T_HIGH, BAR, [4.0, 0.35, 0.8, 0.9, 0.05, 0.4])
            .v(MID, BAR, [2.0, 0.12, 1.0, 0.7, 0.3, 0.3])
            .v(BLIP, FM, [0.0, 0.9, 0.5, 0.8, 0.0, 0.0])
            .set(&[(ROOM_DECAY, 3.0), (SWING, 0.52)])
            .beat("tabla loop")
            .named(b, "Tablas in a machine", 5.1),
    ]);

    let b = "Pop and R&B";
    out.extend([
        room(trap(), &[SNARE, CLAP, BLIP], 0.35)
            .v(KICK, ROUND, [-10.0, 0.5, 0.6, 0.2, 0.0, 0.3])
            .v(SNARE, HANDS, [-2.0, 0.5, 0.4, 0.5, 0.5, 0.6])
            .v(CLAP, STICK, [10.0, 0.08, 0.6, 0.4, 0.4, 0.0])
            .v(BASS, DEEP, [0.0, 0.68, 0.0, 0.2, 0.0, 0.0])
            .v(BLIP, FM, [0.0, 0.8, 0.3, 0.3, 0.0, 0.0])
            .set(&[(SWING, 0.55), (ROOM_DECAY, 1.6)])
            .beat("slow love")
            .named(b, "Slow love", 4.4),
        room(small(), &[CLAP], 0.3)
            .v(KICK, DEEP, [0.0, 0.55, 0.4, 0.1, 0.0, 0.2])
            .v(CLAP, HISS, [12.0, 0.06, 0.8, 0.5, 0.3, 0.4])
            .v(BASS, LINE, [0.0, 0.55, 0.0, 0.0, 0.0, 1.0])
            .v(BLIP, BAR, [12.0, 0.45, 0.2, 0.5, 0.0, 0.5])
            .set(&[(ROOM_SIZE, 0.3), (ROOM_DECAY, 0.6)])
            .beat("snaps")
            .named(b, "Snaps and lows", 6.8),
        room(clean(), &[CLAP, SNARE, T_HIGH], 0.3)
            .v(BLIP, CHIP, [12.0, 0.3, 0.3, 0.8, 0.0, 0.0])
            .set(&[(PRESS, 0.6), (DUCK, 0.4)])
            .beat("glossy")
            .named(b, "Glossy pop", 7.8),
        room(hard(), &[SNARE, T_LOW, T_HIGH], 0.7)
            .v(KICK, DIGITAL, [0.0, 0.35, 0.8, 0.3, 0.1, 0.4])
            .v(SNARE, FM, [2.0, 0.45, 0.8, 0.7, 1.0, 0.3])
            .v(BASS, CHIP, [0.0, 0.3, 0.2, 0.4, 0.0, 0.0])
            .v(BLIP, CHIP, [24.0, 0.2, 0.0, 0.5, 0.0, 0.0])
            .v(T_HIGH, ZAP, [7.0, 0.4, 0.5, 0.1, 0.1, 0.5])
            .set(&[(ROOM_DECAY, 0.45), (ROOM_SIZE, 0.7), (PRESS, 0.4)])
            .beat("neon")
            .named(b, "Neon and hairspray", 7.1),
        room(hard(), &[KICK, SNARE, T_LOW, MID, T_HIGH, CRASH], 0.35)
            .v(KICK, TOM, [-13.0, 0.3, 1.0, 0.5, 0.3, 0.3])
            .v(SNARE, SNARES, [-1.0, 0.4, 0.9, 0.35, 0.65, 0.1])
            .v(BASS, LINE, [0.0, 0.3, 0.1, 0.8, 0.1, 0.2])
            .on(BASS, &[(K::DRIVE, 0.8), (K::KIND, TIGHT)])
            .v(HAT, METAL, [-2.0, 0.2, 0.6, 0.3, 0.5, 0.5])
            .v(CRASH, CYMBAL, [-1.0, 0.75, 0.6, 0.5, 0.5, 0.5])
            .set(&[(PRESS, 0.7), (HEAT, 0.6), (ROOM_DECAY, 0.8)])
            .beat("machine rock")
            .named(b, "Rock from a machine", 7.0),
        hard()
            .v(KICK, HARD, [4.0, 0.2, 0.9, 0.3, 0.2, 0.2])
            .v(SNARE, SNARES, [4.0, 0.22, 0.9, 0.5, 0.5, 0.1])
            .v(BASS, LINE, [0.0, 0.2, 0.45, 0.4, 0.4, 0.1])
            .v(HAT, METAL, [5.0, 0.06, 0.5, 0.5, 0.1, 0.5])
            .v(BELL, COWBELL, [2.0, 0.15, 0.8, 0.5, 0.0, 0.5])
            .set(&[(SWING, 0.54), (PRESS, 0.5), (HUMAN, 0.2)])
            .beat("machine funk")
            .named(b, "Funk from a machine", 8.3),
    ]);

    let b = "Film";
    out.extend([
        giant().beat("big drums").named(b, "Drums on the horizon", 5.3),
        room(small(), &[RIM, BLIP, T_LOW, KICK], 0.5)
            .v(KICK, TOM, [-18.0, 0.7, 0.3, 0.1, 0.2, 0.2])
            .v(RIM, STICK, [16.0, 0.05, 1.0, 0.3, 0.0, 0.0])
            .v(BLIP, LINE, [0.0, 0.15, 0.1, 0.5, 0.0, 0.1])
            .v(T_LOW, DEEP, [-5.0, 0.6, 0.3, 0.3, 0.1, 0.2])
            .set(&[(ROOM_DECAY, 2.6), (ROOM_SIZE, 0.7)])
            .beat("clockwork")
            .named(b, "Clock under the bed", 9.5),
        room(giant(), &[SHAKE, BELL, BLIP], 0.9)
            .v(KICK, DEEP, [-3.0, 0.45, 0.2, 0.1, 0.1, 0.15])
            .v(BASS, BAR, [-24.0, 0.9, 0.2, 0.8, 0.2, 0.3])
            .v(SHAKE, HISS, [2.0, 0.6, 0.0, 0.3, 0.6, 0.0])
            .on(SHAKE, &[(K::FADE, 0.5)])
            .v(BELL, BAR, [-3.0, 0.9, 0.3, 0.95, 0.0, 0.6])
            .set(&[(ROOM_DECAY, 6.5)])
            .beat("heartbeat")
            .named(b, "Heartbeat", 6.8),
        room(giant(), &[SNARE, CLAP], 0.25)
            .v(SNARE, SNARES, [0.0, 0.28, 0.9, 0.4, 0.9, 0.05])
            .v(CLAP, BAR, [-14.0, 0.5, 1.0, 0.6, 0.7, 0.9])
            .v(BELL, BAR, [-9.0, 0.7, 1.0, 0.9, 0.3, 0.8])
            .set(&[(HEAT, 0.6), (PRESS, 0.7), (ROOM_DECAY, 2.4)])
            .beat("march")
            .named(b, "Iron parade", 6.0),
    ]);

    let b = "Digital";
    out.extend([
        chip()
            .v(KICK, DIGITAL, [3.0, 0.25, 1.0, 1.0, 0.7, 1.0])
            .v(SNARE, FM, [19.0, 0.2, 1.0, 1.0, 1.0, 0.8])
            .v(BLIP, FM, [24.0, 0.1, 0.9, 0.9, 0.3, 0.0])
            .every(&[(K::DRIVE, 0.7), (K::KIND, CRUSH), (K::FILTER, BAND), (K::CUT, 1800.0), (K::PEAK, 0.3)])
            .on(KICK, &[(K::CUT, 140.0)])
            .set(&[(SAME, 0.0)])
            .beat("data")
            .named(b, "Data on the wire", 8.5),
        echo(digital(), &[BLIP, T_HIGH, T_LOW], 0.4)
            .v(KICK, FM, [-14.0, 0.45, 0.2, 0.05, 0.0, 0.6])
            .v(SNARE, GLASS, [-12.0, 0.4, 0.4, 0.2, 0.2, 0.3])
            .v(BLIP, ZAP, [30.0, 0.25, 0.0, 0.0, 0.0, 0.2])
            .v(T_HIGH, ZAP, [20.0, 0.3, 0.1, 0.0, 0.0, 0.6])
            .v(T_LOW, ZAP, [8.0, 0.35, 0.1, 0.0, 0.0, 0.7])
            .v(BELL, GLASS, [0.0, 0.8, 0.3, 0.1, 0.0, 0.1])
            .set(&[(ECHO_TIME, 6.0), (ECHO_BACK, 0.5), (ROOM_DECAY, 3.0)])
            .every(&[(K::ROOM, 0.3)])
            .beat("drips")
            .named(b, "Drips in a glass", 9.0),
    ]);

    let b = "Strange";
    out.extend([room(small(), &[SNARE, OPEN, CLAP], 0.35)
        .v(KICK, MOUTH, [-17.0, 0.35, 0.9, 0.1, 0.2, 0.7])
        .v(SNARE, HISS, [6.0, 0.35, 0.6, 0.5, 0.3, 0.6])
        .v(CLAP, MOUTH, [19.0, 0.2, 1.0, 0.8, 0.9, 0.3])
        .v(HAT, HISS, [26.0, 0.05, 0.3, 0.9, 0.2, 0.5])
        .v(OPEN, HISS, [14.0, 0.5, 0.0, 0.5, 0.2, 0.2])
        .v(BLIP, MOUTH, [0.0, 0.7, 0.1, 0.3, 0.6, 0.1])
        .v(T_HIGH, MOUTH, [14.0, 0.2, 0.7, 0.6, 0.1, 0.9])
        .on(OPEN, &[(K::FADE, 0.4)])
        .beat("breathing")
        .named(b, "Only with the mouth", 11.0)]);
    out
}

/// Sounds of one bank stand together, the newer ones behind the older ones.
fn together(mut all: Vec<Preset>) -> Vec<Preset> {
    let mut banks: Vec<String> = Vec::new();
    for p in &all {
        if !banks.contains(&p.bank) {
            banks.push(p.bank.clone());
        }
    }
    all.sort_by_key(|p| banks.iter().position(|b| *b == p.bank));
    all
}

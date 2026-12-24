//! The kits of Beatwright, each with two patterns that suit it.

use super::P::{self, *};
use super::beats::{self, *};
use super::steps::{PADS, TABLES};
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
        let (a, b) = beats::tables(beat);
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
    out
}

fn analogue() -> Vec<Preset> {
    let b = "Analogue";
    vec![
        room(round(), &[CLAP, SNARE], 0.15).beat("first").named(b, "Round corners", 2.9),
        room(hard(), &[CLAP, SNARE, CRASH], 0.15).beat("jacking").named(b, "Sharp corners", 2.6),
        round()
            .on(KICK, &[(K::DECAY, 0.80), (K::COLOR, 0.3)])
            .on(BELL, &[(K::LEVEL, -4.0)])
            .beat("robots")
            .set(&[(PRESS, 0.35)])
            .named(b, "Long sub", -0.9),
        room(round(), &[SNARE, CLAP, RIM], 0.3)
            .every(&[(K::FILTER, LOW), (K::CUT, 5200.0)])
            .beat("dub pressure")
            .set(&[(HEAT, 0.5), (DRIFT, 0.4), (ROOM_DECAY, 1.6)])
            .named(b, "Under a blanket", 0.4),
        hard()
            .v(KICK, HARD, [2.0, 0.3, 0.9, 0.1, 0.3, 0.2])
            .some(&TOMS, &[(K::DECAY, 0.6), (K::BEND, 0.75)])
            .beat("night drive")
            .v(BASS, LINE, [0.0, 0.25, 0.35, 0.35, 0.25, 0.2])
            .named(b, "Night drive", 4.2),
        room(hard(), &[SNARE], 0.75)
            .v(SNARE, SNARES, [-3.0, 0.5, 0.6, 0.45, 0.6, 0.3])
            .some(&TOMS, &[(K::ROOM, 0.5), (K::DECAY, 0.55)])
            .set(&[(ROOM_SIZE, 0.6), (ROOM_DECAY, 0.55), (PRESS, 0.4)])
            .beat("motorway")
            .v(BASS, LINE, [0.0, 0.2, 0.3, 0.4, 0.3, 0.3])
            .named(b, "Big hair", 3.7),
        round()
            .v(KICK, TOM, [-12.0, 0.35, 0.3, 0.0, 0.1, 0.35])
            .v(SNARE, HISS, [3.0, 0.3, 0.0, 0.5, 0.1, 0.4])
            .v(HAT, HISS, [16.0, 0.1, 0.0, 0.9, 0.2, 0.5])
            .v(OPEN, HISS, [16.0, 0.4, 0.0, 0.9, 0.2, 0.5])
            .beat("disco street")
            .named(b, "Organ player's box", 3.6),
        echo(round(), &[RIM, BLIP, CLAP], 0.45).beat("lazy sunday").set(&[(DRIFT, 0.6), (ECHO_TIME, 4.0), (HUMAN, 0.3)]).named(
            b,
            "Warm and late",
            3.7,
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
            .named(b, "Deep and blue", 5.0),
        hard()
            .on(KICK, &[(K::DRIVE, 0.25)])
            .v(BLIP, FM, [12.0, 0.45, 0.45, 0.12, 0.2, 0.0])
            .beat("piano hour")
            .set(&[(PRESS, 0.45), (DUCK, 0.4)])
            .on(BLIP, &[(K::ROOM, 0.35)])
            .named(b, "Hands up", 4.1),
        small().v(KICK, HARD, [-1.0, 0.35, 0.35, 0.1, 0.0, 0.25]).beat("ticking").named(b, "Small clicks", 5.3),
        echo(small(), &[RIM, BLIP, beats::HIGH], 0.4)
            .v(KICK, DEEP, [2.0, 0.4, 0.3, 0.15, 0.0, 0.3])
            .beat("straight four")
            .set(&[(ECHO_TIME, 2.0), (ECHO_BACK, 0.6)])
            .named(b, "White room", 1.8),
        iron()
            .v(KICK, HARD, [-1.0, 0.55, 0.6, 0.6, 0.1, 0.5])
            .v(BASS, DEEP, [-1.0, 0.35, 0.0, 0.5, 0.1, 0.0])
            .on(BASS, &[(K::LEVEL, -9.0), (K::ROOM, 0.5), (K::FILTER, LOW), (K::CUT, 220.0)])
            .beat("warehouse")
            .set(&[(DUCK, 0.6), (ROOM_DECAY, 2.5)])
            .named(b, "Rumbling hall", 1.8),
        echo(round(), &[BLIP, RIM], 0.7)
            .v(BLIP, MOUTH, [12.0, 0.3, 0.2, 0.1, 0.2, 0.5])
            .v(KICK, DEEP, [2.0, 0.35, 0.2, 0.2, 0.0, 0.2])
            .beat("dub pressure")
            .set(&[(ECHO_BACK, 0.72), (ECHO_TONE, 1800.0), (ROOM_DECAY, 3.5)])
            .on(BLIP, &[(K::ROOM, 0.5)])
            .named(b, "Chord in the fog", 3.1),
        hard()
            .v(KICK, HARD, [1.0, 0.5, 0.8, 0.8, 0.1, 0.5])
            .on(KICK, &[(K::DRIVE, 0.45), (K::KIND, TIGHT)])
            .v(OPEN, GLASS, [2.0, 0.55, 0.4, 0.4, 0.8, 0.6])
            .beat("peak time")
            .set(&[(PRESS, 0.6), (DUCK, 0.35)])
            .named(b, "Half past three", 4.8),
        iron()
            .v(KICK, HARD, [2.0, 0.62, 1.0, 1.0, 0.3, 0.7])
            .on(KICK, &[(K::DRIVE, 0.85), (K::KIND, TIGHT)])
            .beat("bunker")
            .set(&[(PRESS, 0.7)])
            .named(b, "Concrete bunker", 4.1),
        hard().v(BASS, LINE, [0.0, 0.3, 0.6, 0.2, 0.75, 0.0]).on(BASS, &[(K::DRIVE, 0.4)]).beat("disco street").set(&[(DUCK, 0.3)]).named(
            b,
            "Squeaky line",
            2.9,
        ),
        hands()
            .v(KICK, HARD, [0.0, 0.4, 0.4, 0.2, 0.0, 0.3])
            .beat("deep house")
            .set(&[(SWING, 0.58), (HUMAN, 0.4)])
            .v(BASS, LINE, [-5.0, 0.3, 0.1, 0.15, 0.0, 0.8])
            .named(b, "Terrace in June", 4.9),
    ]
}

fn streets() -> Vec<Preset> {
    let b = "Hip-hop and trap";
    vec![
        worn().beat("head nod").set(&[(SWING, 0.59)]).named(b, "Head nod", -0.3),
        worn()
            .every(&[(K::CUT, 3800.0)])
            .on(KICK, &[(K::CUT, 900.0)])
            .v(BASS, LINE, [-3.0, 0.4, 0.1, 0.15, 0.0, 0.7])
            .beat("dusty")
            .set(&[(SWING, 0.62), (HUMAN, 0.5), (HEAT, 0.7)])
            .named(b, "Dust on the needle", 2.9),
        round()
            .v(KICK, DEEP, [-1.0, 0.74, 0.7, 0.45, 0.0, 0.35])
            .v(CLAP, HANDS, [3.0, 0.35, 0.6, 0.6, 0.2, 0.15])
            .v(HAT, METAL, [4.0, 0.10, 0.5, 0.8, 0.2, 0.6])
            .v(SNARE, SNARES, [6.0, 0.3, 0.8, 0.8, 0.5, 0.4])
            .beat("long eights")
            .set(&[(PRESS, 0.4)])
            .named(b, "Long eights", -1.2),
        round()
            .v(KICK, DEEP, [-3.0, 0.7, 0.9, 0.85, 0.1, 0.4])
            .v(HAT, GLASS, [9.0, 0.08, 0.7, 0.8, 0.5, 0.6])
            .v(CLAP, HANDS, [5.0, 0.3, 0.2, 0.8, 0.2, 0.0])
            .v(BELL, BAR, [12.0, 0.6, 0.3, 0.95, 0.0, 0.5])
            .beat("rolling hats")
            .on(BELL, &[(K::ROOM, 0.6)])
            .set(&[(ROOM_DECAY, 2.4)])
            .named(b, "Rolling hats", -4.0),
        round()
            .v(KICK, DEEP, [0.0, 0.66, 0.8, 0.6, 0.0, 0.8])
            .v(SNARE, FM, [12.0, 0.25, 0.9, 0.75, 0.9, 0.5])
            .v(HAT, SHAKER, [8.0, 0.02, 0.0, 0.9, 0.0, 0.0])
            .v(BLIP, BAR, [12.0, 0.5, 0.2, 0.7, 0.0, 0.5])
            .beat("cold slide")
            .on(BLIP, &[(K::ECHO, 0.4), (K::ROOM, 0.4)])
            .named(b, "Cold slide", -3.5),
        round()
            .v(KICK, DEEP, [1.0, 0.6, 0.6, 0.3, 0.0, 0.3])
            .v(CLAP, HANDS, [0.0, 0.5, 0.9, 0.5, 0.6, 0.7])
            .v(BELL, COWBELL, [5.0, 0.25, 0.7, 0.6, 0.0, 0.5])
            .beat("back seat")
            .on(CLAP, &[(K::DRIVE, 0.4)])
            .set(&[(PRESS, 0.55)])
            .named(b, "Back seat", 1.3),
        worn()
            .v(KICK, HARD, [-2.0, 0.3, 0.8, 0.4, 0.5, 0.2])
            .v(SNARE, SNARES, [2.0, 0.3, 0.9, 0.5, 0.7, 0.2])
            .some(&[SNARE], &[(K::DRIVE, 0.6), (K::KIND, CRUSH)])
            .beat("dusty")
            .set(&[(SWING, 0.57), (PRESS, 0.75)])
            .named(b, "Twelve bits", 6.0),
        room(small(), &[SNARE, CLAP, BLIP], 0.5)
            .v(KICK, DEEP, [-2.0, 0.55, 0.2, 0.1, 0.0, 0.15])
            .v(SNARE, HANDS, [7.0, 0.3, 0.0, 0.7, 0.6, 0.0])
            .beat("lazy sunday")
            .set(&[(SWING, 0.6), (HUMAN, 0.45), (ROOM_DECAY, 2.0)])
            .named(b, "After rain", 2.4),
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
            .named(b, "Two step", 2.6),
        worn()
            .v(SNARE, SNARES, [4.0, 0.32, 0.8, 0.35, 0.65, 0.1])
            .v(SNARE2, SNARES, [6.0, 0.18, 0.3, 0.35, 0.6, 0.1])
            .every(&[(K::CUT, 9500.0)])
            .beat("long break")
            .set(&[(PRESS, 0.8), (HUMAN, 0.35)])
            .named(b, "Long break", 3.7),
        hard()
            .v(KICK, DEEP, [2.0, 0.45, 0.8, 0.4, 0.1, 0.4])
            .v(SNARE, SNARES, [6.0, 0.28, 0.9, 0.8, 0.6, 0.5])
            .v(BASS, DEEP, [0.0, 0.6, 0.0, 0.4, 0.0, 0.0])
            .beat("jungle floor")
            .set(&[(PRESS, 0.6)])
            .named(b, "Jungle floor", 1.6),
        room(hard(), &[SNARE], 0.45)
            .v(KICK, HARD, [-2.0, 0.45, 0.9, 0.8, 0.1, 0.5])
            .v(SNARE, SNARES, [-2.0, 0.55, 1.0, 0.7, 0.6, 0.5])
            .v(BASS, LINE, [-12.0, 0.45, 0.8, 0.35, 0.5, 0.8])
            .on(BASS, &[(K::DRIVE, 0.8), (K::KIND, FOLD)])
            .beat("half time")
            .set(&[(PRESS, 0.6), (DUCK, 0.3)])
            .named(b, "Half time monster", 2.9),
        small()
            .v(KICK, HARD, [1.0, 0.25, 0.6, 0.1, 0.0, 0.25])
            .v(SNARE, SNARES, [8.0, 0.22, 0.6, 0.8, 0.5, 0.3])
            .v(BASS, LINE, [-7.0, 0.35, 0.3, 0.2, 0.0, 0.9])
            .beat("skippy")
            .set(&[(SWING, 0.61)])
            .named(b, "Skippy", 6.5),
        room(round(), &[SNARE, HAT, OPEN], 0.35)
            .v(SNARE, SNARES, [-4.0, 0.45, 0.5, 0.3, 0.6, 0.1])
            .beat("limping")
            .set(&[(HUMAN, 0.5), (HEAT, 0.5)])
            .named(b, "Limping home", 1.3),
        digital()
            .beat("runner")
            .v(KICK, DEEP, [4.0, 0.35, 0.8, 0.7, 0.0, 0.5])
            .v(CLAP, HANDS, [4.0, 0.25, 0.6, 0.7, 0.1, 0.1])
            .named(b, "Runner", -1.9),
        iron()
            .v(SNARE, SNARES, [0.0, 0.5, 1.0, 0.9, 0.8, 0.6])
            .beat("skippy")
            .set(&[(SWING, 0.57), (DUCK, 0.4)])
            .v(BASS, DIGITAL, [0.0, 0.55, 0.3, 0.6, 0.2, 0.0])
            .named(b, "Rusty steps", 5.0),
    ]
}

fn world() -> Vec<Preset> {
    let b = "Around the world";
    vec![
        hands()
            .v(KICK, DEEP, [4.0, 0.4, 0.5, 0.3, 0.0, 0.3])
            .v(SNARE, SNARES, [9.0, 0.18, 0.8, 0.6, 0.4, 0.3])
            .beat("sunset riddim")
            .named(b, "Sunset riddim", 1.7),
        hands()
            .v(BASS, BAR, [-24.0, 0.4, 0.55, 0.0, 0.1, 0.4])
            .on(BASS, &[(K::DRIVE, 0.45), (K::LEVEL, 0.0)])
            .v(KICK, HARD, [-1.0, 0.35, 0.3, 0.1, 0.0, 0.25])
            .beat("log drum")
            .set(&[(DUCK, 0.25), (SWING, 0.54)])
            .named(b, "Hollow log", 4.1),
        room(hands(), &[SNARE, SHAKE, BELL, beats::LOW], 0.25).beat("carnival").set(&[(HUMAN, 0.35), (SWING, 0.53)]).named(
            b,
            "Street in February",
            1.8,
        ),
        room(hands(), &TOMS, 0.3)
            .v(BELL, COWBELL, [-3.0, 0.45, 0.7, 0.6, 0.05, 0.3])
            .beat("three over two")
            .set(&[(RATE, 3.0), (HUMAN, 0.3)])
            .named(b, "Three over two", 3.4),
        hands()
            .v(KICK, TOM, [-9.0, 0.35, 0.6, 0.1, 0.2, 0.8])
            .v(SNARE, BAR, [5.0, 0.2, 1.0, 0.0, 0.3, 0.3])
            .v(beats::LOW, TOM, [0.0, 0.35, 0.3, 0.6, 0.1, 0.9])
            .v(beats::HIGH, BAR, [14.0, 0.25, 0.9, 0.3, 0.0, 0.2])
            .beat("orbits")
            .named(b, "Village clock", 3.2),
        hands()
            .v(BLIP, BAR, [7.0, 0.55, 0.4, 0.05, 0.05, 0.5])
            .v(BELL, BAR, [19.0, 0.6, 0.4, 0.33, 0.0, 0.5])
            .v(RIDE, BAR, [12.0, 0.7, 0.5, 0.95, 0.0, 0.5])
            .beat("sparse")
            .set(&[(ROOM_DECAY, 3.2), (HUMAN, 0.3)])
            .some(&[BLIP, BELL, RIDE, RIM], &[(K::ROOM, 0.5)])
            .named(b, "Bamboo garden", 7.8),
        hands().v(KICK, TOM, [-16.0, 0.5, 0.7, 0.3, 0.6, 0.2]).beat("sevens").set(&[(PRESS, 0.5)]).named(b, "Seven steps down", 4.7),
        round()
            .v(SNARE, SNARES, [2.0, 0.26, 0.3, 0.3, 0.7, 0.1])
            .v(BASS, LINE, [0.0, 0.3, 0.1, 0.2, 0.0, 0.5])
            .beat("waltz")
            .set(&[(HUMAN, 0.4), (HEAT, 0.3)])
            .named(b, "Tea dance", 2.6),
    ]
}

fn digits() -> Vec<Preset> {
    let b = "Digital";
    vec![
        chip().beat("arcade").named(b, "One coin left", 3.1),
        chip().every(&[(K::DRIVE, 0.45), (K::KIND, CRUSH)]).beat("boss level").set(&[(PRESS, 0.5)]).named(b, "Boss level", 2.4),
        digital().beat("robots").named(b, "Two sines only", 3.5),
        room(digital(), &[BELL, CRASH, RIDE, SNARE], 0.45).beat("far planet").set(&[(ROOM_DECAY, 2.6), (ROOM_SIZE, 0.7)]).named(
            b,
            "Far planet",
            3.8,
        ),
        echo(digital(), &[BLIP, BELL, beats::HIGH], 0.5)
            .v(BLIP, FM, [19.0, 0.6, 0.35, 0.5, 0.0, 0.0])
            .beat("orbits")
            .set(&[(ECHO_TIME, 6.0), (ECHO_BACK, 0.6)])
            .named(b, "Orbits", 2.8),
        small().every(&[(K::DECAY, 0.12)]).on(KICK, &[(K::DECAY, 0.2)]).beat("ticking").set(&[(SAME, 0.0)]).named(b, "Broken printer", 4.5),
        digital()
            .v(KICK, DIGITAL, [-2.0, 0.6, 1.0, 0.8, 0.5, 0.7])
            .v(SNARE, ZAP, [12.0, 0.3, 0.9, 0.9, 1.0, 0.7])
            .beat("breakdance")
            .set(&[(PRESS, 0.55)])
            .named(b, "Glass cutter", 2.5),
        small()
            .v(BLIP, FM, [12.0, 0.75, 0.15, 0.25, 0.0, 0.0])
            .v(RIDE, FM, [24.0, 0.8, 0.2, 0.4, 0.0, 0.0])
            .some(&[BLIP, RIDE], &[(K::FADE, 0.25), (K::ROOM, 0.7)])
            .beat("sparse")
            .set(&[(ROOM_DECAY, 5.0), (ROOM_SIZE, 0.9)])
            .named(b, "Weightless", 5.9),
    ]
}

fn dirt() -> Vec<Preset> {
    let b = "Dirty";
    vec![
        iron().beat("machines").named(b, "Night shift", 3.2),
        hard().every(&[(K::DRIVE, 0.6), (K::KIND, FOLD)]).beat("breakdance").set(&[(PRESS, 0.4)]).named(b, "Folded paper", 1.8),
        round().every(&[(K::DRIVE, 0.72), (K::KIND, CRUSH)]).beat("robots").named(b, "Cheap toy", 3.2),
        hard().every(&[(K::DRIVE, 0.7)]).beat("bunker").set(&[(HEAT, 0.9), (PRESS, 0.8)]).named(b, "Everything in the red", 2.0),
        iron()
            .every(&[(K::FILTER, BAND), (K::CUT, 900.0), (K::PEAK, 0.45)])
            .on(KICK, &[(K::CUT, 90.0)])
            .some(&METALS, &[(K::CUT, 3200.0)])
            .beat("head nod")
            .named(b, "Next door's radio", 5.4),
        worn().every(&[(K::FILTER, HIGH), (K::CUT, 320.0)]).on(KICK, &[(K::FILTER, 0.0)]).beat("long break").set(&[(HEAT, 0.8)]).named(
            b,
            "Megaphone",
            0.9,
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
            .named(b, "Talk back", 1.6),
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
            .named(b, "Ray gun shop", 6.5),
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
            .named(b, "Bell foundry", 3.8),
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
            .named(b, "Backwards", 3.7),
    ]
}

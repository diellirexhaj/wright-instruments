//! The sounds of Malletwright.

use super::P::{self, *};
use super::bodies::{BAR, BELL, BOWL, CLOSED, DRAWN, GLASS, KETTLE, MARIMBA, OPEN, PLATE, SKIN, STRING, TONGUE, XYLOPHONE};
use wright_core::Preset;
use wright_core::common::C;

const OFF: f32 = -48.0;
const BAND: f32 = 1.0;
const HIGH: f32 = 2.0;
/// Which body is struck and heard.
const FIRST: f32 = -1.0;
const BOTH: f32 = 0.0;
const SECOND: f32 = 1.0;

struct Sound(Vec<(usize, f32)>, Vec<(C, f32)>, Vec<(usize, P, f32)>, Option<Vec<f32>>);

impl Sound {
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    /// Body, tuning, decay, softness, partials.
    fn a(self, kind: f32, [tune, decay, soft, count]: [f32; 4]) -> Self {
        self.set(&[(A_KIND, kind), (A_TUNE, tune), (A_DECAY, decay), (A_SOFT, soft), (A_COUNT, count)])
    }
    fn b(self, kind: f32, [tune, decay, soft, count]: [f32; 4]) -> Self {
        self.set(&[(B_KIND, kind), (B_TUNE, tune), (B_DECAY, decay), (B_SOFT, soft), (B_COUNT, count)])
    }
    /// Coupling, which body is struck, which is heard.
    fn pair(self, couple: f32, share: f32, blend: f32) -> Self {
        self.set(&[(COUPLE, couple), (SHARE, share), (BLEND, blend)])
    }
    /// Places where the first body is struck and heard.
    fn at(self, hit: f32, hear: f32) -> Self {
        self.set(&[(A_HIT, hit), (A_HEAR, hear)])
    }
    fn damp(self, seconds: f32) -> Self {
        self.set(&[(A_DAMP, seconds), (B_DAMP, seconds)])
    }
    /// Hardness, roughness, knock.
    fn mallet(self, hard: f32, scratch: f32, knock: f32) -> Self {
        self.set(&[(HARD, hard), (SCRATCH, scratch), (KNOCK, knock)])
    }
    /// Level, filter, cutoff, density, then attack, decay, sustain, release.
    fn air(self, level: f32, kind: f32, cut: f32, grains: f32, [a, d, s, r]: [f32; 4]) -> Self {
        self.set(&[
            (AIR, level),
            (AIR_KIND, kind),
            (AIR_CUT, cut),
            (GRAINS, grains),
            (AIR_ATTACK, a),
            (AIR_DECAY, d),
            (AIR_SUSTAIN, s),
            (AIR_RELEASE, r),
        ])
    }
    fn bow(self, press: f32, attack: f32, hair: f32) -> Self {
        self.set(&[(BOW, press), (BOW_ATTACK, attack), (BOW_ROUGH, hair), (MALLET, OFF)])
    }
    fn room(self, mix: f32, decay: f32) -> Self {
        self.fx(&[(C::REVERB, 1.0), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay)])
    }
    fn fx(mut self, all: &[(C, f32)]) -> Self {
        self.1.extend(all);
        self
    }
    /// A source of movement goes to a knob.
    fn moved(mut self, source: usize, to: P, amount: f32) -> Self {
        self.2.push((source, to, amount));
        self
    }
    fn drawn(mut self, partials: &[(f32, f32)]) -> Self {
        let mut t = vec![1.0; super::OWN];
        t.extend([0.0; super::OWN]);
        for (k, (ratio, level)) in partials.iter().enumerate().take(super::OWN) {
            t[k] = *ratio;
            t[super::OWN + k] = *level;
        }
        self.3 = Some(t);
        self
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let s = self.set(&[(LEVEL, level)]);
        let own = super::DEFS.len();
        let mut p = Preset::new(bank, name).with(&s.0).fx(own, &s.1);
        for (k, (source, to, amount)) in s.2.into_iter().enumerate() {
            p = p.moved(own, k, source, to, amount);
        }
        match s.3 {
            Some(t) => p.array("own", t),
            None => p,
        }
    }
}

pub fn all() -> Vec<Preset> {
    let s = || Sound(vec![], vec![], vec![], None);
    let mut out = Vec::new();
    let b = "Bars";
    out.extend([
        s().a(MARIMBA, [0.0, 1.5, 0.42, 12.0])
            .b(CLOSED, [0.0, 0.5, 0.5, 6.0])
            .pair(0.35, FIRST, 0.1)
            .mallet(0.36, 0.1, 0.12)
            .at(0.85, 0.75)
            .named(b, "Rosewood over tubes", 7.0),
        s().a(XYLOPHONE, [12.0, 0.5, 0.38, 14.0])
            .b(CLOSED, [12.0, 0.25, 0.5, 5.0])
            .pair(0.25, FIRST, -0.3)
            .mallet(0.72, 0.15, 0.3)
            .at(0.8, 0.6)
            .named(b, "Dry bones", 5.9),
        s().a(MARIMBA, [0.0, 9.0, 0.16, 10.0])
            .b(CLOSED, [0.0, 2.0, 0.4, 4.0])
            .pair(0.3, FIRST, -0.2)
            .mallet(0.48, 0.05, 0.08)
            .at(0.8, 0.8)
            .damp(0.3)
            .set(&[(FAN, 0.55), (FAN_RATE, 5.2)])
            .room(0.12, 1.8)
            .named(b, "Motor and aluminium", 1.8),
        s().a(BAR, [24.0, 7.0, 0.08, 10.0])
            .b(BAR, [24.0, 7.0, 0.1, 6.0])
            .pair(0.05, FIRST, -0.8)
            .mallet(0.95, 0.0, 0.2)
            .at(0.75, 0.3)
            .damp(9.95)
            .room(0.16, 2.2)
            .named(b, "Small steel bars", 5.5),
        s().a(MARIMBA, [-12.0, 2.4, 0.5, 8.0])
            .b(CLOSED, [-12.0, 1.2, 0.5, 5.0])
            .pair(0.5, FIRST, 0.3)
            .mallet(0.18, 0.15, 0.1)
            .at(0.9, 0.8)
            .named(b, "Bass bar", 1.6),
        s().a(MARIMBA, [0.0, 1.4, 0.42, 12.0])
            .b(CLOSED, [0.0, 0.5, 0.5, 6.0])
            .pair(0.35, FIRST, 0.1)
            .mallet(0.34, 0.1, 0.1)
            .at(0.85, 0.75)
            .set(&[(ROLL, 13.0), (ROLL_SOFT, 0.55)])
            .room(0.15, 2.0)
            .named(b, "Endless roll", 1.8),
        s().a(BAR, [0.0, 0.35, 0.55, 12.0])
            .b(OPEN, [0.0, 0.3, 0.5, 5.0])
            .pair(0.45, FIRST, 0.2)
            .mallet(0.6, 0.3, 0.35)
            .at(0.35, 0.5)
            .named(b, "Bamboo on a string", 6.4),
        s().a(BAR, [0.0, 0.9, 0.3, 14.0]).b(OPEN, [0.0, 0.8, 0.4, 8.0]).pair(0.8, FIRST, 0.4).mallet(0.55, 0.2, 0.2).at(0.9, 0.2).named(
            b,
            "Gourd under wood",
            6.7,
        ),
        s().a(BAR, [12.0, 5.0, 0.2, 12.0])
            .b(BAR, [12.0, 5.0, 0.2, 12.0])
            .pair(0.10, BOTH, BOTH)
            .set(&[(B_FINE, 14.0)])
            .mallet(0.8, 0.05, 0.2)
            .at(0.4, 0.4)
            .damp(0.35)
            .room(0.12, 1.8)
            .named(b, "Two that never agree", 2.0),
    ]);
    let b = "Tongues and wires";
    out.extend([
        s().a(TONGUE, [0.0, 3.2, 0.12, 5.0])
            .b(PLATE, [-5.0, 0.35, 0.4, 14.0])
            .pair(0.22, FIRST, -0.3)
            .mallet(0.42, 0.1, 0.2)
            .at(0.1, 0.1)
            .damp(9.95)
            .named(b, "Thumbs", 0.2),
        s().a(TONGUE, [24.0, 5.0, 0.05, 4.0])
            .b(PLATE, [0.0, 0.4, 0.45, 12.0])
            .pair(0.10, FIRST, -0.6)
            .mallet(0.8, 0.05, 0.12)
            .at(0.05, 0.1)
            .damp(9.95)
            .room(0.1, 1.4)
            .named(b, "Music box", 4.3),
        s().a(TONGUE, [0.0, 2.0, 0.15, 5.0])
            .b(STRING, [0.0, 1.4, 0.25, 18.0])
            .pair(0.65, FIRST, 0.0)
            .mallet(0.5, 0.35, 0.2)
            .at(0.1, 0.2)
            .damp(9.95)
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_AMOUNT, 0.25)])
            .named(b, "Buzzing thumbs", -2.9),
        s().a(TONGUE, [0.0, 6.0, 0.10, 4.0])
            .b(CLOSED, [0.0, 1.8, 0.4, 5.0])
            .pair(0.35, FIRST, 0.1)
            .mallet(0.30, 0.0, 0.05)
            .at(0.1, 0.1)
            .damp(0.5)
            .fx(&[(C::TREM, 1.0), (C::TREM_DEPTH, 0.35)])
            .named(b, "Electric reeds", -1.2),
        s().a(STRING, [0.0, 5.0, 0.30, 32.0])
            .b(PLATE, [-12.0, 0.4, 0.35, 24.0])
            .pair(0.3, FIRST, -0.2)
            .mallet(0.52, 0.05, 0.1)
            .at(0.25, 0.12)
            .damp(0.12)
            .named(b, "Hammered wires", 0.6),
        s().a(STRING, [0.0, 7.0, 0.22, 32.0])
            .b(STRING, [0.0, 7.0, 0.22, 32.0])
            .pair(0.12, BOTH, BOTH)
            .set(&[(B_FINE, 6.0)])
            .mallet(0.75, 0.05, 0.12)
            .at(0.3, 0.1)
            .damp(9.95)
            .room(0.15, 2.0)
            .named(b, "Dulcimer in a hall", -0.9),
        s().a(STRING, [0.0, 2.2, 0.38, 28.0])
            .b(SKIN, [-9.0, 0.35, 0.4, 20.0])
            .pair(0.42, FIRST, 0.05)
            .mallet(0.85, 0.1, 0.15)
            .at(0.12, 0.2)
            .damp(0.4)
            .named(b, "Skin banjo", 3.6),
        s().a(STRING, [0.0, 3.6, 0.42, 24.0])
            .b(PLATE, [-14.0, 0.5, 0.4, 18.0])
            .pair(0.25, FIRST, 0.0)
            .mallet(0.48, 0.0, 0.0)
            .at(0.35, 0.3)
            .damp(0.6)
            .named(b, "Nylon on cedar", 1.2),
        s().a(STRING, [-12.0, 3.0, 0.48, 20.0])
            .b(PLATE, [-12.0, 0.4, 0.5, 14.0])
            .pair(0.3, FIRST, 0.0)
            .mallet(0.30, 0.0, 0.05)
            .at(0.4, 0.3)
            .damp(0.12)
            .set(&[(TENSION, 0.25)])
            .named(b, "Upright and round", 1.3),
        s().a(STRING, [0.0, 0.35, 0.55, 20.0])
            .b(OPEN, [0.0, 0.25, 0.5, 8.0])
            .pair(0.3, FIRST, 0.0)
            .mallet(0.68, 0.1, 0.25)
            .at(0.3, 0.2)
            .named(b, "Muted with the palm", 5.7),
    ]);
    let b = "Bells and bowls";
    out.extend([
        s().a(BELL, [0.0, 14.0, 0.18, 26.0])
            .b(PLATE, [0.0, 0.5, 0.4, 10.0])
            .pair(0.05, FIRST, -0.7)
            .mallet(0.60, 0.05, 0.1)
            .at(0.2, 0.2)
            .damp(9.95)
            .room(0.2, 3.5)
            .named(b, "Church at noon", -3.8),
        s().a(BELL, [24.0, 6.0, 0.08, 14.0])
            .b(BELL, [24.0, 6.0, 0.08, 10.0])
            .pair(0.08, BOTH, BOTH)
            .set(&[(B_FINE, 9.0)])
            .mallet(0.95, 0.0, 0.1)
            .at(0.1, 0.4)
            .damp(9.95)
            .room(0.15, 2.0)
            .named(b, "Sleigh", 0.8),
        s().a(BOWL, [0.0, 16.0, 0.22, 14.0])
            .b(BOWL, [12.0, 9.0, 0.3, 8.0])
            .pair(0.06, FIRST, -0.4)
            .mallet(0.22, 0.0, 0.03)
            .at(0.05, 0.05)
            .damp(9.95)
            .room(0.18, 3.0)
            .named(b, "Bowl on a cushion", -2.7),
        s().a(BOWL, [0.0, 20.0, 0.25, 12.0])
            .b(BOWL, [0.0, 14.0, 0.3, 6.0])
            .pair(0.08, FIRST, -0.5)
            .at(0.0, 0.05)
            .damp(3.0)
            .bow(0.45, 0.9, 0.15)
            .room(0.2, 3.0)
            .named(b, "Round the rim", -2.5),
        s().a(GLASS, [12.0, 6.0, 0.15, 10.0])
            .b(OPEN, [12.0, 0.6, 0.4, 5.0])
            .pair(0.12, FIRST, -0.4)
            .mallet(0.70, 0.0, 0.08)
            .at(0.05, 0.1)
            .damp(9.95)
            .room(0.12, 2.0)
            .named(b, "Cheers", -1.0),
        s().a(GLASS, [0.0, 9.0, 0.30, 8.0])
            .b(GLASS, [12.0, 6.0, 0.35, 4.0])
            .pair(0.05, FIRST, -0.5)
            .at(0.0, 0.05)
            .damp(0.8)
            .bow(0.35, 0.35, 0.1)
            .set(&[(WOBBLE, 0.08)])
            .room(0.2, 2.6)
            .named(b, "Wet fingers", -1.6),
        s().a(BELL, [12.0, 5.0, 0.20, 20.0])
            .b(OPEN, [12.0, 3.0, 0.3, 10.0])
            .pair(0.5, FIRST, 0.1)
            .mallet(0.70, 0.0, 0.1)
            .at(0.4, 0.2)
            .damp(9.95)
            .named(b, "Bell in a pipe", 0.8),
        s().a(PLATE, [0.0, 9.0, 0.16, 32.0])
            .b(PLATE, [7.0, 8.0, 0.16, 32.0])
            .pair(0.35, FIRST, 0.0)
            .mallet(0.35, 0.05, 0.05)
            .at(0.55, 0.3)
            .damp(9.95)
            .set(&[(TENSION, 0.45)])
            .room(0.15, 3.0)
            .named(b, "Gong for tea", -0.4),
        s().a(BELL, [0.0, 7.0, 0.12, 24.0])
            .b(BAR, [12.0, 5.0, 0.12, 10.0])
            .pair(0.15, BOTH, BOTH)
            .mallet(0.82, 0.0, 0.1)
            .at(0.6, 0.6)
            .damp(9.95)
            .named(b, "Tubes of an orchestra", -2.2),
        s().a(BAR, [12.0, 2.6, 0.16, 16.0])
            .b(PLATE, [7.0, 1.2, 0.25, 20.0])
            .pair(0.55, FIRST, 0.0)
            .mallet(0.9, 0.15, 0.3)
            .at(0.15, 0.2)
            .damp(9.95)
            .named(b, "Anvil", 4.4),
    ]);
    let b = "Skins";
    out.extend([
        s().a(KETTLE, [-12.0, 2.2, 0.42, 24.0])
            .b(OPEN, [-12.0, 0.5, 0.5, 4.0])
            .pair(0.15, FIRST, -0.4)
            .mallet(0.22, 0.05, 0.08)
            .at(0.35, 0.3)
            .damp(9.95)
            .set(&[(TENSION, 0.2)])
            .room(0.14, 2.4)
            .named(b, "Kettle and felt", 2.5),
        s().a(SKIN, [-12.0, 0.8, 0.40, 26.0])
            .b(SKIN, [-9.0, 0.6, 0.45, 20.0])
            .pair(0.45, FIRST, -0.1)
            .mallet(0.45, 0.2, 0.2)
            .at(0.7, 0.4)
            .damp(9.95)
            .set(&[(TENSION, 0.5)])
            .named(b, "Two headed tom", 3.9),
        s().a(SKIN, [0.0, 0.35, 0.42, 26.0])
            .b(CLOSED, [0.0, 0.25, 0.5, 6.0])
            .pair(0.5, FIRST, 0.0)
            .mallet(0.60, 0.25, 0.3)
            .at(0.3, 0.3)
            .damp(9.95)
            .set(&[(TENSION, 0.4)])
            .named(b, "Hand on a goblet", 0.9),
        s().a(KETTLE, [0.0, 0.7, 0.30, 20.0])
            .b(KETTLE, [12.0, 0.5, 0.35, 12.0])
            .pair(0.25, FIRST, -0.3)
            .mallet(0.52, 0.1, 0.2)
            .at(0.4, 0.2)
            .damp(9.95)
            .set(&[(TENSION, 0.7)])
            .named(b, "Bending drum", 3.7),
        s().a(SKIN, [0.0, 0.7, 0.38, 28.0])
            .b(STRING, [0.0, 0.9, 0.3, 24.0])
            .pair(0.6, FIRST, 0.2)
            .mallet(0.70, 0.45, 0.35)
            .at(0.5, 0.4)
            .damp(9.95)
            .named(b, "Strings under skin", 0.5),
        s().a(SKIN, [-24.0, 1.4, 0.55, 18.0])
            .b(CLOSED, [-24.0, 0.8, 0.5, 5.0])
            .pair(0.35, FIRST, 0.0)
            .mallet(0.28, 0.1, 0.15)
            .at(0.95, 0.7)
            .damp(9.95)
            .set(&[(TENSION, 0.6)])
            .named(b, "Ox and rope", 2.6),
        s().a(KETTLE, [-12.0, 3.0, 0.40, 22.0])
            .b(BOWL, [0.0, 4.0, 0.3, 8.0])
            .pair(0.2, FIRST, 0.0)
            .mallet(0.25, 0.0, 0.05)
            .at(0.3, 0.3)
            .damp(9.95)
            .set(&[(ROLL, 17.0), (ROLL_SOFT, 0.35)])
            .moved(3, ROLL_SOFT, 0.5)
            .room(0.2, 3.0)
            .named(b, "Storm behind the hill", -3.2),
    ]);
    let b = "Bowed";
    out.extend([
        s().a(MARIMBA, [0.0, 7.0, 0.30, 8.0])
            .b(CLOSED, [0.0, 1.6, 0.4, 4.0])
            .pair(0.25, FIRST, -0.2)
            .at(0.0, 0.3)
            .damp(0.7)
            .bow(0.5, 0.35, 0.15)
            .room(0.2, 3.0)
            .named(b, "Bow on aluminium", 5.3),
        s().a(STRING, [0.0, 3.0, 0.32, 32.0])
            .b(PLATE, [-7.0, 0.35, 0.35, 28.0])
            .pair(0.3, FIRST, 0.1)
            .at(0.25, 0.2)
            .damp(0.2)
            .bow(0.55, 0.12, 0.3)
            .set(&[(WOBBLE, 0.12)])
            .room(0.14, 2.0)
            .named(b, "Gut and spruce", 0.1),
        s().a(STRING, [-12.0, 3.5, 0.36, 32.0])
            .b(PLATE, [-19.0, 0.4, 0.4, 24.0])
            .pair(0.3, FIRST, 0.1)
            .at(0.22, 0.2)
            .damp(0.25)
            .bow(0.6, 0.2, 0.35)
            .set(&[(WOBBLE, 0.10), (WOBBLE_RATE, 5.0)])
            .room(0.14, 2.0)
            .named(b, "Between the knees", 0.8),
        s().a(BAR, [0.0, 5.0, 0.28, 10.0])
            .b(PLATE, [0.0, 2.0, 0.3, 16.0])
            .pair(0.35, FIRST, 0.0)
            .at(0.0, 0.2)
            .damp(1.4)
            .bow(0.7, 0.6, 0.4)
            .room(0.28, 4.5)
            .named(b, "Rusty gate", 1.6),
        s().a(PLATE, [0.0, 7.0, 0.30, 20.0])
            .b(PLATE, [-5.0, 7.0, 0.3, 20.0])
            .pair(0.3, FIRST, 0.0)
            .at(0.2, 0.3)
            .damp(2.5)
            .bow(0.5, 1.2, 0.3)
            .room(0.3, 5.0)
            .named(b, "Slow sheet of steel", 3.0),
        s().a(BELL, [0.0, 9.0, 0.35, 12.0])
            .b(BOWL, [0.0, 8.0, 0.3, 8.0])
            .pair(0.15, FIRST, 0.0)
            .at(0.0, 0.1)
            .damp(2.0)
            .bow(0.4, 1.5, 0.1)
            .room(0.3, 4.0)
            .named(b, "Halo", 1.0),
        s().a(TONGUE, [0.0, 4.0, 0.20, 5.0])
            .b(OPEN, [0.0, 0.9, 0.3, 10.0])
            .pair(0.5, FIRST, 0.2)
            .at(0.0, 0.1)
            .damp(0.3)
            .bow(0.55, 0.2, 0.2)
            .set(&[(WOBBLE, 0.15)])
            .named(b, "Saw and tube", -0.2),
    ]);
    let b = "Blown";
    out.extend([
        s().a(OPEN, [0.0, 0.9, 0.38, 14.0])
            .b(CLOSED, [0.0, 0.5, 0.4, 6.0])
            .pair(0.15, FIRST, -0.5)
            .at(0.4, 0.5)
            .damp(0.15)
            .air(0.0, 0.0, 1400.0, 1.0, [0.06, 0.6, 0.85, 0.12])
            .set(&[(MALLET, OFF), (WOBBLE, 0.07)])
            .room(0.15, 2.0)
            .named(b, "Breath in a tube", 10.7),
        s().a(CLOSED, [0.0, 0.8, 0.30, 12.0])
            .b(OPEN, [12.0, 0.4, 0.4, 6.0])
            .pair(0.2, FIRST, -0.4)
            .at(0.6, 0.6)
            .damp(0.12)
            .air(0.0, 0.0, 2600.0, 1.0, [0.01, 0.12, 0.45, 0.1])
            .set(&[(MALLET, -10.0)])
            .mallet(0.6, 0.6, 0.3)
            .named(b, "Pan pipes with spit", 12.0),
        s().a(OPEN, [0.0, 4.0, 0.25, 16.0])
            .b(OPEN, [7.0, 4.0, 0.25, 12.0])
            .pair(0.1, BOTH, BOTH)
            .damp(1.5)
            .air(0.0, BAND, 900.0, 1.0, [1.2, 2.0, 0.8, 1.5])
            .set(&[(MALLET, OFF)])
            .room(0.3, 5.0)
            .named(b, "Wind in the railing", 16.0),
        s().a(BOWL, [0.0, 7.0, 0.30, 10.0])
            .b(OPEN, [0.0, 2.0, 0.3, 10.0])
            .pair(0.35, FIRST, 0.0)
            .damp(1.5)
            .air(0.0, 0.0, 1800.0, 1.0, [0.8, 2.0, 0.9, 1.2])
            .set(&[(MALLET, OFF)])
            .room(0.3, 4.0)
            .named(b, "Bowl of air", 16.9),
        s().a(STRING, [0.0, 6.0, 0.30, 28.0])
            .b(STRING, [12.0, 6.0, 0.3, 20.0])
            .pair(0.15, FIRST, 0.0)
            .damp(2.0)
            .air(0.0, HIGH, 700.0, 1.0, [1.0, 2.0, 0.8, 1.5])
            .set(&[(MALLET, OFF)])
            .room(0.28, 4.0)
            .named(b, "Harp in the wind", 18.3),
        s().a(PLATE, [0.0, 3.0, 0.22, 28.0])
            .b(OPEN, [0.0, 1.5, 0.3, 10.0])
            .pair(0.3, FIRST, 0.0)
            .damp(1.0)
            .air(0.0, 0.0, 6000.0, 0.45, [0.3, 2.0, 0.9, 1.0])
            .set(&[(MALLET, OFF)])
            .room(0.2, 3.0)
            .named(b, "Rain on a tin roof", 11.4),
        s().a(GLASS, [12.0, 2.5, 0.12, 8.0])
            .b(GLASS, [19.0, 2.5, 0.12, 6.0])
            .pair(0.1, BOTH, BOTH)
            .damp(1.5)
            .air(3.0, 0.0, 9000.0, 0.22, [0.2, 3.0, 0.9, 1.0])
            .set(&[(MALLET, OFF)])
            .room(0.25, 3.0)
            .named(b, "Beads into a glass", 3.9),
        s().a(TONGUE, [0.0, 1.5, 0.2, 5.0])
            .b(SKIN, [0.0, 0.6, 0.4, 18.0])
            .pair(0.4, FIRST, 0.0)
            .damp(0.6)
            .air(0.0, BAND, 2500.0, 0.55, [0.01, 0.5, 0.35, 0.4])
            .set(&[(MALLET, -8.0)])
            .named(b, "Seeds and tongues", 7.6),
    ]);
    let b = "Soft and wide";
    out.extend([
        s().a(MARIMBA, [0.0, 5.0, 0.45, 5.0])
            .b(BOWL, [0.0, 9.0, 0.4, 5.0])
            .pair(0.12, BOTH, BOTH)
            .mallet(0.12, 0.0, 0.0)
            .damp(1.6)
            .set(&[(SPREAD, 0.9)])
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_MIX, 0.4), (C::REVERB, 1.0), (C::REVERB_MIX, 0.3), (C::REVERB_DECAY, 5.0)])
            .named(b, "Felt cloud", 2.9),
        s().a(GLASS, [0.0, 5.0, 0.35, 6.0])
            .b(STRING, [-12.0, 6.0, 0.4, 16.0])
            .pair(0.1, BOTH, BOTH)
            .mallet(0.25, 0.0, 0.0)
            .damp(2.0)
            .air(-8.0, 0.0, 1500.0, 1.0, [1.5, 2.0, 0.7, 2.0])
            .set(&[(SPREAD, 0.9)])
            .room(0.3, 5.0)
            .named(b, "Morning in the valley", -1.9),
        s().a(TONGUE, [0.0, 4.0, 0.25, 3.0])
            .b(TONGUE, [12.0, 3.0, 0.25, 3.0])
            .pair(0.04, BOTH, BOTH)
            .mallet(0.32, 0.0, 0.0)
            .damp(0.9)
            .set(&[(SPREAD, 0.8)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.28), (C::DELAY_BACK, 0.45), (C::REVERB, 1.0), (C::REVERB_MIX, 0.2)])
            .named(b, "Pebbles in a lake", 2.7),
        s().a(BELL, [0.0, 10.0, 0.4, 10.0])
            .b(OPEN, [-12.0, 5.0, 0.4, 10.0])
            .pair(0.25, FIRST, 0.1)
            .mallet(0.15, 0.0, 0.0)
            .damp(2.5)
            .set(&[(SPREAD, 0.7)])
            .room(0.35, 6.0)
            .named(b, "Bells under snow", -0.8),
        s().a(STRING, [0.0, 6.0, 0.45, 14.0])
            .b(BOWL, [12.0, 8.0, 0.35, 6.0])
            .pair(0.25, FIRST, 0.1)
            .mallet(0.28, 0.0, 0.0)
            .damp(1.2)
            .set(&[(BOUNCE, 0.35)])
            .room(0.25, 3.5)
            .named(b, "Second thoughts", 0.4),
    ]);
    let b = "Drawn and strange";
    out.extend([
        s().a(DRAWN, [0.0, 6.0, 0.15, 16.0])
            .b(PLATE, [0.0, 3.0, 0.2, 20.0])
            .pair(0.3, FIRST, -0.1)
            .mallet(0.5, 0.05, 0.1)
            .damp(9.95)
            .drawn(&[
                (1.0, 1.0),
                (1.52, 0.8),
                (2.0, 0.7),
                (2.44, 0.6),
                (2.71, 0.55),
                (3.38, 0.5),
                (4.12, 0.42),
                (4.9, 0.4),
                (5.6, 0.35),
                (6.4, 0.3),
                (7.7, 0.25),
                (8.9, 0.2),
            ])
            .named(b, "Pencil gong", -2.0),
        s().a(DRAWN, [0.0, 3.0, 0.12, 16.0])
            .b(DRAWN, [7.0, 2.4, 0.12, 16.0])
            .pair(0.4, BOTH, BOTH)
            .mallet(0.8, 0.0, 0.1)
            .damp(9.95)
            .drawn(&[(1.0, 1.0), (1.618, 0.8), (2.618, 0.7), (4.236, 0.5), (6.854, 0.35), (11.09, 0.2)])
            .named(b, "Golden numbers", 0.8),
        s().a(PLATE, [-12.0, 6.0, 0.05, 32.0])
            .b(BAR, [5.0, 6.0, 0.05, 16.0])
            .pair(0.95, FIRST, 0.0)
            .mallet(1.0, 0.3, 0.3)
            .at(0.1, 0.1)
            .damp(9.95)
            .room(0.2, 4.0)
            .named(b, "Girder", -3.4),
        s().a(BAR, [0.0, 4.0, 0.10, 14.0])
            .b(BELL, [0.0, 4.0, 0.10, 14.0])
            .pair(0.85, FIRST, 0.0)
            .mallet(0.6, 0.0, 0.1)
            .damp(9.95)
            .set(&[(A_STRETCH, -0.6), (B_STRETCH, 0.5)])
            .named(b, "Two wrong halves", 0.1),
        s().a(STRING, [0.0, 4.0, 0.15, 28.0])
            .b(STRING, [0.0, 4.0, 0.15, 28.0])
            .pair(1.0, FIRST, SECOND)
            .mallet(0.9, 0.2, 0.0)
            .at(0.2, 0.2)
            .damp(1.0)
            .set(&[(B_STRETCH, 0.35)])
            .named(b, "Fence post", -0.8),
        s().a(TONGUE, [0.0, 0.22, 0.10, 6.0])
            .b(CLOSED, [0.0, 0.16, 0.3, 6.0])
            .pair(0.6, FIRST, 0.1)
            .mallet(0.9, 0.1, 0.4)
            .set(&[(BOUNCE, 0.85)])
            .damp(9.95)
            .named(b, "Dropped on the table", 10.2),
        s().a(BOWL, [0.0, 9.0, 0.15, 12.0])
            .b(PLATE, [0.0, 5.0, 0.2, 24.0])
            .pair(0.4, FIRST, 0.0)
            .mallet(0.7, 0.0, 0.1)
            .damp(9.95)
            .set(&[(TENSION, 1.0)])
            .fx(&[(C::PHASER, 1.0), (C::PHASER_MIX, 0.4)])
            .named(b, "Landing", -2.8),
        s().a(SKIN, [0.0, 0.30, 0.2, 24.0]).b(GLASS, [24.0, 1.5, 0.1, 8.0]).pair(0.25, BOTH, BOTH).mallet(0.95, 0.5, 0.4).damp(9.95).named(
            b,
            "Dance of the cutlery",
            7.3,
        ),
    ]);
    // The wheel makes the mallet harder wherever a sound has no plan of its own for it.
    let own = super::DEFS.len();
    out.into_iter().map(|p| if p.name == "Storm behind the hill" { p } else { p.moved(own, 3, 3, HARD, 0.35) }).collect()
}

//! The sounds of Subwright.

use super::P::{self, *};
use crate::beat::voice::{
    BAR, CHIP, CLAP, COWBELL, CYMBAL, DEEP, DIGITAL, FM, GLASS, HARD, HAT, MOUTH, NOISE, RIM, ROUND, SHAKER, SNARE, TOM, ZAP,
};
use wright_core::Preset;
use wright_core::common::C;

const SAW: f32 = 0.0;
const SQUARE: f32 = 1.0;
const MANY: f32 = 2.0;
const FIFTH: f32 = 3.0;
const SINES: f32 = 4.0;
const FOLDED: f32 = 5.0;
const GROWL: f32 = 6.0;
const PIPES: f32 = 7.0;
/// Kinds of dirt.
const TAPE: f32 = 1.0;
const TUBE: f32 = 2.0;
const CLIP: f32 = 3.0;
const FOLD: f32 = 4.0;
const FUZZ: f32 = 5.0;
const RECTIFY: f32 = 6.0;
const CRUSH: f32 = 7.0;
/// Lengths and slides.
const HELD: f32 = 0.0;
const FULL: f32 = 1.0;
const TIED: f32 = 1.0;
const ALWAYS: f32 = 2.0;

struct Sound(Vec<(usize, f32)>, Vec<(C, f32)>);

impl Sound {
    fn new() -> Self {
        Self(vec![], vec![])
    }
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    /// Drop in semitones, its time, and the decay.
    fn low(self, drop: f32, time: f32, decay: f32) -> Self {
        self.set(&[(DROP, drop), (DROP_TIME, time), (DECAY, decay)])
    }
    /// Kind, level, tuning, cutoff, sweep and decay of the middle.
    fn mid(self, kind: f32, [level, tune, cut, sweep, decay]: [f32; 5]) -> Self {
        self.set(&[(MID_KIND, kind), (MID, level), (MID_TUNE, tune), (MID_CUT, cut), (MID_ENV, sweep), (MID_DECAY, decay)])
    }
    /// Model, level, tuning, decay and colour of the top.
    fn top(self, kind: f32, [level, tune, decay, color]: [f32; 4]) -> Self {
        self.set(&[(TOP_KIND, kind), (TOP, level), (TOP_TUNE, tune), (TOP_DECAY, decay), (TOP_COLOR, color)])
    }
    fn dirt(self, kind: f32, amount: f32, clean: f32) -> Self {
        self.set(&[(DIRT_KIND, kind), (DIRT, amount), (CLEAN, clean)])
    }
    fn heard(self, amount: f32, odd: f32, high: f32) -> Self {
        self.set(&[(HARM, amount), (HARM_COLOR, odd), (HARM_HIGH, high)])
    }
    fn long(self, slide: f32, time: f32) -> Self {
        self.set(&[(SLIDE, slide), (GLIDE, time)])
    }
    /// Plays like a bass: as long as the key is down.
    fn bass(self, attack: f32, sustain: f32, release: f32) -> Self {
        self.set(&[(LENGTH, HELD), (ATTACK, attack), (SUSTAIN, sustain), (RELEASE, release)])
    }
    fn fx(mut self, all: &[(C, f32)]) -> Self {
        self.1.extend(all);
        self
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let s = self.set(&[(LEVEL, level)]);
        Preset::new(bank, name).with(&s.0).fx(super::DEFS.len(), &s.1)
    }
}

pub fn all() -> Vec<Preset> {
    let s = Sound::new;
    let mut out = Vec::new();
    let b = "Long kicks";
    out.extend([
        s().low(24.0, 0.045, 2.6).heard(0.25, 0.35, 0.3).top(RIM, [-16.0, 0.0, 0.1, 0.3]).named(b, "Deep and long", 2.9),
        s().low(14.0, 0.030, 1.3).heard(0.12, 0.2, 0.2).named(b, "Round and short", 5.5),
        s().low(30.0, 0.050, 3.2).dirt(0.0, 0.42, 20.0).heard(0.3, 0.5, 0.4).top(SNARE, [-20.0, 7.0, 0.05, 0.8]).named(
            b,
            "Warm and loud",
            0.3,
        ),
        s().low(36.0, 0.060, 4.5).dirt(CLIP, 0.55, 60.0).heard(0.35, 0.7, 0.5).top(HARD, [-10.0, 0.0, 0.1, 0.6]).named(
            b,
            "Street shaker",
            0.3,
        ),
        s().low(20.0, 0.025, 6.0).heard(0.4, 0.15, 0.2).long(ALWAYS, 0.16).named(b, "Endless slide", -3.0),
        s().low(48.0, 0.120, 1.8).set(&[(DROP_BOW, 0.8)]).heard(0.2, 0.5, 0.5).named(b, "Big fall", 4.5),
        s().low(12.0, 0.018, 2.2).set(&[(SHAPE, 0.55)]).dirt(TUBE, 0.35, 45.0).named(b, "Square shoulders", 1.3),
        s().low(26.0, 0.040, 2.4).dirt(TAPE, 0.6, 20.0).set(&[(DIRT_TONE, 2400.0), (PRESS, 0.4)]).heard(0.3, 0.2, 0.1).named(
            b,
            "On old tape",
            1.9,
        ),
        s().low(40.0, 0.020, 0.7).top(HARD, [-6.0, 2.0, 0.2, 0.5]).set(&[(PRESS, 0.35)]).named(b, "Tight fist", 6.2),
        s().low(24.0, 0.045, 3.0).set(&[(DUCK, 0.0), (ATTACK, 0.05), (DROP, 0.0)]).heard(0.35, 0.3, 0.3).named(b, "Without a knock", 2.1),
    ]);
    let b = "Dirty kicks";
    out.extend([
        s().low(30.0, 0.050, 3.4).dirt(FUZZ, 0.45, 50.0).set(&[(DIRT_TONE, 5200.0)]).top(CLAP, [-20.0, 0.0, 0.1, 0.4]).named(
            b,
            "Torn speaker",
            -0.5,
        ),
        s().low(36.0, 0.070, 3.0).dirt(FOLD, 0.55, 45.0).set(&[(DIRT_TONE, 4000.0)]).named(b, "Folded steel", -3.4),
        s().low(24.0, 0.040, 2.6).dirt(CRUSH, 0.6, 60.0).top(CHIP, [-14.0, 12.0, 0.1, 0.4]).named(b, "Eight bits deep", 2.8),
        s().low(28.0, 0.045, 3.2).dirt(RECTIFY, 0.65, 40.0).named(b, "Octave ghost", 5.1),
        s().low(33.0, 0.055, 4.0).dirt(CLIP, 0.95, 20.0).set(&[(DIRT_TONE, 7000.0), (PRESS, 0.5)]).top(HARD, [-8.0, 0.0, 0.1, 0.9]).named(
            b,
            "Everything red",
            2.1,
        ),
        s().low(24.0, 0.035, 2.8)
            .dirt(CLIP, 0.7, 90.0)
            .set(&[(FILTER, 1.0), (CUT, 500.0), (SWEEP, 0.6), (SWEEP_TIME, 0.5), (PEAK, 0.4)])
            .named(b, "Closing jaw", 0.9),
        s().low(45.0, 0.090, 2.0).dirt(FUZZ, 0.8, 20.0).set(&[(DIRT_TONE, 1800.0), (HOLD, 0.15)]).named(b, "Blown fuse", 4.5),
        s().low(20.0, 0.030, 3.0).dirt(TUBE, 0.7, 20.0).set(&[(LEAN, 0.4)]).heard(0.4, 0.1, 0.2).named(b, "Valve and iron", 2.8),
    ]);
    let b = "Trap and drill";
    out.extend([
        s().low(24.0, 0.030, 3.5).long(ALWAYS, 0.12).dirt(0.0, 0.45, 35.0).heard(0.35, 0.6, 0.5).top(RIM, [-12.0, 5.0, 0.1, 0.1]).named(
            b,
            "Drill slide",
            -1.5,
        ),
        s().low(12.0, 0.012, 2.8).long(TIED, 0.07).dirt(CLIP, 0.35, 55.0).top(HAT, [-22.0, 4.0, 0.02, 0.7]).heard(0.3, 0.6, 0.6).named(
            b,
            "Quick tie",
            0.0,
        ),
        s().low(0.0, 0.010, 3.2).set(&[(SHAPE, 0.35)]).long(ALWAYS, 0.22).dirt(TAPE, 0.5, 20.0).heard(0.4, 0.4, 0.4).named(
            b,
            "Smooth snake",
            -1.9,
        ),
        s().low(30.0, 0.040, 2.4).mid(SAW, [-20.0, 12.0, 700.0, 0.4, 0.5]).dirt(CLIP, 0.4, 60.0).named(b, "Teeth in front", 0.6),
        s().low(22.0, 0.035, 5.0)
            .dirt(TUBE, 0.55, 40.0)
            .top(COWBELL, [-20.0, 0.0, 0.1, 0.5])
            .heard(0.3, 0.5, 0.3)
            .set(&[(PRESS, 0.4)])
            .named(b, "South side", 0.5),
        s().low(36.0, 0.045, 3.0).mid(SQUARE, [-22.0, 24.0, 2600.0, 0.2, 0.25]).top(ZAP, [-14.0, 12.0, 0.1, 0.3]).named(
            b,
            "Laser dot",
            2.2,
        ),
        s().low(24.0, 0.040, 4.0).long(ALWAYS, 0.3).set(&[(BOW, 0.7)]).mid(SINES, [-18.0, 12.0, 3000.0, 0.0, 1.5]).named(
            b,
            "Slow siren",
            -2.8,
        ),
        s().low(18.0, 0.020, 1.0).dirt(CLIP, 0.6, 70.0).top(SNARE, [-10.0, 0.0, 0.2, 0.6]).set(&[(PRESS, 0.5)]).named(
            b,
            "Short temper",
            5.2,
        ),
    ]);
    let b = "Pure subs";
    out.extend([
        s().low(0.0, 0.01, 4.0).bass(0.004, 1.0, 0.08).named(b, "Only the bottom", -2.5),
        s().low(0.0, 0.01, 4.0).bass(0.004, 1.0, 0.08).heard(0.6, 0.0, 0.2).named(b, "Bottom you can hear", -2.2),
        s().low(0.0, 0.01, 4.0).bass(0.003, 0.9, 0.06).set(&[(SHAPE, 0.75)]).set(&[(FILTER, 1.0), (CUT, 260.0)]).named(
            b,
            "Rounded square",
            -1.9,
        ),
        s().low(0.0, 0.01, 1.2).bass(0.12, 0.8, 0.5).heard(0.35, 0.3, 0.3).named(b, "Slow breath", -0.5),
        s().low(12.0, 0.015, 0.6).bass(0.001, 0.35, 0.05).heard(0.3, 0.4, 0.4).named(b, "Plucked bottom", 6.4),
        s().low(0.0, 0.01, 4.0).bass(0.005, 1.0, 0.1).set(&[(LEAN, 0.8)]).named(b, "Leaning tower", -2.7),
        s().low(0.0, 0.01, 4.0).bass(0.003, 1.0, 0.08).set(&[(DUCK, 0.9), (DUCK_RATE, 1.0), (DUCK_LEN, 0.3)]).heard(0.4, 0.2, 0.3).named(
            b,
            "Out of the kick's way",
            -2.2,
        ),
    ]);
    let b = "Basses";
    out.extend([
        s().low(0.0, 0.01, 1.2).bass(0.002, 0.7, 0.08).mid(SAW, [-10.0, 0.0, 500.0, 0.55, 0.8]).named(b, "Two floors", 0.1),
        s().low(0.0, 0.01, 2.0)
            .bass(0.003, 0.9, 0.12)
            .mid(MANY, [-9.0, 12.0, 900.0, 0.25, 6.0])
            .set(&[(MID_COLOR, 0.6), (MID_WIDE, 0.9)])
            .named(b, "Wide reese", -1.8),
        s().low(0.0, 0.01, 0.5).bass(0.001, 0.3, 0.05).mid(SQUARE, [-9.0, 0.0, 700.0, 0.6, 0.3]).set(&[(MID_PEAK, 0.55)]).named(
            b,
            "Rubber ball",
            7.3,
        ),
        s().low(0.0, 0.01, 2.0).bass(0.002, 0.8, 0.08).mid(SINES, [-8.0, 12.0, 6000.0, 0.2, 0.7]).set(&[(MID_COLOR, 0.4)]).named(
            b,
            "Glass floor",
            -1.1,
        ),
        s().low(0.0, 0.01, 2.0)
            .bass(0.004, 0.9, 0.1)
            .mid(GROWL, [-8.0, 12.0, 420.0, 0.35, 3.0])
            .dirt(TUBE, 0.4, 110.0)
            .set(&[(MID_COLOR, 0.5)])
            .named(b, "Growling cellar", -2.0),
        s().low(0.0, 0.01, 1.5).bass(0.002, 0.8, 0.07).mid(PIPES, [-10.0, 12.0, 4000.0, 0.0, 9.0]).set(&[(MID_COLOR, 0.6)]).named(
            b,
            "House organ",
            -1.0,
        ),
        s().low(0.0, 0.01, 1.8)
            .bass(0.002, 0.7, 0.1)
            .mid(FOLDED, [-9.0, 12.0, 3500.0, 0.3, 0.9])
            .set(&[(MID_COLOR, 0.7)])
            .named(b, "Origami", -0.3),
        s().low(0.0, 0.01, 1.2)
            .bass(0.001, 0.5, 0.06)
            .mid(FIFTH, [-10.0, 12.0, 1200.0, 0.4, 0.5])
            .set(&[(MID_COLOR, 0.8)])
            .dirt(CLIP, 0.35, 90.0)
            .named(b, "Fist and fifth", -0.9),
        s().low(12.0, 0.01, 0.45).bass(0.001, 0.0, 0.05).mid(SAW, [-12.0, 0.0, 380.0, 0.7, 0.18]).top(TOM, [-16.0, 12.0, 0.1, 0.3]).named(
            b,
            "Finger on a string",
            8.9,
        ),
        s().low(0.0, 0.01, 0.35)
            .bass(0.001, 0.15, 0.03)
            .mid(SAW, [-7.0, 0.0, 260.0, 0.75, 0.22])
            .set(&[(MID_PEAK, 0.82)])
            .dirt(0.0, 0.4, 70.0)
            .long(TIED, 0.06)
            .named(b, "Acid cellar", 7.4),
        s().low(0.0, 0.01, 3.0)
            .bass(0.003, 1.0, 0.1)
            .mid(MANY, [-6.0, 12.0, 1500.0, 0.1, 9.0])
            .set(&[(MID_COLOR, 0.9), (MID_WIDE, 1.0), (MID_PEAK, 0.3)])
            .dirt(FUZZ, 0.35, 130.0)
            .named(b, "Swarm", -2.9),
        s().low(0.0, 0.01, 3.0).bass(0.002, 1.0, 0.06).mid(SQUARE, [-12.0, 0.0, 420.0, 0.0, 9.0]).set(&[(MID_COLOR, 0.1)]).named(
            b,
            "Hollow tube",
            -2.9,
        ),
    ]);
    let b = "Moving";
    out.extend([
        s().low(0.0, 0.01, 3.0)
            .bass(0.003, 1.0, 0.1)
            .mid(GROWL, [-6.0, 12.0, 300.0, 0.0, 9.0])
            .set(&[(MID_COLOR, 0.35)])
            .dirt(CLIP, 0.45, 120.0)
            .fx(&[(C::LFO1_SYNC, 7.0)])
            .named(b, "Talking wobble", -2.0),
        s().low(0.0, 0.01, 3.0)
            .bass(0.003, 1.0, 0.1)
            .mid(SAW, [-6.0, 0.0, 200.0, 0.0, 9.0])
            .set(&[(MID_PEAK, 0.5)])
            .dirt(TUBE, 0.4, 100.0)
            .fx(&[(C::LFO1_SYNC, 5.0)])
            .named(b, "Quarter wobble", -2.1),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.1)
            .mid(FOLDED, [-9.0, 12.0, 5000.0, 0.0, 9.0])
            .set(&[(MID_COLOR, 0.3)])
            .fx(&[(C::LFO1_RATE, 0.4)])
            .named(b, "Slow bloom", -2.4),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.1)
            .set(&[(DUCK, 1.0), (DUCK_RATE, 0.0), (DUCK_LEN, 0.16)])
            .mid(MANY, [-9.0, 12.0, 1100.0, 0.0, 9.0])
            .named(b, "Pumping eighths", -2.4),
        s().low(0.0, 0.01, 4.0)
            .bass(0.02, 1.0, 0.4)
            .mid(SINES, [-11.0, 19.0, 5000.0, 0.0, 9.0])
            .set(&[(MID_COLOR, 0.2)])
            .fx(&[(C::LFO1_RATE, 5.4), (C::REVERB, 1.0), (C::REVERB_MIX, 0.18)])
            .named(b, "Whale at night", -1.9),
        s().low(0.0, 0.01, 4.0).bass(0.003, 1.0, 0.1).dirt(FOLD, 0.35, 60.0).fx(&[(C::LFO1_SYNC, 4.0)]).named(b, "Turning screw", -3.6),
    ]);
    let b = "Struck and strange";
    out.extend([
        s().low(24.0, 0.04, 2.2).top(BAR, [-10.0, -12.0, 0.4, 0.1]).set(&[(TOP_KEY, 1.0)]).named(b, "Log and bottom", 3.5),
        s().low(16.0, 0.03, 2.6).top(GLASS, [-20.0, 0.0, 0.3, 0.6]).heard(0.3, 0.8, 0.8).named(b, "Coin on concrete", 3.1),
        s().low(24.0, 0.05, 3.0).top(MOUTH, [-8.0, 0.0, 0.3, 0.2]).set(&[(TOP_KEY, 1.0)]).named(b, "It said something", 2.2),
        s().low(60.0, 0.30, 3.0).set(&[(DROP_BOW, 0.1)]).heard(0.3, 0.5, 0.5).named(b, "Falling lift", 2.7),
        s().low(24.0, 0.04, 2.8)
            .top(FM, [-12.0, 12.0, 0.5, 0.6])
            .set(&[(TOP_KEY, 1.0)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_MIX, 0.2), (C::REVERB_DECAY, 3.0)])
            .named(b, "Bell under water", 3.2),
        s().low(30.0, 0.05, 1.6).top(NOISE, [-12.0, 0.0, 0.35, 0.3]).set(&[(TOP_BEND, 0.15)]).named(b, "Wave on a wall", 4.8),
        s().low(36.0, 0.035, 0.9).top(DIGITAL, [-6.0, 0.0, 0.3, 0.7]).dirt(FOLD, 0.3, 70.0).named(b, "Broken elevator", 1.8),
        s().low(7.0, 0.20, 5.0)
            .set(&[(ATTACK, 0.4), (DROP_BOW, 0.0)])
            .dirt(TAPE, 0.4, 20.0)
            .mid(PIPES, [-14.0, 24.0, 2500.0, 0.0, 5.0])
            .named(b, "Ship's horn", -1.7),
        s().low(24.0, 0.03, 1.4).top(SHAKER, [-12.0, 0.0, 0.4, 0.5]).mid(SQUARE, [-20.0, 24.0, 5000.0, 0.0, 0.06]).named(
            b,
            "Sand and stone",
            5.3,
        ),
    ]);
    let b = "Chords";
    out.extend([
        s().low(0.0, 0.01, 3.0)
            .bass(0.01, 0.8, 0.3)
            .set(&[(MODE, 1.0), (OCTAVE, 0.0)])
            .mid(MANY, [-8.0, 0.0, 1400.0, 0.3, 4.0])
            .set(&[(MID_WIDE, 1.0)])
            .named(b, "Wide low chords", -4.4),
        s().low(12.0, 0.02, 1.4).set(&[(MODE, 1.0), (OCTAVE, 0.0), (LENGTH, FULL)]).mid(SINES, [-9.0, 12.0, 5000.0, 0.2, 0.8]).named(
            b,
            "Soft hammers",
            -0.8,
        ),
        s().low(0.0, 0.01, 5.0)
            .bass(0.5, 0.9, 1.2)
            .set(&[(MODE, 1.0), (OCTAVE, 0.0)])
            .mid(PIPES, [-9.0, 12.0, 2200.0, 0.0, 9.0])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_MIX, 0.3)])
            .named(b, "Under the choir", -3.6),
    ]);
    out.extend(more());
    // Movement for the group that has its name from it.
    let own = super::DEFS.len();
    let out = out
        .into_iter()
        .map(|p| match p.name.as_str() {
            "Talking wobble" => p.moved(own, 0, 1, MID_CUT, 0.38).moved(own, 1, 1, MID_COLOR, 0.35),
            "Quarter wobble" => p.moved(own, 0, 1, MID_CUT, 0.45),
            "Slow bloom" => p.moved(own, 0, 1, MID_COLOR, 0.45),
            "Whale at night" => p.moved(own, 0, 1, FINE, 0.25),
            "Turning screw" => p.moved(own, 0, 1, DIRT, 0.4),
            _ => p.moved(own, 0, 3, DIRT, 0.4),
        })
        .collect();
    together(out)
}

/// Everything that came with the second round: more of each bank, and banks for reese basses, plucks and kicks.
fn more() -> Vec<Preset> {
    let s = Sound::new;
    let own = super::DEFS.len();
    // Sources of movement.
    let (one, two, loud, random) = (1, 2, 8, 9);
    let mut out = Vec::new();

    let b = "Long kicks";
    out.extend([
        s().low(24.0, 0.035, 4.0).heard(0.12, 0.0, 0.1).named(b, "Clean and long", 1.0),
        s().low(17.0, 0.018, 0.55).heard(0.1, 0.1, 0.1).set(&[(HOLD, 0.02)]).named(b, "Clean and short", 8.4),
        s().low(4.0, 0.080, 3.0).set(&[(ATTACK, 0.022), (LEAN, 0.25)]).heard(0.4, 0.0, 0.3).named(b, "Soft start", 2.1),
        s().low(28.0, 0.030, 2.8).top(CHIP, [3.0, 24.0, 0.06, 0.9]).set(&[(TOP_PUNCH, 1.0)]).heard(0.0, 0.4, 0.4).named(
            b,
            "Click and tail",
            2.5,
        ),
        s().low(20.0, 0.050, 3.6)
            .dirt(TAPE, 0.75, 20.0)
            .set(&[(DIRT_TONE, 1500.0)])
            .fx(&[(C::LFO1_RATE, 0.7), (C::LFO1_SHAPE, 6.0)])
            .named(b, "Worn tape", 1.4)
            .moved(own, 1, one, FINE, 0.28),
        s().low(12.0, 0.014, 0.38).set(&[(HOLD, 0.11), (PRESS, 0.45)]).dirt(CLIP, 0.42, 85.0).top(HARD, [-9.0, 5.0, 0.12, 0.4]).named(
            b,
            "Detroit bounce",
            6.0,
        ),
        s().low(30.0, 0.045, 2.2)
            .dirt(CLIP, 0.75, 55.0)
            .top(COWBELL, [-8.0, 0.0, 0.35, 0.5])
            .set(&[(TOP_KEY, 1.0), (DIRT_TONE, 4500.0)])
            .named(b, "Cowbell phonk", 3.1),
        s().low(24.0, 0.050, 2.8)
            .dirt(CRUSH, 0.42, 20.0)
            .set(&[(DIRT_TONE, 2600.0)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_KIND, 2.0), (C::DRIVE_AMOUNT, 0.45), (C::DRIVE_TONE, 0.3)])
            .named(b, "Night phonk", 0.8),
        s().low(24.0, 0.040, 2.4).set(&[(SHAPE, 0.28)]).heard(0.95, 1.0, 0.9).named(b, "Hollow log", 2.7),
        s().low(12.0, 0.450, 3.4).set(&[(DROP_BOW, 0.0)]).heard(0.3, 0.3, 0.3).dirt(TUBE, 0.3, 50.0).named(b, "Lazy fall", -0.2),
        s().low(36.0, 0.030, 0.12).bass(0.0005, 0.42, 0.05).heard(0.35, 0.5, 0.4).top(RIM, [-10.0, -5.0, 0.1, 0.5]).named(
            b,
            "Punch, then a floor",
            7.5,
        ),
        s().low(24.0, 0.040, 2.4)
            .top(CLAP, [-14.0, -3.0, 0.2, 0.4])
            .heard(0.3, 0.4, 0.4)
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 2.6), (C::REVERB_TONE, 0.35), (C::REVERB_MIX, 0.3)])
            .named(b, "In a car park", 4.4),
        s().low(24.0, 0.040, 3.0).mid(MANY, [-13.0, 24.0, 2600.0, -0.25, 3.5]).set(&[(MID_WIDE, 1.0), (MID_COLOR, 0.7)]).named(
            b,
            "Wide skirt",
            2.3,
        ),
        s().low(24.0, 0.030, 1.6)
            .set(&[(LEAN, 1.0), (SHAPE, 0.2)])
            .dirt(TAPE, 0.4, 20.0)
            .fx(&[(C::TREM, 1.0), (C::TREM_KIND, 1.0), (C::TREM_SYNC, 10.0), (C::TREM_DEPTH, 0.75)])
            .named(b, "Stuttering tail", 6.0),
    ]);

    let b = "Dirty kicks";
    out.extend([
        s().low(30.0, 0.060, 3.0)
            .dirt(FUZZ, 0.95, 20.0)
            .set(&[(DIRT_TONE, 9000.0), (FILTER, 1.0), (CUT, 1100.0), (PEAK, 0.6), (SWEEP, 0.35), (SWEEP_TIME, 1.2)])
            .named(b, "Amplifier on fire", 5.5),
        s().low(28.0, 0.040, 1.8).dirt(CRUSH, 0.75, 20.0).set(&[(FILTER, 2.0), (CUT, 190.0), (PEAK, 0.5)]).heard(0.6, 0.8, 0.9).named(
            b,
            "Through a telephone",
            6.5,
        ),
        s().low(24.0, 0.045, 2.8).dirt(FOLD, 0.85, 180.0).set(&[(DIRT_TONE, 12_000.0)]).heard(0.8, 0.4, 0.8).named(b, "Split in two", -1.8),
        s().low(20.0, 0.030, 2.6)
            .dirt(RECTIFY, 0.95, 90.0)
            .fx(&[(C::PHASER, 1.0), (C::PHASER_RATE, 0.4), (C::PHASER_DEPTH, 0.8), (C::PHASER_BACK, 0.6), (C::PHASER_MIX, 0.6)])
            .named(b, "Oil on water", 1.8),
        s().low(36.0, 0.050, 0.9).dirt(CLIP, 1.0, 35.0).set(&[(HOLD, 0.2), (SHAPE, 1.0)]).named(b, "Brick", 7.6),
        s().low(24.0, 0.050, 3.6)
            .dirt(FUZZ, 0.55, 100.0)
            .fx(&[(C::LFO1_SYNC, 9.0), (C::LFO1_SHAPE, 4.0)])
            .set(&[(DIRT_TONE, 1400.0)])
            .named(b, "Chewed in triplets", 0.0)
            .moved(own, 1, one, DIRT_TONE, 0.4),
    ]);

    let b = "Trap and drill";
    out.extend([
        s().low(12.0, 0.020, 3.0).long(ALWAYS, 0.07).set(&[(BOW, -0.6)]).heard(0.18, 0.2, 0.2).named(b, "Clean drill slide", -2.3),
        s().low(24.0, 0.030, 3.0)
            .long(ALWAYS, 0.14)
            .mid(GROWL, [-10.0, 12.0, 520.0, 0.3, 2.2])
            .dirt(CLIP, 0.5, 80.0)
            .set(&[(MID_COLOR, 0.7)])
            .named(b, "Drill with a growl", -1.3),
        s().low(12.0, 0.020, 4.0).long(ALWAYS, 0.42).set(&[(BOW, 1.0), (LEAN, 0.5)]).dirt(TUBE, 0.6, 60.0).named(b, "Up and over", -0.4),
        s().low(24.0, 0.035, 2.6).top(GLASS, [0.0, 24.0, 0.7, 0.3]).set(&[(TOP_KEY, 1.0), (TOP_BEND, 0.0)]).heard(0.2, 0.0, 0.2).named(
            b,
            "Glass on top",
            3.2,
        ),
        s().low(33.0, 0.040, 2.4)
            .set(&[(SHAPE, 1.0)])
            .dirt(CLIP, 0.8, 20.0)
            .mid(SAW, [-14.0, 24.0, 3800.0, 0.3, 1.2])
            .top(HARD, [-8.0, 7.0, 0.08, 0.9])
            .named(b, "Rage", 3.9),
        s().low(24.0, 0.040, 3.6).dirt(RECTIFY, 0.4, 45.0).set(&[(FILTER, 1.0), (CUT, 170.0), (PEAK, 0.35)]).long(TIED, 0.1).named(
            b,
            "Dark corner",
            3.5,
        ),
        s().low(33.0, 0.022, 0.32).set(&[(HOLD, 0.05), (PRESS, 0.6)]).dirt(CLIP, 0.5, 75.0).top(CLAP, [-7.0, 3.0, 0.12, 0.7]).named(
            b,
            "Knock knock",
            5.4,
        ),
        s().low(24.0, 0.040, 3.2)
            .mid(PIPES, [-17.0, 36.0, 9000.0, 0.0, 2.6])
            .set(&[(MID_COLOR, 0.0)])
            .long(ALWAYS, 0.18)
            .fx(&[(C::LFO1_RATE, 5.6), (C::REVERB, 1.0), (C::REVERB_MIX, 0.15)])
            .named(b, "Whistle on top", -1.8)
            .moved(own, 1, one, FINE, 0.16),
        s().low(24.0, 0.030, 2.6).mid(FIFTH, [-11.0, 12.0, 900.0, 0.35, 1.6]).set(&[(MID_COLOR, 1.0)]).dirt(TAPE, 0.5, 60.0).named(
            b,
            "Fifth in the tail",
            0.5,
        ),
        s().low(24.0, 0.025, 0.9).set(&[(OCTAVE, 0.0), (LEAN, 0.6)]).dirt(TUBE, 0.35, 90.0).top(RIM, [-12.0, 12.0, 0.1, 0.8]).named(
            b,
            "Small and high",
            5.1,
        ),
        s().low(48.0, 0.160, 2.6)
            .long(ALWAYS, 0.10)
            .top(ZAP, [-6.0, 24.0, 0.25, 0.2])
            .dirt(CLIP, 0.35, 60.0)
            .fx(&[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 2.0),
                (C::DELAY_SYNC, 8.0),
                (C::DELAY_BACK, 0.3),
                (C::DELAY_TONE, 0.6),
                (C::DELAY_MIX, 0.18),
            ])
            .named(b, "Falling star", -1.8),
    ]);

    let b = "Pure subs";
    out.extend([
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.09)
            .mid(PIPES, [-6.0, 12.0, 240.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.0), (MID_PEAK, 0.0)])
            .named(b, "Octave pair", -2.4),
        s().low(0.0, 0.01, 4.0).bass(0.003, 1.0, 0.07).heard(0.8, 1.0, 0.0).named(b, "Triangle floor", -1.5),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.07)
            .heard(0.25, 0.2, 0.2)
            .fx(&[(C::LFO1_SYNC, 7.0)])
            .named(b, "Eighths from below", -3.1)
            .moved(own, 1, one, SUB, 0.3),
        s().low(0.0, 0.01, 4.0).bass(0.45, 1.0, 0.9).set(&[(SHAPE, 0.45), (FILTER, 1.0), (CUT, 180.0)]).named(b, "Slow tide", 0.3),
        s().low(0.0, 0.01, 4.0).bass(0.004, 1.0, 0.12).long(TIED, 0.18).set(&[(LEAN, 0.35)]).heard(0.45, 0.6, 0.6).named(
            b,
            "Tied together",
            -2.0,
        ),
        s().low(0.0, 0.01, 4.0)
            .bass(0.02, 1.0, 0.15)
            .set(&[(DUCK, 1.0), (DUCK_RATE, 1.0), (DUCK_LEN, 0.62), (DUCK_BOW, 0.8), (SHAPE, 0.6)])
            .heard(0.5, 0.0, 0.6)
            .named(b, "Breathes on the beat", -3.8),
        s().low(5.0, 0.006, 0.18).bass(0.0005, 0.0, 0.03).set(&[(LEAN, 0.3)]).heard(0.4, 0.0, 0.4).named(b, "Tiny sub", 7.0),
    ]);

    let b = "Basses";
    out.extend([
        s().low(0.0, 0.01, 2.0)
            .bass(0.002, 0.85, 0.06)
            .mid(SAW, [-4.0, 12.0, 2600.0, 0.2, 5.0])
            .set(&[(MID_COLOR, 0.0)])
            .dirt(CLIP, 0.55, 140.0)
            .named(b, "Bare saw", -1.5),
        s().low(0.0, 0.01, 1.4)
            .bass(0.001, 0.7, 0.05)
            .mid(PIPES, [-5.0, 12.0, 6000.0, 0.3, 3.0])
            .set(&[(MID_COLOR, 1.0)])
            .dirt(TUBE, 0.55, 120.0)
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 1.0), (C::CHORUS_MIX, 0.4)])
            .named(b, "Turning speaker", -0.5),
        s().low(0.0, 0.01, 0.8)
            .bass(0.001, 0.5, 0.05)
            .mid(SINES, [-3.0, 0.0, 9000.0, 0.0, 0.5])
            .set(&[(MID_COLOR, 0.8)])
            .top(HAT, [-20.0, 0.0, 0.03, 0.4])
            .named(b, "Electric tines", 3.5),
        s().low(0.0, 0.01, 2.0)
            .bass(0.03, 0.9, 0.15)
            .mid(SQUARE, [-7.0, 12.0, 260.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.75), (MID_PEAK, 0.6), (FILTER, 1.0), (CUT, 1500.0)])
            .long(TIED, 0.09)
            .named(b, "Clarinet in the cellar", -1.7),
        s().low(0.0, 0.01, 1.6)
            .bass(0.002, 0.8, 0.08)
            .mid(FOLDED, [-5.0, 0.0, 5000.0, 0.0, 4.0])
            .set(&[(MID_COLOR, 1.0)])
            .dirt(RECTIFY, 0.45, 100.0)
            .named(b, "Bent iron", -0.0),
        s().low(12.0, 0.03, 1.2)
            .bass(0.001, 0.55, 0.07)
            .mid(SAW, [-8.0, 12.0, 700.0, 0.5, 0.4])
            .top(RIM, [-10.0, 0.0, 0.08, 0.6])
            .set(&[(PRESS, 0.5), (MID_COLOR, 0.2)])
            .named(b, "Thumb and pop", 2.7),
    ]);

    let b = "Moving";
    out.extend([
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.08)
            .mid(SAW, [-3.0, 12.0, 260.0, 0.0, 10.0])
            .set(&[(MID_PEAK, 0.65)])
            .dirt(CLIP, 0.5, 120.0)
            .fx(&[(C::LFO1_SYNC, 9.0), (C::LFO1_SHAPE, 3.0)])
            .named(b, "Triplet jaws", -1.8)
            .moved(own, 1, one, MID_CUT, 0.42),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.08)
            .mid(FOLDED, [-4.0, 12.0, 3500.0, 0.0, 10.0])
            .dirt(FUZZ, 0.4, 130.0)
            .fx(&[(C::LFO1_SYNC, 10.0), (C::LFO1_SHAPE, 5.0)])
            .named(b, "Loose wires", -2.2)
            .moved(own, 1, one, MID_CUT, 0.35)
            .moved(own, 2, one, MID_COLOR, 0.4),
        s().low(0.0, 0.01, 4.0)
            .bass(0.004, 1.0, 0.1)
            .mid(GROWL, [-3.0, 24.0, 700.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.2)])
            .dirt(FOLD, 0.45, 130.0)
            .fx(&[(C::LFO1_SYNC, 6.0), (C::LFO2_SYNC, 3.0)])
            .named(b, "Two mouths", -3.5)
            .moved(own, 1, one, MID_CUT, 0.3)
            .moved(own, 2, two, MID_COLOR, 0.5),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.1)
            .mid(SQUARE, [-6.0, 12.0, 1800.0, 0.0, 10.0])
            .fx(&[(C::LFO1_RATE, 0.35), (C::LFO1_SHAPE, 1.0)])
            .named(b, "Breathing square", -2.6)
            .moved(own, 1, one, MID_COLOR, 0.5),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.1)
            .mid(SAW, [-5.0, 0.0, 3000.0, 0.0, 10.0])
            .set(&[(FILTER, 1.0), (CUT, 220.0), (PEAK, 0.7)])
            .fx(&[(C::LFO1_SYNC, 3.0), (C::LFO1_SHAPE, 2.0)])
            .named(b, "Opens every bar", 2.3)
            .moved(own, 1, one, CUT, 0.4),
        s().low(0.0, 0.01, 4.0)
            .bass(0.003, 1.0, 0.1)
            .mid(SINES, [-3.0, 12.0, 8000.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.6)])
            .fx(&[(C::TREM, 1.0), (C::TREM_KIND, 2.0), (C::TREM_SYNC, 8.0), (C::TREM_DEPTH, 0.9)])
            .named(b, "Dotted shutter", -2.1),
    ]);

    let b = "Struck and strange";
    out.extend([
        s().low(24.0, 0.05, 2.0).top(TOM, [-3.0, 0.0, 0.6, 0.4]).set(&[(TOP_KEY, 1.0), (TOP_BEND, 0.6)]).named(b, "Floor tom", 3.8),
        s().low(12.0, 0.03, 1.2)
            .top(COWBELL, [-4.0, -12.0, 0.6, 0.2])
            .set(&[(TOP_KEY, 1.0)])
            .fx(&[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_SYNC, 8.0),
                (C::DELAY_BACK, 0.55),
                (C::DELAY_TONE, 0.35),
                (C::DELAY_MIX, 0.3),
            ])
            .named(b, "Bell in a dub", 5.9),
        s().low(48.0, 0.700, 1.6)
            .set(&[(DROP_BOW, 0.0), (SHAPE, 0.4)])
            .mid(SQUARE, [-12.0, 12.0, 4000.0, 0.0, 1.4])
            .dirt(CRUSH, 0.35, 60.0)
            .named(b, "Game over", 2.0),
        s().low(0.0, 0.01, 3.0)
            .set(&[(SHAPE, 0.7)])
            .dirt(CRUSH, 0.85, 20.0)
            .fx(&[(C::LFO1_SYNC, 10.0), (C::LFO1_SHAPE, 5.0)])
            .named(b, "Broken modem", 1.7)
            .moved(own, 1, one, DIRT, 0.35)
            .moved(own, 2, one, DIRT_TONE, 0.4),
        s().low(12.0, 0.08, 6.0)
            .set(&[(ATTACK, 0.06), (LEAN, 0.7)])
            .top(CYMBAL, [-14.0, -12.0, 1.0, 0.2])
            .dirt(TUBE, 0.4, 20.0)
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 6.0), (C::REVERB_TONE, 0.3), (C::REVERB_MIX, 0.45)])
            .named(b, "Trailer hit", 0.8),
    ]);

    let b = "Chords";
    out.extend([
        s().low(0.0, 0.01, 0.6)
            .bass(0.001, 0.0, 0.08)
            .set(&[(MODE, 1.0), (OCTAVE, 0.0)])
            .mid(FIFTH, [-4.0, 12.0, 800.0, 0.6, 0.35])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 1.0), (C::REVERB_MIX, 0.2), (C::CHORUS, 1.0), (C::CHORUS_MIX, 0.3)])
            .named(b, "House stab, low", 3.4),
        s().low(0.0, 0.01, 1.0)
            .bass(0.001, 0.0, 0.2)
            .set(&[(MODE, 1.0), (OCTAVE, 0.0), (MID_PEAK, 0.45)])
            .mid(MANY, [-3.0, 12.0, 420.0, 0.45, 0.6])
            .fx(&[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_SYNC, 8.0),
                (C::DELAY_BACK, 0.6),
                (C::DELAY_TONE, 0.3),
                (C::DELAY_MIX, 0.35),
            ])
            .named(b, "Dub chord", -0.4),
        s().low(0.0, 0.01, 4.0)
            .bass(0.12, 0.9, 0.6)
            .set(&[(MODE, 1.0), (OCTAVE, 0.0), (MID_COLOR, 0.3)])
            .mid(FOLDED, [-5.0, 12.0, 1800.0, 0.0, 10.0])
            .fx(&[
                (C::TREM, 1.0),
                (C::TREM_KIND, 1.0),
                (C::TREM_RATE, 4.6),
                (C::TREM_DEPTH, 0.5),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.4),
            ])
            .named(b, "Shaking organ", -1.8),
    ]);

    let b = "Reese basses";
    out.extend([
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(MANY, [3.0, 12.0, 1950.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.3), (MID_WIDE, 0.5)])
            .named(b, "Plain reese", 2.2),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.12)
            .mid(MANY, [5.0, 12.0, 450.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.55), (MID_WIDE, 0.35), (MID_PEAK, 0.1)])
            .named(b, "Dark reese", 2.1),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(MANY, [5.0, 12.0, 7500.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.45), (MID_WIDE, 0.6), (FILTER, 3.0), (CUT, 650.0), (PEAK, 0.1)])
            .fx(&[(C::LFO1_RATE, 0.16)])
            .named(b, "Slow notch reese", 2.2)
            .moved(own, 1, one, CUT, 0.3),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.08)
            .mid(MANY, [5.0, 12.0, 9750.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.6), (MID_WIDE, 0.7), (FILTER, 3.0), (CUT, 900.0), (PEAK, 0.0)])
            .dirt(CLIP, 0.6, 150.0)
            .fx(&[(C::LFO1_SYNC, 7.0), (C::LFO1_SHAPE, 1.0)])
            .named(b, "Fast notch reese", 2.6)
            .moved(own, 1, one, CUT, 0.4),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(MANY, [5.0, 12.0, 3900.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.3)])
            .fx(&[(C::PHASER, 1.0), (C::PHASER_RATE, 0.22), (C::PHASER_DEPTH, 0.9), (C::PHASER_BACK, 0.75), (C::PHASER_MIX, 0.75)])
            .named(b, "Phaser reese", -0.4),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.08)
            .mid(MANY, [5.0, 12.0, 1200.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.7), (MID_WIDE, 0.8), (FILTER, 1.0), (CUT, 1900.0), (PEAK, 0.45), (DIRT_TONE, 9000.0)])
            .dirt(FUZZ, 0.7, 125.0)
            .fx(&[(C::LFO1_RATE, 0.45)])
            .named(b, "Torn reese", 1.9)
            .moved(own, 1, one, CUT, 0.25),
        s().low(7.0, 0.180, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.12)
            .mid(MANY, [6.0, 12.0, 6300.0, 0.1, 10.0])
            .set(&[(MID_COLOR, 1.0), (MID_WIDE, 1.0), (DROP_BOW, 0.0), (SUB, -4.0)])
            .long(ALWAYS, 0.09)
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 1.0), (C::CHORUS_RATE, 1.8), (C::CHORUS_DEPTH, 0.7), (C::CHORUS_MIX, 0.5)])
            .named(b, "Vacuum cleaner", -1.5),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(SAW, [5.0, 0.0, 1650.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 1.0), (MID_WIDE, 0.0), (SUB, -6.0)])
            .named(b, "Slow beating", 3.2),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(GROWL, [6.0, 12.0, 720.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.5)])
            .dirt(TUBE, 0.5, 120.0)
            .fx(&[
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 3.0),
                (C::CHORUS_DEPTH, 0.8),
                (C::CHORUS_MIX, 0.6),
                (C::LFO1_RATE, 0.3),
                (C::LFO1_SHAPE, 6.0),
            ])
            .named(b, "Reese with a mouth", 0.7)
            .moved(own, 1, one, MID_CUT, 0.35),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(FIFTH, [5.0, 12.0, 2550.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.9), (MID_WIDE, 1.0)])
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 3.0), (C::CHORUS_DEPTH, 0.6), (C::CHORUS_MIX, 0.5)])
            .named(b, "Reese in fifths", 1.4),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.1)
            .mid(SQUARE, [5.0, 12.0, 3300.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.55)])
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 2.0), (C::CHORUS_RATE, 0.12), (C::CHORUS_DEPTH, 0.9), (C::CHORUS_MIX, 0.6)])
            .named(b, "Jet over the cellar", -1.9),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.006, 1.0, 0.14)
            .mid(MANY, [6.0, 12.0, 690.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.4), (MID_WIDE, 0.7), (MID_PEAK, 0.6)])
            .dirt(TAPE, 0.6, 90.0)
            .fx(&[(C::LFO1_RATE, 0.24)])
            .named(b, "Jungle reese", 0.4)
            .moved(own, 1, one, MID_CUT, 0.28),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.08)
            .mid(MANY, [5.0, 12.0, 2250.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.8), (MID_WIDE, 0.5), (FILTER, 3.0), (CUT, 500.0)])
            .dirt(FOLD, 0.75, 140.0)
            .fx(&[(C::LFO1_SYNC, 6.0), (C::LFO2_SYNC, 4.0), (C::LFO2_SHAPE, 2.0)])
            .named(b, "Half-time monster", -1.1)
            .moved(own, 1, one, CUT, 0.35)
            .moved(own, 2, two, MID_CUT, 0.3),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.1)
            .mid(MANY, [5.0, 12.0, 2400.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.5), (MID_WIDE, 0.8), (DUCK, 1.0), (DUCK_RATE, 1.0), (DUCK_LEN, 0.4)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_MIX, 0.12)])
            .named(b, "Pumped reese", 2.5),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.08, 1.0, 0.8)
            .mid(MANY, [5.0, 24.0, 1500.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.25), (MID_WIDE, 1.0)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 5.0), (C::REVERB_TONE, 0.4), (C::REVERB_MIX, 0.45)])
            .named(b, "Reese in a tunnel", 4.1),
        s().low(0.0, 0.01, 0.4)
            .set(&[(SUB, -8.0)])
            .bass(0.001, 0.0, 0.06)
            .mid(MANY, [5.0, 12.0, 2250.0, 0.3, 0.7])
            .set(&[(MID_COLOR, 0.9), (MID_WIDE, 0.8)])
            .dirt(CLIP, 0.45, 120.0)
            .named(b, "Reese stab", 10.8),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.004, 1.0, 0.12)
            .mid(MANY, [5.0, 12.0, 4800.0, -0.62, 10.0])
            .set(&[(MID_COLOR, 0.5), (MID_WIDE, 0.7), (MID_PEAK, 0.4)])
            .named(b, "Slowly opening reese", 2.0),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.08)
            .mid(MANY, [5.0, 0.0, 3600.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.6)])
            .dirt(CRUSH, 0.7, 110.0)
            .named(b, "Crushed reese", 1.7),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.01, 1.0, 0.2)
            .mid(FOLDED, [5.0, 12.0, 2100.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.4)])
            .fx(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 3.0), (C::CHORUS_DEPTH, 1.0), (C::CHORUS_MIX, 0.5), (C::LFO1_RATE, 0.2)])
            .named(b, "Liquid reese", 0.4)
            .moved(own, 1, one, MID_COLOR, 0.35),
        s().low(24.0, 0.035, 3.6)
            .set(&[(SUB, -8.0)])
            .mid(MANY, [2.0, 12.0, 1650.0, 0.2, 5.0])
            .set(&[(MID_COLOR, 0.6), (MID_WIDE, 0.7)])
            .long(ALWAYS, 0.11)
            .top(HARD, [-10.0, 0.0, 0.08, 0.5])
            .named(b, "Long kick reese", 2.2),
        s().low(0.0, 0.01, 4.0)
            .set(&[(SUB, -8.0)])
            .bass(0.003, 1.0, 0.08)
            .mid(MANY, [5.0, 7.0, 1350.0, 0.0, 10.0])
            .set(&[(MID_COLOR, 0.35), (MID_WIDE, 0.6)])
            .dirt(RECTIFY, 0.5, 95.0)
            .fx(&[(C::TREM, 1.0), (C::TREM_KIND, 0.0), (C::TREM_RATE, 0.6), (C::TREM_DEPTH, 0.6)])
            .named(b, "Sour reese", 3.1),
    ]);

    let b = "Pluck basses";
    out.extend([
        s().low(0.0, 0.01, 0.4)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SAW, [6.0, 0.0, 408.0, 0.8, 0.45])
            .set(&[(MID_COLOR, 0.3)])
            .named(b, "Plain pluck", 19.1),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.08)
            .mid(SINES, [4.0, 0.0, 8500.0, 0.0, 0.52])
            .set(&[(MID_COLOR, 0.2)])
            .named(b, "Round pluck", 11.6),
        s().low(12.0, 0.008, 0.45)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.08)
            .top(BAR, [0.0, -12.0, 0.4, 0.2])
            .set(&[(TOP_KEY, 1.0), (TOP_BEND, 0.0)])
            .named(b, "Wooden pluck", 14.0),
        s().low(0.0, 0.01, 0.6)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SQUARE, [6.0, 0.0, 510.0, 0.6, 0.52])
            .set(&[(MID_COLOR, 0.1), (MID_PEAK, 0.85)])
            .named(b, "Rubber pluck", 8.5),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.2)
            .mid(SINES, [6.0, 12.0, 15000.0, 0.0, 0.9])
            .set(&[(MID_COLOR, 1.0)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_MIX, 0.15)])
            .named(b, "Glass pluck", 9.4),
        s().low(0.0, 0.01, 0.3)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.04)
            .mid(PIPES, [6.0, 0.0, 11900.0, 0.0, 0.45])
            .set(&[(MID_COLOR, 0.6)])
            .top(RIM, [-14.0, 12.0, 0.05, 0.4])
            .named(b, "Organ pluck", 8.1),
        s().low(0.0, 0.01, 0.35)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.06)
            .mid(FIFTH, [6.0, 12.0, 850.0, 0.55, 0.45])
            .set(&[(MID_COLOR, 0.8), (MID_WIDE, 0.8)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_DECAY, 0.8), (C::REVERB_MIX, 0.18)])
            .named(b, "House pluck", 16.2),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.12, 0.05)
            .mid(SQUARE, [6.0, 12.0, 1530.0, 0.45, 0.38])
            .set(&[(MID_COLOR, 1.0)])
            .long(ALWAYS, 0.05)
            .named(b, "Garage pluck", 6.6),
        s().low(0.0, 0.01, 0.35)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.04)
            .mid(SAW, [6.0, 12.0, 1530.0, 0.65, 0.33])
            .dirt(CLIP, 0.75, 130.0)
            .set(&[(PRESS, 0.4)])
            .named(b, "Hard pluck", 13.4),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.06)
            .mid(FOLDED, [6.0, 0.0, 15000.0, 0.0, 0.6])
            .set(&[(MID_COLOR, 1.0)])
            .named(b, "Folded pluck", 12.2),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.06)
            .mid(GROWL, [6.0, 12.0, 595.0, 0.5, 0.6])
            .set(&[(MID_COLOR, 0.6)])
            .dirt(TUBE, 0.4, 120.0)
            .named(b, "Talking pluck", 10.2),
        s().low(0.0, 0.01, 0.6)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.1)
            .mid(MANY, [6.0, 12.0, 1020.0, 0.6, 0.68])
            .set(&[(MID_COLOR, 0.8), (MID_WIDE, 1.0)])
            .named(b, "Wide pluck", 14.6),
        s().low(0.0, 0.01, 0.4)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SAW, [6.0, 12.0, 1190.0, 0.5, 0.3])
            .fx(&[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 2.0),
                (C::DELAY_SYNC, 8.0),
                (C::DELAY_BACK, 0.45),
                (C::DELAY_TONE, 0.6),
                (C::DELAY_MIX, 0.35),
            ])
            .named(b, "Echo pluck", 14.2),
        s().low(5.0, 0.010, 0.14)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.02)
            .mid(SAW, [4.0, 0.0, 374.0, 0.5, 0.12])
            .set(&[(PRESS, 0.4)])
            .named(b, "Muted pluck", 13.6),
        s().low(7.0, 0.012, 0.6)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SAW, [5.0, 12.0, 2550.0, 0.35, 0.52])
            .top(NOISE, [-8.0, 12.0, 0.03, 0.8])
            .set(&[(PRESS, 0.65), (MID_COLOR, 0.0)])
            .named(b, "Slapped pluck", 12.9),
        s().low(0.0, 0.01, 2.2)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.25)
            .mid(SAW, [4.0, 0.0, 850.0, 0.45, 3.0])
            .set(&[(MID_COLOR, 0.7), (MID_PEAK, 0.35)])
            .named(b, "Long pluck", 12.6),
        s().low(24.0, 0.015, 0.35)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .top(FM, [0.0, 0.0, 0.3, 0.5])
            .set(&[(TOP_KEY, 1.0), (TOP_BEND, 0.4), (HARM, 0.6)])
            .named(b, "Donk", 16.0),
        s().low(0.0, 0.01, 0.4)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.03)
            .mid(SQUARE, [6.0, 12.0, 15000.0, 0.0, 0.45])
            .set(&[(MID_COLOR, 0.6)])
            .dirt(CRUSH, 0.55, 100.0)
            .named(b, "Eight-bit pluck", 14.6),
        s().low(0.0, 0.01, 0.8)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.3)
            .top(GLASS, [-2.0, 0.0, 0.6, 0.1])
            .set(&[(TOP_KEY, 1.0), (TOP_BEND, 0.0), (TOP_NOISE, 0.0)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_KIND, 1.0), (C::DELAY_SYNC, 7.0), (C::DELAY_BACK, 0.3), (C::DELAY_MIX, 0.2)])
            .named(b, "Thumb on tongues", 14.2),
        s().low(0.0, 0.01, 0.7)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.08)
            .mid(SAW, [6.0, 12.0, 8840.0, -0.75, 0.9])
            .set(&[(MID_COLOR, 0.5)])
            .named(b, "Pluck upside down", 12.0),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SAW, [6.0, 0.0, 15000.0, 0.0, 0.9])
            .set(&[(FILTER, 1.0), (CUT, 160.0), (PEAK, 0.88), (SWEEP, 0.6), (SWEEP_TIME, 0.16)])
            .named(b, "Squelch pluck", 16.8),
        s().low(0.0, 0.01, 0.5)
            .set(&[(SUB, -9.0)])
            .bass(0.0005, 0.0, 0.05)
            .mid(SAW, [6.0, 12.0, 850.0, 0.5, 0.45])
            .set(&[(MID_COLOR, 0.4), (MID_PEAK, 0.6)])
            .named(b, "Never the same pluck", 12.5)
            .moved(own, 1, random, MID_CUT, 0.3)
            .moved(own, 2, random, MID_DECAY, 0.2)
            .moved(own, 3, loud, MID_PEAK, 0.2),
    ]);

    let b = "Kicks";
    out.extend([
        s().low(36.0, 0.028, 0.42).top(HARD, [-4.0, 0.0, 0.15, 0.5]).set(&[(PRESS, 0.4)]).dirt(CLIP, 0.3, 80.0).named(b, "Trap kick", 8.6),
        s().low(30.0, 0.050, 0.36).set(&[(HOLD, 0.03)]).top(HAT, [-4.0, 0.0, 0.06, 0.6]).heard(0.5, 0.2, 0.5).named(b, "House kick", 9.4),
        s().low(19.0, 0.040, 0.30).top(ROUND, [-10.0, 0.0, 0.2, 0.2]).dirt(TAPE, 0.35, 20.0).set(&[(DIRT_TONE, 1100.0)]).named(
            b,
            "Deep house kick",
            5.6,
        ),
        s().low(40.0, 0.035, 0.45).dirt(TUBE, 0.65, 20.0).set(&[(PRESS, 0.55), (HOLD, 0.04)]).top(DEEP, [-5.0, 0.0, 0.2, 0.5]).named(
            b,
            "Techno kick",
            8.5,
        ),
        s().low(36.0, 0.040, 0.40)
            .dirt(CLIP, 0.35, 60.0)
            .fx(&[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_SYNC, 10.0),
                (C::DELAY_BACK, 0.55),
                (C::DELAY_TONE, 0.12),
                (C::DELAY_MIX, 0.4),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_TONE, 0.1),
                (C::REVERB_MIX, 0.25),
            ])
            .named(b, "Kick with a rumble", 8.5),
        s().low(48.0, 0.040, 0.40)
            .dirt(CLIP, 0.95, 20.0)
            .set(&[(HOLD, 0.08), (PRESS, 0.7), (DIRT_TONE, 12_000.0)])
            .top(DIGITAL, [-4.0, 7.0, 0.1, 0.9])
            .named(b, "Hard techno kick", 8.6),
        s().low(48.0, 0.110, 0.75)
            .set(&[(HOLD, 0.14), (SHAPE, 0.8), (FILTER, 1.0), (CUT, 2600.0), (PEAK, 0.4), (SWEEP, 0.3), (SWEEP_TIME, 0.2)])
            .mid(SQUARE, [-6.0, 12.0, 2400.0, 0.3, 0.8])
            .dirt(FUZZ, 0.85, 20.0)
            .named(b, "Hardstyle kick", 7.2),
        s().low(60.0, 0.150, 0.38)
            .dirt(FOLD, 0.95, 20.0)
            .set(&[(HOLD, 0.12), (DROP_BOW, 0.7), (DIRT_TONE, 14_000.0)])
            .mid(SAW, [-8.0, 12.0, 6000.0, 0.2, 0.5])
            .named(b, "Gabber kick", 3.1),
        s().low(43.0, 0.014, 0.20).top(SNARE, [-6.0, 0.0, 0.08, 0.5]).set(&[(PRESS, 0.5), (OCTAVE, 0.0)]).dirt(TUBE, 0.4, 70.0).named(
            b,
            "Drum and bass kick",
            7.9,
        ),
        s().low(26.0, 0.020, 0.22).top(BAR, [-6.0, -12.0, 0.08, 0.3]).heard(0.5, 0.7, 0.4).named(b, "Two-step kick", 7.3),
        s().low(22.0, 0.030, 0.26)
            .top(NOISE, [-9.0, -12.0, 0.09, 0.2])
            .dirt(CRUSH, 0.3, 20.0)
            .set(&[(DIRT_TONE, 1700.0), (PRESS, 0.4)])
            .named(b, "Boom bap kick", 7.3),
        s().low(14.0, 0.040, 0.24)
            .dirt(TAPE, 0.9, 20.0)
            .set(&[(DIRT_TONE, 800.0), (ATTACK, 0.004)])
            .top(SHAKER, [-14.0, 0.0, 0.15, 0.2])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_TONE, 0.2), (C::REVERB_MIX, 0.15)])
            .named(b, "Kick under a blanket", 9.9),
        s().low(52.0, 0.110, 0.62).top(ZAP, [2.0, 0.0, 0.35, 0.6]).set(&[(DROP_BOW, 0.2), (SHAPE, 0.35)]).named(b, "Electro kick", 8.0),
        s().low(16.0, 0.060, 0.34).top(TOM, [3.0, -5.0, 0.4, 0.5]).set(&[(LEAN, 0.4)]).named(b, "Skin kick", 3.9),
        s().low(24.0, 0.030, 0.34)
            .set(&[(ATTACK, 0.16), (HOLD, 0.01), (DROP, 0.0)])
            .dirt(FUZZ, 0.6, 60.0)
            .set(&[(DIRT_TONE, 3000.0)])
            .named(b, "Kick turned around", 5.4),
        s().low(31.0, 0.032, 0.28).top(CLAP, [-3.0, 0.0, 0.25, 0.5]).set(&[(PRESS, 0.3)]).named(b, "Kick and clap", 7.3),
        s().low(36.0, 0.010, 0.16).top(CHIP, [-2.0, 0.0, 0.08, 0.7]).set(&[(OCTAVE, 0.0)]).dirt(CRUSH, 0.5, 60.0).named(
            b,
            "Console kick",
            5.5,
        ),
    ]);
    // The round, knocking basses of amapiano.
    let b = "Log drums";
    let log = || s().low(19.0, 0.022, 0.75).set(&[(SHAPE, 0.45), (OCTAVE, 0.0)]).heard(0.7, 1.0, 0.5);
    out.extend([
        log().top(BAR, [-12.0, -12.0, 0.12, 0.3]).set(&[(TOP_KEY, 1.0)]).named(b, "Log, plain", 7.6),
        log().mid(SQUARE, [4.0, 19.0, 700.0, 0.35, 0.8]).set(&[(MID_WIDE, 0.2), (MID_COLOR, 0.0), (SUB, -2.0)]).named(
            b,
            "Log, two notes",
            9.3,
        ),
        log().low(12.0, 0.32, 1.3).set(&[(DROP_BOW, 0.1)]).dirt(TUBE, 0.35, 60.0).named(b, "Log that slides down", 4.8),
        log()
            .low(7.0, 0.012, 1.5)
            .long(ALWAYS, 0.22)
            .set(&[(BOW, 0.7), (SHAPE, 0.6)])
            .dirt(TUBE, 0.45, 60.0)
            .named(b, "Log that slides up", 0.4)
            .moved(own, 1, loud, FINE, -1.0),
        log().low(30.0, 0.014, 0.42).top(RIM, [-3.0, -7.0, 0.14, 0.6]).set(&[(TOP_PUNCH, 1.0), (PRESS, 0.4)]).named(
            b,
            "Log with knuckles",
            10.6,
        ),
        log().low(24.0, 0.030, 1.1).dirt(CLIP, 0.8, 70.0).set(&[(DIRT_TONE, 3800.0), (SHAPE, 0.8)]).named(b, "Log, distorted", 7.6),
        log().low(5.0, 0.060, 3.2).set(&[(ATTACK, 0.012), (SHAPE, 0.2)]).heard(0.35, 0.8, 0.3).named(b, "Log, long and soft", 2.0),
        log()
            .mid(PIPES, [-7.0, 24.0, 4200.0, 0.0, 1.6])
            .set(&[(MID_COLOR, 0.6), (MID_WIDE, 0.6)])
            .fx(&[(C::REVERB, 1.0), (C::REVERB_MIX, 0.18), (C::REVERB_DECAY, 1.8)])
            .named(b, "Log with a flute on top", 8.4),
    ]);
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

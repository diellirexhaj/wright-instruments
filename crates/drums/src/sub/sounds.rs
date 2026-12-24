//! The sounds of Subwright.

use super::P::{self, *};
use crate::beat::voice::{BAR, CHIP, CLAP, COWBELL, DIGITAL, FM, GLASS, HARD, HAT, MOUTH, NOISE, RIM, SHAKER, SNARE, TOM, ZAP};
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
    // Movement for the group that has its name from it.
    let own = super::DEFS.len();
    out.into_iter()
        .map(|p| match p.name.as_str() {
            "Talking wobble" => p.moved(own, 0, 1, MID_CUT, 0.38).moved(own, 1, 1, MID_COLOR, 0.35),
            "Quarter wobble" => p.moved(own, 0, 1, MID_CUT, 0.45),
            "Slow bloom" => p.moved(own, 0, 1, MID_COLOR, 0.45),
            "Whale at night" => p.moved(own, 0, 1, FINE, 0.25),
            "Turning screw" => p.moved(own, 0, 1, DIRT, 0.4),
            _ => p.moved(own, 0, 3, DIRT, 0.4),
        })
        .collect()
}

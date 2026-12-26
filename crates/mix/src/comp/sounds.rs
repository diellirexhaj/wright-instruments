//! The presets of the compressor.

use super::{P, S, at};
use wright_core::Preset;

const CLEAN: f32 = 0.0;
const PUNCH: f32 = 1.0;
const VOICE: f32 = 2.0;
const MASTER: f32 = 3.0;
const BUS: f32 = 4.0;
const FAST: f32 = 5.0;
const LIGHT: f32 = 6.0;
const TUBE: f32 = 7.0;
const SOFT: f32 = 8.0;
const PUMP: f32 = 9.0;
const LIFT: f32 = 10.0;
const BOTH: f32 = 11.0;

/// The bass does not move the compressor.
const LOW: [f32; 5] = [2.0, 90.0, 0.0, 0.707, 1.0];

/// Style, threshold, ratio, knee, attack and release in milliseconds.
type Core = (f32, f32, f32, f32, f32, f32);

/// Every preset keeps the loudness about where it was, unless it says something else.
fn sound(bank: &str, name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]) -> Preset {
    let mut all: Vec<(usize, f32)> = [
        (P::STYLE, c.0),
        (P::THRESHOLD, c.1),
        (P::RATIO, c.2),
        (P::KNEE, c.3),
        (P::ATTACK, c.4 / 1000.0),
        (P::RELEASE, c.5 / 1000.0),
        (P::AUTO_GAIN, 1.0),
    ]
    .iter()
    .map(|(p, v)| (*p as usize, *v))
    .collect();
    all.extend(more.iter().map(|(p, v)| (*p as usize, *v)));
    for (k, [shape, freq, gain, q, slope]) in filters.iter().enumerate() {
        all.extend([
            (at(k, S::ON), 1.0),
            (at(k, S::SHAPE), *shape),
            (at(k, S::FREQ), *freq),
            (at(k, S::GAIN), *gain),
            (at(k, S::Q), *q),
            (at(k, S::SLOPE), *slope),
        ]);
    }
    Preset::new(bank, name).with(&all)
}

pub fn all() -> Vec<Preset> {
    use P::*;
    let tube = |heat: f32| [(COLOR, 1.0), (HEAT, heat), (OVER, 2.0)];
    let first = vec![
        sound("Start here", "Gentle hold", (CLEAN, -20.0, 2.5, 12.0, 12.0, 120.0), &[(GAIN, -1.0)], &[]),
        sound("Start here", "Firm and clear", (PUNCH, -22.0, 4.0, 6.0, 7.0, 90.0), &[(LOOK, 3.0), (GAIN, -2.0)], &[]),
        sound("Start here", "Smooth and warm", (LIGHT, -26.0, 4.0, 12.0, 10.0, 180.0), &tube(5.0), &[]),
        sound(
            "Start here",
            "Holds itself",
            (CLEAN, -18.0, 3.0, 12.0, 8.0, 120.0),
            &[(LOOK, 2.0), (GAIN, 1.0), (AUTO_THRESHOLD, 1.0), (AUTO_RELEASE, 1.0)],
            &[LOW],
        ),
        sound("Start here", "Half and half", (FAST, -34.0, 8.0, 3.0, 0.4, 90.0), &[(MIX, 0.45)], &[]),
        // ---- voices ----
        sound("Voices", "Lead voice, always there", (VOICE, -27.0, 4.0, 9.0, 4.0, 110.0), &[(LOOK, 3.0)], &[LOW]),
        sound("Voices", "First fast, then smooth", (FAST, -20.0, 6.0, 3.0, 0.3, 70.0), &[(RANGE, 8.0)], &[LOW]),
        sound("Voices", "Smooth second stage", (LIGHT, -28.0, 3.0, 14.0, 12.0, 250.0), &[(LOOK, 3.0), (GAIN, -2.0)], &[LOW]),
        sound(
            "Voices",
            "Whisper beside the ear",
            (VOICE, -38.0, 5.0, 12.0, 2.0, 140.0),
            &[(LOOK, 4.0), (GAIN, 1.5), (COLOR, 3.0), (HEAT, 6.0), (OVER, 2.0)],
            &[[2.0, 120.0, 0.0, 0.707, 3.0]],
        ),
        sound(
            "Voices",
            "Speech, even and calm",
            (VOICE, -30.0, 3.5, 12.0, 5.0, 200.0),
            &[(LOOK, 4.0), (GAIN, 0.5), (AUTO_RELEASE, 1.0)],
            &[[2.0, 110.0, 0.0, 0.707, 3.0]],
        ),
        sound(
            "Voices",
            "Softer s sounds",
            (CLEAN, -34.0, 6.0, 6.0, 0.5, 45.0),
            &[(RANGE, 9.0), (AUTO_GAIN, 0.0)],
            &[[2.0, 5000.0, 0.0, 0.9, 5.0]],
        ),
        // ---- drums ----
        sound("Drums", "Bus with a snap", (BUS, -18.0, 4.0, 4.0, 25.0, 100.0), &[(GAIN, -1.8), (AUTO_RELEASE, 1.0)], &[LOW]),
        sound("Drums", "Bass drum, more hit", (PUNCH, -24.0, 5.0, 3.0, 28.0, 90.0), &[(GAIN, -5.0)], &[]),
        sound("Drums", "Snare, longer body", (FAST, -28.0, 6.0, 3.0, 6.0, 80.0), &[(COLOR, 2.0), (HEAT, 4.0), (OVER, 2.0)], &[]),
        sound("Drums", "Crushed room", (FAST, -42.0, 20.0, 0.0, 0.1, 60.0), &[(COLOR, 2.0), (HEAT, 12.0), (OVER, 2.0), (GAIN, 3.0)], &[]),
        sound(
            "Drums",
            "Room under the kit",
            (FAST, -40.0, 20.0, 0.0, 0.1, 55.0),
            &[(MIX, 0.35), (COLOR, 4.0), (HEAT, 8.0), (OVER, 2.0)],
            &[],
        ),
        sound("Drums", "Only the peaks", (CLEAN, -10.0, 10.0, 3.0, 0.1, 40.0), &[(LOOK, 2.0)], &[]),
        // ---- instruments ----
        sound("Instruments", "Bass that stays put", (LIGHT, -26.0, 5.0, 8.0, 14.0, 200.0), &tube(8.0), &[]),
        sound("Instruments", "Picked bass", (FAST, -24.0, 4.0, 4.0, 3.0, 110.0), &[], &[]),
        sound("Instruments", "Strummed guitar", (SOFT, -24.0, 3.0, 12.0, 8.0, 140.0), &[(GAIN, -2.3)], &[LOW]),
        sound("Instruments", "Clean guitar, long notes", (FAST, -34.0, 8.0, 6.0, 2.0, 250.0), &[(GAIN, 2.0)], &[]),
        sound("Instruments", "Piano, a little closer", (TUBE, -24.0, 2.5, 12.0, 15.0, 220.0), &[], &[]),
        sound("Instruments", "Strings and pads", (SOFT, -26.0, 2.0, 24.0, 40.0, 400.0), &[(GAIN, -1.5)], &[]),
        // ---- whole mixes ----
        sound("Whole mix", "Glue", (BUS, -14.0, 2.0, 6.0, 30.0, 120.0), &[(AUTO_RELEASE, 1.0)], &[LOW]),
        sound("Whole mix", "Glue, tighter", (BUS, -18.0, 4.0, 4.0, 10.0, 100.0), &[(GAIN, -1.6), (AUTO_RELEASE, 1.0)], &[LOW]),
        sound("Whole mix", "Tube on the master", (TUBE, -18.0, 2.0, 12.0, 30.0, 300.0), &tube(3.0), &[LOW]),
        sound("Whole mix", "Last polish", (MASTER, -16.0, 1.5, 18.0, 30.0, 250.0), &[(LOOK, 4.0)], &[LOW]),
        sound("Whole mix", "Middle held, sides free", (MASTER, -20.0, 2.0, 12.0, 20.0, 200.0), &[(GAIN, -1.2), (PLACE, 1.0)], &[LOW]),
        sound("Whole mix", "Weight from below", (MASTER, -36.0, 3.0, 12.0, 5.0, 200.0), &[(LOOK, 4.0), (GAIN, -1.0), (MIX, 0.4)], &[]),
        // ---- movement ----
        sound(
            "Pumping",
            "Quarter notes breathe",
            (PUMP, -30.0, 6.0, 0.0, 2.0, 180.0),
            &[(TRIGGER, 2.0), (RANGE, 14.0), (AUTO_GAIN, 0.0)],
            &[],
        ),
        sound(
            "Pumping",
            "Eighths, light",
            (PUMP, -30.0, 4.0, 0.0, 2.0, 90.0),
            &[(TRIGGER, 2.0), (BEAT, 3.0), (RANGE, 7.0), (AUTO_GAIN, 0.0)],
            &[],
        ),
        sound(
            "Pumping",
            "Second input pushes down",
            (PUMP, -30.0, 6.0, 3.0, 3.0, 160.0),
            &[(TRIGGER, 1.0), (RANGE, 16.0), (AUTO_GAIN, 0.0)],
            &[],
        ),
        sound(
            "Pumping",
            "Talk over music",
            (SOFT, -36.0, 4.0, 12.0, 30.0, 600.0),
            &[(TRIGGER, 1.0), (HOLD, 0.25), (RANGE, 12.0), (AUTO_GAIN, 0.0)],
            &[[2.0, 200.0, 0.0, 0.707, 3.0]],
        ),
        sound("Pumping", "Loud pump", (PUMP, -30.0, 12.0, 0.0, 6.0, 140.0), &[(LOOK, 3.0), (GAIN, -3.0)], &[]),
        // ---- up ----
        sound("Upwards", "Quiet parts come closer", (LIFT, -26.0, 2.5, 12.0, 8.0, 200.0), &[(RANGE, 10.0)], &[]),
        sound("Upwards", "Tails and rooms", (LIFT, -34.0, 4.0, 6.0, 4.0, 120.0), &[(RANGE, 14.0)], &[]),
        sound("Upwards", "From both sides", (BOTH, -24.0, 4.0, 6.0, 2.0, 100.0), &[(LOOK, 4.0), (GAIN, 0.0), (RANGE, 18.0)], &[]),
        sound(
            "Upwards",
            "Everything at once",
            (BOTH, -30.0, 20.0, 3.0, 1.0, 60.0),
            &[(RANGE, 24.0), (LOOK, 3.0), (MIX, 0.7), (GAIN, 0.0)],
            &[],
        ),
        // ---- rude ----
        sound("Rude", "Diode bite", (FAST, -30.0, 12.0, 0.0, 0.05, 30.0), &[(COLOR, 2.0), (HEAT, 16.0), (OVER, 3.0), (GAIN, 2.0)], &[]),
        sound("Rude", "Twice as much", (PUNCH, -28.0, 6.0, 0.0, 3.0, 70.0), &[(LOOK, 4.0), (GAIN, 0.5), (MIX, 1.35)], &[]),
        sound("Rude", "Iron weight", (TUBE, -30.0, 6.0, 6.0, 10.0, 90.0), &[(GAIN, -2.3), (COLOR, 4.0), (HEAT, 14.0), (OVER, 2.0)], &[]),
    ];
    [first, basses(), drums(), instruments(), voices(), mixes(), pumping(), listening()].concat()
}

// ---- for everything that a beat is made of ----
// The lines fit sounds that peak at about -6 dB, and mixes of about -18 LUFS.

/// Filters that the compressor listens through: deaf to the bass, or awake for one place only.
const fn deaf_below(freq: f32) -> [f32; 5] {
    [2.0, freq, 0.0, 0.707, 3.0]
}

const fn deaf_above(freq: f32) -> [f32; 5] {
    [4.0, freq, 0.0, 0.707, 3.0]
}

/// Colour, how much of it, and enough inner rate for it.
const fn paint(kind: f32, heat: f32) -> [(P, f32); 3] {
    [(P::COLOR, kind), (P::HEAT, heat), (P::OVER, 2.0)]
}

const TUBES: f32 = 1.0;
const DIODES: f32 = 2.0;
const SHINE: f32 = 3.0;
const IRON: f32 = 4.0;

fn basses() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| sound("Bass", name, c, more, filters);
    vec![
        s("808, long tail held up", (LIGHT, -22.0, 4.0, 8.0, 40.0, 450.0), &[(GAIN, 0.5)], &[]),
        s("808, the hit comes first", (PUNCH, -20.0, 5.0, 3.0, 45.0, 140.0), &[], &[]),
        s("808, dirty and dense", (FAST, -20.0, 5.0, 4.0, 8.0, 160.0), &paint(DIODES, 18.0), &[]),
        s("Sub, flat as a table", (CLEAN, -22.0, 12.0, 6.0, 25.0, 350.0), &[(LOOK, 4.0)], &[]),
        s("Reese bass, no jumps", (CLEAN, -20.0, 4.0, 8.0, 4.0, 80.0), &[(LOOK, 4.0)], &[]),
        s("Reese bass, grip and dirt", (FAST, -22.0, 6.0, 3.0, 2.0, 70.0), &[&paint(DIODES, 20.0)[..], &[(MIX, 0.75)]].concat(), &[]),
        s("Pluck bass, more pluck", (PUNCH, -20.0, 4.0, 2.0, 18.0, 75.0), &[(GAIN, -2.0)], &[]),
        s("Pluck bass, every note the same", (VOICE, -26.0, 6.0, 6.0, 2.0, 220.0), &[(LOOK, 3.0)], &[]),
        s("Bass guitar, slapped", (CLEAN, -16.0, 8.0, 3.0, 0.3, 60.0), &[(LOOK, 2.0)], &[]),
        s("Bass guitar, soul record", (TUBE, -26.0, 4.0, 12.0, 30.0, 320.0), &paint(TUBES, 15.0), &[]),
        s(
            "Bass guitar, dirt beside it",
            (FAST, -28.0, 10.0, 0.0, 1.0, 120.0),
            &[&paint(TUBES, 22.0)[..], &[(MIX, 0.5)]].concat(),
            &[deaf_below(150.0)],
        ),
    ]
}

fn drums() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| sound("Drums", name, c, more, filters);
    vec![
        s("Trap kick, harder", (PUNCH, -18.0, 6.0, 0.0, 12.0, 90.0), &[(GAIN, -1.0)], &[]),
        s("House kick, rounder", (LIGHT, -20.0, 4.0, 6.0, 4.0, 110.0), &paint(IRON, 6.0), &[]),
        s(
            "Kick, long body",
            (CLEAN, -26.0, 6.0, 3.0, 0.3, 260.0),
            &[&paint(IRON, 9.0)[..], &[(LOOK, 2.0)]].concat(),
            &[deaf_above(1200.0)],
        ),
        s("Snare, crack first", (PUNCH, -20.0, 5.0, 0.0, 8.0, 90.0), &[(GAIN, -2.5)], &[]),
        s("Snare, fat and warm", (TUBE, -26.0, 5.0, 6.0, 3.0, 130.0), &paint(TUBES, 10.0), &[]),
        s("Clap, thick", (FAST, -26.0, 6.0, 3.0, 2.0, 80.0), &[], &[]),
        s("Hi-hats, only the loud ones", (CLEAN, -20.0, 5.0, 3.0, 0.1, 30.0), &[(LOOK, 2.0)], &[deaf_below(4000.0)]),
        s("Breakbeat, glued", (BUS, -20.0, 4.0, 4.0, 10.0, 90.0), &[], &[]),
        s("Breakbeat, old sampler", (FAST, -26.0, 6.0, 0.0, 0.5, 45.0), &paint(DIODES, 12.0), &[]),
        s("Breakbeat, ghosts come up", (LIFT, -20.0, 3.0, 6.0, 3.0, 70.0), &[(RANGE, 10.0)], &[]),
        s("Drum bus, New York way", (FAST, -36.0, 10.0, 0.0, 1.0, 70.0), &[(MIX, 0.45)], &[[1.0, 120.0, -6.0, 0.707, 1.0]]),
        s("Drum bus, slow and heavy", (BUS, -18.0, 4.0, 3.0, 30.0, 260.0), &[(GAIN, -1.5)], &[deaf_below(70.0)]),
        s("Drum bus, tight for drum and bass", (PUNCH, -20.0, 4.0, 2.0, 5.0, 40.0), &[(LOOK, 1.0)], &[LOW]),
        s("Drum bus, soft tubes", (TUBE, -22.0, 2.5, 12.0, 15.0, 160.0), &paint(TUBES, 9.0), &[LOW]),
        s("Toms, longer tone", (LIGHT, -28.0, 5.0, 6.0, 5.0, 300.0), &[], &[]),
        s("Room swings with the beat", (PUMP, -34.0, 10.0, 0.0, 1.0, 220.0), &[(LOOK, 3.0)], &[]),
    ]
}

fn instruments() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| sound("Instruments", name, c, more, filters);
    vec![
        s("Piano, pop and present", (FAST, -26.0, 5.0, 6.0, 10.0, 140.0), &paint(SHINE, 7.0), &[]),
        s("Piano, notes sing on", (SOFT, -32.0, 4.0, 18.0, 8.0, 800.0), &[(GAIN, -2.5)], &[LOW]),
        s("Electric piano, warm hold", (SOFT, -24.0, 3.5, 18.0, 35.0, 130.0), &paint(IRON, 14.0), &[]),
        s("Electric piano, bell and bark", (PUNCH, -23.0, 4.0, 3.0, 25.0, 180.0), &paint(SHINE, 6.0), &[deaf_below(150.0)]),
        s("Acoustic guitar, picked", (VOICE, -24.0, 3.0, 8.0, 12.0, 90.0), &[], &[[1.0, 250.0, -9.0, 0.707, 1.0]]),
        s("Distorted guitar, palms under control", (CLEAN, -28.0, 5.0, 4.0, 2.0, 80.0), &[(RANGE, 7.0), (LOOK, 2.0)], &[deaf_above(160.0)]),
        s("Clean guitar, funk", (FAST, -30.0, 6.0, 3.0, 8.0, 70.0), &[], &[]),
        s("Strings, swells held", (MASTER, -25.0, 2.5, 18.0, 60.0, 700.0), &[], &[]),
        s("Saxophone, close", (VOICE, -24.0, 5.0, 8.0, 5.0, 130.0), &[(LOOK, 2.0)], &[[0.0, 2800.0, 9.0, 0.8, 1.0], LOW]),
        s("Saxophone, smoke and tubes", (TUBE, -28.0, 4.0, 10.0, 12.0, 240.0), &paint(TUBES, 18.0), &[]),
        s("Choir as one body", (SOFT, -30.0, 3.0, 20.0, 25.0, 400.0), &[], &[]),
        s("Lead synth, sits still", (CLEAN, -20.0, 10.0, 2.0, 0.5, 130.0), &[(LOOK, 3.0), (HOLD, 0.03)], &[deaf_below(400.0)]),
        s("Lead synth, bright and rude", (FAST, -22.0, 6.0, 0.0, 6.0, 60.0), &paint(SHINE, 20.0), &[]),
    ]
}

fn voices() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| sound("Voices", name, c, more, filters);
    vec![
        s("Rap, locked in place", (FAST, -28.0, 6.0, 3.0, 1.0, 60.0), &[(LOOK, 1.0)], &[LOW]),
        s("Rap, angry", (FAST, -26.0, 8.0, 0.0, 0.3, 45.0), &paint(DIODES, 18.0), &[LOW]),
        s("Rap, slow second hand", (LIGHT, -24.0, 3.0, 8.0, 15.0, 300.0), &[], &[LOW]),
        s("Sung voice, nobody notices", (MASTER, -22.0, 2.0, 16.0, 15.0, 250.0), &[(LOOK, 3.0)], &[LOW]),
        s("Sung voice, dense and near", (BOTH, -24.0, 4.0, 8.0, 3.0, 130.0), &[(RANGE, 12.0), (LOOK, 3.0)], &[LOW]),
        s("Sung voice, velvet tubes", (TUBE, -28.0, 3.5, 12.0, 8.0, 220.0), &paint(TUBES, 8.0), &[LOW]),
        s("Ad-libs, crushed", (FAST, -38.0, 20.0, 0.0, 0.1, 50.0), &paint(SHINE, 12.0), &[deaf_below(150.0)]),
        s("Shouts caught in time", (CLEAN, -14.0, 20.0, 3.0, 0.2, 80.0), &[(LOOK, 3.0)], &[]),
        s("Backing voices as one block", (SOFT, -30.0, 5.0, 10.0, 6.0, 200.0), &[(GAIN, -2.5)], &[LOW]),
        s("Vocal bus, glue", (BUS, -20.0, 2.5, 8.0, 15.0, 150.0), &[(AUTO_RELEASE, 1.0)], &[LOW]),
        s("Voice-over, broadcast", (VOICE, -32.0, 6.0, 6.0, 2.0, 160.0), &[(LOOK, 4.0)], &[deaf_below(110.0)]),
        s("Voice, thick beside itself", (FAST, -40.0, 12.0, 0.0, 0.5, 90.0), &[(MIX, 0.35)], &[LOW]),
    ]
}

fn mixes() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| sound("Finished in a style", name, c, more, filters);
    vec![
        s("Trap, 808 rides free", (MASTER, -24.0, 2.0, 10.0, 20.0, 180.0), &[(LOOK, 3.0)], &[deaf_below(160.0)]),
        s("Drill, dark grip", (TUBE, -23.0, 2.5, 8.0, 25.0, 200.0), &paint(IRON, 11.0), &[LOW]),
        s("House, moves with the kick", (BUS, -18.0, 3.0, 3.0, 8.0, 180.0), &[], &[]),
        s("Drum and bass, tight", (BUS, -20.0, 4.0, 3.0, 3.0, 60.0), &[], &[LOW]),
        s("R&B, slow hand", (LIGHT, -22.0, 2.0, 14.0, 40.0, 500.0), &[], &[deaf_below(120.0)]),
        s("Pop, close and even", (VOICE, -22.0, 2.0, 10.0, 12.0, 140.0), &[(LOOK, 3.0)], &[LOW]),
        s("Lo-fi, squeezed tape", (LIGHT, -30.0, 5.0, 10.0, 10.0, 240.0), &[&paint(IRON, 14.0)[..], &[(GAIN, -2.0)]].concat(), &[]),
        s("Rock on the radio", (FAST, -26.0, 5.0, 4.0, 10.0, 100.0), &[], &[LOW]),
        s("Jazz, almost nothing", (MASTER, -18.0, 1.4, 24.0, 40.0, 400.0), &[], &[]),
        s("Film, only the big moments", (CLEAN, -16.0, 2.5, 10.0, 30.0, 700.0), &[(LOOK, 5.0)], &[]),
    ]
}

/// Nothing is made louder again here, because the gaps are the point.
fn pumping() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| {
        sound("Pumping", name, c, &[&[(AUTO_GAIN, 0.0)][..], more].concat(), filters)
    };
    vec![
        s("Half notes, deep wave", (PUMP, -30.0, 10.0, 0.0, 4.0, 480.0), &[(TRIGGER, 2.0), (BEAT, 1.0), (RANGE, 20.0)], &[]),
        s("Sixteenths, flutter", (PUMP, -30.0, 6.0, 0.0, 1.0, 50.0), &[(TRIGGER, 2.0), (BEAT, 4.0), (RANGE, 9.0)], &[]),
        s("Kick ducks the 808", (CLEAN, -30.0, 8.0, 3.0, 0.5, 70.0), &[(TRIGGER, 1.0), (RANGE, 15.0), (HOLD, 0.02)], &[deaf_above(200.0)]),
        s("Kick ducks the pad, long", (SOFT, -34.0, 6.0, 6.0, 4.0, 350.0), &[(TRIGGER, 1.0), (RANGE, 12.0)], &[deaf_above(250.0)]),
        s(
            "Reverb waits for the voice",
            (SOFT, -40.0, 8.0, 6.0, 8.0, 450.0),
            &[(TRIGGER, 1.0), (HOLD, 0.08), (RANGE, 18.0)],
            &[deaf_below(200.0)],
        ),
        s("Beat bows to the rap", (MASTER, -32.0, 2.0, 12.0, 10.0, 250.0), &[(TRIGGER, 1.0), (RANGE, 3.5)], &[deaf_below(150.0)]),
    ]
}

/// They listen to one place of the spectrum and move only when something happens there.
fn listening() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: Core, more: &[(P, f32)], filters: &[[f32; 5]]| {
        sound("Repair", name, c, &[&[(AUTO_GAIN, 0.0)][..], more].concat(), filters)
    };
    vec![
        s("Boom of single bass notes", (CLEAN, -20.0, 4.0, 8.0, 15.0, 160.0), &[(RANGE, 7.0)], &[[6.0, 90.0, 0.0, 1.2, 3.0]]),
        s("Harsh moments step back", (CLEAN, -34.0, 4.0, 6.0, 1.0, 70.0), &[(RANGE, 6.0), (LOOK, 2.0)], &[[6.0, 3200.0, 0.0, 1.0, 3.0]]),
        s("Pops of the microphone", (CLEAN, -18.0, 12.0, 3.0, 0.5, 90.0), &[(RANGE, 12.0), (LOOK, 4.0)], &[deaf_above(80.0)]),
        s("Clicks held back", (CLEAN, -30.0, 20.0, 0.0, 0.05, 15.0), &[(RANGE, 10.0), (LOOK, 2.0)], &[deaf_below(5000.0)]),
    ]
}

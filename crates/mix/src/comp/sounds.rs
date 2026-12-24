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
    /// The bass does not move the compressor.
    const LOW: [f32; 5] = [2.0, 90.0, 0.0, 0.707, 1.0];
    let tube = |heat: f32| [(COLOR, 1.0), (HEAT, heat), (OVER, 2.0)];
    vec![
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
    ]
}

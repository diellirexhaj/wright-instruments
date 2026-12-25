//! Named settings for one unit. They leave the sweeps alone, so they fit any movement.

use super::machine::KINDS;

pub struct Style {
    pub name: &'static str,
    pub kind: usize,
    /// Stages, place, depth, feedback, heat, dark, spread, mix, turned round: the order of the
    /// parameters behind the machine.
    pub set: [f32; 9],
}

/// Where the numbers of a style go, counted from the switch of the unit.
pub const PLACES: [usize; 9] = [2, 3, 4, 5, 6, 7, 8, 9, 10];

const fn y(name: &'static str, kind: &'static str, set: [f32; 9]) -> Style {
    Style { name, kind: number(kind), set }
}

const fn number(name: &str) -> usize {
    let mut k = 0;
    while k < KINDS.len() {
        if same(KINDS[k].as_bytes(), name.as_bytes()) {
            return k;
        }
        k += 1;
    }
    panic!("no machine of this name")
}

const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut k = 0;
    while k < a.len() {
        if a[k] != b[k] {
            return false;
        }
        k += 1;
    }
    true
}

pub const STYLES: &[Style] = &[
    // Phasers.
    y("Soft four", "Smooth phaser", [4.0, 0.5, 0.5, 0.0, 0.1, 0.1, 0.2, 0.5, 0.0]),
    y("Hollow", "Smooth phaser", [4.0, 0.5, 0.5, -0.65, 0.1, 0.2, 0.2, 0.5, 1.0]),
    y("Whistle", "Smooth phaser", [8.0, 0.6, 0.55, 0.88, 0.5, 0.45, 0.2, 0.55, 0.0]),
    y("Fine comb", "Smooth phaser", [24.0, 0.5, 0.45, 0.2, 0.1, 0.2, 0.4, 0.5, 0.0]),
    y("Warm six", "Warm phaser", [6.0, 0.5, 0.55, 0.35, 0.3, 0.2, 0.3, 0.5, 0.0]),
    y("Late piano", "Warm phaser", [10.0, 0.46, 0.38, 0.55, 0.3, 0.35, 0.6, 0.45, 0.0]),
    y("Two stages, bass", "Warm phaser", [2.0, 0.34, 0.45, 0.5, 0.45, 0.5, 0.1, 0.5, 0.0]),
    y("Fuzz", "Dirty phaser", [4.0, 0.52, 0.5, 0.6, 0.95, 0.3, 0.3, 0.5, 0.0]),
    y("Rubber", "Dirty phaser", [10.0, 0.55, 0.5, 0.75, 0.6, 0.35, 0.3, 0.5, 0.0]),
    y("Broad strokes", "Wide phaser", [4.0, 0.5, 0.5, 0.1, 0.2, 0.2, 0.4, 0.5, 0.0]),
    y("Broad and many", "Wide phaser", [16.0, 0.52, 0.4, 0.45, 0.2, 0.3, 0.5, 0.5, 0.0]),
    y("Throb", "Lamp phaser", [4.0, 0.58, 0.85, 0.0, 0.3, 0.2, 0.3, 1.0, 0.0]),
    y("Lamp and dry", "Lamp phaser", [4.0, 0.56, 0.7, 0.2, 0.3, 0.2, 0.25, 0.5, 0.0]),
    y("Three lamps", "Lamp phaser", [12.0, 0.54, 0.6, 0.4, 0.4, 0.3, 0.5, 0.5, 0.0]),
    y("Up for ever", "Endless phaser", [6.0, 0.5, 0.5, 0.4, 0.2, 0.2, 0.25, 0.5, 0.0]),
    y("Down for ever", "Endless phaser", [12.0, 0.5, 0.5, 0.3, 0.2, 0.2, 0.25, 0.5, 1.0]),
    y("Octave stack", "Octave phaser", [8.0, 0.5, 0.35, 0.3, 0.2, 0.2, 0.2, 0.5, 0.0]),
    y("Two octave holes", "Octave phaser", [4.0, 0.52, 0.6, -0.4, 0.2, 0.2, 0.4, 0.5, 0.0]),
    y("Pipe stops", "Overtone phaser", [8.0, 0.5, 0.35, 0.2, 0.2, 0.2, 0.2, 0.5, 0.0]),
    y("Reed", "Overtone phaser", [16.0, 0.45, 0.3, 0.6, 0.3, 0.3, 0.2, 0.55, 1.0]),
    y("Crowd of three", "Crowded phaser", [6.0, 0.52, 0.5, 0.2, 0.2, 0.2, 0.2, 0.5, 0.0]),
    y("Moving gap", "Crowded phaser", [24.0, 0.55, 0.45, 0.0, 0.2, 0.2, 0.3, 0.5, 0.0]),
    y("Talking", "Vowel phaser", [6.0, 0.5, 1.0, 0.5, 0.3, 0.2, 0.0, 0.5, 0.0]),
    y("Deep voice", "Vowel phaser", [6.0, 0.22, 0.7, 0.3, 0.2, 0.3, 0.1, 0.5, 0.0]),
    y("Small mouth", "Vowel phaser", [6.0, 0.85, 0.8, 0.65, 0.4, 0.1, 0.2, 0.5, 0.0]),
    y("Breathing treble", "Odd phaser", [2.0, 0.62, 0.45, 0.2, 0.2, 0.1, 0.3, 0.5, 0.0]),
    y("Odd and hot", "Odd phaser", [10.0, 0.55, 0.5, 0.75, 0.6, 0.3, 0.3, 0.5, 0.0]),
    y("Smear", "Light cell phaser", [4.0, 0.52, 0.8, 0.2, 0.2, 0.2, 0.2, 0.5, 0.0]),
    y("Long smear", "Light cell phaser", [12.0, 0.5, 0.75, 0.45, 0.3, 0.3, 0.4, 0.5, 0.0]),
    y("Pushed by the sound", "Bending phaser", [6.0, 0.5, 0.5, 0.2, 0.7, 0.2, 0.2, 0.5, 0.0]),
    y("Torn", "Bending phaser", [12.0, 0.55, 0.55, 0.6, 1.0, 0.3, 0.3, 0.55, 0.0]),
    y("One peak", "Inner loop phaser", [8.0, 0.55, 0.55, 0.85, 0.3, 0.2, 0.2, 0.5, 0.0]),
    y("Outside in", "Inner loop phaser", [12.0, 0.5, 0.5, -0.8, 0.3, 0.2, 0.3, 0.5, 0.0]),
    y("Layers alone", "Layered phaser", [8.0, 0.5, 0.55, 0.1, 0.2, 0.2, 0.3, 1.0, 0.0]),
    y("Hot layers", "Layered phaser", [12.0, 0.54, 0.5, 0.65, 0.4, 0.3, 0.3, 0.6, 0.0]),
    y("Up the stairs", "Stairs phaser", [10.0, 0.5, 0.5, 0.2, 0.2, 0.2, 0.25, 0.5, 0.0]),
    y("Down the stairs", "Stairs phaser", [16.0, 0.5, 0.8, 0.45, 0.2, 0.2, 0.25, 0.5, 1.0]),
    // Flangers.
    y("Short and clean", "Clean flanger", [6.0, 0.55, 0.45, 0.25, 0.1, 0.1, 0.3, 0.5, 0.0]),
    y("Jet", "Clean flanger", [6.0, 0.5, 0.6, 0.86, 0.3, 0.15, 0.2, 0.5, 0.0]),
    y("Drain pipe", "Clean flanger", [6.0, 0.36, 0.4, -0.86, 0.3, 0.35, 0.2, 0.5, 1.0]),
    y("Tuned tube", "Clean flanger", [6.0, 0.25, 0.0, 0.95, 0.4, 0.3, 0.0, 0.6, 0.0]),
    y("Through zero", "Tape flanger", [6.0, 0.6, 1.0, 0.0, 0.2, 0.2, 0.0, 0.5, 0.0]),
    y("Through silence", "Tape flanger", [6.0, 0.7, 1.0, 0.0, 0.2, 0.2, 0.1, 0.5, 1.0]),
    y("Old pedal", "Bucket flanger", [6.0, 0.48, 0.5, 0.6, 0.4, 0.3, 0.2, 0.5, 0.0]),
    y("Deep bucket", "Bucket flanger", [6.0, 0.2, 0.45, -0.7, 0.5, 0.55, 0.3, 0.5, 0.0]),
    y("Comb going up", "Endless flanger", [6.0, 0.45, 0.0, 0.5, 0.2, 0.2, 0.25, 0.5, 0.0]),
    y("Comb going down", "Endless flanger", [6.0, 0.3, 0.0, 0.75, 0.3, 0.35, 0.25, 0.5, 1.0]),
    y("Crossroads", "Crossing flanger", [6.0, 0.5, 0.5, 0.2, 0.2, 0.2, 0.3, 0.55, 0.0]),
    y("Two trains", "Crossing flanger", [6.0, 0.35, 0.6, -0.7, 0.3, 0.3, 1.0, 0.6, 1.0]),
    y("Gong", "Metal flanger", [12.0, 0.4, 0.2, 0.88, 0.3, 0.2, 0.3, 0.5, 0.0]),
    y("Thin sheet", "Metal flanger", [4.0, 0.65, 0.4, -0.85, 0.3, 0.1, 0.4, 0.5, 0.0]),
    y("Coil spring", "Metal flanger", [24.0, 0.15, 0.1, 0.7, 0.3, 0.4, 0.4, 0.5, 0.0]),
    // Choruses.
    y("One voice", "Bucket chorus", [6.0, 0.5, 0.4, 0.0, 0.2, 0.2, 0.4, 0.5, 0.0]),
    y("Slow and deep", "Bucket chorus", [6.0, 0.25, 0.8, 0.15, 0.3, 0.3, 0.6, 0.5, 0.0]),
    y("First button", "Two-sided chorus", [6.0, 0.55, 0.2, 0.0, 0.2, 0.2, 0.8, 0.45, 0.0]),
    y("All buttons", "Two-sided chorus", [6.0, 0.4, 0.6, 0.0, 0.3, 0.2, 1.0, 0.6, 0.0]),
    y("Three clean", "Three voices", [6.0, 0.45, 0.35, 0.0, 0.2, 0.2, 0.8, 0.5, 0.0]),
    y("Three, close", "Three voices", [6.0, 0.95, 0.5, 0.4, 0.2, 0.2, 0.7, 0.5, 0.0]),
    y("String machine", "Ensemble", [6.0, 0.5, 0.45, 0.0, 0.2, 0.2, 0.9, 0.5, 0.0]),
    y("String machine, far", "Ensemble", [6.0, 0.15, 0.7, 0.25, 0.3, 0.6, 1.0, 0.35, 0.0]),
    y("Six singers", "Cloud", [6.0, 0.4, 0.35, 0.0, 0.2, 0.2, 1.0, 0.5, 0.0]),
    y("Swarm", "Cloud", [6.0, 0.6, 1.0, 0.3, 0.2, 0.2, 1.0, 0.8, 0.0]),
    y("Gentle vibrato", "Vibrato", [6.0, 0.6, 0.12, 0.0, 0.1, 0.1, 0.0, 1.0, 0.0]),
    y("Seasick", "Vibrato", [6.0, 0.2, 0.9, 0.0, 0.1, 0.1, 0.3, 1.0, 0.0]),
    y("Always apart", "Endless chorus", [6.0, 0.6, 0.4, 0.0, 0.1, 0.1, 0.9, 0.5, 0.0]),
    y("Slow spiral", "Endless chorus", [6.0, 0.3, 0.9, 0.7, 0.2, 0.4, 0.7, 0.5, 0.0]),
    y("Speaker in the room", "Turning speaker", [6.0, 0.48, 0.5, 0.0, 0.2, 0.2, 0.5, 0.6, 0.0]),
    y("Speaker, close", "Turning speaker", [6.0, 0.35, 1.0, 0.25, 0.4, 0.2, 1.0, 1.0, 0.0]),
    y("Organ vibrato", "Scanner vibrato", [6.0, 0.6, 0.6, 0.0, 0.2, 0.2, 0.0, 1.0, 0.0]),
    y("Organ chorus", "Scanner vibrato", [6.0, 0.45, 1.0, 0.0, 0.2, 0.2, 0.3, 0.3, 0.0]),
    y("Sung twice", "Double", [6.0, 0.55, 0.3, 0.0, 0.2, 0.2, 0.9, 0.45, 0.0]),
    y("Slap and drift", "Double", [6.0, 0.05, 0.6, 0.35, 0.3, 0.45, 0.6, 0.45, 0.0]),
];

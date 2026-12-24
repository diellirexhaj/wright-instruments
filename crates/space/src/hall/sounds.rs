//! The built-in sounds of Hallwright.

use super::P::{self, *};
use super::{DEFS, kinds, places};
use wright_core::Preset;

/// Number of an algorithm or a place by its name, so that the lists may grow.
fn algo(name: &str) -> f32 {
    kinds::NAMES.iter().position(|n| *n == name).unwrap_or(0) as f32
}
fn place(name: &str) -> f32 {
    places::NAMES.iter().position(|n| *n == name).unwrap_or(0) as f32
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, kind: &str, set: &[(P, f32)]| Preset::new(bank, name).with(&[(ALGO, algo(kind))]).with(set);
    let p = |bank: &str, name: &str, at: &str, set: &[(P, f32)]| {
        Preset::new(bank, name).with(&[(ALGO, algo("Calculated space")), (PLACE, place(at))]).with(set)
    };
    let halls = "Halls";
    let rooms = "Rooms and chambers";
    let plates = "Plates and springs";
    let stone = "Stone";
    let old = "Old machines";
    let real = "Calculated places";
    let mix = "In the mix";
    let air = "Nature";
    let pitch = "Climbing";
    let odd = "Impossible";
    vec![
        s(halls, "Concert hall", "Concert hall", &[]),
        s(halls, "Tenth row", "Concert hall", &[(DECAY, 1.9), (DISTANCE, 0.65), (SIZE, 0.9), (PRE, 0.02), (D6_TIME, 0.8), (MIX, 0.35)]),
        s(halls, "Strings on velvet", "Opera house", &[(DECAY, 2.6), (MOTION, 0.45), (D1_TIME, 1.25), (A5_GAIN, 2.5), (MIX, 0.36)]),
        s(halls, "Opera from a box", "Opera house", &[(DECAY, 1.4), (DISTANCE, 0.75), (EARLY, 1.4), (MIX, 0.38)]),
        s(halls, "Bright hall", "Bright hall", &[(DECAY, 2.4), (PRE, 0.024), (MIX, 0.3)]),
        s(
            halls,
            "Wide screen",
            "Bright hall",
            &[(DECAY, 4.2), (SIZE, 1.6), (SPREAD, 1.5), (PRE, 0.045), (D1_TIME, 1.4), (A2_GAIN, -3.0), (MIX, 0.33)],
        ),
        s(halls, "Arena, empty", "Arena", &[(DECAY, 5.0), (DISTANCE, 0.7), (MIX, 0.36)]),
        s(halls, "Arena, sold out", "Arena", &[(DECAY, 2.6), (D4_TIME, 0.6), (D5_TIME, 0.5), (D6_TIME, 0.4), (DISTANCE, 0.5), (MIX, 0.32)]),
        s(rooms, "Small room", "Small room", &[(DECAY, 0.45), (MIX, 0.38)]),
        s(
            rooms,
            "Next door",
            "Small room",
            &[(DECAY, 0.6), (DISTANCE, 1.0), (EARLY, 0.5), (A5_GAIN, -14.0), (A5_FREQ, 1800.0), (MIX, 0.6)],
        ),
        s(rooms, "Wooden room", "Wooden room", &[(DECAY, 0.9), (MIX, 0.36)]),
        s(rooms, "String quartet at home", "Wooden room", &[(DECAY, 0.7), (SIZE, 0.7), (DISTANCE, 0.55), (D2_TIME, 1.3), (MIX, 0.42)]),
        s(rooms, "Drum room", "Drum room", &[(DECAY, 0.8), (MIX, 0.35)]),
        s(rooms, "Drum room, crushed", "Drum room", &[(DECAY, 1.1), (THICK, 0.75), (EARLY, 1.6), (B1_FREQ, 110.0), (MIX, 0.32)]),
        s(rooms, "Ambience", "Ambience", &[(DECAY, 0.6), (MIX, 0.42)]),
        s(rooms, "Just some air", "Ambience", &[(DECAY, 0.35), (SIZE, 0.6), (B1_FREQ, 250.0), (SPREAD, 1.6), (MIX, 0.36)]),
        s(rooms, "Echo chamber", "Echo chamber", &[(DECAY, 1.7), (PRE, 0.03), (MIX, 0.3)]),
        s(rooms, "Chamber for a crooner", "Echo chamber", &[(DECAY, 2.3), (PRE, 0.085), (B1_FREQ, 180.0), (ERA, 4.0), (MIX, 0.3)]),
        s(rooms, "Tiled chamber", "Tiled chamber", &[(DECAY, 1.2), (MIX, 0.3)]),
        s(plates, "Steel plate", "Steel plate", &[(DECAY, 2.0), (MIX, 0.27)]),
        s(plates, "Vocal plate", "Steel plate", &[(DECAY, 1.6), (PRE, 0.04), (B1_FREQ, 220.0), (A5_GAIN, 2.0), (DUCK, 6.0), (MIX, 0.27)]),
        s(plates, "Snare plate", "Steel plate", &[(DECAY, 1.1), (SIZE, 0.7), (B1_FREQ, 260.0), (D6_TIME, 1.5), (MIX, 0.27)]),
        s(plates, "Damped plate", "Steel plate", &[(DECAY, 0.8), (D1_TIME, 0.5), (D2_TIME, 0.6), (THICK, 0.3), (MIX, 0.3)]),
        s(plates, "Gold foil", "Gold foil", &[(DECAY, 1.4), (MIX, 0.28)]),
        s(
            plates,
            "Silk and gold",
            "Gold foil",
            &[(DECAY, 3.2), (SIZE, 1.5), (MOTION, 0.6), (B1_FREQ, 160.0), (D6_TIME, 1.6), (SPREAD, 1.3), (MIX, 0.3)],
        ),
        s(plates, "Springs", "Springs", &[(DECAY, 2.1), (MIX, 0.33)]),
        s(plates, "Surf tank", "Springs", &[(DECAY, 2.8), (SIZE, 0.75), (DENSITY, 1.0), (ERA, 4.0), (A4_GAIN, 5.0), (MIX, 0.34)]),
        s(
            plates,
            "Dub springs",
            "Springs",
            &[(DECAY, 3.4), (B1_FREQ, 320.0), (PRE_SYNC, 8.0), (PRE_BACK, 0.45), (THICK, 0.5), (MIX, 0.42)],
        ),
        s(stone, "Village church", "Church", &[(DECAY, 2.8), (MIX, 0.34)]),
        s(stone, "Choir in the apse", "Church", &[(DECAY, 4.0), (DISTANCE, 0.8), (D3_TIME, 1.2), (MIX, 0.42)]),
        s(stone, "Cathedral", "Cathedral", &[(DECAY, 7.5), (MIX, 0.36)]),
        s(stone, "Organ, full works", "Cathedral", &[(DECAY, 9.0), (SIZE, 1.4), (D1_TIME, 1.5), (BUILD, 1.6), (MIX, 0.4)]),
        s(old, "First digital", "First digital", &[(DECAY, 2.4), (MIX, 0.36)]),
        s(old, "Seventies hall", "Concert hall", &[(ERA, 3.0), (DECAY, 3.2), (MOTION, 0.5), (MIX, 0.38)]),
        s(old, "Studio rack", "Studio rack", &[(DECAY, 2.6), (MIX, 0.32)]),
        s(old, "Eighties ballad", "Studio rack", &[(ERA, 2.0), (DECAY, 3.6), (PRE, 0.06), (D1_TIME, 1.5), (SPREAD, 1.4), (MIX, 0.35)]),
        s(old, "Nineties lead", "Bright hall", &[(ERA, 1.0), (DECAY, 1.9), (PRE_SYNC, 12.0), (B1_FREQ, 240.0), (MIX, 0.28)]),
        s(old, "Toy keyboard", "Small room", &[(ERA, 5.0), (DECAY, 1.2), (SIZE, 1.8), (MIX, 0.48)]),
        p(real, "Shoebox concert hall", "Shoebox concert hall", &[(MIX, 0.36)]),
        p(real, "Vineyard concert hall", "Vineyard concert hall", &[(MIX, 0.36)]),
        p(real, "Recording room", "Recording room", &[(MIX, 0.42)]),
        p(real, "Stone cathedral", "Stone cathedral", &[(MIX, 0.31)]),
        p(real, "Crypt", "Crypt", &[(MIX, 0.36)]),
        p(real, "Stairwell", "Stairwell", &[(MIX, 0.38)]),
        p(real, "Water tank", "Water tank", &[(MIX, 0.34)]),
        p(real, "Tiled bathroom", "Tiled bathroom", &[(MIX, 0.33), (LATE, 0.9)]),
        p(
            real,
            "Call from the telephone box",
            "Telephone box",
            &[(B1_FREQ, 350.0), (A1_KIND, 5.0), (A1_FREQ, 3400.0), (LATE, 2.0), (EARLY, 1.6), (MIX, 0.66)],
        ),
        p(real, "Passenger seat", "Inside a car", &[(LATE, 1.4), (MIX, 0.7)]),
        p(real, "Into an open piano", "Into an open piano", &[(TIMES, 1.4), (MIX, 0.34)]),
        p(real, "Hanging gong", "Hanging gong", &[(MIX, 0.4)]),
        p(real, "Cardboard tube", "Cardboard tube", &[(LATE, 2.0), (EARLY, 1.6), (MIX, 0.68)]),
        p(air, "Mountain valley", "Mountain valley", &[(MIX, 0.36)]),
        p(air, "Pine forest", "Pine forest", &[(MIX, 0.48)]),
        p(air, "Railway tunnel", "Railway tunnel", &[(MIX, 0.31)]),
        s(air, "Cave with water", "Cave", &[(DECAY, 3.2), (MIX, 0.38)]),
        s(air, "Canyon", "Canyon", &[(DECAY, 3.0), (MIX, 0.42)]),
        s(air, "Pipe under the road", "Tunnel", &[(DECAY, 2.2), (SIZE, 0.6), (MIX, 0.36)]),
        s(
            mix,
            "Voice, close and long",
            "Bright hall",
            &[(DECAY, 2.8), (PRE_SYNC, 10.0), (B1_FREQ, 200.0), (DUCK, 9.0), (DUCK_TIME, 0.35), (A3_GAIN, -2.5), (MIX, 0.34)],
        ),
        s(
            mix,
            "Guitar behind the singer",
            "Echo chamber",
            &[(DECAY, 1.5), (A3_KIND, 1.0), (A3_FREQ, 1800.0), (A3_GAIN, -6.0), (A3_ON, 1.0), (SPREAD, 1.5), (MIX, 0.36)],
        ),
        s(mix, "Bass stays dry", "Wooden room", &[(DECAY, 1.0), (B1_FREQ, 320.0), (D1_TIME, 0.4), (D2_TIME, 0.6), (MIX, 0.34)]),
        s(
            mix,
            "Pumping hall",
            "Concert hall",
            &[(DECAY, 4.0), (DUCK, 20.0), (DUCK_AT, -36.0), (DUCK_TIME, 0.4), (THICK, 0.4), (MIX, 0.48)],
        ),
        s(
            mix,
            "Sides only",
            "Gold foil",
            &[(DECAY, 2.0), (SPREAD, 2.0), (A1_KIND, 1.0), (A1_FREQ, 700.0), (A1_GAIN, -12.0), (A1_Q, 0.3), (A1_ON, 1.0), (MIX, 0.36)],
        ),
        s(pitch, "Shimmer", "Shimmer", &[(DECAY, 5.0), (SHIMMER, 0.45), (CLIMB, 0.6), (MIX, 0.36)]),
        s(
            pitch,
            "Fifths to the sky",
            "Shimmer",
            &[(DECAY, 7.0), (SHIMMER, 0.5), (BLEND, 0.8), (CLIMB, 0.7), (SHIM_TONE, 4500.0), (MIX, 0.4)],
        ),
        s(
            pitch,
            "Under the floor",
            "Cathedral",
            &[(DECAY, 7.0), (SHIMMER, 0.55), (VOICE1, -12.0), (CLIMB, 0.35), (B1_FREQ, 90.0), (MIX, 0.36)],
        ),
        s(
            pitch,
            "Organ out of nothing",
            "Endless",
            &[(DECAY, 5.0), (SHIMMER, 0.35), (VOICE1, 12.0), (VOICE2, 19.0), (BLEND, 0.7), (CLIMB, 0.3), (MIX, 0.42)],
        ),
        s(pitch, "Falling fourths", "Random space", &[(DECAY, 5.0), (SHIMMER, 0.5), (VOICE1, -5.0), (CLIMB, 0.75), (MIX, 0.38)]),
        s(odd, "Gate", "Gate", &[(DECAY, 0.32), (B1_FREQ, 120.0), (MIX, 0.34)]),
        s(
            odd,
            "Gate on the eighth",
            "Drum room",
            &[(DECAY, 2.5), (GATE, 1.0), (GATE_SYNC, 7.0), (GATE_AT, -22.0), (THICK, 0.6), (MIX, 0.32)],
        ),
        s(odd, "Reverse", "Reverse", &[(DECAY, 0.9), (MIX, 0.45)]),
        s(odd, "Breathing in", "Reverse", &[(DECAY, 2.2), (DENSITY, 1.0), (D6_TIME, 0.5), (SPREAD, 1.5), (MIX, 0.52)]),
        s(odd, "Bloom", "Bloom", &[(DECAY, 5.0), (MIX, 0.42)]),
        s(odd, "Bloom, very slow", "Bloom", &[(DECAY, 12.0), (BUILD, 2.6), (SIZE, 1.8), (MOTION, 0.6), (B1_FREQ, 140.0), (MIX, 0.5)]),
        s(odd, "Endless", "Endless", &[(DECAY, 6.0), (MIX, 0.38)]),
        s(odd, "Random space", "Random space", &[(DECAY, 3.6), (MIX, 0.34)]),
        s(odd, "Seasick choir", "Random space", &[(DECAY, 5.0), (MOTION, 0.85), (SPEED, 0.9), (MIX, 0.42)]),
        s(odd, "Slowly turning", "Concert hall", &[(DECAY, 6.0), (SIZE, 1.3), (MIX, 0.4)]).moved(DEFS.len(), 0, 1, SPREAD, 0.35).moved(
            DEFS.len(),
            1,
            2,
            A5_GAIN,
            0.2,
        ),
    ]
}

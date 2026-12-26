//! The built-in settings of Widewright.

use super::P::{self, *};
use wright_core::Preset;

const DELAY: f32 = 1.0;
const DETUNE: f32 = 2.0;
const SMEAR: f32 = 3.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let mix = "Whole mix";
    let made = "Stereo from mono";
    let track = "Tracks";
    let place = "Place";
    let fix = "Repair";
    let far = "Far out";
    let first = vec![
        s(mix, "Open top, solid bass", &[(MONO, 110.0), (W2, 1.1), (W3, 1.25), (W4, 1.4), (GUARD, 0.3)]),
        s(mix, "A little wider", &[(WIDTH, 1.15), (MONO, 90.0), (GUARD, 0.4)]),
        s(mix, "Wide choruses", &[(WIDTH, 1.3), (W1, 0.7), (MONO, 120.0), (GUARD, 0.35), (S_HIGH, 1.5)]),
        s(mix, "Ready for vinyl", &[(MONO, 220.0), (W4, 0.85), (GUARD, 0.7)]),
        s(mix, "Ready for clubs", &[(MONO, 150.0), (W2, 0.9), (GUARD, 0.6), (M_LOW, 1.0)]),
        s(mix, "Voice forward", &[(M_BELL, 1.5), (M_BELL_F, 2800.0), (S_BELL, -2.0), (S_BELL_F, 2800.0)]),
        s(mix, "Air at the sides", &[(S_HIGH, 3.5), (S_HIGH_F, 9000.0), (S_LOW, -2.0)]),
        s(mix, "Narrower for small rooms", &[(WIDTH, 0.7), (MONO, 160.0)]),
        s(made, "Natural stereo", &[(MAKE, 0.45), (TRIM, -0.5)]),
        s(made, "Wide scatter", &[(MAKE, 0.8), (SIZE, 0.7), (MAKE_LOW, 250.0), (TRIM, -1.5)]),
        s(made, "Two players", &[(MAKE, 0.7), (KIND, DELAY), (SIZE, 0.55), (MOTION, 0.4), (MAKE_LOW, 300.0), (TRIM, -1.0)]),
        s(made, "Slightly out of tune", &[(MAKE, 0.75), (KIND, DETUNE), (SIZE, 0.35), (MAKE_LOW, 200.0), (TRIM, -1.0)]),
        s(made, "Eighties shimmer", &[(MAKE, 1.0), (KIND, DETUNE), (SIZE, 0.7), (MOTION, 0.5), (MAKE_LOW, 350.0), (TRIM, -2.0)]),
        s(made, "Soft smear", &[(MAKE, 0.65), (KIND, SMEAR), (SIZE, 0.6), (TRIM, -1.0)]),
        s(made, "Only the top", &[(MAKE, 0.9), (MAKE_LOW, 3000.0), (SIZE, 0.2)]),
        s(made, "Slowly moving", &[(MAKE, 0.7), (MOTION, 1.0), (SIZE, 0.5), (TRIM, -1.0)]),
        s(track, "Voice with a halo", &[(MAKE, 0.4), (KIND, DETUNE), (SIZE, 0.25), (MAKE_LOW, 900.0), (ROOM, 0.12)]),
        s(track, "Guitar on both sides", &[(MAKE, 0.95), (KIND, DELAY), (SIZE, 0.4), (MAKE_LOW, 200.0), (TRIM, -2.0)]),
        s(track, "Piano, less wide", &[(WIDTH, 0.6), (W1, 0.3)]),
        s(track, "Drums in a room", &[(ROOM, 0.35), (ROOM_SIZE, 0.35), (MONO, 120.0), (TRIM, -0.5)]),
        s(
            track,
            "Synth pad around you",
            &[(WIDTH, 1.5), (MAKE, 0.3), (SIZE, 0.8), (MOTION, 0.6), (MONO, 200.0), (GUARD, 0.25), (TRIM, -2.0)],
        ),
        s(track, "Bass, wide above", &[(MONO, 250.0), (MAKE, 0.4), (MAKE_LOW, 700.0), (KIND, SMEAR)]),
        s(place, "Half left, nothing lost", &[(PAN, -0.5), (PAN_KIND, 1.0), (TRIM, -1.5)]),
        s(place, "At the right ear", &[(PAN, 0.95), (PAN_KIND, 2.0)]),
        s(place, "Left in front", &[(PAN, -0.4), (PAN_KIND, 2.0), (ROOM, 0.15)]),
        s(place, "Turned to the left", &[(TURN, -12.0)]),
        s(place, "Further back", &[(ROOM, 0.5), (ROOM_SIZE, 0.6), (M_HIGH, -2.5), (MIDDLE, -1.5), (MONO, 150.0)]),
        s(fix, "Out of phase, brought back", &[(GUARD, 0.9)]),
        s(fix, "Wrong wire", &[(FLIP, 1.0)]),
        s(fix, "Leaning picture", &[(TURN, 8.0)]),
        s(fix, "Rumble out of the sides", &[(S_LOW, -15.0), (S_LOW_F, 160.0), (MONO, 60.0)]),
        s(fix, "Check in mono", &[(LISTEN, 1.0)]),
        s(far, "Sides only", &[(MIDDLE, -24.0), (WIDTH, 1.6), (MAKE, 0.4)]),
        s(far, "Everything around", &[(MAKE, 1.0), (SIZE, 1.0), (ROOM, 0.7), (ROOM_SIZE, 1.0), (MOTION, 0.8), (WIDTH, 1.4), (TRIM, -4.0)]),
        s(far, "Inside out", &[(W1, 2.0), (W2, 1.4), (W3, 0.6), (W4, 0.1), (GUARD, 0.2)]),
    ];
    [first, mixes(), from_mono(), tracks(), places(), repairs(), far_out()].concat()
}

// ---- for everything that a beat is made of ----

fn new(bank: &str, name: &str, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(set)
}

fn mixes() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Whole mix", name, set);
    vec![
        s("House, sides over the kick", &[(MONO, 130.0), (W2, 1.35), (W3, 1.3), (W4, 1.2), (S_LOW, -3.0), (S_LOW_F, 200.0), (GUARD, 0.5)]),
        s("Lo-fi, nearly one speaker", &[(WIDTH, 0.35), (MONO, 300.0), (S_HIGH, -6.0), (S_HIGH_F, 5000.0)]),
        s("Film, wide and low", &[(W1, 1.3), (W2, 1.5), (W3, 1.2), (S_BELL, 2.0), (S_BELL_F, 400.0), (S_BELL_Q, 0.6), (GUARD, 0.3)]),
        s(
            "Rock, guitars pushed out",
            &[(S_BELL, 4.0), (S_BELL_F, 1800.0), (S_BELL_Q, 0.6), (M_BELL, -1.5), (M_BELL_F, 1800.0), (M_BELL_Q, 0.6), (MONO, 100.0)],
        ),
    ]
}

fn from_mono() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Stereo from mono", name, set);
    vec![
        s(
            "Choir from one voice",
            &[(MAKE, 1.0), (KIND, DETUNE), (SIZE, 0.45), (MOTION, 0.7), (MAKE_LOW, 250.0), (ROOM, 0.30), (ROOM_SIZE, 0.8), (TRIM, -2.0)],
        ),
        s(
            "Strings from one line",
            &[(MAKE, 0.85), (SIZE, 0.9), (MOTION, 0.4), (MAKE_LOW, 180.0), (ROOM, 0.20), (ROOM_SIZE, 0.6), (TRIM, -1.5)],
        ),
        s(
            "Saxophone, two microphones",
            &[(MAKE, 0.50), (KIND, DELAY), (SIZE, 0.15), (MAKE_LOW, 500.0), (ROOM, 0.10), (ROOM_SIZE, 0.3), (TRIM, -0.5)],
        ),
        s("Lead synth, doubled", &[(MAKE, 0.90), (KIND, DETUNE), (SIZE, 0.15), (MAKE_LOW, 600.0), (TRIM, -1.5)]),
        s(
            "Old sample opens",
            &[(MAKE, 0.60), (KIND, SMEAR), (SIZE, 0.35), (MAKE_LOW, 700.0), (MAKE_HIGH, 9000.0), (MONO, 200.0), (TRIM, -0.8)],
        ),
        s("Breakbeat, spread and tight", &[(MAKE, 0.55), (SIZE, 0.10), (MAKE_LOW, 1200.0), (MONO, 180.0), (TRIM, -0.5)]),
    ]
}

fn tracks() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Tracks", name, set);
    vec![
        s(
            "Reese bass, wide growl",
            &[(MONO, 140.0), (MAKE, 0.80), (KIND, DETUNE), (SIZE, 0.6), (MOTION, 0.6), (MAKE_LOW, 250.0), (TRIM, -1.5)],
        ),
        s("Pluck bass, tips to the sides", &[(MONO, 300.0), (MAKE, 0.90), (KIND, DELAY), (SIZE, 0.10), (MAKE_LOW, 1000.0), (TRIM, -0.8)]),
        s("Hi-hats, a bit to the right", &[(PAN, 0.45), (PAN_KIND, 1.0), (MAKE, 0.25), (SIZE, 0.1), (MAKE_LOW, 3000.0), (TRIM, -1.5)]),
        s("Clap from wall to wall", &[(MAKE, 1.0), (SIZE, 0.35), (MAKE_LOW, 700.0), (ROOM, 0.25), (ROOM_SIZE, 0.4), (TRIM, -2.0)]),
        s("Snare in a small room", &[(ROOM, 0.45), (ROOM_SIZE, 0.15), (S_LOW, -8.0), (S_LOW_F, 300.0), (TRIM, -1.0)]),
        s("Electric piano, swaying", &[(MAKE, 0.80), (KIND, SMEAR), (SIZE, 0.8), (MOTION, 1.0), (MAKE_LOW, 150.0), (TRIM, -1.5)]),
        s(
            "Backing voices, middle is free",
            &[(MIDDLE, -7.0), (WIDTH, 1.4), (MAKE, 0.35), (KIND, DELAY), (SIZE, 0.5), (S_LOW, -6.0), (S_LOW_F, 300.0)],
        ),
        s("Rap double, both ears", &[(MAKE, 1.0), (KIND, DELAY), (SIZE, 0.7), (MAKE_LOW, 150.0), (MIDDLE, -4.0), (TRIM, -0.5)]),
        s("Ad-libs at the left ear", &[(PAN, -0.9), (PAN_KIND, 2.0), (M_HIGH, -2.0), (ROOM, 0.10), (ROOM_SIZE, 0.2)]),
        s(
            "Brass across the stage",
            &[(WIDTH, 1.25), (MAKE, 0.35), (SIZE, 0.4), (MAKE_LOW, 300.0), (ROOM, 0.20), (ROOM_SIZE, 0.7), (TRIM, -1.2)],
        ),
        s(
            "Pad, very wide and low cut",
            &[(WIDTH, 1.8), (W1, 0.0), (W2, 0.8), (S_LOW, -10.0), (S_LOW_F, 350.0), (S_HIGH, 2.0), (GUARD, 0.2), (TRIM, -2.0)],
        ),
    ]
}

fn places() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Place", name, set);
    vec![
        s(
            "Behind the band",
            &[
                (ROOM, 0.80),
                (ROOM_SIZE, 0.45),
                (M_HIGH, -5.0),
                (M_HIGH_F, 6000.0),
                (S_HIGH, -5.0),
                (S_HIGH_F, 6000.0),
                (MIDDLE, -3.0),
                (TRIM, -1.0),
            ],
        ),
        s("Right behind you", &[(PAN, 0.6), (PAN_KIND, 2.0), (ROOM, 0.40), (ROOM_SIZE, 0.8), (M_HIGH, -3.0), (TRIM, -1.0)]),
        s("Turned to the right", &[(TURN, 18.0)]),
    ]
}

fn repairs() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Repair", name, set);
    vec![
        s("Hollow middle filled", &[(MIDDLE, 3.0), (SIDES, -3.0), (GUARD, 0.6)]),
        s("Mud out of the sides", &[(S_BELL, -8.0), (S_BELL_F, 320.0), (S_BELL_Q, 0.7), (S_LOW, -6.0), (S_LOW_F, 120.0)]),
    ]
}

fn far_out() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Far out", name, set);
    vec![
        s(
            "Underwater round trip",
            &[
                (MAKE, 1.0),
                (KIND, SMEAR),
                (SIZE, 1.0),
                (MOTION, 1.0),
                (M_HIGH, -9.0),
                (M_HIGH_F, 2500.0),
                (S_HIGH, -9.0),
                (S_HIGH_F, 2500.0),
                (ROOM, 0.5),
                (TRIM, -1.0),
            ],
        ),
        s("Voices from the corners", &[(MIDDLE, -12.0), (MAKE, 0.9), (KIND, DELAY), (SIZE, 0.9), (MAKE_LOW, 300.0), (TRIM, 3.0)]),
    ]
}

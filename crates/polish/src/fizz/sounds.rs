//! The built-in settings of Exciterwright.

use super::P::{self, *};
use wright_core::Preset;

const TAPE: f32 = 1.0;
const IRON: f32 = 2.0;
const DIODE: f32 = 3.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let bare = [(A2, 0.0), (A3, 0.0), (A4, 0.0), (HIGH_AIR, 0.0)];
    // For sounds that use only one part of the plugin.
    let only = |bank: &str, name: &str, set: &[(P, f32)]| {
        let all: Vec<(P, f32)> = bare.iter().chain(set).copied().collect();
        Preset::new(bank, name).with(&all)
    };
    let mix = "Whole mix";
    let air = "Air";
    let voice = "Voice";
    let bass = "Bass";
    let track = "Tracks";
    let old = "Old machines";
    let much = "Too much";
    let first = vec![
        s(mix, "Fresh glass", &[(A3, 0.30), (A4, 0.35), (HIGH_AIR, 0.25), (TRIM, -0.3)]),
        s(mix, "Open the curtains", &[(A2, 0.10), (A4, 0.30), (MID_AIR, 0.12), (HIGH_AIR, 0.40), (TRIM, -0.4)]),
        s(mix, "Warm evening", &[(A1, 0.35), (A2, 0.35), (E2, 0.5), (A3, 0.15), (A4, 0.10), (K1, TAPE), (HIGH_AIR, 0.1), (TRIM, -0.5)]),
        s(mix, "Louder without louder", &[(A2, 0.35), (A3, 0.40), (A4, 0.30), (DENSE, 2.2), (MATCH, 1.0)]),
        s(mix, "Wide sparkle", &[(A3, 0.25), (W3, 1.5), (A4, 0.45), (W4, 2.0), (HIGH_AIR, 0.3), (TRIM, -0.4)]),
        s(mix, "Only the sides shine", &[(PLACE, 2.0), (A3, 0.40), (A4, 0.55), (HIGH_AIR, 0.5)]),
        s(mix, "Ready for small speakers", &[(BASS, 0.60), (BASS_F, 110.0), (BASS_COLOR, 0.5), (A2, 0.25), (TRIM, -1.6)]),
        only(air, "Air, nothing else", &[(HIGH_AIR, 0.55)]),
        only(air, "Presence and air", &[(MID_AIR, 0.35), (HIGH_AIR, 0.45), (TRIM, -0.3)]),
        only(air, "Quiet detail", &[(MID_AIR, 0.45), (HIGH_AIR, 0.55), (QUIET, 1.0), (TRIM, -0.3)]),
        only(air, "Silk", &[(HIGH_AIR, 0.65), (AIR_TUNE, 5.0), (QUIET, 0.4)]),
        only(air, "Dull recording", &[(MID_AIR, 0.55), (HIGH_AIR, 0.75), (AIR_TUNE, -4.0), (A4, 0.40), (TRIM, -0.8)]),
        s(
            voice,
            "Close to the ear",
            &[(A2, 0.12), (A3, 0.30), (E3, 0.4), (A4, 0.22), (MID_AIR, 0.15), (HIGH_AIR, 0.45), (CALM, 0.9), (TRIM, -0.4)],
        ),
        s(voice, "Cuts through", &[(A3, 0.55), (K3, IRON), (X2, 1500.0), (A4, 0.15), (MID_AIR, 0.25), (TRIM, -0.6)]),
        s(voice, "Speech, clearer", &[(A2, 0.10), (A3, 0.35), (A4, 0.10), (MID_AIR, 0.40), (HIGH_AIR, 0.20), (CALM, 1.0), (TRIM, -0.4)]),
        s(
            voice,
            "Thin voice, more body",
            &[(A1, 0.55), (K1, 0.0), (E1, 0.6), (X1, 350.0), (A2, 0.40), (E2, 0.5), (A3, 0.0), (A4, 0.0), (TRIM, -0.8)],
        ),
        only(bass, "Phone can play it", &[(BASS, 0.80), (BASS_F, 160.0), (BASS_COLOR, 0.6), (KEEP, 0.0), (STEADY, 0.6), (TRIM, -1.2)]),
        only(bass, "Deeper than it is", &[(BASS, 0.60), (BASS_F, 80.0), (BASS_COLOR, 0.3), (TRIM, -0.8)]),
        only(bass, "An octave below", &[(SUB, 0.60), (BASS_F, 110.0), (TRIM, -0.8)]),
        only(
            bass,
            "Round bass guitar",
            &[(A1, 0.50), (K1, 0.0), (E1, 0.4), (X1, 400.0), (BASS, 0.35), (BASS_F, 90.0), (STEADY, 0.7), (TRIM, -2.4)],
        ),
        only(bass, "Growl", &[(A1, 0.55), (K1, DIODE), (X1, 300.0), (A2, 0.50), (K2, DIODE), (DENSE, 3.0), (TRIM, -1.5)]),
        s(track, "Drums, crisp", &[(A3, 0.35), (K3, DIODE), (A4, 0.45), (FOLLOW, 0.2), (HIGH_AIR, 0.30), (CALM, 0.0), (TRIM, -0.4)]),
        s(
            track,
            "Kick, more knock",
            &[(A1, 0.65), (A2, 0.45), (K2, IRON), (A3, 0.0), (A4, 0.0), (HIGH_AIR, 0.0), (FOLLOW, 0.0), (DENSE, 3.0), (TRIM, -0.8)],
        ),
        s(
            track,
            "Acoustic guitar, new strings",
            &[(A3, 0.30), (E3, 0.5), (A4, 0.45), (E4, 0.4), (MID_AIR, 0.10), (HIGH_AIR, 0.50), (TRIM, -0.4)],
        ),
        s(
            track,
            "Electric guitar, more bite",
            &[(A2, 0.30), (A3, 0.55), (K3, DIODE), (E3, -0.4), (A4, 0.0), (HIGH_AIR, 0.0), (TRIM, -0.8)],
        ),
        s(track, "Piano, felt to bright", &[(A3, 0.35), (E3, 0.7), (A4, 0.35), (E4, 0.7), (MID_AIR, 0.30), (HIGH_AIR, 0.35), (TRIM, -0.5)]),
        s(track, "Strings, more bow", &[(A2, 0.20), (A3, 0.35), (K3, TAPE), (MID_AIR, 0.35), (HIGH_AIR, 0.45), (QUIET, 0.9), (TRIM, -0.4)]),
        s(
            old,
            "Studio exciter of 1975",
            &[(A2, 0.0), (A3, 0.0), (A4, 0.75), (E4, 0.35), (X3, 3200.0), (FOLLOW, 0.3), (HIGH_AIR, 0.0), (TRIM, -0.4)],
        ),
        s(
            old,
            "Tape at full level",
            &[
                (A1, 0.45),
                (A2, 0.45),
                (A3, 0.40),
                (A4, 0.30),
                (K1, TAPE),
                (K2, TAPE),
                (K3, TAPE),
                (E1, -0.7),
                (E2, -0.7),
                (E3, -0.7),
                (E4, -0.7),
                (FOLLOW, 0.0),
                (DENSE, 2.0),
                (TOP, 14_000.0),
                (HIGH_AIR, 0.0),
                (TRIM, -1.0),
            ],
        ),
        s(
            old,
            "Glowing tubes",
            &[
                (A1, 0.40),
                (A2, 0.50),
                (A3, 0.45),
                (A4, 0.35),
                (K1, 0.0),
                (K4, 0.0),
                (E1, 0.6),
                (E2, 0.6),
                (E3, 0.6),
                (E4, 0.6),
                (FOLLOW, 0.3),
                (HIGH_AIR, 0.0),
                (TRIM, -1.2),
            ],
        ),
        s(
            old,
            "Iron in the lows",
            &[
                (A1, 0.75),
                (K1, IRON),
                (X1, 260.0),
                (A2, 0.15),
                (A3, 0.0),
                (A4, 0.0),
                (E1, -0.6),
                (FOLLOW, 0.2),
                (HIGH_AIR, 0.0),
                (TRIM, -0.8),
            ],
        ),
        s(
            much,
            "Every glass full",
            &[(A1, 0.9), (A2, 0.9), (A3, 0.9), (A4, 0.9), (K4, DIODE), (DENSE, 4.0), (HIGH_AIR, 0.6), (TRIM, -5.0)],
        ),
        s(
            much,
            "Broken radio",
            &[
                (A1, 0.0),
                (A2, 0.95),
                (K2, DIODE),
                (A3, 0.95),
                (K3, DIODE),
                (A4, 0.0),
                (DENSE, 8.0),
                (TOP, 5000.0),
                (HIGH_AIR, 0.0),
                (TRIM, -2.5),
            ],
        ),
        s(much, "Only the bubbles", &[(A2, 0.6), (A3, 0.8), (A4, 0.9), (LISTEN, 1.0)]),
    ];
    [first, mixes(), voices(), basses(), tracks(), odd()].concat()
}

// ---- for everything that a beat is made of ----

const VALVE: f32 = 0.0;

fn new(bank: &str, name: &str, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(set)
}

/// For sounds that use only one part of the plugin.
fn alone(bank: &str, name: &str, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(&[(A2, 0.0), (A3, 0.0), (A4, 0.0), (HIGH_AIR, 0.0)]).with(set)
}

fn mixes() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Whole mix", name, set);
    vec![
        s(
            "Trap, sizzle on top",
            &[(A2, 0.05), (A3, 0.15), (A4, 0.8), (K4, DIODE), (X3, 7000.0), (W4, 1.5), (FOLLOW, 0.3), (CALM, 0.7), (TRIM, 0.0)],
        ),
        s(
            "Club, lows you can feel",
            &[(BASS, 0.45), (BASS_F, 65.0), (BASS_COLOR, 0.3), (SUB, 0.20), (A2, 0.0), (A3, 0.15), (A4, 0.25), (TRIM, -2.0)],
        ),
        s(
            "R&B, lamp in the corner",
            &[(A1, 0.30), (K1, VALVE), (E1, 0.5), (A2, 0.15), (A3, 0.0), (A4, 0.0), (HIGH_AIR, 0.50), (AIR_TUNE, 6.0), (TRIM, -0.4)],
        ),
    ]
}

fn voices() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Voice", name, set);
    vec![s(
        "Rap, every word",
        &[(A2, 0.0), (A3, 0.6), (E3, -0.4), (X2, 1800.0), (A4, 0.30), (MID_AIR, 0.35), (HIGH_AIR, 0.15), (CALM, 1.0), (TRIM, 0.0)],
    )]
}

fn basses() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| alone("Bass", name, set);
    vec![
        s(
            "808 on small speakers",
            &[(BASS, 0.6), (BASS_F, 95.0), (BASS_COLOR, 0.8), (A2, 0.45), (K2, IRON), (X1, 180.0), (KEEP, 1.0), (TRIM, -6.0)],
        ),
        s(
            "808 with fur",
            &[(A1, 0.85), (K1, TAPE), (X1, 250.0), (E1, -0.5), (A2, 0.40), (K2, TAPE), (DENSE, 4.0), (FOLLOW, 0.6), (TRIM, -2.0)],
        ),
        s(
            "Reese bass, teeth",
            &[
                (A2, 0.80),
                (K2, DIODE),
                (E2, -0.6),
                (A3, 0.70),
                (K3, DIODE),
                (X1, 200.0),
                (X2, 900.0),
                (DENSE, 2.5),
                (W3, 1.6),
                (TRIM, -1.5),
            ],
        ),
        s("Pluck bass, bite", &[(A2, 0.40), (A3, 0.85), (K3, IRON), (X2, 700.0), (X3, 3000.0), (FOLLOW, 0.0), (DENSE, 1.0), (TRIM, -0.8)]),
        s(
            "Bass guitar, old amplifier",
            &[
                (A1, 0.40),
                (K1, VALVE),
                (A2, 0.75),
                (K2, VALVE),
                (E2, 0.5),
                (A3, 0.35),
                (K3, VALVE),
                (TOP, 4000.0),
                (DENSE, 2.0),
                (TRIM, -1.5),
            ],
        ),
    ]
}

fn tracks() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Tracks", name, set);
    vec![
        s(
            "Snare, brighter wires",
            &[
                (A2, 0.0),
                (A3, 0.45),
                (K3, DIODE),
                (X2, 2000.0),
                (A4, 0.7),
                (K4, DIODE),
                (FOLLOW, 0.1),
                (CALM, 0.0),
                (MID_AIR, 0.30),
                (TRIM, -0.3),
            ],
        ),
        s(
            "Clap, bright paper",
            &[(A2, 0.50), (K2, IRON), (X1, 600.0), (A3, 0.60), (A4, 0.20), (FOLLOW, 0.4), (HIGH_AIR, 0.45), (CALM, 0.0), (TRIM, -0.8)],
        ),
        s(
            "Hi-hats, silver",
            &[
                (A2, 0.0),
                (A3, 0.0),
                (A4, 0.35),
                (K4, VALVE),
                (E4, 0.8),
                (X3, 6000.0),
                (HIGH_AIR, 0.80),
                (AIR_TUNE, 7.0),
                (CALM, 0.0),
                (TRIM, -0.8),
            ],
        ),
        s(
            "Breakbeat, crunchy",
            &[
                (A1, 0.35),
                (K1, IRON),
                (A2, 0.70),
                (K2, DIODE),
                (A3, 0.60),
                (K3, DIODE),
                (A4, 0.30),
                (FOLLOW, 0.0),
                (DENSE, 2.5),
                (HIGH_AIR, 0.1),
                (TRIM, 0.0),
            ],
        ),
        s(
            "Piano, harder hammers",
            &[(A2, 0.20), (E2, -0.4), (A3, 0.55), (E3, -0.3), (A4, 0.25), (FOLLOW, 0.2), (MID_AIR, 0.20), (HIGH_AIR, 0.25), (TRIM, -0.5)],
        ),
        s(
            "Electric piano, hot valves",
            &[
                (A1, 0.35),
                (K1, VALVE),
                (A2, 0.80),
                (K2, VALVE),
                (E2, 0.8),
                (A3, 0.50),
                (K3, VALVE),
                (E3, 0.6),
                (A4, 0.0),
                (HIGH_AIR, 0.0),
                (TRIM, 0.0),
            ],
        ),
        s(
            "Strings, more rosin",
            &[
                (A2, 0.0),
                (A3, 0.65),
                (K3, TAPE),
                (E3, -0.5),
                (X2, 1800.0),
                (A4, 0.35),
                (K4, TAPE),
                (QUIET, 0.9),
                (HIGH_AIR, 0.35),
                (TRIM, -0.2),
            ],
        ),
        s(
            "Brass, polished",
            &[
                (A2, 0.25),
                (K2, IRON),
                (E2, -0.5),
                (A3, 0.50),
                (K3, IRON),
                (E3, -0.5),
                (A4, 0.45),
                (K4, IRON),
                (HIGH_AIR, 0.20),
                (TRIM, -0.6),
            ],
        ),
        s(
            "Saxophone, breath and smoke",
            &[(A2, 0.45), (K2, VALVE), (E2, 0.9), (A3, 0.10), (A4, 0.05), (MID_AIR, 0.45), (HIGH_AIR, 0.30), (QUIET, 1.0), (TRIM, -0.8)],
        ),
        s(
            "Choir, light from above",
            &[(A2, 0.0), (A3, 0.0), (A4, 0.55), (E4, 0.5), (W4, 1.8), (HIGH_AIR, 1.0), (AIR_TUNE, -2.0), (QUIET, 0.7), (TRIM, -0.8)],
        ),
        s(
            "Lead synth, laser",
            &[(A2, 0.10), (A3, 0.75), (K3, DIODE), (A4, 0.80), (K4, DIODE), (DENSE, 3.0), (W4, 1.4), (HIGH_AIR, 0.30), (TRIM, -1.0)],
        ),
    ]
}

fn odd() -> Vec<Preset> {
    vec![
        new(
            "Old machines",
            "Sampler from the eighties",
            &[
                (A1, 0.20),
                (K1, DIODE),
                (A2, 0.35),
                (K2, DIODE),
                (A3, 0.80),
                (K3, DIODE),
                (A4, 0.65),
                (K4, DIODE),
                (TOP, 11_000.0),
                (FOLLOW, 1.0),
                (HIGH_AIR, 0.0),
                (TRIM, 0.0),
            ],
        ),
        new(
            "Too much",
            "Speaker about to give up",
            &[
                (A1, 1.0),
                (K1, DIODE),
                (A2, 1.0),
                (K2, DIODE),
                (A3, 0.40),
                (A4, 0.0),
                (E1, 0.9),
                (E2, 0.9),
                (DENSE, 7.0),
                (TOP, 3500.0),
                (HIGH_AIR, 0.0),
                (TRIM, -5.0),
            ],
        ),
    ]
}

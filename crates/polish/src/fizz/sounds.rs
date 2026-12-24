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
    vec![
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
    ]
}

//! The built-in sounds of Rotorwright.

use super::cabinets;
use super::{
    AMPS, DEFS, MICS,
    P::{self, *},
    SCANS, TREMS,
};
use wright_core::Preset;
use wright_core::common::C;

fn named(names: &[&str], name: &str) -> f32 {
    names.iter().position(|n| *n == name).unwrap_or(0) as f32
}

/// Corrections in dB that bring the sounds to the same loudness, measured with the bench.
const LEVELS: &[(&str, f32)] = &[
    ("Horn without its cones", 5.0),
    ("Clav under a lamp", 5.0),
    ("Singer behind a fan", 2.5),
    ("Wide lamp, slow throb", 4.0),
    ("Cell that forgets slowly", 4.0),
    ("Lamp every two bars", 4.5),
    ("Swing the treble in eighths", 4.5),
    ("Fan in the window", 2.0),
    ("Motor on its last day", 2.5),
];

pub fn all() -> Vec<Preset> {
    crate::kit::even_out(plain(), LEVEL as usize, LEVELS)
}

fn plain() -> Vec<Preset> {
    let n = DEFS.len();
    let cab = |name: &str| (CAB, named(cabinets::NAMES, name));
    let amp = |name: &str| (AMP, named(AMPS, name));
    let mic = |name: &str| (MIC, named(MICS, name));
    let scan = |name: &str| (SCAN, named(SCANS, name));
    let trem = |name: &str| (TREM, named(TREMS, name));
    const SLOW: (P, f32) = (SPEED, 0.0);
    const FAST: (P, f32) = (SPEED, 2.0);
    let p = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let organ = "Organ";
    let guitar = "Guitars";
    let keys = "Keys";
    let voice = "Voices and strings";
    let drums = "Drums and bass";
    let lamps = "Lamps and scanners";
    let beat = "In time";
    let odd = "Odd wheels";
    vec![
        p(organ, "Sunday, slow", &[(LEVEL, -1.0), SLOW]),
        p(organ, "Hands in the air", &[FAST, (PUSH, 7.0)]),
        p(organ, "Dirty and proud", &[(LEVEL, -0.5), FAST, amp("Forty hot watts"), (PUSH, 16.0), scan("C3"), (DOORS, 0.8)]),
        p(
            organ,
            "Jazz trio at one in the morning",
            &[(LEVEL, -3.5), SLOW, scan("C3"), (PUSH, 2.0), mic("Ribbon"), (ROOM, 0.22), (ROOM_SIZE, 0.35), cab("Low walnut")],
        ),
        p(organ, "Doors shut, neighbours asleep", &[(LEVEL, -1.0), SLOW, (DOORS, 0.0), (WALLS, 1.3), (PUSH, 6.0), mic("Ribbon")]),
        p(
            organ,
            "Arena, both wheels up",
            &[(LEVEL, -2.5), FAST, cab("Large stage box"), amp("Loud stack"), (PUSH, 5.0), mic("Stage"), (ROOM, 0.35), (ROOM_SIZE, 0.75)],
        ),
        p(organ, "Gospel lift", &[FAST, scan("C2"), (PUSH, 9.0), (H_UP, 0.7), (D_UP, 2.4), (ROOM, 0.25), (ROOM_SIZE, 0.6)]),
        p(organ, "The brake is on", &[(LEVEL, -1.5), (SPEED, 1.0), scan("V2"), (PUSH, 8.0)]),
        p(organ, "Old church chest", &[(LEVEL, -3.0), SLOW, cab("Church chest"), (ROOM, 0.45), (ROOM_SIZE, 0.95), (PUSH, 1.0)]),
        p(organ, "Horn without its cones", &[FAST, (CONE, 0.0), (BALANCE, 0.25), (PUSH, 5.0)]),
        p(guitar, "Clean guitar, small wheel", &[(LEVEL, -4.5), SLOW, cab("Guitar wheel"), amp("Small valves"), (PUSH, 3.0)]),
        p(
            guitar,
            "Solo through the wheel",
            &[(LEVEL, -6.0), FAST, cab("Guitar wheel"), amp("Forty hot watts"), (PUSH, 14.0), (D_FAST, 380.0), mic("Stage")],
        ),
        p(guitar, "Arpeggio on the stairs", &[SLOW, cab("Open back, studio"), (ROOM, 0.3), (ROOM_SIZE, 0.55), (H1_D, 1.6), (H2_D, 1.6)]),
        p(guitar, "Sixties psychedelia", &[(ROTOR, 0.0), (VIBE, 1.0), (V_RATE, 1.1), (V_DEPTH, 0.9), amp("Fuzz box"), (PUSH, 5.0)]),
        p(
            guitar,
            "Surf and springs away",
            &[(ROTOR, 0.0), trem("Valve bias"), (T_RATE, 6.3), (T_DEPTH, 0.75), amp("Small valves"), (PUSH, 2.0)],
        ),
        p(guitar, "Two bands dance", &[(ROTOR, 0.0), trem("Two bands"), (T_RATE, 5.4), (T_DEPTH, 0.85), amp("Forty watts")]),
        p(
            keys,
            "Electric piano, side to side",
            &[(LEVEL, -0.5), (ROTOR, 0.0), trem("Side to side"), (T_RATE, 4.6), (T_DEPTH, 0.8), amp("Transistors"), (PUSH, 5.0)],
        ),
        p(
            keys,
            "Electric piano in the cabinet",
            &[(LEVEL, -0.5), SLOW, cab("Open back, studio"), (DOPPLER, 0.8), (PUSH, 5.0), (SIDES, 0.4)],
        ),
        p(keys, "Clav under a lamp", &[(ROTOR, 0.0), (VIBE, 1.0), (V_RATE, 0.45), (V_DEPTH, 0.8), (V_BACK, 0.35), amp("Transistors")]),
        p(
            keys,
            "Pad on a carousel",
            &[
                SLOW,
                (H_SLOW, 22.0),
                (D_SLOW, 17.0),
                (DOPPLER, 1.3),
                (H1_A, -90.0),
                (H2_A, 90.0),
                (D1_A, -90.0),
                (D2_A, 90.0),
                (SIDES, 0.7),
                (MIX, 0.8),
            ],
        ),
        p(
            keys,
            "Lead that takes off",
            &[(LEVEL, -0.5), SLOW, (H_FAST, 460.0), (H_UP, 2.2), (H_DOWN, 2.6), (HAND, 1.0), amp("Forty hot watts"), (PUSH, 11.0)],
        )
        .fx(n, &[(C::LFO1_RATE, 0.12)])
        .moved(n, 0, 1, H_SLOW, 0.5),
        p(voice, "Voice from the wheel", &[(LEVEL, -2.0), SLOW, cab("Two small horns"), (PUSH, 6.0), (MIX, 0.7)]),
        p(
            voice,
            "Choir, slowly turned",
            &[
                (LEVEL, -2.5),
                SLOW,
                (H_SLOW, 34.0),
                (D_SLOW, 28.0),
                cab("Church chest"),
                (H1_D, 1.4),
                (H2_D, 1.4),
                (ROOM, 0.4),
                (ROOM_SIZE, 0.8),
            ],
        ),
        p(voice, "Strings with a shiver", &[(ROTOR, 0.0), scan("V2"), (SCAN_RATE, 5.6), amp("Clean")]),
        p(voice, "Singer behind a fan", &[(LEVEL, -5.5), FAST, cab("Room fan"), (D_FAST, 260.0), amp("Clean"), (ROOM, 0.2)]),
        p(voice, "Broadcast from a cupboard", &[FAST, cab("Steel locker"), mic("Old carbon"), (PUSH, 10.0), (MIX, 0.85)]),
        p(drums, "Break in the drum rotor", &[(LEVEL, -2.0), FAST, cab("Only the drum"), (PUSH, 9.0), (MIX, 0.65)]),
        p(
            drums,
            "Cymbals round the head",
            &[SLOW, cab("Open back, studio"), (BALANCE, 0.4), (H_SLOW, 60.0), (H1_A, -100.0), (H2_A, 100.0), (MIX, 0.6)],
        ),
        p(
            drums,
            "Bass with a slow wheel",
            &[(LEVEL, -4.0), SLOW, cab("Low walnut"), (BALANCE, -0.35), amp("Iron only"), (PUSH, 9.0), (MIX, 0.75)],
        ),
        p(lamps, "Lamp between four cells", &[(ROTOR, 0.0), (VIBE, 1.0), amp("Clean")]),
        p(lamps, "Only the vibrato", &[(ROTOR, 0.0), (VIBE, 1.0), (V_ONLY, 1.0), (V_RATE, 4.8), (V_DEPTH, 0.7), amp("Clean")]),
        p(
            lamps,
            "Wide lamp, slow throb",
            &[(ROTOR, 0.0), (VIBE, 1.0), (V_RATE, 0.3), (V_APART, 1.0), (V_BACK, 0.5), (V_DEPTH, 1.0), amp("Clean")],
        ),
        p(lamps, "Scanner, full chorus", &[(ROTOR, 0.0), scan("C3"), amp("Clean")]),
        p(lamps, "Scanner, full vibrato", &[(ROTOR, 0.0), scan("V3"), amp("Clean")]),
        p(lamps, "Cell that forgets slowly", &[(ROTOR, 0.0), trem("Lamp and cell"), (T_RATE, 4.2), (T_DEPTH, 0.8), amp("Clean")]),
        p(lamps, "Everything turns", &[(LEVEL, -0.5), SLOW, scan("C1"), (VIBE, 1.0), (V_RATE, 0.7), (V_DEPTH, 0.6), (PUSH, 5.0)]),
        p(
            beat,
            "One turn a bar",
            &[SLOW, (BEAT, 1.0), (BEAT_SLOW, 3.0), (H1_A, -90.0), (H2_A, 90.0), (D1_A, -90.0), (D2_A, 90.0), (SWELL, 1.4)],
        ),
        p(beat, "Triplets in the horn", &[FAST, (BEAT, 1.0), (BEAT_FAST, 9.0), (SWELL, 1.3), (PUSH, 7.0)]),
        p(beat, "Chopped in sixteenths", &[(LEVEL, -0.5), (ROTOR, 0.0), trem("Chopper"), (T_SYNC, 10.0), (T_DEPTH, 1.0), amp("Clean")]),
        p(beat, "Lamp every two bars", &[(ROTOR, 0.0), (VIBE, 1.0), (V_SYNC, 2.0), (V_DEPTH, 1.0), (V_BACK, 0.4), amp("Forty watts")]),
        p(beat, "Swing the treble in eighths", &[(ROTOR, 0.0), trem("Two bands"), (T_SYNC, 7.0), (T_DEPTH, 1.0), amp("Transistors")]),
        p(odd, "Fan in the window", &[(LEVEL, -3.5), SLOW, cab("Room fan"), (D_SLOW, 90.0), (MOTOR, -30.0), amp("Clean")]),
        p(
            odd,
            "Locker rolling downhill",
            &[(LEVEL, -2.5), FAST, cab("Steel locker"), (H_FAST, 640.0), (D_FAST, 520.0), (WALLS, 2.0), (PUSH, 12.0)],
        ),
        p(odd, "Motor on its last day", &[SLOW, (MOTOR, -14.0), (H_SLOW, 30.0), (PUSH, 14.0), mic("Old carbon")])
            .fx(n, &[(C::LFO1_RATE, 0.4)])
            .moved(n, 0, 9, H_SLOW, 0.4),
        p(
            odd,
            "Too close to the horn",
            &[(LEVEL, -1.5), FAST, (H1_D, 0.3), (H2_D, 0.3), (H1_A, -20.0), (H2_A, 20.0), (DOPPLER, 2.0), (SWELL, 1.6), (BEAM, 1.5)],
        ),
        p(odd, "Seen from across the street", &[SLOW, (H1_D, 3.0), (H2_D, 3.0), (D1_D, 3.0), (D2_D, 3.0), (ROOM, 0.7), (ROOM_SIZE, 0.7)]),
        p(
            odd,
            "Toy carousel",
            &[SLOW, cab("Two small horns"), (H_SLOW, 90.0), amp("Fuzz box"), (PUSH, 1.0), mic("Old carbon"), scan("V1")],
        ),
        p(
            odd,
            "Hurricane",
            &[
                (LEVEL, -3.0),
                FAST,
                cab("Large stage box"),
                (H_FAST, 700.0),
                (D_FAST, 620.0),
                (DOPPLER, 2.0),
                (SWELL, 2.0),
                (MOTOR, -12.0),
                (ROOM, 0.4),
                (ROOM_SIZE, 1.0),
                amp("Loud stack"),
                (PUSH, 10.0),
            ],
        ),
    ]
}

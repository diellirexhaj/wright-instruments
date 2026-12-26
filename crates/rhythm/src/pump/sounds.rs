//! The built-in sounds of Pumpwright.

use super::P::{self, *};
use super::{LANE, table};
use crate::curve::{self, Point, at, bent};
use crate::time::length;
use wright_core::Preset;

const fn l(name: &str) -> f32 {
    length(name) as f32
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    // Curves of the library for lanes of slot A.
    let c = |p: Preset, lanes: &[(usize, &str)]| lanes.iter().fold(p, |p, (lane, name)| p.array(&table(0, *lane), curve::table(name)));
    let d = |p: Preset, slot: usize, lane: usize, points: Vec<Point>| p.array(&table(slot, lane), curve::write(&points));
    let (pan, filter, width) = (6, 7, 8);
    let pump = "Pump";
    let hears = "Follows a kick";
    let gate = "Gates";
    let wave = "Tremolo and place";
    let sweep = "Filter";
    let split = "In bands";
    let long = "Long shapes";
    vec![
        c(s(pump, "Four on the floor", &[]), &[(0, "Classic")]),
        c(s(pump, "Tight kick room", &[]), &[(0, "Tight")]),
        c(s(pump, "Deep breath", &[]), &[(0, "Deep")]),
        c(s(pump, "Glue, not pump", &[(B1_AMOUNT, 0.45)]), &[(0, "Rounded")]),
        c(s(pump, "Half as often", &[(B1_LEN, l("1/2"))]), &[(0, "Early swell")]),
        c(s(pump, "Twice as fast", &[(B1_LEN, l("1/8"))]), &[(0, "Classic")]),
        c(s(pump, "Kick, kick, pause", &[(B1_LEN, l("1/2"))]), &[(0, "One and three e")]),
        c(
            s(pump, "Pump and open wide", &[(WIDTH_ON, 1.0), (WIDTH_LEN, l("1/4")), (WIDTH_AMOUNT, 0.7)]),
            &[(0, "Classic"), (width, "Rounded")],
        ),
        c(s(pump, "Shuffled house", &[(B1_LEN, l("1/8")), (SWING, 0.62), (SWING_UNIT, 0.0), (B1_AMOUNT, 0.85)]), &[(0, "Classic")]),
        d(
            d(
                d(
                    c(s(pump, "Four bars, four pumps", &[(SLOT_BY, 2.0), (ROUNDS, 4.0), (B1_LEN, l("1 bar"))]), &[(0, "Four kicks")]),
                    1,
                    0,
                    curve::ready("Four kicks, soft"),
                ),
                2,
                0,
                curve::ready("Four kicks"),
            ),
            3,
            0,
            vec![
                bent(0.0, 0.0, 0.2),
                at(0.15, 1.0),
                at(0.25, 1.0),
                bent(0.25, 0.0, 0.2),
                at(0.4, 1.0),
                at(0.5, 1.0),
                bent(0.5, 0.0, 0.2),
                at(0.61, 1.0),
                at(0.625, 1.0),
                bent(0.625, 0.0, 0.2),
                at(0.74, 1.0),
                at(0.75, 1.0),
                bent(0.75, 0.0, 0.2),
                at(0.86, 1.0),
                bent(0.875, 0.0, 0.2),
                at(0.98, 1.0),
                at(1.0, 1.0),
            ],
        ),
        c(s(hears, "Kick from the side input", &[(START, 3.0), (PLAY, 1.0), (LISTEN_HIGH, 180.0), (SMOOTH, 0.003)]), &[(0, "Classic")]),
        c(
            s(
                hears,
                "Bass makes room",
                &[(START, 3.0), (PLAY, 1.0), (LISTEN_HIGH, 160.0), (COUNT, 1.0), (CUT1, 140.0), (B1_LEN, l("1/8 dot")), (B2_AMOUNT, 0.25)],
            ),
            &[(0, "Tight"), (1, "Rounded")],
        ),
        c(s(hears, "Every stroke of its own", &[(START, 2.0), (PLAY, 1.0), (B1_LEN, l("1/8")), (SENSE, -32.0)]), &[(0, "Hit and hold")]),
        c(s(hears, "Keys play the pump", &[(START, 1.0), (PLAY, 1.0), (B1_LEN, l("1/4")), (TOUCH, 0.5)]), &[(0, "Classic")]),
        s(hears, "Duck by level", &[(FOLLOW, 0.8), (B1_AMOUNT, 0.0), (SENSE, -36.0), (FOLLOW_DOWN, 0.12)]),
        s(
            hears,
            "Compressor on the kick",
            &[(COMP, 1.0), (COMP_FROM, 1.0), (COMP_AT, -30.0), (COMP_RATIO, 6.0), (COMP_DOWN, 0.14), (B1_AMOUNT, 0.0)],
        ),
        c(s(gate, "Trance gate", &[(B1_LEN, l("1 bar"))]), &[(0, "Trance")]),
        c(s(gate, "Rolling gate", &[(B1_LEN, l("1 bar")), (SMOOTH, 0.006)]), &[(0, "Trance, rolling")]),
        c(s(gate, "Sixteenths", &[(B1_LEN, l("1/16"))]), &[(0, "Half")]),
        c(s(gate, "Swinging sixteenths", &[(B1_LEN, l("1/4")), (SWING, 0.6)]), &[(0, "Four")]),
        c(s(gate, "Three against four", &[(B1_LEN, l("1/2"))]), &[(0, "Three")]),
        c(s(gate, "Gallop", &[(B1_LEN, l("1 bar"))]), &[(0, "Gallop")]),
        c(s(gate, "Clave", &[(B1_LEN, l("2 bars"))]), &[(0, "Clave")]),
        c(s(gate, "Closing doors", &[(B1_LEN, l("1 bar"))]), &[(0, "Closing doors")]),
        c(s(gate, "Offbeat chords", &[(B1_LEN, l("1 bar"))]), &[(0, "Offbeat")]),
        c(
            s(gate, "Chopped and thrown", &[(B1_LEN, l("1 bar")), (PAN_ON, 1.0), (PAN_LEN, l("1/2 dot")), (PAN_AMOUNT, 0.85)]),
            &[(0, "Broken"), (pan, "Three three two")],
        ),
        c(s(gate, "Drum machine rolls", &[(B1_LEN, l("1 bar"))]), &[(0, "Roll at the end")]),
        d(
            d(
                c(s(gate, "Keys choose the pattern", &[(SLOT_BY, 1.0), (B1_LEN, l("1 bar"))]), &[(0, "Eight")]),
                1,
                0,
                curve::ready("Trance"),
            ),
            2,
            0,
            curve::ready("Three three two"),
        )
        .array(&table(3, 0), curve::table("Gallop"))
        .array(&table(4, 0), curve::table("Broken"))
        .array(&table(5, 0), curve::table("Roll at the end"))
        .array(&table(6, 0), curve::table("Offbeat"))
        .array(&table(7, 0), curve::table("Closing doors")),
        c(s(wave, "Amp tremolo", &[(B1_LEN, l("1/8")), (B1_AMOUNT, 0.6)]), &[(0, "Sine")]),
        c(s(wave, "Slow tremolo, free", &[(B1_LEN, 0.0), (B1_FREE, 0.42), (B1_AMOUNT, 0.7)]), &[(0, "Sine")]),
        c(s(wave, "Left, right", &[(B1_AMOUNT, 0.0), (PAN_ON, 1.0), (PAN_LEN, l("1/2")), (PAN_AMOUNT, 0.8)]), &[(pan, "Sine")]),
        c(s(wave, "Ping and pong", &[(B1_AMOUNT, 0.0), (PAN_ON, 1.0), (PAN_LEN, l("1/4")), (PAN_AMOUNT, 1.0)]), &[(pan, "Half")]),
        c(
            s(
                wave,
                "Turning speaker",
                &[(B1_LEN, l("1/8 T")), (B1_AMOUNT, 0.4), (PAN_ON, 1.0), (PAN_LEN, l("1/8 T")), (PAN_AMOUNT, 0.6), (PAN_SHIFT, 0.25)],
            ),
            &[(0, "Sine"), (pan, "Sine")],
        ),
        c(
            s(wave, "Wide on the offbeat", &[(B1_AMOUNT, 0.0), (WIDTH_ON, 1.0), (WIDTH_LEN, l("1/4")), (WIDTH_AMOUNT, 1.0)]),
            &[(width, "Second half")],
        ),
        c(
            s(wave, "Nervous", &[(B1_LEN, l("1/32")), (B1_AMOUNT, 0.8), (PAN_ON, 1.0), (PAN_LEN, l("1/8 dot")), (PAN_AMOUNT, 0.7)]),
            &[(0, "Triangle"), (pan, "Dying shake")],
        ),
        c(
            s(sweep, "Wah on every quarter", &[(B1_AMOUNT, 0.0), (FILTER_ON, 1.0), (FILTER_LEN, l("1/4")), (FILTER_RES, 0.5)]),
            &[(filter, "One pluck")],
        ),
        c(
            s(
                sweep,
                "Wobble",
                &[
                    (B1_AMOUNT, 0.0),
                    (FILTER_ON, 1.0),
                    (FILTER_LEN, l("1/8 T")),
                    (FILTER_FROM, 160.0),
                    (FILTER_TO, 6000.0),
                    (FILTER_RES, 0.45),
                ],
            ),
            &[(filter, "Sine")],
        ),
        c(
            s(
                sweep,
                "Pump with a filter",
                &[(B1_AMOUNT, 0.4), (FILTER_ON, 1.0), (FILTER_LEN, l("1/4")), (FILTER_FROM, 260.0), (FILTER_TO, 16_000.0)],
            ),
            &[(0, "Classic"), (filter, "Classic")],
        ),
        c(
            s(
                sweep,
                "Eight bars open up",
                &[
                    (B1_AMOUNT, 0.0),
                    (FILTER_ON, 1.0),
                    (FILTER_LEN, l("8 bars")),
                    (FILTER_FROM, 300.0),
                    (FILTER_TO, 18_000.0),
                    (FILTER_RES, 0.35),
                ],
            ),
            &[(filter, "Slow build")],
        ),
        c(
            s(
                sweep,
                "Low, then high",
                &[
                    (B1_AMOUNT, 0.0),
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 6.0),
                    (FILTER_LEN, l("4 bars")),
                    (FILTER_FROM, 200.0),
                    (FILTER_TO, 2500.0),
                    (FILTER_RES, 0.3),
                ],
            ),
            &[(filter, "Triangle")],
        ),
        c(
            s(
                sweep,
                "Staircase",
                &[
                    (B1_AMOUNT, 0.0),
                    (FILTER_ON, 1.0),
                    (FILTER_LEN, l("1 bar")),
                    (FILTER_KIND, 4.0),
                    (FILTER_FROM, 250.0),
                    (FILTER_TO, 5000.0),
                    (FILTER_RES, 0.4),
                ],
            ),
            &[(filter, "Eight stairs up")],
        ),
        c(s(split, "Only the bass ducks", &[(COUNT, 1.0), (CUT1, 170.0), (B2_AMOUNT, 0.0)]), &[(0, "Tight")]),
        c(
            s(
                split,
                "Three speeds",
                &[
                    (COUNT, 2.0),
                    (CUT1, 200.0),
                    (CUT2, 2400.0),
                    (B1_LEN, l("1/4")),
                    (B2_LEN, l("1/8")),
                    (B3_LEN, l("1/16")),
                    (B2_AMOUNT, 0.7),
                    (B3_AMOUNT, 0.8),
                ],
            ),
            &[(0, "Classic"), (1, "Rounded"), (2, "Half")],
        ),
        c(
            s(
                split,
                "Air tremolo",
                &[(COUNT, 1.0), (CUT1, 2500.0), (B1_AMOUNT, 0.0), (B2_LEN, l("1/16")), (B2_AMOUNT, 0.9), (B2_LEVEL, 2.0)],
            ),
            &[(1, "Sine")],
        ),
        c(
            s(
                split,
                "Six dancers",
                &[
                    (COUNT, 5.0),
                    (B1_LEN, l("1/4")),
                    (B2_LEN, l("1/8 dot")),
                    (B3_LEN, l("1/8")),
                    (B4_LEN, l("1/8 T")),
                    (B5_LEN, l("1/16")),
                    (B6_LEN, l("1/16 T")),
                    (B2_AMOUNT, 0.7),
                    (B3_AMOUNT, 0.7),
                    (B4_AMOUNT, 0.8),
                    (B5_AMOUNT, 0.8),
                    (B6_AMOUNT, 0.9),
                ],
            ),
            &[(0, "Classic"), (1, "Sine"), (2, "One pluck"), (3, "Sine"), (4, "Half"), (5, "One pluck")],
        ),
        c(s(split, "Chords gated, bass held", &[(COUNT, 1.0), (CUT1, 220.0), (B1_AMOUNT, 0.0), (B2_LEN, l("1 bar"))]), &[(1, "Trance")]),
        c(s(long, "Backwards into the beat", &[(B1_LEN, l("1/2"))]), &[(0, "Backwards, once")]),
        c(s(long, "Faster and faster", &[(B1_LEN, l("2 bars"))]), &[(0, "Faster")]),
        c(s(long, "Fade in over four bars", &[(B1_LEN, l("4 bars")), (LAW, 1.0), (SMOOTH, 0.03)]), &[(0, "Early swell")]),
        c(
            s(
                long,
                "Build, then nothing",
                &[
                    (B1_LEN, l("4 bars")),
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 2.0),
                    (FILTER_LEN, l("4 bars")),
                    (FILTER_FROM, 20.0),
                    (FILTER_TO, 1200.0),
                ],
            ),
            &[(0, "Build and drop"), (filter, "Slow build")],
        ),
        c(s(long, "Echo of itself", &[(B1_LEN, l("1 bar"))]), &[(0, "Echoes")]),
        s(long, "Clean sheet", &[]).array(&table(0, 0), curve::table("Open")),
        // For house, techno and beats.
        c(s(pump, "House sidechain, 1/4", &[(B1_AMOUNT, 0.85), (SMOOTH, 0.004)]), &[(0, "Rounded")]),
        d(
            s(pump, "Deep house, soft knees", &[(B1_AMOUNT, 0.7), (SMOOTH, 0.02)]),
            0,
            0,
            vec![bent(0.0, 0.25, 0.4), bent(0.12, 0.1, -0.3), at(0.7, 1.0), at(1.0, 1.0)],
        ),
        d(
            s(pump, "Hard techno, off for half", &[(SMOOTH, 0.002)]),
            0,
            0,
            vec![at(0.0, 0.0), bent(0.42, 0.0, 0.7), at(0.68, 1.0), at(1.0, 1.0)],
        ),
        d(
            s(pump, "Pad hides from the drill 808", &[(B1_LEN, l("1 bar")), (SMOOTH, 0.006)]),
            0,
            0,
            vec![
                bent(0.0, 0.0, 0.3),
                at(0.16, 1.0),
                at(0.375, 1.0),
                bent(0.376, 0.0, 0.3),
                at(0.52, 1.0),
                at(0.6875, 1.0),
                bent(0.688, 0.0, 0.3),
                at(0.84, 1.0),
                at(1.0, 1.0),
            ],
        ),
        d(
            c(
                s(
                    pump,
                    "Melody hides from the trap kick",
                    &[
                        (B1_LEN, l("1 bar")),
                        (B1_AMOUNT, 0.9),
                        (FILTER_ON, 1.0),
                        (FILTER_KIND, 0.0),
                        (FILTER_LEN, l("1 bar")),
                        (FILTER_FROM, 700.0),
                        (FILTER_TO, 9000.0),
                    ],
                ),
                &[(filter, "Four kicks, soft")],
            ),
            0,
            0,
            vec![
                bent(0.0, 0.0, 0.2),
                at(0.12, 1.0),
                at(0.3125, 1.0),
                bent(0.313, 0.15, 0.2),
                at(0.42, 1.0),
                at(0.625, 1.0),
                bent(0.626, 0.0, 0.2),
                at(0.74, 1.0),
                at(1.0, 1.0),
            ],
        ),
        d(
            s(pump, "Two-step, kick on one and three-and", &[(B1_LEN, l("1 bar")), (SWING, 0.58), (SWING_UNIT, 1.0)]),
            0,
            0,
            vec![
                at(0.0, 0.0),
                bent(0.09, 0.0, 0.3),
                at(0.3, 1.0),
                at(0.625, 1.0),
                at(0.626, 0.0),
                bent(0.7, 0.0, 0.3),
                at(0.95, 1.0),
                at(1.0, 1.0),
            ],
        ),
        d(
            s(pump, "Drum and bass, breathing room", &[(B1_LEN, l("1/2")), (B1_AMOUNT, 0.9), (SMOOTH, 0.003)]),
            0,
            0,
            vec![bent(0.0, 0.0, 0.5), at(0.18, 1.0), at(0.5, 1.0), bent(0.501, 0.3, 0.4), at(0.62, 1.0), at(1.0, 1.0)],
        ),
        c(
            s(
                pump,
                "Pump, dull at the bottom",
                &[
                    (B1_AMOUNT, 0.8),
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 0.0),
                    (FILTER_LEN, l("1/4")),
                    (FILTER_FROM, 250.0),
                    (FILTER_TO, 16_000.0),
                ],
            ),
            &[(0, "Rounded"), (filter, "Rounded")],
        ),
        // Triggered by a kick.
        c(
            s(
                hears,
                "808 makes room for the kick",
                &[
                    (START, 2.0),
                    (PLAY, 1.0),
                    (B1_LEN, l("1/8")),
                    (LISTEN_HIGH, 140.0),
                    (WAIT, 0.12),
                    (COUNT, 1.0),
                    (CUT1, 260.0),
                    (B2_AMOUNT, 0.0),
                ],
            ),
            &[(0, "Straight"), (1, "Open")],
        ),
        c(
            s(hears, "Every hit pulls it down slowly", &[(START, 2.0), (PLAY, 1.0), (B1_LEN, l("1/2")), (WAIT, 0.3), (B1_AMOUNT, 0.75)]),
            &[(0, "Late swell")],
        ),
        c(
            s(
                hears,
                "Low and middle duck, top stays (second input)",
                &[
                    (START, 3.0),
                    (PLAY, 1.0),
                    (COUNT, 2.0),
                    (CUT1, 220.0),
                    (CUT2, 3500.0),
                    (B1_LEN, l("1/4")),
                    (B2_LEN, l("1/8")),
                    (B2_AMOUNT, 0.75),
                    (B3_AMOUNT, 0.0),
                ],
            ),
            &[(0, "Deep"), (1, "Classic"), (2, "Open")],
        ),
        // Gates.
        c(s(gate, "Gated synth, sixteenths", &[(B1_LEN, l("1/16")), (B1_AMOUNT, 0.95), (SMOOTH, 0.003)]), &[(0, "Half")]),
        c(s(gate, "Gated synth, three three two", &[(B1_LEN, l("1/2")), (SMOOTH, 0.002)]), &[(0, "Plucked three three two")]),
        c(
            s(
                gate,
                "Trance gate with open sides",
                &[(B1_LEN, l("1 bar")), (WIDTH_ON, 1.0), (WIDTH_LEN, l("1/4")), (WIDTH_AMOUNT, 0.9), (SMOOTH, 0.004)],
            ),
            &[(0, "Trance, rolling"), (width, "Fall")],
        ),
        c(s(gate, "Afro bells", &[(B1_LEN, l("1 bar")), (SMOOTH, 0.004), (B1_AMOUNT, 0.9)]), &[(0, "Clave")]),
        c(s(gate, "Shuffle in the hands", &[(B1_LEN, l("1/2")), (SWING, 0.66), (B1_AMOUNT, 0.85)]), &[(0, "Shuffle")]),
        c(
            c(
                s(
                    gate,
                    "Low end in quarters, top in sixteenths",
                    &[(COUNT, 1.0), (CUT1, 300.0), (B1_LEN, l("1/4")), (B2_LEN, l("1/16")), (SMOOTH, 0.003)],
                ),
                &[(0, "Three quarters")],
            ),
            &[(1, "One pluck")],
        ),
        d(
            s(gate, "Stutter on the last beat", &[(B1_LEN, l("1 bar")), (SMOOTH, 0.002)]),
            0,
            0,
            vec![
                at(0.0, 1.0),
                at(0.75, 1.0),
                at(0.781, 1.0),
                at(0.782, 0.0),
                at(0.812, 0.0),
                at(0.813, 1.0),
                at(0.843, 1.0),
                at(0.844, 0.0),
                at(0.874, 0.0),
                at(0.875, 1.0),
                at(0.905, 1.0),
                at(0.906, 0.0),
                at(0.937, 0.0),
                at(0.938, 1.0),
                at(0.968, 1.0),
                at(0.969, 0.0),
                at(1.0, 0.0),
            ],
        ),
        // Tremolo and place.
        c(s(wave, "Tremolo in dotted eighths", &[(B1_LEN, l("1/8 dot")), (B1_AMOUNT, 0.95), (SMOOTH, 0.01)]), &[(0, "Humps")]),
        c(
            s(
                wave,
                "Four places in the room",
                &[(PAN_ON, 1.0), (PAN_LEN, l("1 bar")), (PAN_AMOUNT, 0.95), (B1_LEN, l("1/4")), (B1_AMOUNT, 0.55), (SMOOTH, 0.008)],
            ),
            &[(0, "One pluck"), (pan, "Four stairs up")],
        ),
        c(
            s(wave, "Sixteenths jump from ear to ear", &[(PAN_ON, 1.0), (PAN_LEN, l("1/8")), (PAN_AMOUNT, 0.9), (SMOOTH, 0.003)]),
            &[(0, "Open"), (pan, "Half")],
        ),
        c(
            s(wave, "Narrow on the kick, wide after it", &[(WIDTH_ON, 1.0), (WIDTH_LEN, l("1/4")), (WIDTH_AMOUNT, 1.0), (B1_AMOUNT, 0.25)]),
            &[(0, "Classic"), (width, "Early swell")],
        ),
        // Filter.
        c(
            s(
                sweep,
                "Filter opens over eight bars",
                &[
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 1.0),
                    (FILTER_LEN, l("8 bars")),
                    (FILTER_FROM, 260.0),
                    (FILTER_TO, 18_000.0),
                    (FILTER_RES, 0.3),
                ],
            ),
            &[(0, "Open"), (filter, "Rise")],
        ),
        c(
            s(
                sweep,
                "Wobble in triplets",
                &[
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 1.0),
                    (FILTER_LEN, l("1/4 T")),
                    (FILTER_FROM, 140.0),
                    (FILTER_TO, 3200.0),
                    (FILTER_RES, 0.5),
                    (B1_LEN, l("1/4 T")),
                    (B1_AMOUNT, 0.2),
                ],
            ),
            &[(0, "Humps"), (filter, "Humps")],
        ),
        c(
            s(
                sweep,
                "Filter jumps in a broken rhythm",
                &[
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 3.0),
                    (FILTER_LEN, l("1 bar")),
                    (FILTER_FROM, 40.0),
                    (FILTER_TO, 2400.0),
                    (FILTER_RES, 0.35),
                    (SMOOTH, 0.006),
                ],
            ),
            &[(0, "Open"), (filter, "Broken")],
        ),
        c(
            s(
                sweep,
                "Hats closed by a quarter pluck",
                &[
                    (FILTER_ON, 1.0),
                    (FILTER_KIND, 0.0),
                    (FILTER_LEN, l("1/4")),
                    (FILTER_FROM, 500.0),
                    (FILTER_TO, 12_000.0),
                    (FILTER_RES, 0.2),
                ],
            ),
            &[(0, "Open"), (filter, "Quick fade")],
        ),
        // In bands.
        c(
            s(
                split,
                "Bass pumps, voice stays",
                &[(COUNT, 2.0), (CUT1, 200.0), (CUT2, 5000.0), (B2_AMOUNT, 0.15), (B3_AMOUNT, 0.6), (B3_LEN, l("1/8"))],
            ),
            &[(0, "Deep"), (1, "Rounded"), (2, "Classic")],
        ),
        c(
            s(split, "Top ticks in triplets", &[(COUNT, 1.0), (CUT1, 2500.0), (B1_AMOUNT, 0.35), (B2_LEN, l("1/8 T")), (B2_AMOUNT, 0.95)]),
            &[(0, "Rounded"), (1, "One pluck")],
        ),
        c(
            s(
                split,
                "Three bands take turns",
                &[
                    (COUNT, 2.0),
                    (CUT1, 250.0),
                    (CUT2, 2500.0),
                    (B1_LEN, l("3 bars")),
                    (B2_LEN, l("3 bars")),
                    (B3_LEN, l("3 bars")),
                    (B2_SHIFT, 0.33),
                    (B3_SHIFT, 0.66),
                    (SMOOTH, 0.02),
                    (B1_AMOUNT, 0.8),
                    (B2_AMOUNT, 0.8),
                    (B3_AMOUNT, 0.8),
                ],
            ),
            &[(0, "Mountain"), (1, "Mountain"), (2, "Mountain")],
        ),
        // Long shapes.
        c(s(long, "Swell into every bar", &[(B1_LEN, l("1 bar")), (SMOOTH, 0.02), (B1_AMOUNT, 0.9)]), &[(0, "Full bar")]),
        c(
            s(long, "Four bars up, one step a beat", &[(B1_LEN, l("4 bars")), (B1_AMOUNT, 0.85), (SMOOTH, 0.01)]),
            &[(0, "Sixteen stairs up")],
        ),
        d(
            s(long, "Silence before the drop", &[(B1_LEN, l("8 bars")), (SMOOTH, 0.004)]),
            0,
            0,
            vec![at(0.0, 1.0), at(0.9687, 1.0), at(0.9688, 0.0), at(1.0, 0.0)],
        ),
    ]
    .into_iter()
    .inspect(|p| debug_assert!(p.values.iter().all(|q| q.0 < super::DEFS.len()), "{}", LANE.len()))
    .collect()
}

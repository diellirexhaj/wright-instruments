//! The built-in sounds of Filterwright.

use super::P::{self, *};
use super::{KINDS, STEPS, TABLES};
use crate::curve::{self, Point};
use crate::time::length;
use wright_core::Preset;

/// Where cables start and end, as in `SOURCES` and `TARGETS`.
const C1: usize = 1;
const C2: usize = 2;
const ST: usize = 3;
const FO: usize = 4;
const RA: usize = 5;
const EN: usize = 6;
const KEY: usize = 7;
const VEL: usize = 8;
const HX: usize = 9;
const HY: usize = 10;
const AF: usize = 1;
const AP: usize = 2;
const AD: usize = 3;
const AL: usize = 4;
const AX: usize = 5;
const BF: usize = 6;
const BP: usize = 7;
const BX: usize = 10;
const BOTH: usize = 11;
const WET: usize = 12;

const fn l(name: &str) -> f32 {
    length(name) as f32
}

fn kind(name: &str) -> f32 {
    KINDS.iter().position(|k| *k == name).unwrap_or(0) as f32
}

/// One sound: filter A, filter B if there is one, everything else, cables.
fn s(bank: &str, name: &str, a: (&str, f32, f32), b: Option<(&str, f32, f32)>, set: &[(P, f32)], cables: &[(usize, usize, f32)]) -> Preset {
    let mut all = vec![(A_KIND, kind(a.0)), (A_CUT, a.1), (A_RES, a.2)];
    if let Some(b) = b {
        all.extend([(B_ON, 1.0), (B_KIND, kind(b.0)), (B_CUT, b.1), (B_RES, b.2)]);
    }
    all.extend_from_slice(set);
    let mut p = Preset::new(bank, name).with(&all);
    let slots = [
        (K1_FROM, K1_TO, K1_AMOUNT),
        (K2_FROM, K2_TO, K2_AMOUNT),
        (K3_FROM, K3_TO, K3_AMOUNT),
        (K4_FROM, K4_TO, K4_AMOUNT),
        (K5_FROM, K5_TO, K5_AMOUNT),
        (K6_FROM, K6_TO, K6_AMOUNT),
    ];
    for (c, k) in cables.iter().zip(slots) {
        p = p.with(&[(k.0, c.0 as f32), (k.1, c.1 as f32), (k.2, c.2)]);
    }
    p
}

fn c(p: Preset, k: usize, points: Vec<Point>) -> Preset {
    p.array(TABLES[k], curve::write(&points))
}

fn r(p: Preset, k: usize, name: &str) -> Preset {
    c(p, k, curve::ready(name))
}

/// Steps from tenths, repeated until all are full.
fn t(p: Preset, steps: &[i32]) -> Preset {
    p.with(&[(ST_COUNT, steps.len() as f32)]).array("steps", (0..STEPS).map(|k| steps[k % steps.len()] as f32 / 10.0).collect())
}

pub fn all() -> Vec<Preset> {
    let sweep = "Sweeps";
    let play = "Follows the playing";
    let step = "Steps";
    let speak = "Voices and combs";
    let room = "Left and right";
    let tone = "Tone";
    let keys = "With keys";
    vec![
        r(
            s(
                sweep,
                "Quarter pluck",
                ("Ladder 24", 420.0, 0.45),
                None,
                &[(A_DRIVE, 0.25), (A_LEVEL, 3.0), (C1_LEN, l("1/4"))],
                &[(C1, AF, 0.42)],
            ),
            0,
            "One pluck",
        ),
        r(
            s(
                sweep,
                "Slow opening, eight bars",
                ("Ladder 24", 900.0, 0.35),
                None,
                &[(C1_LEN, l("8 bars")), (A_LEVEL, 2.0)],
                &[(C1, AF, 0.72)],
            ),
            0,
            "Slow build",
        ),
        r(
            s(
                sweep,
                "Rolling eighths",
                ("Diode 24", 700.0, 0.5),
                None,
                &[(A_DRIVE, 0.3), (A_LEVEL, 11.5), (C1_LEN, l("1 bar"))],
                &[(C1, AF, 0.32), (C1, AP, 0.12)],
            ),
            0,
            "Eight plucks",
        ),
        r(
            r(
                s(
                    sweep,
                    "Sweep within a sweep",
                    ("Ladder 24", 800.0, 0.4),
                    None,
                    &[(C1_LEN, l("1/8")), (C2_LEN, l("4 bars")), (A_LEVEL, 3.0)],
                    &[(C1, AF, 0.18), (C2, AF, 0.36), (C2, AP, 0.15)],
                ),
                0,
                "One pluck",
            ),
            1,
            "Sine",
        ),
        r(
            s(
                sweep,
                "Band on the move",
                ("Clean band", 900.0, 0.3),
                None,
                &[(C1_LEN, l("2 bars")), (A_LEVEL, 16.0), (MIX, 0.85)],
                &[(C1, AF, 0.45)],
            ),
            0,
            "Sine",
        ),
        r(
            s(
                sweep,
                "Two at cross purposes",
                ("Ladder 24", 1200.0, 0.4),
                Some(("Clean high 12", 250.0, 0.35)),
                &[(C1_LEN, l("2 bars")), (A_LEVEL, 3.0)],
                &[(C1, AF, 0.4), (C1, BF, -0.3)],
            ),
            0,
            "Triangle",
        ),
        r(
            s(
                sweep,
                "Riser before the drop",
                ("Clean high 24", 90.0, 0.45),
                None,
                &[(C1_LEN, l("4 bars")), (LOOP, 0.15)],
                &[(C1, AF, 0.5), (C1, AP, 0.2)],
            ),
            0,
            "Rise",
        ),
        r(
            s(sweep, "Stairs", ("Sallen-Key low", 900.0, 0.55), None, &[(C1_LEN, l("1 bar")), (A_LEVEL, 2.0)], &[(C1, AF, 0.42)]),
            0,
            "Eight stairs up",
        ),
        s(
            play,
            "Auto wah",
            ("Clean band", 420.0, 0.38),
            None,
            &[(A_LEVEL, 15.0), (A_DRIVE, 0.15), (F_SENSE, -42.0), (F_UP, 0.008), (F_DOWN, 0.18)],
            &[(FO, AF, 0.55)],
        ),
        s(play, "Wah, but backwards", ("Clean band", 2400.0, 0.4), None, &[(A_LEVEL, 11.0), (F_DOWN, 0.22)], &[(FO, AF, -0.6)]),
        s(
            play,
            "Opens when loud",
            ("Ladder 24", 350.0, 0.3),
            None,
            &[(A_LEVEL, 3.0), (F_SENSE, -36.0), (F_DOWN, 0.3)],
            &[(FO, AF, 0.72), (FO, AD, 0.2)],
        ),
        s(
            play,
            "Every stroke plucks",
            ("Diode 24", 260.0, 0.45),
            None,
            &[(E_BY, 1.0), (E_D, 0.22), (A_LEVEL, 11.0), (SENSE, -30.0)],
            &[(EN, AF, 0.8)],
        ),
        s(
            play,
            "Bass steps aside",
            ("Low shelf", 160.0, 0.5),
            None,
            &[(F_FROM, 1.0), (F_SENSE, -34.0), (F_UP, 0.002), (F_DOWN, 0.14)],
            &[(FO, AP, -0.45)],
        ),
        s(
            play,
            "Shy sibilants",
            ("Bell", 6500.0, 0.0),
            Some(("High shelf", 7000.0, 0.5)),
            &[(F_LOW, 4000.0), (F_SENSE, -44.0), (F_UP, 0.001), (F_DOWN, 0.06)],
            &[(FO, BP, -0.35)],
        ),
        s(
            play,
            "Clucking pedal",
            ("Sallen-Key low", 380.0, 0.7),
            None,
            &[(A_DRIVE, 0.35), (F_UP, 0.003), (F_DOWN, 0.09), (A_LEVEL, -1.0)],
            &[(FO, AF, 0.66)],
        ),
        s(
            play,
            "Kick opens the door",
            ("Ladder 24", 300.0, 0.35),
            None,
            &[(E_BY, 2.0), (E_A, 0.02), (E_D, 0.45), (A_LEVEL, 3.0)],
            &[(EN, AF, 0.85)],
        ),
        t(
            s(
                step,
                "Sixteen little numbers",
                ("Ladder 24", 800.0, 0.55),
                None,
                &[(A_DRIVE, 0.2), (A_LEVEL, 2.0), (ST_GLIDE, 0.12)],
                &[(ST, AF, 0.42)],
            ),
            &[8, -6, 1, -2, 5, -8, 3, -4, 9, -5, 0, 4, -7, 6, -1, 2],
        ),
        t(
            s(
                step,
                "Seven against four",
                ("Narrow band", 900.0, 0.35),
                None,
                &[(A_LEVEL, 14.0), (ST_GLIDE, 0.0), (MIX, 0.8)],
                &[(ST, AF, 0.4)],
            ),
            &[-8, 4, 0, 9, -3, 6, -6],
        ),
        t(
            s(
                step,
                "Sliding squelch",
                ("Diode 24", 520.0, 0.86),
                None,
                &[(A_DRIVE, 0.45), (A_LEVEL, 9.0), (ST_GLIDE, 0.6), (C1_LEN, l("1/16"))],
                &[(ST, AF, 0.32), (C1, AF, 0.14)],
            ),
            &[-6, -6, 8, -2, 3, -8, 6, 9],
        ),
        s(step, "Dice", ("Clean low 24", 1100.0, 0.6), None, &[(R_LEN, l("1/16")), (A_LEVEL, -1.5)], &[(RA, AF, 0.45)]),
        s(step, "Dice, drifting", ("Notch row", 700.0, 0.4), None, &[(R_LEN, l("1/2")), (R_GLIDE, 1.0)], &[(RA, AF, 0.4), (RA, AX, 0.3)]),
        t(
            s(
                step,
                "Shuffled chops",
                ("Ladder 12", 900.0, 0.3),
                None,
                &[(ST_LEN, l("1/16")), (ST_SWING, 0.62), (ST_GLIDE, 0.05), (A_LEVEL, -3.5)],
                &[(ST, AF, 0.55), (ST, AL, 0.35)],
            ),
            &[9, -9, 4, -4, 9, -2, -9, 6],
        ),
        t(
            s(
                step,
                "Falling dominoes",
                ("Hollow comb", 220.0, 0.75),
                None,
                &[(ST_LEN, l("1/8")), (ST_GLIDE, 0.0), (MIX, 0.55)],
                &[(ST, AF, 0.2)],
            ),
            &[10, 7, 5, 2, 0, -2, -5, -7],
        ),
        t(
            s(
                step,
                "Broken elevator",
                ("Sample rate", 5200.0, 0.0),
                Some(("Ladder 24", 6000.0, 0.2)),
                &[(ST_LEN, l("1/16")), (A_LEVEL, 0.0)],
                &[(ST, AF, 0.35)],
            ),
            &[10, 10, 2, 2, -4, -4, 6, -8],
        ),
        r(s(speak, "Yes and no", ("Vowels", 700.0, 0.4), None, &[(C1_LEN, l("1/2")), (A_LEVEL, 8.0)], &[(C1, AF, 0.5)]), 0, "Sine"),
        t(
            s(
                speak,
                "Talking in eighths",
                ("Vowels", 800.0, 0.55),
                None,
                &[(ST_LEN, l("1/8")), (ST_GLIDE, 0.35), (A_DRIVE, 0.3), (A_LEVEL, 9.0)],
                &[(ST, AF, 0.6)],
            ),
            &[-9, 2, 8, -3, 9, 0, -6, 5],
        ),
        s(
            speak,
            "Small creature",
            ("Small vowels", 900.0, 0.6),
            None,
            &[(F_SENSE, -40.0), (A_DRIVE, 0.35), (A_LEVEL, 12.0), (F_DOWN, 0.12)],
            &[(FO, AF, 0.7), (RA, AF, 0.12)],
        ),
        s(speak, "Tuned pipe", ("Comb", 110.0, 0.86), None, &[(A_LEVEL, -3.0), (MIX, 0.5)], &[]),
        r(
            s(
                speak,
                "Pipe that breathes",
                ("Hollow comb", 180.0, 0.7),
                Some(("Clean low 12", 5000.0, 0.1)),
                &[(C1_LEN, l("4 bars")), (MIX, 0.6)],
                &[(C1, AF, 0.16)],
            ),
            0,
            "Sine",
        ),
        r(
            s(speak, "Jet, very slow", ("Notch comb", 500.0, 1.0), None, &[(C1_LEN, l("8 bars")), (LOOP, 0.35)], &[(C1, AF, 0.45)]),
            0,
            "Triangle",
        ),
        r(
            s(speak, "Eight-stage swirl", ("Phaser", 800.0, 0.55), None, &[(C1_LEN, l("2 bars")), (A_SPREAD, 5.0)], &[(C1, AF, 0.35)]),
            0,
            "Sine",
        ),
        r(
            s(speak, "Notches in a row", ("Notch row", 500.0, 0.35), None, &[(A_LEVEL, 2.5), (C1_LEN, l("1 bar"))], &[(C1, AF, 0.28)]),
            0,
            "Triangle",
        ),
        r(
            s(
                room,
                "Left opens, right closes",
                ("Ladder 24", 1000.0, 0.35),
                Some(("Ladder 24", 1000.0, 0.35)),
                &[(ROUTE, 2.0), (C1_LEN, l("1 bar")), (A_LEVEL, 2.0), (B_LEVEL, 2.0)],
                &[(C1, AF, 0.32), (C1, BF, -0.32)],
            ),
            0,
            "Sine",
        ),
        r(
            s(
                room,
                "Two bands trade places",
                ("Clean band", 500.0, 0.25),
                Some(("Clean band", 1800.0, 0.25)),
                &[(ROUTE, 1.0), (C1_LEN, l("1/2")), (A_LEVEL, 9.0), (B_LEVEL, 9.0)],
                &[(C1, AX, 0.8), (C1, BX, -0.8), (C1, AF, 0.15)],
            ),
            0,
            "Sine",
        ),
        s(
            room,
            "Wide air, narrow floor",
            ("Low shelf", 200.0, 0.55),
            Some(("Clean high 12", 260.0, 0.0)),
            &[(ROUTE, 3.0), (B_LEVEL, 2.5)],
            &[],
        ),
        s(room, "Leaning tower", ("Clean low 12", 3500.0, 0.45), None, &[(A_SPREAD, 14.0)], &[]),
        r(
            s(
                room,
                "Highs go for a walk",
                ("Clean low 6", 18_000.0, 0.0),
                Some(("Clean high 12", 900.0, 0.0)),
                &[(ROUTE, 5.0), (SPLIT, 900.0), (C1_LEN, l("1/2"))],
                &[(C1, BX, 0.85)],
            ),
            0,
            "Sine",
        ),
        s(tone, "Warm ceiling", ("Ladder 24", 9000.0, 0.05), None, &[(A_DRIVE, 0.3), (A_LEVEL, 0.0)], &[]),
        s(
            tone,
            "Old telephone",
            ("Clean high 24", 420.0, 0.25),
            Some(("Clean low 24", 2900.0, 0.3)),
            &[(A_DRIVE, 0.45), (B_LEVEL, 4.5)],
            &[],
        ),
        s(tone, "Next room", ("Clean low 24", 480.0, 0.05), Some(("Low shelf", 110.0, 0.35)), &[(A_LEVEL, 3.0)], &[]),
        s(tone, "Tilt to the light", ("Low shelf", 700.0, 0.42), Some(("High shelf", 1400.0, 0.58)), &[], &[]),
        s(tone, "Bit of a robot", ("Sample rate", 3200.0, 0.0), Some(("Clean low 12", 7000.0, 0.0)), &[(MIX, 0.7), (A_DRIVE, 0.2)], &[]),
        s(
            tone,
            "Growl in the loop",
            ("Ladder band", 700.0, 0.4),
            Some(("Sallen-Key low", 2400.0, 0.4)),
            &[(ROUTE, 1.0), (LOOP, -0.45), (A_DRIVE, 0.6), (B_DRIVE, 0.4), (A_LEVEL, 1.0), (B_LEVEL, 0.0)],
            &[],
        ),
        s(
            tone,
            "Only what is between",
            ("Clean low 24", 2600.0, 0.0),
            Some(("Clean low 24", 400.0, 0.0)),
            &[(ROUTE, 4.0), (A_LEVEL, 3.0), (B_LEVEL, 3.0)],
            &[],
        ),
        s(
            tone,
            "Hand on two knobs",
            ("Ladder 24", 1200.0, 0.35),
            Some(("Ladder high", 120.0, 0.2)),
            &[(A_LEVEL, 6.0)],
            &[(HX, AF, 0.8), (HY, AP, 0.6), (HX, BF, 0.4)],
        ),
        s(keys, "Whistles the tune", ("Narrow band", 261.63, 0.8), None, &[(A_LEVEL, 12.0)], &[(KEY, AF, 1.0)]),
        s(keys, "Plays the strings inside", ("Comb", 261.63, 0.95), None, &[(MIX, 0.75), (E_BY, 0.0)], &[(KEY, AF, 1.0)]),
        s(
            keys,
            "Keys open the filter",
            ("Ladder 24", 200.0, 0.4),
            None,
            &[(E_BY, 0.0), (E_A, 0.01), (E_D, 0.5), (E_S, 0.5), (E_R, 0.4), (A_LEVEL, 3.0)],
            &[(EN, AF, 0.7), (KEY, AF, 0.5), (VEL, AP, 0.2)],
        ),
        r(
            s(
                keys,
                "Each key starts the sweep",
                ("Diode 24", 900.0, 0.5),
                None,
                &[(C1_BY, 1.0), (C1_PLAY, 1.0), (C1_LEN, l("1/2")), (A_LEVEL, 9.0)],
                &[(C1, AF, 0.4), (VEL, AD, 0.3)],
            ),
            0,
            "Two plucks",
        ),
        s(
            keys,
            "Hold to filter",
            ("Clean low 24", 500.0, 0.5),
            None,
            &[(E_BY, 0.0), (E_A, 0.02), (E_S, 1.0), (E_R, 0.1), (MIX, 0.0)],
            &[(EN, WET, 1.0), (KEY, BOTH, 1.0)],
        ),
        // Sweeps.
        r(
            s(
                sweep,
                "House filter, sixteen bars",
                ("Ladder 24", 2200.0, 0.5),
                None,
                &[(C1_LEN, l("16 bars")), (A_DRIVE, 0.2), (A_LEVEL, 3.0)],
                &[(C1, AF, 0.7)],
            ),
            0,
            "Rise",
        ),
        r(
            s(
                sweep,
                "Everything rises, four bars",
                ("Clean high 24", 380.0, 0.35),
                None,
                &[(C1_LEN, l("4 bars"))],
                &[(C1, AF, 0.72), (C1, AP, 0.25)],
            ),
            0,
            "Slow build",
        ),
        r(
            s(
                sweep,
                "Closed drums before the drop",
                ("Clean low 24", 3000.0, 0.2),
                Some(("Clean high 12", 130.0, 0.1)),
                &[(C1_LEN, l("8 bars")), (ROUTE, 0.0)],
                &[(C1, AF, -0.52), (C1, BF, 0.5)],
            ),
            0,
            "Slow build",
        ),
        r(
            s(
                sweep,
                "Wobble in dotted eighths",
                ("Diode 24", 520.0, 0.6),
                None,
                &[(C1_LEN, l("1/8 dot")), (A_DRIVE, 0.35), (A_LEVEL, 10.0)],
                &[(C1, AF, 0.52)],
            ),
            0,
            "Humps",
        ),
        r(
            r(
                s(
                    sweep,
                    "Wobble that changes its mind",
                    ("Ladder 24", 480.0, 0.6),
                    None,
                    &[(C1_LEN, l("1 bar")), (C2_LEN, l("1/2")), (A_DRIVE, 0.4), (A_LEVEL, 6.0)],
                    &[(C1, AF, 0.38), (C2, AF, 0.22), (C2, AP, 0.2)],
                ),
                0,
                "Eight sines",
            ),
            1,
            "Two plucks",
        ),
        r(
            s(sweep, "Notches drift past", ("Notch row", 700.0, 0.4), None, &[(C1_LEN, l("4 bars")), (A_SPREAD, 7.0)], &[(C1, AF, 0.45)]),
            0,
            "Sine",
        ),
        r(
            s(
                sweep,
                "Drill melody, half closed",
                ("Sallen-Key low", 1600.0, 0.35),
                None,
                &[(C1_LEN, l("2 bars")), (A_DRIVE, 0.3), (A_LEVEL, 2.0)],
                &[(C1, AF, 0.2)],
            ),
            0,
            "Valley",
        ),
        c(
            s(
                sweep,
                "Filter falls on the last beat",
                ("Ladder 24", 2400.0, 0.45),
                None,
                &[(C1_LEN, l("1 bar")), (A_LEVEL, 2.0)],
                &[(C1, AF, 0.66)],
            ),
            0,
            vec![curve::at(0.0, 1.0), curve::at(0.74, 1.0), curve::bent(0.75, 0.8, -0.3), curve::at(0.97, 0.0), curve::at(1.0, 0.0)],
        ),
        // Follows the playing.
        s(
            play,
            "Funk wah, quick",
            ("Clean band", 520.0, 0.45),
            None,
            &[(A_LEVEL, 15.0), (F_SENSE, -46.0), (F_UP, 0.004), (F_DOWN, 0.09), (MIX, 0.85)],
            &[(FO, AF, 0.6)],
        ),
        s(
            play,
            "808 opens when it hits",
            ("Ladder 24", 150.0, 0.25),
            None,
            &[(A_DRIVE, 0.45), (A_LEVEL, 0.0), (F_SENSE, -40.0), (F_UP, 0.002), (F_DOWN, 0.35)],
            &[(FO, AF, 0.75)],
        ),
        s(
            play,
            "Quiet is dark, loud is bright",
            ("Low-pass gate", 700.0, 0.1),
            None,
            &[(F_SENSE, -46.0), (F_UP, 0.01), (F_DOWN, 0.25), (A_LEVEL, 4.0)],
            &[(FO, AF, 0.7)],
        ),
        s(
            play,
            "Strokes draw a vowel",
            ("Vowels", 900.0, 0.55),
            None,
            &[(E_BY, 1.0), (E_A, 0.01), (E_D, 0.3), (E_S, 0.0), (E_R, 0.1), (A_LEVEL, 9.0), (MIX, 0.8)],
            &[(EN, AF, 0.45), (EN, AX, 0.6)],
        ),
        s(
            play,
            "Loud ones lose their edge",
            ("Clean low 12", 11_000.0, 0.1),
            None,
            &[(F_SENSE, -46.0), (F_UP, 0.002), (F_DOWN, 0.12), (A_LEVEL, 1.5)],
            &[(FO, AF, -0.85)],
        ),
        // Steps.
        t(
            s(
                step,
                "Techno line, sixteenths",
                ("Diode 24", 320.0, 0.68),
                None,
                &[(ST_LEN, l("1/16")), (A_DRIVE, 0.45), (A_LEVEL, 9.5)],
                &[(ST, AF, 0.62)],
            ),
            &[9, 2, 5, 2, 7, 0, 4, 8, 3, 6, 2, 9, 1, 5, 7, 3],
        ),
        t(
            s(
                step,
                "Eight notes on a comb",
                ("Comb", 220.0, 0.72),
                None,
                &[(ST_LEN, l("1/8")), (A_LEVEL, -2.0), (MIX, 0.7)],
                &[(ST, AF, 0.24)],
            ),
            &[0, 5, 8, 3, 10, 5, 2, 7],
        ),
        t(
            s(
                step,
                "Sample rate on a staircase",
                ("Sample rate", 1800.0, 0.0),
                None,
                &[(ST_LEN, l("1/8")), (ST_GLIDE, 0.0), (A_LEVEL, 0.0)],
                &[(ST, AF, 0.6)],
            ),
            &[9, 7, 5, 3, 1, 3, 5, 7],
        ),
        t(
            s(
                step,
                "Garage hats, swinging",
                ("Sallen-Key high", 400.0, 0.4),
                None,
                &[(ST_LEN, l("1/16")), (ST_SWING, 0.64), (ST_GLIDE, 0.1), (A_LEVEL, -1.0)],
                &[(ST, AF, 0.6), (ST, AL, 0.2)],
            ),
            &[0, 3, 1, 8, 0, 4, 2, 6],
        ),
        t(
            s(
                step,
                "Left hand low, right hand high",
                ("Ladder 12", 500.0, 0.5),
                Some(("Clean band", 1500.0, 0.5)),
                &[(ROUTE, 1.0), (A_PAN, -0.7), (B_PAN, 0.7), (B_LEVEL, 9.0), (A_LEVEL, 3.0), (ST_LEN, l("1/16"))],
                &[(ST, AF, 0.45), (ST, BF, -0.4)],
            ),
            &[8, 0, 0, 6, 0, 0, 9, 0, 3, 0, 7, 0, 0, 5, 0, 2],
        ),
        // Voices and combs.
        r(
            s(
                speak,
                "Bass that talks in halves",
                ("Small vowels", 500.0, 0.7),
                None,
                &[(C1_LEN, l("1/2")), (A_LEVEL, 7.0), (A_DRIVE, 0.4)],
                &[(C1, AX, 0.9), (C1, AF, 0.25)],
            ),
            0,
            "Sine",
        ),
        s(
            speak,
            "Growl tuned to a low A",
            ("Comb", 55.0, 0.9),
            Some(("Notch comb", 165.0, 0.8)),
            &[(ROUTE, 0.0), (A_DRIVE, 0.5), (A_LEVEL, -3.0), (B_LEVEL, 0.0), (MIX, 0.8)],
            &[(FO, AP, 0.1)],
        ),
        r(
            s(
                speak,
                "Two combs a fifth apart",
                ("Hollow comb", 220.0, 0.75),
                Some(("Comb", 330.0, 0.7)),
                &[(ROUTE, 1.0), (A_PAN, -0.5), (B_PAN, 0.5), (MIX, 0.6), (C1_LEN, l("2 bars")), (A_LEVEL, -2.0), (B_LEVEL, -4.0)],
                &[(C1, BOTH, 0.05)],
            ),
            0,
            "Triangle",
        ),
        // Left and right.
        r(
            s(
                room,
                "One side opens, one closes",
                ("Ladder 12", 900.0, 0.45),
                Some(("Ladder 12", 900.0, 0.45)),
                &[(ROUTE, 2.0), (C1_LEN, l("2 bars")), (A_LEVEL, 2.0), (B_LEVEL, 2.0)],
                &[(C1, AF, 0.5), (C1, BF, -0.5)],
            ),
            0,
            "Triangle",
        ),
        s(
            room,
            "Middle dark, sides airy",
            ("Clean low 12", 2600.0, 0.15),
            Some(("Clean high 12", 900.0, 0.2)),
            &[(ROUTE, 3.0), (B_LEVEL, 5.0)],
            &[],
        ),
        r(
            s(
                room,
                "Bass in the middle, top on the move",
                ("Clean low 24", 9000.0, 0.0),
                Some(("Phaser", 1200.0, 0.6)),
                &[(ROUTE, 5.0), (SPLIT, 300.0), (B_SPREAD, 12.0), (C1_LEN, l("1 bar"))],
                &[(C1, BF, 0.35), (C1, BP, 0.2)],
            ),
            0,
            "Sine",
        ),
        // Tone, without motion.
        s(
            tone,
            "Phone voice",
            ("Sample rate", 7000.0, 0.1),
            Some(("Clean band", 1500.0, 0.5)),
            &[(ROUTE, 0.0), (A_DRIVE, 0.7), (B_LEVEL, 10.0)],
            &[],
        ),
        s(tone, "Next room, door shut", ("Clean low 24", 380.0, 0.05), None, &[(A_LEVEL, 5.0)], &[]),
        s(
            tone,
            "Lo-fi, eight thousand a second",
            ("Sample rate", 8000.0, 0.2),
            Some(("Ladder 12", 3600.0, 0.1)),
            &[(ROUTE, 0.0), (A_DRIVE, 0.3)],
            &[],
        ),
        s(
            tone,
            "Sub and air, no middle",
            ("Clean low 24", 120.0, 0.2),
            Some(("Clean high 12", 5000.0, 0.1)),
            &[(ROUTE, 1.0), (A_LEVEL, 6.0), (B_LEVEL, 4.0)],
            &[],
        ),
        s(
            tone,
            "808 with a sung edge",
            ("Ladder 24", 240.0, 0.35),
            Some(("Bell", 900.0, 0.4)),
            &[(ROUTE, 0.0), (A_DRIVE, 0.8), (A_LEVEL, -6.0), (B_LEVEL, 2.0)],
            &[],
        ),
        // Played by keys.
        s(
            keys,
            "Whistle on the key",
            ("Narrow band", 440.0, 0.7),
            None,
            &[(A_LEVEL, 18.0), (E_BY, 0.0), (E_A, 0.01), (E_S, 1.0), (E_R, 0.4), (MIX, 0.85)],
            &[(KEY, AF, 1.0)],
        ),
        s(
            keys,
            "Hard keys open wide",
            ("Diode 12", 300.0, 0.4),
            None,
            &[(A_LEVEL, 9.0), (E_BY, 0.0), (E_A, 0.002), (E_D, 0.35), (E_S, 0.25), (E_R, 0.3)],
            &[(EN, AF, 0.35), (VEL, AF, 0.45)],
        ),
    ]
}

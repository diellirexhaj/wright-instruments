//! The built-in sounds of Wheelwright. Drawbars are written as players do: nine digits, 0 to 8.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

pub fn all() -> Vec<Preset> {
    // Upper manual, lower manual and pedals, then everything else.
    let s = |bank: &str, name: &str, upper: &str, lower: &str, pedals: &str, set: &[(P, f32)]| {
        let bars: Vec<(usize, f32)> = [(U1, upper), (L1, lower), (P16, pedals)]
            .iter()
            .flat_map(|(first, text)| text.bytes().enumerate().map(move |(k, c)| (*first as usize + k, (c - b'0') as f32)))
            .collect();
        Preset::new(bank, name).with(&bars).with(set)
    };
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let hall = [(C::REVERB, 1.0), (C::REVERB_MIX, 0.16), (C::REVERB_DECAY, 1.8)];
    let church = [(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_MIX, 0.32), (C::REVERB_DECAY, 4.0)];
    let room = [(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_MIX, 0.2), (C::REVERB_DECAY, 0.7)];
    let third = [(PERC, 1.0), (PERC_THIRD, 1.0), (PERC_FAST, 1.0)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    let (jazz, rock, gospel, soul) = ("Jazz", "Rock", "Gospel", "Soul and ballads");
    let (stage, combo, pads, raw) = ("Theatre and chapel", "Combo organs", "Pads and strange", "Raw");
    let all = vec![
        // ---- jazz ----
        fx(s(jazz, "First three, percussion", "888000000", "008600000", "85", &with(&third, &[(VIB_UP, 1.0)])), &room),
        fx(s(jazz, "First three, fast speaker", "888000000", "838000000", "85", &with(&third, &[(VIB_UP, 1.0), (TURN, 2.0)])), &room),
        fx(s(jazz, "First four", "888800000", "008600000", "85", &[(VIB_UP, 1.0), (DRIVE, 0.28)]), &room),
        fx(s(jazz, "Soft trio", "868000000", "006500000", "64", &with(&third, &[(PERC_SOFT, 1.0), (DRIVE, 0.08)])), &room),
        fx(
            s(
                jazz,
                "Second percussion, slow",
                "808000000",
                "008500000",
                "74",
                &[(PERC, 1.0), (PERC_THIRD, 0.0), (PERC_FAST, 0.0), (VIB_UP, 1.0)],
            ),
            &room,
        ),
        fx(s(jazz, "Whistle on top", "888000008", "008600000", "85", &[(VIB_UP, 1.0), (TURN, 2.0)]), &room),
        fx(s(jazz, "Block chords", "800000568", "008400000", "75", &[(VIB_UP, 1.0), (TURN, 2.0)]), &room),
        s(
            jazz,
            "Walking left hand",
            "888000000",
            "838000000",
            "00",
            &with(&third, &[(PLAY, 1.0), (SPLIT, 55.0), (LOWER_UP, 0.0), (L_LEVEL, 2.0)]),
        ),
        fx(
            s(
                jazz,
                "Two manuals and pedals",
                "888000000",
                "008600000",
                "85",
                &with(&third, &[(PLAY, 1.0), (SPLIT, 60.0), (FEET_BELOW, 41.0), (VIB_UP, 1.0), (P_RING, 0.4)]),
            ),
            &room,
        ),
        fx(s(jazz, "Late set, brake on", "868400000", "007500000", "74", &[(TURN, 0.0), (VIB_UP, 1.0), (VIB, 4.0), (AGE, 0.45)]), &hall),
        // ---- rock ----
        s(rock, "Growling chords", "888600000", "888000000", "87", &[(SPEAKER, 3.0), (DRIVE, 0.72), (TURN, 1.0)]),
        s(rock, "Growling chords, fast", "888600000", "888000000", "87", &[(SPEAKER, 3.0), (DRIVE, 0.72), (TURN, 2.0)]),
        s(rock, "Everything out", "888888888", "888888888", "88", &[(DRIVE, 0.55), (TURN, 2.0)]),
        s(
            rock,
            "Stack of amps",
            "888800000",
            "888600000",
            "88",
            &[(ROTOR, 0.0), (CABINET, 5.0), (DRIVE, 0.7), (DIRT, 1.0), (DIRT_KIND, 1.0), (DIRT_AMOUNT, 0.45)],
        ),
        s(
            rock,
            "Fifths and fuzz",
            "880000000",
            "880000000",
            "80",
            &[(DIRT, 1.0), (DIRT_KIND, 2.0), (DIRT_AMOUNT, 0.5), (DIRT_TONE, 0.4), (TURN, 2.0)],
        ),
        fx(s(rock, "Long intro", "688600000", "806800000", "85", &[(VIB_UP, 1.0), (VIB, 4.0), (DRIVE, 0.3), (TURN, 1.0)]), &hall),
        s(rock, "Solo with third", "888000000", "888000000", "85", &with(&third, &[(DRIVE, 0.6), (TURN, 2.0), (PERC_LEVEL, 0.7)])),
        fx(s(rock, "Wide open spaces", "800000088", "008800000", "84", &[(DRIVE, 0.25), (TURN, 1.0), (VIB_UP, 1.0)]), &hall),
        s(rock, "Knife", "008080008", "008800000", "80", &[(SPEAKER, 2.0), (DRIVE, 0.5), (TREBLE, 5.0), (BASS, -4.0), (CLICK, 0.9)]),
        s(rock, "Octave below", "800800000", "800800000", "88", &[(DRIVE, 0.45), (DIRT, 1.0), (DIRT_KIND, 0.0), (DIRT_AMOUNT, 0.5)]),
        // ---- gospel ----
        fx(s(gospel, "Sunday morning", "888800008", "008800000", "86", &[(VIB_UP, 1.0), (TURN, 2.0), (DRIVE, 0.35)]), &hall),
        fx(
            s(
                gospel,
                "Shout",
                "888888888",
                "888800000",
                "88",
                &[(SPEAKER, 3.0), (VIB_UP, 1.0), (VIB_LOW, 1.0), (TURN, 2.0), (DRIVE, 0.45)],
            ),
            &hall,
        ),
        fx(s(gospel, "Prayer", "800000008", "006400000", "63", &[(VIB_UP, 1.0), (TURN, 1.0), (DRIVE, 0.05)]), &hall),
        fx(s(gospel, "Talking to the choir", "806000008", "006600000", "74", &with(&third, &[(VIB_UP, 1.0), (TURN, 2.0)])), &hall),
        fx(s(gospel, "Squabble", "888000000", "888000000", "86", &with(&third, &[(DRIVE, 0.4), (CLICK, 0.85), (TURN, 2.0)])), &room),
        fx(s(gospel, "Offering", "008850000", "005430000", "52", &[(SPEAKER, 1.0), (VIB_UP, 1.0), (VIB, 3.0), (TURN, 1.0)]), &church),
        fx(
            s(
                gospel,
                "Pads under the sermon",
                "807000006",
                "005500000",
                "62",
                &[(VIB_UP, 1.0), (VIB_LOW, 1.0), (TURN, 0.0), (CLICK, 0.05), (CLICK_OFF, 0.05)],
            ),
            &church,
        ),
        // ---- soul ----
        fx(s(soul, "Green room", "888400000", "888000000", "85", &with(&third, &[(TURN, 1.0), (DRIVE, 0.4), (VIB_UP, 1.0)])), &room),
        fx(s(soul, "Slow dance", "806400000", "006400000", "63", &[(SPEAKER, 1.0), (VIB_UP, 1.0), (TURN, 1.0)]), &hall),
        fx(s(soul, "Wedding", "688600004", "007600000", "74", &[(VIB_UP, 1.0), (VIB, 4.0), (TURN, 1.0), (DRIVE, 0.1)]), &hall),
        fx(s(soul, "Pale song", "688600000", "008800000", "74", &[(SPEAKER, 2.0), (VIB_UP, 1.0), (DRIVE, 0.12), (TURN, 1.0)]), &church),
        s(soul, "Off beat", "888000000", "008000000", "84", &[(CLICK, 0.75), (DRIVE, 0.3), (SPRING, 0.35), (TURN, 0.0)]),
        s(soul, "Island bubble", "008808000", "888000000", "84", &[(SPEAKER, 4.0), (CLICK, 0.6), (SPRING, 0.5), (TURN, 1.0), (DRIVE, 0.2)]),
        fx(
            s(
                soul,
                "Velvet",
                "804000000",
                "004300000",
                "52",
                &[(SPEAKER, 1.0), (VIB_UP, 1.0), (CLICK, 0.1), (DRIVE, 0.03), (TREBLE, -4.0)],
            ),
            &hall,
        ),
        s(
            soul,
            "Wah by foot (mod wheel)",
            "888600000",
            "888000000",
            "84",
            &[(WAH, 1.0), (WAH_KIND, 3.0), (WAH_DEPTH, 0.15), (WAH_PEAK, 0.5), (DRIVE, 0.3)],
        )
        .moved(super::DEFS.len(), 0, 3, WAH_DEPTH, 0.8),
        // ---- theatre and chapel ----
        fx(
            s(
                stage,
                "Theatre flutes",
                "808808008",
                "008808000",
                "85",
                &[(TURN, 2.0), (VIB_UP, 1.0), (VIB, 5.0), (CLICK, 0.05), (HORN_FAST, 6.1)],
            ),
            &hall,
        ),
        fx(
            s(
                stage,
                "Theatre, everything",
                "888888888",
                "888888888",
                "88",
                &[(TURN, 2.0), (VIB_UP, 1.0), (VIB_LOW, 1.0), (CLICK, 0.05), (DRIVE, 0.1)],
            ),
            &hall,
        ),
        fx(
            s(
                stage,
                "Chapel principals",
                "008868646",
                "006746434",
                "86",
                &[(ROTOR, 0.0), (CABINET, 6.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (DRIVE, 0.0)],
            ),
            &church,
        ),
        fx(
            s(
                stage,
                "Chapel flutes",
                "008040000",
                "006030000",
                "63",
                &[(ROTOR, 0.0), (CABINET, 6.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (DRIVE, 0.0)],
            ),
            &church,
        ),
        fx(
            s(
                stage,
                "Quiet reeds",
                "004545440",
                "004434332",
                "42",
                &[(ROTOR, 0.0), (CABINET, 6.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (DRIVE, 0.0)],
            ),
            &church,
        ),
        fx(s(stage, "Ice rink", "080800880", "008060040", "84", &[(TURN, 2.0), (VIB_UP, 1.0), (VIB, 2.0), (TREBLE, 2.0)]), &hall),
        fx(s(stage, "Silent film", "800800800", "006404000", "73", &[(VIB_UP, 1.0), (VIB, 2.0), (TURN, 2.0), (AGE, 0.6)]), &room),
        fx(s(stage, "Fairground", "006868686", "006060606", "80", &[(ROTOR, 0.0), (CABINET, 7.0), (AGE, 0.7), (CLICK, 0.3)]), &room),
        // ---- combos ----
        s(
            combo,
            "Red combo",
            "008080060",
            "008060000",
            "80",
            &[(MODEL, 1.0), (REEDS, 0.45), (TAB, 0.0), (ROTOR, 0.0), (CABINET, 2.0), (VIB_UP, 1.0), (VIB, 1.0), (LEAK, 0.0)],
        ),
        s(
            combo,
            "Red combo, thin and loud",
            "008000088",
            "008800000",
            "80",
            &[(MODEL, 1.0), (REEDS, 0.8), (TAB, 3.0), (ROTOR, 0.0), (CABINET, 3.0), (DRIVE, 0.4), (VIB_UP, 1.0), (VIB, 2.0)],
        ),
        s(
            combo,
            "Grey combo",
            "008800000",
            "008600000",
            "80",
            &[(MODEL, 2.0), (REEDS, 0.7), (TAB, 2.0), (ROTOR, 0.0), (CABINET, 2.0), (SPRING, 0.25)],
        ),
        s(
            combo,
            "Grey combo, garage",
            "888800000",
            "008800000",
            "80",
            &[(MODEL, 2.0), (REEDS, 1.0), (TAB, 1.0), (ROTOR, 0.0), (CABINET, 3.0), (DIRT, 1.0), (DIRT_KIND, 1.0), (DIRT_AMOUNT, 0.4)],
        ),
        s(
            combo,
            "Reedy surf",
            "008000000",
            "008000000",
            "80",
            &[(MODEL, 2.0), (REEDS, 0.9), (TAB, 4.0), (ROTOR, 0.0), (CABINET, 2.0), (SPRING, 0.6), (VIB_UP, 1.0), (VIB, 2.0)],
        ),
        fx(
            s(
                combo,
                "House organ, evening",
                "806600400",
                "005400000",
                "64",
                &[(MODEL, 3.0), (REEDS, 0.25), (TAB, 1.0), (TURN, 2.0), (VIB_UP, 1.0), (DRIVE, 0.0)],
            ),
            &hall,
        ),
        s(
            combo,
            "House organ, trumpet tab",
            "008000000",
            "008000000",
            "80",
            &[(MODEL, 3.0), (REEDS, 1.0), (TAB, 2.0), (TURN, 1.0), (DRIVE, 0.15)],
        ),
        fx(
            s(
                combo,
                "Space age lounge",
                "800080080",
                "006000000",
                "60",
                &[(MODEL, 3.0), (REEDS, 0.35), (TAB, 3.0), (TURN, 2.0), (VIB_UP, 1.0)],
            ),
            &[(C::DELAY, 1.0), (C::DELAY_KIND, 1.0), (C::DELAY_MIX, 0.25), (C::DELAY_TIME, 0.28), (C::DELAY_BACK, 0.4)],
        ),
        // ---- pads ----
        fx(
            s(
                pads,
                "Drifting fifths",
                "880000000",
                "008000000",
                "60",
                &[(CLICK, 0.0), (CLICK_OFF, 0.0), (TURN, 1.0), (VIB_UP, 1.0), (INERTIA, 3.0)],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 9.0), (C::REVERB_MIX, 0.5)],
        ),
        fx(
            s(
                pads,
                "Glass bells",
                "000000888",
                "000000088",
                "00",
                &[(PERC, 1.0), (PERC_EACH, 1.0), (PERC_TIME, 2.0), (CLICK, 0.2), (VIB_UP, 1.0)],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_DECAY, 5.0), (C::REVERB_MIX, 0.45)],
        ),
        fx(
            s(
                pads,
                "Old generator at night",
                "808000000",
                "006000000",
                "70",
                &[(AGE, 1.0), (LEAK, 1.0), (HUM, 0.6), (TURN, 1.0), (MOTOR, 0.4)],
            ),
            &hall,
        ),
        s(
            pads,
            "Slowly coming apart",
            "888080800",
            "008000000",
            "80",
            &[(AGE, 1.0), (LEAK, 1.0), (HUM, 0.4), (DIRT, 1.0), (DIRT_KIND, 3.0), (DIRT_AMOUNT, 0.35), (TURN, 1.0), (INERTIA, 4.0)],
        ),
        fx(
            s(
                pads,
                "Underwater",
                "808800000",
                "008000000",
                "70",
                &[(WAH, 1.0), (WAH_KIND, 2.0), (WAH_SPEED, 0.3), (WAH_DEPTH, 0.6), (VIB_UP, 1.0), (VIB, 5.0)],
            ),
            &[(C::CHORUS, 1.0), (C::REVERB, 1.0), (C::REVERB_DECAY, 4.0), (C::REVERB_MIX, 0.35)],
        ),
        s(
            pads,
            "Mallets from drawbars",
            "000000000",
            "008000000",
            "80",
            &[(PERC, 1.0), (PERC_EACH, 1.0), (PERC_FAST, 0.0), (PERC_THIRD, 0.0), (PERC_LEVEL, 1.0), (CLICK, 0.35), (TURN, 1.0)],
        ),
        // ---- raw ----
        s(raw, "Straight from the wheels", "888000000", "008600000", "85", &[(ROTOR, 0.0), (CABINET, 0.0), (DRIVE, 0.0), (MOTOR, 0.0)]),
        s(
            raw,
            "One wheel",
            "008000000",
            "008000000",
            "80",
            &[
                (ROTOR, 0.0),
                (CABINET, 0.0),
                (DRIVE, 0.0),
                (MOTOR, 0.0),
                (LEAK, 0.0),
                (HUM, 0.0),
                (AGE, 0.0),
                (CLICK, 0.0),
                (CLICK_OFF, 0.0),
            ],
        ),
        s(raw, "Scanner, no speaker", "888000000", "008600000", "85", &[(ROTOR, 0.0), (CABINET, 2.0), (VIB_UP, 1.0), (VIB_LOW, 1.0)]),
        fx(
            s(
                raw,
                "Microphones in the box",
                "888600000",
                "008600000",
                "85",
                &[(MIC_FAR, 0.2), (MIC_ANGLE, 180.0), (TURN, 2.0), (DRIVE, 0.35), (MOTOR, 0.25)],
            ),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.85), (C::COMP_SPEED, 0.95)],
        ),
        fx(
            s(
                raw,
                "Heard from the last row",
                "888600000",
                "008600000",
                "85",
                &[(MIC_FAR, 3.0), (MIC_ANGLE, 40.0), (TURN, 2.0), (DRIVE, 0.35)],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_MIX, 0.45), (C::REVERB_DECAY, 2.2)],
        ),
    ];
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

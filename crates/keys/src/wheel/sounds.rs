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
    let mut all = vec![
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
    all.extend(crate::parts::trimmed(more(), LEVEL as usize, LEVELS));
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

/// Pieces of the effect rack, written short.
type Fx = Vec<(C, f32)>;

fn drive(kind: f32, amount: f32, tone: f32) -> Fx {
    vec![(C::DRIVE, 1.0), (C::DRIVE_KIND, kind), (C::DRIVE_AMOUNT, amount), (C::DRIVE_TONE, tone)]
}

fn tape(amount: f32, tone: f32) -> Fx {
    drive(1.0, amount, tone)
}

fn crush(amount: f32, tone: f32) -> Fx {
    drive(4.0, amount, tone)
}

/// Low, middle and high in dB, where the middle is and where everything below ends.
fn eq(low: f32, mid: f32, at: f32, high: f32, cut: f32) -> Fx {
    vec![(C::EQ, 1.0), (C::EQ_LOW, low), (C::EQ_MID, mid), (C::EQ_FREQ, at), (C::EQ_HIGH, high), (C::EQ_CUT, cut)]
}

fn comp(amount: f32, speed: f32) -> Fx {
    vec![(C::COMP, 1.0), (C::COMP_AMOUNT, amount), (C::COMP_SPEED, speed)]
}

/// 0 room, 1 chamber, 2 hall, 3 plate, 4 church, 5 cave.
fn space(kind: f32, mix: f32, decay: f32, tone: f32) -> Fx {
    vec![(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay), (C::REVERB_TONE, tone)]
}

/// Kind 0 clean, 1 tape, 2 ping-pong, 3 dub. Time 5 quarter, 7 eighth, 8 dotted eighth, 9 eighth triplet, 10 sixteenth.
fn echo(kind: f32, time: f32, back: f32, mix: f32, tone: f32) -> Fx {
    vec![(C::DELAY, 1.0), (C::DELAY_KIND, kind), (C::DELAY_SYNC, time), (C::DELAY_BACK, back), (C::DELAY_MIX, mix), (C::DELAY_TONE, tone)]
}

/// 0 chorus, 1 ensemble, 2 flanger, 3 detune.
fn chorus(kind: f32, rate: f32, depth: f32, mix: f32) -> Fx {
    vec![(C::CHORUS, 1.0), (C::CHORUS_KIND, kind), (C::CHORUS_RATE, rate), (C::CHORUS_DEPTH, depth), (C::CHORUS_MIX, mix)]
}

fn phaser(rate: f32, depth: f32, back: f32, mix: f32) -> Fx {
    vec![(C::PHASER, 1.0), (C::PHASER_RATE, rate), (C::PHASER_DEPTH, depth), (C::PHASER_BACK, back), (C::PHASER_MIX, mix)]
}

/// In time with the song. 0 left and right, 1 loudness, 2 filter.
fn pulse(kind: f32, time: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_SYNC, time), (C::TREM_DEPTH, depth)]
}

/// A slow oscillator that follows the song. Shape 0 sine, 1 triangle, 2 rise, 3 fall, 4 square, 5 random, 6 drift.
fn lfo(time: f32, shape: f32) -> Fx {
    vec![(C::LFO1_SYNC, time), (C::LFO1_SHAPE, shape)]
}

/// Sounds for beats, songs and films of today.
fn more() -> Vec<Preset> {
    let own = super::DEFS.len();
    let s = |bank: &str, name: &str, bars: [&str; 3], set: &[(P, f32)], rack: &[Fx]| {
        let bars: Vec<(usize, f32)> = [U1, L1, P16]
            .iter()
            .zip(bars)
            .flat_map(|(first, text)| text.bytes().enumerate().map(move |(k, c)| (*first as usize + k, (c - b'0') as f32)))
            .collect();
        // On all of these macro 1 drives the amp, macro 2 opens the scream on top and macro 3 adds treble.
        Preset::new(bank, name)
            .with(&bars)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, DRIVE, 0.6)
            .moved(own, 4, 11, U9, 0.9)
            .moved(own, 5, 12, TREBLE, 0.4)
    };
    let third = [(PERC, 1.0), (PERC_THIRD, 1.0), (PERC_FAST, 1.0)];
    let second = [(PERC, 1.0), (PERC_THIRD, 0.0), (PERC_FAST, 1.0)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    let (jazz, rock, gospel, soul) = ("Jazz", "Rock", "Gospel", "Soul and ballads");
    let (house, dub, dark, pads) = ("House and garage", "Reggae and dub", "Trap and lo-fi", "Pads and strange");
    let combo = "Combo organs";
    vec![
        // ---- house and garage ----
        s(
            house,
            "House organ bass",
            ["808000000", "808000000", "80"],
            &with(&second, &[(PERC_LEVEL, 0.9), (PERC_TIME, 0.6), (ROTOR, 0.0), (CABINET, 0.0), (CLICK, 0.9), (AGE, 0.0), (LEAK, 0.0)]),
            &[comp(0.7, 0.8), eq(3.0, 0.0, 900.0, -4.0, 30.0)],
        ),
        s(
            house,
            "Garage organ stab",
            ["806050000", "806000000", "80"],
            &with(&third, &[(PERC_LEVEL, 0.8), (ROTOR, 0.0), (CABINET, 0.0), (CLICK, 0.7), (DRIVE, 0.35)]),
            &[comp(0.7, 0.9), chorus(3.0, 0.5, 0.4, 0.5), space(3.0, 0.2, 1.2, 0.6)],
        ),
        s(
            house,
            "Percussion alone, second",
            ["000000000", "000000000", "00"],
            &with(&second, &[(PERC_LEVEL, 1.0), (PERC_TIME, 1.4), (PERC_EACH, 1.0), (ROTOR, 0.0), (CABINET, 0.0), (CLICK, 1.0)]),
            &[comp(0.8, 0.9), echo(2.0, 8.0, 0.35, 0.25, 0.5)],
        ),
        s(
            house,
            "Percussion alone, third",
            ["000000000", "000000000", "00"],
            &with(
                &third,
                &[(PERC_LEVEL, 1.0), (PERC_TIME, 0.5), (PERC_EACH, 1.0), (ROTOR, 0.0), (CABINET, 6.0), (CLICK, 0.4), (DRIVE, 0.3)],
            ),
            &[comp(0.8, 0.9), space(3.0, 0.3, 1.6, 0.7)],
        ),
        s(
            house,
            "Organ under the kick",
            ["888400000", "888000000", "80"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (DRIVE, 0.3), (CLICK, 0.2)],
            &[pulse(1.0, 5.0, 1.0), chorus(1.0, 0.5, 0.6, 0.6), space(2.0, 0.24, 2.0, 0.5)],
        ),
        s(
            house,
            "Deep organ chord, dub echo",
            ["808800000", "808000000", "80"],
            &with(&second, &[(ROTOR, 0.0), (CABINET, 0.0), (DRIVE, 0.2), (TREBLE, -6.0)]),
            &[phaser(0.16, 0.8, 0.5, 0.6), echo(3.0, 8.0, 0.66, 0.45, 0.3), space(3.0, 0.24, 2.6, 0.3)],
        ),
        s(
            house,
            "Rave organ",
            ["888888888", "888800000", "88"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (DRIVE, 0.6), (CLICK, 0.8), (LEAK, 0.0)],
            &[crush(0.3, 0.85), comp(0.8, 0.8), space(3.0, 0.3, 1.8, 0.7)],
        ),
        s(
            house,
            "Filter over four bars",
            ["888888000", "888000000", "88"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (DRIVE, 0.5)],
            &[pulse(2.0, 1.0, 1.0), drive(0.0, 0.35, 0.8), echo(2.0, 7.0, 0.3, 0.2, 0.5)],
        ),
        // ---- reggae and dub ----
        s(
            dub,
            "Skank, dry and short",
            ["886000004", "888000000", "80"],
            &with(&third, &[(CLICK, 0.8), (SPEAKER, 1.0), (TURN, 0.0), (DRIVE, 0.3), (BASS, -4.0)]),
            &[eq(-6.0, 4.0, 1300.0, -2.0, 180.0), comp(0.6, 0.8)],
        ),
        s(
            dub,
            "Bubble in the dub room",
            ["808000000", "848000000", "80"],
            &[(CLICK, 0.6), (TURN, 1.0), (DRIVE, 0.25), (VIB_UP, 1.0), (VIB, 4.0)],
            &[echo(3.0, 8.0, 0.75, 0.5, 0.25), space(1.0, 0.24, 1.4, 0.4)],
        ),
        s(
            dub,
            "Spring under the organ",
            ["800008000", "808000000", "80"],
            &[(SPRING, 0.8), (TURN, 1.0), (DRIVE, 0.35), (CLICK, 0.7)],
            &[echo(3.0, 5.0, 0.5, 0.3, 0.3)],
        ),
        s(
            dub,
            "Lovers, soft reeds",
            ["607004000", "606000000", "60"],
            &[(MODEL, 1.0), (VIB_UP, 1.0), (VIB, 1.0), (ROTOR, 0.0), (CABINET, 3.0), (TREBLE, -5.0)],
            &[echo(1.0, 8.0, 0.3, 0.2, 0.3)],
        ),
        // ---- gospel ----
        s(
            gospel,
            "Drive home",
            ["888888888", "888800000", "88"],
            &[(TURN, 2.0), (DRIVE, 0.75), (SPEAKER, 0.0), (MIC_FAR, 0.3), (MIC_ANGLE, 180.0), (P_LEVEL, 3.0), (VIB_UP, 1.0)],
            &[space(2.0, 0.2, 2.0, 0.5)],
        ),
        s(
            gospel,
            "Hum along",
            ["834000000", "832000000", "50"],
            &[(TURN, 1.0), (VIB_UP, 1.0), (VIB, 5.0), (CLICK, 0.1), (DRIVE, 0.12), (HORN_SLOW, 0.4)],
            &[space(4.0, 0.34, 3.6, 0.35), eq(2.0, 0.0, 900.0, -4.0, 30.0)],
        ),
        s(
            gospel,
            "Testimony, one octave up",
            ["008888888", "008600000", "85"],
            &[(TURN, 2.0), (VIB_UP, 1.0), (DRIVE, 0.45), (HORN_FAST, 7.6)],
            &[space(2.0, 0.26, 2.4, 0.6)],
        ),
        // ---- jazz ----
        s(
            jazz,
            "Bass pedal and brushes",
            ["838000000", "848000000", "84"],
            &with(&third, &[(PLAY, 1.0), (SPLIT, 55.0), (PERC_SOFT, 1.0), (TURN, 0.0), (DRIVE, 0.12), (P_RING, 1.2), (L_LEVEL, 3.0)]),
            &[space(0.0, 0.18, 0.6, 0.4)],
        ),
        s(
            jazz,
            "Modern trio, bright and quick",
            ["808000088", "828000000", "84"],
            &with(
                &third,
                &[
                    (VIB_UP, 1.0),
                    (VIB, 5.0),
                    (SPEAKER, 1.0),
                    (TURN, 1.0),
                    (DRIVE, 0.2),
                    (CLICK, 1.0),
                    (HORN_SLOW, 1.4),
                    (TREBLE, 4.0),
                    (PERC_LEVEL, 0.8),
                ],
            ),
            &[space(1.0, 0.16, 0.9, 0.7)],
        ),
        s(
            jazz,
            "Smoke and brake",
            ["828000000", "828000000", "74"],
            &with(
                &third,
                &[(TURN, 0.0), (SPEAKER, 1.0), (MIC_FAR, 1.4), (WOOD, 0.9), (DRIVE, 0.18), (VIB_UP, 1.0), (VIB, 3.0), (TREBLE, -4.0)],
            ),
            &[tape(0.3, 0.4), space(0.0, 0.3, 0.8, 0.4)],
        ),
        // ---- rock ----
        s(
            rock,
            "Organ into a guitar stack",
            ["888000000", "888000000", "88"],
            &[(ROTOR, 0.0), (CABINET, 5.0), (DIRT, 1.0), (DIRT_KIND, 1.0), (DIRT_AMOUNT, 0.7), (DRIVE, 0.6), (CLICK, 1.0)],
            &[space(2.0, 0.14, 1.6, 0.5)],
        ),
        s(
            rock,
            "Slow burn, two horns",
            ["888600000", "888600000", "88"],
            &[(SPEAKER, 5.0), (TURN, 1.0), (DRIVE, 0.7), (HORN_SLOW, 1.1), (MIC_ANGLE, 170.0)],
            &[echo(1.0, 5.0, 0.3, 0.16, 0.4)],
        ),
        s(
            rock,
            "Indie, one speaker, one mic",
            ["886400000", "884000000", "80"],
            &[(SPEAKER, 4.0), (TURN, 2.0), (MIC_ANGLE, 0.0), (DRIVE, 0.5), (AGE, 0.8), (LEAK, 0.7), (HUM, 0.3)],
            &[eq(-3.0, 3.0, 900.0, -5.0, 90.0)],
        ),
        // ---- soul ----
        s(
            soul,
            "Slow jam organ",
            ["600000034", "604000000", "60"],
            &[(TURN, 1.0), (VIB_UP, 1.0), (CLICK, 0.05), (DRIVE, 0.1), (HORN_SLOW, 0.6)],
            &[space(3.0, 0.3, 2.8, 0.5), chorus(3.0, 0.5, 0.5, 0.4)],
        ),
        s(
            soul,
            "Memphis corner",
            ["886000000", "808000000", "80"],
            &with(&second, &[(TURN, 0.0), (DRIVE, 0.42), (SPEAKER, 1.0), (CLICK, 0.7), (MIC_FAR, 0.2)]),
            &[comp(0.5, 0.6), space(0.0, 0.2, 0.5, 0.5)],
        ),
        s(
            soul,
            "Touch wah organ",
            ["888400000", "888000000", "80"],
            &[(WAH, 1.0), (WAH_KIND, 0.0), (WAH_DEPTH, 0.8), (WAH_PEAK, 0.7), (ROTOR, 0.0), (CABINET, 2.0), (DRIVE, 0.5), (CLICK, 0.8)],
            &[comp(0.6, 0.8)],
        ),
        // ---- trap and lo-fi ----
        s(
            dark,
            "Dusty church loop",
            ["884000000", "884000000", "80"],
            &[(MODEL, 3.0), (TURN, 1.0), (AGE, 0.9), (HUM, 0.3), (VIB_UP, 1.0)],
            &[eq(-3.0, 4.0, 750.0, -14.0, 130.0), crush(0.45, 0.4), chorus(0.0, 0.5, 0.9, 0.8), comp(0.6, 0.6)],
        ),
        s(
            dark,
            "Dark organ, minor chords",
            ["880000000", "880000000", "80"],
            &[(TURN, 1.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (DRIVE, 0.45), (TREBLE, -8.0), (FEET_BELOW, 48.0)],
            &[tape(0.4, 0.25), space(4.0, 0.42, 5.0, 0.2)],
        ),
        s(
            dark,
            "Drill organ, gated",
            ["808080800", "808000000", "80"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (CLICK, 0.4), (DRIVE, 0.4)],
            &[pulse(1.0, 11.0, 1.0), eq(-5.0, 0.0, 900.0, 2.0, 120.0), space(2.0, 0.32, 2.8, 0.4)],
        ),
        s(
            dark,
            "Tape organ, half awake",
            ["700020000", "700000000", "50"],
            &[(ROTOR, 0.0), (CABINET, 7.0), (AGE, 1.0), (LEAK, 0.8), (HUM, 0.4), (CLICK, 0.3)],
            &[tape(0.6, 0.35), chorus(0.0, 0.7, 1.0, 1.0), echo(1.0, 5.0, 0.4, 0.2, 0.2)],
        ),
        // ---- combo ----
        s(
            combo,
            "Two-tone beat",
            ["888006006", "880000000", "80"],
            &[(MODEL, 1.0), (VIB_UP, 1.0), (VIB, 2.0), (VIB_SPEED, 7.6), (ROTOR, 0.0), (CABINET, 2.0), (DRIVE, 0.5), (BASS, -4.0)],
            &[space(0.0, 0.16, 0.6, 0.7)],
        ),
        s(
            combo,
            "Grey combo on tape echo",
            ["808060040", "808000000", "80"],
            &[(MODEL, 2.0), (REEDS, 0.5), (ROTOR, 0.0), (CABINET, 3.0), (DRIVE, 0.3)],
            &[echo(1.0, 9.0, 0.55, 0.4, 0.4), space(3.0, 0.2, 2.0, 0.5)],
        ),
        s(
            combo,
            "Home organ, strings and flute",
            ["606040000", "606000000", "60"],
            &[(MODEL, 3.0), (TAB, 3.0), (REEDS, 0.8), (VIB_UP, 1.0), (VIB, 1.0), (ROTOR, 0.0), (CABINET, 6.0)],
            &[chorus(1.0, 0.7, 0.8, 0.7), space(1.0, 0.24, 1.6, 0.5)],
        ),
        s(
            combo,
            "Quiz show",
            ["008080808", "008000000", "80"],
            &with(
                &second,
                &[(MODEL, 3.0), (TAB, 4.0), (REEDS, 0.4), (VIB_UP, 1.0), (VIB, 5.0), (VIB_SPEED, 7.8), (ROTOR, 0.0), (CABINET, 7.0)],
            ),
            &[space(1.0, 0.22, 1.2, 0.7)],
        ),
        // ---- pads ----
        s(
            pads,
            "Organ backwards",
            ["886400000", "884000000", "80"],
            &[(TURN, 1.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (DRIVE, 0.3)],
            &[lfo(4.0, 2.0), space(2.0, 0.4, 4.0, 0.5)],
        )
        .moved(own, 0, 1, LEVEL, 0.3),
        s(
            pads,
            "Cathedral of wheels",
            ["888888888", "888888888", "88"],
            &[(TURN, 1.0), (CLICK, 0.0), (DRIVE, 0.15), (MIC_FAR, 2.5), (HORN_SLOW, 0.3)],
            &[space(4.0, 0.62, 9.0, 0.4), chorus(1.0, 0.25, 0.8, 0.6)],
        ),
        s(
            pads,
            "Drawbars that wander",
            ["848484848", "848000000", "80"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (CLICK, 0.0), (VIB_UP, 1.0), (VIB, 5.0)],
            &[lfo(2.0, 6.0), vec![(C::LFO2_SYNC, 3.0), (C::LFO2_SHAPE, 0.0)], phaser(0.1, 0.7, 0.4, 0.5), space(5.0, 0.35, 6.0, 0.5)],
        )
        .moved(own, 0, 1, U6, 0.6)
        .moved(own, 1, 2, U3, -0.6)
        .moved(own, 2, 1, U9, -0.6),
        s(
            pads,
            "Iron lung",
            ["800000000", "800000000", "88"],
            &[
                (TURN, 2.0),
                (DRUM_FAST, 9.0),
                (DIRT, 1.0),
                (DIRT_KIND, 2.0),
                (DIRT_AMOUNT, 0.6),
                (DIRT_TONE, 0.3),
                (HUM, 0.6),
                (MOTOR, 0.4),
                (WOOD, 1.0),
            ],
            &[pulse(2.0, 4.0, 0.9), space(5.0, 0.35, 6.0, 0.2)],
        ),
        s(
            pads,
            "Glass organ, ping-pong",
            ["000080868", "008000000", "00"],
            &[(ROTOR, 0.0), (CABINET, 0.0), (CLICK, 0.0), (CLICK_OFF, 0.0), (LEAK, 0.0), (AGE, 0.0)],
            &[pulse(0.0, 7.0, 0.9), echo(2.0, 8.0, 0.6, 0.45, 0.7), space(3.0, 0.35, 4.0, 0.8)],
        ),
    ]
}

/// Makes the sounds of [`more`] as loud as their neighbours, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("House organ bass", 3.5),
    ("Garage organ stab", 6.5),
    ("Percussion alone, second", 3.5),
    ("Percussion alone, third", 9.5),
    ("Organ under the kick", 3.5),
    ("Deep organ chord, dub echo", 1.0),
    ("Rave organ", 4.5),
    ("Filter over four bars", -2.5),
    ("Skank, dry and short", 5.0),
    ("Bubble in the dub room", -4.0),
    ("Spring under the organ", -1.0),
    ("Lovers, soft reeds", 2.0),
    ("Drive home", 3.5),
    ("Hum along", -2.0),
    ("Testimony, one octave up", -2.5),
    ("Bass pedal and brushes", -3.0),
    ("Modern trio, bright and quick", -2.5),
    ("Smoke and brake", -3.0),
    ("Organ into a guitar stack", 7.5),
    ("Slow burn, two horns", 2.5),
    ("Indie, one speaker, one mic", -2.0),
    ("Slow jam organ", 6.0),
    ("Memphis corner", -0.5),
    ("Touch wah organ", 8.0),
    ("Dark organ, minor chords", -0.5),
    ("Drill organ, gated", 6.0),
    ("Tape organ, half awake", 14.0),
    ("Two-tone beat", 2.5),
    ("Grey combo on tape echo", -1.0),
    ("Home organ, strings and flute", 10.0),
    ("Quiz show", -2.0),
    ("Organ backwards", -10.0),
    ("Cathedral of wheels", -5.5),
    ("Drawbars that wander", -1.0),
    ("Iron lung", 5.0),
];

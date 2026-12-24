//! The built-in sounds of Bendwright.

use super::P::{self, *};
use super::STEPS;
use wright_core::Preset;

fn steps(all: &[f32]) -> Vec<f32> {
    (0..16).map(|k| all[k % all.len()]).collect()
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let (bends, dives, voices, walks, shards, metal, bodies) =
        ("Under the foot", "Dives and climbs", "More voices", "Steps", "Shards", "Metal", "Other bodies");
    const NEVER: (P, f32) = (DRY, -60.0);
    vec![
        s(bends, "Octave up", &[(PEDAL, 1.0)]),
        s(bends, "Two octaves up", &[(TOE, 24.0), (PEDAL, 1.0)]),
        s(bends, "Octave down", &[(TOE, -12.0), (PEDAL, 1.0), (TIGHT, 0.4)]),
        s(bends, "Bass from a guitar", &[(TOE, -12.0), (PEDAL, 1.0), (METHOD, 1.0), (DARK, 0.45), (DRIVE, 0.2)]),
        s(bends, "Down a whole tone, chords", &[(TOE, -2.0), (PEDAL, 1.0), (TIGHT, 0.35)]),
        s(bends, "Down to the floor", &[(TOE, -36.0), (PEDAL, 0.5), (RISE, 0.05), (FALL, 0.05), (DRIVE, 0.3)]),
        s(bends, "Fourth to fifth, squealing", &[(HEEL, 5.0), (TOE, 7.0), (PEDAL, 1.0), (METHOD, 1.0), (DRIVE, 0.55), (ROOM, 0.15)]),
        s(bends, "Pitch wheel, two ways", &[(HAND, 2.0), (HEEL, -12.0), (TOE, 12.0)]),
        s(bends, "Keys bend the chord", &[(HAND, 3.0), (RISE, 0.04), (FALL, 0.04), (TIGHT, 0.4)]),
        s(
            dives,
            "Dive bomb at every pick",
            &[(MOTION, 1.0), (HEEL, 0.0), (TOE, -36.0), (TIME, 1.6), (SHAPE, 0.35), (DRIVE, 0.45), (ROOM, 0.2)],
        ),
        s(
            dives,
            "Falls into the note",
            &[(MOTION, 1.0), (HEEL, 5.0), (TOE, 0.0), (TIME, 0.12), (SHAPE, -0.4), (METHOD, 1.0), (DRIVE, 0.25)],
        ),
        s(dives, "Laser", &[(MOTION, 1.0), (HEEL, 24.0), (TOE, -12.0), (TIME, 0.22), (SHAPE, -0.6), (METHOD, 1.0)]),
        s(dives, "Up, up, up", &[(MOTION, 2.0), (BEAT, 4.0), (HEEL, 0.0), (TOE, 24.0), (SHAPE, 0.4), (TIGHT, 0.7), (ROOM, 0.2)]),
        s(dives, "Seasick", &[(MOTION, 3.0), (BEAT, 2.0), (HEEL, -0.6), (TOE, 0.6), (TIGHT, 0.6)]),
        s(dives, "Siren over the bar", &[(MOTION, 3.0), (BEAT, 3.0), (HEEL, 0.0), (TOE, 12.0), (METHOD, 1.0), (DRIVE, 0.5), (SHAPE, 0.2)]),
        s(voices, "Twelve strings", &[(HARMONY, 2.0), (DIST_1, 12.0), (LEVEL_1, -8.0), (CENTS, 8.0), (SPREAD, 0.7), (TIGHT, 0.75)]),
        s(voices, "Wide and detuned", &[(HARMONY, 1.0), (CENTS, 11.0), (SPREAD, 1.0), (DRY, -5.0), (WET, -2.0)]),
        s(
            voices,
            "Lead in thirds, A minor",
            &[(HARMONY, 3.0), (METHOD, 1.0), (DIST_1, 2.0), (LEVEL_1, -2.0), (SPREAD, 0.5), (DRIVE, 0.4), (ROOM, 0.12)],
        ),
        s(
            voices,
            "Three guitars, A minor",
            &[
                (HARMONY, 3.0),
                (METHOD, 1.0),
                (DIST_1, 2.0),
                (DIST_2, 4.0),
                (LEVEL_1, -3.0),
                (LEVEL_2, -4.0),
                (SPREAD, 0.9),
                (DRIVE, 0.5),
                (ROOM, 0.2),
            ],
        ),
        s(
            voices,
            "Organ under the fingers",
            &[
                (HARMONY, 2.0),
                (DIST_1, 12.0),
                (DIST_2, -12.0),
                (LEVEL_1, -4.0),
                (LEVEL_2, -3.0),
                (SPREAD, 0.3),
                (TIGHT, 0.3),
                (DARK, 0.3),
                (ROOM, 0.25),
            ],
        ),
        s(
            voices,
            "Fifth that stays while I bend",
            &[(HARMONY, 2.0), (DIST_1, 7.0), (LEVEL_1, -3.0), (FOLLOW, 0.0), (TOE, 12.0), (PEDAL, 0.0), (HAND, 1.0), (DRIVE, 0.3)],
        ),
        s(walks, "Minor staircase", &[(MOTION, 4.0), (METHOD, 1.0)]),
        s(walks, "Octave ping-pong", &[(MOTION, 4.0), (PACE, 1.0), (COUNT, 2.0), (TIGHT, 0.8)]).array(STEPS, steps(&[0.0, 12.0])),
        s(walks, "Arcade", &[(MOTION, 4.0), (METHOD, 1.0), (PACE, 5.0), (COUNT, 3.0), (DRIVE, 0.35)])
            .array(STEPS, steps(&[0.0, 7.0, 12.0])),
        s(walks, "Chopped chords, falling", &[(MOTION, 4.0), (PACE, 3.0), (COUNT, 8.0), (CHOP, 0.45), (TIGHT, 0.85), (ROOM, 0.2)])
            .array(STEPS, steps(&[12.0, 12.0, 7.0, 7.0, 5.0, 5.0, 0.0, 0.0])),
        s(walks, "Sliding between three places", &[(MOTION, 4.0), (PACE, 1.0), (COUNT, 6.0), (SLIDE, 0.75), (TIGHT, 0.5)])
            .array(STEPS, steps(&[0.0, 5.0, 3.0, 0.0, -2.0, 7.0])),
        s(shards, "Shards flying up", &[(SHARDS, 0.6), (REPEAT, 0.6), (SPLICE, 0.34)]),
        s(shards, "Backwards rain", &[(SHARDS, 0.7), (SHARD_PITCH, 0.0), (SYNC, 4.0), (REPEAT, 0.35), (ROOM, 0.35), (DARK, 0.2)]),
        s(shards, "Falling cathedral", &[(SHARDS, 0.75), (SHARD_PITCH, -12.0), (SPLICE, 0.8), (REPEAT, 0.7), (ROOM, 0.6), (DARK, 0.3)]),
        s(shards, "Fifths in the ice", &[(SHARDS, 0.6), (SHARD_PITCH, 7.0), (BACK, 0.0), (SYNC, 3.0), (REPEAT, 0.65), (ROOM, 0.3)]),
        s(metal, "Church bell guitar", &[(SLIP, 187.0), (DRY, -14.0), (ROOM, 0.45)]),
        s(metal, "Slow barber pole", &[(SLIP, 0.7), (DRY, 0.0), (WET, 0.0)]),
        s(metal, "Broken radio", &[(RING, 0.85), (RING_HZ, 233.0), (DRIVE, 0.45), (DARK, 0.25)]),
        s(metal, "Bell that knows the note", &[(RING, 0.6), (RING_HZ, 660.0), (TRACK, 1.0), (METHOD, 1.0), (ROOM, 0.2), (WET, 3.0)]),
        s(bodies, "Tiny guitar", &[(PEDAL, 1.0), (TOE, 7.0), (THROAT, 5.0), (KEEP, 0.0)]),
        s(bodies, "Same wood, other strings", &[(PEDAL, 1.0), (TOE, -5.0), (KEEP, 0.9), (TIGHT, 0.35)]),
        s(bodies, "Giant's voice", &[(PEDAL, 1.0), (TOE, -7.0), (KEEP, 0.4), (THROAT, -3.0), (TIGHT, 0.45), (ROOM, 0.15)]),
        s(bodies, "Chord held in the air (switch Hold)", &[(HAND, 1.0), (TOE, 12.0), (TIGHT, 0.2), (ROOM, 0.35), NEVER]),
        s(bodies, "First pedal ever", &[(METHOD, 2.0), (PEDAL, 1.0), (TOE, 12.0), (TIGHT, 0.6), (DARK, 0.25)]),
    ]
}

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
        // Under the foot.
        s(bends, "Half a tone down, whole song", &[(PEDAL, 1.0), (TOE, -1.0), (TIGHT, 0.55), (KEEP, 0.3)]),
        s(bends, "Seven strings, low and loud", &[(PEDAL, 1.0), (TOE, -5.0), (TIGHT, 0.7), (DRIVE, 0.6), (DARK, 0.1)]),
        s(bends, "Slowed sample, three down", &[(PEDAL, 1.0), (TOE, -3.0), (TIGHT, 0.15), (THROAT, -3.0), (DARK, 0.45), (ROOM, 0.2)]),
        s(
            bends,
            "Foot walks the minor scale",
            &[(HAND, 1.0), (STEPPED, 2.0), (HEEL, 0.0), (TOE, 12.0), (METHOD, 1.0), (PEDAL, 0.45), (DRIVE, 0.3)],
        ),
        // Dives and climbs.
        s(
            dives,
            "808 slides down an octave",
            &[(MOTION, 1.0), (HEEL, 0.0), (TOE, -12.0), (TIME, 0.7), (SHAPE, 0.6), (METHOD, 1.0), (DARK, 0.5), (DRIVE, 0.4)],
        ),
        s(
            dives,
            "Drill bass, up and gone",
            &[(MOTION, 1.0), (HEEL, -12.0), (TOE, 0.0), (TIME, 0.28), (SHAPE, 0.3), (METHOD, 1.0), (DARK, 0.6), (DRIVE, 0.55)],
        ),
        s(dives, "Falls for four bars", &[(MOTION, 2.0), (BEAT, 5.0), (HEEL, 0.0), (TOE, -24.0), (TIGHT, 0.35), (ROOM, 0.35), (DARK, 0.2)]),
        s(dives, "Drop at the end of every bar", &[(MOTION, 2.0), (BEAT, 3.0), (HEEL, 0.0), (TOE, -12.0), (SHAPE, 0.95), (TIGHT, 0.8)]),
        s(
            dives,
            "Record hand on each pick",
            &[(MOTION, 1.0), (HEEL, -9.0), (TOE, 0.0), (TIME, 0.16), (SHAPE, 0.2), (METHOD, 1.0), (DARK, 0.3)],
        ),
        s(dives, "Eighths nod up and down", &[(MOTION, 3.0), (BEAT, 0.0), (HEEL, -2.0), (TOE, 2.0), (TIGHT, 0.75), (DARK, 0.15)]),
        // More voices.
        s(
            voices,
            "Thirds and fifths in C minor",
            &[
                (HARMONY, 3.0),
                (KEY, 0.0),
                (SCALE, 2.0),
                (METHOD, 1.0),
                (DIST_1, 2.0),
                (DIST_2, 4.0),
                (LEVEL_1, -3.0),
                (LEVEL_2, -6.0),
                (SPREAD, 1.0),
                (ROOM, 0.3),
            ],
        ),
        s(
            voices,
            "Sixth below, warm",
            &[(HARMONY, 3.0), (KEY, 0.0), (SCALE, 1.0), (METHOD, 1.0), (DIST_1, -5.0), (LEVEL_1, 0.0), (SPREAD, 0.35), (DARK, 0.4)],
        ),
        s(
            voices,
            "Power chord out of one string",
            &[
                (HARMONY, 2.0),
                (METHOD, 1.0),
                (DIST_1, 7.0),
                (DIST_2, -12.0),
                (LEVEL_1, -1.0),
                (LEVEL_2, -1.0),
                (SPREAD, 0.2),
                (DRIVE, 0.75),
                (TIGHT, 0.5),
            ],
        ),
        s(
            voices,
            "Suspended, two hands more",
            &[(HARMONY, 2.0), (DIST_1, 5.0), (DIST_2, 14.0), (LEVEL_1, -5.0), (LEVEL_2, -8.0), (SPREAD, 0.9), (ROOM, 0.45), (TIGHT, 0.3)],
        ),
        s(voices, "Chorus from two tired tapes", &[(HARMONY, 1.0), (CENTS, 38.0), (SPREAD, 1.0), (DARK, 0.35), (DRIVE, 0.2), (DRY, -8.0)]),
        // Steps.
        s(walks, "Trap arpeggio in minor", &[(MOTION, 4.0), (PACE, 3.0), (COUNT, 8.0), (METHOD, 1.0), (CHOP, 0.25), (ROOM, 0.25)])
            .array(STEPS, steps(&[0.0, 12.0, 7.0, 3.0, 0.0, 7.0, 15.0, 12.0])),
        s(
            walks,
            "Drill bass slides between four",
            &[(MOTION, 4.0), (PACE, 1.0), (COUNT, 8.0), (SLIDE, 1.0), (METHOD, 1.0), (DRIVE, 0.5), (DARK, 0.5)],
        )
        .array(STEPS, steps(&[-12.0, -12.0, 0.0, -12.0, -9.0, -12.0, -5.0, -14.0])),
        s(walks, "Triplets climb a ladder", &[(MOTION, 4.0), (PACE, 2.0), (COUNT, 6.0), (METHOD, 1.0), (TIGHT, 0.6)])
            .array(STEPS, steps(&[0.0, 3.0, 7.0, 10.0, 12.0, 7.0])),
        s(walks, "Four chords under one", &[(MOTION, 4.0), (PACE, 0.0), (COUNT, 16.0), (TIGHT, 0.4), (KEEP, 0.4)])
            .array(STEPS, steps(&[0.0, 0.0, 0.0, 0.0, -4.0, -4.0, -4.0, -4.0, 3.0, 3.0, 3.0, 3.0, -2.0, -2.0, -2.0, -2.0])),
        s(walks, "Stuttering octaves", &[(MOTION, 4.0), (PACE, 4.0), (COUNT, 5.0), (CHOP, 0.7), (TIGHT, 0.9), (DRIVE, 0.2)])
            .array(STEPS, steps(&[0.0, -12.0, 0.0, 12.0, -12.0])),
        // Shards.
        s(
            shards,
            "Shimmer a quarter behind",
            &[(SHARDS, 0.65), (SHARD_PITCH, 12.0), (SYNC, 4.0), (REPEAT, 0.75), (BACK, 1.0), (ROOM, 0.55), (DRY, -3.0), (WET, -2.0)],
        ),
        s(
            shards,
            "Glass dust, two octaves",
            &[(SHARDS, 0.7), (SHARD_PITCH, 24.0), (SPLICE, 0.09), (REPEAT, 0.5), (BACK, 0.0), (ROOM, 0.3)],
        ),
        s(shards, "Sixteenths fall apart", &[(SHARDS, 0.9), (SHARD_PITCH, -5.0), (SYNC, 1.0), (REPEAT, 0.8), (BACK, 0.0), (DARK, 0.15)]),
        s(
            shards,
            "Low clouds over the chorus",
            &[(SHARDS, 0.55), (SHARD_PITCH, -24.0), (SPLICE, 1.2), (REPEAT, 0.6), (ROOM, 0.5), (DARK, 0.55), (DRY, -4.0)],
        ),
        // Metal.
        s(metal, "Robot on fifty hertz", &[(RING, 1.0), (RING_HZ, 50.0), (DRIVE, 0.2), (TIGHT, 0.6)]),
        s(metal, "Gong from any string", &[(RING, 0.75), (RING_HZ, 147.0), (SLIP, 63.0), (ROOM, 0.7), (DARK, 0.4), (DRY, -20.0)]),
        s(
            metal,
            "Dial through the short waves",
            &[(MOTION, 3.0), (BEAT, 4.0), (HEEL, -3.0), (TOE, 4.0), (SLIP, -320.0), (DRIVE, 0.3), (DARK, 0.3), (RING, 0.2)],
        ),
        s(metal, "Beating, a finger's width off", &[(SLIP, 6.5), (DRY, -1.0), (WET, -1.0), (ROOM, 0.15)]),
        // Other bodies.
        s(
            bodies,
            "Cello out of a guitar",
            &[(PEDAL, 1.0), (TOE, -12.0), (THROAT, -4.0), (KEEP, 0.7), (DARK, 0.5), (ROOM, 0.35), (METHOD, 1.0)],
        ),
        s(bodies, "Ukulele on the beach", &[(PEDAL, 1.0), (TOE, 9.0), (KEEP, 0.55), (THROAT, 3.0), (TIGHT, 0.8), (ROOM, 0.12)]),
        s(bodies, "Same notes, paper body", &[(THROAT, 9.0), (KEEP, 1.0), (PEDAL, 1.0), (TOE, 0.0), (TIGHT, 0.7), (DRIVE, 0.15)]),
        s(bodies, "Old pedal, one octave under", &[(METHOD, 2.0), (PEDAL, 1.0), (TOE, -12.0), (TIGHT, 0.45), (DRY, -4.0), (DRIVE, 0.35)]),
    ]
}

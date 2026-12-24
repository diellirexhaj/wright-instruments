//! The built-in sounds of Windwright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

/// What brings each sound to the same loudness, measured with `bench-bows levels`.
const LEVELS: &[(&str, f32)] = &[
    ("Concert flute", 4.3),
    ("Flute, warm and low", 4.5),
    ("Bass flute at night", 5.0),
    ("Piccolo", 3.8),
    ("Recorder", 3.8),
    ("Flute, no vibrato", 4.5),
    ("Rock flute", 0.0),
    ("Latin flute", 0.8),
    ("Flutter tongue", 6.5),
    ("Clarinet", -0.8),
    ("Bass clarinet", -5.1),
    ("Oboe", -1.8),
    ("English horn", -1.4),
    ("Bassoon", -3.2),
    ("Contrabassoon", -2.4),
    ("Small clarinet, cheeky", -1.5),
    ("Clarinet in a swing band", -3.2),
    ("Clarinet at a wedding", -3.4),
    ("Short bassoon", -0.3),
    ("Bass clarinet, breath only", 1.3),
    ("Tenor in a small club", 0.3),
    ("Alto saxophone", 0.0),
    ("Soprano saxophone", 0.5),
    ("Baritone saxophone", -2.0),
    ("Whispered tenor", 5.5),
    ("Screaming tenor", -4.3),
    ("Alto, smooth evening", 0.1),
    ("Funky baritone", -3.1),
    ("Slap tongue", 0.7),
    ("Alto with falls", -3.5),
    ("Classical alto", 0.4),
    ("Bamboo flute from the temple", 4.8),
    ("Bansuri", 4.4),
    ("Pan flute", 3.4),
    ("Ocarina", 8.9),
    ("Tin whistle", 3.9),
    ("Bagpipe", 0.0),
    ("Duduk", -2.4),
    ("Bagpipe without drones", 1.6),
    ("Three flutes", 5.4),
    ("Saxophone section", -5.0),
    ("Tenors in unison", -1.9),
    ("Clarinet choir", -3.2),
    ("Double reeds", -4.3),
    ("Recorder consort", 1.0),
    ("Short winds", 2.8),
    ("Only air", 11.5),
    ("Flute into the canyon", 5.9),
    ("Split tones", 1.0),
    ("Overblown", 6.3),
    ("Clarinet as long as a house", -4.5),
    ("Repeated in eighths", 1.1),
    ("Breathing pad", 2.4),
    ("Sliding sirens", 8.9),
];

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let hall = |p: Preset, mix: f32, decay: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    };
    let club = |p: Preset, mix: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_DECAY, 1.4), (C::REVERB_MIX, mix)])
    };
    let flutes = "Flutes";
    let reeds = "Clarinets and double reeds";
    let sax = "Saxophones";
    let world = "From all over the world";
    let group = "Together";
    let odd = "Odd and new";
    vec![
        hall(s(flutes, "Concert flute", &[]), 0.14, 2.2),
        hall(s(flutes, "Flute, warm and low", &[(KIND, 2.0), (DYNAMICS, 0.5), (AIR, 1.2)]), 0.16, 2.4),
        hall(s(flutes, "Bass flute at night", &[(KIND, 20.0), (DYNAMICS, 0.42), (KEYS, 1.3), (DISTANCE, 0.05)]), 0.20, 2.8),
        hall(s(flutes, "Piccolo", &[(KIND, 1.0)]), 0.14, 2.2),
        hall(s(flutes, "Recorder", &[(KIND, 3.0), (VIBRATO, 0.6)]), 0.16, 2.4),
        hall(s(flutes, "Flute, no vibrato", &[(VIBRATO, 0.0), (WILD, 0.6), (AIR, 0.7)]), 0.12, 2.0),
        club(
            s(
                flutes,
                "Rock flute",
                &[(TONGUE, 2.0), (GROWL, 0.55), (GROWL_STEP, 2.0), (AIR, 1.9), (DYNAMICS, 0.75), (KEYS, 1.6), (DISTANCE, 0.0)],
            ),
            0.10,
        ),
        club(
            s(flutes, "Latin flute", &[(TONGUE, 2.0), (DYNAMICS, 0.68), (BRIGHT, 0.25), (SCOOP, 0.15), (ATTACK, 0.7), (DISTANCE, 0.1)]),
            0.13,
        ),
        hall(s(flutes, "Flutter tongue", &[(TONGUE, 6.0), (FLUTTER, 0.8)]), 0.16, 2.2),
        hall(s(reeds, "Clarinet", &[(KIND, 9.0), (VIBRATO, 0.2)]), 0.14, 2.2),
        hall(s(reeds, "Bass clarinet", &[(KIND, 10.0), (VIBRATO, 0.2)]), 0.13, 2.0),
        hall(s(reeds, "Oboe", &[(KIND, 11.0)]), 0.15, 2.3),
        hall(s(reeds, "English horn", &[(KIND, 12.0), (FEELING, 0.75)]), 0.17, 2.6),
        hall(s(reeds, "Bassoon", &[(KIND, 13.0)]), 0.13, 2.0),
        hall(s(reeds, "Contrabassoon", &[(KIND, 21.0), (DYNAMICS, 0.6)]), 0.12, 2.0),
        club(s(reeds, "Small clarinet, cheeky", &[(KIND, 22.0), (DYNAMICS, 0.68), (TONGUE, 2.0), (GLIDE, 0.2), (VIBRATO, 0.4)]), 0.12),
        club(
            s(
                reeds,
                "Clarinet in a swing band",
                &[(KIND, 9.0), (VIBRATO, 1.6), (SCOOP, 0.45), (GLIDE, 0.35), (DYNAMICS, 0.66), (ENDING, 4.0)],
            ),
            0.12,
        ),
        club(
            s(
                reeds,
                "Clarinet at a wedding",
                &[(KIND, 9.0), (VIBRATO, 1.4), (GLIDE, 0.5), (SCOOP, 0.7), (TRILL_RATE, 9.0), (BRIGHT, 0.25), (DYNAMICS, 0.7)],
            ),
            0.10,
        ),
        hall(s(reeds, "Short bassoon", &[(KIND, 13.0), (TONGUE, 3.0), (VOICES_, 0.0)]), 0.10, 1.6),
        hall(
            s(reeds, "Bass clarinet, breath only", &[(KIND, 10.0), (TONGUE, 4.0), (DYNAMICS, 0.25), (AIR, 2.0), (VIBRATO, 0.2)]),
            0.20,
            3.0,
        ),
        club(
            s(sax, "Tenor in a small club", &[(KIND, 16.0), (SCOOP, 0.2), (AIR, 1.4), (DYNAMICS, 0.5), (FEELING, 0.7), (DISTANCE, 0.05)]),
            0.14,
        ),
        club(s(sax, "Alto saxophone", &[(KIND, 15.0)]), 0.12),
        club(s(sax, "Soprano saxophone", &[(KIND, 14.0), (GLIDE, 0.2)]), 0.16),
        club(s(sax, "Baritone saxophone", &[(KIND, 17.0), (DYNAMICS, 0.62)]), 0.10),
        club(
            s(
                sax,
                "Whispered tenor",
                &[(KIND, 16.0), (TONGUE, 4.0), (AIR, 2.6), (DYNAMICS, 0.22), (KEYS, 1.6), (DISTANCE, 0.0), (VIBRATO, 1.3), (ENDING, 4.0)],
            ),
            0.16,
        ),
        club(
            s(
                sax,
                "Screaming tenor",
                &[(KIND, 16.0), (TONGUE, 2.0), (GROWL, 0.65), (DYNAMICS, 0.85), (REED, 0.4), (SCOOP, 0.35), (ENDING, 1.0)],
            ),
            0.10,
        ),
        club(
            s(sax, "Alto, smooth evening", &[(KIND, 15.0), (GLIDE, 0.28), (VIBRATO, 1.35), (VIB_DELAY, 0.45), (SCOOP, 0.2), (BRIGHT, 0.1)]),
            0.22,
        ),
        club(
            s(
                sax,
                "Funky baritone",
                &[(KIND, 17.0), (TONGUE, 3.0), (DYNAMICS, 0.72), (REED, 0.3), (GROWL, 0.15), (VOICES_, 0.0), (DISTANCE, 0.0)],
            ),
            0.07,
        ),
        club(s(sax, "Slap tongue", &[(KIND, 16.0), (TONGUE, 5.0), (VOICES_, 0.0), (KEYS, 1.8), (DISTANCE, 0.0)]), 0.10),
        club(s(sax, "Alto with falls", &[(KIND, 15.0), (ENDING, 1.0), (TONGUE, 2.0), (DYNAMICS, 0.68)]), 0.11),
        hall(s(sax, "Classical alto", &[(KIND, 15.0), (REED, -0.4), (BRIGHT, -0.25), (AIR, 0.5), (VIB_RATE, 0.95)]), 0.17, 2.4),
        hall(
            s(world, "Bamboo flute from the temple", &[(KIND, 6.0), (SCOOP, 0.4), (GLIDE, 0.4), (AIR, 1.2), (FEELING, 0.9), (WILD, 1.4)]),
            0.26,
            3.6,
        ),
        hall(s(world, "Bansuri", &[(KIND, 7.0), (GLIDE, 0.55), (SCOOP, 0.2)]), 0.20, 2.8),
        hall(s(world, "Pan flute", &[(KIND, 5.0), (TONGUE, 2.0), (SCOOP, 0.18)]), 0.22, 3.0),
        hall(s(world, "Ocarina", &[(KIND, 8.0)]), 0.18, 2.4),
        club(s(world, "Tin whistle", &[(KIND, 4.0), (VIBRATO, 0.6), (GLIDE, 0.12)]), 0.14),
        s(world, "Bagpipe", &[(KIND, 18.0), (VIBRATO, 0.0), (DRONES, 0.6), (ROOM, 0.35), (ROOM_SIZE, 0.7), (INHALE, 0.0)]),
        hall(s(world, "Duduk", &[(KIND, 19.0), (GLIDE, 0.4), (SCOOP, 0.25), (FEELING, 0.85)]), 0.24, 3.4),
        s(world, "Bagpipe without drones", &[(KIND, 18.0), (VIBRATO, 0.0), (DRONES, 0.0), (ROOM, 0.3), (INHALE, 0.0)]),
        hall(s(group, "Three flutes", &[(PLAYERS, 3.0), (TUNE, 0.4)]), 0.18, 2.6),
        club(
            s(group, "Saxophone section", &[(KIND, 15.0), (PLAYERS, 4.0), (VOICES_, 0.0), (DYNAMICS, 0.66), (TIMING, 0.25), (WIDE, 0.8)]),
            0.12,
        ),
        club(s(group, "Tenors in unison", &[(KIND, 16.0), (PLAYERS, 3.0), (GROWL, 0.12), (DYNAMICS, 0.7), (SCOOP, 0.15)]), 0.11),
        hall(
            s(group, "Clarinet choir", &[(KIND, 9.0), (PLAYERS, 5.0), (VOICES_, 0.0), (VIBRATO, 0.15), (DYNAMICS, 0.42), (WIDE, 0.9)]),
            0.22,
            3.0,
        ),
        hall(s(group, "Double reeds", &[(KIND, 12.0), (PLAYERS, 3.0), (VOICES_, 0.0), (VIBRATO, 0.6)]), 0.18, 2.6),
        hall(s(group, "Recorder consort", &[(KIND, 3.0), (PLAYERS, 3.0), (VOICES_, 0.0), (VIBRATO, 0.2), (TUNE, 0.5)]), 0.24, 3.4),
        hall(s(group, "Short winds", &[(KIND, 9.0), (PLAYERS, 3.0), (TONGUE, 3.0), (VOICES_, 0.0), (DYNAMICS, 0.65)]), 0.14, 2.0),
        hall(s(odd, "Only air", &[(TONGUE, 8.0), (AIR, 2.0), (KEYS, 2.4)]), 0.24, 3.2),
        fx(
            s(odd, "Flute into the canyon", &[(KIND, 7.0), (GLIDE, 0.4), (FEELING, 0.8)]),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 1.0),
                (C::DELAY_MIX, 0.28),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 6.0),
                (C::REVERB_MIX, 0.30),
            ],
        ),
        hall(s(odd, "Split tones", &[(KIND, 16.0), (OVER, 0.45), (GROWL, 0.3), (GROWL_STEP, 4.0)]), 0.18, 2.4),
        hall(s(odd, "Overblown", &[(OVER, 0.55), (AIR, 1.8), (TONGUE, 2.0)]), 0.20, 2.8),
        hall(s(odd, "Clarinet as long as a house", &[(KIND, 10.0), (SIZE, 1.6), (BORE, 0.6), (GROWL, 0.12)]), 0.18, 3.0),
        hall(s(odd, "Repeated in eighths", &[(TONGUE, 7.0), (REPEAT_BEAT, 10.0), (VOICES_, 0.0), (DYNAMICS, 0.6)]), 0.14, 2.0),
        fx(
            s(
                odd,
                "Breathing pad",
                &[(KIND, 19.0), (PLAYERS, 3.0), (TONGUE, 4.0), (VOICES_, 0.0), (ATTACK, 0.0), (RELEASE, 1.0), (DYNAMICS, 0.35), (AIR, 1.8)],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 7.0),
                (C::REVERB_MIX, 0.45),
                (C::CHORUS, 1.0),
                (C::CHORUS_MIX, 0.3),
            ],
        ),
        hall(s(odd, "Sliding sirens", &[(KIND, 8.0), (GLIDE, 1.0), (VOICES_, 1.0), (VIBRATO, 1.8)]), 0.26, 3.6),
    ]
}

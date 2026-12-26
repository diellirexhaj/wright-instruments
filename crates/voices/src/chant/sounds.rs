//! The built-in sounds of Chantwright.

use super::P::{self, *};
use super::cuts::{LONG, LOUD, PITCH, ROLL, SIZES, STEPS, TABLES, WORD};
use super::{N, speech};
use wright_core::Preset;
use wright_core::common::C;

pub const TEXT: &str = "yeah hey oh woo";

// Names for what the lists of choices mean.
const WORDS: f32 = 1.0;
const SPLIT: f32 = 2.0;
const SAME: f32 = 1.0;
const CHANCE: f32 = 2.0;
const THROUGH: f32 = 1.0;
const JOINED: f32 = 2.0;
const WHISPER: f32 = 1.0;
const SAW: f32 = 2.0;
const HOLLOW: f32 = 3.0;
const FROM_KEY: f32 = 1.0;
const OPENS: f32 = 1.0;
const INTO: f32 = 2.0;
const EIGHTH: f32 = 2.0;
const TRIPLET: f32 = 3.0;
const THIRTYSECOND: f32 = 6.0;
const MAN: f32 = -0.75;
const WOMAN: f32 = 0.75;
/// Place of the wheel in the list of what can move something.
const WHEEL_: usize = 3;

fn sound(bank: &str, name: &str, text: &str, values: &[(P, f32)]) -> Preset {
    let level = LEVELS.iter().find(|l| l.0 == name).map_or(0.0, |l| l.1);
    Preset::new(bank, name)
        .with(&[(LEVEL, level)])
        .with(values)
        // The wheel makes the mouth smaller, up to half an octave.
        .moved(N, 0, WHEEL_, SIZE, 0.25)
        .array("text", speech::letters(text))
        .array("words", speech::read(text))
}

/// Sets the steps of a lane of the cutter; fewer than all are repeated.
fn lane(p: Preset, k: usize, steps: &[f32]) -> Preset {
    p.array(TABLES[k].0, (0..STEPS).map(|i| steps[i % steps.len()]).collect())
}

/// What a shout needs: it is said to its end, whatever the key does.
fn shout(name: &str, text: &str, values: &[(P, f32)]) -> Preset {
    let basic = [(HELD, THROUGH), (EFFORT, 0.75), (GENDER, MAN), (TOUCH, 0.5), (RELEASE, 0.05), (ROOM, 0.16), (HUMAN, 0.8), (FROM, -1.5)];
    let all: Vec<_> =
        basic.into_iter().filter(|b| values.iter().all(|v| v.0 as usize != b.0 as usize)).chain(values.iter().copied()).collect();
    sound("Shouts", name, text, &all)
}

/// Decibels that bring every sound to the same loudness, measured with `levels`.
const LEVELS: &[(&str, f32)] = &[
    ("Summer lead", 8.6),
    ("Two octaves of ah", -2.0),
    ("Glass throat", 11.5),
    ("Cut on the sixteenth", 5.7),
    ("Slides like rubber", 5.9),
    ("Night bus voice", 2.0),
    ("Garage answer", 10.9),
    ("Quick feet, one word", 7.3),
    ("Pitched up and sweet", 3.5),
    ("Pitched down and slow", -0.9),
    ("Reverse, then word", -0.3),
    ("Stutter on oh", 2.3),
    ("Stairs of a voice", 1.9),
    ("Words by chance", 6.2),
    ("Tropical evening", 2.5),
    ("Triplets for the trap", 2.2),
    ("Corrected to the bone", 6.0),
    ("Woman in the next room", 3.8),
    ("One finger, whole chord", -1.6),
    ("Robot lullaby", -0.7),
    ("Left says, right sings", -1.2),
    ("Hey", 9.0),
    ("Hey, whole room", 7.5),
    ("Ho", 5.9),
    ("Uh", 12.3),
    ("Yeah, close", 5.5),
    ("Brr", 8.7),
    ("Skrrt", 4.8),
    ("Huh, from the chest", 11.5),
    ("Woo, up high", 2.7),
    ("Ay, twice", 1.5),
    ("Olé", 3.3),
    ("One, two, a, four", 6.5),
    ("Laugh", 6.4),
    ("Whisper it", 7.1),
    ("Ready, go", 7.7),
    ("Every key a shout", 6.3),
    ("Gang behind the chorus", 0.6),
    ("Congregation says yes", -0.6),
    ("Boys on the corner", 6.9),
    ("Girls in a circle", 2.7),
    ("Pirates", 0.5),
    ("Warriors", 4.4),
    ("Monks, one word", 2.8),
    ("Children after school", 4.2),
    ("Stadium", 10.2),
    ("Stadium, singing oh", 5.0),
    ("Small club", 3.3),
    ("Applause, short", 8.5),
    ("Applause that dies", 3.6),
    ("Football night", 4.1),
    ("Clap on two", 4.7),
    ("Mouth of a machine", 6.2),
    ("Giant calls", 0.8),
    ("Mice at the party", 4.7),
    ("Radio from the moon", 10.2),
    ("Shivering choir", 6.3),
];

#[allow(clippy::too_many_lines)]
pub fn all() -> Vec<Preset> {
    let mut all = Vec::new();
    let mut put = |p: Preset| all.push(p);

    // Chops
    let p = sound(
        "Chops",
        "Summer lead",
        "ya oh eh yeah l. dey oh ah",
        &[
            (GENDER, WOMAN),
            (SIZE, 1.5),
            (EFFORT, 0.22),
            (BREATH, 0.10),
            (TUNED, 0.85),
            (FROM, -2.0),
            (FROM_T, 0.045),
            (DOUBLE, 0.7),
            (RUN, FROM_KEY),
            (GATE, 0.92),
            (VIBRATO, 0.0),
            (BRIGHT, 0.25),
            (ROOM, 0.22),
        ],
    );
    let p = lane(p, LOUD, &[0.95, 0.0, 0.0, 0.8, 0.0, 0.0, 0.9, 0.0, 0.0, 0.85, 0.0, 0.0, 0.9, 0.0, 0.75, 0.6]);
    let p = lane(p, LONG, &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.6, 1.0, 0.6, 0.6]);
    let p = lane(p, SIZES, &[0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0]);
    put(p.fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.20), (C::REVERB, 1.0), (C::REVERB_MIX, 0.16)]));
    put(sound(
        "Chops",
        "Two octaves of ah",
        "ah",
        &[
            (GENDER, WOMAN),
            (FOLLOW, 0.45),
            (EFFORT, 0.1),
            (BREATH, 0.16),
            (DOUBLE, 0.6),
            (FROM, -1.0),
            (RELEASE, 0.18),
            (SPEAK, 0.6),
            (ROOM, 0.3),
            (ROOM_SIZE, 0.5),
            (HOME, 64.0),
        ],
    ));
    put(sound(
        "Chops",
        "Glass throat",
        "uh ih uh eh",
        &[
            (GENDER, 1.0),
            (SIZE, 5.0),
            (SOURCE, HOLLOW),
            (EFFORT, 0.0),
            (BRIGHT, 0.7),
            (TUNED, 1.0),
            (DOUBLE, 0.8),
            (SUSTAIN, 0.35),
            (DECAY, 0.5),
            (RELEASE, 0.35),
            (VIBRATO, 0.0),
            (ROOM, 0.4),
            (ROOM_SIZE, 0.6),
            (HIGH, 0.35),
        ],
    )
    .fx(N, &[(C::CHORUS, 1.0), (C::REVERB, 1.0), (C::REVERB_MIX, 0.24)]));
    let p = sound(
        "Chops",
        "Cut on the sixteenth",
        "ah",
        &[
            (GENDER, WOMAN),
            (RUN, FROM_KEY),
            (CUT, OPENS),
            (GATE, 0.55),
            (EFFORT, 0.25),
            (DOUBLE, 0.6),
            (LOW, 0.3),
            (SPEAK, 0.0),
            (ROOM, 0.2),
        ],
    );
    let p = lane(p, LOUD, &[1.0, 0.0, 0.8, 0.9, 0.0, 0.8, 0.0, 0.9, 1.0, 0.0, 0.8, 0.0, 0.9, 0.7, 0.8, 0.6]);
    put(p.fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.18)]));
    put(sound(
        "Chops",
        "Slides like rubber",
        "o",
        &[
            (HANDS_, JOINED),
            (SLIDE, 0.14),
            (GENDER, 0.5),
            (SIZE, 2.0),
            (TUNED, 0.0),
            (EFFORT, 0.15),
            (FROM, -5.0),
            (FROM_T, 0.12),
            (ENDS, -3.0),
            (ENDS_T, 0.25),
            (RELEASE, 0.25),
            (DOUBLE, 0.35),
            (VIBRATO, 0.35),
            (ROOM, 0.25),
        ],
    )
    .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.16)]));
    put(sound(
        "Chops",
        "Night bus voice",
        "luh na uh mo",
        &[
            (GENDER, 0.35),
            (SIZE, -3.0),
            (SPEED, 0.75),
            (BREATH, 0.45),
            (EFFORT, 0.0),
            (BRIGHT, -0.35),
            (FROM, -1.2),
            (FROM_T, 0.10),
            (ENDS, -1.5),
            (RELEASE, 0.5),
            (DOUBLE, 0.4),
            (ROOM, 0.6),
            (ROOM_SIZE, 0.7),
            (DISTANCE, 0.25),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.32), (C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.14)]));
    let p = sound(
        "Chops",
        "Garage answer",
        "ba du eh yuh",
        &[
            (GENDER, WOMAN),
            (SIZE, 3.0),
            (RUN, FROM_KEY),
            (SWING, 0.32),
            (GATE, 0.6),
            (EFFORT, 0.3),
            (TUNED, 0.6),
            (DOUBLE, 0.3),
            (ROOM, 0.18),
        ],
    );
    let p = lane(p, LOUD, &[0.0, 0.0, 0.9, 0.0, 0.0, 0.8, 0.0, 0.7, 0.0, 0.0, 0.95, 0.0, 0.0, 0.0, 0.8, 0.0]);
    let p = lane(p, PITCH, &[0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0, 0.0]);
    put(p.fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.18)]));
    let p = sound(
        "Chops",
        "Quick feet, one word",
        "wuhrk",
        &[(GENDER, MAN), (EFFORT, 0.5), (LENGTH, 0.08), (RUN, FROM_KEY), (NEXT_, SAME), (GATE, 0.8), (ROOM, 0.08), (COUNT, 16.0)],
    );
    let p = lane(p, LOUD, &[1.0, 0.0, 0.9, 0.0, 0.8, 0.9, 0.0, 0.8, 1.0, 0.0, 0.9, 0.8, 0.9, 0.0, 0.9, 0.9]);
    let p = lane(p, ROLL, &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 3.0]);
    put(lane(p, PITCH, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, -2.0, 0.0, 0.0, 5.0]));
    put(sound(
        "Chops",
        "Pitched up and sweet",
        "yu ne mi hi",
        &[
            (GENDER, 1.0),
            (SIZE, 6.0),
            (SPEED, 1.35),
            (TUNED, 1.0),
            (EFFORT, 0.18),
            (BRIGHT, 0.3),
            (DOUBLE, 0.75),
            (VIBRATO, 0.0),
            (FROM, 0.0),
            (ROOM, 0.15),
            (HOME, 69.0),
        ],
    )
    .fx(N, &[(C::CHORUS, 1.0), (C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.14)]));
    put(sound(
        "Chops",
        "Pitched down and slow",
        "o nah wey",
        &[
            (GENDER, -0.6),
            (SIZE, -5.0),
            (SPEED, 0.6),
            (EFFORT, 0.15),
            (BREATH, 0.2),
            (FROM, -1.0),
            (FROM_T, 0.16),
            (ENDS, -4.0),
            (ENDS_T, 0.5),
            (RELEASE, 0.5),
            (LOW, 0.35),
            (DOUBLE, 0.4),
            (ROOM, 0.35),
            (ROOM_SIZE, 0.6),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.25)]));
    put(sound(
        "Chops",
        "Reverse, then word",
        "stay",
        &[
            (HELD, THROUGH),
            (BACK, 1.0),
            (LENGTH, 0.55),
            (GENDER, WOMAN),
            (BREATH, 0.2),
            (EFFORT, 0.15),
            (ATTACK, 0.18),
            (DOUBLE, 0.6),
            (ROOM, 0.5),
            (ROOM_SIZE, 0.7),
            (RELEASE, 0.03),
        ],
    )
    .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.24), (C::REVERB, 1.0), (C::REVERB_MIX, 0.24)]));
    put(sound(
        "Chops",
        "Stutter on oh",
        "oh",
        &[
            (GENDER, WOMAN),
            (STUTTER, 5.0),
            (TIMES, 6.0),
            (EFFORT, 0.3),
            (DOUBLE, 0.4),
            (SPEED, 1.4),
            (EACH, 0.0),
            (FADE, 0.08),
            (ROOM, 0.2),
        ],
    ));
    put(sound(
        "Chops",
        "Stairs of a voice",
        "ey",
        &[(GENDER, 0.9), (STUTTER, 7.0), (TIMES, 12.0), (EACH, 1.0), (TUNED, 1.0), (SPEED, 2.0), (FADE, 0.0), (SIZE, 2.0), (ROOM, 0.2)],
    )
    .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.18)]));
    let p = sound(
        "Chops",
        "Words by chance",
        "ba da eh yo la uh dey rra ti mo",
        &[
            (NEXT_, CHANCE),
            (RUN, FROM_KEY),
            (RATE, EIGHTH),
            (CUT, INTO),
            (GATE, 0.7),
            (GENDER, 0.6),
            (SIZE, 2.0),
            (DOUBLE, 0.4),
            (EFFORT, 0.25),
            (TUNED, 0.7),
        ],
    );
    put(lane(p, LOUD, &[1.0, 0.8, 0.9, 0.7]).fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.15)]));
    let p = sound(
        "Chops",
        "Tropical evening",
        "yeah eh oh eh",
        &[
            (GENDER, 0.55),
            (SIZE, 4.0),
            (FROM, -3.0),
            (FROM_T, 0.05),
            (RUN, FROM_KEY),
            (GATE, 0.95),
            (RELEASE, 0.25),
            (EFFORT, 0.2),
            (DOUBLE, 0.7),
            (TUNED, 0.9),
            (HIGH, 0.25),
            (ROOM, 0.25),
        ],
    );
    let p = lane(p, LOUD, &[1.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.9, 0.0, 0.8, 0.0, 0.0, 0.0]);
    put(lane(p, PITCH, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.0, 0.0, 0.0, 0.0])
        .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.2), (C::REVERB, 1.0), (C::REVERB_MIX, 0.2)]));
    let p = sound(
        "Chops",
        "Triplets for the trap",
        "ey ah ey uh",
        &[
            (GENDER, MAN),
            (EFFORT, 0.35),
            (TUNED, 1.0),
            (RUN, FROM_KEY),
            (RATE, TRIPLET),
            (COUNT, 12.0),
            (GATE, 0.85),
            (LENGTH, 0.1),
            (DOUBLE, 0.55),
            (BRIGHT, 0.2),
            (ROOM, 0.12),
        ],
    );
    put(lane(p, LOUD, &[1.0, 0.7, 0.8, 0.95, 0.7, 0.8, 1.0, 0.7, 0.8, 0.95, 0.0, 0.8])
        .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.12)]));

    // Leads
    put(sound(
        "Leads",
        "Corrected to the bone",
        "oh yeah ah na",
        &[
            (HANDS_, JOINED),
            (GENDER, -0.2),
            (TUNED, 1.0),
            (HUMAN, 1.4),
            (FROM, -1.6),
            (SLIDE, 0.05),
            (EFFORT, 0.25),
            (DOUBLE, 0.5),
            (VIBRATO, 0.0),
            (RELEASE, 0.15),
            (ROOM, 0.18),
        ],
    )
    .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.2), (C::REVERB, 1.0), (C::REVERB_MIX, 0.18)]));
    put(sound(
        "Leads",
        "Woman in the next room",
        "u ah oh eh",
        &[
            (GENDER, 0.8),
            (HANDS_, JOINED),
            (SLIDE, 0.09),
            (BREATH, 0.28),
            (EFFORT, 0.08),
            (VIBRATO, 0.45),
            (VIB_DELAY, 0.3),
            (RELEASE, 0.4),
            (DISTANCE, 0.3),
            (ROOM, 0.6),
            (ROOM_SIZE, 0.65),
            (SPEAK, 0.6),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.28)]));
    put(sound(
        "Leads",
        "One finger, whole chord",
        "ah oh eh u",
        &[
            (HARMONY, 6.0),
            (GENDER, 0.4),
            (EFFORT, 0.15),
            (TUNED, 0.9),
            (SPREAD, 1.0),
            (RELEASE, 0.25),
            (DOUBLE, 0.3),
            (ROOM, 0.25),
            (ROOM_SIZE, 0.45),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.2)]));
    put(sound(
        "Leads",
        "Robot lullaby",
        "la lu li lo",
        &[
            (SOURCE, SAW),
            (TUNED, 1.0),
            (HARMONY, 2.0),
            (GENDER, 0.0),
            (HUMAN, 0.0),
            (FROM, 0.0),
            (VIBRATO, 0.0),
            (DOUBLE, 0.8),
            (SPREAD, 1.0),
            (ROOM, 0.2),
            (BRIGHT, -0.1),
        ],
    )
    .fx(N, &[(C::CHORUS, 1.0), (C::REVERB, 1.0), (C::REVERB_MIX, 0.18)]));
    put(sound(
        "Leads",
        "Left says, right sings",
        "ah eh ee oh oo la na ma da ya hey yeah woo oy",
        &[(KEYS, SPLIT), (NEXT_, SAME), (GENDER, 0.5), (EFFORT, 0.2), (VIBRATO, 0.3), (DOUBLE, 0.4), (RELEASE, 0.2), (ROOM, 0.3)],
    ));

    // Shouts
    put(shout("Hey", "hey", &[(LENGTH, 0.13), (EFFORT, 0.85), (DOUBLE, 0.25)]));
    put(shout(
        "Hey, whole room",
        "hey",
        &[
            (LENGTH, 0.14),
            (EFFORT, 0.9),
            (PEOPLE, 26.0),
            (MIXED, 0.5),
            (LATE, 0.32),
            (APART, 0.55),
            (ROOM, 0.4),
            (ROOM_SIZE, 0.4),
            (HOME, 57.0),
        ],
    ));
    put(shout("Ho", "ho", &[(LENGTH, 0.15), (EFFORT, 0.8), (PEOPLE, 5.0), (APART, 0.4), (ENDS, -3.0)]));
    put(shout("Uh", "uh", &[(LENGTH, 0.08), (EFFORT, 0.35), (GROWL, 0.15), (ENDS, -5.0), (ENDS_T, 0.1), (ROOM, 0.05)]));
    put(shout(
        "Yeah, close",
        "yeah",
        &[(LENGTH, 0.26), (EFFORT, 0.2), (BREATH, 0.25), (RASP, 0.2), (ENDS, -4.0), (ENDS_T, 0.22), (ROOM, 0.05), (DOUBLE, 0.3)],
    ));
    put(shout("Brr", "brrr", &[(LENGTH, 0.5), (EFFORT, 0.45), (GENDER, -0.4), (FROM, -4.0), (ENDS, 2.0), (SPEAK, 1.6), (ROOM, 0.12)])
        .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.18)]));
    put(shout("Skrrt", "skrrt", &[(LENGTH, 0.34), (EFFORT, 0.6), (GENDER, -0.2), (FROM, 5.0), (FROM_T, 0.2), (SPEAK, 1.5), (SIZE, 1.0)])
        .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.2)]));
    put(shout(
        "Huh, from the chest",
        "huh",
        &[
            (LENGTH, 0.07),
            (EFFORT, 0.7),
            (SIZE, -2.0),
            (GROWL, 0.3),
            (ENDS, -6.0),
            (ENDS_T, 0.12),
            (PEOPLE, 4.0),
            (APART, 0.35),
            (LATE, 0.12),
        ],
    ));
    put(shout(
        "Woo, up high",
        "wooo",
        &[
            (LENGTH, 0.42),
            (GENDER, 0.5),
            (EFFORT, 0.45),
            (FROM, -9.0),
            (FROM_T, 0.24),
            (ENDS, -5.0),
            (ENDS_T, 0.18),
            (HOME, 72.0),
            (ROOM, 0.3),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.2)]));
    put(shout("Ay, twice", "ay", &[(LENGTH, 0.10), (EFFORT, 0.55), (STUTTER, 3.0), (TIMES, 1.0), (EACH, -1.0), (DOUBLE, 0.3)])
        .fx(N, &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.12)]));
    put(shout(
        "Olé",
        "o ley",
        &[(LENGTH, 0.3), (EFFORT, 0.7), (PEOPLE, 14.0), (MIXED, 0.3), (LATE, 0.3), (APART, 0.5), (ROOM, 0.35), (ROOM_SIZE, 0.5)],
    ));
    put(shout(
        "One, two, a, four",
        "wuhn too uh for",
        &[(LENGTH, 0.13), (EFFORT, 0.45), (RASP, 0.15), (DOUBLE, 0.2), (KEYS, 0.0), (AGAIN, 3.0)],
    ));
    put(shout(
        "Laugh",
        "ha",
        &[
            (LENGTH, 0.07),
            (EFFORT, 0.35),
            (GENDER, 0.2),
            (STUTTER, 5.0),
            (TIMES, 5.0),
            (EACH, -0.8),
            (FADE, 0.14),
            (BREATH, 0.35),
            (FROM, 3.0),
            (FROM_T, 0.05),
            (ENDS, -3.0),
            (ENDS_T, 0.06),
        ],
    ));
    put(shout(
        "Whisper it",
        "psst hey yeah go",
        &[(SOURCE, WHISPER), (EFFORT, 0.2), (LENGTH, 0.16), (DOUBLE, 0.9), (SPEAK, 1.4), (ROOM, 0.04), (TOUCH, 0.3)],
    ));
    put(shout("Ready, go", "re dy set go", &[(LENGTH, 0.14), (EFFORT, 0.65), (GENDER, 0.6), (DOUBLE, 0.4)])
        .fx(N, &[(C::DRIVE, 1.0), (C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.14)]));
    put(shout(
        "Every key a shout",
        "hey ho uh yeah go woo ay ha brr skrrt what huh lets oy yo wow dzha no ow oh rra ah pow boom",
        &[(KEYS, WORDS), (LENGTH, 0.15), (EFFORT, 0.7), (DOUBLE, 0.35), (HOME, 55.0)],
    ));

    // Groups
    let group = |name: &str, text: &str, values: &[(P, f32)]| {
        let basic = [
            (PEOPLE, 12.0),
            (UNLIKE, 0.8),
            (LATE, 0.3),
            (APART, 0.35),
            (ROOM, 0.3),
            (HUMAN, 1.0),
            (EFFORT, 0.5),
            (RELEASE, 0.15),
            (VIBRATO, 0.0),
        ];
        let all: Vec<_> =
            basic.into_iter().filter(|b| values.iter().all(|v| v.0 as usize != b.0 as usize)).chain(values.iter().copied()).collect();
        sound("Groups", name, text, &all)
    };
    put(group("Gang behind the chorus", "oh oh oh hey", &[(GENDER, -0.6), (EFFORT, 0.6), (PEOPLE, 10.0), (RASP, 0.1)]));
    put(group(
        "Congregation says yes",
        "yeah ah men",
        &[
            (MIXED, 1.0),
            (PEOPLE, 30.0),
            (EFFORT, 0.3),
            (ONCE, 0.35),
            (ROOM, 0.5),
            (ROOM_SIZE, 0.65),
            (HARMONY, 3.0),
            (FROM, -2.0),
            (FROM_T, 0.14),
        ],
    ));
    put(group(
        "Boys on the corner",
        "hey yo",
        &[(HELD, THROUGH), (GENDER, -0.5), (PEOPLE, 5.0), (EFFORT, 0.7), (LENGTH, 0.18), (ROOM, 0.15), (ENDS, -3.0)],
    ));
    put(group("Girls in a circle", "na na na hey", &[(GENDER, 0.9), (PEOPLE, 7.0), (EFFORT, 0.35), (ROOM, 0.2), (ONCE, 0.4), (SIZE, 1.0)]));
    put(group(
        "Pirates",
        "yo ho ho hey",
        &[
            (GENDER, -1.0),
            (PEOPLE, 11.0),
            (EFFORT, 0.75),
            (RASP, 0.4),
            (GROWL, 0.15),
            (SIZE, -1.5),
            (LATE, 0.4),
            (LOW, 0.4),
            (FROM, -3.0),
            (FROM_T, 0.12),
        ],
    ));
    put(group(
        "Warriors",
        "hah huh hey ho",
        &[
            (HELD, THROUGH),
            (GENDER, -1.0),
            (PEOPLE, 60.0),
            (EFFORT, 1.0),
            (GROWL, 0.35),
            (RASP, 0.3),
            (SIZE, -2.0),
            (LOW, 0.5),
            (LENGTH, 0.16),
            (ROOM, 0.5),
            (ROOM_SIZE, 0.6),
            (LATE, 0.22),
            (ENDS, -4.0),
        ],
    ));
    put(group(
        "Monks, one word",
        "om",
        &[
            (GENDER, -1.0),
            (PEOPLE, 14.0),
            (EFFORT, 0.05),
            (LOW, 1.0),
            (GROWL, 0.25),
            (SIZE, -1.0),
            (LATE, 0.5),
            (FROM, -1.0),
            (FROM_T, 0.4),
            (ATTACK, 0.12),
            (RELEASE, 1.0),
            (ROOM, 0.7),
            (ROOM_SIZE, 0.85),
        ],
    ));
    put(group(
        "Children after school",
        "la la la yay",
        &[(GENDER, 1.0), (SIZE, 4.5), (PEOPLE, 16.0), (EFFORT, 0.45), (APART, 0.5), (LATE, 0.4), (HOME, 67.0)],
    ));

    // Crowds
    let crowd = |name: &str, text: &str, values: &[(P, f32)]| {
        let basic = [
            (PEOPLE, 160.0),
            (MIXED, 0.8),
            (UNLIKE, 1.0),
            (LATE, 0.6),
            (APART, 0.7),
            (EFFORT, 0.8),
            (SPREAD, 1.0),
            (DISTANCE, 0.45),
            (ROOM, 0.55),
            (ROOM_SIZE, 0.75),
            (RELEASE, 0.4),
            (HUMAN, 1.2),
            (VIBRATO, 0.0),
            (ATTACK, 0.02),
        ];
        let all: Vec<_> =
            basic.into_iter().filter(|b| values.iter().all(|v| v.0 as usize != b.0 as usize)).chain(values.iter().copied()).collect();
        sound("Crowds", name, text, &all)
    };
    put(crowd("Stadium", "hey", &[(HELD, THROUGH), (LENGTH, 0.24), (ROAR, 0.3)]).fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.2)]));
    put(crowd("Stadium, singing oh", "oh o o oh", &[(EFFORT, 0.55), (FROM, -2.5), (FROM_T, 0.16), (ROAR, 0.18)])
        .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.22)]));
    put(crowd(
        "Small club",
        "yeah wooo hey",
        &[(PEOPLE, 45.0), (HELD, THROUGH), (LENGTH, 0.35), (DISTANCE, 0.2), (ROOM_SIZE, 0.35), (CLAPS, 0.35), (ROAR, 0.3)],
    ));
    put(crowd("Applause, short", "", &[(CLAPS, 1.0), (ROAR, 0.12), (EFFORT, 0.3), (PEOPLE, 60.0), (DISTANCE, 0.15), (ROOM_SIZE, 0.5)]));
    put(crowd(
        "Applause that dies",
        "wooo yeah",
        &[
            (HELD, THROUGH),
            (LENGTH, 0.6),
            (CLAPS, 0.9),
            (ROAR, 0.45),
            (PEOPLE, 120.0),
            (GENDER, 0.2),
            (FROM, -7.0),
            (FROM_T, 0.3),
            (ENDS, -7.0),
            (ENDS_T, 0.3),
            (LATE, 1.0),
        ],
    ));
    put(crowd("Football night", "o ley o ley", &[(GENDER, -0.7), (MIXED, 0.0), (ROAR, 0.55), (EFFORT, 0.7), (PEOPLE, 200.0), (ONCE, 0.3)])
        .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.18)]));
    put(crowd(
        "Clap on two",
        "hey",
        &[
            (HELD, THROUGH),
            (PEOPLE, 34.0),
            (ONCE, 1.0),
            (LENGTH, 0.12),
            (EFFORT, 0.6),
            (LATE, 0.35),
            (DISTANCE, 0.1),
            (ROOM_SIZE, 0.3),
            (ROOM, 0.35),
        ],
    ));

    // Strange
    let p = sound(
        "Strange",
        "Mouth of a machine",
        "wow yoy wey uh",
        &[
            (SOURCE, SAW),
            (GENDER, -1.0),
            (SIZE, -3.0),
            (HUMAN, 0.0),
            (TUNED, 1.0),
            (VIBRATO, 0.0),
            (FROM, 0.0),
            (HANDS_, JOINED),
            (SLIDE, 0.04),
            (RUN, FROM_KEY),
            (CUT, INTO),
            (RATE, EIGHTH),
            (GATE, 1.0),
            (RASP, 0.3),
            (DOUBLE, 0.4),
            (ROOM, 0.08),
            (BRIGHT, 0.5),
        ],
    );
    let p = lane(p, WORD, &[1.0, 2.0, 3.0, 1.0, 4.0, 1.0, 2.0, 3.0]);
    put(lane(p, ROLL, &[1.0, 1.0, 2.0, 1.0, 1.0, 3.0, 1.0, 2.0]).fx(N, &[(C::DRIVE, 1.0)]));
    put(sound(
        "Strange",
        "Giant calls",
        "ho ah oh",
        &[
            (GENDER, -1.0),
            (SIZE, -10.0),
            (SPEED, 0.45),
            (EFFORT, 0.6),
            (GROWL, 0.6),
            (RASP, 0.3),
            (FROM, -4.0),
            (FROM_T, 0.4),
            (ENDS, -5.0),
            (ENDS_T, 0.8),
            (RELEASE, 1.2),
            (ROOM, 0.7),
            (ROOM_SIZE, 1.0),
            (LOW, 0.6),
            (DISTANCE, 0.3),
        ],
    )
    .fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.25)]));
    let p = sound(
        "Strange",
        "Mice at the party",
        "di di wee ya bi du",
        &[
            (GENDER, 1.0),
            (SIZE, 11.0),
            (SPEED, 2.2),
            (PEOPLE, 6.0),
            (LATE, 0.25),
            (EFFORT, 0.5),
            (RUN, FROM_KEY),
            (GATE, 0.8),
            (HOME, 76.0),
            (HIGH, 0.6),
            (ROOM, 0.2),
        ],
    );
    put(lane(p, LOUD, &[1.0, 0.8, 0.0, 0.9, 0.7, 0.0, 0.9, 0.8]));
    put(sound(
        "Strange",
        "Radio from the moon",
        "wuhn too three o ver",
        &[(HELD, THROUGH), (GENDER, -0.3), (EFFORT, 0.45), (LENGTH, 0.14), (ROOM, 0.0), (BRIGHT, 0.3), (TOUCH, 0.2)],
    )
    .fx(
        N,
        &[
            (C::EQ, 1.0),
            (C::EQ_CUT, 520.0),
            (C::EQ_HIGH, -14.0),
            (C::EQ_MID, 6.0),
            (C::EQ_FREQ, 1800.0),
            (C::DRIVE, 1.0),
            (C::DRIVE_AMOUNT, 0.45),
        ],
    ));
    let p = sound(
        "Strange",
        "Shivering choir",
        "ah oh u",
        &[
            (PEOPLE, 16.0),
            (MIXED, 1.0),
            (EFFORT, 0.05),
            (BREATH, 0.3),
            (RUN, FROM_KEY),
            (CUT, OPENS),
            (RATE, THIRTYSECOND),
            (GATE, 0.6),
            (EDGES, 0.012),
            (HARMONY, 4.0),
            (ATTACK, 0.3),
            (RELEASE, 0.8),
            (ROOM, 0.6),
            (ROOM_SIZE, 0.8),
            (HANDS_, 0.0),
        ],
    );
    put(lane(p, LOUD, &[1.0, 0.7, 0.85, 0.6]).fx(N, &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.3)]));
    all
}

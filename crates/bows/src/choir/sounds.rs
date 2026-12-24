//! The built-in sounds of Choirwright.

use super::P::{self, *};
use super::speech;
use wright_core::Preset;
use wright_core::common::C;

/// What the choir sings before anybody types something else.
pub const TEXT: &str = "a-ve ma-ri-a";

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if !p.arrays.contains_key("text") {
            say(p, TEXT);
        }
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

fn say(p: &mut Preset, text: &str) {
    p.arrays.insert("text".into(), speech::letters(text));
    p.arrays.insert("words".into(), speech::read(text));
}

/// What brings each sound to the same loudness, measured with `bench-bows levels`.
const LEVELS: &[(&str, f32)] = &[
    ("Mixed choir, ah", 5.0),
    ("Mixed choir, ooh", 8.1),
    ("Sixty in the cathedral", 5.5),
    ("Chamber choir, close", 3.2),
    ("Women, ah", 7.5),
    ("Women, ooh", 5.8),
    ("Men, oh", 5.1),
    ("Boys and men", 6.9),
    ("Children", 9.7),
    ("Deep basses", 3.8),
    ("Vowels under the finger", 4.5),
    ("Soft and far away", 12.0),
    ("Everything they have", 2.2),
    ("Ave Maria", 12.0),
    ("Kyrie", 12.0),
    ("Sanctus", 4.3),
    ("Gloria, loud", 5.4),
    ("Amen", 5.5),
    ("Battle in Latin", 11.3),
    ("Whispered secrets", 12.0),
    ("Doo wop", 11.3),
    ("Scat singer", 5.1),
    ("La la la", 4.9),
    ("Hallelujah", 0.1),
    ("Hey! Ho!", 2.8),
    ("Soprano", 7.1),
    ("Alto, warm", 11.5),
    ("Tenor on the big stage", 4.4),
    ("Bass, grave", 8.3),
    ("Boy alone in the choir stalls", 12.0),
    ("Countertenor", 7.0),
    ("Vocal quartet", 5.4),
    ("Breath on the microphone", 10.2),
    ("Voice for the wheel", 7.8),
    ("Humming choir", 12.0),
    ("Hum by the fire", 12.0),
    ("Overtone singer", 6.7),
    ("Growl of the steppe", 11.4),
    ("Monks in the mountains", 8.7),
    ("Melody of whistles", 0.6),
    ("Slow clouds of voices", 12.0),
    ("Glass choir", 3.9),
    ("Voices from an old tape", 4.5),
    ("Machine choir", 4.5),
    ("Talking pad", -0.4),
    ("Air without notes", 12.0),
    ("Organ of people", 2.9),
    ("Giants under the ice", 7.5),
    ("Choir of mice", 11.8),
    ("Demons at the gate", 1.8),
    ("Cluster that will not settle", 6.9),
    ("Robot reading aloud", -6.3),
    ("Sirens on the rocks", 11.6),
    ("Swelling out of nowhere", 10.6),
];

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let hall = |p: Preset, mix: f32, decay: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    };
    let church = |p: Preset, mix: f32, decay: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    };
    let sings = |mut p: Preset, text: &str| {
        say(&mut p, text);
        p
    };
    let lfo = |p: Preset, slot: usize, source: usize, to: P, amount: f32| p.moved(super::DEFS.len(), slot, source, to, amount);
    // Places in the list of sources: the first two waves and the modulation wheel.
    const WHEEL_: usize = 3;
    let choir = "Choirs";
    let words = "With words";
    let solo = "Solo";
    let throat = "Throat and hum";
    let pad = "Vocal pads";
    let odd = "Odd and new";
    // Vowels on the pad.
    let ah = [(STEP, 0.0), (TONGUE, 0.30), (JAW, 0.95)];
    let ooh = [(STEP, 0.0), (TONGUE, 0.0), (JAW, 0.12), (LIPS, 0.4)];
    let oh = [(STEP, 0.0), (TONGUE, 0.08), (JAW, 0.42), (LIPS, 0.3)];
    let eeh = [(STEP, 0.0), (TONGUE, 0.95), (JAW, 0.28)];
    let mm = [(STEP, 0.0), (TONGUE, 0.2), (JAW, 0.3), (MOUTH, 0.0)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| a.iter().chain(b).copied().collect::<Vec<_>>();
    vec![
        church(s(choir, "Mixed choir, ah", &ah), 0.16, 3.2),
        church(s(choir, "Mixed choir, ooh", &with(&ooh, &[(DYNAMICS, 0.42), (ATTACK, 0.4)])), 0.18, 3.4),
        church(
            s(
                choir,
                "Sixty in the cathedral",
                &with(&ah, &[(SINGERS, 60.0), (DISTANCE, 0.7), (ROOM, 0.55), (ROOM_SIZE, 0.95), (DYNAMICS, 0.6)]),
            ),
            0.26,
            5.5,
        ),
        hall(
            s(
                choir,
                "Chamber choir, close",
                &with(&ah, &[(SINGERS, 14.0), (DISTANCE, 0.15), (VIBRATO, 0.35), (TUNE, 0.25), (ROOM_SIZE, 0.45)]),
            ),
            0.12,
            2.0,
        ),
        church(s(choir, "Women, ah", &with(&ah, &[(GROUP, 2.0), (SINGERS, 24.0)])), 0.18, 3.4),
        church(s(choir, "Women, ooh", &with(&ooh, &[(GROUP, 2.0), (SINGERS, 24.0), (ATTACK, 0.4), (BREATH, 0.3)])), 0.2, 3.6),
        church(s(choir, "Men, oh", &with(&oh, &[(GROUP, 3.0), (SINGERS, 28.0)])), 0.17, 3.4),
        church(s(choir, "Boys and men", &with(&ah, &[(GROUP, 5.0), (SINGERS, 24.0), (VIBRATO, 0.05), (JAW, 0.8)])), 0.24, 4.5),
        church(s(choir, "Children", &with(&ah, &[(GROUP, 6.0), (SINGERS, 22.0), (VIBRATO, 0.15), (TUNE, 0.55), (TIMING, 0.5)])), 0.16, 2.6),
        church(s(choir, "Deep basses", &with(&oh, &[(GROUP, 1.0), (KIND, 6.0), (SINGERS, 16.0), (DYNAMICS, 0.55)])), 0.18, 4.0),
        hall(
            s(choir, "Vowels under the finger", &with(&ah, &[(WHEEL, 0.0), (OPENS, 0.0)]))
                .moved(super::DEFS.len(), 0, WHEEL_, TONGUE, 0.7)
                .moved(super::DEFS.len(), 1, WHEEL_, JAW, -0.8),
            0.18,
            3.0,
        ),
        church(
            s(choir, "Soft and far away", &with(&oh, &[(DYNAMICS, 0.18), (DISTANCE, 0.9), (ATTACK, 0.6), (RELEASE, 0.7), (BREATH, 0.35)])),
            0.34,
            6.0,
        ),
        church(
            s(
                choir,
                "Everything they have",
                &with(&ah, &[(SINGERS, 60.0), (DYNAMICS, 0.92), (TENSE, 0.35), (VIBRATO, 0.9), (MANNER, 2.0)]),
            ),
            0.18,
            3.2,
        ),
        church(sings(s(words, "Ave Maria", &[(VOICES_, 2.0)]), "a-ve ma-ri-a gra-si-a ple-na"), 0.2, 3.6),
        church(sings(s(words, "Kyrie", &[(GROUP, 5.0), (VIBRATO, 0.1), (DYNAMICS, 0.55)]), "ky-ri-e e-le-i-son"), 0.24, 4.5),
        church(
            sings(s(words, "Sanctus", &[(SINGERS, 48.0), (DYNAMICS, 0.72), (MANNER, 2.0)]), "sank-tus do-mi-nus de-us sa-ba-oth"),
            0.2,
            3.6,
        ),
        church(
            sings(
                s(words, "Gloria, loud", &[(SINGERS, 56.0), (DYNAMICS, 0.85), (TENSE, 0.2), (SPEAK, 1.3)]),
                "glo-ri-a in eks-chel-sis de-o",
            ),
            0.2,
            3.4,
        ),
        church(sings(s(words, "Amen", &[(STEP, 1.0), (RELEASE, 0.5)]), "a-men"), 0.24, 4.4),
        church(
            sings(
                s(
                    words,
                    "Battle in Latin",
                    &[
                        (MANNER, 1.0),
                        (SHORT, 0.16),
                        (DYNAMICS, 0.88),
                        (TENSE, 0.4),
                        (SPEAK, 1.6),
                        (HASTE, 1.6),
                        (TIMING, 0.22),
                        (SINGERS, 48.0),
                    ],
                ),
                "fer-rum ig-nis tem-pus mor-tis bel-lum dik-tum rex ter-ra",
            ),
            0.16,
            2.4,
        ),
        hall(
            sings(
                s(words, "Whispered secrets", &[(SOURCE, 3.0), (SINGERS, 20.0), (TIMING, 0.7), (SPEAK, 1.7), (DISTANCE, 0.1), (WIDE, 1.0)]),
                "si-len-ti-um te-ne-brae um-bra sus-sur-rus",
            ),
            0.22,
            3.0,
        ),
        hall(
            sings(
                s(
                    words,
                    "Doo wop",
                    &[(GROUP, 7.0), (MANNER, 1.0), (SHORT, 0.22), (HASTE, 1.5), (VIBRATO, 0.4), (DISTANCE, 0.1), (ROOM_SIZE, 0.3)],
                ),
                "doo wop sha doo wop shoo wa",
            ),
            0.12,
            1.6,
        ),
        hall(
            sings(
                s(
                    words,
                    "Scat singer",
                    &[(GROUP, 0.0), (KIND, 1.0), (HASTE, 1.7), (VOICES_, 1.0), (SCOOP, 0.4), (GLIDE, 0.3), (DISTANCE, 0.0), (ROOM, 0.15)],
                ),
                "ba da ba doo dap bi doo wa sha ba da bi dap doo",
            ),
            0.12,
            1.5,
        ),
        hall(sings(s(words, "La la la", &[(GROUP, 2.0), (SINGERS, 12.0), (HASTE, 1.3), (DISTANCE, 0.2)]), "la"), 0.14, 2.0),
        church(sings(s(words, "Hallelujah", &[(SINGERS, 40.0), (DYNAMICS, 0.7)]), "ha-le-lu-ya"), 0.2, 3.4),
        hall(
            sings(
                s(
                    words,
                    "Hey! Ho!",
                    &[
                        (GROUP, 3.0),
                        (SINGERS, 30.0),
                        (MANNER, 5.0),
                        (DYNAMICS, 0.95),
                        (TENSE, 0.7),
                        (RASP, 0.3),
                        (TUNE, 0.8),
                        (SPEAK, 1.4),
                        (RELEASE, 0.2),
                    ],
                ),
                "hei ho",
            ),
            0.12,
            1.8,
        ),
        hall(
            s(
                solo,
                "Soprano",
                &with(&ah, &[(GROUP, 0.0), (KIND, 0.0), (VIBRATO, 0.9), (VOICES_, 2.0), (GLIDE, 0.3), (RING, 1.3), (DISTANCE, 0.3)]),
            ),
            0.2,
            2.8,
        ),
        hall(
            s(solo, "Alto, warm", &with(&oh, &[(GROUP, 0.0), (KIND, 1.0), (VIBRATO, 0.7), (VOICES_, 2.0), (GLIDE, 0.3), (BREATH, 0.25)])),
            0.18,
            2.6,
        ),
        hall(
            s(
                solo,
                "Tenor on the big stage",
                &with(
                    &ah,
                    &[
                        (GROUP, 0.0),
                        (KIND, 3.0),
                        (VIBRATO, 1.1),
                        (VOICES_, 2.0),
                        (GLIDE, 0.35),
                        (RING, 1.8),
                        (DYNAMICS, 0.72),
                        (TENSE, 0.2),
                    ],
                ),
            ),
            0.18,
            2.6,
        ),
        hall(s(solo, "Bass, grave", &with(&oh, &[(GROUP, 0.0), (KIND, 5.0), (VIBRATO, 0.8), (VOICES_, 2.0), (RING, 1.4)])), 0.18, 2.8),
        church(
            s(
                solo,
                "Boy alone in the choir stalls",
                &with(&ah, &[(GROUP, 0.0), (KIND, 7.0), (VIBRATO, 0.25), (VOICES_, 2.0), (DISTANCE, 0.5), (JAW, 0.8)]),
            ),
            0.32,
            5.0,
        ),
        church(s(solo, "Countertenor", &with(&ooh, &[(GROUP, 0.0), (KIND, 2.0), (VIBRATO, 0.5), (VOICES_, 2.0), (JAW, 0.3)])), 0.24, 3.8),
        church(s(solo, "Vocal quartet", &with(&ah, &[(GROUP, 7.0), (VIBRATO, 0.4), (DISTANCE, 0.25)])), 0.14, 2.6),
        hall(
            s(
                solo,
                "Breath on the microphone",
                &with(
                    &ooh,
                    &[
                        (GROUP, 0.0),
                        (KIND, 1.0),
                        (BREATH, 0.75),
                        (VOICES_, 2.0),
                        (DISTANCE, 0.0),
                        (ROOM, 0.05),
                        (GLIDE, 0.4),
                        (VIBRATO, 0.3),
                        (JAW, 0.3),
                    ],
                ),
            ),
            0.14,
            1.8,
        ),
        hall(
            s(
                solo,
                "Voice for the wheel",
                &with(&ah, &[(GROUP, 0.0), (KIND, 0.0), (FROM_, 2.0), (WHEEL, 0.0), (VIBRATO, 0.9), (VOICES_, 1.0), (GLIDE, 0.35)]),
            ),
            0.2,
            2.6,
        ),
        church(s(throat, "Humming choir", &with(&mm, &[(ATTACK, 0.4), (DYNAMICS, 0.5)])), 0.18, 3.4),
        hall(
            s(throat, "Hum by the fire", &with(&mm, &[(GROUP, 0.0), (KIND, 4.0), (VOICES_, 2.0), (GLIDE, 0.4), (DISTANCE, 0.05)])),
            0.12,
            1.6,
        ),
        hall(
            s(
                throat,
                "Overtone singer",
                &[
                    (GROUP, 0.0),
                    (KIND, 4.0),
                    (STEP, 0.0),
                    (OVER, 0.95),
                    (OVER_BY, 1.0),
                    (VIBRATO, 0.0),
                    (VOICES_, 1.0),
                    (TENSE, 0.4),
                    (EVEN, 0.0),
                    (DYNAMICS, 0.7),
                    (TONGUE, 0.0),
                    (JAW, 0.2),
                ],
            ),
            0.2,
            2.8,
        ),
        hall(
            s(
                throat,
                "Growl of the steppe",
                &with(&oh, &[(GROUP, 0.0), (KIND, 5.0), (THROAT, 0.9), (VIBRATO, 0.0), (TENSE, 0.4), (VOICES_, 1.0), (RASP, 0.08)]),
            ),
            0.16,
            2.4,
        ),
        church(
            s(
                throat,
                "Monks in the mountains",
                &with(
                    &oh,
                    &[(GROUP, 1.0), (KIND, 6.0), (SINGERS, 12.0), (THROAT, 0.8), (VIBRATO, 0.0), (OVER, 0.35), (OVER_N, 10.0), (TUNE, 0.2)],
                ),
            ),
            0.24,
            5.0,
        ),
        hall(
            s(
                throat,
                "Melody of whistles",
                &[
                    (GROUP, 0.0),
                    (KIND, 5.0),
                    (STEP, 0.0),
                    (OVER, 1.0),
                    (OVER_BY, 2.0),
                    (VIBRATO, 0.0),
                    (TENSE, 0.5),
                    (EVEN, 0.0),
                    (DYNAMICS, 0.7),
                    (JAW, 0.2),
                    (TONGUE, 0.0),
                ],
            ),
            0.22,
            3.0,
        ),
        fx(
            lfo(
                lfo(
                    s(
                        pad,
                        "Slow clouds of voices",
                        &with(&oh, &[(ATTACK, 0.85), (RELEASE, 0.85), (WANDER, 0.6), (SINGERS, 32.0), (BREATH, 0.4), (DYNAMICS, 0.4)]),
                    ),
                    0,
                    1,
                    TONGUE,
                    0.25,
                ),
                1,
                2,
                JAW,
                0.2,
            ),
            &[
                (C::LFO1_RATE, 0.07),
                (C::LFO2_RATE, 0.11),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 8.0),
                (C::REVERB_MIX, 0.4),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.3),
            ],
        ),
        fx(
            s(
                pad,
                "Glass choir",
                &with(&eeh, &[(GROUP, 2.0), (SOURCE, 1.0), (ATTACK, 0.6), (RELEASE, 0.7), (HIGH_ALSO, 0.7), (VIBRATO, 0.2)]),
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_DECAY, 5.0), (C::REVERB_MIX, 0.35)],
        ),
        fx(
            s(pad, "Voices from an old tape", &with(&ah, &[(SINGERS, 8.0), (WILD, 1.8), (TUNE, 0.6), (ATTACK, 0.2)])),
            &[
                (C::EQ, 1.0),
                (C::EQ_CUT, 160.0),
                (C::EQ_HIGH, -9.0),
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.4),
                (C::DRIVE_MIX, 0.7),
                (C::CHORUS, 1.0),
                (C::CHORUS_MIX, 0.35),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.2),
            ],
        ),
        fx(
            s(
                pad,
                "Machine choir",
                &with(&ah, &[(SOURCE, 1.0), (VIBRATO, 0.0), (WILD, 0.0), (SINGERS, 16.0), (UNLIKE, 0.0), (SCOOP, 0.0)]),
            ),
            &[
                (C::PHASER, 1.0),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.22),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.4),
            ],
        ),
        fx(
            lfo(
                s(pad, "Talking pad", &with(&ooh, &[(SOURCE, 1.0), (SINGERS, 16.0), (VIBRATO, 0.0), (ATTACK, 0.4), (RELEASE, 0.6)])),
                0,
                1,
                JAW,
                0.75,
            ),
            &[
                (C::LFO1_SYNC, 4.0),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 3.5),
                (C::REVERB_MIX, 0.25),
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 2.0),
                (C::DELAY_MIX, 0.18),
            ],
        ),
        fx(
            s(pad, "Air without notes", &with(&ah, &[(BREATH, 1.0), (SOURCE, 3.0), (ATTACK, 0.7), (RELEASE, 0.8), (WANDER, 0.8)])),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, 6.0), (C::REVERB_MIX, 0.4)],
        ),
        fx(
            s(
                pad,
                "Organ of people",
                &with(
                    &oh,
                    &[(LOW_ALSO, 0.6), (HIGH_ALSO, 0.6), (SINGERS, 48.0), (VIBRATO, 0.1), (ATTACK, 0.15), (GROUP, 1.0), (KIND, 3.0)],
                ),
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_DECAY, 5.0), (C::REVERB_MIX, 0.28)],
        ),
        fx(
            s(
                odd,
                "Giants under the ice",
                &with(&oh, &[(GROUP, 3.0), (SHIFT, -9.0), (LOW_ALSO, 0.8), (SINGERS, 32.0), (ATTACK, 0.6), (RELEASE, 0.9), (RASP, 0.1)]),
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 9.0), (C::REVERB_MIX, 0.4)],
        ),
        hall(
            sings(
                s(odd, "Choir of mice", &[(SHIFT, 10.0), (GROUP, 6.0), (HASTE, 2.0), (VIBRATO, 0.8), (SINGERS, 16.0)]),
                "pi pi pi-ip me me",
            ),
            0.14,
            1.8,
        ),
        fx(
            s(
                odd,
                "Demons at the gate",
                &with(
                    &ah,
                    &[(GROUP, 3.0), (RASP, 0.7), (THROAT, 0.9), (TENSE, 0.7), (DYNAMICS, 0.9), (SHIFT, -4.0), (TUNE, 0.9), (MANNER, 4.0)],
                ),
            ),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 0.0),
                (C::DRIVE_AMOUNT, 0.4),
                (C::DRIVE_MIX, 0.5),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 5.0),
                (C::REVERB_MIX, 0.28),
            ],
        ),
        church(
            s(
                odd,
                "Cluster that will not settle",
                &with(&ah, &[(TUNE, 1.0), (WILD, 2.0), (TIMING, 1.0), (SCOOP, 1.0), (WANDER, 0.7), (SINGERS, 60.0), (MANNER, 4.0)]),
            ),
            0.3,
            6.0,
        ),
        hall(
            sings(
                s(
                    odd,
                    "Robot reading aloud",
                    &[
                        (GROUP, 0.0),
                        (KIND, 4.0),
                        (SOURCE, 2.0),
                        (VIBRATO, 0.0),
                        (WILD, 0.0),
                        (SCOOP, 0.0),
                        (HASTE, 1.2),
                        (VOICES_, 1.0),
                        (GLIDE, 0.0),
                        (DISTANCE, 0.0),
                        (ROOM, 0.05),
                        (FEELING, 0.0),
                    ],
                ),
                "i am a ma-chin and i sing for yoo",
            ),
            0.08,
            1.2,
        ),
        fx(
            s(
                odd,
                "Sirens on the rocks",
                &with(
                    &ooh,
                    &[
                        (GROUP, 2.0),
                        (SINGERS, 9.0),
                        (GLIDE, 0.9),
                        (VOICES_, 1.0),
                        (VIBRATO, 1.0),
                        (MANNER, 4.0),
                        (JAW, 0.4),
                        (GLIDE_TOUCH, 0.0),
                    ],
                ),
            ),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 1.0),
                (C::DELAY_MIX, 0.25),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 6.0),
                (C::REVERB_MIX, 0.35),
            ],
        ),
        church(s(odd, "Swelling out of nowhere", &with(&ah, &[(MANNER, 3.0), (SINGERS, 48.0), (DYNAMICS, 0.8)])), 0.22, 4.0),
    ]
}

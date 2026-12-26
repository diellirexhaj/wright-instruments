//! The built-in settings of Clearwright.

use super::P::{self, *};
use super::point;
use wright_core::Preset;

/// Points of the curve: shape, frequency, sensitivity, narrowness, and which channel.
type Points = &'static [(usize, f32, f32, f32, usize)];

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)], points: Points| {
        let mut p = Preset::new(bank, name).with(set);
        for (k, (kind, f, gain, q, who)) in points.iter().enumerate() {
            p = p.with(&[
                (point(k, 0), 1.0),
                (point(k, 1), *kind as f32),
                (point(k, 2), *f),
                (point(k, 3), *gain),
                (point(k, 4), *q),
                (point(k, 5), *who as f32),
            ]);
        }
        p
    };
    let voice = "Voices";
    let strings = "Guitars and strings";
    let keys = "Keys and winds";
    let drums = "Drums";
    let mix = "Mixes and masters";
    let side = "Make room (side input)";
    let odd = "Special";
    let first = vec![
        s(mix, "Clear water", &[], &[(0, 90.0, 0.0, 1.0, 0)]),
        s(mix, "Harshness off the mix", &[(DEPTH, 0.35), (SHARP, 0.6)], &[(0, 200.0, 0.0, 1.0, 0), (2, 3400.0, 5.0, 0.7, 0)]),
        s(
            mix,
            "Master, barely there",
            &[(DEPTH, 0.2), (SHARP, 0.75), (SELECT, 0.6), (MAX, 6.0), (RELEASE, 0.12)],
            &[(0, 120.0, 0.0, 1.0, 0)],
        ),
        s(mix, "Mud under the mix", &[(DEPTH, 0.5), (SHARP, 0.4)], &[(5, 280.0, 0.0, 0.5, 0), (2, 280.0, 5.0, 0.6, 0)]),
        s(
            mix,
            "Smooth sides, firm middle",
            &[(PLACE, 1.0), (LINK, 0.0), (FOCUS, 0.7), (DEPTH, 0.5)],
            &[(0, 300.0, 0.0, 1.0, 0), (3, 5000.0, 4.0, 1.0, 2)],
        ),
        s(mix, "Digital glare", &[(DEPTH, 0.45), (SHARP, 0.85), (ATTACK, 0.002)], &[(0, 1500.0, 0.0, 1.0, 0), (3, 6000.0, 6.0, 1.0, 0)]),
        s(
            mix,
            "Old recording, less honk",
            &[(DEPTH, 0.6), (SHARP, 0.35), (RELEASE, 0.2)],
            &[(5, 1000.0, 0.0, 0.35, 0), (2, 900.0, 6.0, 1.0, 0)],
        ),
        s(
            voice,
            "Lead voice",
            &[(DEPTH, 0.45), (SHARP, 0.6), (ATTACK, 0.004), (RELEASE, 0.05)],
            &[(0, 180.0, 0.0, 1.0, 0), (2, 3200.0, 4.0, 0.8, 0)],
        ),
        s(
            voice,
            "Voice, sharp s",
            &[(DEPTH, 0.6), (SHARP, 0.35), (ATTACK, 0.001), (RELEASE, 0.03), (SELECT, 0.35)],
            &[(0, 3500.0, 0.0, 1.5, 0), (2, 7500.0, 8.0, 0.8, 0)],
        ),
        s(voice, "Nose and boxes", &[(DEPTH, 0.6), (SHARP, 0.5), (RELEASE, 0.12)], &[(5, 700.0, 0.0, 0.45, 0), (2, 800.0, 6.0, 1.0, 0)]),
        s(voice, "Too close to the microphone", &[(DEPTH, 0.7), (SHARP, 0.35), (RELEASE, 0.15), (MODE, 1.0)], &[(5, 170.0, 0.0, 0.7, 0)]),
        s(voice, "Speech for film", &[(DEPTH, 0.4), (SHARP, 0.5), (SELECT, 0.5)], &[(0, 120.0, 0.0, 1.0, 0), (4, 9000.0, 0.0, 1.0, 0)]),
        s(
            voice,
            "Choir without needles",
            &[(DEPTH, 0.5), (SHARP, 0.8), (RELEASE, 0.15), (LINK, 0.6)],
            &[(0, 700.0, 0.0, 1.0, 0), (2, 2800.0, 5.0, 0.8, 0)],
        ),
        s(
            strings,
            "Acoustic guitar, boomy body",
            &[(DEPTH, 0.6), (SHARP, 0.5), (RELEASE, 0.15)],
            &[(5, 170.0, 0.0, 0.6, 0), (2, 180.0, 6.0, 1.0, 0)],
        ),
        s(
            strings,
            "Squeaking fingers",
            &[(DEPTH, 0.65), (SHARP, 0.7), (ATTACK, 0.001), (RELEASE, 0.04)],
            &[(5, 3800.0, 0.0, 0.6, 0), (2, 3800.0, 5.0, 0.8, 0)],
        ),
        s(
            strings,
            "Distorted guitar, less fizz",
            &[(DEPTH, 0.55), (SHARP, 0.65), (SELECT, 0.35)],
            &[(0, 1800.0, 0.0, 1.0, 0), (2, 4200.0, 5.0, 0.8, 0)],
        ),
        s(
            strings,
            "Violin without scratch",
            &[(DEPTH, 0.5), (SHARP, 0.75), (RELEASE, 0.09)],
            &[(0, 1500.0, 0.0, 1.0, 0), (2, 3000.0, 4.0, 1.0, 0)],
        ),
        s(
            strings,
            "Even bass",
            &[(DEPTH, 0.6), (SHARP, 0.4), (ATTACK, 0.02), (RELEASE, 0.25), (SELECT, 0.6), (MAX, 12.0)],
            &[(4, 500.0, 0.0, 1.0, 0)],
        ),
        s(
            keys,
            "Piano, ringing notes",
            &[(DEPTH, 0.5), (SHARP, 0.85), (RELEASE, 0.2), (SELECT, 0.5)],
            &[(0, 250.0, 0.0, 1.0, 0), (2, 2200.0, 3.0, 0.6, 0)],
        ),
        s(keys, "Brass, softer edge", &[(DEPTH, 0.55), (SHARP, 0.5)], &[(0, 900.0, 0.0, 1.0, 0), (2, 2500.0, 5.0, 0.7, 0)]),
        s(keys, "Whistling synthesizer", &[(DEPTH, 0.7), (SHARP, 0.9), (ATTACK, 0.002), (RELEASE, 0.1)], &[(0, 600.0, 0.0, 1.0, 0)]),
        s(
            drums,
            "Cymbals, sweeter",
            &[(DEPTH, 0.5), (SHARP, 0.7), (RELEASE, 0.15), (LINK, 0.7)],
            &[(0, 2500.0, 0.0, 1.0, 0), (2, 5000.0, 4.0, 0.7, 0)],
        ),
        s(drums, "Snare ring", &[(DEPTH, 0.75), (SHARP, 0.9), (ATTACK, 0.02), (RELEASE, 0.12), (SELECT, 0.6)], &[(5, 700.0, 0.0, 0.3, 0)]),
        s(
            drums,
            "Tom hum",
            &[(DEPTH, 0.7), (SHARP, 0.7), (ATTACK, 0.05), (RELEASE, 0.3)],
            &[(4, 700.0, 0.0, 1.0, 0), (0, 60.0, 0.0, 1.0, 0)],
        ),
        s(drums, "Room microphones, less cardboard", &[(DEPTH, 0.6), (SHARP, 0.3), (MODE, 1.0), (SELECT, 0.6)], &[(5, 450.0, 0.0, 0.5, 0)]),
        s(
            side,
            "Voice in front of everything",
            &[(SIDE, 1.0), (MODE, 1.0), (DEPTH, 0.45), (SHARP, 0.3), (MAX, 9.0), (RELEASE, 0.12)],
            &[(0, 250.0, 0.0, 1.0, 0)],
        ),
        s(
            side,
            "Kick through the bass",
            &[(SIDE, 1.0), (MODE, 1.0), (DEPTH, 0.6), (SHARP, 0.25), (ATTACK, 0.001), (RELEASE, 0.08)],
            &[(4, 180.0, 0.0, 1.0, 0)],
        ),
        s(
            side,
            "Only the clashing notes",
            &[(SIDE, 1.0), (DEPTH, 0.6), (SHARP, 0.8), (SELECT, 0.6), (MAX, 14.0)],
            &[(0, 120.0, 0.0, 1.0, 0)],
        ),
        s(odd, "Hard scrub", &[(MODE, 1.0), (DEPTH, 0.8), (SHARP, 0.4), (SELECT, 0.4), (TRIM, 5.0)], &[(0, 150.0, 0.0, 1.0, 0)]),
        s(
            odd,
            "Notes become breath",
            &[(DEPTH, 1.0), (SHARP, 1.0), (SELECT, 0.0), (MAX, 40.0), (ATTACK, 0.001), (RELEASE, 0.03), (TRIM, 5.0)],
            &[],
        ),
        s(odd, "Only what rings", &[(LISTEN, 1.0), (DEPTH, 1.0), (SHARP, 0.95), (SELECT, 0.3), (MAX, 40.0)], &[]),
        s(odd, "Dark slow tide", &[(DEPTH, 0.8), (SHARP, 0.2), (ATTACK, 0.15), (RELEASE, 1.0), (SELECT, 0.2)], &[(7, 1500.0, 9.0, 1.0, 0)]),
    ];
    [first, basses(), drums_more(), instruments(), voices(), mixes(), others()].concat()
}

// ---- for everything that a beat is made of ----

fn new(bank: &str, name: &str, set: &[(P, f32)], points: Points) -> Preset {
    points.iter().enumerate().fold(Preset::new(bank, name).with(set), |p, (k, (kind, f, gain, q, who))| {
        let all = [1.0, *kind as f32, *f, *gain, *q, *who as f32];
        p.with(&std::array::from_fn::<_, 6, _>(|j| (point(k, j), all[j])))
    })
}

fn basses() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)], points: Points| new("Basses", name, set, points);
    vec![
        s("808, booming notes", &[(DEPTH, 0.7), (SHARP, 0.6), (ATTACK, 0.03), (RELEASE, 0.25), (MAX, 9.0)], &[(5, 75.0, 0.0, 0.5, 0)]),
        s(
            "Reese bass, howl out",
            &[(DEPTH, 0.75), (SHARP, 0.75), (ATTACK, 0.004), (RELEASE, 0.08)],
            &[(0, 180.0, 0.0, 1.0, 0), (4, 3000.0, 0.0, 1.0, 0)],
        ),
        s(
            "Pluck bass, sweet tips",
            &[(DEPTH, 0.55), (SHARP, 0.45), (ATTACK, 0.0008), (RELEASE, 0.04)],
            &[(0, 600.0, 0.0, 1.0, 0), (2, 1800.0, 6.0, 0.7, 0)],
        ),
        s("Bass guitar, fret clank", &[(DEPTH, 0.7), (SHARP, 0.3), (ATTACK, 0.0005), (RELEASE, 0.03)], &[(5, 2400.0, 0.0, 0.6, 0)]),
    ]
}

fn drums_more() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)], points: Points| new("Drums", name, set, points);
    vec![
        s(
            "Harsh hats",
            &[(DEPTH, 0.6), (SHARP, 0.85), (ATTACK, 0.001), (RELEASE, 0.04)],
            &[(0, 2200.0, 0.0, 1.0, 0), (2, 4500.0, 7.0, 0.6, 0)],
        ),
        s(
            "Breakbeat, no ringing skins",
            &[(DEPTH, 0.65), (SHARP, 0.8), (ATTACK, 0.012), (RELEASE, 0.10), (SELECT, 0.55)],
            &[(0, 160.0, 0.0, 1.0, 0), (4, 2500.0, 0.0, 1.0, 0)],
        ),
        s(
            "Drum bus, sweet and loud",
            &[(DEPTH, 0.35), (SHARP, 0.4), (ATTACK, 0.006), (RELEASE, 0.09), (LINK, 1.0)],
            &[(0, 250.0, 0.0, 1.0, 0), (3, 3500.0, 4.0, 1.0, 0)],
        ),
        s(
            "Kick, box out",
            &[(DEPTH, 0.75), (SHARP, 0.45), (ATTACK, 0.004), (RELEASE, 0.12)],
            &[(5, 350.0, 0.0, 0.6, 0), (2, 350.0, 5.0, 0.8, 0)],
        ),
    ]
}

fn instruments() -> Vec<Preset> {
    let keys = |name: &str, set: &[(P, f32)], points: Points| new("Keys and winds", name, set, points);
    let strings = |name: &str, set: &[(P, f32)], points: Points| new("Guitars and strings", name, set, points);
    vec![
        keys(
            "Electric piano, softer bell",
            &[(DEPTH, 0.6), (SHARP, 0.7), (ATTACK, 0.001), (RELEASE, 0.06)],
            &[(0, 1500.0, 0.0, 1.0, 0), (2, 3500.0, 5.0, 0.5, 0)],
        ),
        keys(
            "Saxophone, smooth reed",
            &[(DEPTH, 0.55), (SHARP, 0.55), (ATTACK, 0.004), (RELEASE, 0.07)],
            &[(0, 400.0, 0.0, 1.0, 0), (2, 1200.0, 3.0, 1.0, 0), (2, 2800.0, 6.0, 0.8, 0)],
        ),
        keys("Saxophone, honk out", &[(DEPTH, 0.8), (SHARP, 0.35), (RELEASE, 0.12)], &[(5, 1150.0, 0.0, 0.8, 0), (2, 1150.0, 5.0, 1.0, 0)]),
        keys(
            "Pads, softer cloud",
            &[(DEPTH, 0.55), (SHARP, 0.25), (ATTACK, 0.10), (RELEASE, 0.60), (LINK, 0.3)],
            &[(0, 200.0, 0.0, 1.0, 0)],
        ),
        keys(
            "Lead synth, no pain",
            &[(DEPTH, 0.65), (SHARP, 0.4), (ATTACK, 0.001), (RELEASE, 0.05)],
            &[(0, 1200.0, 0.0, 1.0, 0), (2, 3500.0, 7.0, 0.6, 0)],
        ),
        strings(
            "Strings, many bows",
            &[(DEPTH, 0.5), (SHARP, 0.7), (RELEASE, 0.20), (LINK, 0.4)],
            &[(0, 1000.0, 0.0, 1.0, 0), (2, 3000.0, 5.0, 0.7, 0)],
        ),
        strings(
            "Clean guitar, glassy tips",
            &[(DEPTH, 0.6), (SHARP, 0.35), (ATTACK, 0.0008), (RELEASE, 0.03)],
            &[(0, 2200.0, 0.0, 1.0, 0), (3, 4500.0, 5.0, 1.0, 0)],
        ),
    ]
}

fn voices() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)], points: Points| new("Voices", name, set, points);
    vec![
        s(
            "Rap, hard consonants",
            &[(DEPTH, 0.55), (SHARP, 0.3), (ATTACK, 0.0005), (RELEASE, 0.02), (SELECT, 0.3)],
            &[(0, 1800.0, 0.0, 1.0, 0), (2, 5000.0, 6.0, 0.5, 0)],
        ),
        s("Rap, chest and box", &[(DEPTH, 0.65), (SHARP, 0.45), (ATTACK, 0.008), (RELEASE, 0.10)], &[(5, 380.0, 0.0, 0.5, 0)]),
        s("Sung voice, loud notes", &[(DEPTH, 0.5), (SHARP, 0.4), (RELEASE, 0.10), (MAX, 9.0)], &[(5, 2600.0, 0.0, 0.5, 0)]),
        s(
            "Backing voices, soft block",
            &[(DEPTH, 0.7), (SHARP, 0.35), (ATTACK, 0.01), (RELEASE, 0.20), (LINK, 0.8)],
            &[(0, 300.0, 0.0, 1.0, 0), (3, 2000.0, 4.0, 1.0, 0)],
        ),
        s(
            "Voice-over, clean and close",
            &[(DEPTH, 0.35), (SHARP, 0.6), (SELECT, 0.45), (RELEASE, 0.08)],
            &[(0, 90.0, 0.0, 1.0, 0), (2, 220.0, 4.0, 1.0, 0), (2, 6500.0, 5.0, 0.9, 0)],
        ),
        s(
            "Cheap microphone",
            &[(DEPTH, 0.75), (SHARP, 0.55), (ATTACK, 0.003), (RELEASE, 0.06)],
            &[(0, 250.0, 0.0, 1.0, 0), (2, 1000.0, 4.0, 1.2, 0), (2, 3400.0, 6.0, 1.0, 0)],
        ),
    ]
}

fn mixes() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)], points: Points| new("Mixes and masters", name, set, points);
    vec![
        s(
            "Trap, sharp top calmed",
            &[(DEPTH, 0.4), (SHARP, 0.65), (ATTACK, 0.001), (RELEASE, 0.04), (MAX, 8.0)],
            &[(0, 2500.0, 0.0, 1.0, 0), (3, 6500.0, 5.0, 1.0, 0)],
        ),
        s("Club, loud but soft", &[(DEPTH, 0.3), (SHARP, 0.35), (ATTACK, 0.02), (RELEASE, 0.15), (MAX, 5.0)], &[(5, 2800.0, 0.0, 0.35, 0)]),
        s(
            "Film, no needles",
            &[(DEPTH, 0.35), (SHARP, 0.8), (ATTACK, 0.03), (RELEASE, 0.35), (LINK, 0.8), (MAX, 8.0)],
            &[(0, 600.0, 0.0, 1.0, 0)],
        ),
        s("Room recording, less box", &[(DEPTH, 0.65), (SHARP, 0.5), (RELEASE, 0.25)], &[(5, 480.0, 0.0, 0.4, 0)]),
        s(
            "Sample from a record, less grain",
            &[(DEPTH, 0.6), (SHARP, 0.2), (SELECT, 0.2), (RELEASE, 0.10)],
            &[(0, 3000.0, 0.0, 1.0, 0), (3, 6000.0, 6.0, 1.0, 0)],
        ),
    ]
}

fn others() -> Vec<Preset> {
    let side = |name: &str, set: &[(P, f32)], points: Points| new("Make room (side input)", name, set, points);
    let odd = |name: &str, set: &[(P, f32)], points: Points| new("Special", name, set, points);
    vec![
        side(
            "Snare through the synths",
            &[(SIDE, 1.0), (DEPTH, 0.9), (SHARP, 0.3), (ATTACK, 0.0005), (RELEASE, 0.05), (MAX, 12.0)],
            &[(0, 150.0, 0.0, 1.0, 0)],
        ),
        side(
            "Solo over the choir",
            &[(SIDE, 1.0), (DEPTH, 0.9), (SHARP, 0.55), (ATTACK, 0.02), (RELEASE, 0.30), (MAX, 12.0)],
            &[(0, 200.0, 0.0, 1.0, 0), (4, 7000.0, 0.0, 1.0, 0)],
        ),
        odd(
            "Frozen glass",
            &[(DEPTH, 1.0), (SHARP, 0.95), (SELECT, 0.1), (ATTACK, 0.30), (RELEASE, 1.50), (MAX, 30.0), (TRIM, 3.0)],
            &[(0, 500.0, 0.0, 1.0, 0)],
        ),
    ]
}

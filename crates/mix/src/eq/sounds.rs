//! The presets of the equaliser.

use super::{B, P, at};
use wright_core::Preset;

const BELL: usize = 0;
const LOW_SHELF: usize = 1;
const LOW_CUT: usize = 2;
const HIGH_SHELF: usize = 3;
const HIGH_CUT: usize = 4;
const NOTCH: usize = 5;
const BAND_PASS: usize = 6;
const TILT_SHELF: usize = 7;
const FLAT_TILT: usize = 8;
const ALL_PASS: usize = 9;

const MID: f32 = 3.0;
const SIDES: f32 = 4.0;

/// One band: shape, frequency, gain, Q, and what else is not as usual.
type Row<'a> = (usize, f32, f32, f32, &'a [(B, f32)]);

fn sound(bank: &str, name: &str, rows: &[Row], more: &[(P, f32)]) -> Preset {
    let mut all: Vec<(usize, f32)> = more.iter().map(|(p, v)| (*p as usize, *v)).collect();
    for (k, (shape, freq, gain, q, own)) in rows.iter().enumerate() {
        all.extend([
            (at(k, B::ON), 1.0),
            (at(k, B::SHAPE), *shape as f32),
            (at(k, B::FREQ), *freq),
            (at(k, B::GAIN), *gain),
            (at(k, B::Q), *q),
        ]);
        all.extend(own.iter().map(|(b, v)| (at(k, *b), *v)));
    }
    Preset::new(bank, name).with(&all)
}

/// Steps of 6 dB per octave.
const fn slope(db: usize) -> (B, f32) {
    (B::SLOPE, (db / 6 - 1) as f32)
}

pub fn all() -> Vec<Preset> {
    use B::*;
    let cut = [slope(18)];
    let steep = [slope(24)];
    let first = vec![
        sound("Start here", "Nothing yet", &[], &[]),
        sound(
            "Start here",
            "Four bands ready",
            &[
                (LOW_CUT, 30.0, 0.0, 0.707, &[slope(12)]),
                (LOW_SHELF, 110.0, 0.0, 0.707, &[]),
                (BELL, 700.0, 0.0, 1.0, &[]),
                (BELL, 3000.0, 0.0, 1.0, &[]),
                (HIGH_SHELF, 9000.0, 0.0, 0.707, &[]),
            ],
            &[],
        ),
        sound(
            "Start here",
            "A little clearer",
            &[
                (LOW_CUT, 28.0, 0.0, 0.707, &cut),
                (BELL, 280.0, -2.0, 0.9, &[]),
                (BELL, 3600.0, 1.4, 0.7, &[]),
                (HIGH_SHELF, 10_500.0, 2.0, 0.6, &[]),
            ],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Start here",
            "Warm and round",
            &[(LOW_SHELF, 140.0, 2.2, 0.6, &[]), (BELL, 3200.0, -1.6, 0.6, &[]), (HIGH_SHELF, 9000.0, -2.0, 0.6, &[])],
            &[(P::CHARACTER, 2.0), (P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Start here",
            "Smile",
            &[(LOW_SHELF, 95.0, 4.0, 0.7, &[]), (BELL, 650.0, -2.5, 0.5, &[]), (HIGH_SHELF, 7500.0, 4.0, 0.7, &[])],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        // ---- voices ----
        sound(
            "Voices",
            "Lead voice, close",
            &[
                (LOW_CUT, 85.0, 0.0, 0.707, &cut),
                (BELL, 240.0, -3.0, 1.1, &[(DYN, -3.0)]),
                (BELL, 900.0, -1.2, 1.4, &[]),
                (BELL, 4200.0, 2.4, 0.8, &[]),
                (BELL, 6900.0, 0.0, 2.6, &[(DYN, -7.0), (ATTACK, 0.001), (RELEASE, 0.06)]),
                (HIGH_SHELF, 12_000.0, 3.0, 0.7, &[]),
            ],
            &[],
        ),
        sound(
            "Voices",
            "Softer s sounds",
            &[
                (BELL, 6200.0, 0.0, 1.6, &[(DYN, -8.0), (ATTACK, 0.0007), (RELEASE, 0.05), (RATIO, 6.0)]),
                (BELL, 9200.0, 0.0, 1.8, &[(DYN, -7.0), (ATTACK, 0.0007), (RELEASE, 0.05), (RATIO, 6.0)]),
            ],
            &[],
        ),
        sound(
            "Voices",
            "Behind the lead",
            &[
                (LOW_CUT, 170.0, 0.0, 0.707, &steep),
                (BELL, 450.0, -3.0, 0.8, &[]),
                (BELL, 2800.0, -3.0, 0.7, &[]),
                (HIGH_SHELF, 9000.0, 3.5, 0.6, &[(PLACE, SIDES)]),
            ],
            &[],
        ),
        sound(
            "Voices",
            "Speech, easy to follow",
            &[
                (LOW_CUT, 80.0, 0.0, 0.707, &steep),
                (BELL, 200.0, 0.0, 0.8, &[(DYN, -5.0)]),
                (BELL, 420.0, -2.0, 1.2, &[]),
                (BELL, 2900.0, 2.6, 0.7, &[]),
                (HIGH_CUT, 15_000.0, 0.0, 0.707, &[slope(12)]),
            ],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Voices",
            "Close microphone, less boom",
            &[
                (LOW_CUT, 60.0, 0.0, 0.707, &cut),
                (LOW_SHELF, 190.0, 0.0, 0.8, &[(DYN, -8.0), (ATTACK, 0.02), (RELEASE, 0.2)]),
                (BELL, 330.0, -1.5, 1.0, &[]),
            ],
            &[],
        ),
        // ---- drums ----
        sound(
            "Drums",
            "Bass drum with click",
            &[
                (LOW_CUT, 28.0, 0.0, 0.9, &cut),
                (BELL, 58.0, 4.0, 1.3, &[]),
                (BELL, 330.0, -5.0, 1.0, &[]),
                (BELL, 3800.0, 4.5, 0.9, &[]),
                (HIGH_CUT, 13_000.0, 0.0, 0.707, &[slope(12)]),
            ],
            &[],
        ),
        sound(
            "Drums",
            "Snare with body",
            &[
                (LOW_CUT, 95.0, 0.0, 0.707, &steep),
                (BELL, 195.0, 3.5, 1.6, &[]),
                (BELL, 520.0, -3.5, 1.4, &[]),
                (BELL, 4800.0, 2.5, 0.8, &[(DYN, 3.0), (ATTACK, 0.001), (RELEASE, 0.09)]),
                (HIGH_SHELF, 10_000.0, 2.0, 0.7, &[]),
            ],
            &[],
        ),
        sound(
            "Drums",
            "Cymbals without harshness",
            &[
                (LOW_CUT, 260.0, 0.0, 0.707, &cut),
                (BELL, 3400.0, 0.0, 1.0, &[(DYN, -6.0), (SPECTRAL, 1.0)]),
                (HIGH_SHELF, 11_000.0, 2.5, 0.6, &[]),
            ],
            &[],
        ),
        sound(
            "Drums",
            "Drum bus, more life",
            &[
                (BELL, 65.0, 2.0, 1.1, &[(DYN, 2.5), (ATTACK, 0.004), (RELEASE, 0.12)]),
                (BELL, 380.0, -2.5, 0.8, &[]),
                (HIGH_SHELF, 7000.0, 1.0, 0.6, &[(DYN, 3.0), (ATTACK, 0.001), (RELEASE, 0.07)]),
            ],
            &[],
        ),
        sound(
            "Drums",
            "Room pulled wide",
            &[
                (LOW_CUT, 180.0, 0.0, 0.707, &[slope(12), (PLACE, SIDES)]),
                (BELL, 700.0, -2.0, 0.8, &[(PLACE, MID)]),
                (HIGH_SHELF, 6000.0, 3.0, 0.6, &[(PLACE, SIDES)]),
            ],
            &[],
        ),
        // ---- instruments ----
        sound(
            "Instruments",
            "Bass, firm and audible",
            &[
                (LOW_CUT, 32.0, 0.0, 0.8, &cut),
                (BELL, 85.0, 1.8, 1.0, &[(DYN, -4.0), (ATTACK, 0.03), (RELEASE, 0.2)]),
                (BELL, 260.0, -3.0, 1.1, &[]),
                (BELL, 950.0, 3.0, 1.0, &[]),
                (HIGH_CUT, 9000.0, 0.0, 0.707, &[slope(12)]),
            ],
            &[],
        ),
        sound(
            "Instruments",
            "Acoustic guitar in a mix",
            &[
                (LOW_CUT, 110.0, 0.0, 0.707, &cut),
                (BELL, 210.0, -2.5, 1.2, &[(DYN, -3.0)]),
                (BELL, 1700.0, -1.5, 1.0, &[]),
                (HIGH_SHELF, 7500.0, 3.0, 0.7, &[]),
            ],
            &[],
        ),
        sound(
            "Instruments",
            "Electric guitar, less fizz",
            &[
                (LOW_CUT, 90.0, 0.0, 0.707, &steep),
                (BELL, 420.0, -1.5, 1.0, &[]),
                (BELL, 2100.0, 2.0, 0.8, &[]),
                (BELL, 4300.0, 0.0, 2.0, &[(DYN, -6.0), (SPECTRAL, 1.0)]),
                (HIGH_CUT, 8500.0, 0.0, 0.707, &steep),
            ],
            &[],
        ),
        sound(
            "Instruments",
            "Piano, open",
            &[
                (LOW_CUT, 35.0, 0.0, 0.707, &cut),
                (BELL, 330.0, -2.4, 0.7, &[]),
                (BELL, 2600.0, 1.6, 0.6, &[]),
                (HIGH_SHELF, 9500.0, 2.8, 0.6, &[]),
            ],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Instruments",
            "Pads make room",
            &[
                (LOW_CUT, 190.0, 0.0, 0.707, &cut),
                (BELL, 2500.0, 0.0, 0.5, &[(DYN, -7.0), (SIDE, 1.0), (ATTACK, 0.01), (RELEASE, 0.25)]),
                (HIGH_SHELF, 8000.0, 2.0, 0.6, &[(PLACE, SIDES)]),
            ],
            &[],
        ),
        // ---- whole mixes ----
        sound(
            "Whole mix",
            "Last touch",
            &[
                (LOW_CUT, 22.0, 0.0, 0.707, &cut),
                (LOW_SHELF, 75.0, 0.8, 0.6, &[]),
                (BELL, 320.0, -0.9, 0.6, &[]),
                (HIGH_SHELF, 11_000.0, 1.3, 0.5, &[]),
            ],
            &[(P::PHASE, 1.0), (P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Whole mix",
            "Bass to the middle",
            &[(LOW_CUT, 110.0, 0.0, 0.707, &[slope(24), (PLACE, SIDES)]), (LOW_SHELF, 80.0, 0.8, 0.7, &[(PLACE, MID)])],
            &[(P::PHASE, 2.0), (P::DETAIL, 2.0)],
        ),
        sound(
            "Whole mix",
            "Wider top",
            &[
                (HIGH_SHELF, 6500.0, 2.4, 0.5, &[(PLACE, SIDES)]),
                (BELL, 420.0, 1.2, 0.5, &[(PLACE, SIDES)]),
                (BELL, 3000.0, -0.6, 0.5, &[(PLACE, MID)]),
            ],
            &[(P::PHASE, 1.0)],
        ),
        sound("Whole mix", "Tilt to bright", &[(FLAT_TILT, 900.0, 3.0, 0.707, &[])], &[(P::AUTO_GAIN, 1.0)]),
        sound("Whole mix", "Tilt to dark", &[(FLAT_TILT, 900.0, -3.0, 0.707, &[])], &[(P::AUTO_GAIN, 1.0)]),
        sound(
            "Whole mix",
            "Calm in loud parts",
            &[
                (BELL, 110.0, 0.0, 0.7, &[(DYN, -2.5), (ATTACK, 0.04), (RELEASE, 0.3)]),
                (BELL, 330.0, 0.0, 0.7, &[(DYN, -2.0), (ATTACK, 0.03), (RELEASE, 0.25)]),
                (BELL, 2800.0, 0.0, 0.7, &[(DYN, -2.5), (ATTACK, 0.01), (RELEASE, 0.15)]),
                (HIGH_SHELF, 8000.0, 0.0, 0.7, &[(DYN, -2.5), (ATTACK, 0.005), (RELEASE, 0.1)]),
            ],
            &[(P::PHASE, 1.0)],
        ),
        // ---- movement ----
        sound(
            "Moving",
            "Resonances go down",
            &[
                (BELL, 500.0, 0.0, 0.25, &[(DYN, -9.0), (SPECTRAL, 1.0), (RATIO, 4.0), (ATTACK, 0.008), (RELEASE, 0.1)]),
                (BELL, 3500.0, 0.0, 0.3, &[(DYN, -9.0), (SPECTRAL, 1.0), (RATIO, 4.0), (ATTACK, 0.004), (RELEASE, 0.06)]),
            ],
            &[],
        ),
        sound(
            "Moving",
            "Room for the second input",
            &[
                (BELL, 250.0, 0.0, 0.6, &[(DYN, -5.0), (SIDE, 1.0)]),
                (BELL, 1000.0, 0.0, 0.6, &[(DYN, -6.0), (SIDE, 1.0)]),
                (BELL, 3500.0, 0.0, 0.6, &[(DYN, -6.0), (SIDE, 1.0)]),
            ],
            &[],
        ),
        sound(
            "Moving",
            "Bass steps back for the kick",
            &[(LOW_SHELF, 105.0, 0.0, 0.8, &[(DYN, -10.0), (SIDE, 1.0), (ATTACK, 0.002), (RELEASE, 0.13)])],
            &[],
        ),
        sound(
            "Moving",
            "Hits jump out",
            &[
                (BELL, 90.0, 0.0, 0.8, &[(DYN, 5.0), (ATTACK, 0.002), (RELEASE, 0.08)]),
                (BELL, 3500.0, 0.0, 0.5, &[(DYN, 5.0), (ATTACK, 0.0007), (RELEASE, 0.05)]),
            ],
            &[],
        ),
        // ---- repair ----
        sound(
            "Repair",
            "Hum at 50 Hz",
            &[
                (NOTCH, 50.0, 0.0, 18.0, &[]),
                (NOTCH, 100.0, 0.0, 22.0, &[]),
                (NOTCH, 150.0, 0.0, 26.0, &[]),
                (NOTCH, 200.0, 0.0, 30.0, &[]),
                (NOTCH, 250.0, 0.0, 34.0, &[]),
                (NOTCH, 300.0, 0.0, 38.0, &[]),
            ],
            &[],
        ),
        sound(
            "Repair",
            "Hum at 60 Hz",
            &[
                (NOTCH, 60.0, 0.0, 18.0, &[]),
                (NOTCH, 120.0, 0.0, 22.0, &[]),
                (NOTCH, 180.0, 0.0, 26.0, &[]),
                (NOTCH, 240.0, 0.0, 30.0, &[]),
                (NOTCH, 300.0, 0.0, 34.0, &[]),
                (NOTCH, 360.0, 0.0, 38.0, &[]),
            ],
            &[],
        ),
        sound(
            "Repair",
            "Rumble and hiss away",
            &[(LOW_CUT, 45.0, 0.0, 0.707, &[slope(48)]), (HIGH_CUT, 14_500.0, 0.0, 0.707, &[slope(48)])],
            &[],
        ),
        sound(
            "Repair",
            "Dull recording wakes up",
            &[(LOW_SHELF, 160.0, -2.5, 0.6, &[]), (BELL, 3800.0, 3.0, 0.5, &[]), (HIGH_SHELF, 8500.0, 6.0, 0.6, &[])],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        sound("Repair", "Turn the phase around 90 Hz", &[(ALL_PASS, 90.0, 0.0, 0.8, &[])], &[]),
        // ---- effects ----
        sound(
            "Effects",
            "Telephone",
            &[(LOW_CUT, 420.0, 0.0, 0.9, &[slope(36)]), (BELL, 1700.0, 6.0, 1.2, &[]), (HIGH_CUT, 3300.0, 0.0, 0.9, &[slope(36)])],
            &[(P::CHARACTER, 2.0), (P::AUTO_GAIN, 1.0)],
        ),
        sound("Effects", "Through the wall", &[(HIGH_CUT, 330.0, 0.0, 0.8, &[slope(24)]), (BELL, 95.0, 4.0, 1.2, &[])], &[]),
        sound(
            "Effects",
            "Old radio",
            &[
                (LOW_CUT, 230.0, 0.0, 0.8, &[slope(24)]),
                (BELL, 850.0, 5.0, 1.6, &[]),
                (BELL, 2400.0, 4.0, 2.2, &[]),
                (HIGH_CUT, 5200.0, 0.0, 1.0, &[slope(24)]),
            ],
            &[(P::CHARACTER, 2.0), (P::AUTO_GAIN, 1.0)],
        ),
        sound("Effects", "Only one octave", &[(BAND_PASS, 900.0, 0.0, 1.41, &[slope(48)])], &[]),
        sound(
            "Effects",
            "Wall at 200 Hz and 5 kHz",
            &[(LOW_CUT, 200.0, 0.0, 0.707, &[(SLOPE, 16.0)]), (HIGH_CUT, 5000.0, 0.0, 0.707, &[(SLOPE, 16.0)])],
            &[],
        ),
        sound(
            "Effects",
            "Vowel ah",
            &[
                (BELL, 730.0, 12.0, 6.0, &[]),
                (BELL, 1090.0, 10.0, 7.0, &[]),
                (BELL, 2440.0, 9.0, 8.0, &[]),
                (TILT_SHELF, 1500.0, -3.0, 0.707, &[]),
            ],
            &[(P::AUTO_GAIN, 1.0)],
        ),
        sound(
            "Effects",
            "Comb of notches",
            &[
                (NOTCH, 220.0, 0.0, 3.0, &[]),
                (NOTCH, 440.0, 0.0, 3.0, &[]),
                (NOTCH, 880.0, 0.0, 3.0, &[]),
                (NOTCH, 1760.0, 0.0, 3.0, &[]),
                (NOTCH, 3520.0, 0.0, 3.0, &[]),
                (NOTCH, 7040.0, 0.0, 3.0, &[]),
            ],
            &[],
        ),
    ];
    [first, basses(), drums(), instruments(), voices(), mixes(), repairs()].concat()
}

// ---- for everything that a beat is made of ----

/// Like [`Row`], but it owns what is not as usual.
type Line = (usize, f32, f32, f32, Vec<(B, f32)>);

fn new(bank: &str, name: &str, lines: Vec<Line>) -> Preset {
    let rows: Vec<Row> = lines.iter().map(|l| (l.0, l.1, l.2, l.3, &l.4[..])).collect();
    sound(bank, name, &rows, &[])
}

/// As loud as before, for sounds that lift or lower a lot.
fn even(p: Preset) -> Preset {
    p.with(&[(P::AUTO_GAIN, 1.0)])
}

fn bell(freq: f32, gain: f32, q: f32) -> Line {
    (BELL, freq, gain, q, vec![])
}

fn low(freq: f32, gain: f32) -> Line {
    (LOW_SHELF, freq, gain, 0.707, vec![])
}

fn high(freq: f32, gain: f32) -> Line {
    (HIGH_SHELF, freq, gain, 0.707, vec![])
}

/// Nothing below, nothing above; the second number is the steepness in dB per octave.
fn from(freq: f32, db: usize) -> Line {
    (LOW_CUT, freq, 0.0, 0.707, vec![slope(db)])
}

fn upto(freq: f32, db: usize) -> Line {
    (HIGH_CUT, freq, 0.0, 0.707, vec![slope(db)])
}

/// Moves by so many dB in loud moments, with an attack and a release in milliseconds.
fn moves(line: Line, by: f32, attack: f32, release: f32) -> Line {
    also(line, &[(B::DYN, by), (B::ATTACK, attack / 1000.0), (B::RELEASE, release / 1000.0)])
}

/// Only the partials that stick out.
fn partials(freq: f32, q: f32, by: f32) -> Line {
    also(bell(freq, 0.0, q), &[(B::DYN, by), (B::SPECTRAL, 1.0), (B::RATIO, 5.0), (B::ATTACK, 0.004), (B::RELEASE, 0.08)])
}

fn also(mut line: Line, more: &[(B, f32)]) -> Line {
    line.4.extend(more);
    line
}

fn mid(line: Line) -> Line {
    also(line, &[(B::PLACE, MID)])
}

fn sides(line: Line) -> Line {
    also(line, &[(B::PLACE, SIDES)])
}

fn basses() -> Vec<Preset> {
    let b = "Bass";
    vec![
        new(
            b,
            "808, weight and knock",
            vec![from(24.0, 12), bell(52.0, 2.5, 1.0), bell(210.0, -3.5, 1.0), bell(900.0, 4.0, 0.8), upto(9000.0, 12)],
        ),
        even(new(
            b,
            "808, heard on a phone",
            vec![from(38.0, 12), low(65.0, -2.5), bell(150.0, 2.5, 0.8), bell(820.0, 7.0, 0.7), bell(2300.0, 5.0, 0.8)],
        )),
        new(b, "808, soft and dark", vec![from(22.0, 12), low(70.0, 1.5), bell(320.0, -3.0, 0.7), upto(1100.0, 12)]),
        new(b, "Sub, nothing above it", vec![from(20.0, 12), upto(115.0, 24)]),
        new(
            b,
            "Reese bass, growl in front",
            vec![from(30.0, 18), bell(260.0, -4.0, 0.9), bell(700.0, 4.5, 0.9), bell(1600.0, 3.0, 0.9), upto(8000.0, 12)],
        ),
        new(
            b,
            "Reese bass, sub from elsewhere",
            vec![from(95.0, 24), bell(210.0, 2.0, 0.9), bell(420.0, -2.0, 1.2), sides(high(900.0, 3.0))],
        ),
        new(b, "Reese bass, no howling notes", vec![from(28.0, 12), partials(450.0, 0.3, -10.0), upto(3600.0, 12)]),
        new(
            b,
            "Pluck bass, more snap",
            vec![
                from(34.0, 18),
                bell(82.0, 1.8, 1.0),
                bell(270.0, -3.0, 1.0),
                moves(bell(1900.0, 3.0, 0.7), 4.0, 0.8, 70.0),
                high(5200.0, 3.0),
            ],
        ),
        new(b, "Pluck bass, round and short", vec![from(30.0, 12), bell(110.0, 3.0, 0.8), bell(1300.0, -4.0, 0.6), upto(3800.0, 12)]),
        new(
            b,
            "Bass guitar, fingers",
            vec![from(38.0, 18), bell(98.0, 2.0, 0.9), bell(290.0, -2.5, 1.0), bell(820.0, 2.8, 0.9), bell(2400.0, 2.0, 0.9)],
        ),
        new(b, "Bass guitar, soul record", vec![low(120.0, 2.5), bell(650.0, 1.8, 0.8), upto(2600.0, 18)]),
        new(b, "Bass with a hole for the kick", vec![from(26.0, 12), bell(56.0, -5.0, 1.4), bell(112.0, 2.5, 1.1), bell(1100.0, 2.0, 0.8)]),
    ]
}

fn drums() -> Vec<Preset> {
    let b = "Drums";
    vec![
        new(
            b,
            "Trap kick, short and hard",
            vec![from(32.0, 18), bell(64.0, 3.0, 1.4), bell(250.0, -5.0, 0.9), bell(2700.0, 6.0, 0.9), high(8000.0, 2.0)],
        ),
        new(
            b,
            "House kick, round and warm",
            vec![from(30.0, 12), bell(54.0, 3.0, 1.0), bell(125.0, 1.5, 1.0), bell(420.0, -5.0, 1.0), upto(7000.0, 12)],
        ),
        new(b, "Kick for drum and bass", vec![from(48.0, 24), bell(98.0, 5.0, 1.3), bell(300.0, -3.5, 1.0), bell(4800.0, 5.0, 0.8)]),
        new(
            b,
            "Snare, thick for rap",
            vec![from(105.0, 24), bell(215.0, 4.0, 1.1), bell(520.0, -4.0, 1.1), bell(3300.0, 1.5, 0.8), upto(12_000.0, 12)],
        ),
        new(b, "Snare without its ring", vec![from(85.0, 18), bell(880.0, -13.0, 11.0), bell(331.0, -4.0, 8.0)]),
        new(
            b,
            "Clap, dry and forward",
            vec![from(280.0, 24), bell(560.0, -4.0, 1.0), bell(1350.0, 3.5, 0.9), bell(3200.0, 2.5, 0.9), upto(11_000.0, 12)],
        ),
        new(b, "Clap, big and airy", vec![from(180.0, 12), bell(1000.0, -2.0, 0.8), sides(high(3500.0, 4.0)), high(7500.0, 5.0)]),
        new(b, "Hi-hats, only the shine", vec![from(1100.0, 24), bell(3700.0, -4.0, 1.0), high(10_500.0, 2.5)]),
        new(b, "Harsh hats tamed", vec![from(300.0, 18), bell(5200.0, -3.5, 2.5), partials(3700.0, 0.8, -16.0), high(12_500.0, -1.0)]),
        new(b, "Hi-hats, dark for lo-fi", vec![from(350.0, 12), bell(4200.0, 1.5, 0.8), high(8500.0, -4.0), upto(11_000.0, 12)]),
        new(b, "Overheads, air on top", vec![from(210.0, 18), bell(420.0, -3.0, 0.9), bell(3300.0, -1.5, 1.0), high(11_000.0, 5.0)]),
        new(
            b,
            "Breakbeat, crisp",
            vec![from(42.0, 18), bell(92.0, 2.0, 1.0), bell(360.0, -4.0, 0.9), bell(2800.0, 2.5, 0.8), high(9000.0, 4.6)],
        ),
        new(b, "Breakbeat over a sub", vec![from(135.0, 24), bell(210.0, 2.0, 1.2), bell(1100.0, -1.5, 0.8), high(7500.0, 2.0)]),
        new(b, "Breakbeat, old sampler", vec![low(110.0, 3.0), bell(420.0, 2.0, 0.8), bell(2200.0, 1.5, 0.8), upto(7000.0, 36)]),
        new(b, "Toms, big and clean", vec![from(52.0, 18), bell(88.0, 4.0, 1.0), bell(420.0, -7.0, 0.9), bell(4200.0, 4.0, 0.8)]),
        even(new(b, "Smile for crushed drums", vec![low(105.0, 6.0), bell(750.0, -8.0, 0.5), high(6500.0, 6.0)])),
        new(
            b,
            "Percussion around the beat",
            vec![from(320.0, 18), bell(800.0, -2.0, 0.9), sides(bell(2500.0, 3.0, 0.6)), sides(high(8000.0, 3.0))],
        ),
    ]
}

fn instruments() -> Vec<Preset> {
    let b = "Instruments";
    vec![
        new(b, "Piano beside a voice", vec![from(125.0, 18), bell(340.0, -3.5, 0.8), bell(2700.0, -3.0, 0.7), high(9000.0, 2.0)]),
        new(b, "Piano, dusty sample", vec![from(120.0, 12), bell(850.0, 3.0, 0.8), upto(4200.0, 18)]),
        new(b, "Electric piano, bell on top", vec![from(65.0, 18), bell(290.0, -3.5, 0.8), bell(3000.0, 4.5, 0.7), high(8500.0, 2.5)]),
        new(b, "Electric piano, velvet", vec![low(190.0, 2.5), bell(2300.0, -3.5, 0.7), upto(6500.0, 12)]),
        new(b, "Acoustic guitar, only the strum", vec![from(360.0, 18), bell(700.0, -2.0, 0.9), high(6500.0, 4.0)]),
        new(
            b,
            "Acoustic guitar, alone on stage",
            vec![
                from(70.0, 12),
                moves(bell(190.0, -1.0, 1.0), -4.0, 12.0, 160.0),
                bell(900.0, -1.5, 0.8),
                bell(4500.0, 1.5, 0.8),
                high(11_000.0, 2.5),
            ],
        ),
        new(b, "Clean guitar, R&B", vec![from(150.0, 18), bell(420.0, -2.5, 0.8), bell(2400.0, -2.0, 1.0), high(6500.0, 3.5)]),
        new(
            b,
            "Guitar wall, room for the singer",
            vec![from(100.0, 24), mid(bell(1800.0, -4.0, 0.5)), sides(bell(2600.0, 2.0, 0.6)), upto(9500.0, 18)],
        ),
        new(b, "Strings, silk", vec![from(130.0, 18), moves(bell(3000.0, -2.5, 0.9), -3.0, 20.0, 200.0), high(9500.0, 3.5)]),
        new(b, "Strings far behind", vec![from(230.0, 12), bell(550.0, -2.0, 0.8), bell(2600.0, -3.5, 0.6), upto(7500.0, 12)]),
        new(
            b,
            "Brass, bite without shouting",
            vec![from(115.0, 18), bell(560.0, 1.8, 0.9), moves(bell(1400.0, -2.0, 1.0), -4.0, 8.0, 120.0), bell(6200.0, 3.0, 0.7)],
        ),
        new(
            b,
            "Saxophone, smooth",
            vec![
                from(120.0, 18),
                bell(300.0, 1.5, 0.8),
                bell(1150.0, -3.0, 1.3),
                moves(bell(2800.0, -1.5, 1.0), -5.0, 5.0, 90.0),
                high(9000.0, 2.0),
            ],
        ),
        new(b, "Saxophone over a loud beat", vec![from(190.0, 24), bell(480.0, -3.0, 0.9), bell(1700.0, 3.5, 0.8), bell(5500.0, 3.5, 0.8)]),
        new(b, "Choir, bright heaven", vec![from(190.0, 18), bell(420.0, -3.5, 0.8), high(7500.0, 6.0), sides(bell(2500.0, 1.5, 0.6))]),
        new(b, "Choir, dark cellar", vec![low(230.0, 3.0), bell(1100.0, -2.0, 0.8), upto(3000.0, 12)]),
        new(
            b,
            "Pads with nothing in the way",
            vec![from(260.0, 24), bell(420.0, -2.5, 0.9), mid(bell(2200.0, -5.0, 0.5)), sides(high(5000.0, 3.0))],
        ),
        new(b, "Lead synth, through the mix", vec![from(180.0, 24), bell(420.0, -3.0, 0.9), bell(2100.0, 3.5, 0.7), high(9000.0, 2.0)]),
        new(b, "Lead synth, less sharp", vec![from(90.0, 12), moves(bell(3300.0, -2.0, 0.8), -5.0, 3.0, 80.0), high(7000.0, -3.5)]),
    ]
}

fn voices() -> Vec<Preset> {
    let b = "Voices";
    let ess = |by: f32| moves(bell(7200.0, 0.0, 1.8), by, 0.7, 50.0);
    vec![
        new(
            b,
            "Rap, in your face",
            vec![from(92.0, 24), bell(290.0, -4.0, 1.0), bell(1500.0, 1.5, 0.9), bell(3700.0, 4.0, 0.8), ess(-7.0), high(11_000.0, 2.0)],
        ),
        new(
            b,
            "Rap, deep voice",
            vec![from(62.0, 18), bell(125.0, 2.5, 0.9), bell(400.0, -5.0, 0.9), bell(2600.0, 3.0, 0.8), high(9000.0, 1.0)],
        ),
        new(
            b,
            "Sung voice, silk and air",
            vec![from(115.0, 18), bell(260.0, -2.0, 1.0), moves(bell(2900.0, -1.0, 1.1), -4.0, 4.0, 90.0), ess(-5.0), high(11_500.0, 6.0)],
        ),
        new(b, "Thin voice, more chest", vec![from(75.0, 18), bell(230.0, 4.5, 0.8), bell(3000.0, -2.5, 0.8), high(10_000.0, 1.5)]),
        new(b, "Ad-libs in a corner", vec![from(380.0, 24), bell(1900.0, 4.0, 0.8), upto(6000.0, 24)]),
        new(b, "Backing voices, only a cloud", vec![from(260.0, 24), bell(900.0, -3.0, 0.8), bell(2900.0, -4.5, 0.7), high(8500.0, 5.0)]),
        new(
            b,
            "Vocal bus, last touch",
            vec![from(70.0, 12), moves(bell(260.0, 0.0, 0.8), -3.0, 15.0, 150.0), bell(3400.0, 1.0, 0.7), high(12_000.0, 1.8)],
        ),
        new(
            b,
            "Voice-over, deep and clear",
            vec![from(58.0, 24), bell(115.0, 3.0, 0.9), bell(380.0, -3.5, 0.9), bell(3300.0, 3.0, 0.7), ess(-6.0)],
        ),
        new(b, "Nose and honk away", vec![from(80.0, 12), bell(1000.0, -5.0, 2.2), bell(1900.0, -2.5, 2.0)]),
    ]
}

fn mixes() -> Vec<Preset> {
    let b = "Finished in a style";
    let straight = |p: Preset| even(p).with(&[(P::PHASE, 1.0)]);
    vec![
        straight(new(b, "Trap, deep and clear", vec![from(20.0, 12), low(52.0, 2.0), bell(240.0, -2.2, 0.8), high(9000.0, 2.2)])),
        straight(new(b, "Drill, dark weight", vec![low(62.0, 3.0), bell(500.0, -1.2, 0.7), bell(3000.0, -1.8, 0.8), high(8500.0, -2.5)])),
        straight(new(
            b,
            "House, round bounce",
            vec![from(26.0, 18), bell(105.0, 1.8, 0.9), bell(330.0, -2.0, 0.9), sides(high(7000.0, 2.0)), high(12_000.0, 1.0)],
        )),
        straight(new(b, "Drum and bass, open", vec![from(30.0, 24), bell(190.0, -2.0, 1.0), bell(2600.0, -1.2, 0.8), high(7000.0, 2.8)])),
        straight(new(b, "R&B, soft top", vec![low(75.0, 1.5), bell(450.0, -1.5, 0.8), bell(2900.0, -2.0, 0.7), high(13_000.0, 3.2)])),
        straight(new(
            b,
            "Pop, bright and close",
            vec![from(28.0, 12), bell(290.0, -1.8, 0.8), bell(3800.0, 1.8, 0.7), high(10_000.0, 2.2)],
        )),
        even(new(b, "Lo-fi, old record", vec![from(75.0, 12), bell(700.0, 2.5, 0.6), bell(2600.0, -1.5, 0.8), upto(7500.0, 12)])),
        straight(new(
            b,
            "Rock, guitars forward",
            vec![from(36.0, 18), bell(110.0, 1.5, 0.9), bell(420.0, -2.0, 0.9), bell(2100.0, 2.4, 0.7)],
        )),
        straight(new(b, "Jazz, wood and brushes", vec![bell(140.0, 1.2, 0.7), bell(2700.0, -1.5, 0.7), high(9500.0, 2.0)])),
        straight(new(
            b,
            "Film, wide and deep",
            vec![low(48.0, 3.0), mid(bell(2400.0, -1.5, 0.6)), sides(bell(400.0, 1.5, 0.6)), sides(high(6000.0, 2.5))],
        )),
        straight(new(
            b,
            "Afrobeats, warm and quick",
            vec![from(28.0, 12), bell(85.0, 1.6, 0.8), bell(900.0, -1.4, 0.7), bell(5500.0, 1.8, 0.7)],
        )),
    ]
}

fn repairs() -> Vec<Preset> {
    let b = "Repair";
    let notch = |f: f32, q: f32| (NOTCH, f, 0.0, q, vec![]);
    vec![
        new(b, "Cut the mud", vec![bell(270.0, -4.5, 0.9)]),
        new(b, "Cut the mud only when it builds up", vec![moves(bell(270.0, 0.0, 0.8), -9.0, 15.0, 140.0)]),
        new(b, "Less box", vec![bell(500.0, -6.0, 1.3)]),
        new(b, "Harsh upper mids go down", vec![partials(3200.0, 0.4, -14.0), bell(3200.0, -1.5, 0.8)]),
        new(b, "S sounds in a finished mix", vec![mid(moves(bell(7000.0, 0.0, 1.0), -7.0, 1.0, 60.0))]),
        new(b, "Hum at 50 Hz with its buzz", (1..=12).map(|k| notch(50.0 * k as f32, 14.0 + 2.0 * k as f32)).collect()),
        new(b, "Hum at 60 Hz with its buzz", (1..=12).map(|k| notch(60.0 * k as f32, 14.0 + 2.0 * k as f32)).collect()),
        even(new(
            b,
            "Cheap microphone, less plastic",
            vec![from(90.0, 18), bell(2400.0, -5.0, 1.4), bell(5200.0, -3.0, 2.0), high(9500.0, 4.0)],
        )),
        even(new(b, "Phone recording, more body", vec![from(70.0, 12), low(260.0, 6.0), bell(1300.0, -4.0, 0.8), high(5500.0, 3.0)])),
        even(new(b, "Thin becomes full", vec![low(240.0, 4.5), bell(3300.0, -2.0, 0.7)])),
        new(b, "Rumble below 80 Hz away", vec![from(80.0, 48)]),
        new(b, "Bass notes equally loud", vec![partials(75.0, 0.4, -9.0), moves(bell(110.0, 0.0, 0.6), -5.0, 25.0, 180.0)]),
    ]
}

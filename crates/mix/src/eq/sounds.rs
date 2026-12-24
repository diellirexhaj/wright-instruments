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
    vec![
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
    ]
}

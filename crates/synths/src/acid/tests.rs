//! What makes a silver box a silver box, measured.

use super::line::{self, FIELD, TABLES, field::*};
use super::{P, SPEC, response};
use crate::kit::sound::sync;
use crate::tests::{cents, dirt};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};
use wright_dsp::{hz, to_db};

/// A box for the keys, open and without resonance.
fn bare() -> Rig {
    Rig::new(&SPEC, 48_000.0)
        .with(P::RUN, 0.0)
        .with(P::HZ, 8000.0)
        .with(P::RES, 0.0)
        .with(P::DEPTH, 0.0)
        .with(P::ACCENT, 0.0)
        .with(P::FADE, 10.0)
        .with(P::LEVEL, -6.0)
}

/// The same with a pattern that runs while a key is down, sixteenths at 120 beats.
fn runs(rig: Rig, text: &str) -> Rig {
    let rig = rig.with(P::RUN, 2.0).with(P::ROW, sync("1/16")).with(P::LENGTH, text.split_whitespace().count() as f32);
    rig.shared.set_array(TABLES[0], line::read(text));
    rig
}

fn step(s: &Sound, k: usize) -> Sound {
    s.cut(0.125 * k as f32 + 0.004, 0.125 * (k + 1) as f32 - 0.004)
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!((SPEC.presets)().len() >= 60);
}

#[test]
fn it_is_in_tune() {
    for wave in [0.0, 1.0] {
        for key in [28u8, 45, 69, 88] {
            let f = hz(key as f32);
            let got = cents(bare().with(P::WAVE, wave).note(key, 0.6, 1.4, 1.4).cut(0.2, 1.3).pitch_near(f), f);
            assert!(got.abs() < 0.6, "wave {wave}, key {key}: {got:.2} cents");
        }
    }
}

#[test]
fn high_notes_stay_clean() {
    for wave in [0.0, 1.0] {
        let got = dirt(&bare().with(P::WAVE, wave).note(96, 0.6, 2.0, 2.0).cut(0.3, 1.8), hz(96.0));
        assert!(got < -58.0, "wave {wave}: {got:.1} dB");
    }
}

#[test]
fn the_filter_falls_like_the_ladder_of_diodes() {
    // The four stages of the ladder load each other, so that the first octaves above the corner
    // fall by about 18 dB and only the last ones by 24.
    let at = response(1, 400.0, 0.0, false, &[100.0, 1600.0, 3200.0]);
    let slope = at[1] - at[2];
    assert!((16.0..24.5).contains(&slope), "{slope:.1} dB for an octave");
    // Resonance makes a hill at the corner.
    let hill = response(0, 800.0, 1.0, false, &[200.0, 800.0]);
    assert!(hill[1] > hill[0] + 12.0, "{hill:?}");
}

#[test]
fn tied_keys_slide_and_do_not_start_again() {
    let on = |t: f32, key: u8| (t, Event::On { key, ch: 0, vel: 0.6 });
    let off = |t: f32, key: u8| (t, Event::Off { key, ch: 0, vel: 0.0 });
    let mut rig = bare().with(P::SLIDE, 0.12);
    let s = rig.play(&[on(0.0, 57), on(0.5, 69), off(0.6, 57), off(1.2, 69)], 1.3, None);
    let early = s.cut(0.505, 0.545);
    // On the way it is neither the old nor the new note.
    let way = (225..435).map(|f| f as f32).max_by(|a, b| early.tone(*a).total_cmp(&early.tone(*b))).unwrap_or(0.0);
    assert!((250.0..425.0).contains(&way), "it does not slide: {way}");
    assert!(cents(s.cut(0.9, 1.15).pitch_near(440.0), 440.0).abs() < 1.0);
    // Without a break in loudness.
    let quiet = (0..40).map(|k| s.cut(0.48 + 0.002 * k as f32, 0.49 + 0.002 * k as f32).rms()).fold(f32::MAX, f32::min);
    assert!(quiet > 0.4 * s.cut(0.3, 0.45).rms(), "there is a hole");
}

#[test]
fn accents_add_up() {
    // Three accents in a row climb: each finds the charge of the one before.
    let mut rig = runs(
        bare().with(P::HZ, 300.0).with(P::RES, 0.6).with(P::DEPTH, 0.3).with(P::ACCENT, 1.0).with(P::DECAY, 0.3),
        "0 0a 0a 0a . . . .",
    );
    let s = rig.note(36, 0.6, 1.0, 1.0);
    let bright: Vec<f32> = (0..4).map(|k| step(&s, k).brightness()).collect();
    let loud: Vec<f32> = (0..4).map(|k| to_db(step(&s, k).rms())).collect();
    assert!(bright[1] > 1.15 * bright[0] && bright[2] > bright[1] && bright[3] > bright[2], "{bright:?}");
    assert!(loud[1] > loud[0] + 1.5, "{loud:?}");
}

#[test]
fn hard_keys_are_accents() {
    // As in the box, the accent reaches the corner of the filter through the resonance knob, and
    // it is over after a fifth of a second.
    let at = |vel: f32| {
        bare()
            .with(P::HZ, 400.0)
            .with(P::RES, 0.7)
            .with(P::ACCENT, 1.0)
            .with(P::TOUCH, 0.0)
            .note(40, vel, 0.4, 0.4)
            .cut(0.0, 0.2)
            .brightness()
    };
    assert!(at(0.9) > 1.3 * at(0.7), "{} {}", at(0.9), at(0.7));
}

#[test]
fn patterns_play_what_is_written() {
    let mut rig = runs(bare().with(P::GATE, 0.5), "0 . 12 - 7x2 . 3s 5");
    let s = rig.note(45, 0.6, 1.02, 1.4);
    let is = |k: usize, note: f32| {
        let f = hz(45.0 + note);
        assert!(cents(step(&s, k).pitch_near(f), f).abs() < 12.0, "step {k}");
    };
    is(0, 0.0);
    assert!(step(&s, 1).cut(0.03, 0.11).peak() < 2e-3, "a rest is not silent");
    is(2, 12.0);
    // The bar holds the note over the whole step before.
    assert!(s.cut(0.34, 0.37).rms() > 0.5 * s.cut(0.27, 0.3).rms());
    // Twice in one step.
    let (a, gap, b) = (s.cut(0.505, 0.525).rms(), s.cut(0.553, 0.56).rms(), s.cut(0.568, 0.588).rms());
    assert!(a > 4.0 * gap && b > 4.0 * gap, "{a} {gap} {b}");
    // Sliding: no hole between the last two.
    assert!(s.cut(0.86, 0.89).rms() > 0.4 * s.cut(0.77, 0.8).rms());
    assert!(s.cut(1.2, 1.4).peak() < 2e-3, "it goes on after the key");
}

#[test]
fn every_step_can_be_accented_or_slid() {
    let play = |p: P| {
        let mut rig = runs(bare().with(P::HZ, 300.0).with(P::ACCENT, 1.0).with(P::GATE, 0.5).with(p, 1.0), "0 3 0 3 . . . .");
        rig.note(40, 0.6, 1.0, 1.0)
    };
    // `SEND` changes nothing in the sound, so it stands for the pattern as it is written.
    let (plain, accents, slides) = (play(P::SEND), play(P::ALL_ACCENT), play(P::ALL_SLIDE));
    assert!(step(&accents, 2).rms() > 1.2 * step(&plain, 2).rms());
    let hole = |s: &Sound| s.cut(0.215, 0.245).rms();
    assert!(hole(&slides) > 4.0 * hole(&plain), "{} {}", hole(&slides), hole(&plain));
}

#[test]
fn the_second_box_can_come_later() {
    // The first box stands at the left, the second at the right and two steps behind.
    let mut rig = runs(
        bare().with(P::TWO, 1.0).with(P::T_LAG, 2.0).with(P::APART, 1.0).with(P::T_LEVEL, 1.0).with(P::T_FINE, 0.0),
        "0 . . . . . . .",
    );
    let s = rig.note(45, 0.6, 0.9, 0.9);
    let side = |x: &[f32], k: usize| to_db(x[6000 * k + 400..6000 * k + 2600].iter().map(|y| y * y).sum::<f32>().sqrt() / 47.0);
    assert!(side(&s.l, 0) > side(&s.r, 0) + 10.0, "at first {} {}", side(&s.l, 0), side(&s.r, 0));
    assert!(side(&s.r, 2) > side(&s.l, 2) + 10.0, "later {} {}", side(&s.l, 2), side(&s.r, 2));
}

#[test]
fn notes_are_read_and_made() {
    let p = line::read("-5a . 12s 3x2%60 -");
    assert_eq!(
        p[..5 * FIELD],
        [
            1.0, -5.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 12.0, 0.0, 1.0, 1.0, 1.0, 1.0, 3.0, 0.0, 0.0, 0.6, 2.0, 2.0,
            0.0, 0.0, 0.0, 1.0, 1.0
        ]
    );
    for seed in 0..80 {
        for scale in 0..line::SCALES.len() {
            let w = line::Wish { scale, ..line::Wish::default() };
            let p = line::make(seed * 7919, 16, &w);
            assert!(
                p.len() == line::LEN && p.chunks(FIELD).take(16).filter(|s| s[GATE] == 1.0).count() >= 5,
                "seed {seed}, scale {scale}: too few notes"
            );
            for s in p.chunks(FIELD).filter(|s| s[GATE] == 1.0) {
                assert!(
                    (line::LOW..=line::HIGH).contains(&s[NOTE]) && line::SCALES[scale].1.contains(&(s[NOTE] as i32).rem_euclid(12)),
                    "seed {seed}, scale {scale}: note {}",
                    s[NOTE]
                );
            }
        }
    }
}

#[test]
fn dirt_keeps_the_level() {
    // The amount changes the colour, not much of the loudness.
    for kind in 1..super::DIRTS.len() {
        let at = |gain: f32| {
            to_db(bare().with(P::HZ, 900.0).with(P::DIRT, kind as f32).with(P::GAIN, gain).note(40, 0.6, 0.8, 0.8).cut(0.1, 0.8).rms())
        };
        let clean = to_db(bare().with(P::HZ, 900.0).note(40, 0.6, 0.8, 0.8).cut(0.1, 0.8).rms());
        for gain in [0.3, 0.6, 1.0] {
            assert!((at(gain) - clean).abs() < 9.0, "{} at {gain}: {:.1} instead of {clean:.1} dB", super::DIRTS[kind], at(gain));
        }
    }
}

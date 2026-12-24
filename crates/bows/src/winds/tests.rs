//! What Windwright promises.

use super::P::*;
use super::SPEC;
use super::kinds::{BAGPIPE, KINDS};
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

fn plain(kind: usize) -> Rig {
    Rig::new(&SPEC, 48_000.0)
        .with(KIND, kind as f32)
        .with(ROOM, 0.0)
        .with(VIBRATO, 0.0)
        .with(WILD, 0.0)
        .with(FROM_, 1.0)
        .with(AIR, 0.2)
        .with(DRONES, 0.0)
        .with(INHALE, 0.0)
}

fn cents(s: &Sound, from: f32, to: f32, wanted: f32) -> f32 {
    1200.0 * (s.cut(from, to).pitch_near(wanted) / wanted).log2()
}

#[test]
fn every_tube_is_in_tune_over_its_range() {
    let mut worst = (0.0f32, String::new());
    for (k, kind) in KINDS.iter().enumerate() {
        for key in (kind.low..=kind.top).step_by(4) {
            let s = plain(k).note(key, 0.65, 1.2, 1.3);
            let off = cents(&s, 0.65, 1.15, wright_dsp::hz(key as f32));
            assert!(s.cut(0.6, 1.1).rms() > 0.004, "{} is silent at {key}", kind.name);
            if off.abs() > worst.0.abs() {
                worst = (off, format!("{} {key}", kind.name));
            }
        }
    }
    println!("furthest from its pitch: {:.1} cents at {}", worst.0, worst.1);
    assert!(worst.0.abs() < 6.0, "{} cents at {}", worst.0, worst.1);
}

#[test]
fn a_clarinet_has_odd_partials_and_a_saxophone_all() {
    let partial = |kind: usize, key: u8, n: f32| {
        let s = plain(kind).note(key, 0.7, 1.2, 1.3).cut(0.6, 1.1);
        s.tone(wright_dsp::hz(key as f32) * n)
    };
    assert!(partial(9, 52, 3.0) > partial(9, 52, 2.0) + 10.0);
    assert!((partial(15, 56, 3.0) - partial(15, 56, 2.0)).abs() < 14.0);
}

#[test]
fn loud_is_brighter_and_louder() {
    for (k, kind) in KINDS.iter().enumerate().filter(|k| k.0 != BAGPIPE) {
        let key = kind.low + 10;
        let soft = plain(k).note(key, 0.15, 1.2, 1.3).cut(0.6, 1.1);
        let loud = plain(k).note(key, 1.0, 1.2, 1.3).cut(0.6, 1.1);
        assert!(loud.rms() > 3.0 * soft.rms(), "{}: {} and {}", kind.name, soft.rms(), loud.rms());
        // The air is left out for the colour: `brightness` weighs every line of the spectrum alike,
        // so that a hiss 45 dB below a soft flute counts as much as its tone. The tone is meant.
        let dry = |v: f32| plain(k).with(AIR, 0.0).note(key, v, 1.2, 1.3).cut(0.6, 1.1).brightness();
        let (soft, loud) = (dry(0.15), dry(1.0));
        assert!(loud > 1.1 * soft, "{}: {soft} and {loud}", kind.name);
    }
}

#[test]
fn overblowing_jumps() {
    let s = plain(0).with(OVER, 0.8).note(62, 0.8, 1.2, 1.3).cut(0.6, 1.1);
    assert!(s.tone(587.33) > s.tone(293.66) + 6.0, "{} {}", s.tone(587.33), s.tone(293.66));
}

#[test]
fn slurred_notes_have_no_hole() {
    for kind in [0, 9, 11, 16] {
        let on = |key| Event::On { key, ch: 0, vel: 0.6 };
        let off = |key| Event::Off { key, ch: 0, vel: 0.5 };
        let s = plain(kind).with(VOICES_, 1.0).play(&[(0.0, on(65)), (0.6, on(69)), (0.65, off(65)), (1.2, off(69))], 1.3, None);
        let before = s.cut(0.4, 0.58).rms();
        let least = (0..10).map(|k| s.cut(0.60 + 0.02 * k as f32, 0.62 + 0.02 * k as f32).rms()).fold(f32::MAX, f32::min);
        assert!(least > 0.2 * before, "{}: {before} and {least}", KINDS[kind].name);
        assert!(cents(&s, 0.85, 1.15, 440.0).abs() < 8.0, "{}", KINDS[kind].name);
    }
}

//! What Stringwright promises.

use super::P::{self, *};
use super::SPEC;
use super::parts::{KINDS, NAMES};
use wright_core::Event;
use wright_core::common::C;
use wright_core::harness::{Rig, Sound};

/// One player close by, without vibrato, room and feeling.
fn plain(kind: usize) -> Rig {
    Rig::new(&SPEC, 48_000.0)
        .with(KIND, kind as f32)
        .with(ROOM, 0.0)
        .with(DISTANCE, 0.0)
        .with(VIBRATO, 0.0)
        .with(WILD, 0.0)
        .with(FROM_, 1.0)
        .with(SYMPATHY, 0.0)
        .with(P::NOISE, 0.2)
}

fn cents(sound: &Sound, from: f32, to: f32, wanted: f32) -> f32 {
    1200.0 * (sound.cut(from, to).pitch_near(wanted) / wanted).log2()
}

fn on(key: u8, vel: f32) -> Event {
    Event::On { key, ch: 0, vel }
}

fn off(key: u8) -> Event {
    Event::Off { key, ch: 0, vel: 0.5 }
}

/// A quarter of the instruments, so that the tests run side by side.
fn in_tune(share: usize) {
    let mut worst = (0.0f32, String::new());
    for (k, kind) in KINDS.iter().enumerate().filter(|(k, _)| k % 4 == share) {
        let low = kind.strings[0].max(21);
        for key in (low..=kind.top).step_by(6) {
            let f = wright_dsp::hz(key as f32);
            let s = plain(k).note(key, 0.65, 1.3, 1.35);
            let off = cents(&s, 0.7, 1.25, f);
            if off.abs() > worst.0.abs() {
                worst = (off, format!("{} {key}", NAMES[k]));
            }
        }
    }
    println!("furthest from its pitch: {:.1} cents at {}", worst.0, worst.1);
    assert!(worst.0.abs() < 6.0, "{} cents at {}", worst.0, worst.1);
}

#[test]
fn everybody_is_in_tune_1() {
    in_tune(0);
}

#[test]
fn everybody_is_in_tune_2() {
    in_tune(1);
}

#[test]
fn everybody_is_in_tune_3() {
    in_tune(2);
}

#[test]
fn everybody_is_in_tune_4() {
    in_tune(3);
}

#[test]
fn soft_and_loud_are_far_apart_and_loud_is_brighter() {
    for kind in 0..4 {
        let key = KINDS[kind].strings[1] + 3;
        let soft = plain(kind).note(key, 0.15, 1.2, 1.3).cut(0.6, 1.2);
        let loud = plain(kind).note(key, 1.0, 1.2, 1.3).cut(0.6, 1.2);
        let span = 20.0 * (loud.rms() / soft.rms()).log10();
        println!("{}: {span:.1} dB, {:.0} Hz and {:.0} Hz", NAMES[kind], soft.brightness(), loud.brightness());
        assert!(span > 12.0, "{} only {span} dB", NAMES[kind]);
        assert!(loud.brightness() > soft.brightness() * 1.12, "{} is not brighter", NAMES[kind]);
    }
}

#[test]
fn a_line_is_joined_and_plucks_die_away() {
    let mut rig = plain(0).with(VOICES_, 1.0).with(GLIDE, 0.2);
    let s = rig.play(&[(0.0, on(69, 0.6)), (0.7, on(74, 0.6)), (0.75, off(69)), (1.4, off(74))], 1.5, None);
    let before = s.cut(0.45, 0.65).rms();
    let mut least = f32::MAX;
    for k in 0..10 {
        least = least.min(s.cut(0.68 + 0.02 * k as f32, 0.70 + 0.02 * k as f32).rms());
    }
    assert!(least > before * 0.25, "a hole of {:.1} dB between two notes", 20.0 * (least / before).log10());
    let off = cents(&s, 1.0, 1.35, 587.33);
    assert!(off.abs() < 6.0, "{off:.1} cents after a slide");
    let p = plain(0).with(STROKE, 7.0).note(62, 0.7, 1.5, 1.6);
    assert!(p.cut(0.0, 0.1).rms() > 6.0 * p.cut(0.9, 1.1).rms());
}

#[test]
fn a_harmonic_sounds_an_octave_higher() {
    let s = plain(0).with(HARMONIC, 1.0).note(62, 0.5, 1.2, 1.3).cut(0.6, 1.2);
    assert!(s.tone(587.33) > s.tone(293.66) + 20.0);
}

#[test]
fn key_switches_choose_the_stroke() {
    let mut rig = plain(2).with(SWITCH, 1.0);
    let base = crate::player::switch_base(1).unwrap_or(24);
    let s = rig.play(&[(0.0, on(base + 5, 0.7)), (0.05, off(base + 5)), (0.1, on(50, 0.7)), (1.4, off(50))], 1.5, None);
    assert!(s.cut(0.1, 0.2).rms() > 5.0 * s.cut(1.1, 1.3).rms(), "it should have been plucked");
}

#[test]
fn a_section_is_wider_and_less_even_than_one() {
    let one = plain(0).note(69, 0.6, 1.5, 1.6).cut(0.6, 1.4);
    let many = plain(0).with(GROUP, 1.0).with(PLAYERS, 12.0).note(69, 0.6, 1.5, 1.6).cut(0.6, 1.4);
    let side = |s: &Sound| {
        let (mut m, mut d) = (0.0, 1e-9);
        for (l, r) in s.l.iter().zip(&s.r) {
            m += (l + r) * (l + r);
            d += (l - r) * (l - r);
        }
        d / m
    };
    println!("side to middle: one {:.3}, twelve {:.3}", side(&one), side(&many));
    assert!(side(&many) > 2.0 * side(&one));
}

#[test]
fn the_orchestra_plays_over_all_keys() {
    let mut rig = Rig::new(&SPEC, 48_000.0).with(GROUP, 4.0).common(C::REVERB, 0.0);
    for key in [28u8, 40, 52, 64, 76, 88, 98] {
        let s = rig.note(key, 0.6, 0.7, 0.9);
        assert!(s.cut(0.3, 0.7).rms() > 0.01, "{key} is silent");
    }
}

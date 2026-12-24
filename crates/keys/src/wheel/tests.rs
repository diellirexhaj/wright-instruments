//! What Wheelwright promises.

use super::P::*;
use super::{HORN_SPEED, SPEC, sounds};
use wright_core::Event;
use wright_core::harness::{Rig, check};

/// The generator alone: no speaker, no valves, nothing old, no click.
fn bare(bars: &str) -> Rig {
    let quiet = [ROTOR, CABINET, DRIVE, MOTOR, LEAK, HUM, AGE, CLICK, CLICK_OFF, STAGGER, ROB];
    let rig = quiet.iter().fold(Rig::new(&SPEC, 48_000.0), |r, p| r.with(*p, 0.0));
    bars.bytes().enumerate().fold(rig, |r, (k, c)| r.with(U1 as usize + k, (c - b'0') as f32))
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!(sounds::all().len() >= 60);
}

#[test]
fn every_drawbar_adds_its_own_wheel() {
    let f = wright_dsp::hz(48.0);
    for (k, ratio) in [0.5f32, 1.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0].into_iter().enumerate() {
        let bars: String = (0..9).map(|j| if j == k { '8' } else { '0' }).collect();
        let got = bare(&bars).note(48, 0.8, 1.0, 1.0).cut(0.2, 0.9).pitch_near(f * ratio);
        // The twelve notes are tempered, so the fifth harmonic is 14 cents too high.
        let cents = 1200.0 * (got / (f * ratio)).log2();
        assert!(cents.abs() < if k == 6 { 17.0 } else { 5.0 }, "drawbar {k}: {cents:.1} cents");
    }
}

#[test]
fn each_step_of_a_drawbar_is_three_decibels() {
    let level = |n: char| wright_dsp::to_db(bare(&format!("00{n}000000")).note(60, 0.8, 0.8, 0.8).cut(0.2, 0.7).rms());
    assert!((level('8') - level('6') - 6.0).abs() < 0.7, "{}", level('8') - level('6'));
    assert!((level('8') - level('4') - 12.0).abs() < 1.0);
}

#[test]
fn percussion_sounds_only_after_all_keys_were_up() {
    let third = 3.0 * wright_dsp::hz(60.0);
    let keys = [
        (0.0, Event::On { key: 60, ch: 0, vel: 0.8 }),
        (0.5, Event::On { key: 72, ch: 0, vel: 0.8 }),
        (1.0, Event::Off { key: 60, ch: 0, vel: 0.5 }),
        (1.0, Event::Off { key: 72, ch: 0, vel: 0.5 }),
        (1.2, Event::On { key: 60, ch: 0, vel: 0.8 }),
    ];
    let s = bare("008000000").with(PERC, 1.0).play(&keys, 1.6, None);
    let first = s.cut(0.02, 0.12).tone(third);
    let second = s.cut(0.52, 0.62).tone(2.0 * third);
    let again = s.cut(1.22, 1.32).tone(third);
    assert!(first > second + 15.0 && (first - again).abs() < 3.0, "{first:.1} {second:.1} {again:.1}");
    // And it dies away while the drawbars go on.
    assert!(first > s.cut(0.4, 0.5).tone(third) + 10.0);
}

#[test]
fn contacts_click_when_asked_to() {
    let click = |amount: f32| bare("888888888").with(CLICK, amount).with(STAGGER, 0.4).note(48, 0.9, 0.3, 0.3).cut(0.0, 0.03).tone(9000.0);
    assert!(click(1.0) > click(0.0) + 6.0, "{} and {}", click(1.0), click(0.0));
}

#[test]
fn old_wheels_leak() {
    let near = wright_dsp::hz(61.0);
    let level = |leak: f32| bare("008000000").with(LEAK, leak).note(60, 0.8, 1.0, 1.0).cut(0.2, 0.9).tone(near);
    assert!(level(1.0) > level(0.0) + 20.0, "{} and {}", level(1.0), level(0.0));
}

#[test]
fn the_scanner_bends_the_pitch_and_the_chorus_beats() {
    let s = bare("008000000").with(VIB_UP, 1.0).with(VIB, 2.0).note(72, 0.8, 1.2, 1.2);
    let pitches: Vec<f32> = (0..60).map(|k| s.cut(0.3 + 0.01 * k as f32, 0.33 + 0.01 * k as f32).pitch_near(523.25)).collect();
    let (low, high) = pitches.iter().fold((9e9f32, 0f32), |(l, h), p| (l.min(*p), h.max(*p)));
    let cents = 1200.0 * (high / low).log2();
    assert!((20.0..120.0).contains(&cents), "{cents} cents");
}

#[test]
fn the_horn_takes_its_time() {
    let mut rig = Rig::new(&SPEC, 48_000.0).with(TURN, 1.0);
    rig.play(&[(0.0, Event::On { key: 60, ch: 0, vel: 0.8 })], 0.3, None);
    let slow = rig.shared.probe[HORN_SPEED].get();
    let mut rig = rig.with(TURN, 2.0);
    rig.play(&[], 0.3, None);
    let middle = rig.shared.probe[HORN_SPEED].get();
    rig.play(&[], 4.0, None);
    let fast = rig.shared.probe[HORN_SPEED].get();
    assert!(slow < 1.0 && middle > slow + 0.5 && middle < fast - 0.5 && fast > 6.0, "{slow} {middle} {fast}");
}

#[test]
fn a_split_gives_the_left_hand_its_own_manual() {
    let rig = || bare("000080000").with(L3, 8.0).with(L4, 0.0).with(PLAY, 1.0).with(SPLIT, 60.0).with(LOWER_UP, 1.0);
    let f = wright_dsp::hz(48.0);
    let left = rig().note(48, 0.8, 0.8, 0.8).cut(0.2, 0.7);
    assert!(left.tone(2.0 * f) > left.tone(3.0 * f) + 20.0);
    let right = rig().note(72, 0.8, 0.8, 0.8).cut(0.2, 0.7);
    assert!(right.tone(12.0 * f) > right.tone(4.0 * f) + 20.0);
}

//! What Choirwright promises.

use super::P::*;
use super::kinds::KINDS;
use super::{SPEC, speech};
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

/// One singer in a dry room on the vowel of the pad.
fn plain(kind: usize) -> Rig {
    Rig::new(&SPEC, 48_000.0)
        .with(GROUP, 0.0)
        .with(KIND, kind as f32)
        .with(STEP, 0.0)
        .with(ROOM, 0.0)
        .with(VIBRATO, 0.0)
        .with(WILD, 0.0)
        .with(FROM_, 1.0)
        .with(SCOOP, 0.0)
        .with(OPENS, 0.0)
        .with(BREATH, 0.0)
        .with(ATTACK, 0.1)
}

fn on(key: u8, vel: f32) -> Event {
    Event::On { key, ch: 0, vel }
}

fn off(key: u8) -> Event {
    Event::Off { key, ch: 0, vel: 0.5 }
}

fn cents(s: &Sound, wanted: f32) -> f32 {
    1200.0 * (s.pitch_near(wanted) / wanted).log2()
}

#[test]
fn every_voice_is_in_tune_over_its_range() {
    let mut worst = (0.0f32, String::new());
    for (k, kind) in KINDS.iter().enumerate() {
        for key in (kind.low..=kind.top).step_by(4) {
            let s = plain(k).note(key, 0.6, 1.0, 1.0).cut(0.3, 0.95);
            let off = cents(&s, wright_dsp::hz(key as f32));
            assert!(s.rms() > 0.004, "{} is silent at {key}", kind.name);
            if off.abs() > worst.0.abs() {
                worst = (off, format!("{} {key}", kind.name));
            }
        }
    }
    println!("furthest from its pitch: {:.1} cents at {}", worst.0, worst.1);
    assert!(worst.0.abs() < 5.0, "{} cents at {}", worst.0, worst.1);
}

/// Loudest partial near a frequency, compared with one elsewhere.
fn hill(s: &Sound, f0: f32, from: f32, to: f32) -> f32 {
    let mut best = f32::MIN;
    let mut k = (from / f0).ceil();
    while k * f0 <= to {
        best = best.max(s.tone(k * f0));
        k += 1.0;
    }
    best
}

/// The formants of a sung tenor: "a" near 650 and 1080 Hz, "i" near 290 and 1870 Hz, "u" near 350
/// and 600 Hz (tables of sung vowels from IRCAM).
#[test]
fn vowels_have_their_formants() {
    let f0 = wright_dsp::hz(45.0);
    let sing = |x: f32, y: f32| plain(3).with(TONGUE, x).with(JAW, y).note(45, 0.6, 1.0, 1.0).cut(0.4, 0.95);
    let (a, i, u) = (sing(0.25, 0.92), sing(1.0, 0.0), sing(0.0, 0.10));
    assert!(hill(&a, f0, 550.0, 800.0) > hill(&a, f0, 200.0, 400.0) + 3.0, "a");
    assert!(hill(&a, f0, 950.0, 1250.0) > hill(&a, f0, 1500.0, 2000.0) + 8.0, "a");
    assert!(hill(&i, f0, 1700.0, 2100.0) > hill(&i, f0, 800.0, 1200.0) + 8.0, "i");
    assert!(hill(&u, f0, 200.0, 700.0) > hill(&u, f0, 1500.0, 2200.0) + 25.0, "u");
}

#[test]
fn words_are_sung_syllable_by_syllable() {
    let mut rig = plain(3).with(STEP, 1.0).with(VOICES_, 0.0);
    rig.shared.set_array("words", speech::read("sa mi"));
    let s = rig.play(&[(0.0, on(57, 0.7)), (0.6, off(57)), (0.7, on(57, 0.7)), (1.3, off(57))], 1.6, None);
    // "s" is hiss far above the voice; "m" is not.
    let high = |a: f32, b: f32| s.cut(a, b).brightness();
    println!("s {:.0} Hz, a {:.0} Hz, m {:.0} Hz, i {:.0} Hz", high(0.02, 0.09), high(0.3, 0.5), high(0.72, 0.77), high(0.95, 1.2));
    assert!(high(0.02, 0.09) > 4500.0);
    assert!(high(0.3, 0.5) < 2500.0);
    assert!(high(0.72, 0.77) < 1500.0);
    let f0 = wright_dsp::hz(57.0);
    let (a, i) = (s.cut(0.3, 0.55), s.cut(1.0, 1.25));
    assert!(hill(&i, f0, 1700.0, 2100.0) - hill(&i, f0, 600.0, 1100.0) > hill(&a, f0, 1700.0, 2100.0) - hill(&a, f0, 600.0, 1100.0) + 15.0);
}

#[test]
fn an_overtone_singer_whistles_the_partial_that_was_chosen() {
    let f0 = wright_dsp::hz(45.0);
    for n in [6.0f32, 9.0, 12.0] {
        let s = plain(4).with(OVER, 1.0).with(OVER_N, n).with(EVEN, 0.0).note(45, 0.7, 1.0, 1.0).cut(0.4, 0.95);
        let whistle = s.tone(n * f0);
        for near in [n - 2.0, n - 1.0, n + 1.0, n + 2.0] {
            assert!(whistle > s.tone(near * f0) + 12.0, "partial {n} against {near}");
        }
    }
}

#[test]
fn a_line_is_joined_without_a_gap() {
    let mut rig = plain(0).with(VOICES_, 1.0).with(GLIDE, 0.3);
    let s = rig.play(&[(0.0, on(69, 0.6)), (0.7, on(74, 0.6)), (0.75, off(69)), (1.4, off(74))], 1.5, None);
    let before = s.cut(0.4, 0.65).rms();
    for k in 0..12 {
        let at = 0.66 + 0.02 * k as f32;
        assert!(s.cut(at, at + 0.02).rms() > 0.4 * before, "a hole at {at}");
    }
    assert!(cents(&s.cut(1.0, 1.35), 587.33).abs() < 6.0);
}

#[test]
fn a_choir_is_many() {
    let one = plain(0).note(69, 0.6, 2.0, 2.0).cut(0.6, 1.9);
    let many = plain(0).with(GROUP, 1.0).with(SINGERS, 40.0).note(69, 0.6, 2.0, 2.0).cut(0.6, 1.9);
    let side = |s: &Sound| {
        let (mut m, mut d) = (0.0, 1e-9);
        for (l, r) in s.l.iter().zip(&s.r) {
            m += (l + r) * (l + r);
            d += (l - r) * (l - r);
        }
        d / m
    };
    println!("side to middle: one {:.3}, forty {:.3}", side(&one), side(&many));
    assert!(side(&many) > 10.0 * side(&one) + 0.01);
}

#[test]
fn all_groups_sing_everywhere() {
    for group in 0..super::kinds::GROUPS.len() {
        let mut rig = Rig::new(&SPEC, 48_000.0).with(GROUP, group as f32).with(STEP, 0.0);
        for key in [36u8, 48, 60, 72, 84] {
            assert!(rig.note(key, 0.6, 0.6, 0.8).cut(0.3, 0.6).rms() > 0.008, "group {group}, key {key}");
        }
    }
}

//! What Windwright promises.

use super::P::*;
use super::SPEC;
use super::kinds::*;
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
            // Two pipes stand on both sides of the key: what is heard lies between them.
            let off = off.signum() * (off.abs() - 0.5 * kind.twin).max(0.0);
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
    for (k, kind) in KINDS.iter().enumerate().filter(|k| !k.1.steady) {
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

/// Partials above 4 kHz, in dB below the whole tone.
fn top(kind: usize, key: u8, set: &[(super::P, f32)]) -> f32 {
    let mut r = plain(kind).with(AIR, 0.0);
    for (p, x) in set {
        r = r.with(*p, *x);
    }
    let s = r.note(key, 0.7, 1.2, 1.3).cut(0.6, 1.1);
    let hz = wright_dsp::hz(key as f32);
    let level = |lo: f32, hi: f32| {
        (1..60).map(|n| n as f32 * hz).filter(|f| (lo..hi).contains(f)).map(|f| 10f32.powf(0.1 * s.tone(f))).sum::<f32>()
    };
    10.0 * (level(4000.0, 14_000.0) / level(20.0, 14_000.0)).log10()
}

#[test]
fn paper_buzzes_and_a_zurna_is_shrill() {
    let (dizi, flute, bansuri) = (top(DIZI, 74, &[]), top(0, 74, &[]), top(BANSURI, 74, &[]));
    let (zurna, duduk, oboe) = (top(ZURNA, 74, &[]), top(19, 74, &[]), top(11, 74, &[]));
    println!("above 4 kHz: dizi {dizi:.1}, flute {flute:.1}, bansuri {bansuri:.1}, zurna {zurna:.1}, oboe {oboe:.1}, duduk {duduk:.1} dB");
    assert!(dizi > flute + 8.0 && flute > bansuri);
    assert!(zurna > oboe + 3.0 && oboe > duduk + 6.0);
}

/// The two pipes of a pair beat, and one pipe does not.
#[test]
fn two_pipes_beat() {
    let deep = |kind: usize| {
        let s = plain(kind).note(69, 0.7, 2.2, 2.3);
        let all: Vec<f32> = (0..60).map(|k| s.cut(0.6 + 0.025 * k as f32, 0.625 + 0.025 * k as f32).rms()).collect();
        20.0 * (all.iter().fold(0f32, |a, x| a.max(*x)) / all.iter().fold(f32::MAX, |a, x| a.min(*x))).log10()
    };
    println!("beating: {:.1} dB, clarinet {:.1} dB", deep(MIJWIZ), deep(9));
    assert!(deep(MIJWIZ) > 6.0 && deep(9) < 2.0);
}

/// Drones sound where the table says, and stop with the last note.
#[test]
fn drones_sound_along() {
    for (kind, key, drones) in [(BAGPIPE, 69, &[57.0, 45.0][..]), (GAIDA, 69, &[45.0]), (UILLEANN, 69, &[50.0, 38.0])] {
        let with = plain(kind).with(DRONES, 0.8).note(key, 0.7, 1.5, 3.5);
        let without = plain(kind).note(key, 0.7, 1.5, 3.5);
        for d in drones {
            let hz = wright_dsp::hz(*d);
            assert!(with.cut(0.6, 1.4).tone(hz) > without.cut(0.6, 1.4).tone(hz) + 20.0, "{} {d}", KINDS[kind].name);
            let near = 1200.0 * (with.cut(0.6, 1.4).pitch_near(hz) / hz).log2();
            println!("{} {d}: {near:.1} cents", KINDS[kind].name);
        }
        assert!(with.cut(3.2, 3.5).peak() < 1e-4, "{} goes on", KINDS[kind].name);
    }
}

/// The little notes come first, then the tone stands on its own key; quick notes go without.
#[test]
fn fingers_add_little_notes() {
    for kind in [KAVAL, ZURNA, CLARINET_G] {
        // At this speed a little note lasts 0.14 s.
        let play = |trill: f32| plain(kind).with(TRILL, trill).with(TRILL_RATE, 3.0).note(69, 0.7, 1.4, 1.5);
        for (trill, from, to, half) in
            [(6.0, 0.05, 0.13, 2.0), (7.0, 0.05, 0.13, -2.0), (8.0, 0.17, 0.27, 2.0), (9.0, 0.31, 0.41, -1.0), (11.0, 0.70, 0.82, -2.0)]
        {
            let s = play(trill);
            let little = cents(&s, from, to, 440.0 * (half / 12.0f32).exp2());
            let stands = cents(&s, 1.0, 1.35, 440.0);
            assert!(little.abs() < 45.0, "{} {trill}: {little} cents off", KINDS[kind].name);
            assert!(stands.abs() < 8.0, "{} {trill}: stands {stands} cents off", KINDS[kind].name);
        }
    }
    let run: Vec<_> = (0..12)
        .flat_map(|k| {
            let (t, key) = (0.1 * k as f32, 69 + 2 * (k % 2) as u8);
            [(t, Event::On { key, ch: 0, vel: 0.7 }), (t + 0.09, Event::Off { key, ch: 0, vel: 0.5 })]
        })
        .collect();
    let of = |trill: f32| plain(KAVAL).with(TRILL, trill).play(&run, 1.3, None).cut(1.01, 1.09);
    let (with, without) = (of(6.0), of(0.0));
    assert!((with.pitch_near(440.0) / without.pitch_near(440.0) - 1.0).abs() < 0.01);
}

/// Every new instrument has at least five sounds and every sound its own name; none is silent,
/// none has a constant part, and all of them end.
#[test]
fn sounds_of_the_world() {
    let all = (SPEC.presets)();
    let names: std::collections::HashSet<_> = all.iter().map(|p| &p.name).collect();
    assert_eq!(names.len(), all.len());
    for (k, kind) in KINDS.iter().enumerate().skip(NEY) {
        let with = all.iter().filter(|p| p.values.iter().rev().find(|v| v.0 == KIND as usize).is_some_and(|v| v.1 == k as f32));
        assert!(with.count() >= 6, "{}", kind.name);
    }
    let mut bad = Vec::new();
    for p in all.iter().filter(|p| super::world::MORE.iter().any(|b| b.0 == p.bank)) {
        let s = Rig::new(&SPEC, 48_000.0).load(p).note(69, 0.7, 0.8, 1.0);
        let mean = s.mono().iter().sum::<f64>() / s.l.len() as f64;
        if !(0.02..0.9).contains(&s.rms()) || mean.abs() > 0.002 {
            bad.push(format!("{}: {} and {mean}", p.name, s.rms()));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

//! What Spoolwright promises, measured.

use super::P::*;
use super::{DEFS, SPEC, show, takes::TAKES};
use wright_core::harness::{Rig, Sound, check};
use wright_core::{Event, common::C};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

fn on(at: f32, key: u8) -> (f32, Event) {
    (at, Event::On { key, ch: 0, vel: 0.8 })
}

fn off(at: f32, key: u8) -> (f32, Event) {
    (at, Event::Off { key, ch: 0, vel: 0.5 })
}

/// A machine without any faults.
fn new() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(WOW, 0.0)
        .with(FLUT, 0.0)
        .with(SAG, 0.0)
        .with(CROSS, 0.0)
        .with(HOLES, 0.0)
        .with(SPLICE, 0.0)
        .with(UNEVEN, 0.0)
        .with(HISS, 0.0)
        .with(HUM, 0.0)
        .with(MECH, 0.0)
        .with(SPREAD, 0.0)
}

fn level(s: &Sound, a: f32, b: f32) -> f32 {
    to_db(s.cut(a, b).rms())
}

#[test]
fn all_sounds_are_sound() {
    check(&SPEC);
}

#[test]
fn forty_sets_of_tapes_are_equally_loud() {
    let mut bad = Vec::new();
    for (k, t) in TAKES.iter().enumerate() {
        let mut all = 0.0;
        for key in [48, 60, 72] {
            let s = new().with(A, k as f32).play(&[on(0.0, key)], 2.0, None);
            all += to_db(s.cut(0.1, 1.6).rms()) / 3.0;
        }
        println!("{:<26} {all:6.1} dB, trim {:+.1}", t.name, t.trim - 26.0 - all);
        if (all + 26.0).abs() > 1.5 {
            bad.push(t.name);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn every_set_is_in_tune() {
    for (k, t) in TAKES.iter().enumerate() {
        if ["Whispering", "Swarm of bees"].contains(&t.name) {
            continue;
        }
        let s = new().with(A, k as f32).play(&[on(0.0, 60)], 3.0, None).cut(0.8, 3.0);
        let apart: f32 = t.groups[0].apart;
        let want = 261.626 * (apart / 12.0).exp2();
        let got = s.pitch_near(want);
        let cents = 1200.0 * (got / want).log2();
        assert!(cents.abs() < 22.0, "{}: {cents:+.0} cents", t.name);
    }
}

#[test]
fn the_tape_ends_and_the_spring_needs_its_time() {
    let r = || new().with(LENGTH, 2.0).with(REWIND, 1.0).with(START, 0.0);
    let s = r().play(&[on(0.0, 60)], 3.0, None);
    assert!(level(&s, 1.2, 1.8) > -40.0 && level(&s, 2.2, 3.0) < -90.0, "{} {}", level(&s, 1.2, 1.8), level(&s, 2.2, 3.0));
    // Pressed again before the tape is back, only the rest is left.
    let again = |at: f32| {
        let s = r().play(&[on(0.0, 60), off(1.6, 60), on(at, 60)], 5.0, None);
        let first = (at * RATE) as usize;
        let last = s.l.iter().rposition(|x| x.abs() > 1e-3).unwrap();
        (last - first) as f32 / RATE
    };
    let (soon, late) = (again(1.9), again(2.9));
    assert!((soon - 1.0).abs() < 0.25, "{soon}");
    assert!((late - 2.0).abs() < 0.15, "{late}");
    let s = r().with(ENDLESS, 1.0).play(&[on(0.0, 60)], 6.0, None);
    assert!(level(&s, 5.0, 6.0) > -40.0);
}

#[test]
fn half_speed_is_an_octave_lower_and_twice_as_long() {
    let last = |speed: f32| {
        let s = new().with(LENGTH, 2.0).with(START, 0.0).with(SPEED, speed).play(&[on(0.0, 69)], 5.0, None);
        (s.l.iter().rposition(|x| x.abs() > 1e-3).unwrap() as f32 / RATE, s.cut(0.5, 1.9).pitch_near(if speed == 1.0 { 220.0 } else { 440.0 }))
    };
    let ((plain, a), (slow, b)) = (last(2.0), last(1.0));
    assert!((plain - 2.0).abs() < 0.1 && (slow - 4.0).abs() < 0.15, "{plain} {slow}");
    assert!((a / b - 2.0).abs() < 0.02, "{a} {b}");
}

#[test]
fn a_slow_start_rises_from_below() {
    let s = new().with(A, 26.0).with(START, 0.8).play(&[on(0.0, 69)], 2.5, None);
    let early = s.cut(0.10, 0.22).pitch_near(180.0);
    let late = s.cut(1.8, 2.4).pitch_near(440.0);
    assert!(early < 330.0 && (late - 440.0).abs() < 4.0, "{early} {late}");
}

#[test]
fn wow_moves_the_pitch_as_far_as_it_says() {
    // Church organ: no vibrato of its own.
    let organ = TAKES.iter().position(|t| t.name == "Church organ").unwrap() as f32;
    let far = |cents: f32| {
        let s = new().with(A, organ).with(WOW, cents).with(WOW_RATE, 0.5).play(&[on(0.0, 69)], 8.0, None);
        let all: Vec<f32> = (4..38).map(|k| 1200.0 * (s.cut(k as f32 * 0.2, k as f32 * 0.2 + 0.2).pitch_near(440.0) / 440.0).log2()).collect();
        all.iter().fold(f32::MIN, |a, b| a.max(*b)) - all.iter().fold(f32::MAX, |a, b| a.min(*b))
    };
    let (still, moved) = (far(0.0), far(30.0));
    assert!(still < 7.0, "{still}");
    assert!((35.0..95.0).contains(&moved), "{moved}");
}

#[test]
fn many_keys_tire_the_motor() {
    let organ = TAKES.iter().position(|t| t.name == "Church organ").unwrap() as f32;
    let pitch = |more: bool| {
        let mut all = vec![on(0.0, 69)];
        if more {
            all.extend([45, 47, 48, 50, 52, 53].map(|k| on(0.0, k)));
        }
        new().with(A, organ).with(BED, 1.0).with(SAG, 1.0).play(&all, 3.0, None).cut(1.0, 3.0).pitch_near(440.0)
    };
    let cents = 1200.0 * (pitch(true) / pitch(false)).log2();
    assert!((-90.0..-40.0).contains(&cents), "{cents}");
}

#[test]
fn a_key_always_starts_in_the_same_way() {
    let r = || Rig::new(&SPEC, RATE).with(HISS, 0.0).with(MECH, 0.0).with(WOW, 0.0).with(FLUT, 0.0).with(REWIND, 0.0).with(FLUT, 0.0);
    let s = r().play(&[on(0.0, 64), off(1.0, 64), on(2.0, 64)], 3.0, None);
    let (a, b) = (s.cut(0.0, 0.8), s.cut(2.0, 2.8));
    let apart: f32 = a.l.iter().zip(&b.l).map(|(x, y)| (x - y).powi(2)).sum::<f32>().sqrt() / a.l.iter().map(|x| x * x).sum::<f32>().sqrt();
    assert!(apart < 0.05, "{apart}");
}

#[test]
fn backwards_grows_instead_of_falling() {
    let guitar = TAKES.iter().position(|t| t.name == "Nylon guitar").unwrap() as f32;
    let s = new().with(A, guitar).with(BACK, 1.0).with(LENGTH, 1.5).play(&[on(0.0, 60)], 1.6, None);
    assert!(level(&s, 1.1, 1.45) > level(&s, 0.1, 0.4) + 12.0);
}

#[test]
fn the_head_goes_from_track_to_track_without_a_hole() {
    let flute = TAKES.iter().position(|t| t.name == "Three flutes").unwrap() as f32;
    let choir = TAKES.iter().position(|t| t.name == "Mixed choir").unwrap() as f32;
    let at = |head: f32| {
        let s = new().with(A, flute).with(B, choir).with(HEAD, head).play(&[on(0.0, 60)], 3.0, None).cut(0.8, 3.0);
        (to_db(s.rms()), s.brightness())
    };
    let all: Vec<_> = [0.0, 0.25, 0.5, 0.75, 1.0].map(at).into();
    let levels: Vec<f32> = all.iter().map(|x| x.0).collect();
    let (low, high) = (levels.iter().fold(f32::MAX, |a, b| a.min(*b)), levels.iter().fold(f32::MIN, |a, b| a.max(*b)));
    assert!(high - low < 5.0, "{levels:?}");
    assert!(all[4].1 > 1.3 * all[0].1, "{all:?}");
}

#[test]
fn silence_after_the_last_note() {
    let mut r = Rig::new(&SPEC, RATE).with(HISS, 1.0).with(HUM, 1.0);
    for c in [C::REVERB, C::DELAY, C::CHORUS] {
        let at = r.run.common(c);
        r.run.set_plain(at, 0.0);
    }
    let s = r.play(&[on(0.0, 60), off(0.5, 60)], 4.0, None);
    assert!(level(&s, 0.7, 1.0) > -75.0, "the machine still runs: {}", level(&s, 0.7, 1.0));
    assert!(s.cut(3.0, 4.0).peak() < 1e-4, "{}", s.cut(3.0, 4.0).peak());
}

#[test]
fn the_window_sees_the_tapes_move() {
    let mut r = new();
    r.play(&[on(0.0, 60)], 2.0, None);
    let run = r.shared.probe[show::RUN + 60].get();
    assert!((run - 0.25).abs() < 0.02, "{run}");
    r.play(&[off(0.0, 60)], 0.25, None);
    let run = r.shared.probe[show::RUN + 60].get();
    assert!(run < 0.2, "the spring pulls it back: {run}");
}

#[test]
fn names_of_all_parameters_differ() {
    let mut all: Vec<_> = DEFS.iter().map(|d| d.id).collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), DEFS.len());
}

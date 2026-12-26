//! What Hazewright promises, measured.

use super::P::*;
use super::{HEIGHTS, SPEC, heights, show};
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_core::{Event, common::C};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

fn bare() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(MIX, 1.0)
        .with(VALLEY, 0.0)
        .with(BLUR, 0.0)
        .with(DRIFT, 0.0)
        .with(LOW, 20.0)
        .with(HIGH, 20_000.0)
        .with(SPREAD, 0.0)
}

fn click(seconds: f32) -> Sound {
    let mut l = vec![0f32; (seconds * RATE) as usize];
    l[4800] = 0.8;
    Sound { r: l.clone(), l, rate: RATE }
}

/// What the parts take in bytes.
fn bytes(r: &Rig) -> f32 {
    r.shared.probe[show::BYTES].get()
}

#[test]
fn all_sounds_are_sound() {
    check(&SPEC);
}

/// `cargo test … haze_levels -- --ignored --nocapture`: loudness with eight seconds of music against the
/// music alone, how bright it is, how wide, and what the parts take.
#[test]
#[ignore]
fn haze_levels() {
    let input = music(RATE, 8.0);
    let dry = input.cut(2.0, 8.0);
    for p in (SPEC.presets)() {
        let mut rig = Rig::new(&SPEC, RATE).load(&p);
        let s = rig.play(&[], 8.0, Some(&input)).cut(2.0, 8.0);
        let mut wet = Rig::new(&SPEC, RATE).load(&p).with(MIX, 1.0);
        let w = wet.play(&[], 8.0, Some(&input)).cut(2.0, 8.0);
        println!(
            "{:<28}|{:+5.1} dB | mist {:+5.1} dB | peak {:4.2} | {:5.0} Hz | {:4.0} kB",
            p.name,
            to_db(s.rms()) - to_db(dry.rms()),
            to_db(w.rms()) - to_db(dry.rms()),
            s.peak(),
            w.brightness(),
            bytes(&rig) / 1000.0
        );
    }
}

#[test]
fn the_loudness_of_music_stays() {
    let input = music(RATE, 6.0);
    let dry = to_db(input.cut(1.0, 6.0).rms());
    for p in (SPEC.presets)() {
        let s = Rig::new(&SPEC, RATE).load(&p).play(&[], 6.0, Some(&input));
        let more = to_db(s.cut(1.0, 6.0).rms()) - dry;
        assert!(more.abs() < 3.0, "{}: {more:+.1} dB", p.name);
        assert!(s.peak() < 1.12, "{}: peak {:.2}", p.name, s.peak());
    }
}

#[test]
fn grains_play_the_pitch_that_is_asked_for() {
    for semis in [-12.0f32, 7.0, 12.0] {
        let mut r = bare().with(PITCH, semis).with(STRAY, 0.2).with(SIZE, 0.3);
        let s = r.play(&[], 3.0, Some(&sine(RATE, 440.0, 0.3, 3.0))).cut(1.0, 3.0);
        let want = 440.0 * (semis / 12.0).exp2();
        // Grains start anywhere in the wave, so the tone is a narrow noise around the right pitch.
        let cents = 1200.0 * (s.pitch_near(want) / want).log2();
        assert!(cents.abs() < 12.0, "{semis}: {cents:+.1} cents");
        assert!((to_db(s.rms()) - to_db(0.3 * 0.707)).abs() < 5.0, "{semis}: {:.1} dB", to_db(s.rms()));
        assert!(s.tone(want) > s.tone(440.0) + 12.0, "{semis}: the old pitch is still there");
    }
}

#[test]
fn only_the_chosen_heights_are_heard() {
    let mut r = bare().with(OTHER, 1.0).with(SIZE, 0.4).with(STRAY, 0.2);
    r.shared.set_array(HEIGHTS, heights(&[(12, 1.0), (19, 1.0)]));
    let s = r.play(&[], 5.0, Some(&sine(RATE, 220.0, 0.3, 5.0))).cut(1.0, 5.0);
    let at = |semis: f32| s.tone(220.0 * (semis / 12.0).exp2());
    for there in [12.0, 19.0] {
        for not in [0.0, 7.0, 16.0] {
            assert!(at(there) > at(not) + 15.0, "{there}: {:.1} dB, {not}: {:.1} dB", at(there), at(not));
        }
    }
}

#[test]
fn a_frozen_moment_stays_for_ever_and_lets_go() {
    for (grains, blur) in [(1.0, 0.0), (0.0, 1.0), (1.0, 0.6)] {
        let mut r = bare().with(GRAINS, grains).with(BLUR, blur).with(STRAY, 0.15).with(TIME, 1.0);
        let mut tone = sine(RATE, 330.0, 0.3, 1.5);
        tone.l.resize(48_000 * 2, 0.0);
        tone.r.resize(48_000 * 2, 0.0);
        r.play(&[], 1.2, Some(&tone.cut(0.0, 1.2)));
        r.run.set_plain(FREEZE as usize, 1.0);
        let silence = Sound { l: vec![0.0; 48_000 * 20], r: vec![0.0; 48_000 * 20], rate: RATE };
        let s = r.play(&[], 20.0, Some(&silence));
        let (early, late) = (to_db(s.cut(1.0, 3.0).rms()), to_db(s.cut(17.0, 20.0).rms()));
        assert!(early > -26.0 && (early - late).abs() < 1.5, "{grains} {blur}: {early:.1} dB, then {late:.1} dB");
        let cents = 1200.0 * (s.cut(17.0, 20.0).pitch_near(330.0) / 330.0).log2();
        assert!(cents.abs() < 25.0, "{grains} {blur}: {cents:+.1} cents");
        r.run.set_plain(FREEZE as usize, 0.0);
        let s = r.play(&[], 6.0, Some(&silence));
        assert!(to_db(s.cut(4.0, 6.0).rms()) < -60.0, "it goes on: {:.1} dB", to_db(s.cut(4.0, 6.0).rms()));
    }
}

#[test]
fn freezing_waits_for_the_beat() {
    let mut r = bare().with(WHEN, 3.0);
    let input = music(RATE, 4.0);
    r.play(&[], 0.7, Some(&input.cut(0.0, 0.7)));
    r.run.set_plain(FREEZE as usize, 1.0);
    // At 120 beats a minute the next one is after 1.0 s.
    r.play(&[], 0.25, Some(&input.cut(0.7, 0.95)));
    assert!(r.shared.probe[show::FROZEN].get() < 0.5, "too early");
    assert!(r.shared.probe[show::WAITS].get() > 0.5);
    r.play(&[], 0.1, Some(&input.cut(0.95, 1.05)));
    assert!(r.shared.probe[show::FROZEN].get() > 0.5, "too late");
}

#[test]
fn stretched_echoes_keep_the_pitch_and_take_longer() {
    // A short tone at the start of each bar, then silence.
    let mut input = Sound { l: vec![0.0; 48_000 * 6], r: vec![0.0; 48_000 * 6], rate: RATE };
    let tone = sine(RATE, 500.0, 0.4, 0.5);
    for bar in 0..3 {
        for k in 0..tone.l.len() {
            input.l[bar * 96_000 + k] = tone.l[k];
            input.r[bar * 96_000 + k] = tone.l[k];
        }
    }
    let long = |pace: f32| {
        let mut r = bare().with(PACE, pace).with(GRAB, 4.0).with(SIZE, 0.08).with(COUNT, 4.0).with(STRAY, 0.004).with(PLACE, 0.0);
        let s = r.play(&[], 6.0, Some(&input)).cut(2.0, 4.0);
        let loud = s.l.chunks(480).filter(|c| c.iter().any(|x| x.abs() > 0.08)).count() as f32 * 0.01;
        (loud, s.pitch_near(500.0))
    };
    let ((plain, _), (slow, pitch)) = (long(1.0), long(0.5));
    assert!((plain - 0.55).abs() < 0.15, "{plain}");
    assert!((slow - 1.05).abs() < 0.25, "{slow} s instead of 1 s");
    assert!((1200.0 * (pitch / 500.0).log2()).abs() < 35.0, "{pitch} Hz");
}

#[test]
fn backwards_means_backwards() {
    // The click comes 0.1 s after the start; read back from the half bar at 1.0 s it is heard at 1.9 s.
    let mut r =
        bare().with(PACE, -1.0).with(GRAB, 3.0).with(SIZE, 0.1).with(COUNT, 4.0).with(STRAY, 0.0).with(UNEVEN, 0.0).with(PLACE, 0.0);
    let s = r.play(&[], 2.5, Some(&click(2.5)));
    let at = s.l[24_000..].iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0 + 24_000;
    let want = 2.0 * RATE - 4800.0;
    assert!((at as f32 - want).abs() < 200.0, "at {:.3} s", at as f32 / RATE);
}

#[test]
fn grains_in_time_start_on_the_beat() {
    let mut r =
        bare().with(BEAT, 5.0).with(COUNT, 4.0).with(SIZE, 0.05).with(SOFT, 0.0).with(UNEVEN, 0.0).with(STRAY, 0.0).with(PLACE, 0.02);
    r.block = 113;
    let s = r.play(&[], 3.0, Some(&sine(RATE, 1000.0, 0.5, 3.0)));
    let mut starts = Vec::new();
    let mut quiet = 0;
    for (k, x) in s.l.iter().enumerate() {
        if x.abs() > 0.02 {
            if quiet > 4000 {
                starts.push(k);
            }
            quiet = 0;
        } else {
            quiet += 1;
        }
    }
    assert!(starts.len() >= 4, "{starts:?}");
    for w in starts.windows(2) {
        assert!((w[1] as f32 - w[0] as f32 - 24_000.0).abs() < 40.0, "{starts:?}");
    }
}

#[test]
fn it_takes_only_the_room_that_it_needs() {
    let input = music(RATE, 6.0);
    let after = |r: &mut Rig| {
        r.play(&[], 1.0, Some(&input));
        bytes(r)
    };
    let mut r = bare().with(SIZE, 0.1).with(STRAY, 0.05);
    let small = after(&mut r);
    assert!(small > 0.0 && small < 100_000.0, "{small}");
    r.run.set_plain(STRAY as usize, 2.0);
    let large = after(&mut r);
    assert!(large > 380_000.0 && large < 500_000.0, "{large}");
    // Back again after two seconds.
    r.run.set_plain(STRAY as usize, 0.05);
    r.play(&[], 4.0, Some(&input));
    assert_eq!(after(&mut r), small);
    // Without grains nothing is remembered, after a short while in case somebody changes their mind.
    r.run.set_plain(GRAINS as usize, 0.0);
    r.play(&[], 2.5, Some(&input));
    assert_eq!(after(&mut r), 0.0);
    // Switched off, everything is given back.
    let mut r = Rig::new(&SPEC, RATE);
    assert!(after(&mut r) > 0.0);
    let bypass = r.run.common(C::BYPASS);
    r.run.set_plain(bypass, 1.0);
    r.play(&[], 6.0, Some(&input));
    assert_eq!(after(&mut r), 0.0);
    for p in (SPEC.presets)() {
        let mut r = Rig::new(&SPEC, RATE).load(&p);
        let b = after(&mut r);
        assert!(b < 1_900_000.0, "{}: {b}", p.name);
    }
}

#[test]
fn a_new_length_does_not_click() {
    let mut r = bare().with(STRAY, 0.0).with(UNEVEN, 0.0).with(COUNT, 4.0);
    let tone = sine(RATE, 200.0, 0.4, 8.0);
    let mut worst = 0f32;
    for (k, place) in [0.1f32, 1.5, 3.0, 0.2, 2.0].into_iter().enumerate() {
        r.run.set_plain(PLACE as usize, place);
        let s = r.play(&[], 1.0, Some(&tone.cut(k as f32, k as f32 + 1.0)));
        if k > 0 {
            worst = worst.max(s.l.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max));
        }
    }
    // The steepest place of the tone itself is 0.0105.
    assert!(worst < 0.03, "{worst}");
}

#[test]
fn keys_give_the_pitch() {
    let mut r = bare().with(KEYS, 1.0).with(SIZE, 0.3).with(STRAY, 0.1);
    let on = [(0.0, Event::On { key: 67, ch: 0, vel: 0.8 })];
    let s = r.play(&on, 3.0, Some(&sine(RATE, 300.0, 0.3, 3.0))).cut(1.0, 3.0);
    assert!(s.tone(300.0 * 1.4983) > s.tone(300.0) + 20.0);
}

#[test]
fn a_loop_above_all_measure_stays_calm() {
    let mut r = Rig::new(&SPEC, RATE).with(FEED, 1.1).with(VALLEY, 0.8).with(ECHO, 30.0).with(BLUR, 0.5).with(MIX, 1.0).with(PITCH, 12.0);
    let s = r.play(&[], 20.0, Some(&music(RATE, 20.0)));
    assert!(s.is_finite() && s.peak() < 6.0, "{}", s.peak());
}

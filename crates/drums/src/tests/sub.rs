use crate::sub::{self, P, in_key};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;

fn on(key: u8, vel: f32) -> Event {
    Event::On { key, ch: 0, vel }
}
fn off(key: u8) -> Event {
    Event::Off { key, ch: 0, vel: 0.5 }
}

fn part(s: &Sound, from: f32, to: f32) -> Vec<f64> {
    let m = s.mono();
    let at = |t: f32| ((t * RATE) as usize).min(m.len());
    m[at(from)..at(to)].to_vec()
}

fn power(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64 + 1e-14).log10()
}

fn level(x: &[f64], f: f64) -> f64 {
    wright_dsp::spectrum::tone_level(x, f, RATE as f64)
}

fn pitch(x: &[f64], near: f64) -> f64 {
    let mut best = (0.0, f64::MIN);
    for k in -400..=400 {
        let f = near * (k as f64 / 400.0 * 3.0 / 12.0).exp2();
        let l = level(x, f);
        if l > best.1 {
            best = (f, l);
        }
    }
    best.0
}

fn hz(key: f64) -> f64 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

/// Only the low layer, without anything on it.
fn bare() -> Rig {
    Rig::new(&sub::SPEC, RATE).with(P::HARM, 0.0).with(P::PRESS, 0.0).with(P::OCTAVE, 0.0).with(P::DECAY, 6.0)
}

#[test]
fn passes_the_common_checks() {
    check(&sub::SPEC);
}

#[test]
fn a_kick_lands_on_its_note() {
    for key in [28u8, 33, 36, 41, 48] {
        for drop in [0.0, 24.0, 60.0] {
            let s = bare().with(P::DROP, drop).play(&[(0.0, on(key, 0.9))], 1.6, None);
            let got = pitch(&part(&s, 0.4, 1.5), hz(key as f64));
            let cents = 1200.0 * (got / hz(key as f64)).log2();
            assert!(cents.abs() < 6.0, "key {key}, drop {drop}: {cents:.1} cents off");
        }
    }
}

#[test]
fn it_starts_higher_and_falls() {
    let s = bare().with(P::DROP, 24.0).with(P::DROP_TIME, 0.2).play(&[(0.0, on(36, 0.9))], 1.0, None);
    // Counts how often the wave goes up through zero.
    let count = |a, b| part(&s, a, b).windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / (b - a);
    assert!(count(0.0, 0.05) > 1.5 * count(0.5, 0.8), "{} {}", count(0.0, 0.05), count(0.5, 0.8));
}

#[test]
fn notes_stay_in_the_key() {
    // A minor: root A is number 10.
    let inside = [0, 2, 4, 5, 7, 9, 11];
    for n in 20..100 {
        let k = in_key(n, 10, 0);
        assert!(inside.contains(&k.rem_euclid(12)) && (k - n).abs() <= 1, "{n} went to {k}");
        assert_eq!(in_key(n, 0, 0), n);
        assert_eq!(in_key(n, 1, 8).rem_euclid(12), 0);
    }
    let s = bare().with(P::ROOT, 1.0).with(P::SCALE, 0.0).with(P::DROP, 0.0).play(&[(0.0, on(40, 0.9))], 1.0, None);
    // E does not belong to C minor and becomes E flat.
    let got = pitch(&part(&s, 0.2, 0.9), hz(39.0));
    assert!((1200.0 * (got / hz(39.0)).log2()).abs() < 8.0, "{got}");
}

#[test]
fn stay_low_keeps_every_note_where_it_is_felt() {
    for key in [24u8, 40, 53, 67, 80] {
        let s = bare().with(P::LOW, 1.0).with(P::DROP, 0.0).play(&[(0.0, on(key, 0.9))], 1.0, None);
        let mut want = key as i32;
        while want > 39 {
            want -= 12;
        }
        while want < 28 {
            want += 12;
        }
        let got = pitch(&part(&s, 0.2, 0.9), hz(want as f64));
        assert!((40.0..80.0).contains(&got) && (got / hz(want as f64) - 1.0).abs() < 0.01, "{key}: {got}");
    }
}

#[test]
fn tied_notes_slide_without_a_new_attack() {
    let mut r = bare().with(P::DROP, 0.0).with(P::SLIDE, 1.0).with(P::GLIDE, 0.3);
    let s = r.play(&[(0.0, on(36, 0.9)), (0.5, on(43, 0.9)), (0.55, off(36))], 1.6, None);
    let mid = pitch(&part(&s, 0.62, 0.68), hz(39.5));
    assert!(mid > hz(37.0) && mid < hz(42.5), "in the middle of the slide: {mid}");
    let end = pitch(&part(&s, 0.9, 1.5), hz(43.0));
    assert!((end / hz(43.0) - 1.0).abs() < 0.005, "{end}");
    // Letting go of the second key while the first is down goes back.
    let mut r = bare().with(P::DROP, 0.0).with(P::SLIDE, 1.0).with(P::GLIDE, 0.05);
    let s = r.play(&[(0.0, on(36, 0.9)), (0.4, on(43, 0.9)), (0.7, off(43))], 1.6, None);
    let end = pitch(&part(&s, 0.9, 1.5), hz(36.0));
    assert!((end / hz(36.0) - 1.0).abs() < 0.005, "{end}");
}

#[test]
fn nothing_clicks_when_a_note_follows_another() {
    // The steepest step of a 65 Hz wave is small; a click would be far steeper.
    let s =
        bare().with(P::DROP, 0.0).with(P::SLIDE, 0.0).play(&[(0.0, on(36, 0.9)), (0.413, on(36, 0.9)), (0.777, on(38, 0.9))], 1.2, None);
    let m = part(&s, 0.05, 1.1);
    let peak = m.iter().fold(0f64, |a, x| a.max(x.abs()));
    let step = m.windows(2).fold(0f64, |a, w| a.max((w[1] - w[0]).abs()));
    assert!(step < peak * 0.05, "a step of {step} at a peak of {peak}");
}

#[test]
fn length_as_held_or_full() {
    let run = |full: f32| {
        let s = bare().with(P::LENGTH, full).with(P::DROP, 0.0).play(&[(0.0, on(36, 0.9)), (0.2, off(36))], 1.0, None);
        power(&part(&s, 0.6, 0.9))
    };
    assert!(run(1.0) > -30.0 && run(0.0) < -80.0, "{} {}", run(1.0), run(0.0));
}

#[test]
fn small_speakers_get_something_to_play() {
    let above = |harm: f32, odd: f32| {
        let s = bare().with(P::HARM, harm).with(P::HARM_COLOR, odd).with(P::DROP, 0.0).play(&[(0.0, on(28, 0.9))], 1.0, None);
        let x = part(&s, 0.3, 0.9);
        let f = hz(28.0);
        [2.0, 3.0, 4.0, 5.0].map(|k| level(&x, f * k) - level(&x, f))
    };
    assert!(above(0.0, 0.5).iter().all(|x| *x < -50.0), "a pure sub is pure: {:?}", above(0.0, 0.5));
    let (even, odd) = (above(1.0, 0.0), above(1.0, 1.0));
    assert!(even[0] > -14.0 && even[0] > even[1] + 15.0, "even: {even:?}");
    assert!(odd[1] > -14.0 && odd[1] > odd[0] + 15.0, "odd: {odd:?}");
}

#[test]
fn the_part_below_stays_clean() {
    let run = |clean: f32| {
        let s = bare().with(P::DROP, 0.0).with(P::DIRT, 0.9).with(P::DIRT_KIND, 3.0).with(P::CLEAN, clean).play(
            &[(0.0, on(28, 0.9))],
            1.0,
            None,
        );
        let x = part(&s, 0.3, 0.9);
        level(&x, hz(28.0) * 3.0) - level(&x, hz(28.0))
    };
    assert!(run(400.0) < run(20.0) - 25.0, "{} {}", run(400.0), run(20.0));
}

#[test]
fn it_ducks_on_the_beat_of_the_host() {
    let run = |playing: bool| {
        let mut r = bare()
            .with(P::DROP, 0.0)
            .with(P::LENGTH, 0.0)
            .with(P::SUSTAIN, 1.0)
            .with(P::DUCK, 1.0)
            .with(P::DUCK_LEN, 0.25)
            .with(P::DUCK_RATE, 1.0);
        r.run.ctx.tempo = 120.0;
        r.run.ctx.playing = playing;
        let s = r.play(&[(0.0, on(40, 0.9))], 1.9, None);
        // A beat falls on every half second.
        (power(&part(&s, 1.01, 1.05)), power(&part(&s, 1.35, 1.45)))
    };
    let (beat, between) = run(true);
    assert!(beat < between - 12.0, "{beat} {between}");
    let (beat, between) = run(false);
    assert!((beat - between).abs() < 1.5, "the host stands still: {beat} {between}");
}

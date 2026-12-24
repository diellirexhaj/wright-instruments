use crate::mallet::couple::{BOTH, Joined};
use crate::mallet::{self, P, Shape, bodies};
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

/// The strongest tone between two pitches.
fn strongest(x: &[f64], from: f64, to: f64) -> f64 {
    let mut best = (0.0, f64::MIN);
    let steps = ((to / from).log2() * 1200.0 / 4.0) as usize;
    for k in 0..=steps {
        let f = from * (k as f64 * 4.0 / 1200.0).exp2();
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

/// One body alone, with nothing around it.
fn bare(kind: f32) -> Rig {
    Rig::new(&mallet::SPEC, RATE)
        .with(P::A_KIND, kind)
        .with(P::COUPLE, 0.0)
        .with(P::SHARE, -1.0)
        .with(P::BLEND, -1.0)
        .with(P::A_DECAY, 6.0)
        .with(P::A_KEYS, 0.0)
        .with(P::A_SOFT, 0.0)
        .with(P::A_HIT, 0.35)
        .with(P::A_HEAR, 0.35)
        .with(P::SCRATCH, 0.0)
        .with(P::KNOCK, 0.0)
        .with(P::HARD, 0.8)
        .with(P::A_COUNT, 32.0)
}

fn solve(all: &[(P, f32)], hz: f32) -> Vec<Joined> {
    let mut values: Vec<f32> = mallet::SPEC.defs.iter().map(|d| d.default()).collect();
    all.iter().for_each(|(p, x)| values[*p as usize] = *x);
    let mut out = [Joined::default(); BOTH];
    let n = Shape::of(&|p| values[p]).solve(hz, RATE, &bodies::drawing(), &mut out);
    out[..n].to_vec()
}

#[test]
fn passes_the_common_checks() {
    check(&mallet::SPEC);
}

#[test]
fn every_body_rings_in_its_own_partials() {
    // What the books say about each of them, the second and the third one.
    for (kind, name, want) in [
        (bodies::STRING, "string", [2.0, 3.0]),
        (bodies::BAR, "free bar", [2.756, 5.404]),
        (bodies::MARIMBA, "marimba", [3.98, 9.6]),
        (bodies::XYLOPHONE, "xylophone", [3.0, 6.3]),
        (bodies::TONGUE, "tongue", [6.267, 17.55]),
        (bodies::SKIN, "skin", [1.593, 2.136]),
        (bodies::KETTLE, "kettledrum", [1.49, 1.99]),
        (bodies::BOWL, "bowl", [2.828, 5.423]),
        (bodies::GLASS, "glass", [2.32, 4.25]),
        (bodies::BELL, "bell", [1.183, 2.0]),
        (bodies::OPEN, "open tube", [2.0, 3.0]),
        (bodies::CLOSED, "closed tube", [3.0, 5.0]),
    ] {
        let s = bare(kind).play(&[(0.0, on(48, 0.9))], 2.2, None);
        let x = part(&s, 0.1, 2.1);
        let f = hz(48.0);
        let floor = level(&x, f * 1.11).max(level(&x, f * 0.93));
        for r in [1.0, want[0], want[1]] {
            let got = strongest(&x, f * r * 0.985, f * r * 1.015);
            assert!(
                (got / (f * r) - 1.0).abs() < 0.008 && level(&x, got) > floor + 12.0,
                "{name}: {got:.1} Hz at {:.1} Hz, {:.0} dB over a floor of {floor:.0}",
                f * r,
                level(&x, got)
            );
        }
    }
}

#[test]
fn it_stays_in_tune_however_hard_the_spring_is() {
    for couple in [0.0, 0.3, 0.7, 1.0] {
        for key in [40u8, 60, 76] {
            let list = solve(&[(P::COUPLE, couple), (P::B_KIND, bodies::PLATE), (P::B_TUNE, 5.0)], hz(key as f64) as f32);
            let note = list.iter().max_by(|a, b| a.root.total_cmp(&b.root)).unwrap();
            assert!((1200.0 * (note.freq as f64 / hz(key as f64)).log2()).abs() < 2.0, "couple {couple}, key {key}: {}", note.freq);
        }
    }
}

#[test]
fn the_spring_carries_the_sound_over() {
    // The first body is struck, the second is heard.
    let run = |couple: f32| {
        let mut r = bare(bodies::MARIMBA).with(P::COUPLE, couple).with(P::BLEND, 1.0).with(P::B_KIND, bodies::OPEN);
        power(&part(&r.play(&[(0.0, on(60, 0.9))], 0.8, None), 0.05, 0.6))
    };
    assert!(run(0.0) < -80.0 && run(0.3) > -45.0, "{} {}", run(0.0), run(0.3));
}

#[test]
fn equal_bodies_pass_the_sound_to_and_fro() {
    // Two equal strings with a soft spring beat: what one loses the other gains.
    let s = bare(bodies::STRING)
        .with(P::B_KIND, bodies::STRING)
        .with(P::COUPLE, 0.12)
        .with(P::A_COUNT, 1.0)
        .with(P::B_COUNT, 1.0)
        .with(P::B_DECAY, 6.0)
        .with(P::B_KEYS, 0.0)
        .with(P::B_SOFT, 0.0)
        .play(&[(0.0, on(60, 0.9))], 3.0, None);
    let pieces: Vec<f64> = (0..58).map(|k| power(&part(&s, 0.05 + k as f32 * 0.05, 0.1 + k as f32 * 0.05))).collect();
    // A plain decay only falls; here it has to rise again.
    let rise = pieces.windows(2).map(|w| w[1] - w[0]).fold(f64::MIN, f64::max);
    assert!(rise > 1.0, "rises by {rise} dB at most");
}

#[test]
fn where_it_is_struck_decides_on_the_partials() {
    // A string struck in the middle has no second partial.
    let run = |hit: f32| {
        let s = bare(bodies::STRING).with(P::A_HIT, hit).with(P::A_HEAR, 0.4).play(&[(0.0, on(48, 0.9))], 1.2, None);
        let x = part(&s, 0.1, 1.1);
        let f = strongest(&x, hz(48.0) * 1.98, hz(48.0) * 2.02);
        level(&x, f) - level(&x, hz(48.0))
    };
    assert!(run(1.0) < run(0.4) - 20.0, "{} {}", run(1.0), run(0.4));
}

#[test]
fn a_hard_mallet_is_bright_and_force_makes_it_harder() {
    let run = |hard: f32, vel: f32| {
        bare(bodies::BAR).with(P::HARD, hard).with(P::HARD_VEL, 1.0).play(&[(0.0, on(48, vel))], 0.6, None).brightness()
    };
    assert!(run(0.9, 0.7) > run(0.1, 0.7) * 2.0, "{} {}", run(0.9, 0.7), run(0.1, 0.7));
    assert!(run(0.5, 1.0) > run(0.5, 0.2) * 1.2, "{} {}", run(0.5, 1.0), run(0.5, 0.2));
}

#[test]
fn decay_is_as_long_as_it_says_and_the_damper_ends_it() {
    let s = bare(bodies::STRING).with(P::A_COUNT, 1.0).with(P::A_DECAY, 2.0).play(&[(0.0, on(60, 0.9))], 1.6, None);
    let lost = power(&part(&s, 0.2, 0.3)) - power(&part(&s, 1.2, 1.3));
    assert!((lost - 30.0).abs() < 1.5, "a second of two takes {lost} dB");
    let run = |damp: f32| {
        let mut r = bare(bodies::STRING).with(P::A_DAMP, damp).with(P::B_DAMP, damp);
        let s = r.play(&[(0.0, on(60, 0.9)), (0.3, off(60))], 1.0, None);
        power(&part(&s, 0.7, 0.9))
    };
    assert!(run(0.1) < run(10.0) - 40.0, "{} {}", run(0.1), run(10.0));
}

#[test]
fn a_bow_keeps_every_body_going_in_tune() {
    for (kind, name) in [(bodies::STRING, "string"), (bodies::MARIMBA, "bar"), (bodies::BOWL, "bowl"), (bodies::GLASS, "glass")] {
        for key in [48u8, 60, 72] {
            let s = bare(kind)
                .with(P::MALLET, -48.0)
                .with(P::BOW, 0.5)
                .with(P::A_DECAY, 3.0)
                .with(P::A_SOFT, 0.35)
                .with(P::A_HIT, 0.2)
                .with(P::BOW_ROUGH, 0.0)
                .play(&[(0.0, on(key, 0.8))], 3.0, None);
            let x = part(&s, 1.8, 2.9);
            let f = hz(key as f64);
            let got = strongest(&x, f * 0.45, f * 9.0);
            // A bowed string may sound its second or third partial louder than its first at the place
            // where it is heard, and is in tune all the same: then the first has to be there too.
            let k = if kind == bodies::STRING { (got / f).round().clamp(1.0, 4.0) } else { 1.0 };
            assert!((1200.0 * (got / f / k).log2()).abs() < 25.0, "{name}, key {key}: {got:.1} instead of {f:.1} Hz");
            let first = strongest(&x, f * 0.9, f * 1.1);
            assert!(
                (1200.0 * (first / f).log2()).abs() < 25.0 && level(&x, first) > level(&x, got) - 12.0,
                "{name}, key {key}: no first partial, {first:.1} Hz"
            );
            let (early, late) = (power(&part(&s, 1.5, 2.0)), power(&part(&s, 2.4, 2.9)));
            assert!(late > -45.0 && (early - late).abs() < 3.0, "{name}, key {key}: {early:.1} then {late:.1} dB");
        }
    }
}

#[test]
fn air_keeps_blowing_and_thins_out_to_drops() {
    let run = |grains: f32| {
        let s = bare(bodies::OPEN)
            .with(P::MALLET, -48.0)
            .with(P::AIR, 0.0)
            .with(P::GRAINS, grains)
            .with(P::A_DECAY, 0.05)
            .with(P::AIR_SUSTAIN, 1.0)
            .play(&[(0.0, on(60, 0.8))], 2.0, None);
        let x = part(&s, 0.5, 2.0);
        let peak = x.iter().fold(0f64, |m, x| m.max(x.abs()));
        (power(&x), 20.0 * peak.log10() - power(&x))
    };
    let (full, thin) = (run(1.0), run(0.0));
    assert!(full.0 > -40.0 && thin.1 > full.1 + 6.0, "steady: {full:?}, drops: {thin:?}");
}

#[test]
fn a_roll_strikes_again_and_again() {
    let s = bare(bodies::MARIMBA).with(P::A_DECAY, 0.1).with(P::ROLL, 8.0).with(P::ROLL_SOFT, 1.0).play(
        &[(0.0, on(60, 0.9)), (1.5, off(60))],
        2.4,
        None,
    );
    let pieces: Vec<f64> = (0..75).map(|k| power(&part(&s, k as f32 * 0.02, 0.02 + k as f32 * 0.02))).collect();
    let hits = pieces.windows(2).filter(|w| w[1] > w[0] + 6.0).count();
    assert!((9..=15).contains(&hits), "{hits} hits in one and a half seconds");
    assert!(power(&part(&s, 2.0, 2.3)) < -70.0, "it stops with the key");
}

#[test]
fn a_note_that_takes_the_place_of_another_does_not_click() {
    // Thirteen low notes for twelve voices: the first has to go.
    let mut events: Vec<(f32, Event)> = (0..12).map(|k| (0.01 * k as f32, on(36 + k, 0.7))).collect();
    events.push((1.0, on(60, 0.05)));
    let s = bare(bodies::STRING).with(P::A_COUNT, 1.0).play(&events, 1.2, None);
    let m = part(&s, 0.95, 1.15);
    let peak = m.iter().fold(0f64, |a, x| a.max(x.abs()));
    // Second differences of slow tones are tiny.
    let step = m.windows(3).fold(0f64, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    assert!(step < peak * 0.02, "a corner of {step} at a peak of {peak}");
}

#[test]
fn own_partials_are_played() {
    let mut r = bare(bodies::DRAWN).with(P::A_HIT, 0.5);
    let mut t = vec![1.0; 16];
    t[1] = 1.37;
    t.extend([1.0, 1.0]);
    t.extend([0.0; 14]);
    r.run.ctx.shared.set_array("own", t);
    let s = r.play(&[(0.0, on(60, 0.9))], 1.2, None);
    let x = part(&s, 0.1, 1.1);
    let got = strongest(&x, hz(60.0) * 1.2, hz(60.0) * 1.6);
    assert!((got / hz(60.0) / 1.37 - 1.0).abs() < 0.005, "{got}");
}

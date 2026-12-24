use super::*;
use crate::fizz::{self, P};

/// Nothing on but what a test switches on.
fn bare() -> Rig {
    Rig::new(&fizz::SPEC, RATE).with(P::A2, 0.0).with(P::A3, 0.0).with(P::A4, 0.0).with(P::HIGH_AIR, 0.0)
}

/// Only the third glass, wide enough for a note at 1 kHz and all of its harmonics.
fn third() -> Rig {
    bare().with(P::A3, 1.0).with(P::X1, 60.0).with(P::X2, 200.0).with(P::X3, 14_000.0).with(P::TOP, 20_000.0).with(P::LISTEN, 2.0)
}

fn power(all: &[f32]) -> f32 {
    10.0 * all.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>().log10()
}

#[test]
fn passes_the_common_checks() {
    check(&fizz::SPEC);
}

#[test]
fn empty_glasses_change_nothing_and_new_part_and_input_add_up() {
    let x = music(RATE, 1.5);
    let late = bare().run.latency();
    let d = differs(&bare().play(&[], 1.5, Some(&x)), &x, late);
    println!("everything off: {d:.0} dB, {late} samples late");
    assert!(d < -110.0, "{d} dB");
    for place in 0..3 {
        let make = |listen: f32| {
            bare()
                .with(P::A1, 0.4)
                .with(P::A2, 0.5)
                .with(P::A3, 0.6)
                .with(P::A4, 0.7)
                .with(P::MID_AIR, 0.4)
                .with(P::HIGH_AIR, 0.5)
                .with(P::BASS, 0.5)
                .with(P::KEEP, 0.4)
                .with(P::SUB, 0.4)
                .with(P::PLACE, place as f32)
                .with(P::TRIM, -2.0)
                .with(P::MIX, 0.8)
                .with(P::LISTEN, listen)
        };
        let (y, new) = (make(0.0).play(&[], 1.5, Some(&x)), make(1.0).play(&[], 1.5, Some(&x)));
        assert!(new.rms() > 0.001);
        let d = differs(
            &y,
            &add(
                &Sound {
                    l: [vec![0.0; late], x.l.clone()].concat()[..x.l.len()].to_vec(),
                    r: [vec![0.0; late], x.r.clone()].concat()[..x.l.len()].to_vec(),
                    rate: RATE,
                },
                &new,
            ),
            0,
        );
        println!("place {place}: input and new part make the result to {d:.0} dB");
        assert!(d < -90.0, "{d} dB");
    }
}

/// At 100 % the harmonics together are 0.7 times as strong as the note, whatever the character.
#[test]
fn harmonics_have_the_level_that_the_glass_shows() {
    let f = 1000.0;
    let x = sine(RATE, f, 0.25, 1.5);
    let note = x.cut(0.7, 1.4).tone(f);
    for kind in 0..4 {
        for even in [-1.0, 0.0, 1.0] {
            let y = third().with(P::K3, kind as f32).with(P::E3, even).play(&[], 1.5, Some(&x)).cut(0.7, 1.4);
            let h: Vec<f32> = (1..16).map(|k| y.tone(f * k as f32) - note).collect();
            let all = power(&h[1..]);
            println!(
                "character {kind}, even {even:+}: all {all:.1} dB, note {:.0}, then {:.1} {:.1} {:.1} {:.1} dB",
                h[0], h[1], h[2], h[3], h[4]
            );
            // -3.1 dB, less what the filters of the band and the top take.
            assert!((-5.6..-2.4).contains(&all), "character {kind}, even {even}: {all:.1} dB");
            assert!(h[0] < all - 25.0, "character {kind}, even {even}: the note itself is at {:.1} dB", h[0]);
            if even < 0.0 {
                assert!(h[1] < h[2] - 45.0 && h[3] < h[2] - 45.0, "even ones are left");
            }
            if even > 0.0 {
                assert!(h[2] < h[1] - 45.0 && h[4] < h[1] - 45.0, "odd ones are left");
            }
        }
    }
}

#[test]
fn quiet_notes_get_as_many_harmonics_or_as_few_as_in_a_machine() {
    let f = 1000.0;
    let ratio = |follow: f32, level: f32| {
        let x = sine(RATE, f, level, 1.5);
        let y = third().with(P::FOLLOW, follow).with(P::E3, -1.0).play(&[], 1.5, Some(&x)).cut(0.7, 1.4);
        y.tone(3.0 * f) - x.cut(0.7, 1.4).tone(f)
    };
    let (a, b) = (ratio(1.0, 0.5), ratio(1.0, 0.01));
    println!("third harmonic, following: {a:.1} dB at -6 dB, {b:.1} dB at -40 dB");
    assert!((a - b).abs() < 0.5);
    // A curve that bends little makes a third that falls by 3 dB for every dB: 2 dB against the note.
    let (a, b) = (ratio(0.0, 0.02), ratio(0.0, 0.01));
    println!("not following: {a:.1} dB at -34 dB, {b:.1} dB at -40 dB");
    assert!((a - b - 12.0).abs() < 1.5);
}

#[test]
fn folded_tones_stay_far_below() {
    for f in [3010.0, 7030.0, 11_050.0] {
        for kind in 0..4 {
            let x = sine(RATE, f, 0.5, 1.6);
            let y = third().with(P::K3, kind as f32).with(P::DENSE, 5.0).with(P::X3, 14_000.0).play(&[], 1.6, Some(&x)).cut(0.2, 1.6);
            let mono = y.mono();
            let n = 1 << 16;
            let s = wright_dsp::spectrum::amplitude_spectrum(&mono[..n]);
            let step = RATE / n as f32;
            // The filter of the oversampler falls from 22 to 26 kHz, so that what is just above
            // 24 kHz comes back just below it. Nobody hears that; everything below counts.
            let (at, most) = s
                .iter()
                .enumerate()
                .filter(|(k, _)| {
                    let g = *k as f32 * step;
                    g > 60.0 && g < 22_000.0 && (g / f - (g / f).round()).abs() * f > 12.0 * step.max(1.0)
                })
                .fold((0, 0.0), |m, (k, v)| if *v > m.1 { (k, *v) } else { m });
            let d = 20.0 * most.log10() as f32 - x.cut(0.2, 1.6).tone(f);
            println!("{f} Hz, character {kind}: the loudest folded tone is at {:.0} Hz, {d:.0} dB", at as f32 * step);
            assert!(d < -72.0, "{f} Hz, character {kind}: {d:.1} dB");
        }
    }
}

#[test]
fn air_lifts_the_highs_and_most_of_all_the_quiet_ones() {
    // Without the dynamic part it is a plain filter: one plus three times a first order high pass.
    let x = noise(RATE, 0.1, 2.0);
    let late = bare().run.latency();
    let y = bare().with(P::HIGH_AIR, 1.0).with(P::QUIET, 0.0).with(P::CALM, 0.0).play(&[], 2.0, Some(&x));
    let cut = |s: &Sound, d: usize| Sound { l: s.l[24_000 + d..].to_vec(), r: s.r[24_000 + d..].to_vec(), rate: RATE };
    let g = 10f32.powf(12.0 / 20.0) - 1.0;
    for f in [500.0, 4000.0, 11_000.0, 16_000.0] {
        // A filter of first order after the bilinear transform.
        let warped = |f: f32| (std::f32::consts::PI * f / RATE).tan();
        let b = (warped(f) / warped(11_000.0)).powi(2);
        let theory = 10.0 * (((1.0 + g * b / (1.0 + b)).powi(2) + (g * b.sqrt() / (1.0 + b)).powi(2)).log10());
        let is = band(&cut(&y, late), f) - band(&cut(&x, 0), f);
        println!("{f} Hz: {is:.2} dB, {theory:.2} in theory");
        assert!((is - theory).abs() < 0.5, "{f} Hz: {is:.2} dB, not {theory:.2}");
    }
    // Loud for half a second, then 20 dB quieter for half a second.
    let mut x = noise(RATE, 0.2, 4.0);
    let step = |i: usize| if (i / 24_000).is_multiple_of(2) { 1.0 } else { 0.1 };
    x.l.iter_mut().zip(&mut x.r).enumerate().for_each(|(i, (l, r))| {
        *l *= step(i);
        *r *= step(i);
    });
    let y = bare().with(P::HIGH_AIR, 1.0).with(P::QUIET, 1.0).with(P::CALM, 0.0).play(&[], 4.0, Some(&x));
    let highs = |s: &Sound, from: f32| {
        let c = s.cut(from, from + 0.3).mono();
        let d: Vec<f64> = c.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect();
        10.0 * (d.iter().map(|x| x * x).sum::<f64>() / d.len() as f64).log10() as f32
    };
    let loud = highs(&y, 3.15) - highs(&x, 3.15);
    let quiet = highs(&y, 3.65) - highs(&x, 3.65);
    println!("the loud part gets {loud:.1} dB of air, the quiet one {quiet:.1} dB");
    assert!(quiet > loud + 5.0 && loud < 5.0);
}

#[test]
fn an_s_gets_less_air() {
    let mut x = noise(RATE, 0.2, 2.0);
    // Only highs, as in an s.
    for _ in 0..3 {
        for c in [&mut x.l, &mut x.r] {
            let mut last = 0.0;
            c.iter_mut().for_each(|s| {
                let now = *s;
                *s = 0.6 * (now - last);
                last = now;
            });
        }
    }
    let lift = |calm: f32| {
        to_db(
            bare().with(P::HIGH_AIR, 1.0).with(P::QUIET, 0.0).with(P::CALM, calm).play(&[], 2.0, Some(&x)).cut(1.0, 2.0).rms()
                / x.cut(1.0, 2.0).rms(),
        )
    };
    let (free, calm) = (lift(0.0), lift(1.0));
    println!("an s gets {free:.1} dB louder, {calm:.1} dB if it is kept calm");
    assert!(free > 6.0 && calm < 1.5);
}

#[test]
fn a_deep_note_is_rebuilt_from_its_harmonics() {
    let f = 50.0;
    let x = sine(RATE, f, 0.3, 2.5);
    let note = x.cut(1.0, 2.4).tone(f);
    let rig = || bare().with(P::BASS, 1.0).with(P::BASS_F, 90.0).with(P::STEADY, 0.0);
    let y = rig().with(P::LISTEN, 4.0).play(&[], 2.5, Some(&x)).cut(1.0, 2.4);
    let h: Vec<f32> = (1..9).map(|k| y.tone(f * k as f32) - note).collect();
    println!("harmonics of 50 Hz: {h:.1?} dB");
    // Second to fifth are there, everything else is not. Together they are twice as strong as
    // the note at 100 %, and the filter takes some of the second.
    let made = power(&h[1..5]);
    assert!((0.0..7.0).contains(&made), "{made:.1} dB");
    assert!(h[0] < -30.0 && h[5] < made - 26.0 && h[6] < made - 26.0, "{h:?}");
    let y = rig().with(P::BASS, 0.0).with(P::KEEP, 0.0).play(&[], 2.5, Some(&x)).cut(1.0, 2.4);
    let gone = note - y.tone(f);
    println!("without the deep note: {gone:.1} dB less at 50 Hz");
    assert!(gone > 18.0);
    // Everything above stays as it was.
    let high = sine(RATE, 400.0, 0.3, 1.0);
    let y = rig().with(P::BASS, 0.0).with(P::KEEP, 0.0).play(&[], 1.0, Some(&high)).cut(0.4, 0.9);
    let change = y.tone(400.0) - high.cut(0.4, 0.9).tone(400.0);
    assert!(change.abs() < 0.1, "400 Hz changed by {change} dB");
}

#[test]
fn an_octave_below_is_only_that_octave() {
    for f in [60.0, 82.4] {
        let x = sine(RATE, f, 0.3, 2.5);
        let y = bare()
            .with(P::SUB, 1.0)
            .with(P::BASS_F, 100.0)
            .with(P::STEADY, 0.0)
            .with(P::LISTEN, 4.0)
            .play(&[], 2.5, Some(&x))
            .cut(1.0, 2.4);
        let note = x.cut(1.0, 2.4).tone(f);
        let (sub, same, third) = (y.tone(f / 2.0) - note, y.tone(f) - note, y.tone(f * 1.5) - note);
        println!("{f} Hz: {sub:.1} dB an octave below, {same:.1} dB at the note, {third:.1} dB at the next");
        assert!((0.0..8.0).contains(&sub) && same < sub - 25.0 && third < sub - 25.0);
    }
}

#[test]
fn steady_bass_brings_quiet_notes_closer() {
    let made = |level: f32, steady: f32| {
        let x = sine(RATE, 50.0, level, 2.0);
        bare().with(P::BASS, 1.0).with(P::STEADY, steady).with(P::LISTEN, 4.0).play(&[], 2.0, Some(&x)).cut(1.0, 1.9).tone(100.0)
    };
    let (free, held) = (made(0.4, 0.0) - made(0.04, 0.0), made(0.4, 1.0) - made(0.04, 1.0));
    println!("20 dB between two notes are {free:.1} dB, and {held:.1} dB if it is steady");
    assert!((free - 20.0).abs() < 0.5 && (held - 6.0).abs() < 1.0);
}

#[test]
fn matched_loudness_is_the_loudness_of_the_input() {
    // The second half of the music is silent.
    let x = music(RATE, 8.0);
    let full = || bare().with(P::A1, 1.0).with(P::A2, 1.0).with(P::A3, 1.0).with(P::A4, 1.0);
    let louder = |r: Rig| {
        let mut r = r;
        to_db(r.play(&[], 4.0, Some(&x)).cut(1.5, 4.0).rms() / x.cut(1.5, 4.0).rms())
    };
    let (free, even) = (louder(full()), louder(full().with(P::MATCH, 1.0)));
    println!("{free:+.2} dB, matched {even:+.2} dB");
    assert!(free > 1.0 && even.abs() < 0.5);
}

#[test]
fn width_belongs_to_the_harmonics_alone() {
    let x = music(RATE, 1.5);
    let y = bare().with(P::A3, 1.0).with(P::W3, 0.0).with(P::LISTEN, 2.0).play(&[], 1.5, Some(&x));
    let most = y.l.iter().zip(&y.r).map(|(l, r)| (l - r).abs()).fold(0.0, f32::max);
    assert!(y.rms() > 0.001 && most < 1e-5, "{most}");
}

#[test]
fn what_is_made_for_the_sides_stays_there() {
    let x = music(RATE, 1.5);
    let late = bare().run.latency();
    let mono = |s: &Sound| Sound { l: s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l + r)).collect(), r: vec![0.0; s.l.len()], rate: RATE };
    let full = |place: f32| bare().with(P::A2, 0.7).with(P::E2, 1.0).with(P::A3, 0.7).with(P::HIGH_AIR, 0.6).with(P::PLACE, place);
    let y = full(2.0).play(&[], 1.5, Some(&x));
    let d = differs(&mono(&y), &mono(&x), late);
    let new = differs(&y, &x, late);
    println!("only the sides: the middle differs by {d:.0} dB, the sides by {new:.0} dB");
    assert!(d < -100.0 && new > -40.0);
    // And the other way round.
    let y = full(1.0).play(&[], 1.5, Some(&x));
    let side = |s: &Sound| Sound { l: s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l - r)).collect(), r: vec![0.0; s.l.len()], rate: RATE };
    let d = differs(&side(&y), &side(&x), late);
    println!("only the middle: the sides differ by {d:.0} dB");
    assert!(d < -100.0);
}

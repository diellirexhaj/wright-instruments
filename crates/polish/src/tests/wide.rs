use super::*;
use crate::wide::{self, P};

/// The same noise on both sides.
fn middle(seconds: f32) -> Sound {
    let mut s = noise(RATE, 0.2, seconds);
    s.r = s.l.clone();
    s
}

/// Only the difference of both sides.
fn sides(mut s: Sound) -> Sound {
    s.r = s.l.iter().map(|x| -x).collect();
    s
}

fn same(s: &Sound) -> f32 {
    let (mut ll, mut rr, mut lr) = (0.0, 0.0, 0.0);
    for (l, r) in s.l.iter().zip(&s.r) {
        ll += l * l;
        rr += r * r;
        lr += l * r;
    }
    lr / (ll * rr).sqrt()
}

/// Both channels as the mono sum.
fn summed(s: &Sound) -> Sound {
    let m: Vec<f32> = s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l + r)).collect();
    Sound { l: m.clone(), r: m, rate: s.rate }
}

#[test]
fn passes_the_common_checks() {
    check(&wide::SPEC);
}

#[test]
fn set_to_nothing_it_only_delays() {
    let x = music(RATE, 1.5);
    for way in [0, 2] {
        for kind in 0..3 {
            let mut r = rig(&wide::SPEC, way).with(P::PAN_KIND, kind as f32);
            let late = r.run.latency();
            assert_eq!(late, [512, 0, 0][way]);
            let d = differs(&r.play(&[], 1.5, Some(&x)), &x, late);
            assert!(d < -90.0, "way {way}, pan {kind}: {d:.1} dB");
        }
    }
}

#[test]
fn what_makes_it_wider_is_gone_in_mono() {
    let x = middle(2.0);
    for way in [0, 2] {
        for kind in 0..4 {
            for (make, room) in [(1.0, 0.0), (0.5, 0.8)] {
                let mut r = rig(&wide::SPEC, way)
                    .with(P::MAKE, make)
                    .with(P::KIND, kind as f32)
                    .with(P::ROOM, room)
                    .with(P::MOTION, 0.5)
                    .with(P::WIDTH, 1.5)
                    .with(P::MONO, 150.0)
                    .with(P::GUARD, 0.3);
                let late = r.run.latency();
                let y = r.play(&[], 2.0, Some(&x));
                let d = differs(&summed(&y), &x, late);
                println!("way {way}, {}, {make}: correlation {:.2}, mono sum differs by {d:.0} dB", wide::KINDS[kind], same(&y));
                assert!(same(&y) < 0.9);
                assert!(d < -90.0, "way {way}, kind {kind}: {d:.1} dB");
            }
        }
    }
}

#[test]
fn the_stereo_maker_is_as_wide_as_it_says() {
    // Sides that are unlike the middle and `a` times as strong give this correlation. Reading
    // between two samples loses some of the highest octave, which music hardly has, so that this
    // noise ends at about 10 kHz.
    let mut x = middle(4.0);
    for _ in 0..3 {
        for i in (2..x.l.len()).rev() {
            x.l[i] = 0.25 * x.l[i] + 0.5 * x.l[i - 1] + 0.25 * x.l[i - 2];
        }
    }
    x.r = x.l.clone();
    for kind in 0..4 {
        for a in [0.3f32, 0.6, 1.0] {
            let mut r = rig(&wide::SPEC, 0).with(P::MAKE, a).with(P::KIND, kind as f32).with(P::MAKE_LOW, 20.0);
            let got = same(&r.play(&[], 4.0, Some(&x)).cut(0.5, 4.0));
            let want = (1.0 - a * a) / (1.0 + a * a);
            println!("{} at {a}: correlation {got:.3}, theory {want:.3}", wide::KINDS[kind]);
            assert!((got - want).abs() < 0.08, "{}: {got:.3} instead of {want:.3}", wide::KINDS[kind]);
        }
    }
}

#[test]
fn width_moves_the_sides_of_its_band_only() {
    let x = add(&middle(2.0), &sides(noise(RATE, 0.1, 2.0)));
    let part = |s: &Sound| {
        let d: Vec<f32> = s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l - r)).collect();
        Sound { l: d.clone(), r: d, rate: RATE }
    };
    let old = part(&x);
    let mut r = rig(&wide::SPEC, 0).with(P::W3, 0.5).with(P::MONO, 120.0);
    let late = r.run.latency();
    let y = r.play(&[], 2.0, Some(&x));
    assert!(differs(&summed(&y), &summed(&x), late) < -90.0);
    let new = part(&y);
    let got = [40.0, 60.0, 500.0, 3000.0, 15_000.0].map(|f| band(&new, f) - band(&old, f));
    // The bands go over into each other softly: what four averages in a row let through.
    let below = |edge: f32, f: f32| {
        let (len, w) = (0.3188 * RATE / edge, std::f32::consts::PI * f / RATE);
        ((w * len).sin() / (len * w.sin())).powi(4)
    };
    let theory = [500.0, 3000.0, 15_000.0].map(|f| to_db(1.0 - 0.5 * (below(6000.0, f) - below(1400.0, f))));
    println!(
        "third band at half, mono below 120 Hz: sides at 40, 60, 500, 3000, 15000 Hz {got:.2?} dB, the last three in theory {theory:.2?} dB"
    );
    assert!(got[0] < -20.0 && got[1] < -12.0);
    assert!(got[2..].iter().zip(theory).all(|(a, b)| (a - b).abs() < 0.3));
}

#[test]
fn around_the_head_times_and_shades_like_a_ball() {
    for pan in [0.33f32, 0.66, 1.0] {
        let mut x = Sound { l: vec![0.0; 24_000], r: vec![0.0; 24_000], rate: RATE };
        x.l[9600] = 1.0;
        x.r[9600] = 1.0;
        let y = rig(&wide::SPEC, 2).with(P::PAN_KIND, 2.0).with(P::PAN, pan).play(&[], 0.5, Some(&x));
        let angle = pan * std::f32::consts::FRAC_PI_2;
        let want = 0.0875 / 343.0 * (angle + angle.sin()) * 1000.0;
        let start = |y: &[f32]| {
            let top = y.iter().fold(0f32, |m, x| m.max(x.abs()));
            y.iter().position(|x| x.abs() > 0.5 * top).unwrap_or(0) as f32
        };
        let got = (start(&y.l) - start(&y.r)) / 48.0;
        let level = |y: &[f32], f: f64| 20.0 * wright_dsp::spectrum::response_at(y, f, RATE as f64).log10();
        let (high, low) = (level(&y.r, 12_000.0) - level(&y.l, 12_000.0), level(&y.r, 60.0) - level(&y.l, 60.0));
        println!(
            "{:.0} degrees: far ear {got:.3} ms later (theory {want:.3}), {high:.1} dB darker at 12 kHz, {low:.1} dB at 60 Hz",
            angle.to_degrees()
        );
        assert!((got - want).abs() < 0.03, "{got} instead of {want}");
        assert!(high > 5.0 * pan as f64 && low.abs() < 0.5);
    }
}

#[test]
fn the_guard_keeps_phase_in_check() {
    // Mostly out of phase.
    let x = add(&sides(noise(RATE, 0.2, 3.0)), &noise(RATE, 0.05, 3.0));
    for (guard, least) in [(0.5f32, -0.15f32), (1.0, 0.6)] {
        let y = rig(&wide::SPEC, 0).with(P::GUARD, guard).play(&[], 3.0, Some(&x)).cut(1.0, 3.0);
        println!("guard {guard}: correlation {:.2} instead of {:.2}, at least {least} promised", same(&y), same(&x));
        assert!(same(&x) < -0.8 && same(&y) > least - 0.08);
    }
}

#[test]
fn moving_both_loses_nothing() {
    // Something that is only on the left, moved to the right.
    let mut x = noise(RATE, 0.2, 1.0);
    x.r.fill(0.0);
    let loud = |kind: f32| {
        to_db(rig(&wide::SPEC, 2).with(P::PAN, 1.0).with(P::PAN_KIND, kind).play(&[], 1.0, Some(&x)).cut(0.2, 1.0).rms())
            - to_db(x.cut(0.2, 1.0).rms())
    };
    println!("left only, panned to the right: balance {:.1} dB, move both {:.2} dB", loud(0.0), loud(1.0));
    assert!(loud(0.0) < -60.0 && loud(1.0).abs() < 0.1);
}

#[test]
fn difference_and_result_add_up_to_the_input() {
    let x = music(RATE, 1.5);
    let make = |listen: f32| {
        let mut r = rig(&wide::SPEC, 0)
            .with(P::MAKE, 0.7)
            .with(P::WIDTH, 1.4)
            .with(P::S_HIGH, 6.0)
            .with(P::PAN, 0.3)
            .with(P::TURN, 10.0)
            .with(P::OFFSET, 0.004)
            .with(P::LISTEN, listen);
        let late = r.run.latency();
        (r.play(&[], 1.5, Some(&x)), late)
    };
    let ((y, late), (gone, _)) = (make(0.0), make(3.0));
    let d = differs(&add(&y, &gone), &x, late);
    assert!(gone.rms() > 0.01 && d < -90.0, "{d:.1} dB");
}

#[test]
fn two_microphones_are_lined_up() {
    // The right one hears everything 3.2 ms later, upside down, and has some noise of its own.
    for late in [154usize, 700] {
        let one = noise(RATE, 0.2, 3.0);
        let own = noise(RATE, 0.05, 3.2);
        let mut x = middle(3.0);
        x.l.copy_from_slice(&one.l);
        for i in 0..x.r.len() {
            x.r[i] = if i >= late { -one.l[i - late] } else { 0.0 } + own.r[i];
        }
        let mut r = rig(&wide::SPEC, 0);
        r.play(&[], 3.0, Some(&x));
        let (found, sure) = (r.shared.probe[wide::AT_LAG].get(), r.shared.probe[wide::AT_LAG + 1].get());
        println!("{:.3} ms late, found {:.3} ms, sure {sure:.2}", late as f32 / 48.0, found * 1000.0);
        assert!((found * RATE - late as f32).abs() < 0.05 && sure < -0.9);
        let y = rig(&wide::SPEC, 0).with(P::OFFSET, found).with(P::FLIP, 1.0).play(&[], 3.0, Some(&x)).cut(0.5, 3.0);
        println!("correlation before {:.2}, after {:.2}", same(&x), same(&y));
        assert!(same(&x).abs() < 0.1 && same(&y) > 0.95);
    }
}

use super::{answer, level, phase};
use crate::eq::{B, P, Plan, SPEC, at};
use crate::kit::design::Shape;
use wright_core::harness::{Rig, check, music, noise, sine};

#[test]
fn passes_the_common_check() {
    check(&SPEC);
}

fn put(mut rig: Rig, k: usize, p: &Plan) -> Rig {
    for (b, v) in [
        (B::ON, 1.0),
        (B::SHAPE, p.shape as usize as f32),
        (B::FREQ, p.freq),
        (B::GAIN, p.gain),
        (B::Q, p.q),
        (B::SLOPE, p.slope as f32 - 1.0),
        (B::PLACE, p.place as f32),
    ] {
        rig = rig.with(at(k, b), v);
    }
    rig
}

fn plan(shape: Shape, freq: f32, gain: f32, q: f32, slope: usize) -> Plan {
    Plan { on: true, shape, freq, gain, q, slope, place: 0 }
}

fn some() -> Vec<Plan> {
    vec![
        plan(Shape::LowCut, 40.0, 0.0, 0.707, 4),
        plan(Shape::LowShelf, 120.0, 5.0, 0.707, 2),
        plan(Shape::Bell, 700.0, -8.0, 2.0, 2),
        plan(Shape::Bell, 9000.0, 6.0, 1.0, 2),
        plan(Shape::HighShelf, 14_000.0, -5.0, 0.707, 2),
    ]
}

fn theory(all: &[Plan], f: f64) -> f64 {
    all.iter().map(|p| 10.0 * p.chain(0.0).power(f).log10()).sum()
}

const HZ: [f64; 17] =
    [25.0, 40.0, 63.0, 100.0, 160.0, 250.0, 400.0, 630.0, 1000.0, 1600.0, 2500.0, 4000.0, 6300.0, 10_000.0, 14_000.0, 17_000.0, 20_000.0];

#[test]
fn the_curve_is_the_sound_in_all_three_phases() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for (mode, allowed) in [(0.0, 0.2), (1.0, 0.2), (2.0, 0.2)] {
            let mut rig =
                some().iter().enumerate().fold(Rig::new(&SPEC, rate), |r, (k, p)| put(r, k, p)).with(P::PHASE, mode).with(P::DETAIL, 3.0);
            // The long filters are built while it plays.
            rig.play(&[], 0.5, None);
            let [l, r] = answer(&mut rig, 1.0, 1.0);
            let mut worst = (0f64, 0.0);
            for f in HZ {
                let d = level(&l, f, rate) - theory(&some(), f);
                if d.abs() > worst.0.abs() {
                    worst = (d, f);
                }
                assert!((level(&l, f, rate) - level(&r, f, rate)).abs() < 1e-3);
            }
            println!("{rate} Hz, phase {mode}: at most {:.3} dB off, at {} Hz", worst.0, worst.1);
            assert!(worst.0.abs() < allowed, "{rate} Hz, phase {mode}: {worst:?}");
        }
    }
}

#[test]
fn linear_leaves_the_phase_alone_and_analogue_keeps_that_of_the_circuit() {
    let rate = 48_000.0;
    for mode in [1.0, 2.0] {
        let mut rig =
            some().iter().enumerate().fold(Rig::new(&SPEC, rate), |r, (k, p)| put(r, k, p)).with(P::PHASE, mode).with(P::DETAIL, 3.0);
        rig.play(&[], 0.5, None);
        let [l, _] = answer(&mut rig, 1.0, 1.0);
        let delay = rig.run.latency() as f64;
        for f in HZ.into_iter().filter(|f| (60.0..18_000.0).contains(f)) {
            let want =
                if mode == 2.0 { 0.0 } else { some().iter().map(|p| p.chain(0.0).response(f).arg()).sum::<f64>() / std::f64::consts::TAU };
            let d = phase(&l, f, rate, delay) - want;
            let d = (d - d.round()) * 360.0;
            assert!(d.abs() < 4.0, "phase {mode} at {f} Hz: {d:.2} degrees off");
        }
    }
}

#[test]
fn the_delay_is_as_reported() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for (mode, detail, spectral) in
            [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 2.0, 0.0), (0.0, 0.0, 1.0), (2.0, 1.0, 1.0)]
        {
            // An open equaliser is nothing but its delay.
            let mut rig =
                put(Rig::new(&SPEC, rate), 0, &plan(Shape::Bell, 1000.0, 0.0, 1.0, 2)).with(P::PHASE, mode).with(P::DETAIL, detail);
            rig = rig
                .with(at(0, B::SPECTRAL), spectral)
                .with(at(0, B::DYN), -0.01 * spectral)
                .with(at(0, B::AUTO), 0.0)
                .with(at(0, B::THRESHOLD), 0.0);
            rig.play(&[], 0.5, None);
            let [l, _] = answer(&mut rig, 1.0, 1.0);
            let peak = (0..l.len()).max_by(|a, b| l[*a].abs().total_cmp(&l[*b].abs())).unwrap_or(0);
            assert_eq!(peak, rig.run.latency(), "{rate} Hz, phase {mode}, detail {detail}, partials {spectral}");
            assert!((l[peak] - 1.0).abs() < 0.02, "{}", l[peak]);
        }
    }
}

#[test]
fn a_band_works_only_where_it_should() {
    let rate = 48_000.0;
    for mode in [0.0, 1.0, 2.0] {
        for place in 0..5 {
            let p = Plan { place, ..plan(Shape::Bell, 1000.0, 12.0, 1.0, 2) };
            let mut rig = put(Rig::new(&SPEC, rate), 0, &p).with(P::PHASE, mode);
            rig.play(&[], 0.5, None);
            let same = answer(&mut rig, 1.0, 1.0);
            let turned = answer(&mut rig, 1.0, -1.0);
            let got = [&same[0], &same[1], &turned[0], &turned[1]].map(|x| level(x, 1000.0, rate));
            let want = [[12.0; 4], [12.0, 0.0, 12.0, 0.0], [0.0, 12.0, 0.0, 12.0], [12.0, 12.0, 0.0, 0.0], [0.0, 0.0, 12.0, 12.0]][place];
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 0.1, "phase {mode}, place {place}: {got:?} instead of {want:?}");
            }
        }
    }
}

#[test]
fn movement_follows_threshold_and_ratio() {
    let rate = 48_000.0;
    // Bells, at the frequency itself: everything above the threshold is divided by the ratio.
    for (level, threshold, ratio, range) in [
        (-10.0, -30.0, 2.0, -30.0),
        (-10.0, -30.0, 4.0, -30.0),
        (-20.0, -30.0, 4.0, -30.0),
        (-10.0, -30.0, 4.0, -5.0),
        (-40.0, -30.0, 4.0, -30.0),
        (-10.0, -30.0, 2.0, 6.0),
    ] {
        for f in [100.0, 1000.0, 8000.0] {
            let p = plan(Shape::Bell, f, 0.0, 1.0, 2);
            let mut rig = put(Rig::new(&SPEC, rate), 0, &p)
                .with(at(0, B::DYN), range)
                .with(at(0, B::AUTO), 0.0)
                .with(at(0, B::THRESHOLD), threshold)
                .with(at(0, B::RATIO), ratio)
                .with(at(0, B::RELEASE), 0.3);
            let s = rig.play(&[], 1.5, Some(&sine(rate, f, wright_dsp::db(level), 1.5)));
            let got = s.cut(1.0, 1.5).tone(f) - level;
            let less = ((level - threshold).max(0.0) * (1.0 - 1.0 / ratio)).min(range.abs());
            let want = less * range.signum();
            assert!(
                (got - want).abs() < 0.3,
                "{f} Hz, {level} dB over {threshold} dB, {ratio}:1, range {range}: {got:.2} instead of {want:.2} dB"
            );
        }
    }
}

#[test]
fn the_second_input_can_move_a_band() {
    let rate = 48_000.0;
    let p = plan(Shape::Bell, 1000.0, 0.0, 1.0, 2);
    for (side, want) in [(-60.0, 0.0), (-10.0, -10.0)] {
        for spectral in [0.0, 1.0] {
            let mut rig = put(Rig::new(&SPEC, rate), 0, &p)
                .with(at(0, B::DYN), -12.0)
                .with(at(0, B::AUTO), 0.0)
                .with(at(0, B::THRESHOLD), -30.0)
                .with(at(0, B::RATIO), 2.0)
                .with(at(0, B::SIDE), 1.0)
                .with(at(0, B::SPECTRAL), spectral);
            rig.side = Some(sine(rate, 1000.0, wright_dsp::db(side), 1.5));
            let s = rig.play(&[], 1.5, Some(&sine(rate, 1000.0, 0.1, 1.5)));
            let got = s.cut(1.0, 1.5).tone(1000.0) + 20.0;
            assert!((got - want).abs() < 0.8, "partials {spectral}, side {side} dB: {got:.2} instead of {want} dB");
        }
    }
}

#[test]
fn single_partials_are_found() {
    // A loud whistle in soft noise: it goes down, the noise beside it stays.
    let rate = 48_000.0;
    let (whistle, mut both) = (sine(rate, 3000.0, 0.2, 3.0), noise(rate, 0.05, 3.0));
    for (a, b) in both.l.iter_mut().zip(&whistle.l).chain(both.r.iter_mut().zip(&whistle.r)) {
        *a += b;
    }
    let dry = both.cut(1.0, 3.0);
    let mut rig = put(Rig::new(&SPEC, rate), 0, &plan(Shape::Bell, 3000.0, 0.0, 0.3, 2))
        .with(at(0, B::DYN), -18.0)
        .with(at(0, B::SPECTRAL), 1.0)
        .with(at(0, B::RATIO), 10.0);
    let wet = rig.play(&[], 3.0, Some(&both)).cut(1.0, 3.0);
    let whistle = wet.tone(3000.0) - dry.tone(3000.0);
    let beside = |s: &wright_core::harness::Sound| {
        let x = wright_dsp::spectrum::amplitude_spectrum(&s.mono()[..65_536]);
        10.0 * (4800..7000)
            .map(|k| k * 2 / 2)
            .filter(|k| (*k as f64 * 48_000.0 / 65_536.0 - 3000.0).abs() > 300.0)
            .map(|k| x[k] * x[k])
            .sum::<f64>()
            .log10()
    };
    let rest = beside(&wet) - beside(&dry);
    assert!(whistle < -9.0, "the whistle only went down by {whistle:.1} dB");
    assert!(rest > -2.0, "the noise beside it lost {rest:.1} dB");
}

#[test]
fn loudness_stays_with_the_switch() {
    let rate = 48_000.0;
    let m = music(rate, 4.0);
    let loudness = |s: &wright_core::harness::Sound| {
        let mut m = crate::kit::bs1770::Meter::new(rate);
        s.l.iter().zip(&s.r).for_each(|(l, r)| {
            m.push(*l as f64, *r as f64);
        });
        m.integrated()
    };
    for (gain, freq) in [(9.0, 200.0), (-9.0, 800.0), (9.0, 3000.0)] {
        let play = |on: f32| {
            let mut rig = put(Rig::new(&SPEC, rate), 0, &plan(Shape::Bell, freq, gain, 0.6, 2)).with(P::AUTO_GAIN, on);
            loudness(&rig.play(&[], 4.0, Some(&m))) - loudness(&m)
        };
        let (without, with) = (play(0.0), play(1.0));
        println!("{gain} dB at {freq} Hz: {without:.1} dB louder, {with:.1} dB with the switch");
        assert!(with.abs() < 2.5, "{gain} dB at {freq} Hz: {without:.1}, {with:.1}");
    }
}

#[test]
fn nothing_is_nothing() {
    // Without bands the sound goes through bit by bit.
    let rate = 48_000.0;
    let m = music(rate, 1.0);
    let s = Rig::new(&SPEC, rate).play(&[], 1.0, Some(&m));
    assert!(s.l.iter().zip(&m.l).all(|(a, b)| (a - b).abs() < 1e-7));
}

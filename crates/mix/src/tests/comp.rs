use super::answer;
use crate::comp::{Law, P, S, SPEC, STYLES, at, cell};
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_dsp::db;

const RATE: f32 = 48_000.0;

#[test]
fn passes_the_common_check() {
    check(&SPEC);
}

fn rig(style: usize) -> Rig {
    Rig::new(&SPEC, RATE).with(P::STYLE, style as f32).with(P::KNEE, 0.0)
}

/// Level of a steady tone after the compressor has come to rest, in dB.
fn steady(rig: &mut Rig, freq: f32, level: f32) -> f32 {
    rig.play(&[], 4.0, Some(&sine(RATE, freq, db(level), 4.0))).cut(3.0, 4.0).tone(freq)
}

#[test]
fn threshold_and_ratio_are_exact() {
    for style in 0..9 {
        for (threshold, ratio, level) in
            [(-20.0, 2.0, -10.0), (-20.0, 4.0, -2.0), (-30.0, 10.0, -6.0), (-20.0, 4.0, -30.0), (-40.0, 1.5, -10.0)]
        {
            // Times that do not follow the wave.
            let mut r = rig(style).with(P::THRESHOLD, threshold).with(P::RATIO, ratio).with(P::ATTACK, 0.001).with(P::RELEASE, 1.0);
            let got = steady(&mut r, 1000.0, level);
            // Styles have knees and bends of their own, which are part of the law that is drawn.
            let law = Law::read(|i| {
                r.run.defs[i].plain(
                    r.run.defs[i].norm(
                        match i {
                            i if i == P::STYLE as usize => style as f32,
                            i if i == P::THRESHOLD as usize => threshold,
                            i if i == P::RATIO as usize => ratio,
                            i if i == P::KNEE as usize => 0.0,
                            i => r.run.defs[i].default(),
                        },
                        r.run.defs.len(),
                    ),
                    r.run.defs.len(),
                )
            });
            let want = law.out(level);
            assert!(
                (got - want).abs() < 0.25,
                "{}: {level} dB over {threshold} dB with {ratio}:1 gives {got:.2} instead of {want:.2} dB",
                STYLES[style]
            );
            if matches!(style, 0 | 1 | 5) {
                let book = if level > threshold { threshold + (level - threshold) / ratio } else { level };
                assert!((got - book).abs() < 0.25, "{}: {got:.2} instead of {book:.2} dB", STYLES[style]);
            }
        }
    }
}

#[test]
fn lifting_and_both_ways() {
    // Lift: 20 dB below the threshold with 2:1 comes 10 dB up.
    let mut r = rig(10).with(P::THRESHOLD, -20.0).with(P::RATIO, 2.0).with(P::ATTACK, 0.001).with(P::RELEASE, 0.2);
    let got = steady(&mut r, 1000.0, -40.0);
    assert!((got + 30.0).abs() < 0.5, "{got}");
    let mut r = rig(10).with(P::THRESHOLD, -20.0).with(P::RATIO, 2.0);
    assert!((steady(&mut r, 1000.0, -10.0) + 10.0).abs() < 0.2);
    // Both ways: the loud goes down, the quiet comes up, silence stays silent.
    let mut r = rig(11).with(P::THRESHOLD, -20.0).with(P::RATIO, 4.0).with(P::RANGE, 30.0).with(P::ATTACK, 0.001);
    let (loud, quiet) = (steady(&mut r, 1000.0, -8.0), steady(&mut r, 1000.0, -50.0));
    assert!((loud + 17.0).abs() < 0.8, "{loud}");
    assert!((quiet + 36.5).abs() < 1.2, "{quiet}");
    let still = r.play(&[], 2.0, None).cut(1.0, 2.0);
    assert!(still.peak() < 1e-6);
}

/// A tone that becomes louder at one second and quiet again at two.
fn step(freq: f32, low: f32, high: f32) -> Sound {
    let mut s = sine(RATE, freq, 1.0, 4.0);
    for (k, (l, r)) in s.l.iter_mut().zip(&mut s.r).enumerate() {
        let g = if (48_000..96_000).contains(&k) { db(high) } else { db(low) };
        *l *= g;
        *r *= g;
    }
    s
}

/// Gain in dB over time, from the peaks of each period.
fn gains(wet: &Sound, dry: &Sound, period: usize) -> Vec<f32> {
    let top = |x: &[f32]| x.iter().fold(0f32, |m, x| m.max(x.abs()));
    wet.l.chunks(period).zip(dry.l.chunks(period)).map(|(w, d)| 20.0 * (top(w) / top(d).max(1e-9)).max(1e-9).log10()).collect()
}

#[test]
fn attack_and_release_take_the_time_that_is_set() {
    // The clean style: 63 percent of the way after the time on the knob.
    let dry = step(3000.0, -40.0, -10.0);
    let period = 16;
    for (attack, release) in [(0.010, 0.1), (0.030, 0.3), (0.1, 0.5)] {
        let mut r = rig(0).with(P::THRESHOLD, -30.0).with(P::RATIO, 4.0).with(P::ATTACK, attack).with(P::RELEASE, release);
        let g = gains(&r.play(&[], 4.0, Some(&dry)), &dry, period);
        let way = |t: f32| g[((1.0 + t) * RATE) as usize / period];
        let there = 15.0 * (1.0 - (-1f32).exp());
        assert!((way(attack) + there).abs() < 0.6, "attack {attack}: {} instead of {there}", way(attack));
        let back = g[((2.0 + release) * RATE) as usize / period];
        assert!((back + 15.0 * (-1f32).exp()).abs() < 0.6, "release {release}: {back}");
    }
    // Hold keeps the reduction for its time.
    let mut r = rig(0).with(P::THRESHOLD, -30.0).with(P::RATIO, 4.0).with(P::ATTACK, 0.001).with(P::RELEASE, 0.02).with(P::HOLD, 0.2);
    let g = gains(&r.play(&[], 4.0, Some(&dry)), &dry, period);
    let at = |t: f32| g[(t * RATE) as usize / period];
    assert!((at(2.19) + 15.0).abs() < 0.3 && at(2.35) > -0.3, "{} {}", at(2.19), at(2.35));
}

#[test]
fn styles_behave_differently() {
    // The same knobs, twelve results.
    let m = music(RATE, 3.0);
    let all: Vec<Sound> = (0..12).map(|s| rig(s).with(P::THRESHOLD, -26.0).with(P::RATIO, 5.0).play(&[], 3.0, Some(&m))).collect();
    for a in 0..12 {
        for b in 0..a {
            let d: f32 = all[a].l.iter().zip(&all[b].l).map(|(x, y)| (x - y).powi(2)).sum::<f32>() / all[a].l.len() as f32;
            assert!(d.sqrt() > 0.0006, "{} and {} are the same", STYLES[a], STYLES[b]);
        }
    }
    // The one that lets hits through has louder peaks than the clean one.
    let punch = rig(1).with(P::THRESHOLD, -30.0).with(P::RATIO, 6.0).with(P::ATTACK, 0.02).play(&[], 3.0, Some(&m));
    let clean = rig(0).with(P::THRESHOLD, -30.0).with(P::RATIO, 6.0).with(P::ATTACK, 0.02).play(&[], 3.0, Some(&m));
    assert!(punch.peak() / punch.rms() > clean.peak() / clean.rms() * 0.98);
}

#[test]
fn a_slow_part_lets_go_in_two_steps() {
    let dry = step(1000.0, -40.0, -10.0);
    let mut r = rig(6).with(P::THRESHOLD, -30.0).with(P::RATIO, 4.0).with(P::RELEASE, 0.06);
    let g = gains(&r.play(&[], 4.0, Some(&dry)), &dry, 48);
    let at = |t: f32| g[(t * 1000.0) as usize];
    let full = at(1.95);
    // Half of it is gone soon, the rest takes its time.
    assert!(at(2.15) > full * 0.62, "{full} {}", at(2.15));
    assert!(at(2.5) < full * 0.12, "{full} {}", at(2.5));
}

#[test]
fn the_delay_is_as_reported() {
    for over in 0..6 {
        for look in [0.0, 2.0, 6.0] {
            let mut r = Rig::new(&SPEC, RATE).with(P::THRESHOLD, 0.0).with(P::RATIO, 1.0).with(P::OVER, over as f32).with(P::LOOK, look);
            let [l, _] = answer(&mut r, 0.5, 0.5);
            let peak = (0..l.len()).max_by(|a, b| l[*a].abs().total_cmp(&l[*b].abs())).unwrap_or(0);
            assert_eq!(peak, r.run.latency(), "{over} {look}");
        }
    }
}

#[test]
fn looking_ahead_catches_the_first_peak() {
    let dry = step(1000.0, -40.0, -4.0);
    let peak = |look: f32| {
        rig(0).with(P::THRESHOLD, -20.0).with(P::RATIO, 100.0).with(P::ATTACK, 0.0005).with(P::LOOK, look).play(&[], 4.0, Some(&dry)).peak()
    };
    let (without, with) = (20.0 * peak(0.0).log10(), 20.0 * peak(4.0).log10());
    assert!(without > -14.0 && with < -18.5, "{without:.1} {with:.1}");
}

#[test]
fn mix_link_and_places() {
    // Nothing of it: bit by bit the same. Twice of it: twice the change.
    let m = music(RATE, 2.0);
    let play = |mix: f32| rig(0).with(P::THRESHOLD, -30.0).with(P::MIX, mix).play(&[], 2.0, Some(&m));
    let (none, one, two) = (play(0.0), play(1.0), play(2.0));
    for k in (0..m.l.len()).step_by(37) {
        assert!((none.l[k] - m.l[k]).abs() < 1e-6);
        assert!((two.l[k] - (2.0 * one.l[k] - m.l[k])).abs() < 1e-5);
    }
    // Loud left, quiet right: linked both go down, on their own only the left one.
    let mut s = sine(RATE, 1000.0, db(-6.0), 3.0);
    s.r.iter_mut().for_each(|x| *x *= db(-30.0));
    for (link, want) in [(1.0, -11.25), (0.0, 0.0), (0.5, -5.6)] {
        let out = rig(0)
            .with(P::THRESHOLD, -21.0)
            .with(P::RATIO, 4.0)
            .with(P::RELEASE, 1.0)
            .with(P::LINK, link)
            .play(&[], 3.0, Some(&s))
            .cut(2.0, 3.0);
        let right = Sound { l: out.r.clone(), r: out.r.clone(), rate: RATE }.tone(1000.0) + 36.0;
        if link == 0.5 {
            assert!((-9.0..-1.0).contains(&right), "{right}");
        } else {
            assert!((right - want).abs() < 0.3, "{link}: {right} instead of {want}");
        }
    }
    // The middle alone: a pure side signal stays, a pure middle goes down.
    let mid = sine(RATE, 1000.0, db(-6.0), 3.0);
    let mut side = sine(RATE, 1000.0, db(-6.0), 3.0);
    side.r.iter_mut().for_each(|x| *x = -*x);
    for (place, a, b) in [(1.0, -11.25, 0.0), (2.0, 0.0, -11.25)] {
        for (s, want) in [(&mid, a), (&side, b)] {
            let out = rig(0)
                .with(P::THRESHOLD, -21.0)
                .with(P::RATIO, 4.0)
                .with(P::RELEASE, 1.0)
                .with(P::PLACE, place)
                .play(&[], 3.0, Some(s))
                .cut(2.0, 3.0);
            let left = Sound { l: out.l.clone(), r: out.l.clone(), rate: RATE }.tone(1000.0) + 6.0;
            assert!((left - want).abs() < 0.3, "place {place}: {left} instead of {want}");
        }
    }
}

#[test]
fn it_hears_through_its_filters_and_the_second_input() {
    // A steep low cut makes it deaf to the bass.
    let filter = |r: Rig| r.with(at(0, S::ON), 1.0).with(at(0, S::SHAPE), 2.0).with(at(0, S::FREQ), 400.0).with(at(0, S::SLOPE), 5.0);
    let set = |r: Rig| r.with(P::THRESHOLD, -30.0).with(P::RATIO, 4.0).with(P::RELEASE, 1.0);
    let (bass, high) = (steady(&mut filter(set(rig(0))), 60.0, -10.0), steady(&mut filter(set(rig(0))), 3000.0, -10.0));
    assert!((bass + 10.0).abs() < 0.1 && (high + 25.0).abs() < 0.3, "{bass} {high}");
    let mut r = set(rig(0)).with(P::TRIGGER, 1.0);
    r.side = Some(sine(RATE, 200.0, db(-10.0), 4.0));
    let got = steady(&mut r, 1000.0, -40.0);
    assert!((got + 55.0).abs() < 0.4, "{got}");
    // The beat: at 120 beats a minute it dips twice in a second.
    let dry = sine(RATE, 1000.0, 0.2, 4.0);
    let wet =
        set(rig(9)).with(P::TRIGGER, 2.0).with(P::RANGE, 12.0).with(P::ATTACK, 0.002).with(P::RELEASE, 0.08).play(&[], 4.0, Some(&dry));
    let g = gains(&wet, &dry, 48);
    let dips = g.windows(2).filter(|w| w[0] > -6.0 && w[1] <= -6.0).count();
    assert!((7..=9).contains(&dips), "{dips}");
}

#[test]
fn colour_adds_the_overtones_it_should_and_none_fold_back() {
    let tone = sine(RATE, 1000.0, 0.5, 2.0);
    for (kind, name) in [(1, "tube"), (2, "diode")] {
        let s = rig(0)
            .with(P::THRESHOLD, 0.0)
            .with(P::RATIO, 1.0)
            .with(P::COLOR, kind as f32)
            .with(P::HEAT, 12.0)
            .with(P::OVER, 3.0)
            .play(&[], 2.0, Some(&tone))
            .cut(1.0, 2.0);
        let (second, third) = (s.tone(2000.0) - s.tone(1000.0), s.tone(3000.0) - s.tone(1000.0));
        println!("{name}: second {second:.1} dB, third {third:.1} dB");
        assert!(third > -45.0);
        // Only the tube is lopsided.
        assert!(if kind == 1 { second > -45.0 } else { second < -90.0 });
    }
    // 7 kHz: the seventh overtone would come back at 1 kHz at the plain rate.
    let tone = sine(RATE, 7000.0, 0.8, 2.0);
    let play = |over: f32| {
        rig(0)
            .with(P::THRESHOLD, 0.0)
            .with(P::RATIO, 1.0)
            .with(P::COLOR, 2.0)
            .with(P::HEAT, 18.0)
            .with(P::OVER, over)
            .play(&[], 2.0, Some(&tone))
            .cut(1.0, 2.0)
            .tone(1000.0)
    };
    let (plain, inner) = (play(0.0), play(4.0));
    println!("folded back: {plain:.0} dB at the plain rate, {inner:.0} dB at 16x");
    assert!(plain > -60.0 && inner < -90.0);
}

#[test]
fn gain_by_itself_keeps_music_where_it_was() {
    let m = music(RATE, 4.0);
    for style in 0..9 {
        for threshold in [-15.0, -30.0] {
            let s = rig(style).with(P::THRESHOLD, threshold).with(P::RATIO, 4.0).with(P::AUTO_GAIN, 1.0).play(&[], 4.0, Some(&m));
            let d = 20.0 * (s.cut(0.5, 4.0).rms() / m.cut(0.5, 4.0).rms()).log10();
            println!("{} at {threshold} dB: {d:.1} dB", STYLES[style]);
            assert!(d.abs() < 4.0, "{} at {threshold} dB: {d:.1} dB", STYLES[style]);
        }
    }
}

#[test]
fn the_needle_shows_what_happens() {
    let mut r = rig(0).with(P::THRESHOLD, -30.0).with(P::RATIO, 4.0).with(P::RELEASE, 1.0);
    steady(&mut r, 1000.0, -10.0);
    let shown = r.shared.probe[cell::NOW].get();
    assert!((shown + 15.0).abs() < 0.3, "{shown}");
}

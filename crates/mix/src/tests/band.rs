use super::{answer, level};
use crate::band::{B, P, SPEC, at};
use crate::kit::bs1770::Meter;
use crate::kit::split::MOST;
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_dsp::db;

#[test]
fn passes_the_common_check() {
    check(&SPEC);
}

fn rig(rate: f32, set: &[(usize, f32)]) -> Rig {
    set.iter().fold(Rig::new(&SPEC, rate), |r, (i, v)| r.with(*i, *v))
}

const CUTS: [f32; 5] = [80.0, 300.0, 1000.0, 3500.0, 9000.0];

fn cuts(count: usize, slope: usize, phase: usize) -> Vec<(usize, f32)> {
    let mut all: Vec<_> = CUTS.iter().enumerate().map(|(k, f)| (P::X1 as usize + k, *f)).collect();
    all.extend([(P::COUNT as usize, count as f32 - 1.0), (P::SLOPE as usize, slope as f32), (P::PHASE as usize, phase as f32)]);
    all
}

#[test]
fn untouched_bands_add_up_to_the_whole() {
    let mut worst = 0f64;
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for count in [1, 2, 3, 6] {
            for slope in 0..3 {
                for phase in 0..2 {
                    let mut r = rig(rate, &cuts(count, slope, phase));
                    let [l, _] = answer(&mut r, 0.5, 0.5);
                    for f in [30.0, 80.0, 200.0, 1000.0, 3500.0, 8000.0, 15_000.0] {
                        let g = level(&l, f, rate) as f64 + 6.02;
                        worst = worst.max(g.abs());
                        assert!(g.abs() < 0.03, "{rate} Hz, {count} bands, slope {slope}, phase {phase}: {g} dB at {f} Hz");
                    }
                }
            }
        }
    }
    println!("sum of the bands: at most {worst:.4} dB off");
}

#[test]
fn the_delay_is_as_reported() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for (phase, look, over) in [(0, 0, 0), (0, 4, 0), (0, 0, 1), (0, 6, 3), (1, 0, 0), (1, 4, 2)] {
            let mut set = cuts(1, 1, phase);
            set.extend([(P::LOOK as usize, look as f32), (P::OVER as usize, over as f32)]);
            let mut r = rig(rate, &set);
            let [l, _] = answer(&mut r, 0.5, 0.5);
            let peak = (0..l.len()).max_by(|a, b| l[*a].abs().total_cmp(&l[*b].abs())).unwrap_or(0);
            assert_eq!(peak, r.run.latency(), "{rate} Hz, phase {phase}, look {look}, over {over}");
        }
    }
}

/// Level of a steady tone in the middle of a band after everything has settled, against what
/// goes in.
fn change(set: &[(usize, f32)], freq: f32, tone: f32) -> f32 {
    let rate = 48_000.0;
    let out = rig(rate, set).play(&[], 2.0, Some(&sine(rate, freq, db(tone), 2.0))).cut(1.2, 2.0);
    out.tone(freq) - tone
}

#[test]
fn lines_and_slopes_are_exact() {
    // Alone in one band, so that no border takes part.
    let base = |more: &[(usize, f32)]| {
        let mut all = cuts(1, 1, 0);
        all.extend([(at(0, B::HIGH), -20.0), (at(0, B::LOW), -40.0), (at(0, B::KNEE), 0.0), (at(0, B::RANGE), 48.0)]);
        all.extend(more);
        all
    };
    for (above, below, tone, want) in [
        (0.5, 0.0, -10.0, -5.0),
        (0.75, 0.0, -8.0, -9.0),
        (1.0, 0.0, -5.0, -15.0),
        (0.5, 0.0, -30.0, 0.0),
        (-1.0 / 3.0, 0.0, -14.0, 6.0),
        (0.0, 0.5, -50.0, 5.0),
        (0.0, 1.0, -55.0, 15.0),
        (0.0, -1.0 / 3.0, -50.0, -10.0),
        (0.0, 0.5, -30.0, 0.0),
        (0.5, 0.5, -10.0, -5.0),
        (0.5, 0.5, -50.0, 5.0),
    ] {
        let got = change(&base(&[(at(0, B::ABOVE), above), (at(0, B::BELOW), below)]), 1000.0, tone);
        assert!((got - want).abs() < 0.15, "above {above:.2}, below {below:.2} at {tone} dB: {got:.2} instead of {want}");
    }
    // Range and amount.
    let got = change(&base(&[(at(0, B::ABOVE), 1.0), (at(0, B::RANGE), 6.0)]), 1000.0, -5.0);
    assert!((got + 6.0).abs() < 0.1, "{got}");
    let got = change(&base(&[(at(0, B::ABOVE), 0.5), (P::AMOUNT as usize, 2.0)]), 1000.0, -10.0);
    assert!((got + 10.0).abs() < 0.15, "{got}");
    // The middle of a round corner of 12 dB is an eighth of it deep.
    let got = change(&base(&[(at(0, B::ABOVE), 1.0), (at(0, B::KNEE), 12.0)]), 1000.0, -20.0);
    assert!((got + 1.5).abs() < 0.1, "{got}");
    // Silence is not lifted.
    assert!(change(&base(&[(at(0, B::BELOW), 1.0)]), 1000.0, -90.0).abs() < 0.5);
}

#[test]
fn only_the_band_that_is_meant_moves() {
    for phase in 0..2 {
        for (b, f) in [(0, 35.0), (1, 155.0), (2, 550.0), (3, 1900.0), (4, 5600.0), (5, 15_000.0)] {
            let mut set = cuts(6, 2, phase);
            set.extend([(at(b, B::HIGH), -30.0), (at(b, B::ABOVE), 1.0), (at(b, B::KNEE), 0.0), (at(b, B::RANGE), 12.0)]);
            for (k, g) in [35.0, 155.0, 550.0, 1900.0, 5600.0, 15_000.0].into_iter().enumerate() {
                let got = change(&set, g, -10.0);
                // Neighbours overlap: with 48 dB per octave a band that is 1.4 octaves wide still
                // leaves 4 % of its middle to the others, and that part is not pressed. So the
                // right answer is not a flat -12 dB, but follows from the filters.
                // Without delay the filters are digital ones, which bend the frequencies near the top.
                let bent = |f: f32| if phase == 0 { (std::f32::consts::PI * f / 48_000.0).tan() } else { f };
                let above = |k: usize| 1.0 / (1.0 + (bent(CUTS[k]) / bent(g)).powi(8));
                let low = if b == 0 { 1.0 } else { above(b - 1) };
                let own = low * if b == 5 { 1.0 } else { 1.0 - above(b) };
                let less = (-10.0 + 20.0 * own.max(1e-9).log10() + 30.0).clamp(0.0, 12.0);
                let want = 20.0 * (1.0 - own + own * db(-less)).log10();
                assert!((got - want).abs() < 0.1, "phase {phase}, band {} ({f} Hz): {got:.2} instead of {want:.2} dB at {g} Hz", b + 1);
                assert!(if k == b { want < -10.5 } else { want > -0.5 });
            }
        }
    }
}

#[test]
fn second_input_solo_silence_width_and_places() {
    let rate = 48_000.0;
    let tone = sine(rate, 1000.0, 0.1, 1.5);
    let mut set = cuts(1, 1, 0);
    set.extend([(at(0, B::KEY), 1.0), (at(0, B::HIGH), -30.0), (at(0, B::ABOVE), 1.0), (at(0, B::RANGE), 10.0)]);
    let mut r = rig(rate, &set);
    r.side = Some(sine(rate, 1000.0, 0.9, 1.5));
    let pressed = r.play(&[], 1.5, Some(&tone)).cut(1.0, 1.5).tone(1000.0);
    let alone = rig(rate, &set).play(&[], 1.5, Some(&tone)).cut(1.0, 1.5).tone(1000.0);
    assert!((pressed + 30.0).abs() < 0.2 && (alone + 20.0).abs() < 0.05, "{pressed} {alone}");

    // A band that listens to another one is moved by that one alone.
    let mut two = sine(rate, 3000.0, 0.1, 1.5);
    let bass = sine(rate, 60.0, 0.5, 1.5);
    two.l.iter_mut().chain(&mut two.r).zip(bass.l.iter().chain(&bass.r)).for_each(|(x, b)| *x += b);
    let mut set = cuts(3, 2, 0);
    set.extend([(at(2, B::KEY), 2.0), (at(2, B::HIGH), -30.0), (at(2, B::ABOVE), 1.0), (at(2, B::RANGE), 12.0)]);
    let pressed = rig(rate, &set).play(&[], 1.5, Some(&two)).cut(1.0, 1.5);
    let still = rig(rate, &set).play(&[], 1.5, Some(&sine(rate, 3000.0, 0.1, 1.5))).cut(1.0, 1.5);
    assert!(
        (pressed.tone(3000.0) + 32.0).abs() < 0.1 && (pressed.tone(60.0) + 6.02).abs() < 0.1,
        "{} {}",
        pressed.tone(3000.0),
        pressed.tone(60.0)
    );
    assert!((still.tone(3000.0) + 20.0).abs() < 0.1, "{}", still.tone(3000.0));

    let loud = |more: &[(usize, f32)], f: f32| {
        let mut set = cuts(3, 2, 0);
        set.extend(more);
        rig(rate, &set).play(&[], 1.0, Some(&sine(rate, f, 0.1, 1.0))).cut(0.5, 1.0).tone(f) + 20.0
    };
    assert!(loud(&[(at(1, B::SOLO), 1.0)], 160.0).abs() < 0.2 && loud(&[(at(1, B::SOLO), 1.0)], 3000.0) < -40.0);
    assert!(loud(&[(at(1, B::MUTE), 1.0)], 160.0) < -20.0 && loud(&[(at(1, B::MUTE), 1.0)], 3000.0).abs() < 0.1);

    // Only the sides are pressed, and a width of nothing leaves the middle.
    let mut wide = tone.cut(0.0, 1.5);
    for (k, r) in wide.r.iter_mut().enumerate() {
        *r = 0.1 * (std::f32::consts::TAU * 1700.0 * k as f32 / rate).sin();
        let (m, s) = (wide.l[k], *r);
        wide.l[k] = m + s;
        *r = m - s;
    }
    let sides = |more: &[(usize, f32)]| {
        let mut set = cuts(1, 1, 0);
        set.extend(more);
        let out = rig(rate, &set).play(&[], 1.5, Some(&wide)).cut(1.0, 1.5);
        let part = |sign: f32| Sound {
            l: out.l.iter().zip(&out.r).map(|(l, r)| 0.5 * (l + sign * r)).collect(),
            r: out.l.iter().zip(&out.r).map(|(l, r)| 0.5 * (l + sign * r)).collect(),
            rate,
        };
        (part(1.0).tone(1000.0) + 20.0, part(-1.0).tone(1700.0) + 20.0)
    };
    let (m, s) = sides(&[(at(0, B::PLACE), 2.0), (at(0, B::HIGH), -40.0), (at(0, B::ABOVE), 1.0), (at(0, B::RANGE), 9.0)]);
    assert!(m.abs() < 0.05 && (s + 9.0).abs() < 0.1, "{m} {s}");
    let (m, s) = sides(&[(at(0, B::WIDTH), 0.0)]);
    assert!(m.abs() < 0.05 && s < -80.0, "{m} {s}");
}

#[test]
fn loudness_is_kept() {
    let rate = 48_000.0;
    let m = music(rate, 8.0);
    let loud = |s: &Sound| {
        let mut meter = Meter::new(rate);
        s.l.iter().zip(&s.r).for_each(|(l, r)| {
            meter.push(*l as f64, *r as f64);
        });
        meter.integrated()
    };
    let want = loud(&m.cut(3.0, 8.0));
    for name in ["Everything forward", "Six flat bands", "Dense and loud", "Hits jump out"] {
        let out = Rig::new(&SPEC, rate).preset(name).play(&[], 8.0, Some(&m)).cut(3.0, 8.0);
        let d = loud(&out) - want;
        let hard = Rig::new(&SPEC, rate).preset(name).with(P::SOFT_TOP, 0.0).play(&[], 8.0, Some(&m)).cut(3.0, 8.0);
        println!("{name}: {d:+.1} LU, without the ceiling {:+.1} LU and a peak of {:.2}", loud(&hard) - want, hard.peak());
        assert!(d.abs() < 3.2, "{name}: {d}");
    }
}

#[test]
fn lifting_and_pressing_make_music_denser() {
    let rate = 48_000.0;
    let m = music(rate, 6.0);
    let crest = |s: &Sound| 20.0 * (s.peak() / s.rms()).log10();
    // How far loud and quiet moments of 50 ms lie apart, without the loudest and quietest tenth.
    // The first version of this test asked for a smaller crest. That is the wrong question: every
    // band lets beginnings through by 10 dB on purpose, and at the same loudness a sound with
    // less bass has a smaller mean. Both make the crest larger while the music gets denser.
    let spread = |s: &Sound| {
        let mut all: Vec<f32> =
            s.l.chunks_exact(2400).map(|c| 10.0 * (c.iter().map(|x| x * x).sum::<f32>() / 2400.0).max(1e-9).log10()).collect();
        all.sort_by(f32::total_cmp);
        all[all.len() * 9 / 10] - all[all.len() / 10]
    };
    let before = m.cut(2.0, 6.0);
    let hear = |time: f32| Rig::new(&SPEC, rate).preset("Everything forward").with(P::TIME, time).play(&[], 6.0, Some(&m)).cut(2.0, 6.0);
    let (out, quick) = (hear(1.0), hear(0.2));
    println!(
        "spread {:.1} dB, five times as quick {:.1} dB, before {:.1} dB; crest {:.1} dB, before {:.1} dB",
        spread(&out),
        spread(&quick),
        spread(&before),
        crest(&out),
        crest(&before)
    );
    // With the usual times it breathes between the hits, which are closer together than its
    // release is long; only the quick one can fill the gaps.
    assert!(spread(&out) < spread(&before) - 2.0 && out.peak() <= 1.0);
    assert!(spread(&quick) < 0.6 * spread(&before));
    assert!(at(MOST - 1, B::KEY) + 1 == crate::band::DEFS.len());
}

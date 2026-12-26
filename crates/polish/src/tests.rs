use crate::{clear, ess, room, spectral::WAY_TABLE};
use std::sync::Arc;
use wright_core::harness::{Rig, Sound, check, music, noise, sine};
use wright_core::{Runner, Shared, Spec};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

mod fizz;
mod punch;
mod sounds;
#[path = "../../mix/src/tests/sources.rs"]
mod sources;
mod wide;

/// A plugin that was switched on with one of the three ways to work.
fn rig(spec: &'static Spec, way: usize) -> Rig {
    let shared = Arc::new(Shared::new(spec.all_defs().len()));
    shared.set_array(WAY_TABLE, vec![way as f32]);
    Rig { spec, run: Runner::new(spec, RATE, shared.clone(), true), shared, block: 256, side: None }
}

fn add(a: &Sound, b: &Sound) -> Sound {
    let sum = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(p, q)| p + q).collect();
    Sound { l: sum(&a.l, &b.l), r: sum(&a.r, &b.r), rate: a.rate }
}

/// Largest difference between `a`, which comes `late` samples later, and `b`, in dB.
fn differs(a: &Sound, b: &Sound, late: usize) -> f32 {
    let mut most = 0f32;
    for i in late + 4096..a.l.len() {
        most = most.max((a.l[i] - b.l[i - late]).abs()).max((a.r[i] - b.r[i - late]).abs());
    }
    to_db(most)
}

/// Share of one processor core at 48 kHz. Other programs run on this PC, so the quickest of many
/// short pieces counts.
fn load(r: &mut Rig) -> f32 {
    let x = music(RATE, 0.1);
    r.play(&[], 0.1, Some(&x));
    (0..25)
        .map(|_| {
            let t = std::time::Instant::now();
            r.play(&[], 0.1, Some(&x));
            t.elapsed().as_secs_f32() / 0.1
        })
        .fold(f32::MAX, f32::min)
        * 100.0
}

/// `cargo test ... -- --ignored load --nocapture`
#[test]
#[ignore = "prints how much work every plugin is"]
fn loads() {
    for spec in crate::ALL {
        let mut all: Vec<(f32, String)> =
            (spec.presets)().iter().map(|p| (load(&mut Rig::new(spec, RATE).load(p)), p.name.clone())).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!(
            "{:<14} {:>4} parameters, {:>3} sounds, most {:.1} % ({}), middle {:.1} %",
            spec.id,
            spec.defs.len(),
            all.len(),
            all[0].0,
            all[0].1,
            all[all.len() / 2].0
        );
    }
}

/// Pink-like noise with a ringing tone in it.
fn ringing(freq: f32, level: f32) -> Sound {
    add(&noise(RATE, 0.1, 3.0), &sine(RATE, freq, level, 3.0))
}

/// Level of a sixth of an octave.
fn band(s: &Sound, f: f32) -> f32 {
    let mono = s.mono();
    let n = 1 << 16;
    let spectrum = wright_dsp::spectrum::amplitude_spectrum(&mono[..n]);
    let at = |f: f32| (f * n as f32 / RATE) as usize;
    let sum: f64 = spectrum[at(f * 0.94)..at(f * 1.06)].iter().map(|x| x * x).sum();
    10.0 * sum.log10() as f32
}

/// With silence behind it, long enough for [`band`].
fn padded(s: &Sound) -> Sound {
    let mut s = Sound { l: s.l.clone(), r: s.r.clone(), rate: s.rate };
    s.l.resize(1 << 17, 0.0);
    s.r.resize(1 << 17, 0.0);
    s
}

mod clearwright {
    use super::*;
    use clear::P;

    #[test]
    fn passes_the_common_checks() {
        check(&clear::SPEC);
    }

    #[test]
    fn a_planted_ring_goes_down_and_the_rest_stays() {
        for way in 0..3 {
            for (freq, least) in [(400.0, 9.0), (3000.0, 12.0), (9000.0, 12.0)] {
                let x = ringing(freq, 0.2);
                let y = rig(&clear::SPEC, way).with(P::DEPTH, 0.8).with(P::SHARP, 0.8).play(&[], 3.0, Some(&x));
                let (a, b) = (x.cut(1.0, 3.0), y.cut(1.0, 3.0));
                let less = a.tone(freq) - b.tone(freq);
                println!("way {way}, {freq} Hz: {less:.1} dB less");
                assert!(less > least, "way {way}, {freq} Hz: only {less:.1} dB less");
                // A third of an octave away and further, the noise has its old level.
                for other in [100.0, 200.0, 800.0, 1500.0, 6000.0, 14_000.0] {
                    let (p, q) = (band(&a, other), band(&b, other));
                    assert!((p - q).abs() < 0.8, "way {way}, ring at {freq}: {other} Hz changed from {p:.1} to {q:.1} dB");
                }
            }
        }
    }

    #[test]
    fn removed_part_and_result_add_up_to_the_input() {
        let x = music(RATE, 1.5);
        for way in 0..3 {
            for (place, link, part) in [(0.0, 1.0, 1.0), (1.0, 0.0, 0.6)] {
                let make = |listen: f32| {
                    let r = rig(&clear::SPEC, way)
                        .with(P::DEPTH, 0.9)
                        .with(P::PLACE, place)
                        .with(P::LINK, link)
                        .with(P::MIX, part)
                        .with(P::LISTEN, listen);
                    let late = r.run.latency();
                    let mut r = r;
                    (r.play(&[], 1.5, Some(&x)), late)
                };
                let ((y, late), (gone, _)) = (make(0.0), make(1.0));
                assert_eq!(late, [2048, 1024, 0][way]);
                assert!(gone.rms() > 0.001, "nothing was removed");
                let d = differs(&add(&y, &gone), &x, late);
                assert!(d < -90.0, "way {way}: {d:.1} dB are missing");
            }
        }
    }

    #[test]
    fn at_depth_zero_nothing_changes() {
        let x = music(RATE, 1.5);
        for way in 0..3 {
            let mut r = rig(&clear::SPEC, way).with(P::DEPTH, 0.0);
            let late = r.run.latency();
            let d = differs(&r.play(&[], 1.5, Some(&x)), &x, late);
            assert!(d < -90.0, "way {way}: {d:.1} dB");
        }
    }

    #[test]
    fn soft_mode_does_not_care_about_the_level() {
        let less = |scale: f32, mode: f32| {
            let mut x = ringing(3000.0, 0.2);
            x.l.iter_mut().chain(&mut x.r).for_each(|v| *v *= scale);
            let y = rig(&clear::SPEC, 0).with(P::MODE, mode).with(P::DEPTH, 0.5).play(&[], 3.0, Some(&x));
            x.cut(1.0, 3.0).tone(3000.0) - y.cut(1.0, 3.0).tone(3000.0)
        };
        assert!((less(1.0, 0.0) - less(0.1, 0.0)).abs() < 0.3, "{} {}", less(1.0, 0.0), less(0.1, 0.0));
        assert!(less(1.0, 1.0) > less(0.1, 1.0) + 8.0, "{} {}", less(1.0, 1.0), less(0.1, 1.0));
    }

    #[test]
    fn the_side_input_steers() {
        let x = noise(RATE, 0.1, 3.0);
        let mut r = rig(&clear::SPEC, 0).with(P::SIDE, 1.0).with(P::DEPTH, 0.8);
        r.side = Some(ringing(3000.0, 0.2));
        let y = r.play(&[], 3.0, Some(&x));
        let level = |s: &Sound, f: f32| band(&s.cut(1.0, 3.0), f);
        let (at, off) = (level(&x, 3000.0) - level(&y, 3000.0), level(&x, 800.0) - level(&y, 800.0));
        assert!(at > 4.0 && off.abs() < 0.5, "{at:.1} dB at the tone, {off:.1} dB beside it");
    }
}

mod duckwright {
    use super::*;
    use room::P;

    #[test]
    fn passes_the_common_checks() {
        check(&room::SPEC);
    }

    /// How much less there is of a third of an octave, once everything has settled.
    fn less(r: Rig, side: Sound, f: f32) -> f32 {
        let x = noise(RATE, 0.1, 3.0);
        let mut r = r;
        r.side = Some(side);
        let y = r.play(&[], 3.0, Some(&x));
        band(&x.cut(1.0, 3.0), f) - band(&y.cut(1.0, 3.0), f)
    }

    #[test]
    fn a_band_moves_by_the_amount_times_what_is_above_the_start() {
        for way in 0..3 {
            for (freq, amount, level) in
                [(room::hz(16), 0.5, 0.1), (room::hz(16), 0.25, 0.1), (room::hz(24), 0.5, 0.2), (room::hz(9), 0.4, 0.3)]
            {
                let r = rig(&room::SPEC, way).with(P::AMOUNT, amount).with(P::RANGE, 48.0).with(P::BLUR, 0.0);
                let want = amount * (to_db(level) + 42.0);
                let got = less(r, sine(RATE, freq, level, 3.0), freq);
                println!("way {way}, {freq:.0} Hz: {got:.2} dB, {want:.2} wanted");
                assert!((got - want).abs() < 0.8, "way {way}, {freq:.0} Hz: {got:.2} instead of {want:.2} dB");
                let r = rig(&room::SPEC, way).with(P::AMOUNT, amount).with(P::RANGE, 48.0).with(P::BLUR, 0.0);
                let beside = less(r, sine(RATE, freq, level, 3.0), freq * 1.8);
                // One step of the spectrum is 23 Hz, so that deep notes cannot be told apart as finely.
                assert!(beside.abs() < if freq < 250.0 { 0.5 } else { 0.2 }, "way {way}: {beside:.2} dB beside {freq:.0} Hz");
            }
        }
    }

    #[test]
    fn it_can_lift_and_it_keeps_its_limits() {
        let f = room::hz(16);
        let lift = less(rig(&room::SPEC, 0).with(P::WAY, 1.0).with(P::BLUR, 0.0), sine(RATE, f, 0.1, 3.0), f);
        assert!((lift + 11.0).abs() < 0.8, "{lift}");
        let most = less(rig(&room::SPEC, 0).with(P::RANGE, 6.0).with(P::BLUR, 0.0), sine(RATE, f, 0.5, 3.0), f);
        assert!((most - 6.0).abs() < 0.5, "{most}");
        let outside = less(rig(&room::SPEC, 0).with(P::HIGH, 300.0), sine(RATE, f, 0.5, 3.0), f);
        assert!(outside.abs() < 0.05, "{outside}");
    }

    #[test]
    fn removed_part_and_result_add_up_and_without_a_side_nothing_changes() {
        let x = music(RATE, 1.5);
        for way in 0..3 {
            let make = |listen: f32, there: bool| {
                let mut r = rig(&room::SPEC, way).with(P::AMOUNT, 0.8).with(P::PLACE, 1.0).with(P::LISTEN, listen);
                r.side = there.then(|| noise(RATE, 0.3, 1.5));
                let late = r.run.latency();
                (r.play(&[], 1.5, Some(&x)), late)
            };
            let ((y, late), (gone, _)) = (make(0.0, true), make(1.0, true));
            assert!(gone.rms() > 0.01);
            let d = differs(&add(&y, &gone), &x, late);
            assert!(d < -90.0, "way {way}: {d:.1} dB are missing");
            let d = differs(&make(0.0, false).0, &x, late);
            assert!(d < -90.0, "way {way}: {d:.1} dB without a side input");
        }
    }

    #[test]
    fn looking_ahead_moves_the_gap_forward() {
        // The second input starts at 1 s. When has the first one lost half of what it loses?
        let half = |way: usize, ahead: f32| {
            let f = room::hz(20);
            let mut s = sine(RATE, f, 0.3, 2.0);
            s.l.iter_mut().chain(&mut s.r).enumerate().for_each(|(i, x)| {
                if i % 96_000 < 48_000 {
                    *x = 0.0
                }
            });
            let mut r = rig(&room::SPEC, way)
                .with(P::AHEAD, ahead)
                .with(P::ATTACK, 0.0005)
                .with(P::SLOW, 0.0)
                .with(P::RANGE, 12.0)
                .with(P::AMOUNT, 1.0)
                .with(P::QUALITY, 2.0);
            r.side = Some(s);
            let late = r.run.latency();
            let y = r.play(&[], 2.0, Some(&sine(RATE, f, 0.3, 2.0)));
            // The height of the wave over one period.
            let period = (RATE / f) as usize + 1;
            let top = |at: usize| y.l[at + late..at + late + period].iter().fold(0f32, |m, x| m.max(x.abs()));
            let line = 0.3 * wright_dsp::db(-6.0);
            let at = (40_000..70_000).find(|k| top(*k) < line).unwrap_or(0);
            (at as f32 - 48_000.0) / 48.0
        };
        for way in 0..3 {
            println!(
                "way {way}: half of the gap is there {:.1} ms after the start, with 10 ms ahead {:.1} ms",
                half(way, 0.0),
                half(way, 0.01)
            );
        }
        assert!((half(0, 0.0) - half(0, 0.01) - 10.0).abs() < 1.5);
        assert!((half(1, 0.0) - half(1, 0.01) - 10.0).abs() < 1.5);
        assert!(half(0, 0.0).abs() < 1.5 && half(1, 0.0).abs() < 1.5, "{} {}", half(0, 0.0), half(1, 0.0));
        assert!(half(2, 0.0) < 8.0, "{}", half(2, 0.0));
    }
}

mod esswright {
    use super::*;
    use ess::P;
    use wright_dsp::db;
    use wright_dsp::svf::{Svf, Tune};

    /// Noise between two frequencies with this level (RMS in dB).
    fn hiss(from: f32, to: f32, level: f32, seconds: f32) -> Sound {
        let mut s = noise(RATE, 0.3, seconds);
        for c in [&mut s.l, &mut s.r] {
            let mut f = [Svf::default(); 4];
            let (a, b) = (Tune::q(from, 0.707, RATE), Tune::q(to, 0.707, RATE));
            for x in c.iter_mut() {
                let y = f[0].tick(*x, &a).high;
                let y = f[1].tick(y, &a).high;
                let y = f[2].tick(y, &b).low;
                *x = f[3].tick(y, &b).low;
            }
        }
        let k = db(level) / s.rms();
        s.l.iter_mut().chain(&mut s.r).for_each(|x| *x *= k);
        s
    }

    fn vowel(level: f32, seconds: f32) -> Sound {
        let mut s = sine(RATE, 150.0, 0.0, seconds);
        for i in 0..s.l.len() {
            let t = i as f32 / RATE;
            let x: f32 = (1..30)
                .map(|h| {
                    let f = 150.0 * h as f32;
                    let shape = 1.0 / (1.0 + ((f - 500.0) / 200.0).powi(2))
                        + 0.5 / (1.0 + ((f - 1500.0) / 250.0).powi(2))
                        + 0.25 / (1.0 + ((f - 2600.0) / 300.0).powi(2));
                    shape * (std::f32::consts::TAU * f * t + h as f32 * h as f32).sin()
                })
                .sum();
            s.l[i] = x;
            s.r[i] = x;
        }
        let k = db(level) / s.rms();
        s.l.iter_mut().chain(&mut s.r).for_each(|x| *x *= k);
        s
    }

    /// Parts one after the other, with short fades.
    fn string(parts: &[Sound]) -> Sound {
        let mut all = Sound { l: vec![], r: vec![], rate: RATE };
        for p in parts {
            let n = p.l.len();
            let fade = |i: usize| (i.min(n - 1 - i) as f32 / (0.004 * RATE)).min(1.0);
            all.l.extend(p.l.iter().enumerate().map(|(i, x)| x * fade(i)));
            all.r.extend(p.r.iter().enumerate().map(|(i, x)| x * fade(i)));
        }
        all
    }

    /// How many dB quieter a part has become.
    fn less(x: &Sound, y: &Sound, late: usize, from: f32, to: f32) -> f32 {
        let d = late as f32 / RATE;
        to_db(x.cut(from, to).rms()) - to_db(y.cut(from + d, to + d).rms())
    }

    #[test]
    fn passes_the_common_checks() {
        check(&ess::SPEC);
    }

    #[test]
    fn hold_keeps_the_cut_for_its_time() {
        // An s until 0.5 s, then the same very quietly, which is no s for the threshold.
        let x = string(&[vowel(-20.0, 0.3), hiss(5000.0, 9000.0, -20.0, 0.2), hiss(5000.0, 9000.0, -60.0, 0.5)]);
        for hold in [0.0f32, 0.15] {
            let mut r = rig(&ess::SPEC, 0).with(P::MODE, 0.0).with(P::RANGE, 9.0).with(P::RELEASE, 0.01).with(P::HOLD, hold);
            let late = r.run.latency();
            let y = r.play(&[], 1.0, Some(&x));
            let (soon, then) = (less(&x, &y, late, 0.56, 0.62), less(&x, &y, late, 0.80, 0.95));
            println!("hold {hold}: 60 to 120 ms after the s {soon:.2} dB less, 300 ms after it {then:.2} dB");
            assert!((soon - if hold > 0.0 { 9.0 } else { 0.0 }).abs() < 0.6 && then < 0.1);
        }
    }

    #[test]
    fn an_s_goes_down_by_the_range_and_the_vowels_stay() {
        // Vowel to 0.6 s, s to 0.8 s, and again.
        let x = string(&[
            vowel(-20.0, 0.6),
            hiss(5000.0, 9000.0, -22.0, 0.2),
            vowel(-20.0, 0.6),
            hiss(5000.0, 9000.0, -22.0, 0.2),
            vowel(-20.0, 0.5),
        ]);
        for way in 0..3 {
            for mode in 0..3 {
                let mut r = rig(&ess::SPEC, way).with(P::MODE, mode as f32).with(P::RANGE, 9.0);
                let late = r.run.latency();
                let y = r.play(&[], 2.1, Some(&x));
                let (s, v, start) = (less(&x, &y, late, 1.42, 1.58), less(&x, &y, late, 1.0, 1.38), less(&x, &y, late, 1.402, 1.41));
                println!("way {way}, mode {mode}: s {s:.2} dB, its first 8 ms {start:.2} dB, vowel {v:.2} dB less");
                assert!(v.abs() < 0.1, "way {way}, mode {mode}: the vowel lost {v:.2} dB");
                match mode {
                    2 => assert!((2.0..9.0).contains(&s), "way {way}: {s:.2} dB"),
                    _ => assert!((s - 9.0).abs() < 1.0, "way {way}, mode {mode}: {s:.2} dB"),
                }
                if way == 0 && mode < 2 {
                    assert!(start > 7.0, "the start of the s slips through: {start:.2} dB");
                }
            }
        }
    }

    #[test]
    fn a_bright_tone_is_no_s() {
        let tone = sine(RATE, 7000.0, db(-19.0), 0.4);
        let x = string(&[vowel(-20.0, 0.6), tone, vowel(-20.0, 0.4)]);
        let run = |sure: f32| {
            let mut r = rig(&ess::SPEC, 0).with(P::SURE, sure);
            let late = r.run.latency();
            let y = r.play(&[], 1.4, Some(&x));
            less(&x, &y, late, 0.7, 0.95)
        };
        let (kept, lost) = (run(1.0), run(0.0));
        println!("a tone at 7 kHz loses {kept:.2} dB, and {lost:.2} dB if it need not be noise");
        assert!(kept < 0.3 && lost > 6.0);
    }

    #[test]
    fn the_threshold_follows_the_voice() {
        // The same words 15 dB quieter.
        let words = |down: f32| {
            string(&[
                vowel(-20.0 - down, 1.5),
                hiss(5000.0, 9000.0, -24.0 - down, 0.2),
                vowel(-20.0 - down, 1.5),
                hiss(5000.0, 9000.0, -24.0 - down, 0.2),
                vowel(-20.0 - down, 0.3),
            ])
        };
        let run = |down: f32, follow: f32| {
            let x = words(down);
            let mut r = rig(&ess::SPEC, 0).with(P::FOLLOW, follow).with(P::THRESHOLD, -30.0).with(P::RANGE, 20.0);
            let late = r.run.latency();
            let y = r.play(&[], 3.7, Some(&x));
            less(&x, &y, late, 3.23, 3.38)
        };
        let (a, b, c) = (run(0.0, 1.0), run(15.0, 1.0), run(15.0, 0.0));
        println!("loud {a:.2} dB, quiet {b:.2} dB, quiet with a fixed threshold {c:.2} dB");
        assert!((a - b).abs() < 1.0 && a > 3.0 && c < 0.5);
    }

    #[test]
    fn only_the_highs_are_split_off() {
        // A low tone under the s stays as it is.
        let x = add(&hiss(5500.0, 9000.0, -16.0, 1.0), &sine(RATE, 700.0, 0.05, 1.0));
        for way in 0..3 {
            let mut r = rig(&ess::SPEC, way).with(P::RANGE, 12.0).with(P::FOLLOW, 0.0).with(P::VOICE, 5.0);
            let y = r.play(&[], 1.0, Some(&x));
            let d = to_db(y.cut(0.3, 0.9).tone(700.0)) - to_db(x.cut(0.3, 0.9).tone(700.0));
            let s = band(&padded(&x.cut(0.3, 0.9)), 7000.0) - band(&padded(&y.cut(0.3, 0.9)), 7000.0);
            println!("way {way}: 700 Hz changed by {d:.2} dB, 7 kHz by {:.2} dB", -s);
            assert!(d.abs() < if way == 2 { 0.4 } else { 0.1 } && (s - 12.0).abs() < 1.0);
        }
    }

    #[test]
    fn breaths_and_pops_go_and_words_stay() {
        let breath = hiss(900.0, 5000.0, -44.0, 0.4);
        let mut pop = sine(RATE, 45.0, 0.5, 0.12);
        pop.l.truncate((0.12 * RATE) as usize);
        pop.r.truncate((0.12 * RATE) as usize);
        let x = string(&[vowel(-20.0, 1.0), breath, vowel(-20.0, 0.6), pop, vowel(-20.0, 0.6)]);
        let mut r = rig(&ess::SPEC, 0).with(P::BREATH, 1.0).with(P::BREATH_RANGE, 12.0).with(P::POP, 1.0).with(P::POP_RANGE, 18.0);
        let late = r.run.latency();
        let y = r.play(&[], 2.7, Some(&x));
        let (b, p, v) = (less(&x, &y, late, 1.12, 1.35), less(&x, &y, late, 2.03, 2.1), less(&x, &y, late, 1.6, 1.95));
        println!("breath {b:.2} dB, pop {p:.2} dB, vowel {v:.2} dB less");
        assert!((b - 12.0).abs() < 1.5, "breath {b}");
        assert!(p > 8.0, "pop {p}");
        assert!(v.abs() < 0.2, "vowel {v}");
    }

    #[test]
    fn removed_part_and_result_add_up_to_the_input() {
        let x = string(&[vowel(-20.0, 0.5), hiss(5000.0, 9000.0, -20.0, 0.4), vowel(-18.0, 0.4)]);
        for way in 0..3 {
            for mode in 0..3 {
                for place in 0..3 {
                    let make = |listen: f32| {
                        let mut r = rig(&ess::SPEC, way)
                            .with(P::MODE, mode as f32)
                            .with(P::PLACE, place as f32)
                            .with(P::HARSH, 1.0)
                            .with(P::BREATH, 1.0)
                            .with(P::POP, 1.0)
                            .with(P::LISTEN, listen);
                        let late = r.run.latency();
                        (r.play(&[], 1.3, Some(&x)), late)
                    };
                    let ((y, late), (gone, _)) = (make(0.0), make(1.0));
                    assert_eq!(late, [512, 256, 0][way]);
                    let d = differs(&add(&y, &gone), &x, late);
                    assert!(d < -90.0, "way {way}, mode {mode}: {d:.1} dB are missing");
                }
            }
        }
    }
}

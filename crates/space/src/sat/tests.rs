//! What Satwright promises, measured.

use super::P::*;
use super::styles::{NAMES, OWN, STYLES};
use super::{BANDS, CURVES, P, POINTS, SPEC, of};
use wright_core::harness::{Rig, Sound, check, music, noise, sine};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

fn style(name: &str) -> f32 {
    NAMES.iter().position(|n| *n == name).unwrap() as f32
}

fn late() -> usize {
    let rig = Rig::new(&SPEC, RATE);
    (SPEC.engine)(RATE, &rig.shared).latency()
}

fn bare() -> Rig {
    Rig::new(&SPEC, RATE).with(ON1, 0.0)
}

fn with_all(mut rig: Rig, p: P, value: f32) -> Rig {
    for k in 0..BANDS {
        rig = rig.with(of(p, k), value);
    }
    rig
}

#[test]
fn a_cold_furnace_only_waits() {
    let late = late();
    println!("latency {late} samples");
    let sound = noise(RATE, 0.3, 0.5);
    for clock in 0..5 {
        let out = bare().with(QUALITY_, clock as f32).play(&[], 0.6, Some(&sound));
        for i in 1000..20_000 {
            assert!((out.l[i] - sound.l[i - late]).abs() < 1e-4, "clock {clock}, {i}");
        }
    }
}

#[test]
fn bands_add_up_to_what_came_in() {
    for count in 2..=6 {
        for freq in [50.0, 110.0, 350.0, 900.0, 3500.0, 12_000.0] {
            let rig = with_all(bare(), ON1, 0.0).with(COUNT, count as f32);
            let mut rig = rig;
            let out = rig.play(&[], 1.0, Some(&sine(RATE, freq, 0.3, 1.0))).cut(0.5, 1.0);
            let miss = out.tone(freq) - to_db(0.3);
            assert!(miss.abs() < 0.1, "{count} bands, {freq} Hz: {miss} dB");
        }
    }
}

#[test]
fn every_clock_is_equally_late() {
    // A small tone keeps its phase against the straight way.
    let late = late();
    for clock in 0..5 {
        let mut rig =
            Rig::new(&SPEC, RATE).with(STYLE1, style("Hard corner")).with(DRIVE1, 0.0).with(MATCH, 0.0).with(QUALITY_, clock as f32);
        let sound = sine(RATE, 1000.0, 0.05, 0.6);
        let out = rig.play(&[], 0.6, Some(&sound));
        let miss = (12_000..24_000).map(|i| (out.l[i] - sound.l[i - late]).abs()).fold(0f32, f32::max);
        // Half a sample at 1 kHz would be 0.0033.
        assert!(miss < 0.0036, "clock {clock}: {miss}");
    }
}

/// Everything that is not a multiple of the tone, against the tone, in dB.
fn dirt(out: &Sound, freq: f32) -> f32 {
    let x = out.mono();
    let n = x.len();
    let s = wright_dsp::spectrum::amplitude_spectrum(&x);
    let bin = RATE as f64 / n as f64;
    let (mut own, mut other) = (0f64, 0f64);
    for (k, a) in s.iter().enumerate() {
        let f = k as f64 * bin;
        if !(30.0..20_000.0).contains(&f) {
            continue;
        }
        let near = (f / freq as f64).round() * freq as f64;
        if (f - near).abs() < 8.0 * bin && near > 1.0 { own += a * a } else { other += a * a }
    }
    (10.0 * (other / own).log10()) as f32
}

#[test]
fn little_folds_back() {
    // A tone that climbs in steps, through styles with soft and hard corners.
    let worst = |clock: f32, name: &str, drive: f32| {
        [1234.5f32, 2513.0, 4321.0, 6077.0]
            .into_iter()
            .map(|f| {
                let mut rig = Rig::new(&SPEC, RATE).with(STYLE1, style(name)).with(DRIVE1, drive).with(QUALITY_, clock);
                dirt(&rig.play(&[], 1.4, Some(&sine(RATE, f, 0.5, 1.4))).cut(0.7, 1.4), f)
            })
            .fold(-200f32, f32::max)
    };
    for (name, drive) in [("Warm tube", 12.0), ("Hard corner", 12.0), ("Distortion", 12.0), ("Straight fold", 12.0)] {
        let all: Vec<f32> = (0..5).map(|c| worst(c as f32, name, drive)).collect();
        println!("{name}: folded back at 1x to 16x: {}", all.iter().map(|x| format!("{x:.0} ")).collect::<String>());
        assert!(all[2] < all[0] - 12.0, "{name}: 4x is no better than 1x: {all:?}");
        assert!(all[4] < -48.0, "{name}: {} dB at 16x", all[4]);
    }
}

#[test]
fn it_keeps_the_loudness() {
    let input = music(RATE, 4.0);
    let before = to_db(input.cut(1.5, 4.0).rms());
    for (k, s) in STYLES.iter().enumerate() {
        for drive in [0.0, 24.0] {
            let out = Rig::new(&SPEC, RATE).with(STYLE1, k as f32).with(DRIVE1, drive).play(&[], 4.0, Some(&input)).cut(1.5, 4.0);
            let miss = to_db(out.rms()) - before;
            assert!(miss.abs() < 2.0, "{} at {drive} dB: {miss} dB louder", s.name);
        }
    }
}

#[test]
fn the_styles_differ() {
    let face = |k: usize| {
        let mut all = Vec::new();
        for (freq, level) in [(220.0f32, 0.12f32), (220.0, 0.5), (1500.0, 0.3)] {
            let out = Rig::new(&SPEC, RATE)
                .with(STYLE1, k as f32)
                .with(DRIVE1, 9.0)
                .play(&[], 1.6, Some(&sine(RATE, freq, level, 1.6)))
                .cut(0.8, 1.6);
            let base = out.tone(freq);
            all.extend((2..9).filter(|h| *h as f32 * freq < 14_000.0).map(|h| (out.tone(freq * h as f32) - base).clamp(-55.0, 12.0)));
        }
        all
    };
    let all: Vec<Vec<f32>> = (0..STYLES.len()).map(face).collect();
    let mut pairs = Vec::new();
    for a in 0..all.len() {
        println!("{:<16} {}", STYLES[a].name, all[a].iter().map(|x| format!("{x:4.0}")).collect::<String>());
        for b in 0..a {
            let far = (all[a].iter().zip(&all[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / all[a].len() as f32).sqrt();
            pairs.push((far, STYLES[a].name, STYLES[b].name));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("nearest: {:.1?}", &pairs[..5]);
    assert!(pairs[0].0 > 2.0);
}

#[test]
fn dynamics_press_together_or_apart() {
    let range = |amount: f32| {
        let level = |x: f32| {
            // The match would undo it for a lasting tone.
            let out = Rig::new(&SPEC, RATE)
                .with(STYLE1, style("Hard corner"))
                .with(DRIVE1, 0.0)
                .with(MATCH, 0.0)
                .with(DYN1, amount)
                .with(DRIVE1, 0.0)
                .play(&[], 1.5, Some(&sine(RATE, 500.0, x, 1.5)));
            to_db(out.cut(1.0, 1.5).rms())
        };
        level(0.05) - level(0.0125)
    };
    let (none, press, apart) = (range(0.0), range(0.8), range(-0.5));
    println!("12 dB become {none:.1}, {press:.1} and {apart:.1} dB");
    assert!((none - 12.0).abs() < 0.3 && press < 6.0 && apart > 18.0);
}

#[test]
fn feedback_howls_at_its_pitch_and_ends_with_the_sound() {
    let mut rig = Rig::new(&SPEC, RATE).with(STYLE1, style("Hard corner")).with(DRIVE1, 0.0).with(BACK1, 1.0).with(PITCH1, 400.0);
    let out = rig.play(&[], 2.0, Some(&noise(RATE, 0.1, 2.0))).cut(1.0, 2.0);
    println!("400 Hz {:.1} dB, 600 Hz {:.1} dB", out.tone(400.0), out.tone(600.0));
    assert!(out.tone(400.0) > out.tone(600.0) + 10.0);
    assert!(out.peak() < 1.6);
    rig.play(&[], 1.5, None);
    assert!(rig.play(&[], 0.5, None).peak() < 0.003, "it howls on in silence");
}

#[test]
fn middle_and_sides_are_kept_apart() {
    let mono = sine(RATE, 300.0, 0.4, 1.0);
    let side = Sound { l: mono.l.clone(), r: mono.l.iter().map(|x| -x).collect(), rate: RATE };
    for (place, bent, clean) in [(1.0, &mono, &side), (2.0, &side, &mono)] {
        let third = |s: &Sound| {
            let out = Rig::new(&SPEC, RATE)
                .with(STYLE1, style("Hard corner"))
                .with(DRIVE1, 20.0)
                .with(SIDE1, place)
                .play(&[], 1.0, Some(s))
                .cut(0.5, 1.0);
            let left = Sound { l: out.l.clone(), r: out.l.clone(), rate: RATE };
            left.tone(900.0) - left.tone(300.0)
        };
        assert!(third(bent) > -14.0 && third(clean) < -80.0, "place {place}: {} and {}", third(bent), third(clean));
    }
}

#[test]
fn a_drawn_curve_is_what_one_hears() {
    // y = 4x³ - 3x turns a full sine into its third partial.
    let mut rig = Rig::new(&SPEC, RATE).with(STYLE1, OWN as f32).with(DRIVE1, 0.0).with(MATCH, 0.0);
    let mut table = super::first_curves();
    for i in 0..POINTS {
        let x = i as f32 / (POINTS - 1) as f32 * 2.0 - 1.0;
        table[i] = 4.0 * x * x * x - 3.0 * x;
    }
    rig.shared.set_array(CURVES, table);
    let push = wright_dsp::db(STYLES[OWN].push);
    let out = rig.play(&[], 1.0, Some(&sine(RATE, 200.0, 1.0 / push, 1.0))).cut(0.5, 1.0);
    assert!(out.tone(600.0) > out.tone(200.0) + 25.0, "third {} dB, first {} dB", out.tone(600.0), out.tone(200.0));
}

#[test]
fn satwright_passes_the_common_checks() {
    check(&SPEC);
}

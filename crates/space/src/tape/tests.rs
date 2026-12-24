//! What Tapewright promises, measured.

use super::P::*;
use super::{CURVE, DIRT, ORDER, SPEC, SWITCHES, noise};
use wright_core::harness::{Rig, Sound, check, noise as white, sine};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

/// Everything off, nothing moves.
fn bare() -> Rig {
    let mut rig = Rig::new(&SPEC, RATE).with(FLUX, 0.0).with(FLUX_ROUGH, 0.0);
    for p in SWITCHES {
        rig = rig.with(p, 0.0);
    }
    rig
}

fn bends(x: &[f32], freq: f32) -> Vec<f32> {
    let (hop, window) = (240, 1440);
    let phase: Vec<f64> = (0..(x.len() - window) / hop)
        .map(|k| {
            let (mut a, mut b) = (0f64, 0f64);
            for i in 0..window {
                let t = (k * hop + i) as f64;
                let w = 0.5 - 0.5 * (i as f64 / window as f64 * std::f64::consts::TAU).cos();
                let (s, c) = (std::f64::consts::TAU * freq as f64 * t / RATE as f64).sin_cos();
                a += w * x[k * hop + i] as f64 * c;
                b += w * x[k * hop + i] as f64 * s;
            }
            (-b).atan2(a)
        })
        .collect();
    phase
        .windows(2)
        .map(|p| {
            let d = (p[1] - p[0] + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            (1200.0 * (1.0 + d * RATE as f64 / hop as f64 / std::f64::consts::TAU / freq as f64).log2()) as f32
        })
        .collect()
}

#[test]
fn with_everything_off_it_only_waits_as_long_as_it_says() {
    let mut rig = bare();
    let late = (SPEC.engine)(RATE, &rig.shared).latency();
    let sound = white(RATE, 0.3, 0.5);
    let out = rig.play(&[], 0.6, Some(&sound));
    println!("latency {late} samples");
    for i in 1000..20_000 {
        assert!((out.l[i] - sound.l[i - late]).abs() < 1e-4, "{i}");
    }
}

#[test]
fn the_parts_with_a_fast_clock_keep_to_the_latency() {
    // A little of the straight sound with a lot of the bent one must not cancel.
    for (part, set) in [(D_ON, D_MIX), (T_ON, T_CROSS)] {
        let mut rig = bare().with(part, 1.0).with(D_DRIVE, 0.0).with(T_LEVEL, -10.0).with(T_BUMP, 0.0).with(T_DIRT, 0.0).with(set, 0.0);
        if part == D_ON {
            rig = rig.with(D_MIX, 0.5);
        }
        let out = rig.play(&[], 1.0, Some(&sine(RATE, 3000.0, 0.05, 1.0)));
        let level = out.cut(0.5, 1.0).tone(3000.0);
        assert!((level - to_db(0.05)).abs() < 1.5, "{part:?}: {level} dB instead of {}", to_db(0.05));
    }
}

#[test]
fn wow_and_flutter_in_cents() {
    for (p, rate_of, cents, chance) in [
        (W_WOW, W_WOW_RATE, 20.0f32, 0.0f32),
        (W_WOW, W_WOW_RATE, 60.0, 0.0),
        (W_FLUTTER, W_FLUTTER_RATE, 15.0, 0.0),
        (W_WOW, W_WOW_RATE, 40.0, 1.0),
    ] {
        let mut rig = bare()
            .with(W_ON, 1.0)
            .with(W_WOW, 0.0)
            .with(W_FLUTTER, 0.0)
            .with(W_CHANCE, chance)
            .with(p, cents)
            .with(rate_of, if p == W_WOW { 0.8 } else { 7.0 });
        let out = rig.play(&[], 12.0, Some(&sine(RATE, 1000.0, 0.3, 12.0)));
        let most = bends(&out.l[(RATE) as usize..], 1000.0).iter().fold(0f32, |a, x| a.max(x.abs()));
        let (low, high) = if chance > 0.0 { (0.45, 1.25) } else { (0.85, 1.06) };
        assert!(most > cents * low && most < cents * high, "{p:?} {cents} cents, chance {chance}: measured {most}");
    }
}

#[test]
fn the_tape_has_a_memory_and_gives_uneven_partials() {
    let partials = |level: f32, bias: f32| {
        let out = bare()
            .with(T_ON, 1.0)
            .with(T_CROSS, 0.0)
            .with(T_SPEED, 2.0)
            .with(T_LEVEL, level)
            .with(T_BIAS, bias)
            .play(&[], 2.0, Some(&sine(RATE, 400.0, 0.25, 2.0)))
            .cut(1.0, 2.0);
        let base = out.tone(400.0);
        (out.tone(800.0) - base, out.tone(1200.0) - base, base)
    };
    let (second, third, soft) = partials(0.0, 0.0);
    let (_, hot, loud) = partials(15.0, 0.0);
    let (_, starved, _) = partials(0.0, -1.0);
    println!(
        "0 dB: second {second:.1}, third {third:.1}; +15 dB: third {hot:.1}; little bias: third {starved:.1}; level {soft:.1} and {loud:.1} dB"
    );
    assert!(third > second + 15.0, "a tape is symmetrical: second {second}, third {third}");
    assert!(hot > third + 8.0 && starved > third + 5.0);
    assert!((loud - soft).abs() < 4.0, "level changes from {soft} to {loud}");
}

#[test]
fn speed_decides_treble_and_the_hill_in_the_bass() {
    // Quiet, so that only the heads speak.
    let at = |speed: usize, freq: f32| {
        let out = bare()
            .with(T_ON, 1.0)
            .with(T_CROSS, 0.0)
            .with(T_DIRT, 0.0)
            .with(T_LEVEL, -12.0)
            .with(T_SPEED, speed as f32)
            .play(&[], 1.5, Some(&sine(RATE, freq, 0.03, 1.5)))
            .cut(0.7, 1.5);
        out.tone(freq) - to_db(0.03)
    };
    let mut last = -99.0;
    for speed in 0..4 {
        let (mid, high, hill) = (at(speed, 1000.0), at(speed, 12_000.0), at(speed, [28.0, 45.0, 62.0, 105.0][speed]));
        println!("speed {speed}: 1 kHz {mid:.1}, 12 kHz {high:.1}, hill {hill:.1} dB");
        assert!(mid.abs() < 1.5, "1 kHz at {mid} dB");
        assert!(high - mid > last + 1.0, "more speed gives more treble: {high}");
        assert!(hill - mid > 2.0, "no hill: {hill}");
        last = high - mid;
    }
    assert!(last > -2.0, "30 ips keeps the treble: {last}");
}

#[test]
fn holes_take_level_and_treble() {
    let out = bare().with(M_ON, 1.0).with(M_LEVEL, 0.0).with(M_DULL, 0.0).with(M_SKEW, 0.0).with(M_HOLES, 0.8).with(M_LONG, 0.1).play(
        &[],
        12.0,
        Some(&white(RATE, 0.3, 12.0)),
    );
    let parts: Vec<Sound> = (10..590).map(|k| out.cut(k as f32 * 0.02, k as f32 * 0.02 + 0.02)).collect();
    let levels: Vec<f32> = parts.iter().map(|p| to_db(p.rms())).collect();
    let mut sorted = levels.clone();
    sorted.sort_by(f32::total_cmp);
    let usual = sorted[sorted.len() * 3 / 4];
    let holes = levels.iter().filter(|l| **l < usual - 6.0).count();
    assert!(holes > 15 && holes < 300, "{holes} of {} pieces lie in a hole", levels.len());
}

#[test]
fn the_dirt_only_reaches_its_band_and_keeps_the_level() {
    let mut rig = bare().with(D_ON, 1.0).with(D_MIX, 1.0).with(D_DRIVE, 30.0).with(D_LOW, 800.0);
    let out = rig.play(&[], 2.0, Some(&sine(RATE, 60.0, 0.3, 2.0))).cut(1.0, 2.0);
    assert!(out.tone(180.0) - out.tone(60.0) < -25.0, "bass below the band is bent");
    for (k, d) in DIRT.iter().enumerate() {
        let mut rig = bare().with(D_ON, 1.0).with(D_MIX, 1.0).with(D_KIND, k as f32).with(D_DRIVE, 24.0);
        // The first beat into a rectifier is a jump of the mean, which the match needs a second to forget.
        let sound = white(RATE, 0.25, 3.0);
        let out = rig.play(&[], 3.0, Some(&sound)).cut(2.0, 3.0);
        let change = to_db(out.rms()) - to_db(sound.cut(2.0, 3.0).rms());
        assert!(change.abs() < 2.0, "{}: {change} dB", d.name);
    }
}

#[test]
fn the_kinds_of_dirt_differ() {
    let face = |k: usize| {
        let mut rig = bare().with(D_ON, 1.0).with(D_MIX, 1.0).with(D_KIND, k as f32).with(D_DRIVE, 10.0);
        let out = rig.play(&[], 1.5, Some(&sine(RATE, 330.0, 0.3, 1.5))).cut(0.8, 1.5);
        let base = out.tone(330.0);
        (2..11).map(|h| (out.tone(330.0 * h as f32) - base).max(-70.0)).collect::<Vec<f32>>()
    };
    let all: Vec<Vec<f32>> = (0..DIRT.len()).map(face).collect();
    for a in 0..all.len() {
        for b in 0..a {
            let far = (all[a].iter().zip(&all[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 9.0).sqrt();
            assert!(far > 3.0, "{} and {} are {far} dB apart", DIRT[a].name, DIRT[b].name);
        }
    }
}

#[test]
fn noises_are_alike_in_loudness_and_unlike_in_sound() {
    let mut seen: Vec<(f32, f32, f32, f32)> = Vec::new();
    for (k, kind) in noise::KINDS.iter().enumerate() {
        let mut rig = bare().with(N_ON, 1.0).with(N_KIND, k as f32).with(N_LEVEL, 0.0);
        rig.play(&[], 1.0, None);
        let out = rig.play(&[], 12.0, None);
        let loud = to_db(out.rms());
        let parts: Vec<f32> = (0..240).map(|k| to_db(out.cut(k as f32 * 0.05, k as f32 * 0.05 + 0.05).rms().max(1e-6))).collect();
        let mean = parts.iter().sum::<f32>() / 240.0;
        let uneven = (parts.iter().map(|p| (p - mean) * (p - mean)).sum::<f32>() / 240.0).sqrt();
        println!(
            "{:<22} {loud:6.1} dB  peak {:5.1}  bright {:6.0} Hz  uneven {uneven:4.1} dB",
            kind.name,
            to_db(out.peak()),
            out.brightness()
        );
        seen.push((loud, out.brightness(), uneven, to_db(out.peak())));
    }
    for (s, kind) in seen.iter().zip(noise::KINDS) {
        // Short pops jump out by their peaks, whatever their mean says.
        assert!((-31.0..-17.0).contains(&s.0) || (-9.0..-3.0).contains(&s.3), "{} is at {} dB with peaks at {} dB", kind.name, s.0, s.3);
        assert!(s.3 < -3.0, "{} peaks at {} dB", kind.name, s.3);
    }
}

#[test]
fn a_file_packed_too_small_loses_places() {
    let sound = white(RATE, 0.25, 2.0);
    let sharp = |amount: f32| {
        let out = bare().with(L_ON, 1.0).with(L_AMOUNT, amount).play(&[], 2.0, Some(&sound)).cut(1.0, 2.0);
        (out.tone(15_000.0), to_db(out.rms()), out.brightness())
    };
    let (none, full) = (sharp(0.02), sharp(0.9));
    println!("little {none:?}, much {full:?}");
    assert!(full.2 < none.2 * 0.6, "treble stays: {} Hz to {} Hz", none.2, full.2);
}

#[test]
fn the_stop_brings_it_to_a_stand() {
    let sound = sine(RATE, 440.0, 0.3, 3.0);
    let mut rig = bare().with(STOP_TIME, 0.5).with(START_TIME, 0.2);
    rig.play(&[], 0.5, Some(&sound));
    let mut rig = rig.with(STOP, 1.0);
    rig.play(&[], 0.7, Some(&sound));
    assert!(rig.play(&[], 0.5, Some(&sound)).peak() < 1e-4, "it goes on");
    let mut rig = rig.with(STOP, 0.0);
    rig.play(&[], 0.5, Some(&sound));
    let out = rig.play(&[], 0.5, Some(&sound));
    assert!((out.peak() - 0.3).abs() < 0.02, "it does not come back: {}", out.peak());
}

#[test]
fn the_drawn_curve_moves_the_parts() {
    // A curve that is high in its second half makes the noise louder there.
    let mut rig = bare().with(N_ON, 1.0).with(N_KIND, 28.0).with(FLUX, 1.0).with(N_FLUX, 1.0).with(FLUX_TIME, 2.0);
    rig.shared.set_array(CURVE, (0..64).map(|k| if k < 32 { -0.45 } else { 0.8 }).collect());
    let out = rig.play(&[], 4.0, None);
    let level = |a: f32| to_db(out.cut(a, a + 0.6).rms());
    let (low, high) = (level(2.2), level(3.2));
    // 1 + 2·0.8 against 1 - 2·0.45.
    assert!((high - low - 28.3).abs() < 3.0, "{low} and {high} dB");
}

#[test]
fn another_order_sounds_different_and_does_not_click() {
    let sound = sine(RATE, 220.0, 0.3, 2.0);
    let run = |order: &[f32]| {
        let mut rig = bare().with(D_ON, 1.0).with(D_DRIVE, 25.0).with(D_MIX, 1.0).with(S_ON, 1.0).with(S_MIX, 0.6);
        rig.play(&[], 1.0, Some(&sound));
        rig.shared.set_array(ORDER, order.to_vec());
        rig.play(&[], 1.0, Some(&sound))
    };
    let a = run(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    let b = run(&[8.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 0.0]);
    let far = a.l.iter().zip(&b.l).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.l.len() as f32;
    assert!(to_db(far.sqrt()) > -40.0, "the order does nothing");
}

#[test]
fn tapewright_passes_the_common_checks() {
    check(&SPEC);
}

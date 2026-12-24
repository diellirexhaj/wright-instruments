//! What Hallwright promises, measured.

use super::P::*;
use super::kinds::{How, KINDS};
use super::{SPEC, places};
use wright_core::harness::{Rig, Sound, check};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

/// Only the wet part, no movement, nothing in the way.
fn bare(kind: usize) -> Rig {
    Rig::new(&SPEC, RATE).with(ALGO, kind as f32).with(MIX, 1.0).with(MOTION, 0.0).with(B1_KIND, 0.0).with(PRE, 0.0)
}

fn click(seconds: f32) -> Sound {
    let mut l = vec![0f32; (seconds * RATE) as usize];
    l[0] = 1.0;
    Sound { r: l.clone(), l, rate: RATE }
}

fn answer(rig: &mut Rig, seconds: f32) -> Sound {
    // The helper hands calculated spaces over while silence runs.
    rig.play(&[], 0.2, None);
    rig.play(&[], seconds, Some(&click(seconds)))
}

fn index(name: &str) -> usize {
    KINDS.iter().position(|k| k.name == name).unwrap()
}

/// Echo density after Abel and Huang: share of samples outside one standard deviation, 1 for
/// noise. Returns the time in ms at which it gets there.
fn dense_after(x: &[f32]) -> Option<f32> {
    let half = (0.010 * RATE) as usize;
    let first = x.iter().position(|v| v.abs() > 1e-5)?;
    (first + half..x.len() - half).step_by(48).find_map(|at| {
        let part = &x[at - half..at + half];
        let s = (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt();
        let share = part.iter().filter(|v| v.abs() > s).count() as f32 / part.len() as f32 / 0.317_31;
        (share > 0.93).then(|| (at - first) as f32 * 1000.0 / RATE)
    })
}

/// How far the strongest tone of the tail stands out of its third of an octave, in dB, seen
/// through a window that fits the decay. Noise gives 9 to 11.
fn ringing(x: &[f32], decay: f32) -> (f32, f32) {
    let n = 1usize << ((0.8 * decay * RATE) as usize).ilog2();
    let at = ((0.12 * decay).max(0.03) * RATE) as usize;
    // Noise as a measure for this length.
    let mut part: Vec<f64> = x[at..at + n].iter().map(|v| *v as f64).collect();
    // The fall is taken out, so that a window sees the whole stretch.
    let per = 6.9078 / (decay as f64 * RATE as f64);
    for (i, v) in part.iter_mut().enumerate() {
        let w = 0.5 - 0.5 * (i as f64 / n as f64 * std::f64::consts::TAU).cos();
        *v *= (per * i as f64).exp() * w;
    }
    let s = wright_dsp::spectrum::amplitude_spectrum(&part);
    let mut worst = (0f32, 0f32);
    let mut f = 200.0f32;
    while f < 6000.0 {
        let (a, b) = ((f * n as f32 / RATE) as usize, (f * 1.26 * n as f32 / RATE) as usize);
        let mean = s[a..b].iter().map(|v| v * v).sum::<f64>() / (b - a) as f64;
        let top = s[a..b].iter().fold(0f64, |m, v| m.max(v * v));
        let over = 10.0 * (top / mean.max(1e-30)).log10() as f32;
        if over > worst.0 {
            worst = (over, f);
        }
        f *= 1.26;
    }
    worst
}

/// How long each kind usually rings.
fn usual(name: &str) -> f32 {
    match name {
        "Small room" => 0.45,
        "Wooden room" | "Drum room" | "Ambience" => 0.8,
        "Tiled chamber" => 1.2,
        "Echo chamber" | "Gold foil" => 1.6,
        "Church" => 3.5,
        "Cathedral" | "Bloom" | "Shimmer" | "Arena" => 6.0,
        _ => 2.2,
    }
}

/// A table of all algorithms, to look at while working on them: `cargo test … -- --ignored`.
#[test]
#[ignore]
fn table() {
    let s = answer(&mut bare(index("Endless")), 8.0);
    println!(
        "Endless: {}",
        (0..16).map(|k| format!("{:.0} ", to_db(s.cut(k as f32 * 0.5, (k + 1) as f32 * 0.5).rms()))).collect::<String>()
    );
    let noise = wright_core::harness::noise(RATE, 0.5, 8.0);
    println!("noise itself: {:.1} {:.1}", ringing(&noise.l, 0.45).0, ringing(&noise.l, 4.0).0);
    for (k, kind) in KINDS.iter().enumerate() {
        if kind.how == How::Own {
            continue;
        }
        let s = answer(&mut bare(k), 4.0);
        let times = places::decay_of(&s.l, RATE);
        let noise = wright_core::harness::noise(RATE, 0.2, 5.0);
        let loud = bare(k).play(&[], 5.0, Some(&noise)).cut(3.0, 5.0).rms();
        let t = usual(kind.name);
        let ring = ringing(&answer(&mut bare(k).with(DECAY, t).with(MOTION, 0.35), 1.2 * t).l, t);
        let still = ringing(&answer(&mut bare(k).with(DECAY, t), 1.2 * t).l, t);
        println!(
            "{:<17} {:>5.1} dB  dense {:>4.0} ms  ring {:>4.1} at {:>4.0}, still {:>4.1}  t60 {}",
            kind.name,
            to_db(loud / 0.2 / 0.577),
            dense_after(&s.l).unwrap_or(9999.0),
            ring.0,
            ring.1,
            still.0,
            times.iter().zip(kind.tilt).map(|(x, w)| format!("{x:.2}/{:.2} ", 2.2 * w)).collect::<String>()
        );
    }
}

/// The nine bands of the measured decay, for a tank set to `seconds`.
fn decay(kind: usize, seconds: f32, set: &[(super::P, f32)]) -> [f32; 9] {
    let mut rig = bare(kind).with(DECAY, seconds).with(EARLY, 0.0);
    for (p, x) in set {
        rig = rig.with(*p, *x);
    }
    places::decay_of(&answer(&mut rig, (seconds * 1.6).max(1.0)).l, RATE)
}

#[test]
fn it_decays_as_long_as_the_knob_says() {
    for (name, seconds) in
        [("Small room", 0.5), ("Echo chamber", 1.5), ("Concert hall", 2.2), ("Steel plate", 2.0), ("Bright hall", 5.0), ("Cathedral", 8.0)]
    {
        let k = index(name);
        let t = decay(k, seconds, &[]);
        // From 125 Hz to 8 kHz.
        for b in 1..8 {
            let wanted = seconds * KINDS[k].tilt[b];
            assert!((t[b] / wanted - 1.0).abs() < 0.15, "{name}, band {b}: {} instead of {wanted}", t[b]);
        }
    }
}

#[test]
fn the_drawn_curve_bends_the_decay() {
    let k = index("Echo chamber");
    let plain = decay(k, 2.0, &[]);
    let bent = decay(k, 2.0, &[(D1_TIME, 2.0), (D2_TIME, 2.0), (D6_TIME, 0.4)]);
    // Twice as long in the bass, untouched in the middle, short at the top.
    assert!((bent[1] / plain[1] - 2.0).abs() < 0.35, "bass {} to {}", plain[1], bent[1]);
    assert!((bent[4] / plain[4] - 1.0).abs() < 0.12, "middle {} to {}", plain[4], bent[4]);
    assert!(bent[8] / plain[8] < 0.65, "treble {} to {}", plain[8], bent[8]);
}

#[test]
fn halls_get_dense_and_do_not_ring() {
    for (name, ms) in [
        ("Echo chamber", 60.0),
        ("Steel plate", 40.0),
        ("Gold foil", 40.0),
        ("Concert hall", 160.0),
        ("Bright hall", 130.0),
        ("Bloom", 700.0),
        ("Drum room", 60.0),
    ] {
        let t = usual(name);
        let s = answer(&mut bare(index(name)).with(EARLY, 0.0).with(DECAY, t).with(MOTION, 0.35), 1.2 * t);
        let dense = dense_after(&s.l).unwrap_or(f32::MAX);
        assert!(dense < ms, "{name} is dense after {dense} ms");
        let (over, at) = ringing(&s.l, t);
        assert!(over < 13.5, "{name} rings at {at} Hz, {over} dB over its surroundings");
    }
}

#[test]
fn no_latency_and_a_pre_delay_exact_to_the_sample() {
    let first = |s: &Sound| s.l.iter().position(|x| x.abs() > 1e-6).unwrap_or(0);
    let plate = index("Echo chamber");
    let start = first(&answer(&mut bare(plate).with(EARLY, 0.0), 0.5));
    for ms in [10.0, 100.0, 333.0] {
        let at = first(&answer(&mut bare(plate).with(EARLY, 0.0).with(PRE, ms / 1000.0), 1.0));
        assert_eq!(at - start, (ms * RATE / 1000.0).round() as usize, "{ms} ms");
    }
    // The dry sound passes untouched and at once.
    let dry = Rig::new(&SPEC, RATE).with(MIX, 0.0).play(&[], 0.2, Some(&click(0.2)));
    assert_eq!(first(&dry), 0);
    assert!((dry.l[0] - 1.0).abs() < 1e-4);
    // An eighth at 120 beats is a quarter of a second.
    let at = first(&answer(&mut bare(plate).with(EARLY, 0.0).with(PRE_SYNC, 7.0), 1.0));
    assert_eq!(at - start, (0.25 * RATE) as usize);
}

#[test]
fn a_frozen_space_holds_its_level() {
    let noise = wright_core::harness::noise(RATE, 0.2, 2.0);
    for name in ["Concert hall", "Steel plate", "Springs", "Calculated space"] {
        let mut rig = bare(index(name)).with(DECAY, 1.0);
        rig.play(&[], 2.0, Some(&noise));
        rig = rig.with(FREEZE, 1.0);
        let s = rig.play(&[], 20.0, None);
        let (a, b) = (to_db(s.cut(1.0, 3.0).rms()), to_db(s.cut(17.0, 19.0).rms()));
        assert!(a > -50.0, "{name} is silent when frozen: {a}");
        assert!((a - b).abs() < 2.5, "{name}: {a} dB, 16 seconds later {b} dB");
        rig = rig.with(FREEZE, 0.0);
        let s = rig.play(&[], 6.0, None);
        assert!(to_db(s.cut(5.0, 6.0).rms()) < b - 25.0, "{name} does not let go");
    }
}

#[test]
fn gate_and_reverse_have_their_course() {
    let s = answer(&mut bare(index("Gate")).with(DECAY, 0.3), 1.0);
    let (a, b, c) = (s.cut(0.05, 0.12).rms(), s.cut(0.2, 0.27).rms(), s.cut(0.36, 0.5).rms());
    assert!(to_db(b / a) > -6.0, "falls too early: {}", to_db(b / a));
    assert!(to_db(c / b) < -40.0, "does not stop: {}", to_db(c / b));
    let s = answer(&mut bare(index("Reverse")).with(DECAY, 0.8), 1.5);
    let (a, b, c) = (s.cut(0.1, 0.2).rms(), s.cut(0.68, 0.78).rms(), s.cut(0.9, 1.1).rms());
    assert!(to_db(b / a) > 10.0, "does not rise: {}", to_db(b / a));
    assert!(to_db(c / b) < -30.0, "does not stop: {}", to_db(c / b));
    // The gate of the output works with every algorithm.
    let burst = {
        let mut n = wright_core::harness::noise(RATE, 0.4, 0.05);
        n.l.resize(RATE as usize, 0.0);
        n.r.resize(RATE as usize, 0.0);
        n
    };
    let s = bare(index("Concert hall")).with(GATE, 1.0).with(GATE_TIME, 0.3).with(GATE_FALL, 0.02).play(&[], 1.0, Some(&burst));
    assert!(to_db(s.cut(0.5, 0.7).rms() / s.cut(0.2, 0.3).rms()) < -40.0);
}

#[test]
fn pitched_voices_hit_their_interval() {
    let tone = wright_core::harness::sine(RATE, 440.0, 0.3, 4.0);
    for (voice, freq) in [(12.0, 880.0), (-12.0, 220.0), (7.0, 659.26)] {
        let s = bare(index("Shimmer"))
            .with(SHIMMER, 0.6)
            .with(VOICE1, voice)
            .with(CLIMB, 0.0)
            .with(DECAY, 2.0)
            .play(&[], 4.0, Some(&tone))
            .cut(2.0, 4.0);
        // Warble spreads the tone over a few hertz.
        let near = (-4..=4).map(|k| s.tone(freq + k as f32)).fold(-200.0, f32::max);
        let beside = s.tone(freq * 1.37);
        assert!(near > beside + 25.0, "{voice}: {near} against {beside}");
    }
}

#[test]
fn it_steps_back_while_music_plays() {
    let noise = wright_core::harness::noise(RATE, 0.3, 2.0);
    let level =
        |duck: f32| bare(index("Concert hall")).with(DUCK, duck).with(DUCK_AT, -40.0).play(&[], 2.0, Some(&noise)).cut(1.0, 2.0).rms();
    let taken = to_db(level(12.0) / level(0.0));
    assert!((taken + 12.0).abs() < 1.5, "{taken} dB instead of -12");
}

#[test]
fn an_own_response_is_heard_as_it_is() {
    let mut table = vec![RATE];
    let mut rng = wright_dsp::Rng::new(4);
    for i in 0..24_000 {
        let e = (-(i as f32) / 5000.0).exp();
        table.push(rng.both() * e);
        table.push(rng.both() * e);
    }
    let table = places::tidy(&table);
    let mut rig = bare(index("Own response")).with(CROSS, 0.0);
    rig.shared.set_array(places::OWN, table.clone());
    let s = answer(&mut rig, 1.0);
    // Compared with the file: the same up to one factor.
    let ir: Vec<f32> = table[1..].chunks(2).map(|x| x[0]).collect();
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| (x * y) as f64).sum::<f64>();
    let n = ir.len().min(s.l.len());
    let alike = dot(&ir[..n], &s.l[..n]) / (dot(&ir[..n], &ir[..n]) * dot(&s.l[..n], &s.l[..n])).sqrt();
    assert!(alike > 0.98, "alike {alike}");
}

#[test]
fn the_algorithms_differ() {
    // Loudness over time and tone of each answer; no two may be close in both.
    let all: Vec<(&str, Vec<f32>)> = KINDS
        .iter()
        .enumerate()
        .filter(|(_, k)| k.how != How::Own)
        .map(|(k, kind)| {
            let s = answer(&mut bare(k), 3.0);
            let whole = s.cut(0.0, 3.0).rms().max(1e-9);
            let mut f: Vec<f32> = [0.0, 0.01, 0.02, 0.04, 0.08, 0.15, 0.3, 0.6, 1.2]
                .windows(2)
                .map(|w| to_db(s.cut(w[0], w[1]).rms() / whole).max(-50.0))
                .collect();
            let t = places::decay_of(&s.l, RATE);
            f.extend([1usize, 3, 5, 7].map(|b| 12.0 * t[b].max(0.05).log2()));
            (kind.name, f)
        })
        .collect();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let far = a.1.iter().zip(&b.1).map(|(x, y)| (x - y).powi(2)).sum::<f32>().sqrt();
            assert!(far > 5.0, "{} and {} are alike: {far}", a.0, b.0);
        }
    }
}

#[test]
fn hallwright_passes_the_common_checks() {
    check(&SPEC);
}

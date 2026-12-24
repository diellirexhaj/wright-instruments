//! What Rotorwright promises, measured.

use super::P::*;
use super::cabinets::CABS;
use super::{AMPS, P, SPEC};
use wright_core::harness::{Rig, Sound, check, noise, sine};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

/// No amplifier to speak of, no room, only the straight way from the horn.
fn bare() -> Rig {
    Rig::new(&SPEC, RATE).with(AMP, 0.0).with(PUSH, 0.0).with(ROOM, 0.0).with(WALLS, 0.0).with(HAND, 0.0)
}

fn still() -> Rig {
    bare().with(ROTOR, 0.0)
}

/// Loudness in pieces of so many seconds.
fn course(x: &[f32], step: f32) -> Vec<f32> {
    let n = (step * RATE) as usize;
    x.chunks_exact(n).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt()).collect()
}

/// Swings in a second, from how alike the course is to itself later on.
fn swings(c: &[f32], step: f32, low: f32, high: f32) -> f32 {
    let mean = c.iter().sum::<f32>() / c.len() as f32;
    let c: Vec<f32> = c.iter().map(|x| x - mean).collect();
    let (mut best, mut at) = (f32::MIN, 0.0);
    let mut f = low;
    while f < high {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, x) in c.iter().enumerate() {
            let (s, q) = (std::f32::consts::TAU * f * i as f32 * step).sin_cos();
            a += x * q;
            b += x * s;
        }
        let p = a.hypot(b);
        if p > best {
            (best, at) = (p, f);
        }
        f *= 1.002;
    }
    at
}

fn bends(x: &[f32], freq: f32) -> Vec<f32> {
    // Short enough that a swing of 70 cents stays well inside what the window lets through.
    let (hop, window) = (60, 240);
    let phase: Vec<(f64, f64)> = (0..(x.len() - window) / hop)
        .map(|k| {
            let (mut a, mut b) = (0f64, 0f64);
            for i in 0..window {
                let t = (k * hop + i) as f64;
                let w = 0.5 - 0.5 * (i as f64 / window as f64 * std::f64::consts::TAU).cos();
                let (s, c) = (std::f64::consts::TAU * freq as f64 * t / RATE as f64).sin_cos();
                a += w * x[k * hop + i] as f64 * c;
                b += w * x[k * hop + i] as f64 * s;
            }
            ((-b).atan2(a), a.hypot(b))
        })
        .collect();
    phase
        .windows(2)
        .map(|p| {
            let d = (p[1].0 - p[0].0 + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            (1200.0 * (1.0 + d * RATE as f64 / hop as f64 / std::f64::consts::TAU / freq as f64).log2()) as f32
        })
        .collect()
}

#[test]
fn both_rotors_turn_as_fast_as_they_say() {
    for (speed, horn, drum) in [(0.0, 48.0f32, 40.0f32), (2.0, 400.0, 342.0)] {
        for (freq, rpm, name) in [(3000.0, horn, "horn"), (300.0, drum, "drum")] {
            let mut rig = bare().with(SPEED, speed);
            let out = rig.play(&[], 12.0, Some(&sine(RATE, freq, 0.2, 12.0)));
            let got = 60.0 * swings(&course(&out.l[RATE as usize..], 0.01), 0.01, rpm / 60.0 * 0.6, rpm / 60.0 * 1.6);
            assert!((got / rpm - 1.0).abs() < 0.02, "{name}: {got} instead of {rpm} rpm");
        }
    }
}

#[test]
fn turns_follow_the_beat() {
    // 120 to the minute: a turn a bar is 0.5 in a second, one per eighth triplet is 6.
    for (speed, goal) in [(0.0, 0.5f32), (2.0, 6.0)] {
        let mut rig = bare().with(SPEED, speed).with(BEAT, 1.0);
        let out = rig.play(&[], 16.0, Some(&sine(RATE, 3000.0, 0.2, 16.0)));
        let got = swings(&course(&out.l[RATE as usize..], 0.01), 0.01, goal * 0.7, goal * 1.5);
        assert!((got / goal - 1.0).abs() < 0.02, "{got} instead of {goal} turns a second");
    }
}

#[test]
fn they_need_their_time_to_speed_up() {
    let mut rig = bare().with(H_UP, 1.0).with(D_UP, 4.0).with(H_DOWN, 1.5).with(D_DOWN, 5.0);
    let quiet = sine(RATE, 500.0, 0.1, 0.05);
    rig.play(&[], 0.5, Some(&quiet));
    let time = |rig: &mut Rig, k: usize, to: f32, up: bool| {
        for step in 0..400 {
            rig.play(&[], 0.02, Some(&quiet));
            let now = rig.shared.probe[2 + k].get();
            if if up { now > to } else { now < to } {
                return step as f32 * 0.02;
            }
        }
        99.0
    };
    // Until nine tenths of the way are done.
    let mut rig = rig.with(SPEED, 2.0);
    let horn = time(&mut rig, 0, 48.0 + 0.9 * 352.0, true);
    let drum = horn + time(&mut rig, 1, 40.0 + 0.9 * 302.0, true);
    rig.play(&[], 6.0, Some(&quiet));
    let mut rig = rig.with(SPEED, 1.0);
    let stop = time(&mut rig, 0, 0.1 * 400.0, false);
    println!("horn up in {horn:.2} s, drum in {drum:.2} s, horn down in {stop:.2} s");
    assert!((0.6..1.3).contains(&horn) && (2.6..5.0).contains(&drum) && (0.9..2.0).contains(&stop));
}

#[test]
fn the_pitch_swings_as_physics_says() {
    // A mouth 17 cm from the axis at 400 turns a minute moves with 7.1 m/s: 36 cents at most.
    let peak = |doppler: f32| {
        let mut rig = bare()
            .with(SPEED, 2.0)
            .with(DOPPLER, doppler)
            .with(SWELL, 0.0)
            .with(BEAM, 0.0)
            .with(H1_A, 0.0)
            .with(H1_D, 2.0)
            .with(H2_A, 0.0)
            .with(H2_D, 2.0);
        let out = rig.play(&[], 3.0, Some(&sine(RATE, 3000.0, 0.2, 3.0)));
        bends(&out.l[RATE as usize..], 3000.0).iter().fold(0f32, |a, x| a.max(x.abs()))
    };
    let (none, one, two) = (peak(0.0), peak(1.0), peak(2.0));
    println!("pitch swing: {none:.1}, {one:.1} and {two:.1} cents");
    assert!(none < 1.5 && (one - 36.0).abs() < 4.0 && (two - 72.0).abs() < 8.0);
}

#[test]
fn left_and_right_hear_it_at_different_times() {
    let mut rig = bare().with(SPEED, 0.0).with(H1_A, -90.0).with(H2_A, 90.0).with(H_SLOW, 60.0);
    let out = rig.play(&[], 5.0, Some(&sine(RATE, 3000.0, 0.2, 5.0)));
    let (l, r) = (course(&out.l[RATE as usize..], 0.01), course(&out.r[RATE as usize..], 0.01));
    let at = |c: &[f32]| c[..100].iter().enumerate().fold((0, 0f32), |a, x| if *x.1 > a.1 { (x.0, *x.1) } else { a }).0 as f32 / 100.0;
    let apart = (at(&l) - at(&r)).rem_euclid(1.0);
    assert!((apart - 0.5).abs() < 0.05, "opposite microphones are {apart} turns apart");
    let deep = to_db(l.iter().fold(0f32, |a, x| a.max(*x)) / l.iter().fold(9f32, |a, x| a.min(*x)));
    println!("volume swings by {deep:.1} dB");
    assert!(deep > 6.0 && deep < 30.0);
}

#[test]
fn everything_off_is_only_the_wait() {
    let rig = still();
    let late = (SPEC.engine)(RATE, &rig.shared).latency();
    let sound = noise(RATE, 0.02, 1.0);
    let out = still().with(MIX, 0.0).play(&[], 1.0, Some(&sound));
    println!("latency {late} samples");
    for i in 2000..40_000 {
        assert!((out.l[i] - sound.l[i - late]).abs() < 1e-4, "{i}");
    }
    // The amplifier adds colour but comes at the same time.
    let tone = sine(RATE, 700.0, 0.05, 1.0);
    let out = still().play(&[], 1.0, Some(&tone));
    let (mut a, mut b) = (0f32, 0f32);
    for i in 24_000..46_000 {
        a += out.l[i] * tone.l[i - late];
        b += tone.l[i - late] * tone.l[i - late];
    }
    let level = to_db(out.cut(0.5, 0.95).rms() / tone.cut(0.5, 0.95).rms());
    assert!((to_db(a / b) - level).abs() < 0.2, "not in step: {} against {level} dB", to_db(a / b));
}

#[test]
fn the_scanner_bends_and_mixes() {
    let swing = |kind: f32| {
        let out = still().with(SCAN, kind).play(&[], 3.0, Some(&sine(RATE, 1000.0, 0.2, 3.0)));
        bends(&out.l[RATE as usize..], 1000.0).iter().fold(0f32, |a, x| a.max(x.abs()))
    };
    let all: Vec<f32> = [1.0, 3.0, 5.0].map(swing).to_vec();
    println!("V1, V2, V3: {all:.1?} cents");
    // Longest way times half a turn's speed: 1.05 ms · π · 6.9 Hz = 2.3 % = 39 cents.
    assert!((all[2] - 39.0).abs() < 5.0 && all[0] < all[1] && all[1] < all[2]);
}

#[test]
fn tremolos_go_as_deep_as_set() {
    for (kind, name) in [(1.0, "bias"), (2.0, "lamp"), (4.0, "chopper"), (5.0, "sides")] {
        let mut rig = still().with(TREM, kind).with(T_RATE, 4.0).with(T_DEPTH, 0.9);
        let out = rig.play(&[], 4.0, Some(&sine(RATE, 1000.0, 0.2, 4.0)));
        let c = course(&out.l[RATE as usize..], 0.005);
        let deep = to_db(c.iter().fold(0f32, |a, x| a.max(*x)) / c.iter().fold(9f32, |a, x| a.min(*x)));
        let turns = swings(&c, 0.005, 2.5, 6.0);
        println!("{name}: {deep:.1} dB, {turns:.2} times a second");
        assert!(deep > 11.0 && (turns - 4.0).abs() < 0.1, "{name}: {deep} dB, {turns} Hz");
    }
    // Two bands: treble is loud when the bass is soft.
    let at = |freq: f32| {
        course(
            &still().with(TREM, 3.0).with(T_RATE, 4.0).with(T_DEPTH, 1.0).play(&[], 2.0, Some(&sine(RATE, freq, 0.2, 2.0))).l
                [RATE as usize..],
            0.005,
        )
    };
    let (low, high) = (at(150.0), at(6000.0));
    let mean = |c: &[f32]| c.iter().sum::<f32>() / c.len() as f32;
    let (a, b) = (mean(&low), mean(&high));
    let same: f32 = low.iter().zip(&high).map(|(x, y)| (x - a) * (y - b)).sum::<f32>() / low.len() as f32 / (a * b);
    assert!(same < -0.05, "both bands swing together: {same}");
}

#[test]
fn the_lamp_moves_notches() {
    let out = still().with(VIBE, 1.0).with(V_RATE, 1.0).with(V_DEPTH, 1.0).play(&[], 4.0, Some(&noise(RATE, 0.2, 4.0)));
    // Loudness of a narrow band over time.
    let far = |freq: f32| {
        let c: Vec<f32> = (0..60).map(|k| out.cut(1.0 + 0.05 * k as f32, 1.05 + 0.05 * k as f32).tone(freq)).collect();
        c
    };
    let a = far(500.0);
    let mean = a.iter().sum::<f32>() / a.len() as f32;
    let uneven = (a.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / a.len() as f32).sqrt();
    println!("500 Hz is uneven by {uneven:.1} dB");
    assert!(uneven > 5.0);
}

#[test]
fn cabinets_and_amplifiers_keep_the_loudness_and_differ() {
    let sound = wright_core::harness::music(RATE, 4.0);
    let own = to_db(sound.cut(1.0, 4.0).rms());
    let mut faces: Vec<Vec<f32>> = Vec::new();
    for (k, c) in CABS.iter().enumerate() {
        let out = bare().with(CAB, k as f32).with(WALLS, 1.0).play(&[], 4.0, Some(&sound)).cut(1.0, 4.0);
        let miss = to_db(out.rms()) - own;
        let hiss = bare().with(CAB, k as f32).with(WALLS, 1.0).play(&[], 4.0, Some(&noise(RATE, 0.2, 4.0))).cut(1.0, 4.0);
        let face: Vec<f32> =
            (0..9).map(|b| (0..5).map(|j| hiss.tone(70.0 * 2f32.powf(b as f32 + 0.2 * j as f32))).sum::<f32>() / 5.0).collect();
        println!("{:<20} {miss:5.1} dB  {}", c.name, face.iter().map(|x| format!("{x:5.0}")).collect::<String>());
        assert!(miss.abs() < 3.5, "{}: {miss} dB", c.name);
        faces.push(face);
    }
    for a in 0..faces.len() {
        for b in 0..a {
            let far = (faces[a].iter().zip(&faces[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 9.0).sqrt();
            assert!(far > 1.5, "{} and {}: {far} dB", CABS[a].name, CABS[b].name);
        }
    }
    for (k, name) in AMPS.iter().enumerate() {
        for push in [0.0, 25.0] {
            let out = still().with(AMP, k as f32).with(PUSH, push).play(&[], 4.0, Some(&sound)).cut(1.0, 4.0);
            let miss = to_db(out.rms()) - own;
            assert!(miss.abs() < 2.0, "{name} at {push} dB: {miss} dB");
        }
    }
}

#[test]
fn microphones_can_be_moved_while_it_plays() {
    let mut rig = bare().with(SPEED, 1.0).with(SWELL, 0.0).with(BEAM, 0.0);
    let tone = sine(RATE, 1500.0, 0.2, 1.0);
    rig.play(&[], 1.0, Some(&tone));
    let mut rig = rig.with(P::H1_D, 2.8).with(P::H2_D, 2.8);
    let out: Sound = rig.play(&[], 1.0, Some(&tone));
    // A tear would be a step far larger than the tone makes by itself.
    let most = out.l[2000..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
    assert!(most < 0.12, "a step of {most}");
}

#[test]
fn rotorwright_passes_the_common_checks() {
    check(&SPEC);
}

/// A sound that begins hard must not upset the loudness, whatever the sample rate.
#[test]
fn a_hard_beginning_does_no_harm() {
    let tone = |rate: f32, n: usize| {
        let mut rng = wright_dsp::Rng::new(7);
        let l: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / rate;
                let turn = |f: f32| (std::f32::consts::TAU * f * t).sin();
                0.22 * turn(110.0)
                    + 0.16 * turn(220.0)
                    + 0.12 * turn(441.0)
                    + 0.06 * turn(2210.0)
                    + 0.1 * (-(t * 4.0).fract() * 6.0).exp() * rng.both()
            })
            .collect();
        Sound { r: l.clone(), l, rate }
    };
    let mut all = Vec::new();
    for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
        let mut rig = Rig::new(&SPEC, rate).load(&(SPEC.presets)()[0]);
        rig.play(&[], 2048.0 / rate, Some(&tone(rate, 2048)));
        let s = rig.play(&[], 1.0, Some(&tone(rate, rate as usize)));
        let parts = [0.0, 0.01, 0.05, 0.2, 0.5, 0.8].map(|t| to_db(s.cut(t, t + 0.01).rms()));
        println!("{rate}: {parts:.1?}");
        all.push(to_db(s.rms()));
    }
    println!("{all:.1?}");
    assert!(all.iter().all(|x| (x - all[1]).abs() < 1.0), "{all:?}");
}

//! What Echowright promises, measured.

use super::P::*;
use super::styles::{STYLES, Works};
use super::{FIELDS, SPEC, TABLE, TAPS, swung};
use wright_core::harness::{Rig, Sound, check, noise, sine};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

fn style(name: &str) -> f32 {
    STYLES.iter().position(|s| s.name == name).unwrap() as f32
}

/// The clean machine, only the echo, one way, free time.
fn bare(time: f32) -> Rig {
    Rig::new(&SPEC, RATE)
        .with(STYLE, style("Clean"))
        .with(MIX, 1.0)
        .with(SYNC1, 0.0)
        .with(SYNC2, 0.0)
        .with(PAT_SYNC, 0.0)
        .with(TIME, time)
        .with(FEEDBACK, 0.0)
        .with(DRIVE, 0.0)
}

fn click(seconds: f32) -> Sound {
    let mut l = vec![0f32; (seconds * RATE) as usize];
    l[0] = 0.5;
    Sound { r: l.clone(), l, rate: RATE }
}

fn answer(rig: &mut Rig, seconds: f32) -> Sound {
    rig.play(&[], seconds, Some(&click(seconds)))
}

/// Places and values of everything louder than `least`, each hill once.
fn hits(x: &[f32], least: f32) -> Vec<(usize, f32)> {
    let mut out: Vec<(usize, f32)> = Vec::new();
    for (i, v) in x.iter().enumerate().filter(|(_, v)| v.abs() > least) {
        match out.last_mut() {
            Some(last) if i - last.0 < 200 => {
                if v.abs() > last.1.abs() {
                    *last = (i, *v);
                }
            }
            _ => out.push((i, *v)),
        }
    }
    out
}

/// Deviation of a tone from its pitch over time, in cents.
fn bends(x: &[f32], freq: f32) -> Vec<f32> {
    let hop = 240;
    let window = 1440;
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
            let f = freq as f64 + d * RATE as f64 / hop as f64 / std::f64::consts::TAU;
            (1200.0 * (f / freq as f64).log2()) as f32
        })
        .collect()
}

#[test]
fn the_delay_is_exact_to_the_sample() {
    for samples in [48, 481, 5003, 48_000, 239_997] {
        let time = samples as f32 / RATE;
        let out = answer(&mut bare(time), time + 0.2);
        let found = hits(&out.l, 0.3);
        assert_eq!(found.len(), 1, "{samples}: {found:?}");
        assert!(found[0].0.abs_diff(samples) <= 1, "{samples} came after {}", found[0].0);
        assert!((found[0].1 - 0.5).abs() < 0.02, "{samples}: level {}", found[0].1);
    }
}

#[test]
fn beats_follow_the_tempo() {
    // The harness plays at 120 a minute: a dotted eighth is 375 ms.
    let out = answer(&mut bare(1.0).with(SYNC1, 8.0).with(FEEDBACK, 0.5), 1.4);
    let found = hits(&out.l, 0.02);
    let want = [18_000, 36_000, 54_000];
    assert_eq!(found.len(), 3, "{found:?}");
    for (k, (at, level)) in found.iter().enumerate() {
        assert!(at.abs_diff(want[k]) <= 1, "{found:?}");
        assert!((to_db(*level) - to_db(0.5 * 0.5f32.powi(k as i32))).abs() < 0.3, "{found:?}");
    }
}

#[test]
fn the_ways_of_dual_ping_pong_and_swing() {
    let both = |out: &Sound| {
        (hits(&out.l, 0.03).iter().map(|x| x.0).collect::<Vec<_>>(), hits(&out.r, 0.03).iter().map(|x| x.0).collect::<Vec<_>>())
    };
    let near = |a: &[usize], b: &[usize]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 2);
    let (l, r) = both(&answer(&mut bare(0.1).with(MODE, 1.0).with(TIME2, 0.15).with(FEEDBACK, 0.5), 0.33));
    assert!(near(&l, &[4800, 9600, 14_400]) && near(&r, &[7200, 14_400]), "dual {l:?} {r:?}");
    let (l, r) = both(&answer(&mut bare(0.1).with(MODE, 2.0).with(FEEDBACK, 0.6), 0.45));
    assert!(near(&l, &[4800, 14_400]) && near(&r, &[9600, 19_200]), "ping-pong {l:?} {r:?}");
    let (l, _) = both(&answer(&mut bare(0.1).with(SWING, 0.5).with(FEEDBACK, 0.6), 0.45));
    assert!(near(&l, &[6000, 9600, 15_600, 19_200]), "swing {l:?}");
    let (l, _) = both(&answer(&mut bare(0.1).with(FEEL, 0.02).with(FEEDBACK, 0.6), 0.35));
    assert!(near(&l, &[5760, 10_560, 15_360]), "feel {l:?}");
}

#[test]
fn heads_of_a_pattern_stand_where_they_are_drawn() {
    let mut table = vec![0f32; TAPS * FIELDS];
    let places = [(0.125f32, 0.9f32, 0.0f32), (0.4, 0.7, 0.0), (0.75, 0.5, 0.0), (1.0, 0.8, 0.0)];
    for (k, (at, level, pan)) in places.iter().enumerate() {
        table[k * FIELDS..k * FIELDS + 3].copy_from_slice(&[*at, *level, *pan]);
    }
    for swing in [0.0f32, 0.6] {
        let mut rig = bare(0.1).with(MODE, 3.0).with(PAT_TIME, 1.0).with(SWING, swing);
        rig.shared.set_array(TABLE, table.clone());
        rig.play(&[], 0.2, None);
        let found = hits(&answer(&mut rig, 1.3).l, 0.03);
        assert_eq!(found.len(), 4, "{found:?}");
        for ((at, level), (place, power, _)) in found.iter().zip(places) {
            let want = (swung(place, swing) * RATE) as usize;
            assert!(at.abs_diff(want) <= 2, "{found:?} wanted {want}");
            assert!((level / 0.5 - power * power).abs() < 0.03, "{found:?}");
        }
    }
}

#[test]
fn wow_and_flutter_in_cents() {
    let tone = sine(RATE, 1000.0, 0.3, 6.0);
    for (p, cents) in [(WOW, 10.0f32), (WOW, 40.0), (FLUTTER, 12.0)] {
        let out = bare(0.2).with(p, cents).play(&[], 6.0, Some(&tone));
        let b = bends(&out.l[(1.0 * RATE) as usize..], 1000.0);
        let most = b.iter().fold(0f32, |a, x| a.max(x.abs()));
        // The window of the measurement flattens the quick one a little.
        let want = cents;
        assert!(most > want * 0.80 && most < want * 1.08, "{p:?} {cents} cents: measured {most}");
    }
    let out = bare(0.2).play(&[], 4.0, Some(&tone));
    let most = bends(&out.l[(1.0 * RATE) as usize..], 1000.0).iter().fold(0f32, |a, x| a.max(x.abs()));
    assert!(most < 0.05, "steady tone moves by {most} cents");
}

#[test]
fn a_new_time_glides_or_fades() {
    let tone = sine(RATE, 1000.0, 0.3, 3.0);
    for (fades, bent) in [(0.0, true), (1.0, false)] {
        let mut rig = bare(0.2).with(CHANGE, fades);
        rig.play(&[], 1.0, Some(&tone));
        let mut rig = rig.with(TIME, 0.3);
        let out = rig.play(&[], 1.5, Some(&tone));
        let most = bends(&out.l, 1000.0).iter().skip(20).fold(0f32, |a, x| a.max(x.abs()));
        assert_eq!(most > 100.0, bent, "bent by {most} cents");
        assert!(out.peak() < 0.45, "peak {}", out.peak());
    }
}

#[test]
fn it_oscillates_and_stays_under_control() {
    for (k, s) in STYLES.iter().enumerate() {
        let mut rig = Rig::new(&SPEC, RATE)
            .with(STYLE, k as f32)
            .with(MIX, 1.0)
            .with(SYNC1, 0.0)
            .with(TIME, 0.12)
            .with(FEEDBACK, 1.25)
            .with(DRIVE, 0.4);
        rig.play(&[], 1.0, Some(&noise(RATE, 0.3, 1.0)));
        rig.play(&[], 10.0, None);
        let out = rig.play(&[], 3.0, None);
        assert!(out.peak() < 1.5, "{}: peak {}", s.name, out.peak());
        assert!(out.rms() > 0.01, "{}: died, {}", s.name, out.rms());
        let dc = out.l.iter().sum::<f32>() / out.l.len() as f32;
        assert!(dc.abs() < 0.03, "{}: offset {dc}", s.name);
    }
}

#[test]
fn below_a_hundred_percent_every_echo_dies() {
    for (k, s) in STYLES.iter().enumerate() {
        let mut rig = Rig::new(&SPEC, RATE).with(STYLE, k as f32).with(MIX, 1.0).with(SYNC1, 0.0).with(TIME, 0.1).with(FEEDBACK, 0.9);
        let first = rig.play(&[], 0.5, Some(&noise(RATE, 0.1, 0.3))).rms();
        rig.play(&[], 7.0, None);
        let last = rig.play(&[], 0.5, None).rms();
        assert!(to_db(last) < to_db(first) - 30.0, "{}: from {} to {} dB", s.name, to_db(first), to_db(last));
    }
}

#[test]
fn freeze_holds_the_loop() {
    for mode in [0.0, 2.0, 3.0] {
        let mut rig = Rig::new(&SPEC, RATE).with(MODE, mode).with(MIX, 1.0).with(PAT_SYNC, 4.0).with(FEEDBACK, 0.6);
        rig.play(&[], 2.0, Some(&noise(RATE, 0.2, 2.0)));
        let mut rig = rig.with(FREEZE, 1.0);
        rig.play(&[], 2.0, None);
        let first = rig.play(&[], 2.0, None).rms();
        rig.play(&[], 20.0, None);
        let last = rig.play(&[], 2.0, None).rms();
        assert!(first > 0.01 && (to_db(last) - to_db(first)).abs() < 0.3, "mode {mode}: {} then {} dB", to_db(first), to_db(last));
    }
}

#[test]
fn each_round_climbs_by_the_pitch() {
    let mut tone = sine(RATE, 400.0, 0.3, 0.2);
    let end = tone.l.len();
    for x in [&mut tone.l, &mut tone.r] {
        for i in 0..480 {
            x[i] *= i as f32 / 480.0;
            x[end - 1 - i] *= i as f32 / 480.0;
        }
    }
    let out = bare(0.3).with(PITCH, 12.0).with(FEEDBACK, 0.8).play(&[], 1.3, Some(&tone));
    for (k, freq) in [800.0f32, 1600.0, 3200.0].into_iter().enumerate() {
        let from = 0.3 * (k + 1) as f32 + 0.06;
        let part = out.cut(from, from + 0.12);
        let (here, below) = (part.tone(freq), part.tone(freq / 2.0));
        assert!(here > below + 20.0, "round {}: {freq} Hz at {here}, the octave below at {below}", k + 1);
    }
}

#[test]
fn backwards_turns_an_echo_round() {
    // A sound that dies away comes back swelling.
    let mut fall = noise(RATE, 0.3, 0.4);
    for x in [&mut fall.l, &mut fall.r] {
        for (i, v) in x.iter_mut().enumerate() {
            *v *= (-(i as f32) / RATE / 0.07).exp();
        }
    }
    let silent = vec![0f32; (0.4 * RATE) as usize];
    let pad = |x: &[f32]| [&silent[..], x, &silent[..], &silent[..]].concat();
    let sound = Sound { l: pad(&fall.l), r: pad(&fall.r), rate: RATE };
    for (back, swells) in [(0.0, false), (1.0, true)] {
        let out = bare(0.4).with(BACKWARDS, back).play(&[], 1.5, Some(&sound));
        let loud: Vec<f32> = out.l.chunks(480).map(|c| c.iter().fold(0f32, |a, x| a.max(x.abs()))).collect();
        let top = loud.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        let before: f32 = loud[top.saturating_sub(12)..top - 2].iter().sum();
        let after: f32 = loud[top + 3..top + 13].iter().sum();
        assert_eq!(before > after * 1.5, swells, "before {before}, after {after}");
    }
}

#[test]
fn it_steps_back_while_music_plays() {
    let sound = noise(RATE, 0.3, 2.0);
    let level = |duck: f32| {
        let mut rig = bare(0.25).with(FEEDBACK, 0.5).with(DUCK, duck);
        rig.play(&[], 1.0, Some(&sound));
        to_db(rig.play(&[], 1.0, Some(&sound)).rms())
    };
    let (free, held) = (level(0.0), level(12.0));
    assert!((free - held - 12.0).abs() < 1.0, "free {free} dB, held {held} dB");
}

/// Level of the fourth round in nine bands, and how much it is distorted.
fn face_of(k: usize) -> Vec<f32> {
    let mut rig = Rig::new(&SPEC, RATE).with(STYLE, k as f32).with(MIX, 1.0).with(SYNC1, 0.0).with(TIME, 0.25).with(FEEDBACK, 0.9);
    let out = rig.play(&[], 1.4, Some(&noise(RATE, 0.25, 0.24)));
    let part: Vec<f64> = out.l[(1.0 * RATE) as usize..(1.0 * RATE) as usize + 8192].iter().map(|x| *x as f64).collect();
    let s = wright_dsp::spectrum::amplitude_spectrum(&part);
    let mut all: Vec<f32> = (0..9)
        .map(|b| {
            let f = 62.5 * 2f32.powi(b);
            let at = |f: f32| ((f * 8192.0 / RATE) as usize).min(s.len() - 1);
            let part = &s[at(f * 0.71)..at(f * 1.41).max(at(f * 0.71) + 1)];
            to_db((part.iter().map(|x| x * x).sum::<f64>()).sqrt() as f32).max(-70.0)
        })
        .collect();
    let mut rig = Rig::new(&SPEC, RATE).with(STYLE, k as f32).with(MIX, 1.0).with(SYNC1, 0.0).with(TIME, 0.05);
    let tone = rig.play(&[], 1.2, Some(&sine(RATE, 700.0, 0.35, 1.2))).cut(0.4, 1.2);
    all.push((tone.tone(1400.0) - tone.tone(700.0)).max(-70.0) * 0.5);
    all.push((tone.tone(2100.0) - tone.tone(700.0)).max(-70.0) * 0.5);
    let most = bends(&tone.l, 700.0).iter().fold(0f32, |a, x| a.max(x.abs())).min(60.0);
    all.push(most * 0.5);
    all
}

#[test]
fn the_machines_differ() {
    let all: Vec<Vec<f32>> = (0..STYLES.len()).map(face_of).collect();
    let mut nearest = (f32::MAX, 0, 0);
    for a in 0..all.len() {
        for b in 0..a {
            // Turned round is a difference that a spectrum does not show.
            if (STYLES[a].works == Works::Mirror) != (STYLES[b].works == Works::Mirror) {
                continue;
            }
            let far = (all[a].iter().zip(&all[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / all[a].len() as f32).sqrt();
            if far < nearest.0 {
                nearest = (far, a, b);
            }
        }
    }
    println!("nearest: {} and {}, {:.1} dB", STYLES[nearest.1].name, STYLES[nearest.2].name, nearest.0);
    assert!(nearest.0 > 2.0, "{} and {} are only {} dB apart", STYLES[nearest.1].name, STYLES[nearest.2].name, nearest.0);
}

#[test]
#[ignore]
fn table() {
    println!("{:<24} 62   125  250  500  1k   2k   4k   8k   16k | h2   h3   | wow", "fourth round, dB");
    for (k, s) in STYLES.iter().enumerate() {
        let f = face_of(k);
        let bands: Vec<String> = f[..9].iter().map(|x| format!("{x:4.0}")).collect();
        println!("{:<24} {} | {:4.0} {:4.0} | {:4.1}", s.name, bands.join(" "), f[9] * 2.0, f[10] * 2.0, f[11] * 2.0);
    }
}

#[test]
fn echowright_passes_the_common_checks() {
    check(&SPEC);
}

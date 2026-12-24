use super::P::*;
use super::notes::{self, Note};
use super::{SPEC, seen, track};
use crate::testing::*;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

const RATE: f32 = 48_000.0;

fn rig() -> Rig {
    // Everything that would hide what is measured is off.
    Rig::new(&SPEC, RATE).with(SCALE, 1.0).with(HUMAN, 0.0)
}

fn behind(r: &Rig) -> f32 {
    r.run.latency() as f32 / RATE
}

/// Distance in cents from where the song should be, for all moments that are at least
/// `after` seconds into a note. Average, worst, and how many moments could not be heard.
fn off(s: &Sound, delay: f32, after: f32, low: f32) -> (f32, f32, usize) {
    let mut line = String::new();
    let (mut sum, mut worst, mut count, mut lost) = (0f32, 0f32, 0, 0);
    for (from, to, note, _) in SONG {
        let mut t = from + after;
        while t < to - 0.03 {
            let heard = hear(&s.l, RATE, t + delay, note + low);
            if heard.is_nan() {
                lost += 1;
            } else {
                let e = (heard - note - low).abs() * 100.0;
                sum += e;
                worst = worst.max(e);
                count += 1;
                if e > 50.0 {
                    line += &format!(" {t:.2}:{heard:.1}/{:.0}", note + low);
                }
            }
            t += 0.01;
        }
    }
    if delay > 0.0 {
        println!("    more than 50 cents off:{}", line.chars().take(170).collect::<String>());
    }
    (sum / count.max(1) as f32, worst, lost)
}

#[test]
fn a_song_is_put_in_tune() {
    let mut faults = Vec::new();
    for low in [-12.0f32, 0.0, 12.0] {
        let song = take(RATE, low);
        let raw = off(&song, 0.0, 0.08, low);
        println!("range {low}: before {:.1} cents, worst {:.0}", raw.0, raw.1);
        for (name, speed, mode, live) in [
            ("natural, 0 ms", 0.0, 0.0, 0.0),
            ("natural, 35 ms", 0.035, 0.0, 0.0),
            ("classic, 0 ms", 0.0, 1.0, 0.0),
            ("live, 0 ms", 0.0, 0.0, 1.0),
        ] {
            let mut r = rig().with(SPEED, speed).with(MODE, mode).with(DELAY, live);
            // In a host the short path has its own delay; here only its sound counts.
            let s = r.play(&[], 7.0, Some(&song));
            let delay = if live > 0.5 { 0.004 } else { behind(&r) };
            let got = off(&s, delay, 0.08, low);
            println!("  {name:<16} after: {:.2} cents, worst {:.0}, not heard {}", got.0, got.1, got.2);
            s.write(&format!("../../target/look/voicewright-{}-{low}.wav", name.replace([',', ' '], "")));
            // The classic way follows the vibrato from note to note, and is meant to.
            if speed == 0.0 && mode == 0.0 && live == 0.0 && (got.0 > 3.0 || got.2 > 12) || live == 1.0 && got.0 > 9.0 {
                faults.push(format!("{name} at {low}: {:.1} cents", got.0));
            }
        }
        if low == 0.0 {
            song.write("../../target/look/voicewright-0-sung.wav");
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

/// Seconds until the pitch is within 10 cents of the note for good.
#[test]
fn the_retune_knob_is_a_time() {
    for speed in [0.0f32, 0.05, 0.2] {
        // A note that begins 40 cents flat, from silence.
        let song = sing(RATE, 2.0, |t| Now { note: if t > 0.2 { 59.6 } else { 0.0 }, vowel: 0.5, level: 1.0, ..Now::default() });
        let mut r = rig().with(SPEED, speed);
        let s = r.play(&[], 2.0, Some(&song));
        let d = behind(&r);
        let mut there = f32::NAN;
        for k in (0..150).rev() {
            let t = 0.22 + k as f32 * 0.01;
            if (hear(&s.l, RATE, t + d, 60.0) - 60.0).abs() > 0.10 {
                there = t + 0.01 - 0.2;
                break;
            }
        }
        println!("retune {speed}: within 10 cents after {there:.3} s");
        // 40 cents fall to 10 in 1.39 time constants.
        let expected = speed * 1.39;
        assert!(
            if speed == 0.0 { there.is_nan() || there < 0.03 } else { (there - expected).abs() < 0.35 * expected },
            "{there} instead of {expected}"
        );
    }
}

#[test]
fn vibrato_is_kept_or_made() {
    let song = |deep: f32| {
        sing(RATE, 3.0, move |t| Now {
            note: 59.75 + deep * (std::f32::consts::TAU * 5.5 * t).sin(),
            vowel: 0.4,
            level: 1.0,
            ..Now::default()
        })
    };
    let depth = |s: &Sound, d: f32| {
        let all: Vec<f32> = (0..120).map(|k| hear(&s.l, RATE, 1.6 + k as f32 * 0.01 + d, 60.0)).collect();
        let (low, high) = all.iter().fold((999f32, 0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
        ((high - low) * 50.0, all.iter().sum::<f32>() / all.len() as f32)
    };
    for (name, set) in [
        ("hard", vec![(SPEED, 0.0)]),
        ("slow", vec![(SPEED, 0.2)]),
        ("slow, half", vec![(SPEED, 0.2), (OWN_VIB, 0.5)]),
        ("slow, double", vec![(SPEED, 0.2), (OWN_VIB, 2.0)]),
    ] {
        let mut r = rig();
        for (p, x) in &set {
            r = r.with(*p, *x);
        }
        let s = r.play(&[], 3.0, Some(&song(0.5)));
        let (deep, middle) = depth(&s, behind(&r));
        println!("{name}: 50 cents of vibrato become {deep:.1}, around {middle:.2}");
        let (from, to) = match name {
            "hard" => (0.0, 4.0),
            "slow" => (42.0, 55.0),
            "slow, half" => (18.0, 34.0),
            _ => (75.0, 105.0),
        };
        assert!(deep >= from && deep <= to && (middle - 60.0).abs() < 0.06);
    }
    let mut r = rig().with(SPEED, 0.0).with(VIB_SHAPE, 1.0).with(VIB_DEPTH, 40.0).with(VIB_WANDER, 0.0).with(VIB_DELAY, 0.2);
    let s = r.play(&[], 3.0, Some(&song(0.0)));
    let (deep, _) = depth(&s, behind(&r));
    println!("made: 40 cents wanted, {deep:.1} there");
    assert!((deep - 40.0).abs() < 4.0);
}

#[test]
fn scale_keys_and_transposing_are_obeyed() {
    let song = |n: f32| sing(RATE, 1.2, move |_| Now { note: n, vowel: 0.4, level: 1.0, ..Now::default() });
    let got = |r: &mut Rig, n: f32, near: f32, events: &[(f32, Event)]| {
        let s = r.play(events, 1.2, Some(&song(n)));
        hear(&s.l, RATE, 0.9, near)
    };
    let hard = || rig().with(SPEED, 0.0);
    // C sharp does not belong to C major, D does.
    let x = got(&mut hard(), 61.4, 62.0, &[]);
    assert!((x - 62.0).abs() < 0.02, "{x}");
    // With D switched off the voice has to go to C.
    let x = got(&mut hard().with(NOTE_D, 2.0), 61.4, 60.0, &[]);
    assert!((x - 60.0).abs() < 0.02, "{x}");
    // Left alone.
    let x = got(&mut hard().with(NOTE_D, 3.0), 61.7, 61.7, &[]);
    assert!((x - 61.7).abs() < 0.03, "{x}");
    // A third up in the scale: from E to G.
    let x = got(&mut hard().with(TRANSPOSE, 3.0).with(IN_KEY, 1.0), 63.8, 67.0, &[]);
    assert!((x - 67.0).abs() < 0.02, "{x}");
    let x = got(&mut hard().with(TRANSPOSE, -12.0).with(DETUNE, 50.0), 63.8, 52.5, &[]);
    assert!((x - 52.5).abs() < 0.02, "{x}");
    // Another concert pitch.
    let x = got(&mut hard().with(CONCERT, 432.0), 63.8, 63.68, &[]);
    assert!((x - 63.682).abs() < 0.02, "{x}");
    // Keys.
    let key = [(0.0, Event::On { key: 67, ch: 0, vel: 0.8 })];
    let x = got(&mut hard().with(KEYS, 2.0), 60.2, 67.0, &key);
    assert!((x - 67.0).abs() < 0.02, "{x}");
    let x = got(&mut hard().with(KEYS, 3.0), 57.2, 55.0, &key);
    assert!((x - 55.0).abs() < 0.02, "{x}");
    let bend = [key[0], (0.1, Event::Bend { ch: 0, semis: 0.5 })];
    let x = got(&mut hard().with(KEYS, 2.0), 60.2, 68.0, &bend);
    assert!((x - 68.0).abs() < 0.02, "{x}");
}

#[test]
fn small_faults_can_pass() {
    let song = |n: f32| sing(RATE, 1.2, move |_| Now { note: n, vowel: 0.4, level: 1.0, ..Now::default() });
    let got =
        |set: (super::P, f32), n: f32| hear(&rig().with(SPEED, 0.0).with(set.0, set.1).play(&[], 1.2, Some(&song(n))).l, RATE, 0.9, n);
    assert!((got((SLACK, 20.0), 60.15) - 60.15).abs() < 0.02);
    assert!((got((SLACK, 20.0), 60.4) - 60.0).abs() < 0.03);
    // Far from any note nothing happens, close to it everything.
    assert!((got((FLEX, 0.7), 60.45) - 60.45).abs() < 0.02);
    assert!((got((FLEX, 0.7), 60.15) - 60.0).abs() < 0.03);
}

/// The song is played once, notes are changed, and the second time they come out changed.
#[test]
fn notes_are_moved_along_the_song() {
    let song = take(RATE, 0.0);
    let mut r = rig().with(AMOUNT, 0.0).with(OUTSIDE, 1.0);
    r.run.ctx.playing = true;
    r.run.ctx.beat = 16.0;
    r.play(&[], 7.0, Some(&song));
    r.run.ctx.playing = false;
    r.play(&[], 0.2, None);
    let mut all = notes::load(&r.shared);
    for n in &all {
        println!("note from {:.2} to {:.2} s: {:.2}", (n.from - 16.0) / 2.0, (n.to - 16.0) / 2.0, n.sung);
    }
    assert_eq!(all.len(), SONG.len());
    for (n, s) in all.iter().zip(SONG) {
        assert!((n.from as f32 - 16.0 - s.0 * 2.0).abs() < 0.1 && (n.to as f32 - 16.0 - s.1 * 2.0).abs() < 0.12, "{n:?} {s:?}");
    }
    assert!(r.shared.array("my track").is_some_and(|t| t.len() > 500));
    // The third note up a fourth, flat; the sixth without vibrato; the last one muted.
    all[2] = Note { target: 69.0, wobble: 0.0, drift: 0.0, mine: true, ..all[2] };
    all[5] = Note { target: 64.0, wobble: 0.0, drift: 1.0, mine: true, ..all[5] };
    all[9] = Note { mute: true, mine: true, ..all[9] };
    notes::save(&r.shared, &mut all);
    r.run.ctx.playing = true;
    r.run.ctx.beat = 16.0;
    let s = r.play(&[], 7.0, Some(&song));
    let d = behind(&r);
    let (mut worst, mut sum) = (0f32, 0f32);
    for k in 0..35 {
        let x = hear(&s.l, RATE, 1.07 + k as f32 * 0.01 + d, 69.0);
        worst = worst.max((x - 69.0).abs() * 100.0);
        sum += (x - 69.0) * 100.0;
    }
    // The singer's breath makes every measurement of three swings a little uncertain. A note that
    // is sung perfectly flat shows by how much.
    let flat = sing(RATE, 1.0, |_| Now { note: 69.0, vowel: 3.5, level: 1.0, breath: 0.8, ..Now::default() });
    let least = (0..35).map(|k| (hear(&flat.l, RATE, 0.3 + k as f32 * 0.01, 69.0) - 69.0).abs() * 100.0).fold(0f32, f32::max);
    println!(
        "moved and flattened: at most {worst:.1} cents from the new note, where a flat one measures {least:.1}, on average {:+.2}",
        sum / 35.0
    );
    assert!(worst < least + 2.0 && (sum / 35.0).abs() < 1.0);
    let (mut low, mut high) = (999f32, 0f32);
    for k in 0..55 {
        let x = hear(&s.l, RATE, 2.95 + k as f32 * 0.01 + d, 64.0);
        (low, high) = (low.min(x), high.max(x));
    }
    println!("90 cents of vibrato, taken away: {:.1} cents left", (high - low) * 100.0);
    assert!((high - low) < 0.18 && ((high + low) / 2.0 - 64.0).abs() < 0.12, "{low} {high}");
    assert!(s.cut(5.3 + d, 6.4).rms() < 0.002);
    // A note that nobody touched stays exactly as it was.
    let a = hear(&s.l, RATE, 4.45 + d, 64.35);
    assert!((a - song_at(4.45)).abs() < 0.03, "{a}");
}

fn song_at(t: f32) -> f32 {
    crate::testing::song(t, false, 0.0)
}

#[test]
fn the_delay_is_what_it_says() {
    for live in [0.0f32, 1.0] {
        let song = take(RATE, 0.0);
        let shared = std::sync::Arc::new(wright_core::Shared::new(SPEC.all_defs().len()));
        shared.set_array(super::PATH, vec![live]);
        let mut r = rig();
        r.run = wright_core::Runner::new(&SPEC, RATE, shared.clone(), true);
        r.shared = shared;
        let mut r = r.with(AMOUNT, 0.0).with(DELAY, live);
        let s = r.play(&[], 2.0, Some(&song));
        let told = r.run.latency();
        // The hiss between two lines passes unchanged, so it shows the delay exactly.
        let a = &song.l[(1.56 * RATE) as usize..(1.66 * RATE) as usize];
        let best = (0..4000).max_by(|p, q| {
            let c = |d: usize| a.iter().zip(&s.l[(1.56 * RATE) as usize + d..]).map(|(x, y)| (x * y) as f64).sum::<f64>();
            c(*p).total_cmp(&c(*q))
        });
        println!("live {live}: told {told} samples, measured {best:?}");
        if live < 0.5 {
            assert_eq!(best, Some(told));
        } else {
            assert!(told < 200 && (best.unwrap() as i64 - told as i64).abs() < 450);
        }
    }
}

#[test]
fn the_key_is_heard() {
    let mut r = rig();
    r.play(&[], 7.0, Some(&take(RATE, 0.0)));
    let p = |i: usize| r.shared.probe[i].get();
    println!("key {} minor {} sure {:.2}, off {:.3}", p(seen::KEY), p(seen::MINOR), p(seen::SURE), p(seen::OFF));
    // A, C, D, E, F: A minor, or C major, its other name.
    assert!((p(seen::KEY) == 9.0 && p(seen::MINOR) == 1.0) || (p(seen::KEY) == 0.0 && p(seen::MINOR) == 0.0));
    assert!(track::of(&r.shared).head.load(Relaxed) > 600);
}

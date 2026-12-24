use super::P::*;
use super::{SPEC, STEPS, VOICES, start_steps};
use crate::testing::*;
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

const RATE: f32 = 48_000.0;

/// Only the voices that a test asks for, without any faults of their own.
fn rig(voices: usize) -> Rig {
    let mut r = Rig::new(&SPEC, RATE)
        .with(LEAD, -60.0)
        .with(LOOSE, 0.0)
        .with(TIMING, 0.0)
        .with(SIZES, 0.0)
        .with(SCOOP, 0.0)
        .with(DARK, 0.0)
        .with(FOLLOW, 0.0)
        .with(EVEN, 0.0)
        .with(GLIDE, 0.0);
    for k in 0..VOICES {
        r = r.with(ON_1 as usize + 7 * k, (k < voices) as u8 as f32).with(LATE_1 as usize + 7 * k, 0.0).with(PAN_1 as usize + 7 * k, 0.0);
    }
    r
}

fn steady(note: f32, seconds: f32) -> Sound {
    sing(RATE, seconds, move |_| Now { note, vowel: 0.4, level: 1.0, ..Now::default() })
}

/// How strong a note is in a sound: the level of its first eight overtones that no other of the
/// given notes shares.
fn strong(s: &Sound, note: f32) -> f32 {
    (1..=4).map(|k| s.tone(wright_dsp::hz(note) * k as f32)).fold(-200f32, f32::max)
}

#[test]
fn harmonies_stay_in_the_scale() {
    // Third above in C major, for every note of the scale, sung 30 cents off.
    for (from, to) in [(60, 64), (62, 65), (64, 67), (65, 69), (67, 71), (69, 72), (71, 74)] {
        let mut r = rig(1);
        let mut steps = start_steps();
        steps[0] = 2.0;
        r.shared.set_array(STEPS, steps);
        let s = r.play(&[], 1.2, Some(&steady(from as f32 + 0.3, 1.2)));
        let x = hear(&s.l, RATE, 0.8, to as f32);
        println!("{from} sung, {to} wanted: {x:.3}");
        assert!((x - to as f32).abs() < 0.03);
    }
}

#[test]
fn eight_voices_sing_eight_notes() {
    let mut r = rig(8).with(SOURCE, 1.0);
    let steps = [-12.0f32, -8.0, -5.0, 3.0, 7.0, 10.0, 14.0, 17.0];
    r.shared.set_array(STEPS, steps.iter().copied().cycle().take(48).collect());
    let s = r.play(&[], 1.6, Some(&steady(57.0, 1.6))).cut(0.6, 1.5);
    for k in steps {
        let (on, off) = (strong(&s, 57.0 + k), s.tone(wright_dsp::hz(57.0 + k + 0.5)));
        println!("{k:>5}: {on:.1} dB, beside it {off:.1} dB");
        assert!(on > -45.0 && on - off > 12.0);
    }
}

#[test]
fn played_keys_are_sung() {
    let keys = |all: &[u8], t: f32| all.iter().map(|k| (t, Event::On { key: *k, ch: 0, vel: 0.8 })).collect::<Vec<_>>();
    let song = steady(60.2, 2.0);
    // Exactly as played, the lowest key for the first voice.
    let s = rig(1).with(SOURCE, 2.0).play(&keys(&[67, 64], 0.0), 2.0, Some(&song));
    assert!((hear(&s.l, RATE, 1.0, 64.0) - 64.0).abs() < 0.03);
    // In the octave of the singer.
    let s = rig(1).with(SOURCE, 3.0).play(&keys(&[40], 0.0), 2.0, Some(&song));
    assert!((hear(&s.l, RATE, 1.0, 64.0) - 64.0).abs() < 0.03);
    // No key, no voice, and with Latch the chord stays.
    let mut both = keys(&[64], 0.0);
    both.push((0.5, Event::Off { key: 64, ch: 0, vel: 0.5 }));
    let s = rig(1).with(SOURCE, 2.0).play(&both, 2.0, Some(&song));
    assert!(s.cut(0.2, 0.4).rms() > 0.01 && s.cut(1.0, 2.0).rms() < 1e-4);
    let s = rig(1).with(SOURCE, 2.0).with(LATCH, 1.0).play(&both, 2.0, Some(&song));
    assert!((hear(&s.l, RATE, 1.5, 64.0) - 64.0).abs() < 0.03);
    // Low keys change the chord: the second one has another third voice.
    let mut r = rig(1);
    let mut steps = start_steps();
    (steps[0], steps[VOICES]) = (2.0, 4.0);
    r.shared.set_array(STEPS, steps);
    let s = r.play(&keys(&[25], 1.0), 2.0, Some(&song));
    let (a, b) = (hear(&s.l, RATE, 0.8, 64.0), hear(&s.l, RATE, 1.7, 67.0));
    println!("before the low key {a:.2}, after it {b:.2}");
    assert!((a - 64.0).abs() < 0.03 && (b - 67.0).abs() < 0.03);
}

#[test]
fn a_frozen_sound_goes_on_and_follows_chords() {
    let mut song = steady(60.0, 1.0);
    song.l.resize(6 * 48_000, 0.0);
    song.r.resize(6 * 48_000, 0.0);
    let mut r = rig(1).with(SOURCE, 1.0);
    r.shared.set_array(STEPS, vec![4.0; 48]);
    let cut = |s: &Sound, a: f32, b: f32| Sound {
        l: s.l[(a * RATE) as usize..(b * RATE) as usize].to_vec(),
        r: s.r[(a * RATE) as usize..(b * RATE) as usize].to_vec(),
        rate: RATE,
    };
    r.play(&[], 0.9, Some(&cut(&song, 0.0, 0.9)));
    let mut r = r.with(FREEZE, 1.0);
    let s = r.play(&[], 4.0, Some(&cut(&song, 0.9, 4.9)));
    println!("after 1, 2 and 3.8 s: {:.4} {:.4} {:.4}", s.cut(0.9, 1.1).rms(), s.cut(1.9, 2.1).rms(), s.cut(3.7, 3.9).rms());
    let x = hear(&s.l, RATE, 3.5, 64.0);
    println!("frozen note {x:.3}, dirt {:.1} dB", dirt(&s.l[96_000..], RATE, wright_dsp::hz(64.0)));
    assert!((x - 64.0).abs() < 0.03 && s.cut(3.7, 3.9).rms() > 0.5 * s.cut(0.2, 0.4).rms());
}

#[test]
fn throats_differ_but_notes_do_not() {
    let song = steady(57.0, 1.5);
    let sung = |t: f32| rig(1).with(SOURCE, 1.0).with(THROAT_1, t).play(&[], 1.5, Some(&song));
    let real = |size: f32| sing(RATE, 1.5, move |_| Now { note: 59.0, vowel: 0.4, level: 1.0, throat: size, ..Now::default() });
    for t in [-4.0f32, 0.0, 4.0] {
        let s = sung(t);
        // The first distance of the first chord is two semitones here.
        let x = hear(&s.l, RATE, 1.0, 59.0);
        let far = |size: f32| apart(&outline(&s.l[30_000..70_000], RATE), &outline(&real(size).l[30_000..70_000], RATE));
        let near = far(crate::pitch::ratio(t));
        println!("throat {t}: note {x:.3}, {near:.2} dB from a singer of that size, {:.2} dB from the first one", far(1.0));
        // The overtones of another note meet the resonances at other places. That alone makes
        // about 2 dB, so the sizes are compared with what the unchanged throat gives.
        let least = {
            let s = sung(0.0);
            apart(&outline(&s.l[30_000..70_000], RATE), &outline(&real(1.0).l[30_000..70_000], RATE))
        };
        assert!((x - 59.0).abs() < 0.03 && least < 2.5 && near < least + 1.0);
        assert!(t == 0.0 || far(1.0) > 1.8 * near);
    }
}

#[test]
fn people_are_not_machines() {
    // Loose voices wander, but around the right note; members of a choir do not cancel out.
    let song = steady(60.0, 4.0);
    let s = rig(1).with(SOURCE, 1.0).with(LOOSE, 1.0).play(&[], 4.0, Some(&song));
    let all: Vec<f32> = (100..380).map(|k| hear(&s.l, RATE, k as f32 * 0.01, 62.0)).filter(|x| !x.is_nan()).collect();
    let (low, high) = all.iter().fold((999f32, 0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    println!("a loose voice: {low:.3} to {high:.3}, average {mean:.3}");
    assert!(high - low > 0.05 && high - low < 0.7 && (mean - 62.0).abs() < 0.12);
    let one = rig(1).with(SOURCE, 1.0).play(&[], 2.0, Some(&song)).cut(0.5, 2.0).rms();
    let four = rig(1).with(SOURCE, 1.0).with(CHOIR, 3.0).with(LOOSE, 0.5).with(TIMING, 0.5).play(&[], 2.0, Some(&song)).cut(0.5, 2.0).rms();
    println!("one singer {one:.4}, four {four:.4}");
    assert!((four / one).log2().abs() < 0.6);
}

#[test]
fn the_lead_comes_through_untouched() {
    let song = take(RATE, 0.0);
    let mut r = rig(0).with(LEAD, 0.0);
    let s = r.play(&[], 7.0, Some(&song));
    let d = r.run.latency();
    let worst = (4800..300_000).map(|i| (s.l[i + d] - song.l[i]).abs()).fold(0f32, f32::max);
    println!("delay {d}, largest difference {worst}");
    assert!(worst < 1e-4);
}

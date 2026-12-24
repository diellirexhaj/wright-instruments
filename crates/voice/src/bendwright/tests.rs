use super::P::*;
use super::{SPEC, STEPS};
use crate::testing::*;
use wright_core::Event;
use wright_core::harness::{Rig, Sound, sine};
use wright_dsp::hz;

const RATE: f32 = 48_000.0;

fn rig() -> Rig {
    Rig::new(&SPEC, RATE).with(PEDAL, 1.0)
}

/// Strings without any noise: sixteen overtones that die away.
fn strings(notes: &[f32], seconds: f32, fade: f32) -> Sound {
    let n = (seconds * RATE) as usize;
    let mut l = vec![0f32; n];
    for note in notes {
        for k in 1..=16 {
            let f = hz(*note) * k as f32;
            if f > 9000.0 {
                break;
            }
            for (i, x) in l.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                *x += 0.12 / k as f32
                    * (std::f32::consts::TAU * (f * t).fract() + k as f32).sin()
                    * (-t * fade * (1.0 + 0.2 * k as f32)).exp()
                    * (t * 800.0).min(1.0);
            }
        }
    }
    Sound { r: l.clone(), l, rate: RATE }
}

/// Loudness of everything within 2 % of a frequency against the whole, in dB.
fn near(s: &Sound, f: f32) -> f32 {
    let x: Vec<f64> = s.l[..1 << 15].iter().map(|v| *v as f64).collect();
    let spectrum = wright_dsp::spectrum::amplitude_spectrum(&x);
    let bin = |f: f32| (f * 32_768.0 / RATE) as usize;
    let sum = |a: usize, b: usize| spectrum[a..=b].iter().map(|v| v * v).sum::<f64>() + 1e-20;
    10.0 * (sum(bin(f * 0.98), bin(f * 1.02) + 1) / sum(2, spectrum.len() - 1)).log10() as f32
}

/// Everything that is no overtone of these notes against the whole, in dB.
fn dirty(s: &Sound, notes: &[f32]) -> f32 {
    let n = 1 << 15;
    let x: Vec<f64> = s.l[s.l.len() - n..].iter().map(|v| *v as f64).collect();
    let spectrum = wright_dsp::spectrum::amplitude_spectrum(&x);
    let (mut good, mut bad) = (1e-20f64, 1e-20f64);
    for (k, a) in spectrum.iter().enumerate().skip(8) {
        let f = k as f32 * RATE / n as f32;
        let near = notes.iter().any(|m| {
            let h = (f / hz(*m)).round().max(1.0);
            (f - h * hz(*m)).abs() < 9.0 + f * 0.003
        });
        if near { good += a * a } else { bad += a * a }
    }
    10.0 * (bad / (good + bad)).log10() as f32
}

#[test]
fn chords_are_bent_as_a_whole() {
    let chord = [40.0, 47.0, 52.0, 56.0, 59.0, 64.0];
    let x = strings(&chord, 2.0, 0.0);
    println!("the chord itself: {:.1} dB beside its overtones", dirty(&x, &chord));
    for (shift, least) in [(12.0f32, -20.0), (-12.0, -20.0), (5.0, -20.0), (-2.0, -20.0), (24.0, -17.0)] {
        let s = rig().with(TOE, shift).with(TIGHT, 0.2).play(&[], 2.0, Some(&x));
        let goal: Vec<f32> = chord.iter().map(|k| k + shift).collect();
        let d = dirty(&s, &goal);
        // The lowest string by itself, to see whether it lands exactly.
        let one = rig().with(TOE, shift).with(TIGHT, 0.2).play(&[], 2.0, Some(&strings(&chord[1..2], 2.0, 0.0)));
        let cents = (hear(&one.l, RATE, 1.5, goal[1]) - goal[1]) * 100.0;
        println!(
            "{shift:+}: {d:.1} dB beside the right notes, loudness {:+.1} dB, one string {cents:+.2} cents off",
            20.0 * (s.rms() / x.rms()).log10()
        );
        assert!(d < least && cents.abs() < 1.0);
    }
}

#[test]
fn one_note_is_exact() {
    for (method, note, shift) in [
        (1.0, 57.0, 12.0f32),
        (1.0, 57.0, -12.0),
        (1.0, 45.0, 7.0),
        (1.0, 76.0, -5.0),
        (0.0, 57.0, 12.0),
        (0.0, 57.0, -12.0),
        (0.0, 76.0, -5.0),
    ] {
        let x = strings(&[note], 2.0, 0.0);
        let s = rig().with(METHOD, method).with(TOE, shift).play(&[], 2.0, Some(&x));
        let goal = note + shift;
        let cents = (hear(&s.l, RATE, 1.5, goal) - goal) * 100.0;
        println!("kind {method}, {note} {shift:+}: {cents:+.2} cents, {:.1} dB beside it", dirty(&s, &[goal]));
        assert!(cents.abs() < 1.0 && dirty(&s, &[goal]) < -25.0);
    }
}

#[test]
fn the_heel_changes_nothing() {
    let x = strings(&[45.0, 52.0, 57.0, 61.0], 2.0, 1.0);
    for tight in [0.0, 0.5, 1.0] {
        let s = Rig::new(&SPEC, RATE).with(TIGHT, tight).play(&[], 2.0, Some(&x));
        let (a, b) = (outline(&x.l[9600..], RATE), outline(&s.l[9600..], RATE));
        let level = 20.0 * (s.rms() / x.rms()).log10();
        println!("tight {tight}: {level:+.2} dB, {:.2} dB from the same colour", apart(&a, &b));
        assert!(level.abs() < 1.0 && apart(&a, &b) < 0.6);
    }
}

#[test]
fn it_answers_fast() {
    // Half of the loudness of a pick: how much later than without the pedal?
    let mut x = strings(&[52.0, 59.0, 64.0], 1.0, 3.0);
    let quiet = 24_000;
    x.l.splice(0..0, vec![0.0; quiet]);
    x.r = x.l.clone();
    let half = |s: &Sound| {
        let mut sum = 0.0;
        let all: f32 = s.l[quiet..quiet + 2880].iter().map(|v| v * v).sum();
        s.l[quiet..]
            .iter()
            .position(|v| {
                sum += v * v;
                sum > all * 0.25
            })
            .unwrap_or(0) as f32
            / 48.0
    };
    for (method, tight, most) in [(0.0, 0.2, 20.0), (0.0, 0.5, 14.0), (0.0, 1.0, 10.0), (1.0, 0.5, 14.0)] {
        for shift in [12.0f32, -12.0] {
            let mut r = rig().with(METHOD, method).with(TIGHT, tight).with(TOE, shift);
            assert_eq!(r.run.latency(), 0);
            let s = r.play(&[], 1.4, Some(&x));
            let d = half(&s) - half(&x);
            println!("kind {method}, tight {tight}, {shift:+}: a quarter of the first 60 ms is there {d:.1} ms later");
            assert!(d < most);
        }
    }
}

#[test]
fn it_dives_at_every_pick() {
    let mut x = strings(&[57.0], 1.0, 2.0);
    let again = x.l.clone();
    x.l.extend(again);
    x.r = x.l.clone();
    let s = Rig::new(&SPEC, RATE)
        .with(METHOD, 1.0)
        .with(MOTION, 1.0)
        .with(HEEL, 0.0)
        .with(TOE, -12.0)
        .with(TIME, 0.4)
        .with(RISE, 0.0)
        .with(FALL, 0.0)
        .play(&[], 2.0, Some(&x));
    for (at, note) in [(0.24, 49.8), (0.7, 45.0), (1.24, 49.8), (1.7, 45.0)] {
        let h = hear(&s.l, RATE, at, note);
        println!("at {at} s: {h:.2}");
        // It falls half a semitone within the time that is measured.
        assert!((h - note).abs() < 0.4);
    }
}

#[test]
fn voices_know_the_key() {
    // A third above in A minor: 57 has 60, 59 has 62, 60 has 64.
    for (note, third) in [(57.0, 60.0), (59.0, 62.0), (60.0, 64.0)] {
        let s = Rig::new(&SPEC, RATE)
            .with(METHOD, 1.0)
            .with(HARMONY, 3.0)
            .with(DIST_1, 2.0)
            .with(LEVEL_1, 0.0)
            .play(&[], 2.0, Some(&strings(&[note], 2.0, 0.0)))
            .cut(1.0, 2.0);
        // Only an overtone that both do not share says something.
        let (a, b) = (s.tone(hz(third)), s.tone(hz(third + 1.0)));
        println!("{note}: {third} with {a:.1} dB, a semitone above {b:.1} dB");
        assert!(a > -35.0 && a - b > 20.0);
    }
}

#[test]
fn steps_follow_the_beat() {
    let mut r = Rig::new(&SPEC, RATE).with(METHOD, 1.0).with(MOTION, 4.0).with(PACE, 0.0).with(COUNT, 4.0);
    let mut steps = vec![0.0; 16];
    steps[..4].copy_from_slice(&[0.0, 7.0, -5.0, 12.0]);
    r.shared.set_array(STEPS, steps);
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    let s = r.play(&[], 2.0, Some(&strings(&[57.0], 2.0, 0.0)));
    for (k, d) in [0.0, 7.0, -5.0, 12.0].into_iter().enumerate() {
        let h = hear(&s.l, RATE, 0.5 * k as f32 + 0.35, 57.0 + d);
        println!("step {k}: {h:.2}");
        assert!((h - 57.0 - d).abs() < 0.03);
    }
}

#[test]
fn a_held_chord_stays_and_bends() {
    let x = strings(&[45.0, 52.0, 57.0], 1.0, 0.0);
    let mut r = Rig::new(&SPEC, RATE).with(TIGHT, 0.2).with(HAND, 1.0);
    r.play(&[], 0.9, Some(&x));
    let mut r = r.with(HOLD, 1.0);
    let a = r.play(&[], 4.0, None);
    let b = r.play(&[(0.0, Event::Cc { ch: 0, cc: 1, value: 1.0 })], 2.0, None);
    let loud = |s: &Sound, note: f32| near(s, hz(note));
    println!(
        "held four seconds: {:.4} then {:.4}; 57 has {:.1} dB, bent 69 has {:.1} dB",
        a.cut(0.2, 0.6).rms(),
        a.cut(3.5, 3.9).rms(),
        loud(&a.cut(3.0, 4.0), 57.0),
        loud(&b.cut(1.0, 2.0), 69.0)
    );
    assert!(
        a.cut(3.5, 3.9).rms() > 0.7 * a.cut(0.2, 0.6).rms() && loud(&a.cut(3.0, 4.0), 57.0) > -14.0 && loud(&b.cut(1.0, 2.0), 69.0) > -14.0
    );
}

#[test]
fn metal_slips_and_rings() {
    let x = sine(RATE, 440.0, 0.3, 1.5);
    let s = Rig::new(&SPEC, RATE).with(METHOD, 1.0).with(SLIP, 187.0).play(&[], 1.5, Some(&x)).cut(0.4, 1.4);
    let (right, wrong, old) = (s.tone(627.0), s.tone(253.0), s.tone(440.0));
    println!("440 Hz slipped by 187: {right:.1} dB at 627, {wrong:.1} dB at 253, {old:.1} dB at 440");
    assert!(right > -14.0 && right - wrong > 40.0 && right - old > 40.0);
    let s = Rig::new(&SPEC, RATE).with(METHOD, 1.0).with(RING, 1.0).with(RING_HZ, 100.0).play(&[], 1.5, Some(&x)).cut(0.4, 1.4);
    println!("rung with 100: {:.1} dB at 340, {:.1} dB at 540, {:.1} dB at 440", s.tone(340.0), s.tone(540.0), s.tone(440.0));
    assert!((s.tone(340.0) - s.tone(540.0)).abs() < 1.0 && s.tone(340.0) - s.tone(440.0) > 40.0);
}

#[test]
fn shards_climb_with_every_repeat() {
    let mut x = sine(RATE, 330.0, 0.3, 0.4);
    x.l.resize(4 * 48_000, 0.0);
    x.r.resize(4 * 48_000, 0.0);
    for back in [0.0, 1.0] {
        let s = Rig::new(&SPEC, RATE)
            .with(METHOD, 1.0)
            .with(SHARDS, 1.0)
            .with(SPLICE, 0.3)
            .with(SHARD_PITCH, 12.0)
            .with(REPEAT, 0.8)
            .with(BACK, back)
            .play(&[], 4.0, Some(&x));
        // Up to a second after the sound ended it has gone round more than once.
        let [a, b, c, other] = [660.0, 1320.0, 2640.0, 990.0].map(|f| near(&s.cut(0.45, 1.2), f));
        println!("back {back}: 660 {a:.1} dB, 1320 {b:.1} dB, 2640 {c:.1} dB, 990 {other:.1} dB");
        assert!(a > -20.0 && b > -20.0 && other < b.min(a) - 15.0);
    }
}

#[test]
fn the_body_can_stay() {
    // A voice moved by a fifth: with the body kept it is closer to somebody who sings that note.
    let song = |note: f32| sing(RATE, 1.6, move |_| Now { note, vowel: 0.4, level: 1.0, ..Now::default() });
    let real = outline(&song(57.0).l[24_000..], RATE);
    let far =
        |keep: f32| apart(&outline(&rig().with(TOE, 7.0).with(KEEP, keep).play(&[], 1.6, Some(&song(50.0))).l[24_000..], RATE), &real);
    let (moved, kept) = (far(0.0), far(1.0));
    println!("moved along {moved:.2} dB, kept {kept:.2} dB from the real one");
    assert!(kept < 0.6 * moved);
}

//! What Chantwright promises.

use super::P::{self, *};
use super::{SPEC, cuts, speech};
use std::collections::BTreeMap;
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

const RATE: f32 = 48_000.0;

/// One plain voice on "ah" without a room.
fn plain() -> Rig {
    let r = Rig::new(&SPEC, RATE)
        .with(ROOM, 0.0)
        .with(HUMAN, 0.0)
        .with(VIBRATO, 0.0)
        .with(FROM, 0.0)
        .with(EFFORT, 0.0)
        .with(BREATH, 0.05)
        .with(UNLIKE, 0.0);
    says(&r, "ah");
    r
}

fn says(r: &Rig, text: &str) {
    r.shared.set_array("words", speech::read(text));
}

fn on(key: u8, vel: f32) -> Event {
    Event::On { key, ch: 0, vel }
}

fn off(key: u8) -> Event {
    Event::Off { key, ch: 0, vel: 0.5 }
}

/// Moments at which the sound gets loud after it was quiet.
fn starts(s: &Sound, quiet: f32) -> Vec<f32> {
    let mono = s.mono();
    let step = (RATE * 0.004) as usize;
    let level: Vec<f32> = mono.chunks(step).map(|c| (c.iter().map(|x| x * x).sum::<f64>() / c.len() as f64).sqrt() as f32).collect();
    let top = level.iter().fold(0f32, |a, x| a.max(*x));
    let mut open = false;
    let mut out = Vec::new();
    for (k, x) in level.iter().enumerate() {
        if !open && *x > 0.45 * top {
            open = true;
            out.push(k as f32 * 0.004);
        } else if open && *x < quiet * top {
            open = false;
        }
    }
    out
}

#[test]
fn notes_are_in_tune() {
    for key in (40..=88).step_by(6) {
        let s = plain().with(GENDER, if key < 58 { -0.8 } else { 0.8 }).note(key, 0.6, 1.0, 1.0).cut(0.3, 0.95);
        let wanted = wright_dsp::hz(key as f32);
        let cents = 1200.0 * (s.pitch_near(wanted) / wanted).log2();
        assert!(cents.abs() < 5.0, "key {key}: {cents} cents");
    }
}

/// Strongest partial of the note between two frequencies.
fn hill(s: &Sound, f0: f32, from: f32, to: f32) -> f32 {
    let mut best = f32::MIN;
    let mut k = (from / f0).ceil();
    while k * f0 <= to {
        best = best.max(s.tone(k * f0));
        k += 1.0;
    }
    best
}

#[test]
fn vowels_have_their_formants() {
    let mut told = BTreeMap::new();
    for v in ["i", "a", "u"] {
        let r = plain().with(GENDER, -0.8);
        says(&r, v);
        let mut r = r;
        let s = r.note(41, 0.7, 1.0, 1.0).cut(0.4, 0.95);
        let f0 = wright_dsp::hz(41.0);
        told.insert(v, [hill(&s, f0, 200.0, 420.0), hill(&s, f0, 650.0, 1100.0), hill(&s, f0, 1900.0, 2600.0)]);
    }
    let (i, a, u) = (told["i"], told["a"], told["u"]);
    // Only "i" has a gap in the middle and strength high up.
    assert!(i[2] > i[1] + 1.5 && i[2] - i[0] > u[2] - u[0] + 10.0, "i: {i:?}, u: {u:?}");
    assert!(a[1] > a[0] - 3.0 && a[1] > a[2] + 3.0, "a: {a:?}");
    assert!(u[0] > u[1] + 6.0 && u[0] > u[2] + 12.0, "u: {u:?}");
}

#[test]
fn the_cutter_keeps_the_time() {
    // 120 beats per minute and sixteenth notes: every second step sounds, so one start every
    // quarter of a second.
    let mut r = plain().with(RUN, 1.0).with(RATE_, 4.0).with(GATE, 0.5).with(COUNT, 16.0);
    r.run.ctx.tempo = 120.0;
    r.shared.set_array("cut_loud", (0..cuts::STEPS).map(|k| if k % 2 == 0 { 1.0 } else { 0.0 }).collect());
    let s = r.play(&[(0.1, on(60, 0.8)), (2.05, off(60))], 2.4, None);
    let t = starts(&s, 0.2);
    assert_eq!(t.len(), 8, "{t:?}");
    for w in t.windows(2) {
        assert!((w[1] - w[0] - 0.25).abs() < 0.012, "{t:?}");
    }
    // With swing, every second step comes later.
    let mut r = plain().with(RUN, 1.0).with(RATE_, 4.0).with(GATE, 0.4).with(COUNT, 16.0).with(SWING, 0.6);
    r.run.ctx.tempo = 120.0;
    let s = r.play(&[(0.1, on(60, 0.8)), (1.05, off(60))], 1.3, None);
    let t = starts(&s, 0.2);
    assert!(t.len() >= 6, "{t:?}");
    assert!((t[1] - t[0] - 0.125 * 1.3).abs() < 0.014 && (t[2] - t[0] - 0.25).abs() < 0.014, "{t:?}");
}

#[test]
fn stutters_repeat_as_often_as_asked() {
    let mut r = plain().with(STUTTER, 5.0).with(TIMES, 4.0).with(HELD, 1.0).with(LENGTH, 0.03).with(RELEASE, 0.01);
    says(&r, "ta");
    r.run.ctx.tempo = 120.0;
    let s = r.play(&[(0.05, on(57, 0.9)), (0.1, off(57))], 1.6, None);
    let t = starts(&s, 0.12);
    assert_eq!(t.len(), 5, "{t:?}");
    assert!((t[4] - t[0] - 0.5).abs() < 0.02, "{t:?}");
}

#[test]
fn a_word_runs_to_its_end_alone_and_stops() {
    let r = plain().with(HELD, 1.0).with(LENGTH, 0.2).with(RELEASE, 0.03);
    says(&r, "hey");
    let mut r = r;
    let s = r.play(&[(0.0, on(57, 0.8)), (0.02, off(57))], 1.4, None);
    assert!(s.cut(0.1, 0.3).rms() > 0.01, "the word is cut off");
    assert!(s.cut(1.1, 1.4).rms() < 1e-4, "the word never ends");
}

#[test]
fn two_hundred_people_are_as_loud_as_one() {
    let level = |people: f32| {
        let mut r = plain().with(PEOPLE, people).with(APART, 0.4).with(LATE, 0.2).with(UNLIKE, 0.6);
        20.0 * r.note(57, 0.7, 1.2, 1.2).cut(0.4, 1.2).rms().log10()
    };
    let one = level(1.0);
    for n in [2.0, 6.0, 24.0, 60.0, 200.0] {
        let d = level(n) - one;
        assert!(d.abs() < 4.0, "{n} people: {d:.1} dB");
    }
}

#[test]
fn chords_get_a_harmony_and_men_an_octave() {
    let mut r = plain().with(HARMONY, 3.0);
    let s = r.note(60, 0.7, 1.0, 1.0).cut(0.3, 0.95);
    for semis in [0.0, 4.0, 7.0] {
        assert!(s.tone(wright_dsp::hz(60.0 + semis)) > -50.0, "{semis}");
    }
    let mut r = plain().with(LOW, 1.0);
    let s = r.note(60, 0.7, 1.0, 1.0).cut(0.3, 0.95);
    assert!(s.tone(wright_dsp::hz(48.0)) > -50.0);
}

#[test]
fn every_key_says_its_own_word() {
    let bright = |key: u8| {
        let r = plain().with(KEYS, 1.0).with(HOME, 50.0);
        says(&r, "u i u i");
        let mut r = r;
        r.note(key, 0.7, 0.8, 0.8).cut(0.3, 0.75)
    };
    let (u, i) = (bright(36), bright(37));
    assert!(i.brightness() > 1.3 * u.brightness(), "{} {}", i.brightness(), u.brightness());
    let wanted = wright_dsp::hz(50.0);
    for s in [u, i] {
        assert!((1200.0 * (s.pitch_near(wanted) / wanted).log2()).abs() < 8.0, "the pitch follows the keys");
    }
}

#[test]
fn a_joined_voice_slides_and_goes_back() {
    let mut r = plain().with(HANDS_, 2.0).with(SLIDE, 0.05);
    let s = r.play(&[(0.0, on(57, 0.8)), (0.6, on(64, 0.8)), (1.2, off(64)), (1.8, off(57))], 2.0, None);
    for (from, to, key) in [(0.2, 0.55, 57.0), (0.75, 1.15, 64.0), (1.35, 1.75, 57.0)] {
        let wanted = wright_dsp::hz(key);
        let cents = 1200.0 * (s.cut(from, to).pitch_near(wanted) / wanted).log2();
        assert!(cents.abs() < 8.0, "{key}: {cents}");
    }
}

#[test]
fn nothing_is_left_after_every_sound() {
    for p in (SPEC.presets)() {
        let mut r = Rig::new(&SPEC, RATE).preset(&p.name);
        for c in wright_core::common::FOR_EFFECTS..wright_core::common::FOR_EFFECTS + 60 {
            if let Some(d) = r.run.defs.get(SPEC.defs.len() + c)
                && matches!(d.id, "delay" | "reverb" | "chorus" | "phaser")
            {
                r.run.set_plain(SPEC.defs.len() + c, 0.0);
            }
        }
        // Below the middle C one sound only chooses its words.
        let s = r.play(&[(0.0, on(62, 0.8)), (0.6, off(62))], 14.0, None);
        assert!(s.cut(0.0, 1.0).rms() > 0.003, "{} is silent", p.name);
        let left = s.cut(13.0, 14.0).rms();
        assert!(left < 2e-4, "{}: {left} is left", p.name);
    }
}

#[test]
fn clicked_words_are_said() {
    let r = plain().with(NEXT_, 1.0);
    says(&r, "u i");
    let mut r = r;
    let first = r.note(50, 0.7, 0.6, 0.8).cut(0.3, 0.55).brightness();
    r.shared.set_array("ask", vec![1.0, 1.0]);
    let second = r.note(50, 0.7, 0.6, 0.8).cut(0.3, 0.55).brightness();
    assert!(second > 1.3 * first, "{first} {second}");
}

const RATE_: P = P::RATE;

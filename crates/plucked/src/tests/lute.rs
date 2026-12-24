//! What Lutewright promises.

use crate::lute::{P, SPEC, instruments::LUTES, rolls, scales};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;

fn dry() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(P::ROOM, 0.0)
        .with(P::HUMAN, 0.0)
        .with(P::SCRATCH, 0.0)
        .with(P::STRIKE, 0.0)
        .with(P::PAIRS, 0.0)
        .with(P::TARAF, 0.0)
        .with(P::BUZZ, -1.0)
}

fn lute(name: &str) -> f32 {
    LUTES.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no {name}")) as f32
}

fn scale(name: &str) -> f32 {
    scales::SCALES.iter().position(|s| s.0 == name).unwrap_or_else(|| panic!("no {name}")) as f32 + 1.0
}

fn hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

fn cents(s: &Sound, key: f32) -> f32 {
    1200.0 * (s.pitch_near(hz(key)) / hz(key)).log2()
}

fn on(t: f32, key: u8, vel: f32) -> (f32, Event) {
    (t, Event::On { key, ch: 0, vel })
}

fn off(t: f32, key: u8) -> (f32, Event) {
    (t, Event::Off { key, ch: 0, vel: 0.5 })
}

#[test]
fn passes_the_check() {
    check(&SPEC);
}

#[test]
fn every_instrument_is_in_tune() {
    let mut worst = (0.0f32, String::new());
    let plain = scale("Twelve equal steps");
    for (k, l) in LUTES.iter().enumerate() {
        for key in [l.home - 5, l.home + 2, l.home + 9, l.home + 16] {
            let s = dry().with(P::LUTE, k as f32).with(P::SCALE, plain).note(key as u8, 0.5, 0.9, 0.9);
            let c = cents(&s.cut(0.06, 0.5), key as f32);
            if c.abs() > 3.0 {
                println!("{}, key {key}: {c:.2} cents", l.name);
            }
            if c.abs() > worst.0.abs() {
                worst = (c, format!("{}, key {key}", l.name));
            }
        }
    }
    println!("furthest off: {} cents ({})", worst.0, worst.1);
    assert!(worst.0.abs() < 6.0, "{worst:?}");
}

#[test]
fn quarter_tones_are_where_the_scale_has_them() {
    // The third of this scale lies between minor and major.
    let index = scale("Rast") as usize - 1;
    let steps = scales::SCALES[index].1;
    println!("{steps:?}");
    let third = steps[2];
    assert!((330.0..370.0).contains(&third));
    // With root C, the E on the keyboard sounds as the third of the scale.
    let rig = || dry().with(P::LUTE, lute("Oud")).with(P::SCALE, index as f32 + 1.0).with(P::KEY, 1.0);
    for key in [51u8, 52] {
        let (want, there) = scales::step_near(index, (key % 12) as usize);
        let s = rig().note(key, 0.5, 0.9, 0.9);
        let c = cents(&s.cut(0.06, 0.6), 48.0 + want / 100.0);
        println!("key {key}: {want:.0} cents wanted, {c:.1} off, in the scale: {there}");
        assert!(c.abs() < 5.0);
    }
    // The white keys climb the scale. The C next to the middle is the root, wherever the instrument has it.
    let mut one = rig();
    one.play(&[], 0.1, None);
    let home = one.run.ctx.shared.probe[20].get();
    let climbing = |key: u8| rig().with(P::LAYOUT, 1.0).note(key, 0.5, 0.9, 0.9).cut(0.06, 0.6);
    let up: Vec<f32> = [60u8, 62, 64, 65]
        .iter()
        .map(|k| {
            let s = climbing(*k);
            (0..=1150).map(|c| c as f32).max_by(|a, b| s.tone(hz(home + a / 100.0)).total_cmp(&s.tone(hz(home + b / 100.0)))).unwrap_or(0.0)
        })
        .collect();
    println!("white keys from C: {up:?}");
    for (a, b) in up.iter().zip(&steps[..4]) {
        assert!((a - b).abs() < 6.0, "{up:?} {steps:?}");
    }
}

#[test]
fn strings_below_ring_along_and_buzz_is_bright() {
    // After the note is stopped, only the strings below go on.
    let rest = |taraf: f32| {
        dry()
            .with(P::LUTE, lute("Sitar"))
            .with(P::TARAF, taraf)
            .with(P::RELEASE, 0.05)
            .play(&[on(0.0, 60, 0.9), off(0.6, 60)], 2.0, None)
            .cut(1.0, 1.8)
            .rms()
    };
    let (without, with) = (rest(0.0), rest(1.0));
    println!("left after the note: {:.1} dB without, {:.1} dB with strings below", wright_dsp::to_db(without), wright_dsp::to_db(with));
    assert!(with > 8.0 * without.max(1e-6) && with > 1e-3);
    let bright = |buzz: f32| dry().with(P::LUTE, lute("Sitar")).with(P::BUZZ, buzz).note(50, 0.8, 1.5, 1.5).cut(0.2, 1.0).brightness();
    let (plain, buzzing) = (bright(-1.0), bright(0.0));
    println!("brightness: {plain:.0} Hz without the flat bridge, {buzzing:.0} Hz with it");
    assert!(buzzing > 1.2 * plain);
}

#[test]
fn tremolo_keeps_a_note_alive() {
    let late = |tremolo: f32, rate: f32| {
        dry().with(P::LUTE, lute("Mandolin")).with(P::TREMOLO, tremolo).with(P::TREM_RATE, rate).note(76, 0.7, 2.6, 2.6).cut(2.0, 2.5).rms()
    };
    let (single, fast) = (late(0.0, 12.0), late(2.0, 12.0));
    println!("after two seconds: {:.1} dB plucked once, {:.1} dB with tremolo", wright_dsp::to_db(single), wright_dsp::to_db(fast));
    assert!(fast > 4.0 * single);
    // Count the strokes.
    let mut rig = dry().with(P::LUTE, lute("Mandolin")).with(P::TREMOLO, 2.0).with(P::TREM_RATE, 10.0);
    rig.play(&[on(0.0, 76, 0.8)], 0.5, None);
    let from = rig.run.ctx.shared.probe[26].get();
    rig.play(&[], 2.0, None);
    let n = rig.run.ctx.shared.probe[26].get() - from;
    println!("{n} strokes in two seconds at 10 Hz");
    assert!((18.0..=22.0).contains(&n));
}

#[test]
fn ornaments_touch_the_neighbour_in_the_scale() {
    // A trill over C in a scale with a small second goes to D flat, in major to D.
    let trill = |name: &str| {
        let s = dry()
            .with(P::LUTE, lute("Bouzouki, Greek"))
            .with(P::SCALE, scale(name))
            .with(P::KEY, 1.0)
            .with(P::ORNAMENT, 5.0)
            .with(P::ORN_OFTEN, 1.0)
            .with(P::ORN_SPEED, 6.0)
            .note(60, 0.8, 1.6, 1.6)
            .cut(0.05, 1.2);
        (s.tone(hz(60.0)), s.tone(hz(61.0)), s.tone(hz(62.0)))
    };
    let (small, large) = (trill("Hijaz"), trill("Major"));
    println!("Hijaz {small:.1?} dB, major {large:.1?} dB at C, D flat and D");
    assert!(small.1 > small.2 + 6.0 && large.2 > large.1 + 6.0);
}

#[test]
fn every_roll_sounds_on_the_instrument_it_was_made_for() {
    let mut silent = Vec::new();
    for (k, r) in rolls::ROLLS.iter().enumerate() {
        let name = r.0.split(':').next().unwrap_or("");
        let l = LUTES.iter().position(|l| l.name.starts_with(name)).unwrap_or(0);
        let home = LUTES[l].home as u8;
        let s = dry().with(P::LUTE, l as f32).with(P::MODE, 1.0).with(P::ROLL, k as f32).play(
            &[on(0.0, home, 0.8), on(0.0, home + 4, 0.8), on(0.0, home + 7, 0.8)],
            2.5,
            None,
        );
        if s.rms() < 1e-3 {
            silent.push(r.0);
        }
    }
    assert!(silent.is_empty(), "{silent:?}");
}

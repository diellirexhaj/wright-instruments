use crate::fret::{P, SPEC};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};
use wright_dsp::hz;

const RATE: f32 = 48_000.0;

fn dry() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(P::ROOM, 0.0)
        .with(P::DETUNE, 0.0)
        .with(P::HUMAN, 0.0)
        .with(P::SYMPATHY, 0.0)
        .with(P::SQUEAK, 0.0)
        .with(P::LIFT, 0.0)
}

fn on(t: f32, key: u8, vel: f32) -> (f32, Event) {
    (t, Event::On { key, ch: 0, vel })
}

fn off(t: f32, key: u8) -> (f32, Event) {
    (t, Event::Off { key, ch: 0, vel: 0.5 })
}

fn cents(s: &Sound, key: f32) -> f32 {
    let f = hz(key);
    1200.0 * (s.pitch_near(f) / f).log2()
}

#[test]
fn passes_the_check() {
    check(&SPEC);
}

#[test]
fn every_guitar_is_in_tune_from_the_lowest_to_the_highest_fret() {
    let mut worst = (0.0f32, String::new());
    for guitar in [0, 3, 5, 9, 11, 12, 16] {
        for key in (40..=84).step_by(4) {
            let s = dry().with(P::GUITAR, guitar as f32).with(P::ROUTE, if guitar > 10 { 2.0 } else { 1.0 }).note(key, 0.5, 1.6, 1.6);
            // Listens before the two directions of the swing, which lie up to two cents apart, have
            // drifted into opposite phase. Around that moment the tone has a hole in the middle
            // and a peak on each side, and the measurement picks one of those two peaks.
            let c = cents(&s.cut(0.1, 0.5), key as f32);
            if c.abs() > 1.5 {
                println!("guitar {guitar}, key {key}: {c:.2} cents");
            }
            if c.abs() > worst.0.abs() {
                worst = (c, format!("guitar {guitar}, key {key}"));
            }
        }
    }
    println!("furthest off: {} cents ({})", worst.0, worst.1);
    assert!(worst.0.abs() < 2.0, "{worst:?}");
}

#[test]
fn a_stroke_goes_from_the_bass_up_and_back() {
    // E major in the first position: 022100. Its notes are overtones of each other, so the test
    // asks the strings and does not listen for the notes.
    let strings = |auto: f32, events: &[(f32, Event)], seconds: f32| {
        let mut rig = dry().with(P::MODE, 1.0).with(P::SPREAD, 0.25).with(P::STROKE_TOUCH, 0.0).with(P::AUTO, auto);
        rig.play(events, seconds, None);
        [0, 1, 2, 3, 4, 5].map(|s| rig.run.ctx.shared.probe[s].get() > 1e-3)
    };
    let down = |seconds: f32| strings(1.0, &[on(0.0, 40, 0.8)], seconds);
    assert_eq!(down(0.08), [true, true, false, false, false, false]);
    assert_eq!(down(0.5), [true; 6]);
    let up = |seconds: f32| strings(0.0, &[on(0.0, 40, 0.8), on(0.1, 74, 1.0)], seconds);
    assert_eq!(up(0.09), [false; 6]);
    let first = up(0.16);
    assert!(first[5] && !first[1] && !first[0], "{first:?}");
}

#[test]
fn a_chord_sounds_with_the_notes_of_its_grip() {
    // One key is a major chord: C is x32010.
    let s = dry().with(P::MODE, 1.0).note(48, 0.8, 1.5, 1.5);
    let s = s.cut(0.2, 1.4);
    for key in [48.0, 52.0, 55.0, 60.0, 64.0] {
        assert!(s.tone(hz(key)) > -60.0, "{key} is missing: {}", s.tone(hz(key)));
    }
    for key in [49.0, 53.0, 58.0, 61.0] {
        assert!(s.tone(hz(key)) < s.tone(hz(60.0)) - 25.0, "{key} does not belong here");
    }
}

#[test]
fn palms_shorten_and_dead_strings_do_not_ring() {
    let fade = |switch: u8| {
        let s = dry().play(&[on(0.0, switch, 1.0), on(0.05, 45, 0.7)], 1.2, None);
        wright_dsp::to_db(s.cut(0.5, 0.7).rms()) - wright_dsp::to_db(s.cut(0.05, 0.25).rms())
    };
    let (open, palm, dead) = (fade(24), fade(25), fade(26));
    println!("after half a second: open {open:.1} dB, palm {palm:.1} dB, dead {dead:.1} dB");
    assert!(open > -14.0 && palm < open - 8.0 && dead < palm - 10.0);
}

#[test]
fn ties_do_not_pick_again_and_come_back() {
    let s = dry().play(&[on(0.0, 60, 0.8), on(0.7, 62, 0.6), off(1.4, 62), off(2.2, 60)], 2.4, None);
    let (a, b, c) = (cents(&s.cut(0.3, 0.65), 60.0), cents(&s.cut(0.85, 1.35), 62.0), cents(&s.cut(1.55, 2.1), 60.0));
    println!("60: {a:.1}, tied to 62: {b:.1}, back to 60: {c:.1} cents");
    assert!(a.abs() < 6.0 && b.abs() < 6.0 && c.abs() < 6.0);
    // The slide passes the frets on its way.
    let s = dry().with(P::LEGATO, 2.0).with(P::REACH, 12.0).with(P::GLIDE, 0.6).play(&[on(0.0, 57, 0.8), on(0.5, 64, 0.8)], 2.0, None);
    let end = cents(&s.cut(1.3, 1.9), 64.0);
    assert!(end.abs() < 6.0, "{end}");
}

#[test]
fn harmonics_have_the_pitch_of_the_key() {
    let s = dry().play(&[on(0.0, 27, 1.0), on(0.05, 64, 0.7)], 1.2, None);
    let c = cents(&s.cut(0.3, 1.1), 64.0);
    assert!(c.abs() < 5.0, "{c}");
}

fn strokes(tempo: f32, pace: f32) -> usize {
    let mut table = vec![0.0; 32];
    table[0] = 8.0; // a dead stroke on every beat
    let mut rig = dry().with(P::MODE, 2.0).with(P::GROOVE, 0.0).with(P::STEPS, 4.0).with(P::PACE, pace).with(P::SPREAD, 0.0);
    rig.run.ctx.shared.set_array("strokes", table);
    rig.run.ctx.tempo = tempo;
    let s = rig.play(&[on(0.0, 48, 0.8)], 4.0, None).mono();
    let blocks: Vec<f64> = s.chunks(960).map(|c| c.iter().map(|x| x * x).sum::<f64>().sqrt()).collect();
    let most = blocks.iter().fold(0f64, |a, x| a.max(*x));
    (1..blocks.len()).filter(|i| blocks[*i] > 0.35 * most && blocks[i - 1] < 0.12 * most).count() + (blocks[0] > 0.35 * most) as usize
}

#[test]
fn patterns_follow_the_tempo() {
    let (slow, fast, double) = (strokes(60.0, 1.0), strokes(150.0, 1.0), strokes(60.0, 2.0));
    println!("in four seconds: {slow} at 60, {fast} at 150, {double} at 60 with double pace");
    assert_eq!((slow, fast, double), (4, 10, 8));
}

#[test]
fn a_guitar_controller_plays_its_own_strings() {
    // The same note on two channels comes from two different strings, and only one of them bends.
    let mut rig = dry().with(P::MODE, 0.0).with(P::FROM, 1.0);
    let note = |t: f32, key: u8, ch: u8| (t, Event::On { key, ch, vel: 0.7 });
    let s = rig.play(&[note(0.0, 64, 0), note(0.0, 55, 2), (0.3, Event::Bend { ch: 2, semis: 1.0 })], 1.2, None).cut(0.6, 1.1);
    let strings = [0, 1, 2, 3, 4, 5].map(|s| rig.run.ctx.shared.probe[s].get() > 1e-3);
    assert_eq!(strings, [false, false, false, true, false, true]);
    println!(
        "E {:.1} dB, G {:.1} dB, G sharp and A flat {:.1} dB, A {:.1} dB",
        s.tone(hz(64.0)),
        s.tone(hz(55.0)),
        s.tone(hz(56.0)),
        s.tone(hz(57.0))
    );
    assert!(s.tone(hz(57.0)) > s.tone(hz(55.0)) + 10.0 && s.tone(hz(64.0)) > s.tone(hz(66.0)) + 10.0);
}

#[test]
fn every_string_can_be_set_alone() {
    let play = |table: &'static str, value: f32, key: u8| {
        let mut rig = dry();
        // Only the lowest string is changed, and played open.
        rig.run.ctx.shared.set_array(table, vec![value, 0.0, 0.0, 0.0, 0.0, 0.0]);
        rig.play(&[on(0.0, key, 0.8)], 2.5, None)
    };
    let plain = play("each_level", 0.0, 40);
    let loud = |s: &Sound| wright_dsp::to_db(s.cut(0.1, 0.6).rms());
    let quiet = play("each_level", -12.0, 40);
    assert!((loud(&plain) - loud(&quiet) - 12.0).abs() < 1.0, "{} {}", loud(&plain), loud(&quiet));
    let late = |s: &Sound| wright_dsp::to_db(s.cut(1.8, 2.4).rms()) - loud(s);
    let (short, long) = (play("each_ring", -1.0, 40), play("each_ring", 1.0, 40));
    assert!(late(&short) < late(&plain) - 6.0 && late(&long) > late(&plain) + 2.0, "{} {} {}", late(&short), late(&plain), late(&long));
    let (dark, bright) = (play("each_tone", -1.0, 40), play("each_tone", 1.0, 40));
    assert!(dark.brightness() < plain.brightness() && plain.brightness() < bright.brightness());
    // Another string does not notice, and a string tuned down reaches lower notes.
    let (a, b) = (play("each_level", 0.0, 64), play("each_level", -12.0, 64));
    assert!((loud(&a) - loud(&b)).abs() < 0.2);
    let deep = play("each_pitch", -5.0, 35);
    let hz = 440.0 * ((35.0 - 69.0) / 12.0f32).exp2();
    assert!((1200.0 * (deep.pitch_near(hz) / hz).log2()).abs() < 4.0);
}

/// Random settings can ask for a string of three samples. Its limits cross, and `clamp` used to
/// answer that by ending the music program (version 0.1.0).
#[test]
fn strings_too_short_to_exist_stay_calm() {
    use crate::parts::string::{Ears, Pluck, Set, Strand};
    for rate in [44_100.0f32, 48_000.0, 96_000.0] {
        for freq in [4_000.0, 12_000.0, 16_000.0, 30_000.0] {
            let mut s = Strand::new(rate, 30.0, 1);
            s.tune(&Set { freq, low: 4.0, high: 1.0, stiff: 0.001, apart: 2.0, longer: 1.5 });
            for edge in [0.0, 0.0002, 0.01] {
                s.pluck(&Pluck { level: 1.0, place: 0.1, edge, angle: 0.5, noise: 0.5, stop: 0.5 }, 0.0);
                let (mut out, mut coil) = ([0.0f32; 512], [0.0f32; 512]);
                s.process(None, &Ears { bridge: 1.0, ..Ears::default() }, &mut out, &mut coil);
                assert!(out.iter().chain(&coil).all(|x| x.is_finite() && x.abs() < 100.0), "{rate} {freq} {edge}");
            }
        }
    }
}

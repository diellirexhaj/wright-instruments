//! What Brasswright promises.

use super::P::*;
use super::SPEC;
use super::kinds::KINDS;
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

fn plain(kind: usize) -> Rig {
    Rig::new(&SPEC, 48_000.0).with(KIND, kind as f32).with(ROOM, 0.0).with(VIBRATO, 0.0).with(WILD, 0.0).with(FROM_, 1.0)
}

fn cents(s: &Sound, from: f32, to: f32, wanted: f32) -> f32 {
    1200.0 * (s.cut(from, to).pitch_near(wanted) / wanted).log2()
}

#[test]
fn everything_is_in_tune_over_its_range() {
    let mut worst = (0.0f32, String::new());
    for (k, kind) in KINDS.iter().enumerate() {
        for key in (kind.low..=kind.top).step_by(4) {
            let s = plain(k).note(key, 0.65, 1.2, 1.3);
            let off = cents(&s, 0.5, 1.15, wright_dsp::hz(key as f32));
            assert!(s.cut(0.6, 1.1).rms() > 0.004, "{} is silent at {key}", kind.name);
            if off.abs() > worst.0.abs() {
                worst = (off, format!("{} {key}", kind.name));
            }
        }
    }
    println!("furthest from its pitch: {:.1} cents at {}", worst.0, worst.1);
    assert!(worst.0.abs() < 5.0, "{} cents at {}", worst.0, worst.1);
}

/// Brass has more treble the louder it is: the tenth partial grows much more than the first.
#[test]
fn loud_brass_blares() {
    for kind in [0usize, 4, 7, 10] {
        let key = KINDS[kind].low + 12;
        let f = wright_dsp::hz(key as f32);
        let soft = plain(kind).note(key, 0.2, 1.2, 1.3).cut(0.5, 1.1);
        let loud = plain(kind).note(key, 1.0, 1.2, 1.3).cut(0.5, 1.1);
        let grows = |n: f32| loud.tone(f * n) - soft.tone(f * n);
        println!("{} from 0.2 to 1: first partial {:.0} dB louder, tenth {:.0} dB", KINDS[kind].name, grows(1.0), grows(10.0));
        assert!(grows(10.0) > grows(1.0) + 15.0, "{}", KINDS[kind].name);
    }
}

/// Measured on a real trombone (University of New South Wales, "Brass acoustics"): in a crescendo the
/// first partial grows by 8 dB, the ninth and those above by more than 45. The middle of the spectrum,
/// counted in partials, moves from about 4 to 11 or 12 (Campbell).
#[test]
fn a_trombone_grows_like_a_real_one() {
    let f = wright_dsp::hz(46.0);
    let at = |vel: f32| plain(4).note(46, vel, 1.2, 1.3).cut(0.5, 1.1);
    let (soft, loud) = (at(0.02), at(1.0));
    let grows = |n: f32| loud.tone(f * n) - soft.tone(f * n);
    let middle = |s: &Sound| {
        let all: Vec<(f32, f32)> = (1..=30).map(|n| (n as f32, 10f32.powf(s.tone(f * n as f32) / 20.0))).collect();
        all.iter().map(|(n, a)| n * a).sum::<f32>() / all.iter().map(|(_, a)| a).sum::<f32>()
    };
    println!(
        "trombone: first partial {:.0} dB louder, ninth {:.0} dB; middle from {:.1} to {:.1}",
        grows(1.0),
        grows(9.0),
        middle(&soft),
        middle(&loud)
    );
    assert!(grows(9.0) > grows(1.0) + 25.0);
    assert!((2.0..5.5).contains(&middle(&soft)) && (8.0..14.0).contains(&middle(&loud)));
}

#[test]
fn mutes_take_away_the_bottom_or_the_top() {
    // Without the air: `brightness` weighs every line of the spectrum alike, so that the hiss counts
    // twice as much as the tone (5900 Hz with it, 2900 Hz without). The tone is meant.
    let of = |mute: f32| plain(0).with(AIR, 0.0).with(MUTE_, mute).with(HAND, 1.0).note(60, 0.7, 1.0, 1.1).cut(0.4, 0.9);
    let open = of(0.0);
    println!(
        "LOOK open {} straight {} harmon {} bucket {}",
        open.brightness(),
        of(1.0).brightness(),
        of(3.0).brightness(),
        of(6.0).brightness()
    );
    assert!(of(1.0).brightness() > 1.25 * open.brightness(), "straight");
    assert!(of(3.0).brightness() > 1.25 * open.brightness(), "harmon");
    assert!(of(6.0).brightness() < 0.8 * open.brightness(), "bucket");
}

#[test]
fn falls_fall_and_doits_rise() {
    let bend = |ending: f32| {
        let s = plain(4).with(ENDING, ending).with(END_TIME, 1.5).note(60, 0.8, 0.6, 1.2);
        let f = wright_dsp::hz(60.0);
        let near = |g: f32| (0..12).map(|k| s.cut(0.78, 0.90).tone(g * 2f32.powf((k as f32 - 6.0) / 24.0))).fold(f32::MIN, f32::max);
        (near(f * 0.80), near(f), near(f * 1.25))
    };
    let (low, _, high) = bend(1.0);
    assert!(low > high + 6.0, "a fall goes down: {low} {high}");
    let (low, _, high) = bend(3.0);
    assert!(high > low + 3.0, "a doit goes up: {low} {high}");
}

#[test]
fn the_pattern_plays_in_time() {
    let mut rig = Rig::new(&SPEC, 48_000.0).with(GROUP, 1.0).with(RIFF, 1.0).with(ROOM, 0.0).with(TIMING, 0.0).with(VOICES_, 0.0);
    rig.shared.set_array("riff", vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    let s = rig.play(&[(0.0, Event::On { key: 60, ch: 0, vel: 0.8 })], 2.0, None);
    // At 120 beats per minute a hit comes every half second.
    for k in 0..3 {
        let at = 0.5 * k as f32;
        assert!(s.cut(at + 0.04, at + 0.12).rms() > 4.0 * s.cut(at + 0.38, at + 0.49).rms(), "{k}");
    }
}

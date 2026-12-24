//! What Squeezewright promises.

use super::P::*;
use super::reeds::BUILDS;
use super::{SPEC, WIND, sounds};
use wright_core::Event;
use wright_core::harness::{Rig, check};

/// One rank with steady wind and nothing around it.
fn plain(model: usize) -> Rig {
    let quiet = [TOUCH, PHRASE, TURN, AGE, AIR, CLACK, CREAK, VIB_DEEP, DROP, AMP, CHAMBER];
    quiet.iter().fold(Rig::new(&SPEC, 48_000.0), |r, p| r.with(*p, 0.0)).with(MODEL, model as f32).with(REGISTER, 2.0).with(PRESS, 0.8)
}

fn on(key: u8) -> Event {
    Event::On { key, ch: 0, vel: 0.8 }
}

fn cents(got: f32, wanted: f32) -> f32 {
    1200.0 * (got / wanted).log2()
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!(sounds::all().len() >= 60);
}

#[test]
fn every_instrument_is_in_tune() {
    for (k, build) in BUILDS.iter().enumerate() {
        for key in [48u8, 60, 79] {
            let f = wright_dsp::hz(key as f32);
            let off = cents(plain(k).note(key, 0.8, 1.6, 1.6).cut(0.5, 1.5).pitch_near(f), f);
            assert!(off.abs() < 5.0, "{} at key {key}: {off:.1} cents", build.name);
        }
    }
}

#[test]
fn registers_open_their_ranks() {
    let f = wright_dsp::hz(60.0);
    let s = |register: f32| plain(0).with(REGISTER, register).with(OCTAVE, 0.0).note(60, 0.8, 1.2, 1.2).cut(0.5, 1.1);
    // Bassoon sounds an octave lower, piccolo an octave higher than clarinet.
    assert!(s(1.0).tone(0.5 * f) > s(2.0).tone(0.5 * f) + 40.0);
    assert!(s(2.0).tone(f) > s(3.0).tone(f) + 40.0);
}

#[test]
fn the_tremolo_beats_as_fast_as_it_should() {
    // 20 cents at A4 are 5.1 beats in a second.
    let s = plain(0).with(REGISTER, 7.0).with(MUSETTE, 20.0).with(EVEN, 0.0).note(69, 0.8, 3.2, 3.2);
    let parts: Vec<f32> = (0..250).map(|k| s.cut(0.6 + 0.01 * k as f32, 0.61 + 0.01 * k as f32).tone(440.0 * 1.0058)).collect();
    let middle = parts.iter().sum::<f32>() / parts.len() as f32;
    let ups = parts.windows(2).filter(|w| w[0] < middle && w[1] >= middle).count() as f32 / 2.5;
    assert!((3.9..6.3).contains(&ups), "{ups} beats a second");
}

#[test]
fn wind_makes_steel_louder_and_brighter() {
    let s = |press: f32| plain(0).with(PRESS, press).note(60, 0.8, 1.2, 1.2).cut(0.6, 1.1);
    let (soft, loud) = (s(0.25), s(1.0));
    assert!(
        loud.rms() > 2.0 * soft.rms() && loud.brightness() > 1.15 * soft.brightness(),
        "{} {} {} {}",
        soft.rms(),
        loud.rms(),
        soft.brightness(),
        loud.brightness()
    );
}

#[test]
fn strong_wind_pulls_the_pitch_down() {
    let f = wright_dsp::hz(48.0);
    let s = |press: f32| plain(2).with(DROP, 4.0).with(PRESS, press).note(48, 0.8, 1.6, 1.6).cut(0.6, 1.5).pitch_near(f);
    assert!(cents(s(1.0), s(0.3)) < -8.0);
}

#[test]
fn a_scoop_slides_up_to_the_note() {
    let f = wright_dsp::hz(72.0);
    let s = plain(7).with(SCOOP, 200.0).with(SCOOP_TIME, 0.15).note(72, 1.0, 1.5, 1.5);
    let (first, last) = (s.cut(0.05, 0.10).pitch_near(f * 0.93), s.cut(1.0, 1.4).pitch_near(f));
    assert!(cents(first, f) < -50.0 && cents(last, f).abs() < 6.0, "{} {}", cents(first, f), cents(last, f));
}

#[test]
fn the_shake_has_its_strokes() {
    // Two strokes on sixteenths at 120 make eight gaps in a second.
    let s = plain(0).with(SHAKE, 1.0).with(SHAKE_STEP, 2.0).with(SHAKE_DEEP, 1.0).note(72, 0.8, 2.4, 2.4);
    let parts: Vec<f32> = (0..400).map(|k| s.cut(0.3 + 0.005 * k as f32, 0.305 + 0.005 * k as f32).rms()).collect();
    let middle = parts.iter().sum::<f32>() / parts.len() as f32;
    let ups = parts.windows(2).filter(|w| w[0] < middle * 0.7 && w[1] >= middle * 0.7).count();
    assert!((14..=18).contains(&ups), "{ups} strokes in two seconds");
}

#[test]
fn a_held_chord_starts_the_waltz() {
    let mut rig = plain(0).with(LEFT, 3.0).with(RHYTHM, 1.0).with(SPLIT, 60.0);
    let s = rig.play(&[(0.0, on(48)), (0.0, on(52)), (0.0, on(55))], 1.6, None);
    // Bass C on the first beat, the chord on the second and the third (120 quarters a minute).
    let (first, second) = (s.cut(0.15, 0.35), s.cut(0.53, 0.63));
    let (bass, chord) = (wright_dsp::hz(36.0), wright_dsp::hz(64.0));
    assert!(first.tone(bass) > second.tone(bass) + 12.0, "{} {}", first.tone(bass), second.tone(bass));
    assert!(second.tone(chord) > first.tone(chord) + 6.0, "{} {}", second.tone(chord), first.tone(chord));
}

#[test]
fn legato_plays_one_note_and_goes_back() {
    let (low, high) = (wright_dsp::hz(60.0), wright_dsp::hz(66.0));
    let s = plain(8).with(LEGATO, 1.0).play(&[(0.0, on(60)), (0.5, on(66)), (1.0, Event::Off { key: 66, ch: 0, vel: 0.5 })], 1.6, None);
    let (one, two, three) = (s.cut(0.3, 0.5), s.cut(0.75, 1.0), s.cut(1.3, 1.6));
    assert!(one.tone(low) > one.tone(high) + 25.0 && two.tone(high) > two.tone(low) + 25.0 && three.tone(low) > three.tone(high) + 25.0);
}

#[test]
fn drones_sound_while_a_key_is_held() {
    let f = wright_dsp::hz(48.0);
    let s = plain(12).with(DRONE, 1.0).with(DRONE_KEY, 48.0).with(D_LEVEL, 0.0).note(79, 0.8, 1.0, 2.0);
    assert!(s.cut(0.4, 0.9).tone(f) > s.cut(1.6, 1.9).tone(f) + 40.0);
}

#[test]
fn the_foot_can_move_the_bellows() {
    let mut rig = plain(13).with(SOURCE, 1.0);
    rig.play(&[(0.0, Event::Cc { ch: 0, cc: 11, value: 0.1 }), (0.0, on(60))], 0.8, None);
    let little = rig.shared.probe[WIND].get();
    rig.play(&[(0.0, Event::Cc { ch: 0, cc: 11, value: 1.0 })], 0.8, None);
    let much = rig.shared.probe[WIND].get();
    assert!(little < 0.15 && much > 0.7, "{little} {much}");
}

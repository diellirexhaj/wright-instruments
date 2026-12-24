//! What a cloud must be able to do, measured.

use super::source::number;
use super::{CHORDS, P, SCALES, SPEC, Y, cloud_at, env_at};
use crate::kit::env::E;
use crate::tests::{cents, dirt};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};
use wright_dsp::{hz, to_db};

fn a(y: Y) -> usize {
    cloud_at(0) + y as usize
}

/// One dry cloud that starts and ends at once.
fn bare(source: &str) -> Rig {
    let rig = Rig::new(&SPEC, 48_000.0)
        .with(a(Y::SOURCE), number(source))
        .with(a(Y::DETUNE), 0.0)
        .with(a(Y::SPREAD), 0.0)
        .with(a(Y::SPRAY), 0.0)
        .with(P::BALANCE, -1.0)
        .with(P::SKY, 0.0)
        .with(P::BLUR, 0.0)
        .with(P::W_PLACE, 0.0)
        .with(P::TOUCH, 0.0)
        .with(env_at(0) + E::ATTACK as usize, 0.002)
        .with(env_at(0) + E::SUSTAIN as usize, 1.0)
        .with(env_at(0) + E::RELEASE as usize, 0.05);
    settle(rig)
}

/// The sources are made by the side; a first silent moment lets them arrive.
fn settle(mut rig: Rig) -> Rig {
    let _ = rig.play(&[], 0.1, None);
    rig
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!((SPEC.presets)().len() >= 60);
}

#[test]
fn it_is_in_tune() {
    // A place where the key ranges meet is among them.
    // A grain of 0.8 s is 2.5 Hz wide, and the grains meet with phases of chance. In three seconds
    // the highest line stands anywhere on this hill: 8 cents off at key 31, while 40 seconds of the
    // same sound are 0.4 cents off. So a note has to be heard for long, and the middle of the mean
    // spectrum counts. Low keys get longer grains, which are narrower.
    for (key, size, long) in
        [(31u8, 2.4, 40.0), (45, 2.4, 40.0), (51, 0.8, 20.0), (52, 0.8, 20.0), (69, 0.8, 12.0), (87, 0.8, 6.0), (100, 0.8, 6.0)]
    {
        let f = hz(key as f32);
        let s = bare("Glass harp").with(a(Y::SIZE), size).with(a(Y::DENSITY), 12.0).note(key, 0.8, long, long).cut(0.5, long);
        let pieces: Vec<_> = (0..((long - 3.5) / 1.5) as usize + 1).map(|k| s.cut(1.5 * k as f32, 1.5 * k as f32 + 3.0)).collect();
        let (mut sum, mut all) = (0.0, 0.0);
        for h in (-12..=12).map(|k| f + 0.25 * k as f32) {
            let p: f32 = pieces.iter().map(|s| 10f32.powf(s.tone(h) / 10.0)).sum();
            sum += (h - f) * p;
            all += p;
        }
        let got = cents(f + sum / all, f);
        println!("LOOK key {key}: {got:.2} cents");
        assert!(got.abs() < 3.0, "key {key}: {got:.2} cents");
    }
}

#[test]
fn high_notes_do_not_fold_back() {
    // Between two key ranges, where the sound is read fastest. A pad is as wide as its detuning,
    // so only what stands far from every partial counts.
    let f = hz(87.0);
    let s = bare("Glowing wires").with(a(Y::SIZE), 1.0).with(a(Y::DENSITY), 14.0).note(87, 0.8, 3.0, 3.0).cut(0.5, 2.9);
    let low = (60..(0.8 * f) as i32).step_by(20).map(|h| s.tone(h as f32)).fold(-200f32, f32::max);
    // The wires glow in their overtones and hardly in the note itself, so the whole sound is what
    // has to be compared.
    let all = to_db(s.rms());
    assert!(low < all - 60.0, "something at {low:.1} dB below the note, the sound has {all:.1} dB");
    assert!(dirt(&s, f).is_finite());
}

#[test]
fn the_number_of_grains_does_not_change_the_loudness() {
    let level = |size: f32, density: f32| {
        to_db(
            bare("Slow strings")
                .with(a(Y::SIZE), size)
                .with(a(Y::DENSITY), density)
                .with(a(Y::SPRAY), 0.5)
                .note(57, 0.8, 2.5, 2.5)
                .cut(0.8, 2.5)
                .rms(),
        )
    };
    let base = level(0.3, 24.0);
    for (size, density) in [(0.1, 40.0), (0.1, 120.0), (0.6, 12.0), (1.5, 12.0), (0.05, 100.0)] {
        let got = level(size, density);
        assert!((got - base).abs() < 4.5, "size {size}, {density} grains: {got:.1} instead of {base:.1} dB");
    }
}

#[test]
fn grains_come_in_time() {
    // Eighths at 120 beats are a quarter of a second apart.
    let s = bare("Hollow squares")
        .with(a(Y::SYNC), crate::kit::sound::sync("1/8"))
        .with(a(Y::JITTER), 0.0)
        .with(a(Y::SIZE), 0.05)
        .with(a(Y::SHAPE), 2.0)
        .note(57, 0.8, 2.0, 2.0);
    for k in 0..7 {
        let t = 0.25 * k as f32;
        let (on, off) = (s.cut(t + 0.01, t + 0.04).rms(), s.cut(t + 0.08, t + 0.24).rms());
        assert!(on > 30.0 * off, "eighth {k}: {on} {off}");
    }
}

#[test]
fn scattered_pitches_stay_in_the_scale() {
    // Only notes of C minor around the played C may sound.
    let minor = SCALES.iter().position(|s| *s == "Minor").unwrap_or(0) as f32;
    let s = bare("Soft sines")
        .with(P::SCALE, minor)
        .with(a(Y::SCATTER), 12.0)
        .with(a(Y::OFTEN), 1.0)
        .with(a(Y::SIZE), 0.4)
        .with(a(Y::DENSITY), 30.0)
        .with(a(Y::PLACE), 0.75)
        .note(72, 0.8, 6.0, 6.0)
        .cut(0.2, 5.9);
    let level = |n: i32| s.tone(hz(n as f32));
    let mean = |list: &[i32]| list.iter().map(|n| 10f32.powf(level(72 + n) / 20.0)).sum::<f32>() / list.len() as f32;
    let (inside, outside) = (mean(&[2, 3, 5, 7, 8, 10]), mean(&[1, 4, 6, 9, 11]));
    assert!(inside > 6.0 * outside, "{inside} {outside}");
}

#[test]
fn a_frozen_cloud_keeps_its_place() {
    // The strings get brighter on their way. Without travel they must not.
    let bright = |speed: f32, freeze: f32| {
        let s = bare("Warm saws").with(a(Y::PLACE), 0.0).with(a(Y::SPEED), speed).with(P::FREEZE, freeze).note(48, 0.8, 3.0, 3.0);
        s.cut(2.3, 2.9).brightness() / s.cut(0.3, 0.9).brightness()
    };
    let (moves, stays) = (bright(0.5, 0.0), bright(0.5, 1.0));
    assert!((stays - 1.0).abs() < 0.15, "it moves: {stays}");
    assert!((moves - 1.0).abs() > 0.4, "it does not move: {moves}");
}

#[test]
fn drones_go_on_without_hands() {
    let fifth = CHORDS.iter().position(|c| c.0 == "Fifth").unwrap_or(0) as f32;
    let mut rig = bare("Soft sines").with(P::D_CHORD, fifth).with(P::D_WANDER, 0.0).with(P::D_KEY, 48.0).with(P::DRONE, 2.0);
    let s = rig.play(&[], 2.0, None).cut(1.0, 2.0);
    for n in [48.0, 55.0, 60.0] {
        assert!(s.tone(hz(n)) > s.tone(hz(n + 1.0)) + 20.0, "note {n}");
    }
    // Kept keys sound until others come.
    let mut rig = bare("Soft sines").with(P::DRONE, 1.0);
    let on = |t: f32, key: u8| (t, Event::On { key, ch: 0, vel: 0.8 });
    let off = |t: f32, key: u8| (t, Event::Off { key, ch: 0, vel: 0.0 });
    let s = rig.play(&[on(0.0, 60), off(0.3, 60), on(1.5, 65), off(1.8, 65)], 3.2, None);
    let (held, kept) = (s.cut(0.1, 0.3).rms(), s.cut(0.8, 1.4).rms());
    assert!(kept > 0.5 * held && held > 1e-3, "{held} with the key, {kept} without");
    assert!(s.cut(2.2, 3.1).tone(hz(65.0)) > s.cut(2.2, 3.1).tone(hz(60.0)) + 25.0, "the old note stays");
}

#[test]
fn the_blur_and_the_sky_go_on_and_end() {
    for (p, time) in [(P::BLUR, P::B_TIME), (P::SKY, P::S_DECAY)] {
        let tail = |seconds: f32| {
            let mut rig = bare("Warm saws").with(p, 1.0).with(time, seconds);
            let s = rig.note(60, 0.8, 0.5, 4.0);
            to_db(s.cut(1.2, 1.6).rms()) - to_db(s.cut(3.4, 3.9).rms())
        };
        let (short, long) = (tail(1.0), tail(8.0));
        assert!(long < 0.5 * short && long > 0.0, "{short} {long}");
    }
}

#[test]
fn the_climbing_sky_stays_calm() {
    // Everything at its end for a long time: it must not grow without limit.
    let mut rig = bare("Warm saws").with(P::SKY, 1.0).with(P::S_DECAY, 60.0).with(P::SHIMMER, 1.0).with(P::S_TONE, 1.0);
    let s: Sound = rig.note(60, 1.0, 8.0, 20.0);
    assert!(s.is_finite() && s.peak() < 4.0, "peak {}", s.peak());
    let up = |f: f32| s.cut(6.0, 8.0).tone(f);
    // Octaves above the note, which the saw alone would have far below.
    assert!(up(hz(84.0)) > up(hz(60.0)) - 45.0);
}

#[test]
fn a_recording_can_be_played() {
    // Two seconds of a tone of 440 Hz, as if it had been loaded.
    let mut raw = vec![48_000.0];
    for k in 0..96_000 {
        let x = 0.5 * (std::f32::consts::TAU * 440.0 * k as f32 / 48_000.0).sin();
        raw.extend([x, x]);
    }
    let rig = bare("Your recording 1");
    rig.shared.set_array(super::source::OWN[0], raw);
    let mut rig = settle(rig);
    let s = rig.note(67, 0.8, 1.5, 1.5);
    let f = 440.0 * 2f32.powf(7.0 / 12.0);
    let got = cents(s.cut(0.3, 1.4).pitch_near(f), f);
    assert!(got.abs() < 6.0, "{got:.2} cents, {} dB", to_db(s.rms()));
}

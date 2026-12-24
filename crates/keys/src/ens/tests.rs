//! What Ensemblewright promises.

use super::P::*;
use super::{CHIP, LINES, SPEC, chip_cents, sounds};
use wright_core::Event;
use wright_core::harness::{Rig, check};

/// One section, no ensemble, no drift, tempered.
fn plain(section: usize) -> Rig {
    let quiet = [ENS, STAIRS, MASTER, DRIFT, ON_VIOLA, ON_VIOLIN, S_LEVEL];
    quiet
        .iter()
        .fold(Rig::new(&SPEC, 48_000.0), |r, p| r.with(*p, 0.0))
        .with(ON_BASS as usize + section, 1.0)
        .with(ATTACK, 0.01)
        .with(RELEASE, 0.1)
}

fn on(key: u8) -> Event {
    Event::On { key, ch: 0, vel: 0.8 }
}

fn off(key: u8) -> Event {
    Event::Off { key, ch: 0, vel: 0.5 }
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!(sounds::all().len() >= 60);
}

#[test]
fn the_sections_have_their_feet() {
    let f = wright_dsp::hz(60.0);
    for (section, ratio) in [(0, 0.5f32), (1, 1.0), (2, 1.0), (3, 2.0), (4, 1.0), (5, 1.0), (6, 1.0), (7, 1.0), (8, 1.0)] {
        let s = plain(section).note(60, 0.8, 1.2, 1.2).cut(0.3, 1.1);
        let got = s.pitch_near(f * ratio);
        assert!((1200.0 * (got / (f * ratio)).log2()).abs() < 4.0, "section {section}: {got}");
        if ratio >= 1.0 {
            assert!(s.tone(f * ratio) > s.tone(f * ratio * 0.5) + 25.0, "section {section}");
        }
    }
}

#[test]
fn octaves_never_beat() {
    // Both notes come from the same oscillator, so their sum does not wander.
    let s = plain(2).with(DRIFT, 1.0).play(&[(0.0, on(48)), (0.0, on(60))], 4.0, None);
    let parts: Vec<f32> = (0..30).map(|k| s.cut(0.5 + 0.1 * k as f32, 0.6 + 0.1 * k as f32).tone(2.0 * wright_dsp::hz(48.0))).collect();
    let (low, high) = parts.iter().fold((999f32, -999f32), |(l, h), x| (l.min(*x), h.max(*x)));
    assert!(high - low < 1.0, "{low} {high}");
}

#[test]
fn the_chip_is_a_little_off() {
    assert_eq!(chip_cents(9), 0.0);
    let far = (0..12).map(|c| chip_cents(c).abs()).fold(0.0, f32::max);
    assert!((0.5..5.0).contains(&far), "{far} cents with {CHIP:?}");
    let f = wright_dsp::hz(72.0);
    let got = plain(3).with(MASTER, 1.0).note(60, 0.8, 1.5, 1.5).cut(0.3, 1.4).pitch_near(f);
    let cents = 1200.0 * (got / f).log2();
    assert!((cents - chip_cents(0)).abs() < 0.8, "{cents} instead of {}", chip_cents(0));
}

#[test]
fn three_lines_run_a_third_of_a_turn_apart() {
    let mut rig = plain(2).with(ENS, 2.0).with(ENS_SLOW, 1.0).with(ENS_FAST, 0.0).with(SLOW_HZ, 0.5);
    rig.play(&[(0.0, on(60))], 0.2, None);
    let mut most = [0f32; 3];
    for _ in 0..40 {
        rig.play(&[], 0.05, None);
        let d: [f32; 3] = std::array::from_fn(|k| rig.shared.probe[LINES + k].get());
        // Three sines a third apart always add up to nothing.
        assert!((d.iter().sum::<f32>() - 1.5).abs() < 0.03, "{d:?}");
        for (m, x) in most.iter_mut().zip(d) {
            *m = m.max(x);
        }
    }
    assert!(most.iter().all(|m| *m > 0.85), "{most:?}");
}

#[test]
fn the_ensemble_moves_and_is_wide() {
    let s = plain(2).with(ENS, 2.0).note(69, 0.8, 3.0, 3.0);
    let parts: Vec<f32> = (0..50).map(|k| s.cut(0.4 + 0.05 * k as f32, 0.45 + 0.05 * k as f32).tone(440.0)).collect();
    let (low, high) = parts.iter().fold((999f32, -999f32), |(l, h), x| (l.min(*x), h.max(*x)));
    assert!(high - low > 6.0, "{low} {high}");
    let c = s.cut(0.4, 2.9);
    let (mut both, mut side) = (0.0, 0.0);
    for (l, r) in c.l.iter().zip(&c.r) {
        both += (l + r) * (l + r);
        side += (l - r) * (l - r);
    }
    assert!(side > 0.08 * both, "{side} of {both}");
}

#[test]
fn keys_can_share_one_envelope() {
    // A second key comes in at once when the shared envelope is already open.
    let late = |mode: f32| {
        let s = plain(2).with(KEYING, mode).with(ATTACK, 2.0).play(&[(0.0, on(48)), (2.0, on(67))], 2.4, None);
        s.cut(2.05, 2.15).tone(wright_dsp::hz(67.0)) - s.cut(2.05, 2.15).tone(wright_dsp::hz(48.0))
    };
    assert!(late(1.0) > late(0.0) + 6.0, "{} {}", late(1.0), late(0.0));
}

#[test]
fn vowels_have_their_formants() {
    let s = |vowel: f32| plain(6).with(VOWEL, vowel).note(45, 0.8, 1.0, 1.0).cut(0.3, 0.9);
    // The second formant of ee lies above two kilohertz, that of oo below one.
    let f = wright_dsp::hz(45.0);
    let (high, low) = (f * 20.0, f * 7.0);
    let (ee, oo) = (s(4.0), s(0.0));
    assert!(ee.tone(high) - ee.tone(low) > oo.tone(high) - oo.tone(low) + 8.0);
}

#[test]
fn the_arpeggio_walks_and_holds() {
    let rig = || {
        plain(2)
            .with(ON_VIOLA, 0.0)
            .with(S_LEVEL, 1.0)
            .with(S_CUT, 8000.0)
            .with(SR, 0.02)
            .with(E_SYNTH, 0.0)
            .with(PLAY, 1.0)
            .with(RATE, 2.0)
            .with(SPAN, 1.0)
            .with(GATE, 0.8)
    };
    // Eighths at 120: a quarter of a second for each note.
    let s = rig().play(&[(0.0, on(60)), (0.0, on(64)), (0.0, on(67))], 1.0, None);
    for (k, key) in [60.0f32, 64.0, 67.0].into_iter().enumerate() {
        let c = s.cut(0.05 + 0.25 * k as f32, 0.2 + 0.25 * k as f32);
        for other in [60.0f32, 64.0, 67.0].into_iter().filter(|o| *o != key) {
            assert!(c.tone(wright_dsp::hz(key)) > c.tone(wright_dsp::hz(other)) + 12.0, "step {k}");
        }
    }
    let keys = [(0.0, on(60)), (0.3, off(60))];
    let (free, held) = (rig().play(&keys, 2.0, None), rig().with(HOLD, 1.0).play(&keys, 2.0, None));
    assert!(free.cut(1.2, 2.0).rms() < 0.05 * held.cut(1.2, 2.0).rms());
}

#[test]
fn the_pulse_follows_its_steps() {
    let rig = plain(2).with(PULSE, 1.0).with(PULSE_RATE, 1.0).with(PULSE_SOFT, 0.0);
    let steps: Vec<f32> = (0..16).map(|k| (k % 2 == 0) as u8 as f32).collect();
    rig.shared.set_array(super::STEPS, steps);
    let mut rig = rig;
    // Quarters at 120: half a second on, half a second off.
    let s = rig.play(&[(0.0, on(60))], 2.0, None);
    assert!(s.cut(0.2, 0.45).rms() > 30.0 * s.cut(0.7, 0.95).rms() && s.cut(1.2, 1.45).rms() > 30.0 * s.cut(1.7, 1.95).rms());
}

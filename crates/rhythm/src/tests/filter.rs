use super::{hosted, largest_step, level};
use crate::curve::{self, at};
use crate::filter::{P, SPEC, cell::KINDS};
use crate::time::length;
use wright_core::Event;
use wright_core::harness::{Rig, check, noise, sine};

fn kind(name: &str) -> f32 {
    KINDS.iter().position(|k| *k == name).unwrap() as f32
}

fn rig(name: &str, cut: f32, res: f32) -> Rig {
    Rig::new(&SPEC, 48_000.0).with(P::A_KIND, kind(name)).with(P::A_CUT, cut).with(P::A_RES, res)
}

/// What the whole plugin does to one tone, in dB.
fn passes(rig: &mut Rig, f: f32) -> f32 {
    let x = sine(48_000.0, f, 0.05, 1.0);
    rig.play(&[], 1.0, Some(&x)).cut(0.4, 1.0).tone(f) - x.cut(0.4, 1.0).tone(f)
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

/// With both filters off only the promised latency is left.
#[test]
fn off_is_a_pure_delay_of_the_told_length() {
    let mut r = Rig::new(&SPEC, 48_000.0).with(P::A_ON, 0.0);
    let late = r.run.latency();
    let x = sine(48_000.0, 700.0, 0.4, 0.5);
    let y = r.play(&[], 0.5, Some(&x));
    let worst = (4000..20_000).map(|i| (y.l[i] - x.l[i - late]).abs()).fold(0.0, f32::max);
    assert!(late < 20 && worst < 0.01, "{worst} away after {late} samples");
}

#[test]
fn corners_slopes_and_notches_hold_in_the_whole_plugin() {
    let mut r = rig("Clean low 24", 1000.0, 0.0);
    let slope = passes(&mut r, 4000.0) - passes(&mut r, 8000.0);
    assert!((slope - 24.0).abs() < 1.5, "{slope}");
    let mut r = rig("Notch", 1000.0, 0.3);
    assert!(passes(&mut r, 1000.0) < -45.0, "{}", passes(&mut r, 1000.0));
    assert!(passes(&mut r, 3000.0) > -1.5);
    let mut r = rig("Notch row", 400.0, 0.3);
    for m in [1.0, 1.9, 3.4, 6.1] {
        assert!(passes(&mut r, 400.0 * m) < -40.0, "{m}");
    }
}

/// One cable from the keys at full amount plays the filter in tune.
#[test]
fn keys_play_the_filter() {
    for key in [48u8, 60, 67, 79] {
        let mut r = rig("Narrow band", 261.63, 1.0).with(P::K1_FROM, 7.0).with(P::K1_TO, 1.0).with(P::K1_AMOUNT, 1.0);
        let x = noise(48_000.0, 0.2, 2.5);
        let y = r.play(&[(0.0, Event::On { key, ch: 0, vel: 0.8 })], 2.5, Some(&x)).cut(0.5, 2.5);
        let f = 440.0 * ((key as f32 - 69.0) / 12.0).exp2();
        let here = y.tone(f);
        for side in [-2.0f32, 2.0] {
            let there = y.tone(f * (side / 12.0).exp2());
            assert!(here > there + 6.0, "key {key}: {here} dB there, {there} dB two half tones away");
        }
    }
}

/// A square curve on the level: its edges lie on the beat plus the latency.
#[test]
fn curves_and_steps_are_on_the_beat() {
    for tempo in [71.0f32, 128.0, 174.0] {
        for block in [48, 441, 1024] {
            for steps in [false, true] {
                let mut r = rig("Clean low 6", 20_000.0, 0.0)
                    .with(P::K1_FROM, if steps { 3.0 } else { 1.0 })
                    .with(P::K1_TO, 4.0)
                    .with(P::K1_AMOUNT, 0.5);
                r = r
                    .with(P::C1_LEN, length("1/8") as f32)
                    .with(P::ST_LEN, length("1/16") as f32)
                    .with(P::ST_COUNT, 2.0)
                    .with(P::ST_GLIDE, 0.0);
                r.shared.set_array("curve 1", curve::write(&[at(0.0, 1.0), at(0.5, 1.0), at(0.5, 0.0), at(1.0, 0.0)]));
                r.shared.set_array("steps", [1.0, -1.0].repeat(16));
                let late = r.run.latency() as f64;
                let out = hosted(&mut r, &level(48_000.0, 2.0), tempo, block, 3.0625, None);
                let (mut worst, mut edges) = (0f64, 0);
                for i in 500..out.l.len() - 1 {
                    if (out.l[i] < 0.5) != (out.l[i + 1] < 0.5) {
                        let beat = 3.0625 + (i as f64 - late) * tempo as f64 / 60.0 / 48_000.0;
                        let off = (beat * 4.0 - (beat * 4.0).round()) / 4.0 * 60.0 / tempo as f64 * 48_000.0;
                        worst = worst.max(off.abs());
                        edges += 1;
                    }
                }
                assert!(edges as f32 > 2.0 * tempo / 60.0 * 4.0 - 4.0, "{edges} edges");
                // The controls are read every 8 samples and rounded for 0.7 ms.
                assert!(worst < 48.0, "{tempo} beats, blocks of {block}, steps {steps}: {worst:.0} samples off");
            }
        }
    }
}

/// Hard steps on a low tone become ways. The largest swing of this tone is 0.8, controls are
/// rounded for 0.7 ms (34 samples), so no step may be larger than that share of it. Switching
/// fades for 128 samples; the swing is measured there, because some circuits are louder than the
/// tone. A click would be the whole swing at once.
#[test]
fn steps_and_switching_do_not_click() {
    let x = sine(48_000.0, 60.0, 0.4, 3.0);
    let own = largest_step(&x.l);
    for name in ["Clean low 24", "Ladder 24", "Diode 24", "Sallen-Key low", "Vowels", "Notch row"] {
        let mut r =
            rig(name, 900.0, 0.2).with(P::K1_FROM, 5.0).with(P::K1_TO, 1.0).with(P::K1_AMOUNT, 0.4).with(P::R_LEN, length("1/16") as f32);
        let y = r.play(&[], 3.0, Some(&x));
        assert!(largest_step(&y.l[4800..]) < own + 0.8 / 34.0, "{name}: {} against {own}", largest_step(&y.l[4800..]));
    }
    let mut r = rig("Clean low 24", 900.0, 0.2);
    r.play(&[], 0.5, Some(&x));
    for k in ["Ladder 24", "Comb", "Vowels", "Clean high 12"] {
        r = r.with(P::A_KIND, kind(k));
        let y = r.play(&[], 0.5, Some(&x)).l;
        let swing = 2.0 * y.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(largest_step(&y) < swing / 0.8 * own + swing / 128.0, "to {k}: {} of {swing}", largest_step(&y));
    }
}

/// The drive is loud, its mirrored tones are not.
#[test]
fn drive_does_not_fold_back() {
    let mut r = rig("Ladder 24", 20_000.0, 0.0).with(P::A_DRIVE, 0.6);
    let y = r.play(&[], 1.0, Some(&sine(48_000.0, 5000.0, 0.5, 1.0))).cut(0.3, 1.0);
    let main = y.tone(5000.0);
    // Third harmonic, and where the fifth, seventh and ninth would fold to.
    assert!(y.tone(15_000.0) > main - 40.0);
    for folded in [23_000.0, 13_000.0, 3000.0] {
        assert!(y.tone(folded) < main - 60.0, "{folded}: {} dB", y.tone(folded) - main);
    }
}

#[test]
fn the_border_leaves_no_hole() {
    let mut r = Rig::new(&SPEC, 48_000.0)
        .with(P::A_ON, 1.0)
        .with(P::A_KIND, kind("Bell"))
        .with(P::A_RES, 0.0)
        .with(P::ROUTE, 5.0)
        .with(P::SPLIT, 900.0);
    for f in [100.0, 500.0, 900.0, 1500.0, 6000.0] {
        let g = passes(&mut r, f);
        assert!(g.abs() < 0.3, "{f}: {g} dB");
    }
}

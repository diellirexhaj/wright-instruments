use super::{hosted, largest_step, level};
use crate::curve::{self, at};
use crate::pump::{P, SPEC, table};
use crate::time::length;
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check, noise, sine};

fn rig(curve: &str) -> Rig {
    let r = Rig::new(&SPEC, 48_000.0);
    r.shared.set_array(&table(0, 0), curve::table(curve));
    r
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

/// The gate opens and closes exactly on the grid, whatever the tempo and the block size are.
#[test]
fn edges_are_on_the_beat() {
    for tempo in [63.0f32, 120.0, 174.3] {
        for block in [32, 113, 512, 2048] {
            let mut r = rig("Half").with(P::B1_LEN, length("1/8") as f32).with(P::SMOOTH, 0.002);
            let out = hosted(&mut r, &level(48_000.0, 3.0), tempo, block, 7.125, None);
            let mut worst = 0f64;
            let mut edges = 0;
            for i in 200..out.l.len() - 1 {
                // Half of the way is the middle of an edge.
                let (a, b) = (out.l[i], out.l[i + 1]);
                if (a < 0.25) != (b < 0.25) {
                    let t = i as f64 + ((0.25 - a) / (b - a)) as f64;
                    let beat = 7.125 + t * tempo as f64 / 60.0 / 48_000.0;
                    let off = (beat * 4.0 - (beat * 4.0).round()) / 4.0 * 60.0 / tempo as f64 * 48_000.0;
                    worst = worst.max(off.abs());
                    edges += 1;
                }
            }
            assert!(edges as f32 > 3.0 * tempo / 60.0 * 4.0 - 4.0, "{edges}");
            assert!(worst < 1.0, "{tempo} beats, blocks of {block}: {worst:.2} samples off");
        }
    }
}

#[test]
fn a_jump_of_the_song_is_followed_without_a_click() {
    let mut r = rig("Classic").with(P::SMOOTH, 0.004);
    let out = hosted(&mut r, &level(48_000.0, 3.0), 120.0, 256, 0.0, Some((1.13, 41.5)));
    // Two running averages of 96 samples can move by one part in 96 at most.
    assert!(largest_step(&out.l) < 0.5 / 95.0 * 1.05, "{}", largest_step(&out.l));
    let first = (1.13f32 * 48_000.0 / 256.0).ceil() as usize * 256;
    let mut other = rig("Classic").with(P::SMOOTH, 0.004);
    let straight = hosted(&mut other, &level(48_000.0, 3.0), 120.0, 256, 41.5 - first as f64 / 24_000.0, None);
    for i in first + 400..first + 40_000 {
        assert!((out.l[i] - straight.l[i]).abs() < 2e-3, "{i}: {} and {}", out.l[i], straight.l[i]);
    }
}

#[test]
fn loops_do_not_click() {
    for name in ["Full bar", "Half", "Backwards, once", "Trance", "Sixteen, short"] {
        let mut r = rig(name).with(P::B1_LEN, length("1/2") as f32).with(P::SMOOTH, 0.005);
        let out = hosted(&mut r, &level(48_000.0, 4.0), 128.0, 480, 0.0, None);
        assert!(largest_step(&out.l) < 0.5 / 119.0 * 1.05, "{name}: {}", largest_step(&out.l));
    }
}

/// The gain is the curve that was drawn.
#[test]
fn the_gain_is_the_curve() {
    let points = vec![at(0.0, 0.2), at(0.25, 0.9), curve::bent(0.5, 0.4, 0.5), at(1.0, 1.0)];
    let mut r = rig("Open").with(P::B1_LEN, length("1 bar") as f32).with(P::SMOOTH, 0.002);
    r.shared.set_array(&table(0, 0), curve::write(&points));
    let out = hosted(&mut r, &level(48_000.0, 4.0), 120.0, 512, 0.0, None);
    let mut c = curve::Curve::new(&points);
    for k in 5..395 {
        let x = k as f32 / 400.0;
        if (x - 0.25).abs() < 0.01 || (x - 0.5).abs() < 0.01 {
            continue;
        }
        let got = out.l[48_000 * 2 + (x * 96_000.0) as usize] / 0.5;
        assert!((got - c.at(x)).abs() < 0.004, "{x}: {got} instead of {}", c.at(x));
    }
}

#[test]
fn swing_moves_the_second_sixteenth() {
    let mut r = rig("Four").with(P::B1_LEN, length("1/4") as f32).with(P::SWING, 2.0 / 3.0).with(P::SMOOTH, 0.001);
    let out = hosted(&mut r, &level(48_000.0, 2.0), 120.0, 512, 0.0, None);
    // The second sixteenth of a pair starts after two thirds of an eighth: 8000 samples.
    let start = 48_000;
    let up = (start + 4100..start + 12_000).find(|i| out.l[*i] > 0.25).unwrap() - start;
    assert!((up as i32 - 8000).abs() < 3, "{up}");
}

#[test]
fn notes_and_strokes_start_the_curve() {
    let mut r = rig("Classic").with(P::START, 1.0).with(P::PLAY, 1.0).with(P::SMOOTH, 0.002);
    let input = level(48_000.0, 2.0);
    let out = r.play(&[(0.7, Event::On { key: 60, ch: 0, vel: 1.0 })], 2.0, Some(&input));
    assert!((out.l[33_000] - 0.5).abs() < 1e-4);
    let down = (33_600..34_000).find(|i| out.l[*i] < 0.25).unwrap();
    assert!((down as i32 - 33_600).abs() <= 60, "{down}");
    assert!((out.l[33_600 + 24_000] - 0.5).abs() < 1e-3);

    // The same with a kick at the side input every half second.
    let mut r = rig("Classic").with(P::START, 3.0).with(P::PLAY, 1.0).with(P::SMOOTH, 0.002);
    let n = 96_000;
    let kick: Vec<f32> = (0..n)
        .map(|i| {
            let t = (i % 24_000) as f32 / 48_000.0;
            (std::f32::consts::TAU * 60.0 * t).sin() * (-t * 14.0).exp() * 0.8
        })
        .collect();
    r.side = Some(Sound { l: kick.clone(), r: kick, rate: 48_000.0 });
    let out = r.play(&[], 2.0, Some(&input));
    for k in 1..4 {
        let down = (k * 24_000..k * 24_000 + 2000).find(|i| out.l[*i] < 0.25).unwrap() - k * 24_000;
        assert!(down < 200, "the kick was heard after {down} samples");
    }
}

/// Bands together are the sound itself, and each one has its own gain.
#[test]
fn bands_are_apart_and_add_up() {
    for count in 1..6 {
        let mut r = rig("Open").with(P::COUNT, count as f32);
        let input = noise(48_000.0, 0.3, 3.0);
        let out = r.play(&[], 3.0, Some(&input));
        for f in [60.0, 150.0, 400.0, 1500.0, 5000.0, 9000.0] {
            // Noise needs a comparison of averages over a third of an octave.
            let over = |s: &Sound| (0..24).map(|k| 10f32.powf(s.tone(f * (0.9 + 0.2 * k as f32 / 23.0)) / 10.0)).sum::<f32>();
            let d = 10.0 * (over(&out) / over(&input)).log10();
            assert!(d.abs() < 0.6, "{} bands, {f} Hz: {d:.2} dB", count + 1);
        }
    }
    let mut r = rig("Open").with(P::COUNT, 1.0).with(P::CUT1, 500.0).with(P::B1_MUTE, 1.0);
    let low = r.play(&[], 1.0, Some(&sine(48_000.0, 60.0, 0.5, 1.0))).cut(0.3, 1.0).rms();
    let mut r = rig("Open").with(P::COUNT, 1.0).with(P::CUT1, 500.0).with(P::B1_MUTE, 1.0);
    let high = r.play(&[], 1.0, Some(&sine(48_000.0, 4000.0, 0.5, 1.0))).cut(0.3, 1.0).rms();
    assert!(low < 0.002 && (high - 0.3535).abs() < 0.005, "{low} {high}");
}

#[test]
fn slots_change_every_round() {
    let mut r = rig("Open").with(P::SLOT_BY, 2.0).with(P::ROUNDS, 2.0).with(P::B1_LEN, length("1/4") as f32);
    r.shared.set_array(&table(1, 0), curve::table("Closed"));
    let out = hosted(&mut r, &level(48_000.0, 3.0), 120.0, 512, 0.0, None);
    for k in 0..6 {
        let x = out.l[k * 24_000 + 12_000];
        assert!(if k % 2 == 0 { x > 0.499 } else { x < 1e-3 }, "round {k}: {x}");
    }
}

#[test]
fn an_open_curve_changes_nothing() {
    let mut r = rig("Open");
    let input = noise(48_000.0, 0.4, 0.5);
    let out = r.play(&[], 0.5, Some(&input));
    let worst = out.l.iter().zip(&input.l).fold(0f32, |a, (x, y)| a.max((x - y).abs()));
    assert!(worst < 1e-5, "{worst}");
}

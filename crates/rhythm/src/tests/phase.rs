use super::{hosted, largest_step};
use crate::curve;
use crate::phase::{P, SPEC, machine};
use crate::time::length;
use wright_core::harness::{Rig, Sound, check, noise, sine};

fn rig(name: &str) -> Rig {
    let kind = machine::KINDS.iter().position(|k| *k == name).unwrap() as f32;
    Rig::new(&SPEC, 48_000.0).with(P::A_KIND, kind).with(P::A_DEPTH, 0.0).with(P::A_SPREAD, 0.0)
}

fn passes(rig: &mut Rig, f: f32) -> f32 {
    let x = sine(48_000.0, f, 0.05, 1.0);
    rig.play(&[], 1.0, Some(&x)).cut(0.4, 1.0).tone(f) - x.cut(0.4, 1.0).tone(f)
}

/// Level of a tone in short pieces.
fn shape(y: &Sound, piece: usize) -> Vec<f32> {
    y.l.chunks(piece).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()).collect()
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

#[test]
fn off_is_a_pure_delay_of_the_told_length() {
    let mut r = Rig::new(&SPEC, 48_000.0).with(P::A_ON, 0.0).with(P::KEEP, 300.0);
    let late = r.run.latency();
    let x = sine(48_000.0, 700.0, 0.4, 0.5);
    let y = r.play(&[], 0.5, Some(&x));
    let worst = (4000..20_000).map(|i| (y.l[i] - x.l[i - late]).abs()).fold(0.0, f32::max);
    assert!(late < 20 && worst < 0.015, "{worst} away after {late} samples");
}

/// Four equal stages: notches at tan(22.5°) and tan(67.5°) times the middle.
#[test]
fn notches_hold_in_the_whole_plugin() {
    let mut r = rig("Smooth phaser").with(P::A_STAGES, 4.0).with(P::A_PLACE, 0.5);
    let m = machine::middle(0.5);
    for k in [0.414_21f32, 2.414_2] {
        assert!(passes(&mut r, m * k) < -32.0, "{} Hz: {}", m * k, passes(&mut r, m * k));
    }
    assert!(passes(&mut r, m) > -1.0);
    let mut r = rig("Clean flanger").with(P::A_PLACE, 0.4);
    let d = machine::delay(0.4) / 1000.0;
    for k in [0.5f32, 1.5, 4.5] {
        assert!(passes(&mut r, k / d) < -28.0, "{} Hz: {}", k / d, passes(&mut r, k / d));
    }
}

/// Where both tapes meet, a turned flanger is silent. The sweep is slow, because the tapes pass
/// each other while a millisecond is measured.
#[test]
fn the_tape_flanger_goes_through_zero() {
    let mut r = rig("Tape flanger").with(P::A_DEPTH, 1.0).with(P::A_TURN, 1.0).with(P::A_PLACE, 0.7).with(P::S1_HZ, 0.08);
    let y = r.play(&[], 4.0, Some(&noise(48_000.0, 0.2, 4.0)));
    let parts = shape(&y, 48);
    let usual = parts.iter().sum::<f32>() / parts.len() as f32;
    let least = parts[200..].iter().fold(1f32, |a, x| a.min(*x));
    assert!(least < usual * 0.03, "{least} against {usual}");
}

/// The holes of the endless machines move in one direction, once round for each round of the sweep.
#[test]
fn the_endless_phaser_climbs_or_falls() {
    for (turn, falls) in [(0.0, false), (1.0, true)] {
        let hole = |f: f32| {
            let mut r = rig("Endless phaser").with(P::A_STAGES, 4.0).with(P::A_PLACE, 0.5).with(P::A_TURN, turn).with(P::S1_HZ, 0.5);
            let y = r.play(&[], 6.0, Some(&sine(48_000.0, f, 0.2, 6.0)));
            let s = shape(&y, 480);
            // The deepest places of two rounds.
            let at = |from: usize| (from..from + 200).min_by(|a, b| s[*a].total_cmp(&s[*b])).unwrap();
            (at(100) as f32 * 0.01, at(300) as f32 * 0.01, s[at(100)])
        };
        let (a, b, deep) = hole(500.0);
        assert!((b - a - 2.0).abs() < 0.04, "a round takes {} s instead of 2", b - a);
        assert!(deep < 0.02, "{deep}");
        let (higher, _, _) = hole(620.0);
        let later = (higher - a + 1.0).rem_euclid(2.0) - 1.0;
        assert!(later.abs() > 0.02 && (later < 0.0) == falls, "turned {turn}: at 620 Hz {later} s later than at 500 Hz");
    }
}

/// A vibrato bends the pitch exactly as far as its way and its speed say.
#[test]
fn the_vibrato_bends_as_far_as_promised() {
    let (depth, hz) = (0.2f32, 5.0f32);
    let mut r = rig("Vibrato").with(P::A_DEPTH, depth).with(P::A_MIX, 1.0).with(P::A_PLACE, 0.4).with(P::S1_HZ, hz);
    let y = r.play(&[], 2.0, Some(&sine(48_000.0, 1000.0, 0.3, 2.0)));
    let mut ups = Vec::new();
    for i in 12_000..90_000 {
        let (a, b) = (y.l[i], y.l[i + 1]);
        if a < 0.0 && b >= 0.0 {
            ups.push(i as f32 + a / (a - b));
        }
    }
    // Over eight waves at a time, so that single crossings do not matter.
    let most = ups.windows(9).map(|w| 8.0 * 48_000.0 / (w[8] - w[0])).fold(0f32, f32::max);
    let promised = 1000.0 * (1.0 + std::f32::consts::TAU * hz * depth * machine::WAY / 1000.0);
    assert!((most - promised).abs() < 3.0, "{most} Hz instead of {promised}");
}

/// The sweep stands at the same place whatever the blocks are, and after a jump of the song.
#[test]
fn sweeps_follow_the_song() {
    let make = || rig("Smooth phaser").with(P::A_DEPTH, 0.8).with(P::A_FEED, 0.3).with(P::S1_LEN, length("1/2") as f32);
    let x = noise(48_000.0, 0.2, 3.0);
    for tempo in [83.0f32, 140.0] {
        let whole = hosted(&mut make(), &x, tempo, 2048, 5.25, None);
        for block in [32, 113, 512] {
            let y = hosted(&mut make(), &x, tempo, block, 5.25, None);
            let far = (24_000..140_000).map(|i| (y.l[i] - whole.l[i]).abs()).fold(0f32, f32::max);
            assert!(far < 0.02, "{tempo}, blocks of {block}: {far}");
        }
        // Two seconds later the host is somewhere else.
        let at = 48_128;
        let step = tempo as f64 / 60.0 / 48_000.0;
        let jumped = hosted(&mut make(), &x, tempo, 256, 5.25, Some(((at - 100) as f32 / 48_000.0, 90.5)));
        let straight = hosted(&mut make(), &x, tempo, 256, 90.5 - at as f64 * step, None);
        let far =
            (at + 9600..140_000).map(|i| ((jumped.l[i] - straight.l[i]).abs(), i)).fold((0f32, 0), |a, x| if x.0 > a.0 { x } else { a });
        assert!(far.0 < 0.01, "{tempo}, after the jump: {far:?}");
    }
}

/// Hard edges in the sweep and switching machines make no jump in a low tone.
#[test]
fn hard_sweeps_and_switching_do_not_click() {
    let x = sine(48_000.0, 60.0, 0.4, 2.0);
    let own = largest_step(&x.l);
    for name in ["Smooth phaser", "Lamp phaser", "Clean flanger", "Tape flanger", "Bucket chorus", "Vibrato"] {
        let mut r = rig(name).with(P::A_DEPTH, 0.6).with(P::S1_LEN, length("1/8") as f32);
        r.shared.set_array("sweep 1", curve::table("Half"));
        let y = r.play(&[], 2.0, Some(&x));
        // The swing of 0.8, spread over the rounding of 1 ms (48 samples).
        assert!(largest_step(&y.l[4800..]) < 1.5 * own + 0.8 / 48.0, "{name}: {} against {own}", largest_step(&y.l[4800..]));
    }
    let mut r = rig("Smooth phaser");
    r.play(&[], 0.5, Some(&x));
    for k in [6.0, 14.0, 5.0, 11.0] {
        r = r.with(P::A_KIND, k);
        let y = r.play(&[], 0.5, Some(&x)).l;
        let swing = 2.0 * y.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(largest_step(&y) < swing / 0.8 * own + swing / 128.0, "to machine {k}: {} of {swing}", largest_step(&y));
    }
}

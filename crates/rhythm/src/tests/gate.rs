use super::{hosted, largest_step, level};
use crate::curve;
use crate::gate::key::drum;
use crate::gate::{CHORDS, LENGTH, LEVELS, LIVE, P, SHAPE, SPEC, STEPS};
use crate::time::length;
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check, noise};

const RATE: f32 = 48_000.0;
const LATE: usize = 480;

fn rig() -> Rig {
    Rig::new(&SPEC, RATE)
}

fn mono(l: Vec<f32>) -> Sound {
    Sound { r: l.clone(), l, rate: RATE }
}

/// A tone of 1 kHz whose level in dB follows a function of the time.
fn tone(seconds: f32, f: impl Fn(f32) -> f32) -> Sound {
    mono(
        (0..(seconds * RATE) as usize)
            .map(|i| {
                let t = i as f32 / RATE;
                10f32.powf(f(t) / 20.0) * (std::f32::consts::TAU * 1000.0 * t).sin()
            })
            .collect(),
    )
}

/// Gain in dB over pieces of one millisecond, which is one wave of the tone.
fn gains(x: &Sound, y: &Sound) -> Vec<f32> {
    let power = |z: &[f32]| z.iter().map(|x| x * x).sum::<f32>() + 1e-20;
    (0..y.l.len() / 48 - 11)
        .map(|k| 10.0 * (power(&y.l[k * 48 + LATE..k * 48 + LATE + 48]) / power(&x.l[k * 48..k * 48 + 48])).log10())
        .collect()
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

#[test]
fn switched_off_it_is_a_pure_delay() {
    let mut r = rig().with(P::G_ON, 0.0);
    assert_eq!(r.run.latency(), LATE);
    let x = noise(RATE, 0.3, 0.5);
    let y = r.play(&[], 0.5, Some(&x));
    // The parts fade out within the first 10 ms.
    assert!((2000..24_000).all(|i| (y.l[i] - x.l[i - LATE]).abs() < 1e-6));
}

#[test]
fn threshold_range_and_ratio_are_what_they_say() {
    let gain = |r: &mut Rig, level: f32| {
        let x = tone(1.0, |_| level);
        let y = r.play(&[], 1.0, Some(&x));
        gains(&x, &y)[900]
    };
    // Without hysteresis, because the same plugin hears one level after the other.
    let mut r = rig().with(P::THR, -30.0).with(P::RANGE, 40.0).with(P::HYST, 0.0);
    assert!(gain(&mut r, -29.7).abs() < 0.05, "{}", gain(&mut r, -29.7));
    assert!((gain(&mut r, -30.3) + 40.0).abs() < 0.2, "{}", gain(&mut r, -30.3));
    // Three to one: 8 dB below come out 24 dB below.
    let mut r = rig().with(P::THR, -30.0).with(P::RATIO, 3.0);
    for (level, want) in [(-34.0f32, -8.0f32), (-38.0, -16.0), (-28.0, 0.0)] {
        assert!((gain(&mut r, level) - want).abs() < 0.2, "{level}: {} instead of {want}", gain(&mut r, level));
    }
    let mut r = rig().with(P::MODE, 1.0).with(P::THR, -30.0).with(P::RANGE, 12.0).with(P::HYST, 0.0);
    assert!((gain(&mut r, -20.0) + 12.0).abs() < 0.2 && gain(&mut r, -31.0).abs() < 0.05);
    let mut r = rig().with(P::MODE, 2.0).with(P::THR, -30.0).with(P::RATIO, 1.5).with(P::RANGE, 20.0).with(P::HYST, 0.0);
    assert!((gain(&mut r, -20.0) - 5.0).abs() < 0.2 && gain(&mut r, -31.0).abs() < 0.05, "{}", gain(&mut r, -20.0));
}

#[test]
fn it_opens_at_the_threshold_and_closes_below() {
    // Up by 10 dB in a second, and down again.
    let x = tone(8.0, |t| if t < 4.0 { -60.0 + 10.0 * t } else { -20.0 - 10.0 * (t - 4.0) });
    let y =
        rig().with(P::THR, -40.0).with(P::HYST, 6.0).with(P::HOLD, 0.0).with(P::RELEASE, 0.01).with(P::AHEAD, 0.0).play(&[], 8.0, Some(&x));
    let g = gains(&x, &y);
    let opens = g.iter().position(|g| *g > -3.0).unwrap() as f32 / 1000.0;
    let closes = 4.0 + g[4000..].iter().position(|g| *g < -20.0).unwrap() as f32 / 1000.0;
    assert!((-60.0 + 10.0 * opens + 40.0).abs() < 0.15, "opens at {}", -60.0 + 10.0 * opens);
    // The gate looks at the last 10 ms, which are worth 0.1 dB here.
    assert!((-20.0 - 10.0 * (closes - 4.0) + 46.0).abs() < 0.3, "closes at {}", -20.0 - 10.0 * (closes - 4.0));
}

#[test]
fn hold_release_and_looking_ahead_keep_their_times() {
    let x = tone(2.0, |t| if (0.5..1.0).contains(&t) { -10.0 } else { -60.0 });
    let y = rig().with(P::HOLD, 0.1).with(P::RELEASE, 0.2).with(P::ATTACK, 0.002).with(P::AHEAD, 0.004).with(P::RANGE, 50.0).play(
        &[],
        2.0,
        Some(&x),
    );
    let g = gains(&x, &y);
    // Closed, open before the stroke comes, held for 100 ms, then 40 dB in 200 ms.
    assert!((g[400] + 50.0).abs() < 0.3 && g[495] < -40.0, "{} {}", g[400], g[495]);
    assert!(g[500] > -0.6, "the first wave lost {} dB", g[500]);
    assert!(g[1098].abs() < 0.2, "{}", g[1098]);
    let falls = 1000 + g[1000..].iter().position(|g| *g < -1.0).unwrap();
    assert!((1100..1112).contains(&falls), "{falls}");
    assert!((g[1210] - g[1310] - 20.0).abs() < 0.5, "{} dB in 100 ms", g[1210] - g[1310]);
}

/// A low tone close to the threshold must not make the gate flutter.
#[test]
fn it_does_not_flutter() {
    let x = mono(
        (0..96_000)
            .map(|i| {
                let t = i as f32 / RATE;
                (0.02 + 0.0035 * (t * 23.0).sin()) * (std::f32::consts::TAU * 55.0 * t).sin()
            })
            .collect(),
    );
    let mut r = rig().with(P::THR, -34.0).with(P::HYST, 4.0).with(P::HOLD, 0.0).with(P::AHEAD, 0.0).with(P::RELEASE, 0.005);
    let y = r.play(&[], 2.0, Some(&x));
    // Once it is open, the way in and the way out are the same.
    let far = (12_000..96_000).map(|i| (y.l[i] - x.l[i - LATE]).abs()).fold(0f32, f32::max);
    assert!(far < 1e-3, "{far}");
}

#[test]
fn the_side_input_and_notes_open_it() {
    let x = level(RATE, 2.0);
    let mut r = rig().with(P::KEY_FROM, 1.0).with(P::THR, -30.0).with(P::HOLD, 0.02).with(P::RELEASE, 0.02);
    r.side = Some(tone(2.0, |t| if (0.5..1.0).contains(&t) { -10.0 } else { -90.0 }));
    let y = r.play(&[], 2.0, Some(&x));
    assert!(y.l[20_000] < 0.01 && y.l[40_000] > 0.49 && y.l[70_000] < 0.01);
    let mut r = rig().with(P::BY, 1.0).with(P::RELEASE, 0.02);
    let y = r.play(&[(0.5, Event::On { key: 60, ch: 0, vel: 0.8 }), (1.0, Event::Off { key: 60, ch: 0, vel: 0.0 })], 2.0, Some(&x));
    assert!(y.l[20_000] < 0.01 && y.l[40_000] > 0.49 && y.l[70_000] < 0.01);
}

/// Middle and sides can be gated on their own.
#[test]
fn only_the_middle_or_the_sides() {
    let n = 48_000;
    // The middle is loud, the sides lie below the threshold.
    let x = Sound { l: vec![0.5 + 0.001; n], r: vec![0.5 - 0.001; n], rate: RATE };
    for (part, left, right) in [(1.0, 0.501, 0.499), (2.0, 0.5, 0.5)] {
        let y = rig().with(P::THR, -40.0).with(P::PART, part).with(P::RANGE, 90.0).with(P::RELEASE, 0.02).play(&[], 1.0, Some(&x));
        assert!((y.l[40_000] - left).abs() < 1e-4 && (y.r[40_000] - right).abs() < 1e-4, "{part}: {} {}", y.l[40_000], y.r[40_000]);
    }
}

/// Kick, snare and hat one after the other: only the wanted ones come through, with their
/// beginning.
#[test]
fn drums_are_told_apart() {
    let mut rng = wright_dsp::Rng::new(12);
    let mut pole = wright_dsp::Pole::default();
    let c = wright_dsp::corner(7000.0, RATE);
    let x = mono(
        (0..288_000)
            .map(|i| {
                let kind = i / 12_000 % 3;
                let white = rng.both();
                drum(kind, (i % 12_000) as f32 / RATE, if kind == 2 { pole.high(white, c) } else { white })
            })
            .collect(),
    );
    for (wanted, name) in ["Only the kick", "Only the snare", "Only the hats"].into_iter().enumerate() {
        let y = rig().preset(name).play(&[], 6.0, Some(&x));
        let power = |z: &[f32]| z.iter().map(|x| x * x).sum::<f32>();
        for k in 1..23 {
            let (a, b) = (k * 12_000, k * 12_000 + 480);
            let gain = 10.0 * (power(&y.l[a + LATE..b + LATE]) / power(&x.l[a..b])).log10();
            if k % 3 == wanted {
                assert!(gain > -1.0, "{name}: stroke {k} lost {gain} dB at its beginning");
            } else {
                assert!(gain < -20.0, "{name}: stroke {k} came through with {gain} dB");
            }
        }
    }
}

fn stepped(row: &[f32], len: f32) -> Rig {
    let r = rig().with(P::G_ON, 0.0).with(P::S_ON, 1.0).with(P::S_SOFT, 0.002);
    r.shared.set_array(LEVELS, (0..STEPS).map(|k| row[k % row.len()]).collect());
    r.shared.set_array(LENGTH, vec![len; STEPS]);
    r
}

#[test]
fn steps_are_on_the_beat() {
    for tempo in [63.0f32, 120.0, 174.3] {
        for block in [32, 113, 512, 2048] {
            let y = hosted(&mut stepped(&[1.0], 0.5), &level(RATE, 3.0), tempo, block, 7.125, None);
            let (mut worst, mut edges) = (0f64, 0);
            for i in 2000..y.l.len() - 1 {
                let (a, b) = (y.l[i], y.l[i + 1]);
                if (a < 0.25) != (b < 0.25) {
                    let t = i as f64 + ((0.25 - a) / (b - a)) as f64 - LATE as f64;
                    let beat = 7.125 + t * tempo as f64 / 60.0 / 48_000.0;
                    let off = (beat * 8.0 - (beat * 8.0).round()) / 8.0 * 60.0 / tempo as f64 * 48_000.0;
                    worst = worst.max(off.abs());
                    edges += 1;
                }
            }
            assert!(edges as f32 > 2.9 * tempo / 60.0 * 8.0 - 4.0, "{edges}");
            assert!(worst < 1.0, "{tempo} beats, blocks of {block}: {worst:.2} samples off");
        }
    }
}

#[test]
fn steps_and_tremolo_do_not_click() {
    let mut r = stepped(&[1.0, 0.0, 0.6, 1.0, 0.2], 0.4).with(P::S_SOFT, 0.004).with(P::S_SIDES, 0.7);
    // The song jumps in the middle. Two running averages of 96 samples round every edge.
    let y = hosted(&mut r, &level(RATE, 3.0), 140.0, 256, 0.0, Some((1.3, 33.4)));
    assert!(largest_step(&y.l[1000..]) < 0.5 / 95.0 * 1.05, "{}", largest_step(&y.l[1000..]));
    let r = rig().with(P::G_ON, 0.0).with(P::T_ON, 1.0).with(P::T_DEPTH, 1.0).with(P::T_HZ, 9.0).with(P::T_ROUND, 0.004);
    r.shared.set_array(SHAPE, curve::table("Half"));
    let y = { r }.play(&[], 2.0, Some(&level(RATE, 2.0)));
    assert!(largest_step(&y.l[1000..]) < 0.5 / 95.0 * 1.05, "{}", largest_step(&y.l[1000..]));
    assert!(y.l[1000..].iter().any(|x| *x < 1e-4) && y.l[1000..].iter().any(|x| *x > 0.4999));
}

#[test]
fn the_tremolo_has_its_speed_and_depth() {
    let mut r = rig().with(P::G_ON, 0.0).with(P::T_ON, 1.0).with(P::T_DEPTH, 0.6).with(P::T_HZ, 5.0);
    let y = r.play(&[], 4.0, Some(&level(RATE, 4.0)));
    let y = &y.l[4800..];
    let (low, high) = y.iter().fold((1f32, 0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
    assert!((low - 0.2).abs() < 0.002 && (high - 0.5).abs() < 0.002, "{low} {high}");
    let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.35 && y[*i] >= 0.35).collect();
    let round = (ups[ups.len() - 1] - ups[0]) as f32 / (ups.len() - 1) as f32;
    assert!((round - 9600.0).abs() < 2.0, "{round}");
    // From side to side the power stays the same.
    let mut r = rig().with(P::G_ON, 0.0).with(P::T_ON, 1.0).with(P::T_DEPTH, 1.0).with(P::T_KIND, 1.0);
    let y = r.play(&[], 2.0, Some(&level(RATE, 2.0)));
    for i in (4800..96_000).step_by(97) {
        let p = y.l[i] * y.l[i] + y.r[i] * y.r[i];
        assert!((p - 0.5).abs() < 1e-3, "{p}");
    }
}

#[test]
fn chords_ring_at_their_notes() {
    let mut r = rig().with(P::G_ON, 0.0).with(P::C_ON, 1.0).with(P::C_MIX, 1.0).with(P::C_ROOT, 57.0).with(P::C_RING, 2.0);
    r.shared.set_array(CHORDS, vec![0.0; STEPS]);
    let y = r.play(&[], 4.0, Some(&noise(RATE, 0.2, 4.0))).cut(1.0, 4.0);
    // A minor: a, e, a, c, e. Between them it is quiet.
    let near = |f: f32| (-4..=4).map(|c| y.tone(f * (1.0 + 0.001 * c as f32))).fold(-200f32, f32::max);
    for f in [220.0f32, 329.6, 440.0, 523.3, 659.3] {
        assert!(near(f) > near(f * 1.059) + 9.0, "{f}: {} and {} beside it", near(f), near(f * 1.059));
    }
}

#[test]
fn noise_goes_and_music_stays() {
    let mut rng = wright_dsp::Rng::new(77);
    let x = mono(
        (0..432_000)
            .map(|i| 0.004 * rng.both() + if i > 336_000 { 0.1 * (std::f32::consts::TAU * 440.0 * i as f32 / RATE).sin() } else { 0.0 })
            .collect(),
    );
    let y = rig().with(P::G_ON, 0.0).with(P::N_ON, 1.0).with(P::N_AMOUNT, 20.0).with(P::N_SOFT, 0.5).play(&[], 9.0, Some(&x));
    let less = 20.0 * (x.cut(4.0, 6.5).rms() / y.cut(4.0, 6.5).rms()).log10();
    assert!(less > 13.0, "only {less} dB");
    let lost = x.cut(7.5, 9.0).tone(440.0) - y.cut(7.5, 9.0).tone(440.0);
    assert!(lost.abs() < 0.5, "{lost}");
}

#[test]
fn the_length_of_steps_follows_the_song() {
    let mut r = stepped(&[1.0, 0.0], 1.0).with(P::S_UNIT, length("1/4") as f32);
    let y = hosted(&mut r, &level(RATE, 4.0), 120.0, 512, 0.0, None);
    // Full length: open from one step to the next without a gap.
    assert!(y.l[LATE + 48_100..LATE + 71_900].iter().all(|x| *x > 0.49) && y.l[LATE + 72_100..LATE + 95_900].iter().all(|x| *x < 0.01));
}

/// Without any delay, chosen before the sound starts.
fn live() -> Rig {
    let shared = std::sync::Arc::new(wright_core::Shared::new(SPEC.all_defs().len()));
    shared.set_array(LIVE, vec![1.0]);
    let mut r = rig();
    r.run = wright_core::Runner::new(&SPEC, RATE, shared.clone(), true);
    r.shared = shared;
    r
}

#[test]
fn live_nothing_is_late() {
    let mut r = live().with(P::G_ON, 0.0);
    assert_eq!(r.run.latency(), 0);
    let x = noise(RATE, 0.3, 0.5);
    let y = r.play(&[], 0.5, Some(&x));
    assert!((2000..24_000).all(|i| (y.l[i] - x.l[i]).abs() < 1e-6));
    // The steps lie on the beat to the sample, as in the studio.
    let mut r = live().with(P::G_ON, 0.0).with(P::S_ON, 1.0).with(P::S_SOFT, 0.0005);
    let y = hosted(&mut r, &super::level(RATE, 2.0), 120.0, 256, 0.0, None);
    // A sixteenth lasts 6000 samples, and half of it is open.
    let edge = (24_000 + 100..24_000 + 5900).find(|i| y.l[*i] < 0.5 * y.l[24_000 + 100]).unwrap();
    assert!((edge as i32 - 27_000).abs() <= 2, "closes at {edge}");
}

/// The gate opens as fast as its attack lets it, holds as long and closes at the same level as in
/// the studio.
#[test]
fn live_the_gate_opens_at_once() {
    let set = |r: Rig| {
        r.with(P::ATTACK, 0.0005).with(P::HOLD, 0.03).with(P::RELEASE, 0.05).with(P::THR, -30.0).with(P::HYST, 6.0).with(P::AHEAD, 0.0)
    };
    let x = tone(1.5, |t| if (0.5..0.8).contains(&t) { -10.0 } else { -50.0 });
    let (mut now, mut later) = (set(live()), set(rig()));
    let (a, b) = (now.play(&[], 1.5, Some(&x)), later.play(&[], 1.5, Some(&x)));
    // Within one wave everything is open.
    let peak = a.l[24_000 + 48..24_000 + 96].iter().fold(0f32, |a, x| a.max(x.abs()));
    assert!(peak > 0.95 * 0.316, "{peak}");
    let far = (2000..66_000).map(|i| (a.l[i] - b.l[i + LATE]).abs()).fold(0f32, f32::max);
    assert!(far < 0.01, "{far} between live and studio");
}

/// Which drum it is can only be known after 6 ms, so live the wanted ones begin that much later.
#[test]
fn live_drums_are_told_apart_a_little_late() {
    let mut r = live().with(P::D_ON, 1.0).with(P::D_LEFT, 0.0).with(P::D_RIGHT, 0.32).with(P::D_LOW, 0.2).with(P::HOLD, 0.05);
    // Shut again before the next stroke: what is still open lets the first moment of any drum through.
    r = r.with(P::THR, -24.0).with(P::RELEASE, 0.03);
    let hit = |i: usize| i % 24_000;
    let mut rng = wright_dsp::Rng::new(4);
    let x = mono((0..192_000).map(|i| drum(i / 24_000 % 2, hit(i) as f32 / RATE, rng.both())).collect());
    let y = r.play(&[], 4.0, Some(&x));
    let part = |k: usize, from: f32, to: f32| {
        let at = |t: f32| k * 24_000 + (t * RATE) as usize;
        let power = |z: &[f32]| z.iter().map(|x| x * x).sum::<f32>() + 1e-12;
        (power(&y.l[at(from)..at(to)]) / power(&x.l[at(from)..at(to)])).sqrt()
    };
    for k in [2, 4, 6] {
        assert!(part(k, 0.0, 0.005) < 0.1 && part(k, 0.009, 0.05) > 0.95, "kick {k}: {} {}", part(k, 0.0, 0.005), part(k, 0.009, 0.05));
        assert!(part(k + 1, 0.0, 0.1) < 0.05, "snare after {k}: {}", part(k + 1, 0.0, 0.1));
    }
}

/// While it runs the delay can be taken away and given back. The host is told, and the jump is
/// not heard as a click.
#[test]
fn the_delay_changes_while_it_runs() {
    let mut r = rig().with(P::G_ON, 0.0);
    let x = wright_core::harness::sine(RATE, 100.0, 0.4, 0.5);
    let own = largest_step(&x.l);
    r.play(&[], 0.5, Some(&x));
    for (on, late) in [(1.0, 0), (0.0, LATE), (1.0, 0)] {
        r.shared.set_array(LIVE, vec![on]);
        let y = r.play(&[], 0.5, Some(&x));
        assert_eq!(r.run.new_latency(), Some(late));
        assert!(largest_step(&y.l) < own + 0.4 / 190.0 * 1.1, "{} against {own}", largest_step(&y.l));
        assert!((12_000..24_000).all(|i| (y.l[i] - x.l[i - late]).abs() < 1e-5));
    }
}

/// Noise reduction works without delay, too.
#[test]
fn live_noise_goes_as_well() {
    let mut r = live().with(P::G_ON, 0.0).with(P::N_ON, 1.0).with(P::N_AMOUNT, 20.0);
    let x = noise(RATE, 0.01, 6.0);
    let y = r.play(&[], 6.0, Some(&x));
    let less = 20.0 * (x.cut(4.0, 6.0).rms() / y.cut(4.0, 6.0).rms()).log10();
    assert!(less > 12.0, "{less} dB");
}

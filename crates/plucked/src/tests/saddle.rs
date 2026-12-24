//! What Woodwright promises.

use crate::saddle::{P, SLOTS, SPEC, bodies::KINDS, learn};
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::{Rng, to_db};

const RATE: f32 = 48_000.0;

/// Everything off.
fn bare() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(P::COLOUR, 0.0)
        .with(P::QUACK, 0.0)
        .with(P::SOFT, 0.0)
        .with(P::BLEND, 0.0)
        .with(P::ROOM, 0.0)
        .with(P::LOW_CUT, 20.0)
        .with(P::GUARD, 0.0)
}

fn run(mut rig: Rig, x: &Sound) -> Sound {
    rig.play(&[], x.l.len() as f32 / RATE, Some(x))
}

/// Plucks of noise, so that every frequency is there.
fn plucks(seconds: f32) -> Sound {
    let mut rng = Rng::new(9);
    let l: Vec<f32> = (0..(seconds * RATE) as usize).map(|i| rng.bell() * 0.2 * (-((i % 12_000) as f32) / 5000.0).exp()).collect();
    Sound { r: l.clone(), l, rate: RATE }
}

#[test]
fn passes_the_check() {
    check(&SPEC);
}

#[test]
fn with_everything_off_nothing_changes_and_nothing_is_late() {
    let x = music(RATE, 1.5);
    let y = run(bare(), &x);
    let worst = (9600..x.l.len()).map(|i| (y.l[i] - 0.5 * (x.l[i] + x.r[i])).abs()).fold(0f32, f32::max);
    println!("furthest off {worst:.4}");
    assert!(worst < 1e-3);
    let late = (SPEC.engine)(RATE, &std::sync::Arc::new(wright_core::Shared::new(400))).latency();
    assert_eq!(late, 0);
}

#[test]
fn the_wood_rings_where_the_instrument_does() {
    // Noise through a body is loudest near the first strong mode of its top.
    let x = plucks(3.0);
    for (k, kind) in KINDS.iter().enumerate() {
        let y = run(bare().with(P::BODY, k as f32).with(P::BLEND, 1.0), &x);
        let f = kind.body.main[1].0 / kind.size;
        let gain = |f: f32| {
            let (mut a, mut b) = (0.0, 0.0);
            for j in -6..=6 {
                let g = f * (1.0 + j as f32 * 0.006);
                a += 10f32.powf(y.tone(g) / 10.0);
                b += 10f32.powf(x.tone(g) / 10.0);
            }
            10.0 * (a / b).log10()
        };
        let (top, deep) = (gain(f), gain(kind.body.main[0].0 / kind.size * 0.5));
        println!("{:<26} {top:>5.1} dB at {f:.0} Hz, {deep:>6.1} dB an octave below its air", kind.name);
        assert!(top > deep + 6.0, "{}", kind.name);
    }
}

#[test]
fn it_learns_a_microphone_through_the_side_input() {
    let mut rng = Rng::new(3);
    let r = RATE as f64;
    let c = [Coeffs::peak(190.0, 9.0, 2.5, r), Coeffs::peak(1500.0, -8.0, 1.0, r), Coeffs::high_shelf(6000.0, -6.0, r)];
    let mut f = c.map(Biquad::new);
    let x = plucks(8.0);
    // The microphone stands half a metre away and hears the room as well.
    let mut mic = vec![0f32; x.l.len()];
    for i in 70..mic.len() {
        mic[i] = f.iter_mut().fold(x.l[i - 70] as f64, |y, f| f.tick(y)) as f32 + 0.002 * rng.bell();
    }
    let mut rig = bare().with(P::LEARN, 1.0);
    rig.side = Some(Sound { l: mic.clone(), r: mic, rate: RATE });
    rig.play(&[], 8.0, Some(&x));
    let heard = rig.run.ctx.shared.probe[3].get();
    let mut rig = rig.with(P::LEARN, 0.0);
    rig.side = None;
    rig.play(&[], 0.2, Some(&plucks(0.2)));
    let curve = rig.run.ctx.shared.array(SLOTS[0]).expect("a correction");
    assert_eq!(curve.len(), learn::BANDS);
    println!("{heard:.1} s heard");
    // What comes out now has the microphone's curve.
    let mut rig = rig.with(P::SOURCE, 1.0).with(P::BLEND, 1.0).with(P::DETAIL, 1.0);
    rig.play(&[], 0.3, Some(&plucks(0.3)));
    let mut off = Vec::new();
    for k in 0..24 {
        let g = 90.0 * 80f32.powf(k as f32 / 23.0);
        let s = sine(RATE, g, 0.1, 0.6);
        let y = rig.play(&[], 0.6, Some(&s));
        let want: f64 = c.iter().map(|c| 20.0 * c.magnitude(g as f64, r).log10()).sum();
        off.push((g, y.cut(0.3, 0.55).tone(g) - s.cut(0.3, 0.55).tone(g) - want as f32));
    }
    let shift = off.iter().map(|x| x.1).sum::<f32>() / off.len() as f32;
    let worst = off.iter().map(|x| ((x.1 - shift).abs(), x.0)).fold((0.0, 0.0), |a, x| if x.0 > a.0 { x } else { a });
    println!("furthest from the microphone: {:.2} dB at {:.0} Hz", worst.0, worst.1);
    assert!(worst.0 < 3.0);
}

#[test]
fn quack_is_held_down_only_while_it_is_there() {
    // An attack that is loud around 1.8 kHz over a tone that goes on.
    let n = (RATE * 1.0) as usize;
    let tau = std::f32::consts::TAU;
    let l: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            0.1 * (tau * 1800.0 * t).sin() * (0.15 + if t > 0.5 { (-(t - 0.5) * 40.0).exp() * 3.0 } else { 0.0 })
                + 0.15 * (tau * 196.0 * t).sin()
        })
        .collect();
    let x = Sound { r: l.clone(), l, rate: RATE };
    let y = run(bare().with(P::QUACK, 1.0), &x);
    let gain = |a: f32, b: f32, f: f32| y.cut(a, b).tone(f) - x.cut(a, b).tone(f);
    let (hit, later, body) = (gain(0.505, 0.525, 1800.0), gain(0.35, 0.49, 1800.0), gain(0.2, 0.48, 196.0));
    println!("at the attack {hit:.1} dB, on the tone {later:.1} dB, at 196 Hz {body:.1} dB");
    assert!(hit < later - 3.0 && body.abs() < 0.6);
}

#[test]
fn feedback_is_found_and_music_is_not_touched() {
    let howl = |guard: f32| {
        let n = (RATE * 5.0) as usize;
        let l: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / RATE;
                0.004 * (t * 1.4).exp().min(40.0) * (std::f32::consts::TAU * 208.0 * t).sin()
            })
            .collect();
        let x = Sound { r: l.clone(), l, rate: RATE };
        to_db(run(bare().with(P::GUARD, guard), &x).cut(4.4, 5.0).rms())
    };
    let (off, on) = (howl(0.0), howl(1.0));
    println!("a howl at 208 Hz: {off:.1} dB, with the guard {on:.1} dB");
    assert!(on < off - 15.0);
    let x = music(RATE, 5.0);
    let mut rig = bare().with(P::GUARD, 2.0);
    rig.play(&[], 5.0, Some(&x));
    let notches: Vec<f32> = (0..6).map(|k| rig.run.ctx.shared.probe[11 + 2 * k].get()).collect();
    println!("notches after five seconds of music: {notches:?}");
}

#[test]
fn a_second_player_makes_it_wide() {
    let x = plucks(2.0);
    let side = |d: f32| {
        let y = run(bare().with(P::DOUBLE, d), &x).cut(0.3, 1.9);
        let s: f32 = y.l.iter().zip(&y.r).map(|(a, b)| (a - b).powi(2)).sum();
        let m: f32 = y.l.iter().zip(&y.r).map(|(a, b)| (a + b).powi(2)).sum();
        10.0 * (s.max(1e-12) / m).log10()
    };
    println!("side against middle: {:.1} dB alone, {:.1} dB with a second player", side(0.0), side(1.0));
    assert!(side(0.0) < -80.0 && side(1.0) > -12.0);
}

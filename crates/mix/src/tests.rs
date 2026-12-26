//! Every plugin has to pass the common check, and to do what it promises.

mod band;
mod comp;
mod eq;
mod limit;
mod master;
mod sounds;
mod sources;

use wright_core::harness::{Rig, Sound, music};

/// A single peak after half a second, when everything has come to rest.
const AT: usize = 24_000;

fn click(rate: f32, l: f32, r: f32, seconds: f32) -> Sound {
    let n = (seconds * rate) as usize;
    let mut s = Sound { l: vec![0.0; n], r: vec![0.0; n], rate };
    (s.l[AT], s.r[AT]) = (l, r);
    s
}

/// Answer of a plugin to a peak, for the left and right output.
fn answer(rig: &mut Rig, l: f32, r: f32) -> [Vec<f32>; 2] {
    let rate = rig.run.ctx.rate;
    let s = rig.play(&[], (AT as f32 + rate * 1.5) / rate, Some(&click(rate, l, r, (AT as f32 + rate * 1.5) / rate)));
    [s.l[AT..].to_vec(), s.r[AT..].to_vec()]
}

fn level(ir: &[f32], f: f64, rate: f32) -> f64 {
    20.0 * wright_dsp::spectrum::response_at(ir, f, rate as f64).max(1e-9).log10()
}

/// Phase in turns after a delay is taken away.
fn phase(ir: &[f32], f: f64, rate: f32, delay: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, x) in ir.iter().enumerate() {
        let a = std::f64::consts::TAU * f * (i as f64 - delay) / rate as f64;
        re += *x as f64 * a.cos();
        im -= *x as f64 * a.sin();
    }
    im.atan2(re) / std::f64::consts::TAU
}

/// Share of the time that each plugin needs with its most expensive preset. Every preset is
/// played three times and the quickest counts, because other programs only ever make it slower.
#[test]
#[ignore = "prints times"]
fn cost() {
    let rate = 48_000.0;
    let m = music(rate, 3.0);
    for spec in crate::ALL {
        let mut worst = (0f32, "");
        let all = (spec.presets)();
        for p in &all {
            let mut r = Rig::new(spec, rate).load(p);
            r.play(&[], 0.5, Some(&m));
            let best = (0..3)
                .map(|_| {
                    let t = std::time::Instant::now();
                    r.play(&[], 3.0, Some(&m));
                    t.elapsed().as_secs_f32() / 3.0
                })
                .fold(f32::MAX, f32::min);
            if best > worst.0 {
                worst = (best, &p.name);
            }
        }
        println!(
            "{}: at most {:.1} % of real time ({}), {} presets, {} parameters",
            spec.name,
            100.0 * worst.0,
            worst.1,
            all.len(),
            spec.defs.len()
        );
    }
}

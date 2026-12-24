//! Measures for all plugins of the crate.

use std::time::Instant;
use wright_core::harness::{Rig, music};

/// Share of one core for every sound. Other programs disturb the clock, so the best of several
/// rounds counts. `cargo test … loads -- --ignored --nocapture`
#[test]
#[ignore]
fn loads() {
    for spec in crate::ALL {
        let input = music(48_000.0, 0.5);
        let mut all: Vec<(f32, String)> = (spec.presets)()
            .iter()
            .map(|p| {
                let mut rig = Rig::new(spec, 48_000.0).load(p);
                rig.play(&[], 0.5, Some(&input));
                let best = (0..5)
                    .map(|_| {
                        let t = Instant::now();
                        rig.play(&[], 0.25, Some(&input));
                        t.elapsed().as_secs_f32() / 0.25
                    })
                    .fold(f32::MAX, f32::min);
                (best * 100.0, p.name.clone())
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let line = |x: &[(f32, String)]| x.iter().map(|(a, b)| format!("{b} {a:.1} %, ")).collect::<String>();
        println!(
            "{}: most {}  middle {}  least {}",
            spec.name,
            line(&all[..6]),
            line(&all[all.len() / 2..all.len() / 2 + 2]),
            line(&all[all.len() - 2..])
        );
    }
}

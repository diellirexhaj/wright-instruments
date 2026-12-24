//! `cargo run --profile quick -p wright-synths --features pictures --example bench-synths -- look <id> play look.png`
//! On top of the common commands: `cost <id>`, the load measured in many short pieces, so that
//! other programs that run at the same time do not spoil it.

use std::time::Instant;
use wright_core::Event;
use wright_core::harness::{Rig, bench};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "cost") {
        for spec in wright_synths::ALL.iter().filter(|s| args.get(1).is_none_or(|id| id == s.id)) {
            let mut all: Vec<(f32, String)> = (spec.presets)()
                .iter()
                .map(|p| {
                    let mut rig = Rig::new(spec, 48_000.0).load(p);
                    let chord: Vec<_> =
                        [36, 43, 48, 52, 55, 60, 64, 67].iter().map(|k| (0.0, Event::On { key: *k, ch: 0, vel: 0.8 })).collect();
                    rig.play(&chord, 0.4, None);
                    let mut pieces: Vec<f32> = (0..32)
                        .map(|_| {
                            let t = Instant::now();
                            rig.play(&[], 0.04, None);
                            t.elapsed().as_secs_f32() / 0.04
                        })
                        .collect();
                    pieces.sort_by(f32::total_cmp);
                    (pieces[8], p.name.clone())
                })
                .collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mean = all.iter().map(|a| a.0).sum::<f32>() / all.len().max(1) as f32;
            println!(
                "{}: {} own parameters, {} sounds, {:.1} % on average, most in {}",
                spec.name,
                spec.defs.len(),
                all.len(),
                mean * 100.0,
                all.iter().take(6).map(|a| format!("{} {:.1} %", a.1, a.0 * 100.0)).collect::<Vec<_>>().join(", ")
            );
        }
        return;
    }
    bench(wright_synths::ALL);
}

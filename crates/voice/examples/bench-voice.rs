//! `cargo run --profile quick -p wright-voice --features pictures --example bench-voice -- look <id> play look.png`
//!
//! `sung <id> <file.png> [sound or -] [name=number]…` makes a picture while the test voice sings
//! and the host plays, `voice <id> <sound> <file.wav>` writes what a sound does with that voice,
//! `loud <id>` how loud every sound is with that voice and chords on the keys, `loads <id>` what
//! the sounds cost, in percent of one core.

use wright_core::harness::{Rig, bench, save_picture};
use wright_voice::{ALL, testing};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("sung") => {
            let spec = ALL.iter().find(|s| s.id == args[1]).expect("an id");
            save_picture(
                &testing::picture(spec, args.get(3).filter(|n| *n != "-").map(String::as_str), &args[4.min(args.len())..]),
                &args[2],
            );
        }
        Some("voice") => {
            let spec = ALL.iter().find(|s| s.id == args[1]).expect("an id");
            let mut rig = Rig::new(spec, 48_000.0).preset(&args[2]);
            rig.play(&testing::chords(), 8.0, Some(&testing::take(48_000.0, 0.0))).write(&args[3]);
        }
        Some("loud") => {
            let spec = ALL.iter().find(|s| s.id == args[1]).expect("an id");
            let take = testing::take(48_000.0, 0.0);
            let decibels = |x: f32| 20.0 * (x + 1e-9).log10();
            for p in (spec.presets)() {
                // Turned down, so that the last limiter does not hide anything.
                let s = Rig::new(spec, 48_000.0).load(&p).common(wright_core::common::C::VOLUME, -24.0).play(
                    &testing::chords(),
                    7.0,
                    Some(&take),
                );
                println!(
                    "{:<36} {:>+6.1} dB against the voice, peak {:>6.1} dB",
                    p.name,
                    decibels(s.rms()) + 24.0 - decibels(take.rms()),
                    decibels(s.peak()) + 24.0
                );
            }
        }
        Some("loads") => {
            let spec = ALL.iter().find(|s| s.id == args[1]).expect("an id");
            let take = testing::take(48_000.0, 0.0);
            let mut all: Vec<(f32, String)> = (spec.presets)()
                .into_iter()
                .map(|p| {
                    let mut rig = Rig::new(spec, 48_000.0).load(&p);
                    rig.play(&testing::chords(), 1.0, Some(&take));
                    // The fastest of three is the one that nobody disturbed.
                    let time = |rig: &mut Rig| {
                        let t = std::time::Instant::now();
                        rig.play(&[], 1.5, Some(&take));
                        t.elapsed().as_secs_f32() / 1.5
                    };
                    ((0..3).map(|_| time(&mut rig)).fold(f32::MAX, f32::min), p.name)
                })
                .collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!(
                "{}: {}",
                spec.id,
                all.iter().step_by((all.len() / 9).max(1)).map(|(t, n)| format!("{:.1} % {n}", t * 100.0)).collect::<Vec<_>>().join(", ")
            );
        }
        _ => bench(ALL),
    }
}

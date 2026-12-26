//! How loud every sound is, to find the ones that jump out of their plugin or are hard to hear.
//!
//! ```text
//! levels > levels.txt          all plugins
//! levels subwright wavewright  only these
//! ```
//! One line per sound: plugin, number, bank, name, loudness, peak, both in dB. Instruments play four
//! single notes and a chord, and the loudest 0.4 s count, weighted as in ITU-R BS.1770. Effects get
//! music, and their loudness is the difference to it.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use wright_core::harness::{Rig, Sound, music};
use wright_core::{Event, Family, Preset, Spec};

const RATE: f32 = 48_000.0;

/// Loudness of the loudest 0.4 s, and the peak.
fn measure(s: &Sound) -> (f32, f32) {
    let (block, step) = ((0.4 * RATE) as usize, (0.1 * RATE) as usize);
    // The two filters of BS.1770 at 48 kHz.
    const SHELF: [f64; 5] = [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585];
    const HIGH: [f64; 5] = [1.0, -2.0, 1.0, -1.99004745483398, 0.99007225036621];
    let mut sums = vec![0f64; s.l.len() / step + 1];
    let mut peak = 0f32;
    for side in [&s.l, &s.r] {
        let mut z = [[0f64; 2]; 2];
        for (i, x) in side.iter().enumerate() {
            peak = peak.max(x.abs());
            let mut y = *x as f64;
            for (c, z) in [SHELF, HIGH].iter().zip(&mut z) {
                let out = c[0] * y + z[0];
                *z = [c[1] * y - c[3] * out + z[1], c[2] * y - c[4] * out];
                y = out;
            }
            sums[i / step] += y * y;
        }
    }
    let loud = sums.windows(block / step).map(|w| w.iter().sum::<f64>()).fold(0.0, f64::max) / block as f64;
    (10.0 * loud.max(1e-12).log10() as f32 - 0.691, 20.0 * peak.max(1e-6).log10())
}

fn one(spec: &'static Spec, p: &Preset) -> (f32, f32) {
    let mut rig = Rig::new(spec, RATE).load(p);
    if spec.family == Family::Effect {
        let m = music(RATE, 3.0);
        let (loud, peak) = measure(&rig.play(&[], 3.0, Some(&m)));
        return (loud - measure(&m).0, peak);
    }
    let mut events = Vec::new();
    for (k, keys) in [&[36u8][..], &[48], &[60], &[72], &[48, 55, 60, 64]].iter().enumerate() {
        for key in *keys {
            events.push((0.8 * k as f32, Event::On { key: *key, ch: 0, vel: 0.8 }));
            events.push((0.8 * k as f32 + 0.7, Event::Off { key: *key, ch: 0, vel: 0.5 }));
        }
    }
    measure(&rig.play(&events, 4.2, None))
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    for (id, spec) in wright_suite::ALL.iter().filter(|(id, _)| wanted.is_empty() || wanted.iter().any(|w| w == id)) {
        let list = (spec.presets)();
        let next = AtomicUsize::new(0);
        let mut found: Vec<(usize, f32, f32)> = std::thread::scope(|s| {
            let work = || {
                let mut mine = Vec::new();
                loop {
                    let k = next.fetch_add(1, Relaxed);
                    let Some(p) = list.get(k) else { break };
                    let (loud, peak) = one(spec, p);
                    mine.push((k, loud, peak));
                }
                mine
            };
            let all: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
            all.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
        });
        found.sort_by_key(|f| f.0);
        for (k, loud, peak) in found {
            println!("{id}\t{k}\t{}\t{}\t{loud:.1}\t{peak:.1}", list[k].bank, list[k].name);
        }
    }
}

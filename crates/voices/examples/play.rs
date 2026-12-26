//! Plays a list of notes into a file: `play <id> <sound> <file.wav> <seconds> [time:key:velocity:length]… [parameter=value]…`,
//! and measures what a plugin needs in memory: `play memory`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use wright_core::Event;
use wright_core::harness::Rig;

struct Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);

// SAFETY: everything is passed on to the allocator of the system.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HELD.fetch_add(l.size(), Relaxed);
        // SAFETY: the same request.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        // SAFETY: the same request.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args[0] == "memory" {
        for spec in wright_voices::ALL {
            let defs = spec.all_defs().len();
            for turn in ["first, with shared tables", "second"] {
                let shared = std::sync::Arc::new(wright_core::Shared::new(defs));
                let before = HELD.load(Relaxed);
                let engine = (spec.engine)(48_000.0, &shared);
                println!("{} engine, {turn}: {:.0} KB", spec.name, (HELD.load(Relaxed) - before) as f32 / 1024.0);
                std::mem::forget(engine);
            }
            let before = HELD.load(Relaxed);
            let rig = Rig::new(spec, 48_000.0);
            println!("{} with rack and parameters: {:.0} KB", spec.name, (HELD.load(Relaxed) - before) as f32 / 1024.0);
            std::mem::forget(rig);
        }
        return;
    }
    let spec = wright_voices::ALL.iter().find(|s| s.id == args[0]).expect("a plugin");
    let mut rig = Rig::new(spec, 48_000.0).preset(&args[1]);
    let seconds: f32 = args[3].parse().expect("seconds");
    let mut events = Vec::new();
    for a in &args[4..] {
        if let Some((id, x)) = a.split_once('=') {
            if id == "say" {
                rig.shared.set_array("words", wright_voices::chant::speech::read(x));
            } else if id == "beat" {
                rig.run.ctx.playing = true;
            } else {
                let i = rig.run.defs.iter().position(|d| d.id == id).unwrap_or_else(|| panic!("no parameter {id}"));
                rig.run.set_plain(i, x.parse().expect("a number"));
                rig.run.jump();
            }
            continue;
        }
        let q: Vec<f32> = a.split(':').map(|x| x.parse().expect("a number")).collect();
        let (t, key, vel, long) = (q[0], q[1] as u8, q.get(2).copied().unwrap_or(0.8), q.get(3).copied().unwrap_or(0.3));
        events.push((t, Event::On { key, ch: 0, vel }));
        events.push((t + long, Event::Off { key, ch: 0, vel: 0.5 }));
    }
    let s = rig.play(&events, seconds, None);
    let db = |x: f32| wright_dsp::to_db(x);
    println!("{}: average {:.1} dB, peak {:.1} dB, middle {:.0} Hz", args[1], db(s.rms()), db(s.peak()), s.brightness());
    s.write(&args[2]);
}

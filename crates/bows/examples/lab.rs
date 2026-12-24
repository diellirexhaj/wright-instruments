//! Notes for looking at with other tools.
use wright_core::Event;
use wright_core::harness::Rig;
unsafe extern "system" {
    fn GetCurrentThread() -> isize;
    fn GetThreadTimes(t: isize, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    fn QueryThreadCycleTime(t: isize, c: *mut u64) -> i32;
}
/// Least load in percent over many short stretches: what the PC does beside it matters less.
fn least(rig: &mut Rig) -> (f32, f32) {
    let cycles = || {
        let mut c = 0u64;
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
        c
    };
    // How many cycles there are in a second: the best of many tries, because being interrupted only
    // makes it less.
    static SPEED: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let speed = *SPEED.get_or_init(|| {
        (0..60)
            .map(|_| {
                let (c, t) = (cycles(), std::time::Instant::now());
                let mut x = 0u64;
                while t.elapsed().as_secs_f32() < 0.004 {
                    x = x.wrapping_mul(31).wrapping_add(1);
                }
                std::hint::black_box(x);
                (cycles() - c) as f32 / t.elapsed().as_secs_f32()
            })
            .fold(1.0e9, f32::max)
    });
    let mut all: Vec<f32> = (0..24)
        .map(|_| {
            let c = cycles();
            rig.play(&[], 0.1, None);
            (cycles() - c) as f32 / 0.1 / speed * 100.0
        })
        .collect();
    all.sort_by(f32::total_cmp);
    (all[2], all[12])
}
/// Seconds of work of this thread, whatever else the PC does.
fn cpu() -> f32 {
    let (mut a, mut b, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
    unsafe { GetThreadTimes(GetCurrentThread(), &mut a, &mut b, &mut k, &mut u) };
    (k + u) as f32 * 1e-7
}
fn times(id: &str) {
    let spec = wright_bows::ALL.iter().find(|s| s.id == id).unwrap();
    let mut all = Vec::new();
    for p in (spec.presets)() {
        let mut rig = Rig::new(spec, 48_000.0).load(&p);
        let ev: Vec<_> = [36u8, 43, 48, 52, 55, 60, 64, 67].iter().map(|k| (0.0, Event::On { key: *k, ch: 0, vel: 0.8 })).collect();
        rig.play(&ev, 0.5, None);
        all.push((least(&mut rig), p.name));
    }
    all.sort_by(|a, b| b.0.0.total_cmp(&a.0.0));
    for ((x, y), name) in all.iter().take(12) {
        println!("least {x:5.1} %  usual {y:5.1} %  {name}");
    }
    println!("median {:.1} %", all[all.len() / 2].0.0);
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "times" {
        return times(&a[1]);
    }
    let dir = &a[0];
    // lab dir id preset name key=.. ; script: "key@start-end:vel,..."
    let spec = wright_bows::ALL.iter().find(|s| s.id == a[1]).unwrap();
    let mut ev = Vec::new();
    let mut end: f32 = 0.5;
    for part in a[4].split(',') {
        let (k, rest) = part.split_once('@').unwrap();
        let (t, vel) = rest.split_once(':').unwrap();
        let (s, e) = t.split_once('-').unwrap();
        let (s, e): (f32, f32) = (s.parse().unwrap(), e.parse().unwrap());
        if let Some(cc) = k.strip_prefix('c') {
            ev.push((s, Event::Cc { ch: 0, cc: cc.parse().unwrap(), value: vel.parse().unwrap() }));
            continue;
        }
        let key: u8 = k.parse().unwrap();
        ev.push((s, Event::On { key, ch: 0, vel: vel.parse().unwrap() }));
        ev.push((e, Event::Off { key, ch: 0, vel: 0.5 }));
        end = end.max(e);
    }
    let mut rig = Rig::new(spec, 48000.0).preset(&a[2]);
    for set in a.iter().skip(5) {
        let (id, x) = set.split_once('=').unwrap();
        let i = rig.run.defs.iter().position(|d| d.id == id).unwrap_or_else(|| panic!("{id}"));
        rig = rig.with(i, x.parse().unwrap());
    }
    // The bodies are built before the clock runs.
    rig.play(&[], 0.05, None);
    if a[0] == "cost" {
        let ev: Vec<_> = ev.iter().filter(|e| matches!(e.1, Event::On { .. })).copied().collect();
        rig.play(&ev, 0.6, None);
        let (x, y) = least(&mut rig);
        println!("{:16} least {x:5.2} %  usual {y:5.2} %", a[3]);
        return;
    }
    let t = cpu();
    let s = rig.play(&ev, end + 0.8, None);
    println!("{} peak {:.3} rms {:.1} dB load {:.1}%", a[3], s.peak(), 20.0 * s.rms().log10(), 100.0 * (cpu() - t) / (end + 0.8));
    s.write(&format!("{dir}/{}.wav", a[3]));
}

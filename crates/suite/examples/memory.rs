//! How much memory the plugins hold, and whether they still sound the same as in an older build.
//! See `docs/notes/memory.md`.
//!
//! ```text
//! memory                     table of all plugins, the largest first
//! memory fretwright …        only these
//! memory --sounds fretwright one line for every sound
//! memory --where fretwright  sizes of the blocks (sound 0, or --sound 12), WRIGHT_NAMES=1 with the functions
//! memory --compare old.exe fretwright …   plays every sound in both builds
//! ```

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wright_core::harness::{Rig, Sound, music};
use wright_core::{Event, Family, Preset, Runner, Shared, Spec};

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static BLOCKS: AtomicUsize = AtomicUsize::new(0);
/// Whether every large block is written down with the place it came from.
static WATCH: AtomicBool = AtomicBool::new(false);
static NAMES: AtomicBool = AtomicBool::new(false);
static PLACES: Mutex<Option<HashMap<usize, (usize, String)>>> = Mutex::new(None);

thread_local! {
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

struct Counting;

fn plus(ptr: *mut u8, n: usize) {
    if ptr.is_null() {
        return;
    }
    let now = LIVE.fetch_add(n, Relaxed) + n;
    PEAK.fetch_max(now, Relaxed);
    BLOCKS.fetch_add(1, Relaxed);
    if n >= 1024 && WATCH.load(Relaxed) && !INSIDE.with(|i| i.replace(true)) {
        // Names of functions are only in builds with debug symbols, sizes always.
        let trace = if NAMES.load(Relaxed) { place(&std::backtrace::Backtrace::force_capture().to_string()) } else { String::new() };
        if let Ok(mut p) = PLACES.lock() {
            p.get_or_insert_default().insert(ptr as usize, (n, trace));
        }
        INSIDE.with(|i| i.set(false));
    }
}

fn minus(ptr: *mut u8, n: usize) {
    LIVE.fetch_sub(n, Relaxed);
    BLOCKS.fetch_sub(1, Relaxed);
    if n >= 1024 && WATCH.load(Relaxed) && !INSIDE.with(|i| i.replace(true)) {
        if let Ok(mut p) = PLACES.lock() {
            p.get_or_insert_default().remove(&(ptr as usize));
        }
        INSIDE.with(|i| i.set(false));
    }
}

/// The functions of ours that led to a block, the innermost first.
fn place(trace: &str) -> String {
    let mut names: Vec<String> = Vec::new();
    for line in trace.lines() {
        let Some((_, name)) = line.trim().split_once(": ") else { continue };
        if !name.contains("wright_") || name.contains("Runner::new") {
            continue;
        }
        let name = name.split("::h").next().unwrap_or(name).replace("wright_", "");
        if names.last() != Some(&name) {
            names.push(name);
        }
        if names.len() == 4 {
            break;
        }
    }
    names.join(" < ")
}

// SAFETY: every call goes to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        plus(p, layout.size());
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        plus(p, layout.size());
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        minus(ptr, layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Committed memory of this process, and what of it lies in the chips right now.
#[cfg(windows)]
fn process() -> (usize, usize) {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        sizes: [usize; 9],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, cb: u32) -> i32;
    }
    let cb = size_of::<Counters>() as u32;
    let mut c = Counters { cb, ..Default::default() };
    // SAFETY: `c` has the size and layout of PROCESS_MEMORY_COUNTERS_EX.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, cb) };
    (c.sizes[8], c.sizes[1])
}

#[cfg(not(windows))]
fn process() -> (usize, usize) {
    let text = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let n: Vec<usize> = text.split(' ').filter_map(|x| x.trim().parse().ok()).collect();
    (n.get(5).copied().unwrap_or(0) * 4096, n.get(1).copied().unwrap_or(0) * 4096)
}

const RATE: f32 = 48_000.0;

/// What a host or the app holds for one plugin while its window is closed.
struct Instance {
    run: Runner,
    _shared: Arc<Shared>,
}

/// As in `crates/app/src/plugin.rs`.
fn open(spec: &'static Spec, sound: usize) -> Instance {
    let shared = Arc::new(Shared::new(spec.all_defs().len()));
    let sounds = (spec.presets)();
    let mut run = match sounds.get(sound) {
        Some(p) => {
            shared.set_arrays(p.arrays.clone());
            shared.set_name(&p.name);
            let mut run = Runner::new(spec, RATE, shared.clone(), false);
            for i in 0..run.defs.len() {
                run.set_plain(i, run.defs[i].default());
            }
            for (i, v) in &p.values {
                run.set_plain(*i, *v);
            }
            run
        }
        None => Runner::new(spec, RATE, shared.clone(), false),
    };
    drop(sounds);
    run.jump();
    run.prepare();
    Instance { run, _shared: shared }
}

fn notes(spec: &Spec) -> Vec<(usize, Event)> {
    let mut all = Vec::new();
    if spec.family == Family::Instrument {
        for (k, key) in [48u8, 55, 60, 64, 67, 72].iter().enumerate() {
            all.push((k * 6000, Event::On { key: *key, ch: 0, vel: 0.4 + 0.1 * k as f32 }));
            all.push((42_000 + k * 500, Event::Off { key: *key, ch: 0, vel: 0.5 }));
        }
    }
    all.sort_by_key(|e| e.0);
    all
}

/// One second of notes or of music.
fn play(it: &mut Instance, notes: &[(usize, Event)], input: &Sound, seconds: f32) {
    const BLOCK: usize = 256;
    let (mut l, mut r) = ([0f32; BLOCK], [0f32; BLOCK]);
    let mut events = Vec::with_capacity(64);
    for start in (0..(seconds * RATE) as usize).step_by(BLOCK) {
        l.copy_from_slice(&input.l[start..start + BLOCK]);
        r.copy_from_slice(&input.r[start..start + BLOCK]);
        events.extend(notes.iter().filter(|e| e.0 >= start && e.0 < start + BLOCK).map(|(t, e)| ((t - start) as u32, *e)));
        it.run.process(&mut l, &mut r, None, &mut events);
    }
}

fn used(spec: &'static Spec, sound: usize, notes: &[(usize, Event)], input: &Sound) -> Instance {
    let mut it = open(spec, sound);
    play(&mut it, notes, input, 1.0);
    // What the helper thread still brings has to be there too.
    std::thread::sleep(Duration::from_millis(60));
    play(&mut it, &[], input, 0.2);
    std::thread::sleep(Duration::from_millis(30));
    play(&mut it, &[], input, 0.1);
    it
}

fn test_sound(spec: &Spec) -> Sound {
    match spec.family {
        Family::Effect => music(RATE, 1.2),
        Family::Instrument => Sound { l: vec![0.0; 60_000], r: vec![0.0; 60_000], rate: RATE },
    }
}

struct Row {
    id: String,
    first: f64,
    peak: f64,
    second: f64,
    third: f64,
    other: f64,
    left: f64,
    private: f64,
    private_more: f64,
    load: f64,
}

const MB: f64 = 1024.0 * 1024.0;

/// Runs in a process of its own, so that nothing of the other plugins is in the way.
fn child(spec: &'static Spec) {
    let (notes, input) = (notes(spec), test_sound(spec));
    let count = (spec.presets)().len();
    // Everything that is made once for the program, such as the lists of names.
    let private = process().0 as f64;
    let start = LIVE.load(Relaxed) as f64;
    PEAK.store(LIVE.load(Relaxed), Relaxed);
    let live = || LIVE.load(Relaxed) as f64;
    let mut a = used(spec, 0, &notes, &input);
    let (one, peak, p1) = (live(), PEAK.load(Relaxed) as f64, process().0 as f64);
    let b = used(spec, 0, &notes, &input);
    let (two, p2) = (live(), process().0 as f64);
    let c = used(spec, 0, &notes, &input);
    let three = live();
    let d = used(spec, count / 2, &notes, &input);
    let four = live();
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = Instant::now();
        play(&mut a, &notes, &input, 1.0);
        best = best.min(t.elapsed().as_secs_f64());
    }
    drop((a, b, c, d));
    let left = live() - start;
    let m = |x: f64| x / MB;
    println!(
        "ROW\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        spec.id,
        m(one - start),
        m(peak - start),
        m(two - one),
        m(three - two),
        m(four - three),
        m(left),
        m(p1 - private),
        m(p2 - p1),
        best * 100.0
    );
}

fn table(ids: &[&str]) {
    let me = std::env::current_exe().expect("this program has a path");
    let mut rows = Vec::new();
    for id in ids {
        let out = Command::new(&me).args(["--child", id]).stderr(Stdio::inherit()).output().expect("the program starts again");
        let text = String::from_utf8_lossy(&out.stdout);
        let Some(line) = text.lines().find(|l| l.starts_with("ROW")) else {
            println!("{id}: no result, {:?}", out.status);
            continue;
        };
        let f: Vec<&str> = line.split('\t').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap_or(f64::NAN);
        rows.push(Row {
            id: f[1].into(),
            first: n(2),
            peak: n(3),
            second: n(4),
            third: n(5),
            other: n(6),
            left: n(7),
            private: n(8),
            private_more: n(9),
            load: n(10),
        });
    }
    rows.sort_by(|a, b| b.first.total_cmp(&a.first));
    println!("| Plugin | First | Peak | Second | Third | Other sound | Left | Private, first | Private, second | Load % |");
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut sum = [0f64; 8];
    for r in &rows {
        println!(
            "| {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.3} | {:.1} | {:.1} | {:.1} |",
            r.id, r.first, r.peak, r.second, r.third, r.other, r.left, r.private, r.private_more, r.load
        );
        for (s, x) in sum.iter_mut().zip([r.first, r.peak, r.second, r.third, r.other, r.left, r.private, r.private_more]) {
            *s += x;
        }
    }
    println!(
        "| **All {}** | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2} | {:.1} | {:.1} | |",
        rows.len(),
        sum[0],
        sum[1],
        sum[2],
        sum[3],
        sum[4],
        sum[5],
        sum[6],
        sum[7]
    );
}

fn sounds(spec: &'static Spec) {
    let (notes, input) = (notes(spec), test_sound(spec));
    let mut all = Vec::new();
    for (k, p) in (spec.presets)().iter().enumerate() {
        let start = LIVE.load(Relaxed);
        PEAK.store(start, Relaxed);
        let it = used(spec, k, &notes, &input);
        let (held, peak) = (LIVE.load(Relaxed) - start, PEAK.load(Relaxed) - start);
        drop(it);
        all.push((held as f64 / MB, peak as f64 / MB, k, p.name.clone()));
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{}: MB held, peak, sound", spec.name);
    for (held, peak, k, name) in &all {
        println!("{held:8.2} {peak:8.2}  {k:3} {name}");
    }
}

fn places(spec: &'static Spec, sound: usize) {
    let (notes, input) = (notes(spec), test_sound(spec));
    let start = LIVE.load(Relaxed);
    WATCH.store(true, Relaxed);
    NAMES.store(std::env::var_os("WRIGHT_NAMES").is_some(), Relaxed);
    let mut open = Vec::new();
    for turn in ["first instance", "second instance"] {
        // Clearing it frees a large block, which must not ask for the same lock again.
        INSIDE.with(|i| i.set(true));
        if let Ok(mut p) = PLACES.lock() {
            *p = None;
        }
        INSIDE.with(|i| i.set(false));
        let before = LIVE.load(Relaxed);
        open.push(used(spec, sound, &notes, &input));
        println!("\n{} sound {sound}, {turn}: {:.3} MB", spec.name, (LIVE.load(Relaxed) - before) as f64 / MB);
        INSIDE.with(|i| i.set(true));
        let mut groups: HashMap<(usize, String), (usize, usize)> = HashMap::new();
        if let Ok(p) = PLACES.lock() {
            for (n, place) in p.iter().flat_map(|p| p.values()) {
                let g = groups.entry((*n, place.clone())).or_default();
                g.0 += n;
                g.1 += 1;
            }
        }
        let mut groups: Vec<_> = groups.into_iter().collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.1.0));
        for ((size, place), (bytes, count)) in groups.iter().take(30) {
            println!("{:10.1} KB: {count:4} blocks of {size:8} bytes  {place}", *bytes as f64 / 1024.0);
        }
        drop(groups);
        INSIDE.with(|i| i.set(false));
    }
    WATCH.store(false, Relaxed);
    drop(open);
    println!("\nleft after closing: {} bytes", LIVE.load(Relaxed) as i64 - start as i64);
}

// Comparing two builds

fn songs(spec: &Spec, rate: f32) -> (Vec<(f32, Event)>, Option<Sound>) {
    if spec.family == Family::Effect {
        let mut m = music(rate, 1.6);
        m.l.resize((SECONDS * rate) as usize, 0.0);
        m.r.resize((SECONDS * rate) as usize, 0.0);
        return (Vec::new(), Some(m));
    }
    let mut all = Vec::new();
    // Low, high and in the middle, a chord with the pedal, one key twice.
    for (at, key, vel, held) in [
        (0.0, 36u8, 0.8, 0.5),
        (0.15, 60, 0.5, 0.5),
        (0.3, 84, 0.9, 0.3),
        (0.5, 48, 0.6, 0.6),
        (0.55, 55, 0.7, 0.6),
        (0.6, 64, 1.0, 0.6),
        (0.65, 71, 0.4, 0.5),
        (0.9, 60, 0.8, 0.5),
        (1.0, 38, 0.9, 0.4),
        (1.1, 42, 0.7, 0.2),
        (1.2, 45, 0.7, 0.4),
    ] {
        all.push((at, Event::On { key, ch: 0, vel }));
        all.push((at + held, Event::Off { key, ch: 0, vel: 0.5 }));
    }
    all.push((0.7, Event::Cc { ch: 0, cc: 64, value: 1.0 }));
    all.push((1.3, Event::Cc { ch: 0, cc: 64, value: 0.0 }));
    all.push((0.8, Event::Bend { ch: 0, semis: 0.5 }));
    all.push((1.0, Event::Bend { ch: 0, semis: 0.0 }));
    (all, None)
}

const SECONDS: f32 = 2.2;

/// Every sound, then the first ones at other rates, then changes from one sound to the next.
fn plan(spec: &'static Spec) -> Vec<(String, f32, Vec<Preset>)> {
    let all = (spec.presets)();
    let one = |p: &Preset| vec![p.clone()];
    let mut out: Vec<_> = all.iter().map(|p| (p.name.clone(), RATE, one(p))).collect();
    let few = (all.len() / 3).max(1);
    for p in all.iter().step_by(few) {
        out.push((format!("{} at 44.1", p.name), 44_100.0, one(p)));
        out.push((format!("{} at 96", p.name), 96_000.0, one(p)));
    }
    for k in 0..4 {
        let (a, b) = (&all[k * 7 % all.len()], &all[(k * 11 + 5) % all.len()]);
        out.push((format!("{} then {}", a.name, b.name), RATE, vec![a.clone(), b.clone()]));
    }
    out
}

fn render(spec: &'static Spec, rate: f32, sounds: &[Preset]) -> (Sound, f32) {
    let (events, input) = songs(spec, rate);
    let mut rig = Rig::new(spec, rate);
    let mut all = Sound { l: Vec::new(), r: Vec::new(), rate };
    let mut seconds = 0.0;
    for p in sounds {
        rig = rig.load(p);
        let t = Instant::now();
        let s = rig.play(&events, SECONDS, input.as_ref());
        seconds += t.elapsed().as_secs_f32();
        all.l.extend(s.l);
        all.r.extend(s.r);
    }
    (all, seconds)
}

/// The old build: writes everything into its output.
fn dump(spec: &'static Spec) {
    let mut out = std::io::stdout().lock();
    for (name, rate, sounds) in plan(spec) {
        let (s, seconds) = render(spec, rate, &sounds);
        let mut bytes = Vec::with_capacity(8 * s.l.len() + 64);
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend((s.l.len() as u32).to_le_bytes());
        bytes.extend(seconds.to_le_bytes());
        for x in s.l.iter().chain(&s.r) {
            bytes.extend(x.to_le_bytes());
        }
        if out.write_all(&bytes).is_err() {
            return;
        }
    }
}

/// The next rendering of the old build: name, sound, seconds that it took.
fn next(from: &mut impl Read) -> Option<(String, Sound, f32)> {
    let mut b = [0u8; 4];
    from.read_exact(&mut b).ok()?;
    let mut text = vec![0u8; u32::from_le_bytes(b) as usize];
    from.read_exact(&mut text).ok()?;
    from.read_exact(&mut b).ok()?;
    let n = u32::from_le_bytes(b) as usize;
    from.read_exact(&mut b).ok()?;
    let seconds = f32::from_le_bytes(b);
    let mut data = vec![0u8; 8 * n];
    from.read_exact(&mut data).ok()?;
    let x: Vec<f32> = data.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
    let name = String::from_utf8_lossy(&text).into_owned();
    Some((name, Sound { l: x[..n].to_vec(), r: x[n..].to_vec(), rate: RATE }, seconds))
}

/// The reverse of [`plan`]: what was played under this name. New sounds may have come since then.
fn meant(all: &[Preset], name: &str) -> Option<(f32, Vec<Preset>)> {
    let find = |n: &str| all.iter().find(|p| p.name == n).cloned();
    if let Some(p) = find(name) {
        return Some((RATE, vec![p]));
    }
    for (end, rate) in [(" at 44.1", 44_100.0), (" at 96", 96_000.0)] {
        if let Some(p) = name.strip_suffix(end).and_then(find) {
            return Some((rate, vec![p]));
        }
    }
    let at = name.match_indices(" then ");
    at.into_iter().find_map(|(k, t)| Some((RATE, vec![find(&name[..k])?, find(&name[k + t.len()..])?])))
}

fn compare(old: &str, spec: &'static Spec) {
    let mut other = Command::new(old).args(["--dump", spec.id]).stdout(Stdio::piped()).spawn().expect("the old build starts");
    let mut from = std::io::BufReader::new(other.stdout.take().expect("it writes"));
    let (mut times, mut count, mut same, mut worst) = ((0.0, 0.0), 0, 0, (-300f32, String::new()));
    let mut bad = Vec::new();
    let all = (spec.presets)();
    while let Some((name, was, before)) = next(&mut from) {
        let Some((rate, sounds)) = meant(&all, &name) else {
            println!("  {name}: this sound is gone");
            continue;
        };
        let (is, now) = render(spec, rate, &sounds);
        times.0 += before as f64;
        times.1 += now as f64;
        count += 1;
        let level = was.rms();
        let off = Sound {
            l: was.l.iter().zip(&is.l).map(|(a, b)| a - b).collect(),
            r: was.r.iter().zip(&is.r).map(|(a, b)| a - b).collect(),
            rate,
        };
        let d = if off.rms() == 0.0 { -300.0 } else { 20.0 * (off.rms() / level.max(1e-9)).log10() };
        same += (d == -300.0) as usize;
        if d.is_nan() {
            let wrong = |s: &Sound| s.l.iter().chain(&s.r).filter(|x| !x.is_finite()).count();
            println!("  {name}: {} numbers before and {} now are not numbers", wrong(&was), wrong(&is));
        }
        if d > worst.0 {
            worst = (d, name.clone());
        }
        if d > -80.0 {
            let apart = |k: usize| (off.l[k].abs().max(off.r[k].abs()) > level * 1e-4) as usize;
            let first = (0..off.l.len()).find(|k| apart(*k) == 1).unwrap_or(0) as f32 / rate;
            let long = (0..off.l.len()).map(apart).sum::<usize>() as f32 / rate;
            bad.push((d, format!("{name} (from {first:.3} s, {long:.3} s in all)")));
        }
    }
    let _ = other.kill();
    let _ = other.wait();
    println!(
        "{:16} {count} renderings, {same} identical, largest difference {:.0} dB ({}), time {:.2} s before, {:.2} s now ({:+.1} %)",
        spec.name,
        worst.0,
        worst.1,
        times.0,
        times.1,
        100.0 * (times.1 / times.0 - 1.0)
    );
    bad.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (d, name) in bad.iter().take(12) {
        println!("    {d:.0} dB  {name}");
    }
    if bad.len() > 12 {
        println!("    and {} more above -80 dB", bad.len() - 12);
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let find = |id: &str| wright_suite::ALL.iter().find(|p| p.0 == id).map(|p| p.1).unwrap_or_else(|| panic!("there is no plugin {id:?}"));
    let mut sound = 0;
    if let Some(i) = args.iter().position(|a| a == "--sound") {
        sound = args[i + 1].parse().expect("the number of a sound");
        args.drain(i..i + 2);
    }
    let mode = if args.first().is_some_and(|a| a.starts_with("--")) { args.remove(0) } else { String::new() };
    let old = if mode == "--compare" { args.remove(0) } else { String::new() };
    let mut ids: Vec<&str> = args.iter().map(String::as_str).collect();
    if ids.is_empty() {
        ids = wright_suite::ALL.iter().map(|p| p.0).collect();
    }
    match mode.as_str() {
        "" => table(&ids),
        "--child" => child(find(ids[0])),
        "--dump" => dump(find(ids[0])),
        "--sounds" => ids.iter().for_each(|id| sounds(find(id))),
        "--where" => ids.iter().for_each(|id| places(find(id), sound)),
        "--compare" => ids.iter().for_each(|id| compare(&old, find(id))),
        other => panic!("{other} is not known, see the top of examples/memory.rs"),
    }
}

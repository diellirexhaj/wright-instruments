use super::*;
use crate::allocations;
use crate::catalog;
use crate::examples::{BEEP, CRASH, CUT, HALF, OCTAVE};
use std::time::Duration;
use wright_core::Spec;
use wright_core::harness::{Sound, music};

const RATE: f32 = 48_000.0;
/// Short enough that notes start with the block.
const N: usize = 256;
/// After so many blocks a new plugin has faded in.
const FADED: usize = 10;

struct Rig {
    stage: Stage,
    wires: Wires,
    board: Arc<Board>,
    /// Heavy work is done at once and not by a helper, so that every run sounds the same.
    exact: bool,
    /// Counts the calls of the allocator. Without it the first one ends the test.
    calls: Option<usize>,
}

impl Rig {
    fn new() -> Self {
        let board = Arc::new(Board::default());
        let (stage, wires) = Stage::new(RATE, board.clone());
        Self { stage, wires, board, exact: false, calls: None }
    }

    fn line(&mut self, all: &[&Arc<Plugin>]) {
        let known: Vec<u32> = self.stage.line.iter().map(|u| u.plugin.key).collect();
        let mut keys = [0; PLACES];
        for (k, p) in keys.iter_mut().zip(all) {
            *k = p.key;
            if !known.contains(&p.key) {
                self.order(Order::Put(Unit::new((*p).clone(), RATE, self.exact)));
            }
        }
        self.order(Order::Line(keys, all.len()));
    }

    fn order(&mut self, o: Order) {
        assert!(self.wires.orders.push(o).is_ok(), "the queue is full");
    }

    fn play(&mut self, e: Event) {
        self.wires.keys.push((now(), e)).unwrap();
    }

    fn on(&mut self, key: u8) {
        self.play(Event::On { key, ch: 0, vel: 1.0 });
    }

    fn off(&mut self, key: u8) {
        self.play(Event::Off { key, ch: 0, vel: 0.5 });
    }

    fn run(&mut self, blocks: usize) -> [Vec<f32>; 2] {
        self.run_with(blocks, None)
    }

    fn run_with(&mut self, blocks: usize, live: Option<&Sound>) -> [Vec<f32>; 2] {
        let mut out = [vec![0.0; blocks * N], vec![0.0; blocks * N]];
        for k in 0..blocks {
            let part = k * N..(k + 1) * N;
            let input = live.map(|s| [&s.l[part.clone()], &s.r[part.clone()]]);
            let [l, r] = &mut out;
            let work = || self.stage.process(input, &mut l[part.clone()], &mut r[part]);
            match &mut self.calls {
                _ if self.exact => work(),
                Some(calls) => *calls += allocations::calls(work).1,
                None => allocations::none(work),
            }
        }
        out
    }

    /// Everything that came back, thrown away here.
    fn waste(&mut self) -> Vec<u32> {
        let mut keys = Vec::new();
        while let Ok(w) = self.wires.waste.pop() {
            if let Waste::Unit(u) = w {
                keys.push(u.plugin.key);
            }
        }
        keys
    }
}

fn largest_step(x: &[f32]) -> f32 {
    x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}

fn loudness(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}

/// Loudness of one tone in a sound.
fn tone(x: &[f32], key: u8) -> f32 {
    Sound { l: x.to_vec(), r: x.to_vec(), rate: RATE }.tone(440.0 * ((key as f32 - 69.0) / 12.0).exp2())
}

/// What the plugins do one after the other without this program around them.
fn alone(specs: &[&'static Spec], notes: &[(usize, Event)], blocks: usize) -> [Vec<f32>; 2] {
    let mut runs: Vec<Runner> = specs.iter().map(|s| Plugin::new(s).runner(RATE, true)).collect();
    let mut out = [vec![0.0; blocks * N], vec![0.0; blocks * N]];
    let mut beat = 0.0;
    for k in 0..blocks {
        let [l, r] = &mut out;
        for run in &mut runs {
            let mut events: Vec<(u32, Event)> = notes.iter().filter(|n| n.0 == k).map(|n| (0, n.1)).collect();
            run.ctx.beat = beat;
            run.process(&mut l[k * N..(k + 1) * N], &mut r[k * N..(k + 1) * N], None, &mut events);
        }
        beat += 2.0 / RATE as f64 * N as f64;
    }
    out
}

fn compare(specs: &[&'static Spec]) {
    let names: Vec<_> = specs.iter().map(|s| s.name).collect();
    let on = |key| Event::On { key, ch: 0, vel: 0.8 };
    let off = |key| Event::Off { key, ch: 0, vel: 0.5 };
    let notes = [(FADED, on(60)), (20, on(67)), (60, off(60)), (90, off(67))];
    let blocks = 150;
    let wanted = alone(specs, &notes, blocks);
    let mut rig = Rig { exact: true, ..Rig::new() };
    let plugins: Vec<_> = specs.iter().map(|s| Plugin::new(s)).collect();
    rig.line(&plugins.iter().collect::<Vec<_>>());
    let mut got = [Vec::new(), Vec::new()];
    for k in 0..blocks {
        for (_, e) in notes.iter().filter(|n| n.0 == k) {
            rig.play(*e);
        }
        let [l, r] = rig.run(1);
        got[0].extend(l);
        got[1].extend(r);
    }
    for (wanted, got) in wanted.iter().zip(&got) {
        let (wanted, got) = (&wanted[FADED * N..], &got[FADED * N..]);
        assert!(loudness(wanted) > 1e-5, "{names:?} is silent");
        let error = wanted.iter().zip(got).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert_eq!(error, 0.0, "{names:?}");
    }
}

#[test]
fn a_chain_sounds_like_its_plugins_one_after_the_other() {
    compare(&[&BEEP]);
    compare(&[&BEEP, &HALF, &CUT]);
    compare(&[&BEEP, &CUT, &HALF]);
}

#[test]
fn the_order_can_be_heard() {
    let peak = |specs: &[&'static Spec]| {
        let mut rig = Rig::new();
        let plugins: Vec<_> = specs.iter().map(|s| Plugin::new(s)).collect();
        rig.line(&plugins.iter().collect::<Vec<_>>());
        rig.run(10);
        rig.on(69);
        let [l, _] = rig.run(60);
        l.iter().fold(0f32, |a, x| a.max(x.abs()))
    };
    assert!((peak(&[&BEEP, &HALF, &CUT]) - 0.08).abs() < 0.001);
    assert!((peak(&[&BEEP, &CUT, &HALF]) - 0.04).abs() < 0.001);
}

#[test]
fn every_plugin_sounds_the_same_as_alone() {
    for spec in catalog::all() {
        match spec.family {
            Family::Instrument => compare(&[spec]),
            Family::Effect if spec.sends => {}
            Family::Effect => compare(&[&BEEP, spec]),
        }
    }
}

#[test]
fn all_plugins_play_without_asking_for_memory_and_none_crashes() {
    let input = music(RATE, 2.0);
    let first = catalog::all().find(|s| s.family == Family::Instrument).unwrap_or(&BEEP);
    let mut faults = Vec::new();
    for spec in catalog::all() {
        // All that ask for memory are named at the end, so that one run finds them all.
        let mut rig = Rig { calls: Some(0), ..Rig::new() };
        rig.board.set_feed(Feed::Live);
        let (a, b) = (Plugin::new(first), Plugin::new(spec));
        let line: &[&Arc<Plugin>] = if spec.family == Family::Instrument { &[&b] } else { &[&a, &b] };
        rig.line(line);
        for (k, key) in [(0, 48), (1, 60), (2, 72)] {
            rig.on(key);
            rig.play(Event::Cc { ch: 0, cc: 64, value: (k % 2) as f32 });
            rig.play(Event::Bend { ch: 0, semis: 0.5 });
            let [l, r] = rig.run_with(80, Some(&input));
            rig.off(key);
            if spec.heavy.is_some() {
                // The helper needs a moment, and what it made has to arrive while we watch.
                std::thread::sleep(Duration::from_millis(150));
            }
            assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() <= 1.0), "{}", spec.name);
        }
        assert!(!b.broken.load(Relaxed), "{}", spec.name);
        if let Some(calls) = rig.calls.filter(|c| *c > 0) {
            faults.push(format!("{}: {calls}", spec.name));
        }
    }
    assert!(faults.is_empty(), "calls of the allocator on the audio thread: {}", faults.join(", "));
}

#[test]
fn plugins_come_and_go_while_notes_sound() {
    let mut rig = Rig::new();
    let beep = Plugin::new(&BEEP);
    rig.line(&[&beep]);
    rig.run(10);
    rig.on(69);
    let steady = largest_step(&rig.run(60)[0]);
    let half = Plugin::new(&HALF);
    let cut = Plugin::new(&CUT);
    let mut all = rig.run(1)[0].clone();
    let lines: [&[&Arc<Plugin>]; 7] =
        [&[&beep, &half], &[&beep, &half, &cut], &[&beep, &cut, &half], &[&beep, &cut], &[&cut, &beep], &[&beep], &[&beep, &half]];
    for line in lines {
        rig.line(line);
        // Also when the next change comes before the last one is over.
        for blocks in [1, 20] {
            all.extend(&rig.run(blocks)[0]);
        }
    }
    let step = largest_step(&all);
    // A change of place is a very short fade, which is a little steeper than the tone itself.
    assert!(step < steady * 1.6, "{step} instead of {steady}");
    assert!(loudness(&all[all.len() - 4 * N..]) > 0.05, "it still plays");
    // Those that were taken out have come back to be thrown away.
    let waste = rig.waste();
    assert!(waste.contains(&half.key) && waste.contains(&cut.key), "{waste:?}");
}

#[test]
fn another_instrument_takes_over_without_a_click() {
    let mut rig = Rig::new();
    let (a, b) = (Plugin::new(&BEEP), Plugin::new(&BEEP));
    rig.line(&[&a]);
    rig.run(10);
    rig.on(69);
    let steady = largest_step(&rig.run(60)[0]);
    rig.line(&[&b]);
    rig.on(72);
    let [l, _] = rig.run(60);
    assert!(largest_step(&l) < 2.5 * steady);
    assert_eq!(rig.waste(), [a.key]);
    // The new one knows only its own note.
    assert!(tone(&l[40 * N..], 72) > 20.0 * tone(&l[40 * N..], 69));
}

#[test]
fn hundreds_of_changes_in_a_row_do_no_harm() {
    let specs: Vec<&'static Spec> = [&BEEP, &HALF, &CUT, &OCTAVE].into_iter().collect();
    let mut plugins: Vec<Arc<Plugin>> = specs.iter().map(|s| Plugin::new(s)).collect();
    let mut rig = Rig::new();
    let mut seed = 7u32;
    let mut dice = |n: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % n
    };
    for k in 0..600 {
        match dice(5) {
            0 if plugins.len() < 9 => {
                let at = dice(plugins.len() as u32 + 1) as usize;
                plugins.insert(at, Plugin::new(specs[dice(4) as usize]));
            }
            1 if !plugins.is_empty() => drop(plugins.remove(dice(plugins.len() as u32) as usize)),
            2 if plugins.len() > 1 => {
                let (a, b) = (dice(plugins.len() as u32) as usize, dice(plugins.len() as u32) as usize);
                plugins.swap(a, b);
            }
            3 => rig.on(40 + dice(40) as u8),
            _ => rig.off(40 + dice(40) as u8),
        }
        rig.line(&plugins.iter().collect::<Vec<_>>());
        let blocks = 1 + dice(3) as usize;
        let [l, r] = rig.run(blocks);
        assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() <= 1.0), "{k}");
        rig.waste();
    }
    rig.run(40);
    let now: Vec<u32> = rig.stage.line.iter().map(|u| u.plugin.key).collect();
    assert_eq!(now, plugins.iter().map(|p| p.key).collect::<Vec<_>>());
}

#[test]
fn a_plugin_that_crashes_is_left_out() {
    let mut rig = Rig::new();
    let (beep, crash) = (Plugin::new(&BEEP), Plugin::new(&CRASH));
    rig.line(&[&beep, &crash]);
    rig.on(69);
    // The message about the crash may ask for memory, so it is not watched here.
    let mut l = vec![0.0; 200 * N];
    let mut r = l.clone();
    for (l, r) in l.chunks_mut(N).zip(r.chunks_mut(N)) {
        rig.stage.process(None, l, r);
    }
    assert!(crash.broken.load(Relaxed) && !beep.broken.load(Relaxed));
    assert!(loudness(&l[100 * N..]) > 0.05);
}

#[test]
fn notes_of_a_plugin_go_on_to_the_next_and_out() {
    let mut rig = Rig::new();
    let (octave, beep) = (Plugin::new(&OCTAVE), Plugin::new(&BEEP));
    rig.line(&[&octave, &beep]);
    let (port, mut out) = RingBuffer::new(16);
    rig.order(Order::MidiOut(Some(Box::new(port))));
    rig.run(10);
    rig.on(57);
    let [l, _] = rig.run(80);
    let late = &l[40 * N..];
    assert!(tone(late, 69) > 30.0 * tone(late, 57));
    rig.off(57);
    rig.run(1);
    assert_eq!(out.pop().unwrap(), [0x90, 69, 127]);
    assert_eq!(out.pop().unwrap(), [0x80, 69, 64]);
    // Switched off, it lets the keys through.
    octave.switch(false);
    rig.run(20);
    rig.on(57);
    let [l, _] = rig.run(80);
    assert!(tone(&l[40 * N..], 57) > 30.0 * tone(&l[40 * N..], 69));
}

#[test]
fn the_input_is_heard_only_as_the_source() {
    let mut rig = Rig::new();
    let input = Sound { l: vec![0.3; 100 * N], r: vec![-0.2; 100 * N], rate: RATE };
    let [l, _] = rig.run_with(40, Some(&input));
    assert!(l.iter().all(|x| *x == 0.0));
    rig.board.set_feed(Feed::Live);
    let [l, r] = rig.run_with(40, Some(&input));
    assert_eq!((l[39 * N], r[39 * N]), (0.3, -0.2));
    assert!(largest_step(&l) < 0.001);
    rig.board.live_open.store(false, Relaxed);
    let [l, _] = rig.run_with(40, Some(&input));
    assert_eq!(l[39 * N], 0.0);
    assert!((rig.board.live[0].take() - 0.3).abs() < 1e-6);
}

#[test]
fn a_file_plays_with_the_time_and_can_be_sought() {
    let mut rig = Rig::new();
    let n = 20 * N;
    let tape = Tape { left: (0..n).map(|i| i as f32 / n as f32 * 0.5).collect(), right: vec![0.1; n] };
    rig.order(Order::Tape(Some(Arc::new(tape))));
    rig.board.set_feed(Feed::File);
    let [l, _] = rig.run(4);
    assert!(l.iter().all(|x| *x == 0.0), "it waits for the start");
    rig.order(Order::Play(0.0));
    rig.run(10);
    assert!((rig.board.file_at.get() - 0.5).abs() < 0.02);
    rig.board.file_seek.set(0.75);
    let [l, _] = rig.run(3);
    assert!((l[2 * N] - 0.5 * (0.75 + 0.1)).abs() < 0.001, "{}", l[2 * N]);
    // Around and around.
    rig.run(50);
    assert!(rig.board.playing.load(Relaxed));
    rig.board.file_loops.store(false, Relaxed);
    rig.run(25);
    assert!(!rig.board.playing.load(Relaxed), "it ends the time");
    assert!(rig.run(2)[0].iter().all(|x| *x == 0.0));
}

#[test]
fn it_counts_in_and_the_metronome_is_not_recorded() {
    let dir = std::env::temp_dir().join(format!("wright-count-{}", std::process::id()));
    let mut rig = Rig::new();
    let beep = Plugin::new(&BEEP);
    rig.line(&[&beep]);
    rig.run(10);
    rig.board.metronome.store(true, Relaxed);
    let (take, recording) = crate::recorder::start(&dir, "Count", RATE, 120.0, 4).unwrap();
    rig.order(Order::Record(Box::new(take)));
    rig.order(Order::Play(4.0));
    // Four beats at 120 are two seconds.
    let count = 2 * RATE as usize / N;
    let [mut l, _] = rig.run(count - 1);
    assert!(!rig.board.playing.load(Relaxed));
    l.extend(&rig.run(1)[0]);
    assert!(rig.board.playing.load(Relaxed));
    assert_eq!(rig.board.beat(), 0.0);
    let clicks: Vec<usize> = (0..4).map(|k| l[k * 24_000..(k + 1) * 24_000].iter().position(|x| x.abs() > 0.05).unwrap()).collect();
    assert!(clicks.iter().all(|c| *c < 60), "{clicks:?}");
    // Nearly one beat later comes a note.
    let next = (RATE as usize / 2) / N - 1;
    rig.run(next);
    rig.on(69);
    let at = rig.board.beat();
    rig.run(50);
    rig.off(69);
    rig.run(50);
    rig.order(Order::EndRecord);
    rig.order(Order::Stop);
    rig.run(1);
    assert!(!rig.board.playing.load(Relaxed));
    rig.waste();
    let path = loop {
        match recording.done() {
            Some(crate::recorder::Done::Saved(path)) => break path,
            Some(other) => panic!("{other:?}"),
            None => std::thread::sleep(std::time::Duration::from_millis(5)),
        }
    };
    let table = wright_core::audio::read(&path, 100.0).unwrap();
    let left: Vec<f32> = table[1..].iter().step_by(2).copied().collect();
    let first = left.iter().position(|x| x.abs() > 1e-4).unwrap();
    // Nothing but the note: no click of the metronome before it.
    let place = first as f64 / RATE as f64 * 2.0;
    assert!((place - at).abs() < 0.01, "{place} {at}");
    let song = crate::smf::read(&std::fs::read(path.with_extension("mid")).unwrap()).unwrap();
    assert_eq!(song.events.len(), 2);
    assert!((song.events[0].0 - at).abs() < 0.01);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_volume_is_last_and_nothing_is_too_loud() {
    let mut rig = Rig::new();
    let input = Sound { l: vec![3.0; 200 * N], r: vec![-3.0; 200 * N], rate: RATE };
    rig.board.set_feed(Feed::Live);
    let [l, _] = rig.run_with(100, Some(&input));
    assert!(l.iter().all(|x| x.abs() <= 1.0));
    assert!(rig.board.limited.take() > 0.0);
    rig.board.volume.set(0.0);
    let [l, _] = rig.run_with(10, Some(&input));
    assert_eq!(l[9 * N], 0.0);
}

//! What each plugin promises, measured.

mod rise;
mod scratch;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use wright_core::Event;
use wright_core::harness::{Rig, Sound};

/// Counts what this thread asks for: how often, and how many bytes it holds.
struct Counting;

thread_local! {
    static ASKED: Cell<(usize, isize)> = const { Cell::new((0, 0)) };
}

fn count(times: usize, bytes: isize) {
    let _ = ASKED.try_with(|c| c.set((c.get().0 + times, c.get().1 + bytes)));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(1, l.size() as isize);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        count(1, -(l.size() as isize));
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static MEMORY: Counting = Counting;

/// How often the code asked for memory or gave it back, and how many bytes it kept.
fn asked<T>(f: impl FnOnce() -> T) -> (T, usize, isize) {
    let before = ASKED.with(Cell::get);
    let out = f();
    let after = ASKED.with(Cell::get);
    (out, after.0 - before.0, after.1 - before.1)
}

/// A song that runs, from a beat on.
fn song(rig: &mut Rig, beat: f64, tempo: f32) {
    rig.run.ctx.playing = true;
    rig.run.ctx.beat = beat;
    rig.run.ctx.tempo = tempo;
}

fn on(at: f32, key: u8) -> (f32, Event) {
    (at, Event::On { key, ch: 0, vel: 0.8 })
}

fn off(at: f32, key: u8) -> (f32, Event) {
    (at, Event::Off { key, ch: 0, vel: 0.5 })
}

/// Seconds at which the sound is first louder than this.
fn first_over(s: &Sound, level: f32) -> f32 {
    (0..s.l.len()).find(|i| s.l[*i].abs().max(s.r[*i].abs()) > level).map_or(f32::MAX, |i| i as f32 / s.rate)
}

fn decibels(x: f32) -> f32 {
    wright_dsp::to_db(x.max(1e-9))
}

/// The loudest stretch of this many seconds: average in dB, and where it begins.
fn loudest(s: &Sound, long: f32) -> (f32, f32) {
    let n = ((long * s.rate) as usize).clamp(1, s.l.len());
    let hop = (n / 8).max(1);
    let mut best = (0f32, 0usize);
    for at in (0..=s.l.len() - n).step_by(hop) {
        let e: f32 = s.l[at..at + n].iter().chain(&s.r[at..at + n]).map(|x| x * x).sum();
        if e > best.0 {
            best = (e, at);
        }
    }
    (decibels((best.0 / (2 * n) as f32).sqrt()), best.1 as f32 / s.rate)
}

/// Energy in eight bands and twenty stretches of time, in dB: what a sound looks like from far away.
fn look(s: &Sound) -> Vec<f32> {
    use wright_dsp::svf::{Svf, Tune};
    let mut out = Vec::new();
    let part = s.l.len() / 20;
    for b in 0..8 {
        let tune = Tune::q(70.0 * 2.25f32.powi(b), 1.6, s.rate);
        let mut f = Svf::default();
        let mut sums = [0f32; 20];
        for (i, (a, c)) in s.l.iter().zip(&s.r).enumerate() {
            let x = f.tick(0.5 * (a + c), &tune).band;
            if let Some(e) = sums.get_mut(i / part.max(1)) {
                *e += x * x;
            }
        }
        out.extend(sums.map(|e| decibels((e / part as f32).sqrt()).max(-70.0)));
    }
    out
}

/// Average difference of two looks in dB, the level left out.
fn apart(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let mean = a.iter().zip(b).map(|(x, y)| x - y).sum::<f32>() / n;
    a.iter().zip(b).map(|(x, y)| (x - y - mean).abs()).sum::<f32>() / n
}

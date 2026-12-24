//! What the plugins promise, measured.

mod filter;
mod gate;
mod glitch;
mod phase;
mod pump;

use wright_core::harness::{Rig, Sound};

/// A sound that stands still, so that what comes out is the gain itself.
fn level(rate: f32, seconds: f32) -> Sound {
    let n = (seconds * rate) as usize;
    Sound { l: vec![0.5; n], r: vec![0.5; n], rate }
}

/// Largest change from one sample to the next.
fn largest_step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

/// Plays a sound in blocks of this size with the host's position given at the start of every
/// block, as a host does. `jump` moves the song somewhere else at a time in seconds.
fn hosted(rig: &mut Rig, input: &Sound, tempo: f32, block: usize, from: f64, jump: Option<(f32, f64)>) -> Sound {
    let rate = rig.run.ctx.rate;
    let mut out = Sound { l: input.l.clone(), r: input.r.clone(), rate };
    let n = out.l.len();
    let step = tempo as f64 / 60.0 / rate as f64;
    let mut origin = (0usize, from);
    let mut jumped = false;
    let mut events = Vec::new();
    for start in (0..n).step_by(block) {
        let end = (start + block).min(n);
        if let Some((t, to)) = jump
            && !jumped
            && start as f32 >= t * rate
        {
            origin = (start, to);
            jumped = true;
        }
        rig.run.ctx.tempo = tempo;
        rig.run.ctx.playing = true;
        rig.run.ctx.beat = origin.1 + (start - origin.0) as f64 * step;
        rig.run.process(&mut out.l[start..end], &mut out.r[start..end], None, &mut events);
    }
    out
}

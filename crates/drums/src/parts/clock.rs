//! The time of a groove. It follows the host, or runs on its own, and cuts the beat into pieces
//! that fit without a gap, so that no step is lost and none is played twice.

use wright_core::{Ctx, Event};

pub const RUN: &[&str] = &["Off", "With the host", "Always"];

#[derive(Clone, Default)]
pub struct Clock {
    end: f64,
    pub running: bool,
    /// Beat at which a run that is not bound to the host has started.
    from: f64,
}

impl Clock {
    /// Where the groove is now, in beats.
    pub fn now(&self) -> f64 {
        self.end
    }

    /// The beats from and to which these samples last, if the groove runs. `run` is one of
    /// [`RUN`]. The second number tells whether it has just started or jumped.
    pub fn turn(&mut self, ctx: &Ctx, run: usize, samples: usize) -> Option<(f64, f64, bool)> {
        let on = run == 2 || (run == 1 && ctx.playing);
        if !on {
            self.running = false;
            return None;
        }
        let fresh = !self.running;
        if fresh && !ctx.playing {
            // Without a host the groove starts with its first beat.
            self.from = ctx.beat;
        } else if ctx.playing {
            self.from = 0.0;
        }
        self.running = true;
        let now = ctx.beat - self.from;
        // Hosts tell the time with a small error.
        let jump = fresh || (now - self.end).abs() > 0.02;
        let start = if jump { now } else { self.end };
        // A little ahead or behind is caught up slowly.
        let drift = if jump { 0.0 } else { (now - self.end) * 0.05 };
        self.end = start + (ctx.beats_per_sample() * samples as f64 + drift).max(0.0);
        Some((start, self.end, jump))
    }
}

/// Notes that were sent out and have to end.
#[derive(Clone)]
pub struct Sent {
    open: [(u8, i64); 48],
}

impl Default for Sent {
    fn default() -> Self {
        Self { open: [(255, 0); 48] }
    }
}

impl Sent {
    /// Sends a note that lasts `samples`, `offset` samples from now.
    pub fn on(&mut self, ctx: &mut Ctx, key: u8, vel: f32, offset: usize, samples: i64) {
        if ctx.out.len() + 2 > ctx.out.capacity() {
            return;
        }
        let at = ctx.now + offset as u32;
        if let Some(slot) = self.open.iter_mut().find(|s| s.0 == key) {
            ctx.out.push((at, Event::Off { key, ch: 0, vel: 0.5 }));
            slot.0 = 255;
        }
        ctx.out.push((at, Event::On { key, ch: 0, vel }));
        if let Some(slot) = self.open.iter_mut().find(|s| s.0 == 255) {
            *slot = (key, samples + offset as i64);
        }
    }

    /// Time goes on; ends what is over.
    pub fn pass(&mut self, ctx: &mut Ctx, samples: usize) {
        for s in &mut self.open {
            if s.0 != 255 {
                s.1 -= samples as i64;
                if s.1 <= 0 && ctx.out.len() < ctx.out.capacity() {
                    ctx.out.push((ctx.now, Event::Off { key: s.0, ch: 0, vel: 0.5 }));
                    s.0 = 255;
                }
            }
        }
    }

    pub fn all_off(&mut self, ctx: &mut Ctx) {
        for s in &mut self.open {
            if s.0 != 255 && ctx.out.len() < ctx.out.capacity() {
                ctx.out.push((ctx.now, Event::Off { key: s.0, ch: 0, vel: 0.5 }));
                s.0 = 255;
            }
        }
    }
}

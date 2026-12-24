//! What a device calls when it needs sound: it brings the input and the plugins together.

use super::bridge::Report;
use crate::stage::{BLOCK, Stage};

/// The sound comes up in this time after a start.
const RISE_SECONDS: f32 = 0.05;

/// Where the input comes from.
pub trait Source {
    /// Fills a block. Its first sample will be heard at `plays`, in seconds.
    fn read(&mut self, left: &mut [f32], right: &mut [f32], plays: f64);

    /// False at the start, while nothing should be heard.
    fn is_settled(&self) -> bool;
}

impl Source for super::relay::Relay {
    fn read(&mut self, left: &mut [f32], right: &mut [f32], plays: f64) {
        Self::read(self, left, right, plays);
    }

    fn is_settled(&self) -> bool {
        Self::is_settled(self)
    }
}

#[cfg(any(not(windows), test))]
impl Source for super::bridge::Drain {
    fn read(&mut self, left: &mut [f32], right: &mut [f32], plays: f64) {
        Self::read(self, left, right, plays);
    }

    fn is_settled(&self) -> bool {
        Self::is_settled(self)
    }
}

/// Fills the blocks of the output device. It neither asks for memory nor waits.
pub struct Player {
    stage: Stage,
    live: [[f32; BLOCK]; 2],
    /// Loudness of the input and of everything, from 0 to 1.
    heard: f32,
    gain: f32,
    rise: f32,
    rate: f64,
    started: bool,
}

impl Player {
    pub fn new(stage: Stage, rate: f64) -> Self {
        Self { stage, live: [[0.0; BLOCK]; 2], heard: 0.0, gain: 0.0, rise: 1.0 / (RISE_SECONDS * rate as f32), rate, started: false }
    }

    /// Plays the next samples. The first of them will be heard at `plays`.
    pub fn play(&mut self, mut source: Option<&mut dyn Source>, left: &mut [f32], right: &mut [f32], mut plays: f64) {
        if !self.started {
            self.started = true;
            processor::calm();
        }
        for (left, right) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            let n = left.len();
            let [a, b] = &mut self.live;
            let (a, b) = (&mut a[..n], &mut b[..n]);
            let live = source.as_mut().map(|source| {
                source.read(a, b, plays);
                let rise = if source.is_settled() { self.rise } else { 0.0 };
                if self.heard < 1.0 {
                    for (a, b) in a.iter_mut().zip(b.iter_mut()) {
                        self.heard = (self.heard + rise).min(1.0);
                        *a *= self.heard;
                        *b *= self.heard;
                    }
                }
                [&*a, &*b]
            });
            plays += n as f64 / self.rate;
            self.stage.process(live, left, right);
            if self.gain < 1.0 {
                for (l, r) in left.iter_mut().zip(right) {
                    self.gain = (self.gain + self.rise).min(1.0);
                    *l *= self.gain;
                    *r *= self.gain;
                }
            }
        }
    }

    /// Fills interleaved samples. The first two channels get left and right, a single one gets
    /// both, all others stay silent.
    #[cfg(any(not(windows), test))]
    pub fn fill<T>(
        &mut self,
        mut source: Option<&mut dyn Source>,
        out: &mut [T],
        channels: usize,
        mut plays: f64,
        convert: impl Fn(f32) -> T,
    ) {
        let channels = channels.max(1);
        let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
        for part in out.chunks_mut(BLOCK * channels) {
            let n = part.len() / channels;
            let (left, right) = (&mut left[..n], &mut right[..n]);
            self.play(source.as_mut().map(|s| &mut **s as &mut dyn Source), left, right, plays);
            plays += n as f64 / self.rate;
            for ((frame, l), r) in part.chunks_exact_mut(channels).zip(left).zip(right) {
                for (channel, x) in frame.iter_mut().enumerate() {
                    *x = convert(match channel {
                        0 if channels == 1 => (*l + *r) * 0.5,
                        0 => *l,
                        1 => *r,
                        _ => 0.0,
                    });
                }
            }
        }
    }
}

/// Tells the delay from a key to its sound when there is no input: the time until the output
/// plays, and on average half a step until somebody looks at the keys.
pub(super) fn tell_without_input(report: &Report, now: f64, plays: f64, step_seconds: f64) {
    report.delay_is(plays - now + 0.5 * step_seconds);
}

/// Settings of the processor for sound.
mod processor {
    /// Numbers that are too small to be heard count as zero on this thread. Calculating with
    /// them takes up to a hundred times longer, just when everything fades away.
    #[allow(unsafe_code)]
    pub fn calm() {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: reads and writes the control register for floating point numbers of this
        // thread. The two bits only change how tiny numbers are rounded.
        unsafe {
            let mut now = 0u32;
            std::arch::asm!("stmxcsr [{}]", in(reg) &mut now, options(nostack, preserves_flags));
            now |= 0x8040;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &now, options(nostack, preserves_flags));
        }
        #[cfg(target_arch = "aarch64")]
        // SAFETY: as above, for this processor.
        unsafe {
            let mut now: u64;
            std::arch::asm!("mrs {}, fpcr", out(reg) now, options(nomem, nostack, preserves_flags));
            now |= 1 << 24;
            std::arch::asm!("msr fpcr, {}", in(reg) now, options(nomem, nostack, preserves_flags));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::bridge::{Wires, bridge};
    use super::*;
    use crate::allocations;
    use crate::board::{Board, Feed};
    use std::sync::Arc;

    #[test]
    fn channels_are_filled_in_blocks_of_any_size() {
        for channels in [1, 2, 6] {
            let board = Arc::new(Board::default());
            board.set_feed(Feed::Live);
            let (stage, _wires) = Stage::new(48000.0, board);
            let mut player = Player::new(stage, 48000.0);
            let (mut feed, mut drain, _) = bridge(Wires { channels: 1, pair: [0, 0], from: 48000.0, to: 48000.0, one_clock: false });
            let mut heard = vec![0.0f32; channels];
            for n in 0..200usize {
                let string = |i: usize| (std::f32::consts::TAU * 196.0 * (n * 1200 + i) as f32 / 48000.0).sin() * 0.05;
                let input: Vec<f32> = (0..1200).map(string).collect();
                let time = n as f64 * 0.025;
                feed.push(&input, time, time, |x| x);
                let mut out = vec![7.0f32; 1200 * channels];
                allocations::none(|| player.fill(Some(&mut drain), &mut out, channels, time, |x| x));
                for frame in out.chunks(channels) {
                    for (peak, x) in heard.iter_mut().zip(frame) {
                        *peak = peak.max(x.abs());
                    }
                }
            }
            for (channel, peak) in heard.iter().enumerate() {
                assert_eq!(*peak > 0.04, channel < 2, "{channel} of {channels}: {peak}");
                assert!(*peak <= 0.06);
            }
        }
    }
}

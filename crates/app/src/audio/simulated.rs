//! Devices that do not exist. A synthetic guitar plays into the input, and nobody hears what
//! comes out. For tests, and to look at the program without touching any sound device.

use super::bridge::Report;
use super::player::{Player, Source};
use super::pour::Pour;
use super::relay::{Moment, Pace, Relay};
use super::{Backend, Devices, Failed, Input, Opened, Output, Wish};
use crate::stage::Stage;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const INPUT: &str = "Simulated interface";
pub const BROKEN: &str = "Simulated interface that is unplugged";
pub const REASON: &str = "The interface was unplugged.";
const OUTPUT: &str = "Nobody hears this";
const RATE: f64 = 48000.0;
/// 3 ms, like most devices.
const BLOCK: usize = 144;

pub struct Simulated;

/// A few plucked strings, again and again.
fn guitar() -> Vec<f32> {
    let notes = [40.0f32, 47.0, 52.0, 56.0, 59.0, 64.0, 59.0, 56.0];
    let step = (RATE * 0.3) as usize;
    let mut out = vec![0.0f32; notes.len() * step];
    for (k, note) in notes.iter().enumerate() {
        let hz = 440.0 * ((note - 69.0) / 12.0).exp2();
        for i in 0..step {
            let t = i as f32 / RATE as f32;
            let partials = (1..8).map(|h| {
                let h = h as f32;
                (std::f32::consts::TAU * hz * h * t).sin() / h * (-t * (3.0 + 2.0 * h)).exp()
            });
            // Smooth at both ends.
            let ends = (t * 800.0).min(1.0) * ((step - i) as f32 / 400.0).min(1.0);
            out[k * step + i] = partials.sum::<f32>() * 0.12 * ends;
        }
    }
    out
}

struct Running {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Backend for Simulated {
    fn devices(&mut self) -> Result<Devices, String> {
        let input = |name: &str| Input { name: name.into(), channels: 2, microphone: false };
        Ok(Devices { inputs: vec![input(INPUT), input(BROKEN)], outputs: vec![Output { name: OUTPUT.into(), headphones: true }] })
    }

    fn open(&mut self, wish: &Wish, listen: bool, make: &mut dyn FnMut(f32) -> Stage, failed: Failed) -> Result<Opened, String> {
        let name = wish.input.clone().unwrap_or_default();
        if listen && name != INPUT && name != BROKEN {
            return Err(format!("{name} is not connected."));
        }
        let broken = listen && name == BROKEN;
        let guitar = guitar();
        let report = Arc::new(Report::default());
        let pace = Pace { rate: RATE, step: BLOCK };
        let mut relay = listen.then(|| Relay::new(pace, pace, false, report.clone()));
        let mut pour = Pour::new(RATE, BLOCK, report.clone());
        let mut player = Player::new(make(RATE as f32), RATE);
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let run = move || {
            let started = Instant::now();
            let clock = || started.elapsed().as_secs_f64();
            let seconds = |blocks: usize| (blocks * BLOCK) as f64 / RATE;
            let (mut left, mut right) = ([0.0; 8 * BLOCK], [0.0; 8 * BLOCK]);
            // When everything that was played so far is over, and the time for the last block.
            let (mut end, mut worked) = (0.0f64, 0.0);
            let mut n = 0;
            while !stopped.load(Relaxed) {
                if broken && n == 60 {
                    failed(REASON.into());
                    return;
                }
                let now = clock();
                let waiting = ((end - now).max(0.0) * RATE) as usize;
                let plays = end.max(now);
                let samples = match &mut relay {
                    Some(relay) => {
                        let block: [f32; BLOCK] = std::array::from_fn(|i| guitar[(n * BLOCK + i) % guitar.len()]);
                        relay.captured(&block, &block, seconds(n), now);
                        relay.wanted(&Moment { now, waiting, room: left.len(), took: false, worked })
                    }
                    None => {
                        let samples = pour.wanted(waiting, left.len());
                        pour.poured(samples, now, plays);
                        samples
                    }
                };
                let source = relay.as_mut().map(|r| r as &mut dyn Source);
                player.play(source, &mut left[..samples], &mut right[..samples], plays);
                worked = clock() - now;
                end = plays + samples as f64 / RATE;
                n += 1;
                thread::sleep(Duration::from_secs_f64((seconds(n + 1) - clock()).max(0.0)));
            }
        };
        let thread = thread::Builder::new().name("wright-simulated".into()).spawn(run).map_err(|e| e.to_string())?;
        Ok(Opened {
            _streams: Box::new(Running { stop, thread: Some(thread) }),
            report,
            step: BLOCK as u32,
            hint: None,
            tick: None,
            output: OUTPUT.into(),
            summary: "Simulated at 48 kHz. No sound device is open.".into(),
        })
    }

    fn is_real(&self) -> bool {
        false
    }
}

//! Plays through Windows with as little delay as it allows.

use super::bridge::Report;
use super::devices::{Chosen, is_wireless, summary};
use super::player::{Player, Source};
use super::pour::Pour;
use super::relay::{Moment, Pace, Relay};
use super::{Failed, Hint, Opened, Wish};
use crate::stage::Stage;
use cpal::Device;
use cpal::traits::DeviceTrait;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use wright_wasapi::{Client, Ear, Fault, Output, Shape, Side, default_output, is_used_by_others, software_volume};

/// The largest number of samples per step that is no more than what the devices offer anyway.
const FEW: u32 = 128;

/// Who decides how much is handed over.
enum Way {
    /// The input sets the pace.
    Relay(Box<Relay>),
    /// There is only an output.
    Pour(Pour),
}

/// Everything that runs on the sound thread.
struct Voice {
    way: Way,
    player: Player,
    volume: Arc<AtomicU32>,
    gain: f32,
}

impl Client for Voice {
    fn captured(&mut self, left: &[f32], right: &[f32], recorded: f64, now: f64) {
        if let Way::Relay(relay) = &mut self.way {
            relay.captured(left, right, recorded, now);
        }
    }

    fn wanted(&mut self, output: &Output) -> usize {
        match &mut self.way {
            Way::Relay(relay) => relay.wanted(&Moment {
                now: output.now,
                waiting: output.waiting,
                room: output.room,
                took: output.took,
                worked: output.worked,
            }),
            Way::Pour(pour) => pour.wanted(output.waiting, output.room),
        }
    }

    fn fill(&mut self, left: &mut [f32], right: &mut [f32], now: f64, plays: f64) {
        let source = match &mut self.way {
            Way::Relay(relay) => Some(&mut **relay as &mut dyn Source),
            Way::Pour(pour) => {
                pour.poured(left.len(), now, plays);
                None
            }
        };
        self.player.play(source, left, right, plays);
        let volume = f32::from_bits(self.volume.load(Relaxed));
        if volume == 1.0 && self.gain == 1.0 {
            return;
        }
        let step = (volume - self.gain) / left.len().max(1) as f32;
        for (l, r) in left.iter_mut().zip(right) {
            self.gain += step;
            *l *= self.gain;
            *r *= self.gain;
        }
        self.gain = volume;
    }
}

pub(super) fn open(wish: &Wish, chosen: &Chosen, make: &mut dyn FnMut(f32) -> Stage, failed: Failed) -> Result<Opened, String> {
    let id = |device: &Device| {
        let id = device.id().map(|id| id.id().to_owned());
        id.map_err(super::devices::explain)
    };
    let input = chosen.input.as_ref().map(|(_, d)| id(d)).transpose()?;
    let output = id(&chosen.output.1)?;
    // Taking a device away from somebody who is listening to it would be rude.
    let in_use = [input.as_ref().is_some_and(|i| is_used_by_others(Some(i))), is_used_by_others(Some(&output))];
    let alone = [input.is_some() && !wish.share && !in_use[0], !wish.share && !in_use[1]];

    let report = Arc::new(Report::default());
    let volume = Arc::new(AtomicU32::new(1f32.to_bits()));
    let mut attempt = |alone: [bool; 2]| {
        let ask = wright_wasapi::Wish {
            input: input.clone().map(|id| Ear { id, channel: wish.channel as usize, pair: wish.stereo, alone: alone[0] }),
            output: Some(output.clone()),
            step: wish.step,
            output_alone: alone[1],
        };
        let level = software_volume(Some(&output)).filter(|_| alone[1]);
        volume.store(level.unwrap_or(1.0).to_bits(), Relaxed);
        let build = |shape: &Shape| -> Box<dyn Client> {
            let pace = |side: &Side| Pace { rate: side.rate as f64, step: side.step as usize };
            let to = pace(&shape.output);
            let way = match &shape.input {
                Some(input) => Way::Relay(Box::new(Relay::new(pace(input), to, !shape.output.alone, report.clone()))),
                None => Way::Pour(Pour::new(to.rate, to.step, report.clone())),
            };
            Box::new(Voice {
                way,
                player: Player::new(make(to.rate as f32), to.rate),
                gain: f32::from_bits(volume.load(Relaxed)),
                volume: volume.clone(),
            })
        };
        let failed = failed.clone();
        let opened = wright_wasapi::open(ask, build, move |why| failed(explain(why)));
        opened.map(|(stream, shape)| (stream, shape, level.is_some()))
    };
    let mut result = attempt(alone);
    for other in [[false, true], [true, false], [false, false]] {
        let less = other != alone && (0..2).all(|i| alone[i] || !other[i]);
        if less && matches!(result, Err(f) if f != Fault::Gone && f != Fault::Denied) {
            result = attempt(other);
        }
    }
    let (stream, shape, follows_volume) = result.map_err(explain)?;

    let to = shape.output.rate as f64;
    let step_ms = 1000.0 * shape.output.step as f64 / to;
    let usual = wish.output.is_none().then(|| output.clone());
    let tick = move || {
        if follows_volume && let Some(level) = software_volume(Some(&output)) {
            volume.store(level.to_bits(), Relaxed);
        }
        // Somebody has plugged in headphones, or chosen another output in the system.
        usual.as_ref().is_some_and(|old| default_output().is_ok_and(|new| new != *old))
    };
    Ok(Opened {
        _streams: Box::new(stream),
        report,
        step: shape.output.step,
        hint: hint(wish, &shape, in_use, is_wireless(&chosen.output.1)),
        tick: Some(Box::new(tick)),
        output: chosen.output.0.clone(),
        summary: summary(wish, chosen, shape.input.map(|i| i.rate as f64), to, step_ms),
    })
}

/// A shared device with steps this short leaves little to gain, in seconds.
const SHORT: f64 = 0.004;

/// The first thing that would make the delay shorter.
fn hint(wish: &Wish, shape: &Shape, in_use: [bool; 2], wireless: bool) -> Option<Hint> {
    let sides = [Some(shape.output), shape.input];
    let slow = |s: &Side| !s.alone && s.step as f64 / s.rate as f64 > SHORT;
    let shared = sides.iter().flatten().any(slow);
    if wireless {
        Some(Hint::Wireless)
    } else if wish.share {
        shared.then_some(Hint::Share)
    } else if shared && in_use.contains(&true) {
        Some(Hint::InUse)
    } else if shared {
        Some(Hint::Refused)
    } else if wish.step.is_some_and(|b| b > FEW) {
        Some(Hint::Step)
    } else {
        None
    }
}

fn explain(why: Fault) -> String {
    match why {
        Fault::Gone => "The device is gone or its settings have changed. Check the cable and start again.".into(),
        Fault::Busy => "Another program has the device for itself. Close it, or let it share the device.".into(),
        Fault::Denied => "Windows does not let programs use this input. Look for microphone access in the privacy settings.".into(),
        Fault::Unsupported => {
            "The device does not work with any format that this program knows. Look for its sample rate in the sound settings of Windows."
                .into()
        }
        Fault::Other(number) => format!("The device does not work (error {number:#010x})."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(alone: bool) -> Side {
        Side { rate: 48000, channels: 2, step: 480, alone }
    }

    #[test]
    fn the_hint_names_what_would_help() {
        let shape = |input: Option<bool>, output| Shape { input: input.map(side), output: side(output) };
        let wish = Wish { share: false, ..Wish::default() };
        let none = [false, false];
        assert_eq!(hint(&wish, &shape(Some(true), true), none, false), None);
        assert_eq!(hint(&wish, &shape(None, true), none, false), None);
        assert_eq!(hint(&wish, &shape(None, true), none, true), Some(Hint::Wireless));
        assert_eq!(hint(&wish, &shape(Some(true), false), none, false), Some(Hint::Refused));
        assert_eq!(hint(&wish, &shape(None, false), [false, true], false), Some(Hint::InUse));
        let sharing = Wish::default();
        assert_eq!(hint(&sharing, &shape(None, false), none, false), Some(Hint::Share));
        let quick = Shape { input: None, output: Side { step: 128, ..side(false) } };
        assert_eq!(hint(&sharing, &quick, none, false), None);
        let large = Wish { step: Some(512), ..wish };
        assert_eq!(hint(&large, &shape(None, true), none, false), Some(Hint::Step));
    }
}

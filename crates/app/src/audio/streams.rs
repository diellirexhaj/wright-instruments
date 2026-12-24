//! Plays through the sound system of macOS or Linux, which calls the program separately for the
//! input and for the output.

use super::bridge::{Drain, Feed, Wires, bridge};
use super::devices::{Chosen, explain, is_wireless, summary};
use super::player::{Player, Source, tell_without_input};
use super::{Failed, Hint, Opened, Report, Wish};
use crate::stage::Stage;
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{
    BufferSize, Device, ErrorKind, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig, StreamInstant, SupportedBufferSize,
    SupportedStreamConfig,
};
use std::sync::Arc;
use std::time::Duration;

/// Time that a device gets to answer.
const PATIENCE: Option<Duration> = Some(Duration::from_secs(5));
/// Samples per step when the player has not chosen. Where that is too few, the sound breaks off
/// at first and the next start asks for more.
const FEW: u32 = if cfg!(target_os = "macos") { 64 } else { 128 };

pub(super) fn open(wish: &Wish, chosen: &Chosen, make: &mut dyn FnMut(f32) -> Stage, failed: Failed) -> Result<Opened, String> {
    let first = open_with(wish.step.or(Some(FEW)), wish, chosen, make, failed.clone());
    if first.is_err() && wish.step.is_none() {
        // Some systems accept only their own size.
        return open_with(None, wish, chosen, make, failed);
    }
    first
}

fn open_with(
    buffer: Option<u32>,
    wish: &Wish,
    chosen: &Chosen,
    make: &mut dyn FnMut(f32) -> Stage,
    failed: Failed,
) -> Result<Opened, String> {
    let output = &chosen.output.1;
    let ear = match &chosen.input {
        Some((_, input)) => Some((input, input.default_input_config().map_err(explain)?)),
        None => None,
    };
    let to = output_config(output, ear.as_ref().map(|e| &e.1))?;
    let to_rate = to.sample_rate() as f64;
    let step_of = |stream: &Stream| stream.buffer_size().ok().or(buffer).unwrap_or(FEW);
    let mut player = Some(Player::new(make(to_rate as f32), to_rate));
    let mut fill = |way| Fill { player: player.take(), way };

    let (streams, report, step): (Box<dyn std::any::Any + Send>, _, _) = match &ear {
        Some((input, from)) => {
            let first = wish.channel as usize;
            let same = matches!((input.id(), output.id()), (Ok(a), Ok(b)) if a == b);
            let (feed, drain, report) = bridge(Wires {
                channels: from.channels().max(1) as usize,
                pair: [first, first + wish.stereo as usize],
                from: from.sample_rate() as f64,
                to: to_rate,
                one_clock: same,
            });
            let in_stream = open_input(input, from, buffer, feed, failed.clone())?;
            let out_stream = open_output(output, &to, buffer, fill(Way::Bridge(Box::new(drain))), failed)?;
            out_stream.play().map_err(explain)?;
            in_stream.play().map_err(explain)?;
            let step = step_of(&out_stream);
            (Box::new((in_stream, out_stream)), report, step)
        }
        None => {
            let report = Arc::new(Report::default());
            let way = Way::Alone(report.clone());
            let out_stream = open_output(output, &to, buffer, fill(way), failed)?;
            out_stream.play().map_err(explain)?;
            let step = step_of(&out_stream);
            (Box::new(out_stream), report, step)
        }
    };

    Ok(Opened {
        _streams: streams,
        report,
        step,
        hint: if is_wireless(output) {
            Some(Hint::Wireless)
        } else if wish.step.is_some_and(|b| b > FEW) {
            Some(Hint::Step)
        } else {
            None
        },
        tick: None,
        output: chosen.output.0.clone(),
        summary: summary(wish, chosen, ear.as_ref().map(|e| e.1.sample_rate() as f64), to_rate, step as f64 / to_rate * 1000.0),
    })
}

/// Where the output gets the input from.
enum Way {
    Bridge(Box<Drain>),
    /// There is none.
    Alone(Arc<Report>),
}

struct Fill {
    /// There from the first to the last call.
    player: Option<Player>,
    way: Way,
}

/// The output at the sample rate of the input if it can do that, otherwise as it is.
fn output_config(output: &Device, input: Option<&SupportedStreamConfig>) -> Result<SupportedStreamConfig, String> {
    let usual = output.default_output_config().map_err(explain)?;
    let Some(input) = input.filter(|i| i.sample_rate() != usual.sample_rate()) else {
        return Ok(usual);
    };
    let mut all = output.supported_output_configs().map_err(explain)?;
    let same = all.find_map(|c| {
        let alike = c.channels() == usual.channels() && c.sample_format() == usual.sample_format();
        c.try_with_sample_rate(input.sample_rate()).filter(|_| alike)
    });
    Ok(same.unwrap_or(usual))
}

fn stream_config(config: &SupportedStreamConfig, buffer: Option<u32>) -> StreamConfig {
    let buffer_size = match (buffer, config.buffer_size()) {
        (Some(n), SupportedBufferSize::Range { min, max }) => BufferSize::Fixed(n.clamp(*min, *max)),
        (Some(n), SupportedBufferSize::Unknown) => BufferSize::Fixed(n),
        (None, _) => BufferSize::Default,
    };
    StreamConfig { buffer_size, ..config.config() }
}

/// Both streams use one clock of the system.
fn seconds(time: StreamInstant) -> f64 {
    time.as_nanos() as f64 * 1e-9
}

/// Passes on what stops the sound, and nothing else.
fn watch(failed: Failed) -> impl FnMut(cpal::Error) + Send + 'static {
    move |e| match e.kind() {
        ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged => {}
        _ => failed(explain(e)),
    }
}

fn open_input(device: &Device, config: &SupportedStreamConfig, buffer: Option<u32>, feed: Feed, failed: Failed) -> Result<Stream, String> {
    fn build<T: SizedSample>(device: &Device, config: StreamConfig, mut feed: Feed, failed: Failed) -> Result<Stream, cpal::Error>
    where
        f32: FromSample<T>,
    {
        let callback = move |data: &[T], info: &cpal::InputCallbackInfo| {
            let time = info.timestamp();
            let (recorded, now) = (seconds(time.capture), seconds(time.callback));
            feed.push(data, recorded, now, f32::from_sample);
        };
        device.build_input_stream(config, callback, watch(failed), PATIENCE)
    }
    let settings = stream_config(config, buffer);
    let stream = match config.sample_format() {
        SampleFormat::F32 => build::<f32>(device, settings, feed, failed),
        SampleFormat::I16 => build::<i16>(device, settings, feed, failed),
        SampleFormat::I24 => build::<cpal::I24>(device, settings, feed, failed),
        SampleFormat::I32 => build::<i32>(device, settings, feed, failed),
        SampleFormat::F64 => build::<f64>(device, settings, feed, failed),
        other => {
            return Err(format!("The input works with {other}, which is not supported."));
        }
    };
    stream.map_err(explain)
}

fn open_output(device: &Device, config: &SupportedStreamConfig, buffer: Option<u32>, fill: Fill, failed: Failed) -> Result<Stream, String> {
    fn build<T: SizedSample + FromSample<f32>>(
        device: &Device,
        config: StreamConfig,
        mut fill: Fill,
        failed: Failed,
    ) -> Result<Stream, cpal::Error> {
        let channels = config.channels as usize;
        let rate = config.sample_rate as f64;
        let callback = move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
            let time = info.timestamp();
            let (now, plays) = (seconds(time.callback), seconds(time.playback));
            let Some(player) = &mut fill.player else {
                return;
            };
            let source = match &mut fill.way {
                Way::Bridge(drain) => Some(&mut **drain as &mut dyn Source),
                Way::Alone(report) => {
                    let step = data.len() as f64 / channels.max(1) as f64 / rate;
                    tell_without_input(report, now, plays, step);
                    None
                }
            };
            player.fill(source, data, channels, plays, T::from_sample);
        };
        device.build_output_stream(config, callback, watch(failed), PATIENCE)
    }
    let settings = stream_config(config, buffer);
    let stream = match config.sample_format() {
        SampleFormat::F32 => build::<f32>(device, settings, fill, failed),
        SampleFormat::I16 => build::<i16>(device, settings, fill, failed),
        SampleFormat::I24 => build::<cpal::I24>(device, settings, fill, failed),
        SampleFormat::I32 => build::<i32>(device, settings, fill, failed),
        SampleFormat::F64 => build::<f64>(device, settings, fill, failed),
        other => {
            return Err(format!("The output works with {other}, which is not supported."));
        }
    };
    stream.map_err(explain)
}

//! The thread that carries the sound.

use crate::Fault;
use crate::device::{Capture, Event, Render, Shape, Wish, open_all, start_com};
use crate::format;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{HANDLE, WAIT_FAILED, WAIT_TIMEOUT};
use windows::Win32::Media::Audio::AUDCLNT_BUFFERFLAGS_SILENT;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{
    AVRT_PRIORITY_CRITICAL, AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, AvSetMmThreadPriority, SetEvent,
    WaitForMultipleObjects,
};
use windows::core::w;

/// Largest number of frames that a client is asked for at once, unless the device itself wants
/// more in one piece.
pub const MOST: usize = 2048;
/// A device that says nothing for this long has stopped, in milliseconds.
const PATIENCE: u32 = 4000;

/// What the output says after every wake-up. Times are in seconds of the system's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Output {
    pub now: f64,
    /// Frames that were handed over and that the device has not taken yet.
    pub waiting: usize,
    /// Frames that could be handed over now.
    pub room: usize,
    /// The device has just taken a step. One that follows an input never says so.
    pub took: bool,
    /// How long it took from waking up to handing over the last frames.
    pub worked: f64,
}

/// Whoever works on the sound. Everything is called from one thread that must not wait.
pub trait Client: Send {
    /// The next frames of the input, which have just come. The first of them was recorded at
    /// `recorded`. Without an input this is never called.
    fn captured(&mut self, left: &[f32], right: &[f32], recorded: f64, now: f64);

    /// How many frames to hand over now. An output that is taken alone without an input swaps
    /// whole buffers and does not ask.
    fn wanted(&mut self, output: &Output) -> usize;

    /// Fills the next frames. The first of them will be heard at `plays`.
    fn fill(&mut self, left: &mut [f32], right: &mut [f32], now: f64, plays: f64);
}

/// Sound that is running. It stops when this is dropped.
pub struct Stream {
    stop: Arc<Event>,
    ended: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

// SAFETY: event handles belong to the process and may be used from any thread.
unsafe impl Send for Event {}
// SAFETY: as above; `SetEvent` and waiting are made for several threads.
unsafe impl Sync for Event {}

impl Drop for Stream {
    fn drop(&mut self) {
        self.ended.store(true, Relaxed);
        // SAFETY: the event lives as long as this value.
        let _ = unsafe { SetEvent(self.stop.0) };
        if let Some(thread) = self.thread.take()
            && thread.thread().id() != thread::current().id()
        {
            let _ = thread.join();
        }
    }
}

/// Opens the devices, lets `make` build the client for them, and starts. `failed` is called
/// when the sound stops by itself.
pub fn open(
    wish: Wish,
    make: impl FnOnce(&Shape) -> Box<dyn Client>,
    failed: impl Fn(Fault) + Send + 'static,
) -> Result<(Stream, Shape), Fault> {
    let stop = Arc::new(Event::new()?);
    let ended = Arc::new(AtomicBool::new(false));
    let (say, hear) = channel();
    let (give, get) = channel();
    let run = {
        let (stop, ended) = (stop.clone(), ended.clone());
        // The objects of the system stay on the thread that has made them.
        move || {
            let mut started = false;
            match play(&wish, &stop, &ended, &say, &get, &mut started) {
                Err(why) if started => failed(why),
                Err(why) => drop(say.send(Err(why))),
                Ok(()) => {}
            }
        }
    };
    let thread = thread::Builder::new().name("wright-sound".into()).spawn(run).map_err(|_| Fault::Other(0))?;
    let stream = Stream { stop, ended, thread: Some(thread) };
    let shape = hear.recv().unwrap_or(Err(Fault::Other(0)))?;
    let _ = give.send(make(&shape));
    // Started, or why not.
    hear.recv().unwrap_or(Err(Fault::Other(0)))?;
    Ok((stream, shape))
}

/// Raises the thread above everything that is not sound.
struct Priority(Option<HANDLE>);

impl Priority {
    fn raise() -> Self {
        let mut task = 0;
        // SAFETY: the name is a constant; the handle is given back below.
        unsafe {
            let handle = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task).ok();
            if let Some(handle) = handle {
                let _ = AvSetMmThreadPriority(handle, AVRT_PRIORITY_CRITICAL);
            }
            Self(handle)
        }
    }
}

impl Drop for Priority {
    fn drop(&mut self) {
        if let Some(handle) = self.0 {
            // SAFETY: the handle comes from `raise`, on the same thread.
            let _ = unsafe { AvRevertMmThreadCharacteristics(handle) };
        }
    }
}

/// The clock that WASAPI uses for its time stamps.
struct Clock {
    seconds: f64,
}

impl Clock {
    fn new() -> Self {
        let mut frequency = 0;
        // SAFETY: writes one number.
        let _ = unsafe { QueryPerformanceFrequency(&mut frequency) };
        Self { seconds: 1.0 / frequency.max(1) as f64 }
    }

    fn now(&self) -> f64 {
        let mut count = 0;
        // SAFETY: writes one number.
        let _ = unsafe { QueryPerformanceCounter(&mut count) };
        count as f64 * self.seconds
    }
}

/// Stops the devices when the thread leaves, whatever the reason.
struct Running<'a>(Option<&'a Capture>, &'a Render);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        // SAFETY: the clients are initialised.
        unsafe {
            if let Some(capture) = self.0 {
                let _ = capture.client.Stop();
            }
            let _ = self.1.client.Stop();
        }
    }
}

fn play(
    wish: &Wish,
    stop: &Event,
    ended: &AtomicBool,
    say: &Sender<Result<Shape, Fault>>,
    get: &Receiver<Box<dyn Client>>,
    started: &mut bool,
) -> Result<(), Fault> {
    start_com();
    let (capture, render, shape) = open_all(wish)?;
    let _ = say.send(Ok(shape));
    let Ok(mut client) = get.recv() else {
        return Ok(());
    };
    let _priority = Priority::raise();
    let size = MOST.max(if render.swaps() { render.room as usize } else { 0 });
    let mut desk = Desk { left: vec![0.0; size], right: vec![0.0; size], written: 0, worked: 0.0, clock: Clock::new(), render: &render };
    let mut hands = capture.as_ref().map(|capture| {
        let channels = capture.side.channels.max(1) as usize;
        let ear = wish.input.clone().unwrap_or_default();
        let left = ear.channel.min(channels - 1);
        let right = if ear.pair && left + 1 < channels { left + 1 } else { left };
        Hands {
            capture,
            channels: [left, right],
            left: vec![0.0; capture.room.max(1) as usize],
            right: vec![0.0; capture.room.max(1) as usize],
        }
    });

    let mut handles = vec![stop.0];
    handles.extend(capture.as_ref().map(|c| c.event.0));
    handles.extend(render.event.as_ref().map(|e| e.0));
    let from_input = capture.is_some().then_some(1);
    let from_output = render.event.as_ref().map(|_| handles.len() as u32 - 1);
    let _running = Running(capture.as_ref(), &render);
    // SAFETY: the clients are initialised and have their events.
    unsafe {
        // Something has to lie in the buffer before an output that is taken alone starts.
        let first = if render.swaps() { render.room } else { render.side.step };
        desk.silence(first as usize)?;
        if let Some(capture) = &capture {
            capture.client.Start()?;
        }
        render.client.Start()?;
    }
    *started = true;
    let _ = say.send(Ok(shape));
    while !ended.load(Relaxed) {
        // SAFETY: the handles live as long as this function.
        let woke = unsafe { WaitForMultipleObjects(&handles, false, PATIENCE) };
        if woke == WAIT_FAILED || woke == WAIT_TIMEOUT {
            return Err(Fault::Gone);
        }
        if woke.0 == 0 {
            continue;
        }
        if let Some(hands) = &mut hands
            && (Some(woke.0) == from_input || !hands.capture.side.alone)
        {
            hands.read(client.as_mut(), &desk.clock)?;
        }
        desk.write(client.as_mut(), Some(woke.0) == from_output)?;
    }
    Ok(())
}

/// Takes what the input brings.
struct Hands<'a> {
    capture: &'a Capture,
    channels: [usize; 2],
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Hands<'_> {
    /// Hands everything that the input has to the client.
    fn read(&mut self, client: &mut dyn Client, clock: &Clock) -> Result<(), Fault> {
        let Capture { service, kind, side, .. } = self.capture;
        let channels = side.channels as usize;
        let now = clock.now();
        loop {
            let (mut data, mut frames, mut flags, mut taken) = (std::ptr::null_mut(), 0, 0, 0);
            // SAFETY: the system lends `frames` frames in the agreed format until
            // `ReleaseBuffer`, and they are not touched after that.
            unsafe {
                // An input that is taken alone has one packet per event. Asked twice, it gives
                // the last one again.
                if !side.alone && service.GetNextPacketSize()? == 0 {
                    return Ok(());
                }
                service.GetBuffer(&mut data, &mut frames, &mut flags, None, Some(&mut taken))?;
                if frames == 0 {
                    return Ok(());
                }
                let n = (frames as usize).min(self.left.len());
                let (left, right) = (&mut self.left[..n], &mut self.right[..n]);
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    left.fill(0.0);
                    right.fill(0.0);
                } else {
                    let bytes = std::slice::from_raw_parts(data, n * channels * kind.bytes());
                    format::take(*kind, bytes, channels, self.channels[0], left);
                    format::take(*kind, bytes, channels, self.channels[1], right);
                }
                service.ReleaseBuffer(frames)?;
                // Some drivers give the time at which the block was complete.
                let length = n as f64 / side.rate as f64;
                client.captured(left, right, (taken as f64 * 1e-7).min(now - length), now);
            }
            if side.alone {
                return Ok(());
            }
        }
    }
}

struct Desk<'a> {
    left: Vec<f32>,
    right: Vec<f32>,
    /// Frames handed over since the start.
    written: u64,
    worked: f64,
    clock: Clock,
    render: &'a Render,
}

impl Desk<'_> {
    fn write(&mut self, client: &mut dyn Client, took: bool) -> Result<(), Fault> {
        let now = self.clock.now();
        if self.render.swaps() {
            if took {
                self.fill(client, self.render.room as usize, now)?;
            }
            return Ok(());
        }
        // SAFETY: a plain question.
        let waiting = unsafe { self.render.client.GetCurrentPadding() }?;
        let room = (self.render.room - waiting.min(self.render.room)) as usize;
        let mut wanted = client.wanted(&Output { now, waiting: waiting as usize, room, took, worked: self.worked }).min(room);
        let anything = wanted > 0;
        while wanted > 0 {
            let n = wanted.min(MOST);
            self.fill(client, n, now)?;
            wanted -= n;
        }
        if anything {
            self.worked = self.clock.now() - now;
        }
        Ok(())
    }

    fn fill(&mut self, client: &mut dyn Client, n: usize, now: f64) -> Result<(), Fault> {
        let plays = self.plays(now);
        client.fill(&mut self.left[..n], &mut self.right[..n], now, plays);
        self.put(n)
    }

    /// When the next frame that is handed over will be heard, as far as the device knows.
    fn plays(&self, now: f64) -> f64 {
        let (mut position, mut at) = (0, 0);
        // SAFETY: writes two numbers.
        let known = unsafe { self.render.clock.GetPosition(&mut position, Some(&mut at)) };
        if known.is_err() || at == 0 {
            return now;
        }
        let played = position as f64 / self.render.frequency;
        at as f64 * 1e-7 + self.written as f64 / self.render.side.rate as f64 - played
    }

    fn silence(&mut self, frames: usize) -> Result<(), Fault> {
        self.left.fill(0.0);
        self.right.fill(0.0);
        self.put(frames.min(self.left.len()).min(self.render.room as usize))
    }

    /// Hands over the first `n` frames.
    fn put(&mut self, n: usize) -> Result<(), Fault> {
        let channels = self.render.side.channels as usize;
        let kind = self.render.kind;
        // SAFETY: the system lends room for `n` frames in the agreed format until
        // `ReleaseBuffer`; `n` is never more than what is free.
        unsafe {
            let data = self.render.service.GetBuffer(n as u32)?;
            let bytes = std::slice::from_raw_parts_mut(data, n * channels * kind.bytes());
            format::put(kind, &self.left[..n], &self.right[..n], channels, bytes);
            self.render.service.ReleaseBuffer(n as u32, 0)?;
        }
        self.written += n as u64;
        Ok(())
    }
}

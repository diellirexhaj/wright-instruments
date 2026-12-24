//! The sound devices. A thread of its own looks for them, starts and stops them and follows what
//! happens to them, because any of that may take a moment.

// Windows uses only its report and its interpolator, outside of the tests.
#[cfg_attr(windows, allow(dead_code))]
mod bridge;
mod devices;
mod player;
mod pour;
mod relay;
mod simulated;
// Tests build it everywhere, so that a mistake shows on Windows as well.
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod streams;
#[cfg(windows)]
mod windows;

use crate::board::Board;
use bridge::{Interpolator, Report};

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub use devices::System;
pub use simulated::Simulated;

use crate::stage::Stage;

/// Devices are looked for again after this time, while somebody looks at the list.
const LOOK_AGAIN: Duration = Duration::from_secs(3);
/// Running devices are looked after this often.
const TICK: Duration = Duration::from_millis(500);
/// Samples per step that are tried one after the other when the sound keeps breaking off.
const STEPS: [u32; 4] = [128, 256, 512, 1024];
/// So many gaps within this time are too many.
const TOO_MANY: u32 = 4;
const WITHIN: Duration = Duration::from_secs(10);
/// A device that has failed is tried again after these times, in milliseconds. Somebody who pulls
/// out the headphones wants to go on playing, not to look for a button.
const AGAIN: [u64; 6] = [300, 1000, 2000, 4000, 8000, 15000];
/// What has played for so long has not failed at once.
const STEADY: Duration = Duration::from_secs(10);

/// What the player has chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    /// None is whatever the system uses.
    pub output: Option<String>,
    pub input: Option<String>,
    /// Counted from 0.
    pub channel: u16,
    /// This channel and the next one are left and right.
    pub stereo: bool,
    /// Samples per step. None is as few as the devices manage.
    pub step: Option<u32>,
    /// Other programs can be heard on the same devices.
    pub share: bool,
}

impl Default for Wish {
    fn default() -> Self {
        // The program starts to play by itself, and that must not silence anybody else.
        Self { output: None, input: None, channel: 0, stereo: false, step: None, share: true }
    }
}

/// Something that would make the delay shorter. Only Windows has devices that one program can have
/// for itself.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    /// The player lets other programs use the devices as well.
    Share,
    /// Another program was using a device at the start.
    InUse,
    /// The driver or the system does not let a program have the device alone.
    Refused,
    /// Bluetooth.
    Wireless,
    /// The player has chosen large steps.
    Step,
}

impl Hint {
    pub fn text(self) -> &'static str {
        match self {
            Self::Share => {
                "It can be much faster: choose \"This program alone\". Other programs are then silent on the same output while you play."
            }
            Self::InUse => {
                "It can be much faster: another program was using the device when the sound started, so it is shared. Close that program, then start the sound again here."
            }
            Self::Refused => {
                "The system does not let programs have this device alone, which would be faster. In the sound settings of Windows, open the device, then its advanced settings, and allow programs to take exclusive control."
            }
            Self::Wireless => {
                "This output is wireless, which adds a long delay that no program can avoid. Plug in headphones or speakers with a cable."
            }
            Self::Step => {
                "Smaller steps are faster. With \"Automatic\", the smallest ones are used, and larger ones only if the sound breaks off."
            }
        }
    }
}

/// Where the time goes, in milliseconds and as far as the devices know.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delay {
    /// Until the input has a whole block and hands it over.
    pub input: f32,
    /// In the plugins.
    pub plugins: f32,
    /// Until the output plays it, with everything that waits on the way.
    pub output: f32,
}

impl Delay {
    pub fn total(&self) -> f32 {
        self.input + self.plugins + self.output
    }

    /// How it feels.
    pub fn verdict(&self) -> &'static str {
        match self.total() {
            x if x < 8.0 => "Feels immediate",
            x if x < 14.0 => "Good for playing",
            x if x < 25.0 => "You may feel it in fast passages",
            _ => "Too long for playing",
        }
    }

    pub fn text(&self) -> String {
        // Sound needs a millisecond for 34 cm.
        let metres = self.total() * 0.343;
        let input = if self.input > 0.0 { format!("input {:.1} ms, ", self.input) } else { String::new() };
        let parts = format!("{input}plugins {:.1} ms, output {:.1} ms", self.plugins, self.output);
        let parts = parts[..1].to_uppercase() + &parts[1..];
        format!("{parts}. It is as if the loudspeaker stood {metres:.0} m away. The converters add a little that no program can see.")
    }
}

/// Something that has sound devices.
pub trait Backend: Send {
    fn devices(&mut self) -> Result<Devices, String>;

    /// Starts to play. Without `listen` no input is touched. `make` is told the sample rate of
    /// the output and returns what fills it.
    fn open(&mut self, wish: &Wish, listen: bool, make: &mut dyn FnMut(f32) -> Stage, failed: Failed) -> Result<Opened, String>;

    /// MIDI is left alone when the sound is only simulated.
    fn is_real(&self) -> bool {
        true
    }
}

/// Called when a device stops working.
pub type Failed = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Devices {
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    pub name: String,
    pub channels: u16,
    /// Hears the room and with it the loudspeakers.
    pub microphone: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub name: String,
    /// Only the player hears it, so nothing can howl.
    pub headphones: bool,
}

/// Devices that are running.
pub struct Opened {
    /// Stops them when dropped.
    pub _streams: Box<dyn Any + Send>,
    pub report: Arc<Report>,
    /// Samples that the output takes at once.
    pub step: u32,
    /// What would make the delay shorter.
    pub hint: Option<Hint>,
    /// Called now and then. True means that everything should be started again.
    pub tick: Option<Box<dyn FnMut() -> bool + Send>>,
    /// Name of the output that is in use.
    pub output: String,
    /// What is running, in words.
    pub summary: String,
}

/// Notices when the sound breaks off again and again.
#[derive(Default)]
struct Trouble {
    since: Option<Instant>,
    gaps: u32,
}

impl Trouble {
    fn is_lasting(&mut self, gaps: u32, now: Instant) -> bool {
        if self.since.is_none_or(|t| now - t > WITHIN) {
            *self = Self { since: Some(now), gaps };
        }
        gaps.saturating_sub(self.gaps) >= TOO_MANY
    }
}

enum Order {
    Look,
    Start(Wish, bool),
    Stop,
    /// The devices that were started with this number have failed.
    Failed(u32, String),
    Quit,
}

/// What the window shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub devices: Devices,
    pub running: bool,
    /// The input is open.
    pub listening: bool,
    pub status: String,
    /// Why the input is not there although it was wanted.
    pub input_fault: Option<String>,
    pub output: String,
    pub hint: Option<Hint>,
    pub delay: Option<Delay>,
    pub gaps: u32,
}

/// The window's end.
pub struct Audio {
    orders: Sender<Order>,
    state: Arc<Mutex<State>>,
    looked: Option<Instant>,
    board: Arc<Board>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct State {
    shown: View,
    report: Option<Arc<Report>>,
}

const LOOKING: &str = "Looking for devices.";
pub const OFF: &str = "The sound is switched off.";

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Audio {
    /// `make` builds what plays at a sample rate. `wake` is called when there is something new
    /// to show.
    pub fn new(
        backend: Box<dyn Backend>,
        board: Arc<Board>,
        make: impl Fn(f32) -> Stage + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let (orders, receive) = channel();
        let state = Arc::new(Mutex::new(State::default()));
        lock(&state).shown.status = LOOKING.into();
        let engineer = Engineer {
            backend,
            make: Box::new(make),
            state: state.clone(),
            wake: Box::new(wake),
            orders: orders.clone(),
            number: 0,
            opened: None,
            wish: (Wish::default(), false),
            trouble: Trouble::default(),
            started: None,
            again: None,
            tries: 0,
        };
        let thread = thread::Builder::new().name("wright-devices".into()).spawn(move || engineer.run(&receive)).ok();
        Self { orders, state, looked: None, board, thread }
    }

    /// For pictures: shows this and plays nothing.
    #[cfg(any(test, feature = "pictures"))]
    pub fn pretend(view: View, board: Arc<Board>) -> Self {
        Self { orders: channel().0, state: Arc::new(Mutex::new(State { shown: view, report: None })), looked: None, board, thread: None }
    }

    /// `look` also searches for new devices now and then.
    pub fn view(&mut self, look: bool) -> View {
        if look && self.looked.is_none_or(|t| t.elapsed() > LOOK_AGAIN) {
            self.looked = Some(Instant::now());
            self.send(Order::Look);
        }
        let state = lock(&self.state);
        let mut shown = state.shown.clone();
        if let Some(report) = state.report.as_ref().filter(|_| shown.running) {
            let input = report.input_ms();
            shown.delay = Some(Delay { input, plugins: self.board.latency_ms.get(), output: (report.delay_ms() - input).max(0.0) })
                .filter(|d| d.output > 0.0);
            shown.gaps = report.gaps();
        }
        shown
    }

    /// Plays, and opens the input if `listen` says so.
    pub fn start(&self, wish: &Wish, listen: bool) {
        self.send(Order::Start(wish.clone(), listen));
    }

    pub fn stop(&self) {
        self.send(Order::Stop);
    }

    fn send(&self, order: Order) {
        // Nobody is there any more only while the program ends.
        let _ = self.orders.send(order);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.send(Order::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Whoever looks after the devices.
struct Engineer {
    backend: Box<dyn Backend>,
    make: Box<dyn Fn(f32) -> Stage + Send>,
    state: Arc<Mutex<State>>,
    wake: Box<dyn Fn() + Send>,
    orders: Sender<Order>,
    /// Counts starts, so that a late message about old devices does not stop new ones.
    number: u32,
    opened: Option<Opened>,
    /// What the player wants, and whether an input is needed for it.
    wish: (Wish, bool),
    trouble: Trouble,
    started: Option<Instant>,
    /// When the devices that have failed are tried again, and how often that was planned.
    again: Option<Instant>,
    tries: usize,
}

impl Engineer {
    fn run(mut self, orders: &Receiver<Order>) {
        loop {
            // Without devices there is nothing to look after.
            let order = match self.again {
                Some(at) => orders.recv_timeout(at.saturating_duration_since(Instant::now())),
                None if self.opened.is_some() => orders.recv_timeout(TICK),
                None => orders.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match order {
                Err(RecvTimeoutError::Timeout) if self.again.is_some() => self.start_again(),
                Err(RecvTimeoutError::Timeout) => self.tick(),
                Err(RecvTimeoutError::Disconnected) | Ok(Order::Quit) => return,
                Ok(Order::Look) => self.look(),
                Ok(Order::Start(wish, listen)) => {
                    self.wish = (wish, listen);
                    (self.again, self.tries) = (None, 0);
                    self.start(None);
                }
                Ok(Order::Stop) => {
                    (self.again, self.tries) = (None, 0);
                    self.stop(OFF.into());
                }
                Ok(Order::Failed(number, why)) if number == self.number && self.opened.is_some() => {
                    if self.started.is_some_and(|t| t.elapsed() > STEADY) {
                        self.tries = 0;
                    }
                    self.stop(why);
                    self.plan();
                }
                Ok(Order::Failed(..)) => {}
            }
        }
    }

    fn show(&self, change: impl FnOnce(&mut State)) {
        let changed = {
            let mut state = lock(&self.state);
            let before = state.shown.clone();
            change(&mut state);
            state.shown != before
        };
        if changed {
            (self.wake)();
        }
    }

    fn look(&mut self) {
        let devices = self.backend.devices();
        let running = self.opened.is_some();
        self.show(|s| match devices {
            Ok(devices) => {
                s.shown.devices = devices;
                if !running && s.shown.status == LOOKING {
                    s.shown.status = OFF.into();
                }
            }
            Err(e) if !running => s.shown.status = e,
            Err(_) => {}
        });
    }

    fn stop(&mut self, status: String) {
        self.opened = None;
        self.show(|s| {
            s.report = None;
            s.shown.running = false;
            s.shown.listening = false;
            s.shown.hint = None;
            s.shown.status = status;
        });
    }

    fn plan(&mut self) {
        self.again = AGAIN.get(self.tries).map(|ms| Instant::now() + Duration::from_millis(*ms));
        self.tries += 1;
    }

    fn start_again(&mut self) {
        self.again = None;
        self.start(None);
        if self.opened.is_none() {
            self.plan();
        }
    }

    /// Looks after devices that are running.
    fn tick(&mut self) {
        let Some(opened) = &mut self.opened else {
            return;
        };
        if opened.tick.as_mut().is_some_and(|tick| tick()) {
            self.tries = 0;
            self.start_again();
            return;
        }
        let lasting = self.trouble.is_lasting(opened.report.gaps(), Instant::now());
        if lasting && self.wish.0.step.is_none() {
            // The first size that is clearly larger than what is there.
            let now = opened.step;
            if let Some(larger) = STEPS.into_iter().find(|s| *s > now + now / 4) {
                self.start(Some(larger));
            }
        }
    }

    /// Starts what the player wants, with this many samples per step if nothing else was
    /// chosen.
    fn start(&mut self, step: Option<u32>) {
        let (mut wish, listen) = self.wish.clone();
        wish.step = wish.step.or(step);
        self.trouble = Trouble::default();
        // The old devices have to be free before the new ones are asked for: they may be the
        // same ones.
        self.opened = None;
        let mut fault = (listen && wish.input.is_none()).then(|| "Choose the input that you want to hear.".to_owned());
        let mut listening = listen && fault.is_none();
        let mut result = self.open(&wish, listening);
        if listening && let Err(why) = &result {
            // Everything else can still be played.
            fault = Some(why.clone());
            listening = false;
            result = self.open(&wish, false);
        }
        match result {
            Ok(opened) => {
                let (report, summary, output, hint) = (opened.report.clone(), opened.summary.clone(), opened.output.clone(), opened.hint);
                self.opened = Some(opened);
                self.started = Some(Instant::now());
                self.show(|s| {
                    s.report = Some(report);
                    s.shown.hint = hint;
                    s.shown.running = true;
                    s.shown.listening = listening;
                    s.shown.input_fault = fault;
                    s.shown.output = output;
                    s.shown.status = summary;
                });
            }
            Err(why) => {
                self.stop(why);
                self.show(|s| s.shown.input_fault = fault);
            }
        }
    }

    fn open(&mut self, wish: &Wish, listen: bool) -> Result<Opened, String> {
        self.number += 1;
        let failed: Failed = {
            let (orders, number) = (self.orders.clone(), self.number);
            let told = AtomicBool::new(false);
            Arc::new(move |why| {
                if !told.swap(true, Relaxed) {
                    let _ = orders.send(Order::Failed(number, why));
                }
            })
        };
        let make = &self.make;
        self.backend.open(wish, listen, &mut |rate| make(rate), failed)
    }
}

/// Brings a sound to another rate.
pub fn resample(left: &[f32], right: &[f32], from: f64, to: f64) -> [Vec<f32>; 2] {
    let mut bend = Interpolator::new(from, to);
    let ahead = bend.delay() as usize;
    let count = (left.len() as f64 * to / from).round() as usize;
    let mut out = [Vec::with_capacity(count + 1), Vec::with_capacity(count + 1)];
    let silence = std::iter::repeat_n([0.0; 2], ahead + 1);
    let frames = left.iter().zip(right).map(|(l, r)| [*l, *r]).chain(silence);
    for (i, frame) in frames.enumerate() {
        bend.push(frame);
        if i < ahead {
            // The filter looks as far ahead as back.
            bend.pass();
            continue;
        }
        while !bend.is_hungry() {
            let y = bend.take(from / to);
            for (out, y) in out.iter_mut().zip(y) {
                if out.len() < count {
                    out.push(y);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backstage::Backstage;

    /// Waits for something that another thread does.
    fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
        let started = Instant::now();
        while !done() {
            assert!(started.elapsed() < Duration::from_secs(20), "{what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn setup() -> (Backstage, Audio) {
        let back = Backstage::new();
        let maker = back.clone();
        let audio = Audio::new(Box::new(Simulated), back.board.clone(), move |rate| maker.stage(rate), || {});
        (back, audio)
    }

    #[test]
    fn a_simulated_output_can_be_started_and_stopped_without_an_input() {
        let (back, mut audio) = setup();
        wait_for("devices", || !audio.view(true).devices.outputs.is_empty());
        assert!(!audio.view(false).running);
        audio.start(&Wish::default(), false);
        wait_for("running", || audio.view(false).running);
        assert!(!audio.view(false).listening);
        wait_for("a delay", || audio.view(false).delay.is_some_and(|d| d.total() > 1.0 && d.input == 0.0));
        back.board.metronome.store(true, Relaxed);
        wait_for("the metronome", || back.board.out[0].get() > 0.1);
        audio.stop();
        wait_for("stopped", || !audio.view(false).running);
        assert_eq!(audio.view(false).status, OFF);
    }

    #[test]
    fn the_input_is_opened_only_when_it_is_needed_and_chosen() {
        let (back, mut audio) = setup();
        audio.start(&Wish::default(), true);
        wait_for("running", || audio.view(false).running);
        let view = audio.view(false);
        assert!(!view.listening && view.input_fault.is_some_and(|f| f.starts_with("Choose")));

        let wish = Wish { input: Some(simulated::INPUT.into()), ..Wish::default() };
        audio.start(&wish, false);
        wait_for("running", || audio.view(false).running && audio.view(false).input_fault.is_none());
        assert!(!audio.view(false).listening);

        audio.start(&wish, true);
        wait_for("listening", || audio.view(false).listening);
        wait_for("a level", || back.board.live[0].get() > 0.01);
        wait_for("a delay", || audio.view(false).delay.is_some_and(|d| d.input > 0.0 && d.output > 0.0));
    }

    #[test]
    fn a_missing_input_leaves_the_rest_playing() {
        let (_back, mut audio) = setup();
        audio.start(&Wish { input: Some("Not there".into()), ..Wish::default() }, true);
        wait_for("running", || audio.view(false).running);
        let view = audio.view(false);
        assert!(!view.listening);
        assert_eq!(view.input_fault.as_deref(), Some("Not there is not connected."));
    }

    #[test]
    fn a_device_that_fails_stops_the_sound_and_says_why() {
        let (_back, mut audio) = setup();
        audio.start(&Wish { input: Some(simulated::BROKEN.into()), ..Wish::default() }, true);
        // One look for both, because it is tried again soon.
        wait_for("the reason", || {
            let view = audio.view(false);
            view.status == simulated::REASON && !view.running
        });
        audio.start(&Wish::default(), false);
        wait_for("running", || audio.view(false).running);
    }

    #[test]
    fn a_device_that_fails_is_tried_again_until_somebody_switches_it_off() {
        let (_back, mut audio) = setup();
        audio.start(&Wish { input: Some(simulated::BROKEN.into()), ..Wish::default() }, true);
        for _ in 0..2 {
            wait_for("running", || audio.view(false).running);
            wait_for("a failure", || !audio.view(false).running);
        }
        audio.stop();
        wait_for("off", || audio.view(false).status == OFF);
        // Longer than the pause that was planned.
        thread::sleep(Duration::from_millis(AGAIN[1] + 500));
        assert_eq!(audio.view(false).status, OFF);
    }

    #[test]
    fn only_lasting_trouble_counts() {
        let start = Instant::now();
        let after = |seconds: u64| start + Duration::from_secs(seconds);
        let mut trouble = Trouble::default();
        assert!(!trouble.is_lasting(0, after(0)));
        assert!(!trouble.is_lasting(3, after(5)));
        assert!(!trouble.is_lasting(6, after(16)), "a new count has begun");
        assert!(!trouble.is_lasting(9, after(20)));
        assert!(trouble.is_lasting(10, after(21)));
    }

    #[test]
    fn the_delay_is_told_in_words() {
        let d = Delay { input: 3.0, plugins: 0.4, output: 1.6 };
        assert_eq!(d.total(), 5.0);
        assert!(d.text().starts_with("Input 3.0 ms, plugins 0.4 ms, output 1.6 ms") && d.text().contains("2 m away"));
        assert!(Delay { output: 6.0, ..Delay::default() }.text().starts_with("Plugins 0.0 ms"));
    }

    /// Plays silence on the usual output of this computer and tells the delay:
    /// `cargo test --profile quick -p wright-app delay_of_this_computer -- --ignored --nocapture`
    #[test]
    #[ignore = "opens the sound device of the computer"]
    fn delay_of_this_computer() {
        let back = Backstage::new();
        let maker = back.clone();
        let mut audio = Audio::new(Box::new(System::new()), back.board.clone(), move |rate| maker.stage(rate), || {});
        for share in [true, false] {
            audio.start(&Wish { share, ..Wish::default() }, false);
            wait_for("sound", || audio.view(false).running);
            println!("{}", audio.view(false).status);
            for second in 1..=5 {
                thread::sleep(Duration::from_secs(1));
                let view = audio.view(false);
                println!("{second} s: {:?}, {} gaps", view.delay, view.gaps);
            }
            println!("{:?}", audio.view(false).hint);
            audio.stop();
            wait_for("stopped", || !audio.view(false).running);
        }
    }
}

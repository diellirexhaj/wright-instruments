//! Keyboards and other MIDI devices. All inputs are connected by themselves, also those that are
//! plugged in later, and each one can be switched off.

use crate::smf;
use crate::stage::{Stamped, now};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use rtrb::{Producer, RingBuffer};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use wright_core::Event;

const CLIENT: &str = "Wright Instruments";
/// How often somebody looks for new devices.
const LOOK: Duration = Duration::from_millis(1500);

pub fn to_bytes(e: &Event) -> Option<[u8; 3]> {
    smf::to_bytes(e).map(|b| b.0)
}

/// The way of all inputs to the sound thread. Only the threads of the inputs wait for each other
/// here; the sound thread has the other end of the queue and never waits.
#[derive(Clone, Default)]
pub struct Keys(Arc<Mutex<Option<Producer<Stamped>>>>);

impl Keys {
    pub fn connect(&self, to: Producer<Stamped>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(to);
    }

    pub fn play(&self, e: Event) {
        if let Some(to) = self.0.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            let _ = to.push((now(), e));
        }
    }
}

/// What an input has brought last, for its lamp.
#[derive(Debug, Default)]
pub struct Lamp {
    pub messages: AtomicU32,
    /// Channel and key of the last note, 256 * channel + key.
    pub note: AtomicU32,
}

#[derive(Clone, Debug, Default)]
pub struct Input {
    pub name: String,
    pub on: bool,
    /// Why it does not work, if it does not.
    pub fault: Option<String>,
    pub lamp: Arc<Lamp>,
}

#[derive(Clone, Debug, Default)]
pub struct View {
    pub inputs: Vec<Input>,
    pub outputs: Vec<String>,
    pub output: Option<String>,
    pub output_fault: Option<String>,
}

enum Order {
    Off(BTreeSet<String>),
    Output(Option<String>),
    Quit,
}

/// Gets the way to the output whenever it changes.
type Out = Box<dyn Fn(Option<Producer<[u8; 3]>>) + Send>;

pub struct Midi {
    view: Arc<Mutex<View>>,
    orders: Sender<Order>,
    thread: Option<JoinHandle<()>>,
}

impl Midi {
    /// `off` are the inputs that nobody wants. `out` gets the way to the output whenever it
    /// changes.
    pub fn new(
        keys: Keys,
        off: BTreeSet<String>,
        output: Option<String>,
        out: impl Fn(Option<Producer<[u8; 3]>>) + Send + 'static,
    ) -> Self {
        let view = Arc::new(Mutex::new(View::default()));
        let (orders, receive) = channel();
        let desk = Desk { keys, off, wanted: output, out: Box::new(out), view: view.clone(), inputs: Vec::new(), output: None };
        let thread = thread::Builder::new().name("wright-midi".into()).spawn(move || desk.run(&receive)).ok();
        Self { view, orders, thread }
    }

    /// For `--simulate`: nothing is opened.
    pub fn none() -> Self {
        Self { view: Arc::default(), orders: channel().0, thread: None }
    }

    /// For tests and pictures.
    #[cfg(any(test, feature = "pictures"))]
    pub fn pretend(view: View) -> Self {
        Self { view: Arc::new(Mutex::new(view)), orders: channel().0, thread: None }
    }

    pub fn view(&self) -> View {
        self.view.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn switch_off(&self, names: &BTreeSet<String>) {
        let _ = self.orders.send(Order::Off(names.clone()));
    }

    pub fn choose_output(&self, name: Option<String>) {
        let _ = self.orders.send(Order::Output(name));
    }
}

impl Drop for Midi {
    fn drop(&mut self) {
        let _ = self.orders.send(Order::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Connected {
    id: String,
    shown: Input,
    connection: Option<MidiInputConnection<()>>,
}

struct Desk {
    keys: Keys,
    off: BTreeSet<String>,
    wanted: Option<String>,
    out: Out,
    view: Arc<Mutex<View>>,
    inputs: Vec<Connected>,
    output: Option<Speaker>,
}

/// An output with its own thread, because some drivers take their time.
struct Speaker {
    name: String,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Desk {
    fn run(mut self, orders: &Receiver<Order>) {
        // One that stays, because some systems announce every new client.
        let looker = MidiInput::new(CLIENT).ok();
        let out_looker = MidiOutput::new(CLIENT).ok();
        loop {
            self.look(looker.as_ref(), out_looker.as_ref());
            match orders.recv_timeout(LOOK) {
                Ok(Order::Off(names)) => self.off = names,
                Ok(Order::Output(name)) => {
                    self.wanted = name;
                    self.output = None;
                    (self.out)(None);
                }
                Ok(Order::Quit) | Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn look(&mut self, looker: Option<&MidiInput>, out_looker: Option<&MidiOutput>) {
        let found: Vec<_> =
            looker.map(|m| m.ports().into_iter().filter_map(|p| Some((p.id(), m.port_name(&p).ok()?, p))).collect()).unwrap_or_default();
        self.inputs.retain(|c| found.iter().any(|f| f.0 == c.id));
        for (id, name, port) in found {
            let known = self.inputs.iter().position(|c| c.id == id);
            let same = self.inputs.iter().filter(|c| c.id != id && plain(&c.shown.name) == name).count();
            let name = if known.is_none() && same > 0 { format!("{name} ({})", same + 1) } else { name };
            let i = known.unwrap_or_else(|| {
                self.inputs.push(Connected { id, shown: Input { name, ..Input::default() }, connection: None });
                self.inputs.len() - 1
            });
            let c = &mut self.inputs[i];
            c.shown.on = !self.off.contains(&c.shown.name);
            if !c.shown.on {
                if c.connection.take().is_some() {
                    self.keys.play(Event::Panic);
                }
                c.shown.fault = None;
            } else if c.connection.is_none() {
                match listen(&port, self.keys.clone(), c.shown.lamp.clone()) {
                    Ok(connection) => {
                        c.connection = Some(connection);
                        c.shown.fault = None;
                    }
                    Err(e) => c.shown.fault = Some(e),
                }
            }
        }

        let outputs: Vec<(String, _)> =
            out_looker.map(|m| m.ports().into_iter().filter_map(|p| Some((m.port_name(&p).ok()?, p))).collect()).unwrap_or_default();
        if self.output.as_ref().is_some_and(|o| outputs.iter().all(|f| f.0 != o.name)) {
            self.output = None;
            (self.out)(None);
        }
        let mut fault = None;
        if let Some(wanted) = &self.wanted
            && self.output.is_none()
        {
            match outputs.iter().find(|o| o.0 == *wanted) {
                Some((name, port)) => match speak(name, port) {
                    Ok((speaker, way)) => {
                        self.output = Some(speaker);
                        (self.out)(Some(way));
                    }
                    Err(e) => fault = Some(e),
                },
                None => fault = Some("It is not connected.".into()),
            }
        }
        let mut view = self.view.lock().unwrap_or_else(PoisonError::into_inner);
        view.inputs = self.inputs.iter().map(|c| c.shown.clone()).collect();
        view.outputs = outputs.into_iter().map(|o| o.0).collect();
        view.output = self.wanted.clone();
        view.output_fault = fault;
    }
}

/// The name without the number that tells equal ones apart.
fn plain(name: &str) -> &str {
    name.rsplit_once(" (").filter(|(_, n)| n.trim_end_matches(')').parse::<u32>().is_ok()).map_or(name, |(n, _)| n)
}

/// Passes on what an input sends.
fn hear(bytes: &[u8], keys: &Keys, lamp: &Lamp) {
    if let Some(e) = smf::from_bytes(bytes) {
        keys.play(e);
        if let Event::On { key, ch, .. } = e {
            lamp.note.store(256 * ch as u32 + key as u32, Relaxed);
        }
        lamp.messages.fetch_add(1, Relaxed);
    }
}

fn listen(port: &midir::MidiInputPort, keys: Keys, lamp: Arc<Lamp>) -> Result<MidiInputConnection<()>, String> {
    let mut midi = MidiInput::new(CLIENT).map_err(|e| e.to_string())?;
    // Clocks and "I am still here" come many times a second and say nothing about notes.
    midi.ignore(Ignore::All);
    let heard = move |_: u64, bytes: &[u8], (): &mut ()| hear(bytes, &keys, &lamp);
    midi.connect(port, "keys", heard, ()).map_err(|_| "Another program is using it, or it does not answer.".into())
}

fn speak(name: &str, port: &midir::MidiOutputPort) -> Result<(Speaker, Producer<[u8; 3]>), String> {
    let midi = MidiOutput::new(CLIENT).map_err(|e| e.to_string())?;
    let mut to: MidiOutputConnection =
        midi.connect(port, "notes").map_err(|_| "Another program is using it, or it does not answer.".to_owned())?;
    let (way, mut notes) = RingBuffer::<[u8; 3]>::new(1024);
    let (stop, stopped) = channel();
    let run = move || {
        let mut held = BTreeSet::new();
        // Only the end of the program or another choice ends this.
        while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(Duration::from_millis(1)) {
            while let Ok(bytes) = notes.pop() {
                let (kind, id) = (bytes[0] & 0xf0, (bytes[0] & 15, bytes[1]));
                match kind {
                    0x90 => drop(held.insert(id)),
                    0x80 => drop(held.remove(&id)),
                    _ => {}
                }
                let _ = to.send(if kind == 0xd0 { &bytes[..2] } else { &bytes });
            }
        }
        // Nobody else would let go of these keys.
        for (ch, key) in held {
            let _ = to.send(&[0x80 | ch, key, 64]);
        }
    };
    let thread = thread::Builder::new().name("wright-midi-out".into()).spawn(run).map_err(|e| e.to_string())?;
    Ok((Speaker { name: name.into(), stop, thread: Some(thread) }, way))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_goes_to_the_sound_and_lights_the_lamp() {
        let (keys, lamp) = (Keys::default(), Lamp::default());
        // Without sound, nothing happens and nothing breaks.
        hear(&[0x90, 60, 100], &keys, &lamp);
        let (way, mut notes) = RingBuffer::new(8);
        keys.connect(way);
        hear(&[0x91, 61, 127], &keys, &lamp);
        hear(&[0xf8], &keys, &lamp);
        assert_eq!(notes.pop().unwrap().1, Event::On { key: 61, ch: 1, vel: 1.0 });
        assert!(notes.pop().is_err());
        assert_eq!(lamp.messages.load(Relaxed), 2);
        assert_eq!(lamp.note.load(Relaxed), 256 + 61);
    }

    #[test]
    fn equal_devices_get_numbers() {
        assert_eq!(plain("Piano (2)"), "Piano");
        assert_eq!(plain("Piano (USB)"), "Piano (USB)");
        assert_eq!(plain("Piano"), "Piano");
    }
}

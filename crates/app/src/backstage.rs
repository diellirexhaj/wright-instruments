//! Makes plugins ready and hands them to the sound thread, and throws away what comes back. That
//! can take a moment, so it has a thread of its own.

use crate::board::Board;
use crate::midi::Keys;
use crate::plugin::Plugin;
use crate::recorder::{self, Recording as Recorded};
use crate::stage::{Order, PLACES, Stage, Unit, Waste};
use crate::tape::Recording;
use rtrb::{Consumer, Producer};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

/// What comes back from the sound thread is looked after this often.
const TIDY: Duration = Duration::from_millis(100);

/// The sound that is running.
struct Running {
    rate: f32,
    orders: Producer<Order>,
    waste: Consumer<Waste>,
    /// Plugins that it has.
    known: Vec<u32>,
    /// The file that it has.
    file: Option<Arc<Recording>>,
}

#[derive(Default)]
struct Back {
    line: Vec<Arc<Plugin>>,
    running: Option<Running>,
    /// Goes up with every start of the sound.
    start: u32,
    file: File,
    /// An output that was chosen before there was any sound.
    midi_out: Option<Producer<[u8; 3]>>,
}

/// The sound file that was chosen.
#[derive(Clone, Default)]
pub enum File {
    #[default]
    None,
    Loading(PathBuf),
    Ready(PathBuf, Arc<Recording>),
    Failed(PathBuf, String),
}

impl File {
    pub fn path(&self) -> Option<&PathBuf> {
        match self {
            Self::None => None,
            Self::Loading(p) | Self::Ready(p, _) | Self::Failed(p, _) => Some(p),
        }
    }
}

enum Job {
    /// The chain or the sound has changed.
    Sync,
    File(PathBuf),
    /// Tells when everything before it is done.
    #[cfg_attr(not(any(test, feature = "pictures")), allow(dead_code))]
    Tell(Sender<()>),
}

#[derive(Clone)]
pub struct Backstage {
    back: Arc<Mutex<Back>>,
    jobs: Sender<Job>,
    pub board: Arc<Board>,
    pub keys: Keys,
}

fn lock(back: &Mutex<Back>) -> MutexGuard<'_, Back> {
    back.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Backstage {
    pub fn new() -> Self {
        let back = Arc::new(Mutex::new(Back::default()));
        let (jobs, receive) = channel();
        let crew = back.clone();
        // It ends when nobody can ask for anything any more.
        let _ = thread::Builder::new().name("wright-backstage".into()).spawn(move || work(&crew, &receive));
        Self { back, jobs, board: Arc::default(), keys: Keys::default() }
    }

    /// The plugins that should sound, in this order.
    pub fn set_line(&self, line: Vec<Arc<Plugin>>) {
        lock(&self.back).line = line;
        let _ = self.jobs.send(Job::Sync);
    }

    /// A new sound thread at this rate. Its plugins follow as soon as they are ready.
    pub fn stage(&self, rate: f32) -> Stage {
        let (stage, wires) = Stage::new(rate, self.board.clone());
        self.keys.connect(wires.keys);
        let mut back = lock(&self.back);
        let mut orders = wires.orders;
        if let Some(port) = back.midi_out.take() {
            let _ = orders.push(Order::MidiOut(Some(Box::new(port))));
        }
        back.start += 1;
        back.running = Some(Running { rate, orders, waste: wires.waste, known: Vec::new(), file: None });
        drop(back);
        let _ = self.jobs.send(Job::Sync);
        stage
    }

    /// Whether the order has reached the sound.
    pub fn tell(&self, order: Order) -> bool {
        lock(&self.back).running.as_mut().is_some_and(|r| !r.orders.is_abandoned() && r.orders.push(order).is_ok())
    }

    pub fn midi_out(&self, port: Option<Producer<[u8; 3]>>) {
        let mut back = lock(&self.back);
        match &mut back.running {
            Some(r) if !r.orders.is_abandoned() => drop(r.orders.push(Order::MidiOut(port.map(Box::new)))),
            _ => back.midi_out = port,
        }
    }

    pub fn open_file(&self, path: PathBuf) {
        lock(&self.back).file = File::Loading(path.clone());
        let _ = self.jobs.send(Job::File(path));
    }

    pub fn close_file(&self) {
        let mut back = lock(&self.back);
        back.file = File::None;
        if let Some(r) = &mut back.running {
            r.file = None;
            let _ = r.orders.push(Order::Tape(None));
        }
    }

    pub fn file(&self) -> File {
        lock(&self.back).file.clone()
    }

    pub fn record(&self, name: &str) -> Result<Recorded, String> {
        let rate = lock(&self.back).running.as_ref().filter(|r| !r.orders.is_abandoned()).map(|r| r.rate);
        let rate = rate.ok_or("The sound is switched off.")?;
        let bar = self.board.bar.load(std::sync::atomic::Ordering::Relaxed);
        let (take, recording) = recorder::start(&recorder::folder(), name, rate, self.board.tempo.get(), bar)?;
        if self.tell(Order::Record(Box::new(take))) { Ok(recording) } else { Err("The sound does not answer.".into()) }
    }

    /// Waits until everything that was asked for has been handed over.
    #[cfg(any(test, feature = "pictures"))]
    pub fn wait(&self) {
        let (tell, told) = channel();
        let _ = self.jobs.send(Job::Tell(tell));
        let _ = told.recv();
    }
}

fn work(back: &Mutex<Back>, jobs: &Receiver<Job>) {
    loop {
        match jobs.recv_timeout(TIDY) {
            Ok(Job::Sync) => sync(back),
            Ok(Job::File(path)) => {
                let read = Recording::read(&path);
                let mut now = lock(back);
                // Somebody may have chosen another one in the meantime.
                if now.file.path() != Some(&path) {
                    continue;
                }
                now.file = match read {
                    Ok(file) => File::Ready(path, Arc::new(file)),
                    Err(e) => File::Failed(path, e),
                };
                drop(now);
                hand_over_file(back);
            }
            Ok(Job::Tell(who)) => drop(who.send(())),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        tidy(back);
    }
}

fn tidy(back: &Mutex<Back>) {
    let mut old = Vec::new();
    let mut gone = None;
    {
        let mut back = lock(back);
        if let Some(r) = &mut back.running {
            while let Ok(waste) = r.waste.pop() {
                old.push(waste);
            }
            if r.orders.is_abandoned() {
                gone = back.running.take();
            }
        }
    }
    // Outside of the lock, because this may take a moment.
    drop((old, gone));
}

/// Makes the plugins that the sound does not have yet, and tells it the order.
fn sync(back: &Mutex<Back>) {
    loop {
        let (start, rate, missing) = {
            let mut now = lock(back);
            let start = now.start;
            let line: Vec<Arc<Plugin>> = now.line.iter().take(PLACES).cloned().collect();
            let Some(r) = &mut now.running else {
                return;
            };
            let Some(missing) = line.iter().find(|p| !r.known.contains(&p.key)) else {
                let mut keys = [0; PLACES];
                for (k, p) in keys.iter_mut().zip(&line) {
                    *k = p.key;
                }
                r.known = line.iter().map(|p| p.key).collect();
                let _ = r.orders.push(Order::Line(keys, line.len()));
                break;
            };
            (start, r.rate, missing.clone())
        };
        let unit = Unit::new(missing.clone(), rate, false);
        let mut now = lock(back);
        if now.start == start
            && let Some(r) = &mut now.running
        {
            r.known.push(missing.key);
            let _ = r.orders.push(Order::Put(unit));
        }
    }
    hand_over_file(back);
}

/// Brings the file to the rate of the output.
fn hand_over_file(back: &Mutex<Back>) {
    let (start, rate, file) = {
        let now = lock(back);
        let (Some(r), File::Ready(_, file)) = (&now.running, &now.file) else {
            return;
        };
        if r.file.as_ref().is_some_and(|f| Arc::ptr_eq(f, file)) {
            return;
        }
        (now.start, r.rate, file.clone())
    };
    let tape = Arc::new(file.at_rate(rate));
    let mut now = lock(back);
    let same = matches!(&now.file, File::Ready(_, f) if Arc::ptr_eq(f, &file));
    if now.start == start
        && same
        && let Some(r) = &mut now.running
    {
        r.file = Some(file);
        let _ = r.orders.push(Order::Tape(Some(tape)));
    }
}

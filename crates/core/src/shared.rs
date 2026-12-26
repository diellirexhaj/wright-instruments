//! What the sound and the window tell each other. The sound never waits for the window.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A number that both sides can reach.
#[derive(Debug, Default)]
pub struct Atom(AtomicU32);

impl Atom {
    pub fn new(x: f32) -> Self {
        Self(AtomicU32::new(x.to_bits()))
    }
    #[inline]
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
    #[inline]
    pub fn set(&self, x: f32) {
        self.0.store(x.to_bits(), Relaxed);
    }
    /// Keeps the larger one until somebody takes it.
    #[inline]
    pub fn peak(&self, x: f32) {
        if x > self.get() {
            self.set(x);
        }
    }
    pub fn take(&self) -> f32 {
        f32::from_bits(self.0.swap(0, Relaxed))
    }
}

/// So many samples after the last picture nobody looks any more: two or more seconds, because a
/// window that nobody moves in is painted seldom.
const WATCH: u32 = 200_000;

/// Length of [`Shared::probe`].
pub const PROBES: usize = 2048;

pub struct Shared {
    /// Tables that belong to the sound: steps of a sequencer, a setting for every key, a recorded
    /// response. Saved with the project.
    arrays: Mutex<BTreeMap<String, Vec<f32>>>,
    pub changed: AtomicU32,
    /// Keys that sound, for the drawn keyboard.
    pub held: [AtomicU32; 4],
    /// Keys played with the mouse: note and velocity, 0 lets go.
    pub clicks: Mutex<Vec<(u8, f32)>>,
    /// Loudest sample since the window looked: in left, in right, out left, out right.
    pub peaks: [Atom; 4],
    /// Free for each plugin: what it wants to show.
    pub probe: Vec<Atom>,
    /// Value set by a MIDI controller, NaN if there is none.
    pub over: Vec<Atom>,
    /// The parameter that waits for a controller, -1 if none.
    pub learning: AtomicI32,
    pub load: Atom,
    pub limited: Atom,
    /// The window sets this whenever it is painted, the sound counts it down, see [`Ctx::watched`].
    ///
    /// [`Ctx::watched`]: crate::Ctx::watched
    pub watch: AtomicU32,
    /// Velocities of the last notes, for the keyboard test.
    pub touched: Mutex<Vec<f32>>,
    pub message: Mutex<String>,
    name: Mutex<String>,
    pub panic: AtomicBool,
    /// Whether this is the app, where the computer keyboard plays too.
    pub app: AtomicBool,
}

/// So many strengths of touch are kept, see [`Shared::touched`].
pub(crate) const TOUCHES: usize = 64;

/// On macOS a lock asks for memory when it is used for the first time. This does it at once, so that
/// it never happens while the sound is calculated.
pub(crate) fn ready<T: Default>() -> Mutex<T> {
    let m = Mutex::default();
    drop(lock(&m));
    m
}

/// Has all its places from the start, because the sound fills them while it plays.
fn touched() -> Mutex<Vec<f32>> {
    let m = ready::<Vec<f32>>();
    lock(&m).reserve_exact(TOUCHES);
    m
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub fn new(params: usize) -> Self {
        Self {
            arrays: ready(),
            changed: AtomicU32::new(1),
            held: Default::default(),
            clicks: ready(),
            peaks: Default::default(),
            probe: (0..PROBES).map(|_| Atom::default()).collect(),
            over: (0..params).map(|_| Atom::new(f32::NAN)).collect(),
            learning: AtomicI32::new(-1),
            load: Atom::default(),
            limited: Atom::default(),
            watch: AtomicU32::new(0),
            touched: touched(),
            message: ready(),
            name: ready(),
            panic: AtomicBool::new(false),
            app: AtomicBool::new(false),
        }
    }

    /// A window shows this plugin right now.
    pub fn look(&self) {
        self.watch.store(WATCH, Relaxed);
    }

    pub fn array(&self, name: &str) -> Option<Vec<f32>> {
        lock(&self.arrays).get(name).cloned()
    }

    pub fn arrays(&self) -> BTreeMap<String, Vec<f32>> {
        lock(&self.arrays).clone()
    }

    /// Whether the tables are these.
    pub fn same(&self, all: &BTreeMap<String, Vec<f32>>) -> bool {
        *lock(&self.arrays) == *all
    }

    pub fn set_array(&self, name: &str, data: Vec<f32>) {
        lock(&self.arrays).insert(name.into(), data);
        self.changed.fetch_add(1, Relaxed);
    }

    pub fn set_arrays(&self, all: BTreeMap<String, Vec<f32>>) {
        *lock(&self.arrays) = all;
        self.changed.fetch_add(1, Relaxed);
    }

    /// Changes one number of a table, which gets its default first if it is not there.
    pub fn edit(&self, name: &str, i: usize, x: f32, start: impl FnOnce() -> Vec<f32>) {
        let mut all = lock(&self.arrays);
        let table = all.entry(name.into()).or_insert_with(start);
        if let Some(slot) = table.get_mut(i)
            && *slot != x
        {
            *slot = x;
            self.changed.fetch_add(1, Relaxed);
        }
    }

    /// For the sound: copies a table if it is there and nobody is writing. Returns whether the
    /// question was answered; a missing table leaves `to` alone.
    pub fn copy(&self, name: &str, to: &mut [f32]) -> bool {
        let Ok(all) = self.arrays.try_lock() else {
            return false;
        };
        if let Some(table) = all.get(name) {
            let n = table.len().min(to.len());
            to[..n].copy_from_slice(&table[..n]);
        }
        true
    }

    pub fn set_held(&self, key: u8, on: bool) {
        let (slot, bit) = (&self.held[(key / 32) as usize & 3], 1u32 << (key % 32));
        if on {
            slot.fetch_or(bit, Relaxed);
        } else {
            slot.fetch_and(!bit, Relaxed);
        }
    }

    pub fn is_held(&self, key: u8) -> bool {
        self.held[(key / 32) as usize & 3].load(Relaxed) & 1 << (key % 32) != 0
    }

    pub fn click(&self, key: u8, velocity: f32) {
        lock(&self.clicks).push((key, velocity));
    }

    pub fn say(&self, text: impl Into<String>) {
        *lock(&self.message) = text.into();
    }

    pub fn said(&self) -> String {
        lock(&self.message).clone()
    }

    pub fn touches(&self) -> Vec<f32> {
        lock(&self.touched).clone()
    }
}

/// Tables are written as text into projects and presets.
pub fn write_array(data: &[f32]) -> String {
    data.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" ")
}

pub fn read_array(text: &str) -> Vec<f32> {
    text.split_whitespace().filter_map(|w| w.parse::<f32>().ok().filter(|x| x.is_finite())).collect()
}

impl Shared {
    /// Name of the sound that was loaded last.
    pub fn name(&self) -> String {
        lock(&self.name).clone()
    }

    pub fn set_name(&self, name: &str) {
        *lock(&self.name) = name.into();
    }
}

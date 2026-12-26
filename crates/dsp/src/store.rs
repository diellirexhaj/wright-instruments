//! Memory on demand. The sound thread must never ask the system for memory, but most large buffers
//! are only needed while a certain effect is on, and only as long as its setting says. A [`Later`]
//! holds such a thing: the sound says which size it needs, a helper thread makes it, and what is
//! not needed any more goes back to the helper, which throws it away.
//!
//! All plugins of a program share one helper for memory and a second one for long calculations, see
//! [`Post`]. They sleep until somebody calls, and they end with the last one who needs them,
//! because a host may unload the plugin right after that.

use crate::delay::{Line, Smear};
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::{JoinHandle, Thread};

thread_local! {
    static LIVE: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread must not ask for memory, see [`live`].
#[inline]
pub fn is_live() -> bool {
    LIVE.with(Cell::get)
}

/// While `work` runs, this thread must not ask for memory if `yes`, because the sound card waits
/// for it. Everywhere else, before the sound starts or when a file is written, everything is
/// there at once and always sounds the same.
pub fn live<R>(yes: bool, work: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            LIVE.with(|a| a.set(self.0));
        }
    }
    let _back = Back(LIVE.with(|a| a.replace(yes)));
    work()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// On macOS a lock asks for memory when it is used for the first time, so that is done here.
fn ready<T: Default>() -> Mutex<T> {
    let m = Mutex::default();
    drop(lock(&m));
    m
}

trait Errand: Send + Sync {
    fn run(&self);
}

struct Slot<T> {
    make: Box<dyn Fn(usize) -> T + Send + Sync>,
    /// The size that is waited for, 0 for none.
    wanted: AtomicUsize,
    made: Mutex<Option<(usize, Box<T>)>>,
    waste: Mutex<Option<Box<T>>>,
}

impl<T: Send> Errand for Slot<T> {
    fn run(&self) {
        // The locks are only held for a moment, never while memory is asked for or given back.
        let old = lock(&self.waste).take();
        drop(old);
        loop {
            let wanted = self.wanted.load(Relaxed);
            let here = lock(&self.made).as_ref().map_or(0, |m| m.0);
            if wanted == here {
                return;
            }
            let new = (wanted > 0).then(|| (wanted, Box::new((self.make)(wanted))));
            let old = std::mem::replace(&mut *lock(&self.made), new);
            drop(old);
        }
    }
}

#[derive(Default)]
struct List {
    errands: Mutex<Vec<Weak<dyn Errand>>>,
    stop: AtomicBool,
}

impl List {
    fn work(&self) {
        while !self.stop.load(Relaxed) {
            lock(&self.errands).retain(|e| e.strong_count() > 0);
            let mut k = 0;
            loop {
                let next = lock(&self.errands).get(k).cloned();
                let Some(next) = next else { break };
                if let Some(e) = next.upgrade() {
                    // A fault in one plugin must not take the helper away from all the others.
                    let _ = catch_unwind(AssertUnwindSafe(|| e.run()));
                }
                k += 1;
            }
            // Whoever called in the meantime has left a mark, with which this returns at once.
            std::thread::park();
        }
    }
}

struct Helper {
    list: Arc<List>,
    thread: Thread,
    end: Option<JoinHandle<()>>,
}

#[derive(Clone, Copy)]
enum For {
    Memory,
    Work,
}

impl Helper {
    /// The helper of this program, or none if the system has no thread to give. Work can take a
    /// second, and nobody who needs memory should wait for that, so there are two.
    fn get(what: For) -> Option<Arc<Self>> {
        static ALL: [Mutex<Weak<Helper>>; 2] = [const { Mutex::new(Weak::new()) }; 2];
        let mut one = lock(&ALL[what as usize]);
        if let Some(h) = one.upgrade() {
            return Some(h);
        }
        let list = Arc::new(List::default());
        let work = list.clone();
        let (name, stack) = [("wright-store", 1 << 19), ("wright-work", 1 << 21)][what as usize];
        let end = std::thread::Builder::new().name(name.into()).stack_size(stack).spawn(move || work.work()).ok()?;
        let h = Arc::new(Self { list, thread: end.thread().clone(), end: Some(end) });
        *one = Arc::downgrade(&h);
        Some(h)
    }
}

impl Helper {
    fn add(&self, errand: &Arc<dyn Errand>) {
        lock(&self.list.errands).push(Arc::downgrade(errand));
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.list.stop.store(true, Relaxed);
        self.thread.unpark();
        // Nobody waits for himself: that would be for ever.
        if std::thread::current().id() != self.thread.id()
            && let Some(end) = self.end.take()
        {
            let _ = end.join();
        }
    }
}

/// So many questions in a row have to say that it is not needed before it goes away. With one
/// question for each slice this is about four seconds, so that an effect that is switched in the
/// rhythm of the music keeps its memory.
pub(crate) const PATIENCE: u32 = 6000;

/// Something large that is only there while it is needed.
pub struct Later<T: Send + 'static> {
    now: Option<Box<T>>,
    /// Size of what is there, 0 if nothing is.
    size: usize,
    idle: u32,
    /// For how many slices a smaller one would have done.
    calm: u32,
    slot: Arc<Slot<T>>,
    /// Behind the slot, so that the helper ends when nothing is left for it.
    helper: Option<Arc<Helper>>,
}

impl<T: Send + 'static> Later<T> {
    /// `make` gets the size that was asked for. What it makes must not hold a `Later` itself.
    pub fn new(make: impl Fn(usize) -> T + Send + Sync + 'static) -> Self {
        let slot = Arc::new(Slot { make: Box::new(make), wanted: AtomicUsize::new(0), made: ready(), waste: ready() });
        let helper = Helper::get(For::Memory);
        if let Some(h) = &helper {
            let errand: Arc<dyn Errand> = slot.clone();
            h.add(&errand);
        }
        Self { now: None, size: 0, idle: 0, calm: 0, slot, helper }
    }

    /// What is there now, if anything.
    #[inline]
    pub fn get(&mut self) -> Option<&mut T> {
        self.now.as_deref_mut()
    }

    #[inline]
    pub fn peek(&self) -> Option<&T> {
        self.now.as_deref()
    }

    /// Size of what is there, 0 for nothing.
    #[inline]
    pub fn size(&self) -> usize {
        self.size
    }

    /// Asks for one of this size, once for every slice. Until it is there, the answer is the old
    /// one or none.
    #[inline]
    pub fn need(&mut self, size: usize) -> Option<&mut T> {
        self.need_with(size, |_, _| {})
    }

    /// For a picture of the sound: there while somebody looks, see `Ctx::watched`.
    #[inline]
    pub fn show(&mut self, watched: bool) {
        if watched {
            self.need(1);
        } else {
            self.rest();
        }
    }

    /// Like [`Self::need`]; `carry` takes over what the old one holds, on the sound thread.
    #[inline]
    pub fn need_with(&mut self, size: usize, carry: impl FnOnce(&T, &mut T)) -> Option<&mut T> {
        self.idle = 0;
        if self.size != size {
            self.change(size.max(1), carry);
        }
        self.now.as_deref_mut()
    }

    /// The same for something that may also be larger than asked for: it grows at once and shrinks
    /// after a while.
    #[inline]
    pub fn need_room(&mut self, size: usize, carry: impl FnOnce(&T, &mut T)) -> Option<&mut T> {
        let mut size = size;
        if size < self.size {
            self.calm += 1;
            if self.calm < PATIENCE {
                size = self.size;
            }
        } else {
            self.calm = 0;
        }
        self.need_with(size, carry)
    }

    /// It is not needed in this slice. After a while without need it goes away.
    #[inline]
    pub fn rest(&mut self) {
        if self.size != 0 || self.slot.wanted.load(Relaxed) != 0 {
            self.idle += 1;
            if self.idle >= PATIENCE {
                self.leave();
            }
        }
    }

    /// Gives it back without waiting.
    pub fn leave(&mut self) {
        if self.now.is_none() && self.slot.wanted.load(Relaxed) == 0 {
            self.size = 0;
            return;
        }
        self.slot.wanted.store(0, Relaxed);
        if !is_live() {
            self.now = None;
            self.size = 0;
        } else if self.now.is_none() {
            self.size = 0;
        } else if let Ok(mut waste) = self.slot.waste.try_lock()
            && waste.is_none()
        {
            *waste = self.now.take();
            self.size = 0;
        }
        self.call();
    }

    fn call(&self) {
        if let Some(h) = &self.helper {
            h.thread.unpark();
        }
    }

    #[inline(never)]
    fn change(&mut self, size: usize, carry: impl FnOnce(&T, &mut T)) {
        if !is_live() {
            let mut new = Box::new((self.slot.make)(size));
            if let Some(old) = &self.now {
                carry(old, &mut new);
            }
            self.now = Some(new);
            self.size = size;
            self.slot.wanted.store(0, Relaxed);
            return;
        }
        if self.slot.wanted.swap(size, Relaxed) != size {
            self.call();
            return;
        }
        // Both locks are free nearly always; if not, the next slice asks again.
        if let Ok(mut made) = self.slot.made.try_lock()
            && made.as_ref().is_some_and(|m| m.0 == size)
            && let Ok(mut waste) = self.slot.waste.try_lock()
            && waste.is_none()
            && let Some((_, mut new)) = made.take()
        {
            // With nothing wanted the helper has nothing to make.
            self.slot.wanted.store(0, Relaxed);
            if let Some(old) = &self.now {
                carry(old, &mut new);
            }
            *waste = self.now.replace(new);
            self.size = size;
        } else {
            return;
        }
        self.call();
    }
}

struct Waste<T>(Mutex<Option<Box<T>>>);

impl<T: Send> Errand for Waste<T> {
    fn run(&self) {
        let old = lock(&self.0).take();
        drop(old);
    }
}

/// Where the sound thread puts what it was given and does not need any more.
pub struct Bin<T: Send + 'static> {
    waste: Arc<Waste<T>>,
    helper: Option<Arc<Helper>>,
}

impl<T: Send + 'static> Bin<T> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let waste = Arc::new(Waste(ready()));
        let helper = Helper::get(For::Memory);
        if let Some(h) = &helper {
            let errand: Arc<dyn Errand> = waste.clone();
            h.add(&errand);
        }
        Self { waste, helper }
    }

    /// Takes it out of its place. If the bin is still full, it stays there until the next try.
    #[inline]
    pub fn throw(&self, old: &mut Option<Box<T>>) {
        if old.is_none() {
            return;
        }
        if !is_live() {
            *old = None;
        } else if let Ok(mut waste) = self.waste.0.try_lock()
            && waste.is_none()
        {
            *waste = old.take();
        }
        if let Some(h) = &self.helper {
            h.thread.unpark();
        }
    }
}

/// Tables that all instances read together. Each is made for the first one that asks and goes away
/// with the last one that holds it, if it keeps its numbers in a `Vec` or a `Box`. Not for the
/// sound thread.
pub struct Pool<K, T: ?Sized>(Mutex<Vec<(K, Weak<T>)>>);

impl<K: PartialEq, T: ?Sized> Pool<K, T> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// The table with this key. Who asks for the same one in the meantime waits for it.
    pub fn get(&self, key: K, make: impl FnOnce() -> T) -> Arc<T>
    where
        T: Sized,
    {
        self.share(key, || Arc::new(make()))
    }

    /// The same for something that comes in its own `Arc`.
    pub fn share(&self, key: K, make: impl FnOnce() -> Arc<T>) -> Arc<T> {
        let mut all = lock(&self.0);
        all.retain(|t| t.1.strong_count() > 0);
        if let Some(t) = all.iter().find(|t| t.0 == key).and_then(|t| t.1.upgrade()) {
            return t;
        }
        let new = make();
        all.push((key, Arc::downgrade(&new)));
        // What stays when all are closed should be next to nothing.
        all.shrink_to_fit();
        new
    }
}

/// A Fourier transform of `size` real samples. Its tables are longer than most of the sounds it
/// works on, so everybody with the same size shares them.
pub fn forth(size: usize) -> Arc<dyn RealToComplex<f32>> {
    static ALL: Pool<usize, dyn RealToComplex<f32>> = Pool::new();
    ALL.share(size, || RealFftPlanner::new().plan_fft_forward(size))
}

/// The way back.
pub fn back(size: usize) -> Arc<dyn ComplexToReal<f32>> {
    static ALL: Pool<usize, dyn ComplexToReal<f32>> = Pool::new();
    ALL.share(size, || RealFftPlanner::new().plan_fft_inverse(size))
}

/// Work that must not hold up the sound.
pub trait Work: Send + Sync + 'static {
    /// Runs on the helper thread, once for one or several calls.
    fn work(&self);
}

struct Job {
    work: Arc<dyn Work>,
    called: AtomicBool,
    gone: AtomicBool,
    busy: Mutex<()>,
}

impl Errand for Job {
    fn run(&self) {
        if self.called.swap(false, Relaxed) {
            let _busy = lock(&self.busy);
            if !self.gone.load(Relaxed) {
                self.work.work();
            }
        }
    }
}

/// A place at the helper for one kind of work. When it is dropped, it waits until work that is
/// going on has ended.
pub struct Post {
    job: Arc<Job>,
    helper: Option<Arc<Helper>>,
}

impl Post {
    pub fn new(work: Arc<dyn Work>) -> Self {
        let job = Arc::new(Job { work, called: AtomicBool::new(false), gone: AtomicBool::new(false), busy: ready() });
        let helper = Helper::get(For::Work);
        if let Some(h) = &helper {
            let errand: Arc<dyn Errand> = job.clone();
            h.add(&errand);
        }
        Self { job, helper }
    }

    /// Asks for the work. For the sound thread: it neither waits nor needs memory.
    #[inline]
    pub fn call(&self) {
        self.job.called.store(true, Relaxed);
        if let Some(h) = &self.helper {
            h.thread.unpark();
        }
    }
}

impl Drop for Post {
    fn drop(&mut self) {
        self.job.gone.store(true, Relaxed);
        drop(lock(&self.job.busy));
    }
}

/// Something with a length that can go on where a shorter or longer one was.
pub trait Long: Send + 'static {
    /// How many samples of its memory cannot be used as a delay. Together with them the length is
    /// a power of two.
    const SPARE: usize;
    fn with(samples: usize) -> Self;
    /// Takes over what the old one holds, as much of it as there is room for.
    fn follow(&mut self, old: &Self);
    fn clear(&mut self);
}

impl Long for Line {
    const SPARE: usize = 8;

    fn with(samples: usize) -> Self {
        Self::new(samples)
    }

    fn follow(&mut self, old: &Self) {
        Line::follow(self, old);
    }

    fn clear(&mut self) {
        Line::clear(self);
    }
}

/// Several that come and go together.
impl<T: Long, const N: usize> Long for [T; N] {
    const SPARE: usize = T::SPARE;

    fn with(samples: usize) -> Self {
        std::array::from_fn(|_| T::with(samples))
    }

    fn follow(&mut self, old: &Self) {
        self.iter_mut().zip(old).for_each(|(new, old)| new.follow(old));
    }

    fn clear(&mut self) {
        self.iter_mut().for_each(T::clear);
    }
}

/// A delay line, or several, only as long as it has to be.
pub struct Reach<T: Long = Line> {
    line: Later<T>,
    /// Never longer than this.
    most: usize,
}

impl<T: Long> Reach<T> {
    /// `most` is the longest delay in samples that will ever be asked for.
    pub fn new(most: usize) -> Self {
        Self { line: Later::new(T::with), most }
    }

    /// Asks for room for a delay, once for every slice. It grows at once and shrinks after a
    /// while. Until the longer one is there, the answer is the old one, or none at first.
    #[inline]
    pub fn need(&mut self, samples: usize) -> Option<&mut T> {
        // There is always room for a power of two, so sizes in between would be made for nothing.
        let size = (samples.min(self.most).max(200) + T::SPARE).next_power_of_two() - T::SPARE;
        self.line.need_room(size, |old, new| new.follow(old))
    }

    #[inline]
    pub fn get(&mut self) -> Option<&mut T> {
        self.line.get()
    }

    #[inline]
    pub fn peek(&self) -> Option<&T> {
        self.line.peek()
    }

    /// It is not needed in this slice.
    #[inline]
    pub fn rest(&mut self) {
        self.line.rest();
    }

    /// Gives it back without waiting.
    pub fn leave(&mut self) {
        self.line.leave();
    }

    pub fn clear(&mut self) {
        if let Some(l) = self.line.get() {
            l.clear();
        }
    }
}

impl Line {
    /// Goes on with what another line holds, as much of it as there is room for.
    pub fn follow(&mut self, old: &Line) {
        const PIECE: usize = 512;
        let (from, room) = (old.longest() as usize, self.longest() as usize);
        let mut left = from.min(room);
        // Where the old one ends there is silence now, so its oldest samples come up slowly.
        let fade = if room > from { (from / 8).min(PIECE) } else { 0 };
        let mut piece = [0f32; PIECE];
        while left > 0 {
            let n = left.min(PIECE);
            old.piece(left - 1, &mut piece[..n]);
            if left == from {
                piece[..fade.min(n)].iter_mut().enumerate().for_each(|(k, x)| *x *= k as f32 / fade as f32);
            }
            self.pushes(&piece[..n]);
            left -= n;
        }
    }
}

impl Smear {
    pub(crate) fn follow(&mut self, old: &Smear) {
        self.line.follow(&old.line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait(mut done: impl FnMut() -> bool) {
        let begin = Instant::now();
        while !done() {
            assert!(begin.elapsed() < Duration::from_secs(20), "the helper does not answer");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn it_comes_when_it_is_needed_and_goes_again() {
        live(true, comes_and_goes);
    }

    fn comes_and_goes() {
        static THERE: AtomicUsize = AtomicUsize::new(0);
        struct Big(usize);
        impl Drop for Big {
            fn drop(&mut self) {
                THERE.fetch_sub(1, Relaxed);
            }
        }
        let mut b = Later::new(|n| {
            THERE.fetch_add(1, Relaxed);
            Big(n)
        });
        assert!(b.get().is_none() && b.need(3).is_none());
        wait(|| b.need(3).is_some());
        // The old one stays until the new one is there.
        assert!(b.need(5).is_some_and(|b| b.0 == 3));
        wait(|| b.need(5).is_some_and(|b| b.0 == 5));
        wait(|| THERE.load(Relaxed) == 1);
        for _ in 0..PATIENCE - 1 {
            b.rest();
        }
        assert!(b.get().is_some());
        wait(|| {
            b.rest();
            b.get().is_none()
        });
        wait(|| THERE.load(Relaxed) == 0);
        live(false, || assert!(b.need(7).is_some_and(|b| b.0 == 7)));
        drop(b);
        assert_eq!(THERE.load(Relaxed), 0);
    }

    #[test]
    fn many_come_and_go_and_nothing_hangs() {
        live(true, many);
    }

    fn many() {
        for round in 0..200usize {
            let mut all: Vec<Later<Vec<u8>>> = (0..5).map(|_| Later::new(|n| vec![0; n])).collect();
            for step in 0..round % 7 {
                for (k, b) in all.iter_mut().enumerate() {
                    let _ = b.need(1000 * (k + step + 1));
                    if (k + step) % 3 == 0 {
                        b.leave();
                    }
                }
            }
        }
    }

    #[test]
    fn work_is_done_beside_and_ends_before_its_place_does() {
        #[derive(Default)]
        struct Slow {
            begun: AtomicUsize,
            ended: AtomicUsize,
        }
        impl Work for Slow {
            fn work(&self) {
                self.begun.fetch_add(1, Relaxed);
                std::thread::sleep(Duration::from_millis(30));
                self.ended.fetch_add(1, Relaxed);
            }
        }
        struct Broken;
        impl Work for Broken {
            fn work(&self) {
                std::panic::resume_unwind(Box::new(1));
            }
        }
        let slow = Arc::new(Slow::default());
        let (post, broken) = (Post::new(slow.clone()), Post::new(Arc::new(Broken)));
        broken.call();
        post.call();
        wait(|| slow.ended.load(Relaxed) == 1);
        post.call();
        wait(|| slow.begun.load(Relaxed) == 2);
        drop(post);
        assert_eq!(slow.ended.load(Relaxed), 2);
    }

    #[test]
    fn a_table_is_made_once_and_goes_with_the_last() {
        static ALL: Pool<u32, Vec<u32>> = Pool::new();
        let a = ALL.get(3, || vec![3]);
        let b = ALL.get(3, || panic!("it is there already"));
        assert!(Arc::ptr_eq(&a, &b) && ALL.get(4, || vec![4])[0] == 4);
        drop((a, b));
        assert_eq!(ALL.get(3, || vec![5])[0], 5);
    }

    #[test]
    fn room_grows_at_once_and_shrinks_after_a_while() {
        let mut b = Later::new(|n| vec![0u8; n]);
        let mut need = |n: usize, times: u32| {
            for _ in 1..times {
                b.need_room(n, |_, _| {});
            }
            b.need_room(n, |_, _| {}).map_or(0, |b| b.len())
        };
        assert_eq!(need(100, 1), 100);
        assert_eq!(need(300, 1), 300);
        assert_eq!(need(100, PATIENCE - 1), 300);
        assert_eq!(need(300, 1), 300);
        assert_eq!(need(100, PATIENCE), 100);
    }

    #[test]
    fn a_bin_takes_what_the_sound_does_not_need() {
        let thing = Arc::new(());
        let bin: Bin<Arc<()>> = Bin::new();
        live(true, || {
            let mut all = [Some(Box::new(thing.clone())), Some(Box::new(thing.clone()))];
            wait(|| {
                all.iter_mut().for_each(|t| bin.throw(t));
                all.iter().all(|t| t.is_none())
            });
            wait(|| Arc::strong_count(&thing) == 1);
        });
    }

    #[test]
    fn a_line_keeps_its_sound_when_it_grows() {
        let mut a: Reach = Reach::new(100_000);
        for k in 0..5000 {
            if let Some(l) = a.need(900) {
                l.push(k as f32);
            }
        }
        let l = a.need(3000).expect("it is there at once");
        assert_eq!((l.at(0), l.at(400)), (4999.0, 4599.0));
        assert_eq!(l.at(3000), 0.0);
    }
}

//! For tests: counts what the audio thread asks the memory allocator for. It has to be nothing,
//! because the allocator may make it wait for another thread.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static WATCHED: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

fn count() {
    let _ = WATCHED.try_with(|w| {
        if w.get() {
            CALLS.with(|c| c.set(c.get() + 1));
            if CALLS.with(Cell::get) == 1 {
                // With WRIGHT_WHERE it says where the first one came from. That asks for memory
                // itself, which must not count.
                w.set(false);
                if std::env::var_os("WRIGHT_WHERE").is_some() {
                    eprintln!("{}", std::backtrace::Backtrace::force_capture());
                }
                w.set(true);
            }
        }
    });
}

// SAFETY: every call goes to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count();
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Does what the audio thread does, and says how often that allocates or frees memory.
pub fn calls<T>(work: impl FnOnce() -> T) -> (T, usize) {
    CALLS.with(|c| c.set(0));
    WATCHED.with(|w| w.set(true));
    let result = work();
    WATCHED.with(|w| w.set(false));
    (result, CALLS.with(Cell::get))
}

/// Fails if this allocates or frees memory.
#[track_caller]
pub fn none<T>(work: impl FnOnce() -> T) -> T {
    let (result, calls) = calls(work);
    assert_eq!(calls, 0, "calls of the allocator on the audio thread");
    result
}

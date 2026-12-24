//! The controls and displays that belong to the program and not to a plugin. The window and the
//! sound thread share them and never wait for each other.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use wright_core::shared::Atom;

/// What feeds the chain, for the sound thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum Feed {
    /// The first plugin makes the sound, or nothing does.
    #[default]
    Plugin,
    Live,
    File,
}

pub struct Board {
    // The player's side.
    pub tempo: Atom,
    /// Quarter notes in a bar.
    pub bar: AtomicU32,
    pub metronome: AtomicBool,
    pub metronome_level: Atom,
    /// Loudness of everything, as a factor.
    pub volume: Atom,
    feed: AtomicU32,
    pub live_level: Atom,
    /// Whether the live input is heard.
    pub live_open: AtomicBool,
    pub file_level: Atom,
    pub file_loops: AtomicBool,
    /// Place in the file to go to, 0 to 1, or NaN.
    pub file_seek: Atom,

    // The sound's side.
    pub playing: AtomicBool,
    /// Beats until the start while it counts in.
    pub lead: Atom,
    beat: AtomicU64,
    pub file_at: Atom,
    /// Loudest samples since the window looked.
    pub out: [Atom; 2],
    pub live: [Atom; 2],
    pub limited: Atom,
    /// Share of the available time that the sound needs.
    pub load: Atom,
    /// Delay of the plugins in milliseconds.
    pub latency_ms: Atom,
    /// Goes up with every note.
    pub notes: AtomicU32,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            tempo: Atom::new(120.0),
            bar: AtomicU32::new(4),
            metronome: AtomicBool::new(false),
            metronome_level: Atom::new(0.5),
            volume: Atom::new(1.0),
            feed: AtomicU32::new(Feed::Plugin as u32),
            live_level: Atom::new(1.0),
            live_open: AtomicBool::new(true),
            file_level: Atom::new(1.0),
            file_loops: AtomicBool::new(true),
            file_seek: Atom::new(f32::NAN),
            playing: AtomicBool::new(false),
            lead: Atom::new(0.0),
            beat: AtomicU64::new(0),
            file_at: Atom::new(0.0),
            out: Default::default(),
            live: Default::default(),
            limited: Atom::default(),
            load: Atom::default(),
            latency_ms: Atom::default(),
            notes: AtomicU32::new(0),
        }
    }
}

impl Board {
    pub fn feed(&self) -> Feed {
        match self.feed.load(Relaxed) {
            1 => Feed::Live,
            2 => Feed::File,
            _ => Feed::Plugin,
        }
    }

    pub fn set_feed(&self, feed: Feed) {
        self.feed.store(feed as u32, Relaxed);
    }

    /// Quarter notes since the start.
    pub fn beat(&self) -> f64 {
        f64::from_bits(self.beat.load(Relaxed))
    }

    pub fn set_beat(&self, beat: f64) {
        self.beat.store(beat.to_bits(), Relaxed);
    }
}

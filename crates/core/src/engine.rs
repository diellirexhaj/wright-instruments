//! The contract between a plugin's sound and everything around it.

use crate::def::{Def, Values};
use crate::preset::Preset;
use crate::shared::Shared;
use crate::tuning::Tuning;
use crate::ui::{Panel, Theme};
use std::any::Any;
use std::sync::Arc;
use wright_dsp::store::Pool;

/// The sound is made in slices of at most this many samples; controls change in between.
pub const SLICE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    On {
        key: u8,
        ch: u8,
        vel: f32,
    },
    Off {
        key: u8,
        ch: u8,
        vel: f32,
    },
    /// In semitones, already multiplied by the bend range.
    Bend {
        ch: u8,
        semis: f32,
    },
    Pressure {
        ch: u8,
        value: f32,
    },
    KeyPressure {
        key: u8,
        ch: u8,
        value: f32,
    },
    /// The third dimension of MPE controllers.
    Timbre {
        ch: u8,
        value: f32,
    },
    Cc {
        ch: u8,
        cc: u8,
        value: f32,
    },
    /// A program change, for the registrations of an organ and the like.
    Program {
        ch: u8,
        number: u8,
    },
    /// Everything stops at once.
    Panic,
}

/// Facts about this moment.
pub struct Ctx {
    pub rate: f32,
    pub tempo: f32,
    /// Position in quarter notes; runs on by itself if the host stands still.
    pub beat: f64,
    pub playing: bool,
    pub tuning: Tuning,
    pub shared: Arc<Shared>,
    /// Notes that the plugin sends out, with their place in the block.
    pub out: Vec<(u32, Event)>,
    pub now: u32,
    pub(crate) order: [f32; ORDER],
    pub(crate) watched: bool,
}

/// Numbers that describe work for the helper thread.
pub const ORDER: usize = 12;

impl Ctx {
    pub fn new(rate: f32, shared: Arc<Shared>) -> Self {
        Self {
            rate,
            tempo: 120.0,
            beat: 0.0,
            playing: false,
            tuning: Tuning::default(),
            shared,
            out: Vec::with_capacity(256),
            now: 0,
            order: [f32::NAN; ORDER],
            watched: true,
        }
    }

    /// Whether anybody can see what goes into the probes. Pictures that take work or memory, such
    /// as a spectrum, are only made if so. Always true where nobody waits for the sound.
    #[inline]
    pub fn watched(&self) -> bool {
        self.watched
    }

    /// Asks for heavy work that must not hold up the sound, see [`Spec::heavy`]. Asking for the
    /// same again costs nothing.
    pub fn order(&mut self, what: [f32; ORDER]) {
        self.order = what;
    }

    pub fn ordered(&self) -> [f32; ORDER] {
        self.order
    }

    #[inline]
    pub fn probe(&self, i: usize, x: f32) {
        self.shared.probe[i].set(x);
    }

    pub fn beats_per_sample(&self) -> f64 {
        self.tempo as f64 / 60.0 / self.rate as f64
    }
}

/// One slice of sound.
pub struct Io<'a> {
    pub l: &'a mut [f32],
    pub r: &'a mut [f32],
    /// The second input, if the host has connected one.
    pub side: Option<(&'a [f32], &'a [f32])>,
}

pub trait Engine: Send {
    /// Whether it has the memory for what is about to come. If not, it asks for that; this and all
    /// later events then wait for a few milliseconds. See [`wright_dsp::store`].
    fn ready(&mut self, _event: &Event, _v: &Values, _ctx: &Ctx) -> bool {
        true
    }
    fn event(&mut self, _event: Event, _v: &Values, _ctx: &mut Ctx) {}
    /// Instruments add to silence, effects change what is there.
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx);
    /// In samples. It may change while the sound runs, up to [`Self::most_latency`]; the host is told.
    fn latency(&self) -> usize {
        0
    }
    fn most_latency(&self) -> usize {
        self.latency()
    }
    /// Takes the result of [`Spec::heavy`] and gives back what it replaces. This runs on the sound
    /// thread, so swap the contents and return the same box.
    fn receive(&mut self, _new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        None
    }
    /// Gives away what is not needed any more, for instance what has faded out after
    /// [`Self::receive`]. Asked once for every slice if there is a [`Spec::heavy`].
    fn waste(&mut self) -> Option<Box<dyn Any + Send>> {
        None
    }
}

pub type Heavy = fn(&[f32; ORDER], &Shared, f32) -> Box<dyn Any + Send>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Instrument,
    Effect,
}

/// Everything that makes one plugin.
pub struct Spec {
    pub name: &'static str,
    /// Short lower-case name for files and hosts. Never changes.
    pub id: &'static str,
    pub tagline: &'static str,
    pub family: Family,
    /// Whether there is a second input.
    pub side: bool,
    /// Logical size of the play page, below the header.
    pub size: (f32, f32),
    pub theme: Theme,
    pub defs: &'static [Def],
    pub presets: fn() -> Vec<Preset>,
    pub engine: fn(f32, &Arc<Shared>) -> Box<dyn Engine>,
    pub heavy: Option<Heavy>,
    pub face: fn(&mut Panel),
    /// Whether the expression pedal turns the volume. Winds and bows use it for something else.
    pub swell: bool,
    /// Whether it sends notes to other plugins, see [`Ctx::out`].
    pub sends: bool,
    /// Whether the MIDI channel of a note means something also without MPE: the manuals of an
    /// organ, the strings of a guitar controller. Otherwise every note arrives on channel 0.
    pub channels: bool,
}

struct Silence;

impl Engine for Silence {
    fn render(&mut self, _io: &mut Io, _v: &Values, _ctx: &mut Ctx) {}
}

impl Spec {
    /// For everything a plugin does not say: `Spec { name: "…", ..Spec::BASE }`.
    pub const BASE: Spec = Spec {
        name: "",
        id: "",
        tagline: "",
        family: Family::Instrument,
        side: false,
        size: (1080.0, 600.0),
        theme: Theme::new(0x1b1d21, 0x24272c, 0xe8e6e1, 0xe0a34a),
        defs: &[],
        presets: Vec::new,
        engine: |_, _| Box::new(Silence),
        heavy: None,
        face: |_| {},
        swell: true,
        sends: false,
        channels: false,
    };

    /// All parameters: the plugin's own, then the common ones.
    pub fn all_defs(&self) -> Vec<Def> {
        let common = match self.family {
            Family::Instrument => crate::common::ALL,
            Family::Effect => &crate::common::ALL[..crate::common::FOR_EFFECTS],
        };
        self.defs.iter().chain(common).copied().collect()
    }

    /// The same list, one for all instances that are open. Not for the sound thread.
    pub fn shared_defs(&self) -> Arc<Vec<Def>> {
        static ALL: Pool<(&str, usize), Vec<Def>> = Pool::new();
        ALL.get((self.id, self.defs.as_ptr() as usize), || self.all_defs())
    }

    pub const fn class(&self) -> [u8; 16] {
        let mut out = *b"DRwi............";
        let id = self.id.as_bytes();
        let mut i = 0;
        while i < id.len() && i < 12 {
            out[4 + i] = id[i];
            i += 1;
        }
        out
    }
}

/// Which key is played by which voice, with all three pedals of a piano.
#[derive(Clone, Debug)]
pub struct Slots {
    slots: Vec<Slot>,
    clock: u64,
    pub sustain: bool,
    sostenuto: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Slot {
    pub key: u8,
    pub ch: u8,
    pub down: bool,
    kept: bool,
    pub sounding: bool,
    age: u64,
}

impl Slots {
    pub fn new(voices: usize) -> Self {
        Self { slots: vec![Slot::default(); voices], clock: 0, sustain: false, sostenuto: false }
    }

    pub fn get(&self, i: usize) -> Slot {
        self.slots[i]
    }

    /// Finds a voice for a new note: the one that already has this key if `again`, a silent one,
    /// or the one that will be missed least. `limit` is how many voices may be used.
    pub fn on(&mut self, key: u8, ch: u8, again: bool, limit: usize) -> usize {
        self.clock += 1;
        let limit = limit.clamp(1, self.slots.len());
        let pool = &self.slots[..limit];
        let same = pool.iter().position(|s| again && s.sounding && s.key == key && s.ch == ch);
        let i = same.or_else(|| pool.iter().position(|s| !s.sounding)).unwrap_or_else(|| {
            let rank = |s: &Slot| (s.down as u64 * 2 + s.kept as u64, s.age);
            (0..limit).min_by_key(|i| rank(&pool[*i])).unwrap_or(0)
        });
        self.slots[i] = Slot { key, ch, down: true, kept: false, sounding: true, age: self.clock };
        i
    }

    /// The key goes up. `release` is called for every voice that has to fall silent.
    pub fn off(&mut self, key: u8, ch: u8, mut release: impl FnMut(usize)) {
        for (i, s) in self.slots.iter_mut().enumerate() {
            if s.down && s.key == key && s.ch == ch {
                s.down = false;
                if !self.sustain && !s.kept {
                    release(i);
                }
            }
        }
    }

    pub fn set_sustain(&mut self, on: bool, mut release: impl FnMut(usize)) {
        if self.sustain && !on {
            for (i, s) in self.slots.iter().enumerate() {
                if s.sounding && !s.down && !s.kept {
                    release(i);
                }
            }
        }
        self.sustain = on;
    }

    /// The middle pedal keeps only the notes that are held when it goes down.
    pub fn set_sostenuto(&mut self, on: bool, mut release: impl FnMut(usize)) {
        if on && !self.sostenuto {
            for s in &mut self.slots {
                s.kept = s.down;
            }
        } else if !on && self.sostenuto {
            for (i, s) in self.slots.iter_mut().enumerate() {
                if s.kept && !s.down && !self.sustain && s.sounding {
                    release(i);
                }
                s.kept = false;
            }
        }
        self.sostenuto = on;
    }

    /// The voice has faded out and is free.
    pub fn done(&mut self, i: usize) {
        self.slots[i].sounding = false;
        self.slots[i].down = false;
    }

    /// The newest key that is still down, for playing one note at a time.
    pub fn newest_down(&self) -> Option<(usize, Slot)> {
        self.slots.iter().copied().enumerate().filter(|(_, s)| s.down).max_by_key(|(_, s)| s.age)
    }
}

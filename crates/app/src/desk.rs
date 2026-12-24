//! What the player has put together, and everything that can be done with it. It knows nothing
//! about how it is drawn.

use crate::audio::{Audio, Backend, View as Sound};
use crate::backstage::{Backstage, File};
use crate::board::{Board, Feed};
use crate::midi::Midi;
use crate::plugin::Plugin;
use crate::recorder::{Done, Recording};
use crate::sets::{self, Prefs, Saved, Set, Source as Origin};
use crate::stage::Order;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use wright_core::ui::Window;
use wright_core::{Event, Family, Spec};

/// Most plugins behind the source.
pub const MOST: usize = 8;
/// Changes are written down this often.
const KEEP: Duration = Duration::from_secs(8);
/// A message disappears after this time.
const READ: Duration = Duration::from_secs(8);

/// A plugin with its window.
pub struct Slot {
    pub plugin: Arc<Plugin>,
    pub window: Window,
}

impl Slot {
    pub fn new(plugin: Arc<Plugin>) -> Self {
        let window = Window::new(plugin.spec, plugin.shared.clone(), plugin.defs.clone());
        Self { plugin, window }
    }
}

#[derive(Default)]
pub enum Source {
    #[default]
    None,
    Plugin(Box<Slot>),
    Live,
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Source,
    Effect(usize),
    Sound,
    Sets,
}

/// What can be taken back.
enum Undo {
    Effect(usize, Box<Slot>),
    Source(Source, Option<PathBuf>),
}

pub enum Offer {
    Nothing,
    Undo,
    Folder(PathBuf),
}

pub struct Toast {
    pub text: String,
    pub since: Instant,
    pub offer: Offer,
}

pub struct Desk {
    pub back: Backstage,
    pub board: Arc<Board>,
    pub audio: Audio,
    pub midi: Midi,
    pub prefs: Prefs,
    pub source: Source,
    pub effects: Vec<Slot>,
    pub page: Page,
    pub toast: Option<Toast>,
    /// The microphone may be open. Never true by itself after a start.
    pub ear: bool,
    /// The input also goes to effects that have a second one.
    pub side: bool,
    /// Name of the set that was saved or loaded last.
    pub set: String,
    undo: Option<Undo>,
    recording: Option<Recording>,
    /// The recording has started the time and stops it again.
    rolls: bool,
    /// Whether the input is wanted, as the devices were told last.
    listens: bool,
    /// Nobody has decided yet whether the input opens by itself.
    asked: bool,
    /// Whether changes are written down for the next start.
    pub keeps: bool,
    kept: (String, String),
    keep_at: Instant,
    taps: Vec<Instant>,
}

impl Desk {
    pub fn new(backend: Box<dyn Backend>, prefs: Prefs, wake: impl Fn() + Send + 'static) -> Self {
        let back = Backstage::new();
        let maker = back.clone();
        let real = backend.is_real();
        let audio = Audio::new(backend, back.board.clone(), move |rate| maker.stage(rate), wake);
        let out = back.clone();
        let midi = if real {
            Midi::new(back.keys.clone(), prefs.midi_off.clone(), prefs.midi_out.clone(), move |port| out.midi_out(port))
        } else {
            Midi::none()
        };
        Self { keeps: true, ..Self::with(back, audio, midi, prefs) }
    }

    /// With parts that somebody else has made. Writes nothing down.
    pub fn with(back: Backstage, audio: Audio, midi: Midi, prefs: Prefs) -> Self {
        let board = back.board.clone();
        board.volume.set(prefs.volume);
        board.metronome_level.set(prefs.metronome_level);
        let kept = (String::new(), prefs.write());
        let desk = Self {
            back,
            board,
            audio,
            midi,
            prefs,
            source: Source::None,
            effects: Vec::new(),
            page: Page::Home,
            toast: None,
            ear: false,
            side: false,
            set: String::new(),
            undo: None,
            recording: None,
            rolls: false,
            listens: false,
            asked: false,
            keeps: false,
            kept,
            keep_at: Instant::now(),
            taps: Vec::new(),
        };
        desk.audio.start(&desk.prefs.sound, false);
        desk
    }

    // ---- the chain ----

    /// All plugins in their order.
    pub fn plugins(&self) -> impl Iterator<Item = &Arc<Plugin>> {
        let first = if let Source::Plugin(slot) = &self.source { Some(&slot.plugin) } else { None };
        first.into_iter().chain(self.effects.iter().map(|s| &s.plugin))
    }

    pub fn slot(&mut self) -> Option<&mut Slot> {
        match self.page {
            Page::Source => {
                if let Source::Plugin(slot) = &mut self.source {
                    return Some(slot);
                }
                None
            }
            Page::Effect(k) => self.effects.get_mut(k),
            _ => None,
        }
    }

    pub fn has(&self, spec: &Spec) -> bool {
        self.plugins().any(|p| p.spec.id == spec.id)
    }

    /// Tells the sound what has changed in the order or in the source.
    fn sync(&mut self) {
        self.board.set_feed(match self.source {
            Source::Live => Feed::Live,
            Source::File => Feed::File,
            _ => Feed::Plugin,
        });
        self.back.set_line(self.plugins().cloned().collect());
        self.listen();
    }

    /// Whether the chain can do something with the input.
    pub fn needs_input(&self) -> bool {
        matches!(self.source, Source::Live) || self.side && self.effects.iter().any(|s| s.plugin.spec.side)
    }

    /// Opens or closes the input if that has to change.
    fn listen(&mut self) {
        let listen = self.needs_input() && self.ear && self.prefs.sound.input.is_some();
        if listen != self.listens {
            self.start_sound();
        }
    }

    /// Starts the devices with what is chosen.
    pub fn start_sound(&mut self) {
        self.listens = self.needs_input() && self.ear && self.prefs.sound.input.is_some();
        self.audio.start(&self.prefs.sound, self.listens);
    }

    /// The player clicks on a plugin in the gallery.
    pub fn choose(&mut self, spec: &'static Spec) {
        if spec.family == Family::Instrument {
            self.set_source(Source::Plugin(Box::new(Slot::new(Plugin::new(spec)))));
        } else {
            self.add(spec);
        }
    }

    /// Puts a plugin at the end of the chain. An instrument there plays along with the source.
    pub fn add(&mut self, spec: &'static Spec) {
        if self.effects.len() >= MOST {
            self.say(format!("There is room for {MOST} plugins behind the source. Take one out first."), Offer::Nothing);
            return;
        }
        self.effects.push(Slot::new(Plugin::new(spec)));
        self.page = Page::Effect(self.effects.len() - 1);
        self.sync();
    }

    fn set_source(&mut self, source: Source) {
        let file = self.back.file().path().cloned();
        let name = self.source_name();
        let was = std::mem::replace(&mut self.source, source);
        if !matches!(self.source, Source::File) {
            self.back.close_file();
        }
        if !matches!(was, Source::None) {
            self.say(format!("{name} is replaced"), Offer::Undo);
            self.undo = Some(Undo::Source(was, file));
        }
        self.page = Page::Source;
        self.sync();
    }

    /// The input becomes the source. It opens now, because the player has just asked for it.
    pub fn play_live(&mut self) {
        self.open_ear();
        if !matches!(self.source, Source::Live) {
            self.set_source(Source::Live);
        }
        self.listen();
    }

    fn open_ear(&mut self) {
        self.asked = true;
        self.ear = true;
        let howls = self.may_howl();
        self.board.live_open.store(!howls, Relaxed);
    }

    /// The player has chosen another input for what is there.
    pub fn play_live_again(&mut self) {
        self.open_ear();
        self.start_sound();
    }

    /// Gives the input to effects with a second one, or takes it away.
    pub fn give_side(&mut self, on: bool) {
        self.side = on;
        if on {
            self.asked = true;
            self.ear = true;
        }
        self.listen();
    }

    pub fn play_file(&mut self, path: PathBuf) {
        self.set_source(Source::File);
        self.back.open_file(path);
    }

    /// Without any source, only the page to choose one is there.
    pub fn clear_source(&mut self) {
        self.set_source(Source::None);
    }

    pub fn remove(&mut self, k: usize) {
        if k >= self.effects.len() {
            return;
        }
        let slot = self.effects.remove(k);
        self.say(format!("{} is taken out", slot.plugin.spec.name), Offer::Undo);
        self.undo = Some(Undo::Effect(k, Box::new(slot)));
        self.page = match self.page {
            Page::Effect(p) if p > k || p == self.effects.len() && p > 0 => Page::Effect(p - 1),
            Page::Effect(0) if self.effects.is_empty() => Page::Source,
            page => page,
        };
        self.sync();
    }

    pub fn move_effect(&mut self, from: usize, to: usize) {
        if from == to || from >= self.effects.len() || to >= self.effects.len() {
            return;
        }
        let slot = self.effects.remove(from);
        self.effects.insert(to, slot);
        // The page follows the plugin that it shows.
        if let Page::Effect(p) = &mut self.page {
            *p = if *p == from {
                to
            } else if from < *p && *p <= to {
                *p - 1
            } else if to <= *p && *p < from {
                *p + 1
            } else {
                *p
            };
        }
        self.sync();
    }

    pub fn take_back(&mut self) {
        self.toast = None;
        match self.undo.take() {
            Some(Undo::Effect(k, slot)) => {
                let k = k.min(self.effects.len());
                self.effects.insert(k, *slot);
                self.page = Page::Effect(k);
            }
            Some(Undo::Source(source, file)) => {
                self.source = source;
                match file {
                    Some(path) if matches!(self.source, Source::File) => self.back.open_file(path),
                    _ => self.back.close_file(),
                }
                self.page = Page::Source;
            }
            None => return,
        }
        self.sync();
    }

    pub fn source_name(&self) -> String {
        match &self.source {
            Source::None => "Source".into(),
            Source::Plugin(slot) => slot.plugin.spec.name.into(),
            Source::Live => "Live input".into(),
            Source::File => match self.back.file() {
                File::Ready(_, f) => f.name.clone(),
                file => file.path().and_then(|p| p.file_stem()).map_or_else(|| "Sound file".into(), |n| n.to_string_lossy().into_owned()),
            },
        }
    }

    /// A microphone that hears the loudspeakers starts to howl.
    pub fn may_howl(&mut self) -> bool {
        let view = self.audio.view(false);
        let input = view.devices.inputs.iter().find(|i| Some(&i.name) == self.prefs.sound.input.as_ref());
        let output = self.prefs.sound.output.as_ref().unwrap_or(&view.output);
        let output = view.devices.outputs.iter().find(|o| o.name == *output);
        input.is_none_or(|i| i.microphone) && output.is_none_or(|o| !o.headphones)
    }

    // ---- messages ----

    pub fn say(&mut self, text: impl Into<String>, offer: Offer) {
        self.toast = Some(Toast { text: text.into(), since: Instant::now(), offer });
    }

    // ---- time and recording ----

    pub fn is_rolling(&self) -> bool {
        self.board.playing.load(Relaxed) || self.board.lead.get() > 0.0
    }

    pub fn play_or_stop(&mut self) {
        if self.is_rolling() {
            self.back.tell(Order::Stop);
            if self.recording.is_some() {
                self.rolls = false;
                self.end_recording();
            }
        } else {
            self.back.tell(Order::Play(0.0));
        }
    }

    pub fn recorded(&self) -> Option<f32> {
        self.recording.as_ref().map(Recording::seconds)
    }

    pub fn record_or_stop(&mut self) {
        if self.recording.is_some() {
            self.end_recording();
            return;
        }
        match self.back.record(&self.source_name()) {
            Ok(recording) => {
                self.recording = Some(recording);
                self.rolls = !self.is_rolling();
                if self.rolls {
                    let counts = self.prefs.count_in && self.board.metronome.load(Relaxed);
                    let lead = if counts { self.board.bar.load(Relaxed) as f64 } else { 0.0 };
                    self.back.tell(Order::Play(lead));
                }
            }
            Err(e) => self.say(format!("Not recorded: {e}"), Offer::Nothing),
        }
    }

    fn end_recording(&mut self) {
        // The sound gives the files back, and `tend` says where they are when they are complete.
        self.back.tell(Order::EndRecord);
        if self.rolls {
            self.back.tell(Order::Stop);
            self.rolls = false;
        }
    }

    pub fn set_tempo(&mut self, tempo: f32) {
        self.board.tempo.set((tempo.clamp(20.0, 400.0) * 100.0).round() / 100.0);
    }

    /// Follows somebody who taps the beat.
    pub fn tap(&mut self) {
        let now = Instant::now();
        if self.taps.last().is_some_and(|t| now - *t > Duration::from_millis(2500)) {
            self.taps.clear();
        }
        self.taps.push(now);
        if self.taps.len() > 6 {
            self.taps.remove(0);
        }
        if let [first, .., last] = self.taps[..] {
            let beat = (last - first).as_secs_f32() / (self.taps.len() - 1) as f32;
            if beat > 0.1 {
                self.set_tempo((60.0 / beat * 2.0).round() / 2.0);
            }
        }
    }

    // ---- sets ----

    pub fn as_set(&self, name: &str) -> Set {
        Set {
            name: name.into(),
            tempo: self.board.tempo.get(),
            bar: self.board.bar.load(Relaxed),
            source: match &self.source {
                Source::None => Origin::None,
                Source::Plugin(slot) => Origin::Plugin(Saved::of(&slot.plugin)),
                Source::Live => Origin::Live,
                Source::File => self.back.file().path().cloned().map_or(Origin::None, Origin::File),
            },
            live_level: self.board.live_level.get(),
            file_level: self.board.file_level.get(),
            file_loops: self.board.file_loops.load(Relaxed),
            side: self.side,
            effects: self.effects.iter().map(|s| Saved::of(&s.plugin)).collect(),
            shown: match self.page {
                Page::Source => Some(0),
                Page::Effect(k) => Some(k + 1),
                _ => None,
            },
        }
    }

    /// Plays a set instead of what is there. The input opens only if the player has asked for it
    /// before.
    pub fn use_set(&mut self, set: &Set) {
        self.set.clone_from(&set.name);
        self.set_tempo(set.tempo);
        self.board.bar.store(set.bar, Relaxed);
        self.board.live_level.set(set.live_level);
        self.board.file_level.set(set.file_level);
        self.board.file_loops.store(set.file_loops, Relaxed);
        self.side = set.side;
        let mut missing = Vec::new();
        let mut make = |saved: &Saved| {
            let plugin = saved.make();
            if plugin.is_none() {
                missing.push(saved.id.clone());
            }
            plugin.map(Slot::new)
        };
        self.source = match &set.source {
            Origin::None => Source::None,
            Origin::Plugin(saved) => make(saved).map_or(Source::None, |s| Source::Plugin(Box::new(s))),
            Origin::Live => Source::Live,
            Origin::File(_) => Source::File,
        };
        self.effects = set.effects.iter().take(MOST).filter_map(&mut make).collect();
        match &set.source {
            Origin::File(path) => self.back.open_file(path.clone()),
            _ => self.back.close_file(),
        }
        self.undo = None;
        self.asked = self.ear;
        self.page = match set.shown {
            Some(0) => Page::Source,
            Some(k) if k <= self.effects.len() => Page::Effect(k - 1),
            _ => Page::Source,
        };
        if !missing.is_empty() {
            self.say(format!("This version does not have {}", missing.join(", ")), Offer::Nothing);
        }
        self.sync();
    }

    pub fn save_set(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        match sets::save(&sets::path_of(name), &self.as_set(name).write()) {
            Ok(()) => {
                self.set = name.into();
                self.say(format!("The set {name} is saved"), Offer::Folder(sets::path_of(name)));
            }
            Err(e) => self.say(format!("Not saved: {e}"), Offer::Nothing),
        }
    }

    pub fn load_set(&mut self, path: &Path) {
        match sets::load(path) {
            Ok(set) => self.use_set(&set),
            Err(e) => self.say(format!("Not loaded: {e}"), Offer::Nothing),
        }
    }

    pub fn empty(&mut self) {
        self.use_set(&Set { tempo: self.board.tempo.get(), ..Set::default() });
        self.page = Page::Home;
    }

    // ---- everything that has to be looked after ----

    /// Once per frame.
    pub fn tend(&mut self) {
        for p in self.plugins() {
            p.tend();
        }
        if let Some(done) = self.recording.as_ref().and_then(Recording::done) {
            self.recording = None;
            match done {
                Done::Saved(path) => {
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    self.say(format!("{name} is in your music folder"), Offer::Folder(path));
                }
                Done::Failed(e) => self.say(format!("Not recorded: {e}"), Offer::Nothing),
            }
        }
        if self.toast.as_ref().is_some_and(|t| t.since.elapsed() > READ) {
            self.toast = None;
        }
        // An interface opens by itself after a start, a microphone does not.
        if !self.asked && self.needs_input() {
            let view = self.audio.view(true);
            let input = view.devices.inputs.iter().find(|i| Some(&i.name) == self.prefs.sound.input.as_ref());
            if let Some(input) = input {
                self.asked = true;
                self.ear = !input.microphone;
                self.board.live_open.store(true, Relaxed);
                self.listen();
            }
        }
        if self.keep_at.elapsed() > KEEP {
            self.keep();
        }
    }

    /// Writes down what has changed, for the next start.
    pub fn keep(&mut self) {
        self.keep_at = Instant::now();
        if !self.keeps {
            return;
        }
        self.prefs.volume = self.board.volume.get();
        self.prefs.metronome_level = self.board.metronome_level.get();
        let (set, prefs) = (self.as_set(&self.set).write(), self.prefs.write());
        // A disk that is full is no reason to disturb somebody who plays. It is tried again.
        if set != self.kept.0 && sets::save(&sets::last(), &set).is_ok() {
            self.kept.0 = set;
        }
        if prefs != self.kept.1 && self.prefs.save().is_ok() {
            self.kept.1 = prefs;
        }
    }

    /// Lets go of all keys.
    pub fn panic(&self) {
        self.back.keys.play(Event::Panic);
    }

    pub fn sound(&mut self, look: bool) -> Sound {
        self.audio.view(look)
    }
}

#[cfg(test)]
#[path = "desk_tests.rs"]
mod tests;

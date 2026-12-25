//! A small VST3 host without a sound card or a window: loads the finished plugin the way a DAW
//! does and checks that it behaves.

// The constants have other types on other systems.
#![allow(clippy::unnecessary_cast)]

#[cfg(windows)]
mod window;

use crate::Result;
use std::cell::{Cell, RefCell};
use std::ffi::{c_char, c_void};
use std::path::Path;
use std::ptr::null_mut;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper};

fn ok(what: &str, result: tresult) -> Result<()> {
    if result == kResultOk { Ok(()) } else { Err(format!("{what} answered {result}").into()) }
}

fn ensure(what: impl Into<String>, condition: bool) -> Result<()> {
    condition.then_some(()).ok_or_else(|| what.into().into())
}

fn text(chars: &[c_char]) -> String {
    chars.iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect()
}

fn wide_text(chars: &[TChar]) -> String {
    let chars: Vec<u16> = chars.iter().take_while(|c| **c != 0).map(|c| *c as u16).collect();
    String::from_utf16_lossy(&chars)
}

/// What the plugin gets to know about its host.
struct Application;

impl Class for Application {
    type Interfaces = (IHostApplication,);
}

impl IHostApplicationTrait for Application {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        let name = unsafe { &mut *name };
        name.fill(0);
        for (slot, c) in name.iter_mut().zip("Wright check".encode_utf16()) {
            *slot = c as TChar;
        }
        kResultOk
    }

    unsafe fn createInstance(&self, _: *mut TUID, _: *mut TUID, _: *mut *mut c_void) -> tresult {
        kNotImplemented
    }
}

/// Takes notes of what the plugin tells the host.
#[derive(Default)]
struct Handler {
    edits: RefCell<Vec<(ParamID, ParamValue)>>,
    restarts: Cell<i32>,
}

impl Class for Handler {
    type Interfaces = (IComponentHandler,);
}

impl IComponentHandlerTrait for Handler {
    unsafe fn beginEdit(&self, _: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn performEdit(&self, id: ParamID, value: ParamValue) -> tresult {
        self.edits.borrow_mut().push((id, value));
        kResultOk
    }

    unsafe fn endEdit(&self, _: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn restartComponent(&self, flags: int32) -> tresult {
        self.restarts.set(self.restarts.get() | flags);
        kResultOk
    }
}

/// A piece of memory that the plugin sees as a file.
#[derive(Default)]
struct Memory {
    bytes: RefCell<Vec<u8>>,
    position: Cell<usize>,
}

impl Class for Memory {
    type Interfaces = (IBStream,);
}

impl IBStreamTrait for Memory {
    unsafe fn read(&self, buffer: *mut c_void, count: int32, done: *mut int32) -> tresult {
        let bytes = self.bytes.borrow();
        let start = self.position.get().min(bytes.len());
        let count = (count.max(0) as usize).min(bytes.len() - start);
        unsafe {
            std::ptr::copy_nonoverlapping(bytes[start..].as_ptr(), buffer.cast(), count);
            if !done.is_null() {
                *done = count as int32;
            }
        }
        self.position.set(start + count);
        kResultOk
    }

    unsafe fn write(&self, buffer: *mut c_void, count: int32, done: *mut int32) -> tresult {
        let new = unsafe { std::slice::from_raw_parts(buffer.cast::<u8>(), count as usize) };
        let mut bytes = self.bytes.borrow_mut();
        let start = self.position.get();
        let len = bytes.len().max(start + new.len());
        bytes.resize(len, 0);
        bytes[start..start + new.len()].copy_from_slice(new);
        self.position.set(start + new.len());
        if !done.is_null() {
            unsafe { *done = count };
        }
        kResultOk
    }

    unsafe fn seek(&self, offset: int64, mode: int32, result: *mut int64) -> tresult {
        let base = match mode {
            0 => 0,
            1 => self.position.get() as i64,
            _ => self.bytes.borrow().len() as i64,
        };
        self.position.set((base + offset).max(0) as usize);
        if !result.is_null() {
            unsafe { *result = self.position.get() as i64 };
        }
        kResultOk
    }

    unsafe fn tell(&self, position: *mut int64) -> tresult {
        unsafe { *position = self.position.get() as i64 };
        kResultOk
    }
}

/// Parameter values that go along with one block.
struct Changes(Vec<ComPtr<IParamValueQueue>>);

struct Queue(ParamID, ParamValue);

impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> int32 {
        self.0.len() as int32
    }

    unsafe fn getParameterData(&self, index: int32) -> *mut IParamValueQueue {
        self.0.get(index as usize).map_or(null_mut(), ComPtr::as_ptr)
    }

    unsafe fn addParameterData(&self, _: *const ParamID, _: *mut int32) -> *mut IParamValueQueue {
        null_mut()
    }
}

impl Class for Queue {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Queue {
    unsafe fn getParameterId(&self) -> ParamID {
        self.0
    }

    unsafe fn getPointCount(&self) -> int32 {
        1
    }

    unsafe fn getPoint(&self, _: int32, offset: *mut int32, value: *mut ParamValue) -> tresult {
        unsafe {
            *offset = 0;
            *value = self.1;
        }
        kResultOk
    }

    unsafe fn addPoint(&self, _: int32, _: ParamValue, _: *mut int32) -> tresult {
        kResultFalse
    }
}

/// A note: where it starts, its key, and how hard. Zero lets it go.
#[derive(Clone, Copy)]
struct Note(usize, i16, f32);

struct Notes(Vec<Note>);

impl Class for Notes {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for Notes {
    unsafe fn getEventCount(&self) -> int32 {
        self.0.len() as int32
    }

    unsafe fn getEvent(&self, index: int32, to: *mut Event) -> tresult {
        let Some(Note(at, pitch, velocity)) = self.0.get(index as usize).copied() else {
            return kInvalidArgument;
        };
        let mut e: Event = unsafe { std::mem::zeroed() };
        e.sampleOffset = at as int32;
        if velocity > 0.0 {
            e.r#type = Event_::EventTypes_::kNoteOnEvent as uint16;
            e.__field0.noteOn = NoteOnEvent { channel: 0, pitch, tuning: 0.0, velocity, length: 0, noteId: -1 };
        } else {
            e.r#type = Event_::EventTypes_::kNoteOffEvent as uint16;
            e.__field0.noteOff = NoteOffEvent { channel: 0, pitch, velocity: 0.5, noteId: -1, tuning: 0.0 };
        }
        unsafe { *to = e };
        kResultOk
    }

    unsafe fn addEvent(&self, _: *mut Event) -> tresult {
        kResultFalse
    }
}

struct Param {
    id: ParamID,
    title: String,
    flags: i32,
}

/// One loaded plugin, switched on.
struct Instance {
    component: ComPtr<IComponent>,
    processor: ComPtr<IAudioProcessor>,
    controller: ComPtr<IEditController>,
    handler: ComWrapper<Handler>,
    params: Vec<Param>,
    active: Cell<bool>,
    offline: Cell<bool>,
    /// Makes sound out of notes.
    instrument: bool,
    /// Sample rate and place in the song, when the transport runs.
    playing: Cell<Option<(f64, usize)>>,
}

impl Instance {
    fn new(factory: &ComPtr<IPluginFactory>, class: &TUID) -> Result<Self> {
        let host = ComWrapper::new(Application).to_com_ptr::<FUnknown>().ok_or("no host")?;
        let mut object = null_mut();
        let component = unsafe {
            let iid = IComponent_iid;
            ok("createInstance", factory.createInstance(class.as_ptr(), iid.as_ptr(), &mut object))?;
            ComPtr::from_raw(object.cast::<IComponent>()).ok_or("no component")?
        };
        ok("initialize", unsafe { component.initialize(host.as_ptr()) })?;
        let processor = component.cast::<IAudioProcessor>().ok_or("no processor")?;
        let controller = component.cast::<IEditController>().ok_or("no controller")?;
        let handler = ComWrapper::new(Handler::default());
        let as_handler = handler.to_com_ptr::<IComponentHandler>().ok_or("no handler")?;
        ok("setComponentHandler", unsafe { controller.setComponentHandler(as_handler.as_ptr()) })?;
        let mut params = Vec::new();
        for index in 0..unsafe { controller.getParameterCount() } {
            let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
            ok("getParameterInfo", unsafe { controller.getParameterInfo(index, &mut info) })?;
            params.push(Param { id: info.id, title: wide_text(&{ info.title }), flags: info.flags });
        }
        let instrument = unsafe { component.getBusCount(MediaTypes_::kAudio as i32, BusDirections_::kInput as i32) } == 0;
        Ok(Self {
            component,
            processor,
            controller,
            handler,
            params,
            active: Cell::new(false),
            offline: Cell::new(false),
            instrument,
            playing: Cell::new(None),
        })
    }

    fn param(&self, title: &str) -> Result<ParamID> {
        self.params.iter().find(|p| p.title == title).map(|p| p.id).ok_or_else(|| format!("there is no parameter {title:?}").into())
    }

    fn buses(&self, direction: BusDirections) -> usize {
        unsafe { self.component.getBusCount(MediaTypes_::kAudio as i32, direction as i32) as usize }
    }

    fn start(&self, rate: f64, block: usize, offline: bool) -> Result<()> {
        self.stop()?;
        let mode = if offline { ProcessModes_::kOffline } else { ProcessModes_::kRealtime };
        let mut setup = ProcessSetup {
            processMode: mode as i32,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            maxSamplesPerBlock: block as i32,
            sampleRate: rate,
        };
        let inputs = self.buses(BusDirections_::kInput);
        let mut into = vec![SpeakerArr::kStereo; inputs];
        let mut out = SpeakerArr::kStereo;
        unsafe {
            ok("setBusArrangements", self.processor.setBusArrangements(into.as_mut_ptr(), inputs as i32, &mut out, 1))?;
            // Twice, because the framework uses the mode of the call before.
            for _ in 0..2 {
                ok("setupProcessing", self.processor.setupProcessing(&mut setup))?;
            }
            let audio = MediaTypes_::kAudio as i32;
            for k in 0..inputs {
                ok("activateBus", self.component.activateBus(audio, BusDirections_::kInput as i32, k as i32, 1))?;
            }
            ok("activateBus", self.component.activateBus(audio, BusDirections_::kOutput as i32, 0, 1))?;
            ok("setActive", self.component.setActive(1))?;
            // Many plugins and hosts do not care about the answer of this one.
            self.processor.setProcessing(1);
        }
        self.offline.set(offline);
        self.active.set(true);
        Ok(())
    }

    fn stop(&self) -> Result<()> {
        if self.active.replace(false) {
            unsafe {
                self.processor.setProcessing(0);
                ok("setActive(0)", self.component.setActive(0))?;
            }
        }
        Ok(())
    }

    /// Plays in blocks of changing size. Both channels of all inputs get the same signal. The
    /// parameters change with the first block; notes are given with the sample they start at.
    fn play(&self, input: &[f32], notes: &[Note], block: usize, changes: &[(ParamID, ParamValue)]) -> Result<[Vec<f32>; 2]> {
        let mut out = [Vec::new(), Vec::new()];
        let buses = self.buses(BusDirections_::kInput);
        let mode = if self.offline.get() { ProcessModes_::kOffline } else { ProcessModes_::kRealtime };
        let context = self.playing.get().map(|(rate, at)| {
            // SAFETY: the struct consists of numbers only.
            let mut c: ProcessContext = unsafe { std::mem::zeroed() };
            use ProcessContext_::StatesAndFlags_ as F;
            c.state = (F::kPlaying | F::kTempoValid | F::kTimeSigValid | F::kProjectTimeMusicValid | F::kBarPositionValid) as u32;
            c.sampleRate = rate;
            c.projectTimeSamples = at as i64;
            c.tempo = 120.0;
            c.projectTimeMusic = at as f64 / rate * 2.0;
            c.barPositionMusic = (c.projectTimeMusic / 4.0).floor() * 4.0;
            c.timeSigNumerator = 4;
            c.timeSigDenominator = 4;
            c
        });
        let mut rest = input;
        let mut seed = 1u32;
        while !rest.is_empty() {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let n = (1 + (seed >> 8) as usize % block).min(rest.len());
            let (now, later) = rest.split_at(n);
            rest = later;
            let mut in_data = vec![now.to_vec(); 2];
            let mut out_data = [vec![0f32; n], vec![0f32; n]];
            let mut in_ptrs: Vec<*mut f32> = in_data.iter_mut().map(|c| c.as_mut_ptr()).collect();
            let mut out_ptrs: Vec<*mut f32> = out_data.iter_mut().map(|c| c.as_mut_ptr()).collect();
            let bus = |ptrs: &mut Vec<*mut f32>| AudioBusBuffers {
                numChannels: ptrs.len() as i32,
                silenceFlags: 0,
                __field0: AudioBusBuffers__type0 { channelBuffers32: ptrs.as_mut_ptr() },
            };
            let mut inputs: Vec<AudioBusBuffers> = (0..buses).map(|_| bus(&mut in_ptrs)).collect();
            let mut outputs = bus(&mut out_ptrs);
            let start = out[0].len();
            let first = if start == 0 { changes } else { &[] };
            let queues = first.iter().filter_map(|(id, value)| ComWrapper::new(Queue(*id, *value)).to_com_ptr()).collect();
            let queues = ComWrapper::new(Changes(queues)).to_com_ptr::<IParameterChanges>().ok_or("no changes")?;
            let events = notes.iter().filter(|e| (start..start + n).contains(&e.0)).map(|e| Note(e.0 - start, e.1, e.2)).collect();
            let events = ComWrapper::new(Notes(events)).to_com_ptr::<IEventList>().ok_or("no notes")?;
            let mut data = ProcessData {
                processMode: mode as i32,
                symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
                numSamples: n as i32,
                numInputs: buses as i32,
                numOutputs: 1,
                inputs: inputs.as_mut_ptr(),
                outputs: &mut outputs,
                inputParameterChanges: queues.as_ptr(),
                outputParameterChanges: null_mut(),
                inputEvents: events.as_ptr(),
                outputEvents: null_mut(),
                processContext: context.as_ref().map_or(null_mut(), |c| std::ptr::from_ref(c).cast_mut()),
            };
            ok("process", unsafe { self.processor.process(&mut data) })?;
            for (all, new) in out.iter_mut().zip(&out_data) {
                all.extend_from_slice(new);
            }
        }
        ensure("the output contains numbers that are none", out.iter().flatten().all(|x| x.is_finite() && x.abs() < 100.0))?;
        Ok(out)
    }

    fn state(&self) -> Result<Vec<u8>> {
        let memory = ComWrapper::new(Memory::default());
        let stream = memory.to_com_ptr::<IBStream>().ok_or("no stream")?;
        ok("getState", unsafe { self.component.getState(stream.as_ptr()) })?;
        Ok(memory.bytes.take())
    }

    fn restore(&self, bytes: &[u8]) -> tresult {
        let stream = || ComWrapper::new(Memory { bytes: RefCell::new(bytes.to_vec()), position: Cell::new(0) }).to_com_ptr::<IBStream>();
        let (Some(a), Some(b)) = (stream(), stream()) else {
            return kInternalError;
        };
        unsafe {
            let result = self.component.setState(a.as_ptr());
            self.controller.setComponentState(b.as_ptr());
            result
        }
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        let _ = self.stop();
        unsafe {
            self.controller.setComponentHandler(null_mut());
            self.component.terminate();
        }
    }
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// Loads the plugin file and runs all checks that need no window. Returns `false` if something
/// is wrong. `part` of `parts` does its share of the plugins, so that several processes can work
/// at the same time.
pub fn check(file: &Path, part: usize, parts: usize) -> Result<bool> {
    load(file, |factory| {
        let mut good = true;
        for (class, name, kind) in classes(factory)?.into_iter().skip(part).step_by(parts) {
            match run(factory, &class) {
                Ok(text) => println!("{name:<18} {kind:<18} {text}"),
                Err(e) => {
                    good = false;
                    println!("{name:<18} FAILED: {e}");
                }
            }
        }
        Ok(good)
    })
}

/// Runs one plugin on a thread with a small stack, as some music programs do. Too large a
/// plugin ends the whole process here, which is why each has its own.
pub fn check_small(file: &Path, part: usize, stack: usize) -> Result<bool> {
    let file = file.to_owned();
    let work = move || -> std::result::Result<bool, String> { check(&file, part, usize::MAX).map_err(|e| e.to_string()) };
    let thread = std::thread::Builder::new().stack_size(stack).spawn(work)?;
    match thread.join() {
        Ok(result) => Ok(result?),
        Err(_) => Err("the thread ended".into()),
    }
}

/// Plays one plugin while ten random parameters jump every 32 samples, saves and restores in
/// between, as test programs do. Tells the seed, so that a crash can be repeated.
pub fn check_random(file: &Path, part: usize, seed: u64, rounds: usize) -> Result<bool> {
    load(file, |factory| {
        let (class, name, _) = classes(factory)?.into_iter().nth(part).ok_or("there is no such plugin")?;
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let plugin = Instance::new(factory, &class)?;
        let usable = ParameterInfo_::ParameterFlags_::kCanAutomate as i32;
        let ids: Vec<ParamID> = plugin.params.iter().filter(|p| p.flags & usable != 0).map(|p| p.id).collect();
        for round in 0..rounds {
            let rate = [44_100.0, 48_000.0, 96_000.0][round % 3];
            plugin.start(rate, [64, 128, 256, 512, 1024][round % 5], false)?;
            let mut at = 0;
            for step in 0..200 {
                let mut changes: Vec<(ParamID, ParamValue)> = Vec::new();
                for _ in 0..10 {
                    let id = ids[(next() * ids.len() as f64) as usize];
                    changes.retain(|c| c.0 != id);
                    // The ends of a range are where most faults are.
                    let value = match next() {
                        x if x < 0.2 => 0.0,
                        x if x < 0.4 => 1.0,
                        _ => next(),
                    };
                    changes.push((id, value));
                }
                let pitch = (next() * 127.99) as i16;
                let notes: &[Note] = if step % 8 == 0 { &[Note(0, pitch, 0.8)] } else { &[] };
                let input: Vec<f32> = (0..32).map(|_| (next() * 2.0 - 1.0) as f32 * 0.5).collect();
                plugin.playing.set(Some((rate, at)));
                plugin.play(&input, notes, 32, &changes).map_err(|e| format!("{name}, seed {seed}, round {round}, step {step}: {e}"))?;
                at += 32;
            }
            let saved = plugin.state()?;
            ok("setState", plugin.restore(&saved))?;
            plugin.stop()?;
        }
        println!("{name:<18} seed {seed} good");
        Ok(true)
    })
}

/// Plays one plugin for a moment, closes it, unloads the file and waits. Whatever the plugin
/// has left running then runs in memory that is gone, and ends this process.
pub fn check_unload(file: &Path, part: usize) -> Result<bool> {
    for round in 0..3 {
        load(file, |factory| {
            let (class, ..) = classes(factory)?.into_iter().nth(part).ok_or("there is no such plugin")?;
            let plugin = Instance::new(factory, &class)?;
            plugin.start(48_000.0, 512, false)?;
            plugin.play(&[0.1; 4800], &[Note(0, 60, 0.8)], 512, &[])?;
            // Every choice moves just before the end, so that long calculations are under way.
            let usable = ParameterInfo_::ParameterFlags_::kCanAutomate as i32;
            let ids: Vec<ParamID> = plugin.params.iter().filter(|p| p.flags & usable != 0).map(|p| p.id).collect();
            for turn in 0..3 {
                let value = |k: usize| ((k * 37 + turn * 53 + round * 29) % 101) as f64 / 100.0;
                let all: Vec<_> = ids.iter().enumerate().map(|(k, id)| (*id, value(k))).collect();
                plugin.play(&[0.1; 1024], &[], 512, &all)?;
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
            plugin.stop()
        })?;
        std::thread::sleep(std::time::Duration::from_millis(400));
        #[cfg(windows)]
        if libloading::os::windows::Library::open_already_loaded(file).is_ok() {
            println!("the file is still loaded");
        }
    }
    Ok(true)
}

/// How many plugins the file has.
/// Lists what saved projects depend on, one control a line: compare the lists of two versions.
pub fn list(file: &Path) -> Result<bool> {
    load(file, |factory| {
        for (class, name, _) in classes(factory)? {
            let plugin = Instance::new(factory, &class)?;
            for (i, p) in plugin.params.iter().enumerate() {
                let last = unsafe { plugin.controller.normalizedParamToPlain(p.id, 1.0) };
                println!("{name}\t{class:?}\t{i}\t{}\t{}\t{last}", p.id, p.title);
            }
        }
        Ok(true)
    })
}

pub fn count(file: &Path) -> Result<usize> {
    load(file, |factory| Ok(classes(factory)?.len()))
}

/// Opens the windows of the plugins and puts pictures of them into a folder.
#[cfg(windows)]
pub fn check_window(file: &Path, folder: &Path, only: Option<&str>) -> Result<bool> {
    std::fs::create_dir_all(folder)?;
    load(file, |factory| {
        let mut good = true;
        for (class, name, _) in classes(factory)? {
            if only.is_some_and(|o| !name.eq_ignore_ascii_case(o)) {
                continue;
            }
            let plugin = Instance::new(factory, &class)?;
            match window::check(&plugin, &folder.join(format!("{}.png", name.to_lowercase()))) {
                Ok(text) => println!("{name:<18} {text}"),
                Err(e) => {
                    good = false;
                    println!("{name:<18} FAILED: {e}");
                }
            }
        }
        Ok(good)
    })
}

#[cfg(not(windows))]
pub fn check_window(_: &Path, _: &Path, _: Option<&str>) -> Result<bool> {
    Err("the window can only be checked on Windows".into())
}

/// Id, name and kind of all plugins in the file.
fn classes(factory: &ComPtr<IPluginFactory>) -> Result<Vec<(TUID, String, String)>> {
    let more = factory.cast::<IPluginFactory2>().ok_or("the factory is too old")?;
    let mut all: Vec<(TUID, String, String)> = Vec::new();
    for k in 0..unsafe { factory.countClasses() } {
        let mut class: PClassInfo2 = unsafe { std::mem::zeroed() };
        ok("getClassInfo2", unsafe { more.getClassInfo2(k, &mut class) })?;
        let (id, name) = (class.cid, text(&class.name));
        ensure(format!("{name} has the id of another plugin"), all.iter().all(|c| c.0 != id && c.1 != name))?;
        all.push((id, name, text(&class.subCategories)));
    }
    ensure("there are no plugins", !all.is_empty())?;
    Ok(all)
}

fn load<T>(file: &Path, run: impl FnOnce(&ComPtr<IPluginFactory>) -> Result<T>) -> Result<T> {
    // The plugins must not read or change the files of a player on this computer.
    let home = tempfile::tempdir()?;
    // SAFETY: no other thread is running yet.
    unsafe { std::env::set_var("WRIGHT_HOME", home.path()) };
    type Entry = unsafe extern "system" fn() -> bool;
    type GetFactory = unsafe extern "system" fn() -> *mut IPluginFactory;
    // SAFETY: this is the file that was built from this repository.
    let library = unsafe { libloading::Library::new(file)? };
    unsafe {
        if let Ok(init) = library.get::<Entry>(b"InitDll") {
            ensure("InitDll failed", init())?;
        }
    }
    let result = unsafe {
        let factory = library.get::<GetFactory>(b"GetPluginFactory")?();
        ComPtr::from_raw(factory).ok_or("there is no factory".into()).and_then(|factory| run(&factory))
    };
    unsafe {
        if let Ok(exit) = library.get::<Entry>(b"ExitDll") {
            exit();
        }
    }
    // Unloaded at once, as music programs do. A plugin that leaves a thread behind crashes here.
    drop(library);
    result
}

/// A chord for instruments, and something with bass, tone and noise for effects.
fn material(rate: f64, seconds: f64) -> (Vec<f32>, Vec<Note>) {
    let mut seed = 7u32;
    let signal = (0..(rate * seconds) as usize)
        .map(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let t = i as f64 / rate;
            let beat = (-(t * 4.0).fract() * 6.0).exp();
            let turn = |f: f64| (std::f64::consts::TAU * f * t).sin();
            (0.22 * turn(110.0) + 0.16 * turn(220.0) + 0.12 * turn(441.0) + 0.06 * turn(2210.0)) as f32
                + 0.2 * beat as f32 * (seed as f32 / u32::MAX as f32 - 0.5)
        })
        .collect();
    let at = |s: f64| (rate * seconds * s) as usize;
    let notes = [48, 55, 60, 64].iter().flat_map(|k| [Note(at(0.01), *k, 0.8), Note(at(0.7), *k, 0.0)]).collect();
    (signal, notes)
}

fn run(factory: &ComPtr<IPluginFactory>, class: &TUID) -> Result<String> {
    let plugin = Instance::new(factory, class)?;
    let hidden = ParameterInfo_::ParameterFlags_::kIsHidden as i32;
    let visible = plugin.params.iter().filter(|p| p.flags & hidden == 0).count();
    let bypass = plugin.param("Bypass")?;
    let flag = ParameterInfo_::ParameterFlags_::kIsBypass as i32;
    ensure("the bypass switch is not marked as one", plugin.params.iter().any(|p| p.id == bypass && p.flags & flag != 0))?;
    for (k, p) in plugin.params.iter().enumerate() {
        ensure(
            format!("two parameters are called {:?}", p.title),
            p.flags & hidden != 0 || plugin.params[..k].iter().all(|q| q.title != p.title),
        )?;
    }

    let mut latency = 0;
    let mut levels = String::new();
    for (rate, block) in [(44_100.0, 64), (48_000.0, 512), (96_000.0, 1024)] {
        let (signal, notes) = material(rate, 1.0);
        plugin.start(rate, block, false)?;
        latency = unsafe { plugin.processor.getLatencySamples() };
        // Slow work is done beside the sound, so it gets a moment before the notes.
        plugin.play(&signal[..2048], &[], block, &[(bypass, 0.0)])?;
        std::thread::sleep(std::time::Duration::from_millis(120));
        let level = rms(&plugin.play(&signal, &notes, block, &[])?[0]);
        levels += &format!(" {level:.3}");
        ensure(format!("no sound at {rate} Hz"), level > 0.002)?;
        if !plugin.instrument {
            // A click through the bypassed effect shows whether the reported latency is true.
            plugin.play(&vec![0.0; rate as usize / 2], &[], block, &[(bypass, 1.0)])?;
            let mut click = vec![0.0; 256 + latency as usize * 2];
            click[100] = 0.5;
            let out = plugin.play(&click, &[], block, &[])?;
            let peak = (0..out[0].len()).max_by(|a, b| out[0][*a].abs().total_cmp(&out[0][*b].abs())).unwrap_or(0);
            ensure(format!("latency is {} samples, not {latency}", peak as i64 - 100), peak == 100 + latency as usize)?;
        }
    }

    // A second one with the saved state must sound like the first.
    let rate = 48_000.0;
    let (signal, notes) = material(rate, 0.6);
    plugin.start(rate, 256, true)?;
    let changed: Vec<(ParamID, ParamValue)> =
        plugin.params.iter().filter(|p| p.flags & hidden == 0 && p.id != bypass).step_by(5).map(|p| (p.id, 0.37)).collect();
    plugin.play(&signal, &notes, 256, &changed)?;
    let saved = plugin.state()?;
    let twin = Instance::new(factory, class)?;
    ok("setState", twin.restore(&saved))?;
    for p in &plugin.params {
        let (a, b) = unsafe { (plugin.controller.getParamNormalized(p.id), twin.controller.getParamNormalized(p.id)) };
        ensure(format!("{:?} was {a} and came back as {b}", p.title), (a - b).abs() < 2e-3)?;
    }
    let again = |i: &Instance| -> Result<[Vec<f32>; 2]> {
        i.start(rate, 256, true)?;
        i.play(&signal, &notes, 256, &[(bypass, 0.0)])
    };
    let (a, b) = (again(&plugin)?, again(&twin)?);
    let difference: Vec<f32> = a[0].iter().zip(&b[0]).map(|(a, b)| a - b).collect();
    ensure(
        format!("a restored project sounds different, {:.4} of {:.4}", rms(&difference), rms(&a[0])),
        rms(&difference) <= rms(&a[0]) * 0.02,
    )?;

    // Damaged project files must not hurt anybody.
    for broken in [&b""[..], b"x", &saved[..saved.len() / 2], &[0xff; 300]] {
        twin.restore(broken);
    }
    again(&twin)?;

    // Every parameter from one end to the other while playing.
    let short = 1200;
    let hold = [Note(0, 48, 0.8), Note(3, 60, 0.7), Note(short - 9, 48, 0.0), Note(short - 5, 60, 0.0)];
    for p in plugin.params.iter().filter(|p| p.id != bypass && p.flags & hidden == 0) {
        let default = unsafe { twin.controller.getParamNormalized(p.id) };
        for value in [0.0, 1.0, default] {
            twin.play(&signal[..short], &hold, 256, &[(p.id, value)]).map_err(|e| format!("{e} with {:?} at {value}", p.title))?;
        }
    }
    ensure("the plugin edits parameters by itself", plugin.handler.edits.borrow().is_empty())?;
    for _ in 0..3 {
        Instance::new(factory, class)?;
    }
    let view = unsafe { ComPtr::from_raw(plugin.controller.createView(ViewType::kEditor)) };
    ensure("there is no window", view.is_some())?;
    Ok(format!("{visible} parameters, latency {latency}, levels{levels}"))
}

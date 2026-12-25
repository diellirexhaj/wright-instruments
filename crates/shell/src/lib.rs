//! The same thin shell makes a VST3 and CLAP plugin out of every [`Spec`].

use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::{LogicalSize, NativeSize};
use nice_plug::editor::{Editor, HostMethods, ParentWindowHandle, ResizeHint, SizeConstraints, SpawnedEditor};
use nice_plug::midi::{Channel, Key, VoiceID};
use nice_plug::prelude::*;
use nice_plug_egui::{
    EguiEditorHandle, EguiEditorState, EguiNiceSettings, Frame, NiceEguiApp, RepaintNotifier, baseview, create_egui_editor,
};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::error::Error;
use std::marker::PhantomData;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;
use wright_core::common::C;
use wright_core::shared::{read_array, write_array};
use wright_core::ui::{Link, Window, fonts};
use wright_core::{Def, Event, Family, Kind, Preset, Runner, Shared, Spec, preset};

/// A plugin type. `Shell<X>` is what gets exported.
pub trait Unit: Send + Sync + 'static {
    const SPEC: &'static Spec;
    const CLAP_ID: &'static str;
}

enum One {
    Num(FloatParam),
    Pick(IntParam),
    Switch(BoolParam),
}

pub struct ShellParams {
    list: Vec<One>,
    defs: Arc<Vec<Def>>,
    pub shared: Arc<Shared>,
}

impl ShellParams {
    /// `first` is the sound that a new plugin starts with.
    fn new(defs: Arc<Vec<Def>>, shared: Arc<Shared>, first: Option<Preset>) -> Self {
        let n = defs.len();
        let mut start: Vec<f32> = defs.iter().map(Def::default).collect();
        if let Some(p) = first {
            for (i, v) in &p.values {
                start[*i] = *v;
            }
            shared.set_arrays(p.arrays);
            shared.set_name(&p.name);
        }
        let list = defs
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let name = title(&defs, i);
                let (show, read) = (defs.clone(), defs.clone());
                match d.kind {
                    Kind::Num { .. } => One::Num(
                        FloatParam::new(name, d.norm(start[i], n), FloatRange::Linear { min: 0.0, max: 1.0 })
                            .with_value_to_string(Arc::new(move |x| show[i].text(show[i].plain(x, show.len()), &show)))
                            .with_string_to_value(Arc::new(move |t| read[i].parse(t, read.len()).map(|v| read[i].norm(v, read.len())))),
                    ),
                    Kind::Switch(on) if d.id == "bypass" => One::Switch(BoolParam::new(name, on).make_bypass()),
                    Kind::Switch(_) => One::Switch(BoolParam::new(name, start[i] > 0.5)),
                    _ => {
                        let p = IntParam::new(name, start[i] as i32, IntRange::Linear { min: 0, max: d.steps(n) as i32 })
                            .with_value_to_string(Arc::new(move |x| show[i].text(x as f32, &show)))
                            .with_string_to_value(Arc::new(move |t| read[i].parse(t, read.len()).map(|v| v as i32)));
                        One::Pick(if matches!(d.kind, Kind::Target) { p.non_automatable() } else { p })
                    }
                }
            })
            .collect();
        Self { list, defs, shared }
    }

    fn norm(&self, i: usize) -> f32 {
        match &self.list[i] {
            One::Num(p) => p.unmodulated_normalized_value(),
            One::Pick(p) => p.unmodulated_normalized_value(),
            One::Switch(p) => p.unmodulated_normalized_value(),
        }
    }

    /// With the movement that a CLAP host adds.
    fn moved(&self, i: usize) -> f32 {
        match &self.list[i] {
            One::Num(p) => p.modulated_normalized_value(),
            One::Pick(p) => p.modulated_normalized_value(),
            One::Switch(p) => p.modulated_normalized_value(),
        }
    }

    fn ptr(&self, i: usize) -> ParamPtr {
        match &self.list[i] {
            One::Num(p) => p.as_ptr(),
            One::Pick(p) => p.as_ptr(),
            One::Switch(p) => p.as_ptr(),
        }
    }
}

// SAFETY: the parameters live in a vector that is never changed, in a struct that the plugin
// keeps in an `Arc` for its whole life.
unsafe impl Params for ShellParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.defs.iter().enumerate().map(|(i, d)| (d.id.to_owned(), self.ptr(i), d.page.to_owned())).collect()
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let tables: Map<String, Value> = self.shared.arrays().iter().map(|(k, v)| (k.clone(), write_array(v).into())).collect();
        BTreeMap::from([("tables".to_owned(), Value::Object(tables).to_string()), ("sound".to_owned(), self.shared.name())])
    }

    fn deserialize_fields(&self, fields: &BTreeMap<String, String>) {
        if let Some(Value::Object(tables)) = fields.get("tables").and_then(|t| serde_json::from_str(t).ok()) {
            self.shared.set_arrays(tables.iter().filter_map(|(k, v)| Some((k.clone(), read_array(v.as_str()?)))).collect());
        }
        if let Some(name) = fields.get("sound") {
            self.shared.set_name(name);
        }
        for o in &self.shared.over {
            o.set(f32::NAN);
        }
    }
}

pub struct Shell<U: Unit> {
    params: Arc<ShellParams>,
    runner: Option<Runner>,
    /// The sound has met a fault and stays off until the next start.
    failed: bool,
    events: Vec<(u32, Event)>,
    unit: PhantomData<U>,
}

impl<U: Unit> Default for Shell<U> {
    fn default() -> Self {
        let defs = Arc::new(U::SPEC.all_defs());
        let shared = Arc::new(Shared::new(defs.len()));
        Self {
            params: Arc::new(ShellParams::new(defs, shared, (U::SPEC.presets)().into_iter().next())),
            runner: None,
            failed: false,
            events: Vec::with_capacity(1024),
            unit: PhantomData,
        }
    }
}

const STEREO: AudioIOLayout =
    AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() };

const PLAYS: &[AudioIOLayout] = &[AudioIOLayout { main_input_channels: None, ..STEREO }];
const CHANGES: &[AudioIOLayout] = &[STEREO];
const LISTENS: &[AudioIOLayout] = &[AudioIOLayout {
    aux_input_ports: &[new_nonzero_u32(2)],
    names: PortNames { aux_inputs: &["Sidechain"], ..PortNames::const_default() },
    ..STEREO
}];

const fn layouts(family: Family, side: bool) -> &'static [AudioIOLayout] {
    match (family, side) {
        (Family::Instrument, _) => PLAYS,
        (Family::Effect, false) => CHANGES,
        (Family::Effect, true) => LISTENS,
    }
}

impl<U: Unit> Plugin for Shell<U> {
    const NAME: &'static str = U::SPEC.name;
    const VENDOR: &'static str = "Wright Instruments";
    const URL: &'static str = env!("CARGO_PKG_REPOSITORY");
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = layouts(U::SPEC.family, U::SPEC.side);
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = if U::SPEC.sends { MidiConfig::Basic } else { MidiConfig::None };
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type Editor = ShellEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _executor: AsyncExecutor<Self>) -> Option<ShellEditor> {
        Some(ShellEditor::new(U::SPEC, self.params.clone()))
    }

    fn activate(&mut self, _layout: &AudioIOLayout, config: &BufferConfig, context: &mut impl ActivateContext<Self>) -> bool {
        let offline = config.process_mode == ProcessMode::Offline;
        let mut runner = Runner::new(U::SPEC, config.sample_rate, self.params.shared.clone(), offline);
        for i in 0..self.params.defs.len() {
            runner.set(i, self.params.norm(i));
        }
        runner.prepare();
        runner.new_latency();
        context.set_latency_samples(runner.latency() as u32);
        self.runner = Some(runner);
        self.failed = false;
        true
    }

    fn deactivate(&mut self) {
        self.runner = None;
    }

    fn process(&mut self, buffer: &mut Buffer, aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let started = Instant::now();
        if self.failed {
            return ProcessStatus::Normal;
        }
        let Some(runner) = &mut self.runner else {
            return ProcessStatus::Error("not activated");
        };
        for i in 0..self.params.defs.len() {
            runner.set(i, self.params.moved(i));
        }
        let t = context.transport();
        if let Some(tempo) = t.tempo {
            runner.ctx.tempo = tempo.clamp(20.0, 400.0) as f32;
        }
        runner.ctx.playing = t.playing;
        if t.playing
            && let Some(beat) = t.pos_beats
        {
            runner.ctx.beat = beat;
        }
        while let Some(e) = context.next_event() {
            if let NoteEvent::MidiCC { cc, value, .. } = e
                && runner.controller(cc, value)
            {
                continue;
            }
            if let Some(e) = translate(&e)
                && self.events.len() < self.events.capacity()
            {
                self.events.push(e);
            }
        }
        let samples = buffer.samples();
        let [left, right] = buffer.as_slice() else {
            return ProcessStatus::Error("two output channels are needed");
        };
        let side = aux
            .inputs
            .first()
            .filter(|b| b.channels() == 2 && b.samples() == samples)
            .map(|b| b.as_slice_immutable())
            .map(|b| (&*b[0], &*b[1]));
        // A fault in one plugin must not end the program that holds the user's song. It becomes
        // silent (an effect lets the sound pass) until the host starts it again.
        let play = std::panic::AssertUnwindSafe(|| runner.process(left, right, side, &mut self.events));
        if std::panic::catch_unwind(play).is_err() {
            left.fill(0.0);
            right.fill(0.0);
            self.events.clear();
            self.failed = true;
            return ProcessStatus::Normal;
        }
        if let Some(late) = runner.new_latency() {
            context.set_latency_samples(late as u32);
        }
        for (timing, e) in &runner.ctx.out {
            let voice_id = VoiceID::Wildcard;
            // A full queue is no reason to stop the sound.
            let _ = match *e {
                Event::On { key, ch, vel } => context.try_send_event(NoteEvent::NoteOn {
                    timing: *timing,
                    voice_id,
                    channel: Channel::Number(ch),
                    key: Key::Number(key),
                    velocity: vel,
                }),
                Event::Off { key, ch, vel } => context.try_send_event(NoteEvent::NoteOff {
                    timing: *timing,
                    voice_id,
                    channel: Channel::Number(ch),
                    key: Key::Number(key),
                    velocity: vel,
                }),
                _ => Ok(()),
            };
        }
        let real = samples as f32 / runner.ctx.rate;
        let load = &self.params.shared.load;
        load.set(load.get() * 0.95 + 0.05 * started.elapsed().as_secs_f32() / real.max(1e-6));
        // Rooms, strings and echoes may ring for as long as the player has set them.
        ProcessStatus::KeepAlive
    }
}

/// What the host calls a parameter. In the window its place tells two of the same name apart, in a
/// list of the host only the title can, so there it gets the words of its id as well.
fn title(defs: &[Def], i: usize) -> String {
    let plain = |d: &Def| if d.page.is_empty() || d.page == "Main" { d.name.to_owned() } else { format!("{}: {}", d.page, d.name) };
    let name = plain(&defs[i]);
    let twin = defs.iter().enumerate().any(|(k, d)| k != i && plain(d) == name);
    if twin { format!("{name} ({})", defs[i].id.replace('_', " ")) } else { name }
}

fn translate(e: &NoteEvent<()>) -> Option<(u32, Event)> {
    Some(match *e {
        NoteEvent::NoteOn { timing, channel, key, velocity, .. } => {
            let (key, ch) = (key.number()?, channel.number().unwrap_or(0));
            (timing, if velocity > 0.0 { Event::On { key, ch, vel: velocity } } else { Event::Off { key, ch, vel: 0.5 } })
        }
        NoteEvent::NoteOff { timing, channel, key, velocity, .. } => {
            (timing, Event::Off { key: key.number()?, ch: channel.number().unwrap_or(0), vel: velocity })
        }
        NoteEvent::Choke { timing, .. } => (timing, Event::Panic),
        NoteEvent::PolyPressure { timing, channel, key, pressure, .. } => {
            (timing, Event::KeyPressure { key: key.number()?, ch: channel.number().unwrap_or(0), value: pressure })
        }
        NoteEvent::MidiChannelPressure { timing, channel, pressure } => (timing, Event::Pressure { ch: channel, value: pressure }),
        // Multiplied by the range in the runner.
        NoteEvent::MidiPitchBend { timing, channel, value } => (timing, Event::Bend { ch: channel, semis: value * 2.0 - 1.0 }),
        NoteEvent::MidiCC { timing, channel, cc, value } => (timing, Event::Cc { ch: channel, cc, value }),
        NoteEvent::MidiProgramChange { timing, channel, program } => (timing, Event::Program { ch: channel, number: program }),
        _ => return None,
    })
}

const fn features(family: Family) -> &'static [ClapFeature] {
    match family {
        Family::Instrument => &[ClapFeature::Instrument, ClapFeature::Stereo],
        Family::Effect => &[ClapFeature::AudioEffect, ClapFeature::Stereo],
    }
}

const fn categories(family: Family) -> &'static [Vst3SubCategory] {
    match family {
        Family::Instrument => &[Vst3SubCategory::Instrument],
        Family::Effect => &[Vst3SubCategory::Fx],
    }
}

impl<U: Unit> ClapPlugin for Shell<U> {
    const CLAP_ID: &'static str = U::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(U::SPEC.tagline);
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = features(U::SPEC.family);
}

impl<U: Unit> Vst3Plugin for Shell<U> {
    const VST3_CLASS_ID: [u8; 16] = U::SPEC.class();
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = categories(U::SPEC.family);
}

// ---- the window ----

const SMALLEST: f32 = 0.6;
const LARGEST: f32 = 3.0;

#[derive(Clone, Copy)]
struct Scale {
    /// 1 is the natural size.
    window: f32,
    /// Pixels of the screen for one unit.
    screen: f64,
}

pub struct ShellEditor {
    spec: &'static Spec,
    params: Arc<ShellParams>,
    notifier: RepaintNotifier,
    scale: Arc<Mutex<Scale>>,
}

impl ShellEditor {
    fn new(spec: &'static Spec, params: Arc<ShellParams>) -> Self {
        let window = preset::settings().get("zoom").and_then(|z| z.parse().ok()).unwrap_or(1.0f32).clamp(SMALLEST, LARGEST);
        Self { spec, params, notifier: RepaintNotifier::new(), scale: Arc::new(Mutex::new(Scale { window, screen: 1.0 })) }
    }

    fn stage(&self, scale: f32) -> LogicalSize<f32> {
        let s = Window::size(self.spec) * scale;
        LogicalSize::new(s.x, s.y)
    }

    fn now(&self) -> Scale {
        *self.scale.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Editor for ShellEditor {
    type Handle = EguiEditorHandle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn Error>> {
        let scale = self.now().window;
        let face = Face {
            window: Window::new(self.spec, self.params.shared.clone(), self.params.defs.clone()),
            spec: self.spec,
            scale: self.scale.clone(),
            zoom_seen: scale,
            link: HostLink { params: self.params.clone(), context: None, wanted: None },
        };
        let settings = EguiNiceSettings::new().with_tile(self.spec.name).with_resize_hint(self.resize_hint());
        let state = EguiEditorState::from_size(self.stage(1.0), scale);
        create_egui_editor(state, self.notifier.clone(), settings, face).ok_or("there is no window")?.spawn(
            parent,
            wait_for_parent,
            fallback_scale_factor,
            gui_context,
            host,
        )
    }

    fn size(&self) -> NativeSize<u32> {
        let s = self.now();
        NativeSize::from_size(self.stage(s.window).into(), s.screen)
    }

    fn resize_hint(&self) -> ResizeHint {
        let s = Window::size(self.spec);
        ResizeHint {
            preserve_aspect_ratio: true,
            aspect_ratio_width: s.x as u32,
            aspect_ratio_height: s.y as u32,
            size_constraints: SizeConstraints::Logical { min_size: Some(self.stage(SMALLEST)), max_size: Some(self.stage(LARGEST)) },
            ..ResizeHint::RESIZABLE
        }
    }
}

struct HostLink {
    params: Arc<ShellParams>,
    context: Option<GuiContext>,
    /// Size that the window should get, 1 is the natural one.
    wanted: Option<f32>,
}

impl Link for HostLink {
    fn norm(&self, i: usize) -> f32 {
        self.params.norm(i)
    }
    fn begin(&mut self, i: usize) {
        if let Some(c) = &self.context {
            // SAFETY: the pointer comes from the parameters that the plugin itself uses.
            unsafe { c.raw_begin_set_parameter(self.params.ptr(i)) };
        }
    }
    fn set(&mut self, i: usize, norm: f32) {
        if let Some(c) = &self.context {
            // SAFETY: as above.
            unsafe { c.raw_set_parameter_normalized(self.params.ptr(i), norm) };
        }
    }
    fn end(&mut self, i: usize) {
        if let Some(c) = &self.context {
            // SAFETY: as above.
            unsafe { c.raw_end_set_parameter(self.params.ptr(i)) };
        }
    }
    fn resize(&mut self, scale: f32) {
        self.wanted = Some(scale.clamp(SMALLEST, LARGEST));
        preset::set_setting("zoom", &format!("{scale}"));
    }
}

struct Face {
    window: Window,
    spec: &'static Spec,
    scale: Arc<Mutex<Scale>>,
    /// The zoom that the framework knows about.
    zoom_seen: f32,
    link: HostLink,
}

impl NiceEguiApp for Face {
    fn build(&mut self, ctx: egui::Context, gui: GuiContext, frame: &mut Frame) -> Result<(), baseview::HandlerError> {
        frame.set_clear_color(egui::Rgba::from(self.spec.theme.back));
        ctx.set_fonts(fonts());
        self.link.context = Some(gui);
        Ok(())
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        #[cfg(windows)]
        validate(frame);
        let size = frame.baseview_window().size();
        let pixels = egui::vec2(size.physical.width as f32, size.physical.height as f32);
        let screen = size.scale_factor as f32;
        self.window.show(ui, &mut self.link);

        // The zoom follows the size of the window, whoever has changed it.
        let ctx = ui.ctx().clone();
        let stage = Window::size(self.spec);
        let fit = (pixels.x / screen / stage.x).min(pixels.y / screen / stage.y).clamp(0.3, 6.0);
        if (fit - ctx.zoom_factor()).abs() > 0.002 && pixels.x > 1.0 {
            ctx.set_zoom_factor(fit);
        }
        let zoom = ctx.zoom_factor();
        let mut wanted = self.link.wanted.take().map(|s| stage * s);
        if zoom != self.zoom_seen {
            // Otherwise the framework would resize the window by the same factor again.
            self.zoom_seen = zoom;
            wanted = wanted.or(Some(pixels / screen));
            ctx.request_repaint();
        }
        if let Some(size) = wanted {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size / zoom));
        }
        *self.scale.lock().unwrap_or_else(PoisonError::into_inner) = Scale { window: fit, screen: size.scale_factor };
    }
}

/// Marks the whole window as painted. The framework does that for the visible part only: when a
/// host cuts the window off, Windows would ask for the rest again and again.
#[cfg(windows)]
fn validate(frame: &Frame) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Ok(handle) = frame.baseview_window().window_handle()
        && let RawWindowHandle::Win32(window) = handle.as_raw()
    {
        // SAFETY: the window exists while it is being painted, and this is its thread.
        unsafe {
            windows_sys::Win32::Graphics::Gdi::ValidateRect(window.hwnd.get() as windows_sys::Win32::Foundation::HWND, std::ptr::null())
        };
    }
}

impl<U: Unit> Shell<U> {
    /// Tells the plugin that it runs as the app of its own.
    pub fn as_app(&self) {
        self.params.shared.app.store(true, Relaxed);
    }

    pub fn volume(&self) -> usize {
        U::SPEC.defs.len() + C::VOLUME as usize
    }
}

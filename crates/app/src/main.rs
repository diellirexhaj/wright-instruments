//! All instruments and effects of the suite in one program, for everybody without a DAW.

// Without this, Windows opens a console next to the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// One small place sets up the processor for sound, and the tests watch the memory allocator.
#![deny(unsafe_code)]

#[cfg(test)]
#[allow(unsafe_code)]
mod allocations;
mod audio;
mod backstage;
mod board;
mod catalog;
mod desk;
#[cfg(test)]
mod examples;
mod icon;
mod midi;
#[cfg(feature = "pictures")]
mod pictures;
mod plugin;
mod recorder;
mod sets;
mod smf;
mod stage;
mod tape;
mod ui;

use audio::{Backend, Simulated, System};
use desk::Desk;
use eframe::egui::{IconData, Ui, ViewportBuilder, Visuals, vec2};
use sets::Prefs;
use std::process::ExitCode;
use wright_core::Family;

const NAME: &str = "Wright Instruments";
const HELP: &str = "\
Wright Instruments: all instruments and effects in one program

wright-instruments [--simulate] [--play <id>]

  --play <id>  start with this instrument or effect; --list shows the ids
  --simulate   open no sound device and no MIDI device. Nothing can be heard.
  --list       print all instruments and effects
  --version    print the version
  --help       print this text

Your sounds and sets are in the folder that the page of the sets shows.
WRIGHT_HOME names another one. Recordings go to your music folder.";

/// Size of the window at the first start, and the smallest useful one.
const SIZE: (f32, f32) = (1240.0, 800.0);
const SMALLEST: (f32, f32) = (860.0, 540.0);

struct Shell(ui::App);

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.0.show(ui);
        let ctx = ui.ctx();
        let whole = ctx.input(|i| {
            i.viewport().maximized != Some(true) && i.viewport().fullscreen != Some(true) && i.viewport().minimized != Some(true)
        });
        if whole {
            let size = ctx.content_rect().size() * ctx.zoom_factor();
            self.0.desk.prefs.size = Some((size.x.round(), size.y.round()));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.0.desk.keep();
    }

    fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
        [0.055, 0.059, 0.067, 1.0]
    }
}

fn list() {
    for group in catalog::groups() {
        println!("{}", group.name);
        for s in group.all {
            let kind = if s.family == Family::Instrument { "instrument" } else { "effect" };
            println!("  {:<16} {kind:<11} {}", s.id, s.tagline);
        }
    }
}

fn main() -> ExitCode {
    #[cfg(windows)]
    if std::env::args().len() > 1 {
        wright_wasapi::attach_console();
    }
    let mut backend: Box<dyn Backend> = Box::new(System::new());
    let mut play = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--simulate" => backend = Box::new(Simulated),
            "--play" => {
                let name = args.next().unwrap_or_default();
                play = catalog::find(&name);
                if play.is_none() {
                    eprintln!("There is no instrument or effect {name:?}. --list shows them all.");
                    return ExitCode::from(2);
                }
            }
            "--list" => {
                list();
                return ExitCode::SUCCESS;
            }
            "--version" => {
                println!("wright-instruments {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--help" | "-h" => {
                println!("{HELP}");
                return ExitCode::SUCCESS;
            }
            #[cfg(feature = "pictures")]
            "--pictures" => {
                pictures::draw(&args.next().unwrap_or_else(|| "pictures".into()));
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("wright-instruments does not know {other:?}.\n\n{HELP}");
                return ExitCode::from(2);
            }
        }
    }

    let prefs = Prefs::load();
    let (w, h) = prefs.size.unwrap_or(SIZE);
    let icon = IconData { rgba: icon::draw(64), width: 64, height: 64 };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(NAME)
            .with_app_id("io.github.diellirexhaj.wright-instruments")
            .with_icon(icon)
            .with_inner_size(vec2(w.max(SMALLEST.0), h.max(SMALLEST.1)))
            .with_min_inner_size(vec2(SMALLEST.0, SMALLEST.1)),
        centered: true,
        ..Default::default()
    };
    let ran = eframe::run_native(
        NAME,
        options,
        Box::new(move |cc| {
            let ctx = cc.egui_ctx.clone();
            let mut desk = Desk::new(backend, prefs, move || ctx.request_repaint());
            match play {
                Some(spec) => desk.choose(spec),
                None => {
                    if let Ok(set) = sets::load(&sets::last()) {
                        desk.use_set(&set);
                    }
                }
            }
            Ok(Box::new(Shell(ui::App::new(&cc.egui_ctx, desk))))
        }),
    );
    match ran {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("The window could not be opened: {e}");
            ExitCode::FAILURE
        }
    }
}

//! Draws every screen of the program into a file, without a window and without a sound device.

use crate::audio::{Audio, Delay, Devices, Input, Output, View};
use crate::backstage::Backstage;
use crate::catalog::{self, Group};
use crate::desk::{Desk, Page};
use crate::midi::{self, Midi};
use crate::sets::{Prefs, Set};
use crate::stage::Stage;
use crate::ui::App;
use eframe::egui::{Event as Input_, Pos2, Vec2, vec2};
use std::path::Path;
use wright_core::offscreen::Offscreen;
use wright_core::ui::{Face, Surface, Theme};
use wright_core::{Event, Family, Spec, harness};

const RATE: f32 = 48_000.0;

struct Booth {
    app: App,
    screen: Offscreen,
    stage: Stage,
}

fn sound() -> View {
    let input = |name: &str, channels, microphone| Input { name: name.into(), channels, microphone };
    let output = |name: &str, headphones| Output { name: name.into(), headphones };
    View {
        devices: Devices {
            inputs: vec![input("Audio interface", 4, false), input("Microphone of the computer", 1, true)],
            outputs: vec![output("Headphones", true), output("Audio interface", false), output("Loudspeakers", false)],
        },
        running: true,
        listening: true,
        status: "Playing on Headphones at 48 kHz in steps of 3.0 ms.".into(),
        output: "Headphones".into(),
        hint: Some(crate::audio::Hint::Share),
        delay: Some(Delay { input: 0.0, plugins: 0.4, output: 8.3 }),
        ..View::default()
    }
}

impl Booth {
    fn new(size: Vec2, scale: f32) -> Self {
        let back = Backstage::new();
        let audio = Audio::pretend(sound(), back.board.clone());
        let lamp = |name: &str, on| midi::Input { name: name.into(), on, ..midi::Input::default() };
        let midi = Midi::pretend(midi::View {
            inputs: vec![lamp("Digital piano", true), lamp("Knobs", false)],
            outputs: vec!["Digital piano".into()],
            ..midi::View::default()
        });
        let mut prefs = Prefs::default();
        prefs.sound.input = Some("Audio interface".into());
        let screen = Offscreen::new(size, scale);
        let stage = back.stage(RATE);
        let app = App::new(&screen.ctx, Desk::with(back, audio, midi, prefs));
        Self { app, screen, stage }
    }

    /// Plays and draws for so many frames.
    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame(Vec::new());
        }
    }

    fn frame(&mut self, events: Vec<Input_>) -> eframe::egui::FullOutput {
        let input = harness::music(RATE, 0.04);
        for k in 0..3 {
            let (mut l, mut r) = ([0.0; 512], [0.0; 512]);
            let live = [&input.l[k * 512..(k + 1) * 512], &input.r[k * 512..(k + 1) * 512]];
            self.stage.process(Some(live), &mut l, &mut r);
        }
        self.screen.frame(0.033, events, |ui| self.app.show(ui))
    }

    fn save(&mut self, folder: &Path, name: &str) {
        let output = self.frame(Vec::new());
        let picture = self.screen.draw(output);
        harness::save_picture(&picture, &folder.join(format!("{name}.png")).to_string_lossy());
        println!("{name}");
    }

    fn hold(&mut self, keys: &[u8]) {
        self.app.desk.back.wait();
        self.run(3);
        for key in keys {
            self.app.desk.back.keys.play(Event::On { key: *key, ch: 0, vel: 0.7 });
        }
    }
}

/// A full gallery for judging the page before all plugins are there.
fn crowd() -> Vec<Group> {
    let looks = [
        (0x1b1d21, 0x24272c, 0xe8e6e1, 0xe0a34a, Surface::Flat, Face::Light),
        (0xe9e2d3, 0xf4efe4, 0x2a2622, 0xb5462f, Surface::Paper, Face::Serif),
        (0x2a1a10, 0x3a2516, 0xf3e3c8, 0xe3a64a, Surface::Wood, Face::Serif),
        (0x101820, 0x16222d, 0xd7ecf5, 0x39c0ed, Surface::Grid, Face::Mono),
        (0x23102b, 0x33183f, 0xf6e6ff, 0xff5fa2, Surface::Stars, Face::Round),
        (0xc9ced3, 0xdde1e4, 0x1c2024, 0xd1392b, Surface::Brushed, Face::Poster),
        (0x0f2a22, 0x163a2f, 0xe5f5e9, 0x9be564, Surface::Felt, Face::Typewriter),
        (0x2b2b2b, 0x383838, 0xf0f0f0, 0xffcc00, Surface::Carbon, Face::Pixel),
    ];
    let names = [
        "Pianowright",
        "Glasswright",
        "Harpwright",
        "Tidewright",
        "Lampwright",
        "Stonewright",
        "Reedwright",
        "Mapwright",
        "Kilnwright",
        "Moonwright",
    ];
    let lines = [
        "A grand piano in a warm room, from a whisper to thunder",
        "Rubbed glasses and frozen bells",
        "Everything a string can do",
        "Slow waves of sound that never repeat",
    ];
    let make = |group: usize, k: usize, family| -> &'static Spec {
        let (back, panel, ink, accent, surface, title) = looks[(group * 3 + k) % looks.len()];
        let theme =
            Theme::new(back, panel, ink, accent).surface(surface).faces(if title == Face::Pixel { Face::Pixel } else { Face::Sans }, title);
        let id: &'static str = Box::leak(format!("card-{group}-{k}").into_boxed_str());
        Box::leak(Box::new(Spec {
            name: names[(group + k * 3) % names.len()],
            id,
            tagline: lines[(group + k) % lines.len()],
            family,
            theme,
            ..Spec::BASE
        }))
    };
    let titles = [
        ("Keys", 6),
        ("Synthesizers", 7),
        ("Plucked and struck", 6),
        ("Drums", 5),
        ("Amps and rhythm", 6),
        ("Space and colour", 7),
        ("Voice and pitch", 5),
        ("Mixing", 8),
    ];
    let group = |(g, (name, n)): (usize, (&'static str, usize))| {
        let family = if g < 4 { Family::Instrument } else { Family::Effect };
        let all: Vec<&'static Spec> = (0..n).map(|k| make(g, k, family)).collect();
        Group { name, about: "What belongs together", all: Vec::leak(all) }
    };
    titles.into_iter().enumerate().map(group).collect()
}

pub fn draw(folder: &str) {
    let folder = Path::new(folder);
    if let Err(e) = std::fs::create_dir_all(folder) {
        eprintln!("{}: {e}", folder.display());
        return;
    }
    let size = vec2(1240.0, 800.0);
    if std::env::var_os("WRIGHT_CARDS").is_some() {
        catalog::pretend(crowd());
        let mut b = Booth::new(vec2(1240.0, 2000.0), 1.0);
        b.run(3);
        b.save(folder, "cards");
        b.app.home.only = Some(Family::Effect);
        b.run(2);
        b.save(folder, "cards-effects");
        // A chain as long as it can be, wide and narrow.
        let some = |family, n: usize| catalog::all().filter(move |s| s.family == family).take(n);
        for (name, size, n) in [
            ("chain", size, 4),
            ("chain-full", size, 8),
            ("small-chain", vec2(860.0, 540.0), 3),
            ("small-chain-full", vec2(860.0, 540.0), 8),
        ] {
            let mut b = Booth::new(size, 1.0);
            some(Family::Instrument, 1).for_each(|s| b.app.desk.choose(s));
            some(Family::Effect, n).for_each(|s| b.app.desk.add(s));
            b.app.desk.effects[1].plugin.switch(false);
            b.app.desk.back.wait();
            b.app.desk.page = Page::Effect(2);
            b.run(4);
            b.save(folder, name);
            b.app.desk.remove(0);
            // Never into the music folder of the person whose computer this is.
            if std::env::var_os("WRIGHT_MUSIC").is_some() {
                b.app.desk.record_or_stop();
            }
            b.run(4);
            b.save(folder, &format!("{name}-taken-out"));
        }
        return;
    }
    let first = |family| catalog::all().find(move |s| s.family == family);
    let (instrument, effects) =
        (first(Family::Instrument), catalog::all().filter(|s| s.family == Family::Effect).take(3).collect::<Vec<_>>());

    let mut b = Booth::new(size, 1.0);
    b.run(2);
    b.save(folder, "home-new");
    let ctx = b.screen.ctx.clone();
    b.app.thumbs.wait(&ctx);
    b.run(3);
    b.save(folder, "home");
    b.frame(vec![Input_::PointerMoved(Pos2::new(180.0, 300.0))]);
    b.run(10);
    b.save(folder, "home-near");
    b.app.home.search = "nothing like that".into();
    b.run(2);
    b.save(folder, "home-nothing");
    b.app.home.search.clear();
    b.app.desk.page = Page::Source;
    b.run(2);
    b.save(folder, "source");

    if let Some(spec) = instrument {
        b.app.desk.choose(spec);
        for e in &effects {
            b.app.desk.add(e);
        }
        b.app.desk.page = Page::Source;
        b.hold(&[48, 60, 64, 67]);
        b.app.desk.board.metronome.store(true, std::sync::atomic::Ordering::Relaxed);
        b.app.desk.play_or_stop();
        b.run(30);
        b.save(folder, "instrument");
    }
    for (k, spec) in effects.iter().enumerate() {
        b.app.desk.page = Page::Effect(k);
        b.run(6);
        b.save(folder, &format!("effect-{}", spec.id));
    }
    if !effects.is_empty() {
        b.app.desk.remove(0);
        b.run(3);
        b.save(folder, "taken-out");
    }
    b.app.desk.toast = None;
    b.app.desk.page = Page::Sound;
    b.run(3);
    b.save(folder, "sound");
    let set = |name: &str| Set { name: name.into(), ..b.app.desk.as_set(name) };
    let sets = vec![set("Evening piano"), set("Slow walk"), set("Rehearsal on Tuesday")];
    b.app.shelf.pretend(sets);
    b.app.desk.page = Page::Sets;
    b.run(3);
    b.save(folder, "sets");

    b.app.desk.play_live();
    b.run(20);
    b.app.desk.toast = None;
    b.save(folder, "live");
    let wav = folder.join("tune.wav");
    harness::music(RATE, 6.0).write(&wav.to_string_lossy());
    b.app.desk.play_file(wav.clone());
    b.app.desk.back.wait();
    b.run(40);
    b.app.desk.toast = None;
    b.save(folder, "file");
    let _ = std::fs::remove_file(wav);

    let mut b = Booth::new(vec2(860.0, 540.0), 1.0);
    b.run(3);
    b.save(folder, "small-home");
    b.app.desk.page = Page::Source;
    b.run(2);
    b.save(folder, "small-source");
    // A microphone and loudspeakers: the case that needs a warning.
    b.app.desk.prefs.sound.input = Some("Microphone of the computer".into());
    b.app.desk.prefs.sound.output = Some("Loudspeakers".into());
    b.app.desk.play_live();
    b.run(3);
    b.save(folder, "small-live");
    b.app.desk.clear_source();
    b.app.desk.toast = None;
    if let Some(spec) = instrument {
        b.app.desk.choose(spec);
        effects.iter().for_each(|e| b.app.desk.add(e));
        b.app.desk.page = Page::Source;
        b.run(6);
        b.save(folder, "small-instrument");
    }
    b.app.desk.page = Page::Sound;
    b.run(3);
    b.save(folder, "small-sound");
}

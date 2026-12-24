use super::*;
use crate::audio::{Audio, View};
use crate::backstage::Backstage;
use crate::desk::MOST;
use crate::examples::{BEEP, HALF};
use crate::midi::{self, Midi};
use crate::sets::Prefs;
use crate::stage::Stage;
use eframe::egui::{Event as Input, Modifiers, PointerButton, Pos2};
use wright_core::offscreen::Offscreen;

struct Rig {
    app: App,
    screen: Offscreen,
    stage: Stage,
}

impl Rig {
    fn new(size: Vec2) -> Self {
        let back = Backstage::new();
        let audio = Audio::pretend(View { running: true, ..View::default() }, back.board.clone());
        let stage = back.stage(48_000.0);
        let screen = Offscreen::new(size, 1.0);
        let app = App::new(&screen.ctx, Desk::with(back, audio, Midi::pretend(midi::View::default()), Prefs::default()));
        Self { app, screen, stage }
    }

    fn frame(&mut self, events: Vec<Input>) {
        let (mut l, mut r) = ([0.0; 512], [0.0; 512]);
        self.stage.process(None, &mut l, &mut r);
        self.screen.frame(0.03, events, |ui| self.app.show(ui));
    }

    /// Clicks at a place in points of the screen.
    fn click(&mut self, x: f32, y: f32) {
        let pos = (Pos2::new(x, y).to_vec2() / self.screen.ctx.zoom_factor()).to_pos2();
        self.frame(vec![Input::PointerMoved(pos)]);
        let button = |pressed| Input::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }

    fn key(&mut self, key: Key, pressed: bool) {
        self.frame(vec![Input::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }]);
    }
}

#[test]
fn every_plugin_opens_and_fits_into_the_window() {
    let mut rig = Rig::new(vec2(1000.0, 700.0));
    for spec in catalog::all() {
        rig.app.desk.empty();
        rig.app.desk.choose(spec);
        for _ in 0..4 {
            rig.frame(Vec::new());
        }
        let zoom = rig.screen.ctx.zoom_factor();
        let size = Window::size(spec) * zoom;
        assert!(size.x <= 1000.5 && size.y <= 700.0 - TOP - BOTTOM + 0.5, "{}", spec.name);
        // It grows in whole percent, so the last one may be missing.
        let missing = Window::size(spec) * 0.01 + vec2(0.5, 0.5);
        assert!(size.x > 1000.0 - missing.x || size.y > 700.0 - TOP - BOTTOM - missing.y, "{} could be larger", spec.name);
    }
    // Pages of this program are always in their own size.
    for page in [Page::Home, Page::Sound, Page::Sets, Page::Home] {
        rig.app.desk.page = page;
        for _ in 0..3 {
            rig.frame(Vec::new());
        }
        assert_eq!(rig.screen.ctx.zoom_factor(), 1.0);
    }
}

#[test]
fn a_click_on_a_card_opens_the_plugin() {
    let mut rig = Rig::new(vec2(1240.0, 800.0));
    for _ in 0..3 {
        rig.frame(Vec::new());
    }
    // The first card.
    rig.click(200.0, 300.0);
    let first = catalog::search(Family::Instrument, "").first().map(|g| g.1[0].name);
    if let Some(first) = first {
        assert_eq!(rig.app.desk.source_name(), first);
        assert_eq!(rig.app.desk.page, Page::Source);
    }
    // Back to the gallery.
    rig.click(60.0, 24.0);
    assert_eq!(rig.app.desk.page, Page::Home);
    // The time starts and stops with the button and with the space bar.
    rig.click(120.0, 778.0);
    assert!(rig.app.desk.is_rolling());
    rig.key(Key::Space, true);
    rig.frame(Vec::new());
    assert!(!rig.app.desk.is_rolling());
}

#[test]
fn the_computer_keyboard_plays_on_every_page() {
    let mut rig = Rig::new(vec2(1240.0, 800.0));
    let Some(spec) = catalog::all().find(|s| s.family == Family::Instrument) else {
        return;
    };
    rig.app.desk.choose(spec);
    rig.app.desk.back.wait();
    for page in [Page::Source, Page::Sound] {
        rig.app.desk.page = page;
        for _ in 0..4 {
            rig.frame(Vec::new());
        }
        let held = |rig: &Rig| rig.app.desk.plugins().next().is_some_and(|p| p.shared.is_held(60));
        rig.key(Key::A, true);
        rig.frame(Vec::new());
        assert!(held(&rig), "{page:?}");
        rig.key(Key::A, false);
        rig.frame(Vec::new());
        assert!(!held(&rig), "{page:?}");
    }
    // Letters in a text field are letters.
    rig.app.desk.page = Page::Home;
    rig.frame(Vec::new());
    rig.click(1100.0, 99.0);
    rig.key(Key::A, true);
    rig.frame(vec![Input::Text("a".into())]);
    assert_eq!(rig.app.home.search, "a");
    assert!(!rig.app.desk.plugins().any(|p| p.shared.is_held(60)));
}

#[test]
fn a_tab_opens_its_plugin_and_its_lamp_switches_it_off() {
    let mut rig = Rig::new(vec2(860.0, 540.0));
    rig.app.desk.choose(&BEEP);
    // The lamp of the first tab.
    rig.click(151.0, 24.0);
    assert!(!rig.app.desk.plugins().all(|p| p.is_on()));
    rig.click(151.0, 24.0);
    assert!(rig.app.desk.plugins().all(|p| p.is_on()));

    // With a long chain there is no room for lamps, and the same place only opens the plugin.
    for _ in 0..MOST {
        rig.app.desk.add(&HALF);
    }
    rig.frame(Vec::new());
    assert_eq!(rig.app.desk.page, Page::Effect(MOST - 1));
    rig.click(151.0, 24.0);
    assert_eq!(rig.app.desk.page, Page::Source);
    assert!(rig.app.desk.plugins().all(|p| p.is_on()));
}

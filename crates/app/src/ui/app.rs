//! Puts the pages together. It knows nothing about the window around it, so that it can also be
//! drawn into a picture.

use super::bars::{self, BOTTOM, Bars, TOP};
use super::home::Home;
use super::pen::{BACK, INK, LINE, PAPER, RAISED, faded};
use super::shelf::Shelf;
use super::thumbs::Thumbs;
use super::{sound, source};
use crate::catalog;
use crate::desk::{Desk, Page, Source};
use crate::plugin::Reach;
use eframe::egui::{self, Color32, Context, Id, Key, Rect, Ui, UiBuilder, Vec2, ViewportCommand, pos2, vec2};
use std::collections::BTreeSet;
use std::time::Duration;
use wright_core::ui::{Window, fonts, shade};
use wright_core::{Event, Family};

/// The same keys as in the windows of the instruments.
const KEYS: [Key; 17] = [
    Key::A,
    Key::W,
    Key::S,
    Key::E,
    Key::D,
    Key::F,
    Key::T,
    Key::G,
    Key::Y,
    Key::H,
    Key::U,
    Key::J,
    Key::K,
    Key::O,
    Key::L,
    Key::P,
    Key::Semicolon,
];

pub struct App {
    pub desk: Desk,
    pub home: Home,
    pub shelf: Shelf,
    pub thumbs: Thumbs,
    bars: Bars,
    /// Whose colours menus and text fields have: 0 is this program, all others are plugins.
    styled: Option<u32>,
    /// Piano keys that are held on the computer keyboard.
    down: BTreeSet<Key>,
    octave: i32,
    page: Page,
}

impl App {
    pub fn new(ctx: &Context, desk: Desk) -> Self {
        ctx.set_fonts(fonts());
        // The zoom belongs to the windows of the plugins.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let page = desk.page;
        let thumbs = Thumbs::new(ctx, catalog::all().collect(), desk.keeps);
        Self {
            desk,
            home: Home::default(),
            shelf: Shelf::default(),
            thumbs,
            bars: Bars::default(),
            styled: None,
            down: BTreeSet::new(),
            octave: 0,
            page,
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.desk.tend();
        self.thumbs.tend(&ctx);
        self.dropped(&ctx);
        self.keyboard(&ctx);

        let zoom = ctx.zoom_factor();
        let whole = ctx.content_rect();
        let middle = Rect::from_min_max(pos2(whole.left(), whole.top() + TOP / zoom), pos2(whole.right(), whole.bottom() - BOTTOM / zoom));
        let shown = self.desk.slot().map(|s| (s.plugin.key, Window::size(s.plugin.spec)));
        let fit = shown.map_or(1.0, |(_, size)| fit(middle.size() * zoom, size));
        if (fit - zoom).abs() > 1e-3 {
            // It takes effect in the next frame.
            ctx.set_zoom_factor(fit);
            ctx.request_repaint();
        }
        self.style(&ctx, shown.map_or(0, |s| s.0));
        match self.desk.page {
            Page::Home => self.home.show(ui, middle, &mut self.desk, &self.thumbs),
            Page::Sound => sound::show(ui, middle, &mut self.desk),
            Page::Sets => self.shelf.show(ui, middle, &mut self.desk),
            Page::Source | Page::Effect(_) if shown.is_some() => self.plugin(ui, middle, (fit - zoom).abs() < 0.12 * zoom),
            _ => source::show(ui, middle, &mut self.desk, &mut self.home),
        }
        bars::side(ui, middle, &mut self.desk);
        bars::toast(ui, middle, &mut self.desk);
        self.bars.top(ui, Rect::from_min_max(whole.min, pos2(whole.right(), middle.top())), &mut self.desk);
        self.bars.bottom(ui, Rect::from_min_max(pos2(whole.left(), middle.bottom()), whole.max), &mut self.desk);

        // Meters, the open plugin and the mouse ask for their own pictures.
        ctx.request_repaint_after(Duration::from_millis(if self.desk.is_rolling() { 33 } else { 200 }));
    }

    /// The window of the chosen plugin, in the middle and as large as it fits.
    fn plugin(&mut self, ui: &mut Ui, area: Rect, ready: bool) {
        let zoom = ui.ctx().zoom_factor();
        let Some(slot) = self.desk.slot() else {
            return;
        };
        let th = &slot.plugin.spec.theme;
        ui.painter().rect_filled(area, 0.0, shade(th.back, -0.4));
        if !ready {
            // One frame in the wrong size would flicker.
            return;
        }
        let size = Window::size(slot.plugin.spec);
        let place = Rect::from_min_size(area.min + ((area.size() - size) / 2.0).max(Vec2::ZERO).round(), size);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(place).id_salt(("plugin", slot.plugin.key)));
        inner.set_clip_rect(place.intersect(area));
        let mut reach = Reach { plugin: &slot.plugin, wanted: None };
        slot.window.show(&mut inner, &mut reach);
        if let Some(scale) = reach.wanted {
            let wanted = size * scale + vec2(0.0, TOP + BOTTOM);
            ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(wanted / zoom));
        }
    }

    /// Menus and text fields follow what is shown. A plugin sets its own colours once, when it
    /// finds that nobody has done it yet.
    fn style(&mut self, ctx: &Context, key: u32) {
        if self.styled == Some(key) {
            return;
        }
        self.styled = Some(key);
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.set_style_of(theme, theme.default_style());
        }
        if key != 0 {
            ctx.data_mut(|d| d.remove::<bool>(Id::unique("styled")));
            return;
        }
        ctx.set_theme(egui::Theme::Dark);
        ctx.all_styles_mut(|s| {
            let v = &mut s.visuals;
            v.panel_fill = BACK;
            v.window_fill = RAISED;
            v.window_stroke.color = LINE;
            v.extreme_bg_color = RAISED;
            v.override_text_color = Some(INK);
            v.selection.bg_fill = faded(PAPER, 0.28);
            v.widgets.inactive.bg_fill = LINE;
            v.widgets.hovered.bg_fill = faded(PAPER, 0.35);
            v.widgets.active.bg_fill = faded(PAPER, 0.5);
            v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            s.interaction.selectable_labels = false;
        });
    }

    fn dropped(&mut self, ctx: &Context) {
        let files = ctx.input(|i| i.raw.dropped_files.clone());
        for file in files {
            let path = file.path();
            match path.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
                Some("wav" | "wave") => self.desk.play_file(path.to_path_buf()),
                Some("json") => self.desk.load_set(path),
                _ => self.desk.say("Drop a WAV file to play it, or a set to load it", crate::desk::Offer::Nothing),
            }
        }
    }

    fn keyboard(&mut self, ctx: &Context) {
        let focused = ctx.input(|i| i.focused);
        if !self.down.is_empty() && (!focused || self.page != self.desk.page) {
            // Nobody would hear of the keys that are let go of elsewhere.
            self.down.clear();
            self.desk.panic();
        }
        self.page = self.desk.page;
        if ctx.memory(|m| m.focused()).is_some() {
            return;
        }
        let (space, record, save, undo) = ctx.input_mut(|i| {
            let command = egui::Modifiers::COMMAND;
            (
                i.consume_key(egui::Modifiers::NONE, Key::Space),
                i.consume_key(command, Key::R),
                i.consume_key(command, Key::S),
                i.modifiers.command && i.key_pressed(Key::Z),
            )
        });
        if space {
            self.desk.play_or_stop();
        }
        if record {
            self.desk.record_or_stop();
        }
        if save {
            let name = self.desk.set.clone();
            if name.is_empty() {
                self.desk.page = Page::Sets;
            } else {
                self.desk.save_set(&name);
            }
        }
        let own_page = self.desk.slot().is_none();
        if undo && own_page {
            self.desk.take_back();
        }

        // An instrument whose window is open plays by itself, everywhere else this does.
        let by_itself = self.desk.slot().is_some_and(|s| s.plugin.spec.family == Family::Instrument);
        let events = ctx.input(|i| if i.modifiers.command { Vec::new() } else { i.events.clone() });
        for e in events {
            let egui::Event::Key { key, pressed, repeat: false, .. } = e else {
                continue;
            };
            if let Some(k) = KEYS.iter().position(|q| *q == key) {
                if pressed {
                    self.down.insert(key);
                } else {
                    self.down.remove(&key);
                }
                if !by_itself && matches!(self.desk.source, Source::Plugin(_)) {
                    let key = (60 + 12 * self.octave + k as i32).clamp(0, 127) as u8;
                    self.desk.back.keys.play(if pressed {
                        Event::On { key, ch: 0, vel: 0.75 }
                    } else {
                        Event::Off { key, ch: 0, vel: 0.5 }
                    });
                }
            } else if pressed && !by_itself && (key == Key::Z || key == Key::X) {
                self.octave = (self.octave + if key == Key::X { 1 } else { -1 }).clamp(-3, 3);
                self.desk.panic();
            }
        }
    }
}

/// How large a plugin can be in this place, in small steps, because every new size needs new
/// letters.
fn fit(place: Vec2, size: Vec2) -> f32 {
    let fit = (place.x / size.x).min(place.y / size.y);
    ((fit * 100.0).floor() / 100.0).clamp(0.4, 3.0)
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;

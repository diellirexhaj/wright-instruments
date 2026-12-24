//! The page with the sets that were saved.

use super::pen::{BACK, DIM, FAINT, INK, Icon, LINE, Look, PANEL, Pen, RED};
use crate::catalog;
use crate::desk::{Desk, Offer};
use crate::sets::{self, Set, Source};
use eframe::egui::{FontId, Id, Key, Rect, Sense, TextEdit, Ui, vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use wright_core::ui::{Al, between};

/// The folder is read again after this time.
const AGAIN: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Shelf {
    name: String,
    /// The set whose name the field shows.
    seen: Option<String>,
    all: Vec<(PathBuf, Set)>,
    read: Option<Instant>,
    /// Asks once more before this one is deleted.
    doomed: Option<PathBuf>,
}

/// Shows a file in its folder, or a folder.
pub fn open_folder(path: &Path) {
    let folder = if path.is_file() { path.parent().unwrap_or(path) } else { path };
    let _ = if cfg!(windows) && path.is_file() {
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(path);
        Command::new("explorer").arg(arg).spawn()
    } else if cfg!(windows) {
        Command::new("explorer").arg(folder).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg("-R").arg(path).spawn()
    } else {
        Command::new("xdg-open").arg(folder).spawn()
    };
}

impl Shelf {
    /// For pictures: shows these and does not read the folder.
    #[cfg(feature = "pictures")]
    pub fn pretend(&mut self, all: Vec<Set>) {
        self.all = all.into_iter().map(|s| (sets::path_of(&s.name), s)).collect();
        self.read = Some(Instant::now() + Duration::from_secs(3600));
    }

    pub fn show(&mut self, ui: &mut Ui, area: Rect, desk: &mut Desk) {
        if self.read.is_none_or(|t| t.elapsed() > AGAIN) {
            self.all = sets::list();
            self.read = Some(Instant::now());
        }
        if self.seen.as_ref() != Some(&desk.set) {
            self.seen = Some(desk.set.clone());
            self.name.clone_from(&desk.set);
        }
        ui.painter().rect_filled(area, 0.0, BACK);
        let mut inner = ui.new_child(eframe::egui::UiBuilder::new().max_rect(area).id_salt("sets page"));
        inner.set_clip_rect(area);
        eframe::egui::ScrollArea::vertical().auto_shrink(false).show(&mut inner, |ui| {
            let top = ui.min_rect().min;
            let mut pen = Pen::new(ui, Rect::from_min_size(top, area.size()));
            let y = self.page(&mut pen, desk);
            ui.allocate_rect(Rect::from_min_size(top, vec2(area.width(), y + 40.0)), Sense::hover());
        });
    }

    fn page(&mut self, pen: &mut Pen, desk: &mut Desk) -> f32 {
        let w = (pen.w - 80.0).min(820.0);
        let x = (pen.w - w) / 2.0;
        pen.light(x, 44.0, 28.0, Al::Left, INK, "Sets");
        pen.text(
            x,
            74.0,
            13.0,
            Al::Left,
            DIM,
            "A set is the whole chain with every knob, the tempo and the source. The last one comes back by itself.",
        );
        let mut y = 104.0;
        pen.fill(x, y, w, 64.0, 10.0, PANEL);
        let field_w = w - 262.0;
        pen.fill(x + 16.0, y + 15.0, field_w, 34.0, 7.0, BACK);
        let field = pen.rect(x + 28.0, y + 22.0, field_w - 24.0, 20.0);
        let edit = TextEdit::singleline(&mut self.name)
            .id(Id::unique("name of the set"))
            .font(FontId::proportional(14.0))
            .hint_text("Name of this set")
            .frame(eframe::egui::Frame::NONE)
            .text_color(INK);
        let r = pen.ui.put(field, edit);
        pen.frame(x + 16.0, y + 15.0, field_w, 34.0, 7.0, if r.has_focus() { DIM } else { LINE });
        let enter = r.lost_focus() && pen.ui.input(|i| i.key_pressed(Key::Enter));
        if pen.button("Save", Look::Strong, x + w - 234.0, y + 15.0, 84.0, 34.0).clicked() || enter {
            let name = self.name.clone();
            if name.trim().is_empty() {
                r.request_focus();
            } else {
                desk.save_set(&name);
                self.read = None;
            }
        }
        if pen.button("Start empty", Look::Plain, x + w - 138.0, y + 15.0, 122.0, 34.0).clicked() {
            desk.empty();
        }
        y += 88.0;
        if self.all.is_empty() {
            pen.icon(Icon::Stack, pen.w / 2.0, y + 50.0, 15.0, FAINT);
            pen.text(pen.w / 2.0, y + 86.0, 13.0, Al::Mid, DIM, "Nothing is saved yet. Put a chain together and give it a name.");
            return y + 110.0;
        }
        let (mut load, mut delete) = (None, None);
        for (path, set) in &self.all {
            let r = pen.click(("set", path), x, y, w, 62.0);
            pen.fill(x, y, w, 62.0, 9.0, if r.hovered() { between(PANEL, INK, 0.05) } else { PANEL });
            if set.name == desk.set {
                pen.frame(x, y, w, 62.0, 9.0, FAINT);
            }
            let font = pen.font(15.0, true);
            let name = pen.short(&font, &set.name, w - 200.0);
            pen.medium(x + 20.0, y + 21.0, 15.0, Al::Left, INK, &name);
            // What is in it, each with the colour of its plugin.
            let first = match &set.source {
                Source::None => None,
                Source::Plugin(p) => Some(p.id.as_str()),
                Source::Live => Some("Live input"),
                Source::File(_) => Some("Sound file"),
            };
            let mut cx = x + 20.0;
            for id in first.into_iter().chain(set.effects.iter().map(|e| e.id.as_str())) {
                let spec = catalog::find(id);
                let name = spec.map_or(id, |s| s.name);
                let nw = pen.width(pen.font(12.0, false), name);
                if cx + nw > x + w - 190.0 {
                    pen.text(cx, y + 43.0, 12.0, Al::Left, FAINT, "…");
                    break;
                }
                pen.circle(cx + 3.0, y + 43.5, 3.0, spec.map_or(DIM, |s| s.theme.accent));
                pen.text(cx + 12.0, y + 43.0, 12.0, Al::Left, DIM, name);
                cx += nw + 28.0;
            }
            pen.text(x + w - 116.0, y + 31.0, 12.0, Al::Right, FAINT, &format!("{} bpm", set.tempo.round()));
            // Deleting takes two clicks, because it cannot be taken back.
            if self.doomed.as_ref() == Some(path) {
                let b = pen.click(("really", path), x + w - 100.0, y + 15.0, 86.0, 32.0);
                pen.fill(x + w - 100.0, y + 15.0, 86.0, 32.0, 6.0, if b.hovered() { between(RED, INK, 0.2) } else { RED });
                pen.medium(x + w - 57.0, y + 31.0, 13.0, Al::Mid, INK, "Delete");
                if b.clicked() {
                    delete = Some(path.clone());
                }
            } else if pen
                .icon_button(
                    &format!("delete {}", path.display()),
                    Icon::Close,
                    x + w - 32.0,
                    y + 31.0,
                    28.0,
                    6.0,
                    FAINT,
                    "Delete this set",
                )
                .clicked()
            {
                self.doomed = Some(path.clone());
            } else if r.clicked() {
                load = Some(path.clone());
            }
            y += 70.0;
        }
        if pen.button("Show the folder", Look::Quiet, x, y + 4.0, 128.0, 30.0).clicked() {
            open_folder(&sets::folder());
        }
        if let Some(path) = load {
            self.doomed = None;
            desk.load_set(&path);
        }
        if let Some(path) = delete {
            self.doomed = None;
            self.read = None;
            if let Err(e) = std::fs::remove_file(&path) {
                desk.say(format!("Not deleted: {e}"), Offer::Nothing);
            }
        }
        y + 40.0
    }
}

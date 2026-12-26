//! Draws the parts of the program that belong to no plugin: dark, calm, the same everywhere.
//!
//! The window of a plugin is made to fit by the zoom of egui, because only that keeps its letters
//! sharp. Everything here is drawn in points of the screen and has to undo that zoom.

use eframe::egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    epaint::TextShape, text::LayoutJob, vec2,
};
use wright_core::ui::{Al, between, clear, draw, rgb};

pub const BACK: Color32 = rgb(0x0e0f11);
pub const BAR: Color32 = rgb(0x151619);
pub const PANEL: Color32 = rgb(0x1a1c1f);
pub const RAISED: Color32 = rgb(0x26282d);
pub const LINE: Color32 = rgb(0x2b2e33);
pub const INK: Color32 = rgb(0xecebe8);
pub const DIM: Color32 = rgb(0x969ba3);
pub const FAINT: Color32 = rgb(0x666b73);
/// Buttons that matter most.
pub const PAPER: Color32 = rgb(0xf0ede6);
pub const DARK: Color32 = rgb(0x17181a);
pub const GREEN: Color32 = rgb(0x5fc98d);
pub const RED: Color32 = rgb(0xe8574c);
pub const AMBER: Color32 = rgb(0xe5a93f);
pub const BLUE: Color32 = rgb(0x79b3e8);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Mark,
    Play,
    Stop,
    Record,
    Metronome,
    Plus,
    Minus,
    Close,
    Power,
    Mic,
    Wave,
    Keys,
    Search,
    Speaker,
    Stack,
    Next,
    Loop,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// The one that most people want.
    Strong,
    Plain,
    /// Only letters until the pointer comes near.
    Quiet,
}

pub struct Pen<'a> {
    pub ui: &'a mut Ui,
    pub p: Painter,
    origin: Pos2,
    /// Points of egui per point of the screen.
    pub k: f32,
    pub w: f32,
    pub h: f32,
}

impl<'a> Pen<'a> {
    /// Draws into this rectangle, which is in points of egui.
    pub fn new(ui: &'a mut Ui, area: Rect) -> Self {
        let k = 1.0 / ui.ctx().zoom_factor();
        let p = ui.painter().clone();
        Self { ui, p, origin: area.min, k, w: area.width() / k, h: area.height() / k }
    }

    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.k
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h) * self.k)
    }

    fn round(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.k).round().clamp(0.0, 255.0) as u8)
    }

    // ---- shapes ----

    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32) {
        self.p.rect_filled(self.rect(x, y, w, h), self.round(round), color);
    }

    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32) {
        self.p.rect_stroke(self.rect(x, y, w, h), self.round(round), Stroke::new(self.k, color), StrokeKind::Inside);
    }

    pub fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, color: Color32) {
        self.p.line_segment([self.at(a.0, a.1), self.at(b.0, b.1)], Stroke::new(width * self.k, color));
    }

    pub fn path(&self, points: &[(f32, f32)], width: f32, color: Color32) {
        let points: Vec<_> = points.iter().map(|q| self.at(q.0, q.1)).collect();
        self.p.add(Shape::line(points, Stroke::new(width * self.k, color)));
    }

    pub fn shape(&self, points: &[(f32, f32)], color: Color32) {
        self.p.add(Shape::convex_polygon(points.iter().map(|q| self.at(q.0, q.1)).collect(), color, Stroke::NONE));
    }

    pub fn circle(&self, x: f32, y: f32, r: f32, color: Color32) {
        self.p.circle_filled(self.at(x, y), r * self.k, color);
    }

    pub fn ring(&self, x: f32, y: f32, r: f32, width: f32, color: Color32) {
        self.p.circle_stroke(self.at(x, y), r * self.k, Stroke::new(width * self.k, color));
    }

    fn arc(&self, x: f32, y: f32, r: f32, from: f32, to: f32, width: f32, color: Color32) {
        draw::arc(&self.p, self.at(x, y), r * self.k, from, to, width * self.k, color);
    }

    // ---- letters ----

    pub fn font(&self, size: f32, medium: bool) -> FontId {
        let family = if medium { FontFamily::Name("medium".into()) } else { FontFamily::Proportional };
        FontId::new(size * self.k, family)
    }

    fn put(&self, x: f32, y: f32, al: Al, font: FontId, color: Color32, text: &str) {
        let al = [Align2::LEFT_CENTER, Align2::CENTER_CENTER, Align2::RIGHT_CENTER][al as usize];
        self.p.text(self.at(x, y), al, text, font, color);
    }

    /// `y` is the middle of the line.
    pub fn text(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        self.put(x, y, al, self.font(size, false), color, text);
    }

    pub fn medium(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        self.put(x, y, al, self.font(size, true), color, text);
    }

    pub fn light(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        self.put(x, y, al, FontId::new(size * self.k, FontFamily::Name("light".into())), color, text);
    }

    pub fn width(&self, font: FontId, text: &str) -> f32 {
        self.p.layout_no_wrap(text.into(), font, INK).size().x / self.k
    }

    /// As much of the text as fits.
    pub fn short(&self, font: &FontId, text: &str, w: f32) -> String {
        if self.width(font.clone(), text) <= w {
            return text.into();
        }
        let mut short: String = text.into();
        while short.pop().is_some() {
            let shown = format!("{}…", short.trim_end());
            if self.width(font.clone(), &shown) <= w {
                return shown;
            }
        }
        String::new()
    }

    /// Text of several lines from the top left corner. Returns its height.
    #[expect(clippy::too_many_arguments, reason = "a place, a width, a style and a text")]
    pub fn para(&self, x: f32, y: f32, w: f32, size: f32, color: Color32, text: &str, lines: usize) -> f32 {
        self.para_in(x, y, w, self.font(size, false), color, text, lines)
    }

    #[expect(clippy::too_many_arguments, reason = "a place, a width, a style and a text")]
    pub fn para_in(&self, x: f32, y: f32, w: f32, font: FontId, color: Color32, text: &str, lines: usize) -> f32 {
        let size = font.size;
        let mut job = LayoutJob::simple(text.into(), font, color, w * self.k);
        job.wrap.max_rows = lines;
        for s in &mut job.sections {
            s.format.line_height = Some(size * 1.42);
        }
        let galley = self.p.layout_job(job);
        let height = galley.size().y / self.k;
        self.p.add(TextShape::new(self.at(x, y), galley, color));
        height
    }

    // ---- controls ----

    pub fn touch(&mut self, name: impl std::hash::Hash + std::fmt::Debug, rect: Rect, sense: Sense) -> Response {
        let id = self.ui.scope_id().with(("app", name));
        self.ui.interact(rect, id, sense)
    }

    pub fn click(&mut self, name: impl std::hash::Hash + std::fmt::Debug, x: f32, y: f32, w: f32, h: f32) -> Response {
        self.touch(name, self.rect(x, y, w, h), Sense::click()).on_hover_cursor(CursorIcon::PointingHand)
    }

    /// Width of a button with this text.
    pub fn button_width(&self, text: &str) -> f32 {
        self.width(self.font(13.0, true), text) + 28.0
    }

    pub fn button(&mut self, text: &str, look: Look, x: f32, y: f32, w: f32, h: f32) -> Response {
        let r = self.click(("button", text, x as i32, y as i32), x, y, w, h);
        r.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, text));
        let near = r.hovered();
        let (fill, ink) = match look {
            Look::Strong => (if near { Color32::WHITE } else { PAPER }, DARK),
            Look::Plain => (if near { between(RAISED, INK, 0.12) } else { RAISED }, INK),
            Look::Quiet => (if near { RAISED } else { Color32::TRANSPARENT }, if near { INK } else { DIM }),
        };
        self.fill(x, y, w, h, 6.0, fill);
        self.medium(x + w / 2.0, y + h / 2.0, 13.0, Al::Mid, ink, text);
        r
    }

    /// A small switch. True if it was clicked.
    pub fn toggle(&mut self, name: &str, x: f32, y: f32, on: bool) -> bool {
        let r = self.click(("toggle", name), x, y, 34.0, 20.0);
        r.widget_info(|| eframe::egui::WidgetInfo::selected(eframe::egui::Role::CheckBox, true, on, name));
        self.fill(
            x,
            y,
            34.0,
            20.0,
            10.0,
            if on {
                GREEN
            } else if r.hovered() {
                between(RAISED, INK, 0.15)
            } else {
                RAISED
            },
        );
        self.circle(x + if on { 24.0 } else { 10.0 }, y + 10.0, 7.0, if on { Color32::WHITE } else { DIM });
        r.clicked()
    }

    /// Choices side by side. Returns the one that was clicked.
    pub fn choice(&mut self, name: &str, names: &[&str], now: Option<usize>, x: f32, y: f32, w: f32, h: f32) -> Option<usize> {
        self.fill(x, y, w, h, 7.0, BACK);
        self.frame(x, y, w, h, 7.0, LINE);
        // Everyone gets the same space around its word, so that long words are not squeezed.
        let words: Vec<f32> = names.iter().map(|n| self.width(self.font(12.5, true), n)).collect();
        let spare = (w - 6.0 - words.iter().sum::<f32>()) / names.len() as f32;
        let (mut clicked, mut next) = (None, x + 3.0);
        for (k, text) in names.iter().enumerate() {
            let (at, each) = (next, words[k] + spare);
            next += each;
            let r = self.click((name, k), at, y + 3.0, each, h - 6.0);
            r.widget_info(|| eframe::egui::WidgetInfo::selected(eframe::egui::Role::RadioButton, true, now == Some(k), *text));
            if now == Some(k) {
                self.fill(at, y + 3.0, each, h - 6.0, 5.0, between(RAISED, INK, 0.08));
            }
            self.medium(at + each / 2.0, y + h / 2.0, 12.5, Al::Mid, if now == Some(k) || r.hovered() { INK } else { DIM }, text);
            if r.clicked() {
                clicked = Some(k);
            }
        }
        clicked
    }

    /// A slider for values from 0 to 1. Returns the new value while it moves.
    pub fn slider(&mut self, name: &str, x: f32, y: f32, w: f32, value: f32, start: f32) -> Option<f32> {
        let r = self
            .touch(("slider", name), self.rect(x - 6.0, y - 11.0, w + 12.0, 22.0), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        let mut new = None;
        if r.double_clicked() {
            new = Some(start);
        } else if (r.dragged() || r.clicked())
            && let Some(at) = r.interact_pointer_pos()
        {
            new = Some((((at.x - self.origin.x) / self.k - x) / w).clamp(0.0, 1.0));
        } else if r.hovered() {
            let wheel = self.ui.input(|i| i.smooth_scroll_delta.y) / 50.0;
            if wheel != 0.0 {
                new = Some((value + wheel * 0.03).clamp(0.0, 1.0));
            }
        }
        let shown = new.unwrap_or(value);
        self.fill(x, y - 2.0, w, 4.0, 2.0, RAISED);
        self.fill(x, y - 2.0, w * shown, 4.0, 2.0, if r.hovered() || r.dragged() { INK } else { DIM });
        self.circle(x + w * shown, y, if r.hovered() || r.dragged() { 7.0 } else { 6.0 }, INK);
        new
    }

    /// Loudness from left to right. `level` is a factor, 1 is the most that fits.
    pub fn meter(&self, x: f32, y: f32, w: f32, h: f32, level: f32) {
        self.fill(x, y, w, h, h / 2.0, RAISED);
        let t = place(level);
        if t > 0.0 {
            let color = if level >= 0.98 {
                RED
            } else if level > 0.7 {
                AMBER
            } else {
                GREEN
            };
            self.fill(x, y, (w * t).max(h), h, h / 2.0, color);
        }
    }

    /// Lets something fall slowly after its last peak.
    pub fn falling(&self, name: impl std::hash::Hash + std::fmt::Debug, now: f32) -> f32 {
        let id = eframe::egui::Id::unique(("app falling", name));
        let dt = self.ui.input(|i| i.stable_dt).min(0.1);
        let old: f32 = self.ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
        let new = now.max(old * (-dt * 6.0).exp());
        self.ui.data_mut(|d| d.insert_temp(id, new));
        // A meter that shows something goes on moving, a dark one lets the window rest.
        if new > 1e-3 {
            self.ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }
        new
    }

    pub fn icon(&self, icon: Icon, x: f32, y: f32, s: f32, c: Color32) {
        let at = |a: f32, b: f32| (x + a * s, y + b * s);
        let w = (s * 0.16).max(1.2);
        match icon {
            Icon::Mark => {
                // Two strokes of a W, like a wave.
                let points: Vec<_> = (0..=40)
                    .map(|k| {
                        let t = k as f32 / 40.0;
                        at(t * 2.0 - 1.0, 0.72 * -(t * std::f32::consts::TAU * 1.0 * 2.0).cos())
                    })
                    .collect();
                self.path(&points, s * 0.3, c);
            }
            Icon::Play => self.shape(&[at(-0.6, -0.85), at(0.9, 0.0), at(-0.6, 0.85)], c),
            Icon::Stop => self.fill(x - s * 0.7, y - s * 0.7, s * 1.4, s * 1.4, s * 0.2, c),
            Icon::Record => self.circle(x, y, s * 0.82, c),
            Icon::Metronome => {
                self.path(&[at(-0.7, 0.9), at(-0.3, -0.9), at(0.3, -0.9), at(0.7, 0.9), at(-0.7, 0.9), at(-0.6, 0.45)], w, c);
                self.line(at(0.0, 0.4), at(0.75, -0.65), w, c);
            }
            Icon::Plus | Icon::Minus => {
                self.line(at(-0.8, 0.0), at(0.8, 0.0), w, c);
                if icon == Icon::Plus {
                    self.line(at(0.0, -0.8), at(0.0, 0.8), w, c);
                }
            }
            Icon::Close => {
                self.line(at(-0.6, -0.6), at(0.6, 0.6), w, c);
                self.line(at(0.6, -0.6), at(-0.6, 0.6), w, c);
            }
            Icon::Power => {
                self.arc(x, y, s * 0.8, -0.13, 0.63, w, c);
                self.line(at(0.0, -1.0), at(0.0, -0.1), w, c);
            }
            Icon::Mic => {
                self.fill(x - s * 0.35, y - s, s * 0.7, s * 1.25, s * 0.35, c);
                self.arc(x, y - s * 0.1, s * 0.7, 0.0, 0.5, w, c);
                self.line(at(0.0, 0.6), at(0.0, 1.0), w, c);
            }
            Icon::Wave => {
                for (k, h) in [0.25, 0.7, 1.0, 0.45, 0.8, 0.3].into_iter().enumerate() {
                    let a = -1.0 + k as f32 * 0.4;
                    self.line(at(a, -h), at(a, h), w * 1.1, c);
                }
            }
            Icon::Keys => {
                self.frame(x - s, y - s * 0.7, 2.0 * s, 1.4 * s, s * 0.15, c);
                for k in [-0.33, 0.33] {
                    self.line(at(k, 0.1), at(k, 0.7), w * 0.8, c);
                    self.fill(x + (k - 0.16) * s, y - s * 0.7, s * 0.32, s * 0.85, 0.0, c);
                }
            }
            Icon::Search => {
                self.ring(x - s * 0.15, y - s * 0.15, s * 0.62, w, c);
                self.line(at(0.32, 0.32), at(0.85, 0.85), w, c);
            }
            Icon::Speaker => {
                self.shape(&[at(-0.9, -0.35), at(-0.45, -0.35), at(0.05, -0.8), at(0.05, 0.8), at(-0.45, 0.35), at(-0.9, 0.35)], c);
                self.arc(x + s * 0.1, y, s * 0.45, -0.14, 0.14, w, c);
                self.arc(x + s * 0.1, y, s * 0.85, -0.14, 0.14, w, c);
            }
            Icon::Stack => {
                for k in [-0.65, 0.0, 0.65] {
                    self.line(at(-0.85, k), at(0.85, k), w, c);
                }
            }
            Icon::Next => self.path(&[at(-0.35, -0.7), at(0.35, 0.0), at(-0.35, 0.7)], w, c),
            Icon::Loop => {
                self.arc(x, y, s * 0.75, 0.05, 0.85, w, c);
                self.shape(&[at(0.35, -0.75), at(1.0, -0.55), at(0.5, -0.05)], c);
            }
        }
    }

    /// A round button with only a picture.
    #[expect(clippy::too_many_arguments, reason = "a place, a picture and its colours")]
    pub fn icon_button(&mut self, name: &str, icon: Icon, x: f32, y: f32, size: f32, s: f32, color: Color32, hint: &str) -> Response {
        let r = self.click(("icon", name), x - size / 2.0, y - size / 2.0, size, size);
        r.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, hint));
        if r.hovered() {
            self.fill(x - size / 2.0, y - size / 2.0, size, size, 6.0, RAISED);
        }
        self.icon(icon, x, y, s, if r.hovered() { between(color, Color32::WHITE, 0.25) } else { color });
        r.on_hover_text(hint)
    }
}

/// Place of a loudness on a meter that covers 60 dB.
pub fn place(level: f32) -> f32 {
    (1.0 + 20.0 * level.max(1e-6).log10() / 60.0).clamp(0.0, 1.0)
}

/// Letters that can be read on this colour.
pub fn on(color: Color32) -> Color32 {
    if wright_core::ui::light(color) > 0.5 { DARK } else { Color32::WHITE }
}

pub fn faded(c: Color32, a: f32) -> Color32 {
    clear(c, a)
}

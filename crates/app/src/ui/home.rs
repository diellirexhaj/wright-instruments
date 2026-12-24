//! The gallery of all plugins.

use super::pen::{BACK, DARK, DIM, FAINT, INK, Icon, LINE, Look, PANEL, PAPER, Pen, faded, on};
use super::thumbs::Thumbs;
use crate::catalog;
use crate::desk::Desk;
use eframe::egui::{
    Color32, CornerRadius, CursorIcon, FontId, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, epaint::RectShape, pos2, vec2,
};
use wright_core::ui::{Al, Face, between, clear, draw, light, shade};
use wright_core::{Family, Spec};

const EDGE: f32 = 40.0;
const GAP: f32 = 18.0;

#[derive(Default)]
pub struct Home {
    pub search: String,
    /// None shows both.
    pub only: Option<Family>,
}

enum Wish {
    Play(&'static Spec),
    Add(&'static Spec),
}

impl Home {
    pub fn show(&mut self, ui: &mut Ui, area: Rect, desk: &mut Desk, thumbs: &Thumbs) {
        let mut wish = None;
        {
            let mut pen = Pen::new(ui, area);
            let w = pen.w;
            pen.fill(0.0, 0.0, w, pen.h, 0.0, BACK);
            pen.light(EDGE, 44.0, 30.0, Al::Left, INK, "What do you want to play?");
            let count = |f| catalog::all().filter(|s| s.family == f).count();
            let hint = format!(
                "{} instruments and {} effects. An instrument starts the chain, effects follow it.",
                count(Family::Instrument),
                count(Family::Effect)
            );
            pen.text(EDGE, 74.0, 13.0, Al::Left, DIM, &hint);
            // Search and filter, on the right.
            let field = (230.0f32).min(w - 2.0 * EDGE);
            let x = w - EDGE - field;
            pen.fill(x, 34.0, field, 34.0, 8.0, PANEL);
            pen.icon(Icon::Search, x + 18.0, 51.0, 7.0, DIM);
            let edit = TextEdit::singleline(&mut self.search)
                .id(eframe::egui::Id::unique("search the gallery"))
                .font(FontId::proportional(13.5))
                .hint_text("Search")
                .frame(eframe::egui::Frame::NONE)
                .text_color(INK);
            let place = pen.rect(x + 34.0, 42.0, field - 60.0, 20.0);
            let r = pen.ui.put(place, edit);
            pen.frame(x, 34.0, field, 34.0, 8.0, if r.has_focus() { DIM } else { LINE });
            if !self.search.is_empty()
                && pen.icon_button("clear search", Icon::Close, x + field - 17.0, 51.0, 24.0, 6.0, DIM, "Show all").clicked()
            {
                self.search.clear();
            }
            if w > 860.0 {
                let now = match self.only {
                    None => 0,
                    Some(Family::Instrument) => 1,
                    Some(Family::Effect) => 2,
                };
                if let Some(k) = pen.choice("only", &["All", "Instruments", "Effects"], Some(now), x - 286.0, 34.0, 270.0, 34.0) {
                    self.only = [None, Some(Family::Instrument), Some(Family::Effect)][k];
                }
            }
        }
        let below = Rect::from_min_max(area.min + vec2(0.0, 100.0), area.max);
        let mut inner = ui.new_child(eframe::egui::UiBuilder::new().max_rect(below).id_salt("gallery"));
        inner.set_clip_rect(below);
        eframe::egui::ScrollArea::vertical().auto_shrink(false).show(&mut inner, |ui| {
            let w = below.width();
            let mut y = 0.0;
            let top = ui.min_rect().min;
            let mut empty = true;
            for family in [Family::Instrument, Family::Effect] {
                if self.only.is_some_and(|f| f != family) {
                    continue;
                }
                let groups = catalog::search(family, &self.search);
                if groups.is_empty() {
                    continue;
                }
                empty = false;
                y = section(ui, top, w, y, family, &groups, desk, thumbs, &mut wish);
            }
            if empty {
                let mut pen = Pen::new(ui, Rect::from_min_size(top, below.size()));
                pen.light(w / 2.0, 120.0, 22.0, Al::Mid, INK, "Nothing found");
                pen.text(w / 2.0, 150.0, 13.0, Al::Mid, DIM, "Try another word: every word is looked for in names and descriptions.");
                if pen.button("Show all", Look::Plain, w / 2.0 - 50.0, 176.0, 100.0, 32.0).clicked() {
                    *self = Self::default();
                }
            }
            ui.allocate_rect(Rect::from_min_size(top, vec2(w, (y + 40.0).max(1.0))), Sense::hover());
        });
        // A soft edge where the cards go below the title.
        draw::down(ui.painter(), Rect::from_min_size(below.min, vec2(below.width() - 14.0, 14.0)), BACK, clear(BACK, 0.0));
        match wish {
            Some(Wish::Play(spec)) => desk.choose(spec),
            Some(Wish::Add(spec)) => desk.add(spec),
            None => {}
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "a place and what is shown there")]
fn section(
    ui: &mut Ui,
    top: eframe::egui::Pos2,
    w: f32,
    mut y: f32,
    family: Family,
    groups: &[(&catalog::Group, Vec<&'static Spec>)],
    desk: &Desk,
    thumbs: &Thumbs,
    wish: &mut Option<Wish>,
) -> f32 {
    let instrument = family == Family::Instrument;
    let (least, foot) = if instrument { (264.0, 78.0) } else { (206.0, 74.0) };
    let inside = w - 2.0 * EDGE;
    let cols = (((inside + GAP) / (least + GAP)) as usize).max(1);
    let card = (inside - GAP * (cols - 1) as f32) / cols as f32;
    let height = (card * 0.54).round() + foot;
    let mut pen = Pen::new(ui, Rect::from_min_size(top, vec2(w, 1.0)));
    y += 18.0;
    let title = if instrument { "Instruments" } else { "Effects" };
    pen.icon(if instrument { Icon::Keys } else { Icon::Wave }, EDGE + 9.0, y + 14.0, 9.0, PAPER);
    pen.medium(EDGE + 30.0, y + 14.0, 19.0, Al::Left, INK, title);
    let tw = pen.width(pen.font(19.0, true), title);
    pen.line((EDGE + 48.0 + tw, y + 15.0), (w - EDGE, y + 15.0), 1.0, LINE);
    y += 34.0;
    for (group, specs) in groups {
        y += 12.0;
        pen.medium(EDGE, y + 9.0, 13.5, Al::Left, INK, group.name);
        let gw = pen.width(pen.font(13.5, true), group.name);
        pen.text(EDGE + gw + 12.0, y + 9.0, 12.5, Al::Left, FAINT, group.about);
        y += 28.0;
        for (k, spec) in specs.iter().enumerate() {
            let (x, cy) = (EDGE + (k % cols) as f32 * (card + GAP), y + (k / cols) as f32 * (height + GAP));
            let rect = pen.rect(x, cy, card, height);
            // Cards that nobody sees cost nothing.
            if !pen.ui.is_rect_visible(rect.expand(30.0)) {
                continue;
            }
            paint_card(&mut pen, spec, x, cy, card, height, height - foot, desk.has(spec), thumbs, wish);
        }
        y += specs.len().div_ceil(cols) as f32 * (height + GAP);
    }
    y + 6.0
}

#[expect(clippy::too_many_arguments, reason = "a place and what is shown there")]
fn paint_card(
    pen: &mut Pen,
    spec: &'static Spec,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    image: f32,
    used: bool,
    thumbs: &Thumbs,
    wish: &mut Option<Wish>,
) {
    let th = &spec.theme;
    let round = 10.0;
    let r = pen.click(("card", spec.id), x, y, w, h);
    r.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, format!("{}: {}", spec.name, spec.tagline)));
    let near = pen.ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), 0.12);
    let y = y - 3.0 * near;
    let rect = pen.rect(x, y, w, h);
    draw::shadow(&pen.p, rect.translate(vec2(0.0, 5.0)), round, 10.0 + 8.0 * near, Color32::from_black_alpha(90));
    let foot = if th.is_dark() { shade(th.panel, -0.12) } else { th.panel };
    pen.fill(x, y, w, h, round, foot);

    // The upper part is a piece of the plugin itself.
    let top = pen.rect(x, y, w, image);
    let corners = CornerRadius { nw: round as u8, ne: round as u8, sw: 0, se: 0 };
    if let Some(picture) = thumbs.get(spec.id) {
        let have = picture.size_vec2();
        let (want, is) = (w / image, have.x / have.y);
        // Fills the place without bending anything.
        let (u, v) = if is > want { (want / is, 1.0) } else { (1.0, is / want) };
        let uv = Rect::from_min_max(pos2((1.0 - u) / 2.0, 0.0), pos2((1.0 + u) / 2.0, v));
        pen.p.add(Shape::Rect(RectShape::filled(top, corners, Color32::WHITE).with_texture(picture.id(), uv)));
    } else {
        pen.p.rect_filled(top, corners, th.back);
        hint(pen, spec, x, y, w, image);
    }
    pen.line((x + 1.0, y + image), (x + w - 1.0, y + image), 1.0, th.line);

    let (tx, wide) = (x + 15.0, w - 30.0);
    let large = if spec.family == Family::Instrument { 19.0 } else { 16.5 };
    let base = y + image + 22.0;
    if th.title == Face::Pixel {
        let size = 14.0f32.min(wide / draw::dots_width(spec.name, 1.0));
        draw::dots(&pen.p, pen.at(tx, base - size / 2.0), size, th.ink, spec.name);
    } else {
        let full = pen.width(th.title.font(large), spec.name);
        let font = th.title.font(large * (wide / full).min(1.0));
        pen.p.text(pen.at(tx, base), eframe::egui::Align2::LEFT_CENTER, spec.name, font, th.ink);
    }
    // The words have to be readable on every card, whatever the plugin does.
    let quiet = between(th.dim, th.ink, 0.25);
    let small = if spec.family == Family::Instrument { 12.0 } else { 11.5 };
    pen.para(tx, base + 13.0, wide, small, quiet, spec.tagline, 2);

    if used {
        let c = pen.at(x + w - 18.0, base);
        pen.p.circle_filled(c, 4.0, th.accent);
        draw::glow(&pen.p, c, 11.0, clear(th.accent, 0.5));
    }
    let edge = if near > 0.0 { between(th.line, th.accent, near) } else { clear(th.line, 0.8) };
    pen.p.rect_stroke(rect, CornerRadius::same(round as u8), Stroke::new(1.0 + 0.5 * near, edge), StrokeKind::Inside);

    if near > 0.0 {
        let word = if spec.family == Family::Instrument { "Play" } else { "Add" };
        let bw = pen.width(pen.font(12.5, true), word) + 26.0;
        let (bx, by) = (x + w - bw - 10.0, y + image - 36.0);
        pen.fill(bx, by, bw, 26.0, 13.0, faded(th.accent, near));
        pen.medium(bx + bw / 2.0, by + 13.0, 12.5, Al::Mid, faded(on(th.accent), near), word);
        if spec.family == Family::Instrument && near > 0.5 {
            let lw = 62.0;
            let lx = bx - lw - 6.0;
            let layer = pen
                .click(("layer", spec.id), lx, by, lw, 26.0)
                .on_hover_text("Plays along with what is there")
                .on_hover_cursor(CursorIcon::PointingHand);
            pen.fill(lx, by, lw, 26.0, 13.0, faded(if layer.hovered() { shade(DARK, 0.2) } else { DARK }, near));
            pen.medium(lx + lw / 2.0, by + 13.0, 12.5, Al::Mid, INK, "+ Layer");
            if layer.clicked() {
                *wish = Some(Wish::Add(spec));
                return;
            }
        }
    }
    if r.clicked() {
        *wish = Some(Wish::Play(spec));
    }
}

/// A simple drawing in the style of a plugin, until its picture is ready.
fn hint(pen: &Pen, spec: &Spec, x: f32, y: f32, w: f32, h: f32) {
    let th = &spec.theme;
    let clip = pen.p.with_clip_rect(pen.rect(x + 4.0, y + 4.0, w - 8.0, h - 4.0));
    draw::surface(&clip, pen.rect(x + 4.0, y + 4.0, w - 8.0, h - 4.0), th.surface, th.back, 1.0);
    let knobs = |y: f32, r: f32| {
        for k in 0..3 {
            let c = pen.at(x + w * (0.25 + 0.25 * k as f32), y);
            draw::disc(&clip, c, r, |_, t| shade(th.cap, 0.18 - 0.3 * t));
            let turn = 0.375 + 0.75 * [0.35, 0.62, 0.5][k];
            draw::arc(&clip, c, r + 5.0, 0.375, turn, 2.5, th.accent);
            let end = draw::around(c, r * 0.85, turn * std::f32::consts::TAU);
            let start = draw::around(c, r * 0.35, turn * std::f32::consts::TAU);
            clip.line_segment([start, end], Stroke::new(2.0, if light(th.cap) > 0.5 { DARK } else { INK }));
        }
    };
    if spec.family == Family::Instrument {
        knobs(y + h * 0.33, h * 0.11);
        let (kw, ky) = ((w - 40.0) / 14.0, y + h * 0.6);
        for k in 0..14 {
            clip.rect_filled(pen.rect(x + 20.0 + k as f32 * kw, ky, kw - 1.0, h), 2.0, Color32::from_gray(228));
        }
        for k in [0, 1, 3, 4, 5, 7, 8, 10, 11, 12] {
            clip.rect_filled(pen.rect(x + 20.0 + (k as f32 + 0.68) * kw, ky, kw * 0.6, h * 0.24), 2.0, Color32::from_gray(24));
        }
    } else {
        knobs(y + h * 0.5, h * 0.17);
    }
}

//! The surface a plugin's face is painted on, with everything one can put there. All places are
//! given in the plugin's own units, from the top left corner of the page.

use super::draw::{self, arc, around, disc, glow};
use super::light::{self, tone};
use super::motion::Glide;
use super::theme::{Face, Knob, Surface, Theme, between, clear, light as bright, rgb, shade};
use crate::common::{C, SOURCES};
use crate::def::{Def, Kind};
use crate::engine::Spec;
use crate::shared::Shared;
use egui::{
    Align2, Color32, CursorIcon, FontId, Id, Key, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;
use wright_dsp::to_db;

/// Way to the parameters, which belong to the host.
pub trait Link {
    fn norm(&self, i: usize) -> f32;
    fn begin(&mut self, i: usize);
    fn set(&mut self, i: usize, norm: f32);
    fn end(&mut self, i: usize);
    /// Asks for another size of the window, 1 is the natural one.
    fn resize(&mut self, _scale: f32) {}
}

/// What the window remembers between two frames.
#[derive(Default)]
pub struct Memory {
    /// Free for the faces: what is selected, what is shown.
    pub nums: HashMap<&'static str, f32>,
    pub falling: HashMap<Id, f32>,
    /// The parameter somebody types a value for.
    pub typing: Option<(usize, String)>,
    /// Set as soon as something was changed by hand, for the history.
    pub touched: bool,
    pub hold: Option<usize>,
    /// Values on their way, see [`Panel::smooth`].
    pub(super) glides: HashMap<Id, Glide>,
    /// Something has not come to rest in this frame.
    pub(super) moving: bool,
    /// Seconds since the last frame: real ones, and those of the clock that rests.
    pub(super) pause: f32,
    pub(super) step: f32,
    /// The probes while the window rests.
    pub(super) frozen: Option<Vec<f32>>,
    pub(super) level: f32,
    pub(super) level_at: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Al {
    Left,
    Mid,
    Right,
}

pub struct Panel<'a> {
    pub ui: &'a mut Ui,
    pub p: Painter,
    pub origin: Pos2,
    pub size: Vec2,
    pub th: Theme,
    pub spec: &'static Spec,
    pub defs: &'a [Def],
    pub shared: &'a Shared,
    pub link: &'a mut dyn Link,
    pub mem: &'a mut Memory,
    /// Seconds, for things that move by themselves. This clock stands still while the window
    /// rests: no sound and no mouse for some seconds.
    pub time: f64,
}

const SWEEP: (f32, f32) = (0.375, 1.125);

/// How much things stand out in this style: 0 is printed on paper, 1 is a device one can touch.
pub(super) fn relief(th: &Theme) -> f32 {
    if th.text == Face::Pixel {
        return 0.0;
    }
    let dark = th.is_dark();
    match th.surface {
        Surface::Flat => {
            if dark {
                0.55
            } else {
                0.22
            }
        }
        Surface::Paper | Surface::Checker => {
            if dark {
                0.45
            } else {
                0.30
            }
        }
        // A drawing.
        Surface::Grid => 0.12,
        Surface::Sheen | Surface::Stars => {
            if dark {
                0.65
            } else {
                0.40
            }
        }
        _ => 1.0,
    }
}

impl Panel<'_> {
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y)
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h))
    }

    /// The value of a parameter as the sound gets it, without movement.
    pub fn v(&self, p: impl Into<usize>) -> f32 {
        let i = p.into();
        self.defs[i].plain(self.norm(i), self.defs.len())
    }

    pub fn norm(&self, p: impl Into<usize>) -> f32 {
        let i = p.into();
        let over = self.shared.over[i].get();
        if over.is_nan() { self.link.norm(i) } else { over }
    }

    pub fn on(&self, p: impl Into<usize>) -> bool {
        self.v(p) > 0.5
    }

    pub fn pick_of(&self, p: impl Into<usize>) -> usize {
        self.v(p) as usize
    }

    pub fn common(&self, c: C) -> usize {
        self.spec.defs.len() + c as usize
    }

    pub fn set(&mut self, p: impl Into<usize>, plain: f32) {
        let i = p.into();
        let norm = self.defs[i].norm(plain, self.defs.len());
        self.set_norm(i, norm);
    }

    /// One step that is over at once.
    pub fn set_norm(&mut self, i: usize, norm: f32) {
        self.shared.over[i].set(f32::NAN);
        self.link.begin(i);
        self.link.set(i, norm);
        self.link.end(i);
        self.mem.touched = true;
    }

    fn drag_norm(&mut self, i: usize, norm: f32, r: &Response) {
        if r.drag_started() || self.mem.hold != Some(i) {
            if let Some(old) = self.mem.hold.replace(i) {
                self.link.end(old);
            }
            self.link.begin(i);
        }
        self.shared.over[i].set(f32::NAN);
        self.link.set(i, norm.clamp(0.0, 1.0));
    }

    pub fn probe(&self, i: usize) -> f32 {
        match &self.mem.frozen {
            Some(all) => all[i],
            None => self.shared.probe[i].get(),
        }
    }

    pub fn num(&self, name: &'static str) -> f32 {
        self.mem.nums.get(name).copied().unwrap_or(0.0)
    }

    pub fn set_num(&mut self, name: &'static str, x: f32) {
        self.mem.nums.insert(name, x);
    }

    // ---- painting ----

    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32) {
        self.p.rect_filled(self.rect(x, y, w, h), round, color);
    }

    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, round: f32, width: f32, color: Color32) {
        self.p.rect_stroke(self.rect(x, y, w, h), round, Stroke::new(width, color), StrokeKind::Inside);
    }

    pub fn grad(&self, x: f32, y: f32, w: f32, h: f32, round: f32, top: Color32, bottom: Color32) {
        draw::soft_box(&self.p, self.rect(x, y, w, h), round, top, bottom);
    }

    pub fn surface(&self, x: f32, y: f32, w: f32, h: f32, kind: Surface, color: Color32) {
        draw::surface(&self.p, self.rect(x, y, w, h), kind, color, 1.0);
    }

    pub fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, color: Color32) {
        self.p.line_segment([self.at(a.0, a.1), self.at(b.0, b.1)], Stroke::new(width, color));
    }

    pub fn path(&self, points: &[(f32, f32)], width: f32, color: Color32) {
        let points = points.iter().map(|q| self.at(q.0, q.1)).collect();
        self.p.add(Shape::line(points, Stroke::new(width, color)));
    }

    pub fn shape(&self, points: &[(f32, f32)], color: Color32) {
        draw::polygon(&self.p, points.iter().map(|q| self.at(q.0, q.1)).collect(), color);
    }

    pub fn circle(&self, x: f32, y: f32, r: f32, color: Color32) {
        self.p.circle_filled(self.at(x, y), r, color);
    }

    pub fn ring(&self, x: f32, y: f32, r: f32, width: f32, color: Color32) {
        self.p.circle_stroke(self.at(x, y), r, Stroke::new(width, color));
    }

    pub fn glow(&self, x: f32, y: f32, r: f32, color: Color32) {
        glow(&self.p, self.at(x, y), r, color);
    }

    /// Text in any of the faces. `y` is the middle of the line.
    pub fn write(&self, face: Face, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        let at = self.at(x, y);
        if face == Face::Pixel {
            // Whole dots look sharp; the smallest is one unit.
            let size = (size * 0.86 / 7.0).max(1.0) * 7.0;
            let w = draw::dots_width(text, size);
            let left = match al {
                Al::Left => 0.0,
                Al::Mid => (w / 2.0).round(),
                Al::Right => w,
            };
            draw::dots(&self.p, at - vec2(left, (size / 2.0).round()), size, color, text);
            return;
        }
        let al = [Align2::LEFT_CENTER, Align2::CENTER_CENTER, Align2::RIGHT_CENTER][al as usize];
        self.p.text(at, al, text, face.font(size), color);
    }

    pub fn text(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        self.write(self.th.text, x, y, size, al, color, text);
    }

    pub fn title(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        self.write(self.th.title, x, y, size, al, color, text);
    }

    /// A box for controls that belong together, with its name.
    pub fn group(&self, x: f32, y: f32, w: f32, h: f32, name: &str) {
        let th = self.th;
        if th.text == Face::Pixel {
            self.fill(x, y, w, h, 0.0, th.panel);
            self.frame(x, y, w, h, 0.0, 2.0, th.line);
        } else {
            let (r, d) = (self.rect(x, y, w, h), relief(&th));
            if d > 0.15 {
                light::shadow(&self.p, r, th.round, 2.0 + 3.0 * d, if th.is_dark() { 0.18 + 0.27 * d } else { 0.07 + 0.16 * d });
            }
            self.grad(x, y, w, h, th.round, shade(th.panel, 0.035 + 0.03 * d), shade(th.panel, -0.03 - 0.03 * d));
            self.frame(x, y, w, h, th.round, 1.0, th.line);
            if d > 0.15 {
                light::rim(&self.p, r, th.round, 1.2, 0.05 + 0.16 * d);
            }
        }
        if !name.is_empty() {
            self.title(x + 14.0, y + 17.0, 13.0, Al::Left, th.accent, name);
        }
    }

    /// A display: dark glass with a thin edge.
    pub fn glass(&self, x: f32, y: f32, w: f32, h: f32) {
        let th = self.th;
        let round = if th.text == Face::Pixel { 0.0 } else { th.round.min(8.0) };
        self.grad(x, y, w, h, round, shade(th.glass, if bright(th.glass) > 0.5 { -0.03 } else { -0.25 }), th.glass);
        let (r, d) = (self.rect(x, y, w, h), relief(&th));
        if d > 0.15 {
            // It lies deeper than the panel.
            light::inner_shadow(&self.p, r, round, 5.0 + 5.0 * d, if bright(th.glass) > 0.5 { 0.16 } else { 0.5 } * (0.5 + 0.5 * d));
        }
        self.frame(x, y, w, h, round, 1.0, clear(between(th.line, Color32::BLACK, 0.4), 0.9));
        if d > 0.15 {
            light::rim(&self.p, r.expand(1.0), round + 1.0, 1.0, -0.22 * d);
        }
    }

    pub fn screw(&self, x: f32, y: f32, r: f32) {
        let c = self.at(x, y);
        light::shadow_round(&self.p, c, r, r * 0.5, 0.4);
        disc(&self.p, c, r, |a, t| shade(rgb(0x9a9ea3), 0.35 * (a * std::f32::consts::TAU * 2.0 + 0.6).cos() - 0.25 * t));
        let turn = (x * 0.13 + y * 0.07).fract();
        let d = around(Pos2::ZERO, r * 0.72, turn * std::f32::consts::TAU).to_vec2();
        self.p.line_segment([c - d, c + d], Stroke::new(r * 0.3, rgb(0x2b2d30)));
        light::rim_round(&self.p, c, r, r * 0.35, 0.5);
    }

    pub fn led(&self, x: f32, y: f32, r: f32, color: Color32, bright: f32) {
        let b = bright.clamp(0.0, 1.0);
        if b > 0.02 {
            self.glow(x, y, r * 3.6, clear(color, 0.55 * b));
        }
        self.circle(x, y, r + 1.0, Color32::from_black_alpha(130));
        self.circle(x, y, r, between(between(color, Color32::BLACK, 0.78), shade(color, 0.25), b));
        self.circle(x - r * 0.3, y - r * 0.3, r * 0.3, clear(Color32::WHITE, 0.2 + 0.5 * b));
    }

    // ---- controls ----

    pub fn touch(&mut self, name: impl std::hash::Hash + std::fmt::Debug, rect: Rect, sense: Sense) -> Response {
        let id = self.ui.scope_id().with(name);
        self.ui.interact(rect, id, sense)
    }

    /// How far the wheel was turned in this frame, 1 for a notch.
    fn notches(&self) -> f32 {
        self.ui.input(|i| {
            i.events
                .iter()
                .map(|e| match e {
                    egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, .. } => (delta.x + delta.y) / 50.0,
                    egui::Event::MouseWheel { delta, .. } => delta.x + delta.y,
                    _ => 0.0,
                })
                .sum()
        })
    }

    /// The shared behaviour of everything that turns or slides: dragging, wheel, double click,
    /// typing, and the menu. Returns the value from 0 to 1 and whether the mouse is on it.
    fn control(&mut self, i: usize, rect: Rect, along: Vec2, travel: f32) -> (f32, bool) {
        let r = self.touch(("control", i), rect, Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let mut n = self.norm(i);
        let steps = self.defs[i].steps(self.defs.len());
        if r.dragged() {
            let fine = self.ui.input(|k| k.modifiers.shift);
            let d = r.drag_delta();
            let moved = (d.x * along.x + d.y * along.y) / travel * if fine { 0.12 } else { 1.0 };
            // Steps need the way in between, which the host would round away.
            let key = r.id.with("raw");
            let raw = if r.drag_started() { n } else { self.ui.data(|m| m.get_temp(key)).unwrap_or(n) } + moved;
            let raw = raw.clamp(-0.02, 1.02);
            self.ui.data_mut(|m| m.insert_temp(key, raw));
            n = raw.clamp(0.0, 1.0);
            if steps > 0 {
                n = (n * steps as f32).round() / steps as f32;
            }
            self.drag_norm(i, n, &r);
        }
        if r.drag_stopped() && self.mem.hold == Some(i) {
            self.mem.hold = None;
            self.link.end(i);
            self.mem.touched = true;
        }
        let near = r.hovered() || r.dragged();
        if r.hovered() {
            let wheel = self.notches();
            if wheel != 0.0 {
                let fine = self.ui.input(|k| k.modifiers.shift);
                let by = if steps > 0 { wheel.signum() / steps as f32 } else { wheel * if fine { 0.004 } else { 0.025 } };
                n = (n + by).clamp(0.0, 1.0);
                self.set_norm(i, n);
            }
        }
        if r.double_clicked() {
            let d = self.defs[i].norm(self.defs[i].default(), self.defs.len());
            self.set_norm(i, d);
            n = d;
        } else if r.clicked() && self.ui.input(|k| k.modifiers.command) {
            self.mem.typing = Some((i, String::new()));
        }
        self.menu(i, &r);
        (n, near)
    }

    /// Right click: what else one can do with a control.
    fn menu(&mut self, i: usize, r: &Response) {
        let def = self.defs[i];
        let now = def.text(self.v(i), self.defs);
        let (mut reset, mut typing, mut learn, mut forget, mut connect) = (false, false, false, false, None);
        r.context_menu(|ui| {
            ui.set_min_width(170.0);
            ui.label(egui::RichText::new(format!("{}: {now}", def.name)).strong());
            ui.separator();
            typing = ui.button("Type a value").clicked();
            reset = ui.button("Default").clicked();
            learn = ui.button("Learn MIDI controller").clicked();
            forget = ui.button("Forget MIDI controller").clicked();
            if def.is_num() {
                ui.menu_button("Move with", |ui| {
                    for (k, s) in SOURCES.iter().enumerate().skip(1) {
                        if ui.button(*s).clicked() {
                            connect = Some(k);
                            ui.close();
                        }
                    }
                });
            }
            if typing || reset || learn || forget || connect.is_some() {
                ui.close();
            }
        });
        if reset {
            let d = def.norm(def.default(), self.defs.len());
            self.set_norm(i, d);
        }
        if typing {
            self.mem.typing = Some((i, String::new()));
        }
        if learn {
            self.shared.learning.store(i as i32, Relaxed);
            self.shared.say(format!("Move a controller for {}", def.name));
        }
        if forget {
            self.shared.learning.store(-1, Relaxed);
            self.shared.over[i].set(f32::NAN);
            let mut map = self.shared.array("cc").unwrap_or_else(|| vec![-1.0; 128]);
            map.iter_mut().filter(|m| **m == i as f32).for_each(|m| *m = -1.0);
            self.shared.set_array("cc", map);
        }
        if let Some(source) = connect {
            self.connect(source, i, 0.25);
        }
    }

    /// Uses a free connection of the movement page, or the last one.
    pub fn connect(&mut self, source: usize, to: usize, amount: f32) {
        let first = self.common(C::M1_FROM);
        let slot = (0..crate::common::CONNECTIONS)
            .find(|k| {
                self.pick_of(first + 3 * k) == 0 || (self.pick_of(first + 3 * k) == source && self.pick_of(first + 3 * k + 1) == to + 1)
            })
            .unwrap_or(crate::common::CONNECTIONS - 1);
        self.set(first + 3 * slot, source as f32);
        self.set(first + 3 * slot + 1, to as f32 + 1.0);
        self.set(first + 3 * slot + 2, amount);
        self.shared.say(format!("{} moves {}", SOURCES[source], self.defs[to].name));
    }

    /// How far connections can move this control, for the thin line around it.
    fn moved_by(&self, i: usize) -> f32 {
        let first = self.common(C::M1_FROM);
        (0..crate::common::CONNECTIONS)
            .filter(|k| self.link.norm(first + 3 * k) > 0.0 && self.pick_of(first + 3 * k + 1) == i + 1)
            .map(|k| self.v(first + 3 * k + 2))
            .sum()
    }

    fn label(&self, i: usize, x: f32, y: f32, near: bool, al: Al) {
        let th = self.th;
        let learning = self.shared.learning.load(Relaxed) == i as i32;
        if learning {
            self.text(x, y, 11.0, al, th.second, "move a knob…");
        } else if near {
            self.text(x, y, 11.5, al, th.accent, &self.defs[i].text(self.v(i), self.defs));
        } else {
            self.text(x, y, 11.0, al, th.dim, self.defs[i].name);
        }
    }

    /// A knob with its name below; the name turns into the value while it is touched.
    pub fn knob(&mut self, p: impl Into<usize>, x: f32, y: f32, r: f32) {
        self.knob_as(self.th.knob, self.th.cap, p, x, y, r);
    }

    pub fn knob_as(&mut self, style: Knob, cap: Color32, p: impl Into<usize>, x: f32, y: f32, r: f32) {
        let i = p.into();
        let (n, near) = self.bare_knob(style, cap, i, x, y, r);
        let _ = n;
        self.label(i, x, y + r + 13.0, near, Al::Mid);
    }

    /// One of the two or three controls that matter most: a large knob with a scale, its name and
    /// always its value below. Looks right with a radius from 26 to 44; needs about `r + 38` below
    /// the middle. Everything else is as with [`Panel::knob`].
    pub fn main_knob(&mut self, p: impl Into<usize>, x: f32, y: f32, r: f32) {
        self.main_knob_as(self.th.knob, self.th.cap, p, x, y, r);
    }

    pub fn main_knob_as(&mut self, style: Knob, cap: Color32, p: impl Into<usize>, x: f32, y: f32, r: f32) {
        let (i, th) = (p.into(), self.th);
        if th.text != Face::Pixel {
            // It sits in a hollow, and a fine scale runs around it.
            let (c, d) = (self.at(x, y), relief(&th));
            if d > 0.15 {
                light::halo(&self.p, c, r * 1.08, r * 0.30, tone(-0.16 - 0.16 * d));
            }
            for k in 0..=30 {
                let a = (SWEEP.0 + k as f32 * 0.025) * std::f32::consts::TAU;
                let long = if k % 5 == 0 { 1.40 } else { 1.34 };
                let on = k as f32 / 30.0 <= self.norm(i) + 0.001;
                let c2 = if on { th.accent } else { clear(th.dim, 0.55) };
                self.p.line_segment([around(c, r * 1.27, a), around(c, r * long, a)], Stroke::new(if k % 5 == 0 { 1.5 } else { 1.0 }, c2));
            }
        }
        let (_, near) = self.bare_knob(style, cap, i, x, y, r);
        let learning = self.shared.learning.load(Relaxed) == i as i32;
        let name = if learning { "move a knob…" } else { self.defs[i].name };
        self.text(x, y + r + 17.0, 13.0, Al::Mid, if learning { th.second } else { th.ink }, name);
        let value = self.defs[i].text(self.v(i), self.defs);
        self.text(x, y + r + 32.0, 12.0, Al::Mid, if near { th.accent } else { th.dim }, &value);
    }

    /// Several knobs in a row, `step` apart.
    pub fn knobs(&mut self, all: &[usize], x: f32, y: f32, r: f32, step: f32) {
        for (k, p) in all.iter().enumerate() {
            self.knob(*p, x + k as f32 * step, y, r);
        }
    }

    /// Only the knob, without its name.
    pub fn bare_knob(&mut self, style: Knob, cap: Color32, i: usize, x: f32, y: f32, r: f32) -> (f32, bool) {
        let c = self.at(x, y);
        let (n, near) = self.control(i, Rect::from_center_size(c, Vec2::splat(r * 2.2)), vec2(0.35, -1.0), 190.0);
        let both = matches!(self.defs[i].kind, Kind::Num { min, max, .. } if min < 0.0 && (min + max).abs() < 0.01);
        let held = self.mem.hold == Some(i) || near && self.ui.input(|k| k.pointer.primary_down());
        let warm = self.warmth(("knob", i), near || held);
        self.paint_knob(style, cap, c, r, n, both, warm);
        if warm > 0.01 && style != Knob::Pixel {
            // A little light around it shows what one would turn.
            let edge = r * match style {
                Knob::Arc | Knob::Neon | Knob::Lamps | Knob::Glass => 0.76,
                Knob::Dot | Knob::Sketch => 0.94,
                _ => 1.02,
            };
            light::corona(
                &self.p,
                c,
                edge,
                r * if held { 0.55 } else { 0.42 },
                clear(self.th.accent, warm * if held { 0.62 } else { 0.38 }),
            );
        }
        let moved = self.moved_by(i);
        if moved != 0.0 {
            let a = SWEEP.0 + n * 0.75;
            let b = SWEEP.0 + (n + moved).clamp(0.0, 1.0) * 0.75;
            arc(&self.p, c, r * 1.16, a.min(b), a.max(b), 2.0, self.th.second);
        }
        (n, near)
    }

    /// 0 to 1: how much a control shows that the mouse is on it. It comes and goes quickly.
    fn warmth(&self, name: impl std::hash::Hash + std::fmt::Debug, near: bool) -> f32 {
        self.ui.ctx().animate_bool_with_time(Id::unique(("warm", name)), near, 0.12)
    }

    /// `warm` from 0 to 1 while the mouse is on it.
    fn paint_knob(&self, style: Knob, cap: Color32, c: Pos2, r: f32, n: f32, both: bool, warm: f32) {
        use std::f32::consts::TAU;
        let (p, th) = (&self.p, self.th);
        let near = warm > 0.5;
        let cap = if matches!(style, Knob::Pixel | Knob::Sketch) { cap } else { shade(cap, 0.07 * warm) };
        // Metal, bakelite and the like throw a shadow and catch the light at their edge.
        let shadow = |r: f32, strength: f32| light::shadow_round(p, c, r, r * 0.34, strength);
        let edge = |r: f32, strength: f32| light::rim_round(p, c, r, (r * 0.12).max(1.2), strength);
        let turn = SWEEP.0 + n * 0.75;
        let dir = |r: f32| around(c, r, turn * TAU);
        let side = |r: f32, w: f32| {
            [
                around(c, r, turn * TAU) + around(Pos2::ZERO, w, (turn + 0.25) * TAU).to_vec2(),
                around(c, r, turn * TAU) - around(Pos2::ZERO, w, (turn + 0.25) * TAU).to_vec2(),
            ]
        };
        let black = Color32::from_black_alpha;
        let zero = if both { SWEEP.0 + 0.375 } else { SWEEP.0 };
        let ticks = |r0: f32, r1: f32, w: f32, color: Color32| {
            for k in 0..=10 {
                let a = (SWEEP.0 + k as f32 * 0.075) * TAU;
                p.line_segment([around(c, r0, a), around(c, r1, a)], Stroke::new(w, color));
            }
        };
        // Light that lies on a round cap.
        let sheen = |r: f32, strength: f32| glow(p, c + light::FROM * r * 0.45, r * 0.62, tone(strength));
        // From the upper left, like everything.
        let light_from_above = |a: f32| Vec2::angled(a * TAU).dot(light::FROM);
        match style {
            Knob::Arc => {
                arc(p, c, r * 0.94, SWEEP.0, SWEEP.1, r * 0.13, th.line);
                arc(p, c, r * 0.94, zero.min(turn), zero.max(turn).max(zero.min(turn) + 0.004), r * 0.13, th.accent);
                if th.is_dark() {
                    glow(p, around(c, r * 0.94, turn * TAU), r * 0.3, clear(th.accent, 0.35));
                }
                shadow(r * 0.70, if th.is_dark() { 0.42 } else { 0.24 });
                disc(p, c, r * 0.72, |a, t| shade(cap, 0.12 * light_from_above(a) * t + 0.03));
                sheen(r * 0.72, 0.07);
                edge(r * 0.72, 0.30);
                p.line_segment([dir(r * 0.34), dir(r * 0.62)], Stroke::new(r * 0.09, th.ink));
            }
            Knob::Metal => {
                ticks(r * 1.08, r * 1.2, 1.0, clear(th.dim, 0.8));
                shadow(r, 0.5);
                disc(p, c, r, |a, _| shade(cap, 0.20 * light_from_above(a) - 0.14));
                // Turned metal reflects in opposite sectors.
                disc(p, c, r * 0.86, |a, t| {
                    shade(cap, 0.34 * (a * TAU * 2.0 + 0.9).cos() * (0.4 + 0.6 * t) + 0.14 + 0.10 * light_from_above(a))
                });
                p.circle_stroke(c, r * 0.86, Stroke::new(0.8, black(70)));
                edge(r, 0.45);
                edge(r * 0.86, 0.40);
                p.line_segment(
                    [dir(r * 0.3), dir(r * 0.8)],
                    Stroke::new(r * 0.12, if bright(cap) > 0.4 { rgb(0x17181a) } else { th.accent }),
                );
            }
            Knob::Studio => {
                ticks(r * 1.1, r * 1.22, 1.0, clear(th.dim, 0.8));
                shadow(r, 0.55);
                disc(p, c, r, |a, t| {
                    let rib = if (a * 16.0 + turn * 16.0).fract() < 0.5 { 0.07 } else { -0.05 };
                    shade(cap, if t > 0.8 { rib } else { 0.0 } + 0.10 * light_from_above(a))
                });
                p.circle_stroke(c, r * 0.72, Stroke::new(1.0, black(140)));
                let silver = rgb(0xb9bcc0);
                disc(p, c, r * 0.68, |a, t| shade(silver, 0.30 * (a * TAU * 2.0 + 0.7).cos() * t - 0.10 + 0.12 * light_from_above(a)));
                edge(r, 0.30);
                edge(r * 0.68, 0.55);
                p.line_segment([dir(r * 0.66), dir(r * 0.97)], Stroke::new(r * 0.10, Color32::WHITE));
                p.line_segment([dir(r * 0.32), dir(r * 0.62)], Stroke::new(r * 0.07, rgb(0x202225)));
            }
            Knob::Chicken => {
                ticks(r * 1.1, r * 1.24, 1.2, th.dim);
                shadow(r * 0.86, 0.55);
                disc(p, c, r * 0.78, |a, t| shade(cap, 0.16 * light_from_above(a) * t + 0.03));
                sheen(r * 0.78, 0.10);
                edge(r * 0.78, 0.35);
                let [a, b] = side(r * 0.1, r * 0.36);
                let [e, d] = side(r * 0.98, r * 0.09);
                let back = around(c, r * 0.72, (turn + 0.5) * TAU);
                let w = around(Pos2::ZERO, r * 0.24, (turn + 0.25) * TAU).to_vec2();
                // The pointer is a ridge: the side that looks to the light is the brighter one.
                let out = around(Pos2::ZERO, 1.0, (turn + 0.25) * TAU).to_vec2().dot(light::FROM);
                draw::polygon(p, vec![e, a, back + w, back - w, b, d], shade(cap, 0.13 - 0.12 * out));
                draw::polygon(p, vec![e, a, back + w, back], shade(cap, 0.13 + 0.12 * out));
                p.line_segment(
                    [dir(r * 0.2), dir(r * 0.94)],
                    Stroke::new(r * 0.08, if bright(cap) > 0.5 { rgb(0x222222) } else { rgb(0xf3efe2) }),
                );
            }
            Knob::Cream => {
                ticks(r * 1.12, r * 1.24, 1.0, clear(th.dim, 0.9));
                shadow(r, 0.42);
                disc(p, c, r, |a, t| {
                    let lobe = 0.05 * ((a + turn) * TAU * 12.0).cos();
                    shade(cap, if t > 0.8 { lobe } else { 0.02 } + 0.12 * light_from_above(a) * t - 0.03)
                });
                let gold = rgb(0xc9a24d);
                disc(p, c, r * 0.44, |a, t| shade(gold, 0.35 * (a * TAU * 2.0 + 0.8).cos() * t + 0.08));
                p.circle_stroke(c, r * 0.44, Stroke::new(0.8, black(90)));
                edge(r, 0.40);
                sheen(r, 0.16);
                edge(r * 0.44, 0.50);
                p.line_segment([dir(r * 0.52), dir(r * 0.94)], Stroke::new(r * 0.09, rgb(0x4a3a24)));
            }
            Knob::Neon => {
                arc(p, c, r * 0.92, SWEEP.0, SWEEP.1, r * 0.07, clear(th.accent, 0.16));
                let (a, b) = (zero.min(turn), zero.max(turn).max(zero.min(turn) + 0.004));
                arc(p, c, r * 0.92, a, b, r * 0.34, clear(th.accent, 0.12));
                arc(p, c, r * 0.92, a, b, r * 0.20, clear(th.accent, 0.25));
                arc(p, c, r * 0.92, a, b, r * 0.08, shade(th.accent, 0.35));
                shadow(r * 0.68, 0.45);
                disc(p, c, r * 0.68, |a, t| shade(cap, 0.14 * light_from_above(a) * t));
                sheen(r * 0.68, 0.06);
                edge(r * 0.68, 0.22);
                p.circle_stroke(c, r * 0.68, Stroke::new(1.0, clear(th.accent, 0.35 + 0.45 * warm)));
                glow(p, dir(r * 0.48), r * 0.26, clear(th.accent, 0.7));
                p.circle_filled(dir(r * 0.48), r * 0.07, shade(th.accent, 0.6));
            }
            Knob::Lamps => {
                for k in 0..15 {
                    let t = k as f32 / 14.0;
                    let a = SWEEP.0 + t * 0.75;
                    let on = if both { (t >= 0.5 - 0.02 && t <= n + 0.02) || (t <= 0.5 + 0.02 && t >= n - 0.02) } else { t <= n + 0.02 };
                    let at = around(c, r * 0.98, a * TAU);
                    if on {
                        glow(p, at, r * 0.26, clear(th.accent, 0.6));
                    }
                    p.circle_filled(at, r * 0.065, if on { shade(th.accent, 0.3) } else { clear(th.accent, 0.18) });
                }
                shadow(r * 0.76, 0.5);
                disc(p, c, r * 0.76, |a, t| shade(cap, 0.16 * light_from_above(a) * t));
                edge(r * 0.76, 0.35);
                // The top is a hollow for the finger.
                disc(p, c, r * 0.60, |a, t| shade(cap, -0.12 * light_from_above(a) * t + 0.03));
                p.circle_filled(dir(r * 0.44), r * 0.08, th.ink);
            }
            Knob::Pixel => {
                let u = (r / 5.0).round().max(2.0);
                let q = |x: f32, y: f32, color: Color32| {
                    p.rect_filled(Rect::from_min_size(pos2(c.x + x * u, c.y + y * u), Vec2::splat(u + 0.02)), 0.0, color)
                };
                for y in -5..5 {
                    for x in -5..5 {
                        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                        let d = fx.hypot(fy);
                        if d > 5.1 {
                            continue;
                        }
                        let color = if d > 4.1 {
                            th.line
                        } else if fy < -1.5 && fx < 1.5 && d > 2.6 {
                            shade(cap, 0.3)
                        } else if fy > 1.5 {
                            shade(cap, -0.3)
                        } else {
                            cap
                        };
                        q(x as f32, y as f32, if near && d <= 4.1 { shade(color, 0.12) } else { color });
                    }
                }
                for k in 1..5 {
                    let at = around(Pos2::ZERO, k as f32 - 0.3, turn * TAU);
                    q((at.x - 0.5).round(), (at.y - 0.5).round(), th.ink);
                }
                for k in 0..=8 {
                    let t = k as f32 / 8.0;
                    let at = around(Pos2::ZERO, 6.4, (SWEEP.0 + t * 0.75) * TAU);
                    q((at.x - 0.5).round(), (at.y - 0.5).round(), if t <= n + 0.01 { th.accent } else { th.line });
                }
            }
            Knob::Dot => {
                if relief(&th) > 0.15 {
                    // Like a coin of card on the page.
                    light::shadow_round(p, c, r * 0.9, r * 0.12, if th.is_dark() { 0.35 } else { 0.16 });
                }
                p.circle_filled(c, r * 0.9, cap);
                disc(p, c, r * 0.86, |a, t| tone(0.10 * light_from_above(a) * t));
                p.circle_stroke(c, r * 0.9, Stroke::new(1.3, th.ink));
                p.circle_filled(dir(r * 0.62), r * 0.13, th.accent);
                p.circle_filled(around(c, r * 1.12, SWEEP.0 * TAU), 1.2, th.dim);
                p.circle_filled(around(c, r * 1.12, SWEEP.1 * TAU), 1.2, th.dim);
            }
            Knob::Wood => {
                ticks(r * 1.1, r * 1.2, 1.0, th.dim);
                shadow(r, 0.5);
                disc(p, c, r, |a, t| {
                    let v = ((a + turn) * TAU).sin() * t;
                    shade(cap, 0.16 * (v * 9.0).sin() * 0.5 + 0.14 * light_from_above(a) * t - 0.04)
                });
                p.circle_stroke(c, r * 0.8, Stroke::new(1.0, black(60)));
                p.circle_stroke(c, r * 0.55, Stroke::new(0.8, black(40)));
                sheen(r, 0.12);
                edge(r, 0.34);
                p.line_segment([dir(r * 0.55), dir(r * 0.95)], Stroke::new(r * 0.1, rgb(0xf4ead2)));
            }
            Knob::Sketch => {
                for k in 0..3 {
                    let wob = |t: f32| 1.0 + 0.025 * ((t * TAU * 3.0 + k as f32 * 2.0).sin() + 0.6 * (t * TAU * 5.0 + k as f32).cos());
                    let points = (0..=40).map(|j| around(c, r * 0.9 * wob(j as f32 / 40.0), j as f32 / 40.0 * TAU)).collect();
                    p.add(Shape::line(points, Stroke::new(0.9, clear(th.ink, 0.65))));
                }
                p.circle_filled(c, r * 0.84, clear(cap, if near { 0.7 } else { 0.4 }));
                // Smudged with a finger on the side away from the light.
                disc(p, c, r * 0.84, |a, t| clear(th.ink, 0.20 * (-light_from_above(a)).max(0.0) * t * t));
                for w in [-0.03, 0.03] {
                    p.line_segment([dir(r * 0.1) + Vec2::splat(w * r), dir(r * 0.84) - Vec2::splat(w * r)], Stroke::new(1.4, th.ink));
                }
                arc(p, c, r * 1.1, zero.min(turn), zero.max(turn).max(zero + 0.004), 2.2, clear(th.accent, 0.9));
            }
            Knob::Plastic => {
                ticks(r * 1.1, r * 1.2, 1.0, clear(th.dim, 0.8));
                shadow(r, 0.45);
                disc(p, c, r, |a, _| shade(cap, 0.12 * light_from_above(a) - 0.18));
                disc(p, c, r * 0.8, |a, t| shade(cap, 0.12 * light_from_above(a) * t + 0.07));
                edge(r, 0.26);
                sheen(r * 0.8, 0.20);
                edge(r * 0.8, 0.42);
                p.line_segment(
                    [dir(r * 0.1), dir(r * 0.96)],
                    Stroke::new(r * 0.12, if bright(cap) > 0.62 { rgb(0x2a2a2a) } else { Color32::WHITE }),
                );
            }
            Knob::Glass => {
                arc(p, c, r * 0.98, SWEEP.0, SWEEP.1, 2.0, th.line);
                arc(p, c, r * 0.98, zero.min(turn), zero.max(turn).max(zero.min(turn) + 0.004), 2.6, th.accent);
                shadow(r * 0.8, if th.is_dark() { 0.34 } else { 0.22 });
                disc(p, c, r * 0.8, |a, t| clear(shade(cap, 0.25 * light_from_above(a) * t + 0.05), 0.9));
                p.circle_stroke(c, r * 0.8, Stroke::new(1.0, clear(Color32::WHITE, 0.25)));
                draw::glow(p, c - vec2(r * 0.22, r * 0.34), r * 0.4, clear(Color32::WHITE, 0.34));
                // Light that has gone through the glass comes out on the other side.
                draw::glow(p, c + vec2(r * 0.26, r * 0.42), r * 0.34, clear(th.accent, 0.22));
                p.circle_filled(dir(r * 0.55), r * 0.09, th.accent);
            }
        }
    }

    /// A vertical fader with its name below.
    pub fn fader(&mut self, p: impl Into<usize>, x: f32, y: f32, h: f32) {
        let i = p.into();
        let area = Rect::from_center_size(self.at(x, y + h / 2.0), vec2(30.0, h + 12.0));
        let (n, near) = self.control(i, area, vec2(0.0, -1.0), h);
        let th = self.th;
        let pixel = th.text == Face::Pixel;
        let groove = between(th.back, Color32::BLACK, 0.45);
        if pixel {
            self.fill(x - 2.5, y, 5.0, h, 0.0, groove);
        } else {
            light::hollow(&self.p, self.rect(x - 2.5, y, 5.0, h), 2.5, groove, 2.0);
        }
        for k in 0..=10 {
            let ty = y + h * k as f32 / 10.0;
            let w = if k % 5 == 0 { 5.0 } else { 3.0 };
            self.line((x - 9.0 - w, ty), (x - 9.0, ty), 1.0, clear(th.dim, 0.5));
        }
        let ky = y + h * (1.0 - n);
        let both = matches!(self.defs[i].kind, Kind::Num { min, max, .. } if min < 0.0 && (min + max).abs() < 0.01);
        let zero = if both { y + h / 2.0 } else { y + h };
        self.fill(x - 1.5, ky.min(zero), 3.0, (ky - zero).abs(), 1.0, th.accent);
        let warm = self.warmth(("fader", i), near);
        let cap = shade(th.cap, 0.1 * warm);
        let handle = self.rect(x - 11.0, ky - 7.0, 22.0, 14.0);
        if !pixel {
            light::shadow(&self.p, handle, 2.5, 5.0, 0.5);
            if warm > 0.01 {
                light::haze(&self.p, handle, 2.5, 9.0, clear(th.accent, 0.28 * warm));
            }
        }
        self.grad(x - 11.0, ky - 7.0, 22.0, 14.0, if pixel { 0.0 } else { 2.5 }, shade(cap, 0.24), shade(cap, -0.2));
        if !pixel {
            light::rim(&self.p, handle, 2.5, 1.2, 0.4);
        }
        self.fill(x - 11.0, ky - 1.0, 22.0, 2.0, 0.0, if bright(cap) > 0.5 { rgb(0x222222) } else { th.ink });
        self.label(i, x, y + h + 17.0, near, Al::Mid);
    }

    /// A drawbar as on an organ: pulled down is loud.
    pub fn drawbar(&mut self, p: impl Into<usize>, x: f32, y: f32, h: f32, color: Color32, name: &str) {
        let i = p.into();
        let (n, near) = self.control(i, self.rect(x - 15.0, y, 30.0, h + 40.0), vec2(0.0, 1.0), h);
        let ky = y + h * n;
        self.grad(x - 9.0, y - 4.0, 18.0, ky - y + 6.0, 1.0, rgb(0x5d5a55), rgb(0xd8d3c8));
        for k in 1..=8 {
            let ty = ky - h * (8 - k) as f32 / 8.0 - 3.0 - h / 16.0;
            if ty > y + 2.0 {
                self.text(x, ty, 9.5, Al::Mid, rgb(0x26221c), &format!("{}", 9 - k));
            }
        }
        light::shadow(&self.p, self.rect(x - 13.0, ky, 26.0, 34.0), 5.0, 6.0, 0.5);
        let c = if near { shade(color, 0.12) } else { color };
        self.grad(x - 13.0, ky, 26.0, 34.0, 5.0, shade(c, 0.28), shade(c, -0.25));
        self.fill(x - 9.0, ky + 5.0, 18.0, 2.0, 1.0, clear(Color32::WHITE, 0.35));
        light::rim(&self.p, self.rect(x - 13.0, ky, 26.0, 34.0), 5.0, 1.2, 0.45);
        self.text(x, ky + 20.0, 10.0, Al::Mid, if bright(c) > 0.5 { rgb(0x1d1d1d) } else { Color32::WHITE }, name);
    }

    /// A flat horizontal slider with the name on the left and the value on the right.
    pub fn slider(&mut self, p: impl Into<usize>, x: f32, y: f32, w: f32) {
        let i = p.into();
        let (n, near) = self.control(i, self.rect(x, y - 12.0, w, 30.0), vec2(1.0, 0.0), w);
        let th = self.th;
        let round = if th.text == Face::Pixel { 0.0 } else { 2.0 };
        self.text(x, y - 3.0, 11.0, Al::Left, if near { th.ink } else { th.dim }, self.defs[i].name);
        self.text(x + w, y - 3.0, 11.0, Al::Right, if near { th.accent } else { th.ink }, &self.defs[i].text(self.v(i), self.defs));
        let (track, d) = (self.rect(x, y + 7.0, w, 4.0), relief(&th));
        let groove = between(th.back, Color32::BLACK, 0.4);
        if d > 0.15 {
            light::hollow(&self.p, track, round, groove, 2.0);
        } else {
            self.p.rect_filled(track, round, groove);
        }
        let both = matches!(self.defs[i].kind, Kind::Num { min, max, .. } if min < 0.0 && (min + max).abs() < 0.01);
        let zero = if both { 0.5 } else { 0.0 };
        self.fill(x + w * n.min(zero), y + 7.0, w * (n - zero).abs(), 4.0, round, th.accent);
        let handle = self.rect(x + w * n - 3.0, y + 3.5, 6.0, 11.0);
        let warm = self.warmth(("slider", i), near);
        if th.text != Face::Pixel {
            if warm > 0.01 {
                light::haze(&self.p, handle, 3.0, 7.0, clear(th.accent, 0.4 * warm));
            }
            if d > 0.15 {
                light::shadow(&self.p, handle, round, 2.5, if th.is_dark() { 0.5 } else { 0.3 });
            }
        }
        self.p.rect_filled(handle.expand(warm * 0.6), round, shade(th.ink, 0.2 * warm));
        if d > 0.15 {
            light::rim(&self.p, handle.expand(warm * 0.6), round, 1.0, 0.3);
        }
    }

    /// A small on and off switch with its name on the right.
    pub fn switch(&mut self, p: impl Into<usize>, x: f32, y: f32) {
        let i = p.into();
        let name = self.defs[i].name;
        self.switch_named(i, x, y, name);
    }

    pub fn switch_named(&mut self, p: impl Into<usize>, x: f32, y: f32, name: &str) {
        let i = p.into();
        let th = self.th;
        let on = self.on(i);
        let r = self
            .touch(("control", i), self.rect(x, y - 10.0, 34.0 + name.len() as f32 * 6.4, 20.0), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            self.set_norm(i, !on as u8 as f32);
        }
        self.menu(i, &r);
        let t = self.ui.ctx().animate_bool_with_time(r.id, on, 0.09);
        if th.text == Face::Pixel {
            self.fill(x, y - 6.0, 24.0, 12.0, 0.0, th.line);
            self.fill(x + 2.0, y - 4.0, 20.0, 8.0, 0.0, if on { th.accent } else { th.back });
            self.fill(x + 2.0 + 12.0 * t, y - 4.0, 8.0, 8.0, 0.0, th.ink);
        } else {
            let (track, d) = (self.rect(x, y - 7.0, 26.0, 14.0), relief(&th));
            let ground = between(between(th.back, Color32::BLACK, 0.35), th.accent, t);
            if t > 0.01 && th.is_dark() {
                light::haze(&self.p, track, 7.0, 7.0, clear(th.accent, 0.22 * t));
            }
            self.p.rect_filled(track, 7.0, ground);
            if d > 0.15 {
                light::inner_shadow(&self.p, track, 7.0, 4.0, 0.30 + 0.25 * d);
                light::shadow_round(&self.p, self.at(x + 7.0 + 12.0 * t, y), 5.2, 2.0, 0.40);
            }
            let warm = self.warmth(("switch", i), r.hovered());
            if warm > 0.01 {
                self.p.rect_stroke(track, 7.0, Stroke::new(1.0, clear(th.accent, 0.8 * warm)), StrokeKind::Outside);
            }
            self.circle(
                x + 7.0 + 12.0 * t,
                y,
                5.2,
                if on { if bright(th.accent) > 0.6 { rgb(0x16181a) } else { Color32::WHITE } } else { th.dim },
            );
        }
        self.text(x + 32.0, y, 11.0, Al::Left, if on || r.hovered() { th.ink } else { th.dim }, name);
    }

    /// A push button that is not a parameter.
    pub fn button(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool) -> bool {
        let r = self
            .touch(("button", name, x as i32, y as i32), self.rect(x, y, w, h), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        self.paint_button(name, x, y, w, h, lit, r.hovered(), r.is_pointer_button_down_on());
        r.clicked()
    }

    fn paint_button(&self, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool, near: bool, down: bool) {
        let th = self.th;
        let base = if lit { th.accent } else { between(th.panel, th.ink, if near { 0.20 } else { 0.10 }) };
        let ink = if lit { if bright(th.accent) > 0.5 { rgb(0x121416) } else { Color32::WHITE } } else { th.ink };
        if th.text == Face::Pixel {
            self.fill(x, y, w, h, 0.0, base);
            self.fill(x, y + h - 3.0, w, 3.0, 0.0, shade(base, -0.4));
            self.fill(x, y, w, 2.0, 0.0, shade(base, 0.3));
        } else {
            let d = if down { -0.08 } else { 0.05 };
            let (r, round, up) = (self.rect(x, y, w, h), th.round.min(h / 2.0).min(6.0), relief(&th));
            if up > 0.15 && !down {
                if lit && th.is_dark() {
                    light::haze(&self.p, r, round, 6.0, clear(th.accent, 0.20));
                }
                light::shadow(&self.p, r, round, 1.0 + up, if th.is_dark() { 0.22 + 0.16 * up } else { 0.08 + 0.12 * up });
            }
            self.grad(x, y, w, h, round, shade(base, d), shade(base, -d - 0.03));
            if up > 0.15 {
                light::rim(&self.p, r, round, 1.1, if down { -0.30 } else { 0.10 + 0.22 * up });
            }
        }
        self.text(x + w / 2.0, y + h / 2.0, (h * 0.46).clamp(9.5, 13.0), Al::Mid, ink, name);
    }

    /// Choices side by side.
    pub fn choice(&mut self, p: impl Into<usize>, x: f32, y: f32, w: f32, h: f32) {
        let i = p.into();
        let Kind::Pick { names, .. } = self.defs[i].kind else {
            return;
        };
        let now = self.pick_of(i);
        let step = w / names.len() as f32;
        for (k, name) in names.iter().enumerate() {
            let r = self
                .touch(("choice", i, k), self.rect(x + k as f32 * step, y, step, h), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() && k != now {
                self.set(i, k as f32);
            }
            self.paint_button(name, x + k as f32 * step + 1.0, y, step - 2.0, h, k == now, r.hovered(), false);
        }
    }

    /// A field that opens a list. The wheel goes through it too.
    pub fn pick(&mut self, p: impl Into<usize>, x: f32, y: f32, w: f32) {
        let i = p.into();
        let th = self.th;
        self.text(x, y - 8.0, 11.0, Al::Left, th.dim, self.defs[i].name);
        self.pick_bare(i, x, y, w);
    }

    pub fn pick_bare(&mut self, p: impl Into<usize>, x: f32, y: f32, w: f32) {
        let i = p.into();
        let th = self.th;
        let all = self.defs.len();
        let now = self.pick_of(i);
        let r = self.touch(("control", i), self.rect(x, y, w, 22.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let pixel = th.text == Face::Pixel;
        self.fill(
            x,
            y,
            w,
            22.0,
            if pixel { 0.0 } else { th.round.min(5.0) },
            between(th.back, if th.is_dark() { Color32::BLACK } else { Color32::WHITE }, 0.35),
        );
        if relief(&th) > 0.15 {
            light::inner_shadow(&self.p, self.rect(x, y, w, 22.0), th.round.min(5.0), 4.0, if th.is_dark() { 0.42 } else { 0.14 });
        }
        self.frame(x, y, w, 22.0, if pixel { 0.0 } else { th.round.min(5.0) }, 1.0, if r.hovered() { th.accent } else { th.line });
        let mut text = self.defs[i].text(now as f32, self.defs);
        let fits = ((w - 26.0) / 6.1) as usize;
        if text.chars().count() > fits {
            text = text.chars().take(fits.max(2) - 1).collect::<String>() + "…";
        }
        self.text(x + 8.0, y + 11.0, 11.5, Al::Left, th.ink, &text);
        self.shape(&[(x + w - 15.0, y + 9.0), (x + w - 7.0, y + 9.0), (x + w - 11.0, y + 14.0)], th.dim);
        let steps = self.defs[i].steps(all);
        if r.hovered() {
            let wheel = self.notches();
            if wheel != 0.0 {
                let to = (now as f32 - wheel.signum()).clamp(0.0, steps as f32);
                if to as usize != now {
                    self.set(i, to);
                }
            }
        }
        let mut chosen = None;
        let defs = self.defs;
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(w.max(130.0));
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for k in 0..=steps {
                    if matches!(defs[i].kind, Kind::Target) && k > 0 && !defs[k - 1].is_num() {
                        continue;
                    }
                    if ui.selectable_label(k == now, defs[i].text(k as f32, defs)).clicked() {
                        chosen = Some(k);
                        ui.close();
                    }
                }
            });
        });
        if let Some(k) = chosen {
            self.set(i, k as f32);
        }
    }

    /// A field with two parameters, one for each direction.
    pub fn xy(&mut self, px: impl Into<usize>, py: impl Into<usize>, x: f32, y: f32, w: f32, h: f32) {
        let (i, j) = (px.into(), py.into());
        let th = self.th;
        let r = self.touch(("xy", i, j), self.rect(x, y, w, h), Sense::click_and_drag());
        if (r.dragged() || r.clicked())
            && let Some(at) = r.interact_pointer_pos()
        {
            let q = at - self.origin;
            self.set_norm(i, ((q.x - x) / w).clamp(0.0, 1.0));
            self.set_norm(j, (1.0 - (q.y - y) / h).clamp(0.0, 1.0));
        }
        let (a, b) = (x + w * self.norm(i), y + h * (1.0 - self.norm(j)));
        self.line((a, y), (a, y + h), 1.0, clear(th.accent, 0.3));
        self.line((x, b), (x + w, b), 1.0, clear(th.accent, 0.3));
        self.glow(a, b, 26.0, clear(th.accent, 0.5));
        self.circle(a, b, 6.0, th.accent);
        self.ring(a, b, 6.0, 1.5, th.ink);
        self.text(x + w - 8.0, y + h - 10.0, 11.0, Al::Right, th.dim, self.defs[i].name);
        self.text(x + 8.0, y + 11.0, 11.0, Al::Left, th.dim, self.defs[j].name);
    }

    /// An envelope whose corners can be dragged. The parameters are attack, decay, sustain and
    /// release.
    pub fn envelope(&mut self, adsr: [usize; 4], x: f32, y: f32, w: f32, h: f32) {
        let th = self.th;
        self.glass(x, y, w, h);
        let n = adsr.map(|i| self.norm(i));
        let (x0, y0, w0, h0) = (x + 8.0, y + 10.0, w - 16.0, h - 18.0);
        let part = w0 * 0.27;
        let a = (x0 + part * n[0], y0);
        let d = (a.0 + part * n[1], y0 + h0 * (1.0 - n[2]));
        let s = (x0 + w0 * 0.73, d.1);
        let r = (s.0 + part * n[3], y0 + h0);
        let bow = |from: (f32, f32), to: (f32, f32), out: &mut Vec<(f32, f32)>| {
            for k in 0..=14 {
                let t = k as f32 / 14.0;
                let f = 1.0 - (1.0 - t).powi(3);
                out.push((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * f));
            }
        };
        let mut points = vec![(x0, y0 + h0)];
        points.push(a);
        bow(a, d, &mut points);
        points.push(s);
        bow(s, r, &mut points);
        let on_screen: Vec<Pos2> = points.iter().map(|q| self.at(q.0, q.1)).collect();
        draw::under(&self.p, &on_screen, self.at(0.0, y0 + h0).y, clear(th.accent, 0.35), clear(th.accent, 0.03));
        self.path(&points, 1.8, th.accent);
        for (k, (at, i, j)) in [(a, adsr[0], None), (d, adsr[1], Some(adsr[2])), (r, adsr[3], None)].into_iter().enumerate() {
            let resp = self.touch(("env", adsr[0], k), Rect::from_center_size(self.at(at.0, at.1), Vec2::splat(18.0)), Sense::drag());
            if resp.dragged() {
                let m = resp.drag_delta();
                let v = self.norm(i) + m.x / part;
                self.set_norm(i, v.clamp(0.0, 1.0));
                if let Some(j) = j {
                    let v = self.norm(j) - m.y / h0;
                    self.set_norm(j, v.clamp(0.0, 1.0));
                }
            }
            let near = resp.hovered() || resp.dragged();
            self.circle(at.0, at.1, if near { 6.0 } else { 4.0 }, th.ink);
            if near {
                let text = self.defs[i].text(self.v(i), self.defs);
                self.text((at.0 + 10.0).min(x + w - 50.0), (at.1 - 12.0).max(y + 10.0), 11.0, Al::Left, th.ink, &text);
            }
        }
    }

    /// Bars that are painted with the mouse, for tables that belong to the sound. Returns the
    /// bar under the mouse.
    pub fn bars(
        &mut self,
        table: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        n: usize,
        range: (f32, f32),
        start: f32,
        color: Color32,
    ) -> Option<usize> {
        let data = self.shared.array(table).unwrap_or_else(|| vec![start; n]);
        let r = self.touch(("bars", table), self.rect(x, y, w, h), Sense::click_and_drag());
        let step = w / n as f32;
        let mut under = None;
        if let Some(at) = r.interact_pointer_pos().or(r.hover_pos()) {
            let q = at - self.origin;
            let k = ((q.x - x) / step).clamp(0.0, n as f32 - 1.0) as usize;
            under = Some(k);
            if r.dragged() || r.is_pointer_button_down_on() {
                let v = if self.ui.input(|i| i.pointer.secondary_down()) {
                    start
                } else {
                    range.1 + (range.0 - range.1) * ((q.y - y) / h).clamp(0.0, 1.0)
                };
                // Fast movements would leave gaps.
                let before = ((q.x - r.drag_delta().x - x) / step).clamp(0.0, n as f32 - 1.0) as usize;
                for j in before.min(k)..=before.max(k) {
                    self.shared.edit(table, j, v, || vec![start; n]);
                }
                self.mem.touched = true;
            }
        }
        let zero = y + h * (range.1 - start.clamp(range.0, range.1)) / (range.1 - range.0);
        let zero = if range.0 < 0.0 { zero } else { y + h };
        for k in 0..n {
            let v = data.get(k).copied().unwrap_or(start);
            let top = y + h * (range.1 - v) / (range.1 - range.0);
            let (a, b) = (top.min(zero), top.max(zero));
            let c = if under == Some(k) { shade(color, 0.3) } else { color };
            self.fill(x + k as f32 * step + step * 0.1, a, step * 0.8, (b - a).max(1.0), 0.0, c);
        }
        under
    }

    /// One cell of a pattern that is switched by clicking. Dragging paints. Returns the new
    /// value if it changed.
    pub fn cell(
        &mut self,
        name: impl std::hash::Hash + std::fmt::Debug,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        value: f32,
        color: Color32,
    ) -> Option<f32> {
        let rect = self.rect(x, y, w, h);
        let r = self.touch(name, rect, Sense::click_and_drag());
        let brush = Id::unique("brush");
        let mut out = None;
        let pointer = self.ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.latest_pos()));
        if pointer.0 && r.contains_pointer() {
            let to = if value > 0.0 { 0.0 } else { 0.8 };
            self.ui.data_mut(|d| d.insert_temp(brush, to));
            out = Some(to);
        } else if pointer.1
            && pointer.2.is_some_and(|q| rect.contains(q))
            && let Some(to) = self.ui.data(|d| d.get_temp::<f32>(brush))
            && (to > 0.0) != (value > 0.0)
        {
            out = Some(to);
        }
        if !pointer.1 {
            self.ui.data_mut(|d| d.remove::<f32>(brush));
        }
        if r.hovered() {
            let wheel = self.notches();
            if wheel != 0.0 && value > 0.0 {
                out = Some((value + wheel * 0.08).clamp(0.05, 1.0));
            }
        }
        let th = self.th;
        let round = if th.text == Face::Pixel { 0.0 } else { th.round.min(4.0) };
        let empty = between(th.back, th.ink, if r.hovered() { 0.16 } else { 0.08 });
        self.fill(x, y, w, h, round, if value > 0.0 { between(empty, color, 0.3 + 0.7 * value) } else { empty });
        if out.is_some() {
            self.mem.touched = true;
        }
        out
    }

    /// Piano keys that show what sounds and can be played with the mouse.
    pub fn keys(&mut self, x: f32, y: f32, w: f32, h: f32, low: u8, high: u8) {
        let is_black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
        let whites = (low..=high).filter(|k| !is_black(*k)).count() as f32;
        let step = w / whites;
        let th = self.th;
        let r = self.touch(("keys", low), self.rect(x, y, w, h), Sense::click_and_drag());
        // Place of a key: number of white keys before it.
        let place = |k: u8| (low..k).filter(|j| !is_black(*j)).count() as f32;
        let mut hit = None;
        if let Some(at) = r.interact_pointer_pos().filter(|_| r.is_pointer_button_down_on() || r.dragged()) {
            let q = at - self.origin;
            let (dx, dy) = (q.x - x, (q.y - y) / h);
            let black = (low..=high).filter(|k| is_black(*k)).find(|k| dy < 0.62 && (dx - place(*k) * step).abs() < step * 0.31);
            hit = black
                .or_else(|| (low..=high).filter(|k| !is_black(*k)).find(|k| (place(*k) * step..(place(*k) + 1.0) * step).contains(&dx)))
                .map(|k| (k, dy));
        }
        let slot = r.id.with("sounding");
        let before: Option<u8> = self.ui.data(|d| d.get_temp(slot)).flatten();
        if before != hit.map(|h| h.0) {
            if let Some(k) = before {
                self.shared.click(k, 0.0);
            }
            if let Some((k, dy)) = hit {
                self.shared.click(k, (0.35 + 0.65 * dy).clamp(0.1, 1.0));
            }
            self.ui.data_mut(|d| d.insert_temp(slot, hit.map(|h| h.0)));
        }
        let pixel = th.text == Face::Pixel;
        let (ivory, ebony) = if th.is_dark() || pixel { (rgb(0xe9e6df), rgb(0x1a1b1e)) } else { (rgb(0xfcfaf5), rgb(0x2a2724)) };
        self.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, if pixel { 0.0 } else { 3.0 }, rgb(0x0c0c0e));
        for k in (low..=high).filter(|k| !is_black(*k)) {
            let kx = x + place(k) * step;
            let down = self.shared.is_held(k);
            let c = if down { between(ivory, th.accent, 0.72) } else { ivory };
            if pixel {
                self.fill(kx, y, step - 2.0, h, 0.0, c);
                self.fill(kx, y + h - 4.0, step - 2.0, if down { 0.0 } else { 4.0 }, 0.0, shade(c, -0.25));
            } else {
                self.grad(kx + 0.5, y, step - 1.0, h, 2.0, shade(c, -0.10), c);
                if !down {
                    self.fill(kx + 1.0, y + h - 3.0, step - 2.0, 2.5, 1.0, shade(c, -0.22));
                }
            }
            if k % 12 == 0 && step > 11.0 {
                self.write(
                    Face::Sans,
                    kx + step / 2.0,
                    y + h - 11.0,
                    (step * 0.5).min(9.5),
                    Al::Mid,
                    clear(ebony, 0.55),
                    &format!("C{}", k as i32 / 12 - 1),
                );
            }
        }
        if !pixel {
            // The case throws a shadow on the back of the keys.
            draw::down(&self.p, self.rect(x, y, w, (h * 0.12).min(9.0)), tone(-0.38), Color32::TRANSPARENT);
        }
        for k in (low..=high).filter(|k| is_black(*k)) {
            let kx = x + place(k) * step - step * 0.3;
            let down = self.shared.is_held(k);
            let c = if down { between(ebony, th.accent, 0.75) } else { ebony };
            let kh = h * if down { 0.63 } else { 0.62 };
            if pixel {
                self.fill(kx, y, step * 0.6, kh, 0.0, c);
            } else {
                self.fill(kx - 1.0, y, step * 0.6 + 2.0, kh + 2.0, 2.0, Color32::from_black_alpha(110));
                self.grad(kx, y, step * 0.6, kh, 2.0, shade(c, -0.2), c);
                self.fill(kx + step * 0.1, y, step * 0.4, kh - if down { 4.0 } else { 7.0 }, 1.5, shade(c, 0.12));
            }
        }
    }

    /// A value that falls slowly, for meters.
    pub fn falling(&mut self, name: impl std::hash::Hash + std::fmt::Debug, now: f32) -> f32 {
        let id = Id::unique(name);
        let dt = self.ui.input(|i| i.stable_dt).min(0.1);
        let old = self.mem.falling.get(&id).copied().unwrap_or(0.0);
        let new = if now > old { now } else { old * (-dt * 7.0).exp() + now * (1.0 - (-dt * 7.0).exp()) };
        self.mem.falling.insert(id, new);
        new
    }

    /// A bar for a level from 0 to 1 (and a bit above). Upright if it is higher than wide.
    pub fn meter(&self, x: f32, y: f32, w: f32, h: f32, level: f32) {
        let th = self.th;
        let t = ((to_db(level) + 60.0) / 63.0).clamp(0.0, 1.0);
        let upright = h > w;
        let long = if upright { h } else { w };
        let n = (long / 4.0) as usize;
        for k in 0..n {
            let q = k as f32 / n as f32;
            let c = if q > 0.95 {
                rgb(0xff4b3e)
            } else if q > 0.84 {
                rgb(0xf2b134)
            } else {
                th.accent
            };
            let c = if q < t { c } else { clear(th.ink, 0.09) };
            if upright {
                self.fill(x, y + h - (k + 1) as f32 * 4.0, w, 3.0, 0.0, c);
            } else {
                self.fill(x + k as f32 * 4.0, y, 3.0, h, 0.0, c);
            }
        }
    }

    /// A pointer instrument with a paper scale; `t` from 0 to 1.
    pub fn needle(&self, x: f32, y: f32, w: f32, h: f32, t: f32, marks: &[(f32, &str)], name: &str) {
        let paper = rgb(0xf4e6bf);
        self.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 5.0, rgb(0x141414));
        self.grad(x, y, w, h, 3.0, shade(paper, 0.25), shade(paper, -0.12));
        let (cx, cy, r) = (x + w / 2.0, y + h * 1.18, h * 0.93);
        let at = |t: f32, r: f32| {
            let a = (-0.125 - 0.25 + t * 0.25 + 0.0) * std::f32::consts::TAU;
            (cx + r * a.cos() * (w / h).min(1.7) * 0.72, cy + r * a.sin())
        };
        let arc: Vec<_> = (0..=30).map(|k| at(k as f32 / 30.0, r)).collect();
        self.path(&arc, 1.2, rgb(0x2a2118));
        let red: Vec<_> = (22..=30).map(|k| at(k as f32 / 30.0, r + 1.5)).collect();
        self.path(&red, 3.0, rgb(0xc23b22));
        for (q, text) in marks {
            let c = if *q > 0.73 { rgb(0xc23b22) } else { rgb(0x2a2118) };
            self.line(at(*q, r), at(*q, r + h * 0.07), 1.2, c);
            let (tx, ty) = at(*q, r + h * 0.15);
            self.write(Face::Sans, tx, ty, h * 0.10, Al::Mid, c, text);
        }
        self.write(Face::Sans, cx, y + h * 0.66, h * 0.12, Al::Mid, rgb(0x2a2118), name);
        let clipped = self.p.with_clip_rect(self.rect(x, y, w, h));
        let (a, b) = (at(t.clamp(-0.03, 1.04), r * 0.2), at(t.clamp(-0.03, 1.04), r + h * 0.03));
        clipped
            .line_segment([self.at(a.0 + 2.0, a.1 + 2.0), self.at(b.0 + 2.0, b.1 + 2.0)], Stroke::new(1.6, Color32::from_black_alpha(50)));
        clipped.line_segment([self.at(a.0, a.1), self.at(b.0, b.1)], Stroke::new(1.5, rgb(0x15100c)));
        self.fill(x, y + h * 0.86, w, h * 0.14, 0.0, rgb(0x1a1a1a));
        light::inner_shadow(&self.p, self.rect(x, y, w, h), 3.0, h * 0.12, 0.45);
        light::gloss(&self.p, self.rect(x, y, w, h), 3.0, 0.16);
    }

    /// A curve through `n` points, 0 to 1 upwards, with a filled area below.
    pub fn plot(&self, x: f32, y: f32, w: f32, h: f32, n: usize, color: Color32, fill: bool, f: impl Fn(usize) -> f32) {
        let points: Vec<Pos2> =
            (0..n).map(|k| self.at(x + w * k as f32 / (n - 1) as f32, y + h * (1.0 - f(k).clamp(-0.02, 1.02)))).collect();
        if fill {
            draw::under(&self.p, &points, self.at(0.0, y + h).y, clear(color, 0.32), clear(color, 0.02));
        }
        self.p.add(Shape::line(points, Stroke::new(1.6, color)));
    }

    /// Place of a frequency on a scale from 20 Hz to 20 kHz, 0 to 1.
    pub fn freq_place(freq: f32) -> f32 {
        (freq / 20.0).ln() / 1000f32.ln()
    }

    /// The spectrum that an [`wright_dsp::analyse::Analyser`] has put into the probes from
    /// `offset` on (`for (k, b) in bands.iter().enumerate() { ctx.probe(offset + k, *b) }`).
    pub fn spectrum(&self, offset: usize, x: f32, y: f32, w: f32, h: f32, color: Color32, fill: bool) {
        self.plot(x, y, w, h, wright_dsp::analyse::BANDS, color, fill, |k| self.probe(offset + k));
    }

    /// Thin lines and names at 50, 100, 200, 500 Hz and so on.
    pub fn freq_grid(&self, x: f32, y: f32, w: f32, h: f32) {
        for (f, name) in [
            (50.0, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (500.0, "500"),
            (1000.0, "1k"),
            (2000.0, "2k"),
            (5000.0, "5k"),
            (10_000.0, "10k"),
        ] {
            let gx = x + w * Self::freq_place(f);
            self.line((gx, y), (gx, y + h), 1.0, clear(self.th.ink, 0.07));
            self.text(gx + 3.0, y + h - 8.0, 10.0, Al::Left, clear(self.th.dim, 0.9), name);
        }
    }

    /// Lets the player choose an audio file (WAV) and puts it into a table as
    /// `[rate, left, right, left, right, …]`, cut after `seconds`. The table is saved with the
    /// project, so keep it short. Returns whether something was loaded.
    pub fn open_audio(&mut self, table: &str, seconds: f32) -> bool {
        let Some(path) = rfd::FileDialog::new().add_filter("Audio", &["wav"]).pick_file() else {
            return false;
        };
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match crate::audio::read(&path, seconds) {
            Ok(data) => {
                self.shared.set_array(table, data);
                self.shared.say(format!("{name} is loaded"));
                self.mem.touched = true;
                true
            }
            Err(e) => {
                self.shared.say(format!("Not loaded: {e}"));
                false
            }
        }
    }

    /// Knobs in rows: `cols` in a row, evenly spread over `w`.
    pub fn knob_grid(&mut self, all: &[usize], x: f32, y: f32, w: f32, cols: usize, r: f32, row: f32) {
        for (k, p) in all.iter().enumerate() {
            self.knob(*p, x + w * ((k % cols) as f32 + 0.5) / cols as f32, y + (k / cols) as f32 * row, r);
        }
    }

    pub fn seven(&self, x: f32, y: f32, h: f32, color: Color32, text: &str) {
        draw::segments(&self.p, self.at(x, y), h, color, text);
    }

    /// The small field in which a value is typed.
    pub(super) fn typing(&mut self) {
        let Some((i, mut text)) = self.mem.typing.take() else {
            return;
        };
        let th = self.th;
        let (w, h) = (300.0, 84.0);
        let (x, y) = ((self.size.x - w) / 2.0, (self.size.y - h) / 2.0);
        self.p = self.ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("typing")));
        self.fill(x - 4.0, y - 4.0, w + 8.0, h + 8.0, 10.0, Color32::from_black_alpha(120));
        self.fill(x, y, w, h, 8.0, th.panel);
        self.frame(x, y, w, h, 8.0, 1.0, th.accent);
        self.text(
            x + 16.0,
            y + 22.0,
            12.0,
            Al::Left,
            th.ink,
            &format!("{} (now {})", self.defs[i].name, self.defs[i].text(self.v(i), self.defs)),
        );
        let field = self.rect(x + 16.0, y + 40.0, w - 32.0, 26.0);
        let mut done = false;
        let mut keep = true;
        egui::Area::new(Id::unique("typing field")).order(egui::Order::Tooltip).fixed_pos(field.min).show(self.ui.ctx(), |ui| {
            let r = ui.add_sized(
                field.size(),
                egui::TextEdit::singleline(&mut text).font(FontId::proportional(14.0)).hint_text("new value, then Enter"),
            );
            r.request_focus();
            done = ui.input(|k| k.key_pressed(Key::Enter));
            keep = !ui.input(|k| k.key_pressed(Key::Escape));
        });
        if done {
            if let Some(v) = self.defs[i].parse(&text, self.defs.len()) {
                self.set(i, v);
            }
        } else if keep {
            self.mem.typing = Some((i, text));
        }
    }
}

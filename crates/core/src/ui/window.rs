//! The frame that all plugins share: name, pages, sounds, history, and the plugin's face below.

use super::draw;
use super::light::{self, tone};
use super::motion::Rest;
use super::panel::{Al, Link, Memory, Panel, relief};
use super::theme::{Face, Theme, between, clear, light as bright, rgb, shade};
use crate::common::C;
use crate::def::Def;
use crate::engine::{Family, Spec};
use crate::preset::{self, Preset};
use crate::shared::Shared;
use egui::{Align2, Color32, CursorIcon, FontId, Id, Key, Rect, Sense, Ui, Vec2, pos2, vec2};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_dsp::Rng;

/// Height of the header.
pub const HEAD: f32 = 52.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Play,
    Effects,
    Movement,
    Keyboard,
}

/// All that makes a sound, for the history and for A and B.
#[derive(Clone, PartialEq, Default)]
struct Snap {
    norms: Vec<f32>,
    /// Shared by all steps of the history between which no table has changed.
    arrays: Arc<BTreeMap<String, Vec<f32>>>,
    name: String,
}

/// A sound in the list. The rest of it is only fetched when it is loaded.
struct Card {
    bank: Arc<str>,
    name: String,
    own: bool,
}

pub struct Window {
    spec: &'static Spec,
    shared: Arc<Shared>,
    defs: Arc<Vec<Def>>,
    mem: Memory,
    rest: Rest,
    pub page: Page,
    pub browsing: bool,
    presets: Vec<Card>,
    favourites: BTreeSet<String>,
    bank: String,
    search: String,
    saving: Option<String>,
    past: Vec<Snap>,
    future: Vec<Snap>,
    last: Snap,
    other: Option<Snap>,
    is_b: bool,
    rng: Rng,
    started: bool,
    octave: i32,
}

impl Window {
    pub fn new(spec: &'static Spec, shared: Arc<Shared>, defs: Arc<Vec<Def>>) -> Self {
        let favourites = preset::settings()
            .get(&format!("favourites.{}", spec.id))
            .map(|t| t.split('|').map(str::to_owned).collect())
            .unwrap_or_default();
        let mut w = Self {
            spec,
            shared,
            defs,
            mem: Memory::default(),
            rest: Rest::default(),
            page: Page::Play,
            browsing: false,
            presets: Vec::new(),
            favourites,
            bank: String::new(),
            search: String::new(),
            saving: None,
            past: Vec::new(),
            future: Vec::new(),
            last: Snap::default(),
            other: None,
            is_b: false,
            rng: Rng::new(std::process::id()),
            started: false,
            octave: 0,
        };
        w.reload();
        w
    }

    fn reload(&mut self) {
        let all = (self.spec.presets)().into_iter().chain(preset::own(self.spec.id, &self.defs));
        let mut cards: Vec<Card> = Vec::new();
        for p in all {
            // Neighbours are nearly always in the same bank.
            let bank = cards.iter().rev().map(|c| &c.bank).find(|b| ***b == *p.bank).cloned().unwrap_or_else(|| p.bank.as_str().into());
            cards.push(Card { bank, name: p.name, own: p.own });
        }
        cards.shrink_to_fit();
        self.presets = cards;
    }

    /// The whole sound with this place in the list.
    fn fetch(&self, k: usize) -> Option<Preset> {
        let card = self.presets.get(k)?;
        if card.own {
            return preset::own(self.spec.id, &self.defs).into_iter().find(|p| p.name == card.name);
        }
        (self.spec.presets)().into_iter().nth(k)
    }

    /// Logical size of the whole window.
    pub fn size(spec: &Spec) -> Vec2 {
        vec2(spec.size.0, spec.size.1 + HEAD)
    }

    pub fn number(&mut self, name: &'static str, x: f32) {
        self.mem.nums.insert(name, x);
    }

    fn snap(&self, link: &dyn Link) -> Snap {
        let arrays = if self.shared.same(&self.last.arrays) { self.last.arrays.clone() } else { Arc::new(self.shared.arrays()) };
        Snap { norms: (0..self.defs.len()).map(|i| link.norm(i)).collect(), arrays, name: self.shared.name() }
    }

    fn restore(&mut self, link: &mut dyn Link, s: &Snap, personal: bool) {
        for (i, n) in s.norms.iter().enumerate() {
            if (personal || !self.defs[i].personal) && (link.norm(i) - n).abs() > 1e-6 {
                link.begin(i);
                link.set(i, *n);
                link.end(i);
            }
            if personal || !self.defs[i].personal {
                self.shared.over[i].set(f32::NAN);
            }
        }
        let mut arrays = (*s.arrays).clone();
        if !personal {
            // Controllers and scales belong to the player.
            for (k, v) in self.shared.arrays() {
                if is_personal(&k) {
                    arrays.insert(k, v);
                }
            }
        }
        self.shared.set_arrays(arrays);
        self.shared.set_name(&s.name);
    }

    pub fn load(&mut self, link: &mut dyn Link, p: &Preset) {
        let n = self.defs.len();
        let mut norms: Vec<f32> = self.defs.iter().map(|d| d.norm(d.default(), n)).collect();
        for (i, v) in &p.values {
            norms[*i] = self.defs[*i].norm(*v, n);
        }
        let s = Snap { norms, arrays: Arc::new(p.arrays.clone()), name: p.name.clone() };
        self.restore(link, &s, false);
        self.mem.touched = true;
    }

    fn step(&mut self, link: &mut dyn Link, by: i32) {
        let shown = self.shown();
        if shown.is_empty() {
            return;
        }
        let name = self.shared.name();
        let at = shown.iter().position(|k| self.presets[*k].name == name);
        let to = at.map_or(0, |a| (a as i32 + by).rem_euclid(shown.len() as i32) as usize);
        if let Some(p) = self.fetch(shown[to]) {
            self.load(link, &p);
        }
    }

    /// Sounds that match the bank and the search.
    fn shown(&self) -> Vec<usize> {
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(str::to_owned).collect();
        (0..self.presets.len())
            .filter(|k| {
                let p = &self.presets[*k];
                let text = format!("{} {}", p.name, p.bank).to_lowercase();
                let bank = match self.bank.as_str() {
                    "" => true,
                    "♥" => self.favourites.contains(&p.name),
                    b => *p.bank == *b,
                };
                bank && words.iter().all(|w| text.contains(w))
            })
            .collect()
    }

    pub fn show(&mut self, ui: &mut Ui, link: &mut dyn Link) {
        self.shared.look();
        if !self.started {
            self.started = true;
            self.last = self.snap(link);
        }
        let ctx = ui.ctx().clone();
        let th = self.spec.theme.readable();
        style(&ctx, &th);
        self.computer_keys(&ctx);
        let origin = ui.max_rect().min;
        let real = ui.input(|i| i.time);
        let beat = self.rest.begin(&ctx, &self.shared, link, &mut self.mem.frozen);
        let time = beat.time;
        let size = Self::size(self.spec);
        let (defs, shared) = (self.defs.clone(), self.shared.clone());
        let mut mem = std::mem::take(&mut self.mem);
        (mem.pause, mem.step, mem.moving) = (beat.dt, beat.step, false);
        let p = ui.painter().clone();
        {
            let mut pn = Panel {
                p,
                origin: origin + vec2(0.0, HEAD),
                size: size - vec2(0.0, HEAD),
                th,
                spec: self.spec,
                defs: &defs,
                shared: &shared,
                link: &mut *link,
                mem: &mut mem,
                time,
                ui,
            };
            let whole = Rect::from_min_size(origin, size);
            draw::surface(&pn.p, whole, th.surface, th.back, 1.0);
            let d = relief(&th);
            if d > 0.15 {
                // The light comes from the upper left and does not reach the other corner.
                draw::corners(&pn.p, whole, [tone(0.05 * d), Color32::TRANSPARENT, Color32::TRANSPARENT, tone(-0.20 * d)]);
            }
            match self.page {
                _ if self.browsing => {}
                Page::Play => (self.spec.face)(&mut pn),
                Page::Effects => pn.effects_page(),
                Page::Movement => pn.movement_page(),
                Page::Keyboard => pn.keyboard_page(),
            }
        }
        {
            let p = ui.painter().clone();
            let mut pn = Panel { p, origin, size, th, spec: self.spec, defs: &defs, shared: &shared, link, mem: &mut mem, time, ui };
            if self.browsing {
                self.browser(&mut pn);
            }
            self.header(&mut pn, real);
            pn.typing();
        }
        self.mem = mem;
        if self.mem.touched && !ctx.input(|i| i.pointer.any_down()) {
            self.mem.touched = false;
            let now = self.snap(link);
            if now != self.last {
                self.past.push(std::mem::replace(&mut self.last, now));
                self.future.clear();
                if self.past.len() > 200 {
                    self.past.remove(0);
                }
            }
        }
        let (undo, redo) = ctx.input(|i| {
            let z = i.key_pressed(Key::Z) && i.modifiers.command;
            (z && !i.modifiers.shift, z && i.modifiers.shift || i.key_pressed(Key::Y) && i.modifiers.command)
        });
        if undo {
            self.undo(link, true);
        }
        if redo {
            self.undo(link, false);
        }
        self.rest.end(&ctx, ui.layer_id(), &self.shared, self.mem.moving);
    }

    fn undo(&mut self, link: &mut dyn Link, back: bool) {
        let from = if back { &mut self.past } else { &mut self.future };
        if let Some(s) = from.pop() {
            self.restore(link, &s, true);
            let was = std::mem::replace(&mut self.last, s);
            if back {
                self.future.push(was)
            } else {
                self.past.push(was)
            }
            // The host may answer with values that are rounded a little.
            self.last = self.snap(link);
        }
    }

    /// In the app, two rows of the computer keyboard are piano keys.
    fn computer_keys(&mut self, ctx: &egui::Context) {
        if !self.shared.app.load(Relaxed) || self.spec.family != Family::Instrument || ctx.memory(|m| m.focused()).is_some() {
            return;
        }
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
        ctx.input(|i| {
            if i.modifiers.command {
                return;
            }
            for e in &i.events {
                if let egui::Event::Key { key, pressed, repeat: false, .. } = e {
                    if let Some(k) = KEYS.iter().position(|q| q == key) {
                        let note = (60 + self.octave * 12 + k as i32).clamp(0, 127) as u8;
                        self.shared.click(note, if *pressed { 0.75 } else { 0.0 });
                    } else if *pressed && (*key == Key::Z || *key == Key::X) {
                        self.octave = (self.octave + if *key == Key::X { 1 } else { -1 }).clamp(-3, 3);
                        self.shared.panic.store(true, Relaxed);
                    }
                }
            }
        });
    }

    fn header(&mut self, pn: &mut Panel, now: f64) {
        let th = pn.th;
        let w = pn.size.x;
        let pixel = th.text == Face::Pixel;
        let bar = if th.is_dark() { shade(th.panel, -0.25) } else { shade(th.panel, 0.25) };
        pn.fill(0.0, 0.0, w, HEAD, 0.0, clear(bar, 0.94));
        let d = relief(&th);
        if d > 0.15 {
            // A cover that lies a little higher than the face.
            draw::down(&pn.p, pn.rect(0.0, 0.0, w, HEAD), tone(0.06 * d), tone(-0.10 * d));
            pn.fill(0.0, 0.0, w, 1.0, 0.0, tone(0.14 * d));
            draw::down(
                &pn.p,
                pn.rect(0.0, HEAD, w, 3.0 + 5.0 * d),
                tone(if th.is_dark() { -0.38 } else { -0.13 } * d),
                Color32::TRANSPARENT,
            );
        }
        pn.fill(0.0, HEAD - if pixel { 3.0 } else { 1.0 }, w, if pixel { 3.0 } else { 1.0 }, 0.0, th.line);
        pn.title(18.0, HEAD / 2.0, if pixel { 17.0 } else { 22.0 }, Al::Left, th.ink, self.spec.name);
        let name_w = if pixel {
            draw::dots_width(self.spec.name, 14.0)
        } else {
            pn.p.layout_no_wrap(self.spec.name.into(), th.title.font(22.0), th.ink).size().x
        };

        // Pages.
        let mut x = 18.0 + name_w + 22.0;
        let pages: &[(Page, &str)] = match self.spec.family {
            Family::Instrument => {
                &[(Page::Play, "Play"), (Page::Effects, "Effects"), (Page::Movement, "Movement"), (Page::Keyboard, "Keyboard")]
            }
            Family::Effect => &[(Page::Play, "Main"), (Page::Movement, "Movement")],
        };
        for (page, name) in pages {
            let tw = if pixel { draw::dots_width(name, 11.5 * 0.86) + 14.0 } else { name.len() as f32 * 6.4 + 14.0 };
            let r = pn.touch(("page", *name), pn.rect(x, 12.0, tw, HEAD - 24.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() {
                self.page = *page;
                self.browsing = false;
            }
            let on = self.page == *page && !self.browsing;
            pn.text(
                x + tw / 2.0,
                HEAD / 2.0,
                11.5,
                Al::Mid,
                if on {
                    th.accent
                } else if r.hovered() {
                    th.ink
                } else {
                    th.dim
                },
                name,
            );
            if on {
                pn.fill(x + 6.0, HEAD - 11.0, tw - 12.0, 2.0, 0.0, th.accent);
            }
            x += tw + 2.0;
        }

        // From the right: bypass, volume, meter, size, A/B, history.
        let mut rx = w - 16.0;
        let (volume, bypass) = (pn.common(C::VOLUME), pn.common(C::BYPASS));
        rx -= 14.0;
        let off = pn.on(bypass);
        let r = pn
            .touch("bypass", pn.rect(rx - 13.0, HEAD / 2.0 - 13.0, 26.0, 26.0), Sense::click())
            .on_hover_text(if off { "Switched off" } else { "Switch off" })
            .on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set_norm(bypass, !off as u8 as f32);
        }
        let c = if off { th.dim } else { th.accent };
        let at = pn.at(rx, HEAD / 2.0);
        draw::arc(&pn.p, at, 7.0, -0.16, 0.66, 1.8, c);
        pn.line((rx, HEAD / 2.0 - 9.0), (rx, HEAD / 2.0 - 1.0), 1.8, c);
        rx -= 34.0;
        let (n, near) = pn.bare_knob(th.knob, th.cap, volume, rx, HEAD / 2.0, 12.5);
        let _ = n;
        if near {
            let text = pn.defs[volume].text(pn.v(volume), pn.defs);
            pn.text(rx, HEAD - 6.0, 10.5, Al::Mid, th.accent, &text);
        }
        rx -= 27.0;
        for k in [3, 2] {
            let level = pn.shared.peaks[k].take();
            let level = pn.falling(("out", k), level);
            pn.meter(rx - 5.0, 10.0, 5.0, HEAD - 20.0, level);
            rx -= 8.0;
        }
        if self.spec.family == Family::Effect {
            rx -= 4.0;
            for k in [1, 0] {
                let level = pn.shared.peaks[k].take();
                let level = pn.falling(("in", k), level);
                pn.meter(rx - 5.0, 10.0, 5.0, HEAD - 20.0, level);
                rx -= 8.0;
            }
        }
        rx -= 8.0;
        let mut small = |pn: &mut Panel, name: &str, hint: &str, width: f32, lit: bool, on: bool| -> bool {
            rx -= width;
            let r = pn
                .touch(("head", name), pn.rect(rx, 13.0, width, HEAD - 26.0), Sense::click())
                .on_hover_text(hint)
                .on_hover_cursor(CursorIcon::PointingHand);
            let c = if !on {
                clear(th.dim, 0.35)
            } else if lit {
                th.accent
            } else if r.hovered() {
                th.ink
            } else {
                th.dim
            };
            pn.text(rx + width / 2.0, HEAD / 2.0, 12.0, Al::Mid, c, name);
            r.clicked() && on
        };
        if small(pn, "%", "Size of the window", 20.0, false, true) {
            let now = pn.num("zoom step") as usize;
            let sizes = [1.25, 1.5, 2.0, 0.75, 1.0];
            pn.link.resize(sizes[now % 5]);
            pn.set_num("zoom step", ((now + 1) % 5) as f32);
        }
        if small(pn, if self.is_b { "B" } else { "A" }, "Compare two sounds: click to change to the other one", 20.0, true, true) {
            let now = self.snap(pn.link);
            let to = self.other.replace(now.clone()).unwrap_or(now);
            self.is_b = !self.is_b;
            self.restore(pn.link, &to, false);
            self.mem.touched = true;
            pn.mem.touched = true;
        }
        let (back, forward) = (!self.past.is_empty(), !self.future.is_empty());
        for (name, hint, can, turn) in [("redo", "Do it again", forward, 1.0f32), ("undo", "Undo", back, -1.0)] {
            rx -= 22.0;
            let r = pn
                .touch(name, pn.rect(rx, 13.0, 22.0, HEAD - 26.0), Sense::click())
                .on_hover_text(hint)
                .on_hover_cursor(CursorIcon::PointingHand);
            let c = if !can {
                clear(th.dim, 0.45)
            } else if r.hovered() {
                th.accent
            } else {
                th.ink
            };
            let (cx, cy) = (rx + 11.0, HEAD / 2.0 + 1.0);
            // A bent arrow.
            let bow: Vec<_> = (0..=12)
                .map(|k| {
                    let a = (0.5 + 0.44 * k as f32 / 12.0) * std::f32::consts::TAU;
                    (cx + turn * 5.5 * a.cos(), cy + 5.5 * a.sin())
                })
                .collect();
            pn.path(&bow, 1.6, c);
            let tip = bow[12];
            pn.shape(&[(tip.0 - turn * 4.0, tip.1 - 0.5), (tip.0 + turn * 3.4, tip.1 - 0.8), (tip.0 + turn * 0.2, tip.1 + 5.0)], c);
            if r.clicked() && can {
                self.undo(pn.link, turn < 0.0);
            }
        }

        // Sounds, in what is left in the middle.
        let (x0, x1) = (x + 10.0, rx - 12.0);
        let pw = (x1 - x0).clamp(120.0, 330.0);
        let px = x0 + (x1 - x0 - pw).max(0.0) / 2.0;
        let round = if pixel { 0.0 } else { th.round.min(8.0) };
        pn.fill(px, 11.0, pw, HEAD - 22.0, round, between(th.back, if th.is_dark() { Color32::BLACK } else { Color32::WHITE }, 0.4));
        if d > 0.15 {
            light::inner_shadow(&pn.p, pn.rect(px, 11.0, pw, HEAD - 22.0), round, 6.0, if th.is_dark() { 0.45 } else { 0.14 });
        }
        pn.frame(px, 11.0, pw, HEAD - 22.0, round, 1.0, th.line);
        if d > 0.15 {
            light::rim(&pn.p, pn.rect(px - 1.0, 10.0, pw + 2.0, HEAD - 20.0), round + 1.0, 1.0, -0.20 * d);
        }
        for (k, (name, bx, by)) in [("‹", px, -1), ("›", px + pw - 26.0, 1)].into_iter().enumerate() {
            let r = pn.touch(("step", k), pn.rect(bx, 11.0, 26.0, HEAD - 22.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let c = if r.hovered() { th.accent } else { th.dim };
            if pixel {
                pn.text(bx + 13.0, HEAD / 2.0, 12.0, Al::Mid, c, if k == 0 { "<" } else { ">" })
            } else {
                pn.write(Face::Sans, bx + 13.0, HEAD / 2.0 - 1.0, 18.0, Al::Mid, c, name)
            }
            if r.clicked() {
                self.step(pn.link, by);
                pn.mem.touched = true;
            }
        }
        let r =
            pn.touch("sounds", pn.rect(px + 26.0, 11.0, pw - 52.0, HEAD - 22.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            self.browsing = !self.browsing;
        }
        let message = pn.shared.said();
        let name = pn.shared.name();
        let shown = if !message.is_empty() {
            &message
        } else if name.is_empty() {
            "Sounds"
        } else {
            &name
        };
        let fits = ((pw - 60.0) / if pixel { 8.2 } else { 6.6 }) as usize;
        let shown: String =
            if shown.chars().count() > fits { shown.chars().take(fits - 1).chain(['.', '.']).collect() } else { shown.to_owned() };
        pn.text(
            px + pw / 2.0,
            HEAD / 2.0,
            12.5,
            Al::Mid,
            if message.is_empty() { if r.hovered() || self.browsing { th.accent } else { th.ink } } else { th.second },
            &shown,
        );
        if !message.is_empty() {
            let since = Id::unique("message since");
            let (text, at): (String, f64) = pn.ui.data(|d| d.get_temp(since)).unwrap_or_default();
            if text != message {
                let entry = (message.clone(), now);
                pn.ui.data_mut(|d| d.insert_temp(since, entry));
            } else if now - at > 4.0 && pn.shared.learning.load(Relaxed) < 0 {
                pn.shared.say("");
            }
        }
    }

    fn browser(&mut self, pn: &mut Panel) {
        let th = pn.th;
        let (w, h) = (pn.size.x, pn.size.y - HEAD);
        let bar = if th.is_dark() { shade(th.panel, -0.1) } else { shade(th.panel, 0.1) };
        pn.fill(0.0, HEAD, w, h, 0.0, clear(bar, 0.93));
        let mut banks: Vec<String> = Vec::new();
        for p in &self.presets {
            if !banks.iter().any(|b| **b == *p.bank) {
                banks.push(p.bank.to_string());
            }
        }
        let left = 178.0;
        pn.fill(0.0, HEAD, left, h, 0.0, clear(Color32::BLACK, 0.12));
        let mut y = HEAD + 24.0;
        let step = ((h - 40.0) / (banks.len() + 2) as f32).min(27.0);
        for (key, name, count) in [
            ("".to_owned(), "All sounds".to_owned(), self.presets.len()),
            ("♥".into(), "Favourites".into(), self.presets.iter().filter(|p| self.favourites.contains(&p.name)).count()),
        ]
        .into_iter()
        .chain(banks.iter().map(|b| (b.clone(), b.clone(), self.presets.iter().filter(|p| *p.bank == **b).count())))
        {
            let r = pn
                .touch(("bank", key.as_str()), pn.rect(0.0, y - step / 2.0, left, step), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() {
                self.bank = key.clone();
                pn.set_num("scroll", 0.0);
            }
            let on = self.bank == key;
            if on {
                pn.fill(0.0, y - step / 2.0, 3.0, step, 0.0, th.accent);
            }
            pn.text(
                18.0,
                y,
                12.0,
                Al::Left,
                if on {
                    th.accent
                } else if r.hovered() {
                    th.ink
                } else {
                    between(th.dim, th.ink, 0.4)
                },
                &name,
            );
            pn.text(left - 14.0, y, 10.0, Al::Right, clear(th.dim, 0.7), &format!("{count}"));
            y += step;
        }

        // Search and what one can do with the current sound.
        let top = HEAD + 14.0;
        let field = pn.rect(left + 18.0, top, 210.0, 26.0);
        pn.p.rect_filled(field, th.round.min(6.0), between(th.back, if th.is_dark() { Color32::BLACK } else { Color32::WHITE }, 0.4));
        let edit = egui::TextEdit::singleline(&mut self.search)
            .font(FontId::proportional(13.0))
            .hint_text("Search")
            .frame(egui::Frame::NONE)
            .text_color(th.ink);
        pn.ui.put(field.shrink2(vec2(8.0, 4.0)), edit);
        let mut bx = w - 18.0;
        let mut action = |pn: &mut Panel, name: &str, bw: f32| {
            bx -= bw + 6.0;
            pn.button(name, bx + 6.0, top, bw, 26.0, false)
        };
        if action(pn, "Close", 54.0) {
            self.browsing = false;
        }
        if action(pn, "Folder", 58.0) {
            open(&preset::home().join("presets").join(self.spec.id));
        }
        let now = pn.shared.name();
        if self.presets.iter().any(|p| p.own && p.name == now) && action(pn, "Delete", 58.0) {
            pn.shared.say(match preset::delete(self.spec.id, &now) {
                Ok(()) => format!("{now} is deleted"),
                Err(e) => format!("Not deleted: {e}"),
            });
            self.reload();
        }
        if action(pn, "Random", 64.0) {
            self.shake(pn.link, 0.5);
            pn.mem.touched = true;
        }
        if action(pn, "Vary", 46.0) {
            self.shake(pn.link, 0.08);
            pn.mem.touched = true;
        }
        if action(pn, "Save as…", 72.0) {
            self.saving = Some(now.clone());
        }
        if let Some(mut name) = self.saving.take() {
            let area = pn.rect(left + 18.0, top + 34.0, 260.0, 28.0);
            pn.p.rect_filled(area, 5.0, th.back);
            let r = pn.ui.put(
                area.shrink2(vec2(8.0, 5.0)),
                egui::TextEdit::singleline(&mut name)
                    .font(FontId::proportional(13.0))
                    .hint_text("Name of the sound")
                    .frame(egui::Frame::NONE)
                    .text_color(th.ink),
            );
            r.request_focus();
            let ok = pn.button("Save", left + 286.0, top + 34.0, 56.0, 28.0, true) || pn.ui.input(|i| i.key_pressed(Key::Enter));
            let stop = pn.button("Cancel", left + 348.0, top + 34.0, 60.0, 28.0, false) || pn.ui.input(|i| i.key_pressed(Key::Escape));
            if ok && !name.trim().is_empty() {
                let values: Vec<f32> = (0..self.defs.len()).map(|i| self.defs[i].plain(pn.link.norm(i), self.defs.len())).collect();
                let arrays = pn.shared.arrays().into_iter().filter(|(k, _)| !is_personal(k)).collect();
                let text = preset::write(self.spec.id, name.trim(), &self.defs, &values, &arrays);
                pn.shared.say(match preset::save(self.spec.id, name.trim(), &text) {
                    Ok(()) => format!("{} is saved", name.trim()),
                    Err(e) => format!("Not saved: {e}"),
                });
                pn.shared.set_name(name.trim());
                self.reload();
            } else if !stop {
                self.saving = Some(name);
            }
        }

        // The list in columns.
        let list_top = top + if self.saving.is_some() { 74.0 } else { 40.0 };
        let shown = self.shown();
        let (x0, area_h) = (left + 18.0, HEAD + h - list_top - 10.0);
        let cols = (((w - x0 - 10.0) / 215.0) as usize).max(1);
        let cw = (w - x0 - 14.0) / cols as f32;
        let row = 27.0;
        let rows = shown.len().div_ceil(cols);
        let most = (rows as f32 * row - area_h).max(0.0);
        let area = pn.rect(x0, list_top, w - x0, area_h);
        let mut scroll = pn.num("scroll");
        if pn.ui.rect_contains_pointer(area) {
            scroll -= pn.ui.input(|i| i.smooth_scroll_delta.y);
        }
        scroll = scroll.clamp(0.0, most);
        pn.set_num("scroll", scroll);
        let whole = pn.p.clone();
        pn.p = whole.with_clip_rect(area);
        let mut load = None;
        for (k, index) in shown.iter().enumerate() {
            let (cx, cy) = (x0 + (k % cols) as f32 * cw, list_top + (k / cols) as f32 * row - scroll);
            if cy < list_top - row || cy > list_top + area_h {
                continue;
            }
            let p = &self.presets[*index];
            let on = p.name == now;
            let rect = pn.rect(cx, cy, cw - 6.0, row - 3.0).intersect(area);
            let r = pn.touch(("sound", *index), rect, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let star = pn
                .touch(("star", *index), pn.rect(cx, cy, 24.0, row - 3.0).intersect(area), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let fill = if on {
                clear(th.accent, 0.85)
            } else if r.hovered() || star.hovered() {
                clear(th.ink, 0.10)
            } else {
                clear(th.ink, 0.035)
            };
            pn.fill(cx, cy, cw - 6.0, row - 3.0, th.round.min(5.0), fill);
            let ink = if on { if bright(th.accent) > 0.5 { rgb(0x111315) } else { Color32::WHITE } } else { th.ink };
            let loved = self.favourites.contains(&p.name);
            heart(
                pn,
                cx + 13.0,
                cy + row / 2.0 - 1.5,
                if loved { th.second } else { clear(ink, if r.hovered() || star.hovered() { 0.4 } else { 0.16 }) },
            );
            pn.text(cx + 26.0, cy + row / 2.0 - 2.0, 12.0, Al::Left, ink, &p.name);
            if star.clicked() {
                if !self.favourites.remove(&p.name) {
                    self.favourites.insert(p.name.clone());
                }
                let all: Vec<_> = self.favourites.iter().map(String::as_str).collect();
                preset::set_setting(&format!("favourites.{}", self.spec.id), &all.join("|"));
            } else if r.clicked() {
                load = Some(*index);
            }
        }
        if shown.is_empty() {
            pn.text(
                x0 + 10.0,
                list_top + 20.0,
                13.0,
                Al::Left,
                th.dim,
                if self.bank == "♥" { "Click the heart of a sound to keep it here." } else { "Nothing found." },
            );
        }
        pn.p = whole;
        if most > 0.0 {
            let part = area_h / (rows as f32 * row);
            pn.fill(w - 7.0, list_top + (area_h * (1.0 - part)) * scroll / most, 4.0, area_h * part, 2.0, clear(th.ink, 0.25));
        }
        if let Some(p) = load.and_then(|k| self.fetch(k)) {
            self.load(pn.link, &p);
            pn.mem.touched = true;
        }
    }

    /// Moves the controls of the sound by chance.
    fn shake(&mut self, link: &mut dyn Link, amount: f32) {
        for i in 0..self.spec.defs.len() {
            let d = &self.defs[i];
            if d.personal || matches!(d.unit(), Some(crate::Unit::Db)) && amount > 0.3 {
                continue;
            }
            let old = link.norm(i);
            let new = if d.is_num() {
                (old + self.rng.bell() * amount).clamp(0.0, 1.0)
            } else if amount > 0.3 && self.rng.unit() < 0.4 {
                self.rng.unit()
            } else {
                continue;
            };
            let new = d.norm(d.plain(new, self.defs.len()), self.defs.len());
            link.begin(i);
            link.set(i, new);
            link.end(i);
        }
    }
}

fn heart(pn: &Panel, x: f32, y: f32, color: Color32) {
    if pn.th.text == Face::Pixel {
        pn.write(Face::Pixel, x, y, 9.0, Al::Mid, color, "♥");
        return;
    }
    pn.circle(x - 2.4, y - 1.6, 2.9, color);
    pn.circle(x + 2.4, y - 1.6, 2.9, color);
    pn.shape(&[(x - 4.9, y - 0.2), (x + 4.9, y - 0.2), (x, y + 5.4)], color);
}

/// Tables that belong to the player and not to a sound.
pub fn is_personal(name: &str) -> bool {
    matches!(name, "cc" | "scala") || name.starts_with("my ")
}

fn open(folder: &std::path::Path) {
    let _ = std::fs::create_dir_all(folder);
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = Command::new(program).arg(folder).spawn();
}

/// Menus and text fields in the colours of the plugin.
fn style(ctx: &egui::Context, th: &Theme) {
    let done = Id::unique("styled");
    if ctx.data(|d| d.get_temp::<bool>(done)).is_some() {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(done, true));
    ctx.set_theme(if th.is_dark() { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        s.visuals.panel_fill = th.back;
        s.visuals.window_fill = th.panel;
        s.visuals.window_stroke.color = th.line;
        s.visuals.override_text_color = Some(th.ink);
        s.visuals.selection.bg_fill = clear(th.accent, 0.55);
        s.visuals.widgets.hovered.weak_bg_fill = clear(th.accent, 0.3);
        s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = vec2(6.0, 3.0);
    });
    let _ = (Align2::CENTER_CENTER, pos2(0.0, 0.0));
}

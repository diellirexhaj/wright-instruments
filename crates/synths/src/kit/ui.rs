//! Parts of the windows for what the synthesizers share. Every one draws itself in the colours
//! and letters of the plugin it is in.

use super::arp::{A, LANES, LONGEST};
use super::chain::{self, K};
use super::env::{E, bend};
use super::lfo::{self, L};
use super::matrix::X;
use super::pixel::Dots;
use wright_core::face::*;

const TURN: std::ops::Range<f32> = 0.375..1.125;

/// Where a plugin has its connections.
pub struct Links {
    pub sources: &'static [&'static str],
    /// First parameter of the connections; only what is before it can be moved.
    pub at: usize,
    pub slots: usize,
}

/// Makes the settings for a child area without having to name their type, which the core keeps
/// to itself.
fn blank<U, B: Default, R>(_: &U, _: impl Fn(&mut U, B) -> R) -> B {
    B::default()
}

macro_rules! child {
    ($pn:expr, $rect:expr) => {{
        let mut b = blank(&*$pn.ui, |u, b| u.new_child(b));
        b.max_rect = Some($rect);
        $pn.ui.new_child(b)
    }};
}

/// A field for a line of text. Returns it when the player has changed it and leaves the field.
pub fn line_of_text(pn: &mut Panel, name: &'static str, x: f32, y: f32, w: f32, start: &str) -> Option<String> {
    let id = pn.ui.scope_id().with(name);
    let mut text: String = pn.ui.data(|d| d.get_temp(id)).unwrap_or_else(|| start.to_owned());
    let mut child = child!(pn, pn.rect(x, y, w, 22.0));
    child.set_width(w);
    let r = child.text_edit_singleline(&mut text);
    let new = id.with("new");
    if r.changed() {
        pn.ui.data_mut(|d| d.insert_temp(new, true));
    }
    let done = r.lost_focus() && pn.ui.data(|d| d.get_temp::<bool>(new)).unwrap_or(false);
    if done {
        pn.ui.data_mut(|d| d.insert_temp(new, false));
    }
    pn.ui.data_mut(|d| d.insert_temp(id, text.clone()));
    done.then_some(text)
}

impl Links {
    fn param(&self, slot: usize, x: X) -> usize {
        self.at + slot * X::N + x as usize
    }

    /// The connection from a source to a control.
    fn find(&self, pn: &Panel, source: usize, to: usize) -> Option<usize> {
        (0..self.slots).find(|k| pn.pick_of(self.param(*k, X::FROM)) == source && pn.pick_of(self.param(*k, X::TO)) == to + 1)
    }

    pub fn set(&self, pn: &mut Panel, source: usize, to: usize, amount: f32) {
        let slot = self
            .find(pn, source, to)
            .or_else(|| (0..self.slots).find(|k| pn.pick_of(self.param(*k, X::FROM)) == 0 || pn.pick_of(self.param(*k, X::TO)) == 0));
        let Some(slot) = slot else {
            pn.shared.say("All connections are in use");
            return;
        };
        pn.set(self.param(slot, X::FROM), source as f32);
        pn.set(self.param(slot, X::TO), to as f32 + 1.0);
        pn.set(self.param(slot, X::AMOUNT), amount);
    }

    fn cut(&self, pn: &mut Panel, slot: usize) {
        for x in [X::FROM, X::TO, X::AMOUNT, X::VIA, X::SHAPE] {
            pn.set(self.param(slot, x), 0.0);
        }
    }

    /// How many controls a source moves.
    pub fn uses(&self, pn: &Panel, source: usize) -> usize {
        (0..self.slots).filter(|k| pn.pick_of(self.param(*k, X::FROM)) == source && pn.pick_of(self.param(*k, X::TO)) > 0).count()
    }

    /// Draws thin arcs that show how far a control is moved, one for each connection.
    fn rings(&self, pn: &Panel, p: usize, x: f32, y: f32, r: f32) {
        let mut out = 0.0;
        for k in 0..self.slots {
            if pn.pick_of(self.param(k, X::TO)) != p + 1 {
                continue;
            }
            let (from, amount) = (pn.pick_of(self.param(k, X::FROM)), pn.v(self.param(k, X::AMOUNT)));
            if from == 0 || amount == 0.0 {
                continue;
            }
            span(pn, x, y, r * 1.2 + 2.2 * out, pn.norm(p), amount, 1.8, self.color(pn, from));
            out += 1.0;
            if out > 2.0 {
                break;
            }
        }
    }

    /// Each family of sources has its own colour.
    pub fn color(&self, pn: &Panel, source: usize) -> Color32 {
        let name = self.sources[source.min(self.sources.len() - 1)];
        let th = pn.th;
        if name.starts_with("Env") {
            th.accent
        } else if name.starts_with("LFO") {
            th.second
        } else if name.starts_with("Macro") {
            rgb(0xffc857)
        } else {
            between(th.ink, rgb(0x8fa8ff), 0.6)
        }
    }

    /// While a source is chosen, turning a control sets how far that source moves it. Returns
    /// the amount, or nothing if no source is chosen.
    fn assign(&self, pn: &mut Panel, p: usize, x: f32, y: f32, r: f32, n: f32) -> Option<(f32, bool)> {
        let source = pn.num("assign") as usize;
        if source == 0 || p >= self.at || !pn.defs[p].is_num() {
            self.rings(pn, p, x, y, r);
            return None;
        }
        let hit = pn.touch(("assign", p), Rect::from_center_size(pn.at(x, y), Vec2::splat(r * 2.5)), Sense::click_and_drag());
        let slot = self.find(pn, source, p);
        let mut amount = slot.map_or(0.0, |k| pn.v(self.param(k, X::AMOUNT)));
        if hit.dragged() {
            amount = (amount - hit.drag_delta().y / 150.0 + hit.drag_delta().x / 400.0).clamp(-1.0, 1.0);
            self.set(pn, source, p, amount);
        } else if hit.double_clicked()
            && let Some(k) = slot
        {
            self.cut(pn, k);
            amount = 0.0;
        }
        let color = self.color(pn, source);
        let near = hit.hovered() || hit.dragged();
        pn.hoop(x, y, r * 1.25, 1.0, clear(color, if near { 0.9 } else { 0.35 }));
        span(pn, x, y, r * 1.25, n, amount, 3.4, color);
        Some((amount, near))
    }

    /// A knob that also shows what moves it.
    pub fn knob(&self, pn: &mut Panel, p: usize, x: f32, y: f32, r: f32) {
        let th = pn.th;
        let source = pn.num("assign") as usize;
        if source == 0 || p >= self.at || !pn.defs[p].is_num() {
            pn.dial(p, x, y, r);
            self.rings(pn, p, x, y, r);
            return;
        }
        let (n, _) = pn.bare_knob(th.knob, th.cap, p, x, y, r);
        let Some((amount, near)) = self.assign(pn, p, x, y, r, n) else {
            return;
        };
        if amount != 0.0 || near {
            pn.say(x, y + r + 13.0, 11.0, Al::Mid, self.color(pn, source), &format!("{:+.0} %", amount * 100.0));
        } else {
            pn.say(x, y + r + 13.0, 11.0, Al::Mid, th.dim, pn.defs[p].name);
        }
    }

    /// A knob without its name, for places that write their own.
    pub fn bare(&self, pn: &mut Panel, p: usize, x: f32, y: f32, r: f32) {
        let th = pn.th;
        let (n, _) = pn.bare_knob(th.knob, th.cap, p, x, y, r);
        self.assign(pn, p, x, y, r, n);
    }

    pub fn knobs(&self, pn: &mut Panel, all: &[usize], x: f32, y: f32, r: f32, step: f32) {
        for (k, p) in all.iter().enumerate() {
            self.knob(pn, *p, x + k as f32 * step, y, r);
        }
    }

    /// A fader that also shows what moves it.
    pub fn fader(&self, pn: &mut Panel, p: usize, x: f32, y: f32, h: f32) {
        pn.fader(p, x, y, h);
        let source = pn.num("assign") as usize;
        let n = pn.norm(p);
        let bar = |pn: &Panel, amount: f32, side: f32, color: Color32| {
            let (a, b) = (y + h * (1.0 - n), y + h * (1.0 - (n + amount).clamp(0.0, 1.0)));
            pn.block(x + side, a.min(b), 3.0, (a - b).abs().max(1.0), 1.0, color);
        };
        if source == 0 || p >= self.at {
            for k in 0..self.slots {
                let (from, amount) = (pn.pick_of(self.param(k, X::FROM)), pn.v(self.param(k, X::AMOUNT)));
                if pn.pick_of(self.param(k, X::TO)) == p + 1 && from > 0 && amount != 0.0 {
                    bar(pn, amount, 13.0, self.color(pn, from));
                }
            }
            return;
        }
        let hit = pn.touch(("assign", p), Rect::from_center_size(pn.at(x, y + h / 2.0), vec2(30.0, h + 14.0)), Sense::click_and_drag());
        let slot = self.find(pn, source, p);
        let mut amount = slot.map_or(0.0, |k| pn.v(self.param(k, X::AMOUNT)));
        if hit.dragged() {
            amount = (amount - hit.drag_delta().y / h).clamp(-1.0, 1.0);
            self.set(pn, source, p, amount);
        } else if hit.double_clicked()
            && let Some(k) = slot
        {
            self.cut(pn, k);
        }
        let color = self.color(pn, source);
        pn.edge(x - 15.0, y - 9.0, 30.0, h + 18.0, 3.0, 1.0, clear(color, if hit.hovered() || hit.dragged() { 0.9 } else { 0.35 }));
        bar(pn, amount, 11.0, color);
    }

    /// A button for a source: a click chooses it, a second one lets go again.
    pub fn chip(&self, pn: &mut Panel, source: usize, name: &str, x: f32, y: f32, w: f32, h: f32) {
        let on = pn.num("assign") as usize == source;
        let color = self.color(pn, source);
        let r = pn.touch(("chip", source), pn.rect(x, y, w, h), Sense::click());
        if r.clicked() {
            pn.set_num("assign", if on { 0.0 } else { source as f32 });
        }
        let th = pn.th;
        let round = if th.text == Face::Pixel { 0.0 } else { h / 2.0 };
        pn.block(x, y, w, h, round, if on { color } else { between(th.panel, color, if r.hovered() { 0.34 } else { 0.16 }) });
        pn.edge(x, y, w, h, round, 1.0, clear(color, if on { 1.0 } else { 0.45 }));
        pn.say(x + w / 2.0, y + h / 2.0, 10.5, Al::Mid, if on { rgb(0x0b0d12) } else { th.ink }, name);
        if !on && self.uses(pn, source) > 0 {
            pn.spot(x + w - 6.0, y + 4.0, 2.6, color);
        }
    }

    /// How far the columns behind the target move to the left in narrow windows.
    fn narrow(cw: f32) -> f32 {
        (597.0 - cw).clamp(0.0, 40.0)
    }

    /// All connections in two columns of rows.
    pub fn page(&self, pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
        let th = pn.th;
        let rows = self.slots.div_ceil(2);
        let (cw, rh) = ((w - 14.0) / 2.0, h / rows as f32);
        let s = Self::narrow(cw);
        for k in 0..self.slots {
            let (cx, cy) = (x + (k / rows) as f32 * (cw + 14.0), y + (k % rows) as f32 * rh);
            let p = |x: X| self.param(k, x);
            let from = pn.pick_of(p(X::FROM));
            let on = from > 0 && pn.pick_of(p(X::TO)) > 0;
            let color = if from > 0 { self.color(pn, from) } else { th.dim };
            pn.block(cx, cy + 1.0, cw, rh - 3.0, 5.0, between(th.panel, color, if on { 0.10 } else { 0.0 }));
            pn.block(cx, cy + 1.0, 3.0, rh - 3.0, 1.0, clear(color, if on { 1.0 } else { 0.25 }));
            pn.say(cx + 16.0, cy + rh / 2.0, 11.0, Al::Mid, if on { th.ink } else { th.dim }, &format!("{}", k + 1));
            let by = cy + (rh - 22.0) / 2.0 - 1.0;
            pn.list(p(X::FROM), cx + 28.0, by, 94.0);
            self.pick_target(pn, k, cx + 126.0, by, 146.0 - s);
            // The amount, with nothing in the middle.
            let (bx, bw) = (cx + 284.0 - s, 74.0);
            let r = pn.touch(("amount", k), pn.rect(bx - 4.0, by - 2.0, bw + 8.0, 26.0), Sense::click_and_drag());
            if r.dragged() {
                let v = (pn.v(p(X::AMOUNT)) + 2.0 * r.drag_delta().x / bw).clamp(-1.0, 1.0);
                pn.set(p(X::AMOUNT), v);
            } else if r.double_clicked() {
                pn.set(p(X::AMOUNT), 0.0);
            }
            let v = pn.v(p(X::AMOUNT));
            let mid = bx + bw / 2.0;
            pn.block(bx, by + 8.0, bw, 6.0, 3.0, between(th.back, Color32::BLACK, 0.4));
            pn.block(mid + v.min(0.0) * bw / 2.0, by + 8.0, v.abs() * bw / 2.0, 6.0, 3.0, color);
            pn.line((mid, by + 5.0), (mid, by + 17.0), 1.0, clear(th.ink, 0.35));
            pn.spot(mid + v * bw / 2.0, by + 11.0, if r.hovered() || r.dragged() { 6.5 } else { 5.0 }, if on { th.ink } else { th.dim });
            pn.say(bx + bw + 40.0, by + 11.0, 11.0, Al::Right, if on { th.ink } else { th.dim }, &format!("{:+.0} %", v * 100.0));
            pn.list(p(X::VIA), cx + 404.0 - s, by, 84.0);
            pn.list(p(X::SHAPE), cx + 492.0 - s, by, 80.0);
            if on && pn.key("×", cx + cw - 21.0, by + 2.0, 18.0, 18.0, false) {
                self.cut(pn, k);
            }
        }
    }

    /// Names over the columns of [`Links::page`].
    pub fn page_names(&self, pn: &Panel, x: f32, y: f32, w: f32) {
        let cw = (w - 14.0) / 2.0;
        let s = Self::narrow(cw);
        for k in 0..2 {
            let cx = x + k as f32 * (cw + 14.0);
            for (at, name) in [(28.0, "From"), (126.0, "To"), (284.0 - s, "How far"), (404.0 - s, "Times"), (492.0 - s, "Shape")] {
                if at < cw - 30.0 {
                    pn.say(cx + at + 2.0, y, 10.5, Al::Left, pn.th.dim, name);
                }
            }
        }
    }

    /// A list of all controls, sorted by their pages.
    fn pick_target(&self, pn: &mut Panel, slot: usize, x: f32, y: f32, w: f32) {
        let i = self.param(slot, X::TO);
        let th = pn.th;
        let now = pn.pick_of(i);
        let text = if now == 0 { "—".to_owned() } else { format!("{}: {}", short(pn.defs[now - 1].page), pn.defs[now - 1].name) };
        let mut chosen = None;
        let defs = pn.defs;
        let end = self.at;
        let mut child = child!(pn, pn.rect(x, y, w, 22.0));
        // The button is as wide as the field, because its text is: spaces that nobody sees.
        let wide = " ".repeat((w / 3.6) as usize);
        let r = child.menu_button(wide, |ui| {
            ui.set_min_width(150.0);
            if ui.button("Nothing").clicked() {
                chosen = Some(0);
                ui.close();
            }
            let mut k = 0;
            while k < end {
                let page = defs[k].page;
                let n = defs[k..end].iter().take_while(|d| d.page == page).count();
                if defs[k..k + n].iter().any(|d| d.is_num()) {
                    ui.menu_button(page, |ui| {
                        for (j, d) in defs[k..k + n].iter().enumerate().filter(|d| d.1.is_num()) {
                            if ui.button(d.name).clicked() {
                                chosen = Some(k + j + 1);
                                ui.close();
                            }
                        }
                    });
                }
                k += n;
            }
        });
        let near = r.response.hovered();
        pn.block(
            x,
            y,
            w,
            22.0,
            5.0,
            if light(th.back) > 0.5 { between(th.panel, Color32::WHITE, 0.45) } else { between(th.back, Color32::BLACK, 0.35) },
        );
        pn.edge(x, y, w, 22.0, 5.0, 1.0, if near { th.accent } else { th.line });
        let fits = ((w - 14.0) / 6.0) as usize;
        let text: String = if text.chars().count() > fits { text.chars().take(fits - 1).chain(['…']).collect() } else { text };
        pn.say(x + 8.0, y + 11.0, 11.5, Al::Left, if now == 0 { th.dim } else { th.ink }, &text);
        if let Some(k) = chosen {
            pn.set(i, k as f32);
        }
    }
}

/// Long page names cut down for narrow fields.
fn short(page: &str) -> String {
    page.replace("Oscillator ", "Osc ").replace("Envelope ", "Env ").replace("Own LFO ", "LFO ").replace("Arpeggiator", "Arp")
}

/// Part of a ring from the place of a knob on.
#[allow(clippy::too_many_arguments)]
fn span(pn: &Panel, x: f32, y: f32, r: f32, n: f32, amount: f32, width: f32, color: Color32) {
    if amount == 0.0 {
        return;
    }
    let at = |n: f32| TURN.start + n.clamp(0.0, 1.0) * (TURN.end - TURN.start);
    let (a, b) = (at(n), at(n + amount));
    draw::arc(&pn.p, pn.at(x, y), r, a.min(b), a.max(b) + 0.002, width, color);
}

/// Small pictures side by side, of which one is chosen. `f` gives the height of picture `k` at
/// a place from 0 to 1.
#[allow(clippy::too_many_arguments)]
pub fn pictures(pn: &mut Panel, p: usize, n: usize, x: f32, y: f32, w: f32, h: f32, color: Color32, f: impl Fn(usize, f32) -> f32) {
    let th = pn.th;
    let step = w / n as f32;
    let now = pn.pick_of(p);
    for k in 0..n {
        let bx = x + k as f32 * step;
        let name = pn.defs[p].text(k as f32, pn.defs);
        let r = pn.touch(("picture", p, k), pn.rect(bx, y, step, h), Sense::click()).on_hover_text(name);
        if r.clicked() {
            pn.set(p, k as f32);
        }
        let round = if th.text == Face::Pixel { 0.0 } else { th.round.min(4.0) };
        let on = k == now;
        pn.block(
            bx + 1.0,
            y,
            step - 2.0,
            h,
            round,
            if on { color } else { between(th.panel, th.ink, if r.hovered() { 0.20 } else { 0.08 }) },
        );
        let ink = if on { if light(color) > 0.45 { rgb(0x101214) } else { Color32::WHITE } } else { clear(th.ink, 0.75) };
        let (gx, gw, gh) = (bx + 5.0, step - 10.0, h - 8.0);
        pn.graph(gx, y + 4.0, gw, gh, 40, ink, false, |j| 0.5 + 0.44 * f(k, j as f32 / 39.0));
    }
}

/// Buttons in a row that turn pages. Returns the open one.
#[allow(clippy::too_many_arguments)]
pub fn tabs(pn: &mut Panel, name: &'static str, all: &[&str], x: f32, y: f32, w: f32, h: f32) -> usize {
    let step = w / all.len() as f32;
    for (k, t) in all.iter().enumerate() {
        let on = pn.num(name) as usize == k;
        if pn.key(t, x + k as f32 * step + 1.0, y, step - 2.0, h, on) {
            pn.set_num(name, k as f32);
        }
    }
    (pn.num(name) as usize).min(all.len() - 1)
}

/// An envelope with all its parts; the corners can be dragged. `now` is its value in the newest
/// voice.
#[allow(clippy::too_many_arguments)]
pub fn envelope(pn: &mut Panel, at: usize, x: f32, y: f32, w: f32, h: f32, now: f32, color: Color32) {
    pn.glass(x, y, w, h);
    let i = |e: E| at + e as usize;
    let n = |pn: &Panel, e: E| pn.norm(i(e));
    let (x0, y0, w0, h0) = (x + 8.0, y + 8.0, w - 16.0, h - 16.0);
    let part = w0 / 5.2;
    let delay = x0 + 0.5 * part * n(pn, E::DELAY);
    let top = delay + part * n(pn, E::ATTACK);
    let hold = top + 0.7 * part * n(pn, E::HOLD);
    let fall = hold + part * n(pn, E::DECAY);
    let level = y0 + h0 * (1.0 - pn.v(i(E::SUSTAIN)));
    let keep = (x0 + 3.9 * part).max(fall);
    let end = keep + 1.25 * part * n(pn, E::RELEASE);
    let (rise, down) = (pn.v(i(E::RISE)), pn.v(i(E::FALL)));
    let base = y0 + h0;
    let mut line = vec![(x0, base), (delay, base)];
    let mut bow = |a: (f32, f32), b: (f32, f32), c: f32| {
        line.extend((1..=18).map(|k| {
            let t = k as f32 / 18.0;
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * bend(t, c))
        }));
    };
    bow((delay, base), (top, y0), rise);
    bow((top, y0), (hold, y0), 0.0);
    bow((hold, y0), (fall, level), down);
    bow((fall, level), (keep, level), 0.0);
    bow((keep, level), (end, base), down);
    let on_screen: Vec<_> = line.iter().map(|q| pn.at(q.0, q.1)).collect();
    draw::under(&pn.p, &on_screen, pn.at(0.0, base).y, clear(color, 0.34), clear(color, 0.03));
    pn.line((keep, y0), (keep, base), 1.0, clear(glass_ink(pn), 0.08));
    pn.curve(&line, 1.8, color);
    if now > 0.002 {
        let ny = base - h0 * now.clamp(0.0, 1.0);
        pn.line((x0, ny), (x0 + w0, ny), 1.0, clear(color, 0.35));
        pn.spot(x0 + 2.0, ny, 3.0, color);
    }
    let corners = [
        (delay, base, E::DELAY, None, 0.5),
        (top, y0, E::ATTACK, None, 1.0),
        (hold, y0, E::HOLD, None, 0.7),
        (fall, level, E::DECAY, Some(E::SUSTAIN), 1.0),
        (end, base, E::RELEASE, None, 1.25),
    ];
    for (k, (cx, cy, p, q, scale)) in corners.into_iter().enumerate() {
        // Hold sits beside the peak, so that both can be caught.
        let aside = if k == 2 { 9.0 } else { 0.0 };
        let r = pn.touch(("corner", at, k), Rect::from_center_size(pn.at(cx + aside, cy), Vec2::splat(15.0)), Sense::drag());
        if r.dragged() {
            let v = pn.norm(i(p)) + r.drag_delta().x / (part * scale);
            pn.set_norm(i(p), v.clamp(0.0, 1.0));
            if let Some(q) = q {
                let v = pn.norm(i(q)) - r.drag_delta().y / h0;
                pn.set_norm(i(q), v.clamp(0.0, 1.0));
            }
        }
        let near = r.hovered() || r.dragged();
        if near || !matches!(k, 0 | 2) {
            pn.spot(cx + if near { aside } else { 0.0 }, cy, if near { 5.5 } else { 3.6 }, glass_ink(pn));
        }
        if near {
            let d = &pn.defs[i(p)];
            let text = format!("{} {}", d.name, d.text(pn.v(i(p)), pn.defs));
            pn.say(x + w - 10.0, y + 12.0, 10.5, Al::Right, glass_ink(pn), &text);
        }
    }
    // The bends are pulled in the middle of each slope.
    for (k, (a, b, p)) in [((delay, base), (top, y0), E::RISE), ((hold, y0), (fall, level), E::FALL)].into_iter().enumerate() {
        if (b.0 - a.0).abs() < 16.0 {
            continue;
        }
        let c = pn.v(i(p));
        let (mx, my) = (0.5 * (a.0 + b.0), a.1 + (b.1 - a.1) * bend(0.5, c));
        let r = pn.touch(("bow", at, k), Rect::from_center_size(pn.at(mx, my), Vec2::splat(13.0)), Sense::drag());
        if r.dragged() {
            let sign = if k == 0 { -1.0 } else { 1.0 };
            pn.set(i(p), (c + sign * r.drag_delta().y / 45.0).clamp(-1.0, 1.0));
        }
        pn.hoop(mx, my, if r.hovered() { 4.5 } else { 3.0 }, 1.2, clear(glass_ink(pn), 0.8));
    }
}

/// Picture of a slow wave.
#[allow(clippy::too_many_arguments)]
pub fn wave(pn: &Panel, points: &[[f32; 3]], x: f32, y: f32, w: f32, h: f32, color: Color32, fill: bool) {
    let n = (w / 1.5).clamp(12.0, 260.0) as usize;
    pn.graph(x, y, w, h, n, color, fill, |k| lfo::height(points, (k as f32 / (n - 1) as f32).min(0.9999)));
}

/// Steps in a turn that points stick to.
pub const GRIDS: [&str; 6] = ["8", "16", "12", "6", "4", "off"];

/// The field in which a slow wave is drawn. A click makes a point, a double click takes it away,
/// the lines between are bent by pulling them, and with the control key steps are painted.
#[allow(clippy::too_many_arguments)]
pub fn wave_editor(pn: &mut Panel, table: &str, at: usize, x: f32, y: f32, w: f32, h: f32, turn: f32, color: Color32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let grid = [8.0, 16.0, 12.0, 6.0, 4.0, 1.0][(pn.num("grid") as usize).min(5)];
    let (x0, y0, w0, h0) = (x + 7.0, y + 7.0, w - 14.0, h - 14.0);
    for k in 1..grid as usize {
        let gx = x0 + w0 * k as f32 / grid;
        pn.line((gx, y0), (gx, y0 + h0), 1.0, clear(glass_ink(pn), if k * 4 % grid as usize == 0 { 0.12 } else { 0.05 }));
    }
    pn.line((x0, y0 + h0 / 2.0), (x0 + w0, y0 + h0 / 2.0), 1.0, clear(glass_ink(pn), 0.12));
    let kind = pn.pick_of(at + L::KIND as usize);
    if kind > 0 {
        // What nobody can draw is shown as a sign of what it does.
        let (mut r, mut last) = (0.31f32, 0.5);
        let n = 48;
        let list: Vec<f32> = (0..n)
            .map(|k| {
                r = 3.93 * r * (1.0 - r);
                if kind > 1 {
                    last += (r - last) * if kind == 2 { 0.16 } else { 0.55 };
                } else if k % 4 == 0 {
                    last = r;
                }
                last
            })
            .collect();
        pn.graph(x0, y0, w0, h0, n, color, true, |k| list[k]);
        pn.say(x + w - 12.0, y + 14.0, 10.5, Al::Right, th.dim, lfo::KINDS[kind]);
        return;
    }
    let mut points = pn.shared.array(table).map(|t| lfo::unpack(&t)).filter(|p| p.len() > 1).unwrap_or_else(|| lfo::STARTS[0].1.to_vec());
    let spot = |p: &[f32; 3]| (x0 + w0 * p[0], y0 + h0 * (1.0 - p[1]));
    let (free, paint) = pn.ui.input(|i| (i.modifiers.shift, i.modifiers.command));
    let snap = |t: f32| {
        let s = (t * grid).round() / grid;
        if free || grid < 2.0 || (s - t).abs() * w0 > 7.0 { t } else { s }
    };
    let origin = pn.origin;
    let place = |q: Vec2| (((q.x - x0) / w0).clamp(0.0, 1.0), (1.0 - (q.y - y0) / h0).clamp(0.0, 1.0));
    let back = pn.touch(("wave", table), pn.rect(x, y, w, h), Sense::click_and_drag());
    let mut changed = false;
    if let Some(q) = back.interact_pointer_pos() {
        let (t, v) = place(q - origin);
        if back.dragged() && paint && grid >= 2.0 {
            // One flat step instead of whatever was there.
            let a = (t.min(0.9999) * grid).floor() / grid;
            let b = a + 1.0 / grid;
            let (before, after) = (lfo::height(&points, (a - 1e-4).max(0.0)), lfo::height(&points, (b + 1e-4).min(0.9999)));
            points.retain(|p| p[0] < a - 1e-3 || p[0] > b + 1e-3);
            let k = points.partition_point(|p| p[0] < a);
            let mut new = vec![[a, v, 0.0], [b, v, 0.0]];
            if a > 0.0 {
                new.insert(0, [a, before, 0.0]);
            }
            if b < 0.999 {
                new.push([b, after, 0.0]);
            }
            points.splice(k..k, new);
            changed = points.len() <= lfo::POINTS;
        } else if back.clicked() && points.len() < lfo::POINTS {
            let t = snap(t);
            let k = points.partition_point(|p| p[0] < t).clamp(1, points.len() - 1);
            points.insert(k, [t, v, 0.0]);
            changed = true;
        }
    }
    wave(pn, &points, x0, y0, w0, h0, color, true);
    let last = points.len() - 1;
    for k in 0..last {
        let (a, b) = (points[k], points[k + 1]);
        if (b[0] - a[0]) * w0 < 22.0 || (b[1] - a[1]).abs() < 0.02 {
            continue;
        }
        let (mx, my) = spot(&[0.5 * (a[0] + b[0]), a[1] + (b[1] - a[1]) * bend(0.5, a[2]), 0.0]);
        let r = pn.touch(("bow", table, k), Rect::from_center_size(pn.at(mx, my), Vec2::splat(12.0)), Sense::click_and_drag());
        if r.dragged() {
            points[k][2] = (a[2] - r.drag_delta().y / 45.0 * (b[1] - a[1]).signum()).clamp(-1.0, 1.0);
            changed = true;
        } else if r.double_clicked() {
            points[k][2] = 0.0;
            changed = true;
        }
        pn.hoop(mx, my, if r.hovered() { 4.5 } else { 2.6 }, 1.0, clear(glass_ink(pn), 0.55));
    }
    let mut gone = None;
    for k in 0..=last {
        let (px, py) = spot(&points[k]);
        let r = pn.touch(("point", table, k), Rect::from_center_size(pn.at(px, py), Vec2::splat(14.0)), Sense::click_and_drag());
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            let (t, v) = place(q - origin);
            points[k][1] = v;
            if k > 0 && k < last {
                points[k][0] = snap(t).clamp(points[k - 1][0], points[k + 1][0]);
            }
            changed = true;
        }
        if r.double_clicked() && k > 0 && k < last {
            gone = Some(k);
        }
        pn.spot(px, py, if r.hovered() || r.dragged() { 5.5 } else { 3.6 }, if r.hovered() { glass_ink(pn) } else { shade(color, 0.35) });
    }
    if let Some(k) = gone {
        points.remove(k);
        changed = true;
    }
    if changed {
        pn.shared.set_array(table, lfo::pack(&points));
        pn.mem.touched = true;
    }
    let t = turn.clamp(0.0, 1.0);
    let v = lfo::height(&points, t.min(0.9999));
    pn.line((x0 + w0 * t, y0), (x0 + w0 * t, y0 + h0), 1.0, clear(color, 0.35));
    pn.glow(x0 + w0 * t, y0 + h0 * (1.0 - v), 11.0, clear(color, 0.7));
    pn.spot(x0 + w0 * t, y0 + h0 * (1.0 - v), 3.2, glass_ink(pn));
}

/// Small pictures of waves to start from.
#[allow(clippy::too_many_arguments)]
pub fn wave_starts(pn: &mut Panel, table: &str, x: f32, y: f32, w: f32, h: f32, cols: usize, color: Color32) {
    let rows = lfo::STARTS.len().div_ceil(cols);
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    for (k, (name, points)) in lfo::STARTS.iter().enumerate() {
        let (cx, cy) = (x + (k % cols) as f32 * cw, y + (k / cols) as f32 * ch);
        let r = pn.touch(("start", table, k), pn.rect(cx, cy, cw - 3.0, ch - 3.0), Sense::click()).on_hover_text(*name);
        pn.block(cx, cy, cw - 3.0, ch - 3.0, 4.0, between(pn.th.panel, pn.th.ink, if r.hovered() { 0.18 } else { 0.07 }));
        wave(pn, points, cx + 4.0, cy + 4.0, cw - 11.0, ch - 11.0, if r.hovered() { pn.th.ink } else { color }, false);
        if r.clicked() {
            pn.shared.set_array(table, lfo::pack(points));
            pn.mem.touched = true;
        }
    }
}

/// Loudness and length of the steps of some rhythms.
const RHYTHMS: [(&str, &[f32], &[f32]); 8] = [
    ("Straight", &[0.8], &[0.5]),
    ("Accents", &[1.0, 0.5, 0.65, 0.5], &[0.6, 0.4, 0.4, 0.4]),
    ("Gallop", &[1.0, 0.0, 0.7, 0.8], &[0.7, 0.5, 0.4, 0.4]),
    ("Off beat", &[0.0, 0.0, 1.0, 0.0], &[0.5, 0.5, 0.9, 0.5]),
    ("3-3-2", &[1.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.9, 0.0], &[0.9, 0.5, 0.5, 0.9, 0.5, 0.5, 0.7, 0.5]),
    ("Waltz", &[1.0, 0.0, 0.6, 0.0, 0.6, 0.0], &[0.8, 0.5, 0.4, 0.5, 0.4, 0.5]),
    ("Broken", &[1.0, 0.0, 0.0, 0.8, 0.0, 0.7, 0.0, 0.0, 0.9, 0.0, 0.6, 0.0, 0.0, 0.8, 0.7, 0.0], &[0.6, 0.5, 0.5, 0.4]),
    ("Swell", &[0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0], &[0.3, 0.35, 0.4, 0.45, 0.5, 0.6, 0.7, 0.9]),
];

/// The arpeggiator and its four rows of steps. `shown` is the step that sounds, or -1.
#[allow(clippy::too_many_arguments)]
pub fn arpeggiator(pn: &mut Panel, links: &Links, at: usize, x: f32, y: f32, w: f32, h: f32, shown: f32) {
    let th = pn.th;
    let p = |a: A| at + a as usize;
    pn.group(x, y, w, 92.0, "");
    pn.onoff(p(A::ON), x + 16.0, y + 30.0, "Playing by itself");
    pn.onoff(p(A::LATCH), x + 16.0, y + 60.0, "Keep playing");
    pn.list_named(p(A::MODE), x + 176.0, y + 42.0, 130.0);
    pn.list_named(p(A::RATE), x + 318.0, y + 42.0, 90.0);
    links.knobs(pn, &[p(A::STEPS), p(A::OCTAVES), p(A::GATE), p(A::SWING), p(A::CHANCE)], x + 460.0, y + 40.0, 19.0, 78.0);
    // Rhythms to start from; the notes stay as they are.
    let rx = x + 860.0;
    let bw = (x + w - rx - 6.0) / 4.0;
    for (k, (name, level, length)) in RHYTHMS.iter().enumerate() {
        if pn.key(name, rx + (k % 4) as f32 * bw, y + 16.0 + (k / 4) as f32 * 32.0, bw - 6.0, 26.0, false) {
            for (table, row) in [(LANES[0].0, level), (LANES[2].0, length)] {
                pn.shared.set_array(table, (0..LONGEST).map(|j| row[j % row.len()]).collect());
            }
            pn.set(p(A::STEPS), if level.len() % 3 == 0 { 12.0 } else { 16.0 });
            pn.mem.touched = true;
        }
    }
    let n = (pn.v(p(A::STEPS)) as usize).clamp(1, LONGEST);
    let names = ["Loudness", "Pitch", "Length", "Movement"];
    let gap = 10.0;
    let rh = (h - 92.0 - 4.0 * gap) / 4.0;
    for (k, (table, low, high, start)) in LANES.into_iter().enumerate() {
        let ry = y + 92.0 + gap + k as f32 * (rh + gap);
        pn.glass(x, ry, w, rh);
        let (bx, bw) = (x + 96.0, w - 108.0);
        let color = on_glass(pn, if k == 3 { th.second } else { th.accent });
        pn.title(x + 14.0, ry + 18.0, 12.5, Al::Left, color, names[k]);
        let step = bw / n as f32;
        for j in (0..n).filter(|j| j / 4 % 2 == 0) {
            pn.block(bx + j as f32 * step, ry + 4.0, step, rh - 8.0, 0.0, clear(glass_ink(pn), 0.035));
        }
        if (0.0..n as f32).contains(&shown) {
            pn.block(bx + shown * step, ry + 4.0, step, rh - 8.0, 0.0, clear(color, 0.16));
        }
        if low < 0.0 {
            let zy = ry + 8.0 + (rh - 16.0) * high / (high - low);
            pn.line((bx, zy), (bx + bw, zy), 1.0, clear(glass_ink(pn), 0.25));
        }
        if let Some(j) = steps(pn, table, bx, ry + 8.0, bw, rh - 16.0, n, (low, high), start, color, k == 1) {
            let v = pn.shared.array(table).and_then(|t| t.get(j).copied()).unwrap_or(start);
            let text = match k {
                1 => format!("{v:+.0} st"),
                0 if v <= 0.0 => "rest".into(),
                _ => format!("{:.0} %", v * 100.0),
            };
            pn.say(x + 14.0, ry + 36.0, 11.0, Al::Left, glass_ink(pn), &format!("{}: {text}", j + 1));
        }
        if pn.key("Clear", x + 14.0, ry + rh - 26.0, 52.0, 18.0, false) {
            pn.shared.set_array(table, vec![start; LONGEST]);
            pn.mem.touched = true;
        }
    }
}

/// Like the bars of the core, but only the first `n` of a longer table are shown, and whole
/// numbers stay whole.
#[allow(clippy::too_many_arguments)]
pub fn steps(
    pn: &mut Panel,
    table: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    n: usize,
    range: (f32, f32),
    start: f32,
    color: Color32,
    whole: bool,
) -> Option<usize> {
    let r = pn.touch(("steps", table), pn.rect(x, y, w, h), Sense::click_and_drag());
    let step = w / n as f32;
    let mut under = None;
    if let Some(at) = r.interact_pointer_pos().or(r.hover_pos()) {
        let q = at - pn.origin;
        let k = ((q.x - x) / step).clamp(0.0, n as f32 - 1.0) as usize;
        under = Some(k);
        if r.dragged() || r.is_pointer_button_down_on() {
            let v = if pn.ui.input(|i| i.pointer.secondary_down()) {
                start
            } else {
                range.1 + (range.0 - range.1) * ((q.y - y) / h).clamp(0.0, 1.0)
            };
            let v = if whole { v.round() } else { (v * 100.0).round() / 100.0 };
            // Fast movements would leave gaps.
            let before = ((q.x - r.drag_delta().x - x) / step).clamp(0.0, n as f32 - 1.0) as usize;
            for j in before.min(k)..=before.max(k) {
                pn.shared.edit(table, j, v, || vec![start; LONGEST]);
            }
            pn.mem.touched = true;
        }
    }
    let data = pn.shared.array(table).unwrap_or_default();
    let zero = if range.0 < 0.0 { y + h * range.1 / (range.1 - range.0) } else { y + h };
    for k in 0..n {
        let v = data.get(k).copied().unwrap_or(start);
        let top = y + h * (range.1 - v) / (range.1 - range.0);
        let c = if under == Some(k) { shade(color, 0.3) } else { color };
        let (bx, bw) = (x + k as f32 * step + step * 0.12, step * 0.76);
        pn.shine(bx, top.min(zero), bw, (top - zero).abs().max(1.5), 2.0, clear(c, 0.75), clear(c, 0.35));
        pn.block(bx, top - 1.5, bw, 3.0, 1.5, shade(c, 0.3));
    }
    under
}

/// The chain of effects. Each place can be moved with the arrows.
#[allow(clippy::too_many_arguments)]
pub fn chain_page(pn: &mut Panel, links: &Links, at: usize, places: usize, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let step = w / places as f32;
    for k in 0..places {
        let (cx, cy, cw) = (x + k as f32 * step, y, step - 8.0);
        let p = |i: K| at + k * K::N + i as usize;
        let kind = pn.pick_of(p(K::KIND));
        let on = kind > 0;
        pn.group(cx, cy, cw, h, "");
        pn.title(cx + 14.0, cy + 21.0, 15.0, Al::Left, if on { th.accent } else { th.dim }, &format!("{}", k + 1));
        for (d, right) in [(-1i32, 52.0), (1, 30.0)] {
            let to = k as i32 + d;
            if !(0..places as i32).contains(&to) {
                continue;
            }
            let (bx, by) = (cx + cw - right, cy + 11.0);
            if pn.key("", bx, by, 20.0, 20.0, false) {
                swap(pn, at, k, to as usize);
            }
            let s = d as f32 * 4.0;
            pn.shape(&[(bx + 10.0 - s, by + 5.0), (bx + 10.0 + s, by + 10.0), (bx + 10.0 - s, by + 15.0)], th.ink);
        }
        pn.list(p(K::KIND), cx + 12.0, cy + 40.0, cw - 24.0);
        if !on {
            // A free place offers everything there is.
            let n = chain::KINDS.len() - 1;
            let cols = if cw > 240.0 { 2 } else { 1 };
            let rows = n.div_ceil(cols);
            let (bw, bh) = ((cw - 24.0) / cols as f32, (h - 84.0) / rows as f32);
            for j in 0..n {
                let (bx, by) = (cx + 12.0 + (j / rows) as f32 * bw, cy + 74.0 + (j % rows) as f32 * bh);
                let hit = pn.key("", bx, by, bw - 4.0, bh - 4.0, false);
                let iw = (bh - 12.0) * 1.35;
                picture(pn, j + 1, [0.4, 0.4, 0.5], bx + 4.0, by + 4.0, iw, bh - 12.0);
                pn.say(bx + iw + 11.0, by + bh / 2.0 - 2.0, 11.5, Al::Left, th.ink, chain::KINDS[j + 1]);
                if hit {
                    for (i, v) in [(K::KIND, j as f32 + 1.0), (K::ONE, 0.4), (K::TWO, 0.4), (K::THREE, 0.5), (K::MIX, 0.5)] {
                        pn.set(p(i), v);
                    }
                }
            }
            continue;
        }
        let tall = (h * 0.24).min(150.0);
        picture(pn, kind, [pn.v(p(K::ONE)), pn.v(p(K::TWO)), pn.v(p(K::THREE))], cx + 12.0, cy + 72.0, cw - 24.0, tall);
        let names = chain::labels(kind);
        let head = 84.0 + tall;
        let rows = (h - head) / 4.0;
        for (j, i) in [K::ONE, K::TWO, K::THREE, K::MIX].into_iter().enumerate() {
            let ky = cy + head + (j as f32 + 0.45) * rows;
            let r = (rows * 0.30).min(24.0);
            links.bare(pn, p(i), cx + 44.0, ky, r);
            pn.say(cx + 78.0, ky - 8.0, 11.5, Al::Left, th.dim, if j == 3 { "Mix" } else { names[j] });
            let v = pn.v(p(i));
            let text = if j == 3 { format!("{:.0} %", 100.0 * v) } else { chain::text(kind, j, v) };
            pn.say(cx + 78.0, ky + 9.0, 13.0, Al::Left, th.ink, &text);
        }
    }
}

fn swap(pn: &mut Panel, at: usize, a: usize, b: usize) {
    for j in 0..K::N {
        let (i, k) = (at + a * K::N + j, at + b * K::N + j);
        let (x, y) = (pn.v(i), pn.v(k));
        pn.set(i, y);
        pn.set(k, x);
    }
}

/// A colour that can be seen on the glass of this window, also when the glass is light.
pub fn on_glass(pn: &Panel, c: Color32) -> Color32 {
    let glass = light(pn.th.glass);
    if glass <= 0.45 {
        return c;
    }
    // Only as dark as it takes to stand out, so that the colour stays one.
    let mut ink = c;
    for _ in 0..12 {
        if light(ink) < glass - 0.36 {
            break;
        }
        ink = between(ink, Color32::BLACK, 0.09);
    }
    ink
}

/// Ink for lines and points on the glass, whatever the case around it looks like.
pub fn glass_ink(pn: &Panel) -> Color32 {
    let th = pn.th;
    if light(th.glass) > 0.45 {
        shade(th.glass, -0.75)
    } else if light(th.ink) < 0.5 {
        rgb(0xf4f1ee)
    } else {
        th.ink
    }
}

/// A small drawing of what an effect does with its present settings.
#[allow(clippy::too_many_arguments)]
fn picture(pn: &Panel, kind: usize, [one, two, three]: [f32; 3], x: f32, y: f32, w: f32, h: f32) {
    use chain::fx::*;
    let th = pn.th;
    pn.glass(x, y, w, h);
    let c = on_glass(pn, th.accent);
    // Small ones in a list have a thinner edge.
    let edge: f32 = if h < 60.0 { 3.0 } else { 8.0 };
    let (px, py, pw, ph) = (x + edge.min(6.0), y + edge, w - 2.0 * edge.min(6.0), h - 2.0 * edge);
    let wave = |f: &dyn Fn(f32) -> f32| pn.graph(px, py, pw, ph, 90, c, false, |k| 0.5 + 0.45 * f(k as f32 / 89.0));
    let level = |f: &dyn Fn(f32) -> f32| pn.graph(px, py, pw, ph, 90, c, true, |k| f(k as f32 / 89.0));
    let tau = std::f32::consts::TAU;
    match kind {
        TUBE | CLIP | FOLD | RECTIFY => {
            pn.line((px, py + ph / 2.0), (px + pw, py + ph / 2.0), 1.0, clear(glass_ink(pn), 0.12));
            let push = 1.0 + 9.0 * if kind == RECTIFY { two } else { one };
            wave(&|t| {
                let s = (t * tau * 2.0).sin();
                match kind {
                    TUBE => (s * push + (two - 0.5).max(0.0) * 1.5).tanh(),
                    CLIP => (s * push).clamp(-1.0, 1.0) * two + (s * push).tanh() * (1.0 - two),
                    FOLD => (s * push * 0.8).sin(),
                    _ => (s.abs() * 1.8 - 0.8) * one + s * (1.0 - one),
                }
            });
        }
        CRUSH => {
            let n = 4.0 + 26.0 * (1.0 - two);
            let s = 2.0 + 14.0 * (1.0 - one);
            wave(&|t| (((t * n).floor() / n * tau * 1.5).sin() * s).round() / s);
        }
        BANDS => {
            for k in 0..3 {
                let bh = ph * (0.35 + 0.6 * [one * 0.7, one * 0.5, one * 0.4 + three * 0.5][k]).min(1.0);
                pn.shine(px + pw * (k as f32 + 0.12) / 3.0, py + ph - bh, pw / 3.0 * 0.76, bh, 3.0, c, clear(c, 0.25));
            }
        }
        COPIES => {
            for k in 0..5 {
                let o = (k as f32 - 2.0) * (0.03 + 0.09 * two);
                pn.graph(px, py, pw, ph, 60, clear(c, if k == 2 { 1.0 } else { 0.4 }), false, |j| {
                    0.5 + 0.38 * ((j as f32 / 59.0 + o) * tau * 1.5).sin()
                });
            }
        }
        FLANGER | COMB => {
            let teeth = if kind == COMB { 9.0 } else { 3.0 + 9.0 * (1.0 - two) };
            let deep = if kind == COMB { 0.3 + 0.6 * two } else { 0.3 + 0.6 * (2.0 * three - 1.0).abs() };
            level(&|t| 0.55 + 0.42 * deep * (t.powf(0.6) * teeth * tau).cos() - 0.3 * t * if kind == COMB { three } else { 0.0 });
        }
        PHASER => level(&|t| {
            let d: f32 = (0..4).map(|k| (-((t - 0.12 - 0.22 * k as f32 - 0.1 * two) / 0.035).powi(2)).exp()).sum();
            0.82 - 0.72 * d.min(1.0) + 0.12 * three
        }),
        SHIFT | RING => {
            let far = 0.32 * (2.0 * one - 1.0);
            for (k, a) in [(0.25, 0.9), (0.45, 0.6), (0.65, 0.4)] {
                pn.line((px + pw * k, py + ph), (px + pw * k, py + ph * (1.0 - a)), 2.0, clear(th.dim, 0.6));
                let list: &[f32] = if kind == RING { &[-0.35, 0.35] } else { &[1.0] };
                for s in list {
                    let q = (k + if kind == RING { s * one * 0.6 } else { far }).clamp(0.0, 1.0);
                    pn.line((px + pw * q, py + ph), (px + pw * q, py + ph * (1.0 - a * 0.9)), 3.0, c);
                }
            }
        }
        LOW | HIGH | BAND => level(&|t| {
            let d = (t - one) * 7.0;
            let peak = two * 0.45 * (-(d * 2.2).powi(2)).exp();
            let side = |d: f32| 1.0 / (1.0 + (d * 2.0).exp());
            peak + match kind {
                LOW => 0.55 * side(d),
                HIGH => 0.55 * side(-d),
                _ => 0.55 * (-(d * 0.8).powi(2)).exp(),
            }
        }),
        ECHO => {
            for k in 0..12 {
                let a = (0.25 + 0.75 * two).powi(k);
                let q = px + 4.0 + pw * k as f32 * (0.05 + 0.09 * one);
                if q < px + pw - 4.0 {
                    pn.block(
                        q,
                        if k % 2 == 0 { py + ph / 2.0 - a * ph / 2.0 } else { py + ph / 2.0 },
                        4.0,
                        a * ph / 2.0,
                        1.0,
                        if k % 2 == 0 { c } else { th.second },
                    );
                }
            }
        }
        ROOM | SHIMMER => {
            let mut r = 0.37f32;
            for k in 0..46 {
                r = 3.91 * r * (1.0 - r);
                let t = k as f32 / 46.0;
                let a = (-t * (4.5 - 3.6 * if kind == ROOM { two } else { one })).exp() * (0.4 + 0.6 * r);
                pn.block(
                    px + pw * t,
                    py + ph * (1.0 - a),
                    pw / 46.0 * 0.6,
                    ph * a,
                    0.5,
                    clear(if kind == SHIMMER && k % 3 == 0 { th.second } else { c }, 0.9),
                );
            }
        }
        TONE => level(&|t| {
            let s = |x: f32| 1.0 / (1.0 + (-x * 14.0).exp());
            0.5 + 0.8 * ((one - 0.5) * (1.0 - s(t - 0.3)) + (two - 0.5) * (s(t - 0.3) - s(t - 0.7)) + (three - 0.5) * s(t - 0.7))
        }),
        WIDTH => {
            let (mx, my) = (px + pw / 2.0, py + ph * 0.95);
            let a = 0.08 + 1.2 * one;
            for k in -6i32..6 {
                let (p, q) = (a * k as f32 / 6.0, a * (k + 1) as f32 / 6.0);
                let at = |b: f32| (mx + b.sin() * ph * 0.95, my - b.cos() * ph * 0.92);
                pn.shape(&[(mx, my), at(p), at(q)], clear(c, 0.22 + 0.03 * (6 - k.abs()) as f32));
            }
            pn.spot(mx, my, 4.0, glass_ink(pn));
        }
        CHOP => {
            for k in 0..8 {
                pn.shine(px + pw * k as f32 / 8.0, py + ph * 0.1, pw / 8.0 * (0.55 - 0.15 * three), ph * 0.9, 3.0, c, clear(c, 0.4));
                if two < 1.0 {
                    pn.block(
                        px + pw * (k as f32 + 0.6) / 8.0,
                        py + ph * (0.1 + 0.9 * two),
                        pw / 8.0 * 0.35,
                        ph * 0.9 * (1.0 - two),
                        2.0,
                        clear(c, 0.4),
                    );
                }
            }
        }
        _ => pn.say(x + w / 2.0, y + h / 2.0, 11.0, Al::Mid, clear(th.dim, 0.7), "free"),
    }
}

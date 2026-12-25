//! The face of Opwright: a dark case with flat coloured keys and a big green liquid crystal on
//! which the operators are drawn as they hang together.

use super::bank::{self, ALGORITHMS};
use super::morph::{self, CORNERS, Corners};
use super::op::{Env, NOISE, Set, WAVES, level, picture};
use super::{ARP, CHAIN, ENV1, LFO1, M, MATRIX, O, OPS, P, PLACES, SLOTS, SOURCES, WAVE_TABLES, env_at, lfo_at, op_at};
use crate::kit::filter;
use crate::kit::lfo::L;
use crate::kit::synth::{show, src};
use crate::kit::ui::{self, Links};
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
const LEFT: f32 = 16.0;
const WIDE: f32 = 1208.0;
/// Colours of the operators.
const COLORS: [Color32; OPS] =
    [rgb(0x2fd0b5), rgb(0xffb43c), rgb(0xff5f8f), rgb(0x7fb4ff), rgb(0xb98cff), rgb(0x9be04f), rgb(0xff8052), rgb(0x4fe0f0)];
/// Ink of the liquid crystal.
const CRYSTAL: Color32 = rgb(0x0f2a22);

pub fn draw(pn: &mut Panel) {
    // Fine grooves in the case.
    for k in 0..90 {
        pn.line((0.0, 4.0 + 8.0 * k as f32), (1240.0, 4.0 + 8.0 * k as f32), 1.0, Color32::from_black_alpha(26));
    }
    let tab = ui::tabs(pn, "tab", &["Operators", "Filter", "Matrix", "Effects", "Arpeggiator", "Morph", "Banks"], LEFT, 10.0, 640.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = LINKS.color(pn, source);
        pn.text(
            LEFT + 660.0,
            23.0,
            11.5,
            Al::Left,
            c,
            &format!("Turn what {} should move. Click it again when you are done.", SOURCES[source]),
        );
    } else {
        pn.text(LEFT + 660.0, 23.0, 11.5, Al::Left, pn.th.dim, "Click a source, then turn what it should move.");
    }
    match tab {
        0 => operators(pn),
        1 => filter_page(pn),
        2 => {
            chips(pn, LEFT, 48.0, WIDE);
            LINKS.page_names(pn, LEFT, 112.0, WIDE);
            LINKS.page(pn, LEFT, 122.0, WIDE, 516.0);
        }
        3 => ui::chain_page(pn, &LINKS, CHAIN, PLACES, LEFT, 48.0, WIDE + 8.0, 590.0),
        4 => ui::arpeggiator(pn, &LINKS, ARP, LEFT, 48.0, WIDE, 590.0, pn.probe(show::STEP)),
        5 => square(pn),
        _ => banks(pn),
    }
    pn.keys(LEFT, 648.0, WIDE, 64.0, 24, 108);
}

fn chips(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let n = 12;
    let step = w / n as f32;
    for s in 1..SOURCES.len() {
        let k = s - 1;
        LINKS.chip(pn, s, SOURCES[s], x + (k % n) as f32 * step, y + (k / n) as f32 * 26.0, step - 5.0, 21.0);
    }
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y, w, h, 7.0, pn.th.panel);
    pn.frame(x, y, w, h, 7.0, 1.0, pn.th.line);
    if !name.is_empty() {
        pn.title(x + 12.0, y + 15.0, 14.0, Al::Left, pn.th.ink, name);
    }
}

/// The liquid crystal: green glass with a shadow at its edge.
fn crystal(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 5.0, Color32::BLACK);
    pn.grad(x, y, w, h, 3.0, rgb(0xa9d2b0), rgb(0x8dba97));
    pn.grad(x, y, w, 10.0, 3.0, Color32::from_black_alpha(60), Color32::TRANSPARENT);
    pn.grad(x, y, 6.0, h, 3.0, Color32::from_black_alpha(18), Color32::from_black_alpha(18));
}

fn link(pn: &Panel, a: usize, b: usize) -> f32 {
    pn.v(M + a * OPS + b)
}

fn on(pn: &Panel, k: usize) -> bool {
    pn.on(op_at(k) + O::ON as usize)
}

/// Places of the operators: who bends somebody stands above them. In turns of columns and rows.
fn places(pn: &Panel) -> [(f32, f32); OPS] {
    let mut row = [0usize; OPS];
    // The longest way down; circles stop after eight rounds.
    for _ in 0..OPS {
        for a in 0..OPS {
            for b in 0..OPS {
                if a > b && on(pn, a) && on(pn, b) && link(pn, a, b) > 0.0 {
                    row[a] = row[a].max(row[b] + 1);
                }
            }
        }
    }
    let mut at = [(0.0, 0.0); OPS];
    // Everybody stands over the middle of those below; places that are taken move on.
    let mut next = 0.0;
    for r in 0..OPS {
        let mut taken: Vec<f32> = Vec::new();
        for k in 0..OPS {
            if !on(pn, k) || row[k] != r {
                continue;
            }
            let below: Vec<f32> = (0..k).filter(|b| on(pn, *b) && row[*b] < r && link(pn, k, *b) > 0.0).map(|b| at[b].0).collect();
            let mut x = if r == 0 || below.is_empty() { next } else { below.iter().sum::<f32>() / below.len() as f32 };
            while taken.iter().any(|t| (t - x).abs() < 0.99) {
                x += 1.0;
            }
            taken.push(x);
            next = f32::max(next, x + 1.0);
            at[k] = (x, r as f32);
        }
    }
    at
}

fn operators(pn: &mut Panel) {
    let th = pn.th;
    let chosen = (pn.num("op") as usize).min(OPS - 1);
    // The liquid crystal with the graph.
    let (x, y, w, h) = (LEFT + 3.0, 51.0, 420.0, 280.0);
    crystal(pn, x, y, w, h);
    let how = bank::which(|a, b| on(pn, a) && on(pn, b) && link(pn, a, b) > 0.0);
    let title = how.map_or("OWN CONNECTIONS".to_owned(), |k| format!("ALGORITHM {:02}", k + 1));
    pn.write(Face::Pixel, x + 12.0, y + 15.0, 13.0, Al::Left, CRYSTAL, &title);
    let name: String = pn.shared.name().to_uppercase().chars().take(22).collect();
    pn.write(Face::Pixel, x + w - 12.0, y + 15.0, 13.0, Al::Right, CRYSTAL, &name);
    pn.line((x + 10.0, y + 27.0), (x + w - 10.0, y + 27.0), 1.0, clear(CRYSTAL, 0.4));
    let at = places(pn);
    let (cols, rows) = (0..OPS).filter(|k| on(pn, *k)).fold((1.0f32, 1.0f32), |a, k| (a.0.max(at[k].0 + 1.0), a.1.max(at[k].1 + 1.0)));
    let (gx, gy, gw, gh) = (x + 16.0, y + 34.0, w - 32.0, h - 60.0);
    let (sx, sy) = ((gw / cols).min(78.0), (gh / rows).min(58.0));
    let size = (sx - 10.0).min(sy - 12.0).clamp(14.0, 34.0);
    let place = |k: usize| (gx + gw / 2.0 + (at[k].0 - (cols - 1.0) / 2.0) * sx, gy + gh - sy / 2.0 - at[k].1 * sy);
    let ground = gy + gh + 4.0;
    for a in 0..OPS {
        if !on(pn, a) {
            continue;
        }
        let (ax, ay) = place(a);
        for b in 0..OPS {
            let v = link(pn, a, b);
            if v <= 0.0 || !on(pn, b) {
                continue;
            }
            let (bx, by) = place(b);
            let ink = clear(CRYSTAL, 0.35 + 0.65 * v);
            let s = size / 2.0;
            if a == b {
                pn.path(
                    &[(ax + s, ay + 3.0), (ax + s + 7.0, ay + 3.0), (ax + s + 7.0, ay - s - 6.0), (ax, ay - s - 6.0), (ax, ay - s)],
                    1.8,
                    ink,
                );
            } else if a > b {
                let mid = (ay + s + by - s) / 2.0;
                pn.path(&[(ax, ay + s), (ax, mid), (bx, mid), (bx, by - s)], 1.8, ink);
                pn.shape(&[(bx - 3.5, by - s - 5.0), (bx + 3.5, by - s - 5.0), (bx, by - s)], ink);
            } else {
                // Back to an operator above: around the outside.
                let far = ax.min(bx) - s - 9.0;
                pn.path(&[(ax - s, ay), (far, ay), (far, by), (bx - s, by)], 1.5, ink);
                pn.shape(&[(bx - s - 5.0, by - 3.5), (bx - s - 5.0, by + 3.5), (bx - s, by)], ink);
            }
        }
        if pn.v(op_at(a) + O::OUT as usize) > 0.0 {
            pn.line((ax, ay + size / 2.0), (ax, ground), 2.4, CRYSTAL);
        }
    }
    pn.line((gx, ground), (gx + gw, ground), 2.4, CRYSTAL);
    for k in 0..OPS {
        if !on(pn, k) {
            continue;
        }
        let (cx, cy) = place(k);
        let s = size / 2.0;
        let r = pn
            .touch(("node", k), pn.rect(cx - s, cy - s, size, size), Sense::click_and_drag())
            .on_hover_text("Click to choose, drag up and down for the level");
        if r.clicked() || r.drag_started() {
            pn.set_num("op", k as f32);
        }
        if r.dragged() {
            let p = op_at(k) + O::LEVEL as usize;
            pn.set(p, (pn.v(p) - r.drag_delta().y * 0.5).clamp(0.0, 99.0));
        }
        let live = pn.probe(show::OWN + k);
        let heard = pn.v(op_at(k) + O::OUT as usize) > 0.0;
        pn.fill(cx - s, cy - s, size, size, if heard { s } else { 4.0 }, CRYSTAL);
        let rim = 3.0;
        pn.fill(
            cx - s + rim,
            cy - s + rim,
            size - 2.0 * rim,
            size - 2.0 * rim,
            if heard { s } else { 2.0 },
            between(shade(COLORS[k], -0.55), shade(COLORS[k], 0.15), live),
        );
        pn.write(Face::Pixel, cx, cy, 13.0, Al::Mid, if live > 0.55 { rgb(0x0b1512) } else { Color32::WHITE }, &format!("{}", k + 1));
        if k == chosen {
            pn.frame(cx - s - 3.0, cy - s - 3.0, size + 6.0, size + 6.0, if heard { s + 3.0 } else { 6.0 }, 1.6, CRYSTAL);
        }
    }
    let line: Vec<_> = (0..120)
        .map(|k| (x + 12.0 + (w - 24.0) * k as f32 / 119.0, y + h - 11.0 - (pn.probe(show::SCOPE + k) * 14.0).clamp(-8.0, 8.0)))
        .collect();
    pn.path(&line, 1.3, clear(CRYSTAL, 0.75));

    // The connections as a table.
    let (mx, mw) = (LEFT + 434.0, 346.0);
    card(pn, mx, 48.0, mw, 286.0, "Who bends whom");
    pn.text(mx + mw - 12.0, 63.0, 10.5, Al::Right, th.dim, "drag a field, double click: off");
    let (cx, cy, cs) = (mx + 38.0, 98.0, 28.6);
    for k in 0..OPS {
        let t = (k as f32 + 0.5) * cs;
        let c = if on(pn, k) { COLORS[k] } else { clear(th.dim, 0.5) };
        pn.write(Face::Pixel, cx + t, cy - 9.0, 12.0, Al::Mid, c, &format!("{}", k + 1));
        pn.write(Face::Pixel, cx - 12.0, cy + t, 12.0, Al::Mid, c, &format!("{}", k + 1));
    }
    for a in 0..OPS {
        for b in 0..OPS {
            let p = M + a * OPS + b;
            let v = pn.v(p);
            let (bx, by) = (cx + b as f32 * cs, cy + a as f32 * cs);
            let r = pn.touch(("bend", a, b), pn.rect(bx, by, cs, cs), Sense::click_and_drag());
            if r.dragged() {
                pn.set(p, (v - r.drag_delta().y / 90.0).clamp(0.0, 1.0));
            } else if r.double_clicked() || r.clicked() {
                pn.set(
                    p,
                    if v > 0.0 && r.double_clicked() {
                        0.0
                    } else if v > 0.0 {
                        v
                    } else {
                        1.0
                    },
                );
            }
            let live = on(pn, a) && on(pn, b);
            pn.fill(bx + 1.5, by + 1.5, cs - 3.0, cs - 3.0, 4.0, if a == b { rgb(0x39322b) } else { rgb(0x171310) });
            if v > 0.0 {
                let hh = (cs - 3.0) * (0.18 + 0.82 * v);
                pn.fill(bx + 1.5, by + cs - 1.5 - hh, cs - 3.0, hh, 4.0, clear(COLORS[a], if live { 0.92 } else { 0.25 }));
            }
            if r.hovered() || r.dragged() {
                pn.frame(bx + 1.5, by + 1.5, cs - 3.0, cs - 3.0, 4.0, 1.4, th.ink);
                pn.text(mx + 160.0, 63.0, 11.0, Al::Mid, th.ink, &format!("{} → {}  {:.0} %", a + 1, b + 1, v * 100.0));
            }
        }
    }
    let ox = cx + OPS as f32 * cs + 40.0;
    pn.write(Face::Sans, ox, cy - 9.0, 10.5, Al::Mid, th.dim, "Out");
    for k in 0..OPS {
        LINKS.bare(pn, op_at(k) + O::OUT as usize, ox, cy + (k as f32 + 0.5) * cs, 10.0);
    }

    // The ready-made algorithms.
    let (ax, aw) = (LEFT + 788.0, WIDE - 788.0);
    card(pn, ax, 48.0, aw, 170.0, "Algorithms");
    pn.text(ax + aw - 12.0, 63.0, 10.5, Al::Right, th.dim, "the last row uses eight operators");
    let bw = (aw - 20.0) / 8.0;
    for k in 0..ALGORITHMS.len() {
        let (bx, by) = (ax + 10.0 + (k % 8) as f32 * bw, 78.0 + (k / 8) as f32 * 27.0);
        if key(pn, ("algorithm", k), bx, by, bw - 4.0, 23.0, how == Some(k), if k < 32 { th.accent } else { th.second }) {
            let back = (0..OPS).map(|o| link(pn, o, o)).fold(0.0, f32::max);
            for (p, v) in bank::wire(k, if back > 0.0 { back } else { 0.35 }) {
                pn.set(p, v);
            }
            let used = if k < 32 { 6 } else { 8 };
            for o in 0..OPS {
                pn.set(op_at(o) + O::ON as usize, (o < used) as u8 as f32);
            }
        }
        mini(pn, k, bx + 4.0, by + 3.0, bw - 12.0, 17.0, how == Some(k));
    }
    card(pn, ax, 226.0, aw, 108.0, "Quick");
    LINKS.knobs(
        pn,
        &[P::BRIGHT as usize, P::FASTER as usize, P::LONGER as usize, P::FADING as usize, P::SPREAD as usize, P::FEEL as usize],
        ax + 44.0,
        276.0,
        21.0,
        66.0,
    );

    strips(pn, chosen);
    editor(pn, chosen);
}

/// A flat key as on the old case.
fn key(pn: &mut Panel, name: impl std::hash::Hash + std::fmt::Debug, x: f32, y: f32, w: f32, h: f32, lit: bool, color: Color32) -> bool {
    let r = pn.touch(name, pn.rect(x, y, w, h), Sense::click());
    pn.fill(x, y, w, h, 3.0, if lit { color } else { rgb(0x2e2822) });
    pn.fill(
        x,
        y + h - 3.0,
        w,
        3.0,
        1.5,
        clear(
            color,
            if lit {
                0.0
            } else if r.hovered() {
                1.0
            } else {
                0.55
            },
        ),
    );
    r.clicked()
}

/// A little picture of an algorithm.
fn mini(pn: &Panel, k: usize, x: f32, y: f32, w: f32, h: f32, lit: bool) {
    let mut row = [0usize; OPS];
    let used = if k < 32 { 6 } else { 8 };
    for _ in 0..OPS {
        for (a, b) in bank::links(k).filter(|(a, b)| a > b) {
            row[a] = row[a].max(row[b] + 1);
        }
    }
    let rows = row[..used].iter().max().map_or(1, |r| r + 1);
    let mut count = [0usize; OPS];
    let mut at = [(0.0, 0.0); OPS];
    for o in 0..used {
        at[o] = (count[row[o]] as f32, row[o] as f32);
        count[row[o]] += 1;
    }
    let cols = count.iter().max().map_or(1, |c| *c);
    let (sx, sy) = ((w / cols as f32).min(8.0), (h / rows as f32).min(6.0));
    let place = |o: usize| {
        let n = count[row[o]] as f32;
        (x + w / 2.0 + (at[o].0 - (n - 1.0) / 2.0) * sx, y + h / 2.0 + ((rows - 1) as f32 / 2.0 - at[o].1) * sy)
    };
    let ink = if lit { rgb(0x10201c) } else { pn.th.ink };
    for (a, b) in bank::links(k).filter(|(a, b)| a != b) {
        pn.line(place(a), place(b), 1.0, clear(ink, 0.5));
    }
    for o in 0..used {
        let p = place(o);
        pn.fill(p.0 - 1.9, p.1 - 1.7, 3.8, 3.4, 0.5, if bank::heard(k, o) { ink } else { clear(ink, 0.7) });
    }
}

/// What an operator's pitch is, in words.
fn ratio(pn: &Panel, k: usize) -> String {
    let o = |o: O| pn.v(op_at(k) + o as usize);
    let fine = 1.0 + o(O::FINE) / 100.0;
    if o(O::FIXED) > 0.5 {
        let f = 10f32.powf((o(O::COARSE) as i32 & 3) as f32 + o(O::FINE) / 100.0);
        if f < 100.0 { format!("{f:.1} HZ") } else { format!("{f:.0} HZ") }
    } else {
        format!("{:.2}", if o(O::COARSE) < 0.5 { 0.5 } else { o(O::COARSE) } * fine)
    }
}

fn strips(pn: &mut Panel, chosen: usize) {
    let th = pn.th;
    let w = WIDE / OPS as f32;
    let y = 342.0;
    for k in 0..OPS {
        let x = LEFT + k as f32 * w;
        let live = on(pn, k);
        let c = COLORS[k];
        let i = |o: O| op_at(k) + o as usize;
        let r = pn.touch(("strip", k), pn.rect(x, y, w - 6.0, 76.0), Sense::click());
        if r.clicked() {
            pn.set_num("op", k as f32);
        }
        pn.fill(x, y, w - 6.0, 76.0, 6.0, if k == chosen { between(th.panel, c, 0.22) } else { th.panel });
        pn.frame(x, y, w - 6.0, 76.0, 6.0, if k == chosen { 1.8 } else { 1.0 }, if k == chosen { c } else { th.line });
        // The number switches the operator.
        let t = pn.touch(("power", k), pn.rect(x + 8.0, y + 8.0, 26.0, 26.0), Sense::click()).on_hover_text("On and off");
        if t.clicked() {
            pn.set(i(O::ON), !live as u8 as f32);
        }
        pn.fill(x + 8.0, y + 8.0, 26.0, 26.0, 4.0, if live { c } else { rgb(0x171310) });
        pn.write(Face::Pixel, x + 21.0, y + 21.0, 14.0, Al::Mid, if live { rgb(0x101412) } else { th.dim }, &format!("{}", k + 1));
        pn.write(Face::Pixel, x + 42.0, y + 21.0, 13.0, Al::Left, if live { th.ink } else { th.dim }, &ratio(pn, k));
        let wave = pn.pick_of(i(O::WAVE));
        pn.plot(x + w - 44.0, y + 10.0, 30.0, 22.0, 32, if live { c } else { th.dim }, false, |j| {
            0.5 + 0.4 * picture(wave, j as f32 / 31.0)
        });
        // Level: how loud it is set, and how loud it is now.
        let (bx, by, bw) = (x + 8.0, y + 44.0, w - 22.0);
        let r = pn.touch(("level", k), pn.rect(bx, by - 4.0, bw, 18.0), Sense::click_and_drag());
        if let (true, Some(p)) = (r.dragged() || r.clicked(), r.interact_pointer_pos()) {
            let t = (p.x - pn.at(bx, by).x) / (pn.at(bx + bw, by).x - pn.at(bx, by).x);
            pn.set(i(O::LEVEL), (99.0 * t).clamp(0.0, 99.0).round());
            pn.set_num("op", k as f32);
        }
        let v = pn.v(i(O::LEVEL)) / 99.0;
        pn.fill(bx, by, bw, 10.0, 3.0, rgb(0x120f0d));
        pn.fill(bx, by, bw * v, 10.0, 3.0, clear(c, if live { 0.38 } else { 0.12 }));
        let now = pn.probe(show::OWN + k);
        pn.fill(bx, by + 3.0, bw * now, 4.0, 2.0, if live { shade(c, 0.2) } else { Color32::TRANSPARENT });
        pn.text(bx, y + 66.0, 10.5, Al::Left, th.dim, if pn.v(i(O::OUT)) > 0.0 { "one hears it" } else { "bends" });
        pn.text(bx + bw, y + 66.0, 10.5, Al::Right, th.ink, &format!("{:.0}", pn.v(i(O::LEVEL))));
    }
}

fn editor(pn: &mut Panel, k: usize) {
    let th = pn.th;
    let c = COLORS[k];
    let i = |o: O| op_at(k) + o as usize;
    let (y, h) = (426.0, 214.0);
    // Wave and pitch.
    card(pn, LEFT, y, 468.0, h, "");
    pn.write(Face::Round, LEFT + 12.0, y + 17.0, 15.0, Al::Left, c, &format!("Operator {}", k + 1));
    let now = pn.pick_of(i(O::WAVE));
    pn.text(LEFT + 456.0, y + 17.0, 11.0, Al::Right, th.ink, WAVES[now]);
    for j in 0..WAVES.len() {
        let (bx, by) = (LEFT + 12.0 + (j % 11) as f32 * 40.6, y + 32.0 + (j / 11) as f32 * 24.0);
        let r = pn.touch(("wave", k, j), pn.rect(bx, by, 37.6, 21.0), Sense::click()).on_hover_text(WAVES[j]);
        if r.clicked() {
            pn.set(i(O::WAVE), j as f32);
        }
        pn.fill(
            bx,
            by,
            37.6,
            21.0,
            3.0,
            if j == now {
                c
            } else if r.hovered() {
                rgb(0x403830)
            } else {
                rgb(0x171310)
            },
        );
        let ink = if j == now { rgb(0x101412) } else { clear(th.ink, 0.75) };
        pn.plot(bx + 5.0, by + 2.0, 27.6, 17.0, if j == NOISE { 24 } else { 40 }, ink, false, |t| 0.5 + 0.42 * picture(j, t as f32 / 39.0));
    }
    LINKS.knobs(
        pn,
        &[i(O::COARSE), i(O::FINE), i(O::DETUNE), i(O::LEVEL), i(O::OUT), i(O::PAN), i(O::TOUCH), i(O::TREMOLO)],
        LEFT + 38.0,
        y + 134.0,
        18.0,
        56.0,
    );
    pn.switch_named(i(O::FIXED), LEFT + 14.0, y + 192.0, "Fixed pitch, does not follow the keys");
    pn.write(Face::Pixel, LEFT + 454.0, y + 192.0, 14.0, Al::Right, c, &ratio(pn, k));

    // The envelope with its four rates and levels.
    let (ex, ew) = (LEFT + 476.0, 420.0);
    card(pn, ex, y, ew, h, "Envelope");
    LINKS.knob(pn, i(O::QUICK), ex + ew - 34.0, y + 34.0, 14.0);
    let (gx, gy, gw, gh) = (ex + 12.0, y + 30.0, ew - 86.0, 100.0);
    crystal(pn, gx, gy, gw, gh);
    envelope(pn, [i(O::R1), i(O::L1)], gx, gy, gw, gh, c, k);
    let all: Vec<usize> = (0..4).map(|j| i(O::R1) + j).chain((0..4).map(|j| i(O::L1) + j)).collect();
    LINKS.knobs(pn, &all[..4], ex + 30.0, y + 162.0, 14.0, 50.0);
    LINKS.knobs(pn, &all[4..], ex + 236.0, y + 162.0, 14.0, 50.0);
    pn.line((ex + 207.0, y + 144.0), (ex + 207.0, y + 200.0), 1.0, th.line);

    // Loudness over the keyboard.
    let (sx, sw) = (ex + ew + 8.0, LEFT + WIDE - ex - ew - 8.0);
    card(pn, sx, y, sw, h, "Over the keyboard");
    let (gx, gy, gw, gh) = (sx + 12.0, y + 30.0, sw - 24.0, 64.0);
    crystal(pn, gx, gy, gw, gh);
    let s = super::op::Scaling {
        at: pn.v(i(O::BREAK)),
        left: pn.v(i(O::LEFT)),
        right: pn.v(i(O::RIGHT)),
        left_curve: pn.pick_of(i(O::LEFT_CURVE)),
        right_curve: pn.pick_of(i(O::RIGHT_CURVE)),
    };
    let base = level(pn.v(i(O::LEVEL)));
    pn.plot(gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0, 88, CRYSTAL, true, |j| {
        ((base + super::op::scaling(&s, 21.0 + j as f32)) / 127.0).clamp(0.0, 1.0)
    });
    let bx = gx + 4.0 + (gw - 8.0) * (s.at - 21.0) / 87.0;
    pn.line((bx, gy + 2.0), (bx, gy + gh - 2.0), 1.4, CRYSTAL);
    LINKS.knobs(pn, &[i(O::LEFT), i(O::BREAK), i(O::RIGHT)], sx + 52.0, y + 118.0, 15.0, (sw - 104.0) / 2.0);
    pn.pick(i(O::LEFT_CURVE), sx + 12.0, y + 176.0, (sw - 32.0) / 2.0);
    pn.pick(i(O::RIGHT_CURVE), sx + 20.0 + (sw - 32.0) / 2.0, y + 176.0, (sw - 32.0) / 2.0);
}

/// Four points to drag: to the side for the rate, up and down for the level.
fn envelope(pn: &mut Panel, at: [usize; 2], x: f32, y: f32, w: f32, h: f32, color: Color32, k: usize) {
    let (rate, height) = (|j: usize| at[0] + j, |j: usize| at[1] + j);
    let part = (w - 40.0) / 4.0;
    let wide = |pn: &Panel, j: usize| 6.0 + (part - 6.0) * (1.0 - pn.v(rate(j)) / 99.0);
    let tall = |pn: &Panel, j: usize| y + h - 7.0 - (h - 16.0) * pn.v(height(j)) / 99.0;
    let mut points = vec![(x + 8.0, tall(pn, 3))];
    for j in 0..4 {
        let last = points[points.len() - 1];
        if j == 3 {
            points.push((x + w - 24.0 - wide(pn, 3), last.1));
        }
        let last = points[points.len() - 1];
        points.push((last.0 + wide(pn, j), tall(pn, j)));
    }
    let mut under = points.clone();
    under.push((points[points.len() - 1].0, y + h - 7.0));
    under.push((points[0].0, y + h - 7.0));
    for p in points.windows(2) {
        pn.shape(&[(p[0].0, y + h - 7.0), p[0], p[1], (p[1].0, y + h - 7.0)], clear(CRYSTAL, 0.18));
    }
    pn.path(&points, 2.0, CRYSTAL);
    for (n, j) in [(1, 0), (2, 1), (3, 2), (5, 3)] {
        let (px, py) = points[n];
        let r = pn.touch(("corner", k, at[0], j), Rect::from_center_size(pn.at(px, py), Vec2::splat(20.0)), Sense::click_and_drag());
        if r.dragged() {
            let d = r.drag_delta();
            let r1 = (pn.v(rate(j)) - d.x / (part - 6.0) * 99.0).clamp(0.0, 99.0);
            let l1 = (pn.v(height(j)) - d.y / (h - 16.0) * 99.0).clamp(0.0, 99.0);
            pn.set(rate(j), r1);
            pn.set(height(j), l1);
        }
        pn.circle(px, py, if r.hovered() || r.dragged() { 6.0 } else { 4.6 }, CRYSTAL);
        pn.circle(px, py, 2.6, color);
        pn.write(Face::Pixel, px + 8.0, (py - 8.0).max(y + 8.0), 10.0, Al::Left, CRYSTAL, &format!("{}", j + 1));
    }
    // How long the first three parts take from the key.
    if at[1] != P::PITCH_L1 as usize {
        let set = Set {
            rates: std::array::from_fn(|j| pn.v(rate(j))),
            levels: std::array::from_fn(|j| pn.v(height(j))),
            quick: 0.0,
            out: 4064.0,
        };
        let mut e = Env::default();
        e.on(&set, true);
        let (mut t, dt, way) = (0.0, 0.004, set.way());
        while t < 20.0 && !(e.stage == 2 && (e.at - Env::goal(&set, 2)).abs() < 0.01) {
            e.step(&way, dt);
            t += dt;
        }
        let text = if t >= 20.0 { "OVER 20 S".to_owned() } else { format!("{t:.2} S") };
        pn.write(Face::Pixel, x + w - 8.0, y + 10.0, 10.0, Al::Right, clear(CRYSTAL, 0.8), &text);
    }
}

fn filter_page(pn: &mut Panel) {
    let th = pn.th;
    let y = 48.0;
    card(pn, LEFT, y, 500.0, 292.0, "Filter behind the operators");
    pn.switch_named(P::FILTER, LEFT + 220.0, y + 15.0, "On");
    pn.pick_bare(P::KIND, LEFT + 350.0, y + 6.0, 138.0);
    let (gx, gy, gw, gh) = (LEFT + 14.0, y + 38.0, 472.0, 134.0);
    crystal(pn, gx, gy, gw, gh);
    pn.spectrum(show::SPECTRUM, gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0, clear(CRYSTAL, 0.35), true);
    let live = pn.probe(show::OWN + OPS);
    let set = filter::Set {
        kind: pn.pick_of(P::KIND),
        hz: if live > 0.0 { live } else { pn.v(P::HZ) },
        res: pn.v(P::RES),
        drive: 0.0,
        more: pn.v(P::MORE),
    };
    const N: usize = 100;
    let list: Vec<f32> = (0..N).map(|k| 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32)).collect();
    let gain = filter::response(&set, &list);
    if pn.on(P::FILTER) {
        pn.plot(gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0, N, CRYSTAL, false, |k| (0.66 + gain[k] / 72.0).clamp(0.0, 1.0));
    }
    let r = pn.touch("response", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(P::HZ) + d.x / gw, pn.norm(P::RES) - d.y / gh);
        pn.set_norm(P::HZ as usize, a.clamp(0.0, 1.0));
        pn.set_norm(P::RES as usize, b.clamp(0.0, 1.0));
    }
    LINKS.knobs(
        pn,
        &[P::HZ as usize, P::RES as usize, P::DRIVE as usize, P::MORE as usize, P::BY_ENV as usize, P::BY_KEY as usize],
        LEFT + 52.0,
        y + 218.0,
        24.0,
        79.0,
    );
    pn.text(
        LEFT + 14.0,
        y + 276.0,
        10.5,
        Al::Left,
        th.dim,
        &format!("Third knob: {}. Envelope 1 moves the corner.", filter::third(set.kind).to_lowercase()),
    );

    let px = LEFT + 508.0;
    card(pn, px, y, 330.0, 292.0, "Pitch envelope and beating");
    let (gx, gy, gw, gh) = (px + 14.0, y + 34.0, 302.0, 84.0);
    crystal(pn, gx, gy, gw, gh);
    pn.line((gx + 6.0, gy + 7.0 + (gh - 16.0) * 0.495), (gx + gw - 6.0, gy + 7.0 + (gh - 16.0) * 0.495), 1.0, clear(CRYSTAL, 0.35));
    envelope(pn, [P::PITCH_R1 as usize, P::PITCH_L1 as usize], gx, gy, gw, gh, th.second, OPS);
    for j in 0..8 {
        // The full names do not fit side by side.
        let kx = px + 30.0 + j as f32 * 38.5;
        LINKS.bare(pn, P::PITCH_R1 as usize + j, kx, y + 150.0, 12.0);
        pn.text(kx, y + 175.0, 11.0, Al::Mid, th.dim, ["Rate 1", "2", "3", "4", "Level 1", "2", "3", "4"][j]);
    }
    LINKS.knobs(pn, &[P::VIBRATO as usize, P::TREMOLO as usize], px + 52.0, y + 220.0, 20.0, 76.0);
    pn.text(px + 176.0, y + 208.0, 10.5, Al::Left, th.dim, "Both come from the first");
    pn.text(px + 176.0, y + 222.0, 10.5, Al::Left, th.dim, "LFO. Every operator has a");
    pn.text(px + 176.0, y + 236.0, 10.5, Al::Left, th.dim, "tremolo knob of its own.");
    pn.text(px + 14.0, y + 276.0, 10.5, Al::Left, th.dim, "50 is the pitch of the key, 0 and 99 are four octaves away.");

    let vx = px + 338.0;
    let vw = LEFT + WIDE - vx;
    card(pn, vx, y, vw, 292.0, "Voices");
    pn.pick(P::MODE, vx + 14.0, y + 40.0, 132.0);
    pn.pick(P::FINE, vx + 156.0, y + 40.0, 110.0);
    pn.switch_named(P::RESTART, vx + 14.0, y + 84.0, "Waves restart with the key");
    pn.switch_named(P::GLIDE_ALL, vx + 220.0, y + 84.0, "Always glide");
    LINKS.knobs(
        pn,
        &[P::COUNT as usize, P::COPY as usize, P::DETUNE as usize, P::WIDTH as usize, P::GLIDE as usize],
        vx + 42.0,
        y + 134.0,
        20.0,
        70.0,
    );
    LINKS.knobs(pn, &[P::GRIT as usize, P::TUNE as usize, P::LEVEL as usize], vx + 52.0, y + 212.0, 20.0, 92.0);
    pn.text(vx + 14.0, y + 276.0, 10.5, Al::Left, th.dim, "Old converter: twelve bits and fewer, rough at the end.");

    let y = 348.0;
    let k = pn.num("env") as usize;
    card(pn, LEFT, y, 500.0, 292.0, "Free envelopes");
    let k2 = ui::tabs(pn, "env", &["1", "2", "3"], LEFT + 150.0, y + 5.0, 110.0, 20.0);
    LINKS.chip(pn, ENV1 + k.min(2), "Move", LEFT + 430.0, y + 5.0, 56.0, 20.0);
    let e = env_at(k2);
    ui::envelope(pn, e, LEFT + 14.0, y + 36.0, 472.0, 150.0, pn.probe(show::ENV + k2), rgb(0x0a5a4a));
    let all: Vec<usize> = (0..8).map(|j| e + j).collect();
    LINKS.knobs(pn, &all, LEFT + 42.0, y + 226.0, 16.0, 59.0);
    pn.text(LEFT + 14.0, y + 278.0, 10.5, Al::Left, th.dim, "The operators have their own; these are for the filter and the matrix.");

    let x = px;
    let w = LEFT + WIDE - px;
    card(pn, x, y, w, 292.0, "Slow waves");
    let k = ui::tabs(pn, "lfo", &["1", "2", "3"], x + 130.0, y + 5.0, 110.0, 20.0);
    LINKS.chip(pn, LFO1 + k, "Move", x + w - 70.0, y + 5.0, 56.0, 20.0);
    let i = |l: L| lfo_at(k) + l as usize;
    ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 14.0, y + 36.0, 480.0, 150.0, pn.probe(show::TURN + k), rgb(0xa8174c));
    ui::wave_starts(pn, WAVE_TABLES[k], x + 506.0, y + 36.0, w - 520.0, 150.0, 4, th.second);
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], x + 42.0, y + 217.0, 16.0, 66.0);
    pn.pick(i(L::SYNC), x + 296.0, y + 214.0, 90.0);
    pn.pick(i(L::MODE), x + 394.0, y + 214.0, 90.0);
    pn.pick(i(L::KIND), x + 492.0, y + 214.0, 130.0);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    if pn.button(&format!("Grid {}", ui::GRIDS[grid]), x + w - 74.0, y + 214.0, 60.0, 22.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
    for (j, (s, name)) in [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Pressure"),
        (src::MACRO, "Macro 1"),
        (src::MACRO + 1, "Macro 2"),
        (src::MACRO + 2, "Macro 3"),
        (src::MACRO + 3, "Macro 4"),
        (src::CHANCE, "Chance"),
    ]
    .into_iter()
    .enumerate()
    {
        LINKS.chip(pn, s, name, x + 14.0 + j as f32 * 75.6, y + 264.0, 72.0, 20.0);
    }
}

/// A sound in each corner of a big crystal, and a point between them.
fn square(pn: &mut Panel) {
    let th = pn.th;
    let y = 48.0;
    let now: Vec<f32> = (0..morph::N).map(|i| pn.v(i)).collect();
    let kept = CORNERS.map(|name| pn.shared.array(name));
    let wave = |pn: &Panel, x: &[f32], [bx, by, bw, bh]: [f32; 4], ink: Color32, wide: f32| {
        let points: Vec<(f32, f32)> = (0..=160)
            .map(|k| (bx + bw * k as f32 / 160.0, by + bh * (0.5 - 0.46 * morph::picture(x, k as f32 / 80.0).clamp(-1.0, 1.0))))
            .collect();
        pn.path(&points, wide, ink);
    };

    // Two corners on each side of the square.
    let (sx, sy, side) = (LEFT + 330.0, y + 22.0, 548.0);
    for (c, name) in CORNERS.into_iter().enumerate() {
        let x = if c % 2 == 0 { LEFT } else { LEFT + WIDE - 308.0 };
        let top = y + (c / 2) as f32 * 300.0;
        card(pn, x, top, 308.0, 292.0, &format!("Corner {}", c + 1));
        crystal(pn, x + 16.0, top + 38.0, 276.0, 150.0);
        let say = kept[c].as_ref().map_or("AS THE KNOBS STAND", |_| "KEPT SOUND");
        pn.write(Face::Pixel, x + 26.0, top + 50.0, 9.0, Al::Left, clear(CRYSTAL, 0.8), say);
        let ink = if kept[c].is_some() { CRYSTAL } else { clear(CRYSTAL, 0.35) };
        wave(pn, kept[c].as_ref().filter(|x| x.len() == morph::N).unwrap_or(&now), [x + 26.0, top + 60.0, 256.0, 120.0], ink, 1.8);
        if pn.button("Keep", x + 16.0, top + 204.0, 88.0, 26.0, false) {
            pn.shared.set_array(name, now.clone());
            pn.mem.touched = true;
        }
        if pn.button("To the knobs", x + 110.0, top + 204.0, 88.0, 26.0, false)
            && let Some(x) = &kept[c]
        {
            for (i, v) in x.iter().enumerate().filter(|(i, _)| morph::way(*i) != morph::Way::Stay) {
                pn.set(i, *v);
            }
        }
        if pn.button("Empty", x + 204.0, top + 204.0, 88.0, 26.0, false) && kept[c].is_some() {
            let mut all = pn.shared.arrays();
            all.remove(name);
            pn.shared.set_arrays(all);
            pn.mem.touched = true;
        }
        pn.text(x + 16.0, top + 252.0, 11.0, Al::Left, th.dim, "Keep puts the sound of the operators, the");
        pn.text(x + 16.0, top + 267.0, 11.0, Al::Left, th.dim, "filter and the envelopes into this corner.");
    }

    // The square itself with the wave that is heard there.
    crystal(pn, sx, sy + 34.0, side, side - 76.0);
    let (gx, gy, gw, gh) = (sx + 14.0, sy + 48.0, side - 28.0, side - 104.0);
    for k in 1..4 {
        let t = k as f32 / 4.0;
        pn.line((gx + gw * t, gy), (gx + gw * t, gy + gh), 1.0, clear(CRYSTAL, 0.12));
        pn.line((gx, gy + gh * t), (gx + gw, gy + gh * t), 1.0, clear(CRYSTAL, 0.12));
    }
    let on = pn.on(P::MORPH);
    let place = [pn.v(P::MX), pn.v(P::MY)];
    let heard = [pn.probe(show::OWN + OPS + 1), pn.probe(show::OWN + OPS + 2)];
    let mut corners = Corners::new();
    corners.read(pn.shared);
    let mut mixed = now.clone();
    corners.blend(if pn.probe(show::BUSY) > 0.5 { heard } else { place }, &mut mixed);
    wave(pn, &mixed, [gx + 40.0, gy + 60.0, gw - 80.0, gh - 120.0], clear(CRYSTAL, if on { 0.75 } else { 0.25 }), 3.0);
    for (c, w) in morph::weights(place).into_iter().enumerate() {
        let (cx, cy) = (gx + gw * (c % 2) as f32, gy + gh * (c / 2) as f32);
        pn.line((cx, cy), (gx + gw * place[0], gy + gh * place[1]), 1.0 + 3.0 * w, clear(CRYSTAL, 0.08 + 0.5 * w));
        pn.write(
            Face::Pixel,
            cx + if c % 2 == 0 { 4.0 } else { -4.0 },
            cy + if c < 2 { 8.0 } else { -8.0 },
            14.0,
            if c % 2 == 0 { Al::Left } else { Al::Right },
            CRYSTAL,
            &format!("{}  {:.0}%", c + 1, w * 100.0),
        );
    }
    let r = pn.touch("square", pn.rect(gx, gy, gw, gh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
    if (r.dragged() || r.is_pointer_button_down_on())
        && let Some(at) = r.interact_pointer_pos()
    {
        pn.set(P::MX, ((at.x - pn.origin.x - gx) / gw).clamp(0.0, 1.0));
        pn.set(P::MY, ((at.y - pn.origin.y - gy) / gh).clamp(0.0, 1.0));
    }
    if on && pn.probe(show::BUSY) > 0.5 {
        pn.ring(gx + gw * heard[0].clamp(0.0, 1.0), gy + gh * heard[1].clamp(0.0, 1.0), 9.0, 2.0, th.second);
    }
    pn.circle(gx + gw * place[0], gy + gh * place[1], 9.0, CRYSTAL);
    pn.circle(gx + gw * place[0], gy + gh * place[1], 5.0, if on { th.accent } else { th.dim });
    pn.switch_named(P::MORPH, sx + 4.0, sy + 12.0, "Morph");
    if pn.button("Four cousins", sx + 100.0, sy, 120.0, 26.0, false) {
        let seed = pn.ui.input(|i| i.time).to_bits() as u32;
        for (c, name) in CORNERS.into_iter().enumerate() {
            // The first corner is the sound itself, the others are its relatives.
            pn.shared.set_array(name, if c == 0 { now.clone() } else { morph::cousin(&now, seed.wrapping_mul(2 * c as u32 + 1)) });
        }
        pn.set(P::MORPH, 1.0);
        pn.mem.touched = true;
    }
    pn.text(sx + 234.0, sy + 13.0, 11.0, Al::Left, th.dim, "Fills the corners with changes of this sound.");
    LINKS.knobs(pn, &[P::MX as usize, P::MY as usize], sx + 40.0, sy + side - 16.0, 14.0, 70.0);
    pn.text(sx + 160.0, sy + side - 20.0, 11.0, Al::Left, th.dim, "Sources can move the point, for every voice on its own. Numbers");
    pn.text(sx + 160.0, sy + side - 5.0, 11.0, Al::Left, th.dim, "meet in the middle, waves and ratios jump to the nearest corner.");
}

/// Reads the old bank files. Nothing in here touches the sound before a sound is chosen.
fn banks(pn: &mut Panel) {
    let th = pn.th;
    let (y, h) = (48.0, 592.0);
    card(pn, LEFT, y, 440.0, h, "Files on this computer");
    let id = pn.ui.scope_id().with("folder");
    // Nothing on the computer is looked at before the player has chosen where to begin.
    let folder: Option<std::path::PathBuf> = pn.ui.data(|d| d.get_temp::<Option<std::path::PathBuf>>(id)).flatten();
    let home = std::env::home_dir().unwrap_or_else(|| ".".into());
    // A file may also be dropped on the window.
    let dropped = pn.ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
    if let Some(path) = dropped {
        open(pn, &path);
    }
    let text = folder.as_ref().map_or("Where are your banks?".into(), |f| f.to_string_lossy().into_owned());
    let short: String = if text.chars().count() > 34 {
        format!("…{}", text.chars().rev().take(33).collect::<Vec<_>>().into_iter().rev().collect::<String>())
    } else {
        text
    };
    pn.fill(LEFT + 12.0, y + 32.0, 258.0, 24.0, 3.0, rgb(0x120f0d));
    pn.text(LEFT + 20.0, y + 44.0, 11.0, Al::Left, th.ink, &short);
    // `Some(None)` goes back to the places to begin with.
    let mut go: Option<Option<std::path::PathBuf>> = None;
    if pn.button("Places", LEFT + 276.0, y + 32.0, 74.0, 24.0, folder.is_none()) {
        go = Some(None);
    }
    if pn.button("Up", LEFT + 354.0, y + 32.0, 74.0, 24.0, false) {
        go = Some(folder.as_ref().and_then(|f| f.parent()).map(|p| p.to_path_buf()));
    }
    // The folder is read once in a while and not for every picture.
    let time = pn.ui.input(|i| i.time);
    type List = (std::path::PathBuf, f64, Vec<(String, bool)>);
    let list_id = id.with("list");
    let known: Option<List> = pn.ui.data(|d| d.get_temp(list_id));
    let list = match (&folder, known) {
        (None, _) => ["Home", "Desktop", "Documents", "Downloads", "Music"].map(|n| (n.to_string(), true)).to_vec(),
        (Some(folder), Some((of, at, list))) if of == *folder && time - at < 3.0 => list,
        (Some(folder), _) => {
            let mut list: Vec<(String, bool)> = std::fs::read_dir(folder)
                .map(|all| {
                    all.flatten()
                        .filter_map(|e| {
                            let dir = e.path().is_dir();
                            let name = e.file_name().to_string_lossy().into_owned();
                            let wanted = dir && !name.starts_with(['.', '$']) || name.to_lowercase().ends_with(".syx");
                            wanted.then_some((name, dir))
                        })
                        .collect()
                })
                .unwrap_or_default();
            list.sort_by_key(|(name, dir)| (*dir, name.to_lowercase()));
            let kept: List = (folder.clone(), time, list.clone());
            pn.ui.data_mut(|d| d.insert_temp(list_id, kept));
            list
        }
    };
    let rows = 20;
    let first = (pn.num("bank from") as usize).min(list.len().saturating_sub(rows));
    let area = pn.touch("files", pn.rect(LEFT + 12.0, y + 64.0, 416.0, rows as f32 * 23.0), Sense::hover());
    if area.hovered() {
        let by = pn.ui.input(|i| i.smooth_scroll_delta().y);
        if by != 0.0 {
            pn.set_num("bank from", (first as f32 - by / 20.0).clamp(0.0, list.len().saturating_sub(rows) as f32));
        }
    }
    for (j, (name, dir)) in list.iter().skip(first).take(rows).enumerate() {
        let by = y + 64.0 + j as f32 * 23.0;
        let r = pn.touch(("file", j), pn.rect(LEFT + 12.0, by, 416.0, 21.0), Sense::click());
        pn.fill(LEFT + 12.0, by, 416.0, 21.0, 3.0, if r.hovered() { rgb(0x403830) } else { rgb(0x1c1815) });
        if *dir {
            pn.fill(LEFT + 20.0, by + 5.0, 6.0, 4.0, 1.0, rgb(0xffb43c));
            pn.fill(LEFT + 20.0, by + 7.0, 14.0, 9.0, 1.5, rgb(0xffb43c));
        } else {
            pn.fill(LEFT + 21.0, by + 4.0, 11.0, 13.0, 1.0, th.accent);
            pn.fill(LEFT + 23.0, by + 7.0, 7.0, 1.5, 0.0, th.panel);
            pn.fill(LEFT + 23.0, by + 11.0, 7.0, 1.5, 0.0, th.panel);
        }
        let shown: String = name.chars().take(58).collect();
        pn.text(LEFT + 42.0, by + 10.5, 11.5, Al::Left, th.ink, &shown);
        if r.clicked() {
            match &folder {
                None => go = Some(Some(if j == 0 { home.clone() } else { home.join(name) })),
                Some(f) if *dir => go = Some(Some(f.join(name))),
                Some(f) => open(pn, &f.join(name)),
            }
        }
    }
    if list.is_empty() {
        pn.text(LEFT + 220.0, y + 200.0, 12.0, Al::Mid, th.dim, "No folders and no .syx files here");
    }
    pn.text(LEFT + 12.0, y + h - 40.0, 11.0, Al::Left, th.dim, "Banks with 32 sounds for six operators, or files with one of them.");
    pn.text(LEFT + 12.0, y + h - 22.0, 11.0, Al::Left, th.dim, "A file can also be dropped on this window.");
    if let Some(to) = go {
        pn.set_num("bank from", 0.0);
        pn.ui.data_mut(|d| d.insert_temp(id, to));
    }

    let (x, w) = (LEFT + 448.0, WIDE - 448.0);
    card(pn, x, y, w, h, "The bank");
    crystal(pn, x + 16.0, y + 38.0, w - 32.0, h - 90.0);
    let Some(data) = pn.shared.array("bank").filter(|b| b.len() == bank::SOUNDS * 128) else {
        pn.write(Face::Pixel, x + w / 2.0, y + 250.0, 17.0, Al::Mid, CRYSTAL, "NO BANK IS OPEN");
        pn.write(Face::Pixel, x + w / 2.0, y + 280.0, 12.0, Al::Mid, CRYSTAL, "CHOOSE A .SYX FILE ON THE LEFT");
        return;
    };
    let now = pn.num("bank sound") as usize;
    let (cw, ch) = ((w - 48.0) / 4.0, (h - 106.0) / 8.0);
    for k in 0..bank::SOUNDS {
        let (bx, by) = (x + 24.0 + (k / 8) as f32 * cw, y + 46.0 + (k % 8) as f32 * ch);
        let r = pn.touch(("sound", k), pn.rect(bx, by, cw, ch), Sense::click());
        let lit = now == k + 1;
        if lit || r.hovered() {
            pn.fill(bx + 3.0, by + 3.0, cw - 6.0, ch - 6.0, 2.0, clear(CRYSTAL, if lit { 1.0 } else { 0.18 }));
        }
        let ink = if lit { rgb(0xa9d2b0) } else { CRYSTAL };
        let name = bank::name(&data, k);
        pn.write(
            Face::Pixel,
            bx + 12.0,
            by + ch / 2.0 - 9.0,
            10.0,
            Al::Left,
            clear(ink, 0.7),
            &format!("{:02}  ALG {:02}", k + 1, data[k * 128 + 110] as usize % 32 + 1),
        );
        pn.write(Face::Pixel, bx + 12.0, by + ch / 2.0 + 9.0, 14.0, Al::Left, ink, &name);
        if r.clicked()
            && let Some(s) = bank::sound(&data, k, lfo_at(0))
        {
            for (p, v) in s.values {
                pn.set(p, v);
            }
            pn.shared.set_array(WAVE_TABLES[0], s.wave);
            pn.shared.set_name(&name);
            pn.set_num("bank sound", k as f32 + 1.0);
            pn.mem.touched = true;
        }
    }
    pn.text(
        x + 16.0,
        y + h - 24.0,
        11.0,
        Al::Left,
        th.dim,
        "Click a sound to load it into the operators. Keep it with the sound menu above.",
    );
}

fn open(pn: &mut Panel, path: &std::path::Path) {
    // No bank is bigger than this; anything else is not read at all.
    let big = std::fs::metadata(path).map_or(0, |m| m.len());
    let read = if big > 200_000 {
        Err("the file is too big".to_owned())
    } else {
        std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| bank::read(&b))
    };
    match read {
        Ok(data) => {
            pn.shared.set_array("bank", data);
            pn.set_num("bank sound", 0.0);
            pn.shared.say(format!("{} is open", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
            pn.mem.touched = true;
        }
        Err(e) => pn.shared.say(format!("Not opened: {e}")),
    }
}

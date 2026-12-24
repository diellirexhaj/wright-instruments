//! The face of Acidwright: a small box of brushed silver with black knobs, red lights and a dark
//! window in which the pattern is drawn.

use super::line::{self, FIELD, HIGH, LOW, PARTS, PATTERNS, SCALES, STEPS, Wish, field::*};
use super::sounds::PHRASES;
use super::{ARP, CHAIN, ENV, ENV1, LFO1, MATRIX, P, PLACES, SLOTS, SOURCES, WAVE_TABLES, bend, lfo_at, response};
use crate::kit::lfo::L;
use crate::kit::synth::{show, src};
use crate::kit::ui::{self, Links};
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
const LEFT: f32 = 16.0;
const WIDE: f32 = 1208.0;
const RED: Color32 = rgb(0xff3b22);
const DARK: Color32 = rgb(0x1b1c1f);
/// Letters on the dark glass.
const PALE: Color32 = rgb(0xffb8a4);

pub fn draw(pn: &mut Panel) {
    plate(pn, LEFT, 4.0, WIDE, 37.0, "");
    let tab = ui::tabs(pn, "tab", &["Box", "Under the lid", "Matrix", "Effects", "Arpeggiator"], LEFT + 6.0, 10.0, 520.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = shade(LINKS.color(pn, source), -0.25);
        pn.text(
            LEFT + 540.0,
            23.0,
            11.5,
            Al::Left,
            c,
            &format!("Turn what {} should move. Click it again when you are done.", SOURCES[source]),
        );
    } else {
        pn.text(
            LEFT + 540.0,
            23.0,
            11.5,
            Al::Left,
            pn.th.dim,
            "Hard keys play accents, tied keys slide. While a pattern runs, the keys move it.",
        );
    }
    match tab {
        0 => silver(pn),
        1 => lid(pn),
        2 => {
            plate(pn, LEFT, 45.0, WIDE, 73.0, "");
            let step = (WIDE - 12.0) / 10.0;
            for s in 1..SOURCES.len() {
                LINKS.chip(
                    pn,
                    s,
                    SOURCES[s],
                    LEFT + 8.0 + ((s - 1) % 10) as f32 * step,
                    51.0 + ((s - 1) / 10) as f32 * 25.0,
                    step - 5.0,
                    21.0,
                );
            }
            LINKS.page_names(pn, LEFT, 109.0, WIDE);
            LINKS.page(pn, LEFT, 122.0, WIDE, 516.0);
        }
        3 => ui::chain_page(pn, &LINKS, CHAIN, PLACES, LEFT, 48.0, WIDE + 8.0, 590.0),
        _ => ui::arpeggiator(pn, &LINKS, ARP, LEFT, 48.0, WIDE, 590.0, pn.probe(show::STEP)),
    }
    pn.keys(LEFT, 648.0, WIDE, 64.0, 24, 108);
}

/// A plate that lies on the case, with a groove around it.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 1.5, w, h, 5.0, Color32::from_white_alpha(120));
    pn.frame(x, y, w, h, 5.0, 1.4, rgb(0x7d8288));
    pn.grad(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 4.0, clear(rgb(0xe6e8ea), 0.75), clear(rgb(0xc2c6ca), 0.75));
    if !name.is_empty() {
        label(pn, x + 12.0, y + 15.0, name);
    }
}

/// White letters in a black field, as on the front of the box.
fn label(pn: &Panel, x: f32, y: f32, name: &str) {
    let w = name.chars().count() as f32 * 7.0 + 14.0;
    pn.fill(x, y - 9.0, w, 18.0, 2.0, DARK);
    pn.write(Face::Sans, x + w / 2.0, y, 11.5, Al::Mid, Color32::WHITE, name);
}

fn window(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 5.0, rgb(0x2a2c30));
    pn.fill(x - 3.0, y + h + 2.0, w + 6.0, 1.5, 1.0, Color32::from_white_alpha(140));
    pn.fill(x, y, w, h, 3.0, pn.th.glass);
}

fn silver(pn: &mut Panel) {
    let th = pn.th;
    let (y, w) = (46.0, 884.0);
    plate(pn, LEFT, y, w, 164.0, "");
    // The wave: a small window in which one pulls from saw to square.
    label(pn, LEFT + 14.0, y + 19.0, "Wave");
    window(pn, LEFT + 17.0, y + 38.0, 92.0, 62.0);
    let wave = pn.v(P::WAVE);
    let width = 0.08 + 0.84 * pn.v(P::WIDTH);
    pn.plot(LEFT + 23.0, y + 44.0, 80.0, 50.0, 160, RED, false, |k| {
        let t = (k as f32 / 80.0) % 1.0;
        0.5 + 0.46 * ((1.0 - wave) * (1.0 - 2.0 * t) + wave * if t < width { 0.85 } else { -0.85 })
    });
    let r =
        pn.touch("wave", pn.rect(LEFT + 17.0, y + 38.0, 92.0, 62.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    if r.dragged() {
        let to = (wave + r.drag_delta().x / 90.0).clamp(0.0, 1.0);
        pn.set(P::WAVE, to);
    }
    for (k, name) in ["Saw", "Square"].into_iter().enumerate() {
        if pn.button(name, LEFT + 14.0 + k as f32 * 50.0, y + 108.0, 48.0, 22.0, (wave - k as f32).abs() < 0.02) {
            pn.set(P::WAVE, k as f32);
        }
    }
    pn.text(LEFT + 63.0, y + 146.0, 11.0, Al::Mid, th.dim, "or anything between");
    // The six knobs of the box.
    for (k, (p, name)) in
        [(P::TUNE, "Tuning"), (P::HZ, "Cutoff"), (P::RES, "Resonance"), (P::DEPTH, "Env mod"), (P::DECAY, "Decay"), (P::ACCENT, "Accent")]
            .into_iter()
            .enumerate()
    {
        let x = LEFT + 178.0 + k as f32 * 92.0;
        let near = pn.touch(("near", k), pn.rect(x - 30.0, y + 44.0, 60.0, 60.0), Sense::hover()).hovered();
        LINKS.bare(pn, p as usize, x, y + 76.0, 27.0);
        let tw = name.chars().count() as f32 * 6.8 + 14.0;
        label(pn, x - tw / 2.0, y + 22.0, name);
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(x, y + 124.0, 11.5, Al::Mid, if near { th.accent } else { th.dim }, &text);
    }
    // The light of the accent glows with the charge that builds up.
    let charge = pn.probe(show::OWN + 4);
    pn.led(LEFT + 638.0, y + 146.0, 5.0, RED, (1.6 * charge).min(1.0));
    pn.text(LEFT + 626.0, y + 146.0, 11.0, Al::Right, th.dim, "Accents add up");
    let step = pn.probe(show::OWN);
    window(pn, LEFT + 727.0, y + 14.0, 142.0, 48.0);
    let playing = pn.probe(show::OWN + 1).max(0.0) as usize;
    let number = if step >= 0.0 { playing + 1 } else { pn.v(P::PATTERN_NO) as usize };
    pn.seven(LEFT + 738.0, y + 23.0, 30.0, RED, &format!("{number:02}"));
    pn.seven(LEFT + 808.0, y + 23.0, 30.0, RED, &if step >= 0.0 { format!("{:02}", step as usize + 1) } else { "--".to_owned() });
    pn.text(LEFT + 752.0, y + 72.0, 10.5, Al::Mid, th.dim, "Pattern");
    pn.text(LEFT + 826.0, y + 72.0, 10.5, Al::Mid, th.dim, "Step");
    LINKS.knobs(pn, &[P::GAIN as usize, P::LEVEL as usize], LEFT + 754.0, y + 98.0, 14.0, 78.0);
    pn.text(LEFT + 735.0, y + 151.0, 11.0, Al::Mid, th.dim, "Dirt");
    pn.pick_bare(P::DIRT, LEFT + 754.0, y + 140.0, 118.0);
    roll(pn, LEFT, 218.0, w);
    bank(pn, LEFT + w + 8.0, y, WIDE - w - 8.0);
}

fn open(pn: &Panel) -> usize {
    (pn.v(P::PATTERN_NO) as usize).clamp(1, PATTERNS) - 1
}

fn get(pn: &Panel, k: usize) -> Vec<f32> {
    pn.shared.array(line::TABLES[k]).filter(|d| d.len() == line::LEN).unwrap_or_else(line::empty)
}

fn put(pn: &mut Panel, k: usize, data: Vec<f32>) {
    pn.shared.set_array(line::TABLES[k], data);
    pn.mem.touched = true;
}

const SHOWN: usize = 16;

fn roll(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let h = 420.0;
    plate(pn, x, y, w, h, "");
    let steps = pn.v(P::LENGTH) as usize;
    let pages = steps.div_ceil(SHOWN).max(1);
    let playing = if pn.probe(show::OWN + 1) as usize == open(pn) { pn.probe(show::OWN) } else { -1.0 };
    let mut page = (pn.num("page") as usize).min(pages - 1);
    if pn.num("still") < 0.5 && playing >= 0.0 && pages > 1 {
        page = (playing as usize / SHOWN).min(pages - 1);
        pn.set_num("page", page as f32);
    }
    let k = open(pn);
    let mut data = get(pn, k);
    let before = data.clone();
    label(pn, x + 12.0, y + 17.0, &format!("Pattern {}", k + 1));
    for q in 0..4 {
        let name = format!("{} to {}", q * SHOWN + 1, (q + 1) * SHOWN);
        if q < pages {
            if pn.button(&name, x + 120.0 + q as f32 * 78.0, y + 7.0, 74.0, 21.0, q == page) {
                pn.set_num("page", q as f32);
                pn.set_num("still", 1.0);
            }
        }
    }
    if pages > 1 {
        let still = pn.num("still") > 0.5;
        if pn.button("Follow", x + 120.0 + pages as f32 * 78.0, y + 7.0, 60.0, 21.0, !still) {
            pn.set_num("still", !still as u8 as f32);
        }
    }
    pn.text(x + w - 12.0, y + 17.0, 11.0, Al::Right, th.dim, "Click or paint notes. The right button takes them away.");
    let rows = (HIGH - LOW) as usize + 1;
    let (gx, gy) = (x + 58.0, y + 38.0);
    let (cw, rh) = ((w - 72.0) / SHOWN as f32, 6.5);
    let gh = rows as f32 * rh;
    window(pn, gx - 44.0, gy, w - 28.0, gh);
    let root = {
        let r = pn.probe(show::OWN + 2);
        if r >= 0.0 && pn.pick_of(P::RUN) == 2 { r } else { pn.v(P::ROOT) }
    } as i32;
    for r in 0..rows {
        let note = HIGH as i32 - r as i32;
        let black = matches!((root + note).rem_euclid(12), 1 | 3 | 6 | 8 | 10);
        let ry = gy + r as f32 * rh;
        if black {
            pn.fill(gx, ry, w - 72.0, rh, 0.0, Color32::from_white_alpha(7));
        }
        if note % 12 == 0 {
            pn.fill(gx, ry, w - 72.0, rh, 0.0, clear(RED, 0.10));
            let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][(root + note).rem_euclid(12) as usize];
            pn.text(gx - 8.0, ry + rh / 2.0, 11.0, Al::Right, PALE, &format!("{name}{}", (root + note).div_euclid(12) - 1));
        }
    }
    let first = page * SHOWN;
    for i in 0..=SHOWN {
        let c = clear(PALE, if i % 4 == 0 { 0.28 } else { 0.10 });
        pn.fill(gx + i as f32 * cw, gy, 1.0, gh, 0.0, c);
    }
    let live = |i: usize| i < steps;
    if playing >= first as f32 && playing < (first + SHOWN) as f32 {
        pn.fill(gx + (playing - first as f32) * cw, gy, cw, gh, 0.0, clear(RED, 0.16));
    }
    if steps < first + SHOWN {
        pn.fill(gx + (steps - first) as f32 * cw, gy, (first + SHOWN - steps) as f32 * cw, gh, 0.0, clear(Color32::BLACK, 0.5));
    }
    // Slides first, so that the notes lie on them.
    let mid = |note: f32| gy + (HIGH - note + 0.5) * rh;
    let mut held: Option<f32> = None;
    for i in 0..steps.min(first + SHOWN) {
        let s: [f32; FIELD] = std::array::from_fn(|j| data[i * FIELD + j]);
        let bx = gx + (i as f32 - first as f32) * cw;
        let next = (i + 1) % steps;
        let goes_on = s[SLIDE] > 0.5 || data[next * FIELD + GATE] == 2.0;
        let long = if goes_on { 1.0 } else { pn.v(P::GATE) };
        let note = match s[GATE] as u8 {
            1 => Some(s[NOTE]),
            2 => held,
            _ => None,
        };
        held = note;
        let Some(note) = note.filter(|_| i >= first) else {
            continue;
        };
        let (accent, sounding) = (s[ACCENT] > 0.5, playing == i as f32);
        let c = if sounding {
            Color32::WHITE
        } else if accent {
            rgb(0xffd23c)
        } else {
            RED
        };
        let c = clear(c, if s[GATE] == 1.0 { 0.35 + 0.65 * s[CHANCE].clamp(0.0, 1.0) } else { 0.6 });
        if s[SLIDE] > 0.5 && data[next * FIELD + GATE] == 1.0 && next > i {
            let to = data[next * FIELD + NOTE];
            pn.path(&[(bx + cw * 0.72, mid(note)), (bx + cw * 1.02, mid(to))], 2.4, clear(c, 0.75));
        }
        let parts = (s[REPEAT] as usize).clamp(1, 4);
        let bw = (cw - 2.0) / parts as f32;
        for r in 0..parts {
            let wide = if r + 1 == parts { long } else { pn.v(P::GATE) };
            pn.fill(
                bx + 1.0 + r as f32 * bw,
                mid(note) - rh * 0.5 - 0.5,
                (bw * wide - if goes_on { 0.0 } else { 1.0 }).max(3.0),
                rh + 1.0,
                2.0,
                c,
            );
        }
        if accent {
            pn.glow(bx + cw * 0.3, mid(note), 12.0, clear(c, 0.35));
        }
    }
    let r = pn.touch("roll", pn.rect(gx, gy, SHOWN as f32 * cw, gh), Sense::click_and_drag());
    if let Some(at) = r.interact_pointer_pos().or(r.hover_pos()) {
        let q = at - pn.origin;
        let i = first + ((q.x - gx) / cw).clamp(0.0, SHOWN as f32 - 1.0) as usize;
        let note = HIGH - ((q.y - gy) / rh).clamp(0.0, rows as f32 - 1.0).floor();
        let s = i * FIELD;
        pn.frame(gx + (i - first) as f32 * cw + 1.0, mid(note) - rh / 2.0, cw - 2.0, rh, 1.0, 1.0, clear(PALE, 0.6));
        let (first_down, down, right) =
            pn.ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.secondary_down()));
        if live(i) {
            if right && r.is_pointer_button_down_on() {
                data[s + GATE] = 0.0;
            } else if first_down && data[s + GATE] == 1.0 && data[s + NOTE] == note {
                data[s + GATE] = 0.0;
                pn.set_num("wipe", 1.0);
            } else if first_down {
                pn.set_num("wipe", 0.0);
            }
            if down && r.is_pointer_button_down_on() {
                if pn.num("wipe") > 0.5 {
                    data[s + GATE] = 0.0;
                } else {
                    data[s + GATE] = 1.0;
                    data[s + NOTE] = note;
                }
            }
        }
    }
    // Rows of switches below the notes.
    let ry = gy + gh + 10.0;
    for (j, (name, tall)) in [("Accent", 20.0), ("Slide", 20.0), ("Tie", 20.0), ("Chance", 28.0), ("Repeat", 20.0)].into_iter().enumerate()
    {
        let py = ry + [0.0, 24.0, 48.0, 72.0, 104.0][j];
        if j >= 2 {
            pn.text(gx - 8.0, py + tall / 2.0, 11.0, Al::Right, th.ink, name);
        } else {
            // The name itself is a switch for the whole pattern, for playing with it live.
            let all = [P::ALL_ACCENT, P::ALL_SLIDE][j];
            let on = pn.on(all);
            let r = pn
                .touch(("all", j), pn.rect(gx - 66.0, py, 62.0, tall), Sense::click())
                .on_hover_text(["Accent on every step", "Slide on every step"][j])
                .on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() {
                pn.set(all, !on as u8 as f32);
            }
            pn.fill(
                gx - 55.0,
                py + 1.0,
                50.0,
                tall - 2.0,
                3.0,
                if on {
                    RED
                } else if r.hovered() {
                    rgb(0xf4f5f6)
                } else {
                    rgb(0xb4b8bd)
                },
            );
            pn.text(gx - 30.0, py + tall / 2.0, 11.0, Al::Mid, if on { Color32::WHITE } else { th.ink }, name);
        }
        for q in 0..SHOWN {
            let i = first + q;
            let s = i * FIELD;
            let bx = gx + q as f32 * cw + 2.0;
            let bw = cw - 4.0;
            let r = pn.touch(("row", j, q), pn.rect(bx, py, bw, tall), Sense::click_and_drag());
            let field = [ACCENT, SLIDE, GATE, CHANCE, REPEAT][j];
            let v = data[s + field];
            let on = match j {
                0 | 1 => v > 0.5,
                2 => v == 2.0,
                3 => true,
                _ => v > 1.0,
            };
            let c = if j == 0 { rgb(0xffd23c) } else { RED };
            let dim = if live(i) { 1.0 } else { 0.3 };
            pn.fill(bx, py, bw, tall, 3.0, clear(if r.hovered() { rgb(0x3c3f45) } else { rgb(0x2a2c30) }, dim));
            if live(i) {
                match j {
                    3 => {
                        pn.fill(bx, py + tall * (1.0 - v), bw, tall * v, 3.0, clear(RED, if v < 0.995 { 0.35 + 0.4 * v } else { 0.22 }));
                        if v < 0.995 {
                            pn.text(bx + bw / 2.0, py + tall / 2.0, 10.5, Al::Mid, Color32::WHITE, &format!("{:.0}", v * 100.0));
                        }
                        if (r.dragged() || r.is_pointer_button_down_on())
                            && let Some(at) = r.interact_pointer_pos()
                        {
                            data[s + field] = (20.0 * (1.0 - (at.y - pn.origin.y - py) / tall)).round().clamp(0.0, 20.0) / 20.0;
                        }
                    }
                    4 => {
                        pn.text(
                            bx + bw / 2.0,
                            py + tall / 2.0,
                            11.0,
                            Al::Mid,
                            if on { RED } else { rgb(0x8a8d92) },
                            &format!("x {}", v as i32),
                        );
                        if r.clicked() {
                            data[s + field] = if v >= 4.0 { 1.0 } else { v + 1.0 };
                        } else if r.secondary_clicked() {
                            data[s + field] = if v <= 1.0 { 4.0 } else { v - 1.0 };
                        }
                    }
                    _ => {
                        pn.led(bx + bw / 2.0, py + tall / 2.0, 4.0, c, on as u8 as f32);
                        if r.clicked() {
                            data[s + field] = if on {
                                0.0
                            } else if j == 2 {
                                2.0
                            } else {
                                1.0
                            };
                        }
                    }
                }
            }
        }
    }
    if data != before {
        put(pn, k, data);
    }
}

/// A thin bar for a number that belongs to the window and not to the sound.
fn bar(pn: &mut Panel, name: &'static str, id: &'static str, start: f32, x: f32, y: f32, w: f32) -> f32 {
    let th = pn.th;
    // Numbers of the window begin at 0, so what is kept is the distance to the start.
    let v = (pn.num(id) + start).clamp(0.0, 1.0);
    let r = pn.touch(id, pn.rect(x, y - 9.0, w, 26.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    let mut v = v;
    if r.dragged() || r.is_pointer_button_down_on() {
        if let Some(at) = r.interact_pointer_pos() {
            v = ((at.x - pn.origin.x - x) / w).clamp(0.0, 1.0);
        }
    } else if r.double_clicked() {
        v = start;
    }
    pn.set_num(id, v - start);
    pn.text(x, y - 3.0, 11.0, Al::Left, if r.hovered() { th.ink } else { th.dim }, name);
    pn.fill(x, y + 6.0, w, 6.0, 3.0, rgb(0x55595f));
    pn.fill(x, y + 6.0, w * v, 6.0, 3.0, th.accent);
    v
}

fn bank(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    plate(pn, x, y, w, 592.0, "Bank");
    let now = open(pn);
    let playing = pn.probe(show::OWN + 1) as usize;
    let runs = pn.probe(show::OWN) >= 0.0;
    let bw = (w - 24.0) / 8.0;
    for k in 0..PATTERNS {
        let (bx, by) = (x + 12.0 + (k % 8) as f32 * bw, y + 30.0 + (k / 8) as f32 * 32.0);
        if pn.button(&(k + 1).to_string(), bx, by, bw - 4.0, 22.0, k == now) {
            pn.set(P::PATTERN_NO, k as f32 + 1.0);
        }
        let full = pn.shared.array(line::TABLES[k]).is_some_and(|d| d.iter().step_by(FIELD).any(|g| *g == 1.0));
        let lit = runs && playing == k;
        pn.led(
            bx + bw / 2.0 - 2.0,
            by + 26.0,
            1.8,
            RED,
            if lit {
                1.0
            } else if full {
                0.35
            } else {
                0.0
            },
        );
    }
    let half = (w - 32.0) / 2.0;
    pn.pick(P::RUN, x + 12.0, y + 112.0, half);
    pn.pick(P::ROW, x + 20.0 + half, y + 112.0, half);
    pn.pick(P::WAY, x + 12.0, y + 154.0, half);
    pn.switch_named(P::SEND, x + 20.0 + half, y + 165.0, "Send notes on");
    LINKS.knobs(pn, &[P::LENGTH as usize, P::SWING as usize, P::GATE as usize, P::PARTS as usize], x + 40.0, y + 202.0, 14.0, 78.0);
    // The order in which patterns follow each other.
    let parts = pn.v(P::PARTS) as usize;
    let mut order = pn.shared.array(line::ORDER_TABLE).unwrap_or_else(|| (0..PARTS).map(|k| k as f32).collect());
    order.resize(PARTS, 0.0);
    let ow = (w - 24.0) / PARTS as f32;
    for k in 0..PARTS {
        let ox = x + 12.0 + k as f32 * ow;
        let on = k < parts && parts > 1;
        let r = pn
            .touch(("order", k), pn.rect(ox, y + 240.0, ow - 2.0, 20.0), Sense::click())
            .on_hover_text("Click: next pattern. Right button: the one before");
        pn.fill(ox, y + 240.0, ow - 2.0, 20.0, 2.0, if on { DARK } else { rgb(0xa6aab0) });
        pn.text(
            ox + ow / 2.0 - 1.0,
            y + 250.0,
            10.5,
            Al::Mid,
            if on { rgb(0xff9080) } else { rgb(0x6a6e74) },
            &format!("{}", order[k] as usize + 1),
        );
        let turn = if r.clicked() {
            1
        } else if r.secondary_clicked() {
            PATTERNS - 1
        } else {
            0
        };
        if turn > 0 {
            order[k] = ((order[k] as usize + turn) % PATTERNS) as f32;
            pn.shared.set_array(line::ORDER_TABLE, order.clone());
            pn.mem.touched = true;
        }
    }
    LINKS.knobs(pn, &[P::LATE as usize, P::LOOSE as usize, P::CHANGE as usize, P::ROOT as usize], x + 40.0, y + 286.0, 14.0, 78.0);
    let steps = pn.v(P::LENGTH) as usize;
    let tw = (w - 24.0) / 5.0;
    for (j, name) in ["Copy", "Paste", "Clear", "Left", "Right", "Up", "Down", "Dense", "Turn", "Fill"].into_iter().enumerate() {
        let hint = [
            "Keep this pattern",
            "Put the kept one here",
            "Take all notes away",
            "One step earlier",
            "One step later",
            "A semitone up",
            "A semitone down",
            "Fill the rests with the note before",
            "Play it from the end to the start",
            "Repeat these steps up to 64",
        ][j];
        let (bx, by) = (x + 12.0 + (j % 5) as f32 * tw, y + 326.0 + (j / 5) as f32 * 26.0);
        let hit = pn.button(name, bx, by, tw - 3.0, 22.0, false);
        pn.touch(("hint", j), pn.rect(bx, by, tw - 3.0, 22.0), Sense::hover()).on_hover_text(hint);
        if !hit {
            continue;
        }
        let kept = pn.ui.scope_id().with("copied");
        let mut d = get(pn, now);
        let n = steps * FIELD;
        match j {
            0 => {
                pn.ui.data_mut(|m| m.insert_temp(kept, d.clone()));
            }
            1 => d = pn.ui.data(|m| m.get_temp(kept)).unwrap_or(d),
            2 => d = line::empty(),
            3 => d[..n].rotate_left(FIELD),
            4 => d[..n].rotate_right(FIELD),
            5 | 6 => d.iter_mut().skip(NOTE).step_by(FIELD).for_each(|v| *v = (*v + if j == 5 { 1.0 } else { -1.0 }).clamp(LOW, HIGH)),
            7 => {
                let mut last = 0.0;
                for s in d[..n].chunks_mut(FIELD) {
                    if s[GATE] == 1.0 { last = s[NOTE] } else { (s[GATE], s[NOTE], s[ACCENT]) = (1.0, last, 0.0) }
                }
            }
            8 => {
                let old = d.clone();
                (0..steps).for_each(|i| d[i * FIELD..][..FIELD].copy_from_slice(&old[(steps - 1 - i) * FIELD..][..FIELD]));
            }
            _ => {
                let old = d.clone();
                (steps..STEPS).for_each(|i| d[i * FIELD..][..FIELD].copy_from_slice(&old[(i % steps) * FIELD..][..FIELD]));
            }
        }
        if j > 0 {
            put(pn, now, d);
        }
    }
    label(pn, x + 12.0, y + 396.0, "Make a pattern");
    let scale = (pn.num("scale") as usize) % SCALES.len();
    if pn.button(SCALES[scale].0, x + w - 106.0, y + 386.0, 94.0, 21.0, false) {
        pn.set_num("scale", ((scale + 1) % SCALES.len()) as f32);
    }
    let start = Wish::default();
    let bars = [
        ("Notes", "w_notes", start.notes),
        ("Accents", "w_accents", start.accents),
        ("Slides", "w_slides", start.slides),
        ("Octaves", "w_leaps", start.leaps),
        ("Reach", "w_far", start.far),
        ("Comes back", "w_again", start.again),
    ];
    let sw = (w - 24.0 - 24.0) / 3.0;
    let v: Vec<f32> = bars
        .iter()
        .enumerate()
        .map(|(j, (name, id, start))| {
            bar(pn, name, id, *start, x + 12.0 + (j % 3) as f32 * (sw + 12.0), y + 422.0 + (j / 3) as f32 * 32.0, sw)
        })
        .collect();
    let wish = Wish { scale, notes: v[0], accents: v[1], slides: v[2], leaps: v[3], far: v[4], again: v[5] };
    let seed = (pn.ui.input(|i| i.time) * 1000.0) as u32;
    if pn.button("New", x + 12.0, y + 482.0, half, 28.0, true) {
        put(pn, now, line::make(seed, steps, &wish));
    }
    if pn.button("Change a little", x + 20.0 + half, y + 482.0, half, 28.0, false) {
        let d = line::vary(&get(pn, now), seed, steps, &wish);
        put(pn, now, d);
    }
    label(pn, x + 12.0, y + 530.0, "Phrases");
    let phrase = pn.num("phrase") as usize % PHRASES.len();
    let mut to = None;
    if pn.button("<", x + 12.0, y + 548.0, 26.0, 26.0, false) {
        to = Some((phrase + PHRASES.len() - 1) % PHRASES.len());
    }
    if pn.button(">", x + w - 38.0, y + 548.0, 26.0, 26.0, false) {
        to = Some((phrase + 1) % PHRASES.len());
    }
    if pn.button(PHRASES[phrase].0, x + 42.0, y + 548.0, w - 84.0, 26.0, false) {
        to = Some(phrase);
    }
    if let Some(k) = to {
        pn.set_num("phrase", k as f32);
        put(pn, now, line::read(PHRASES[k].1));
        pn.set(P::LENGTH, PHRASES[k].1.split_whitespace().count() as f32);
    }
    pn.text(x + w - 12.0, y + 530.0, 11.0, Al::Right, th.dim, &format!("{} of {}", phrase + 1, PHRASES.len()));
}

fn lid(pn: &mut Panel) {
    let th = pn.th;
    let y = 46.0;
    let w = 560.0;
    plate(pn, LEFT, y, w, 296.0, "Wave and filter");
    pn.pick_bare(P::KIND, LEFT + 150.0, y + 5.0, 130.0);
    pn.switch(P::SING, LEFT + 300.0, y + 16.0);
    let (gx, gy, gw, gh) = (LEFT + 15.0, y + 36.0, w - 30.0, 110.0);
    window(pn, gx, gy, gw, gh);
    pn.spectrum(show::SPECTRUM, gx + 2.0, gy + 4.0, gw - 4.0, gh - 6.0, clear(PALE, 0.4), true);
    const N: usize = 90;
    let list: Vec<f32> = (0..N).map(|k| 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32)).collect();
    let live = pn.probe(show::OWN + 3);
    let hz = if live > 0.0 { (live.atan() / std::f32::consts::PI * 192_000.0).clamp(20.0, 18_000.0) } else { pn.v(P::HZ) };
    let gain = response(pn.pick_of(P::KIND), hz, pn.v(P::RES), pn.on(P::SING), &list);
    pn.plot(gx + 2.0, gy + 4.0, gw - 4.0, gh - 6.0, N, RED, false, |k| (0.62 + gain[k] / 80.0).clamp(0.0, 1.0));
    let r = pn.touch("response", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(P::HZ) + d.x / gw, pn.norm(P::RES) - d.y / gh);
        pn.set_norm(P::HZ as usize, a.clamp(0.0, 1.0));
        pn.set_norm(P::RES as usize, b.clamp(0.0, 1.0));
    }
    let step = (w - 20.0) / 7.0;
    let x0 = LEFT + 10.0 + step / 2.0;
    LINKS.knobs(
        pn,
        &[
            P::WIDTH as usize,
            P::SUB as usize,
            P::NOISE as usize,
            P::BITE as usize,
            P::BY_KEY as usize,
            P::SWEEP as usize,
            P::A_DECAY as usize,
        ],
        x0,
        y + 182.0,
        17.0,
        step,
    );
    LINKS.knobs(
        pn,
        &[P::ATTACK as usize, P::FADE as usize, P::RELEASE as usize, P::SLIDE as usize, P::TOUCH as usize, P::COUNT as usize],
        x0,
        y + 246.0,
        17.0,
        step,
    );
    pn.pick(P::MODE, LEFT + w - 100.0, y + 240.0, 92.0);

    let x = LEFT + w + 8.0;
    let w = 316.0;
    plate(pn, x, y, w, 296.0, "Dirt");
    pn.pick_bare(P::DIRT, x + 150.0, y + 5.0, 154.0);
    let (gx, gy, gw, gh) = (x + 15.0, y + 36.0, 150.0, 120.0);
    window(pn, gx, gy, gw, gh);
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(PALE, 0.2));
    pn.line((gx + gw / 2.0, gy), (gx + gw / 2.0, gy + gh), 1.0, clear(PALE, 0.2));
    let (kind, gain) = (pn.pick_of(P::DIRT), pn.v(P::GAIN));
    pn.plot(gx + 3.0, gy + 3.0, gw - 6.0, gh - 6.0, 150, RED, false, |k| {
        0.5 + 0.42 * bend(kind, k as f32 / 74.5 - 1.0, gain).clamp(-1.1, 1.1)
    });
    let r = pn.touch("dirt", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        pn.set(P::GAIN, (gain - r.drag_delta().y / 160.0).clamp(0.0, 1.0));
    }
    for (j, t) in [
        ["Nothing happens", "to the wave.", ""],
        ["A small amplifier,", "a little uneven.", ""],
        ["Two diodes that", "bend early.", ""],
        ["Opens late, cuts", "one side, sags.", ""],
        ["Loud parts fold", "back inside.", ""],
        ["Half of the wave", "turned around.", ""],
        ["Few bits and few", "samples.", ""],
        ["A speaker with a", "tear in its cone.", ""],
        ["Cut off straight", "at both sides.", ""],
        ["Turns back at the", "edge, in lines.", ""],
        ["Too loud comes in", "at the other side.", ""],
        ["A switch adds the", "octave below.", ""],
        ["Too slow for the", "wave, so it leans.", ""],
        ["Soft parts fall", "into a gap.", ""],
        ["Only the upper", "half gets through.", ""],
        ["Adds the third and", "the fifth tone.", ""],
        ["No bottom, no top,", "much too loud.", ""],
        ["Bits of the number", "change places.", ""],
        ["Almost only up", "and down.", ""],
        ["Two amplifiers, one", "behind the other.", ""],
    ][kind]
        .into_iter()
        .enumerate()
    {
        pn.text(x + 180.0, y + 52.0 + 16.0 * j as f32, 11.5, Al::Left, th.ink, t);
    }
    pn.switch(P::BEFORE, x + 178.0, y + 126.0);
    LINKS.knobs(pn, &[P::GAIN as usize, P::TONE as usize, P::BASS as usize, P::MIX as usize], x + 46.0, y + 200.0, 20.0, 75.0);
    pn.text(x + 14.0, y + 264.0, 11.0, Al::Left, th.dim, "Clean bass goes past the dirt, so that the");
    pn.text(x + 14.0, y + 278.0, 11.0, Al::Left, th.dim, "bottom stays round when the top is torn.");

    let x = x + w + 8.0;
    let w = LEFT + WIDE - x;
    plate(pn, x, y, w, 296.0, "Second box");
    pn.switch(P::TWO, x + w - 66.0, y + 16.0);
    LINKS.knobs(pn, &[P::T_WAVE as usize, P::T_SEMI as usize, P::T_FINE as usize], x + 56.0, y + 72.0, 20.0, 102.0);
    LINKS.knobs(pn, &[P::T_HZ as usize, P::T_LEVEL as usize, P::APART as usize], x + 56.0, y + 146.0, 20.0, 102.0);
    LINKS.knobs(pn, &[P::T_LAG as usize], x + 56.0, y + 220.0, 20.0, 102.0);
    pn.text(x + 104.0, y + 208.0, 11.0, Al::Left, th.dim, "It plays the same pattern,");
    pn.text(x + 104.0, y + 222.0, 11.0, Al::Left, th.dim, "on time or some steps behind,");
    pn.text(x + 104.0, y + 236.0, 11.0, Al::Left, th.dim, "through a filter of its own.");

    let y = 350.0;
    plate(pn, LEFT, y, 404.0, 288.0, "Envelope 1");
    LINKS.chip(pn, ENV1, "Move", LEFT + 336.0, y + 6.0, 56.0, 20.0);
    ui::envelope(pn, ENV, LEFT + 14.0, y + 34.0, 376.0, 116.0, pn.probe(show::ENV), RED);
    for j in 0..8 {
        LINKS.knob(pn, ENV + j, LEFT + 54.0 + (j % 4) as f32 * 98.0, y + 180.0 + (j / 4) as f32 * 56.0, 14.0);
    }

    let x = LEFT + 412.0;
    let w = LEFT + WIDE - x;
    plate(pn, x, y, w, 288.0, "Slow waves");
    let k = ui::tabs(pn, "lfo", &["1", "2"], x + 120.0, y + 5.0, 80.0, 20.0);
    LINKS.chip(pn, LFO1 + k, "Move", x + w - 70.0, y + 6.0, 56.0, 20.0);
    let i = |l: L| lfo_at(k) + l as usize;
    ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 14.0, y + 34.0, 560.0, 116.0, pn.probe(show::TURN + k), RED);
    ui::wave_starts(pn, WAVE_TABLES[k], x + 584.0, y + 34.0, w - 594.0, 116.0, 4, th.accent);
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], x + 42.0, y + 188.0, 17.0, 66.0);
    pn.pick(i(L::SYNC), x + 296.0, y + 180.0, 90.0);
    pn.pick(i(L::MODE), x + 394.0, y + 180.0, 90.0);
    pn.pick(i(L::KIND), x + 492.0, y + 180.0, 130.0);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    if pn.button(&format!("Grid {}", ui::GRIDS[grid]), x + w - 90.0, y + 180.0, 76.0, 22.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
    for (j, (s, name)) in [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Pressure"),
        (src::CHANCE, "Chance"),
        (super::ACC, "Accent"),
        (src::MACRO, "Macro 1"),
        (src::MACRO + 1, "Macro 2"),
        (src::MACRO + 2, "Macro 3"),
        (src::MACRO + 3, "Macro 4"),
    ]
    .into_iter()
    .enumerate()
    {
        LINKS.chip(pn, s, name, x + 14.0 + j as f32 * 77.0, y + 252.0, 73.0, 21.0);
    }
    pn.switch(P::GLIDE_ALL, x + 296.0, y + 226.0);
}

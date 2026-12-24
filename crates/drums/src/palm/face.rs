//! The face of Palmwright: a printed cloth. Eight blocks with an instrument each, cut into wood
//! and printed in four colours, and below them the groove as rows of printed signs.

use super::P::*;
use super::grooves::{self, GROOVES, LANES, LEN, SIZE, STEPS, TABLES, UNIT};
use super::hands::{KINDS, STROKES};
use super::{ALL_DEFS, K, key_of, place};
use wright_core::face::*;

const RED: Color32 = rgb(0xb3261e);
const GREEN: Color32 = rgb(0x17594a);
const DARK: Color32 = rgb(0x2a1712);
const CREAM: Color32 = rgb(0xf6e7c4);
const GOLD: Color32 = rgb(0xd99a2b);
/// Ground and print of the eight blocks.
const PRINTS: [(Color32, Color32); LANES] =
    [(RED, CREAM), (CREAM, DARK), (GREEN, CREAM), (DARK, GOLD), (CREAM, RED), (RED, GOLD), (DARK, CREAM), (GREEN, GOLD)];

pub fn draw(pn: &mut Panel) {
    border(pn, 0.0, 0.0, 1120.0);
    for lane in 0..LANES {
        block(pn, lane, 16.0 + lane as f32 * 136.4, 24.0, 133.0, 164.0);
    }
    border(pn, 0.0, 194.0, 1120.0);
    editor(pn, 16.0, 218.0, 552.0, 156.0);
    playing(pn, 578.0, 218.0, 526.0, 156.0);
    if pn.num("list") > 0.5 {
        list(pn, 16.0, 384.0, 1088.0, 290.0);
    } else {
        cloth(pn, 16.0, 384.0, 1088.0, 290.0);
    }
}

fn chosen(pn: &Panel) -> usize {
    (pn.num("place") as usize).min(LANES - 1)
}

fn kind(pn: &Panel, lane: usize) -> usize {
    pn.pick_of(place(lane, K::KIND)).min(KINDS.len() - 1)
}

/// A band of triangles and dots, 18 high.
fn border(pn: &Panel, x: f32, y: f32, w: f32) {
    pn.fill(x, y, w, 18.0, 0.0, DARK);
    let n = (w / 20.0) as usize;
    for k in 0..n {
        let a = x + k as f32 * 20.0;
        pn.shape(&[(a + 1.0, y + 16.0), (a + 10.0, y + 3.0), (a + 19.0, y + 16.0)], if k % 2 == 0 { CREAM } else { GOLD });
        pn.shape(&[(a + 6.0, y + 16.0), (a + 10.0, y + 10.0), (a + 14.0, y + 16.0)], RED);
        pn.circle(a, y + 5.0, 2.0, CREAM);
    }
}

/// A plate of cream with a dark edge that is printed a little off its place.
fn sheet(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 3.0, y + 3.0, w, h, 0.0, clear(DARK, 0.85));
    pn.fill(x, y, w, h, 0.0, CREAM);
    pn.frame(x, y, w, h, 0.0, 2.0, DARK);
}

fn block(pn: &mut Panel, lane: usize, x: f32, y: f32, w: f32, h: f32) {
    let (ground, print) = PRINTS[lane];
    let flash = pn.probe(lane).clamp(0.0, 1.0);
    let on = chosen(pn) == lane;
    let k = kind(pn, lane);
    let quiet = pn.on(place(lane, K::MUTE));
    pn.fill(x, y, w, h, 0.0, if on { DARK } else { shade(ground, -0.35) });
    let e = if on { 4.0 } else { 2.0 };
    pn.fill(x + e, y + e, w - 2.0 * e, h - 2.0 * e, 0.0, ground);
    // A row of small teeth inside the frame.
    for i in 0..11 {
        let a = x + 11.0 + i as f32 * (w - 22.0) / 11.0;
        let t = (w - 22.0) / 22.0;
        pn.shape(&[(a, y + 8.0), (a + 2.0 * t, y + 8.0), (a + t, y + 13.0)], clear(print, 0.9));
    }
    // Rays behind the instrument, longer when it is struck.
    let (cx, cy) = (x + w / 2.0, y + 72.0);
    for i in 0..18 {
        let a = i as f32 / 18.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        let (r0, r1) = (47.0, 50.0 + 3.0 * (i % 2) as f32 + 9.0 * flash);
        pn.line((cx + c * r0, cy + s * r0), (cx + c * r1, cy + s * r1), 2.0, clear(print, 0.35 + 0.65 * flash));
    }
    let lift = 3.0 * flash;
    icon(pn, k, cx, cy - lift, if quiet { clear(print, 0.35) } else { print }, ground);
    pn.title(cx, y + h - 27.0, 14.0, Al::Mid, print, KINDS[k].name);
    // The stroke that was played last, and its key.
    let last = pn.probe(8 + lane) as usize;
    let text = if flash > 0.02 {
        KINDS[k].strokes[last.min(4)].name.to_string()
    } else {
        format!("{} to {}", note(key_of(lane, 0)), note(key_of(lane, 4)))
    };
    pn.text(cx, y + h - 12.0, 10.0, Al::Mid, clear(print, 0.85), &text);
    let r = pn.touch(("block", lane), pn.rect(x, y, w, h - 4.0), Sense::click_and_drag());
    if r.is_pointer_button_down_on() {
        if pn.num("hit") == 0.0 {
            // Struck near the rim it slaps, in the middle it is the bass.
            let q = r.interact_pointer_pos().map(|q| q - pn.origin).unwrap_or_default();
            let far = ((q.x - cx) / 48.0).hypot((q.y - cy) / 48.0);
            let stroke = if far > 0.95 {
                1
            } else if far < 0.35 {
                2
            } else {
                0
            };
            pn.set_num("place", lane as f32);
            pn.set_num("hit", key_of(lane, stroke) as f32);
            pn.shared.click(key_of(lane, stroke), 0.85);
        }
    } else if (key_of(lane, 0)..=key_of(lane, 4)).contains(&(pn.num("hit") as u8)) {
        pn.shared.click(pn.num("hit") as u8, 0.0);
        pn.set_num("hit", 0.0);
    }
    for (i, (what, name)) in [(K::MUTE, "M"), (K::SOLO, "S")].into_iter().enumerate() {
        let (bx, by) = (if i == 0 { x + 8.0 } else { x + w - 24.0 }, y + 17.0);
        let p = place(lane, what);
        let on = pn.on(p);
        let r = pn.touch(("ms", lane, i), pn.rect(bx, by, 16.0, 14.0), Sense::click());
        if r.clicked() {
            pn.set(p, !on as u8 as f32);
        }
        if on {
            pn.fill(bx, by, 16.0, 14.0, 0.0, print);
        }
        pn.text(bx + 8.0, by + 7.0, 10.0, Al::Mid, if on { ground } else { clear(print, if r.hovered() { 1.0 } else { 0.7 }) }, name);
    }
}

fn note(key: u8) -> String {
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", names[key as usize % 12], key as i32 / 12 - 1)
}

fn oval(pn: &Panel, cx: f32, cy: f32, rx: f32, ry: f32, c: Color32) {
    let points: Vec<(f32, f32)> =
        (0..28).map(|k| k as f32 / 28.0 * std::f32::consts::TAU).map(|a| (cx + rx * a.cos(), cy + ry * a.sin())).collect();
    pn.shape(&points, c);
}

/// A row of triangles cut out of something.
fn teeth(pn: &Panel, x0: f32, x1: f32, y: f32, high: f32, n: usize, c: Color32) {
    let t = (x1 - x0) / n as f32;
    for k in 0..n {
        let a = x0 + k as f32 * t;
        pn.shape(&[(a, y), (a + t, y), (a + t / 2.0, y + high)], c);
    }
}

/// The instruments as a wood cut: `c` is printed, `g` is cut out.
fn icon(pn: &Panel, kind: usize, x: f32, y: f32, c: Color32, g: Color32) {
    match kind {
        0 | 5 => {
            // Conga: a long barrel. The low drum is wide and short.
            let (top, mid, low, h) = if kind == 0 { (17.0, 23.0, 14.0, 36.0) } else { (32.0, 32.0, 32.0, 24.0) };
            pn.shape(
                &[(x - top, y - h), (x + top, y - h), (x + mid, y - h * 0.2), (x + low, y + h), (x - low, y + h), (x - mid, y - h * 0.2)],
                c,
            );
            oval(pn, x, y - h, top + 3.0, 6.0, c);
            oval(pn, x, y - h, top - 1.0, 3.4, g);
            teeth(pn, x - mid + 3.0, x + mid - 3.0, y - h * 0.35, 10.0, 6, g);
            pn.fill(x - mid + 3.0, y + h * 0.12, 2.0 * mid - 6.0, 2.5, 0.0, g);
            teeth(pn, x - low, x + low, y + h * 0.35, 9.0, 4, g);
            if kind == 5 {
                pn.fill(x - 32.0, y + h - 4.0, 64.0, 3.0, 0.0, g);
            }
        }
        1 => {
            for (dx, r) in [(-15.0, 15.0), (19.0, 19.0)] {
                pn.shape(
                    &[(x + dx - r, y - 14.0), (x + dx + r, y - 14.0), (x + dx + r * 0.84, y + 17.0), (x + dx - r * 0.84, y + 17.0)],
                    c,
                );
                oval(pn, x + dx, y - 14.0, r + 1.5, 5.0, c);
                oval(pn, x + dx, y - 14.0, r - 2.0, 2.8, g);
                teeth(pn, x + dx - r + 3.0, x + dx + r - 3.0, y - 3.0, 9.0, 4, g);
            }
            pn.fill(x - 5.0, y - 2.0, 8.0, 10.0, 0.0, c);
        }
        2 | 3 => {
            // Djembe and goblet: a cup on a foot.
            let (cup, foot, waist) = if kind == 2 { (30.0, 17.0, 9.0) } else { (24.0, 18.0, 8.0) };
            pn.shape(
                &[
                    (x - cup, y - 34.0),
                    (x + cup, y - 34.0),
                    (x + cup * 0.85, y - 14.0),
                    (x + waist, y + 6.0),
                    (x - waist, y + 6.0),
                    (x - cup * 0.85, y - 14.0),
                ],
                c,
            );
            pn.shape(&[(x - waist, y + 6.0), (x + waist, y + 6.0), (x + foot, y + 37.0), (x - foot, y + 37.0)], c);
            oval(pn, x, y - 34.0, cup + 2.0, 6.0, c);
            oval(pn, x, y - 34.0, cup - 2.0, 3.4, g);
            if kind == 2 {
                for k in -3..=3 {
                    let k = k as f32;
                    pn.line((x + k * 8.0, y - 26.0), (x + k * 5.0 + 4.0, y - 8.0), 1.6, g);
                    pn.line((x + k * 8.0, y - 26.0), (x + k * 5.0 - 4.0, y - 8.0), 1.6, g);
                }
            } else {
                teeth(pn, x - 19.0, x + 19.0, y - 24.0, 12.0, 5, g);
            }
            pn.fill(x - waist - 1.0, y + 5.0, 2.0 * waist + 2.0, 2.5, 0.0, g);
            teeth(pn, x - foot + 5.0, x + foot - 5.0, y + 22.0, 9.0, 4, g);
        }
        4 | 11 => {
            pn.circle(x, y, 37.0, c);
            pn.circle(x, y, 30.0, g);
            pn.circle(x, y, 27.0, c);
            for k in 0..8 {
                let (s, co) = (k as f32 / 8.0 * std::f32::consts::TAU).sin_cos();
                if kind == 11 {
                    let (jx, jy) = (x + co * 34.0, y + s * 34.0);
                    pn.circle(jx, jy, 6.0, g);
                    pn.circle(jx, jy, 4.4, c);
                    pn.circle(jx, jy, 1.4, g);
                }
                let (px, py) = (x + co * 13.0, y + s * 13.0);
                pn.shape(&[(px - s * 4.0, py + co * 4.0), (px + s * 4.0, py - co * 4.0), (x + co * 24.0, y + s * 24.0)], g);
            }
            pn.circle(x, y, 7.0, g);
            pn.circle(x, y, 3.0, c);
        }
        6 | 7 => {
            // The two drums of a pair: the small one of wood, the round one of metal.
            let r = if kind == 6 { 24.0 } else { 33.0 };
            if kind == 6 {
                pn.shape(&[(x - 23.0, y - 18.0), (x + 23.0, y - 18.0), (x + 29.0, y + 30.0), (x - 29.0, y + 30.0)], c);
            } else {
                oval(pn, x, y + 4.0, 35.0, 28.0, c);
                pn.fill(x - 20.0, y + 28.0, 40.0, 5.0, 0.0, c);
            }
            oval(pn, x, y - 18.0, r + 1.0, 9.0, c);
            oval(pn, x, y - 18.0, r - 3.0, 6.4, g);
            oval(pn, x + if kind == 7 { 6.0 } else { 0.0 }, y - 18.0, 9.0, 3.6, c);
            for k in -3..=3 {
                let k = k as f32;
                pn.line((x + k * 7.0, y - 7.0), (x + k * 8.0, y + 22.0), 1.8, g);
            }
            if kind == 6 {
                for k in [-1.0, 0.0, 1.0] {
                    pn.fill(x + k * 16.0 - 5.0, y + 6.0, 10.0, 7.0, 0.0, g);
                }
            }
        }
        8 => {
            pn.shape(&[(x - 25.0, y - 30.0), (x + 17.0, y - 30.0), (x + 17.0, y + 36.0), (x - 25.0, y + 36.0)], c);
            pn.shape(&[(x + 19.0, y - 30.0), (x + 30.0, y - 38.0), (x + 30.0, y + 26.0), (x + 19.0, y + 36.0)], c);
            pn.shape(&[(x - 25.0, y - 32.0), (x + 17.0, y - 32.0), (x + 29.0, y - 40.0), (x - 12.0, y - 40.0)], c);
            pn.frame(x - 21.0, y - 26.0, 34.0, 58.0, 0.0, 1.6, g);
            pn.circle(x - 4.0, y + 6.0, 9.0, g);
            teeth(pn, x - 18.0, x + 10.0, y - 21.0, 9.0, 4, g);
        }
        9 => {
            oval(pn, x, y + 8.0, 31.0, 27.0, c);
            pn.shape(&[(x - 9.0, y - 34.0), (x + 9.0, y - 34.0), (x + 7.0, y - 14.0), (x - 7.0, y - 14.0)], c);
            oval(pn, x, y - 34.0, 13.0, 4.0, c);
            oval(pn, x, y - 34.0, 8.0, 2.0, g);
            pn.circle(x + 11.0, y + 2.0, 7.0, g);
            teeth(pn, x - 27.0, x + 27.0, y + 14.0, 8.0, 7, g);
        }
        10 => {
            for (dx, dy) in [(-15.0, 3.0), (17.0, -5.0)] {
                oval(pn, x + dx, y + dy - 13.0, 14.0, 18.0, c);
                pn.shape(
                    &[(x + dx - 3.5, y + dy), (x + dx + 3.5, y + dy), (x + dx + 3.0, y + dy + 34.0), (x + dx - 3.0, y + dy + 34.0)],
                    c,
                );
                pn.fill(x + dx - 12.0, y + dy - 15.0, 24.0, 2.4, 0.0, g);
                for k in -1..=1 {
                    pn.circle(x + dx + k as f32 * 7.0, y + dy - 22.0, 1.8, g);
                    pn.circle(x + dx + k as f32 * 7.0, y + dy - 6.0, 1.8, g);
                }
            }
        }
        12 => {
            for (a, b) in [((-30.0, 18.0), (18.0, -26.0)), ((-16.0, -24.0), (30.0, 22.0))] {
                pn.line((x + a.0, y + a.1), (x + b.0, y + b.1), 13.0, g);
                pn.line((x + a.0, y + a.1), (x + b.0, y + b.1), 10.0, c);
                for t in [0.15, 0.85] {
                    let (px, py) = (x + a.0 + (b.0 - a.0) * t, y + a.1 + (b.1 - a.1) * t);
                    pn.circle(px, py, 2.4, g);
                }
            }
        }
        13 => {
            for (k, wide) in [(0, 30.0), (1, 26.0)] {
                let y = y - 22.0 + k as f32 * 26.0;
                pn.fill(x - wide, y, 2.0 * wide, 21.0, 0.0, c);
                pn.fill(x - wide + 7.0, y + 8.0, 2.0 * wide - 14.0, 4.0, 0.0, g);
                pn.circle(x - wide + 5.0, y + 4.0, 1.6, g);
                pn.circle(x + wide - 5.0, y + 4.0, 1.6, g);
            }
        }
        14 => {
            for (dx, s) in [(-15.0, 1.0f32), (17.0, 0.72)] {
                pn.shape(
                    &[
                        (x + dx - 4.0, y - 16.0),
                        (x + dx + 4.0, y - 16.0),
                        (x + dx + 15.0 * s, y - 16.0 + 46.0 * s),
                        (x + dx - 15.0 * s, y - 16.0 + 46.0 * s),
                    ],
                    c,
                );
                pn.fill(x + dx - 12.0 * s, y - 24.0 + 46.0 * s, 24.0 * s, 2.4, 0.0, g);
                pn.circle(x + dx, y - 4.0 + 12.0 * s, 2.6, g);
            }
            pn.path(&[(x - 15.0, y - 16.0), (x - 15.0, y - 32.0), (x + 17.0, y - 32.0), (x + 17.0, y - 16.0)], 4.0, c);
        }
        15 => {
            oval(pn, x, y, 38.0, 14.0, c);
            for k in -5..=5 {
                pn.fill(x + k as f32 * 5.4 - 1.0, y - 9.0, 2.0, 18.0, 0.0, g);
            }
            pn.line((x - 24.0, y + 30.0), (x + 22.0, y - 26.0), 6.0, g);
            pn.line((x - 24.0, y + 30.0), (x + 22.0, y - 26.0), 3.2, c);
        }
        16 => {
            for s in [-1.0f32, 1.0] {
                let hx = x + s * 13.0;
                pn.fill(hx - 8.0, y - 4.0, 16.0, 26.0, 4.0, c);
                for k in 0..4 {
                    let k = k as f32;
                    pn.fill(hx - 8.0 + k * 4.2, y - 26.0 + (k - 1.5).abs() * 4.0, 3.4, 26.0, 1.7, c);
                }
                pn.line((hx - s * 7.0, y + 10.0), (hx - s * 15.0, y - 4.0), 4.0, c);
                pn.fill(hx - 6.0, y + 24.0, 12.0, 11.0, 0.0, c);
                pn.circle(hx, y + 8.0, 3.4, g);
            }
        }
        _ => {
            let p = [(x - 30.0, y + 26.0), (x + 30.0, y + 26.0), (x, y - 30.0)];
            pn.path(&[(p[0].0 + 8.0, p[0].1), p[1], p[2], (p[0].0, p[0].1 - 3.0)], 5.0, c);
            pn.line((x - 34.0, y - 12.0), (x - 14.0, y + 14.0), 3.0, c);
            pn.circle(x, y - 34.0, 3.4, c);
        }
    }
}

fn named(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32, name: &str) {
    let th = pn.th;
    let (_, near) = pn.bare_knob(th.knob, th.cap, i, x, y, r);
    let text = if near { ALL_DEFS[i].text(pn.v(i), ALL_DEFS) } else { name.into() };
    pn.text(x, y + r + 12.0, 10.5, Al::Mid, if near { RED } else { DARK }, &text);
}

fn editor(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    let lane = chosen(pn);
    let k = kind(pn, lane);
    let (ground, print) = PRINTS[lane];
    pn.fill(x + 8.0, y + 8.0, 26.0, 26.0, 0.0, ground);
    pn.title(x + 21.0, y + 21.0, 15.0, Al::Mid, print, &format!("{}", lane + 1));
    pn.pick_bare(place(lane, K::KIND), x + 42.0, y + 10.0, 132.0);
    // The five strokes, to be played.
    for (s, stroke) in KINDS[k].strokes.iter().enumerate() {
        let bx = x + 186.0 + s as f32 * 72.0;
        let lit = pn.probe(lane) > 0.3 && pn.probe(8 + lane) as usize == s;
        let r = pn.touch(("stroke", s), pn.rect(bx, y + 8.0, 69.0, 28.0), Sense::click_and_drag());
        let down = r.is_pointer_button_down_on();
        pn.fill(
            bx,
            y + 8.0,
            69.0,
            28.0,
            0.0,
            if lit || down {
                RED
            } else if r.hovered() {
                GOLD
            } else {
                DARK
            },
        );
        sign(pn, s, bx + 11.0, y + 22.0, 5.0, CREAM);
        pn.text(bx + 41.0, y + 22.0, 10.5, Al::Mid, CREAM, stroke.name);
        let key = key_of(lane, s);
        if down && pn.num("stroke") == 0.0 {
            pn.set_num("stroke", key as f32);
            pn.shared.click(key, 0.85);
        } else if !down && pn.num("stroke") as u8 == key {
            pn.set_num("stroke", 0.0);
            pn.shared.click(key, 0.0);
        }
    }
    for (i, (what, name)) in [
        (K::TUNE, "Tuning"),
        (K::RING, "Ring"),
        (K::TONE, "Tone"),
        (K::EXTRA, KINDS[k].extra),
        (K::HAND, "Hand"),
        (K::GAIN, "Level"),
        (K::SIDE, "Side"),
    ]
    .into_iter()
    .enumerate()
    {
        named(pn, place(lane, what), x + 44.0 + i as f32 * 77.4, y + 74.0, 19.0, name);
    }
    let hint = match k {
        10 => "Ring: how long the seeds roll. Seeds: how many there are.",
        4 | 11 => "Rings: how many there are. Hand: soft or hard.",
        8 => "Wires: the rattle behind the front. Hand: soft or hard.",
        _ => "Air: the breath of the body on bass strokes. Hand: soft or hard.",
    };
    pn.line((x + 12.0, y + 122.0), (x + w - 12.0, y + 122.0), 1.0, clear(DARK, 0.4));
    pn.text(x + 14.0, y + 139.0, 10.5, Al::Left, pn.th.dim, hint);
    pn.text(x + w - 14.0, y + 139.0, 10.5, Al::Right, pn.th.dim, &format!("Keys {} to {}", note(key_of(lane, 0)), note(key_of(lane, 4))));
}

fn playing(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    for (i, (p, name)) in [
        (HUMAN, "Loose"),
        (FORCE, "Dynamics"),
        (GHOST, "Little strokes"),
        (HANDS, "Never same"),
        (TENSION, "Tension"),
        (TOUCH, "Touch"),
        (WIDE, "Width"),
    ]
    .into_iter()
    .enumerate()
    {
        named(pn, p as usize, x + 42.0 + i as f32 * 73.5, y + 34.0, 17.0, name);
    }
    for (i, (p, name)) in
        [(TUNE_ALL, "Tuning"), (RING_ALL, "Ring"), (PRESS, "Press"), (HEAT, "Heat"), (LEVEL, "Output"), (CLAVE_LEVEL, "Clave")]
            .into_iter()
            .enumerate()
    {
        named(pn, p as usize, x + 42.0 + i as f32 * 62.0, y + 106.0, 17.0, name);
    }
    pn.pick(CLAVE_KIND, x + 398.0, y + 98.0, 116.0);
    pn.switch(SENDS, x + 398.0, y + 136.0);
}

/// The sign for a stroke: ring, spike, square, cross, dot.
fn sign(pn: &Panel, stroke: usize, x: f32, y: f32, r: f32, c: Color32) {
    match stroke {
        0 => pn.ring(x, y, r * 0.86, r * 0.5, c),
        1 => pn.shape(&[(x - r, y + r * 0.8), (x + r, y + r * 0.8), (x, y - r)], c),
        2 => pn.fill(x - r * 0.9, y - r * 0.9, r * 1.8, r * 1.8, 0.0, c),
        3 => {
            pn.line((x - r * 0.8, y - r * 0.8), (x + r * 0.8, y + r * 0.8), r * 0.5, c);
            pn.line((x - r * 0.8, y + r * 0.8), (x + r * 0.8, y - r * 0.8), r * 0.5, c);
        }
        _ => pn.circle(x, y, r * 0.5, c),
    }
}

fn table(pn: &Panel, part: usize) -> Vec<f32> {
    let mut t = pn.shared.array(TABLES[part]).unwrap_or_else(grooves::first);
    t.resize(SIZE, 0.0);
    t
}

fn transport(pn: &mut Panel, x: f32, y: f32) {
    let run = pn.pick_of(RUNS);
    for (k, name) in ["Stop", "Host", "Play"].iter().enumerate() {
        if tab(pn, ("run", k), name, x + k as f32 * 54.0, y, 52.0, run == k) {
            pn.set(RUNS, k as f32);
        }
    }
    let x = x + 176.0;
    let speed = pn.pick_of(SPEED);
    for (k, name) in ["Half", "Normal", "Double"].iter().enumerate() {
        if tab(pn, ("speed", k), name, x + k as f32 * 60.0, y, 58.0, speed == k) {
            pn.set(SPEED, k as f32);
        }
    }
    pn.slider(SWING, x + 196.0, y + 12.0, 120.0);
    pn.text(x + 336.0, y + 12.0, 10.5, Al::Left, DARK, "Change");
    pn.pick_bare(TURN, x + 380.0, y + 1.0, 92.0);
}

fn tab(pn: &mut Panel, id: (&'static str, usize), name: &str, x: f32, y: f32, w: f32, lit: bool) -> bool {
    let r = pn.touch(id, pn.rect(x, y, w, 24.0), Sense::click());
    pn.fill(
        x,
        y,
        w,
        24.0,
        0.0,
        if lit {
            RED
        } else if r.hovered() {
            GOLD
        } else {
            DARK
        },
    );
    pn.text(x + w / 2.0, y + 12.0, 11.0, Al::Mid, CREAM, name);
    r.clicked()
}

fn cloth(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    transport(pn, x + 10.0, y + 8.0);
    let part = (pn.num("part") as usize).min(1);
    for (k, name) in ["Main", "Change"].iter().enumerate() {
        if tab(pn, ("part", k), name, x + w - 312.0 + k as f32 * 66.0, y + 8.0, 64.0, part == k) {
            pn.set_num("part", k as f32);
        }
    }
    if tab(pn, ("list", 0), "Choose a groove", x + w - 170.0, y + 8.0, 160.0, false) {
        pn.set_num("list", 1.0);
    }
    let t = table(pn, part);
    let len = (t[LEN] as usize).clamp(1, STEPS);
    let unit = (t[UNIT] as usize).max(1);
    let (gx, gy, gw) = (x + 118.0, y + 44.0, w - 130.0);
    let row = 26.0;
    let step = gw / len as f32;
    let place_now = if pn.probe(16) >= 0.0 && pn.probe(17) as usize == part { pn.probe(16) as usize } else { usize::MAX };
    let brush = pn.num("brush") as usize;
    for lane in 0..LANES {
        let ly = gy + lane as f32 * row;
        let (ground, print) = PRINTS[lane];
        let on = lane == chosen(pn);
        let r = pn.touch(("lane", lane), pn.rect(x + 8.0, ly, 106.0, row - 3.0), Sense::click());
        if r.clicked() {
            pn.set_num("place", lane as f32);
        }
        pn.fill(x + 8.0, ly, 106.0, row - 3.0, 0.0, if on { ground } else { clear(DARK, 0.10) });
        pn.fill(x + 8.0, ly, 5.0, row - 3.0, 0.0, if ground == CREAM { print } else { ground });
        pn.text(x + 20.0, ly + row / 2.0 - 1.5, 11.0, Al::Left, if on { print } else { DARK }, KINDS[kind(pn, lane)].name);
        for k in 0..len {
            let sx = gx + k as f32 * step;
            let i = lane * STEPS + k;
            let beat = k / unit;
            let r = pn.touch(("step", lane, k), pn.rect(sx, ly, step, row - 3.0), Sense::click());
            let under = if k == place_now {
                GOLD
            } else if beat % 2 == 0 {
                clear(DARK, 0.13)
            } else {
                clear(DARK, 0.06)
            };
            pn.fill(sx + 1.0, ly, step - 2.0, row - 3.0, 0.0, if r.hovered() { clear(GOLD, 0.7) } else { under });
            let now = grooves::read(t[i]);
            if r.clicked() || r.secondary_clicked() {
                let x = match now {
                    // The same stroke again: soft, normal, strong, and gone.
                    Some((s, level)) if s == brush && !r.secondary_clicked() => {
                        if level == 0 {
                            0.0
                        } else if level == 1 {
                            grooves::step(s, 2)
                        } else {
                            grooves::step(s, 0)
                        }
                    }
                    _ if r.secondary_clicked() => 0.0,
                    _ => grooves::step(brush, 1),
                };
                pn.shared.edit(TABLES[part], i, x, grooves::first);
                pn.mem.touched = true;
            }
            if let Some((s, level)) = now {
                let size = [4.6f32, 6.8, 8.8][level].min(step * 0.42);
                sign(
                    pn,
                    s,
                    sx + step / 2.0,
                    ly + row / 2.0 - 1.5,
                    size,
                    clear([DARK, RED, GREEN, DARK, DARK][s], if level == 0 { 0.7 } else { 1.0 }),
                );
            }
        }
    }
    // Which stroke is printed by a click, and the length.
    let by = gy + 8.0 * row + 4.0;
    pn.text(x + 12.0, by + 12.0, 10.5, Al::Left, DARK, "Print with");
    let strokes = &KINDS[kind(pn, chosen(pn))].strokes;
    for s in 0..STROKES {
        let bx = gx + s as f32 * 92.0;
        let on = brush == s;
        let r = pn.touch(("brush", s), pn.rect(bx, by, 88.0, 24.0), Sense::click());
        if r.clicked() {
            pn.set_num("brush", s as f32);
        }
        pn.fill(bx, by, 88.0, 24.0, 0.0, if on { DARK } else { clear(DARK, if r.hovered() { 0.25 } else { 0.10 }) });
        sign(pn, s, bx + 13.0, by + 12.0, 6.0, if on { CREAM } else { DARK });
        pn.text(bx + 52.0, by + 12.0, 10.5, Al::Mid, if on { CREAM } else { DARK }, strokes[s].name);
    }
    let bx = gx + 480.0;
    pn.text(bx, by + 12.0, 10.5, Al::Left, DARK, &format!("{len} steps, {unit} in a beat"));
    for (k, (name, slot, d)) in
        [("-", LEN, -1.0f32), ("+", LEN, 1.0), ("Beat -", UNIT, -1.0), ("Beat +", UNIT, 1.0)].into_iter().enumerate()
    {
        let wide = if k < 2 { 26.0 } else { 52.0 };
        let nx = bx + 142.0 + if k < 2 { k as f32 * 29.0 } else { 62.0 + (k - 2) as f32 * 55.0 };
        if tab(pn, ("size", k), name, nx, by, wide, false) {
            let to = if slot == LEN { (t[LEN] + d).clamp(1.0, STEPS as f32) } else { (t[UNIT] + d).clamp(1.0, 8.0) };
            // Both parts have the same measure.
            for name in TABLES {
                pn.shared.edit(name, slot, to, grooves::first);
            }
            pn.mem.touched = true;
        }
    }
    if tab(pn, ("clear", 0), "Clear this row", x + w - 218.0, by, 100.0, false) {
        let lane = chosen(pn);
        let mut t = t.clone();
        t[lane * STEPS..(lane + 1) * STEPS].fill(0.0);
        pn.shared.set_array(TABLES[part], t);
        pn.mem.touched = true;
    }
    if tab(pn, ("copy", 0), if part == 0 { "Main to change" } else { "Change to main" }, x + w - 114.0, by, 104.0, false) {
        pn.shared.set_array(TABLES[1 - part], t);
        pn.mem.touched = true;
    }
}

fn list(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    transport(pn, x + 10.0, y + 8.0);
    if tab(pn, ("list", 1), "Back to the steps", x + w - 170.0, y + 8.0, 160.0, true) {
        pn.set_num("list", 0.0);
    }
    let (cols, each) = (6, (w - 20.0) / 6.0);
    let rows = GROOVES.len().div_ceil(cols);
    let high = (h - 46.0) / rows as f32;
    for (k, g) in GROOVES.iter().enumerate() {
        // Down the columns, so that one place stays together.
        let (gx, gy) = (x + 10.0 + (k / rows) as f32 * each, y + 40.0 + (k % rows) as f32 * high);
        let r = pn.touch(("groove", k), pn.rect(gx, gy, each - 6.0, high - 3.0), Sense::click());
        if r.clicked() {
            let [a, b] = grooves::tables(g);
            pn.shared.set_array(TABLES[0], a);
            pn.shared.set_array(TABLES[1], b);
            pn.mem.touched = true;
        }
        pn.fill(gx, gy, each - 6.0, high - 3.0, 0.0, if r.hovered() { GOLD } else { clear(DARK, 0.09) });
        pn.title(gx + 8.0, gy + high / 2.0 - 1.5, 12.5, Al::Left, DARK, g.name);
        let steps = g.main[0].1.len();
        pn.text(gx + each - 14.0, gy + high / 2.0 - 1.5, 9.5, Al::Right, pn.th.dim, &format!("{} · {}", g.place, steps));
    }
}

//! The face of Lutewright: a painted page. On the left stands the instrument, drawn by brush, with
//! strings that swing. In the middle the scale lies on a wheel, where quarter tones can be seen.

use super::P::*;
use super::instruments::*;
use super::{FIRST_SWITCH, ORNAMENTS, SWITCH_NAMES, rolls, scales};
use wright_core::NOTES;
use wright_core::face::*;

const RED: Color32 = rgb(0xb5371f);
const BLUE: Color32 = rgb(0x1f5f74);
const GOLD: Color32 = rgb(0xd9982b);
const GREEN: Color32 = rgb(0x5d7a3a);
const INK: Color32 = rgb(0x3a2116);
const CREAM: Color32 = rgb(0xf6ead0);

pub fn draw(pn: &mut Panel) {
    pn.surface(0.0, 0.0, 1160.0, 660.0, Surface::Paper, rgb(0xf1e4c6));
    ribbon(pn, 0.0, 0.0, 1160.0, 16.0);
    portrait(pn, 16.0, 28.0, 268.0, 530.0);
    for (k, name) in ["Scale and rolls", "Instruments", "Hands", "Drones and room"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        let x = 300.0 + k as f32 * 148.0;
        let r = pn.touch(("lute tab", k), pn.rect(x, 26.0, 140.0, 28.0), Sense::click());
        if r.clicked() {
            pn.set_num("tab", k as f32);
        }
        pn.write(
            Face::Serif,
            x + 70.0,
            38.0,
            16.0,
            Al::Mid,
            if on {
                RED
            } else if r.hovered() {
                INK
            } else {
                rgb(0x8a6a4c)
            },
            name,
        );
        if on {
            // A stroke of the brush.
            let line: Vec<_> = (0..=20)
                .map(|i| {
                    let t = i as f32 / 20.0;
                    (x + 14.0 + 112.0 * t, 53.0 + 1.6 * (t * 9.0).sin())
                })
                .collect();
            pn.path(&line, 3.2, RED);
        }
    }
    match pn.num("tab") as usize {
        0 => play(pn),
        1 => collection(pn),
        2 => hands(pn),
        _ => room(pn),
    }
    keyboard(pn);
}

/// A woven border of triangles and diamonds.
fn ribbon(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, RED);
    let n = (w / 20.0) as usize;
    for k in 0..=n {
        let cx = x + k as f32 * 20.0 + 10.0;
        if cx + 9.0 > x + w {
            break;
        }
        let c = if k % 2 == 0 { GOLD } else { CREAM };
        pn.shape(&[(cx, y + 2.0), (cx + 7.0, y + h / 2.0), (cx, y + h - 2.0), (cx - 7.0, y + h / 2.0)], c);
        pn.shape(
            &[(cx, y + 5.0), (cx + 3.5, y + h / 2.0), (cx, y + h - 5.0), (cx - 3.5, y + h / 2.0)],
            if k % 2 == 0 { BLUE } else { RED },
        );
    }
    pn.fill(x, y + h, w, 1.5, 0.0, INK);
}

/// Half the width of a body at a height from 0, at the neck, to 1.
fn half(shape: Shape, t: f32) -> f32 {
    let round = |a: f32, b: f32| -> f32 {
        let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
        (4.0 * u * (1.0 - u)).max(0.0).sqrt()
    };
    match shape {
        Shape::Drum => round(0.0, 1.0),
        Shape::Gourd => (0.96 * round(0.12, 1.0)).max(0.22 + 0.5 * t).min(if t > 0.55 { round(0.12, 1.0) } else { 1.0 }),
        Shape::Drop => (t * 1.55).min(1.0).powf(0.85).min(round(0.16, 1.0).max(if t < 0.55 { 1.0 } else { 0.0 })) * 0.96 + 0.08 * (1.0 - t),
        Shape::Pear => (0.14 + 1.05 * (t * 1.25).min(1.0).powf(1.35)).min(1.0).min(if t > 0.6 { round(0.2, 1.0) } else { 1.0 }),
        Shape::Small => {
            let (a, b) = (0.76 * round(0.0, 0.62), 1.0 * round(0.36, 1.0));
            // The waist is soft.
            let m = a.max(b);
            if (0.36..0.62).contains(&t) { m.max(0.66) } else { m }
        }
        Shape::Square => 0.9 * (1.0 - (2.0 * t - 1.0).abs().powi(8)).max(0.0).powf(0.25),
        Shape::Triangle => 0.10 + 1.0 * t,
        Shape::Waisted => {
            let (a, b) = (0.62 * round(-0.05, 0.56), 0.86 * round(0.40, 1.0));
            let m = a.max(b);
            if (0.4..0.56).contains(&t) { m.max(0.42) } else { m }
        }
        Shape::Trapeze => 0.52 + 0.48 * t,
        Shape::Long => 0.36 + 0.03 * (t * std::f32::consts::PI).sin(),
        Shape::Harp | Shape::Lyre => 1.0,
    }
}

/// Fills a body with light from the left.
fn body(pn: &Panel, shape: Shape, cx: f32, y: f32, w: f32, h: f32, c: Color32, line: f32) {
    let step = if h > 80.0 { 1.0 } else { 0.5 };
    let n = (h / step) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let m = half(shape, t) * w / 2.0;
        let yy = y + k as f32 * step;
        let (l, mid, r) = (shade(c, -0.10), shade(c, 0.20), shade(c, -0.34));
        draw::across(&pn.p, pn.rect(cx - m, yy, m * 0.8, step + 0.4), l, mid);
        draw::across(&pn.p, pn.rect(cx - m * 0.2, yy, m * 1.2, step + 0.4), mid, r);
    }
    let edge = |side: f32| -> Vec<(f32, f32)> {
        (0..=60)
            .map(|k| {
                let t = k as f32 / 60.0;
                (cx + side * half(shape, t) * w / 2.0, y + h * t)
            })
            .collect()
    };
    let mut whole = edge(-1.0);
    whole.extend(edge(1.0).into_iter().rev());
    if let Some(first) = whole.first().copied() {
        whole.push(first);
    }
    pn.path(&whole, line, INK);
}

/// Colour of the front.
fn front(l: &Lute, k: usize) -> Color32 {
    match l.shape {
        Shape::Drum | Shape::Square => rgb(0xf2e6cc),
        Shape::Gourd => rgb(0xb8692e),
        Shape::Harp | Shape::Lyre => rgb(0xa8743a),
        Shape::Triangle => rgb(0xe0a552),
        Shape::Long => rgb(0xc98f4e),
        _ => [rgb(0xd99a4a), rgb(0xc8783a), rgb(0xe2b264), rgb(0xa85c33)][k % 4],
    }
}

/// A flower of eight leaves.
fn rose(pn: &Panel, x: f32, y: f32, r: f32, a: Color32, b: Color32) {
    pn.circle(x, y, r, a);
    for k in 0..8 {
        let t = k as f32 / 8.0 * std::f32::consts::TAU;
        let (s, c) = t.sin_cos();
        let (px, py) = (x + c * r * 0.52, y + s * r * 0.52);
        let q = r * 0.34;
        pn.shape(
            &[
                (px + c * q, py + s * q),
                (px - s * q * 0.55, py + c * q * 0.55),
                (px - c * q, py - s * q),
                (px + s * q * 0.55, py - c * q * 0.55),
            ],
            b,
        );
    }
    pn.circle(x, y, r * 0.16, b);
    pn.ring(x, y, r, 1.0 + r * 0.05, INK);
}

fn portrait(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let which = pn.pick_of(LUTE).min(LUTES.len() - 1);
    let l = LUTES[which];
    // A pointed arch, painted blue, with a woven frame.
    pn.fill(x, y, w, h, 3.0, BLUE);
    pn.surface(x, y, w, h, Surface::Paper, rgb(0x1f5f74));
    pn.frame(x + 4.0, y + 4.0, w - 8.0, h - 8.0, 2.0, 1.6, GOLD);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(x + 6.0, y + 6.0, w - 12.0, h - 12.0));
    for (r, c) in [(150.0, 0.10), (112.0, 0.10), (74.0, 0.12)] {
        pn.circle(x + w / 2.0, y + 214.0, r, clear(GOLD, c));
    }
    for (cx, cy, s) in [(x + 28.0, y + 30.0, 1.0), (x + w - 28.0, y + 30.0, -1.0)] {
        for k in 0..5 {
            let a = k as f32 * 0.35;
            let (dx, dy) = (s * a.cos() * 24.0, a.sin() * 24.0);
            pn.path(&[(cx, cy), (cx + dx * 0.6, cy + dy * 0.6 + 3.0), (cx + dx, cy + dy)], 2.0, clear(GOLD, 0.8));
            pn.circle(cx + dx, cy + dy, 2.6, GOLD);
        }
        pn.circle(cx, cy, 4.0, RED);
    }
    instrument(pn, &l, which, x + w / 2.0, y + 22.0, 400.0);
    pn.p = whole;
    // The name on a band.
    pn.fill(x + 14.0, y + h - 96.0, w - 28.0, 82.0, 3.0, CREAM);
    pn.frame(x + 14.0, y + h - 96.0, w - 28.0, 82.0, 3.0, 1.2, INK);
    let size = if l.name.len() > 22 { 16.0 } else { 20.0 };
    pn.write(Face::Serif, x + w / 2.0, y + h - 72.0, size, Al::Mid, INK, l.name);
    let home = pn.probe(20).max(0.0) as usize;
    let scale = &scales::SCALES[(pn.probe(21).max(0.0) as usize).min(scales::SCALES.len() - 1)];
    pn.text(x + w / 2.0, y + h - 48.0, 12.0, Al::Mid, rgb(0x7a5a3e), &format!("{} on {}", scale.0, NOTES[home % 12]));
    let strings = l.open.iter().filter(|o| **o >= 0).count();
    let what = if strings == 0 {
        "a string for every note".to_string()
    } else {
        format!("{} {}{}", strings, if l.pairs >= 0 { "pairs of strings" } else { "strings" }, if l.frets { "" } else { ", no frets" })
    };
    pn.text(x + w / 2.0, y + h - 30.0, 11.0, Al::Mid, rgb(0x8a6a4c), &what);
    for (dx, by, sign) in [(28.0, -1.0, "‹"), (w - 28.0, 1.0, "›")] {
        let r = pn.touch(("next lute", sign), pn.rect(x + dx - 12.0, y + h - 86.0, 24.0, 28.0), Sense::click());
        pn.write(Face::Serif, x + dx, y + h - 73.0, 24.0, Al::Mid, if r.hovered() { RED } else { INK }, sign);
        if r.clicked() {
            pn.set(LUTE, (which as f32 + by).rem_euclid(LUTES.len() as f32));
        }
    }
}

/// Paints an instrument standing upright, its strings alive.
fn instrument(pn: &mut Panel, l: &Lute, which: usize, cx: f32, y: f32, h: f32) {
    let wood = front(l, which);
    let dark = rgb(0x5a2f1a);
    let time = pn.time as f32;
    let swing = |pn: &mut Panel, k: usize, a: (f32, f32), b: (f32, f32), w: f32| {
        let level = pn.falling(("lute string", k), (pn.probe(k).max(0.0) * 7.0).sqrt().min(1.0));
        let lit = between(CREAM, GOLD, level);
        if level > 0.02 {
            let far = 5.0 * level * (time * 43.0 + k as f32 * 1.7).sin();
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = (dx * dx + dy * dy).sqrt().max(1.0);
            let line: Vec<_> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let s = far * (std::f32::consts::PI * t).sin();
                    (a.0 + dx * t - dy / long * s, a.1 + dy * t + dx / long * s)
                })
                .collect();
            pn.path(&line, w + 3.0 * level, clear(GOLD, 0.3));
            pn.path(&line, w, lit);
        } else {
            pn.line(a, b, w, clear(CREAM, 0.9));
        }
    };
    match l.shape {
        Shape::Harp => {
            let (top, bottom) = (y + 18.0, y + h - 8.0);
            // Sound box, neck and pillar.
            pn.shape(&[(cx - 84.0, bottom - 6.0), (cx - 62.0, bottom + 4.0), (cx + 72.0, top + 66.0), (cx + 58.0, top + 52.0)], wood);
            pn.path(
                &[
                    (cx - 84.0, bottom - 6.0),
                    (cx - 62.0, bottom + 4.0),
                    (cx + 72.0, top + 66.0),
                    (cx + 58.0, top + 52.0),
                    (cx - 84.0, bottom - 6.0),
                ],
                1.6,
                INK,
            );
            let neck: Vec<_> = (0..=24)
                .map(|k| {
                    let t = k as f32 / 24.0;
                    (cx - 92.0 + 156.0 * t, top + 22.0 + 60.0 * t * t - 34.0 * (t * std::f32::consts::PI).sin())
                })
                .collect();
            pn.path(&neck, 17.0, INK);
            pn.path(&neck, 14.0, shade(wood, -0.1));
            pn.line((cx - 88.0, top + 14.0), (cx - 82.0, bottom), 17.0, INK);
            pn.line((cx - 88.0, top + 14.0), (cx - 82.0, bottom), 14.0, shade(wood, 0.1));
            rose(pn, cx - 90.0, top + 12.0, 13.0, RED, GOLD);
            for k in 0..16 {
                let t = (k as f32 + 0.7) / 17.0;
                let i = ((t * 24.0) as usize).min(24);
                let a = (neck[i].0, neck[i].1 + 6.0);
                let q = 1.0 - (1.0 - t) * 0.98;
                let b = (cx - 70.0 + 138.0 * q, bottom - 4.0 - (bottom - top - 62.0) * q);
                swing(pn, k % 10, a, b, 1.3);
            }
        }
        Shape::Lyre => {
            let (top, bottom) = (y + 40.0, y + h - 10.0);
            for s in [-1.0, 1.0] {
                let arm: Vec<_> = (0..=20)
                    .map(|k| {
                        let t = k as f32 / 20.0;
                        (cx + s * (46.0 + 44.0 * (t * 2.6).sin().max(0.0) * (1.0 - 0.3 * t)), bottom - 120.0 - (bottom - 120.0 - top) * t)
                    })
                    .collect();
                pn.path(&arm, 15.0, INK);
                pn.path(&arm, 12.0, shade(wood, -0.15));
            }
            pn.fill(cx - 92.0, top - 8.0, 184.0, 16.0, 7.0, INK);
            pn.fill(cx - 90.0, top - 6.0, 180.0, 12.0, 6.0, wood);
            body(pn, Shape::Drum, cx, bottom - 150.0, 168.0, 150.0, rgb(0xf0dfbc), 2.0);
            rose(pn, cx - 40.0, bottom - 78.0, 12.0, INK, GOLD);
            rose(pn, cx + 40.0, bottom - 78.0, 12.0, INK, GOLD);
            for k in 0..8 {
                let u = k as f32 / 7.0 - 0.5;
                swing(pn, k, (cx + u * 128.0, top + 4.0), (cx + u * 60.0, bottom - 40.0), 1.5);
            }
            pn.fill(cx - 38.0, bottom - 42.0, 76.0, 7.0, 2.0, dark);
        }
        Shape::Long | Shape::Trapeze => {
            let long = l.shape == Shape::Long;
            let (top, tall, wide) = if long { (y, h, 250.0) } else { (y + 70.0, h - 110.0, 224.0) };
            body(pn, l.shape, cx, top, wide, tall, wood, 2.2);
            let count = if long { 13 } else { 18 };
            if long {
                for t in [0.05, 0.93] {
                    let m = half(l.shape, t) * wide / 2.0;
                    pn.fill(cx - m, top + tall * t, m * 2.0, 7.0, 0.0, dark);
                }
            } else {
                rose(pn, cx, top + tall * 0.55, 26.0, dark, GOLD);
            }
            for k in 0..count {
                let u = (k as f32 + 0.5) / count as f32 - 0.5;
                if long {
                    let m = wide * 0.68;
                    let xx = cx + u * m;
                    swing(pn, k % 10, (xx, top + tall * 0.06), (xx, top + tall * 0.93), 1.3);
                    // The bridges stand in a slanting row.
                    let by = top + tall * (0.30 + 0.45 * (u + 0.5));
                    pn.shape(&[(xx, by - 5.0), (xx + 5.0, by + 5.0), (xx - 5.0, by + 5.0)], CREAM);
                    pn.path(&[(xx, by - 5.0), (xx + 5.0, by + 5.0), (xx - 5.0, by + 5.0), (xx, by - 5.0)], 0.8, INK);
                } else {
                    let yy = top + tall * (0.06 + 0.88 * (u + 0.5));
                    let m = half(l.shape, 0.06 + 0.88 * (u + 0.5)) * wide / 2.0 - 7.0;
                    swing(pn, k % 10, (cx - m, yy), (cx + m, yy), 1.2);
                }
            }
        }
        _ => {
            let (share, wide): (f32, f32) = match l.shape {
                Shape::Drum => (0.40, 164.0),
                Shape::Square => (0.33, 128.0),
                Shape::Gourd => (0.42, 172.0),
                Shape::Small => (0.44, 150.0),
                Shape::Triangle => (0.45, 200.0),
                Shape::Waisted => (0.52, 158.0),
                Shape::Drop => (0.47, 168.0),
                _ => (0.50, 164.0),
            };
            let (top, tall) = (y + h * (1.0 - share), h * share);
            let strings: Vec<usize> = (0..6).filter(|s| l.open[*s] >= 0).collect();
            let neck = (10.0 + strings.len() as f32 * 5.6) * if l.shape == Shape::Gourd { 1.5 } else { 1.0 };
            let head = y + 34.0;
            body(pn, l.shape, cx, top, wide, tall, wood, 2.4);
            // Head, neck and frets.
            pn.fill(cx - neck * 0.62, y - 4.0, neck * 1.24, 42.0, 6.0, INK);
            pn.fill(cx - neck * 0.62 + 2.0, y - 2.0, neck * 1.24 - 4.0, 38.0, 5.0, shade(wood, -0.25));
            rose(pn, cx, y + 10.0, 7.0, RED, GOLD);
            let into = if matches!(l.shape, Shape::Drum | Shape::Square) { 0.0 } else { tall * 0.16 };
            pn.fill(cx - neck / 2.0 - 2.0, head, neck + 4.0, top - head + into, 1.0, INK);
            draw::across(&pn.p, pn.rect(cx - neck / 2.0, head, neck, top - head + into - 2.0), rgb(0x6b3a20), rgb(0x40200f));
            let bridge = top + tall * if matches!(l.shape, Shape::Drum | Shape::Square) { 0.72 } else { 0.80 };
            if l.frets {
                for f in 1..=17 {
                    let fy = head + (bridge - head) * (1.0 - (-f as f32 / 12.0).exp2());
                    if fy < top + into - 3.0 {
                        pn.line(
                            (cx - neck / 2.0, fy),
                            (cx + neck / 2.0, fy),
                            if l.shape == Shape::Gourd { 2.6 } else { 1.3 },
                            rgb(0xe8c98a),
                        );
                    }
                }
            }
            for (k, _) in strings.iter().enumerate() {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let py = y + 6.0 + (k / 2) as f32 * 11.0;
                pn.line((cx + side * neck * 0.6, py), (cx + side * (neck * 0.6 + 13.0), py), 4.0, INK);
                pn.circle(cx + side * (neck * 0.6 + 15.0), py, 4.0, CREAM);
                pn.ring(cx + side * (neck * 0.6 + 15.0), py, 4.0, 1.0, INK);
            }
            match l.shape {
                Shape::Drum => {
                    pn.ring(cx, top + tall / 2.0, wide / 2.0 - 5.0, 3.0, rgb(0xb0a184));
                    for k in 0..16 {
                        let a = k as f32 / 16.0 * std::f32::consts::TAU;
                        pn.circle(cx + a.cos() * (wide / 2.0 - 2.0), top + tall / 2.0 + a.sin() * (tall / 2.0 - 2.0), 3.0, GOLD);
                    }
                }
                Shape::Square => pn.fill(cx - 24.0, top + tall * 0.30, 48.0, tall * 0.30, 14.0, clear(rgb(0xc9a56a), 0.45)),
                Shape::Triangle | Shape::Drop | Shape::Small | Shape::Pear => {
                    rose(pn, cx, top + tall * 0.46, wide * if l.shape == Shape::Pear { 0.16 } else { 0.13 }, dark, GOLD)
                }
                Shape::Gourd => {
                    for (r, c) in [(0.40, CREAM), (0.34, RED), (0.30, CREAM)] {
                        pn.ring(cx, top + tall * 0.56, wide * r, 2.0, c);
                    }
                    rose(pn, cx - 34.0, top + tall * 0.40, 9.0, dark, GOLD);
                    rose(pn, cx + 34.0, top + tall * 0.40, 9.0, dark, GOLD);
                }
                Shape::Waisted => {
                    for s in [-1.0, 1.0] {
                        rose(pn, cx + s * 34.0, top + tall * 0.68, 10.0, dark, GOLD);
                        rose(pn, cx + s * 22.0, top + tall * 0.24, 7.0, dark, GOLD);
                    }
                }
                _ => {}
            }
            pn.fill(cx - neck * 0.9, bridge, neck * 1.8, 7.0, 2.0, INK);
            let gap = (neck - 8.0) / strings.len().max(1) as f32;
            for (k, s) in strings.iter().enumerate() {
                let xx = cx + (k as f32 + 0.5 - strings.len() as f32 / 2.0) * gap;
                let bx = cx + (k as f32 + 0.5 - strings.len() as f32 / 2.0) * gap * 1.35;
                if l.pairs >= 0 {
                    pn.line((xx + 2.4, head), (bx + 3.0, bridge), 0.9, clear(CREAM, 0.7));
                }
                swing(pn, *s, (xx, head), (bx, bridge + 2.0), 1.8 - 0.15 * k as f32);
                let fret = pn.probe(10 + s);
                if pn.probe(30 + s) >= 0.0 && fret > 0.4 {
                    let fy = head + (bridge - head) * (1.0 - (-(fret - 0.45) / 12.0).exp2());
                    pn.circle(xx, fy, 6.0, INK);
                    pn.circle(xx, fy, 4.6, RED);
                }
            }
        }
    }
}

// ------------------------------------------------------------------------------- scale and rolls

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, title: &str) {
    pn.fill(x, y, w, h, 3.0, rgb(0xfaf1da));
    pn.frame(x, y, w, h, 3.0, 1.0, rgb(0xcfb98c));
    pn.frame(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 2.0, 0.8, clear(RED, 0.35));
    if !title.is_empty() {
        pn.write(Face::Serif, x + 14.0, y + 19.0, 15.0, Al::Left, RED, title);
    }
}

fn play(pn: &mut Panel) {
    card(pn, 300.0, 66.0, 288.0, 300.0, "Scale");
    wheel(pn, 444.0, 222.0, 98.0);
    pn.pick_bare(SCALE, 360.0, 73.0, 216.0);
    pn.pick_bare(LAYOUT, 312.0, 336.0, 264.0);
    card(pn, 600.0, 66.0, 544.0, 164.0, "Ornaments");
    pn.text(700.0, 85.0, 11.0, Al::Left, rgb(0x8a6a4c), "what the left hand adds to a note");
    for (k, name) in ORNAMENTS.iter().enumerate() {
        let w = 528.0 / 9.0;
        let x = 608.0 + k as f32 * w;
        let on = pn.pick_of(ORNAMENT) == k;
        let r = pn.touch(("ornament", k), pn.rect(x + 1.0, 98.0, w - 2.0, 74.0), Sense::click());
        if r.clicked() {
            pn.set(ORNAMENT, k as f32);
        }
        if on {
            pn.fill(x + 1.0, 98.0, w - 2.0, 74.0, 3.0, BLUE);
        } else if r.hovered() {
            pn.fill(x + 1.0, 98.0, w - 2.0, 74.0, 3.0, clear(GOLD, 0.25));
        }
        let c = if on { CREAM } else { INK };
        figure(pn, k, x + 9.0, 104.0, w - 18.0, 34.0, if on { GOLD } else { RED });
        // Two lines for the longer names.
        let words: Vec<&str> = name.split(' ').collect();
        let (a, b) = if words.len() > 2 {
            (words[..words.len() / 2].join(" "), words[words.len() / 2..].join(" "))
        } else {
            (words[0].to_string(), words[1..].join(" "))
        };
        pn.text(x + w / 2.0, 150.0, 9.3, Al::Mid, c, &a);
        pn.text(x + w / 2.0, 162.0, 9.3, Al::Mid, c, &b);
    }
    pn.slider(ORN_OFTEN, 616.0, 194.0, 156.0);
    pn.slider(ORN_SPEED, 796.0, 194.0, 156.0);
    pn.slider(GLIDE, 976.0, 194.0, 152.0);
    card(pn, 600.0, 242.0, 544.0, 124.0, "Key switches");
    pn.pick_bare(SWITCHES, 1020.0, 249.0, 112.0);
    pn.text(710.0, 261.0, 11.0, Al::Left, rgb(0x8a6a4c), "the keys from C0 to A0 change the next notes");
    let now = pn.probe(24) as usize;
    for (k, name) in SWITCH_NAMES.iter().enumerate() {
        let (c, r) = (k % 5, k / 5);
        let (x, y) = (612.0 + c as f32 * 104.6, 278.0 + r as f32 * 41.0);
        let key = FIRST_SWITCH + k as u8;
        if pn.button("", x, y, 101.0, 36.0, now == k) {
            pn.set(SWITCHES, 1.0);
            pn.shared.click(key, 0.8);
            pn.shared.click(key, 0.0);
        }
        let ink = if now == k { CREAM } else { INK };
        pn.text(x + 50.0, y + 13.0, 12.0, Al::Mid, ink, name);
        pn.text(x + 50.0, y + 26.0, 9.5, Al::Mid, clear(ink, 0.65), &format!("{}0", NOTES[k % 12]));
    }
    // Rolls: beads on a thread.
    card(pn, 300.0, 378.0, 844.0, 180.0, "");
    pn.choice(MODE, 312.0, 390.0, 150.0, 26.0);
    let on = pn.pick_of(MODE) == 1;
    if !on {
        pn.text(480.0, 403.0, 11.5, Al::Left, rgb(0x8a6a4c), "Rolls let the right hand play a rhythm with the notes that you hold.");
    } else {
        pn.pick_bare(ROLL, 474.0, 392.0, 232.0);
        pn.choice(PACE, 718.0, 392.0, 168.0, 22.0);
        pn.pick_bare(HOLD, 898.0, 392.0, 112.0);
        pn.pick_bare(START, 1020.0, 392.0, 112.0);
    }
    let roll = &rolls::ROLLS[pn.pick_of(ROLL).min(rolls::ROLLS.len() - 1)];
    let n = (roll.1 * roll.2) as usize;
    let (gx, gw, gy) = (322.0, 800.0, 466.0);
    let step = gw / n as f32;
    let dim = if on { 1.0 } else { 0.45 };
    pn.line((gx - 8.0, gy), (gx + gw + 8.0, gy), 2.0, clear(INK, dim));
    let running = pn.probe(25) > 0.5;
    let per = roll.2.max(1.0) as usize;
    for i in 0..n {
        let x = gx + (i as f32 + 0.5) * step;
        let (s, loud) = rolls::sign(roll.3, i);
        let r = (step * 0.42).min(if loud { 19.0 } else { 15.0 });
        let lit = running && pn.probe(23) as usize == i;
        if i.is_multiple_of(per) {
            pn.line((x, gy + 24.0), (x, gy + 31.0), 1.6, clear(RED, dim));
        }
        let c = match s {
            b'1'..=b'9' => RED,
            b'd' | b'u' => BLUE,
            b't' => GOLD,
            b'x' => INK,
            _ => CREAM,
        };
        if matches!(s, b'-' | b'.') {
            if s == b'.' {
                pn.ring(x, gy, 3.0, 1.2, clear(INK, dim));
            }
            continue;
        }
        if lit {
            pn.circle(x, gy, r + 5.0, clear(GOLD, 0.7));
        }
        let c = if on { c } else { between(rgb(0xfaf1da), c, 0.45) };
        pn.circle(x, gy, r, c);
        pn.ring(x, gy, r, 1.4, clear(INK, dim));
        match s {
            b'1'..=b'9' => pn.write(Face::Serif, x, gy, (r * 1.15).max(9.0), Al::Mid, CREAM, &((s - b'0').to_string())),
            b'd' => pn.shape(&[(x - r * 0.5, gy - r * 0.3), (x + r * 0.5, gy - r * 0.3), (x, gy + r * 0.6)], CREAM),
            b'u' => pn.shape(&[(x - r * 0.5, gy + r * 0.3), (x + r * 0.5, gy + r * 0.3), (x, gy - r * 0.6)], CREAM),
            b'x' => {
                pn.line((x - r * 0.4, gy - r * 0.4), (x + r * 0.4, gy + r * 0.4), 2.0, CREAM);
                pn.line((x - r * 0.4, gy + r * 0.4), (x + r * 0.4, gy - r * 0.4), 2.0, CREAM);
            }
            _ => pn.ring(x, gy, r * 0.45, 2.0, INK),
        }
    }
    pn.slider(SWING, 322.0, 516.0, 130.0);
    pn.slider(SPREAD, 476.0, 516.0, 130.0);
    pn.slider(ACCENT, 630.0, 516.0, 130.0);
    pn.slider(HUMAN, 784.0, 516.0, 130.0);
    for (k, (c, name)) in [(RED, "note of the chord"), (BLUE, "strum"), (GOLD, "drones"), (INK, "muted")].iter().enumerate() {
        let (x, y) = (946.0 + (k % 2) as f32 * 112.0, 513.0 + (k / 2) as f32 * 18.0);
        pn.circle(x, y, 5.0, *c);
        pn.text(x + 10.0, y, 10.0, Al::Left, rgb(0x7a5a3e), name);
    }
}

/// The path of the pitch in an ornament.
fn figure(pn: &Panel, k: usize, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    let f = |t: f32| -> f32 {
        match k {
            1 => {
                if t < 0.25 {
                    -0.6
                } else {
                    0.0
                }
            }
            2 => {
                if t < 0.25 {
                    0.6
                } else {
                    0.0
                }
            }
            3 => {
                if (0.25..0.5).contains(&t) {
                    0.6
                } else {
                    0.0
                }
            }
            4 => {
                if t < 0.2 {
                    0.6
                } else if t < 0.4 {
                    0.0
                } else if t < 0.6 {
                    -0.6
                } else {
                    0.0
                }
            }
            5 => {
                if (t * 4.0).fract() < 0.5 {
                    0.0
                } else {
                    0.6
                }
            }
            6 => -0.7 * (1.0 - t * 2.2).max(0.0),
            7 => 0.6 * (0.5 - 0.5 * (t * 12.5).cos()),
            8 => 0.6 * (t * 1.8 - 0.4).clamp(0.0, 1.0),
            _ => 0.0,
        }
    };
    pn.line((x, y + h / 2.0), (x + w, y + h / 2.0), 1.0, clear(c, 0.3));
    let line: Vec<_> = (0..=40)
        .map(|i| {
            let t = i as f32 / 40.0;
            (x + w * t, y + h / 2.0 - f(t) * h * 0.55)
        })
        .collect();
    pn.path(&line, 2.4, c);
}

/// Twelve equal steps as marks on the rim, and the steps of the scale where they really are.
fn wheel(pn: &mut Panel, cx: f32, cy: f32, r: f32) {
    let home = pn.probe(20).max(0.0) as i32;
    let which = (pn.probe(21).max(0.0) as usize).min(scales::SCALES.len() - 1);
    let scale = scales::SCALES[which].1;
    let place = |cents: f32, r: f32| {
        let a = (cents / 1200.0 - 0.25) * std::f32::consts::TAU;
        (cx + a.cos() * r, cy + a.sin() * r)
    };
    pn.circle(cx, cy, r + 13.0, rgb(0xe9d6ab));
    pn.ring(cx, cy, r + 13.0, 1.6, INK);
    pn.circle(cx, cy, r - 14.0, rgb(0xfaf1da));
    pn.ring(cx, cy, r - 14.0, 1.0, INK);
    for k in 0..24 {
        let (a, b) = (place(k as f32 * 50.0, r + 13.0), place(k as f32 * 50.0, r + if k % 2 == 0 { 6.0 } else { 10.0 }));
        pn.line(a, b, if k % 2 == 0 { 1.4 } else { 0.8 }, INK);
    }
    let points: Vec<_> = scale.iter().map(|c| place(*c, r - 1.0)).collect();
    // The star that the steps make.
    let mut star: Vec<_> = scale.iter().map(|c| place(*c, r - 15.0)).collect();
    if let Some(first) = star.first().copied() {
        star.push(first);
    }
    pn.path(&star, 1.6, clear(BLUE, 0.8));
    let held: Vec<f32> = (0..10).filter(|s| pn.probe(30 + s) >= 0.0).map(|s| pn.probe(30 + s)).collect();
    for (k, c) in scale.iter().enumerate() {
        let class = (home + (c / 100.0).round() as i32).rem_euclid(12);
        let lit = held.iter().any(|h| (*h as i32).rem_euclid(12) == class);
        let quarter = ((c / 100.0).round() * 100.0 - c).abs() > 24.0;
        let (x, y) = points[k];
        if lit {
            pn.circle(x, y, 14.0, clear(GOLD, 0.8));
        }
        pn.circle(
            x,
            y,
            10.0,
            if k == 0 {
                RED
            } else if quarter {
                GOLD
            } else {
                BLUE
            },
        );
        pn.ring(x, y, 10.0, 1.2, INK);
        pn.write(Face::Serif, x, y, 11.0, Al::Mid, if quarter && k > 0 { INK } else { CREAM }, &(k + 1).to_string());
        let (tx, ty) = place(*c, r - 32.0);
        pn.text(tx, ty, 9.0, Al::Mid, rgb(0x7a5a3e), &format!("{c:.0}"));
    }
    pn.write(Face::Serif, cx, cy - 6.0, 30.0, Al::Mid, RED, NOTES[home.rem_euclid(12) as usize]);
    pn.text(cx, cy + 16.0, 9.5, Al::Mid, rgb(0x8a6a4c), "drag to turn");
    let t = pn.touch("scale wheel", pn.rect(cx - 34.0, cy - 30.0, 68.0, 60.0), Sense::click_and_drag());
    if t.hovered() {
        pn.ring(cx, cy, 34.0, 1.4, clear(RED, 0.7));
    }
    let moved = pn.num("wheel") + t.drag_delta().x - t.drag_delta().y;
    pn.set_num("wheel", if t.dragged() { moved % 14.0 } else { 0.0 });
    let steps = if t.dragged() {
        (moved / 14.0) as i32
    } else if t.clicked() {
        1
    } else {
        0
    };
    if steps != 0 {
        pn.set(KEY, (home + steps).rem_euclid(12) as f32 + 1.0);
    }
}

// --------------------------------------------------------------------------------- the others

fn collection(pn: &mut Panel) {
    card(pn, 300.0, 66.0, 844.0, 492.0, "");
    let now = pn.pick_of(LUTE);
    for (k, l) in LUTES.iter().enumerate() {
        let (c, r) = (k % 9, k / 9);
        let (w, h) = (91.8, 96.0);
        let (x, y) = (308.0 + c as f32 * w, 72.0 + r as f32 * h);
        let t = pn.touch(("lute", k), pn.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0), Sense::click());
        if t.clicked() {
            pn.set(LUTE, k as f32);
        }
        let on = k == now;
        if on {
            pn.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 3.0, BLUE);
        } else if t.hovered() {
            pn.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 3.0, clear(GOLD, 0.25));
        }
        small(pn, l, k, x + w / 2.0, y + 6.0, 62.0);
        let c = if on { CREAM } else { INK };
        let words: Vec<&str> = l.name.split(' ').collect();
        if l.name.len() > 15 && words.len() > 1 {
            let half = words.len().div_ceil(2);
            pn.text(x + w / 2.0, y + 74.0, 9.6, Al::Mid, c, &words[..half].join(" "));
            pn.text(x + w / 2.0, y + 85.0, 9.6, Al::Mid, c, &words[half..].join(" "));
        } else {
            pn.text(x + w / 2.0, y + 79.0, 10.5, Al::Mid, c, l.name);
        }
    }
}

/// The same instruments, thumb high.
fn small(pn: &Panel, l: &Lute, k: usize, cx: f32, y: f32, h: f32) {
    let wood = front(l, k);
    match l.shape {
        Shape::Harp => {
            pn.path(&[(cx - 15.0, y + 2.0), (cx - 14.0, y + h - 4.0), (cx + 17.0, y + 16.0)], 4.0, INK);
            pn.path(&[(cx - 15.0, y + 2.0), (cx - 14.0, y + h - 4.0), (cx + 17.0, y + 16.0)], 2.6, wood);
            pn.path(&[(cx - 15.0, y + 4.0), (cx - 4.0, y), (cx + 6.0, y + 7.0), (cx + 17.0, y + 16.0)], 4.0, INK);
            for i in 0..7 {
                let t = i as f32 / 7.0;
                pn.line((cx - 11.0 + 25.0 * t, y + 4.0 + 10.0 * t), (cx - 11.0 + 25.0 * t, y + h - 9.0 - 36.0 * t), 0.8, rgb(0x7a5a3e));
            }
        }
        Shape::Lyre => {
            for s in [-1.0, 1.0] {
                pn.path(&[(cx + s * 11.0, y + h - 22.0), (cx + s * 18.0, y + 22.0), (cx + s * 15.0, y + 4.0)], 3.6, INK);
            }
            pn.fill(cx - 18.0, y + 3.0, 36.0, 4.0, 2.0, INK);
            body(pn, Shape::Drum, cx, y + h - 28.0, 32.0, 28.0, rgb(0xf0dfbc), 1.2);
            for i in 0..5 {
                let u = i as f32 / 4.0 - 0.5;
                pn.line((cx + u * 24.0, y + 6.0), (cx + u * 10.0, y + h - 9.0), 0.8, rgb(0x7a5a3e));
            }
        }
        Shape::Long => {
            body(pn, l.shape, cx, y, 46.0, h, wood, 1.2);
            for i in 0..5 {
                let xx = cx + (i as f32 - 2.0) * 2.8;
                pn.line((xx, y + 3.0), (xx, y + h - 3.0), 0.7, CREAM);
                pn.circle(xx, y + 18.0 + i as f32 * 6.0, 1.4, INK);
            }
        }
        Shape::Trapeze => {
            body(pn, l.shape, cx, y + 13.0, 52.0, h - 24.0, wood, 1.2);
            for i in 0..7 {
                let t = (i as f32 + 1.0) / 8.0;
                let m = half(l.shape, t) * 26.0 - 2.0;
                pn.line((cx - m, y + 13.0 + (h - 24.0) * t), (cx + m, y + 13.0 + (h - 24.0) * t), 0.7, CREAM);
            }
            pn.circle(cx, y + h * 0.52, 5.0, rgb(0x5a2f1a));
        }
        _ => {
            let tall = h * match l.shape {
                Shape::Square => 0.36,
                Shape::Drum => 0.44,
                Shape::Waisted => 0.54,
                _ => 0.48,
            };
            let wide = match l.shape {
                Shape::Square => 24.0,
                Shape::Triangle => 36.0,
                Shape::Drum => 28.0,
                _ => 29.0,
            } * if l.home < 48 {
                1.25
            } else if l.home > 66 {
                0.85
            } else {
                1.0
            };
            body(pn, l.shape, cx, y + h - tall, wide, tall, wood, 1.2);
            pn.fill(cx - 2.6, y + 4.0, 5.2, h - tall + 1.0, 1.0, INK);
            pn.fill(cx - 4.2, y, 8.4, 9.0, 2.0, INK);
            if !matches!(l.shape, Shape::Drum | Shape::Square | Shape::Gourd) {
                pn.circle(cx, y + h - tall * 0.52, 3.6, rgb(0x5a2f1a));
            }
            pn.line((cx, y + 5.0), (cx, y + h - tall * 0.24), 1.0, GOLD);
            pn.fill(cx - 5.0, y + h - tall * 0.24, 10.0, 2.0, 0.0, INK);
        }
    }
}

fn hands(pn: &mut Panel) {
    card(pn, 300.0, 66.0, 416.0, 240.0, "Right hand");
    pn.pick(HAND, 316.0, 112.0, 150.0);
    pn.pick(TREMOLO, 316.0, 162.0, 150.0);
    pn.slider(TREM_RATE, 316.0, 212.0, 150.0);
    pn.slider(HUMAN, 316.0, 256.0, 150.0);
    pn.knob_grid(
        &[PLACE as usize, EDGE as usize, SCRATCH as usize, STRIKE as usize, DYNAMICS as usize, ACCENT as usize],
        482.0,
        122.0,
        222.0,
        3,
        25.0,
        98.0,
    );
    card(pn, 728.0, 66.0, 416.0, 240.0, "Left hand");
    pn.pick(LEGATO, 744.0, 112.0, 150.0);
    pn.slider(REACH, 744.0, 164.0, 150.0);
    pn.slider(GLIDE, 744.0, 212.0, 150.0);
    pn.slider(RELEASE, 744.0, 256.0, 150.0);
    pn.knob_grid(
        &[VIB_DEPTH as usize, VIB_RATE as usize, VIB_SELF as usize, ORN_OFTEN as usize, ORN_SPEED as usize],
        910.0,
        122.0,
        222.0,
        3,
        25.0,
        98.0,
    );
    card(pn, 300.0, 318.0, 844.0, 240.0, "What the instrument is made of");
    pn.knobs(
        &[RING as usize, AGE as usize, SIZE as usize, BRIGHT as usize, BUZZ as usize, PAIRS as usize, LEVEL as usize],
        366.0,
        392.0,
        30.0,
        118.0,
    );
    // Bodies of the wood, small to large, as a row of painted leaves.
    let size = pn.v(SIZE);
    for k in 0..23 {
        let x = 330.0 + k as f32 * 35.6;
        let t = k as f32 / 22.0;
        let near = 1.0 - ((t - (size - 0.6) / 1.1) * 7.0).abs().min(1.0);
        let r = 5.0 + 8.0 * near;
        let c = if k % 2 == 0 { RED } else { BLUE };
        pn.shape(
            &[(x, 512.0 - r * 1.7), (x + r, 512.0), (x, 512.0 + r * 1.7), (x - r, 512.0)],
            between(rgb(0xe3cf9f), c, 0.3 + 0.7 * near),
        );
    }
}

fn room(pn: &mut Panel) {
    let l = LUTES[pn.pick_of(LUTE).min(LUTES.len() - 1)];
    card(pn, 300.0, 66.0, 416.0, 300.0, "Drone strings");
    pn.pick(DRONE, 316.0, 112.0, 176.0);
    pn.pick(DRONE_PACE, 516.0, 112.0, 176.0);
    pn.slider(DRONE_LEVEL, 316.0, 164.0, 176.0);
    let home = pn.probe(20).max(0.0) as i32;
    if l.drones.iter().all(|d| *d == 99) {
        pn.text(508.0, 268.0, 12.0, Al::Mid, rgb(0x8a6a4c), "This instrument has no drone strings.");
    } else {
        for k in 0..4 {
            let y = 222.0 + k as f32 * 34.0;
            let d = l.drones[k];
            if d == 99 {
                continue;
            }
            let level = pn.falling(("drone", k), (pn.probe(40 + k).max(0.0) * 7.0).sqrt().min(1.0));
            pn.write(
                Face::Serif,
                330.0,
                y,
                15.0,
                Al::Mid,
                RED,
                &format!("{}{}", NOTES[(home + d).rem_euclid(12) as usize], (home + d).div_euclid(12) - 1),
            );
            let line: Vec<_> = (0..=40)
                .map(|i| {
                    let t = i as f32 / 40.0;
                    (356.0 + 336.0 * t, y + 8.0 * level * (t * std::f32::consts::PI).sin() * (pn.time as f32 * 37.0 + k as f32).sin())
                })
                .collect();
            pn.path(&line, 2.4, between(rgb(0x8a6a4c), GOLD, level));
            pn.circle(356.0, y, 4.0, INK);
            pn.circle(692.0, y, 4.0, INK);
        }
    }
    card(pn, 728.0, 66.0, 416.0, 300.0, "Strings below");
    if l.taraf == 0 {
        pn.text(936.0, 230.0, 12.0, Al::Mid, rgb(0x8a6a4c), "Sitar, surbahar and sarod have thin strings under the others,");
        pn.text(936.0, 248.0, 12.0, Al::Mid, rgb(0x8a6a4c), "which ring along with the notes of the scale.");
    } else {
        pn.knob(TARAF, 800.0, 130.0, 28.0);
        pn.knob(TARAF_RING, 916.0, 130.0, 28.0);
        pn.text(988.0, 122.0, 11.0, Al::Left, rgb(0x8a6a4c), "Nobody plucks them.");
        pn.text(988.0, 138.0, 11.0, Al::Left, rgb(0x8a6a4c), "They are tuned to the scale.");
        for k in 0..13 {
            let x = 756.0 + k as f32 * 30.0;
            let c = scales::climb((pn.probe(21).max(0.0) as usize).min(scales::SCALES.len() - 1), k);
            pn.line((x, 206.0), (x, 330.0), 1.4, rgb(0x9a7a4c));
            pn.circle(x, 206.0, 4.0, INK);
            let y = 330.0 - 110.0 * (1.0 - (-c / 1200.0).exp2());
            pn.shape(&[(x, y - 6.0), (x + 6.0, y + 5.0), (x - 6.0, y + 5.0)], if k % 7 == 0 { RED } else { BLUE });
            pn.text(x, 346.0, 9.0, Al::Mid, rgb(0x7a5a3e), &format!("{:.0}", c));
        }
    }
    card(pn, 300.0, 378.0, 844.0, 180.0, "Microphone and room");
    pn.pick(MIC, 316.0, 424.0, 176.0);
    pn.knobs(&[DISTANCE as usize, MIC_WIDTH as usize, ROOM as usize, ROOM_SIZE as usize, LEVEL as usize], 580.0, 454.0, 30.0, 122.0);
}

fn keyboard(pn: &mut Panel) {
    let (x, y, w, h) = (16.0, 576.0, 1128.0, 76.0);
    let (low, high) = (12u8, 96u8);
    pn.keys(x, y, w, h, low, high);
    // A dot on each key that belongs to the scale, red for the root and gold for quarter tones.
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
    let step = w / whites;
    let home = pn.probe(20).max(0.0) as i32;
    let which = (pn.probe(21).max(0.0) as usize).min(scales::SCALES.len() - 1);
    let white_only = pn.pick_of(LAYOUT) == 1;
    for k in low..=high {
        let left = x + (low..k).filter(|j| !black(*j)).count() as f32 * step;
        let (cx, cy) = if black(k) { (left, y + h * 0.42) } else { (left + step / 2.0, y + h - 24.0) };
        if (FIRST_SWITCH..FIRST_SWITCH + 10).contains(&k) && pn.pick_of(SWITCHES) < 2 {
            pn.circle(cx, cy, 3.4, GREEN);
            continue;
        }
        let (far, on) = if white_only {
            (0.0, !black(k))
        } else {
            let class = (k as i32 - home).rem_euclid(12) as usize;
            let (c, on) = scales::step_near(which, class);
            (c - class as f32 * 100.0, on)
        };
        let root = if white_only { k % 12 == 0 } else { (k as i32 - home).rem_euclid(12) == 0 };
        if on && (which > 0 || root) {
            pn.circle(
                cx,
                cy,
                3.4,
                if root {
                    RED
                } else if far.abs() > 24.0 {
                    GOLD
                } else {
                    BLUE
                },
            );
        }
    }
}

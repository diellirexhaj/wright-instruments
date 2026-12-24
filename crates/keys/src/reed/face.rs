//! The face of Squeezewright: red lacquer, mother of pearl, and in the middle the instrument
//! itself, whose bellows open and close with the wind it needs.

use super::P::*;
use super::hands::{CHORDS, Hit, RHYTHMS};
use super::reeds::{BUILDS, Shape};
use super::{CLOSED, DRAWN, FOUND, LONG, MODELS, PAST, PAST_AT, PLACE, RANKS, REGISTERS, SHAKES, SOUNDING, STROKES, WAY, WIND};
use wright_core::face::*;

const PEARL: Color32 = rgb(0xf4ead8);
const LACQUER: Color32 = rgb(0xa5121f);
const GOLD: Color32 = rgb(0xf2c14e);
const TEAL: Color32 = rgb(0x49b6a6);
const DARK: Color32 = rgb(0x22060b);
const TAU: f32 = std::f32::consts::TAU;
const NOTES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

pub fn draw(pn: &mut Panel) {
    let shape = BUILDS[pn.pick_of(MODEL).min(15)].shape;
    pn.grad(16.0, 10.0, 1168.0, 206.0, 14.0, rgb(0x2a0810), rgb(0x12030a));
    match shape {
        Shape::Box | Shape::Hand => squeezebox(pn, 30.0, 18.0, 860.0, 190.0, shape == Shape::Hand),
        Shape::Mouth => mouth(pn, 30.0, 18.0, 860.0, 190.0),
        Shape::Table => table(pn, 30.0, 18.0, 860.0, 190.0),
    }
    title(pn, 906.0, 18.0, 266.0, 190.0);
    registers(pn, 16.0, 224.0);
    zones(pn, 24.0, 298.0, 1152.0);
    pn.keys(24.0, 310.0, 1152.0, 56.0, 24, 96);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Reeds and body", "Bellows and breath", "Left hand"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 154.0, 376.0, 150.0, 26.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    let hint = [
        "The tongues beat against each other when they are not quite equal",
        "Pressure makes steel louder, brighter and a little flat",
        "Hold a chord below the split and the left hand accompanies",
    ][tab.min(2)];
    pn.text(1184.0, 390.0, 12.0, Al::Right, pn.th.dim, hint);
    match tab {
        0 => steel(pn, 412.0),
        1 => wind(pn, 412.0),
        _ => left(pn, 412.0),
    }
}

/// Pearl: patches of light that slide into each other, always at the same places.
fn pearl(pn: &Panel, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    pn.grad(x, y, w, h, 8.0, shade(c, 0.22), shade(c, -0.22));
    let mut s = 7u32;
    let mut next = || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (s >> 8) as f32 / 16_777_216.0
    };
    for _ in 0..(w * h / 260.0) as usize {
        let (px, py, r) = (x + 5.0 + next() * (w - 10.0), y + 5.0 + next() * (h - 10.0), 3.0 + 9.0 * next());
        let (a, t) = (next() * TAU, next());
        let far =
            |q: f32, d: f32| ((px + q * (a + d).cos()).clamp(x + 2.0, x + w - 2.0), (py + q * (a + d).sin()).clamp(y + 2.0, y + h - 2.0));
        pn.shape(
            &[far(r, 0.0), far(r * 0.6, 1.4), far(r, 2.9), far(r * 0.5, 4.4)],
            clear(shade(c, if t > 0.5 { 0.45 } else { -0.35 }), 0.16),
        );
    }
}

/// How strongly the notes from one key to another sound.
fn heard(pn: &Panel, from: usize, to: usize) -> f32 {
    (from..to.min(128)).map(|k| pn.probe(SOUNDING + k)).fold(0.0, f32::max)
}

/// The folds between two sides, wide at the bottom when they are open.
fn folds(pn: &Panel, x0: f32, x1: f32, y: f32, h: f32, bow: f32, wind: f32) {
    let n = 18;
    let c = between(rgb(0x2b1214), rgb(0x5a1b20), 0.4 + 0.6 * wind);
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let at = |t: f32| (x0 + (x1 - x0) * t, bow * (4.0 * t * (1.0 - t)));
        let ((ax, ay), (bx, by)) = (at(a), at(b));
        let mid = (ax + bx) / 2.0;
        let (tip, my) = (4.0, (ay + by) / 2.0);
        pn.shape(&[(ax, y + ay + tip), (mid, y + my), (mid, y + h + my), (ax, y + h + ay - tip)], shade(c, 0.16));
        pn.shape(&[(mid, y + my), (bx, y + by + tip), (bx, y + h + by - tip), (mid, y + h + my)], shade(c, -0.40));
        // Metal corners at the outer edges of the folds.
        pn.line((mid, y + my), (mid, y + my + 9.0), 2.2, GOLD);
        pn.line((mid, y + h + my - 9.0), (mid, y + h + my), 2.2, GOLD);
    }
}

fn squeezebox(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, small: bool) {
    let place = pn.probe(PLACE).clamp(0.0, 1.0);
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let open = 0.30 + 0.70 * place;
    let (sw, lw) = if small { (150.0, 150.0) } else { (230.0, 176.0) };
    let middle = (w - sw - lw) * open;
    let left = x + (w - sw - lw - middle) / 2.0;
    let (rx0, rx1) = (left + lw, left + lw + middle);
    let bow = 3.0 + 9.0 * place;
    folds(pn, rx0 - 2.0, rx1 + 2.0, y + 14.0, h - 34.0, bow, wind);
    let color = [LACQUER, rgb(0x20242c), rgb(0x1f5f8c), rgb(0x2f7a4a)][pn.pick_of(MODEL).min(3)];
    let color = if pn.pick_of(MODEL) == 15 {
        rgb(0xe08a1c)
    } else if small {
        rgb(0x4a2a16)
    } else {
        color
    };
    // The bass side with its buttons.
    pearl(pn, left, y + 4.0, lw, h - 12.0, color);
    pn.frame(left + 4.0, y + 8.0, lw - 8.0, h - 20.0, 7.0, 1.3, GOLD);
    let found = pn.probe(FOUND);
    if small {
        end_plate(pn, left + lw / 2.0, y + h / 2.0 - 2.0, 62.0, 36, 60);
        end_plate(pn, rx1 + sw / 2.0 + 0.0, y + h / 2.0 - 2.0, 0.0, 0, 0);
    } else {
        for col in 0..12 {
            for row in 0..5 {
                let (bx, by) = (left + 22.0 + col as f32 * 11.6 + row as f32 * 2.0, y + 40.0 + row as f32 * 21.0);
                // The columns go in fifths, as on the real thing.
                let class = (col * 7 + 3) % 12;
                let lit = if row < 2 {
                    (28..40).filter(|k| k % 12 == class).map(|k| pn.probe(SOUNDING + k)).fold(0.0, f32::max)
                } else if found >= 0.0 && found as usize % 12 == class && (found as usize / 12).min(2) == row - 2 {
                    heard(pn, 55, 67)
                } else {
                    0.0
                };
                pn.circle(bx, by + 1.5, 4.6, Color32::from_black_alpha(120));
                pn.circle(bx, by, 4.2, between(PEARL, TEAL, lit.min(1.0)));
                if lit > 0.05 {
                    pn.glow(bx, by, 12.0, clear(TEAL, 0.7 * lit.min(1.0)));
                }
            }
        }
        pn.write(Face::Poster, left + lw / 2.0, y + h - 24.0, 11.0, Al::Mid, GOLD, "BASS");
    }
    // The other side.
    let rx = rx1;
    pearl(pn, rx, y + 4.0, sw, h - 12.0, color);
    pn.frame(rx + 4.0, y + 8.0, sw - 8.0, h - 20.0, 7.0, 1.3, GOLD);
    if small {
        end_plate(pn, rx + sw / 2.0, y + h / 2.0 - 2.0, 62.0, 60, 100);
        return;
    }
    // Grille with sound behind it.
    let loud = heard(pn, 40, 110).min(1.0);
    pn.fill(rx + 14.0, y + 18.0, 104.0, h - 42.0, 7.0, rgb(0x0e0306));
    pn.glow(rx + 66.0, y + h / 2.0, 80.0, clear(rgb(0xff9a3c), 0.40 * loud));
    for k in 0..6 {
        let gy = y + 32.0 + k as f32 * 22.0;
        let wave: Vec<(f32, f32)> =
            (0..=20).map(|i| (rx + 16.0 + i as f32 * 5.0, gy + 7.0 * (i as f32 * 0.63 + k as f32 * 1.1).sin())).collect();
        pn.path(&wave, 3.4, shade(GOLD, -0.25));
        pn.path(&wave, 1.4, shade(GOLD, 0.25));
    }
    // The keyboard, seen as the player holds it.
    let build = &BUILDS[pn.pick_of(MODEL).min(15)];
    let (low, high) = build.keys;
    let kx = rx + 128.0;
    let buttons = matches!(pn.pick_of(MODEL), 2 | 3);
    let long = h - 34.0;
    if buttons {
        for k in low..=high {
            let i = (k - low) as usize;
            let (bx, by) = (kx + 16.0 + (i % 3) as f32 * 27.0, y + 20.0 + (i as f32 / (high - low) as f32) * (long - 10.0));
            let on = pn.probe(SOUNDING + k as usize).min(1.0);
            pn.circle(bx, by + 1.0, 6.2, Color32::from_black_alpha(130));
            pn.circle(bx, by, 5.8, between(if matches!(k % 12, 1 | 3 | 6 | 8 | 10) { rgb(0x2a2024) } else { PEARL }, TEAL, on));
        }
    } else {
        let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
        let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
        let step = long / whites;
        let mut at = 0.0;
        for k in (low..=high).filter(|k| !black(*k)) {
            let on = pn.probe(SOUNDING + k as usize).min(1.0);
            pn.fill(kx, y + 13.0 + at * step, 88.0, step - 0.8, 1.0, between(PEARL, TEAL, on));
            at += 1.0;
        }
        at = 0.0;
        for k in low..=high {
            if black(k) {
                let on = pn.probe(SOUNDING + k as usize).min(1.0);
                pn.fill(kx, y + 13.0 + at * step - step * 0.32, 54.0, step * 0.62, 1.0, between(rgb(0x160a0c), TEAL, on));
            } else {
                at += 1.0;
            }
        }
    }
    arrow(pn, (rx0 + rx1) / 2.0, y + h - 8.0);
}

/// Which way the bellows go.
fn arrow(pn: &Panel, x: f32, y: f32) {
    if pn.probe(WIND) < 0.02 {
        return;
    }
    let way = if pn.probe(WAY) >= 0.0 { 1.0 } else { -1.0 };
    for side in [-1.0, 1.0] {
        let d = side * way;
        let ax = x + side * 22.0;
        pn.shape(&[(ax, y - 4.0), (ax + d * 9.0, y), (ax, y + 4.0)], GOLD);
    }
}

/// Six corners with fretwork and buttons, the end of a small instrument.
fn end_plate(pn: &Panel, x: f32, y: f32, r: f32, from: usize, to: usize) {
    if r <= 0.0 {
        return;
    }
    let corner = |q: f32| {
        (0..8)
            .map(|k| {
                let a = (k as f32 + 0.5) / 8.0 * TAU;
                (x + q * a.cos(), y + q * a.sin())
            })
            .collect::<Vec<_>>()
    };
    pn.shape(&corner(r + 6.0), shade(GOLD, -0.3));
    pn.shape(&corner(r + 3.0), rgb(0xcfd3d6));
    pn.shape(&corner(r - 2.0), rgb(0x9a9fa5));
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let (px, py) = (x + (r - 12.0) * a.cos(), y + (r - 12.0) * a.sin());
        pn.circle(px, py, 4.2, rgb(0x1a0a0c));
        pn.circle(px + 3.0 * (a + 1.3).cos(), py + 3.0 * (a + 1.3).sin(), 2.0, rgb(0x9a9fa5));
    }
    let n = 24usize;
    for k in 0..n {
        let (col, row) = (k % 6, k / 6);
        let (bx, by) = (x - 32.0 + col as f32 * 12.6 + (row % 2) as f32 * 4.0 - 2.0, y - 20.0 + row as f32 * 13.0);
        let on = heard(pn, from + k * (to - from) / n, from + (k + 1) * (to - from) / n).min(1.0);
        pn.circle(bx, by, 4.6, rgb(0x33363a));
        pn.circle(bx, by - 0.6, 3.8, between(PEARL, TEAL, on));
    }
}

/// A mouth organ, or whatever else is blown, between two hands that open and close.
fn mouth(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let build = &BUILDS[pn.pick_of(MODEL).min(15)];
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let closed = pn.probe(CLOSED).clamp(0.0, 1.0);
    let (low, high) = (build.keys.0 as usize, build.keys.1 as usize);
    let (bx, by, bw, bh) = (x + 150.0, y + 46.0, w - 300.0, 92.0);
    pn.glow(bx + bw / 2.0, by + bh / 2.0, 330.0, clear(rgb(0xffa24a), 0.10 + 0.22 * wind));
    if pn.pick_of(MODEL) == 14 {
        // Bamboo pipes in a round bowl.
        for k in 0..17 {
            let px = bx + 90.0 + k as f32 * (bw - 180.0) / 16.0;
            let tall = 100.0 + 46.0 * (1.0 - ((k as f32 - 8.0) / 8.0).abs());
            let on = heard(pn, low + k * (high - low) / 17, low + (k + 1) * (high - low) / 17).min(1.0);
            pn.grad(px - 8.0, y + 150.0 - tall, 16.0, tall, 3.0, between(rgb(0xc9a25a), rgb(0xffe9a8), on), rgb(0x7a5a26));
            pn.fill(px - 8.0, y + 150.0 - tall * 0.62, 16.0, 3.0, 0.0, rgb(0x4a3414));
            pn.fill(px - 2.0, y + 138.0 - tall * 0.40, 4.0, 13.0, 2.0, if on > 0.05 { TEAL } else { rgb(0x1a0f06) });
        }
        pn.grad(bx + 66.0, y + 130.0, bw - 132.0, 46.0, 20.0, rgb(0x6a2a1a), rgb(0x2a0c08));
        pn.frame(bx + 66.0, y + 130.0, bw - 132.0, 46.0, 20.0, 1.5, GOLD);
        return;
    }
    // The covers, with light running over the metal.
    pn.grad(bx, by, bw, bh, 12.0, rgb(0xf2f4f6), rgb(0x8d949c));
    pn.fill(bx + 6.0, by + 5.0, bw - 12.0, 9.0, 5.0, clear(rgb(0xffffff), 0.6));
    pn.frame(bx, by, bw, bh, 12.0, 1.5, rgb(0x5a6068));
    pn.fill(bx - 6.0, by + 34.0, bw + 12.0, 30.0, 3.0, DARK);
    let holes = match pn.pick_of(MODEL) {
        7 => 10,
        8 => 12,
        9 => 20,
        10 => 14,
        _ => 18,
    };
    let step = (bw - 24.0) / holes as f32;
    for k in 0..holes {
        let hx = bx + 12.0 + k as f32 * step;
        let on = heard(pn, low + k * (high + 1 - low) / holes, low + (k + 1) * (high + 1 - low) / holes).min(1.0);
        pn.fill(hx + 2.0, by + 37.0, step - 4.0, 24.0, 2.0, rgb(0x050102));
        if on > 0.02 {
            pn.fill(hx + 2.0, by + 37.0, step - 4.0, 24.0, 2.0, clear(TEAL, 0.25 + 0.7 * on));
            pn.glow(hx + step / 2.0, by + 49.0, 24.0, clear(TEAL, 0.5 * on));
        }
        if holes <= 14 {
            pn.text(hx + step / 2.0, by + 24.0, 11.0, Al::Mid, rgb(0x3a4048), &(k + 1).to_string());
        }
    }
    pn.write(Face::Serif, bx + bw / 2.0, by + 78.0, 13.0, Al::Mid, rgb(0x33383e), build.name);
    // Two hands, drawn as rounded palms with four fingers.
    for side in [-1.0f32, 1.0] {
        let cx = bx + bw / 2.0 + side * (bw / 2.0 + 60.0 - 42.0 * closed);
        let skin = rgb(0xc98d62);
        for f in 0..4 {
            let fy = y + 40.0 + f as f32 * 27.0;
            let reach = 74.0 - 9.0 * (f as f32 - 1.3).abs();
            let (x0, x1) = (cx, cx - side * reach);
            pn.fill(x0.min(x1), fy, reach, 22.0, 11.0, shade(skin, 0.02 - 0.05 * f as f32));
            pn.fill(x1 + if side > 0.0 { 3.0 } else { -15.0 }, fy + 5.0, 12.0, 12.0, 6.0, shade(skin, 0.28));
        }
        let px = if side > 0.0 { cx - 12.0 } else { cx - 68.0 };
        pn.fill(px, y + 34.0, 80.0, 122.0, 34.0, shade(skin, -0.10));
    }
    let _ = h;
}

/// A harmonium on the floor, its bellows behind the keys.
fn table(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let place = pn.probe(PLACE).clamp(0.0, 1.0);
    let (bx, bw) = (x + 90.0, w - 180.0);
    let wood = if pn.pick_of(MODEL) == 13 { rgb(0x4a2412) } else { rgb(0x8a4a20) };
    // The flap opens at the back.
    let rise = 10.0 + 40.0 * place;
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let fy = y + 58.0 - rise * t;
        pn.shape(
            &[
                (bx + 30.0 - 8.0 * t, fy),
                (bx + bw - 30.0 + 8.0 * t, fy),
                (bx + bw - 30.0, fy + rise / 6.0 + 1.0),
                (bx + 30.0, fy + rise / 6.0 + 1.0),
            ],
            if k % 2 == 0 { rgb(0x3a1416) } else { rgb(0x611f22) },
        );
    }
    pn.surface(bx + 18.0, y + 52.0 - rise, bw - 36.0, 9.0, Surface::Wood, shade(wood, 0.1));
    pn.surface(bx, y + 56.0, bw, h - 66.0, Surface::Wood, wood);
    pn.frame(bx, y + 56.0, bw, h - 66.0, 4.0, 1.5, shade(wood, 0.3));
    for k in 0..7 {
        let gx = bx + 60.0 + k as f32 * (bw - 120.0) / 6.0;
        pn.circle(gx, y + 80.0, 11.0, rgb(0x140604));
        pn.glow(gx, y + 80.0, 26.0, clear(rgb(0xff9a3c), 0.5 * wind));
        for a in 0..6 {
            let a = a as f32 / 6.0 * TAU;
            pn.line((gx, y + 80.0), (gx + 11.0 * a.cos(), y + 80.0 + 11.0 * a.sin()), 2.0, shade(wood, 0.2));
        }
    }
    let (low, high) = BUILDS[pn.pick_of(MODEL).min(15)].keys;
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
    let step = (bw - 40.0) / whites;
    let ky = y + 104.0;
    let mut at = 0.0;
    for k in (low..=high).filter(|k| !black(*k)) {
        pn.fill(bx + 20.0 + at * step, ky, step - 1.0, 66.0, 1.0, between(PEARL, TEAL, pn.probe(SOUNDING + k as usize).min(1.0)));
        at += 1.0;
    }
    at = 0.0;
    for k in low..=high {
        if black(k) {
            pn.fill(
                bx + 20.0 + at * step - step * 0.32,
                ky,
                step * 0.62,
                40.0,
                1.0,
                between(rgb(0x160a0c), TEAL, pn.probe(SOUNDING + k as usize).min(1.0)),
            );
        } else {
            at += 1.0;
        }
    }
}

fn title(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pearl(pn, x, y, w, h, LACQUER);
    pn.frame(x + 5.0, y + 5.0, w - 10.0, h - 10.0, 7.0, 1.5, GOLD);
    pn.write(Face::Poster, x + w / 2.0, y + 38.0, 26.0, Al::Mid, PEARL, "SQUEEZEWRIGHT");
    for s in [-1.0, 1.0] {
        pn.line((x + w / 2.0 + s * 12.0, y + 62.0), (x + w / 2.0 + s * 100.0, y + 62.0), 1.5, GOLD);
    }
    pn.circle(x + w / 2.0, y + 62.0, 3.5, GOLD);
    pn.pick_bare(MODEL, x + 24.0, y + 80.0, w - 48.0);
    // Wind gauge.
    let p = pn.probe(WIND).clamp(0.0, 1.2) / 1.2;
    let (cx, cy, r) = (x + w / 2.0, y + 176.0, 52.0);
    let arc = |from: f32, to: f32| {
        (0..=20)
            .map(|k| {
                let a = std::f32::consts::PI * (1.0 + from + (to - from) * k as f32 / 20.0);
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect::<Vec<_>>()
    };
    pn.path(&arc(0.0, 1.0), 6.0, clear(DARK, 0.8));
    pn.path(&arc(0.0, p.max(0.002)), 6.0, GOLD);
    let a = std::f32::consts::PI * (1.0 + p);
    pn.line((cx, cy - 2.0), (cx + (r - 10.0) * a.cos(), cy + (r - 10.0) * a.sin()), 2.0, PEARL);
    pn.circle(cx, cy - 2.0, 4.0, PEARL);
    pn.text(x + 34.0, y + 170.0, 11.0, Al::Left, PEARL, "Wind");
    let _ = MODELS;
}

/// The register buttons with their dots: three fields for 4, 8 and 16 foot.
fn registers(pn: &mut Panel, x: f32, y: f32) {
    let now = pn.pick_of(REGISTER);
    let bw = 1168.0 / 13.0;
    for k in 0..13 {
        let bx = x + k as f32 * bw;
        let r = pn.touch(("register", k), pn.rect(bx, y, bw - 4.0, 66.0), Sense::click());
        if r.clicked() {
            pn.set(REGISTER, k as f32);
        }
        let on = now == k;
        pn.grad(
            bx,
            y,
            bw - 4.0,
            66.0,
            8.0,
            if on {
                rgb(0xfff8ea)
            } else if r.hovered() {
                rgb(0xd9c8b0)
            } else {
                rgb(0xbfae97)
            },
            if on { rgb(0xe6cfa4) } else { rgb(0x96846e) },
        );
        if on {
            pn.frame(bx, y, bw - 4.0, 66.0, 8.0, 2.0, GOLD);
        }
        let mask = if k == 0 { (0..RANKS).fold(0u8, |m, i| m | (pn.on(R1 as usize + i) as u8) << i) } else { DRAWN[k] };
        let (cx, cy, q) = (bx + bw / 2.0 - 2.0, y + 26.0, 20.0);
        pn.circle(cx, cy, q + 1.5, DARK);
        pn.circle(cx, cy, q, PEARL);
        for d in [-1.0f32, 1.0] {
            let half = (q * q - (d * 6.7) * (d * 6.7)).sqrt();
            pn.line((cx - half, cy + d * 6.7), (cx + half, cy + d * 6.7), 1.0, DARK);
        }
        let dot = |dx: f32, dy: f32| pn.circle(cx + dx, cy + dy, 3.0, DARK);
        for (i, (dx, dy)) in [(0.0, 13.0), (0.0, 0.0), (8.0, 0.0), (-8.0, 0.0), (0.0, -13.0)].into_iter().enumerate() {
            if mask >> i & 1 == 1 {
                dot(dx, dy);
            }
        }
        pn.text(cx, y + 56.0, 10.5, Al::Mid, DARK, REGISTERS[k]);
    }
}

fn zones(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let black = |k: i32| matches!(k.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
    let whites = (24..=96).filter(|k| !black(*k)).count() as f32;
    let place = |k: i32| x + w * (24..k.clamp(24, 97)).filter(|j| !black(*j)).count() as f32 / whites;
    let split = pn.v(SPLIT) as i32;
    let parts = match pn.pick_of(LEFT) {
        0 => vec![(24, 97, "Right hand", GOLD)],
        1 => vec![(24, split, "Free bass", TEAL), (split, 97, "Right hand", GOLD)],
        2 => vec![
            (24, 36, "Thirds", rgb(0x2f8a7c)),
            (36, split.min(48), "Bass notes", TEAL),
            (48, split, "Chords", rgb(0x86d6ca)),
            (split, 97, "Right hand", GOLD),
        ],
        _ => vec![(24, split, "Chords for the left hand", TEAL), (split, 97, "Right hand", GOLD)],
    };
    for (a, b, name, c) in parts {
        let (l, r) = (place(a), place(b));
        if r - l > 4.0 {
            pn.fill(l + 1.0, y - 3.0, r - l - 2.0, 13.0, 3.0, shade(c, -0.1));
            if r - l > 54.0 {
                pn.text((l + r) / 2.0, y + 3.2, 10.0, Al::Mid, DARK, name);
            }
        }
    }
}

fn steel(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 572.0, 278.0, "Tongues");
    // The five ranks as plates with their tongues; a click opens them by hand.
    let mask = if pn.pick_of(REGISTER) == 0 {
        (0..RANKS).fold(0u8, |m, i| m | (pn.on(R1 as usize + i) as u8) << i)
    } else {
        DRAWN[pn.pick_of(REGISTER).min(12)]
    };
    let tremolo = pn.v(MUSETTE);
    for k in 0..RANKS {
        let (bx, by) = (30.0 + k as f32 * 110.0, y + 34.0);
        let on = mask >> k & 1 == 1;
        let r = pn.touch(("rank", k), pn.rect(bx, by, 102.0, 60.0), Sense::click());
        if r.clicked() {
            // The hand takes over what the register had drawn.
            for i in 0..RANKS {
                let is = mask >> i & 1 == 1;
                pn.set(R1 as usize + i, (is != (i == k)) as u8 as f32);
            }
            pn.set(REGISTER, 0.0);
        }
        pn.grad(bx, by, 102.0, 60.0, 5.0, if on { rgb(0xdfe3e6) } else { rgb(0x6d6468) }, if on { rgb(0x9da3a8) } else { rgb(0x4a4246) });
        let long = [82.0, 60.0, 60.0, 60.0, 40.0][k];
        let wind = if on { pn.probe(WIND).min(1.0) } else { 0.0 };
        for i in 0..2 {
            let ty = by + 13.0 + i as f32 * 20.0;
            pn.fill(bx + 10.0, ty, long, 11.0, 1.0, rgb(0x171012));
            // The tongue swings when there is wind.
            let shake =
                if wind > 0.02 { 2.4 * wind * (pn.time as f32 % 100.0 * (34.0 + 9.0 * k as f32) + i as f32 * 2.0).sin() } else { 0.0 };
            pn.shape(
                &[
                    (bx + 10.0, ty + 1.5),
                    (bx + 10.0 + long * 0.97, ty + 3.0 + shake),
                    (bx + 10.0 + long * 0.97, ty + 8.0 + shake),
                    (bx + 10.0, ty + 9.5),
                ],
                if on { rgb(0xb9d2dc) } else { rgb(0x857d80) },
            );
            pn.circle(bx + 9.0, ty + 5.5, 4.0, rgb(0xb08a3a));
        }
        let cents = match k {
            0 => -pn.v(OCTAVE),
            2 => tremolo,
            3 => -0.9 * tremolo,
            4 => pn.v(OCTAVE),
            _ => 0.0,
        };
        pn.text(
            bx + 51.0,
            by + 52.0,
            10.5,
            Al::Mid,
            if on { DARK } else { PEARL },
            &format!("{}  {cents:+.0} c", ["16'", "8'", "8'", "8'", "4'"][k]),
        );
        pn.knob(V1 as usize + k, bx + 51.0, y + 124.0, 17.0);
    }
    pn.line((30.0, y + 168.0), (574.0, y + 168.0), 1.0, clear(th.ink, 0.15));
    pn.knob_grid(
        &[MUSETTE as usize, EVEN as usize, OCTAVE as usize, AGE as usize, SPEAK as usize, EDGE as usize, DROP as usize],
        22.0,
        y + 212.0,
        560.0,
        7,
        20.0,
        70.0,
    );

    pn.group(596.0, y, 588.0, 134.0, "Body and hands");
    pn.knob_grid(
        &[BODY as usize, CHAMBER as usize, GRILLE as usize, HANDS as usize, FLUTTER as usize, FLUTTER_SPEED as usize, WIDTH as usize],
        602.0,
        y + 64.0,
        576.0,
        7,
        20.0,
        70.0,
    );
    pn.group(596.0, y + 142.0, 210.0, 136.0, "Noises");
    pn.knob_grid(&[AIR as usize, CLACK as usize, CREAK as usize], 602.0, y + 206.0, 198.0, 3, 19.0, 70.0);
    pn.group(814.0, y + 142.0, 370.0, 136.0, "Microphone and amp");
    pn.pick_bare(CABINET, 1000.0, y + 150.0, 172.0);
    pn.knob_grid(&[AMP as usize, DRIVE as usize, BASS as usize, TREBLE as usize, LEVEL as usize], 820.0, y + 212.0, 358.0, 5, 19.0, 70.0);
}

fn wind(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 640.0, 278.0, "Bellows");
    pn.choice(SOURCE, 30.0, y + 34.0, 612.0, 27.0);
    pn.knob_grid(
        &[PRESS as usize, TOUCH as usize, PHRASE as usize, PHRASE_TIME as usize, LENGTH as usize, TURN as usize],
        24.0,
        y + 104.0,
        624.0,
        6,
        22.0,
        70.0,
    );
    // What the wind did in the last seconds.
    pn.glass(30.0, y + 160.0, 612.0, 104.0);
    let at = pn.probe(PAST_AT) as usize;
    let line: Vec<(f32, f32)> = (0..LONG)
        .map(|k| {
            (34.0 + k as f32 * 604.0 / (LONG - 1) as f32, y + 258.0 - 88.0 * (pn.probe(PAST + (at + 1 + k) % LONG) / 1.2).clamp(0.0, 1.0))
        })
        .collect();
    pn.path(&line, 2.2, GOLD);
    pn.text(40.0, y + 172.0, 11.0, Al::Left, th.dim, "The wind of the last five seconds");

    pn.group(664.0, y, 520.0, 136.0, "Bellows shake");
    pn.choice(SHAKE, 676.0, y + 34.0, 496.0, 25.0);
    let shake = pn.pick_of(SHAKE).min(5);
    let strokes = STROKES[shake];
    for k in 0..12 {
        let high = if shake == 0 { 0.0 } else { strokes[k % strokes.len()] };
        let bx = 680.0 + k as f32 * 19.0;
        pn.fill(bx, y + 72.0, 15.0, 50.0, 2.0, clear(DARK, 0.6));
        pn.fill(bx, y + 122.0 - 50.0 * high, 15.0, 50.0 * high, 2.0, if k % 2 == 0 { GOLD } else { TEAL });
    }
    pn.pick(SHAKE_STEP, 924.0, y + 88.0, 134.0);
    pn.knob(SHAKE_DEEP, 1122.0, y + 94.0, 18.0);
    let _ = SHAKES;
    pn.group(664.0, y + 144.0, 520.0, 134.0, "Mouth");
    pn.knob_grid(
        &[VIB_DEEP as usize, VIB_SPEED as usize, VIB_WAIT as usize, SCOOP as usize, SCOOP_TIME as usize, BESIDE as usize],
        670.0,
        y + 198.0,
        508.0,
        6,
        19.0,
        70.0,
    );
    pn.switch(LEGATO, 780.0, y + 258.0);
}

fn left(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 700.0, 278.0, "Left hand");
    pn.choice(LEFT, 30.0, y + 34.0, 420.0, 26.0);
    let found = pn.probe(FOUND);
    let name =
        if found >= 0.0 { format!("{} {}", NOTES[found as usize % 12], CHORDS[(found as usize / 12).min(9)].0) } else { "no chord".into() };
    pn.glass(462.0, y + 32.0, 240.0, 30.0);
    pn.write(Face::Round, 582.0, y + 47.0, 16.0, Al::Mid, if found >= 0.0 { GOLD } else { th.dim }, &name);
    pn.text(32.0, y + 84.0, 11.5, Al::Left, th.dim, "Rhythm");
    let now = pn.pick_of(RHYTHM);
    for k in 0..RHYTHMS.len() {
        if pn.button(RHYTHMS[k].name, 30.0 + (k % 7) as f32 * 96.6, y + 96.0 + (k / 7) as f32 * 28.0, 93.0, 25.0, now == k) {
            pn.set(RHYTHM, k as f32);
        }
    }
    // The pattern as a small score: basses below, chords above.
    let r = &RHYTHMS[now.min(RHYTHMS.len() - 1)];
    pn.glass(30.0, y + 160.0, 672.0, 104.0);
    let x = |beat: f32| 78.0 + beat / r.beats * 612.0;
    for (k, name) in ["Chord", "Fifth", "Third", "Root"].iter().enumerate() {
        pn.text(38.0, y + 176.0 + k as f32 * 24.0, 10.5, Al::Left, th.dim, name);
        pn.line((78.0, y + 188.0 + k as f32 * 24.0), (692.0, y + 188.0 + k as f32 * 24.0), 1.0, clear(th.ink, 0.07));
    }
    for k in 0..=(r.beats as usize) {
        pn.line((x(k as f32), y + 166.0), (x(k as f32), y + 258.0), 1.0, clear(th.ink, if k == 0 { 0.3 } else { 0.12 }));
    }
    for (when, what, long, vel) in r.hits {
        let row = match what {
            Hit::Chord => 0.0,
            Hit::Fifth => 1.0,
            Hit::Third => 2.0,
            Hit::Root => 3.0,
        };
        let w = (long / r.beats * 612.0).max(6.0) - 2.0;
        pn.fill(x(*when) + 1.0, y + 168.0 + row * 24.0, w, 16.0, 4.0, clear(if row == 0.0 { TEAL } else { GOLD }, 0.35 + 0.65 * vel));
    }
    if r.hits.is_empty() {
        pn.text(384.0, y + 212.0, 13.0, Al::Mid, th.dim, "The chord sounds as long as it is held");
    }

    pn.group(724.0, y, 460.0, 136.0, "Bass and chords");
    pn.choice(L_REG, 736.0, y + 34.0, 436.0, 25.0);
    pn.knob_grid(&[SPLIT as usize, SWING as usize, L_LEVEL as usize, C_LEVEL as usize], 730.0, y + 92.0, 448.0, 4, 18.0, 70.0);
    pn.group(724.0, y + 144.0, 460.0, 134.0, "Drones");
    pn.choice(DRONE, 736.0, y + 178.0, 436.0, 25.0);
    pn.knob_grid(&[DRONE_KEY as usize, D_LEVEL as usize], 730.0, y + 236.0, 224.0, 2, 18.0, 70.0);
    pn.text(964.0, y + 232.0, 11.5, Al::Left, th.dim, "They sound while any key is held,");
    pn.text(964.0, y + 248.0, 11.5, Al::Left, th.dim, "as long as the bellows move.");
}

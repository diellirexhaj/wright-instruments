//! The face of Echowright: a green machine with a window on what carries the echo, and below it
//! the band with its heads, which can be moved.

use super::P::*;
use super::styles::{STYLES, Works};
use super::{FIELDS, TABLE, TAPS, first_taps, swung};
use crate::kit::{Code, seconds};
use wright_core::common::BEATS;
use wright_core::face::draw::{around, disc, glow, polygon, surface};
use wright_core::face::*;
use wright_dsp::{Rng, db, to_db};

const CREAM: Color32 = rgb(0xefe3c4);
const DARK: Color32 = rgb(0x231f18);
const AMBER: Color32 = rgb(0xf0a63c);
const RED: Color32 = rgb(0xd2553a);
const MINT: Color32 = rgb(0x8fd0ae);

pub fn draw(pn: &mut Panel) {
    // A calm coat of paint: fine grain, half covered again so that it hardly shows.
    let (r, back) = (pn.rect(0.0, 0.0, pn.size.x, pn.size.y), pn.th.back);
    surface(&pn.p, r, Surface::Paper, back, 0.5);
    pn.fill(0.0, 0.0, pn.size.x, pn.size.y, 0.0, clear(back, 0.5));
    window(pn, 16.0, 12.0, 706.0, 256.0);
    machines(pn, 734.0, 12.0, 350.0, 256.0);
    time(pn, 16.0, 278.0, 392.0, 156.0);
    groove(pn, 416.0, 278.0, 196.0, 156.0);
    looping(pn, 620.0, 278.0, 304.0, 156.0);
    out(pn, 932.0, 278.0, 152.0, 156.0);
    machine(pn, 16.0, 442.0, 330.0, 146.0);
    tone(pn, 354.0, 442.0, 214.0, 146.0);
    motion(pn, 576.0, 442.0, 232.0, 146.0);
    duck(pn, 816.0, 442.0, 268.0, 146.0);
}

/// A cream plate, screwed onto the green housing.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 3.0, w, h, 6.0, Color32::from_black_alpha(70));
    pn.grad(x, y, w, h, 6.0, shade(pn.th.panel, 0.10), shade(pn.th.panel, -0.10));
    pn.frame(x, y, w, h, 6.0, 1.0, clear(CREAM, 0.30));
    pn.write(Face::Round, x + 12.0, y + 13.0, 12.5, Al::Left, CREAM, name);
}

fn length(pn: &Panel, free: usize, sync: usize) -> f32 {
    let _ = BEATS;
    // The window does not know the tempo, but the sound tells how long a whole round is.
    seconds(pn.v(free), pn.pick_of(sync), pn.probe(9).max(20.0))
}

// ---------------------------------------------------------------------------------------------
// The window

fn window(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 9.0, rgb(0x20281f));
    pn.fill(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 8.0, shade(CREAM, -0.25));
    pn.fill(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 6.0, rgb(0x14110d));
    let s = &STYLES[pn.pick_of(STYLE).min(STYLES.len() - 1)];
    let pattern = pn.pick_of(MODE) == 3;
    let clip = pn.p.clip_rect();
    let art = if pattern { 104.0 } else { 132.0 };
    pn.p.set_clip_rect(pn.rect(x + 3.0, y + 3.0, w - 6.0, art - 3.0));
    let level = pn.probe(6).max(pn.probe(3));
    let level = pn.falling("echo level", level);
    match s.works {
        Works::Tape => reels(pn, x, y, w, art, level, false),
        Works::Mirror => reels(pn, x, y, w, art, level, true),
        Works::Drum => drum(pn, x, y, w, art, level),
        Works::Oil => oil(pn, x, y, w, art, level),
        Works::Buckets => buckets(pn, x, y, w, art),
        Works::Memory => memory(pn, x, y, w, art),
        Works::Radio => radio(pn, x, y, w, art, level),
        Works::Haze => haze(pn, x, y, w, art, level),
    }
    pn.p.set_clip_rect(clip);
    let high = if pattern { 88.0 } else { h - art - 16.0 };
    if matches!(s.works, Works::Tape | Works::Mirror) {
        // The tape comes down from the reels, round two rollers and past the heads.
        let (top, low) = (y + art - 8.0, y + art + 6.0 + high * if pattern { 0.60 } else { 0.56 } + 1.0);
        for px in [x + 22.0, x + w - 22.0] {
            pn.line((px, top), (px, low), 2.6, rgb(0x6b4531));
            pn.circle(px, top, 6.0, rgb(0xb9b5a7));
            pn.circle(px, top, 2.4, rgb(0x2a2822));
        }
    }
    band(pn, x + 14.0, y + art + 6.0, w - 28.0, high, s.works, pattern);
    if pattern {
        head_row(pn, x + 14.0, y + h - 34.0, w - 28.0);
    }
    // A sheen on the glass.
    pn.shape(
        &[(x + w * 0.62, y + 4.0), (x + w * 0.72, y + 4.0), (x + w * 0.60, y + h - 4.0), (x + w * 0.50, y + h - 4.0)],
        Color32::from_white_alpha(5),
    );
}

fn reel(pn: &Panel, x: f32, y: f32, r: f32, full: f32, turn: f32) {
    let p = &pn.p;
    let (c, k) = (pn.at(x, y), pn.at(1.0, 0.0).x - pn.at(0.0, 0.0).x);
    glow(p, c + vec2(3.0 * k, 6.0 * k), r * 1.15 * k, Color32::from_black_alpha(160));
    disc(p, c, r * k, |a, t| shade(rgb(0x9a968a), 0.25 * ((a * std::f32::consts::TAU * 2.0 + 0.7).sin()).abs() * t));
    // Tape on the reel, seen through three openings.
    let tape = r * (0.45 + 0.43 * full);
    pn.circle(x, y, tape, rgb(0x3a2418));
    for j in 0..5 {
        pn.ring(x, y, tape * (0.62 + 0.09 * j as f32), 0.5, rgb(0x55382a));
    }
    for j in 0..3 {
        let a = turn + j as f32 / 3.0;
        let arm: Vec<_> = [(-0.055, 0.97), (0.055, 0.97), (0.12, 0.25), (-0.12, 0.25)]
            .iter()
            .map(|(o, l)| around(c, r * l * k, (a + o) * std::f32::consts::TAU))
            .collect();
        polygon(p, arm, rgb(0xb9b5a7));
        let s = around(c, r * 0.88 * k, a * std::f32::consts::TAU);
        p.circle_filled(s, 2.0 * k, rgb(0x5f5c52));
    }
    pn.ring(x, y, r * 0.97, 2.2, rgb(0xc9c5b6));
    pn.circle(x, y, r * 0.30, rgb(0xb9b5a7));
    pn.circle(x, y, r * 0.13, rgb(0x2a2822));
    for j in 0..3 {
        let a = (turn + j as f32 / 3.0) * std::f32::consts::TAU;
        pn.line((x, y), (x + a.cos() * r * 0.16, y + a.sin() * r * 0.16), 2.4, rgb(0x2a2822));
    }
}

fn reels(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32, back: bool) {
    pn.grad(x, y, w, h, 0.0, rgb(0x2b2a25), rgb(0x1b1a16));
    let way = if back { -1.0 } else { 1.0 };
    let wow = 60.0 * pn.probe(7);
    let turn = (pn.time as f32 * 0.32 + wow).fract() * way;
    let r = h * 0.44;
    let cy = y + h * 0.52;
    let brown = rgb(0x6b4531);
    pn.line((x + w * 0.17 - r * 0.86, cy), (x + 22.0, y + h - 8.0), 2.6, brown);
    pn.line((x + w * 0.83 + r * 0.72, cy), (x + w - 22.0, y + h - 8.0), 2.6, brown);
    reel(pn, x + w * 0.17, cy, r, if back { 0.25 } else { 0.95 }, turn);
    reel(pn, x + w * 0.83, cy, r, if back { 0.95 } else { 0.25 }, turn * 1.31);
    // A needle and two lamps between them.
    let (mx, my, mw, mh) = (x + w * 0.5 - 66.0, y + h * 0.5 - 38.0, 132.0, 78.0);
    pn.fill(mx - 4.0, my - 4.0, mw + 8.0, mh + 8.0, 5.0, rgb(0x0d0c0a));
    pn.needle(
        mx,
        my,
        mw,
        mh,
        ((to_db(level.max(1e-4)) + 30.0) / 36.0).clamp(0.0, 1.0),
        &[(0.0, "−30"), (0.28, "−20"), (0.55, "−10"), (0.83, "0")],
        "LEVEL",
    );
    let lamp = |cx: f32, on: f32, c: Color32| {
        pn.glow(cx, y + h * 0.5, 16.0 * on, clear(c, 0.8));
        pn.led(cx, y + h * 0.5, 5.0, c, on);
    };
    lamp(mx - 24.0, (pn.probe(3) * 3.0).min(1.0), MINT);
    lamp(mx + mw + 24.0, (level * 1.6).min(1.0), RED);
    let names = if back { ("turned round", "winds up") } else { ("supply", "take-up") };
    pn.write(Face::Typewriter, x + w * 0.335, y + h - 10.0, 9.0, Al::Mid, clear(CREAM, 0.5), names.0);
    pn.write(Face::Typewriter, x + w * 0.665, y + h - 10.0, 9.0, Al::Mid, clear(CREAM, 0.5), names.1);
}

/// The wheel from the front, with the heads around it.
fn drum(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32) {
    pn.grad(x, y, w, h, 0.0, rgb(0x2a2f33), rgb(0x15181a));
    let (cx, cy, r) = (x + w * 0.5, y + h * 1.32, h * 1.10);
    let c = pn.at(cx, cy);
    let k = pn.at(1.0, 0.0).x - pn.at(0.0, 0.0).x;
    let turn = pn.time as f32 * 0.18;
    disc(&pn.p, c, r * k, |a, t| {
        shade(rgb(0x767d82), 0.45 * ((a * 4.0 * std::f32::consts::TAU + 0.4).sin()).powi(2) * t - 0.25 * (1.0 - t))
    });
    pn.ring(cx, cy, r * 0.985, 4.0, rgb(0x503326));
    pn.ring(cx, cy, r * 1.0, 1.0, rgb(0xb98b6a));
    pn.ring(cx, cy, r * 0.80, 1.0, rgb(0x3c4246));
    // What is written on the rim glows as it passes.
    for j in 0..96 {
        let v = pn.probe(400 + (pn.probe(8) as usize + 96 - j) % 96);
        let a = -std::f32::consts::FRAC_PI_2 + (j as f32 / 96.0 - 0.5) * 1.9;
        let (s, q) = a.sin_cos();
        pn.line(
            (cx + q * r * 0.955, cy + s * r * 0.955),
            (cx + q * r * (0.955 - 0.10 * v.min(1.0)), cy + s * r * (0.955 - 0.10 * v.min(1.0))),
            2.0,
            clear(AMBER, 0.25 + 0.7 * v.min(1.0)),
        );
    }
    for j in 0..14 {
        let a = turn + j as f32 / 14.0 * std::f32::consts::TAU;
        pn.circle(cx + a.cos() * r * 0.72, cy + a.sin() * r * 0.72, 4.0, rgb(0x2b3034));
        pn.ring(cx + a.cos() * r * 0.72, cy + a.sin() * r * 0.72, 4.0, 1.0, rgb(0x9aa2a7));
    }
    for (j, a) in [-0.72f32, -0.36, 0.0, 0.36, 0.72].into_iter().enumerate() {
        let a = a - std::f32::consts::FRAC_PI_2;
        let (s, q) = a.sin_cos();
        let at = |l: f32, o: f32| (cx + q * r * l - s * o, cy + s * r * l + q * o);
        let color = if j == 0 { RED } else { rgb(0xcfc8b4) };
        pn.shape(&[at(1.02, -10.0), at(1.02, 10.0), at(1.17, 13.0), at(1.17, -13.0)], shade(color, -0.1));
        pn.line(at(1.02, 0.0), at(1.17, 0.0), 1.2, rgb(0x2a2822));
        pn.path(&[at(1.17, 0.0), at(1.26, 6.0), at(1.4, 4.0)], 1.6, shade(color, -0.35));
    }
    pn.glow(cx, y + h, 80.0 * (level * 2.0).min(1.0), clear(AMBER, 0.25));
    pn.write(Face::Typewriter, x + 16.0, y + 16.0, 9.0, Al::Left, clear(CREAM, 0.6), "steel wheel, one turn a round");
}

/// A disc that turns in oil; the light swims on it.
fn oil(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32) {
    pn.grad(x, y, w, h, 0.0, rgb(0x120c06), rgb(0x2a1705));
    let t = pn.time as f32;
    let mut rng = Rng::new(31);
    for j in 0..26 {
        let (a, b, c, d) = (rng.unit(), rng.unit(), rng.unit(), rng.unit());
        let px = x + w * (a + 0.05 * (t * (0.2 + 0.3 * c) + d * 6.0).sin());
        let py = y + h * (b + 0.12 * (t * (0.25 + 0.2 * d) + c * 6.0).cos());
        let r = 16.0 + 46.0 * c + 24.0 * level.min(1.0) * d;
        let hue = [rgb(0xb8620f), rgb(0xd98a1e), rgb(0x7c4a12), rgb(0x6f7a1c), rgb(0x2f6c5e)][j % 5];
        pn.glow(px, py, r, clear(hue, 0.34));
    }
    let (cx, cy) = (x + w * 0.5, y + h * 0.55);
    let wob = 260.0 * pn.probe(7);
    for j in (1..14).rev() {
        let r = j as f32 * 21.0;
        let sq = 0.20;
        let q: Vec<(f32, f32)> = (0..=64)
            .map(|k| {
                let a = k as f32 / 64.0 * std::f32::consts::TAU;
                let ripple = (1.5 + 7.0 * level.min(1.0)) * (a * 3.0 + t * 2.0 - j as f32 * 0.7).sin();
                (cx + (r + ripple + wob) * a.cos(), cy + (r + ripple) * sq * a.sin())
            })
            .collect();
        pn.path(&q, 1.0, clear(if j % 3 == 0 { rgb(0xffd98a) } else { rgb(0xd08a2a) }, 0.16 + 0.03 * (13 - j) as f32 / 2.0));
    }
    pn.circle(cx, cy, 9.0, rgb(0x2c2012));
    pn.ring(cx, cy, 9.0, 1.4, rgb(0xe0b060));
    pn.line((cx, cy), (cx, y - 2.0), 3.4, rgb(0x8d8468));
    // The arm with the brush.
    pn.path(&[(x + w * 0.78, y - 2.0), (x + w * 0.74, y + h * 0.34), (x + w * 0.70, y + h * 0.52)], 3.4, rgb(0xb9b096));
    pn.circle(x + w * 0.70, y + h * 0.52, 5.0, RED);
    pn.write(Face::Typewriter, x + 16.0, y + 16.0, 9.0, Al::Left, clear(CREAM, 0.6), "keep upright");
}

/// Buckets that hand the charge on from one to the next.
fn buckets(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x, y, w, h, 0.0, rgb(0x183226), rgb(0x0f2119));
    // Tracks of a circuit board behind them.
    for j in 0..9 {
        let ty = y + 8.0 + j as f32 * h / 9.0;
        let bend = x + w * (0.12 + 0.09 * j as f32);
        pn.path(&[(x, ty), (bend, ty), (bend + 10.0, ty + 7.0), (x + w, ty + 7.0)], 1.2, rgb(0x2b5a43));
        pn.circle(bend, ty, 2.4, rgb(0xb9a05a));
    }
    let n = 24;
    let step = (w - 30.0) / n as f32;
    let newest = pn.probe(8);
    let beat = (pn.time as f32 * 2.2).fract();
    for j in 0..n {
        let v = pn.probe(400 + (newest as usize + 96 - j * 4) % 96).min(1.0).powf(0.6);
        let tip = if j % 2 == (pn.time as f32 * 2.2) as usize % 2 { (beat * std::f32::consts::PI).sin() * 0.38 } else { 0.0 };
        let (bx, by) = (x + 15.0 + (j as f32 + 0.5) * step, y + h * 0.60 - 8.0 * tip);
        let (s, c) = tip.sin_cos();
        let at = |u: f32, q: f32| (bx + u * c - q * s, by + u * s + q * c);
        let (a, b, t) = (step * 0.36, step * 0.27, h * 0.16);
        pn.shape(&[at(-a, -t), at(a, -t), at(b, t), at(-b, t)], rgb(0x8d979c));
        pn.shape(&[at(-a * 0.4, -t), at(0.0, -t), at(0.0, t), at(-b * 0.4, t)], rgb(0xb4bdc1));
        let top = t - 2.0 * t * v;
        let half = b + (a - b) * v;
        pn.shape(&[at(-half * 0.86, top), at(half * 0.86, top), at(b * 0.86, t * 0.9), at(-b * 0.86, t * 0.9)], clear(AMBER, 0.9));
        pn.glow(bx, by + top, 10.0 * v, clear(AMBER, 0.5));
        pn.path(&[at(-a, -t), at(-a * 0.6, -t * 1.9), at(a * 0.6, -t * 1.9), at(a, -t)], 1.2, rgb(0xb4bdc1));
        pn.circle(bx, y + h - 9.0, 2.0, rgb(0xd8d3c0));
        pn.line((bx, by + t + 8.0), (bx, y + h - 9.0), 0.8, rgb(0x4d8067));
    }
    pn.fill(x + 10.0, y + 7.0, 112.0, 16.0, 1.0, rgb(0x10261b));
    pn.write(Face::Pixel, x + 16.0, y + 15.0, 10.0, Al::Left, clear(CREAM, 0.85), "BUCKETS 4096");
}

/// Numbers in a field of lamps.
fn memory(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, rgb(0x0b0f12));
    let (cols, rows) = (96, 12);
    let (sx, sy) = ((w - 28.0) / cols as f32, (h - 34.0) / rows as f32);
    let newest = pn.probe(8) as usize;
    for i in 0..cols {
        let v = pn.probe(400 + (newest + 96 - i) % 96).min(1.0);
        let n = (v.powf(0.55) * 4095.0) as u32;
        for j in 0..rows {
            let on = n >> (rows - 1 - j) & 1 == 1;
            let c = if on { between(MINT, AMBER, j as f32 / rows as f32) } else { rgb(0x1b2428) };
            pn.fill(x + 14.0 + i as f32 * sx, y + 26.0 + j as f32 * sy, sx - 2.0, sy - 2.0, 0.5, c);
        }
    }
    pn.write(Face::Pixel, x + 14.0, y + 14.0, 10.0, Al::Left, MINT, "MEMORY");
    let s = &STYLES[pn.pick_of(STYLE).min(STYLES.len() - 1)];
    let bits = match s.code {
        Code::Even(b) => format!("{b:.0} BIT"),
        Code::Log(b) => format!("{b:.0} BIT LOG"),
        Code::Range(b) => format!("{b:.0} BIT + RANGE"),
        Code::Delta => "1 BIT".into(),
        Code::None => "FLOATING".into(),
    };
    let clock = if s.clock > 0.0 { format!("   {:.1} KHZ", s.clock / 1000.0) } else { String::new() };
    pn.write(Face::Pixel, x + w - 14.0, y + 14.0, 10.0, Al::Right, AMBER, &(bits + &clock));
}

/// A lit dial and a loudspeaker behind cloth.
fn radio(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32) {
    pn.surface(x, y, w, h, Surface::Wood, rgb(0x4d2c18));
    let (cx, cy, r) = (x + 92.0, y + h * 0.5, h * 0.42);
    pn.circle(cx, cy, r + 5.0, rgb(0x20130b));
    pn.circle(cx, cy, r, rgb(0xa98f5c));
    let push = (level * 3.0).min(1.0) * 2.0 * (pn.time as f32 * 70.0).sin();
    let n = (r / 4.0) as i32;
    for j in -n..=n {
        let o = j as f32 * 4.0;
        let half = (r * r - o * o).max(0.0).sqrt();
        pn.line((cx - half, cy + o), (cx + half, cy + o), 0.7, rgb(0x7c6640));
        pn.line((cx + o, cy - half), (cx + o, cy + half), 0.7, rgb(0x8d764a));
    }
    pn.ring(cx, cy, r * 0.55 + push, 2.0, Color32::from_black_alpha(60));
    pn.ring(cx, cy, r + 2.0, 3.0, rgb(0xcaa65a));
    let (dx, dy, dw, dh) = (x + 184.0, y + 18.0, w - 252.0, h - 36.0);
    pn.fill(dx - 4.0, dy - 4.0, dw + 8.0, dh + 8.0, 6.0, rgb(0xcaa65a));
    pn.grad(dx, dy, dw, dh, 4.0, rgb(0xffe9b0), rgb(0xe3b45e));
    let ink = rgb(0x3a2411);
    for (row, names) in
        [["OSLO", "ROMA", "WIEN", "BERN", "PRAHA", "RIGA", "CORK"], ["TURKU", "PORTO", "GENT", "LINZ", "SPLIT", "BRNO", "KIEL"]]
            .iter()
            .enumerate()
    {
        for (j, name) in names.iter().enumerate() {
            pn.write(Face::Sans, dx + dw * (0.08 + 0.14 * j as f32), dy + dh * (0.20 + 0.62 * row as f32), 9.0, Al::Mid, ink, name);
        }
    }
    let ly = dy + dh * 0.52;
    pn.line((dx + 12.0, ly), (dx + dw - 12.0, ly), 1.0, ink);
    for j in 0..=56 {
        let q = dx + 12.0 + (dw - 24.0) * j as f32 / 56.0;
        pn.line((q, ly), (q, ly - if j % 7 == 0 { 9.0 } else { 5.0 }), 0.9, ink);
    }
    let place = pn.pick_of(STYLE) as f32 / STYLES.len() as f32 + 0.012 * (pn.time as f32 * 0.7).sin() + 0.02 * level.min(1.0);
    let nx = dx + 12.0 + (dw - 24.0) * place.clamp(0.0, 1.0);
    pn.line((nx, dy + 3.0), (nx, dy + dh - 3.0), 2.4, rgb(0xc8301e));
    // The magic eye closes with the level.
    let (ex, ey) = (x + w - 34.0, y + h * 0.5);
    pn.circle(ex, ey, 14.0, rgb(0xcaa65a));
    pn.circle(ex, ey, 11.0, rgb(0x0c1a0e));
    pn.circle(ex, ey, 7.5, clear(rgb(0x58f08a), 0.35 + 0.65 * (level * 2.0).min(1.0)));
    pn.circle(ex, ey, 2.6, rgb(0x0c1a0e));
}

/// Fog: soft discs that drift, thicker when the loop is full.
fn haze(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32) {
    pn.grad(x, y, w, h, 0.0, rgb(0x22343c), rgb(0x4d6464));
    pn.glow(x + w * 0.78, y + h * 0.30, 54.0, clear(rgb(0xfff2c8), 0.55));
    pn.circle(x + w * 0.78, y + h * 0.30, 15.0, rgb(0xfff6da));
    let mut rng = Rng::new(7);
    let t = pn.time as f32;
    for layer in 0..3 {
        // Hills between the layers of fog.
        let base = y + h * (0.55 + 0.17 * layer as f32);
        let hills: Vec<(f32, f32)> = (0..=40)
            .map(|k| {
                let u = k as f32 / 40.0;
                (
                    x + w * u,
                    base - 15.0 * (u * (5.0 + 3.0 * layer as f32) + layer as f32 * 1.9).sin() - 6.0 * (u * 17.0 + layer as f32).sin(),
                )
            })
            .collect();
        for p in hills.windows(2) {
            pn.shape(&[p[0], p[1], (p[1].0, y + h + 2.0), (p[0].0, y + h + 2.0)], shade(rgb(0x2b4246), -0.12 * layer as f32));
        }
        for _ in 0..13 {
            let (a, b, c) = (rng.unit(), rng.unit(), rng.unit());
            let px = x + ((a + t * (0.006 + 0.012 * c)) % 1.15 - 0.07) * w;
            pn.glow(px, base + 10.0 + 14.0 * b, 40.0 + 55.0 * c, clear(rgb(0xdfeae6), 0.10 + 0.22 * level.min(1.0) * b));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The band with its heads

/// Seconds that the band shows, in round steps.
fn axis(longest: f32) -> f32 {
    [0.02, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 12.0].into_iter().find(|a| *a >= longest * 2.2).unwrap_or(16.0)
}

fn taps_of(pn: &Panel) -> Vec<f32> {
    pn.shared.array(TABLE).filter(|t| t.len() >= TAPS * FIELDS).unwrap_or_else(first_taps)
}

fn band(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, works: Works, pattern: bool) {
    let by = y + h * if pattern { 0.60 } else { 0.56 };
    let bh = h * 0.30;
    let base = match works {
        Works::Memory => rgb(0x10262a),
        Works::Buckets => rgb(0x1d3a2c),
        Works::Oil => rgb(0x5a3208),
        Works::Radio => rgb(0x3c2414),
        Works::Haze => rgb(0x33494c),
        _ => rgb(0x4a2d1e),
    };
    pn.grad(x, by, w, bh, 2.0, shade(base, 0.12), shade(base, -0.12));
    pn.line((x, by), (x + w, by), 1.0, shade(base, 0.45));
    let mode = pn.pick_of(MODE);
    let whole = pn.probe(5).max(0.001);
    let one = length(pn, TIME as usize, SYNC1 as usize);
    let two = if mode == 1 { length(pn, TIME2 as usize, SYNC2 as usize) } else { one };
    let long = if pattern {
        length(pn, PAT_TIME as usize, PAT_SYNC as usize)
    } else {
        let a = axis(one.max(two));
        let held = pn.num("axis");
        if held > 0.0 { held } else { a }
    };
    let inner = w - 40.0;
    let to_x = |t: f32| x + 26.0 + inner * t / long;
    // What is written on it, moving away from the recording head.
    let newest = pn.probe(8);
    let part = newest.fract();
    let span = whole / 96.0;
    for j in 0..96 {
        let v = pn.probe(400 + (newest as usize + 96 - j) % 96).min(1.0).powf(0.7);
        let (a, b) = (to_x((j as f32 + part - 1.0).max(0.0) * span), to_x((j as f32 + part) * span).min(x + w));
        if a > x + w || v < 0.02 {
            continue;
        }
        let half = bh * 0.44 * v;
        pn.fill(
            a,
            by + bh / 2.0 - half,
            (b - a - 0.6).max(0.8),
            2.0 * half,
            0.0,
            clear(if works == Works::Memory { MINT } else { AMBER }, 0.30 + 0.5 * v),
        );
    }
    // Time below the band.
    let steps = if pattern { 16 } else { 10 };
    for j in 0..=steps {
        let t = long * j as f32 / steps as f32;
        let big = if pattern { j % 4 == 0 } else { j % 5 == 0 || long < 0.2 };
        pn.line(
            (to_x(t), by + bh + 2.0),
            (to_x(t), by + bh + if big { 8.0 } else { 5.0 }),
            1.0,
            clear(CREAM, if big { 0.8 } else { 0.35 }),
        );
        if big {
            let name = if pattern {
                format!("{}/4", j / 4)
            } else if long < 1.0 {
                format!("{:.0} ms", t * 1000.0)
            } else {
                format!("{t:.1} s")
            };
            pn.write(Face::Typewriter, to_x(t), by + bh + 14.0, 9.0, Al::Mid, clear(CREAM, 0.7), &name);
        }
    }
    head(pn, x + 12.0, by, 1.0, rgb(0x9a2f1f), "R");
    if pattern {
        heads(pn, x, y, w, by, inner);
        return;
    }
    // Echoes of the echoes, as long as they can be heard.
    let swing = 0.5 * pn.v(SWING);
    let accent = pn.v(ACCENT);
    let back = pn.v(FEEDBACK);
    let pong = mode == 2;
    let feel = pn.v(FEEL);
    for side in 0..2 {
        let t = if side == 0 { one } else { two };
        let color = if side == 0 { AMBER } else { MINT };
        if side == 1 && !pong && mode == 0 && pn.v(OFFSET).abs() < 0.0005 {
            continue;
        }
        let mut at = feel + if side == 1 { pn.v(OFFSET).max(0.0) } else { -pn.v(OFFSET).min(0.0) } * if mode == 1 { 0.0 } else { 1.0 };
        for n in 0..40 {
            at += t * if n % 2 == 0 { 1.0 + swing } else { 1.0 - swing };
            let mine = !pong || n % 2 == side;
            let level = back.min(1.0).powi(n) * db(if n % 2 == 0 { 8.0 * accent.min(0.0) } else { -8.0 * accent.max(0.0) });
            if to_x(at) > x + w || level < 0.02 {
                break;
            }
            if mine && n > 0 {
                let hh = (by - y - 4.0) * level.powf(0.6);
                pn.line((to_x(at), by - 2.0), (to_x(at), by - 2.0 - hh), 2.4, clear(color, 0.30 + 0.5 * level));
                pn.circle(to_x(at), by - 2.0 - hh, 2.6, clear(color, 0.4 + 0.5 * level));
            }
        }
    }
    let mut held = false;
    let sides = if mode == 1 { 2 } else { 1 };
    for side in 0..sides {
        let (free, sync) = if side == 0 { (TIME as usize, SYNC1 as usize) } else { (TIME2 as usize, SYNC2 as usize) };
        let t = if side == 0 { one } else { two };
        let hx = to_x(t * if pong || mode == 0 || mode == 1 { 1.0 + swing } else { 1.0 }).min(x + w - 10.0);
        let r = pn
            .touch(("time head", side), pn.rect(hx - 13.0, by - 34.0, 26.0, 34.0 + bh), Sense::drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        head(
            pn,
            hx,
            by,
            if r.hovered() || r.dragged() { 1.15 } else { 1.0 },
            if side == 0 { AMBER } else { MINT },
            if mode == 1 { ["L", "R"][side] } else { "1" },
        );
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            held = true;
            let wanted = (((q - pn.origin).x - x - 26.0) / inner * long / (1.0 + swing)).clamp(0.001, 5.0);
            if pn.pick_of(sync) == 0 {
                pn.set(free, wanted);
            } else {
                let tempo = pn.probe(9).max(20.0);
                let best = (1..BEATS.len()).min_by(|a, b| {
                    let d = |k: usize| (BEATS[k] * 60.0 / tempo / wanted).ln().abs();
                    d(*a).total_cmp(&d(*b))
                });
                if let Some(k) = best.filter(|k| *k != pn.pick_of(sync)) {
                    pn.set(sync, k as f32);
                }
            }
        }
    }
    pn.set_num("axis", if held { long } else { 0.0 });
}

/// A block of metal that touches the band.
fn head(pn: &Panel, x: f32, by: f32, size: f32, color: Color32, name: &str) {
    let (w, h) = (9.0 * size, 24.0 * size);
    pn.shape(
        &[(x - w, by - h), (x + w, by - h), (x + w, by - 7.0), (x + w * 0.45, by + 2.0), (x - w * 0.45, by + 2.0), (x - w, by - 7.0)],
        rgb(0xbdb8a8),
    );
    pn.shape(
        &[(x - w, by - h), (x - w * 0.2, by - h), (x - w * 0.2, by + 1.0), (x - w * 0.45, by + 2.0), (x - w, by - 7.0)],
        rgb(0xdad5c6),
    );
    pn.fill(x - w, by - h, 2.0 * w, 12.0 * size, 1.5, color);
    pn.line((x, by - 9.0), (x, by + 2.0), 1.0, rgb(0x2a2822));
    pn.text(x, by - h + 6.0 * size, 9.5, Al::Mid, if light(color) > 0.5 { DARK } else { Color32::WHITE }, name);
}

/// The heads of the pattern: to the side is time, up is loud.
fn heads(pn: &mut Panel, x: f32, y: f32, w: f32, by: f32, inner: f32) {
    let taps = taps_of(pn);
    let swing = pn.v(SWING);
    let chosen = pn.num("head") as usize;
    let snap = pn.num("free") == 0.0;
    let (top, low) = (y + 2.0, by - 2.0);
    let area = pn.rect(x + 26.0, top, inner + 12.0, low - top);
    let r = pn.touch("band", area, Sense::click());
    let place =
        |at: f32, level: f32| (x + 26.0 + inner * swung(at.clamp(0.0, 1.0), swing), low - (low - top - 12.0) * level.clamp(0.0, 1.0));
    if r.clicked()
        && let Some(q) = r.interact_pointer_pos()
    {
        // A click on an empty place puts a new head there.
        let q = q - pn.origin;
        let at = ((q.x - x - 26.0) / inner).clamp(0.01, 1.0);
        let level = ((low - q.y) / (low - top - 12.0)).clamp(0.1, 1.0);
        let taken = (0..TAPS).any(|k| {
            taps[k * FIELDS + 1] > 0.0 && {
                let p = place(taps[k * FIELDS], taps[k * FIELDS + 1]);
                (p.0 - q.x).abs() < 9.0 && (p.1 - q.y).abs() < 9.0
            }
        });
        if !taken && let Some(k) = (0..TAPS).find(|k| taps[k * FIELDS + 1] <= 0.0) {
            let mut new = taps.clone();
            let at = if snap { (at * 16.0).round().max(1.0) / 16.0 } else { at };
            new[k * FIELDS..(k + 1) * FIELDS].copy_from_slice(&[at, level, 0.0, 0.0]);
            pn.shared.set_array(TABLE, new);
            pn.mem.touched = true;
            pn.set_num("head", k as f32);
        }
    }
    for k in 0..TAPS {
        let [at, level, pan, _] = std::array::from_fn(|j| taps[k * FIELDS + j]);
        if level <= 0.0 {
            continue;
        }
        let (px, py) = place(at, level);
        let color = if pan < -0.05 {
            between(CREAM, AMBER, -pan)
        } else if pan > 0.05 {
            between(CREAM, MINT, pan)
        } else {
            CREAM
        };
        let r = pn
            .touch(("tap", k), Rect::from_center_size(pn.at(px, py), Vec2::splat(20.0)), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Grab);
        pn.line((px, by), (px, py), 2.0, clear(color, 0.7));
        pn.shape(&[(px - 5.0, by - 6.0), (px + 5.0, by - 6.0), (px + 2.0, by + 1.0), (px - 2.0, by + 1.0)], rgb(0xcfcaba));
        let on = k == chosen;
        pn.circle(px, py, if on || r.hovered() { 8.5 } else { 7.0 }, color);
        if on {
            pn.ring(px, py, 10.5, 1.4, Color32::WHITE);
        }
        pn.text(px, py, 9.5, Al::Mid, DARK, &format!("{}", k + 1));
        if r.clicked() || r.dragged() {
            pn.set_num("head", k as f32);
        }
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            let q = q - pn.origin;
            let at = ((q.x - x - 26.0) / inner).clamp(0.005, 1.0);
            let at = if snap { (at * 16.0).round().max(1.0) / 16.0 } else { at };
            pn.shared.edit(TABLE, k * FIELDS, at, first_taps);
            pn.shared.edit(TABLE, k * FIELDS + 1, ((low - q.y) / (low - top - 12.0)).clamp(0.05, 1.0), first_taps);
            pn.mem.touched = true;
        }
        if r.double_clicked() {
            pn.shared.edit(TABLE, k * FIELDS + 1, 0.0, first_taps);
            pn.mem.touched = true;
        }
    }
    let _ = w;
}

/// A slider for a number of the table.
fn small(pn: &mut Panel, name: &'static str, x: f32, y: f32, w: f32, value: f32, range: (f32, f32), text: String) -> Option<f32> {
    let r = pn.touch(("head", name), pn.rect(x, y - 10.0, w, 28.0), Sense::click_and_drag());
    let n = (value - range.0) / (range.1 - range.0);
    pn.text(x, y - 2.0, 10.5, Al::Left, pn.th.dim, name);
    pn.text(x + w, y - 2.0, 10.5, Al::Right, CREAM, &text);
    pn.fill(x, y + 8.0, w, 4.0, 2.0, rgb(0x2b271f));
    let zero = -range.0 / (range.1 - range.0);
    pn.fill(x + w * n.min(zero), y + 8.0, w * (n - zero).abs(), 4.0, 2.0, AMBER);
    pn.fill(x + w * n - 3.0, y + 4.5, 6.0, 11.0, 2.0, CREAM);
    if r.double_clicked() {
        return Some(0.0f32.clamp(range.0, range.1));
    }
    let q = (r.dragged() || r.clicked()).then(|| r.interact_pointer_pos()).flatten()?;
    Some(range.0 + (range.1 - range.0) * (((q - pn.origin).x - x) / w).clamp(0.0, 1.0))
}

fn head_row(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let taps = taps_of(pn);
    let k = (pn.num("head") as usize).min(TAPS - 1);
    let at = k * FIELDS;
    pn.write(Face::Round, x, y + 10.0, 13.0, Al::Left, AMBER, &format!("Head {}", k + 1));
    if taps[at + 1] > 0.0 {
        let side = taps[at + 2];
        let name =
            if side.abs() < 0.02 { "middle".into() } else { format!("{} {:.0}", if side < 0.0 { "L" } else { "R" }, side.abs() * 100.0) };
        if let Some(v) = small(pn, "Side", x + 62.0, y + 4.0, 104.0, side, (-1.0, 1.0), name) {
            pn.shared.edit(TABLE, at + 2, if v.abs() < 0.04 { 0.0 } else { v }, first_taps);
            pn.mem.touched = true;
        }
        let tone = taps[at + 3];
        let name = if tone.abs() < 0.02 {
            "even".into()
        } else {
            format!("{} {:.0}", if tone < 0.0 { "dark" } else { "thin" }, tone.abs() * 100.0)
        };
        if let Some(v) = small(pn, "Tone", x + 180.0, y + 4.0, 104.0, tone, (-1.0, 1.0), name) {
            pn.shared.edit(TABLE, at + 3, if v.abs() < 0.04 { 0.0 } else { v }, first_taps);
            pn.mem.touched = true;
        }
        if pn.button("Remove", x + 296.0, y, 56.0, 21.0, false) {
            pn.shared.edit(TABLE, at + 1, 0.0, first_taps);
            pn.mem.touched = true;
        }
    } else {
        pn.text(x + 62.0, y + 10.0, 11.0, Al::Left, pn.th.dim, "Click on the band to set a head");
    }
    let snap = pn.num("free") == 0.0;
    if pn.button("Snap", x + 362.0, y, 44.0, 21.0, snap) {
        pn.set_num("free", snap as u8 as f32);
    }
    for (j, (name, hits)) in RHYTHMS.iter().enumerate() {
        if pn.button(name, x + w - 264.0 + 53.0 * j as f32, y, 51.0, 21.0, false) {
            pn.shared.set_array(TABLE, rhythm(hits));
            pn.mem.touched = true;
            pn.set_num("head", 0.0);
        }
    }
}

const RHYTHMS: [(&str, &[u8]); 5] = [
    ("4 even", &[4, 8, 12, 16]),
    ("3 3 2", &[3, 6, 8, 11, 14, 16]),
    ("Gallop", &[3, 4, 7, 8, 11, 12, 15, 16]),
    ("Clave", &[3, 6, 10, 12, 16]),
    ("Run", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
];

/// Heads on the given sixteenths, getting softer, from side to side.
pub fn rhythm(hits: &[u8]) -> Vec<f32> {
    let mut t = vec![0.0; TAPS * FIELDS];
    for (k, h) in hits.iter().enumerate() {
        let u = k as f32 / hits.len().max(2) as f32;
        t[k * FIELDS..(k + 1) * FIELDS].copy_from_slice(&[*h as f32 / 16.0, 0.95 - 0.5 * u, if k % 2 == 0 { -0.7 } else { 0.7 }, 0.0]);
    }
    t
}

// ---------------------------------------------------------------------------------------------
// The plates

/// The machines as embossed labels in two columns.
fn machines(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 6.0, rgb(0x20281f));
    pn.fill(x, y, w, h, 6.0, rgb(0x2b4033));
    let now = pn.pick_of(STYLE);
    let rows = STYLES.len().div_ceil(2);
    let (cw, ch) = ((w - 10.0) / 2.0, (h - 10.0) / rows as f32);
    for (k, s) in STYLES.iter().enumerate() {
        let (cx, cy) = (x + 5.0 + (k / rows) as f32 * cw, y + 5.0 + (k % rows) as f32 * ch);
        let r = pn.touch(("machine", k), pn.rect(cx, cy, cw, ch), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set(STYLE, k as f32);
        }
        let on = k == now;
        // Embossing tape: a glossy strip with letters pressed white into it.
        let color = match s.works {
            Works::Tape => rgb(0x7a2a20),
            Works::Drum => rgb(0x54585c),
            Works::Oil => rgb(0x8a5a12),
            Works::Buckets => rgb(0x23503b),
            Works::Memory => rgb(0x1f4a5c),
            Works::Radio => rgb(0x5a3a20),
            Works::Haze => rgb(0x4c6260),
            Works::Mirror => rgb(0x5b2b56),
        };
        let color = if on {
            AMBER
        } else if r.hovered() {
            shade(color, 0.2)
        } else {
            color
        };
        pn.grad(cx + 1.0, cy + 0.8, cw - 2.0, ch - 1.6, 1.0, shade(color, 0.12), shade(color, -0.12));
        pn.text(cx + 7.0, cy + ch / 2.0, 10.0, Al::Left, if on { DARK } else { rgb(0xf6f1e4) }, s.name);
    }
}

fn time(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "");
    pn.choice(MODE, x + 10.0, y + 8.0, w - 20.0, 24.0);
    let mode = pn.pick_of(MODE);
    let (main, sync) = if mode == 3 { (PAT_TIME as usize, PAT_SYNC as usize) } else { (TIME as usize, SYNC1 as usize) };
    let synced = pn.pick_of(sync) > 0;
    let dim = if synced { clear(CREAM, 0.45) } else { CREAM };
    pn.knob_as(pn.th.knob, dim, main, x + 48.0, y + 78.0, 30.0);
    pn.pick_bare(sync, x + 96.0, y + 50.0, 92.0);
    let t = length(pn, main, sync);
    pn.fill(x + 96.0, y + 78.0, 92.0, 24.0, 3.0, rgb(0x14110d));
    pn.seven(x + 106.0, y + 83.0, 14.0, AMBER, &if t < 1.0 { format!("{:5.1}", t * 1000.0) } else { format!("{:5.0}", t * 1000.0) });
    pn.text(x + 182.0, y + 95.0, 9.0, Al::Right, AMBER, "ms");
    pn.pick_bare(CHANGE, x + 96.0, y + 122.0, 92.0);
    pn.text(x + 96.0, y + 113.0, 10.0, Al::Left, pn.th.dim, "New time");
    pn.knob(FEEDBACK, x + 230.0, y + 78.0, 28.0);
    let hot = (pn.v(FEEDBACK) - 1.0).max(0.0) * 4.0;
    pn.led(x + 270.0, y + 48.0, 4.0, RED, hot.min(1.0));
    pn.knob(CROSS, x + 293.0, y + 86.0, 17.0);
    match mode {
        1 => {
            let dim = if pn.pick_of(SYNC2) > 0 { clear(CREAM, 0.45) } else { CREAM };
            pn.knob_as(pn.th.knob, dim, TIME2, x + 356.0, y + 62.0, 17.0);
            pn.pick_bare(SYNC2, x + 312.0, y + 122.0, 72.0);
        }
        3 => {
            pn.text(x + 326.0, y + 66.0, 10.0, Al::Left, pn.th.dim, "Back from");
            pn.pick_bare(PAT_BACK, x + 326.0, y + 76.0, 60.0);
        }
        _ => pn.knob(OFFSET, x + 357.0, y + 86.0, 17.0),
    }
}

fn groove(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Groove");
    pn.knobs(&[SWING as usize, FEEL as usize, ACCENT as usize], x + 34.0, y + 58.0, 20.0, 64.0);
    // Four echoes as they fall against the beat.
    let (gx, gy, gw) = (x + 14.0, y + 128.0, w - 28.0);
    pn.line((gx, gy), (gx + gw, gy), 1.0, clear(CREAM, 0.4));
    let (swing, accent, feel) = (0.5 * pn.v(SWING), pn.v(ACCENT), pn.v(FEEL) / 0.06);
    for k in 0..=4 {
        let grid = gx + gw * k as f32 / 4.6;
        pn.line((grid, gy - 3.0), (grid, gy + 5.0), 1.0, clear(CREAM, 0.6));
        if k > 0 {
            let late = if k % 2 == 1 { swing } else { 0.0 } + 0.22 * feel;
            let loud = db(if k % 2 == 1 { 8.0 * accent.min(0.0) } else { -8.0 * accent.max(0.0) });
            let px = grid + gw / 4.6 * late;
            pn.line((px, gy), (px, gy - 18.0 * loud), 3.0, AMBER);
            pn.circle(px, gy - 18.0 * loud, 3.4, AMBER);
        }
    }
}

fn looping(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "In the loop");
    pn.knobs(
        &[PITCH as usize, DETUNE as usize, DIFFUSE as usize, DIFFUSE_SIZE as usize, DYNAMICS as usize],
        x + 34.0,
        y + 58.0,
        19.0,
        59.0,
    );
    pn.text(x + 14.0, y + 112.0, 10.0, Al::Left, pn.th.dim, "Backwards");
    pn.pick_bare(BACKWARDS, x + 14.0, y + 122.0, 118.0);
    let on = pn.on(FREEZE);
    if pn.button("Freeze", x + 146.0, y + 112.0, w - 160.0, 32.0, on) {
        pn.set(FREEZE, !on as u8 as f32);
    }
}

fn out(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Out");
    pn.knob(MIX, x + w / 2.0, y + 46.0, 27.0);
    pn.knob(SPREAD, x + 38.0, y + 116.0, 16.0);
    pn.knob(LEVEL, x + w - 38.0, y + 116.0, 16.0);
}

fn machine(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Machine");
    let about = STYLES[pn.pick_of(STYLE).min(STYLES.len() - 1)].about;
    pn.knobs(
        &[DRIVE as usize, AGE as usize, HISS as usize, WOW as usize, WOW_RATE as usize, FLUTTER as usize],
        x + 32.0,
        y + 62.0,
        19.0,
        53.0,
    );
    pn.fill(x + 10.0, y + h - 34.0, w - 20.0, 24.0, 3.0, rgb(0x14110d));
    pn.write(Face::Typewriter, x + 18.0, y + h - 22.0, 10.0, Al::Left, AMBER, about);
}

fn tone(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Tone");
    pn.knobs(&[LOW as usize, HIGH as usize, EDGE as usize], x + 38.0, y + 62.0, 20.0, 69.0);
    pn.choice(FILTER_AT, x + 10.0, y + h - 34.0, w - 20.0, 24.0);
}

fn motion(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Movement");
    pn.knobs(&[MOD as usize, MOD_RATE as usize, MOD_PHASE as usize], x + 40.0, y + 62.0, 20.0, 75.0);
    pn.pick_bare(MOD_SHAPE, x + 10.0, y + h - 33.0, 100.0);
    pn.pick_bare(MOD_SYNC, x + 122.0, y + h - 33.0, 100.0);
}

fn duck(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Step back");
    pn.knobs(&[DUCK as usize, DUCK_AT as usize, DUCK_TIME as usize], x + 44.0, y + 62.0, 20.0, 88.0);
    pn.switch_named(DUCK_SIDE, x + 12.0, y + h - 22.0, "By second input");
    let down = (-pn.probe(4) / 30.0).clamp(0.0, 1.0);
    pn.fill(x + 152.0, y + h - 26.0, 104.0, 8.0, 2.0, rgb(0x14110d));
    pn.fill(x + 152.0, y + h - 26.0, 104.0 * down, 8.0, 2.0, AMBER);
}

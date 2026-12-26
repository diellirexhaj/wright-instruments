//! The face of Hazewright: a valley at night, painted in layers of mist. The hills are the sound of
//! the last seconds, the newest at the right. Every grain is a lantern that flies where it reads and
//! as high as it sounds, the blur is an aurora, what comes back is the lake, and the moon keeps the
//! moment when it is touched.

use super::P::*;
use super::*;
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Shape, Stroke};
use std::f32::consts::TAU;
use wright_core::face::draw::{corners, down, glow, under};

const W: f32 = 1200.0;
/// Where the water begins, and where the picture ends.
const SHORE: f32 = 292.0;
const END: f32 = 372.0;
const NIGHT: Color32 = rgb(0x0a1826);
const DUSK: Color32 = rgb(0x24485a);
const HAZE: Color32 = rgb(0xa9c8c6);
const LANTERN: Color32 = rgb(0xffc873);
const ROSE: Color32 = rgb(0xff8f8a);
const FROST: Color32 = rgb(0xd9f3fb);
const MOON: (f32, f32, f32) = (1016.0, 84.0, 42.0);

pub fn draw(pn: &mut Panel) {
    let ice = pn.probe(show::FROZEN) > 0.5;
    picture(pn, ice);
    water(pn);
    grains(pn, 12.0, 380.0, 576.0, 140.0);
    place(pn, 596.0, 380.0, 292.0, 140.0);
    out(pn, 896.0, 380.0, 292.0, 140.0);
    pitch(pn, 12.0, 528.0, 322.0, 190.0);
    freeze(pn, 342.0, 528.0, 326.0, 190.0);
    mist(pn, 676.0, 528.0, 212.0, 190.0);
    valley(pn, 896.0, 528.0, 292.0, 190.0);
}

/// The same number for the same place, 0 to 1.
fn chance(k: i32, seed: i32) -> f32 {
    let mut x = (k.wrapping_mul(374_761_393) ^ seed.wrapping_mul(668_265_263)) as u32;
    x = (x ^ x >> 13).wrapping_mul(1_274_126_177);
    ((x ^ x >> 16) & 0xffff) as f32 / 65_535.0
}

/// Hills that never repeat, 0 to 1.
fn hills(u: f32, seed: i32) -> f32 {
    let one = |u: f32, s: i32| {
        let k = u.floor();
        let t = u - k;
        let t = t * t * (3.0 - 2.0 * t);
        let (a, b) = (chance(k as i32, s), chance(k as i32 + 1, s));
        a + (b - a) * t
    };
    0.55 * one(u, seed) + 0.28 * one(u * 2.3, seed + 1) + 0.17 * one(u * 5.1, seed + 2)
}

/// Loudness and brightness of the ring, `back` columns before the newest.
fn column(pn: &Panel, back: f32) -> (f32, f32) {
    let head = pn.probe(show::HEAD) as usize;
    let k = back.max(0.0);
    let i = k as usize;
    let f = k - i as f32;
    let at = |i: usize, from: usize| pn.probe(from + (head + 2 * show::COLUMNS - 1 - i.min(show::COLUMNS - 1)) % show::COLUMNS);
    (mix(at(i, show::LOUD), at(i + 1, show::LOUD), f), at(i, show::BRIGHT))
}

/// Height of the front hill above the water at a place of the picture.
fn front(pn: &Panel, x: f32) -> f32 {
    let part = pn.probe(show::PART);
    let back = (W - x) / W * (show::COLUMNS as f32 - 1.0) - part;
    let loud = column(pn, back).0.min(1.0);
    let seconds = pn.probe(show::SECONDS).max(0.2);
    let time = pn.probe(show::SCROLL) - (W - x) / W * seconds;
    12.0 + 20.0 * hills(time * 9.0 / seconds.max(1.0), 5) + 118.0 * loud.powf(0.62)
}

fn picture(pn: &mut Panel, ice: bool) {
    let blur = pn.v(BLUR);
    let cold = |c: Color32, t: f32| if ice { between(c, FROST, t) } else { c };
    // Sky.
    down(&pn.p, pn.rect(0.0, 0.0, W, 150.0), cold(NIGHT, 0.10), cold(DUSK, 0.18));
    down(&pn.p, pn.rect(0.0, 150.0, W, SHORE - 150.0), cold(DUSK, 0.18), cold(between(DUSK, HAZE, 0.62), 0.3));
    for k in 0..90 {
        let (x, y) = (chance(k, 91) * W, chance(k, 92).powf(1.5) * 150.0);
        let bright = 0.15 + 0.5 * chance(k, 93) + 0.12 * (pn.time as f32 * (0.6 + chance(k, 94)) + k as f32).sin();
        pn.circle(x, y, 0.5 + 0.7 * chance(k, 95), clear(Color32::WHITE, bright * (1.0 - y / 190.0)));
    }
    aurora(pn);
    moon(pn, ice);

    // Five hills behind each other. The farther away, the paler, the slower and the smoother.
    let scroll = pn.probe(show::SCROLL);
    let part = pn.probe(show::PART);
    let fog = cold(between(DUSK, HAZE, 0.55), 0.4);
    let far = cold(between(DUSK, HAZE, 0.34), 0.35);
    let near = cold(rgb(0x07131b), 0.22);
    const POINTS: usize = 151;
    for layer in 0..5usize {
        let depth = layer as f32 / 4.0;
        let wide = [16usize, 10, 6, 3, 0][layer];
        let base = [92.0, 70.0, 48.0, 26.0, 0.0][layer];
        let rise = [44.0, 52.0, 52.0, 40.0, 0.0][layer];
        let sound = [34.0, 46.0, 62.0, 84.0, 0.0][layer];
        let mut ridge = Vec::with_capacity(POINTS);
        for k in 0..POINTS {
            let x = W * k as f32 / (POINTS - 1) as f32;
            let high = if layer == 4 {
                front(pn, x)
            } else {
                let back = (W - x) / W * (show::COLUMNS as f32 - 1.0) - part;
                // The echo of the front one, later and rounder.
                let (mut sum, mut all) = (0.0, 0.0);
                for j in 0..=4 {
                    let o = (j as f32 - 2.0) * wide as f32 * 0.5;
                    let w = 1.0 - (j as f32 - 2.0).abs() * 0.3;
                    sum += w * column(pn, back - 6.0 * (4 - layer) as f32 + o).0.min(1.0);
                    all += w;
                }
                let u = x / (260.0 - 34.0 * layer as f32) + scroll * (0.05 + 0.06 * layer as f32) + 13.7 * layer as f32;
                base + rise * hills(u, 11 * layer as i32) + sound * (sum / all).powf(0.7)
            };
            ridge.push(pn.at(x, SHORE - high));
        }
        let c = between(far, near, depth.powf(0.8));
        let foot = clear(between(c, fog, (0.92 - 0.55 * depth) * (0.75 + 0.25 * blur)), 1.0);
        let on = pn.p.with_clip_rect(pn.rect(0.0, 0.0, W, SHORE));
        under(&on, &ridge, pn.at(0.0, SHORE).y, c, foot);
        if layer >= 3 {
            trees(pn, &on, layer, c, scroll, ice);
        }
        if layer == 4 {
            let seconds = pn.probe(show::SECONDS).max(0.2);
            // Light on the edge, warmer where the sound is bright.
            for w in ridge.windows(2) {
                let x = w[0].x - pn.origin.x;
                let bright = column(pn, (W - x) / W * (show::COLUMNS as f32 - 1.0) - part).1.clamp(0.0, 1.0);
                let c = if ice { FROST } else { between(rgb(0x5f98a0), LANTERN, bright * 1.4) };
                on.line_segment([w[0], w[1]], (if ice { 2.2 } else { 1.2 }, clear(c, if ice { 0.9 } else { 0.55 })));
            }
            lake(pn, &ridge, seconds, ice);
        } else {
            // Mist between the hills.
            for j in 0..3 + (6.0 * blur) as i32 {
                let way = pn.time as f32 * (3.0 + 2.0 * layer as f32) * if ice { 0.0 } else { 1.0 };
                let x = (chance(j, 200 + layer as i32) * 1700.0 + way).rem_euclid(1700.0) - 250.0;
                let y = SHORE - 10.0 - 50.0 * (1.0 - depth) * chance(j, 210 + layer as i32);
                let r = 90.0 + 110.0 * chance(j, 220 + layer as i32);
                puff(&on, pn.at(x, y), r * 1.7, r * 0.34, clear(fog, 0.16 + 0.30 * blur));
            }
        }
    }
    lanterns(pn);
    touch(pn, ice);
}

/// A flat cloud.
fn puff(p: &Painter, c: Pos2, rx: f32, ry: f32, color: Color32) {
    const N: usize = 28;
    for (share, a) in [(1.0, 0.25), (0.72, 0.35), (0.45, 0.5)] {
        let points = (0..N).map(|k| {
            let a = k as f32 / N as f32 * TAU;
            pos2(c.x + rx * share * a.cos(), c.y + ry * share * a.sin())
        });
        draw::polygon(p, points.collect(), clear(color, a * 0.5));
    }
}

fn trees(pn: &Panel, on: &Painter, layer: usize, color: Color32, scroll: f32, ice: bool) {
    let seconds = pn.probe(show::SECONDS).max(0.2);
    let front_one = layer == 4;
    let step = if front_one { 11.0 } else { 8.0 };
    // They stand on the ground, so they move with it.
    let speed = if front_one { W / seconds } else { (0.05 + 0.06 * layer as f32) * (260.0 - 34.0 * layer as f32) };
    let way = scroll * speed;
    let first = (way / step).floor() as i32;
    for k in 0..(W / step) as i32 + 2 {
        let id = first + k;
        let x = id as f32 * step - way;
        let there = chance(id, 300 + layer as i32);
        if there < 0.42 || !(0.0..=W).contains(&x) {
            continue;
        }
        let high = if front_one {
            front(pn, x)
        } else {
            continue;
        };
        let size = 5.0 + 11.0 * chance(id, 310) * there;
        let (x, y) = (pn.origin.x + x + 3.0 * chance(id, 320), pn.origin.y + SHORE - high + 1.5);
        let half = size * 0.20;
        for (from, wide) in [(0.0f32, 1.0f32), (0.34, 0.74), (0.62, 0.46)] {
            let foot = y - size * from;
            let top = y - size * (from + 0.52);
            let c = if ice && from > 0.5 { FROST } else { color };
            draw::polygon(on, vec![pos2(x - half * wide, foot), pos2(x, top), pos2(x + half * wide, foot)], c);
        }
    }
}

/// The blur as curtains of light.
fn aurora(pn: &Panel) {
    let time = pn.time as f32 * 0.25;
    let n = super::fog::BANDS;
    let place = |k: f32| {
        let t = k / n as f32;
        let x = 40.0 + 850.0 * t;
        (x, 128.0 + 26.0 * (t * 7.0 + time).sin() + 12.0 * (t * 17.0 - time * 1.7).sin())
    };
    let strength = |k: usize| {
        let b = pn.probe(show::FOG + k.min(n - 1));
        ((to_db(b) + 12.0) / 60.0).clamp(0.0, 1.0).powf(1.4)
    };
    let own = pn.v(BLUR).sqrt();
    if own < 0.01 {
        return;
    }
    for k in 0..n - 1 {
        let (a, b) = (place(k as f32), place(k as f32 + 1.0));
        let (s, t) = (strength(k) * own, strength(k + 1) * own);
        if s + t < 0.02 {
            continue;
        }
        let hue = k as f32 / n as f32;
        let low = between(rgb(0x4fe3b4), rgb(0x7fb4ff), hue);
        let high = between(rgb(0x3a9fd0), rgb(0xb07ce8), hue);
        // Upwards it fades slowly, downwards at once.
        let quad = |ya: f32, yb: f32, za: f32, zb: f32, c: [Color32; 4]| {
            four(&pn.p, [pn.at(a.0, ya), pn.at(b.0, yb), pn.at(a.0, za), pn.at(b.0, zb)], c);
        };
        let (ha, hb) = (22.0 + 96.0 * s, 22.0 + 96.0 * t);
        quad(a.1 - ha, b.1 - hb, a.1, b.1, [clear(high, 0.0), clear(high, 0.0), clear(low, 0.55 * s), clear(low, 0.55 * t)]);
        quad(a.1, b.1, a.1 + 16.0, b.1 + 16.0, [clear(low, 0.55 * s), clear(low, 0.55 * t), clear(low, 0.0), clear(low, 0.0)]);
    }
}

fn moon(pn: &mut Panel, ice: bool) {
    let (x, y, r) = MOON;
    let c = if ice { FROST } else { rgb(0xf4ead0) };
    pn.glow(x, y, r * 4.6, clear(c, if ice { 0.30 } else { 0.20 }));
    pn.glow(x, y, r * 2.1, clear(c, 0.35));
    draw::disc(&pn.p, pn.at(x, y), r, |a, t| {
        let light = 0.06 * (a * TAU + 2.4).cos() * t;
        shade(c, light - 0.02 * t)
    });
    // Seas on the moon, or the lines of a crystal.
    if ice {
        let blue = clear(rgb(0x4aa3c4), 0.75);
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU + 0.26;
            let at = |q: f32, turn: f32| (x + r * q * (a + turn).cos(), y + r * q * (a + turn).sin());
            pn.line((x, y), at(0.82, 0.0), 1.5, blue);
            for q in [0.36, 0.58] {
                pn.line(at(q, 0.0), at(q + 0.2, 0.32), 1.2, blue);
                pn.line(at(q, 0.0), at(q + 0.2, -0.32), 1.2, blue);
            }
        }
    } else {
        for (dx, dy, q) in
            [(-0.35, -0.22, 0.30), (0.12, -0.42, 0.18), (0.28, 0.12, 0.26), (-0.18, 0.36, 0.20), (-0.55, 0.20, 0.12), (0.52, -0.25, 0.11)]
        {
            pn.glow(x + dx * r, y + dy * r, r * q * 1.5, clear(rgb(0xa9a48f), 0.42));
        }
    }
    // It waits for the beat.
    let waits = pn.probe(show::WAITS);
    if waits > 0.0 {
        draw::arc(&pn.p, pn.at(x, y), r + 8.0, -0.25, -0.25 + waits, 3.0, FROST);
    }
    let on = pn.on(FREEZE);
    let hit = pn.touch("moon", pn.rect(x - r, y - r, 2.0 * r, 2.0 * r), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if hit.hovered() {
        pn.ring(x, y, r + 4.0, 1.5, clear(FROST, 0.8));
    }
    if hit.clicked() {
        pn.set_norm(FREEZE as usize, !on as u8 as f32);
    }
    let word = if waits > 0.0 {
        "waits"
    } else if ice {
        "Frozen"
    } else {
        "Freeze"
    };
    pn.title(x, y + r + 18.0, 16.0, Al::Mid, clear(if ice { FROST } else { rgb(0xf4ead0) }, 0.95), word);
}

fn lake(pn: &Panel, ridge: &[Pos2], seconds: f32, ice: bool) {
    let feed = pn.v(FEED).min(1.0);
    let top = if ice { between(rgb(0x3d6f80), FROST, 0.45) } else { rgb(0x24485a) };
    let deep = if ice { rgb(0x2b5666) } else { rgb(0x0f2430) };
    down(&pn.p, pn.rect(0.0, SHORE, W, END - SHORE), top, deep);
    let on = pn.p.with_clip_rect(pn.rect(0.0, SHORE, W, END - SHORE));
    // The hills upside down: as clear as the sound that comes back.
    let shore = pn.at(0.0, SHORE).y;
    let mirror: Vec<Pos2> = ridge.iter().map(|q| pos2(q.x, shore + (shore - q.y) * 0.62)).collect();
    under(&on, &mirror, shore, clear(rgb(0x07131b), 0.15 + 0.35 * feed), clear(rgb(0x07131b), 0.45 + 0.45 * feed));
    // The moon in the water.
    let c = if ice { FROST } else { rgb(0xf4ead0) };
    for k in 0..9 {
        let y = SHORE + 5.0 + 8.0 * k as f32;
        let sway = 5.0 * (pn.time as f32 * 0.8 + k as f32 * 1.3).sin() * if ice { 0.0 } else { 1.0 };
        let half = 26.0 - 1.6 * k as f32 + 6.0 * chance(k, 401);
        on.line_segment([pn.at(MOON.0 - half + sway, y), pn.at(MOON.0 + half + sway, y)], (1.8, clear(c, 0.34 - 0.03 * k as f32)));
    }
    if ice {
        for k in 0..9 {
            let (mut x, mut y) = (chance(k, 410) * W, SHORE + 4.0);
            let mut way = vec![pn.at(x, y)];
            for j in 0..5 {
                x += 90.0 * (chance(k * 7 + j, 411) - 0.45);
                y += 16.0 * chance(k * 7 + j, 412) + 4.0;
                way.push(pn.at(x, y));
            }
            on.add(Shape::line(way, Stroke::new(1.0, clear(Color32::WHITE, 0.35))));
        }
    } else {
        for k in 0..26 {
            let y = SHORE + 3.0 + 74.0 * chance(k, 420);
            let x = (chance(k, 421) * 1300.0 + pn.time as f32 * 4.0).rem_euclid(1300.0) - 60.0;
            let long = 20.0 + 60.0 * chance(k, 422);
            on.line_segment([pn.at(x, y), pn.at(x + long, y)], (1.0, clear(HAZE, 0.13)));
        }
    }
    on.line_segment([pn.at(0.0, SHORE), pn.at(W, SHORE)], (1.0, clear(HAZE, 0.35)));
    // Mist on the water.
    corners(&on, pn.rect(0.0, SHORE, W, 26.0), {
        let c = clear(HAZE, 0.10 + 0.25 * pn.v(BLUR));
        [c, c, clear(HAZE, 0.0), clear(HAZE, 0.0)]
    });
    // How long ago.
    let ink = clear(rgb(0xe9f1ee), 0.75);
    pn.text(W - 14.0, END - 13.0, 11.0, Al::Right, ink, "now");
    let step = if seconds > 6.0 {
        2.0
    } else if seconds > 2.0 {
        1.0
    } else if seconds > 0.8 {
        0.5
    } else {
        0.1
    };
    let mut t = step;
    while t < seconds - 0.02 * seconds {
        let x = W * (1.0 - t / seconds);
        on.line_segment([pn.at(x, END - 5.0), pn.at(x, END)], (1.0, clear(ink, 0.6)));
        if x > 70.0 {
            pn.text(
                x,
                END - 13.0,
                11.0,
                Al::Mid,
                clear(ink, 0.8),
                &if step < 1.0 { format!("{t:.1} s ago") } else { format!("{t:.0} s ago") },
            );
        }
        t += step;
    }
}

fn lanterns(pn: &Panel) {
    let seconds = pn.probe(show::SECONDS).max(0.2);
    let on = pn.p.with_clip_rect(pn.rect(0.0, 0.0, W, END));
    for k in 0..GRAINS_MOST {
        let at = show::GRAINS + 4 * k;
        let (behind, height, s, side) = (pn.probe(at), pn.probe(at + 1), pn.probe(at + 2), pn.probe(at + 3));
        if s == 0.0 {
            continue;
        }
        let x = W * (1.0 - behind / seconds);
        if !(-20.0..=W + 20.0).contains(&x) {
            continue;
        }
        let y = SHORE - front(pn, x.clamp(0.0, W)) - 16.0 - (height + 12.0).max(0.0) * 3.6 - 26.0 * chance(k as i32, 501) - 8.0 * side;
        let y = y.max(12.0);
        let c = if s < 0.0 { ROSE } else { LANTERN };
        let b = s.abs();
        glow(&on, pn.at(x, y), 24.0 * (0.4 + 0.6 * b), clear(c, 0.42 * b));
        // A paper lantern: a warm body, lighter in the middle.
        let (w, h) = (3.4 + 1.8 * b, 4.6 + 2.4 * b);
        let body: Vec<Pos2> = [(-0.7, -1.0), (0.7, -1.0), (1.0, 0.1), (0.62, 1.0), (-0.62, 1.0), (-1.0, 0.1)]
            .iter()
            .map(|q| pn.at(x + q.0 * w, y + q.1 * h))
            .collect();
        draw::polygon(&on, body, clear(c, 0.35 + 0.65 * b));
        on.circle_filled(pn.at(x, y + h * 0.25), w * 0.55, clear(rgb(0xfff4d8), b));
        // And its light on the water.
        let low = SHORE + (SHORE - y) * 0.30;
        if low < END {
            on.line_segment([pn.at(x, low - 4.0), pn.at(x, low + 5.0)], (2.4, clear(c, 0.32 * b)));
        }
    }
}

/// The place where the grains read can be pulled along the hills, and their pitch up and down.
fn touch(pn: &mut Panel, ice: bool) {
    let seconds = pn.probe(show::SECONDS).max(0.2);
    let now = pn.probe(show::PLACE);
    let reach = pn.probe(show::REACH);
    let r = pn.touch("valley", pn.rect(0.0, 0.0, 950.0, END), Sense::click_and_drag());
    let r2 = pn.touch("valley right", pn.rect(950.0, 150.0, 250.0, END - 150.0), Sense::click_and_drag());
    let r = if r2.hovered() || r2.dragged() { r2 } else { r };
    if r.drag_started() || r.clicked() {
        // The scale stays as it was while the hand is on it.
        pn.set_num("scale", seconds);
    }
    let scale = pn.num("scale").max(0.2);
    if (r.dragged() || r.clicked())
        && let Some(at) = r.interact_pointer_pos()
    {
        let q = at - pn.origin;
        let place = ((1.0 - q.x / W) * scale).clamp(0.0, 4.0);
        if pn.pick_of(PLACE_BEAT) != 0 {
            pn.set(PLACE_BEAT, 0.0);
        }
        pn.set(PLACE, place);
        if r.dragged() {
            let high = ((SHORE - 60.0 - q.y) / 7.0).round().clamp(-24.0, 24.0);
            pn.set(PITCH, high);
        }
    }
    // A thread of light where they read, and a band as far as they stray.
    let show = if r.dragged() { scale } else { seconds };
    let x = (W * (1.0 - now / show)).clamp(2.0, W - 2.0);
    let far = (W * (1.0 - (now + reach) / show)).clamp(0.0, W);
    let c = if ice { FROST } else { LANTERN };
    if pn.on(GRAINS) {
        corners(&pn.p, pn.rect(far, SHORE - 2.0, x - far, 5.0), [clear(c, 0.05), clear(c, 0.75), clear(c, 0.05), clear(c, 0.75)]);
        let top = SHORE - front(pn, x) - 30.0;
        corners(&pn.p, pn.rect(x - 0.8, top, 1.6, SHORE - top), [clear(c, 0.0), clear(c, 0.0), clear(c, 0.9), clear(c, 0.9)]);
        pn.glow(x, SHORE, 14.0, clear(c, 0.6));
        pn.circle(x, SHORE, 3.4, c);
    }
    if r.hovered() || r.dragged() {
        let text = format!("{} behind, {}", DEFS[PLACE as usize].text(now, DEFS), DEFS[PITCH as usize].text(pn.v(PITCH), DEFS));
        let tx = x.clamp(90.0, W - 90.0);
        pn.fill(tx - 70.0, SHORE + 12.0, 140.0, 20.0, 10.0, clear(NIGHT, 0.75));
        pn.text(tx, SHORE + 22.0, 11.0, Al::Mid, rgb(0xe9f1ee), &text);
    }
}

/// Any four corners with a colour in each: left top, right top, left bottom, right bottom.
fn four(p: &Painter, at: [Pos2; 4], c: [Color32; 4]) {
    let mut m = Mesh::default();
    m.vertices.extend(at.into_iter().zip(c).map(|(pos, color)| Vertex { pos, uv: WHITE_UV, color }));
    m.indices = vec![0, 1, 2, 2, 1, 3];
    p.add(Shape::mesh(m));
}

/// Below the picture one looks into the lake, where it gets darker.
fn water(pn: &Panel) {
    down(&pn.p, pn.rect(0.0, END, W, 730.0 - END), rgb(0x0f2430), rgb(0x081319));
}

/// A pane of frosted glass.
fn pane(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 3.0, w, h, 14.0, Color32::from_black_alpha(60));
    pn.grad(x, y, w, h, 14.0, rgb(0x1d3b4a), rgb(0x132a36));
    pn.frame(x, y, w, h, 14.0, 1.0, clear(rgb(0xbfe3e6), 0.20));
    pn.line((x + 16.0, y + 1.2), (x + w - 16.0, y + 1.2), 1.0, clear(Color32::WHITE, 0.22));
    pn.title(x + 16.0, y + 19.0, 15.0, Al::Left, LANTERN, name);
}

/// A small word that can be pushed.
fn word(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, lit: bool) -> bool {
    let r = pn.touch(("word", name, x as i32, y as i32), pn.rect(x, y, w, 18.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let c = if lit { LANTERN } else { clear(rgb(0xbfe3e6), if r.hovered() { 0.34 } else { 0.15 }) };
    pn.fill(x, y, w, 18.0, 9.0, c);
    pn.text(x + w / 2.0, y + 9.0, 10.5, Al::Mid, if lit { rgb(0x20180a) } else { rgb(0xdfeceb) }, name);
    r.clicked()
}

fn grains(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Grains");
    pn.switch_named(GRAINS, x + 80.0, y + 19.0, "On");
    let air = (0..GRAINS_MOST).filter(|k| pn.probe(show::GRAINS + 4 * k + 2) != 0.0).count();
    pn.text(x + 146.0, y + 19.0, 11.0, Al::Left, pn.th.dim, &format!("{air} in the air"));
    pn.text(x + w - 128.0, y + 19.0, 11.0, Al::Right, pn.th.dim, "In time with the beat");
    pn.pick_bare(BEAT, x + w - 118.0, y + 8.0, 102.0);
    let all = [SIZE, COUNT, STRAY, UNEVEN, SOFT, BACK, SPREAD];
    for (k, p) in all.into_iter().enumerate() {
        let big = k < 3;
        pn.knob(p, x + 50.0 + 79.5 * k as f32, y + 76.0, if big { 26.0 } else { 21.0 });
    }
}

fn place(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Where they read");
    pn.knob(PLACE, x + 46.0, y + 76.0, 23.0);
    pn.knob(PACE, x + 118.0, y + 76.0, 23.0);
    pn.pick(PLACE_BEAT, x + 168.0, y + 52.0, 108.0);
    pn.pick(GRAB, x + 168.0, y + 98.0, 108.0);
}

fn out(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Out");
    let kb = pn.probe(show::BYTES) / 1000.0;
    pn.text(x + w - 16.0, y + 19.0, 11.0, Al::Right, pn.th.dim, &format!("remembers {:.1} s in {kb:.0} kB", pn.probe(show::SECONDS)));
    pn.knob(MIX, x + 52.0, y + 78.0, 30.0);
    pn.knob(LEVEL, x + 122.0, y + 80.0, 20.0);
    pn.knob(WIDE, x + 184.0, y + 80.0, 20.0);
    pn.knob(DUCK, x + 246.0, y + 80.0, 20.0);
    let duck = 1.0 - pn.probe(show::DUCK);
    if duck > 0.02 {
        draw::arc(&pn.p, pn.at(x + 246.0, y + 80.0), 27.0, 0.375, 0.375 + 0.75 * duck, 2.0, ROSE);
    }
}

const SETS: [(&str, &[(i32, f32)]); 6] = [
    ("Octaves", &[(-12, 0.6), (12, 1.0), (24, 0.5)]),
    ("Fifths", &[(7, 1.0), (12, 0.6), (19, 0.6)]),
    ("Major", &[(4, 0.8), (7, 1.0), (12, 1.0), (16, 0.6), (19, 0.5)]),
    ("Minor", &[(3, 0.8), (7, 1.0), (12, 1.0), (15, 0.6), (19, 0.5)]),
    ("Fives", &[(2, 0.6), (4, 0.6), (7, 1.0), (9, 0.6), (12, 1.0), (14, 0.5), (16, 0.5), (19, 0.5)]),
    ("Odd", &[(-11, 0.5), (1, 0.6), (6, 1.0), (13, 0.7), (18, 0.6)]),
];

fn pitch(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Heights");
    pn.text(x + w - 16.0, y + 19.0, 11.0, Al::Right, pn.th.dim, "draw where grains may jump");
    let (bx, by, bw, bh) = (x + 14.0, y + 36.0, w - 28.0, 46.0);
    pn.fill(bx, by, bw, bh + 16.0, 6.0, rgb(0x0a1a23));
    let data = pn.shared.array(HEIGHTS).unwrap_or_else(first_heights);
    let step = bw / COUNT_HEIGHTS as f32;
    for k in 0..COUNT_HEIGHTS {
        let note = k as i32 + LOWEST;
        let kx = bx + k as f32 * step;
        // Octaves and fifths are marked, so that one finds the way.
        let mark = match note.rem_euclid(12) {
            0 => 0.22,
            7 => 0.12,
            _ => 0.055,
        };
        pn.fill(kx + 1.0, by + 4.0, step - 2.0, bh - 4.0, 2.0, clear(rgb(0xbfe3e6), mark));
        let v = data.get(k).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        if v > 0.0 {
            let high = (bh - 4.0) * v;
            pn.fill(kx + 1.0, by + bh - high, step - 2.0, high, 2.0, LANTERN);
        }
        if note % 12 == 0 {
            let name = if note == 0 { "0".to_owned() } else { format!("{note:+}") };
            let (tx, side) = match k {
                0 => (kx + 2.0, Al::Left),
                k if k + 1 == COUNT_HEIGHTS => (kx + step - 2.0, Al::Right),
                _ => (kx + step / 2.0, Al::Mid),
            };
            pn.text(tx, by + bh + 8.0, 10.0, side, pn.th.dim, &name);
        }
    }
    let r = pn.touch("heights", pn.rect(bx, by, bw, bh + 4.0), Sense::click_and_drag());
    if (r.dragged() || r.is_pointer_button_down_on())
        && let Some(at) = r.interact_pointer_pos()
    {
        let q = at - pn.origin;
        let k = ((q.x - bx) / step).clamp(0.0, COUNT_HEIGHTS as f32 - 1.0) as usize;
        let v = 1.0 - ((q.y - by - 4.0) / (bh - 4.0)).clamp(0.0, 1.0);
        pn.shared.edit(HEIGHTS, k, if v < 0.08 { 0.0 } else { v }, first_heights);
        pn.mem.touched = true;
    }
    for (k, (name, set)) in SETS.into_iter().enumerate() {
        let bw = 46.0;
        if word(pn, name, x + 14.0 + k as f32 * (bw + 3.6), y + 104.0, bw, data == heights(set)) {
            pn.shared.set_array(HEIGHTS, heights(set));
            pn.mem.touched = true;
        }
    }
    pn.knob(PITCH, x + 62.0, y + 148.0, 18.0);
    pn.knob(DRIFT, x + 160.0, y + 148.0, 18.0);
    pn.knob(OTHER, x + 258.0, y + 148.0, 18.0);
}

fn freeze(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Freeze");
    let on = pn.on(FREEZE);
    if word(pn, if on { "Let go" } else { "Hold it" }, x + 78.0, y + 10.0, 62.0, on) {
        pn.set_norm(FREEZE as usize, !on as u8 as f32);
    }
    pn.text(x + w - 116.0, y + 19.0, 11.0, Al::Right, pn.th.dim, "Catches");
    pn.pick_bare(WHEN, x + w - 110.0, y + 8.0, 96.0);
    // Sixteen moons: full ones freeze.
    let ice = pn.shared.array(ICE).unwrap_or_else(first_ice);
    let itself = pn.on(RHYTHM);
    let now = pn.probe(show::STEP);
    let step = (w - 28.0) / COUNT_ICE as f32;
    for k in 0..COUNT_ICE {
        let (cx, cy) = (x + 14.0 + step * (k as f32 + 0.5), y + 54.0);
        let full = ice.get(k).copied().unwrap_or(0.0) > 0.5;
        let r = pn
            .touch(("moon", k), pn.rect(cx - step / 2.0, cy - 12.0, step, 24.0), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let light = if itself { 1.0 } else { 0.45 };
        pn.circle(cx, cy, 7.4, rgb(0x0a1a23));
        if full {
            pn.glow(cx, cy, 15.0, clear(FROST, 0.35 * light));
            pn.circle(cx, cy, 6.6, clear(FROST, 0.35 + 0.65 * light));
        } else {
            // A thin crescent.
            pn.circle(cx, cy, 6.6, clear(FROST, 0.30 * light));
            pn.circle(cx + 2.4, cy - 0.6, 5.9, rgb(0x0f222d));
        }
        if itself && now as usize == k && now >= 0.0 {
            pn.ring(cx, cy, 8.8, 1.6, LANTERN);
        }
        if k % 4 == 0 {
            pn.circle(cx, cy + 14.0, 1.4, pn.th.dim);
        }
        if r.clicked() {
            pn.shared.edit(ICE, k, !full as u8 as f32, first_ice);
            pn.mem.touched = true;
        }
    }
    pn.switch_named(RHYTHM, x + 16.0, y + 90.0, "By itself, in steps of");
    pn.pick_bare(STEP, x + 186.0, y + 79.0, 70.0);
    pn.knob(PIECE, x + 52.0, y + 140.0, 18.0);
    pn.knob(WALK, x + 126.0, y + 140.0, 18.0);
    pn.pick(KEYS, x + 180.0, y + 134.0, 130.0);
}

fn mist(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Blur");
    pn.knob(BLUR, x + 58.0, y + 66.0, 27.0);
    pn.knob(TIME, x + 152.0, y + 66.0, 27.0);
    pn.knob(MELT, x + 58.0, y + 144.0, 19.0);
    pn.knob(GLASS, x + 152.0, y + 144.0, 19.0);
    let _ = (w, h);
}

fn valley(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h, "Valley and return");
    for (k, p) in [VALLEY, ROOM, ECHO, LIGHT].into_iter().enumerate() {
        pn.knob(p, x + 44.0 + 68.0 * k as f32, y + 62.0, 19.0);
    }
    pn.line((x + 16.0, y + 106.0), (x + w - 16.0, y + 106.0), 1.0, clear(rgb(0xbfe3e6), 0.14));
    pn.knob(FEED, x + 62.0, y + 143.0, 22.0);
    pn.knob(LOW, x + 146.0, y + 145.0, 18.0);
    pn.knob(HIGH, x + 230.0, y + 145.0, 18.0);
}

//! The face of Rotorwright: a walnut cabinet that is cut open, the floor plan with the
//! microphones to drag around, and the half-moon lever that every organ player knows.

use super::P::*;
use super::cabinets::{CABS, Cab};
use super::{P, SPEEDS};
use std::f32::consts::TAU;
use wright_core::face::draw::{disc, surface};
use wright_core::face::*;

const BRASS: Color32 = rgb(0xd9a441);
const PALE: Color32 = rgb(0xf3e3c3);
const DARK: Color32 = rgb(0x150c08);

pub fn draw(pn: &mut Panel) {
    let cab = &CABS[pn.pick_of(CAB).min(CABS.len() - 1)];
    // The table it stands on: fine grain, half covered, so that it stays calm.
    let room = pn.rect(0.0, 0.0, 1120.0, 640.0);
    surface(&pn.p, room, Surface::Wood, pn.th.back, 0.55);
    pn.fill(0.0, 0.0, 1120.0, 640.0, 0.0, clear(pn.th.back, 0.62));
    cabinet(pn, 16.0, 12.0, 330.0, 482.0, cab);
    plan(pn, 360.0, 12.0, 372.0, 320.0, cab);
    speed(pn, 746.0, 12.0, 358.0, 320.0);
    box_of(pn, 360.0, 344.0, 372.0, 150.0, cab);
    amplifier(pn, 746.0, 344.0, 358.0, 150.0);
    lower(pn, 16.0, 506.0, 122.0);
}

/// A brass-edged plate of darker wood.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 3.0, w, h, 4.0, Color32::from_black_alpha(90));
    pn.grad(x, y, w, h, 4.0, rgb(0x3a2116), rgb(0x2b170f));
    pn.frame(x, y, w, h, 4.0, 1.4, clear(BRASS, 0.55));
    pn.frame(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 3.0, 1.0, Color32::from_black_alpha(110));
    if !name.is_empty() {
        pn.write(Face::Serif, x + 14.0, y + 17.0, 14.0, Al::Left, BRASS, name);
    }
}

fn dial(pn: &mut Panel, p: P, x: f32, y: f32, r: f32, name: &str) {
    let cap = pn.th.cap;
    let (_, near) = pn.bare_knob(Knob::Wood, cap, p as usize, x, y, r);
    if near {
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(x, y + r + 13.0, 11.5, Al::Mid, BRASS, &text);
    } else {
        pn.text(x, y + r + 13.0, 11.5, Al::Mid, PALE, name);
    }
}

// ---------------------------------------------------------------------------------------------
// The cabinet

fn cabinet(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    let on = pn.on(ROTOR);
    // The body: walnut boards with the front taken off.
    pn.fill(x + 3.0, y + 6.0, w, h, 6.0, Color32::from_black_alpha(120));
    let wood = rgb(cab.skin.0);
    pn.fill(x, y, w, h, 5.0, wood);
    surface(&pn.p, pn.rect(x, y, w, h), [Surface::Wood, Surface::Tolex, Surface::Brushed][cab.skin.1 as usize % 3], wood, 1.4);
    pn.grad(x, y, w, 10.0, 4.0, Color32::from_white_alpha(38), Color32::from_white_alpha(0));
    pn.fill(x - 4.0, y - 3.0, w + 8.0, 9.0, 3.0, shade(wood, 0.07));
    pn.line((x - 2.0, y - 2.0), (x + w + 2.0, y - 2.0), 1.0, Color32::from_white_alpha(60));
    let (ix, iw) = (x + 16.0, w - 32.0);
    let clip = pn.p.clip_rect();
    let light = 0.35 + 0.65 * pn.probe(6).min(1.0);
    // Three rooms: horn, speaker, drum.
    let rooms = [(y + 18.0, 150.0), (y + 180.0, 122.0), (y + 314.0, 152.0)];
    for (k, (ry, rh)) in rooms.into_iter().enumerate() {
        pn.grad(ix, ry, iw, rh, 2.0, rgb(0x120a06), rgb(0x2b170d));
        pn.p.set_clip_rect(pn.rect(ix, ry, iw, rh));
        pn.glow(ix + iw / 2.0, ry + rh * 0.55, 190.0, clear(rgb(0xc9803a), if on { 0.16 + 0.16 * light } else { 0.07 }));
        // The back wall has slots.
        if k != 1 {
            for j in 0..5 {
                let sy = ry + 14.0 + (rh - 34.0) * j as f32 / 4.0;
                pn.fill(ix + 18.0, sy, iw - 36.0, 5.0, 2.0, Color32::from_black_alpha(130));
                pn.line((ix + 18.0, sy + 5.5), (ix + iw - 18.0, sy + 5.5), 1.0, clear(rgb(0xb0743c), 0.25));
            }
        }
        match k {
            0 => {
                if cab.horn {
                    horn(pn, ix + iw / 2.0, ry + 62.0, pn.probe(0), pn.on(CONE), cab.arm.0);
                } else {
                    pn.write(Face::Serif, ix + iw / 2.0, ry + rh / 2.0, 13.0, Al::Mid, clear(PALE, 0.35), "no horn in this one");
                }
            }
            1 => speaker(pn, ix, ry, iw, rh, cab),
            _ if cab.blades > 1.5 => paddles(pn, ix + iw / 2.0, ry + 14.0, pn.probe(1), cab.blades as usize),
            _ => drum(pn, ix + iw / 2.0, ry + 10.0, pn.probe(1), cab),
        }
        pn.p.set_clip_rect(clip);
        pn.frame(ix, ry, iw, rh, 2.0, 1.5, Color32::from_black_alpha(160));
        pn.line((ix, ry + rh), (ix + iw, ry + rh), 1.0, clear(rgb(0xd89a5a), 0.5));
    }
    // Saw marks where the front was.
    for (dx, a) in [(8.0, 0.35), (w - 8.0, 0.35)] {
        for j in 0..24 {
            let sy = y + 20.0 + j as f32 * (h - 40.0) / 24.0;
            pn.line((x + dx - 4.0, sy), (x + dx + 4.0, sy + 6.0), 1.0, clear(rgb(0xe8b77a), a * 0.4));
        }
    }
    let lamp = if on { 1.0 } else { 0.0 };
    let r = pn.touch("rotor on", pn.rect(x + w - 44.0, y + h - 14.0, 40.0, 13.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        pn.set(ROTOR, 1.0 - lamp);
    }
    pn.text(x + w - 26.0, y + h - 7.5, 10.0, Al::Right, clear(PALE, 0.8), "rotor");
    pn.led(x + w - 14.0, y + h - 7.5, 3.5, rgb(0xff5a30), lamp);
    // Turns per minute, on small brass signs.
    for (ry, k) in [(y + 152.0, 2), (y + 450.0, 3)] {
        if k == 2 && !cab.horn {
            continue;
        }
        pn.grad(ix + 6.0, ry - 2.0, 62.0, 15.0, 2.0, shade(BRASS, 0.05), shade(BRASS, -0.2));
        pn.write(Face::Mono, ix + 37.0, ry + 5.5, 10.0, Al::Mid, DARK, &format!("{:.0} rpm", pn.probe(k).abs()));
    }
}

/// The horn with its two bells, of which one is only there for balance.
fn horn(pn: &Panel, cx: f32, cy: f32, place: f32, cones: bool, arm: f32) {
    let long = 96.0 * (arm / 0.17).clamp(0.55, 1.35);
    // Shaft, pulley and belt.
    pn.grad(cx - 4.0, cy, 8.0, 96.0, 0.0, rgb(0x8d8a84), rgb(0x55524d));
    pn.grad(cx - 34.0, cy + 58.0, 68.0, 11.0, 3.0, rgb(0xa08a62), rgb(0x5a4a30));
    pn.line((cx - 34.0, cy + 61.0), (cx - 118.0, cy + 63.0), 1.6, rgb(0x1c1512));
    pn.line((cx - 34.0, cy + 66.0), (cx - 118.0, cy + 67.0), 1.6, rgb(0x1c1512));
    motor(pn, cx - 118.0, cy + 65.0);
    let (s, c) = (place * TAU).sin_cos();
    // Seen from the front and a little from above: right is s, towards us is c.
    let bells = if c > 0.0 { [(-1.0, true), (1.0, false)] } else { [(1.0, false), (-1.0, true)] };
    for (side, dummy) in bells {
        let (dx, dz) = (side * s, side * c);
        let body = if dummy { rgb(0x6d665c) } else { rgb(0x2a2724) };
        let shine = 0.10 + 0.10 * dz;
        let (ex, ey) = (cx + dx * long, cy + dz * 13.0);
        let wide = 25.0 * (1.0 + 0.22 * dz);
        // The way across the bell as one sees it.
        let flat = (0.22 + 0.78 * dz.abs()).min(1.0);
        // Seen from the end there is nothing of its side.
        let n = if (dx * long).abs() > 4.0 { 9 } else { 0 };
        for k in 0..n {
            let t0 = k as f32 / n as f32;
            let t1 = (k + 1) as f32 / n as f32;
            let r = |t: f32| 5.0 + (wide - 5.0) * t * t;
            let q = |t: f32, up: f32| (cx + dx * long * t, cy + dz * 13.0 * t + up * r(t));
            pn.shape(&[q(t0, -1.0), q(t1, -1.0), q(t1, 1.0), q(t0, 1.0)], shade(body, shine * (0.4 + t0)));
            pn.line(q(t0, -0.55), q(t1, -0.55), 1.4, Color32::from_white_alpha((36.0 * (1.0 - 0.5 * t0)) as u8));
        }
        // The mouth is an ellipse.
        let mouth = |r: f32| -> Vec<(f32, f32)> {
            (0..28)
                .map(|k| {
                    let a = k as f32 / 28.0 * TAU;
                    (ex + a.cos() * r * flat, ey + a.sin() * r)
                })
                .collect()
        };
        if dz > -0.15 {
            pn.shape(&mouth(wide), shade(body, 0.16));
            pn.shape(&mouth(wide - 2.5), if dummy { rgb(0x4d483f) } else { rgb(0x0b0908) });
            if cones && !dummy {
                pn.shape(&mouth(wide * 0.52), rgb(0xb8b1a2));
                pn.shape(&mouth(wide * 0.36), rgb(0x8d8778));
            }
            if !dummy {
                pn.glow(ex, ey, 26.0, clear(rgb(0xffb050), 0.35 * pn.probe(6).min(1.0)));
            }
        } else {
            pn.shape(&mouth(wide), shade(body, 0.05));
        }
    }
    pn.circle(cx, cy, 9.0, rgb(0x3a3632));
    pn.circle(cx - 2.0, cy - 2.5, 3.0, Color32::from_white_alpha(60));
}

fn motor(pn: &Panel, x: f32, y: f32) {
    pn.grad(x - 13.0, y - 5.0, 26.0, 30.0, 3.0, rgb(0x7a766e), rgb(0x3b3833));
    pn.fill(x - 9.0, y - 11.0, 18.0, 7.0, 1.0, rgb(0xa08a62));
    for k in 0..4 {
        pn.line((x - 11.0, y + 3.0 + 5.0 * k as f32), (x + 11.0, y + 3.0 + 5.0 * k as f32), 1.0, Color32::from_black_alpha(90));
    }
}

/// Driver, the speaker that looks down, and the amplifier next to it.
fn speaker(pn: &Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    let cx = x + w / 2.0;
    let shake = if pn.on(ROTOR) { (pn.time as f32 * 61.0).sin() * 1.6 * pn.probe(5).min(1.0) } else { 0.0 };
    if cab.horn {
        pn.grad(cx - 22.0, y, 44.0, 20.0, 3.0, rgb(0x6a675f), rgb(0x34322e));
        pn.grad(cx - 15.0, y + 20.0, 30.0, 9.0, 2.0, rgb(0x45423d), rgb(0x262421));
    }
    let top = y + 46.0;
    pn.grad(cx - 30.0, top - 12.0, 60.0, 20.0, 3.0, rgb(0x5f5c55), rgb(0x2f2d2a));
    pn.shape(&[(cx - 24.0, top + 8.0), (cx + 24.0, top + 8.0), (cx + 88.0, y + h - 12.0), (cx - 88.0, y + h - 12.0)], rgb(0x4a463f));
    pn.shape(
        &[
            (cx - 17.0, top + 16.0 + shake),
            (cx + 17.0, top + 16.0 + shake),
            (cx + 78.0, y + h - 14.0 + shake * 0.4),
            (cx - 78.0, y + h - 14.0 + shake * 0.4),
        ],
        rgb(0x1d1916),
    );
    for k in 1..5 {
        let t = k as f32 / 5.0;
        let (a, b) = (17.0 + 61.0 * t, top + 16.0 + (y + h - 14.0 - top - 16.0) * t);
        pn.line((cx - a, b + shake * (1.0 - 0.6 * t)), (cx + a, b + shake * (1.0 - 0.6 * t)), 1.0, Color32::from_white_alpha(16));
    }
    pn.fill(cx - 94.0, y + h - 13.0, 188.0, 6.0, 1.0, rgb(0x6d6a63));
    // Valves that glow with the drive.
    let hot = (pn.probe(5) * (1.0 + pn.v(PUSH) / 14.0)).clamp(0.0, 1.0);
    for (k, big) in [(0, true), (1, true), (2, false)] {
        let (vx, tall) = (x + w - 72.0 + 25.0 * k as f32, if big { 40.0 } else { 27.0 });
        let vy = y + 58.0 - tall;
        pn.glow(vx, vy + tall * 0.6, 24.0, clear(rgb(0xff8a30), 0.25 + 0.6 * hot));
        pn.fill(vx - 8.0, vy, 16.0, tall, 7.0, Color32::from_rgba_unmultiplied(255, 220, 180, 40));
        pn.fill(vx - 3.5, vy + 10.0, 7.0, tall - 16.0, 1.0, rgb(0x5a554d));
        pn.line((vx, vy + 12.0), (vx, vy + tall - 8.0), 2.0, between(rgb(0xb8501c), rgb(0xffd890), hot));
        pn.line((vx - 5.5, vy + 6.0), (vx - 5.5, vy + tall - 6.0), 1.0, Color32::from_white_alpha(80));
        pn.fill(vx - 9.0, vy + tall - 2.0, 18.0, 6.0, 1.0, rgb(0x1b1613));
    }
    pn.fill(x + w - 88.0, y + 62.0, 76.0, 9.0, 1.0, rgb(0x77736a));
}

/// A fan has no drum: upright blades go round, and the sound comes through between them.
fn paddles(pn: &Panel, cx: f32, y: f32, place: f32, blades: usize) {
    let mut all: Vec<(f32, f32)> = (0..blades)
        .map(|k| {
            let a = (place + k as f32 / blades as f32) * TAU;
            (a.sin(), a.cos())
        })
        .collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    pn.ring(cx, y + 116.0, 9.0, 3.0, rgb(0x55524d));
    pn.grad(cx - 3.0, y, 6.0, 132.0, 0.0, rgb(0x8d8a84), rgb(0x55524d));
    for (s, c) in all {
        let (far, lift) = (cx + s * 96.0, c * 12.0);
        let near = cx + s * 10.0;
        let light = 0.10 + 0.16 * c;
        pn.shape(
            &[(near, y + 14.0 + lift * 0.1), (far, y + 8.0 + lift), (far, y + 96.0 + lift), (near, y + 90.0 + lift * 0.1)],
            shade(rgb(0x8f9a94), light),
        );
        pn.line((far, y + 8.0 + lift), (far, y + 96.0 + lift), 2.0, shade(rgb(0xb9c4bd), light));
    }
    pn.grad(cx - 9.0, y + 6.0, 18.0, 90.0, 4.0, rgb(0x6d6a63), rgb(0x3a3733));
    pn.line((cx - 9.0, y + 112.0), (cx - 132.0, y + 116.0), 1.6, rgb(0x1c1512));
    motor(pn, cx - 132.0, y + 112.0);
}

fn drum(pn: &Panel, cx: f32, y: f32, place: f32, cab: &Cab) {
    let (rx, ry, tall) = (92.0 * (cab.arm.1 / 0.13).clamp(0.62, 1.25), 14.0, 96.0);
    let oval = |yy: f32, r: f32| -> Vec<(f32, f32)> {
        (0..36)
            .map(|k| {
                let a = k as f32 / 36.0 * TAU;
                (cx + a.cos() * rx * r, yy + a.sin() * ry * r)
            })
            .collect()
    };
    pn.shape(&oval(y + tall + 6.0, 1.06), Color32::from_black_alpha(120));
    pn.shape(&oval(y + tall, 1.0), rgb(0x3d342b));
    // The mantle in strips, so that the light and the opening go round.
    let n = 40;
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32 * 0.5, (k + 1) as f32 / n as f32 * 0.5);
        // 0 is left, 0.25 in front, 0.5 right.
        let at = |t: f32| (cx - (t * TAU).cos() * rx, (t * TAU).sin() * ry);
        let ((x0, d0), (x1, d1)) = (at(a), at(b));
        let mid = 0.5 * (a + b);
        let blades = cab.blades.max(1.0);
        // The place of the opening as seen from the front.
        let turn = ((mid - 0.25 + place) * blades + 0.5).rem_euclid(1.0) - 0.5;
        let open = turn.abs() < 0.13 * if blades > 1.5 { 1.6 } else { 1.0 };
        let light = 0.30 * (mid * TAU).sin() - 0.18 + 0.05 * ((mid - place) * 60.0).sin();
        let c = shade(rgb(0x8a7660), light);
        pn.shape(&[(x0, y + d0), (x1, y + d1), (x1, y + tall + d1), (x0, y + tall + d0)], c);
        if open {
            pn.shape(
                &[(x0, y + 22.0 + d0), (x1, y + 22.0 + d1), (x1, y + tall - 12.0 + d1), (x0, y + tall - 12.0 + d0)],
                shade(rgb(0x0e0a07), 0.10 * (turn / 0.13).abs()),
            );
        }
    }
    pn.shape(&oval(y, 1.0), rgb(0xa08a70));
    pn.shape(&oval(y, 0.80), rgb(0x1a120c));
    pn.grad(cx - 3.5, y + tall + 8.0, 7.0, 30.0, 0.0, rgb(0x8d8a84), rgb(0x55524d));
    pn.line((cx - rx, y + tall - 6.0), (cx - 132.0, y + tall + 6.0), 1.6, rgb(0x1c1512));
    pn.line((cx - rx + 6.0, y + tall + 3.0), (cx - 132.0, y + tall + 10.0), 1.6, rgb(0x1c1512));
    motor(pn, cx - 132.0, y + tall + 10.0);
}

// ---------------------------------------------------------------------------------------------
// The floor plan

fn plan(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    plate(pn, x, y, w, h, "Microphones");
    pn.pick_bare(MIC, x + 118.0, y + 7.0, 102.0);
    pn.text(x + w - 14.0, y + 17.0, 11.0, Al::Right, pn.th.dim, "drag them around");
    let (gx, gy, gw, gh) = (x + 10.0, y + 34.0, w - 20.0, h - 98.0);
    pn.fill(gx, gy, gw, gh, 2.0, rgb(0x1a0f0a));
    let (cx, cy) = (gx + gw / 2.0, gy + gh * 0.40);
    // Distance on a scale that opens near the cabinet.
    let to = |d: f32| 34.0 + 74.0 * (d / 0.3).ln() / 10f32.ln();
    let clip = pn.p.clip_rect();
    pn.p.set_clip_rect(pn.rect(gx, gy, gw, gh));
    for (d, name) in [(0.3, ""), (0.5, "0.5 m"), (1.0, "1 m"), (2.0, "2 m"), (3.0, "3 m")] {
        pn.ring(cx, cy, to(d), 1.0, clear(PALE, 0.13));
        if !name.is_empty() {
            pn.text(cx + 3.0, cy + to(d) + 6.0, 9.0, Al::Left, clear(PALE, 0.4), name);
        }
    }
    // The cabinet from above, its doors, and what leaves the mouths.
    let k = 26.0 / 0.36;
    let (bw, bh) = ((cab.half.0 * k).clamp(16.0, 34.0), (cab.half.1 * k).clamp(14.0, 30.0));
    let level = pn.probe(6).min(1.0);
    let on = pn.on(ROTOR);
    for (mouth, c) in [(1usize, rgb(0xd8583a)), (0, BRASS)] {
        if (mouth == 0 && !cab.horn) || !on {
            continue;
        }
        let place = pn.probe(mouth);
        let (s, q) = (place * TAU).sin_cos();
        // A fan of light where it looks.
        for j in 0..6 {
            let far = 20.0 + 22.0 * j as f32;
            let open = 0.34;
            let edge = |a: f32, r: f32| {
                let (s, q) = (place * TAU + a).sin_cos();
                (cx + s * r, cy + q * r)
            };
            pn.shape(
                &[
                    edge(-open, far),
                    edge(0.0, far * 1.04),
                    edge(open, far),
                    edge(open, far + 22.0),
                    edge(0.0, (far + 22.0) * 1.04),
                    edge(-open, far + 22.0),
                ],
                clear(c, (0.05 + 0.22 * level) * (1.0 - j as f32 / 6.0)),
            );
        }
        pn.line((cx, cy), (cx + s * 18.0, cy + q * 18.0), 4.0, c);
    }
    pn.frame(cx - bw, cy - bh, 2.0 * bw, 2.0 * bh, 2.0, 3.0, rgb(0x8a5430));
    let gap = bw * pn.v(DOORS);
    pn.line((cx - gap, cy + bh - 1.5), (cx + gap, cy + bh - 1.5), 4.0, rgb(0x1a0f0a));
    pn.circle(cx, cy, 3.0, PALE);
    pn.text(cx, gy + gh - 8.0, 9.5, Al::Mid, clear(PALE, 0.5), "front");
    let mics: [(P, P, &str, Color32); 4] =
        [(D1_A, D1_D, "L", rgb(0xd8583a)), (D2_A, D2_D, "R", rgb(0xd8583a)), (H1_A, H1_D, "L", BRASS), (H2_A, H2_D, "R", BRASS)];
    for (k, (a, d, name, c)) in mics.into_iter().enumerate() {
        if k > 1 && !cab.horn {
            continue;
        }
        let far = to(pn.v(d));
        let (s, q) = (pn.v(a) / 360.0 * TAU).sin_cos();
        let (mx, my) = (cx + s * far, cy + q * far);
        let r = pn.touch(("mic", k), pn.rect(mx - 11.0, my - 11.0, 22.0, 22.0), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
        if r.dragged()
            && let Some(at) = r.interact_pointer_pos()
        {
            let at = at - pn.origin;
            let (dx, dy) = (at.x - cx, at.y - cy);
            pn.set(a, (dx.atan2(dy) / TAU * 360.0).clamp(-180.0, 180.0));
            pn.set(d, (0.3 * 10f32.powf((dx.hypot(dy) - 34.0) / 74.0)).clamp(0.3, 3.0));
        }
        let held = r.hovered() || r.dragged();
        // Body towards the outside, basket towards the cabinet.
        pn.line((mx, my), (mx + s * 17.0, my + q * 17.0), 5.0, rgb(0x6d6a63));
        pn.circle(mx, my, if held { 10.0 } else { 8.5 }, shade(c, if held { 0.2 } else { 0.0 }));
        pn.ring(mx, my, if held { 10.0 } else { 8.5 }, 1.2, DARK);
        pn.write(Face::Serif, mx, my, 11.0, Al::Mid, DARK, name);
        if held {
            let text = format!("{:.2} m, {:.0}°", pn.v(d), pn.v(a));
            pn.fill(gx + 6.0, gy + 6.0, 92.0, 17.0, 2.0, DARK);
            pn.text(gx + 52.0, gy + 14.5, 10.5, Al::Mid, c, &text);
        }
    }
    pn.p.set_clip_rect(clip);
    pn.circle(gx + gw - 52.0, gy + 12.0, 4.0, BRASS);
    pn.text(gx + gw - 44.0, gy + 12.0, 10.0, Al::Left, clear(PALE, 0.7), "horn");
    pn.circle(gx + gw - 52.0, gy + 27.0, 4.0, rgb(0xd8583a));
    pn.text(gx + gw - 44.0, gy + 27.0, 10.0, Al::Left, clear(PALE, 0.7), "drum");
    for (k, (p, name)) in [(SPREAD, "Width"), (ROOM, "Room"), (ROOM_SIZE, "Room size"), (MOTOR, "Motor, wind")].into_iter().enumerate() {
        dial(pn, p, x + 50.0 + 90.0 * k as f32, y + h - 38.0, 15.0, name);
    }
}

// ---------------------------------------------------------------------------------------------
// The lever and the motors

fn speed(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Speed");
    pn.pick_bare(HAND, x + w - 126.0, y + 7.0, 114.0);
    // The half moon.
    let (cx, cy, r) = (x + 104.0, y + 116.0, 66.0);
    let moon: Vec<(f32, f32)> = (0..=36)
        .map(|k| {
            let a = std::f32::consts::PI + k as f32 / 36.0 * std::f32::consts::PI;
            (cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect();
    let mut plate_: Vec<(f32, f32)> = moon.clone();
    plate_.push((cx + r, cy + 12.0));
    plate_.push((cx - r, cy + 12.0));
    pn.shape(&plate_.iter().map(|q| (q.0 + 1.5, q.1 + 3.0)).collect::<Vec<_>>(), Color32::from_black_alpha(120));
    pn.shape(&plate_, rgb(0xb98a35));
    pn.shape(
        &moon
            .iter()
            .map(|q| (cx + (q.0 - cx) * 0.94, cy + (q.1 - cy) * 0.94))
            .chain([(cx + r * 0.94, cy + 9.0), (cx - r * 0.94, cy + 9.0)])
            .collect::<Vec<_>>(),
        rgb(0x20130c),
    );
    let live = pn.probe(4);
    for (k, name) in SPEEDS.iter().enumerate() {
        let a = -std::f32::consts::FRAC_PI_2 + (k as f32 - 1.0) * 0.95;
        let (tx, ty) = (cx + a.cos() * r * 0.73, cy + a.sin() * r * 0.73);
        let hit =
            pn.touch(("speed", k), pn.rect(tx - 24.0, ty - 18.0, 48.0, 40.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if hit.clicked() {
            pn.set(SPEED, k as f32);
        }
        let here = (live - k as f32).abs() < 0.5;
        pn.write(
            Face::Serif,
            tx,
            ty - if k == 1 { 6.0 } else { 0.0 },
            13.0,
            Al::Mid,
            if here {
                BRASS
            } else if hit.hovered() {
                PALE
            } else {
                clear(PALE, 0.55)
            },
            name,
        );
    }
    // The lever stands where the rotor is asked to be.
    let a = -std::f32::consts::FRAC_PI_2 + (live - 1.0) * 0.95;
    let (s, q) = (a.sin(), a.cos());
    pn.line((cx, cy + 1.0), (cx + q * 24.0, cy + s * 24.0), 9.0, rgb(0x151010));
    pn.line((cx, cy), (cx + q * 23.0, cy + s * 23.0), 6.0, rgb(0xd8cfbf));
    pn.circle(cx + q * 24.0, cy + s * 24.0, 7.0, rgb(0xefe6d3));
    pn.circle(cx + q * 24.0 - 2.0, cy + s * 24.0 - 2.0, 2.3, Color32::WHITE);
    let hub = pn.at(cx, cy);
    let k = pn.at(1.0, 0.0).x - pn.at(0.0, 0.0).x;
    disc(&pn.p, hub, 11.0 * k, |a, t| shade(BRASS, 0.35 * (a * TAU * 2.0).sin() * t));
    // Dials that show how fast both really turn.
    for (k, (name, c)) in [("horn", BRASS), ("drum", rgb(0xd8583a))].into_iter().enumerate() {
        let (mx, my) = (x + 226.0 + 80.0 * k as f32, y + 92.0);
        pn.circle(mx, my, 34.0, rgb(0xb98a35));
        pn.circle(mx, my, 31.0, rgb(0xf0e2bf));
        for j in 0..=8 {
            let a = (0.375 + 0.75 * j as f32 / 8.0) * TAU;
            pn.line(
                (mx + a.cos() * 27.0, my + a.sin() * 27.0),
                (mx + a.cos() * if j % 2 == 0 { 20.0 } else { 23.0 }, my + a.sin() * if j % 2 == 0 { 20.0 } else { 23.0 }),
                1.0,
                DARK,
            );
        }
        let rpm = pn.probe(2 + k).abs();
        let a = (0.375 + 0.75 * (rpm / 700.0).min(1.0)) * TAU;
        pn.line((mx - a.cos() * 6.0, my - a.sin() * 6.0), (mx + a.cos() * 24.0, my + a.sin() * 24.0), 1.8, rgb(0x8c2a14));
        pn.circle(mx, my, 3.5, DARK);
        pn.write(Face::Serif, mx, my + 18.0, 10.0, Al::Mid, rgb(0x4a3a22), &format!("{rpm:.0}"));
        pn.text(mx, my + 45.0, 11.0, Al::Mid, c, name);
    }
    let beat = pn.on(BEAT);
    for (row, (label, set)) in [
        ("Horn", [(H_SLOW, "Slow"), (H_FAST, "Fast"), (H_UP, "Up"), (H_DOWN, "Down")]),
        ("Drum", [(D_SLOW, "Slow"), (D_FAST, "Fast"), (D_UP, "Up"), (D_DOWN, "Down")]),
    ]
    .into_iter()
    .enumerate()
    {
        let ry = y + 163.0 + 51.0 * row as f32;
        pn.write(Face::Serif, x + 14.0, ry, 13.0, Al::Left, if row == 0 { BRASS } else { rgb(0xe0704f) }, label);
        for (k, (p, name)) in set.into_iter().enumerate() {
            dial(pn, p, x + 84.0 + 74.0 * k as f32, ry, 14.0, name);
        }
    }
    pn.line((x + 12.0, y + 252.0), (x + w - 12.0, y + 252.0), 1.0, clear(BRASS, 0.25));
    pn.switch_named(BEAT, x + 14.0, y + 270.0, "In beats");
    pn.switch_named(D_BACK, x + 14.0, y + 296.0, "Drum the other way");
    for (k, (p, name)) in [(BEAT_SLOW, "Slow turn"), (BEAT_FAST, "Fast turn")].into_iter().enumerate() {
        let px = x + 176.0 + 88.0 * k as f32;
        pn.text(px, y + 268.0, 11.0, Al::Left, if beat { PALE } else { clear(PALE, 0.4) }, name);
        pn.pick_bare(p, px, y + 280.0, 80.0);
    }
}

fn box_of(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    plate(pn, x, y, w, h, "Cabinet");
    pn.pick_bare(CAB, x + 88.0, y + 7.0, 150.0);
    pn.switch_named(CONE, x + 252.0, y + 18.0, "Horn cones");
    for (k, (p, name)) in
        [(DOPPLER, "Pitch"), (SWELL, "Volume"), (BEAM, "Colour"), (WALLS, "Walls"), (DOORS, "Doors")].into_iter().enumerate()
    {
        dial(pn, p, x + 42.0 + 72.0 * k as f32, y + 58.0, 16.0, name);
    }
    pn.slider(BALANCE, x + 16.0, y + 121.0, 220.0);
    let border = format!("{:.0} Hz", cab.cross * pn.v(CROSS));
    dial(pn, CROSS, x + 286.0, y + 116.0, 12.0, "");
    pn.text(x + 304.0, y + 110.0, 11.0, Al::Left, PALE, "Border");
    pn.text(x + 304.0, y + 124.0, 11.0, Al::Left, if cab.horn { BRASS } else { clear(PALE, 0.3) }, &border);
}

fn amplifier(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Amplifier");
    pn.pick_bare(AMP, x + 104.0, y + 7.0, 132.0);
    for (k, (p, name, r)) in
        [(IN, "Input", 17.0), (PUSH, "Drive", 24.0), (AMP_TONE, "Tone", 17.0), (BACK, "With level", 17.0)].into_iter().enumerate()
    {
        dial(pn, p, x + 48.0 + 88.0 * k as f32, y + 72.0, r, name);
    }
    pn.meter(x + 14.0, y + h - 20.0, w - 28.0, 6.0, pn.probe(5));
}

/// What stands in front of the rotor, and the way out.
fn lower(pn: &mut Panel, x: f32, y: f32, h: f32) {
    plate(pn, x, y, 206.0, h, "Scanner");
    pn.choice(SCAN, x + 10.0, y + 32.0, 186.0, 22.0);
    // The wheel of taps.
    let (cx, cy) = (x + 50.0, y + 88.0);
    let on = pn.pick_of(SCAN) > 0;
    let place = pn.probe(7) * TAU;
    pn.circle(cx, cy, 25.0, rgb(0x1a0f0a));
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let near =
            if on { (1.0 - ((a - place + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI).abs() * 1.4).max(0.0) } else { 0.0 };
        pn.circle(cx + a.cos() * 20.0, cy + a.sin() * 20.0, 2.6, between(rgb(0x5a4630), rgb(0xffd070), near));
    }
    pn.line((cx, cy), (cx + place.cos() * 15.0, cy + place.sin() * 15.0), 2.4, if on { BRASS } else { rgb(0x5a4630) });
    dial(pn, SCAN_RATE, x + 136.0, y + 82.0, 15.0, "Speed");

    let a = x + 218.0;
    plate(pn, a, y, 342.0, h, "Lamp phaser");
    pn.switch_named(VIBE, a + 116.0, y + 17.0, "on");
    pn.switch_named(V_ONLY, a + 172.0, y + 17.0, "only vibrato");
    pn.pick_bare(V_SYNC, a + 10.0, y + 84.0, 76.0);
    // The lamp between its four cells.
    let glow = if pn.on(VIBE) { pn.probe(8) } else { 0.0 };
    pn.glow(a + 48.0, y + 54.0, 38.0, clear(rgb(0xffc060), glow));
    for (dx, dy) in [(-20.0, 0.0), (20.0, 0.0), (0.0, -16.0), (0.0, 16.0)] {
        pn.circle(a + 48.0 + dx, y + 54.0 + dy, 4.5, between(rgb(0x3a2a1c), rgb(0xd8b070), glow));
    }
    pn.circle(a + 48.0, y + 54.0, 7.0, between(rgb(0x5a3a20), rgb(0xfff0c0), glow));
    for (k, (p, name)) in [(V_RATE, "Speed"), (V_DEPTH, "Depth"), (V_BACK, "Feedback"), (V_APART, "Sides")].into_iter().enumerate() {
        dial(pn, p, a + 122.0 + 62.0 * k as f32, y + 66.0, 16.0, name);
    }

    let b = a + 354.0;
    plate(pn, b, y, 226.0, h, "Tremolo");
    pn.pick_bare(TREM, b + 84.0, y + 7.0, 130.0);
    pn.pick_bare(T_SYNC, b + 10.0, y + 78.0, 76.0);
    pn.text(b + 48.0, y + 66.0, 11.0, Al::Mid, pn.th.dim, "in beats");
    dial(pn, T_RATE, b + 124.0, y + 66.0, 16.0, "Speed");
    dial(pn, T_DEPTH, b + 184.0, y + 66.0, 16.0, "Depth");
    let v = pn.probe(9).clamp(0.0, 1.4);
    pn.fill(b + 10.0, y + 44.0, 76.0, 5.0, 2.0, DARK);
    pn.fill(b + 10.0, y + 44.0, 76.0 * (v / 1.4), 5.0, 2.0, if pn.pick_of(TREM) > 0 { BRASS } else { rgb(0x5a4630) });

    let c = b + 238.0;
    plate(pn, c, y, 278.0, h, "Out");
    for (k, (p, name)) in
        [(SIDES, "Sides in"), (LOW, "Low cut"), (HIGH, "High cut"), (MIX, "Mix"), (LEVEL, "Level")].into_iter().enumerate()
    {
        dial(pn, p, c + 31.0 + 54.0 * k as f32, y + 66.0, 15.0, name);
    }
}

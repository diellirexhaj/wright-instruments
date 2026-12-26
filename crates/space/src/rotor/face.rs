//! The face of Rotorwright: a walnut cabinet that is cut open, in which the horn and the drum
//! really turn in space, the floor plan with the microphones to drag around and the sound that
//! winds itself around the cabinet, and the half-moon lever that every organ player knows.

use super::P::*;
use super::cabinets::{CABS, Cab};
use super::{P, SPEEDS};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use wright_core::face::draw::{disc, surface};
use wright_core::face::light::{self, Camera, P3, Scene, Shape, p3};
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

/// A brass-edged plate of darker wood that lies on the table.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    let r = pn.rect(x, y, w, h);
    light::shadow(&pn.p, r, 4.0, 6.0, 0.55);
    light::lit_box(&pn.p, r, 4.0, rgb(0x331c13), 0.07);
    pn.frame(x, y, w, h, 4.0, 1.4, clear(BRASS, 0.6));
    // The edge of the brass is polished where the light comes from.
    light::rim(&pn.p, r, 4.0, 1.6, 0.45);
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

/// Half the width and height of the opening, and how deep the cabinet is, in units of 100 points.
const HALF: (f32, f32) = (1.49, 2.24);
const DEEP: f32 = -1.95;
/// The axis of both rotors.
const AXIS: f32 = -0.92;

fn cabinet(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    let on = pn.on(ROTOR);
    // The body: walnut boards with the front taken off.
    let body = pn.rect(x, y, w, h);
    light::shadow(&pn.p, body, 5.0, 14.0, 0.6);
    let wood = rgb(cab.skin.0);
    pn.fill(x, y, w, h, 5.0, wood);
    surface(&pn.p, body, [Surface::Wood, Surface::Tolex, Surface::Brushed][cab.skin.1 as usize % 3], wood, 1.4);
    pn.grad(x, y, w, 10.0, 4.0, Color32::from_white_alpha(38), Color32::from_white_alpha(0));
    light::rim(&pn.p, body, 5.0, 2.0, 0.45);
    pn.fill(x - 4.0, y - 3.0, w + 8.0, 9.0, 3.0, shade(wood, 0.07));
    pn.line((x - 2.0, y - 2.0), (x + w + 2.0, y - 2.0), 1.0, Color32::from_white_alpha(60));
    let (ix, iw) = (x + 16.0, w - 32.0);
    let clip = pn.p.clip_rect();
    // Quiet music shows, too.
    let level = if on { pn.probe(6).clamp(0.0, 1.0).sqrt() } else { 0.0 };
    // One look into the whole box: the horn is seen from below, the drum from above.
    let sway = pn.sway(pn.rect(x, y, w, h));
    let middle = y + 18.0 + 224.0;
    let cam = Camera::new(pn.at(ix + iw / 2.0, middle), 100.0).turn(0.09 * sway.x, 0.02 + 0.06 * sway.y).away(5.6);
    // Three rooms: horn, speaker, drum.
    let rooms = [(y + 18.0, 150.0), (y + 180.0, 122.0), (y + 314.0, 152.0)];
    for (k, (ry, rh)) in rooms.into_iter().enumerate() {
        pn.fill(ix, ry, iw, rh, 2.0, rgb(0x120a06));
        pn.p.set_clip_rect(pn.rect(ix, ry, iw, rh).intersect(clip));
        let (top, foot) = ((middle - ry) / 100.0, (middle - ry - rh) / 100.0);
        walls(pn, cam, top, foot, k != 1);
        let at = cam.see(p3(0.0, 0.5 * (top + foot), -1.5)).0 - pn.origin;
        pn.glow(at.x, at.y, 170.0, clear(rgb(0xd08a42), if on { 0.20 + 0.16 * level } else { 0.09 }));
        let mut s = Scene::new(cam);
        (s.gloss, s.ambient) = (0.55, 0.30);
        match k {
            0 => {
                if cab.horn {
                    horn(pn, &mut s, cab.arm.0, level);
                } else {
                    pn.write(Face::Serif, ix + iw / 2.0, ry + rh / 2.0, 13.0, Al::Mid, clear(PALE, 0.7), "no horn in this one");
                }
            }
            1 => speaker(pn, &mut s, top, foot, cab),
            _ if cab.blades > 1.5 => paddles(pn, &mut s, top, foot, cab.blades as usize),
            _ => drum(pn, &mut s, top, foot, cab, level),
        }
        s.show(&pn.p);
        if k == 1 {
            valves(pn, cam, foot);
        }
        light::inner_shadow(&pn.p, pn.rect(ix, ry, iw, rh), 2.0, 16.0, 0.75);
        pn.p.set_clip_rect(clip);
        pn.frame(ix, ry, iw, rh, 2.0, 1.5, Color32::from_black_alpha(160));
        pn.line((ix, ry + rh), (ix + iw, ry + rh), 1.0, clear(rgb(0xd89a5a), 0.6));
    }
    // Saw marks where the front was.
    for (dx, a) in [(8.0, 0.35), (w - 8.0, 0.35)] {
        for j in 0..24 {
            let sy = y + 20.0 + j as f32 * (h - 40.0) / 24.0;
            pn.line((x + dx - 4.0, sy), (x + dx + 4.0, sy + 6.0), 1.0, clear(rgb(0xe8b77a), a * 0.4));
        }
    }
    let lamp = if on { 1.0 } else { 0.0 };
    let r = pn.touch("rotor on", pn.rect(x + w - 60.0, y + h - 15.0, 56.0, 14.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        pn.set(ROTOR, 1.0 - lamp);
    }
    pn.fill(x + w - 60.0, y + h - 14.5, 56.0, 13.0, 3.0, clear(DARK, 0.62));
    pn.text(x + w - 23.0, y + h - 8.0, 11.0, Al::Right, PALE, "rotor");
    pn.led(x + w - 13.0, y + h - 8.0, 3.5, rgb(0xff5a30), lamp);
    // Turns per minute, on small brass signs.
    for (ry, k) in [(y + 150.0, 2), (y + 448.0, 3)] {
        if k == 2 && !cab.horn {
            continue;
        }
        let sign = pn.rect(ix + iw - 72.0, ry - 2.0, 66.0, 17.0);
        light::shadow(&pn.p, sign, 2.0, 3.0, 0.5);
        light::lit_box(&pn.p, sign, 2.0, shade(BRASS, -0.06), 0.18);
        pn.write(Face::Mono, ix + iw - 39.0, ry + 6.5, 11.0, Al::Mid, DARK, &format!("{:.0} rpm", pn.probe(k).abs()));
    }
}

/// The boards inside one room: darker the deeper they are.
fn walls(pn: &Panel, cam: Camera, top: f32, foot: f32, slots: bool) {
    let mut s = Scene::new(cam);
    let (w, near) = (HALF.0 + 0.05, 0.3);
    let (dark, edge) = (rgb(0x1c0f08), rgb(0x5a3520));
    let (left, right) = (rgb(0x2c180d), rgb(0x6a4026));
    s.bias = 40.0;
    s.plain(
        [p3(-w, foot, DEEP), p3(w, foot, DEEP), p3(w, top, DEEP), p3(-w, top, DEEP)],
        [rgb(0x3a2012), rgb(0x422515), rgb(0x24130b), rgb(0x1f1009)],
    );
    s.bias = 30.0;
    s.plain([p3(-w, foot, near), p3(-w, foot, DEEP), p3(-w, top, DEEP), p3(-w, top, near)], [left, dark, dark, left]);
    s.plain([p3(w, foot, DEEP), p3(w, foot, near), p3(w, top, near), p3(w, top, DEEP)], [dark, right, right, dark]);
    s.plain([p3(-w, foot, near), p3(w, foot, near), p3(w, foot, DEEP), p3(-w, foot, DEEP)], [edge, rgb(0x7a4c2e), dark, dark]);
    s.plain([p3(-w, top, near), p3(w, top, near), p3(w, top, DEEP), p3(-w, top, DEEP)], [rgb(0x3a2114), rgb(0x3a2114), dark, dark]);
    // Joints between the boards of the floor.
    s.bias = 20.0;
    for k in 1..5 {
        let z = near + (DEEP - near) * k as f32 / 5.0;
        s.path(&[p3(-w, foot, z), p3(w, foot, z)], 1.0, Color32::from_black_alpha(90));
    }
    if slots {
        for j in 0..5 {
            let sy = foot + (top - foot) * (0.16 + 0.17 * j as f32);
            let slot = |h: f32, c: Color32, s: &mut Scene| {
                s.plain([p3(-1.2, sy, DEEP), p3(1.2, sy, DEEP), p3(1.2, sy + h, DEEP), p3(-1.2, sy + h, DEEP)], [c; 4]);
            };
            slot(0.075, rgb(0x0a0503), &mut s);
            s.path(&[p3(-1.2, sy, DEEP), p3(1.2, sy, DEEP)], 1.0, clear(rgb(0xd08f52), 0.4));
        }
    }
    s.show(&pn.p);
}

/// Places in space: along the axis of a lathe, then turned around the upright axis of the rotor.
fn round(turn: f32) -> impl Fn(P3) -> P3 {
    let (s, c) = turn.sin_cos();
    move |q| p3(q.x * c + q.y * s, -q.z, q.y * c - q.x * s)
}

/// The soft shadow on the floor under something round, `w` wide and `d` deep.
fn ground(s: &mut Scene, foot: f32, w: f32, d: f32, strength: f32) {
    let place = |k: usize, r: f32| {
        let (s, c) = (k as f32 / 14.0 * TAU).sin_cos();
        p3(c * r * w * 0.5, foot + 0.005, AXIS + s * r * d * 0.5)
    };
    let dark = |a: f32| Color32::from_black_alpha((255.0 * a * strength) as u8);
    s.bias = 20.0;
    for k in 0..14 {
        s.plain([place(k, 0.0), place(k + 1, 0.0), place(k + 1, 0.6), place(k, 0.6)], [dark(1.0), dark(1.0), dark(0.7), dark(0.7)]);
        s.plain([place(k, 0.6), place(k + 1, 0.6), place(k + 1, 1.0), place(k, 1.0)], [dark(0.7), dark(0.7), dark(0.0), dark(0.0)]);
    }
    s.bias = 0.0;
}

/// A motor with its brass cap, and the belt to a wheel of radius `r` on the axis at height `up`.
fn motor(s: &mut Scene, up: f32, r: f32) {
    let at = p3(-1.22, up - 0.16, -0.55);
    s.lathe(at, &[(-0.16, 0.13), (0.11, 0.13), (0.13, 0.0)], 12, rgb(0x6f6c66), |q| q);
    s.lathe(at, &[(0.13, 0.05), (0.24, 0.05), (0.24, 0.0)], 8, BRASS, |q| q);
    for (dy, side) in [(0.02, 1.0), (-0.03, -1.0)] {
        let from = p3(-1.22, up + dy, -0.55 + 0.05 * side);
        s.path(&[from, p3(-0.55 * r, up + dy, AXIS + 0.84 * r * side)], 2.0, rgb(0x0c0806));
    }
}

/// The horn with its two bells, of which one is only there for balance.
fn horn(pn: &Panel, s: &mut Scene, arm: f32, level: f32) {
    let turn = pn.probe(0) * TAU;
    let long = 0.98 * (arm / 0.17).clamp(0.6, 1.22);
    let hub = p3(0.0, 1.60, AXIS);
    // Shaft, wheel and belt.
    s.lathe(p3(0.0, 0.5, AXIS), &[(0.0, 0.045), (1.0, 0.045)], 10, rgb(0xa9a59c), |q| q);
    s.lathe(p3(0.0, 0.93, AXIS), &[(0.0, 0.0), (0.0, 0.34), (0.035, 0.30), (0.07, 0.34)], 16, rgb(0xb08a4a), |q| q);
    motor(s, 0.97, 0.30);
    swirl(pn, s, pn.probe(2), turn, 1.60, 0.27, long, rgb(0xffc876));
    for (dummy, turn) in [(true, turn + PI), (false, turn)] {
        // The outside, and the inside of the mouth from its edge back to the throat.
        let bell = |t: f32| 0.055 + 0.055 * t + 0.20 * t.powi(3);
        let shape: Vec<(f32, f32)> = [0.05, 0.40, 0.62, 0.78, 0.90, 1.0].iter().map(|t| (t * long, bell(*t))).collect();
        let (skin, deep) = if dummy { (rgb(0x6d5a40), rgb(0x4d3c28)) } else { (rgb(0xd29a3c), rgb(0x8a5a22)) };
        s.gloss = if dummy { 0.25 } else { 0.9 };
        s.lathe(hub, &shape, 16, skin, round(turn));
        let edge = [(long, bell(1.0)), (long + 0.02, bell(1.0) + 0.012), (long + 0.02, bell(1.0) - 0.012)];
        s.lathe(hub, &edge, 16, shade(skin, 0.25), round(turn));
        s.gloss = 0.3;
        let inside: Vec<(f32, f32)> = if dummy {
            // Closed: nothing comes out of this one.
            vec![(long, bell(1.0)), (long * 0.93, bell(0.93)), (long * 0.93, 0.0)]
        } else {
            shape.iter().rev().take(4).map(|q| (q.0, q.1 - 0.008)).collect()
        };
        s.lathe(hub, &inside, 16, deep, round(turn));
        if dummy {
            continue;
        }
        let out = |t: f32| hub + round(turn)(p3(0.0, t * long, 0.0));
        if pn.on(CONE) {
            s.lathe(
                hub,
                &[(long * 0.93, 0.05), (long * 1.08, 0.125), (long * 1.10, 0.115), (long * 1.02, 0.0)],
                14,
                rgb(0xd8d0bf),
                round(turn),
            );
        }
        // It throws light where it throws the sound. From behind the bell hides it.
        let seen = (0.35 + 0.65 * turn.cos()).clamp(0.0, 1.0);
        s.bias = -0.5;
        s.glow(out(1.06), 0.46, clear(rgb(0xffb860), (0.16 + 0.60 * level) * seen));
        s.bias = 0.0;
    }
    s.gloss = 0.9;
    s.lathe(hub, &[(-0.13, 0.0), (-0.13, 0.10), (0.12, 0.10), (0.17, 0.0)], 12, rgb(0xc7c1b4), |q| q);
}

/// What turns quickly leaves a trace: a flat ring that fades out behind it.
fn swirl(pn: &Panel, s: &mut Scene, rpm: f32, turn: f32, up: f32, near: f32, far: f32, color: Color32) {
    let quick = ((rpm.abs() - 90.0) / 260.0).clamp(0.0, 1.0);
    if quick <= 0.0 || pn.probe(6) < 0.0 {
        return;
    }
    let (n, back) = (16, -rpm.signum() * (0.5 + 2.4 * quick));
    let at = |k: usize, r: f32| p3(0.0, up, AXIS) + p3(0.0, 0.0, r).yaw(turn + back * k as f32 / n as f32);
    let fade = |k: usize, a: f32| clear(color, quick * a * (1.0 - k as f32 / n as f32).powi(2));
    for k in 0..n {
        s.plain(
            [at(k, near), at(k + 1, near), at(k + 1, far), at(k, far)],
            [fade(k, 0.0), fade(k + 1, 0.0), fade(k + 1, 0.75), fade(k, 0.75)],
        );
    }
}

/// Driver, and the speaker that looks down into the drum.
fn speaker(pn: &Panel, s: &mut Scene, top: f32, foot: f32, cab: &Cab) {
    let shake = if pn.on(ROTOR) { (pn.time as f32 * 61.0).sin() * 0.016 * pn.probe(5).min(1.0) } else { 0.0 };
    let foot_of = |y: f32| p3(0.0, y, AXIS);
    if cab.horn {
        s.lathe(foot_of(top), &[(-0.29, 0.0), (-0.29, 0.13), (-0.20, 0.13), (-0.20, 0.23), (0.0, 0.23)], 14, rgb(0x77736a), |q| q);
    }
    ground(s, foot, 2.4, 1.8, 0.6);
    // Magnet, basket, cone and rim, from the top to the bottom.
    let m = foot + 0.80;
    s.lathe(foot_of(m), &[(-0.10, 0.31), (0.09, 0.31), (0.11, 0.28), (0.11, 0.0)], 16, rgb(0x8a857a), |q| q);
    s.gloss = 0.15;
    s.lathe(foot_of(foot + 0.12 + shake), &[(0.0, 0.80), (0.24, 0.53), (0.60, 0.17)], 16, rgb(0x4a3f35), |q| q);
    s.gloss = 0.7;
    for k in 0..8 {
        let a = (k as f32 + 0.5) / 8.0 * TAU;
        let (r, w) = (|r: f32, y: f32| foot_of(y) + p3(0.0, 0.0, r).yaw(a), p3(0.045, 0.0, 0.0).yaw(a));
        let (hi, lo) = (r(0.29, m - 0.08), r(0.90, foot + 0.12));
        s.bias = -0.10;
        s.solid(&[[lo - w, lo + w, hi + w, hi - w]], rgb(0x9a9488));
        s.bias = 0.0;
    }
    s.lathe(foot_of(foot), &[(0.0, 0.94), (0.10, 0.94), (0.12, 0.90), (0.12, 0.80)], 20, rgb(0x8a857a), |q| q);
}

/// The valves of the amplifier. They glow with the drive.
fn valves(pn: &Panel, cam: Camera, foot: f32) {
    let hot = (pn.probe(5) * (1.0 + pn.v(PUSH) / 14.0)).clamp(0.0, 1.0);
    let at = cam.see(p3(1.12, foot + 0.55, -0.70)).0 - pn.origin;
    let (x, y) = (at.x, at.y);
    pn.fill(x - 38.0, y + 2.0, 76.0, 9.0, 1.0, rgb(0x77736a));
    pn.fill(x - 38.0, y + 2.0, 76.0, 2.0, 1.0, rgb(0xb8b3a6));
    pn.fill(x - 32.0, y + 11.0, 5.0, 34.0, 0.0, rgb(0x3b3833));
    pn.fill(x + 27.0, y + 11.0, 5.0, 34.0, 0.0, rgb(0x3b3833));
    for (k, big) in [(0, true), (1, true), (2, false)] {
        let (vx, tall) = (x - 24.0 + 24.0 * k as f32, if big { 42.0 } else { 29.0 });
        let vy = y - tall;
        pn.glow(vx, vy + tall * 0.6, 30.0, clear(rgb(0xff8a30), 0.25 + 0.6 * hot));
        pn.fill(vx - 8.0, vy, 16.0, tall, 7.0, Color32::from_rgba_unmultiplied(255, 220, 180, 40));
        pn.fill(vx - 3.5, vy + 10.0, 7.0, tall - 16.0, 1.0, rgb(0x5a554d));
        pn.line((vx, vy + 12.0), (vx, vy + tall - 8.0), 2.2, between(rgb(0xb8501c), rgb(0xffe0a0), hot));
        pn.line((vx - 5.5, vy + 6.0), (vx - 5.5, vy + tall - 6.0), 1.4, Color32::from_white_alpha(110));
        pn.fill(vx - 9.0, vy + tall - 2.0, 18.0, 6.0, 1.0, rgb(0x1b1613));
    }
}

/// A fan has no drum: upright blades go round, and the sound comes through between them.
fn paddles(pn: &Panel, s: &mut Scene, top: f32, foot: f32, blades: usize) {
    let turn = pn.probe(1) * TAU;
    let (hi, lo) = (top - 0.14, foot + 0.42);
    ground(s, foot, 2.4, 2.0, 0.6);
    s.lathe(p3(0.0, foot, AXIS), &[(0.0, 0.05), (top - foot, 0.05)], 10, rgb(0xa9a59c), |q| q);
    s.lathe(p3(0.0, foot, AXIS), &[(0.18, 0.0), (0.18, 0.22), (0.26, 0.22), (0.26, 0.0)], 24, rgb(0xb08a4a), |q| q);
    motor(s, foot + 0.24, 0.22);
    swirl(pn, s, pn.probe(3), turn, 0.5 * (hi + lo), 0.2, 1.0, rgb(0xcfe0d6));
    for k in 0..blades {
        let a = turn + k as f32 / blades as f32 * TAU;
        // A little bent, so that the light runs over them.
        let at = |i: usize, j: usize| {
            let t = i as f32 / 6.0;
            p3(0.0, hi + (lo - hi) * j as f32, AXIS) + p3(0.10 * (t * PI).sin(), 0.0, 0.08 + 0.92 * t).yaw(a)
        };
        s.sheet(7, 2, at, |i, _| shade(rgb(0x9fb0a6), 0.05 * i as f32 - 0.1));
    }
    s.lathe(p3(0.0, lo - 0.04, AXIS), &[(0.0, 0.0), (0.0, 0.11), (hi - lo + 0.08, 0.11), (hi - lo + 0.08, 0.0)], 18, rgb(0x7d7a72), |q| q);
}

/// The drum of thin wood. The speaker blows into it from above, and a bent board inside throws
/// the sound out through the opening.
fn drum(pn: &Panel, s: &mut Scene, top: f32, foot: f32, cab: &Cab, level: f32) {
    let turn = pn.probe(1) * TAU;
    let r = 0.98 * (cab.arm.1 / 0.13).clamp(0.66, 1.12);
    let (hi, lo) = (top - 0.36, foot + 0.27);
    ground(s, foot, 2.6 * r, 2.2 * r, 0.75);
    s.lathe(p3(0.0, foot, AXIS), &[(0.0, 0.05), (lo - foot, 0.05)], 10, rgb(0xa9a59c), |q| q);
    s.lathe(p3(0.0, foot, AXIS), &[(0.15, 0.40), (0.19, 0.36), (0.23, 0.40), (0.23, 0.2)], 16, rgb(0xb08a4a), |q| q);
    motor(s, foot + 0.19, 0.36);
    let open = 0.62;
    let at = |a: f32, y: f32| p3(0.0, y, AXIS) + p3(0.0, 0.0, r).yaw(turn + a);
    let (pale, inside) = (rgb(0xbd8f58), rgb(0x37251a));
    // Staves, dark at their joints; seen from inside the wood is raw.
    let stave = |k: usize| shade(pale, if k % 4 == 0 { -0.11 } else { 0.015 * ((k * 7) % 4) as f32 - 0.03 });
    s.gloss = 0.35;
    const N: usize = 32;
    let (up, down) = (hi - 0.15, lo + 0.12);
    let (first, long) = (open, TAU - 2.0 * open);
    let step = TAU / N as f32;
    for k in 0..N {
        // The opening is in front of the middle: there only the bands above and below are left.
        let a = step * k as f32;
        let gap = a + 0.5 * step < open || a + 0.5 * step > TAU - open;
        let whole = [(lo, hi), (lo, hi)];
        for (y0, y1) in if gap { [(up, hi), (lo, down)] } else { whole }.into_iter().take(1 + gap as usize) {
            s.solid(&[[at(a, y0), at(a + step, y0), at(a + step, y1), at(a, y1)]], stave(k));
        }
    }
    // The inside is dark.
    s.gloss = 0.0;
    let within = |k: usize, y: f32| {
        let q = at(first + long * k as f32 / 12.0, y);
        p3(q.x * 0.97, y, AXIS + (q.z - AXIS) * 0.97)
    };
    for k in 0..12 {
        s.solid(&[[within(k + 1, down), within(k, down), within(k, up), within(k + 1, up)]], inside);
    }
    for (y0, y1) in [(hi, up), (down, lo)] {
        s.lathe(p3(0.0, 0.0, AXIS), &[(y0, r * 0.97), (y1, r * 0.97)], 18, inside, |q| q);
    }
    // Hoops of brass at both ends.
    s.gloss = 0.9;
    for y in [hi - 0.03, lo + 0.03] {
        // They lie on top of the staves.
        s.bias = -0.5;
        s.lathe(p3(0.0, y, AXIS), &[(-0.022, r + 0.012), (0.022, r + 0.012)], 26, rgb(0xc08f3c), |q| q);
    }
    s.bias = 0.0;
    s.gloss = 0.2;
    // The floor of the drum, and the board that bends the sound to the side.
    s.bias = 0.3;
    s.lathe(p3(0.0, lo + 0.02, AXIS), &[(0.0, r * 0.97), (0.0, 0.0)], 16, inside, |q| q);
    s.bias = 0.0;
    let board = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 4.0 * 2.0 - 1.0, j as f32 / 5.0);
        let z = -0.78 * r + 1.5 * r * v;
        let wide = (r * r * 0.90 - z * z).max(0.02).sqrt().min(r * 0.62);
        p3(0.0, hi - 0.06 + (lo + 0.10 - hi) * (v * FRAC_PI_2).sin().powf(1.4), AXIS) + p3(u * wide, 0.0, z).yaw(turn)
    };
    s.sheet(5, 6, board, |_, j| between(rgb(0x3c2a1b), rgb(0xd09a58), (j as f32 / 5.0).powi(2) * (0.45 + 0.55 * level)));
    // Light out of the opening while it can be seen.
    let seen = (0.2 + 0.8 * turn.cos()).clamp(0.0, 1.0);
    s.bias = -0.6;
    s.glow(at(0.0, 0.5 * (up + down)), 0.60, clear(rgb(0xff7a48), (0.06 + 0.34 * level) * seen));
    s.bias = 0.0;
}

// ---------------------------------------------------------------------------------------------
// The floor plan

fn plan(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, cab: &Cab) {
    plate(pn, x, y, w, h, "Microphones");
    pn.pick_bare(MIC, x + 118.0, y + 7.0, 102.0);
    pn.text(x + w - 14.0, y + 17.0, 11.0, Al::Right, pn.th.dim, "drag them around");
    let (gx, gy, gw, gh) = (x + 10.0, y + 34.0, w - 20.0, h - 108.0);
    let ground = pn.rect(gx, gy, gw, gh);
    let (cx, cy) = (gx + gw / 2.0, gy + gh * 0.42);
    // The floor in the light of one lamp above the cabinet.
    light::field(&pn.p, ground, 3.0, 13, 9, |u, v| {
        let far = ((u - 0.5) * gw / gh).hypot(v - 0.42);
        between(rgb(0x4a2c1a), rgb(0x140b07), (far * 1.25).min(1.0).sqrt())
    });
    light::texture(&pn.p, ground, 3.0, Surface::Wood, 0.25);
    // Distance on a scale that opens near the cabinet.
    let to = |d: f32| 34.0 + 74.0 * (d / 0.3).ln() / 10f32.ln();
    let clip = pn.p.clip_rect();
    pn.p.set_clip_rect(pn.rect(gx, gy, gw, gh));
    for d in [0.3, 0.5, 1.0, 2.0, 3.0] {
        pn.ring(cx, cy, to(d), 1.0, clear(PALE, 0.16));
    }
    // The cabinet from above, its doors, and what leaves the mouths: the sound flies on while the
    // mouth turns, so that it winds itself around the cabinet. The faster, the tighter.
    let k = 26.0 / 0.36;
    let (bw, bh) = ((cab.half.0 * k).clamp(16.0, 34.0), (cab.half.1 * k).clamp(14.0, 30.0));
    let level = pn.probe(6).clamp(0.0, 1.0).sqrt();
    let on = pn.on(ROTOR);
    let flies = (pn.time as f32 * 1.6).fract();
    for (mouth, c) in [(1usize, rgb(0xe8603c)), (0, rgb(0xf0b448))] {
        if (mouth == 0 && !cab.horn) || !on {
            continue;
        }
        let place = pn.probe(mouth) * TAU;
        let speed = pn.probe(2 + mouth) / 60.0 * TAU;
        for j in 0..8 {
            let far = j as f32 + flies;
            let (r, then) = (24.0 + 16.5 * far, place - speed * 0.050 * far);
            let bright = (0.16 + 0.84 * level) * (1.0 - far / 8.5).max(0.0) * (far * 1.5).min(1.0);
            let wave: Vec<Pos2> = (0..7)
                .map(|i| {
                    let a = then + 0.50 * (i as f32 / 3.0 - 1.0);
                    pn.at(cx + a.sin() * r, cy + a.cos() * r)
                })
                .collect();
            light::neon(&pn.p, &wave, 1.3 + 1.2 * bright, 7.0, clear(c, bright));
        }
        let (s, q) = place.sin_cos();
        pn.line((cx, cy), (cx + s * 18.0, cy + q * 18.0), 4.5, c);
        pn.circle(cx + s * 18.0, cy + q * 18.0, 3.6, shade(c, 0.3));
    }
    pn.frame(cx - bw, cy - bh, 2.0 * bw, 2.0 * bh, 2.0, 3.0, rgb(0x8a5430));
    let gap = bw * pn.v(DOORS);
    pn.line((cx - gap, cy + bh - 1.5), (cx + gap, cy + bh - 1.5), 4.0, rgb(0x1a0f0a));
    pn.circle(cx, cy, 3.0, PALE);
    for (d, name) in [(1.0, "1 m"), (3.0, "3 m")] {
        let right = cx - to(d) - 3.0;
        light::haze(&pn.p, pn.rect(right - 20.0, cy - 4.0, 18.0, 8.0), 4.0, 7.0, clear(rgb(0x1d100a), 0.75));
        pn.text(right, cy, 11.0, Al::Right, clear(PALE, 0.85), name);
    }
    pn.text(cx, gy + gh - 9.0, 11.0, Al::Mid, clear(PALE, 0.85), "front");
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
        let size = if held { 11.0 } else { 9.5 };
        light::shadow_round(&pn.p, pn.at(mx, my), size, 6.0, 0.6);
        pn.line((mx, my), (mx + s * 19.0, my + q * 19.0), 6.0, rgb(0x4d4a45));
        pn.line((mx - 0.8, my - 0.8), (mx + s * 19.0 - 0.8, my + q * 19.0 - 0.8), 2.0, rgb(0xa8a49a));
        light::ball(&pn.p, pn.at(mx, my), size, shade(c, if held { 0.35 } else { 0.18 }), 0.4);
        pn.write(Face::Serif, mx, my, 11.0, Al::Mid, DARK, name);
        if held {
            let text = format!("{:.2} m, {:.0}°", pn.v(d), pn.v(a));
            pn.fill(gx + 6.0, gy + 6.0, 92.0, 17.0, 2.0, DARK);
            pn.text(gx + 52.0, gy + 14.5, 11.0, Al::Mid, shade(c, 0.12), &text);
        }
    }
    light::inner_shadow(&pn.p, ground, 3.0, 12.0, 0.6);
    pn.p.set_clip_rect(clip);
    pn.circle(gx + gw - 52.0, gy + 12.0, 4.0, BRASS);
    pn.text(gx + gw - 44.0, gy + 12.0, 11.0, Al::Left, clear(PALE, 0.9), "horn");
    pn.circle(gx + gw - 52.0, gy + 27.0, 4.0, rgb(0xd8583a));
    pn.text(gx + gw - 44.0, gy + 27.0, 11.0, Al::Left, clear(PALE, 0.9), "drum");
    for (k, (p, name)) in [(SPREAD, "Width"), (ROOM, "Room"), (ROOM_SIZE, "Room size"), (MOTOR, "Motor, wind")].into_iter().enumerate() {
        let r = if k == 0 { 21.0 } else { 15.0 };
        dial(pn, p, x + 50.0 + 90.0 * k as f32, y + h - 28.0 - r, r, name);
    }
}

// ---------------------------------------------------------------------------------------------
// The lever and the motors

fn speed(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Speed");
    pn.pick_bare(HAND, x + w - 126.0, y + 7.0, 114.0);
    // The half moon: a hollow in a frame of polished brass.
    let (cx, cy, r) = (x + 104.0, y + 124.0, 78.0);
    let around = |r: f32, foot: f32| -> Vec<(f32, f32)> {
        let arc = (0..=24).map(|k| PI + k as f32 / 24.0 * PI).map(|a| (cx + a.cos() * r, cy + a.sin() * r));
        arc.chain([(cx + r, cy + foot), (cx - r, cy + foot)]).collect()
    };
    for k in [0.0, 2.5] {
        pn.shape(&around(r + 4.0 - k, 14.0 - k).iter().map(|q| (q.0 + 3.0, q.1 + 5.0)).collect::<Vec<_>>(), Color32::from_black_alpha(66));
    }
    pn.shape(&around(r, 12.0), rgb(0xa87a2c));
    let brass = |k: usize| shade(rgb(0xc9963c), 0.42 * Vec2::angled(PI + k as f32 / 24.0 * PI).dot(light::FROM) - 0.08);
    // One mesh for the whole arc: its edges lie on brass and under the dark hollow.
    let mut arc = Shape::Mesh(Arc::default());
    if let Shape::Mesh(m) = &mut arc {
        let m = Arc::make_mut(m);
        for k in 0..=24 {
            let (s, c) = (PI + k as f32 / 24.0 * PI).sin_cos();
            m.colored_vertex(pn.at(cx + c * (r - 0.6), cy + s * (r - 0.6)), brass(k));
            m.colored_vertex(pn.at(cx + c * (r - 7.0), cy + s * (r - 7.0)), brass(k));
        }
        for k in 0..24 {
            let a = 2 * k;
            m.add_triangle(a, a + 1, a + 2);
            m.add_triangle(a + 2, a + 1, a + 3);
        }
    }
    pn.p.add(arc);
    pn.shape(&around(r - 6.0, 7.0), rgb(0x1b0f09));
    pn.shape(&around(r - 9.0, 4.0), rgb(0x2a180e));
    pn.shape(&around(r * 0.36, 4.0), rgb(0x1b0f09));
    let live = pn.probe(4);
    for (k, name) in SPEEDS.iter().enumerate() {
        let a = -std::f32::consts::FRAC_PI_2 + (k as f32 - 1.0) * 0.95;
        let (tx, ty) = (cx + a.cos() * r * 0.755, cy + a.sin() * r * 0.755);
        let hit =
            pn.touch(("speed", k), pn.rect(tx - 24.0, ty - 18.0, 48.0, 40.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if hit.clicked() {
            pn.set(SPEED, k as f32);
        }
        let here = (live - k as f32).abs() < 0.5;
        pn.write(
            Face::Serif,
            tx,
            ty - if k == 1 { 4.0 } else { 0.0 },
            14.0,
            Al::Mid,
            if here {
                shade(BRASS, 0.2)
            } else if hit.hovered() {
                PALE
            } else {
                clear(PALE, 0.72)
            },
            name,
        );
    }
    // The lever stands where the rotor is asked to be.
    let a = -std::f32::consts::FRAC_PI_2 + (live - 1.0) * 0.95;
    let (s, q) = (a.sin(), a.cos());
    let end = (cx + q * 31.0, cy + s * 31.0);
    pn.line((cx + 2.0, cy + 5.0), (end.0 + 3.0, end.1 + 6.0), 9.0, Color32::from_black_alpha(110));
    light::shadow_round(&pn.p, pn.at(end.0, end.1), 10.0, 10.0, 0.6);
    pn.line((cx, cy), end, 9.0, rgb(0x6f6a60));
    pn.line((cx - 0.8, cy - 0.8), (end.0 - 0.8, end.1 - 0.8), 5.0, rgb(0xcfc8ba));
    pn.line((cx - 1.4, cy - 1.4), (end.0 - 1.4, end.1 - 1.4), 1.6, Color32::WHITE);
    let hub = pn.at(cx, cy);
    light::shadow_round(&pn.p, hub, 13.0, 6.0, 0.6);
    disc(&pn.p, hub, 13.0, |a, t| shade(BRASS, 0.35 * (a * TAU * 2.0).sin() * t));
    light::rim_round(&pn.p, hub, 13.0, 3.0, 0.6);
    light::ball(&pn.p, pn.at(end.0, end.1), 10.0, rgb(0xf2e8d4), 1.0);
    // Dials that show how fast both really turn.
    for (k, (name, c)) in [("horn", BRASS), ("drum", rgb(0xd8583a))].into_iter().enumerate() {
        let (mx, my) = (x + 226.0 + 80.0 * k as f32, y + 92.0);
        light::shadow_round(&pn.p, pn.at(mx, my), 34.0, 8.0, 0.55);
        pn.circle(mx, my, 34.0, rgb(0xb98a35));
        light::rim_round(&pn.p, pn.at(mx, my), 34.0, 4.0, 0.7);
        pn.circle(mx, my, 30.5, rgb(0xeadbb6));
        light::rim_round(&pn.p, pn.at(mx, my), 31.0, 4.0, -0.5);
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
        pn.write(Face::Serif, mx, my + 18.0, 11.0, Al::Mid, rgb(0x3a2c18), &format!("{rpm:.0}"));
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
        pn.text(px, y + 268.0, 11.0, Al::Left, if beat { PALE } else { clear(PALE, 0.72) }, name);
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
    pn.text(x + 304.0, y + 124.0, 11.0, Al::Left, if cab.horn { BRASS } else { clear(PALE, 0.72) }, &border);
}

fn amplifier(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h, "Amplifier");
    pn.pick_bare(AMP, x + 104.0, y + 7.0, 132.0);
    for (k, (p, name, r)) in
        [(IN, "Input", 17.0), (PUSH, "Drive", 30.0), (AMP_TONE, "Tone", 17.0), (BACK, "With level", 17.0)].into_iter().enumerate()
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
        dial(pn, p, c + 31.0 + 54.0 * k as f32, y + 66.0, if k == 3 { 20.0 } else { 15.0 }, name);
    }
}

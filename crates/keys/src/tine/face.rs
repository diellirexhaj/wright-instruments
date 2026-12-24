//! The face of Tinewright: a stage piano from above with its lid open, and below it what one finds
//! inside, on the floor, and behind it.

use super::P::*;
use super::voice::{Body, MODELS, Pickup, Start};
use super::{FOOT, LAST, PER_KEY, WAVE_AT, WAVE_LEN};
use wright_core::face::*;

const STEEL: Color32 = rgb(0xc9ced4);
const CHROME: Color32 = rgb(0xaab0b6);
/// Colours of the lids.
const LIDS: [u32; 16] = [
    0xd8452e, 0xe8a21c, 0x1f9d8f, 0x3b6fc4, 0x5b8f3a, 0xc9b48a, 0xb0506e, 0x8a4a22, 0x6b5a48, 0x2b3038, 0x4a3b5c, 0xe86f9a, 0x79c4d8,
    0xb9a34a, 0x3e8f62, 0x7a5cc0,
];

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    piano(pn, 16.0, 12.0, 1148.0);
    pn.keys(30.0, 232.0, 1120.0, 66.0, 21, 108);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Under the lid", "Pedals and amp", "Every key"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 128.0, 314.0, 124.0, 25.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    pn.text(
        1164.0,
        327.0,
        11.0,
        Al::Right,
        th.dim,
        ["Drag the pickup in the picture to move it", "Click a pedal's switch to step on it", "Draw with the mouse, right button resets"]
            [tab.min(2)],
    );
    match tab {
        0 => inside(pn),
        1 => floor(pn),
        _ => every_key(pn),
    }
}

/// Lid, tone bars, tines and pickups, and the strip with the preamp.
fn piano(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let model = pn.pick_of(MODEL).min(15);
    let m = &MODELS[model];
    let lid = rgb(LIDS[model]);
    pn.fill(x - 4.0, y - 2.0, w + 8.0, 296.0, 12.0, rgb(0x0b0c0d));
    // The lid, folded back.
    pn.grad(x, y, w, 40.0, 9.0, shade(lid, 0.22), shade(lid, -0.12));
    pn.fill(x + 6.0, y + 4.0, w - 12.0, 2.0, 1.0, clear(Color32::WHITE, 0.35));
    pn.grad(x, y + 35.0, w, 8.0, 0.0, shade(CHROME, 0.45), shade(CHROME, -0.45));
    let ink = if light(lid) > 0.55 { rgb(0x1a1a1a) } else { rgb(0xfdf8ee) };
    pn.write(
        Face::Poster,
        x + w - 20.0,
        y + 18.0,
        22.0,
        Al::Right,
        ink,
        &pn.defs[MODEL as usize].text(pn.v(MODEL), pn.defs).to_uppercase(),
    );
    pn.pick_bare(MODEL, x + 14.0, y + 8.0, 190.0);
    pn.write(Face::Round, x + 218.0, y + 19.0, 11.5, Al::Left, clear(ink, 0.85), "with");
    pn.pick_bare(LAYER, x + 250.0, y + 8.0, 170.0);

    // The harp.
    let (hy, hh) = (y + 43.0, 106.0);
    pn.surface(x, hy, w, hh, Surface::Brushed, rgb(0x33363a));
    pn.grad(x, hy, w, 26.0, 0.0, clear(Color32::BLACK, 0.55), clear(Color32::BLACK, 0.0));
    let wire = matches!(m.body, Body::Wire(_));
    let free = matches!(m.body, Body::Free(_));
    if !free {
        pn.surface(x + 12.0, hy + 8.0, w - 24.0, 12.0, Surface::Wood, rgb(0x7a4f28));
    }
    pn.grad(x + 12.0, hy + hh - 25.0, w - 24.0, 6.0, 1.0, rgb(0x5a5e63), rgb(0x2b2d30));
    let step = (w - 40.0) / 88.0;
    for key in 21..=108usize {
        let t = (key - 21) as f32 / 87.0;
        let kx = x + 20.0 + step * (key as f32 - 20.5);
        let level = (pn.probe(key) * 5.0).sqrt().min(1.0);
        let up = pn.shared.is_held(key as u8);
        let (top, end) = (hy + 14.0, hy + hh - 30.0);
        let long = 1.0 - 0.52 * t;
        let start = if wire { hy + 12.0 } else { end - (end - top) * long };
        let swing = 4.6 * level;
        let shiver = swing * (pn.time as f32 * 37.0 + key as f32 * 1.3).sin();
        if wire {
            pn.line(
                (kx, start),
                (kx, end + 8.0),
                if key < 44 { 1.9 } else { 0.9 },
                clear(if key < 44 { rgb(0xb87a48) } else { STEEL }, 0.9),
            );
            if level > 0.02 {
                let points: Vec<_> = (0..=12)
                    .map(|k| {
                        let q = k as f32 / 12.0;
                        (kx + shiver * (q * std::f32::consts::PI).sin(), start + (end + 8.0 - start) * q)
                    })
                    .collect();
                pn.path(&points, 4.5, clear(lid, 0.35 * level));
                pn.path(&points, 1.4, clear(rgb(0xfff3dc), 0.4 + 0.6 * level));
            }
        } else if free {
            let half = step * 0.40;
            let (a, b) = (hy + 34.0 - 22.0 * (1.0 - t), hy + 62.0 + 16.0 * (1.0 - t));
            pn.grad(kx - half, a, half * 2.0, b - a, 1.5, shade(lid, 0.25 + 0.3 * level), shade(lid, -0.25 + 0.4 * level));
            pn.circle(kx, a + 5.0, 1.0, rgb(0x22201c));
            pn.circle(kx, b - 5.0, 1.0, rgb(0x22201c));
            if level > 0.02 {
                pn.glow(kx, (a + b) / 2.0, 20.0, clear(lid, 0.5 * level));
            }
        } else {
            // The bar above, twisted by a quarter in the middle, then the thin tine.
            if m.bar > 0.0 {
                pn.grad(kx - step * 0.33, hy + 10.0, step * 0.66, start - hy - 2.0, 1.0, rgb(0xd9d3c4), rgb(0x8f897b));
            }
            pn.fill(
                kx - step * 0.36,
                start - 5.0,
                step * 0.72,
                10.0,
                1.5,
                if m.pickup == Pickup::Plate { rgb(0xb08d3c) } else { rgb(0x8d9298) },
            );
            if m.pickup == Pickup::Plate {
                pn.shape(
                    &[(kx - 2.6, start + 4.0), (kx + 2.6, start + 4.0), (kx + 1.6 + shiver * 0.5, end), (kx - 1.6 + shiver * 0.5, end)],
                    rgb(0xd9dde1),
                );
            } else {
                pn.line((kx, start + 4.0), (kx + shiver * 0.5, end), 1.5, STEEL);
            }
            if level > 0.02 {
                pn.shape(&[(kx, start + 4.0), (kx + swing, end), (kx - swing, end)], clear(rgb(0xffe6b0), 0.28 + 0.3 * level));
                pn.glow(kx, end, 15.0, clear(lid, 0.6 * level));
            }
        }
        // Felt, then the pickup.
        if m.damper > 0.0 {
            pn.fill(
                kx - step * 0.30,
                end - 22.0 - if up { 5.0 } else { 0.0 },
                step * 0.6,
                6.0,
                1.0,
                if up { rgb(0xf4efe4) } else { rgb(0x7d2f2a) },
            );
        }
        if !wire {
            pn.circle(kx, end + 13.0, step * 0.34, rgb(0x0f1011));
            pn.circle(kx, end + 13.0, step * 0.15, if level > 0.05 { shade(lid, 0.4) } else { rgb(0x9a9ea3) });
        }
    }
    if wire {
        for (k, py) in [hy + 60.0, hy + 80.0].into_iter().enumerate() {
            let used = [[true, false], [false, true], [true, true], [true, true]][pn.pick_of(COIL).min(3)][k];
            pn.grad(x + 14.0, py - 3.5, w - 28.0, 7.0, 2.0, rgb(0x2c2e31), rgb(0x0f1011));
            pn.fill(x + 16.0, py - 0.7, w - 32.0, 1.4, 0.0, if used { lid } else { rgb(0x4a4d50) });
        }
    }

    // The strip above the keys.
    let sy = hy + hh;
    pn.surface(x, sy, w, 64.0, Surface::Brushed, rgb(0x9fa4a9));
    pn.grad(x, sy, w, 5.0, 0.0, clear(Color32::WHITE, 0.5), clear(Color32::WHITE, 0.0));
    pn.grad(x, sy + 57.0, w, 7.0, 0.0, clear(Color32::BLACK, 0.0), clear(Color32::BLACK, 0.45));
    let dark = rgb(0x17191b);
    let knob = |pn: &mut Panel, p: super::P, kx: f32, name: &str| {
        let (_, near) = pn.bare_knob(Knob::Studio, rgb(0x1b1d1f), p as usize, kx, sy + 24.0, 14.5);
        let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.into() };
        pn.write(Face::Round, kx, sy + 50.0, 10.5, Al::Mid, dark, &text);
    };
    knob(pn, BASS, x + 40.0, "Bass");
    knob(pn, MIDDLE, x + 98.0, "Middle");
    knob(pn, TREBLE, x + 156.0, "Treble");
    knob(pn, SPREAD, x + 214.0, "Width");
    pn.line((x + 252.0, sy + 10.0), (x + 252.0, sy + 54.0), 1.0, clear(dark, 0.4));
    knob(pn, SHAKE_SPEED, x + 402.0, "Speed");
    knob(pn, SHAKE_DEPTH, x + 460.0, "Depth");
    knob(pn, SHAKE_SHAPE, x + 518.0, "Edge");
    let on = pn.on(SHAKE);
    if pn.button("Vibrato", x + 266.0, sy + 9.0, 96.0, 20.0, on) {
        pn.set(SHAKE, !on as u8 as f32);
    }
    let kind = pn.pick_of(SHAKE_KIND);
    if pn.button(["Left and right", "Up and down"][kind.min(1)], x + 266.0, sy + 34.0, 96.0, 20.0, false) {
        pn.set(SHAKE_KIND, 1.0 - kind as f32);
    }
    // What lies on the floor can be switched from here, too.
    pn.line((x + 552.0, sy + 10.0), (x + 552.0, sy + 54.0), 1.0, clear(dark, 0.4));
    for (k, (p, name)) in [(WAH, "Wah"), (DIRT, "Dirt"), (PHASE, "Phaser"), (WAVE, "Chorus")].into_iter().enumerate() {
        let on = pn.on(p);
        if pn.button(name, x + 566.0 + k as f32 * 70.0, sy + 21.0, 66.0, 22.0, on) {
            pn.set(p, !on as u8 as f32);
        }
    }
    // The name of the instrument, as a plate.
    pn.fill(x + w - 262.0, sy + 12.0, 246.0, 40.0, 3.0, rgb(0x15171a));
    pn.frame(x + w - 262.0, sy + 12.0, 246.0, 40.0, 3.0, 1.5, shade(CHROME, 0.3));
    pn.write(Face::Poster, x + w - 139.0, sy + 32.0, 25.0, Al::Mid, lid, "TINEWRIGHT");
    let lamp = 0.35 + (pn.falling("lamp", pn.shared.peaks[2].get()) * 2.0).min(0.65);
    pn.led(x + w - 286.0, sy + 32.0, 5.0, rgb(0xff5a36), lamp);
    let _ = th;
}

fn inside(pn: &mut Panel) {
    let y = 348.0;
    one(pn, 16.0, y, 316.0, 196.0);
    scope(pn, 16.0, y + 204.0, 316.0, 104.0);
    let r = 21.0;
    pn.group(344.0, y, 404.0, 148.0, "Hammers");
    pn.knob_grid(
        &[HARD as usize, HARD_TOUCH as usize, HARD_KEYS as usize, STRIKE as usize, DYNAMICS as usize, KNOCK as usize],
        350.0,
        y + 70.0,
        392.0,
        6,
        r,
        70.0,
    );
    pn.text(546.0, y + 128.0, 10.5, Al::Mid, pn.th.dim, "Hard tips touch shortly and wake the high modes, soft ones do not.");
    pn.group(760.0, y, 404.0, 148.0, "What swings");
    pn.knob_grid(
        &[DECAY as usize, BAR as usize, BELL as usize, BELL_DECAY as usize, STRETCH as usize, WEAR as usize],
        766.0,
        y + 70.0,
        392.0,
        6,
        r,
        70.0,
    );
    pn.text(962.0, y + 128.0, 10.5, Al::Mid, pn.th.dim, "Wear puts every key a little off, as twenty years on stage do.");
    let y = y + 160.0;
    pn.group(344.0, y, 316.0, 148.0, "Pickups");
    pn.knob_grid(&[GAP as usize, HEIGHT as usize, GAP_KEYS as usize, MUTE as usize], 350.0, y + 62.0, 304.0, 4, r, 70.0);
    pn.text(358.0, y + 126.0, 11.0, Al::Left, pn.th.dim, "Coils under strings");
    pn.pick_bare(COIL, 470.0, y + 115.0, 178.0);
    pn.group(672.0, y, 240.0, 148.0, "Dampers");
    pn.knob_grid(&[DAMPER as usize, LIFT as usize, PEDAL as usize], 674.0, y + 70.0, 236.0, 3, r, 70.0);
    pn.group(924.0, y, 240.0, 148.0, "Second instrument");
    pn.pick_bare(LAYER, 936.0, y + 32.0, 216.0);
    pn.knob_grid(&[LAYER_LEVEL as usize, LAYER_TUNE as usize, LAYER_FINE as usize], 928.0, y + 92.0, 232.0, 3, r, 70.0);
}

/// One key from the side: hammer, tine, damper and the pickup, which can be dragged.
fn one(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let m = &MODELS[pn.pick_of(MODEL).min(15)];
    let lid = rgb(LIDS[pn.pick_of(MODEL).min(15)]);
    let last = pn.probe(LAST).max(21.0);
    let level = (pn.probe(last as usize) * 6.0).sqrt().min(1.0);
    let (x0, x1, cy) = (x + 34.0, x + w - 82.0, y + 84.0);
    let r = pn.touch("pickup", pn.rect(x1 - 24.0, y + 8.0, 100.0, h - 40.0), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (g, e) = (pn.norm(GAP) + d.x / 90.0, pn.norm(HEIGHT) + d.y / 130.0);
        pn.set_norm(GAP as usize, g.clamp(0.0, 1.0));
        pn.set_norm(HEIGHT as usize, e.clamp(0.0, 1.0));
    }
    let swing = 26.0 * level;
    let wave = (pn.time as f32 * 23.0).sin() * swing;
    let hit = x0 + (x1 - x0) * (m.hit * pn.v(STRIKE)).clamp(0.03, 0.96);
    let bent =
        |q: f32, s: f32| if matches!(m.body, Body::Tine(_)) { s * q * q * (1.5 - 0.5 * q) } else { s * (q * std::f32::consts::PI).sin() };
    let line = |s: f32| -> Vec<(f32, f32)> {
        (0..=24)
            .map(|k| {
                let q = k as f32 / 24.0;
                (x0 + (x1 - x0) * q, cy + bent(q, s))
            })
            .collect()
    };
    // The block that holds it, and the heavy bar above.
    if m.bar > 0.0 && matches!(m.body, Body::Tine(_)) {
        pn.grad(x0 - 14.0, cy - 40.0, (x1 - x0) * 0.86, 11.0, 2.0, rgb(0xdedacd), rgb(0x8a8577));
        pn.grad(x0 - 14.0, cy - 40.0, 16.0, 48.0, 2.0, rgb(0xb9b4a6), rgb(0x6f6a5d));
    } else {
        pn.grad(x0 - 16.0, cy - 14.0, 18.0, 28.0, 2.0, rgb(0x8d9298), rgb(0x44474b));
        if !matches!(m.body, Body::Tine(_)) {
            pn.grad(x1 - 2.0, cy - 10.0, 8.0, 20.0, 2.0, rgb(0x8d9298), rgb(0x44474b));
        }
    }
    if swing > 0.5 {
        let (a, b) = (line(swing), line(-swing));
        for k in 0..24 {
            pn.shape(&[a[k], a[k + 1], b[k + 1], b[k]], clear(rgb(0xffe2a8), 0.16));
        }
    }
    pn.path(&line(wave), 3.4, STEEL);
    // The pickup.
    let gap = 10.0 + 46.0 * pn.norm(GAP);
    let hy = cy + (pn.v(HEIGHT) * 1.6 + m.height) * 26.0;
    let px = x1 + gap;
    match m.pickup {
        Pickup::Bridge => {
            for (k, q) in [0.42, 0.72].into_iter().enumerate() {
                let used = [[true, false], [false, true], [true, true], [true, true]][pn.pick_of(COIL).min(3)][k];
                let cx = x0 + (x1 - x0) * q;
                pn.grad(cx - 13.0, cy + 8.0 + gap * 0.4, 26.0, 18.0, 3.0, rgb(0x33363a), rgb(0x121314));
                pn.fill(cx - 9.0, cy + 8.0 + gap * 0.4, 18.0, 3.0, 1.0, if used { lid } else { rgb(0x55585c) });
            }
        }
        Pickup::Crystal => {
            pn.grad(x1 - 12.0, cy + 10.0, 22.0, 9.0, 1.0, rgb(0xe0c27a), rgb(0x8a6c2c));
        }
        _ => {
            for k in 1..4 {
                let s = k as f32 * 9.0;
                pn.ring(px + 2.0, hy, s + 4.0, 1.0, clear(lid, 0.34 - 0.08 * k as f32));
            }
            pn.shape(&[(px, hy - 2.5), (px + 11.0, hy - 9.0), (px + 11.0, hy + 9.0), (px, hy + 2.5)], rgb(0xc4c8cc));
            pn.grad(px + 11.0, hy - 13.0, (x + w - px - 17.0).max(8.0), 26.0, 2.0, shade(lid, 0.15), shade(lid, -0.3));
            for k in 0..((x + w - px - 20.0) / 4.0).max(1.0) as usize {
                pn.line((px + 14.0 + k as f32 * 4.0, hy - 12.0), (px + 14.0 + k as f32 * 4.0, hy + 12.0), 1.0, clear(Color32::BLACK, 0.3));
            }
        }
    }
    // Hammer and felt.
    let held = pn.shared.is_held(last as u8);
    let hard = pn.v(HARD);
    let tip = between(rgb(0xe8dcc0), rgb(0x2c2c2e), 0.5 + 0.5 * hard);
    let ty = cy + if held { 30.0 } else { 40.0 };
    match m.start {
        Start::Hammer => {
            pn.line((hit, ty + 14.0), (x0 - 4.0, ty + 40.0), 5.0, rgb(0x9c7443));
            pn.grad(hit - 8.0, ty, 16.0, 22.0, 2.0, rgb(0xb48a55), rgb(0x7b5a30));
            pn.grad(hit - 7.0, ty - 9.0 - 3.0 * hard.max(0.0), 14.0, 11.0 + 3.0 * hard.max(0.0), 3.0, shade(tip, 0.2), shade(tip, -0.2));
        }
        Start::Tangent => {
            pn.grad(x0 + 2.0, cy - 32.0, 12.0, 22.0 + if held { 9.0 } else { 0.0 }, 2.0, rgb(0x2b2c2e), rgb(0x111112));
            pn.fill(x0 - 8.0, cy + 6.0, 34.0, 7.0, 1.0, rgb(0xa9adb1));
        }
        Start::Pad => {
            pn.line((hit, ty + 14.0), (x0 - 4.0, ty + 40.0), 4.0, rgb(0x888c90));
            pn.fill(hit - 8.0, cy + if held { 22.0 } else { 3.0 }, 16.0, 7.0, 3.0, rgb(0xe9dfc8));
        }
    }
    if m.damper > 0.0 && !matches!(m.body, Body::Free(_)) {
        let dx = x0 + (x1 - x0) * 0.80;
        let dy = cy + if held { 17.0 } else { 3.0 };
        pn.fill(dx - 11.0, dy, 22.0, 8.0, 2.0, rgb(0x8c2f2a));
        pn.fill(dx - 11.0, dy + 7.0, 22.0, 4.0, 1.0, rgb(0xb7a47d));
    }
    let name = format!("{}{}", wright_core::NOTES[last as usize % 12], last as i32 / 12 - 1);
    pn.text(x + 12.0, y + h - 13.0, 11.0, Al::Left, th.dim, &format!("The key you played last: {name}"));
    pn.text(
        x + w - 12.0,
        y + h - 13.0,
        11.0,
        Al::Right,
        clear(lid, 1.0),
        ["pickup", "plate", "coils", "crystal"][match m.pickup {
            Pickup::Coil => 0,
            Pickup::Plate => 1,
            Pickup::Bridge => 2,
            Pickup::Crystal => 3,
        }],
    );
}

/// The wave behind the pickup.
fn scope(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.glass(x, y, w, h);
    let lid = rgb(LIDS[pn.pick_of(MODEL).min(15)]);
    let most = (0..WAVE_LEN).map(|k| pn.probe(WAVE_AT + k).abs()).fold(0.02, f32::max);
    let top = pn.falling("scope", most).max(most);
    for k in 1..8 {
        pn.line((x + w * k as f32 / 8.0, y + 4.0), (x + w * k as f32 / 8.0, y + h - 4.0), 1.0, clear(pn.th.ink, 0.05));
    }
    pn.line((x + 4.0, y + h * 0.43), (x + w - 4.0, y + h * 0.43), 1.0, clear(pn.th.ink, 0.12));
    let points: Vec<_> = (0..WAVE_LEN)
        .map(|k| (x + 6.0 + (w - 12.0) * k as f32 / (WAVE_LEN - 1) as f32, y + h * 0.43 - 0.34 * h * pn.probe(WAVE_AT + k) / top))
        .collect();
    pn.path(&points, 5.0, clear(lid, 0.22));
    pn.path(&points, 1.6, shade(lid, 0.35));
    pn.text(x + 12.0, y + h - 11.0, 11.0, Al::Left, pn.th.dim, "What the pickup hears");
}

fn floor(pn: &mut Panel) {
    let y = 348.0;
    pn.surface(16.0, y, 1148.0, 308.0, Surface::Wood, rgb(0x4a2f1b));
    pn.grad(16.0, y, 1148.0, 60.0, 0.0, clear(Color32::BLACK, 0.45), clear(Color32::BLACK, 0.0));
    for k in 1..5 {
        pn.line((16.0, y + k as f32 * 62.0), (1164.0, y + k as f32 * 62.0), 1.5, clear(Color32::BLACK, 0.4));
    }
    let cable = |a: f32, b: f32| {
        let points: Vec<_> = (0..=16)
            .map(|k| {
                let t = k as f32 / 16.0;
                (a + (b - a) * t, y + 60.0 + 16.0 * (t * std::f32::consts::PI).sin())
            })
            .collect();
        pn.path(&points, 6.0, rgb(0x0e0e0f));
        pn.path(&points, 2.0, rgb(0x3a3b3d));
    };
    for k in 0..3 {
        cable(168.0 + k as f32 * 162.0, 192.0 + k as f32 * 162.0);
    }
    cable(656.0, 690.0);
    let foot = pn.probe(FOOT);
    pedal(pn, 30.0, y + 16.0, rgb(0x2f7d4f), WAH, WAH_KIND, &[WAH_DEPTH, WAH_PEAK, WAH_SPEED], "WAH", foot);
    pedal(pn, 192.0, y + 16.0, rgb(0xd9862a), DIRT, DIRT_KIND, &[DIRT_AMOUNT, DIRT_TONE], "DIRT", -1.0);
    pedal(pn, 354.0, y + 16.0, rgb(0x7a4bb0), PHASE, PHASE_KIND, &[PHASE_SPEED, PHASE_DEPTH, PHASE_BACK], "PHASER", -1.0);
    pedal(pn, 516.0, y + 16.0, rgb(0x2f7fae), WAVE, WAVE_KIND, &[WAVE_SPEED, WAVE_DEPTH, WAVE_MIX], "CHORUS", -1.0);
    pn.fill(30.0, y + 268.0, 628.0, 30.0, 4.0, clear(Color32::BLACK, 0.55));
    pn.text(42.0, y + 283.0, 11.5, Al::Left, rgb(0xd9d2c6), "The cable runs through");
    pn.pick_bare(ORDER, 176.0, y + 272.0, 250.0);
    amp_box(pn, 690.0, y + 10.0, 460.0, 288.0);
}

fn pedal(pn: &mut Panel, x: f32, y: f32, color: Color32, on: super::P, kind: super::P, knobs: &[super::P], name: &str, treadle: f32) {
    let (w, h) = (142.0, 242.0);
    draw::shadow(&pn.p, pn.rect(x, y + 6.0, w, h), 9.0, 12.0, Color32::BLACK);
    pn.grad(x, y, w, h, 9.0, shade(color, 0.16), shade(color, -0.28));
    pn.frame(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 8.0, 1.0, clear(Color32::WHITE, 0.22));
    for (sx, sy) in [(9.0, 9.0), (w - 9.0, 9.0), (9.0, h - 9.0), (w - 9.0, h - 9.0)] {
        pn.screw(x + sx, y + sy, 3.4);
    }
    pn.fill(x + 10.0, y + 18.0, w - 20.0, 92.0, 5.0, clear(Color32::BLACK, 0.34));
    let n = knobs.len() as f32;
    for (k, p) in knobs.iter().enumerate() {
        let kx = x + w * (k as f32 + 0.5) / n * 0.94 + w * 0.03;
        let (_, near) = pn.bare_knob(Knob::Plastic, rgb(0xf0ead8), *p as usize, kx, y + 46.0, 15.0);
        let text = if near { pn.defs[*p as usize].text(pn.v(*p), pn.defs) } else { pn.defs[*p as usize].name.into() };
        pn.write(Face::Round, kx, y + 73.0, 10.0, Al::Mid, rgb(0xf7f3ea), &text);
    }
    pn.pick_bare(kind, x + 14.0, y + 84.0, w - 28.0);
    pn.write(Face::Poster, x + w / 2.0, y + 132.0, 24.0, Al::Mid, rgb(0xfaf6ec), name);
    let lit = pn.on(on);
    pn.led(x + w / 2.0, y + 157.0, 4.5, rgb(0xff4030), lit as u8 as f32);
    if treadle >= 0.0 && lit {
        // Where the filter stands just now.
        pn.fill(x + 20.0, y + 170.0, w - 40.0, 4.0, 2.0, clear(Color32::BLACK, 0.5));
        pn.fill(x + 20.0 + (w - 52.0) * treadle.clamp(0.0, 1.0), y + 167.0, 12.0, 10.0, 2.0, rgb(0xf6e7b0));
    }
    let (cx, cy) = (x + w / 2.0, y + 204.0);
    let r = pn.touch(("step", name), pn.rect(x + 14.0, y + 178.0, w - 28.0, 52.0), Sense::click());
    if r.clicked() {
        pn.set(on, !lit as u8 as f32);
    }
    draw::disc(&pn.p, pn.at(cx, cy + 3.0), 22.0, |_, _| clear(Color32::BLACK, 0.5));
    let down = r.is_pointer_button_down_on();
    draw::disc(&pn.p, pn.at(cx, cy), 20.0, |a, t| shade(CHROME, 0.4 * (a * std::f32::consts::TAU * 2.0 + 0.8).cos() * t - 0.05));
    draw::disc(&pn.p, pn.at(cx, cy + if down { 1.5 } else { 0.0 }), 13.0, |a, t| {
        shade(rgb(0xd8dce0), 0.25 * -(a * std::f32::consts::TAU).sin() * t)
    });
}

fn amp_box(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    draw::shadow(&pn.p, pn.rect(x, y + 6.0, w, h), 10.0, 14.0, Color32::BLACK);
    pn.surface(x, y, w, h, Surface::Felt, rgb(0x24272b));
    pn.frame(x, y, w, h, 6.0, 2.0, rgb(0x0a0a0b));
    pn.surface(x + 10.0, y + 10.0, w - 20.0, 88.0, Surface::Brushed, rgb(0x2a2c30));
    pn.frame(x + 10.0, y + 10.0, w - 20.0, 88.0, 3.0, 1.0, shade(CHROME, -0.2));
    pn.knob_grid(
        &[GAIN as usize, AMP_BASS as usize, AMP_MIDDLE as usize, AMP_TREBLE as usize, MIC as usize, BLEND as usize, LEVEL as usize],
        x + 14.0,
        y + 42.0,
        w - 28.0,
        7,
        19.0,
        60.0,
    );
    // Cloth and what stands behind it.
    let (gx, gy, gw, gh) = (x + 12.0, y + 106.0, w - 24.0, h - 150.0);
    let kind = pn.pick_of(CABINET);
    let cloth = [rgb(0x3a3d41), rgb(0x55504a), rgb(0x8f9398), rgb(0xa08a5e), rgb(0x2d3a4d), rgb(0x1f2123), rgb(0x4a3a30), rgb(0x6d2f26)]
        [kind.min(7)];
    pn.surface(gx, gy, gw, gh, Surface::Tweed, cloth);
    pn.grad(gx, gy, gw, gh, 0.0, clear(Color32::BLACK, 0.35), clear(Color32::BLACK, 0.1));
    let level = pn.falling("cone", pn.shared.peaks[2].get().max(pn.shared.peaks[3].get())).min(1.0);
    let cones: &[(f32, f32)] = match kind {
        0 => &[],
        2 | 6 => &[(0.28, 52.0), (0.72, 52.0)],
        3 | 7 => &[(0.5, 46.0)],
        4 => &[(0.5, 62.0)],
        _ => &[(0.14, 46.0), (0.38, 46.0), (0.62, 46.0), (0.86, 46.0)],
    };
    for (q, r) in cones {
        let (cx, cy) = (gx + gw * q, gy + gh / 2.0);
        let move_by = 1.0 + 0.05 * level * (pn.time as f32 * 41.0).sin();
        pn.circle(cx, cy, *r, clear(Color32::BLACK, 0.45));
        pn.ring(cx, cy, r * 0.95, 2.5, clear(Color32::WHITE, 0.16));
        pn.ring(cx, cy, r * 0.80, 1.0, clear(Color32::BLACK, 0.5));
        pn.ring(cx, cy, r * 0.62 * move_by, 1.4, clear(Color32::WHITE, 0.20));
        pn.circle(cx, cy, r * 0.30 * move_by, clear(Color32::BLACK, 0.45));
        if level > 0.02 {
            pn.glow(cx, cy, r * 1.1, clear(th.accent, 0.16 * level));
        }
    }
    if kind == 0 {
        pn.text(gx + gw / 2.0, gy + gh / 2.0, 13.0, Al::Mid, rgb(0xd0d3d6), "No speaker: straight to the desk");
    }
    pn.pick_bare(CABINET, x + 14.0, y + h - 32.0, 170.0);
    pn.text(x + 204.0, y + h - 21.0, 11.0, Al::Left, th.dim, "Turning speaker");
    pn.choice(TURN, x + 294.0, y + h - 33.0, w - 308.0, 24.0);
}

/// Tables with one bar for each of the 88 keys.
fn every_key(pn: &mut Panel) {
    let th = pn.th;
    let (x, y, w, h) = (16.0, 348.0, 1148.0, 308.0);
    pn.group(x, y, w, h, "");
    let which = (pn.num("which") as usize).min(PER_KEY.len() - 1);
    for (k, (_, name, ..)) in PER_KEY.iter().enumerate() {
        if pn.button(name, x + 14.0 + k as f32 * 104.0, y + 12.0, 100.0, 24.0, which == k) {
            pn.set_num("which", k as f32);
        }
    }
    let (table, name, low, high) = PER_KEY[which];
    let (gx, gy, gw, gh) = (x + 14.0, y + 46.0, w - 28.0, h - 86.0);
    pn.glass(gx, gy, gw, gh);
    for k in (24..108).step_by(12) {
        let kx = gx + 3.0 + (gw - 6.0) * (k as f32 - 21.0) / 88.0;
        pn.line((kx, gy + 2.0), (kx, gy + gh - 2.0), 1.0, clear(th.ink, 0.10));
        pn.text(kx + 4.0, gy + gh - 9.0, 10.0, Al::Left, clear(th.dim, 0.8), &format!("C{}", k / 12 - 1));
    }
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(th.ink, 0.2));
    let hit = pn.bars(table, gx + 3.0, gy + 4.0, gw - 6.0, gh - 8.0, 88, (low, high), 0.0, th.accent);
    let data = pn.shared.array(table).unwrap_or_else(|| vec![0.0; 88]);
    let text = match hit {
        Some(k) => {
            let v = data.get(k).copied().unwrap_or(0.0);
            let unit = match which {
                0 => format!("{v:+.1} dB"),
                1 => format!("{v:+.1} cents"),
                _ => format!("{:+.0} %", v * 100.0),
            };
            format!("{}{}: {unit}", wright_core::NOTES[(k + 21) % 12], (k + 21) / 12 - 1)
        }
        None => format!("{} of each of the 88 keys", name),
    };
    let by = y + h - 32.0;
    pn.text(gx, by + 12.0, 12.0, Al::Left, if hit.is_some() { th.accent } else { th.dim }, &text);
    if pn.button("Smooth", x + w - 270.0, by, 80.0, 24.0, false) {
        let s: Vec<f32> = (0..88usize).map(|k| (0..5usize).map(|j| data[(k + j).saturating_sub(2).min(87)]).sum::<f32>() / 5.0).collect();
        pn.shared.set_array(table, s);
        pn.mem.touched = true;
    }
    if pn.button("Chance", x + w - 186.0, by, 80.0, 24.0, false) {
        let mut rng = wright_dsp::Rng::new((pn.time * 1000.0) as u32 | 1);
        pn.shared.set_array(table, data.iter().map(|v| (v + rng.bell() * (high - low) * 0.05).clamp(low, high)).collect());
        pn.mem.touched = true;
    }
    if pn.button("Reset", x + w - 102.0, by, 80.0, 24.0, false) {
        pn.shared.set_array(table, vec![0.0; 88]);
        pn.mem.touched = true;
    }
}

//! The face of Pipewright: a gothic front whose pipes light up as they speak, the stop knobs of
//! three manuals and the pedal, and behind them the workshop and the church.

use super::P::*;
use super::ranks::{Kind, RANKS, TONES};
use super::{
    BOXES, DIVISIONS, DRAWN, EXTRAS, FRONT, KEYS, MEMORIES, MEMORIES_AT, MEMORY, PLACED, PLACES, SINGLE, STOPS, USUAL, VOICED, WIND_AT,
    side, usual,
};
use wright_core::face::*;

const IVORY: Color32 = rgb(0xf3ead2);
const GOLD: Color32 = rgb(0xd8b45a);
const OAK: Color32 = rgb(0x4b3019);
const INK: Color32 = rgb(0x241a12);
const RED: Color32 = rgb(0xa3231f);
const TAU: f32 = std::f32::consts::TAU;

pub fn draw(pn: &mut Panel) {
    front(pn, 16.0, 10.0, 1208.0, 196.0);
    zones(pn, 24.0, 212.0, 1192.0);
    pn.keys(24.0, 222.0, 1192.0, 54.0, 24, 96);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Stops", "Pipes", "Wind and church"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 134.0, 285.0, 130.0, 25.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    let hint = [
        "Pull the knobs; press Set and then a number to keep what is drawn",
        "Choose a place on the left, then the rank that shall stand there",
        "Pipes slow the wind down, and the wind bends the pipes",
    ][tab.min(2)];
    pn.text(1224.0, 298.0, 11.5, Al::Right, pn.th.dim, hint);
    match tab {
        0 => stops(pn, 318.0),
        1 => pipes(pn, 318.0),
        _ => church(pn, 318.0),
    }
}

/// The front of the organ with 61 pipes in the order of the chosen case.
fn front(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x, y, w, h, 3.0, rgb(0x171a2a), rgb(0x0a0a10));
    let loud = pn.falling("light", pn.shared.peaks[2].get().max(pn.shared.peaks[3].get())).min(1.0);
    let cx = x + w / 2.0;
    // Arches of the vault behind.
    for k in 0..5 {
        let (ax, half) = (x + w * (k as f32 + 0.5) / 5.0, w / 10.0 - 4.0);
        let arch = |side: f32| -> Vec<(f32, f32)> {
            (0..=16)
                .map(|i| {
                    let a = i as f32 / 16.0 * 1.05;
                    (ax + side * half * (2.0 * a.cos() - 1.0), y + h * 0.70 - half * 1.15 * a.sin())
                })
                .collect()
        };
        for s in [-1.0, 1.0] {
            pn.path(&arch(s), 5.0, rgb(0x262a3d));
            pn.path(&arch(s), 1.5, rgb(0x3a4060));
        }
    }
    // The rose window, brighter while the organ plays.
    let (rx, ry, r) = (cx, y + 56.0, 44.0);
    pn.glow(rx, ry, 130.0, clear(rgb(0x5a78d8), 0.22 + 0.35 * loud));
    pn.circle(rx, ry, r + 4.0, rgb(0x23273a));
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let c = [rgb(0xb8342c), rgb(0x2f55b8), rgb(0xd9a53a), rgb(0x2c7a5a)][k % 4];
        let c = between(shade(c, -0.35), shade(c, 0.2), 0.35 + 0.65 * loud);
        let at = |q: f32, d: f32| (rx + q * (a + d).cos(), ry + q * (a + d).sin());
        pn.shape(&[at(r * 0.36, 0.0), at(r * 0.80, -0.20), at(r * 0.96, 0.0), at(r * 0.80, 0.20)], c);
        let (px, py) = at(r * 0.88, TAU / 24.0);
        pn.circle(px, py, 3.6, shade(c, 0.1));
    }
    pn.circle(rx, ry, r * 0.30, between(rgb(0x8a6420), rgb(0xffe6a0), 0.3 + 0.7 * loud));
    pn.ring(rx, ry, r * 0.33, 1.5, rgb(0x23273a));

    let case = pn.pick_of(CASE);
    let base = y + h - 34.0;
    let half = w / 2.0 - 30.0;
    let shown = if case == 4 { 2 } else { case };
    let place = |key: usize| cx + half * side(shown, key, 3).clamp(-1.0, 1.0);
    let step = if shown < 2 { half * 0.85 / 30.0 } else { half * 2.0 / 60.0 };
    // Wooden posts between the fields.
    for k in 0..=8 {
        let px = x + 8.0 + (w - 16.0) * k as f32 / 8.0;
        if (px - cx).abs() > 60.0 || shown > 1 {
            pn.grad(px - 4.0, y + 34.0, 8.0, h - 60.0, 1.0, shade(OAK, 0.15), shade(OAK, -0.25));
            pn.shape(&[(px - 7.0, y + 34.0), (px, y + 12.0), (px + 7.0, y + 34.0)], shade(OAK, 0.2));
            pn.circle(px, y + 11.0, 2.5, GOLD);
        }
    }
    for key in 0..KEYS {
        let px = place(key);
        let t = key as f32 / 60.0;
        let long = 28.0 + 100.0 * 2f32.powf(-t * 2.2) + 6.0 * (key as f32 * 0.52).cos();
        let wide = (step * 0.88 * (1.0 - 0.30 * t)).min(17.0);
        let level = pn.probe(FRONT + key).sqrt().min(1.0);
        let metal = between(rgb(0xb9bcc4), rgb(0xffe3a0), level * 0.8);
        let top = base - long;
        if level > 0.03 {
            pn.glow(px, base - 16.0, 30.0, clear(rgb(0xffc860), 0.55 * level));
        }
        // Lighter on the left, as from a window.
        pn.fill(px - wide / 2.0, top, wide, long - 14.0, 1.0, shade(metal, -0.30));
        pn.fill(px - wide * 0.34, top, wide * 0.42, long - 14.0, 1.0, metal);
        pn.fill(px - wide * 0.24, top, wide * 0.14, long - 14.0, 0.5, shade(metal, 0.4));
        pn.fill(px - wide / 2.0, top, wide, 2.0, 0.0, rgb(0x2a2c34));
        // Mouth and foot.
        pn.shape(
            &[(px - wide / 2.0, base - 14.0), (px + wide / 2.0, base - 14.0), (px + wide * 0.16, base), (px - wide * 0.16, base)],
            shade(metal, -0.12),
        );
        pn.shape(&[(px - wide * 0.32, base - 15.0), (px, base - 15.0 - wide * 0.7), (px + wide * 0.32, base - 15.0)], shade(metal, -0.5));
        pn.fill(px - wide * 0.34, base - 15.0, wide * 0.68, 2.2, 0.0, if level > 0.03 { rgb(0xfff2c8) } else { rgb(0x16171c) });
    }
    // The beam below, with its row of quatrefoils.
    pn.surface(x, base, w, 34.0, Surface::Wood, OAK);
    pn.fill(x, base, w, 2.0, 0.0, GOLD);
    pn.fill(x, base + 30.0, w, 1.5, 0.0, shade(GOLD, -0.3));
    for k in 0..38 {
        let qx = x + 20.0 + k as f32 * (w - 40.0) / 37.0;
        if (qx - cx).abs() < 120.0 {
            continue;
        }
        for (dx, dy) in [(-3.2, 0.0), (3.2, 0.0), (0.0, -3.2), (0.0, 3.2)] {
            pn.circle(qx + dx, base + 16.0 + dy, 3.4, shade(OAK, -0.4));
        }
        pn.circle(qx, base + 16.0, 1.6, GOLD);
    }
    pn.write(Face::Serif, cx, base + 17.0, 20.0, Al::Mid, GOLD, "Pipewright");
}

/// Which part of the keyboard belongs to which division.
fn zones(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let black = |k: i32| matches!(k.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
    let whites = (24..=96).filter(|k| !black(*k)).count() as f32;
    let place = |k: i32| x + w * (24..k.clamp(24, 97)).filter(|j| !black(*j)).count() as f32 / whites;
    let play = pn.pick_of(PLAY);
    let feet = pn.v(FEET_BELOW) as i32;
    let parts = if play == 3 {
        [(24, 24, "", GOLD), (24, 97, "Channel 1 Great, 2 Swell, 3 Choir, 4 Pedal", GOLD)]
    } else {
        [(24, feet, "Pedal", rgb(0x7f93c9)), (feet.max(24), 97, DIVISIONS[play], GOLD)]
    };
    for (a, b, name, c) in parts {
        let (l, r) = (place(a), place(b));
        if r - l > 4.0 {
            pn.fill(l + 1.0, y - 4.0, r - l - 2.0, 13.0, 1.0, shade(c, -0.15));
            pn.text((l + r) / 2.0, y + 2.2, 10.0, Al::Mid, INK, name);
        }
    }
}

fn placed(pn: &Panel) -> Vec<usize> {
    let table = pn.shared.array(PLACED).filter(|d| d.len() == STOPS).unwrap_or_else(usual);
    table.iter().map(|x| (x.max(0.0) as usize).min(RANKS.len() - 1)).collect()
}

/// Stops and extras of a memory, empty when nothing has been kept there.
fn memory(pn: &Panel, k: usize) -> Vec<f32> {
    let all = pn.shared.array(MEMORIES_AT).filter(|d| d.len() == MEMORIES * MEMORY).unwrap_or_else(|| vec![0.0; MEMORIES * MEMORY]);
    all[k * MEMORY..(k + 1) * MEMORY].to_vec()
}

/// The hand takes over what a memory has drawn, so that it can be changed.
fn by_hand(pn: &mut Panel) {
    let now = pn.v(MEMORY_NOW) as usize;
    if now > 0 {
        for (k, x) in memory(pn, now - 1).into_iter().enumerate() {
            let to = if k < STOPS { G1 as usize + k } else { S_G as usize + k - STOPS };
            pn.set(to, x);
        }
        pn.set(MEMORY_NOW, 0.0);
    }
}

fn is_drawn(pn: &Panel, k: usize) -> bool {
    match pn.v(MEMORY_NOW) as usize {
        0 => pn.on(if k < STOPS { G1 as usize + k } else { S_G as usize + k - STOPS }),
        m => memory(pn, m - 1)[k] > 0.5,
    }
}

fn family(rank: usize) -> Color32 {
    match TONES[RANKS[rank].tone as usize].kind {
        Kind::Principal => INK,
        Kind::Flute => rgb(0x1d4a6e),
        Kind::String => rgb(0x2f5d38),
        Kind::Reed => RED,
    }
}

fn stops(pn: &mut Panel, y: f32) {
    let ranks = placed(pn);
    let (bw, cw, rh) = (246.0, 121.0, 29.0);
    let drawn: Vec<bool> = if pn.v(MEMORY_NOW) < 1.0 {
        (0..STOPS).map(|k| pn.on(G1 as usize + k)).collect()
    } else {
        memory(pn, pn.v(MEMORY_NOW) as usize - 1)[..STOPS].iter().map(|x| *x > 0.5).collect()
    };
    for d in 0..4 {
        let bx = 16.0 + d as f32 * (bw + 5.0);
        pn.surface(bx, y, bw, 232.0, Surface::Wood, OAK);
        pn.frame(bx, y, bw, 232.0, 2.0, 1.0, shade(GOLD, -0.4));
        pn.write(Face::Serif, bx + bw / 2.0, y + 13.0, 15.0, Al::Mid, GOLD, DIVISIONS[d]);
        for k in 0..PLACES {
            let i = d * PLACES + k;
            let (kx, ky) = (bx + 2.0 + (k % 2) as f32 * cw, y + 25.0 + (k / 2) as f32 * rh);
            let r = pn.touch(("stop", i), pn.rect(kx, ky, cw, rh - 1.0), Sense::click());
            if r.clicked() {
                by_hand(pn);
                pn.set(G1 as usize + i, !drawn[i] as u8 as f32);
            }
            let on = drawn[i];
            let sounds = pn.probe(DRAWN + i) > 0.5;
            let rank = &RANKS[ranks[i]];
            // The shaft shows how far the knob has been pulled.
            let out = if on { 7.0 } else { 0.0 };
            let (cx, cy) = (kx + 15.0, ky + rh / 2.0 - 1.0);
            pn.circle(cx, cy, 11.5, rgb(0x120b06));
            pn.glow(cx + 2.0 + out * 0.4, cy + 3.0 + out * 0.6, 14.0 + out, Color32::from_black_alpha(150));
            let c = if on || sounds { shade(IVORY, 0.05) } else { shade(IVORY, -0.20) };
            pn.circle(cx, cy, 10.5 + out * 0.16, shade(c, -0.35));
            pn.circle(cx - 0.6, cy - 0.8, 9.6 + out * 0.16, c);
            if on || sounds {
                pn.ring(cx, cy, 11.6, 1.6, if on { GOLD } else { rgb(0x7f93c9) });
            }
            pn.fill(
                kx + 30.0,
                ky + 2.0,
                cw - 34.0,
                rh - 6.0,
                2.0,
                if on { IVORY } else { shade(IVORY, if r.hovered() { -0.14 } else { -0.24 }) },
            );
            let ink = family(ranks[i]);
            pn.write(Face::Serif, kx + 34.0, ky + 8.2, if rank.name.len() > 13 { 9.8 } else { 10.8 }, Al::Left, ink, rank.name);
            pn.write(Face::Serif, kx + cw - 8.0, ky + 19.8, 9.0, Al::Right, clear(ink, 0.8), &format!("{}'", rank.feet));
        }
    }
    treadles(pn, 1022.0, y, 202.0, 232.0);

    // Couplers and tremulants.
    let cy = y + 240.0;
    pn.group(16.0, cy, 1208.0, 66.0, "");
    let names = [
        "Swell to Great",
        "Choir to Great",
        "Choir to Swell",
        "Great to Pedal",
        "Swell to Pedal",
        "Choir to Pedal",
        "Swell to Great 16",
        "Swell to Great 4",
        "Swell 16",
        "Swell 4",
        "Top note on Swell",
        "Low note on Pedal",
        "Tremulant Great",
        "Tremulant Swell",
        "Tremulant Choir",
    ];
    for (k, name) in names.iter().enumerate() {
        let (tx, ty) = (24.0 + (k % 8) as f32 * 149.5, cy + 8.0 + (k / 8) as f32 * 27.0);
        let on = is_drawn(pn, STOPS + k);
        let r = pn.touch(("extra", k), pn.rect(tx, ty, 145.0, 23.0), Sense::click());
        if r.clicked() {
            by_hand(pn);
            pn.set(S_G as usize + k, !on as u8 as f32);
        }
        let c = if on { IVORY } else { shade(IVORY, if r.hovered() { -0.40 } else { -0.52 }) };
        pn.grad(tx, ty, 145.0, 23.0, 2.0, shade(c, if on { -0.10 } else { 0.08 }), c);
        pn.write(Face::Serif, tx + 72.0, ty + 11.5, 11.5, Al::Mid, if k >= 12 { rgb(0x4a1412) } else { INK }, name);
    }
    let _ = EXTRAS;

    // Pistons for the memories.
    let my = cy + 74.0;
    pn.group(16.0, my, 1208.0, 60.0, "");
    let now = pn.v(MEMORY_NOW) as usize;
    let set = pn.num("set") > 0.5;
    if pn.button("Set", 28.0, my + 18.0, 58.0, 26.0, set) {
        pn.set_num("set", if set { 0.0 } else { 1.0 });
    }
    // Eight banks of sixteen.
    let banks = MEMORIES / 16;
    let bank = (pn.num("bank") as usize).min(banks - 1);
    for (sign, step, bx) in [("<", banks - 1, 780.0), (">", 1, 832.0)] {
        if pn.button(sign, bx, my + 20.0, 20.0, 22.0, false) {
            pn.set_num("bank", ((bank + step) % banks) as f32);
        }
    }
    pn.write(Face::Serif, 816.0, my + 31.0, 14.0, Al::Mid, GOLD, &["A", "B", "C", "D", "E", "F", "G", "H"][bank.min(7)].to_string());
    for i in 0..16 {
        let k = bank * 16 + i;
        let (px, py) = (112.0 + i as f32 * 43.0, my + 30.0);
        let used = memory(pn, k).iter().any(|x| *x > 0.5);
        let r = pn.touch(("memory", k), pn.rect(px - 17.0, py - 17.0, 34.0, 34.0), Sense::click());
        if r.clicked() {
            if set {
                let keep: Vec<f32> = (0..MEMORY).map(|i| is_drawn(pn, i) as u8 as f32).collect();
                let mut all =
                    pn.shared.array(MEMORIES_AT).filter(|d| d.len() == MEMORIES * MEMORY).unwrap_or_else(|| vec![0.0; MEMORIES * MEMORY]);
                all[k * MEMORY..(k + 1) * MEMORY].copy_from_slice(&keep);
                pn.shared.set_array(MEMORIES_AT, all);
                pn.mem.touched = true;
                pn.set_num("set", 0.0);
            } else {
                pn.set(MEMORY_NOW, (k + 1) as f32);
            }
        }
        let on = now == k + 1;
        pn.circle(px, py + 1.5, 16.0, rgb(0x0a0705));
        pn.circle(
            px,
            py,
            14.5,
            shade(
                IVORY,
                if on {
                    0.05
                } else if r.hovered() {
                    -0.12
                } else {
                    -0.26
                },
            ),
        );
        pn.ring(
            px,
            py,
            15.5,
            1.5,
            if on {
                GOLD
            } else if set {
                RED
            } else {
                rgb(0x3a2a1a)
            },
        );
        pn.write(Face::Serif, px, py, 13.0, Al::Mid, if used { INK } else { clear(INK, 0.45) }, &(i + 1).to_string());
    }
    if pn.button("By hand", 860.0, my + 18.0, 84.0, 26.0, now == 0) && now > 0 {
        by_hand(pn);
    }
    if pn.button("Cancel", 952.0, my + 18.0, 84.0, 26.0, false) {
        pn.set(MEMORY_NOW, 0.0);
        for k in 0..MEMORY {
            pn.set(if k < STOPS { G1 as usize + k } else { S_G as usize + k - STOPS }, 0.0);
        }
        pn.set(CRESC, 0.0);
        pn.set(TUTTI, 0.0);
    }
    let on = pn.on(TUTTI);
    if pn.button("Tutti", 1044.0, my + 18.0, 84.0, 26.0, on) {
        pn.set(TUTTI, !on as u8 as f32);
    }
    let count = (0..STOPS).filter(|k| pn.probe(DRAWN + k) > 0.5).count();
    pn.write(Face::Serif, 1212.0, my + 31.0, 13.0, Al::Right, pn.th.dim, &format!("{count} stops"));
}

/// Three pedals for the feet: the crescendo and the two boxes.
fn treadles(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.surface(x, y, w, h, Surface::Wood, shade(OAK, -0.1));
    pn.frame(x, y, w, h, 2.0, 1.0, shade(GOLD, -0.4));
    for (k, (p, name)) in [(CRESC, "Crescendo"), (BOX_S, "Swell"), (BOX_C, "Choir")].into_iter().enumerate() {
        let (px, pw) = (x + 8.0 + k as f32 * 63.0, 58.0);
        pn.write(Face::Serif, px + pw / 2.0, y + 13.0, 11.5, Al::Mid, GOLD, name);
        let (top, long) = (y + 26.0, h - 62.0);
        let r = pn.touch(("treadle", k), pn.rect(px, top, pw, long), Sense::click_and_drag());
        let mut n = pn.v(p);
        if (r.dragged() || r.is_pointer_button_down_on())
            && let Some(at) = r.interact_pointer_pos()
        {
            n = (1.0 - (at.y - pn.at(0.0, top + 8.0).y) / (long - 16.0)).clamp(0.0, 1.0);
            pn.set(p, n);
        }
        pn.fill(px, top, pw, long, 3.0, rgb(0x0b0806));
        let lean = 7.0 * (n - 0.5);
        pn.shape(
            &[
                (px + 6.0 + lean.max(0.0), top + 6.0),
                (px + pw - 6.0 - lean.max(0.0), top + 6.0),
                (px + pw - 6.0 + lean.min(0.0), top + long - 6.0),
                (px + 6.0 - lean.min(0.0), top + long - 6.0),
            ],
            rgb(0x35302b),
        );
        for i in 0..11 {
            let ly = top + 18.0 + i as f32 * (long - 36.0) / 10.0;
            pn.line((px + 15.0, ly), (px + pw - 15.0, ly), 3.0, rgb(0x171412));
        }
        // How far the box really is open, with the foot pedal of the player.
        let real = if k == 0 { n } else { pn.probe(BOXES + k - 1) };
        pn.fill(px + 8.0, top + 6.0 + (long - 16.0) * (1.0 - real), pw - 16.0, 4.0, 1.0, GOLD);
        pn.text(px + pw / 2.0, y + h - 22.0, 11.0, Al::Mid, IVORY, &pn.defs[p as usize].text(n, pn.defs));
    }
    pn.text(x + w / 2.0, y + h - 8.0, 9.5, Al::Mid, clear(IVORY, 0.6), "Controller 11 moves the Swell too");
}

fn pipes(pn: &mut Panel, y: f32) {
    let th = pn.th;
    let ranks = placed(pn);
    let here = (pn.num("place") as usize).min(STOPS - 1);
    pn.group(16.0, y, 470.0, 246.0, "");
    for d in 0..4 {
        let bx = 24.0 + d as f32 * 114.5;
        pn.write(Face::Serif, bx + 55.0, y + 12.0, 13.0, Al::Mid, GOLD, DIVISIONS[d]);
        for k in 0..PLACES {
            let i = d * PLACES + k;
            let ky = y + 23.0 + k as f32 * 15.6;
            let r = pn.touch(("place", i), pn.rect(bx, ky, 111.0, 15.0), Sense::click());
            if r.clicked() {
                pn.set_num("place", i as f32);
            }
            let c = if here == i { GOLD } else { shade(IVORY, if r.hovered() { -0.12 } else { -0.24 }) };
            pn.fill(bx, ky, 111.0, 14.6, 1.0, c);
            pn.write(
                Face::Serif,
                bx + 4.0,
                ky + 7.3,
                10.0,
                Al::Left,
                family(ranks[i]),
                &format!("{} {}'", RANKS[ranks[i]].name, RANKS[ranks[i]].feet),
            );
        }
    }
    pn.group(494.0, y, 730.0, 246.0, "");
    pn.write(
        Face::Serif,
        504.0,
        y + 12.0,
        13.0,
        Al::Left,
        GOLD,
        &format!("What stands in {} {}", DIVISIONS[here / PLACES], here % PLACES + 1),
    );
    for (k, (name, c)) in [("Principals", rgb(0xb9ab8a)), ("Flutes", rgb(0x6fa8d6)), ("Strings", rgb(0x7fbb8a)), ("Reeds", rgb(0xe0695f))]
        .into_iter()
        .enumerate()
    {
        pn.circle(870.0 + k as f32 * 90.0, y + 12.0, 4.0, c);
        pn.text(878.0 + k as f32 * 90.0, y + 12.0, 10.5, Al::Left, th.dim, name);
    }
    for (k, rank) in RANKS.iter().enumerate() {
        let (cx, cy) = (502.0 + (k % 6) as f32 * 119.5, y + 24.0 + (k / 6) as f32 * 15.6);
        let r = pn.touch(("rank", k), pn.rect(cx, cy, 116.0, 15.0), Sense::click());
        if r.clicked() {
            let mut table: Vec<f32> = ranks.iter().map(|x| *x as f32).collect();
            table[here] = k as f32;
            pn.shared.set_array(PLACED, table);
            pn.mem.touched = true;
        }
        let on = ranks[here] == k;
        pn.fill(cx, cy, 116.0, 14.6, 1.0, if on { GOLD } else { shade(th.panel, if r.hovered() { 0.22 } else { 0.09 }) });
        let c = match TONES[rank.tone as usize].kind {
            Kind::Principal => rgb(0xe6dcc0),
            Kind::Flute => rgb(0x8cc0ea),
            Kind::String => rgb(0x98d2a4),
            Kind::Reed => rgb(0xf08a80),
        };
        pn.write(Face::Serif, cx + 4.0, cy + 7.3, 10.0, Al::Left, if on { INK } else { c }, &format!("{} {}'", rank.name, rank.feet));
    }

    // How the 56 places are voiced.
    let gy = y + 254.0;
    pn.group(16.0, gy, 1208.0, 136.0, "");
    let which = (pn.num("which") as usize).min(VOICED.len() + SINGLE.len() - 1);
    for (k, (_, name, ..)) in VOICED.iter().chain(&SINGLE).enumerate() {
        let wide = if k < VOICED.len() { 72.0 } else { 84.0 };
        let bx = if k < VOICED.len() { 26.0 + k as f32 * 75.0 } else { 490.0 + (k - VOICED.len()) as f32 * 87.0 };
        if pn.button(&format!("{name} "), bx, gy + 8.0, wide, 22.0, which == k) {
            pn.set_num("which", k as f32);
        }
    }
    pn.glass(26.0, gy + 36.0, 1188.0, 92.0);
    if which >= VOICED.len() {
        single(pn, gy, here, which - VOICED.len(), ranks[here]);
        return;
    }
    let (table, name, low, high) = VOICED[which];
    for d in 1..4 {
        pn.fill(28.0 + 1184.0 * d as f32 / 4.0 - 0.7, gy + 38.0, 1.4, 88.0, 0.0, clear(th.ink, 0.25));
    }
    let bw = 1184.0 / STOPS as f32;
    pn.fill(28.0 + bw * here as f32, gy + 38.0, bw, 88.0, 0.0, clear(GOLD, 0.12));
    pn.line((28.0, gy + 82.0), (1212.0, gy + 82.0), 1.0, clear(th.ink, 0.15));
    let hit = pn.bars(table, 28.0, gy + 38.0, 1184.0, 88.0, STOPS, (low, high), 0.0, GOLD);
    let text = match hit {
        Some(k) => {
            let v = pn.shared.array(table).and_then(|d| d.get(k).copied()).unwrap_or(0.0);
            let unit = match which {
                0 => format!("{v:+.1} dB"),
                4 => format!("{v:+.1} cents"),
                _ => format!("{:+.0} %", v * 100.0),
            };
            format!("{} {} {}': {unit}", DIVISIONS[k / PLACES], RANKS[ranks[k]].name, RANKS[ranks[k]].feet)
        }
        None => format!("{name} of each stop, from Great to Pedal"),
    };
    pn.text(764.0, gy + 19.0, 12.0, Al::Left, if hit.is_some() { GOLD } else { th.dim }, &text);
    if pn.button("Reset", 1034.0, gy + 8.0, 84.0, 22.0, false) {
        pn.shared.set_array(table, vec![0.0; STOPS]);
        pn.mem.touched = true;
    }
    if pn.button("Usual stops", 1124.0, gy + 8.0, 90.0, 22.0, false) {
        pn.shared.set_array(PLACED, USUAL.iter().map(|x| *x as f32).collect());
        pn.mem.touched = true;
    }
}

/// The 61 pipes of one stop, each with its own bar.
fn single(pn: &mut Panel, gy: f32, here: usize, which: usize, rank: usize) {
    let (base, name, low, high) = SINGLE[which];
    let table = format!("{base} {here}");
    for k in (0..KEYS).step_by(12) {
        pn.fill(28.0 + 1184.0 * k as f32 / KEYS as f32 - 0.5, gy + 38.0, 1.0, 88.0, 0.0, clear(pn.th.ink, 0.2));
        pn.text(32.0 + 1184.0 * k as f32 / KEYS as f32, gy + 119.0, 9.5, Al::Left, pn.th.dim, &format!("C{}", 2 + k / 12));
    }
    pn.line((28.0, gy + 82.0), (1212.0, gy + 82.0), 1.0, clear(pn.th.ink, 0.15));
    let hit = pn.bars(&table, 28.0, gy + 38.0, 1184.0, 88.0, KEYS, (low, high), 0.0, GOLD);
    let stop = format!("{} {}'", RANKS[rank].name, RANKS[rank].feet);
    let text = match hit {
        Some(k) => {
            let v = pn.shared.array(&table).and_then(|d| d.get(k).copied()).unwrap_or(0.0);
            let value = match which {
                0 => format!("{v:+.1} dB"),
                1 => format!("{:+.0} %", v * 100.0),
                _ => format!("{v:+.1} cents"),
            };
            format!("{stop}, pipe {}: {value}", k + 1)
        }
        None => format!("{name} in {stop}"),
    };
    pn.text(764.0, gy + 19.0, 12.0, Al::Left, if hit.is_some() { GOLD } else { pn.th.dim }, &text);
    if pn.button("Reset", 1034.0, gy + 8.0, 84.0, 22.0, false) {
        pn.shared.set_array(&table, vec![0.0; KEYS]);
        pn.mem.touched = true;
    }
}

fn church(pn: &mut Panel, y: f32) {
    let th = pn.th;
    let r = 21.0;
    // Four gauges, as wind makers use them: water in a glass pipe.
    pn.group(16.0, y, 596.0, 190.0, "Wind");
    for d in 0..4 {
        let gx = 40.0 + d as f32 * 34.0;
        let p = pn.probe(WIND_AT + d).clamp(0.4, 1.6);
        pn.grad(gx - 7.0, y + 36.0, 14.0, 118.0, 7.0, clear(IVORY, 0.16), clear(IVORY, 0.06));
        pn.frame(gx - 7.0, y + 36.0, 14.0, 118.0, 7.0, 1.0, clear(IVORY, 0.4));
        let top = y + 154.0 - 114.0 * ((p - 0.5) / 1.1).clamp(0.02, 1.0);
        pn.grad(gx - 5.0, top, 10.0, y + 152.0 - top, 4.0, rgb(0x9fc3ff), rgb(0x3d62b8));
        pn.text(gx, y + 168.0, 10.0, Al::Mid, th.dim, ["Gt", "Sw", "Ch", "Pd"][d]);
    }
    pn.knob_grid(
        &[WIND as usize, SAG as usize, SWAY as usize, TREM_SPEED as usize, TREM_DEEP as usize, TREM_SHAPE as usize],
        180.0,
        y + 62.0,
        424.0,
        6,
        r,
        70.0,
    );
    pn.line((188.0, y + 116.0), (600.0, y + 116.0), 1.0, clear(th.ink, 0.12));
    pn.text(188.0, y + 134.0, 11.5, Al::Left, th.dim, "Keyboard plays");
    pn.choice(PLAY, 188.0, y + 148.0, 410.0, 25.0);

    pn.group(620.0, y, 604.0, 190.0, "Voicing");
    pn.knob_grid(
        &[
            CHIFF as usize,
            BREATH as usize,
            EDGE as usize,
            SPEAK as usize,
            OFF_TUNE as usize,
            WARM as usize,
            TRACKER as usize,
            BLOWER as usize,
        ],
        626.0,
        y + 62.0,
        592.0,
        8,
        r,
        70.0,
    );
    pn.line((634.0, y + 116.0), (1210.0, y + 116.0), 1.0, clear(th.ink, 0.12));
    pn.knob_grid(&[FEET_BELOW as usize, FEET_UP as usize, BOX_THICK as usize], 626.0, y + 146.0, 230.0, 3, 17.0, 60.0);
    pn.text(870.0, y + 138.0, 11.5, Al::Left, th.dim, "Warm air makes the pipes sharp but not the reeds:");
    pn.text(870.0, y + 156.0, 11.5, Al::Left, th.dim, "at 18 degrees they agree.");

    let y2 = y + 198.0;
    pn.group(16.0, y2, 724.0, 192.0, "Church");
    pn.pick(SPACE, 30.0, y2 + 44.0, 196.0);
    pn.pick(CASE, 30.0, y2 + 112.0, 196.0);
    // The room from above: the organ at the top, the seat somewhere down the nave.
    let (gx, gy, gw, gh) = (244.0, y2 + 32.0, 150.0, 146.0);
    pn.glass(gx, gy, gw, gh);
    let size = [0.25, 0.35, 0.5, 0.65, 0.8, 1.0, 0.7, 0.4, 1.0][pn.pick_of(SPACE).min(8)];
    let (nw, nl) = (34.0 + 44.0 * size, 44.0 + 88.0 * size);
    let (cx, top) = (gx + gw / 2.0, gy + 7.0);
    pn.fill(cx - nw / 2.0, top, nw, nl, 1.0, rgb(0x23283a));
    pn.fill(cx - nw * 0.85, top + nl * 0.20, nw * 1.7, nl * 0.22, 1.0, rgb(0x23283a));
    pn.shape(
        &(0..=12)
            .map(|k| {
                let a = k as f32 / 12.0 * TAU / 2.0;
                (cx - nw / 2.0 * a.cos(), top + nl - 1.0 + nw * 0.28 * a.sin())
            })
            .collect::<Vec<_>>(),
        rgb(0x23283a),
    );
    for k in 0..6 {
        let py = top + nl * (0.12 + 0.15 * k as f32);
        pn.circle(cx - nw * 0.36, py, 1.8, rgb(0x5a6488));
        pn.circle(cx + nw * 0.36, py, 1.8, rgb(0x5a6488));
    }
    for k in 0..9 {
        pn.fill(cx - nw * 0.3 + k as f32 * nw * 0.6 / 8.0 - 1.0, top + 2.0, 2.0, 7.0, 0.0, GOLD);
    }
    let seat = top + 16.0 + (nl - 20.0) * pn.v(FAR);
    pn.glow(cx, seat, 12.0, clear(GOLD, 0.5));
    pn.circle(cx, seat, 3.5, IVORY);
    pn.knob_grid(
        &[SPACE_MIX as usize, SPACE_TIME as usize, SPACE_TONE as usize, FAR as usize, SPREAD as usize],
        404.0,
        y2 + 72.0,
        330.0,
        5,
        r,
        70.0,
    );
    pn.text(569.0, y2 + 142.0, 11.5, Al::Mid, th.dim, "The white dot is the seat. Far away the room is louder.");

    pn.group(748.0, y2, 476.0, 192.0, "Levels");
    for (k, p) in [G_LEVEL, S_LEVEL, C_LEVEL, P_LEVEL, LEVEL].into_iter().enumerate() {
        pn.fader(p, 800.0 + k as f32 * 93.0, y2 + 36.0, 118.0);
    }
}

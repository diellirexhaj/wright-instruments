//! The face of Tapewright: labels stuck onto a worn box. They can be moved into another order,
//! and a strip of squared paper holds the curve that moves everything.

use super::P::*;
use super::{CURVE, DIRT, ORDER, P, PART_NAMES, PARTS, POINTS, SWITCHES, curve_at, first_curve, first_order};
use wright_core::face::draw::disc;
use wright_core::face::*;
use wright_dsp::{Rng, db, to_db};

const INK: Color32 = rgb(0x2b2219);
const BLUE: Color32 = rgb(0x2a4a8c);
const RED: Color32 = rgb(0xc94f2c);

/// Paper and print of each label.
const PRINT: [(Color32, Color32); PARTS] = [
    (rgb(0xeadcb8), rgb(0x7b4a2b)),
    (rgb(0xf0d9a0), rgb(0xc4821a)),
    (rgb(0xeec9a8), rgb(0xc2451f)),
    (rgb(0xd5dec4), rgb(0x4f7352)),
    (rgb(0xdcd6c8), rgb(0x3a3732)),
    (rgb(0xe0cabd), rgb(0x7a3b50)),
    (rgb(0xcfdbdd), rgb(0x2f6f8a)),
    (rgb(0xe4d9ae), rgb(0x857418)),
    (rgb(0xd0d5c6), rgb(0x3d625c)),
];

const CARD: (f32, f32) = (364.0, 160.0);

pub fn draw(pn: &mut Panel) {
    worn_box(pn);
    flux(pn, 16.0, 10.0, 604.0, 130.0);
    sticker(pn, 632.0, 10.0, 112.0, 130.0);
    cassette(pn, 756.0, 10.0, 180.0, 130.0);
    ends(pn, 948.0, 10.0, 176.0, 130.0);
    cards(pn);
}

/// Printed stripes that have faded, and corners that have been knocked.
fn worn_box(pn: &Panel) {
    let (w, h) = (pn.size.x, pn.size.y);
    for (k, c) in [rgb(0xc94f2c), rgb(0xd98a2b), rgb(0xe3bd5a), rgb(0x2f7d78)].into_iter().enumerate() {
        pn.fill(0.0, 48.0 + 13.0 * k as f32, w, 11.0, 0.0, clear(c, 0.55));
    }
    let mut rng = Rng::new(12);
    for _ in 0..200 {
        // Scratches and dust, more of them near the edges.
        let along = rng.unit();
        let edge = rng.unit().powi(4) * 0.5;
        let (x, y) = match (rng.unit() * 4.0) as usize {
            0 => (along * w, edge * h),
            1 => (along * w, h - edge * h),
            2 => (edge * w, along * h),
            _ => (w - edge * w, along * h),
        };
        let long = 2.0 + 16.0 * rng.unit() * rng.unit();
        let (a, light) = (rng.both() * 0.7, rng.unit() > 0.4);
        let c = if light { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(26) };
        pn.line((x, y), (x + long * a.cos(), y + long * a.sin()), 0.8 + rng.unit(), c);
    }
    for (x, y) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
        pn.glow(x, y, 150.0, Color32::from_black_alpha(46));
    }
}

/// A piece of paper with a soft shadow and worn edges.
fn paper(pn: &Panel, x: f32, y: f32, w: f32, h: f32, c: Color32, seed: u32) {
    pn.fill(x + 1.0, y + 2.5, w, h, 1.0, Color32::from_black_alpha(70));
    pn.grad(x, y, w, h, 1.0, shade(c, 0.05), shade(c, -0.05));
    let mut rng = Rng::new(seed * 77 + 5);
    let board = clear(pn.th.back, 0.75);
    for _ in 0..16 {
        // Places where the print has come off with the paper.
        let along = rng.unit();
        let deep = 1.0 + 3.0 * rng.unit() * rng.unit();
        let long = 3.0 + 13.0 * rng.unit();
        match (rng.unit() * 4.0) as usize {
            0 => pn.fill(x + along * (w - long), y - 0.5, long, deep, 0.5, board),
            1 => pn.fill(x + along * (w - long), y + h - deep + 0.5, long, deep, 0.5, board),
            2 => pn.fill(x - 0.5, y + along * (h - long), deep, long, 0.5, board),
            _ => pn.fill(x + w - deep + 0.5, y + along * (h - long), deep, long, 0.5, board),
        }
    }
    for _ in 0..14 {
        pn.circle(x + rng.unit() * w, y + rng.unit() * h, 0.5 + 0.8 * rng.unit(), clear(INK, 0.10));
    }
}

/// Sticky tape across a corner.
fn sticky(pn: &Panel, x: f32, y: f32, w: f32, tilt: f32) {
    let (s, c) = tilt.sin_cos();
    let at = |a: f32, b: f32| (x + a * c - b * s, y + a * s + b * c);
    let h = 8.0;
    pn.shape(&[at(-w, -h), at(w, -h), at(w, h), at(-w, h)], Color32::from_rgba_unmultiplied(244, 232, 190, 130));
    pn.line(at(-w, -h), at(w, -h), 0.7, Color32::from_white_alpha(60));
    pn.line(at(-w, h), at(w, h), 0.7, Color32::from_black_alpha(20));
}

/// A knob whose short name turns into its value while it is touched.
fn dial(pn: &mut Panel, p: P, x: f32, y: f32, r: f32, name: &str) {
    let cap = pn.th.cap;
    let (_, near) = pn.bare_knob(Knob::Plastic, cap, p as usize, x, y, r);
    if near {
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(x, y + r + 11.0, 10.5, Al::Mid, RED, &text);
    } else {
        pn.text(x, y + r + 11.0, 10.5, Al::Mid, INK, name);
    }
}

// ---------------------------------------------------------------------------------------------
// The upper row

fn flux(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    paper(pn, x, y, w, h, rgb(0xf4efdf), 1);
    let (gx, gy, gw, gh) = (x + 14.0, y + 26.0, 330.0, 88.0);
    for k in 0..=30 {
        pn.line((gx + 11.0 * k as f32, gy), (gx + 11.0 * k as f32, gy + gh), 0.6, clear(BLUE, if k % 4 == 0 { 0.30 } else { 0.13 }));
    }
    for k in 0..=8 {
        pn.line((gx, gy + 11.0 * k as f32), (gx + gw, gy + 11.0 * k as f32), 0.6, clear(BLUE, 0.13));
    }
    pn.write(Face::Poster, gx, y + 14.0, 15.0, Al::Left, INK, "FLUX");
    pn.text(gx + 46.0, y + 15.0, 10.5, Al::Left, pn.th.dim, "draw how it gets worse and better again");
    let mut curve = pn.shared.array(CURVE).filter(|c| c.len() >= POINTS).unwrap_or_else(first_curve);
    let r = pn.touch("flux curve", pn.rect(gx, gy, gw, gh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
    if (r.dragged() || r.clicked())
        && let Some(q) = r.interact_pointer_pos()
    {
        let q = q - pn.origin;
        let to = |x: f32| (((x - gx) / gw).clamp(0.0, 0.999) * POINTS as f32) as usize;
        let value = (1.0 - 2.0 * (q.y - gy) / gh).clamp(-1.0, 1.0);
        // Everything between the last place and this one, so that a quick hand leaves no gaps.
        let (a, b) = (to(q.x - r.drag_delta().x), to(q.x));
        let was = curve[a];
        let steps = a.abs_diff(b).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let k = (a as f32 + (b as f32 - a as f32) * t).round() as usize;
            curve[k.min(POINTS - 1)] = if a == b { value } else { was + (value - was) * t };
        }
        pn.shared.set_array(CURVE, curve.clone());
        pn.mem.touched = true;
    }
    let mid = gy + gh / 2.0;
    pn.line((gx, mid), (gx + gw, mid), 0.8, clear(RED, 0.5));
    let line: Vec<(f32, f32)> = (0..=176)
        .map(|k| {
            let t = k as f32 / 176.0;
            (gx + gw * t, mid - curve_at(&curve, t.min(0.9999)) * gh * 0.47)
        })
        .collect();
    pn.path(&line, 2.6, BLUE);
    // The pencil that follows it.
    let (px, py) = (gx + gw * pn.probe(10), mid - pn.probe(11) * gh * 0.47);
    pn.line((px, gy), (px, gy + gh), 1.0, clear(RED, 0.6));
    pn.circle(px, py, 4.5, RED);
    pn.circle(px, py, 1.6, Color32::WHITE);
    let shapes: [(&str, fn(f32) -> f32); 5] = [
        ("Wave", |t| (std::f32::consts::TAU * t).sin()),
        ("Ramp", |t| 2.0 * t - 1.0),
        ("Steps", |t| [-0.6, 0.4, -0.2, 0.9][(t * 4.0) as usize % 4]),
        ("Pulse", |t| if t < 0.2 { 1.0 } else { -0.5 }),
        ("Flat", |_| 0.0),
    ];
    for (k, (name, f)) in shapes.iter().enumerate() {
        if small_key(pn, name, x + 360.0 + 47.0 * k as f32, y + h - 26.0, 45.0) {
            pn.shared.set_array(CURVE, (0..POINTS).map(|k| f(k as f32 / POINTS as f32)).collect());
            pn.mem.touched = true;
        }
    }
    dial(pn, FLUX, x + 384.0, y + 42.0, 21.0, "Depth");
    dial(pn, FLUX_ROUGH, x + 440.0, y + 46.0, 16.0, "Unrest");
    dial(pn, FLUX_TIME, x + 490.0, y + 46.0, 16.0, "Once in");
    pn.pick_bare(FLUX_SYNC, x + 516.0, y + 34.0, 80.0);
    sticky(pn, x + 2.0, y + 4.0, 24.0, -0.75);
    sticky(pn, x + w - 4.0, y + 5.0, 22.0, 0.75);
}

fn small_key(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32) -> bool {
    let r = pn.touch(("key", name, x as i32), pn.rect(x, y, w, 17.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    pn.fill(x, y, w, 17.0, 1.0, if r.hovered() { rgb(0x4a4036) } else { INK });
    pn.text(x + w / 2.0, y + 8.5, 9.5, Al::Mid, rgb(0xf4efdf), name);
    r.clicked()
}

/// The price tag with the one knob for everything.
fn sticker(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0 - 2.0);
    let star = |pn: &Panel, r: f32, dx: f32, c: Color32| {
        // A star is not convex, so it is a disc with small rays.
        let at = |k: f32, r: f32| {
            let a = k / 18.0 * std::f32::consts::TAU;
            (cx + dx + a.cos() * r, cy + dx * 1.5 + a.sin() * r)
        };
        for k in 0..18 {
            pn.shape(&[at(k as f32 - 0.5, r * 0.88), at(k as f32, r), at(k as f32 + 0.5, r * 0.88)], c);
        }
        pn.circle(cx + dx, cy + dx * 1.5, r * 0.885, c);
    };
    star(pn, 62.0, 1.5, Color32::from_black_alpha(80));
    star(pn, 62.0, 0.0, rgb(0xf08a24));
    pn.ring(cx, cy, 51.0, 1.4, rgb(0xfff2d0));
    let cap = pn.th.cap;
    let (_, near) = pn.bare_knob(Knob::Plastic, cap, WEAR as usize, cx, cy - 7.0, 28.0);
    let text = if near { format!("{:.0} %", pn.v(WEAR) * 100.0) } else { "WEAR".into() };
    pn.write(Face::Poster, cx, cy + 36.0, 15.0, Al::Mid, INK, &text);
}

/// Shell of a cassette with its two spools; the key below stops it.
fn cassette(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 1.0, y + 3.0, w, h, 6.0, Color32::from_black_alpha(90));
    pn.grad(x, y, w, h, 6.0, rgb(0x38332d), rgb(0x23201c));
    let speed = pn.probe(21);
    let turn = pn.num("spool") + 0.011 * speed;
    pn.set_num("spool", turn.fract());
    pn.fill(x + 12.0, y + 9.0, w - 24.0, 48.0, 3.0, rgb(0xefe4c4));
    pn.fill(x + 12.0, y + 9.0, w - 24.0, 9.0, 3.0, RED);
    pn.fill(x + 12.0, y + 18.0, w - 24.0, 3.0, 0.0, rgb(0xe3bd5a));
    pn.fill(x + 36.0, y + 26.0, w - 72.0, 26.0, 13.0, rgb(0x1b1815));
    for (k, cx) in [x + 50.0, x + w - 50.0].into_iter().enumerate() {
        let cy = y + 39.0;
        pn.circle(cx, cy, [12.4, 9.6][k], rgb(0x4d3020));
        pn.circle(cx, cy, 8.0, rgb(0xf3eee0));
        for j in 0..6 {
            let a = (turn * if k == 0 { 1.0 } else { 1.3 } + j as f32 / 6.0) * std::f32::consts::TAU;
            pn.line((cx + a.cos() * 3.4, cy + a.sin() * 3.4), (cx + a.cos() * 6.6, cy + a.sin() * 6.6), 1.8, rgb(0x2a2622));
        }
    }
    let state = if speed > 0.98 {
        "RUNS"
    } else if speed < 0.02 {
        "STANDS"
    } else {
        "SLOW"
    };
    pn.write(Face::Poster, x + w / 2.0, y + 39.0, 10.0, Al::Mid, rgb(0xb9ac8c), state);
    let on = pn.on(STOP);
    let r = pn.touch("stop key", pn.rect(x + 10.0, y + 66.0, 52.0, 54.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        pn.set(STOP, !on as u8 as f32);
    }
    let down = if on { 3.0 } else { 0.0 };
    pn.fill(x + 10.0, y + 66.0, 52.0, 54.0, 3.0, rgb(0x121110));
    let (a, b) = if on { (shade(RED, 0.05), shade(RED, -0.2)) } else { (rgb(0x8f8878), rgb(0x5f594e)) };
    pn.grad(x + 11.0, y + 67.0 + down, 50.0, 48.0 - down, 3.0, a, b);
    pn.fill(x + 30.0, y + 80.0 + down, 12.0, 12.0, 0.0, rgb(0xf3eee0));
    pn.text(x + 36.0, y + 104.0 + down * 0.5, 9.5, Al::Mid, rgb(0xf3eee0), if on { "go on" } else { "stop" });
    for (k, (p, name)) in [(STOP_TIME, "Down"), (START_TIME, "Up"), (STOP_BEND, "Bend")].into_iter().enumerate() {
        let cx = x + 84.0 + 37.0 * k as f32;
        let (_, near) = pn.bare_knob(Knob::Plastic, rgb(0xb9ac8c), p as usize, cx, y + 86.0, 13.0);
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(cx, y + 111.0, 9.5, Al::Mid, if near { rgb(0xf0a060) } else { rgb(0xcfc4a6) }, if near { &text } else { name });
    }
}

fn ends(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    paper(pn, x, y, w, h, rgb(0xeadcb8), 3);
    for (k, (p, name)) in
        [(IN, "Input"), (LOW, "Low cut"), (HIGH, "High cut"), (SPREAD, "Width"), (LEVEL, "Output"), (MIX, "Mix")].into_iter().enumerate()
    {
        dial(pn, p, x + 32.0 + 56.0 * (k % 3) as f32, y + 27.0 + 62.0 * (k / 3) as f32, 15.0, name);
    }
    sticky(pn, x + w - 2.0, y + 3.0, 22.0, 0.75);
}

// ---------------------------------------------------------------------------------------------
// The labels

fn place(slot: usize) -> (f32, f32) {
    (16.0 + (slot % 3) as f32 * (CARD.0 + 8.0), 150.0 + (slot / 3) as f32 * (CARD.1 + 8.0))
}

fn order_of(pn: &Panel) -> [usize; PARTS] {
    let table = pn.shared.array(ORDER).filter(|t| t.len() >= PARTS).unwrap_or_else(first_order);
    let order: [usize; PARTS] = std::array::from_fn(|k| (table[k].max(0.0) as usize).min(PARTS - 1));
    if (0..PARTS).all(|k| order.contains(&k)) { order } else { std::array::from_fn(|k| k) }
}

fn cards(pn: &mut Panel) {
    let mut order = order_of(pn);
    let mut moved = None;
    let mut target = None;
    let mut lifted = None;
    for slot in 0..PARTS {
        let part = order[slot];
        let (x, y) = place(slot);
        let r = pn.touch(("card", part), pn.rect(x + 34.0, y, CARD.0 - 34.0, 25.0), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
        let mut held = false;
        if r.dragged() || r.drag_stopped() {
            let start = pn.ui.input(|i| i.pointer.press_origin());
            if let Some(q) = r.interact_pointer_pos() {
                let q0 = q - pn.origin;
                let to = (0..PARTS).min_by(|a, b| {
                    let d = |k: usize| {
                        let (cx, cy) = place(k);
                        (cx + CARD.0 / 2.0 - q0.x).hypot(cy + 40.0 - q0.y)
                    };
                    d(*a).total_cmp(&d(*b))
                });
                if r.drag_stopped() {
                    moved = to.map(|to| (slot, to));
                } else {
                    target = to.filter(|t| *t != slot);
                    let off = start.map_or(Vec2::ZERO, |s| q - s);
                    lifted = Some((part, x + off.x, y + off.y));
                    held = true;
                }
            }
        }
        if held {
            pn.frame(x, y, CARD.0, CARD.1, 1.0, 1.0, clear(INK, 0.4));
        } else {
            card(pn, part, slot, x, y);
        }
        if slot % 3 < 2 {
            // The way of the sound, with a thick pen.
            let (ax, ay) = (x + CARD.0 - 2.0, y + CARD.1 / 2.0);
            pn.path(&[(ax, ay), (ax + 11.0, ay)], 2.4, INK);
            pn.path(&[(ax + 7.0, ay - 4.0), (ax + 12.0, ay), (ax + 7.0, ay + 4.0)], 2.4, INK);
        }
    }
    if let Some(t) = target {
        let (x, y) = place(t);
        pn.frame(x - 3.0, y - 3.0, CARD.0 + 6.0, CARD.1 + 6.0, 3.0, 3.0, RED);
    }
    if let Some((part, x, y)) = lifted {
        // The one in the hand lies on top.
        pn.fill(x + 6.0, y + 9.0, CARD.0, CARD.1, 2.0, Color32::from_black_alpha(60));
        paper(pn, x, y, CARD.0, CARD.1, PRINT[part].0, part as u32 + 10);
        head(pn, part, x, y, true, None);
    }
    if let Some((from, to)) = moved.filter(|m| m.0 != m.1) {
        // Everybody between the two places moves up by one.
        let part = order[from];
        if from < to {
            order.copy_within(from + 1..to + 1, from);
        } else {
            order.copy_within(to..from, to + 1);
        }
        order[to] = part;
        pn.shared.set_array(ORDER, order.map(|k| k as f32).to_vec());
        pn.mem.touched = true;
    }
}

fn head(pn: &Panel, part: usize, x: f32, y: f32, on: bool, slot: Option<usize>) {
    let (_, print) = PRINT[part];
    let c = if on { print } else { between(print, pn.th.back, 0.62) };
    pn.fill(x + 6.0, y + 5.0, CARD.0 - 12.0, 20.0, 1.0, c);
    pn.fill(x + 6.0, y + 26.0, CARD.0 - 12.0, 2.0, 0.0, clear(c, 0.6));
    pn.write(Face::Poster, x + 40.0, y + 15.5, 15.0, Al::Left, rgb(0xfbf4e0), &PART_NAMES[part].to_uppercase());
    for k in 0..3 {
        pn.line(
            (x + CARD.0 - 24.0, y + 11.0 + 4.0 * k as f32),
            (x + CARD.0 - 12.0, y + 11.0 + 4.0 * k as f32),
            1.2,
            Color32::from_white_alpha(120),
        );
    }
    if let Some(slot) = slot {
        pn.text(x + CARD.0 - 32.0, y + 15.0, 11.0, Al::Right, Color32::from_white_alpha(190), &format!("No. {}", slot + 1));
    }
}

fn card(pn: &mut Panel, part: usize, slot: usize, x: f32, y: f32) {
    let on = pn.on(SWITCHES[part]);
    let (sheet, print) = PRINT[part];
    if on {
        paper(pn, x, y, CARD.0, CARD.1, sheet, part as u32 + 10);
    } else {
        // Switched off: only the trace of the label on the board.
        pn.fill(x, y, CARD.0, CARD.1, 1.0, between(pn.th.back, sheet, 0.30));
        pn.frame(x, y, CARD.0, CARD.1, 1.0, 1.0, clear(INK, 0.25));
    }
    head(pn, part, x, y, on, Some(slot));
    // The switch is a punched hole that shows red.
    let r = pn.touch(("on", part), pn.rect(x + 8.0, y + 4.0, 28.0, 22.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        pn.set(SWITCHES[part], !on as u8 as f32);
    }
    pn.circle(x + 22.0, y + 15.0, 7.5, rgb(0x1a1511));
    if on {
        pn.glow(x + 22.0, y + 15.0, 13.0, clear(rgb(0xff6a3a), 0.6));
        pn.circle(x + 22.0, y + 15.0, 5.0, rgb(0xff7a48));
        pn.circle(x + 20.6, y + 13.4, 1.6, Color32::from_white_alpha(170));
    } else {
        pn.circle(x + 22.0, y + 15.0, 5.0, rgb(0x4a2a20));
    }
    picture(pn, part, (x + 10.0, y + 34.0, 116.0, 50.0), on, print);
    let row = |pn: &mut Panel, first: f32, step: f32, dials: &[(P, &str)]| {
        for (k, (p, name)) in dials.iter().enumerate() {
            dial(pn, *p, x + first + step * k as f32, y + 113.0, 15.0, name);
        }
    };
    let last = CARD.0 - 34.0;
    match part {
        0 => {
            pn.pick_bare(N_KIND, x + 136.0, y + 34.0, 218.0);
            pn.pick_bare(N_WHEN, x + 136.0, y + 61.0, 218.0);
            row(pn, 34.0, 62.0, &[(N_LEVEL, "Level"), (N_TONE, "Tone"), (N_WIDTH, "Width")]);
            row(pn, last, 0.0, &[(N_FLUX, "Flux")]);
        }
        1 => {
            for (k, (p, name)) in
                [(W_WOW, "Wow"), (W_WOW_RATE, "Speed"), (W_FLUTTER, "Flutter"), (W_FLUTTER_RATE, "Speed")].into_iter().enumerate()
            {
                dial(pn, p, x + 156.0 + 58.0 * k as f32, y + 50.0, 15.0, name);
            }
            row(pn, 34.0, 62.0, &[(W_CHANCE, "Chance"), (W_APART, "Sides"), (W_MIX, "Mix")]);
            row(pn, last, 0.0, &[(W_FLUX, "Flux")]);
        }
        2 => {
            pn.pick_bare(D_KIND, x + 136.0, y + 34.0, 218.0);
            let range = format!("between {:.0} Hz and {:.1} kHz", pn.v(D_LOW), pn.v(D_HIGH) / 1000.0);
            pn.text(x + 137.0, y + 72.0, 10.5, Al::Left, INK, &range);
            row(pn, 34.0, 55.0, &[(D_DRIVE, "Drive"), (D_LOW, "Above"), (D_HIGH, "Below"), (D_TONE, "Tone"), (D_MIX, "Mix")]);
            row(pn, last, 0.0, &[(D_FLUX, "Flux")]);
        }
        3 => {
            pn.pick_bare(B_CODE, x + 136.0, y + 34.0, 218.0);
            let clock = format!("{:.1} kHz, {:.1} bits", pn.v(B_RATE) / 1000.0, pn.v(B_BITS));
            pn.text(x + 137.0, y + 72.0, 10.5, Al::Left, INK, &clock);
            row(pn, 34.0, 55.0, &[(B_RATE, "Clock"), (B_BITS, "Bits"), (B_SMOOTH, "Smooth"), (B_SHAKY, "Shaky"), (B_MIX, "Mix")]);
            row(pn, last, 0.0, &[(B_FLUX, "Flux")]);
        }
        4 => {
            pn.choice(T_SPEED, x + 136.0, y + 34.0, 120.0, 21.0);
            pn.text(x + 262.0, y + 45.0, 10.0, Al::Left, INK, "inches a sec.");
            pn.choice(T_TAPE, x + 136.0, y + 61.0, 220.0, 21.0);
            for (k, (p, name)) in [
                (T_LEVEL, "Record"),
                (T_BIAS, "Bias"),
                (T_BUMP, "Bump"),
                (T_DIRT, "Dirt"),
                (T_CROSS, "Cross"),
                (T_HISS, "Hiss"),
                (T_FLUX, "Flux"),
            ]
            .into_iter()
            .enumerate()
            {
                dial(pn, p, x + 28.0 + 50.5 * k as f32, y + 113.0, 14.0, name);
            }
        }
        5 => {
            for (k, (p, name)) in [(M_HOLES, "Holes"), (M_LONG, "How long"), (M_LEVEL, "Ups, downs")].into_iter().enumerate() {
                dial(pn, p, x + 164.0 + 72.0 * k as f32, y + 50.0, 15.0, name);
            }
            row(pn, 44.0, 80.0, &[(M_DULL, "Lost treble"), (M_SKEW, "Crooked"), (M_PRINT, "Print")]);
            row(pn, last, 0.0, &[(M_FLUX, "Flux")]);
        }
        6 => {
            pn.pick_bare(L_KIND, x + 136.0, y + 34.0, 218.0);
            pn.text(x + 137.0, y + 72.0, 10.5, Al::Left, INK, "comes 11 ms later when on");
            row(pn, 44.0, 84.0, &[(L_AMOUNT, "Thrown away"), (L_GAPS, "Lost frames"), (L_MIX, "Mix")]);
            row(pn, last, 0.0, &[(L_FLUX, "Flux")]);
        }
        7 => {
            pn.pick_bare(E_KIND, x + 136.0, y + 34.0, 218.0);
            pn.pick_bare(E_SYNC, x + 136.0, y + 61.0, 90.0);
            row(pn, 34.0, 62.0, &[(E_TIME, "Time"), (E_BACK, "Repeats"), (E_TONE, "Tone"), (E_MIX, "Mix")]);
            row(pn, last, 0.0, &[(E_FLUX, "Flux")]);
        }
        _ => {
            pn.pick_bare(S_KIND, x + 136.0, y + 34.0, 218.0);
            row(pn, 34.0, 62.0, &[(S_DECAY, "Decay"), (S_PRE, "Before it"), (S_TONE, "Tone"), (S_MIX, "Mix")]);
            row(pn, last, 0.0, &[(S_FLUX, "Flux")]);
        }
    }
    if on {
        // How much the flux makes of it at this moment; the mark is 100 %.
        let bar = (pn.probe(12 + part) / 3.0).clamp(0.0, 1.0);
        let wide = CARD.0 - 12.0;
        pn.fill(x + 6.0, y + CARD.1 - 9.0, wide, 3.0, 0.0, clear(INK, 0.12));
        pn.fill(x + 6.0, y + CARD.1 - 9.0, wide * bar, 3.0, 0.0, clear(print, 0.8));
        pn.line((x + 6.0 + wide / 3.0, y + CARD.1 - 11.0), (x + 6.0 + wide / 3.0, y + CARD.1 - 4.0), 1.0, clear(INK, 0.6));
    }
}

/// A small drawing in ink that shows what the part does now.
fn picture(pn: &mut Panel, part: usize, (x, y, w, h): (f32, f32, f32, f32), on: bool, print: Color32) {
    let ink = if on { INK } else { clear(INK, 0.4) };
    let dark = part == 4 || part == 5;
    pn.fill(x, y, w, h, 1.0, if dark { rgb(0x2a241e) } else { Color32::from_white_alpha(if on { 110 } else { 30 }) });
    pn.frame(x, y, w, h, 1.0, 1.0, clear(INK, 0.5));
    let t = pn.time as f32;
    let mid = y + h / 2.0;
    let c = if on { print } else { clear(print, 0.5) };
    match part {
        0 => {
            let loud = if on { (to_db(pn.probe(30).max(1e-5)) + 66.0).clamp(4.0, 60.0) } else { 6.0 };
            let mut rng = Rng::new(3 + (t * 14.0) as u32 * on as u32);
            for _ in 0..(loud * 2.4) as usize {
                let (a, b) = (x + 3.0 + rng.unit() * (w - 6.0), y + 3.0 + rng.unit() * (h - 6.0));
                pn.circle(a, b, 0.5 + 1.1 * rng.unit() * rng.unit(), ink);
            }
        }
        1 => {
            let far = pn.v(W_WOW) / 120.0;
            let quick = pn.v(W_FLUTTER) / 80.0;
            let line: Vec<(f32, f32)> = (0..=80)
                .map(|k| {
                    let u = k as f32 / 80.0;
                    let phase = 26.0 * u + 9.0 * far.sqrt() * (5.0 * u + t * 1.4).sin() + 2.2 * quick.sqrt() * (31.0 * u + 7.0 * t).sin();
                    (x + 4.0 + (w - 8.0) * u, mid + h * 0.33 * phase.sin())
                })
                .collect();
            pn.path(&line, 1.8, c);
        }
        2 => {
            pn.line((x, mid), (x + w, mid), 0.7, clear(ink, 0.4));
            pn.line((x + w / 2.0, y), (x + w / 2.0, y + h), 0.7, clear(ink, 0.4));
            let d = &DIRT[pn.pick_of(D_KIND).min(DIRT.len() - 1)];
            let push = db(pn.v(D_DRIVE) * 0.6) as f64;
            let at = |k: usize| (d.curve)((k as f64 / 30.0 - 1.0) * push);
            let top = (0..=60).map(|k| at(k).abs()).fold(0.2, f64::max);
            let line: Vec<(f32, f32)> =
                (0..=60).map(|k| (x + 4.0 + (w - 8.0) * k as f32 / 60.0, mid - (at(k) / top) as f32 * h * 0.42)).collect();
            pn.path(&line, 2.0, c);
        }
        3 => {
            let count = (pn.v(B_BITS) * 1.6).clamp(3.0, 26.0);
            let steps = (pn.v(B_RATE) / 48_000.0 * 110.0).clamp(5.0, 90.0) as usize;
            let mut line = Vec::with_capacity(2 * steps);
            for k in 0..steps {
                let v = (6.6 * (k as f32 + 0.5) / steps as f32 + t * 0.8).sin();
                let v = (v * count / 2.0).round() / (count / 2.0);
                for e in [k, k + 1] {
                    line.push((x + 4.0 + (w - 8.0) * e as f32 / steps as f32, mid - v * h * 0.38));
                }
            }
            pn.path(&line, 1.7, c);
        }
        4 => {
            let step = [0.002, 0.004, 0.008, 0.016][pn.pick_of(T_SPEED).min(3)] * pn.probe(21);
            let turn = pn.num("reel") + if on { step } else { 0.0 };
            pn.set_num("reel", turn.fract());
            for (k, cx) in [x + 25.0, x + w - 25.0].into_iter().enumerate() {
                let s = pn.at(1.0, 0.0).x - pn.at(0.0, 0.0).x;
                disc(&pn.p, pn.at(cx, mid), 21.0 * s, |a, u| shade(rgb(0xa49d8c), 0.2 * (a * 12.6).sin() * u));
                pn.circle(cx, mid, [15.0, 11.0][k], rgb(0x5a3a28));
                for j in 0..3 {
                    let a = (turn + j as f32 / 3.0) * std::f32::consts::TAU;
                    pn.line((cx, mid), (cx + a.cos() * 19.0, mid + a.sin() * 19.0), 4.0, rgb(0xc9c1ac));
                }
                pn.circle(cx, mid, 4.0, rgb(0x1b1815));
            }
            let needle = if on { ((to_db(pn.probe(34).max(1e-3)) + 24.0) / 30.0).clamp(0.0, 1.0) } else { 0.0 };
            pn.fill(x + w / 2.0 - 11.0, y + 8.0, 22.0, 18.0, 1.0, rgb(0xf4e3b0));
            let a = -2.4 + 1.6 * needle;
            pn.line(
                (x + w / 2.0, y + 25.0),
                (x + w / 2.0 + a.cos() * 14.0, y + 25.0 + a.sin() * 14.0),
                1.2,
                if needle > 0.85 { RED } else { INK },
            );
            pn.line((x + 25.0, y + h - 4.0), (x + w - 25.0, y + h - 4.0), 1.6, rgb(0x5a3a28));
        }
        5 => {
            // A piece of tape that runs past; what is missing shines through.
            pn.fill(x + 2.0, y + 12.0, w - 4.0, h - 24.0, 0.0, rgb(0x5b3a29));
            let (holes, dull) = (pn.v(M_HOLES), pn.v(M_DULL));
            let (step, part) = ((t * 26.0) as u32, (t * 26.0).fract());
            for k in 0..38u32 {
                let mut rng = Rng::new((step + k) * 97 + 13);
                rng.unit();
                if on && rng.unit() < 0.5 * holes {
                    let (a, b) = (rng.unit(), rng.unit());
                    let px = x + 2.0 + (k as f32 - part) * 3.0;
                    if px > x + 4.0 && px < x + w - 6.0 {
                        pn.circle(px, y + 14.0 + a * (h - 28.0), 1.0 + 2.6 * b, rgb(0xd9c9a4));
                    }
                }
            }
            pn.fill(x + 2.0, y + 12.0, w - 4.0, h - 24.0, 0.0, clear(rgb(0x1b1512), 0.55 * dull));
            pn.line((x + 2.0, y + 15.0), (x + w - 2.0, y + 15.0), 0.8, Color32::from_white_alpha(50));
            if on {
                pn.fill(x + 4.0, y + h - 7.0, (w - 8.0) * pn.probe(35).clamp(0.0, 1.0), 3.0, 0.0, rgb(0xd98a2b));
            }
        }
        6 => {
            let amount = pn.v(L_AMOUNT);
            let frozen = pn.probe(36) > 0.5;
            let mut rng = Rng::new(5 + if frozen { 0 } else { (t * 9.0) as u32 });
            for i in 0..19 {
                for j in 0..8 {
                    let (keep, strong) = (rng.unit(), rng.unit());
                    if keep > amount * (0.35 + 0.65 * (7 - j) as f32 / 7.0) {
                        pn.fill(x + 3.0 + i as f32 * 5.85, y + 3.0 + j as f32 * 5.6, 5.0, 4.8, 0.0, clear(c, 0.25 + 0.7 * strong));
                    }
                }
            }
        }
        7 => {
            let back = pn.v(E_BACK).min(1.0);
            for k in 0..8 {
                let loud = back.powi(k);
                let size = (loud * (h - 12.0)).max(1.0);
                pn.fill(x + 10.0 + 13.0 * k as f32, y + h - 5.0 - size, 5.0, size, 0.0, clear(c, 0.35 + 0.6 * loud));
            }
            pn.line((x + 4.0, y + h - 5.0), (x + w - 4.0, y + h - 5.0), 1.2, ink);
        }
        _ => {
            let beat = (t * 0.8).fract();
            for k in 0..5 {
                let s = 1.0 - k as f32 * 0.19;
                pn.frame(
                    x + w / 2.0 * (1.0 - s * 0.94),
                    mid - h / 2.0 * s * 0.9,
                    w * s * 0.94,
                    h * s * 0.9,
                    0.0,
                    1.2,
                    clear(c, 0.95 - 0.15 * k as f32),
                );
            }
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                pn.line(
                    (x + w / 2.0 * (1.0 + a * 0.94), mid + b * h * 0.45),
                    (x + w / 2.0 * (1.0 + a * 0.225), mid + b * h * 0.108),
                    1.2,
                    clear(c, 0.7),
                );
            }
            if on {
                pn.ring(x + w / 2.0, mid, 3.0 + 18.0 * beat, 1.3, clear(RED, 1.0 - beat));
            }
        }
    }
}

//! The face of Woodwright: a luthier's drawing. The instrument is drawn in pencil with its
//! measures, the microphone can be moved around it, and a sheet beside it shows what is changed.

use super::P::*;
use super::bodies::{KINDS, Shape};
use super::{AFTER, BEFORE, CURVE, CURVE_POINTS, HEARD, SLOTS, heard, learn};
use wright_core::NOTES;
use wright_core::face::*;

const PENCIL: Color32 = rgb(0x3b444c);
const BLUE: Color32 = rgb(0x2b62a8);
const RED: Color32 = rgb(0xc8452f);
const PALE: Color32 = rgb(0xa9b8c4);
const SPRUCE: Color32 = rgb(0xe9d3a2);

pub fn draw(pn: &mut Panel) {
    pn.surface(0.0, 0.0, 1140.0, 660.0, Surface::Grid, rgb(0xe4e8e4));
    sheet(pn, 16.0, 14.0, 520.0, 462.0);
    instrument(pn, 16.0, 14.0, 520.0, 462.0);
    pickup(pn, 16.0, 488.0, 520.0, 158.0);
    curves(pn, 552.0, 14.0, 572.0, 206.0);
    for (k, name) in ["Wood", "Learn", "Feedback", "Tone and room"].iter().enumerate() {
        let x = 552.0 + k as f32 * 144.0;
        let on = pn.num("tab") as usize == k;
        let r = pn.touch(("saddle tab", k), pn.rect(x, 230.0, 138.0, 24.0), Sense::click());
        if r.clicked() {
            pn.set_num("tab", k as f32);
        }
        pn.write(
            Face::Typewriter,
            x + 69.0,
            241.0,
            14.0,
            Al::Mid,
            if on {
                RED
            } else if r.hovered() {
                PENCIL
            } else {
                pn.th.dim
            },
            name,
        );
        if on {
            pencil(pn, &[(x + 10.0, 252.0), (x + 70.0, 253.0), (x + 128.0, 251.5)], 1.6, RED);
        }
    }
    sheet(pn, 552.0, 260.0, 572.0, 386.0);
    match pn.num("tab") as usize {
        0 => wood(pn),
        1 => learning(pn),
        2 => feedback(pn),
        _ => tone(pn),
    }
}

/// A sheet of paper with a thin frame.
fn sheet(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 2.0, y + 3.0, w, h, 1.0, Color32::from_black_alpha(28));
    pn.fill(x, y, w, h, 1.0, rgb(0xf8f9f5));
    pn.frame(x, y, w, h, 1.0, 1.0, PALE);
    pn.frame(x + 5.0, y + 5.0, w - 10.0, h - 10.0, 0.0, 0.7, clear(PALE, 0.8));
}

/// A line that was drawn by hand: twice, and not quite straight.
fn pencil(pn: &Panel, points: &[(f32, f32)], width: f32, color: Color32) {
    pn.path(points, width, clear(color, 0.75));
    let again: Vec<_> =
        points.iter().enumerate().map(|(k, p)| (p.0 + 0.7 * (k as f32 * 1.7).sin(), p.1 + 0.7 * (k as f32 * 2.3).cos())).collect();
    pn.path(&again, width * 0.6, clear(color, 0.5));
}

/// A measure with an arrow at both ends.
fn measure(pn: &Panel, a: (f32, f32), b: (f32, f32), text: &str) {
    pn.line(a, b, 0.8, BLUE);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypot(dy).max(1.0);
    let (ux, uy) = (dx / long, dy / long);
    for (p, s) in [(a, 1.0), (b, -1.0)] {
        for t in [-1.0, 1.0] {
            pn.line(p, (p.0 + s * ux * 7.0 - t * uy * 2.6, p.1 + s * uy * 7.0 + t * ux * 2.6), 0.8, BLUE);
        }
    }
    let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let w = text.len() as f32 * 6.2 + 6.0;
    pn.fill(mx - w / 2.0, my - 7.0, w, 14.0, 0.0, rgb(0xf8f9f5));
    pn.write(Face::Typewriter, mx, my, 10.5, Al::Mid, BLUE, text);
}

/// Half the width along the length, as points: how far down, how wide.
fn outline(shape: Shape) -> (&'static [(f32, f32)], bool) {
    match shape {
        Shape::Square => (
            &[
                (0.0, 0.34),
                (0.03, 0.55),
                (0.12, 0.71),
                (0.24, 0.72),
                (0.40, 0.63),
                (0.56, 0.78),
                (0.70, 0.96),
                (0.80, 1.0),
                (0.91, 0.85),
                (0.98, 0.45),
                (1.0, 0.0),
            ],
            false,
        ),
        Shape::Waisted => (
            &[
                (0.0, 0.22),
                (0.03, 0.46),
                (0.12, 0.67),
                (0.22, 0.70),
                (0.39, 0.52),
                (0.54, 0.70),
                (0.70, 0.97),
                (0.79, 1.0),
                (0.91, 0.82),
                (0.98, 0.42),
                (1.0, 0.0),
            ],
            false,
        ),
        Shape::Round => (
            &[
                (0.0, 0.22),
                (0.03, 0.50),
                (0.12, 0.74),
                (0.21, 0.77),
                (0.38, 0.57),
                (0.52, 0.76),
                (0.68, 1.03),
                (0.78, 1.07),
                (0.91, 0.88),
                (0.98, 0.44),
                (1.0, 0.0),
            ],
            false,
        ),
        Shape::Small => (
            &[
                (0.0, 0.18),
                (0.03, 0.38),
                (0.13, 0.58),
                (0.23, 0.60),
                (0.40, 0.47),
                (0.56, 0.64),
                (0.71, 0.82),
                (0.80, 0.84),
                (0.91, 0.69),
                (0.98, 0.36),
                (1.0, 0.0),
            ],
            false,
        ),
        Shape::Cutaway => (
            &[
                (0.0, 0.26),
                (0.03, 0.48),
                (0.12, 0.69),
                (0.22, 0.71),
                (0.39, 0.55),
                (0.54, 0.73),
                (0.70, 0.98),
                (0.79, 1.01),
                (0.91, 0.84),
                (0.98, 0.42),
                (1.0, 0.0),
            ],
            true,
        ),
        Shape::Arched => (
            &[
                (0.0, 0.22),
                (0.03, 0.50),
                (0.12, 0.72),
                (0.21, 0.74),
                (0.38, 0.55),
                (0.52, 0.74),
                (0.68, 1.01),
                (0.78, 1.05),
                (0.91, 0.87),
                (0.98, 0.44),
                (1.0, 0.0),
            ],
            true,
        ),
        Shape::Violin => (
            &[
                (0.0, 0.16),
                (0.03, 0.42),
                (0.12, 0.62),
                (0.22, 0.64),
                (0.30, 0.59),
                (0.335, 0.62),
                (0.37, 0.47),
                (0.46, 0.41),
                (0.56, 0.49),
                (0.605, 0.72),
                (0.64, 0.70),
                (0.74, 0.79),
                (0.84, 0.79),
                (0.94, 0.55),
                (0.99, 0.2),
                (1.0, 0.0),
            ],
            false,
        ),
        Shape::Drop => (
            &[(0.0, 0.12), (0.14, 0.24), (0.32, 0.50), (0.50, 0.76), (0.68, 0.90), (0.82, 0.86), (0.94, 0.58), (0.99, 0.24), (1.0, 0.0)],
            false,
        ),
        Shape::Drum => (
            &[(0.16, 0.0), (0.18, 0.28), (0.26, 0.56), (0.40, 0.77), (0.58, 0.84), (0.76, 0.77), (0.90, 0.56), (0.98, 0.28), (1.0, 0.0)],
            false,
        ),
    }
}

/// A smooth line through the points.
fn smooth(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(points.len() * 8);
    let p = |k: i32| points[k.clamp(0, points.len() as i32 - 1) as usize];
    for k in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (p(k - 1), p(k), p(k + 1), p(k + 2));
        for j in 0..8 {
            let t = j as f32 / 8.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1).max(0.0)));
        }
    }
    out.push(points[points.len() - 1]);
    out
}

fn instrument(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let learned = pn.pick_of(SOURCE) == 1;
    let kind = &KINDS[pn.pick_of(BODY).min(KINDS.len() - 1)];
    let size = kind.size * pn.v(SIZE);
    let grown = size.clamp(0.6, 1.5).powf(0.6);
    let (tall, wide) = (262.0 * grown, 104.0 * grown);
    let (cx, top) = (x + 176.0, y + 72.0 + (262.0 * 1.12 - tall) * 0.5);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(x + 6.0, y + 6.0, w - 12.0, h - 12.0));
    let (points, cut) = outline(kind.shape);
    let line = smooth(points);
    let edge = |side: f32, t: f32, m: f32| {
        // A cutaway takes the upper right corner.
        let m = if cut && side > 0.0 && t < 0.24 { m * (0.30 + 0.70 * (t / 0.24).powf(0.8)) } else { m };
        (cx + side * m * wide, top + t * tall)
    };
    let left: Vec<_> = line.iter().map(|(t, m)| edge(-1.0, *t, *m)).collect();
    let right: Vec<_> = line.iter().map(|(t, m)| edge(1.0, *t, *m)).collect();
    // Wood, laid on with a light brush: in strips, because the shape is not convex.
    let tint = if learned {
        rgb(0xe8ecef)
    } else {
        between(rgb(0xf6ecd0), rgb(0xe2bd7c), 0.45 - 0.4 * (kind.bright + pn.v(BRIGHT)).clamp(-0.9, 0.9))
    };
    for k in 0..left.len() - 1 {
        let (a, b, c, d) = (left[k], left[k + 1], right[k + 1], right[k]);
        pn.shape(&[a, (b.0, b.1 + 0.4), (c.0, c.1 + 0.4), d], tint);
    }
    // Rings: how the top moves. They follow what comes in.
    let level = pn.falling("top moves", (pn.probe(0) * 3.0).min(1.0).sqrt());
    let bridge = top + tall * if kind.shape == Shape::Violin { 0.55 } else { 0.72 };
    for k in 1..=4 {
        let q = k as f32 / 4.6;
        let breathe = 1.0 + 0.05 * level * (pn.time as f32 * 23.0 + k as f32 * 1.4).sin();
        let ring: Vec<_> = (0..=48)
            .map(|j| {
                let a = j as f32 / 48.0 * std::f32::consts::TAU;
                (cx + a.cos() * wide * 0.80 * q * breathe, bridge + a.sin() * tall * 0.235 * q * breathe)
            })
            .collect();
        pn.path(&ring, 0.7 + 1.2 * level, clear(BLUE, 0.10 + 0.5 * level * (1.1 - q)));
    }
    let round = matches!(kind.shape, Shape::Square | Shape::Waisted | Shape::Round | Shape::Small | Shape::Cutaway | Shape::Drop);
    let hole = top + tall * 0.335;
    if round {
        // Braces below the top, dashed as in a plan.
        for (a, b) in
            [((-0.62, 0.20), (0.70, 0.90)), ((0.62, 0.20), (-0.70, 0.90)), ((-0.50, 0.12), (0.50, 0.12)), ((-0.10, 0.80), (0.34, 0.97))]
        {
            dashes(pn, (cx + a.0 * wide, top + a.1 * tall), (cx + b.0 * wide, top + b.1 * tall), clear(PENCIL, 0.35));
        }
        let r = wide * if kind.shape == Shape::Drop { 0.20 } else { 0.27 };
        pn.circle(cx, hole, r, rgb(0x59636b));
        for (k, c) in [(1.0, PENCIL), (1.16, PENCIL), (1.24, BLUE)] {
            pn.ring(cx, hole, r * k, 1.0, clear(c, 0.8));
        }
    } else if kind.shape != Shape::Drum {
        for s in [-1.0, 1.0] {
            let f: Vec<_> = (0..=24)
                .map(|j| {
                    let t = j as f32 / 24.0;
                    (cx + s * (wide * 0.40 + 5.0 * (t * std::f32::consts::TAU).sin()), bridge - 30.0 + 62.0 * t)
                })
                .collect();
            pn.path(&f, 3.0, rgb(0x59636b));
            pn.circle(f[0].0 - s * 3.0, f[0].1 + 2.0, 3.6, rgb(0x59636b));
            pn.circle(f[24].0 + s * 3.0, f[24].1 - 2.0, 4.2, rgb(0x59636b));
        }
    } else {
        pn.ring(cx, top + tall * 0.58, wide * 0.72, 1.2, clear(PENCIL, 0.6));
    }
    pencil(pn, &left, 1.7, PENCIL);
    pencil(pn, &right, 1.7, PENCIL);
    // Neck, strings and bridge.
    let neck = 9.0 * grown;
    let first = top + tall * points[0].0;
    pn.fill(cx - neck, y + 6.0, neck * 2.0, first - y - 6.0 + if round { tall * 0.18 } else { tall * 0.1 }, 0.0, rgb(0xd9c9a8));
    pencil(pn, &[(cx - neck, y + 6.0), (cx - neck, first + tall * 0.18)], 1.2, PENCIL);
    pencil(pn, &[(cx + neck, y + 6.0), (cx + neck, first + tall * 0.18)], 1.2, PENCIL);
    for k in 0..6 {
        let fy = y + 18.0 + k as f32 * (first + tall * 0.16 - y - 20.0) / 6.0;
        pn.line((cx - neck, fy), (cx + neck, fy), 0.9, clear(PENCIL, 0.6));
    }
    pn.fill(cx - wide * 0.30, bridge - 4.0, wide * 0.60, 9.0, 1.0, rgb(0x6f5a45));
    pn.fill(cx - wide * 0.22, bridge - 2.0, wide * 0.44, 2.4, 0.0, rgb(0xf6f1e2));
    for k in 0..4 {
        let u = (k as f32 - 1.5) / 1.5;
        let far = 2.4 * level * (pn.time as f32 * 47.0 + k as f32 * 2.0).sin();
        pn.path(
            &[(cx + u * neck * 0.7, y + 6.0), (cx + u * neck * 0.8 + far, (y + bridge) / 2.0), (cx + u * wide * 0.17, bridge)],
            0.8,
            PENCIL,
        );
    }
    // The wire from the saddle.
    pencil(
        pn,
        &[
            (cx + wide * 0.2, bridge + 2.0),
            (cx + wide * 0.5, bridge + 30.0),
            (cx + wide * 0.3, top + tall + 12.0),
            (cx + 24.0, y + h - 12.0),
        ],
        1.2,
        RED,
    );

    // The microphone.
    let mic = pn.pick_of(MIC);
    let spots = [
        (first + tall * 0.05, "12th fret"),
        (bridge, "bridge"),
        (y + 44.0, "shoulder"),
        (hole, "ear"),
        (top + tall * 0.94, "room"),
        (top + tall * 0.55, "pair"),
    ];
    let far = pn.v(DISTANCE);
    let reach = (x + w - 70.0) - (cx + wide * 1.1 + 16.0);
    let mx = cx + wide * 1.1 + 16.0 + far * reach;
    let my = spots[mic.min(5)].0;
    if learned {
        pn.write(Face::Typewriter, x + 396.0, y + 150.0, 13.0, Al::Mid, RED, "Your own microphone");
        pn.text(x + 396.0, y + 170.0, 11.0, Al::Mid, pn.th.dim, "The wood comes from what it has heard.");
    } else {
        let aim = (cx + if mic == 2 { neck } else { wide * 0.2 }, if mic == 5 { bridge } else { my });
        dashes(pn, aim, (mx - 20.0, my), RED);
        for (k, dy) in (if mic == 5 { &[-26.0, 26.0][..] } else { &[0.0][..] }).iter().enumerate() {
            microphone(pn, mx, my + dy, k == 0);
        }
        measure(
            pn,
            (cx + wide * 1.05, my + 40.0),
            (mx, my + 40.0),
            &format!("{:.0} cm", 100.0 * [0.3, 0.35, 0.3, 0.45, 2.2, 0.8][mic.min(5)] * (0.5 + 1.25 * far)),
        );
        let t =
            pn.touch("microphone", pn.rect(mx - 24.0, my - 40.0, 62.0, 80.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
        if t.dragged() {
            pn.set(DISTANCE, (far + t.drag_delta().x / reach).clamp(0.0, 1.0));
            if let Some(q) = t.interact_pointer_pos() {
                let at = q.y - pn.origin.y;
                let near = spots.iter().enumerate().min_by(|a, b| (a.1.0 - at).abs().total_cmp(&(b.1.0 - at).abs())).map_or(0, |s| s.0);
                if near != mic && (spots[near].0 - at).abs() + 10.0 < (my - at).abs() {
                    pn.set(MIC, near as f32);
                }
            }
        }
    }
    // Measures of the body.
    let low = top + tall;
    measure(
        pn,
        (cx - wide, low + 22.0),
        (cx + wide, low + 22.0),
        &format!("{:.0} mm", 394.0 * size * wide / (104.0 * grown) * if kind.shape == Shape::Violin && size < 1.1 { 0.55 } else { 1.0 }),
    );
    measure(pn, (x + 30.0, top), (x + 30.0, low), &format!("{:.2}x", pn.v(SIZE)));
    title_block(pn, x + w - 216.0, y + h - 104.0, 206.0, 94.0, if learned { "Learned" } else { kind.name });
    pn.p = whole;
}

fn dashes(pn: &Panel, a: (f32, f32), b: (f32, f32), c: Color32) {
    let long = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (long / 9.0).max(1.0) as usize;
    for k in 0..n {
        let (s, e) = (k as f32 / n as f32, (k as f32 + 0.6) / n as f32);
        pn.line((a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s), (a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e), 0.9, c);
    }
}

fn microphone(pn: &Panel, x: f32, y: f32, first: bool) {
    pn.fill(x - 18.0, y - 8.0, 20.0, 16.0, 8.0, rgb(0xcfd6da));
    pn.frame(x - 18.0, y - 8.0, 20.0, 16.0, 8.0, 1.4, PENCIL);
    for k in 0..4 {
        pn.line((x - 13.0 + k as f32 * 4.0, y - 6.0), (x - 13.0 + k as f32 * 4.0, y + 6.0), 0.7, clear(PENCIL, 0.6));
    }
    pn.fill(x + 2.0, y - 5.0, 34.0, 10.0, 2.0, rgb(0xf4f5f1));
    pn.frame(x + 2.0, y - 5.0, 34.0, 10.0, 2.0, 1.3, PENCIL);
    if first {
        pencil(pn, &[(x + 24.0, y + 5.0), (x + 25.0, y + 56.0)], 1.2, PENCIL);
    }
}

/// The field in the corner of a plan. It also tunes.
fn title_block(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y, w, h, 0.0, rgb(0xf8f9f5));
    pn.frame(x, y, w, h, 0.0, 1.2, PENCIL);
    pn.line((x, y + 26.0), (x + w, y + 26.0), 1.0, PENCIL);
    pn.line((x + 66.0, y + 26.0), (x + 66.0, y + h), 1.0, PENCIL);
    pn.write(Face::Typewriter, x + 8.0, y + 13.0, if name.len() > 20 { 11.5 } else { 13.0 }, Al::Left, pn.th.ink, name);
    let hz = pn.probe(1);
    if hz > 0.0 {
        pn.set_num("tuner hz", hz);
        pn.set_num("tuner time", pn.time as f32);
    }
    let fresh = pn.time as f32 - pn.num("tuner time") < 1.5 && pn.num("tuner hz") > 0.0;
    let a4 = pn.v(TUNE_A);
    let (sx, sw) = (x + 78.0, w - 90.0);
    for k in 0..=10 {
        let tx = sx + sw * k as f32 / 10.0;
        pn.line((tx, y + 50.0 - if k == 5 { 8.0 } else { 3.0 }), (tx, y + 50.0), 0.9, PENCIL);
    }
    pn.line((sx, y + 50.0), (sx + sw, y + 50.0), 0.9, PENCIL);
    if fresh {
        let note = 69.0 + 12.0 * (pn.num("tuner hz") / a4).log2();
        let cents = (note - note.round()) * 100.0;
        let c = if cents.abs() < 3.0 { rgb(0x3c8a4c) } else { RED };
        pn.write(Face::Typewriter, x + 33.0, y + 58.0, 28.0, Al::Mid, c, NOTES[(note.round() as i32).rem_euclid(12) as usize]);
        let tx = sx + sw * (0.5 + cents / 100.0);
        pn.shape(&[(tx, y + 50.0), (tx - 5.0, y + 59.0), (tx + 5.0, y + 59.0)], c);
        pn.write(Face::Typewriter, sx + sw, y + 38.0, 10.0, Al::Right, c, &format!("{cents:+.0}"));
    } else {
        pn.write(Face::Typewriter, x + 33.0, y + 58.0, 12.0, Al::Mid, pn.th.dim, "tuner");
    }
    pn.switch_named(MUTE, x + 76.0, y + 78.0, "Silent");
    concert(pn, sx + 60.0, y + 37.0);
}

/// Concert pitch of the tuner, to be pulled up and down.
fn concert(pn: &mut Panel, x: f32, y: f32) {
    let r = pn
        .touch("concert a", pn.rect(x - 58.0, y - 9.0, 62.0, 18.0), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeVertical)
        .on_hover_text("Concert A of the tuner. Drag it up or down, double-click for 440.");
    if r.dragged() {
        pn.set(TUNE_A, (pn.v(TUNE_A) - 0.2 * r.drag_delta().y).clamp(415.0, 466.0));
    }
    if r.double_clicked() {
        pn.set(TUNE_A, 440.0);
    }
    let c = if r.hovered() || r.dragged() { pn.th.ink } else { pn.th.dim };
    pn.write(Face::Typewriter, x, y, 10.5, Al::Right, c, &format!("A = {:.0} Hz", pn.v(TUNE_A)));
}

fn pickup(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    pn.write(Face::Typewriter, x + 16.0, y + 21.0, 14.0, Al::Left, RED, "Pickup");
    pn.pick_bare(PICKUP, x + 90.0, y + 10.0, 190.0);
    pn.switch_named(TURN, x + 306.0, y + 21.0, "Turn the phase");
    let learned = pn.pick_of(SOURCE) == 1;
    pn.knobs(&[INPUT as usize, COLOUR as usize, QUACK as usize, SOFT as usize, LOW_CUT as usize], x + 54.0, y + 82.0, 25.0, 96.0);
    if learned {
        pn.fill(x + 100.0, y + 46.0, 100.0, 86.0, 0.0, clear(rgb(0xf8f9f5), 0.6));
    }
    // How much the quack is held down at this moment.
    let down = pn.falling("quack", (-pn.probe(4) / 14.0).clamp(0.0, 1.0));
    pn.line((x + 200.0, y + 140.0), (x + 292.0, y + 140.0), 1.0, PALE);
    pn.line((x + 246.0 - 46.0 * down, y + 140.0), (x + 246.0 + 46.0 * down, y + 140.0), 3.0, RED);
}

fn curves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    sheet(pn, x, y, w, h);
    let (gx, gy, gw, gh) = (x + 12.0, y + 30.0, w - 24.0, h - 44.0);
    pn.write(Face::Typewriter, x + 16.0, y + 18.0, 12.0, Al::Left, pn.th.dim, "from the pickup");
    pn.write(Face::Typewriter, x + 150.0, y + 18.0, 12.0, Al::Left, BLUE, "to the air");
    pn.freq_grid(gx, gy, gw, gh);
    // The numbers stay below the ground line.
    let gh = gh - 16.0;
    pn.line((gx, gy + gh), (gx + gw, gy + gh), 1.0, PENCIL);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(gx, gy - 4.0, gw, gh + 4.0));
    // The wood itself, with 0 dB in the middle and 6 dB from line to line.
    for k in 1..8 {
        let y = gy + gh * k as f32 / 8.0;
        pn.line((gx, y), (gx + gw, y), 1.0, clear(PALE, if k == 4 { 0.9 } else { 0.3 }));
    }
    let points: Vec<(f32, f32)> = (0..CURVE_POINTS)
        .map(|k| (gx + gw * k as f32 / (CURVE_POINTS - 1) as f32, gy + gh * (0.5 - pn.probe(CURVE + k).clamp(-30.0, 30.0) / 48.0)))
        .collect();
    if pn.pick_of(SOURCE) == 0 && !pn.on(LEARN) {
        pencil(pn, &points, 1.4, clear(RED, 0.3 + 0.7 * pn.v(BLEND)));
        pn.write(Face::Typewriter, x + w - 16.0, y + 18.0, 12.0, Al::Right, RED, "what the wood does");
    }
    pn.spectrum(BEFORE, gx, gy, gw, gh, clear(pn.th.dim, 0.7), false);
    pn.spectrum(AFTER, gx, gy, gw, gh, BLUE, true);
    let learned = pn.pick_of(SOURCE) == 1;
    if learned || pn.on(LEARN) {
        let curve = if pn.on(LEARN) && pn.probe(3) > 0.5 {
            Some(learn::correction(&heard(pn.shared)).to_vec())
        } else {
            pn.shared.array(SLOTS[pn.pick_of(SLOT).min(7)])
        };
        if let Some(c) = curve.filter(|c| c.len() == learn::BANDS) {
            let points: Vec<_> = c
                .iter()
                .enumerate()
                .map(|(k, y)| (gx + gw * Panel::freq_place(learn::band_hz(k as f32)), gy + gh * (0.5 - y / 60.0)))
                .collect();
            pencil(pn, &points, 1.6, RED);
            pn.write(Face::Typewriter, x + w - 16.0, y + 18.0, 12.0, Al::Right, RED, "correction");
        }
    }
    for k in 0..6 {
        let (f, d) = (pn.probe(10 + 2 * k), pn.probe(11 + 2 * k));
        if d < -0.5 {
            let fx = gx + gw * Panel::freq_place(f.max(20.0));
            pn.shape(&[(fx - 5.0, gy), (fx + 5.0, gy), (fx, gy + 12.0 - d * 2.0)], RED);
            pn.write(Face::Typewriter, fx + 8.0, gy + 8.0, 10.0, Al::Left, RED, &format!("{f:.0}"));
        }
    }
    pn.p = whole;
}

// ------------------------------------------------------------------------------------------ pages

fn wood(pn: &mut Panel) {
    pn.choice(SOURCE, 568.0, 272.0, 220.0, 24.0);
    if pn.pick_of(SOURCE) == 1 {
        pn.text(800.0, 284.0, 11.0, Al::Left, pn.th.dim, "Number");
        slots(pn, 846.0, 272.0, 262.0, 24.0);
    }
    let now = pn.pick_of(BODY);
    let faded = pn.pick_of(SOURCE) == 1;
    for (k, kind) in KINDS.iter().enumerate() {
        let (c, r) = (k / 13, k % 13);
        let (tx, ty) = (572.0 + c as f32 * 182.0, 314.0 + r as f32 * 15.0);
        let t = pn.touch(("body", k), pn.rect(tx - 4.0, ty - 7.5, 176.0, 15.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if t.clicked() {
            pn.set(BODY, k as f32);
            pn.set(SOURCE, 0.0);
        }
        let on = k == now && !faded;
        if on {
            pn.fill(tx - 4.0, ty - 7.5, 174.0, 15.0, 1.0, clear(SPRUCE, 0.75));
        }
        pn.write(
            Face::Typewriter,
            tx,
            ty,
            11.5,
            Al::Left,
            if on {
                RED
            } else if t.hovered() {
                BLUE
            } else {
                pn.th.ink
            },
            kind.name,
        );
    }
    pn.line((566.0, 510.0), (1110.0, 510.0), 0.8, PALE);
    pn.knob(BLEND, 624.0, 562.0, 33.0);
    pn.knobs(&[SIZE as usize, BRIGHT as usize, RING as usize, DISTANCE as usize, MIC_WIDTH as usize], 706.0, 562.0, 25.0, 92.0);
    pn.pick_bare(MIC, 960.0, 614.0, 148.0);
    pn.text(952.0, 625.0, 11.0, Al::Right, pn.th.dim, "Microphone at the");
}

/// Eight places for corrections, with a small picture of each.
fn slots(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let now = pn.pick_of(SLOT);
    for (k, name) in SLOTS.iter().enumerate() {
        let cw = w / 8.0;
        let bx = x + k as f32 * cw;
        let t = pn.touch(("slot", k, y as i32), pn.rect(bx, y, cw - 3.0, h), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if t.clicked() {
            pn.set(SLOT, k as f32);
        }
        pn.fill(bx, y, cw - 3.0, h, 1.0, if k == now { clear(SPRUCE, 0.9) } else { rgb(0xffffff) });
        pn.frame(bx, y, cw - 3.0, h, 1.0, 1.0, if k == now { RED } else { PALE });
        if let Some(c) = pn.shared.array(name).filter(|c| c.len() == learn::BANDS) {
            let mid = y + h * if h > 40.0 { 0.62 } else { 0.5 };
            let points: Vec<_> = c
                .iter()
                .step_by(6)
                .enumerate()
                .map(|(j, d)| (bx + 3.0 + (cw - 9.0) * j as f32 / 31.0, mid - (d / 30.0).clamp(-1.0, 1.0) * h * 0.30))
                .collect();
            pn.path(&points, 1.2, if k == now { RED } else { BLUE });
        }
        pn.write(Face::Typewriter, bx + 4.0, y + 8.0, 9.5, Al::Left, pn.th.dim, &(k + 1).to_string());
    }
}

fn learning(pn: &mut Panel) {
    let (x, dim) = (572.0, pn.th.dim);
    pn.write(Face::Typewriter, x, 282.0, 14.0, Al::Left, RED, "Teach it your instrument");
    slots(pn, x, 298.0, 536.0, 58.0);
    // Way one: both at the same time.
    pn.write(Face::Typewriter, x, 380.0, 13.0, Al::Left, BLUE, "A  Play now");
    for (k, t) in [
        "Pickup into this plugin, a good microphone into its side input.",
        "Press the button, play everything the instrument can for half a minute,",
        "press again. Room noise is left out by itself.",
    ]
    .iter()
    .enumerate()
    {
        pn.text(x, 398.0 + k as f32 * 15.0, 11.0, Al::Left, dim, t);
    }
    let on = pn.on(LEARN);
    if pn.button(if on { "Stop and use it" } else { "Listen to both" }, x + 392.0, 372.0, 144.0, 32.0, on) {
        pn.set(LEARN, if on { 0.0 } else { 1.0 });
        if on {
            pn.set(SOURCE, 1.0);
        }
    }
    let seconds = pn.probe(3);
    pn.text(x + 392.0, 420.0, 10.5, Al::Left, dim, "microphone");
    pn.meter(x + 460.0, 416.0, 76.0, 7.0, if on { pn.probe(2) } else { 0.0 });
    let state = if on {
        format!("{seconds:.0} s heard, they agree by {:.0} %", 100.0 * learn::agreement(&heard(pn.shared)))
    } else {
        String::new()
    };
    pn.text(x + 536.0, 438.0, 10.5, Al::Right, if on { RED } else { dim }, &state);
    pn.line((566.0, 456.0), (1110.0, 456.0), 0.8, PALE);
    // Way two: files.
    pn.write(Face::Typewriter, x, 476.0, 13.0, Al::Left, BLUE, "B  From recordings");
    pn.text(x, 494.0, 11.0, Al::Left, dim, "Two WAV files of the same playing, or one with the pickup left and the microphone right.");
    let has = |pn: &Panel, name: &str| pn.shared.array(name).is_some_and(|a| a.len() > 1000);
    let (a, b) = (has(pn, "take pickup"), has(pn, "take mic"));
    for (k, (name, table, there)) in [("Pickup", "take pickup", a), ("Microphone", "take mic", b)].into_iter().enumerate() {
        if pn.button(&if there { format!("{name}: loaded") } else { format!("{name} …") }, x + k as f32 * 150.0, 508.0, 142.0, 26.0, there)
        {
            pn.open_audio(table, 45.0);
        }
    }
    if pn.button("One with both …", x + 300.0, 508.0, 142.0, 26.0, false) && pn.open_audio("take pickup", 45.0) {
        let new = pn.shared.array("take pickup").and_then(|f| learn::from_one(&f));
        finish(pn, new);
    }
    if a && b {
        // Both are there: compare them, and forget the recordings, which are large.
        let new = pn.shared.array("take pickup").zip(pn.shared.array("take mic")).and_then(|(a, b)| learn::from_files(&a, &b));
        finish(pn, new);
    }
    pn.line((566.0, 548.0), (1110.0, 548.0), 0.8, PALE);
    pn.slider(DETAIL, x, 570.0, 240.0);
    pn.slider(BLEND, x + 296.0, 570.0, 240.0);
    pn.text(x, 608.0, 11.0, Al::Left, dim, "Corrections are saved with the project and with your own presets.");
    if pn.button("Forget this one", x + 392.0, 612.0, 144.0, 24.0, false) {
        pn.shared.set_array(SLOTS[pn.pick_of(SLOT).min(7)], vec![0.0]);
        pn.mem.touched = true;
    }
}

fn finish(pn: &mut Panel, new: Option<([f32; learn::BANDS], f32)>) {
    pn.shared.set_array("take pickup", vec![0.0]);
    pn.shared.set_array("take mic", vec![0.0]);
    match new {
        Some((curve, agree)) => {
            pn.shared.set_array(SLOTS[pn.pick_of(SLOT).min(7)], curve.to_vec());
            pn.shared.say(if agree > 0.3 {
                format!("Learned. The two agree by {:.0} %", 100.0 * agree)
            } else {
                "Learned from the mean sound of both, they are not the same playing".into()
            });
            pn.set(SOURCE, 1.0);
        }
        None => pn.shared.say("Too short or too quiet, or the files have different rates"),
    }
    pn.mem.touched = true;
}

fn feedback(pn: &mut Panel) {
    let x = 572.0;
    pn.write(Face::Typewriter, x, 282.0, 14.0, Al::Left, RED, "Feedback");
    pn.choice(GUARD, x + 130.0, 271.0, 406.0, 24.0);
    pn.text(
        x,
        312.0,
        11.0,
        Al::Left,
        pn.th.dim,
        "A string gets quieter from the first moment. A tone that does not is caught and turned down.",
    );
    for k in 0..6 {
        let bx = x + k as f32 * 90.0;
        let (f, d) = (pn.probe(10 + 2 * k), pn.probe(11 + 2 * k));
        let on = d < -0.5;
        pn.fill(bx, 328.0, 84.0, 122.0, 0.0, rgb(0xffffff));
        pn.frame(bx, 328.0, 84.0, 122.0, 0.0, 1.0, if on { RED } else { PALE });
        for j in 1..4 {
            pn.line((bx + 4.0, 344.0 + j as f32 * 20.0), (bx + 80.0, 344.0 + j as f32 * 20.0), 0.6, clear(PALE, 0.7));
        }
        let points: Vec<_> = (0..=30)
            .map(|j| {
                let u = (j as f32 / 15.0 - 1.0) * 2.6;
                (bx + 4.0 + 76.0 * j as f32 / 30.0, 344.0 - d * 2.2 / (1.0 + (3.0 * u).powi(2)))
            })
            .collect();
        pencil(pn, &points, 1.5, if on { RED } else { PALE });
        pn.write(
            Face::Typewriter,
            bx + 42.0,
            438.0,
            11.0,
            Al::Mid,
            if on { pn.th.ink } else { PALE },
            &if on { format!("{f:.0} Hz {d:.0}") } else { "free".into() },
        );
    }
    pn.slider(DEEP, x, 480.0, 250.0);
    pn.text(x + 290.0, 477.0, 11.0, Al::Left, pn.th.dim, "They stay");
    pn.pick_bare(KEEP, x + 356.0, 466.0, 180.0);
    pn.line((566.0, 510.0), (1110.0, 510.0), 0.8, PALE);
    pn.write(Face::Typewriter, x, 532.0, 13.0, Al::Left, BLUE, "A notch of your own");
    pn.knobs(&[NOTCH_AT as usize, NOTCH as usize], x + 60.0, 580.0, 25.0, 110.0);
    pn.text(x + 250.0, 562.0, 11.0, Al::Left, pn.th.dim, "Bodies boom where their air and their top move,");
    pn.text(x + 250.0, 578.0, 11.0, Al::Left, pn.th.dim, "most guitars near 100 and 190 Hz.");
    for (k, f) in [100.0f32, 190.0, 220.0].into_iter().enumerate() {
        if pn.button(
            &format!("{f:.0} Hz"),
            x + 250.0 + k as f32 * 78.0,
            596.0,
            72.0,
            22.0,
            (pn.v(NOTCH_AT) - f).abs() < 0.5 && pn.v(NOTCH) < 0.0,
        ) {
            pn.set(NOTCH_AT, f);
            if pn.v(NOTCH) > -3.0 {
                pn.set(NOTCH, -9.0);
            }
        }
    }
}

fn tone(pn: &mut Panel) {
    let x = 572.0;
    pn.write(Face::Typewriter, x, 282.0, 14.0, Al::Left, RED, "Tone");
    pn.knobs(
        &[LOWS as usize, MIDS as usize, MIDS_AT as usize, HIGHS as usize, AIR as usize, PRESS as usize, PRESS_TIME as usize],
        x + 34.0,
        330.0,
        23.0,
        78.0,
    );
    let g = pn.falling("press", (-pn.probe(5) / 12.0).clamp(0.0, 1.0));
    pn.line((x + 394.0, 388.0), (x + 532.0, 388.0), 1.0, PALE);
    pn.line((x + 532.0 - 138.0 * g, 388.0), (x + 532.0, 388.0), 3.0, RED);
    pn.line((566.0, 402.0), (1110.0, 402.0), 0.8, PALE);
    pn.write(Face::Typewriter, x, 422.0, 14.0, Al::Left, RED, "Second player");
    pn.knobs(&[DOUBLE as usize, DOUBLE_LATE as usize, DOUBLE_LOOSE as usize], x + 40.0, 470.0, 23.0, 92.0);
    // Two hands beside each other, one behind.
    let (d, late) = (pn.v(DOUBLE), pn.v(DOUBLE_LATE));
    for (k, (at, c, a)) in [(0.0, BLUE, 1.0), (late * 900.0, RED, d), (late * 900.0 * 1.55, RED, d * 0.8)].into_iter().enumerate() {
        let points: Vec<_> = (0..=60)
            .map(|j| {
                let t = j as f32 / 60.0;
                let u = (t * 230.0 - at).max(0.0);
                (x + 300.0 + 236.0 * t, 446.0 + k as f32 * 22.0 - 13.0 * (-u / 40.0).exp() * (u * 0.55).sin())
            })
            .collect();
        pencil(pn, &points, 1.2, clear(c, a.max(0.08)));
    }
    pn.line((566.0, 524.0), (1110.0, 524.0), 0.8, PALE);
    pn.write(Face::Typewriter, x, 544.0, 14.0, Al::Left, RED, "Room");
    pn.choice(ROOM_KIND, x + 70.0, 533.0, 466.0, 22.0);
    pn.knobs(&[ROOM as usize, ROOM_SIZE as usize, LEVEL as usize], x + 40.0, 590.0, 23.0, 92.0);
    let kind = pn.pick_of(ROOM_KIND) as f32;
    let s = (16.0 + 9.0 * kind) * pn.v(ROOM_SIZE).sqrt();
    let (cx, base) = (x + 420.0, 640.0);
    // The room as a small section through the building.
    let roof: Vec<_> = [(-1.4, 0.0), (-1.4, -0.7), (0.0, -1.15), (1.4, -0.7), (1.4, 0.0), (-1.4, 0.0)]
        .iter()
        .map(|p| (cx + p.0 * s, base - 4.0 + p.1 * s))
        .collect();
    pencil(pn, &roof, 1.3, PENCIL);
    pn.circle(cx, base - 12.0, 2.5, RED);
    pn.line((cx, base - 10.0), (cx, base - 4.0), 1.4, RED);
    let _ = HEARD;
}

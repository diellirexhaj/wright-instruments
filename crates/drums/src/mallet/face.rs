//! The face of Malletwright: a blueprint of the two bodies and the spring between them. They bend
//! the way they swing, only slower, and what strikes, hears and joins them can be moved.

use super::P::*;
use super::bodies::{self, MOST, OWN, Partial};
use super::couple::{BOTH, Joined};
use super::{DEFS, P, PER_BODY, Shape};
use wright_core::face::*;

const PALE: Color32 = rgb(0xf2f7ff);
const CORAL: Color32 = rgb(0xffb38a);
/// Half the width of a body in the drawing.
const HALF: f32 = 168.0;

fn of(p: P, b: usize) -> usize {
    p as usize + b * PER_BODY
}

pub fn draw(pn: &mut Panel) {
    let hz = pn.probe(0);
    if hz > 5.0 {
        pn.set_num("hz", hz);
    } else if pn.num("hz") < 5.0 {
        pn.set_num("hz", 261.63);
    }
    let shape = Shape::of(&|p| pn.v(p));
    let own = pn.shared.array("own").filter(|t| t.len() >= 2 * OWN).unwrap_or_else(bodies::drawing);
    let mut list = [Joined::default(); BOTH];
    let n = shape.solve(pn.num("hz"), 48_000.0, &own, &mut list);
    let list = &list[..n];

    board(pn, 16.0, 12.0, 1088.0, 368.0);
    let touch = [body(pn, 0, 236.0, 196.0, &shape, &own, list), body(pn, 1, 884.0, 196.0, &shape, &own, list)];
    spring(pn, touch);
    middle(pn, 560.0);
    partials(pn, 30.0, 306.0, 1060.0, 62.0, list);

    knobs_of(pn, 0, 16.0, 390.0);
    knobs_of(pn, 1, 566.0, 390.0);
    exciters(pn, 16.0, 506.0);
}

fn board(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, rgb(0x0f3b6d));
    for k in 1..(w / 16.0) as usize {
        pn.line((x + k as f32 * 16.0, y), (x + k as f32 * 16.0, y + h), 1.0, clear(PALE, if k % 5 == 0 { 0.09 } else { 0.04 }));
    }
    for k in 1..=(h / 16.0) as usize {
        pn.line((x, y + k as f32 * 16.0), (x + w, y + k as f32 * 16.0), 1.0, clear(PALE, if k % 5 == 0 { 0.09 } else { 0.04 }));
    }
    pn.frame(x, y, w, h, 0.0, 1.5, clear(PALE, 0.8));
    pn.frame(x + 4.0, y + 4.0, w - 8.0, h - 8.0, 0.0, 1.0, clear(PALE, 0.35));
}

/// A box with its name written into the frame, as on a drawing.
fn sheet(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y, w, h, 0.0, clear(rgb(0x0f3b6d), 0.55));
    pn.frame(x, y, w, h, 0.0, 1.0, clear(PALE, 0.55));
    let wide = name.len() as f32 * 7.4 + 12.0;
    pn.fill(x + 10.0, y - 7.0, wide, 14.0, 0.0, pn.th.back);
    pn.title(x + 16.0, y, 12.5, Al::Left, PALE, name);
}

fn middle(pn: &mut Panel, cx: f32) {
    pn.slider(SHARE, cx - 88.0, 40.0, 176.0);
    pn.slider(BLEND, cx - 88.0, 78.0, 176.0);
    pn.knob(COUPLE, cx, 138.0, 26.0);
    pn.knob(WEIGHT, cx - 58.0, 212.0, 15.0);
    pn.knob(SPREAD, cx + 58.0, 212.0, 15.0);
}

/// Where a place on a body lies in the drawing, from its middle. `side` is -1 or 1.
fn place(kind: usize, pos: f32, side: f32) -> (f32, f32) {
    match kind {
        8 => {
            // From the rim up to the crown.
            let (r, y) = flank(BELL_LINE, pos);
            (side * r, y)
        }
        9 => {
            let (r, y) = flank(BOWL_LINE, pos);
            (side * r, y)
        }
        10 => {
            let (r, y) = flank(GLASS_LINE, pos);
            (side * r, y)
        }
        _ => (side * HALF * (1.0 - pos), 0.0),
    }
}

/// Half widths and heights of round things from the open edge on.
const BELL_LINE: &[(f32, f32)] = &[(104.0, 62.0), (86.0, 44.0), (70.0, 14.0), (62.0, -24.0), (52.0, -56.0), (30.0, -72.0), (0.0, -76.0)];
const BOWL_LINE: &[(f32, f32)] = &[(118.0, -34.0), (120.0, -10.0), (108.0, 20.0), (80.0, 44.0), (44.0, 56.0), (0.0, 58.0)];
const GLASS_LINE: &[(f32, f32)] = &[(54.0, -80.0), (64.0, -48.0), (62.0, -18.0), (42.0, 10.0), (12.0, 22.0), (5.0, 26.0)];

fn flank(line: &[(f32, f32)], pos: f32) -> (f32, f32) {
    let at = pos.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (at as usize).min(line.len() - 2);
    let f = at - i as f32;
    (line[i].0 + (line[i + 1].0 - line[i].0) * f, line[i].1 + (line[i + 1].1 - line[i].1) * f)
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    (0..=48)
        .map(|k| (from + (to - from) * k as f32 / 48.0) * std::f32::consts::TAU)
        .map(|a| (cx + rx * a.cos(), cy + ry * a.sin()))
        .collect()
}

/// Draws a body and what acts on it. Returns where the spring is fixed.
fn body(pn: &mut Panel, b: usize, cx: f32, cy: f32, shape: &Shape, own: &[f32], list: &[Joined]) -> (f32, f32) {
    let kind = pn.pick_of(of(A_KIND, b));
    let color = if b == 0 { PALE } else { CORAL };
    let side = if b == 0 { -1.0 } else { 1.0 };
    pn.title(
        if b == 0 { 32.0 } else { 1088.0 },
        38.0,
        24.0,
        if b == 0 { Al::Left } else { Al::Right },
        color,
        if b == 0 { "I" } else { "II" },
    );
    pn.pick_bare(of(A_KIND, b), if b == 0 { 58.0 } else { 912.0 }, 27.0, 150.0);

    // How much each of the first ways of swinging moves now, taken from the sound.
    let mut parts = [Partial::default(); MOST];
    let count = shape.partials(b, own, &mut parts);
    let note = pn.num("hz") * ((pn.v(of(A_TUNE, b)) + pn.v(of(A_FINE, b)) / 100.0) / 12.0).exp2();
    let mut swing = [0f32; 6];
    for (i, s) in swing.iter_mut().enumerate().take(count) {
        let f = note * parts[i].ratio;
        let near = list.iter().enumerate().min_by(|x, y| (x.1.freq - f).abs().total_cmp(&(y.1.freq - f).abs()));
        if let Some((k, o)) = near {
            let share = if b == 0 { 1.0 - o.second } else { o.second };
            let turn = (pn.time as f32 * (0.9 + 0.7 * i as f32)).fract() * std::f32::consts::TAU;
            *s = (pn.probe(100 + k).max(0.0).sqrt() * share.sqrt()).min(1.2) * turn.sin() / (1.0 + 0.6 * i as f32);
        }
    }
    let still = pn.time == 0.0;
    if still {
        swing = [0.0; 6];
    }
    figure(pn, kind, cx, cy, color, &swing, own);

    // Things that can be moved: the mallet, the ear, the spring.
    let marks = [(A_HIT, side, -1.0), (A_HEAR, -side, -1.0), (if b == 0 { A_TOUCH } else { B_TOUCH }, -side, 1.0)];
    let slot = |k: usize| if k == 2 { marks[2].0 as usize } else { of(marks[k].0, b) };
    let spots: [(f32, f32); 3] = std::array::from_fn(|k| {
        let (x, y) = place(kind, pn.v(slot(k)), marks[k].1);
        (cx + x, cy + y)
    });
    if kind != 13 {
        let r = pn.touch(("body", b), pn.rect(cx - HALF - 14.0, cy - 128.0, 2.0 * HALF + 28.0, 220.0), Sense::click_and_drag());
        let at = r.interact_pointer_pos().or(r.hover_pos()).map(|q| q - pn.origin);
        let name = if b == 0 { "held_a" } else { "held_b" };
        let nearest = |q: Vec2| {
            (0..3)
                .map(|k| (k, (q.x - spots[k].0).hypot(q.y - (spots[k].1 + [-34.0, -34.0, 24.0][k]))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|x| x.1 < 46.0)
                .map(|x| x.0)
        };
        if r.is_pointer_button_down_on() || r.dragged() {
            if pn.num(name) == 0.0
                && let Some(k) = at.and_then(nearest)
            {
                pn.set_num(name, k as f32 + 1.0);
            }
        } else {
            pn.set_num(name, 0.0);
        }
        if pn.num(name) > 0.0
            && let Some(q) = at
        {
            let k = pn.num(name) as usize - 1;
            // The place on the body that is nearest to the hand.
            let best = (0..=50).map(|i| i as f32 / 50.0).min_by(|x, y| {
                let far = |pos: f32| {
                    let (px, py) = place(kind, pos, marks[k].1);
                    (q.x - cx - px).abs() + 0.6 * (q.y - cy - py - [-34.0, -34.0, 24.0][k]).abs()
                };
                far(*x).total_cmp(&far(*y))
            });
            if let Some(x) = best {
                pn.set_norm(slot(k), x);
            }
        }
        let hot = if pn.num(name) > 0.0 { Some(pn.num(name) as usize - 1) } else { at.and_then(nearest) };
        if let Some(k) = hot {
            let i = slot(k);
            pn.text(cx, cy + 98.0, 11.0, Al::Mid, PALE, &format!("{} {}", DEFS[i].name, DEFS[i].text(pn.v(i), DEFS)));
        }
    }
    let struck = (std::f32::consts::FRAC_PI_4 * (1.0 + pn.v(SHARE))).sin_cos();
    let struck = if b == 0 { struck.1 } else { struck.0 };
    let heard = (std::f32::consts::FRAC_PI_4 * (1.0 + pn.v(BLEND))).sin_cos();
    let heard = if b == 0 { heard.1 } else { heard.0 };
    if kind != 13 {
        tools(pn, spots[0], side, struck);
        // The ear: a small microphone.
        let (ex, ey) = spots[1];
        let c = clear(PALE, 0.25 + 0.75 * heard);
        pn.ring(ex, ey - 34.0, 7.0, 1.6, c);
        pn.line((ex - 4.0, ey - 34.0), (ex + 4.0, ey - 34.0), 1.0, c);
        pn.line((ex - 3.0, ey - 37.0), (ex + 3.0, ey - 37.0), 1.0, c);
        pn.line((ex, ey - 41.0), (ex, ey - 54.0), 1.6, c);
        for k in 0..2 {
            pn.path(
                &oval(ex, ey - 26.0, 6.0 + 6.0 * k as f32, 4.0 + 4.0 * k as f32, 0.08, 0.42),
                1.0,
                clear(PALE, heard * (0.6 - 0.25 * k as f32)),
            );
        }
    }
    (spots[2].0, spots[2].1 + if (8..=10).contains(&kind) { 0.0 } else { 9.0 })
}

/// The mallet, the air and the bow at the place that is struck.
fn tools(pn: &mut Panel, (x, y): (f32, f32), side: f32, level: f32) {
    if level < 0.03 {
        return;
    }
    let fresh = pn.probe(1).clamp(0.0, 1.0);
    let c = clear(PALE, 0.2 + 0.8 * level);
    if pn.v(MALLET) > -47.5 {
        // A soft mallet is large and fluffy, a hard one small.
        let r = 11.0 - 7.0 * pn.v(HARD);
        let up = if pn.time == 0.0 { 18.0 } else { 4.0 + 22.0 * (1.0 - fresh) };
        let (hx, hy) = (x, y - r - up);
        pn.line((hx, hy), (hx + side * 74.0, hy - 38.0), 2.2, c);
        pn.circle(hx, hy, r, rgb(0x0f3b6d));
        pn.ring(hx, hy, r, 1.8, c);
        if pn.v(HARD) < 0.4 {
            pn.ring(hx, hy, r + 3.0, 1.0, clear(c, 0.4));
        } else {
            pn.circle(hx, hy, r * 0.5, c);
        }
    }
    if pn.v(AIR) > -47.5 {
        let lit = 0.35 + 0.65 * pn.probe(3).clamp(0.0, 1.0).sqrt();
        for k in 0..14 {
            let t = (pn.time as f32 * 0.9 + k as f32 * 0.618).fract();
            let spread = (k as f32 * 2.4).sin() * 16.0;
            pn.circle(x + spread * (0.3 + 0.7 * (1.0 - t)), y - 62.0 + 56.0 * t, 1.6, clear(PALE, lit * level * (1.0 - t * 0.5)));
        }
    }
    if pn.v(BOW) > 0.003 {
        let go = (pn.time as f32 * 0.5).sin() * 26.0 * pn.probe(2).clamp(0.0, 1.0);
        let a = (x - 78.0 + go, y - 16.0);
        let e = (x + 78.0 + go, y + 6.0);
        pn.line(a, e, 1.4, c);
        let points: Vec<(f32, f32)> = (0..=20)
            .map(|k| k as f32 / 20.0)
            .map(|t| (a.0 + (e.0 - a.0) * t, a.1 + (e.1 - a.1) * t - 6.0 - 12.0 * (t * std::f32::consts::PI).sin()))
            .collect();
        pn.path(&points, 2.6, c);
    }
}

fn figure(pn: &mut Panel, kind: usize, cx: f32, cy: f32, color: Color32, swing: &[f32; 6], own: &[f32]) {
    let faint = clear(color, 0.35);
    let pi = std::f32::consts::PI;
    let wave = |f: &dyn Fn(usize, f32) -> f32, u: f32| swing.iter().enumerate().map(|(i, a)| a * f(i, u)).sum::<f32>().clamp(-1.6, 1.6);
    match kind {
        0 => {
            let y = |u: f32| 20.0 * wave(&|i, u| ((i + 1) as f32 * pi * u).sin(), u);
            for s in [-1.0, 1.0] {
                pn.shape(
                    &[(cx + s * (HALF + 4.0), cy - 16.0), (cx + s * (HALF + 12.0), cy + 24.0), (cx + s * (HALF - 4.0), cy + 24.0)],
                    faint,
                );
            }
            pn.line((cx - HALF, cy + 24.0), (cx + HALF, cy + 24.0), 1.0, faint);
            let line = |k: f32| -> Vec<(f32, f32)> {
                (0..=60).map(|i| i as f32 / 60.0).map(|u| (cx - HALF + 2.0 * HALF * u, cy + k * y(u))).collect()
            };
            pn.path(&line(-1.0), 1.0, clear(color, 0.25));
            pn.path(&line(1.0), 2.4, color);
        }
        1..=4 => {
            // A bar seen from the front and a little from above.
            let held = kind == 4;
            let y = |u: f32| {
                15.0 * if held {
                    wave(&|i, u| bodies::held(i + 1, u as f64) * 0.6, u)
                } else {
                    wave(&|i, u| bodies::free(i + 1, u.min(1.0 - u) as f64) * if u > 0.5 && i % 2 == 1 { -0.7 } else { 0.7 }, u)
                }
            };
            // The hollow below decides on the second partial.
            let thick = |u: f32| match kind {
                2 => 6.0 + 9.0 * ((u - 0.5).abs() * 2.6 - 0.35).clamp(0.0, 1.0),
                3 => 9.0 + 6.0 * ((u - 0.5).abs() * 3.4 - 0.35).clamp(0.0, 1.0),
                4 => 5.0 + 4.0 * u,
                _ => 11.0,
            };
            let us: Vec<f32> = (0..=40).map(|i| i as f32 / 40.0).collect();
            let x = |u: f32| cx - HALF + 2.0 * HALF * u;
            let top: Vec<_> = us.iter().map(|u| (x(*u), cy + y(*u))).collect();
            let low: Vec<_> = us.iter().map(|u| (x(*u), cy + y(*u) + thick(*u))).collect();
            let far: Vec<_> = us.iter().map(|u| (x(*u) + 16.0, cy + y(*u) - 14.0)).collect();
            for k in 0..40 {
                pn.shape(&[top[k], top[k + 1], low[k + 1], low[k]], clear(color, 0.16));
                pn.shape(&[far[k], far[k + 1], top[k + 1], top[k]], clear(color, 0.07));
            }
            pn.path(&top, 1.8, color);
            pn.path(&low, 1.8, color);
            pn.path(&far, 1.2, clear(color, 0.7));
            for i in [0, 40] {
                pn.path(&[low[i], top[i], far[i]], 1.4, color);
            }
            if held {
                pn.fill(cx + HALF - 14.0, cy - 26.0, 30.0, 62.0, 0.0, rgb(0x0f3b6d));
                pn.frame(cx + HALF - 14.0, cy - 26.0, 30.0, 62.0, 0.0, 1.6, color);
                for k in 0..5 {
                    pn.line((cx + HALF - 14.0, cy - 14.0 + 12.0 * k as f32), (cx + HALF - 2.0, cy - 26.0 + 12.0 * k as f32), 1.0, faint);
                }
            } else {
                // Where it is held up: the places that stay still.
                for u in [0.224f32, 0.776] {
                    pn.path(&[(x(u) - 7.0, cy + 34.0), (x(u), cy + 18.0), (x(u) + 7.0, cy + 34.0)], 1.2, faint);
                }
            }
        }
        5 | 6 => {
            let z = |r: f32| 20.0 * wave(&|i, r| ((i as f32 + 0.5) * pi * r).cos() * (1.0 - r * r), r);
            for k in 1..=5 {
                let r = k as f32 / 5.0;
                let lift = if k == 5 { 0.0 } else { z(r) };
                pn.path(
                    &oval(cx, cy + lift, HALF * r, 34.0 * r, 0.0, 1.0),
                    if k == 5 { 2.2 } else { 1.0 },
                    if k == 5 { color } else { clear(color, 0.45) },
                );
            }
            pn.circle(cx, cy + z(0.0), 2.0, color);
            if kind == 6 {
                let points: Vec<_> =
                    (0..=40).map(|i| i as f32 / 40.0 * pi).map(|a| (cx - HALF * a.cos(), cy + 6.0 + 84.0 * a.sin().powf(0.8))).collect();
                pn.path(&points, 1.8, color);
            } else {
                for s in [-1.0, 1.0] {
                    pn.line((cx + s * HALF, cy), (cx + s * HALF, cy + 44.0), 1.8, color);
                }
                pn.path(&oval(cx, cy + 44.0, HALF, 34.0, 0.0, 0.5), 1.8, color);
                for k in 1..8 {
                    let a = k as f32 / 8.0 * pi;
                    pn.line((cx + HALF * a.cos(), cy + 34.0 * a.sin()), (cx + HALF * a.cos(), cy + 44.0 + 34.0 * a.sin()), 1.0, faint);
                }
            }
        }
        7 => {
            let z = |u: f32, v: f32| {
                16.0 * swing
                    .iter()
                    .enumerate()
                    .map(|(i, a)| a * ((i % 3 + 1) as f32 * pi * u).sin() * ((i / 2 + 1) as f32 * pi * v).sin())
                    .sum::<f32>()
                    .clamp(-1.6, 1.6)
            };
            let at = |u: f32, v: f32| (cx - HALF + 30.0 + 2.0 * (HALF - 30.0) * u + 56.0 * (v - 0.5), cy + 66.0 * (0.5 - v) + z(u, v));
            for k in 0..=8 {
                let t = k as f32 / 8.0;
                let edge = k == 0 || k == 8;
                let (w, c) = if edge { (1.8, color) } else { (1.0, clear(color, 0.4)) };
                pn.path(&(0..=24).map(|i| at(i as f32 / 24.0, t)).collect::<Vec<_>>(), w, c);
                pn.path(&(0..=16).map(|i| at(t, i as f32 / 16.0)).collect::<Vec<_>>(), w, c);
            }
        }
        8..=10 => {
            let line = [BELL_LINE, BOWL_LINE, GLASS_LINE][kind - 8];
            let wide = 1.0 + 0.10 * swing[0].clamp(-1.0, 1.0);
            for s in [-1.0f32, 1.0] {
                let points: Vec<_> = (0..=40)
                    .map(|i| i as f32 / 40.0)
                    .map(|u| {
                        let (r, y) = flank(line, u);
                        (cx + s * r * (1.0 + (wide - 1.0) * (1.0 - u)), cy + y)
                    })
                    .collect();
                pn.path(&points, 2.0, color);
            }
            // The open edge becomes an egg, first one way and then the other.
            let (r, y) = line[0];
            pn.path(&oval(cx, cy + y, r * wide, r * 0.22 / wide, 0.0, 1.0), 2.0, color);
            for u in [0.35, 0.65] {
                let (r, y) = flank(line, u);
                pn.path(&oval(cx, cy + y, r, r * 0.2, if kind == 8 { 0.0 } else { 0.0 }, 0.5), 1.0, faint);
            }
            match kind {
                8 => {
                    pn.path(&oval(cx, cy - 84.0, 9.0, 9.0, 0.35, 1.15), 2.0, color);
                    pn.line((cx, cy - 74.0), (cx, cy + 56.0), 1.0, faint);
                    pn.circle(cx, cy + 62.0, 7.0, faint);
                }
                10 => {
                    for s in [-1.0, 1.0] {
                        pn.line((cx + s * 5.0, cy + 26.0), (cx + s * 4.0, cy + 66.0), 1.6, color);
                    }
                    pn.path(&oval(cx, cy + 70.0, 42.0, 9.0, 0.0, 1.0), 1.8, color);
                }
                _ => {
                    pn.path(&oval(cx, cy + 62.0, 74.0, 10.0, 0.0, 1.0), 1.2, faint);
                }
            }
        }
        11 | 12 => {
            let closed = kind == 12;
            let f = |i: usize, u: f32| if closed { ((i as f32 + 0.5) * pi * u).sin() } else { ((i + 1) as f32 * pi * u).sin() };
            for s in [-1.0, 1.0] {
                pn.line((cx - HALF, cy + s * 22.0), (cx + HALF, cy + s * 22.0), 1.8, color);
                let points: Vec<_> = (0..=50)
                    .map(|i| i as f32 / 50.0)
                    .map(|u| (cx - HALF + 2.0 * HALF * u, cy + s * 17.0 * wave(&f, u).clamp(-1.0, 1.0)))
                    .collect();
                pn.path(&points, 1.2, clear(color, 0.75));
            }
            pn.path(&oval(cx - HALF, cy, 6.0, 22.0, 0.0, 1.0), 1.6, color);
            if closed {
                pn.fill(cx + HALF - 5.0, cy - 22.0, 9.0, 44.0, 0.0, color);
            } else {
                pn.path(&oval(cx + HALF, cy, 6.0, 22.0, 0.75, 1.25), 1.6, color);
            }
            // Little arrows of air.
            for k in 0..9 {
                let u = (k as f32 + 0.5) / 9.0;
                let d = 7.0 * wave(&|i, u| if closed { ((i as f32 + 0.5) * pi * u).cos() } else { ((i + 1) as f32 * pi * u).cos() }, u);
                let x = cx - HALF + 2.0 * HALF * u + d;
                pn.circle(x, cy, 1.8, faint);
            }
        }
        _ => pencil(pn, cx, cy, color, own),
    }
}

/// Partials that are drawn by hand: a line for each, its place the pitch, its height the strength.
fn pencil(pn: &mut Panel, cx: f32, cy: f32, color: Color32, own: &[f32]) {
    let (x, y, w, h) = (cx - HALF, cy - 100.0, 2.0 * HALF, 170.0);
    // Six octaves from one below the note.
    let to_x = |ratio: f32| x + (ratio.max(0.25).log2() + 1.0) / 6.0 * w;
    pn.line((x, y + h), (x + w, y + h), 1.6, color);
    for k in 0..=6 {
        let lx = x + k as f32 / 6.0 * w;
        pn.line((lx, y), (lx, y + h), 1.0, clear(color, 0.18));
        pn.text(lx, y + h + 11.0, 9.5, Al::Mid, clear(color, 0.8), &format!("{}", 2f32.powi(k - 1)));
    }
    let r = pn.touch("pencil", pn.rect(x - 6.0, y - 4.0, w + 12.0, h + 8.0), Sense::click_and_drag());
    let at = r.interact_pointer_pos().or(r.hover_pos()).map(|q| q - pn.origin);
    let near = |q: Vec2| (0..OWN).min_by(|a, b| (to_x(own[*a]) - q.x).abs().total_cmp(&(to_x(own[*b]) - q.x).abs())).unwrap_or(0);
    if r.is_pointer_button_down_on() || r.dragged() {
        if let Some(q) = at {
            if pn.num("line") == 0.0 {
                pn.set_num("line", near(q) as f32 + 1.0);
            }
            let k = pn.num("line") as usize - 1;
            let ratio = (((q.x - x) / w).clamp(0.0, 1.0) * 6.0 - 1.0).exp2();
            pn.shared.edit("own", k, ratio, bodies::drawing);
            pn.shared.edit("own", OWN + k, ((y + h - q.y) / h).clamp(0.0, 1.0), bodies::drawing);
            pn.mem.touched = true;
        }
    } else {
        pn.set_num("line", 0.0);
    }
    let hot = if pn.num("line") > 0.0 { Some(pn.num("line") as usize - 1) } else { at.map(near) };
    for k in 0..OWN {
        let lx = to_x(own[k]);
        let top = y + h - own[OWN + k].clamp(0.0, 1.0) * h;
        let on = hot == Some(k);
        pn.line((lx, y + h), (lx, top), if on { 3.0 } else { 2.0 }, if on { pn.th.accent } else { color });
        pn.circle(lx, top, if on { 5.0 } else { 3.5 }, if on { pn.th.accent } else { color });
    }
    if let Some(k) = hot {
        pn.text(cx, y - 10.0, 10.5, Al::Mid, PALE, &format!("{:.2} times the note, {:.0} %", own[k], own[OWN + k] * 100.0));
    }
}

fn spring(pn: &Panel, [a, b]: [(f32, f32); 2]) {
    let k = pn.v(COUPLE);
    let y = 270.0;
    let c = if k < 0.002 { clear(PALE, 0.25) } else { pn.th.accent };
    pn.circle(a.0, a.1, 3.5, c);
    pn.circle(b.0, b.1, 3.5, c);
    if k < 0.002 {
        // Nothing between them.
        pn.line(a, (a.0, y), 1.0, c);
        pn.line(b, (b.0, y), 1.0, c);
        return;
    }
    let (x0, x1) = (a.0 + 16.0, b.0 - 16.0);
    let mut points = vec![a, (a.0, y - 6.0), (a.0 + 6.0, y), (x0.max(a.0 + 6.0), y)];
    let turns = 34;
    // A stiff spring is drawn with a thick wire and low windings.
    let high = 13.0 - 6.0 * k;
    for i in 0..=turns {
        let t = i as f32 / turns as f32;
        let edge = (t * 8.0).min((1.0 - t) * 8.0).min(1.0);
        points.push((x0 + (x1 - x0) * t, y + high * edge * if i % 2 == 0 { 1.0 } else { -1.0 }));
    }
    points.extend([(b.0 - 6.0, y), (b.0, y - 6.0), b]);
    pn.path(&points, 1.2 + 2.6 * k, c);
}

/// All partials of the pair: the pitch across, the strength up, the colour tells whose it is.
fn partials(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, list: &[Joined]) {
    pn.line((x, y + h - 12.0), (x + w, y + h - 12.0), 1.0, clear(PALE, 0.6));
    let to_x = |f: f32| x + (f / 30.0).max(1e-3).log2() / (18_000f32 / 30.0).log2() * w;
    for (f, name) in [
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1000.0, "1 k"),
        (2000.0, "2 k"),
        (5000.0, "5 k"),
        (10_000.0, "10 k"),
    ] {
        pn.line((to_x(f), y + h - 12.0), (to_x(f), y + h - 8.0), 1.0, clear(PALE, 0.6));
        pn.text(to_x(f), y + h - 3.0, 8.5, Al::Mid, clear(PALE, 0.7), name);
    }
    let size = |o: &Joined| o.hit.abs() * o.left.hypot(o.right);
    let most = list.iter().map(size).fold(1e-6, f32::max);
    for (k, o) in list.iter().enumerate() {
        let level = (1.0 + (size(o) / most).max(1e-4).log10() / 3.0).clamp(0.02, 1.0);
        let c = between(PALE, CORAL, o.second);
        let lx = to_x(o.freq);
        if lx < x || lx > x + w {
            continue;
        }
        let live = pn.probe(100 + k).clamp(0.0, 1.0).sqrt();
        let top = y + h - 12.0 - level * (h - 16.0);
        if live > 0.02 {
            pn.line((lx, y + h - 12.0), (lx, top), 7.0, clear(c, 0.35 * live));
        }
        // A long partial is drawn stronger than a short one.
        pn.line((lx, y + h - 12.0), (lx, top), 1.4, clear(c, (0.35 + 0.25 * (o.t60 * 4.0).max(0.01).log2() * 0.4).clamp(0.3, 1.0)));
        pn.circle(lx, top, 1.8, c);
    }
}

fn knobs_of(pn: &mut Panel, b: usize, x: f32, y: f32) {
    let w = 538.0;
    pn.fill(x, y, w, 100.0, 0.0, clear(rgb(0x0f3b6d), 0.55));
    pn.frame(x, y, w, 100.0, 0.0, 1.0, clear(if b == 0 { PALE } else { CORAL }, 0.65));
    let names = ["Tuning", "Fine", "Decay", "Softness", "Stretch", "Partials", "Damper", "Keys"];
    for (k, p) in [A_TUNE, A_FINE, A_DECAY, A_SOFT, A_STRETCH, A_COUNT, A_DAMP, A_KEYS].into_iter().enumerate() {
        small(pn, of(p, b), x + 36.0 + k as f32 * 66.5, y + 32.0, 17.0, names[k]);
    }
    pn.switch(of(A_FIX, b), x + 14.0, y + 84.0);
    let hint = if b == 0 { "Decay in seconds at middle C" } else { "A damper of 10 s lets it ring" };
    pn.text(x + w - 12.0, y + 84.0, 9.5, Al::Right, pn.th.dim, hint);
}

/// A knob with a short name, which shows its value while it is turned.
fn small(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32, name: &str) {
    let th = pn.th;
    let (_, near) = pn.bare_knob(th.knob, th.cap, i, x, y, r);
    let text = if near { DEFS[i].text(pn.v(i), DEFS) } else { name.into() };
    pn.text(x, y + r + 12.0, 10.0, Al::Mid, if near { th.accent } else { th.ink }, &text);
}

fn exciters(pn: &mut Panel, x: f32, y: f32) {
    let h = 162.0;
    let (r, y1, y2) = (14.5, y + 36.0, y + 110.0);
    sheet(pn, x, y, 290.0, h, "Mallet");
    for (k, (p, name)) in
        [(MALLET, "Level"), (HARD, "Hard"), (HARD_VEL, "by force"), (HARD_KEY, "by key"), (KNOCK, "Knock")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 56.5, y1, r, name);
    }
    for (k, (p, name)) in [(SCRATCH, "Rough"), (BOUNCE, "Bounce"), (ROLL, "Roll"), (ROLL_SOFT, "Roll level")].into_iter().enumerate() {
        small(pn, p as usize, x + 32.0 + k as f32 * 66.0, y2, r, name);
    }
    let x = x + 302.0;
    sheet(pn, x, y, 312.0, h, "Air");
    for (k, (p, name)) in
        [(AIR, "Level"), (AIR_CUT, "Cutoff"), (AIR_PEAK, "Peak"), (AIR_KEY, "Keys"), (GRAINS, "Density")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 61.0, y1, r, name);
    }
    for (k, (p, name)) in
        [(AIR_ATTACK, "Attack"), (AIR_DECAY, "Decay"), (AIR_SUSTAIN, "Sustain"), (AIR_RELEASE, "Release")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 52.0, y2, r, name);
    }
    pn.choice(AIR_KIND, x + 218.0, y2 - 12.0, 86.0, 22.0);
    let x = x + 324.0;
    sheet(pn, x, y, 136.0, h, "Bow");
    for (k, (p, name)) in [(BOW, "Pressure"), (BOW_LEVEL, "Speed"), (BOW_ATTACK, "Attack"), (BOW_ROUGH, "Hair")].into_iter().enumerate() {
        small(pn, p as usize, x + 36.0 + (k % 2) as f32 * 64.0, if k < 2 { y1 } else { y2 }, r, name);
    }
    let x = x + 148.0;
    sheet(pn, x, y, 1104.0 - x, h, "Playing");
    for (k, (p, name)) in
        [(TOUCH, "Touch"), (TENSION, "Tension"), (WOBBLE, "Vibrato"), (WOBBLE_RATE, "Rate"), (LEVEL, "Output")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 62.0, y1, r, name);
    }
    for (k, (p, name)) in [(FAN, "Motor"), (FAN_RATE, "Rate"), (SLIDE, "Slide"), (OCTAVE, "Octave")].into_iter().enumerate() {
        small(pn, p as usize, x + 32.0 + k as f32 * 52.0, y2, r, name);
    }
    pn.pick_bare(MODE, x + 218.0, y2 - 12.0, 1104.0 - x - 226.0);
}

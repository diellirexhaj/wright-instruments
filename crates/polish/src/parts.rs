//! Pieces that several faces of this crate share. Only behaviour: every face paints itself.

use crate::spectral::{WAY_TABLE, WAYS};
use wright_core::face::light;
use wright_core::face::*;

/// Probes where an engine with a choice of delay tells what it is doing: the way it works plus
/// one, its delay in samples, and the sample rate.
pub const AT_WAY: usize = 2040;

/// The choice between linear phase, minimum phase and no delay. It is a table and not a
/// parameter, because the host asks for the delay before it sends any.
pub fn way(pn: &mut Panel, usual: usize) -> (usize, bool) {
    let stored = pn.shared.array(WAY_TABLE).and_then(|t| t.first().map(|x| (*x as usize).min(2)));
    let known = pn.mem.nums.get("way").map(|x| *x as usize);
    let now = match (stored, known) {
        (Some(s), _) => s,
        // Loading a sound has cleared the tables, but this choice belongs to the player.
        (None, Some(k)) if k != usual => {
            pn.shared.set_array(WAY_TABLE, vec![k as f32]);
            k
        }
        _ => usual,
    };
    pn.set_num("way", now as f32);
    let runs = pn.probe(AT_WAY) as usize;
    (now, runs == 0 || runs == now + 1)
}

pub fn set_way(pn: &mut Panel, k: usize) {
    pn.shared.set_array(WAY_TABLE, vec![k as f32]);
    pn.set_num("way", k as f32);
    pn.mem.touched = true;
}

/// Three buttons for the ways to work, and a line about the delay below them.
pub fn way_buttons(pn: &mut Panel, usual: usize, x: f32, y: f32, w: f32, h: f32) {
    way_buttons_in(pn, usual, x, y, w, h, w);
}

/// The same where the line below may be longer than the buttons.
pub fn way_buttons_in(pn: &mut Panel, usual: usize, x: f32, y: f32, w: f32, h: f32, room: f32) {
    let th = pn.th;
    let (now, runs) = way(pn, usual);
    let step = w / 3.0;
    for (k, (name, _)) in WAYS.iter().enumerate() {
        if pn.button(name, x + k as f32 * step + 1.0, y, step - 2.0, h, k == now) && k != now {
            set_way(pn, k);
        }
    }
    let (delay, rate) = (pn.probe(AT_WAY + 1), pn.probe(AT_WAY + 2).max(1.0));
    let text = if runs {
        format!("{}. Delay {:.1} ms", WAYS[now].1, delay / rate * 1000.0)
    } else {
        "Starts when the host switches the plugin on again".to_owned()
    };
    let color = if runs { th.dim } else { th.second };
    // Two lines where there is no room for one.
    let half = if room > 230.0 { None } else { text.find(". ").map(|k| k + 1).or_else(|| text.find(" the plugin")) };
    match half {
        Some(k) => {
            pn.text(x + 2.0, y + h + 11.0, 11.0, Al::Left, color, &text[..k]);
            pn.text(x + 2.0, y + h + 25.0, 11.0, Al::Left, color, text[k..].trim_start());
        }
        None => pn.text(x + 2.0, y + h + 11.0, 11.0, Al::Left, color, &text),
    }
}

pub fn tell_way(ctx: &wright_core::Ctx, way: crate::spectral::Way, latency: usize) {
    ctx.probe(AT_WAY, way as usize as f32 + 1.0);
    ctx.probe(AT_WAY + 1, latency as f32);
    ctx.probe(AT_WAY + 2, ctx.rate);
}

/// The point on a circle of size one at `turn`, counted as [`draw::arc`] does.
pub fn clock(turn: f32) -> (f32, f32) {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    (cos, sin)
}

/// How far the wheel was turned in this frame, about 1 for a notch.
pub fn wheel(pn: &Panel) -> f32 {
    pn.ui.input(|i| (i.smooth_scroll_delta().x + i.smooth_scroll_delta().y) / 50.0)
}

/// A knob whose full name would be too long for its place.
pub fn short(pn: &mut Panel, p: impl Into<usize>, name: &str, x: f32, y: f32, r: f32) {
    let (i, th) = (p.into(), pn.th);
    let (_, near) = pn.bare_knob(th.knob, th.cap, i, x, y, r);
    let value = if near { pn.defs[i].text(pn.v(i), pn.defs) } else { String::new() };
    let (color, text) = if near { (th.accent, value.as_str()) } else { (th.dim, name) };
    pn.text(x, y + r + 13.0, 11.0, Al::Mid, color, text);
}

/// What a big control of an own shape does: drag, wheel, double click.
pub fn turn(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32) {
    let hit = pn.touch(("dial", i), Rect::from_center_size(pn.at(x, y), Vec2::splat(r * 2.0)), Sense::click_and_drag());
    let n = pn.norm(i);
    if hit.dragged() {
        let d = hit.drag_delta();
        let fine = pn.ui.input(|k| k.modifiers.shift);
        pn.set_norm(i, (n + (d.x * 0.35 - d.y) / 190.0 * if fine { 0.12 } else { 1.0 }).clamp(0.0, 1.0));
    }
    if hit.double_clicked() {
        let d = pn.defs[i].default();
        pn.set(i, d);
    } else if hit.hovered() {
        let w = wheel(pn);
        if w != 0.0 {
            pn.set_norm(i, (n + w * 0.025).clamp(0.0, 1.0));
        }
    }
}

/// A sheet of coloured triangles: `rows` points one below the other for each of the `columns`.
/// Everything becomes one mesh, so that a picture with hundreds of columns costs little.
pub fn weave(p: &Painter, columns: usize, rows: usize, mut at: impl FnMut(usize, usize) -> (Pos2, Color32)) {
    let mut shape = light::Shape::Mesh(Default::default());
    if let light::Shape::Mesh(m) = &mut shape {
        let m = std::sync::Arc::make_mut(m);
        m.reserve_vertices(columns * rows);
        m.reserve_triangles(2 * columns * rows);
        for k in 0..columns {
            for j in 0..rows {
                let (pos, color) = at(k, j);
                m.colored_vertex(pos, color);
                if k > 0 && j > 0 {
                    let i = (k * rows + j) as u32;
                    let old = i - rows as u32;
                    m.add_triangle(old - 1, old, i);
                    m.add_triangle(old - 1, i, i - 1);
                }
            }
        }
    }
    p.add(shape);
}

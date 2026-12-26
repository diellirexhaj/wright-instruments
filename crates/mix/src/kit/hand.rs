//! Small helpers for windows on which things are dragged about freely.

use wright_core::face::light;
use wright_core::face::*;

/// How far the wheel was turned in this frame, 1 for a notch.
pub fn wheel(pn: &Panel) -> f32 {
    pn.ui.input(|i| {
        let d = i.smooth_scroll_delta();
        d.x + d.y
    }) / 50.0
}

pub fn fine(pn: &Panel) -> bool {
    pn.ui.input(|i| i.modifiers.shift)
}

/// Several parameters that move together while the mouse is down.
pub fn begin(pn: &mut Panel, all: &[usize]) {
    for i in all {
        pn.link.begin(*i);
    }
}

pub fn slide(pn: &mut Panel, i: usize, plain: f32) {
    pn.shared.over[i].set(f32::NAN);
    let norm = pn.defs[i].norm(plain, pn.defs.len()).clamp(0.0, 1.0);
    pn.link.set(i, norm);
}

pub fn end(pn: &mut Panel, all: &[usize]) {
    for i in all {
        pn.link.end(*i);
    }
    pn.mem.touched = true;
}

/// A slider for something that is not a parameter. `show` writes the value.
#[allow(clippy::too_many_arguments)]
pub fn dial(
    pn: &mut Panel,
    key: &'static str,
    name: &str,
    x: f32,
    y: f32,
    w: f32,
    range: (f32, f32),
    start: f32,
    show: impl Fn(f32) -> String,
) -> f32 {
    let mut v = pn.mem.nums.get(key).copied().unwrap_or(start);
    let r = pn.touch(("dial", key), pn.rect(x, y - 12.0, w, 30.0), Sense::click_and_drag());
    if r.dragged() {
        v = (v + r.drag_delta().x / w * (range.1 - range.0) * if fine(pn) { 0.12 } else { 1.0 }).clamp(range.0, range.1);
        pn.set_num(key, v);
    }
    if r.double_clicked() {
        v = start;
        pn.set_num(key, v);
    }
    let th = pn.th;
    let n = (v - range.0) / (range.1 - range.0);
    pn.text(x, y - 3.0, 11.0, Al::Left, if r.hovered() { th.ink } else { th.dim }, name);
    pn.text(x + w, y - 3.0, 11.0, Al::Right, th.ink, &show(v));
    pn.fill(x, y + 7.0, w, 4.0, 2.0, between(th.back, Color32::BLACK, 0.4));
    pn.fill(x, y + 7.0, w * n, 4.0, 2.0, th.accent);
    pn.fill(x + w * n - 3.0, y + 3.5, 6.0, 11.0, 2.0, th.ink);
    v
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

/// Draws only inside a rectangle.
pub fn inside<'a>(pn: &mut Panel<'a>, x: f32, y: f32, w: f32, h: f32, draw: impl FnOnce(&mut Panel<'a>)) {
    let part = pn.p.with_clip_rect(pn.rect(x, y, w, h).intersect(pn.p.clip_rect()));
    let whole = std::mem::replace(&mut pn.p, part);
    draw(pn);
    pn.p = whole;
}

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn note_of(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

pub fn hz_of(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

pub fn note_name(hz: f32) -> String {
    let n = note_of(hz).round() as i32;
    format!("{}{}", NOTES[n.rem_euclid(12) as usize], n.div_euclid(12) - 1)
}

pub fn hz_text(f: f32) -> String {
    if f < 100.0 {
        format!("{f:.1} Hz")
    } else if f < 1000.0 {
        format!("{f:.0} Hz")
    } else if f < 10_000.0 {
        format!("{:.2} kHz", f / 1000.0)
    } else {
        format!("{:.1} kHz", f / 1000.0)
    }
}

/// A switch whose track can also be seen on a black window.
pub fn switch(pn: &mut Panel, p: impl Into<usize>, x: f32, y: f32, name: &str) {
    pn.switch_named(p, x, y, name);
    pn.frame(x, y - 7.0, 26.0, 14.0, 7.0, 1.0, clear(pn.th.dim, 0.55));
}

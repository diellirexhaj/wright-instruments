//! The field in which curves are drawn, the same behaviour for all plugins of this crate and
//! another look in each.

use crate::curve::{self, KINDS, POINTS, Point};
use wright_core::face::*;

pub struct Look {
    pub line: Color32,
    pub fill: Color32,
    pub point: Color32,
    /// Around points and for text.
    pub ink: Color32,
    pub width: f32,
    /// Square points and no soft edges.
    pub square: bool,
    /// Parts of the grid that points snap to, 0 for none.
    pub grid: usize,
    /// Paints steps instead of moving points.
    pub pencil: bool,
}

/// The line through all points, in the units of the panel.
pub fn trace(points: &[Point], x: f32, y: f32, w: f32, h: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(points.len() * 8);
    for p in points.windows(2) {
        let (a, b) = (&p[0], &p[1]);
        let straight = a.kind == 0.0 && a.bend == 0.0;
        let n = if straight || b.x - a.x < 1e-6 { 1 } else { ((b.x - a.x) * w / 3.0).ceil().clamp(4.0, 160.0) as usize };
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((x + w * (a.x + (b.x - a.x) * t), y + h * (1.0 - a.between(b, t))));
        }
        if a.kind >= 2.0 {
            out.push((x + w * b.x, y + h * (1.0 - a.between(b, 1.0))));
        }
    }
    if let Some(p) = points.last() {
        out.push((x + w * p.x, y + h * (1.0 - p.y)));
    }
    out
}

/// Paints a curve without letting anybody change it.
pub fn show(pn: &Panel, points: &[Point], x: f32, y: f32, w: f32, h: f32, width: f32, line: Color32, fill: Color32) {
    let way = trace(points, x, y, w, h);
    if fill.a() > 0 {
        let on_screen: Vec<_> = way.iter().map(|q| pn.at(q.0, q.1)).collect();
        draw::under(&pn.p, &on_screen, pn.at(0.0, y + h).y, fill, fill);
    }
    pn.path(&way, width, line);
}

/// The points of a table, or those it starts with.
pub fn load(pn: &Panel, table: &str, start: &dyn Fn() -> Vec<Point>) -> Vec<Point> {
    pn.shared.array(table).map_or_else(start, |t| curve::points(&t))
}

pub fn save(pn: &mut Panel, table: &str, points: &[Point]) {
    pn.shared.set_array(table, curve::write(points));
    pn.mem.touched = true;
}

/// The curve with everything to change it: click for a new point, drag points and the small
/// rings between them, double click takes a point away, the right button opens a list.
/// Returns where the mouse is, 0 to 1.
pub fn edit(
    pn: &mut Panel,
    table: &str,
    start: &dyn Fn() -> Vec<Point>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    look: &Look,
) -> Option<(f32, f32)> {
    let mut p = load(pn, table, start);
    let mut changed = false;
    let snap = |q: f32, free: bool| if look.grid > 0 && !free { (q * look.grid as f32).round() / look.grid as f32 } else { q };
    let free = pn.ui.input(|i| i.modifiers.alt || i.modifiers.shift);
    let ground = pn.touch(("curve", table), pn.rect(x, y, w, h), Sense::click_and_drag());
    let origin = pn.origin;
    let place = |q: Vec2| (((q.x - x) / w).clamp(0.0, 1.0), (1.0 - (q.y - y) / h).clamp(0.0, 1.0));
    let mouse = ground.interact_pointer_pos().or(ground.hover_pos()).map(|at| place(at - origin));
    let on_point = |p: &[Point], (mx, my): (f32, f32)| p.iter().position(|q| ((q.x - mx) * w).hypot((q.y - my) * h) < 9.0);

    // Clicks close to a point belong to the point.
    let mut gone = None;
    if look.pencil {
        if ground.is_pointer_button_down_on()
            && let Some((mx, my)) = mouse
        {
            let n = look.grid.max(1) as f32;
            let before = ((mx - ground.drag_delta().x / w).clamp(0.0, 1.0) * n).floor().min(n - 1.0) as usize;
            let now = (mx * n).floor().min(n - 1.0) as usize;
            let level = if my < 0.03 {
                0.0
            } else if my > 0.97 {
                1.0
            } else {
                my
            };
            for k in before.min(now)..=before.max(now) {
                p = paint(&p, k as f32 / n, (k + 1) as f32 / n, level);
            }
            changed = true;
        }
    } else if ground.clicked()
        && let Some(m) = mouse
        && on_point(&p, m).is_none()
        && p.len() < POINTS
    {
        let new = snap(m.0, free).clamp(0.0, 1.0);
        let i = p.iter().position(|q| q.x > new).unwrap_or(p.len() - 1).max(1);
        // The new point keeps the kind of way that it cuts in two.
        let (bend, kind) = (0.0, if p[i - 1].kind == 1.0 { 1.0 } else { 0.0 });
        p.insert(i, Point { x: new, y: m.1, bend, kind });
        changed = true;
    }

    // What the right button offers for the way under the mouse.
    let slot = ground.id.with("way");
    if ground.secondary_clicked()
        && let Some(m) = mouse
    {
        let i = p.iter().rposition(|q| q.x <= m.0).unwrap_or(0).min(p.len() - 2);
        pn.ui.data_mut(|d| d.insert_temp(slot, i));
    }
    let chosen: usize = pn.ui.data(|d| d.get_temp(slot)).unwrap_or(0);
    let mut kind = None;
    let mut all = None;
    ground.context_menu(|ui| {
        ui.set_min_width(130.0);
        for (k, name) in KINDS.iter().enumerate() {
            let on = p.get(chosen).is_some_and(|q| q.kind == k as f32);
            if ui.selectable_label(on, *name).clicked() {
                kind = Some(k);
                ui.close();
            }
        }
        ui.separator();
        for (k, name) in ["All ways like this", "Clear"].into_iter().enumerate() {
            if ui.button(name).clicked() {
                all = Some(k);
                ui.close();
            }
        }
    });
    if let (Some(k), Some(q)) = (kind, p.get_mut(chosen)) {
        q.kind = k as f32;
        q.bend = 0.0;
        changed = true;
    }
    match all {
        Some(0) => {
            if let Some(like) = p.get(chosen).copied() {
                p.iter_mut().for_each(|q| (q.bend, q.kind) = (like.bend, like.kind));
                changed = true;
            }
        }
        Some(_) => {
            p = vec![curve::at(0.0, 1.0), curve::at(1.0, 1.0)];
            changed = true;
        }
        None => {}
    }

    show(pn, &p, x, y, w, h, look.width, look.line, look.fill);

    if !look.pencil {
        // Rings that bend the way between two points.
        for i in 0..p.len() - 1 {
            let (a, b) = (p[i], p[i + 1]);
            if (b.x - a.x) * w < 16.0 || a.kind == 3.0 || (a.kind == 0.0 && (a.y - b.y).abs() < 0.004) {
                continue;
            }
            let t = 0.5;
            let (cx, cy) = (x + w * (a.x + (b.x - a.x) * t), y + h * (1.0 - a.between(&b, if a.kind == 2.0 { 0.499 } else { t })));
            let r = pn.touch(("bend", table, i), Rect::from_center_size(pn.at(cx, cy), Vec2::splat(15.0)), Sense::click_and_drag());
            if r.dragged() {
                let up = if b.y >= a.y || a.kind >= 2.0 { -1.0 } else { 1.0 };
                p[i].bend = (a.bend + up * r.drag_delta().y / 70.0).clamp(-1.0, 1.0);
                changed = true;
            }
            if r.double_clicked() {
                p[i].bend = 0.0;
                changed = true;
            }
            let near = r.hovered() || r.dragged();
            if look.square {
                let s = if near { 4.0 } else { 3.0 };
                pn.frame(cx - s, cy - s, 2.0 * s, 2.0 * s, 0.0, 1.0, clear(look.point, if near { 1.0 } else { 0.6 }));
            } else {
                pn.circle(cx, cy, if near { 5.0 } else { 3.6 }, clear(look.ink, 0.9));
                pn.circle(cx, cy, if near { 3.2 } else { 2.2 }, look.line);
            }
        }
        let last = p.len() - 1;
        for i in 0..=last {
            let q = p[i];
            let (cx, cy) = (x + w * q.x, y + h * (1.0 - q.y));
            let r = pn.touch(("point", table, i), Rect::from_center_size(pn.at(cx, cy), Vec2::splat(17.0)), Sense::click_and_drag());
            if r.dragged()
                && let Some(at) = r.interact_pointer_pos()
            {
                let (mx, my) = place(at - origin);
                let my = if my < 0.02 {
                    0.0
                } else if my > 0.98 {
                    1.0
                } else {
                    my
                };
                p[i].y = my;
                if i > 0 && i < last {
                    p[i].x = snap(mx, free).clamp(p[i - 1].x, p[i + 1].x);
                }
                changed = true;
            }
            if r.double_clicked() && i > 0 && i < last {
                gone = Some(i);
            }
            let near = r.hovered() || r.dragged();
            let s = if near { 6.5 } else { 4.8 };
            if look.square {
                pn.fill(cx - s, cy - s, 2.0 * s, 2.0 * s, 0.0, look.ink);
                pn.fill(cx - s + 1.5, cy - s + 1.5, 2.0 * s - 3.0, 2.0 * s - 3.0, 0.0, look.point);
            } else {
                pn.circle(cx, cy, s + 1.6, look.ink);
                pn.circle(cx, cy, s, look.point);
            }
        }
    }
    if let Some(i) = gone {
        p.remove(i);
        changed = true;
    }
    if changed {
        save(pn, table, &p);
    }
    mouse
}

/// Replaces what is between two places by a level.
fn paint(p: &[Point], from: f32, to: f32, level: f32) -> Vec<Point> {
    let mut c = curve::Curve::new(p);
    let e = 1e-4;
    let (before, after) = (c.at((from - e).max(0.0)), c.at((to + e).min(1.0)));
    let mut out: Vec<Point> = p.iter().filter(|q| q.x < from - e).copied().collect();
    if from > e {
        out.push(curve::at(from, before));
    }
    out.push(curve::at(from, level));
    out.push(curve::at(to, level));
    if to < 1.0 - e {
        // The way that goes on from here keeps its bend.
        let old = p.iter().rev().find(|q| q.x <= to + e).copied().unwrap_or_default();
        out.push(Point { x: to, y: after, ..old });
        out.extend(p.iter().filter(|q| q.x > to + e));
    }
    let mut clean: Vec<Point> = Vec::with_capacity(out.len());
    for q in out {
        if clean.last().is_some_and(|l| (l.x - q.x).abs() < e && (l.y - q.y).abs() < 1e-3) {
            clean.pop();
        }
        if let [.., a, b] = clean[..]
            && (a.y - b.y).abs() < 1e-3
            && (b.y - q.y).abs() < 1e-3
            && a.kind == 0.0
            && b.kind == 0.0
        {
            clean.pop();
        }
        clean.push(q);
    }
    if clean.len() > POINTS { p.to_vec() } else { clean }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::{Curve, at, bent};

    #[test]
    fn the_pencil_changes_only_its_step() {
        let p = vec![at(0.0, 0.0), bent(0.5, 1.0, 0.4), at(1.0, 0.0)];
        let q = paint(&p, 0.25, 0.375, 0.8);
        let (mut a, mut b) = (Curve::new(&p), Curve::new(&q));
        for k in 0..100 {
            let x = (k as f32 + 0.5) / 100.0;
            let y = if (0.25..0.375).contains(&x) { 0.8 } else { a.at(x) };
            // The first half of a straight way stays straight, the bent one is not touched.
            assert!((b.at(x) - y).abs() < 0.01, "{x}: {} instead of {y}", b.at(x));
        }
    }
}

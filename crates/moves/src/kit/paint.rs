//! Drawing that more than one face of this crate needs.

use egui::{Mesh, Shape};
use wright_core::face::*;

pub const TAU: f32 = std::f32::consts::TAU;

/// A line along points with a width that may change, as one shape: no gaps at the corners.
pub fn ribbon(pn: &Panel, points: &[(f32, f32)], width: impl Fn(f32) -> f32, color: impl Fn(f32) -> Color32) {
    if points.len() < 2 {
        return;
    }
    let mut m = Mesh::default();
    let last = points.len() - 1;
    for (k, p) in points.iter().enumerate() {
        let (a, b) = (points[k.saturating_sub(1)], points[(k + 1).min(last)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(1e-3);
        let t = k as f32 / last as f32;
        let w = width(t) * 0.5;
        let (nx, ny) = (-dy / long * w, dx / long * w);
        let c = color(t);
        m.colored_vertex(pn.at(p.0 + nx, p.1 + ny), c);
        m.colored_vertex(pn.at(p.0 - nx, p.1 - ny), c);
        if k > 0 {
            let i = 2 * k as u32;
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i, i - 1, i + 1);
        }
    }
    pn.p.add(Shape::mesh(m));
}

/// Fills between a line and a height below it, with a colour above and one below.
pub fn hill(pn: &Panel, points: &[(f32, f32)], ground: f32, top: Color32, bottom: Color32) {
    let on: Vec<Pos2> = points.iter().map(|q| pn.at(q.0, q.1)).collect();
    draw::under(&pn.p, &on, pn.at(0.0, ground).y, top, bottom);
}

/// Light that leaves a point in a cone.
pub fn beam(pn: &Panel, x: f32, y: f32, turn: f32, wide: f32, far: f32, color: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(pn.at(x, y), color);
    let steps = 6;
    for k in 0..=steps {
        let a = (turn + wide * (k as f32 / steps as f32 - 0.5)) * TAU;
        let edge = 1.0 - (2.0 * k as f32 / steps as f32 - 1.0).abs();
        m.colored_vertex(pn.at(x + 0.45 * far * a.cos(), y + 0.45 * far * a.sin()), clear(color, 0.45 * edge));
        m.colored_vertex(pn.at(x + far * a.cos(), y + far * a.sin()), Color32::TRANSPARENT);
    }
    for k in 0..steps as u32 {
        let i = 1 + 2 * k;
        m.add_triangle(0, i, i + 2);
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i + 2, i + 1, i + 3);
    }
    pn.p.add(Shape::mesh(m));
}

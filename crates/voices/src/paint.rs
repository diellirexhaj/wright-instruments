//! Areas between two curves with a colour at every point, for things that are round.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use wright_core::face::*;

/// One corner after the other: place and colour.
pub type Dot = ((f32, f32), Color32);

/// Fills between `top` and `bottom`, which have the same number of points.
pub fn strip(pn: &Panel, top: &[Dot], bottom: &[Dot]) {
    let mut m = Mesh::default();
    for (a, b) in top.iter().zip(bottom) {
        for (at, color) in [a, b] {
            m.vertices.push(Vertex { pos: pn.at(at.0, at.1), uv: WHITE_UV, color: *color });
        }
    }
    for k in 0..(m.vertices.len() / 2).saturating_sub(1) as u32 {
        let a = 2 * k;
        m.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
    }
    pn.p.add(egui::Shape::mesh(m));
}

/// Many rectangles with a colour above and one below, in one piece.
pub fn tiles(pn: &Panel, all: impl Iterator<Item = ([f32; 4], [Color32; 2])>) {
    let mut m = Mesh::default();
    for ([x, y, w, h], [a, b]) in all {
        let i = m.vertices.len() as u32;
        for (at, color) in [((x, y), a), ((x + w, y), a), ((x, y + h), b), ((x + w, y + h), b)] {
            m.vertices.push(Vertex { pos: pn.at(at.0, at.1), uv: WHITE_UV, color });
        }
        m.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
    }
    pn.p.add(egui::Shape::mesh(m));
}

/// Grain of a material over what is already painted.
pub fn grain(pn: &Panel, x: f32, y: f32, w: f32, h: f32, kind: Surface, scale: f32) {
    draw::surface(&pn.p, pn.rect(x, y, w, h), kind, Color32::TRANSPARENT, scale);
}

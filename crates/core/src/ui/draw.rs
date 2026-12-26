//! Painting: gradients, materials that are calculated, and a small dot font.

use super::theme::{Surface, between, clear, shade};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, TextureId, TextureOptions, TextureWrapMode, Vec2,
    pos2, vec2,
};
use std::f32::consts::TAU;
use wright_dsp::Rng;

fn put(mesh: &mut Mesh, pos: Pos2, color: Color32) -> u32 {
    mesh.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    mesh.vertices.len() as u32 - 1
}

pub fn around(c: Pos2, r: f32, angle: f32) -> Pos2 {
    pos2(c.x + r * angle.cos(), c.y + r * angle.sin())
}

/// A rectangle with a colour in every corner: left top, right top, left bottom, right bottom.
pub fn corners(p: &Painter, r: Rect, c: [Color32; 4]) {
    let mut m = Mesh::default();
    for (at, color) in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].into_iter().zip(c) {
        put(&mut m, at, color);
    }
    m.indices = vec![0, 1, 2, 2, 1, 3];
    p.add(Shape::mesh(m));
}

pub fn down(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    corners(p, r, [top, top, bottom, bottom]);
}

pub fn across(p: &Painter, r: Rect, left: Color32, right: Color32) {
    corners(p, r, [left, right, left, right]);
}

/// A filled shape with round corners and a gradient from top to bottom.
pub fn soft_box(p: &Painter, r: Rect, round: f32, top: Color32, bottom: Color32) {
    let round = round.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut m = Mesh::default();
    let color = |y: f32| between(top, bottom, (y - r.top()) / r.height().max(1.0));
    let mid = put(&mut m, r.center(), color(r.center().y));
    let mut outline = Vec::new();
    for (c, start) in [
        (pos2(r.right() - round, r.top() + round), 0.75),
        (pos2(r.right() - round, r.bottom() - round), 0.0),
        (pos2(r.left() + round, r.bottom() - round), 0.25),
        (pos2(r.left() + round, r.top() + round), 0.5),
    ] {
        for k in 0..=6 {
            outline.push(around(c, round, (start + k as f32 / 24.0) * TAU));
        }
    }
    // The thin outer band fades out, which keeps the edge smooth.
    let first = m.vertices.len() as u32;
    let count = outline.len() as u32;
    for at in &outline {
        let inside = *at + (r.center() - *at).normalized() * 0.5;
        put(&mut m, inside, color(at.y));
        let outside = *at + (*at - r.center()).normalized() * 0.5;
        put(&mut m, outside, clear(color(at.y), 0.0));
    }
    for k in 0..count {
        let (a, b) = (first + 2 * k, first + 2 * ((k + 1) % count));
        m.indices.extend([mid, a, b, a, a + 1, b, b, a + 1, b + 1]);
    }
    p.add(Shape::mesh(m));
}

/// A disc whose colour depends on the angle (0 to 1, clockwise from the right) and on the way
/// from the centre (0) to the edge (1).
pub fn disc(p: &Painter, c: Pos2, r: f32, color: impl Fn(f32, f32) -> Color32) {
    // Enough that nobody sees the corners.
    let n: u32 = if r <= 22.0 { 32 } else { 48 };
    let rings = [0.35, 0.7, 1.0];
    let mut m = Mesh::default();
    m.vertices.reserve(1 + 4 * n as usize);
    m.indices.reserve(21 * n as usize);
    put(&mut m, c, color(0.0, 0.0));
    for (k, t) in rings.into_iter().enumerate() {
        for i in 0..n {
            let a = i as f32 / n as f32;
            let edge = if k == 2 { r - 0.5 } else { r * t };
            put(&mut m, around(c, edge, a * TAU), color(a, t));
        }
    }
    for i in 0..n {
        put(&mut m, around(c, r + 0.5, i as f32 / n as f32 * TAU), Color32::TRANSPARENT);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.indices.extend([0, 1 + i, 1 + j]);
        for k in 0..3 {
            let (a, b) = (1 + k * n + i, 1 + k * n + j);
            m.indices.extend([a, a + n, b, b, a + n, b + n]);
        }
    }
    p.add(Shape::mesh(m));
}

/// Light or shadow that fades out towards the edge.
pub fn glow(p: &Painter, c: Pos2, r: f32, color: Color32) {
    const N: u32 = 32;
    let mut m = Mesh::default();
    put(&mut m, c, color);
    for (t, a) in [(0.35, 0.62), (0.65, 0.22), (1.0, 0.0)] {
        for i in 0..N {
            put(&mut m, around(c, r * t, i as f32 / N as f32 * TAU), clear(color, a));
        }
    }
    for i in 0..N {
        let j = (i + 1) % N;
        m.indices.extend([0, 1 + i, 1 + j]);
        for k in 0..2 {
            let (a, b) = (1 + k * N + i, 1 + k * N + j);
            m.indices.extend([a, a + N, b, b, a + N, b + N]);
        }
    }
    p.add(Shape::mesh(m));
}

/// Shadow around a rectangle.
pub fn shadow(p: &Painter, r: Rect, round: f32, spread: f32, color: Color32) {
    super::light::haze(p, r, round, spread, clear(color, 0.65));
}

/// Part of a circle; angles in turns, 0 is right, clockwise.
pub fn arc(p: &Painter, c: Pos2, r: f32, from: f32, to: f32, width: f32, color: Color32) {
    let n = ((to - from).abs() * 72.0).ceil().max(2.0) as usize;
    let points = (0..=n).map(|k| around(c, r, (from + (to - from) * k as f32 / n as f32) * TAU)).collect();
    p.add(Shape::line(points, Stroke::new(width, color)));
}

pub fn polygon(p: &Painter, points: Vec<Pos2>, color: Color32) {
    p.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Fills between a curve and a base line.
pub fn under(p: &Painter, points: &[Pos2], base: f32, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    for at in points {
        put(&mut m, *at, top);
        put(&mut m, pos2(at.x, base), bottom);
    }
    for k in 0..points.len().saturating_sub(1) as u32 {
        let a = 2 * k;
        m.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
    }
    p.add(Shape::mesh(m));
}

pub(super) const TILE: usize = 256;

/// Smooth noise that repeats after `cells`.
struct Noise {
    grid: Vec<f32>,
    w: usize,
    h: usize,
}

impl Noise {
    fn new(rng: &mut Rng, w: usize, h: usize) -> Self {
        Self { grid: (0..w * h).map(|_| rng.unit()).collect(), w, h }
    }
    /// Position from 0 to 1.
    fn at(&self, u: f32, v: f32) -> f32 {
        let (x, y) = (u * self.w as f32, v * self.h as f32);
        let (i, j) = (x.floor(), y.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (fx, fy) = (s(x - i), s(y - j));
        let g = |a: f32, b: f32| {
            self.grid[(b as i64).rem_euclid(self.h as i64) as usize * self.w + (a as i64).rem_euclid(self.w as i64) as usize]
        };
        let top = g(i, j) * (1.0 - fx) + g(i + 1.0, j) * fx;
        let bottom = g(i, j + 1.0) * (1.0 - fx) + g(i + 1.0, j + 1.0) * fx;
        top * (1.0 - fy) + bottom * fy
    }
}

/// Brightness of a material, -1 to 1 around the colour it is given.
fn material(kind: Surface) -> Vec<f32> {
    let mut rng = Rng::new(kind as u32 * 97 + 3);
    let n = [
        Noise::new(&mut rng, 3, 24),
        Noise::new(&mut rng, 4, 96),
        Noise::new(&mut rng, 8, 8),
        Noise::new(&mut rng, 64, 64),
        Noise::new(&mut rng, 6, 256),
        Noise::new(&mut rng, 16, 16),
    ];
    let mut out = Vec::with_capacity(TILE * TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let (u, v) = (x as f32 / TILE as f32, y as f32 / TILE as f32);
            let grain = rng.both();
            out.push(match kind {
                Surface::Wood => {
                    let bend = n[0].at(u, v * 0.125) * 0.035;
                    let broad = n[0].at(u, v + bend);
                    let fine = n[1].at(u, v + bend);
                    let pores = n[4].at(u * 2.0, v + bend);
                    0.24 * (broad - 0.5) + 0.20 * (fine - 0.5) + 0.03 * grain - if pores < 0.2 { 0.10 } else { 0.0 }
                }
                Surface::Brushed => 0.30 * (n[4].at(u, v) - 0.5) + 0.07 * grain,
                Surface::Tolex => {
                    let (a, b) = (n[3].at(u, v), n[3].at(u + 0.012, v + 0.012));
                    1.1 * (b - a) + 0.12 * (n[5].at(u, v) - 0.5) + 0.06 * grain
                }
                Surface::Paper => 0.07 * grain + 0.07 * (n[5].at(u, v) - 0.5) + 0.05 * (n[3].at(u, v) - 0.5),
                Surface::Hammered => {
                    let (a, b) = (n[5].at(u, v), n[5].at(u + 0.02, v + 0.02));
                    0.3 * (b - a) + 0.1 * (n[3].at(u + 0.008, v + 0.008) - n[3].at(u, v))
                }
                Surface::Felt => 0.13 * grain + 0.18 * (n[3].at(u, v) - 0.5) + 0.08 * (n[2].at(u, v) - 0.5),
                Surface::Carbon => {
                    let (i, j) = (x / 8 % 2, y / 8 % 2);
                    let t = if i == j { (x % 8) as f32 / 8.0 } else { (y % 8) as f32 / 8.0 };
                    0.22 * (t - 0.5) + if i == j { 0.05 } else { -0.05 }
                }
                Surface::Grid => {
                    let line = |k: usize| {
                        if k.is_multiple_of(64) {
                            0.10
                        } else if k.is_multiple_of(16) {
                            0.05
                        } else {
                            0.0
                        }
                    };
                    f32::max(line(x), line(y))
                }
                Surface::Checker => {
                    if (x / 8 + y / 8) % 2 == 0 {
                        0.02
                    } else {
                        -0.02
                    }
                }
                Surface::Stars => {
                    let cloud = 0.16 * (n[2].at(u, v) - 0.6).max(0.0);
                    if grain > 0.9986 {
                        0.75
                    } else if grain > 0.9955 {
                        0.28
                    } else {
                        cloud
                    }
                }
                Surface::Marble => {
                    let t = (u + 1.3 * n[2].at(u, v) + 0.5 * n[5].at(u, v)) * TAU * 2.0;
                    -0.28 * (1.0 - t.sin().abs()).powi(5) + 0.10 * (n[2].at(u, v) - 0.5)
                }
                Surface::Tweed => {
                    let t = (x + y) % 8;
                    let s = (x + TILE - y) % 8;
                    (if t < 3 { 0.16 } else { -0.05 }) + (if s < 2 { -0.16 } else { 0.0 }) + 0.12 * grain
                }
                Surface::Flat | Surface::Sheen => 0.0,
            });
        }
    }
    out
}

/// The picture of a material, if it has one.
pub(super) fn material_texture(ctx: &Context, kind: Surface) -> Option<TextureId> {
    (!matches!(kind, Surface::Flat | Surface::Sheen)).then(|| texture(ctx, kind).id())
}

fn texture(ctx: &Context, kind: Surface) -> TextureHandle {
    let id = Id::unique(("surface", kind as u32));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    // White or black with an opacity, so that it works on every colour.
    let pixels = material(kind)
        .into_iter()
        .map(|x| {
            let a = (x.abs().min(1.0) * 255.0) as u8;
            if x > 0.0 { Color32::from_rgba_premultiplied(a, a, a, a) } else { Color32::from_black_alpha(a) }
        })
        .collect();
    let image = ColorImage::new([TILE, TILE], pixels);
    let options = TextureOptions { wrap_mode: TextureWrapMode::Repeat, ..TextureOptions::LINEAR };
    let t = ctx.load_texture(format!("surface {}", kind as u32), image, options);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// Covers an area with a material. `scale` 1 shows it in its natural size.
pub fn surface(p: &Painter, r: Rect, kind: Surface, color: Color32, scale: f32) {
    if kind == Surface::Sheen {
        down(p, r, shade(color, 0.09), shade(color, -0.16));
        return;
    }
    p.rect_filled(r, 0.0, color);
    if kind == Surface::Flat {
        return;
    }
    let t = texture(p.ctx(), kind);
    let size = TILE as f32 * scale;
    let mut m = Mesh::with_texture(t.id());
    let uv = Rect::from_min_size(pos2(r.left() / size, r.top() / size), vec2(r.width() / size, r.height() / size));
    m.add_rect_with_uv(r, uv, Color32::WHITE);
    p.add(Shape::mesh(m));
}

/// Rows of five dots for each letter, the top row first.
#[rustfmt::skip]
const DOTS: &[(char, [u8; 7])] = &[
    ('A', [14, 17, 17, 31, 17, 17, 17]), ('B', [30, 17, 17, 30, 17, 17, 30]), ('C', [14, 17, 16, 16, 16, 17, 14]), ('D', [30, 17, 17, 17, 17, 17, 30]),
    ('E', [31, 16, 16, 30, 16, 16, 31]), ('F', [31, 16, 16, 30, 16, 16, 16]), ('G', [14, 17, 16, 23, 17, 17, 14]), ('H', [17, 17, 17, 31, 17, 17, 17]),
    ('I', [14, 4, 4, 4, 4, 4, 14]), ('J', [7, 2, 2, 2, 2, 18, 12]), ('K', [17, 18, 20, 24, 20, 18, 17]), ('L', [16, 16, 16, 16, 16, 16, 31]),
    ('M', [17, 27, 21, 21, 17, 17, 17]), ('N', [17, 25, 25, 21, 19, 19, 17]), ('O', [14, 17, 17, 17, 17, 17, 14]), ('P', [30, 17, 17, 30, 16, 16, 16]),
    ('Q', [14, 17, 17, 17, 21, 18, 13]), ('R', [30, 17, 17, 30, 20, 18, 17]), ('S', [15, 16, 16, 14, 1, 1, 30]), ('T', [31, 4, 4, 4, 4, 4, 4]),
    ('U', [17, 17, 17, 17, 17, 17, 14]), ('V', [17, 17, 17, 17, 10, 10, 4]), ('W', [17, 17, 17, 21, 21, 27, 17]), ('X', [17, 10, 4, 4, 4, 10, 17]),
    ('Y', [17, 17, 10, 4, 4, 4, 4]), ('Z', [31, 1, 2, 4, 8, 16, 31]),
    ('0', [14, 19, 21, 21, 21, 25, 14]), ('1', [4, 12, 4, 4, 4, 4, 14]), ('2', [14, 17, 1, 6, 8, 16, 31]), ('3', [30, 1, 1, 14, 1, 1, 30]),
    ('4', [2, 6, 10, 18, 31, 2, 2]), ('5', [31, 16, 30, 1, 1, 17, 14]), ('6', [6, 8, 16, 30, 17, 17, 14]), ('7', [31, 1, 2, 4, 8, 8, 8]),
    ('8', [14, 17, 17, 14, 17, 17, 14]), ('9', [14, 17, 17, 15, 1, 2, 12]),
    ('.', [0, 0, 0, 0, 0, 12, 12]), (',', [0, 0, 0, 0, 12, 4, 8]), (':', [0, 12, 12, 0, 12, 12, 0]), ('-', [0, 0, 0, 14, 0, 0, 0]), ('+', [0, 4, 4, 31, 4, 4, 0]),
    ('/', [1, 1, 2, 4, 8, 16, 16]), ('%', [24, 25, 2, 4, 8, 19, 3]), ('#', [10, 10, 31, 10, 31, 10, 10]), ('!', [4, 4, 4, 4, 4, 0, 4]), ('?', [14, 17, 1, 6, 4, 0, 4]),
    ('(', [2, 4, 8, 8, 8, 4, 2]), (')', [8, 4, 2, 2, 2, 4, 8]), ('<', [2, 4, 8, 16, 8, 4, 2]), ('>', [8, 4, 2, 1, 2, 4, 8]), ('=', [0, 0, 31, 0, 31, 0, 0]),
    ('\'', [4, 4, 8, 0, 0, 0, 0]), ('&', [12, 18, 20, 8, 21, 18, 13]), ('*', [0, 21, 14, 31, 14, 21, 0]), ('°', [6, 9, 9, 6, 0, 0, 0]), ('_', [0, 0, 0, 0, 0, 0, 31]),
    ('♥', [0, 10, 31, 31, 14, 4, 0]), ('►', [8, 12, 14, 15, 14, 12, 8]), ('■', [0, 31, 31, 31, 31, 31, 0]), ('♪', [4, 6, 5, 5, 12, 28, 24]), ('∞', [0, 0, 27, 21, 27, 0, 0]),
];

/// Width of a text in the dot font of this height.
pub fn dots_width(text: &str, size: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 - 1.0).max(0.0) * size / 7.0
}

pub fn dots(p: &Painter, at: Pos2, size: f32, color: Color32, text: &str) {
    let d = size / 7.0;
    let mut m = Mesh::default();
    for (i, ch) in text.chars().enumerate() {
        let ch = ch.to_ascii_uppercase();
        let Some((_, rows)) = DOTS.iter().find(|g| g.0 == ch) else {
            continue;
        };
        for (y, row) in rows.iter().enumerate() {
            // Neighbouring dots become one bar.
            let mut x = 0;
            while x < 5 {
                let on = |x: usize| row & (16 >> x) != 0;
                if !on(x) {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 5 && on(x) {
                    x += 1;
                }
                let min = at + vec2((i * 6 + start) as f32 * d, y as f32 * d);
                m.add_colored_rect(Rect::from_min_size(min, vec2((x - start) as f32 * d, d)), color);
            }
        }
    }
    p.add(Shape::mesh(m));
}

/// Numbers and a few letters as on old displays. The unlit segments stay visible.
pub fn segments(p: &Painter, at: Pos2, height: f32, color: Color32, text: &str) {
    let (w, h, t) = (height * 0.52, height, height * 0.11);
    let mut x = at.x;
    for ch in text.chars() {
        let bits: u8 = match ch.to_ascii_uppercase() {
            '0' | 'O' => 0b0111111,
            '1' | 'I' => 0b0000110,
            '2' => 0b1011011,
            '3' => 0b1001111,
            '4' => 0b1100110,
            '5' | 'S' => 0b1101101,
            '6' => 0b1111101,
            '7' => 0b0000111,
            '8' => 0b1111111,
            '9' => 0b1101111,
            '-' => 0b1000000,
            'A' => 0b1110111,
            'B' => 0b1111100,
            'C' => 0b0111001,
            'D' => 0b1011110,
            'E' => 0b1111001,
            'F' => 0b1110001,
            'H' => 0b1110110,
            'L' => 0b0111000,
            'P' => 0b1110011,
            'R' => 0b1010000,
            'N' => 0b1010100,
            'T' => 0b1111000,
            'U' => 0b0111110,
            'Y' => 0b1101110,
            '_' => 0b0001000,
            '.' => {
                p.circle_filled(pos2(x - w * 0.12, at.y + h), t * 0.7, color);
                continue;
            }
            _ => 0,
        };
        let q = |a: f32, b: f32| pos2(x + a * w, at.y + b * h);
        for (k, (a, b)) in [
            (q(0.0, 0.0), q(1.0, 0.0)),
            (q(1.0, 0.0), q(1.0, 0.5)),
            (q(1.0, 0.5), q(1.0, 1.0)),
            (q(0.0, 1.0), q(1.0, 1.0)),
            (q(0.0, 0.5), q(0.0, 1.0)),
            (q(0.0, 0.0), q(0.0, 0.5)),
            (q(0.0, 0.5), q(1.0, 0.5)),
        ]
        .into_iter()
        .enumerate()
        {
            let along: Vec2 = (b - a).normalized();
            let side = along.rot90() * t * 0.5;
            let (s, e) = (a + along * t * 0.62, b - along * t * 0.62);
            let lit = bits >> k & 1 == 1;
            let c = if lit { color } else { clear(color, 0.07) };
            polygon(p, vec![s - along * t * 0.45, s + side, e + side, e + along * t * 0.45, e - side, s - side], c);
        }
        x += w * 1.42;
    }
}

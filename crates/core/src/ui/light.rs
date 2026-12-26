//! Light and depth, all of it with coloured triangles: shadows, edges that catch the light, glass,
//! glow, and small scenes in space. The light always comes from the upper left.
//!
//! Places are window places: `pn.at(x, y)` and `pn.rect(x, y, w, h)` make them. Everything is one
//! mesh and keeps nothing between two frames. What moves smoothly is in [`super::Panel`]: `smooth`,
//! `spring` and `sway`.
//!
//! ```ignore
//! let field = pn.rect(20.0, 40.0, 400.0, 220.0);
//! light::shadow(&pn.p, field, 10.0, 8.0, 0.5);                  // it floats 8 points high
//! light::lit_box(&pn.p, field, 10.0, pn.th.panel, 0.10);        // and is lit from the upper left
//! let sway = pn.sway(field);                                    // follows the mouse, -1 to 1
//! let cam = Camera::new(field.center(), 70.0).turn(0.5 + 0.06 * sway.x, 0.42 + 0.04 * sway.y);
//! let mut s = Scene::new(cam);
//! s.shadow(p3(0.0, 0.0, 0.0), 1.4, 1.4, 0.5);
//! s.block(p3(-0.5, 0.0, -0.5), p3(0.5, level, 0.5), pn.th.accent);
//! s.mirror(0.0, 1.2, 0.35);                                     // the floor reflects it
//! s.show(&pn.p.with_clip_rect(field));
//! ```

use super::draw::around;
use super::theme::{Surface, between, clear, shade};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Pos2, Rect, Vec2, pos2, vec2};
pub use egui::{Shape, Stroke};
use std::f32::consts::TAU;
use std::ops::{Add, Mul, Neg, Sub};
use std::sync::OnceLock;

/// Direction to the light in the plane of the window.
pub const FROM: Vec2 = vec2(-0.5, -0.866);

fn put(m: &mut Mesh, pos: Pos2, color: Color32) -> u32 {
    m.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    m.vertices.len() as u32 - 1
}

/// Joins rings of `n` points each that were put one after the other from `first` on.
fn weave(m: &mut Mesh, first: u32, n: u32, rings: u32) {
    m.indices.reserve((n * rings.saturating_sub(1) * 6) as usize);
    for k in 0..rings.saturating_sub(1) {
        let start = first + k * n;
        m.indices.extend((0..n).flat_map(|i| {
            let (a, b) = (start + i, start + if i + 1 == n { 0 } else { i + 1 });
            [a, a + n, b, b, a + n, b + n]
        }));
    }
}

/// White or black over what is there: `x` from -1 (black) to 1 (white).
pub fn tone(x: f32) -> Color32 {
    let a = (x.abs().min(1.0) * 255.0).round() as u8;
    if x > 0.0 { Color32::from_white_alpha(a) } else { Color32::from_black_alpha(a) }
}

/// A colour under light of this strength: 0 is night, 1 leaves it as it is, more goes to white.
pub fn lit(c: Color32, strength: f32) -> Color32 {
    let a = c.a();
    if strength <= 1.0 {
        between(Color32::from_black_alpha(a), c, strength)
    } else {
        between(c, Color32::from_rgba_premultiplied(a, a, a, a), (strength - 1.0) * 0.6)
    }
}

/// Some light from a lamp on top of [`lit`].
fn shining(c: Color32, x: f32) -> Color32 {
    let a = c.a();
    between(c, Color32::from_rgba_premultiplied(a, a, a, a), x)
}

const CORNER: usize = 6;
const EDGE: usize = 4 * CORNER;

/// Directions around a round corner, for all four one after the other, clockwise from the top.
fn directions() -> &'static [Vec2; EDGE] {
    static ALL: OnceLock<[Vec2; EDGE]> = OnceLock::new();
    ALL.get_or_init(|| {
        std::array::from_fn(|k| {
            let quarter = (k / CORNER) as f32 - 1.0 + (k % CORNER) as f32 / (CORNER - 1) as f32;
            Vec2::angled(quarter * TAU / 4.0)
        })
    })
}

/// Directions all around, from the right on clockwise.
fn circle<const N: usize>() -> [Vec2; N] {
    static ALL: OnceLock<[Vec2; 96]> = OnceLock::new();
    let all = ALL.get_or_init(|| std::array::from_fn(|k| Vec2::angled(k as f32 / 96.0 * TAU)));
    std::array::from_fn(|k| all[k * (96 / N)])
}

/// The outline of a box with round corners, clockwise from the upper right corner, with the
/// direction to the outside at each point. Grown by `more` on all sides.
fn outline(r: Rect, round: f32, more: f32) -> impl Iterator<Item = (Pos2, Vec2)> {
    let half = r.size() * 0.5 + Vec2::splat(more);
    let (w, h) = (half.x.max(0.0), half.y.max(0.0));
    let round = (round + more).clamp(0.0, w.min(h));
    let (c, x, y) = (r.center(), w - round, h - round);
    // Right top, right bottom, left bottom, left top.
    let middle = [vec2(x, -y), vec2(x, y), vec2(-x, y), vec2(-x, -y)];
    directions().iter().enumerate().map(move |(k, n)| (c + middle[k / CORNER] + *n * round, *n))
}

/// How a soft edge fades: how far outside, how much is left.
const SOFT: [(f32, f32); 5] = [(-0.6, 1.0), (-0.1, 0.70), (0.25, 0.37), (0.6, 0.12), (1.0, 0.0)];

fn mesh(points: usize) -> Mesh {
    let mut m = Mesh::default();
    m.vertices.reserve(points);
    m
}

/// A box without a sharp edge: full colour inside, gone `spread` points outside. For shadows of
/// one's own colour and for light behind something.
pub fn haze(p: &Painter, r: Rect, round: f32, spread: f32, color: Color32) {
    let mut m = mesh(1 + EDGE * SOFT.len());
    let inside = (r.width().min(r.height()) * 0.5).min(spread);
    put(&mut m, r.center(), color);
    for (out, left) in SOFT {
        let c = clear(color, left);
        for (at, _) in outline(r, round, if out < 0.0 { out * inside } else { out * spread }) {
            put(&mut m, at, c);
        }
    }
    fan(&mut m, 0, EDGE as u32);
    weave(&mut m, 1, EDGE as u32, SOFT.len() as u32);
    p.add(Shape::mesh(m));
}

/// Fills a ring of `n` points from the one in the middle, which comes right before them.
fn fan(m: &mut Mesh, mid: u32, n: u32) {
    m.indices.extend((0..n).flat_map(|i| [mid, mid + 1 + i, mid + 1 + (i + 1) % n]));
}

/// The soft shadow under a box that floats `height` points above the ground. `strength` 0.3 is
/// fine, 0.6 is heavy. Draw it first, then the box.
pub fn shadow(p: &Painter, r: Rect, round: f32, height: f32, strength: f32) {
    haze(p, r.translate(-FROM * height * 0.5), round, height * 1.4 + 1.0, tone(-strength));
    if height > 6.0 {
        // Where it nearly touches the ground it is darker.
        haze(p, r.translate(-FROM * height * 0.15), round, height * 0.35 + 1.0, tone(-strength * 0.45));
    }
}

/// The same under something round.
pub fn shadow_round(p: &Painter, c: Pos2, r: f32, height: f32, strength: f32) {
    halo(p, c - FROM * height * 0.5, r, height * 1.3 + 1.0, tone(-strength * 1.1));
}

/// A ring of light right around something round, with nothing inside. It lies on top.
pub fn corona(p: &Painter, c: Pos2, r: f32, spread: f32, color: Color32) {
    const N: usize = 32;
    let mut m = mesh(4 * N);
    let turns = circle::<N>();
    for (out, left) in [(-0.12, 0.0), (0.0, 1.0), (0.35, 0.34), (1.0, 0.0)] {
        let c2 = clear(color, left);
        turns.iter().for_each(|t| _ = put(&mut m, c + *t * (r + out * spread).max(0.0), c2));
    }
    weave(&mut m, 0, N as u32, 4);
    p.add(Shape::mesh(m));
}

/// Light or shade around something round that fades out `spread` points outside of `r`.
pub fn halo(p: &Painter, c: Pos2, r: f32, spread: f32, color: Color32) {
    const N: usize = 24;
    let mut m = mesh(1 + N * SOFT.len());
    put(&mut m, c, color);
    let turns = circle::<N>();
    for (out, left) in SOFT {
        let ring = (r + out * if out < 0.0 { r.min(spread) } else { spread }).max(0.0);
        let color = clear(color, left);
        turns.iter().for_each(|t| _ = put(&mut m, c + *t * ring, color));
    }
    fan(&mut m, 0, N as u32);
    weave(&mut m, 1, N as u32, SOFT.len() as u32);
    p.add(Shape::mesh(m));
}

/// The edge of a box that sticks out: light on the side of the light, dark on the other. With a
/// negative strength it is pressed in. `width` in points, 1 looks like a cut edge.
pub fn rim(p: &Painter, r: Rect, round: f32, width: f32, strength: f32) {
    let mut m = Mesh::default();
    for more in [0.0, -width] {
        for (at, n) in outline(r, round, more) {
            let x = n.dot(FROM);
            put(&mut m, at, tone(strength * if x > 0.0 { x } else { 0.8 * x }));
        }
    }
    weave(&mut m, 0, EDGE as u32, 2);
    p.add(Shape::mesh(m));
}

/// The same around something round.
pub fn rim_round(p: &Painter, c: Pos2, r: f32, width: f32, strength: f32) {
    const N: usize = 24;
    let mut m = mesh(3 * N);
    let turns = circle::<N>();
    let edge = turns.map(|n| {
        let x = n.dot(FROM);
        tone(strength * if x > 0.0 { x * x } else { 0.8 * x })
    });
    turns.iter().for_each(|n| _ = put(&mut m, c + *n * r, Color32::TRANSPARENT));
    turns.iter().zip(edge).for_each(|(n, x)| _ = put(&mut m, c + *n * (r - width * 0.4), x));
    turns.iter().for_each(|n| _ = put(&mut m, c + *n * (r - width), Color32::TRANSPARENT));
    weave(&mut m, 0, N as u32, 3);
    p.add(Shape::mesh(m));
}

/// A box in this colour, lighter at the upper left and darker at the lower right by `depth` (0.05
/// is fine, 0.2 is strong), with an edge that catches the light. No shadow: see [`shadow`].
pub fn lit_box(p: &Painter, r: Rect, round: f32, color: Color32, depth: f32) {
    let mut m = Mesh::default();
    let (w, h) = (r.width().max(1.0), r.height().max(1.0));
    let tint = |at: Pos2, a: f32| {
        let t = 0.3 * (at.x - r.left()) / w + 0.7 * (at.y - r.top()) / h;
        clear(shade(color, depth * (1.0 - 2.0 * t)), a)
    };
    let mid = put(&mut m, r.center(), tint(r.center(), 1.0));
    for (more, a) in [(-0.5, 1.0), (0.5, 0.0)] {
        for (at, _) in outline(r, round, more) {
            put(&mut m, at, tint(at, a));
        }
    }
    fan(&mut m, mid, EDGE as u32);
    weave(&mut m, 1, EDGE as u32, 2);
    p.add(Shape::mesh(m));
    rim(p, r.shrink(0.4), round, 1.1, (depth * 2.6).clamp(0.05, 0.5));
}

/// A hollow in the ground: the colour, a shadow along the side of the light that is `deep` points
/// wide, and a thin light line at the lower edge.
pub fn hollow(p: &Painter, r: Rect, round: f32, color: Color32, deep: f32) {
    p.rect_filled(r, round, color);
    inner_shadow(p, r, round, deep, 0.45);
    rim(p, r.expand(1.0), round + 1.0, 1.0, -0.16);
}

/// The shadow that an edge throws into a hollow. Draw it over what lies in there.
pub fn inner_shadow(p: &Painter, r: Rect, round: f32, deep: f32, strength: f32) {
    let mut m = Mesh::default();
    let deep = deep.min(r.width().min(r.height()) * 0.5);
    for (t, a) in [(0.0, 1.0), (0.18, 0.62), (0.45, 0.25), (1.0, 0.0)] {
        for (at, n) in outline(r, round, -deep * t) {
            let x = 0.25 + 0.75 * n.dot(FROM).max(0.0);
            put(&mut m, at, tone(-strength * a * x));
        }
    }
    weave(&mut m, 0, EDGE as u32, 4);
    p.add(Shape::mesh(m));
}

/// Any colours over a box with round corners: `color` gets the place from 0 to 1 from the upper
/// left corner, and is asked at `nx` by `ny` places.
pub fn field(p: &Painter, r: Rect, round: f32, nx: usize, ny: usize, color: impl Fn(f32, f32) -> Color32) {
    let mut m = Mesh::default();
    let (nx, ny) = (nx.max(2), ny.max(2));
    let round = round.clamp(0.0, r.width().min(r.height()) * 0.5);
    // More rows where the corners are.
    let mut rows: Vec<f32> = (0..ny).map(|k| k as f32 / (ny - 1) as f32).collect();
    if round > 0.5 {
        let part = round / r.height();
        rows.extend([0.05, 0.2, 0.5, 1.0].into_iter().flat_map(|t| [t * part, 1.0 - t * part]));
        rows.sort_by(f32::total_cmp);
    }
    for v in &rows {
        let y = r.top() + v * r.height();
        let d = (round - (y - r.top()).min(r.bottom() - y)).max(0.0);
        let cut = round - (round * round - d * d).max(0.0).sqrt();
        for i in 0..nx {
            let x = r.left() + cut + (r.width() - 2.0 * cut) * i as f32 / (nx - 1) as f32;
            put(&mut m, pos2(x, y), color((x - r.left()) / r.width().max(1.0), *v));
        }
    }
    let nx = nx as u32;
    for k in 0..rows.len() as u32 - 1 {
        for i in 0..nx - 1 {
            let a = k * nx + i;
            m.indices.extend([a, a + 1, a + nx, a + nx, a + 1, a + nx + 1]);
        }
    }
    p.add(Shape::mesh(m));
}

/// The reflection of a window on glass: light at the top and a slanted band. Draw it over the
/// display. `strength` 0.06 is hardly seen, 0.2 is wet.
pub fn gloss(p: &Painter, r: Rect, round: f32, strength: f32) {
    let r = r.shrink(1.0);
    field(p, r, (round - 1.0).max(0.0), 2, 6, |_, v| tone(strength * (1.0 - v * 2.4).max(0.0)));
    let (w, h) = (r.width(), r.height());
    let slant = h * 0.45;
    let band = |from: f32, to: f32, a: f32| {
        let mut m = Mesh::default();
        for (x, y, a) in [(from, 0.0, a), (to, 0.0, a), (from, h, 0.0), (to, h, 0.0)] {
            put(&mut m, pos2(r.left() + x * w - slant * y / h, r.top() + y), tone(a));
        }
        m.indices = vec![0, 1, 2, 2, 1, 3];
        p.with_clip_rect(p.clip_rect().intersect(r)).add(Shape::mesh(m));
    };
    if w > 60.0 && h > 40.0 {
        band(0.62, 0.80, strength * 0.45);
        band(0.83, 0.86, strength * 0.35);
    }
}

/// Lays a material over a shape that is already there. `strength` 1 is what [`super::draw::surface`]
/// shows, 0.3 is only felt.
pub fn texture(p: &Painter, r: Rect, round: f32, kind: Surface, strength: f32) {
    let Some(id) = super::draw::material_texture(p.ctx(), kind) else {
        return;
    };
    let mut m = Mesh::with_texture(id);
    let tint = Color32::from_white_alpha((strength.clamp(0.0, 1.0) * 255.0) as u8);
    let uv = |at: Pos2| pos2(at.x / super::draw::TILE as f32, at.y / super::draw::TILE as f32);
    m.vertices.push(Vertex { pos: r.center(), uv: uv(r.center()), color: tint });
    for (at, _) in outline(r, round, 0.0) {
        m.vertices.push(Vertex { pos: at, uv: uv(at), color: tint });
    }
    fan(&mut m, 0, EDGE as u32);
    p.add(Shape::mesh(m));
}

/// Something round that sticks out: a ball for `gloss` 1, a dull button for 0.
pub fn ball(p: &Painter, c: Pos2, r: f32, color: Color32, gloss: f32) {
    let mut m = Mesh::default();
    ball_into(&mut m, c, r, color, gloss);
    p.add(Shape::mesh(m));
}

fn ball_into(m: &mut Mesh, c: Pos2, r: f32, color: Color32, gloss: f32) {
    let n: u32 = if r < 5.0 { 12 } else { 28 };
    let rings: &[f32] = if r < 5.0 { &[0.55, 1.0] } else { &[0.25, 0.5, 0.72, 0.9, 1.0] };
    let look = |v: Vec2| {
        let z = (1.0 - v.length_sq()).max(0.0).sqrt();
        let to_light = (v.x * -0.45 + v.y * -0.62 + z * 0.64).max(0.0);
        // Half way between the light and the eye.
        let shine = (v.x * -0.25 + v.y * -0.34 + z * 0.906).max(0.0).powi(26) * gloss;
        shining(lit(color, 0.42 + 0.78 * to_light), 0.75 * shine)
    };
    let mid = put(m, c, look(Vec2::ZERO));
    for t in rings {
        let edge = if *t == 1.0 { (r - 0.5).max(0.0) } else { r * t };
        for i in 0..n {
            let a = Vec2::angled(i as f32 / n as f32 * TAU);
            put(m, c + a * edge, look(a * *t * 0.98));
        }
    }
    for i in 0..n {
        let a = Vec2::angled(i as f32 / n as f32 * TAU);
        put(m, c + a * (r + 0.5), Color32::TRANSPARENT);
    }
    fan(m, mid, n);
    weave(m, mid + 1, n, rings.len() as u32 + 1);
}

/// A line that shines: a bright core and light around it that reaches `reach` points.
pub fn neon(p: &Painter, points: &[Pos2], width: f32, reach: f32, color: Color32) {
    let mut m = Mesh::default();
    neon_into(&mut m, points, width, reach, color);
    p.add(Shape::mesh(m));
}

fn neon_into(m: &mut Mesh, points: &[Pos2], width: f32, reach: f32, color: Color32) {
    if points.len() < 2 {
        return;
    }
    let (core, w) = (shining(color, 0.45), width * 0.5);
    let across = [
        (-reach, clear(color, 0.0)),
        (-reach * 0.4 - w, clear(color, 0.10)),
        (-w - 0.6, clear(color, 0.32)),
        (-w * 0.6, core),
        (w * 0.6, core),
        (w + 0.6, clear(color, 0.32)),
        (reach * 0.4 + w, clear(color, 0.10)),
        (reach, clear(color, 0.0)),
    ];
    let first = m.vertices.len() as u32;
    let last = points.len() - 1;
    for k in 0..=last {
        let along = (points[(k + 1).min(last)] - points[k.saturating_sub(1)]).normalized();
        let side = along.rot90();
        // Both ends fade out.
        if k == 0 {
            across.iter().for_each(|(d, _)| _ = put(m, points[k] + side * *d * 0.6 - along * reach * 0.5, Color32::TRANSPARENT));
        }
        across.iter().for_each(|(d, c)| _ = put(m, points[k] + side * *d, *c));
        if k == last {
            across.iter().for_each(|(d, _)| _ = put(m, points[k] + side * *d * 0.6 + along * reach * 0.5, Color32::TRANSPARENT));
        }
    }
    let n = across.len() as u32;
    for k in 0..points.len() as u32 + 1 {
        for i in 0..n - 1 {
            let a = first + k * n + i;
            m.indices.extend([a, a + 1, a + n, a + n, a + 1, a + n + 1]);
        }
    }
}

/// Mirrors a mesh at a level floor, for things that stand on something polished. It fades out
/// `reach` points below `floor`. Add the result before the thing itself.
pub fn mirrored(mesh: &Mesh, floor: f32, reach: f32, strength: f32) -> Mesh {
    let mut m = mesh.clone();
    for v in &mut m.vertices {
        let up = (floor - v.pos.y).max(0.0);
        v.pos.y = floor + up;
        v.color = clear(v.color, strength * (1.0 - up / reach.max(1.0)).max(0.0));
    }
    m
}

// ---- space ----

/// A point or a direction in space: x to the right, y up, z towards the one who looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn p3(x: f32, y: f32, z: f32) -> P3 {
    P3 { x, y, z }
}

impl Add for P3 {
    type Output = P3;
    fn add(self, o: P3) -> P3 {
        p3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for P3 {
    type Output = P3;
    fn sub(self, o: P3) -> P3 {
        p3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for P3 {
    type Output = P3;
    fn mul(self, k: f32) -> P3 {
        p3(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for P3 {
    type Output = P3;
    fn neg(self) -> P3 {
        self * -1.0
    }
}

impl P3 {
    pub fn dot(self, o: P3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: P3) -> P3 {
        p3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> P3 {
        self * (1.0 / self.length().max(1e-9))
    }
    /// Turned around the upright axis.
    pub fn yaw(self, a: f32) -> P3 {
        let (s, c) = a.sin_cos();
        p3(self.x * c + self.z * s, self.y, self.z * c - self.x * s)
    }
    /// Turned around the axis from left to right; the upper side comes to the front.
    pub fn pitch(self, a: f32) -> P3 {
        let (s, c) = a.sin_cos();
        p3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
}

/// Looks at the middle of the scene, at the point (0, 0, 0).
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Where the middle of the scene is in the window.
    pub centre: Pos2,
    /// Points in the window for one unit in the middle of the scene.
    pub scale: f32,
    pub yaw: f32,
    pub pitch: f32,
    /// How far away it stands, in units. Near is dramatic, 20 and more is nearly flat.
    pub away: f32,
}

impl Camera {
    pub fn new(centre: Pos2, scale: f32) -> Self {
        Self { centre, scale, yaw: 0.0, pitch: 0.0, away: 8.0 }
    }

    /// Walks around the scene: `yaw` to the side, `pitch` upwards, in radians.
    pub fn turn(mut self, yaw: f32, pitch: f32) -> Self {
        (self.yaw, self.pitch) = (yaw, pitch);
        self
    }

    pub fn away(mut self, units: f32) -> Self {
        self.away = units;
        self
    }

    /// Place in the window, and how far away the point is from the eye.
    pub fn see(&self, at: P3) -> (Pos2, f32) {
        let q = self.view(at);
        let far = (self.away - q.z).max(0.05);
        (self.centre + vec2(q.x, -q.y) * (self.scale * self.away / far), far)
    }

    /// Points in the window for one unit at this place.
    pub fn size_at(&self, at: P3) -> f32 {
        self.scale * self.away / (self.away - self.view(at).z).max(0.05)
    }

    fn view(&self, at: P3) -> P3 {
        at.yaw(-self.yaw).pitch(self.pitch)
    }
}

#[derive(Clone, Copy)]
enum Item {
    Quad([P3; 4], [Color32; 4]),
    Line(P3, P3, f32, Color32),
    /// From this place in the list of points so many of them.
    Shine(usize, usize, f32, f32, Color32),
    Ball(P3, f32, Color32, f32),
    Glow(P3, f32, Color32),
}

/// Things in space. They are sorted by their distance and lit when [`Scene::show`] is called. All
/// of them become one mesh. A few hundred quads take about 0.05 ms.
pub struct Scene {
    pub cam: Camera,
    /// Direction to the light.
    pub sun: P3,
    /// Light that is everywhere, 0 to 1.
    pub ambient: f32,
    /// How much surfaces shine, 0 is chalk, 1 is lacquer.
    pub gloss: f32,
    /// Things lose themselves in this colour between the two distances from the eye.
    pub fog: Option<(Color32, f32, f32)>,
    /// Added to the distance of what comes next: negative lies on top of its neighbours.
    pub bias: f32,
    items: Vec<(Item, f32)>,
    points: Vec<P3>,
}

impl Scene {
    pub fn new(cam: Camera) -> Self {
        Self { cam, sun: p3(-0.45, 0.72, 0.53), ambient: 0.38, gloss: 0.25, fog: None, bias: 0.0, items: Vec::new(), points: Vec::new() }
    }

    /// The colour of a surface that looks into the direction `n`, seen from the camera.
    pub fn light_on(&self, color: Color32, n: P3) -> Color32 {
        // The light turns with the camera, so that it always comes from the upper left.
        let v = self.cam.view(n.unit());
        let k = v.dot(self.sun).max(0.0);
        let half = (self.sun + p3(0.0, 0.0, 1.0)).unit();
        let shine = v.dot(half).max(0.0).powi(24) * self.gloss;
        shining(lit(color, self.ambient + (1.15 - self.ambient) * k), 0.8 * shine)
    }

    fn add(&mut self, item: Item) {
        self.items.push((item, self.bias));
    }

    /// A flat area, lit on the side one sees. The corners go around it.
    pub fn quad(&mut self, q: [P3; 4], color: Color32) {
        let n = (q[2] - q[0]).cross(q[3] - q[1]);
        let eye = self.cam.view(n).z;
        let c = self.light_on(color, if eye < 0.0 { -n } else { n });
        self.add(Item::Quad(q, [c; 4]));
    }

    /// A flat area with one colour for each corner and no light on it: screens, lamps, glass.
    pub fn plain(&mut self, q: [P3; 4], colors: [Color32; 4]) {
        self.add(Item::Quad(q, colors));
    }

    /// A box between two opposite corners. Only the sides one can see are drawn.
    pub fn block(&mut self, a: P3, b: P3, color: Color32) {
        let (l, h) = (p3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)), p3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)));
        let c = |x: usize, y: usize, z: usize| p3([l.x, h.x][x], [l.y, h.y][y], [l.z, h.z][z]);
        self.solid(
            &[
                [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
                [c(1, 0, 0), c(0, 0, 0), c(0, 1, 0), c(1, 1, 0)],
                [c(1, 0, 1), c(1, 0, 0), c(1, 1, 0), c(1, 1, 1)],
                [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
                [c(0, 1, 1), c(1, 1, 1), c(1, 1, 0), c(0, 1, 0)],
                [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            ],
            color,
        );
    }

    /// The sides of a closed body, corners against the clock when seen from outside. Those that
    /// look away are left out.
    pub fn solid(&mut self, sides: &[[P3; 4]], color: Color32) {
        for q in sides {
            let n = (q[2] - q[0]).cross(q[3] - q[1]);
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            if self.faces_eye(mid, n) {
                let c = self.light_on(color, n);
                self.add(Item::Quad(*q, [c; 4]));
            }
        }
    }

    fn faces_eye(&self, at: P3, n: P3) -> bool {
        let (v, m) = (self.cam.view(at), self.cam.view(n));
        (p3(0.0, 0.0, self.cam.away) - v).dot(m) > 0.0
    }

    /// A round body like from a lathe, upright on `foot`: `shape` is a list of heights and radii
    /// from the bottom to the top, `n` the number of sides (24 looks round). `turn` places it in
    /// space, for example `|q| q.pitch(1.57)` to lay it down.
    pub fn lathe(&mut self, foot: P3, shape: &[(f32, f32)], n: usize, color: Color32, turn: impl Fn(P3) -> P3) {
        let ring: Vec<(f32, f32)> = (0..n).map(|k| (k as f32 / n as f32 * TAU).sin_cos()).map(|(s, c)| (c, s)).collect();
        for w in shape.windows(2) {
            let ((h0, r0), (h1, r1)) = (w[0], w[1]);
            if h0 == h1 && r0 == r1 {
                continue;
            }
            for k in 0..n {
                let (a, b) = (ring[k], ring[(k + 1) % n]);
                let at = |(c, s): (f32, f32), r: f32, h: f32| foot + turn(p3(c * r, h, s * r));
                // Outwards: straight from the axis, tilted by how fast it gets wider.
                let out = |(c, s): (f32, f32)| turn(p3(c * (h1 - h0), r0 - r1, s * (h1 - h0)));
                let q = [at(b, r0, h0), at(a, r0, h0), at(a, r1, h1), at(b, r1, h1)];
                let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
                if self.faces_eye(mid, out(a) + out(b)) {
                    let (ca, cb) = (self.light_on(color, out(a)), self.light_on(color, out(b)));
                    self.add(Item::Quad(q, [cb, ca, ca, cb]));
                }
            }
        }
    }

    /// A cloth or a landscape: `at` gives the place of each of the `nx` by `nz` points, `color`
    /// its colour. Lit smoothly from both sides.
    pub fn sheet(&mut self, nx: usize, nz: usize, at: impl Fn(usize, usize) -> P3, color: impl Fn(usize, usize) -> Color32) {
        if nx < 2 || nz < 2 {
            return;
        }
        let all: Vec<P3> = (0..nx * nz).map(|k| at(k % nx, k / nx)).collect();
        // The colours of the upper and of the lower side.
        let shown: Vec<[Color32; 2]> = (0..nx * nz)
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                let across = all[j * nx + (i + 1).min(nx - 1)] - all[j * nx + i.saturating_sub(1)];
                let along = all[(j + 1).min(nz - 1) * nx + i] - all[j.saturating_sub(1) * nx + i];
                let n = along.cross(across);
                let c = color(i, j);
                [self.light_on(c, n), self.light_on(c, -n)]
            })
            .collect();
        for j in 0..nz - 1 {
            for i in 0..nx - 1 {
                let k = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i + 1, (j + 1) * nx + i];
                let q = k.map(|k| all[k]);
                let below = !self.faces_eye((q[0] + q[2]) * 0.5, (q[3] - q[1]).cross(q[2] - q[0]));
                self.add(Item::Quad(q, k.map(|k| shown[k][below as usize])));
            }
        }
    }

    /// A line through space, `width` in points.
    pub fn path(&mut self, points: &[P3], width: f32, color: Color32) {
        for w in points.windows(2) {
            self.add(Item::Line(w[0], w[1], width, color));
        }
    }

    /// A line that shines, see [`neon`]. It is sorted as a whole: give a line that winds around
    /// something in pieces.
    pub fn neon(&mut self, points: &[P3], width: f32, reach: f32, color: Color32) {
        self.add(Item::Shine(self.points.len(), points.len(), width, reach, color));
        self.points.extend(points);
    }

    /// A ball with a radius in units.
    pub fn ball(&mut self, at: P3, r: f32, color: Color32) {
        self.add(Item::Ball(at, r, color, self.gloss.max(0.2)));
    }

    /// Light that floats, with a radius in units.
    pub fn glow(&mut self, at: P3, r: f32, color: Color32) {
        self.add(Item::Glow(at, r, color));
    }

    /// A soft shadow on the ground around `at`, `w` wide and `d` deep in units.
    pub fn shadow(&mut self, at: P3, w: f32, d: f32, strength: f32) {
        const N: usize = 24;
        let place = |k: usize, r: f32| {
            let (s, c) = (k as f32 / N as f32 * TAU).sin_cos();
            at + p3(c * r * w * 0.5, 0.0, s * r * d * 0.5)
        };
        let old = self.bias;
        self.bias += 100.0;
        for (r0, r1, a0, a1) in [(0.0, 0.5, 1.0, 0.78), (0.5, 0.75, 0.78, 0.34), (0.75, 1.0, 0.34, 0.0)] {
            let (a0, a1) = (tone(-strength * a0), tone(-strength * a1));
            for k in 0..N {
                self.plain([place(k, r0), place(k + 1, r0), place(k + 1, r1), place(k, r1)], [a0, a0, a1, a1]);
            }
        }
        self.bias = old;
    }

    /// Everything so far once more, upside down below the floor at height `floor`, fading out
    /// after `reach` units. The floor itself has to be drawn before the scene.
    pub fn mirror(&mut self, floor: f32, reach: f32, strength: f32) {
        let flip = |q: P3| p3(q.x, 2.0 * floor - q.y, q.z);
        let fade = |q: P3, c: Color32| clear(c, strength * (1.0 - (q.y - floor).max(0.0) / reach.max(1e-3)).max(0.0));
        // The points of shining lines are kept twice, the second time upside down.
        let kept = self.points.len();
        let turned: Vec<P3> = self.points.iter().map(|q| flip(*q)).collect();
        let below: Vec<_> = self
            .items
            .iter()
            // Shadows on the floor have no picture in it.
            .filter(|(_, bias)| *bias < 100.0)
            .map(|(item, bias)| {
                let item = match *item {
                    Item::Quad(q, c) => Item::Quad(q.map(flip), std::array::from_fn(|k| fade(q[k], c[k]))),
                    Item::Line(a, b, w, c) => Item::Line(flip(a), flip(b), w, fade(a, c)),
                    Item::Shine(a, n, w, r, c) => Item::Shine(a + kept, n, w, r, self.points.get(a).map_or(c, |q| fade(*q, c))),
                    Item::Ball(a, r, c, g) => Item::Ball(flip(a), r, fade(a, c), g),
                    Item::Glow(a, r, c) => Item::Glow(flip(a), r, fade(a, c)),
                };
                (item, bias + 200.0)
            })
            .collect();
        self.items.extend(below);
        self.points.extend(turned);
    }

    /// Paints it. Far things come first.
    pub fn show(self, p: &Painter) {
        let cam = self.cam;
        let mut order: Vec<(f32, usize)> = self
            .items
            .iter()
            .enumerate()
            .map(|(k, (item, bias))| {
                let far = match item {
                    Item::Quad(q, _) => cam.see((q[0] + q[1] + q[2] + q[3]) * 0.25).1,
                    Item::Line(a, b, ..) => cam.see((*a + *b) * 0.5).1,
                    Item::Shine(a, n, ..) => self.points[*a..a + n].iter().map(|q| cam.see(*q).1).sum::<f32>() / (*n).max(1) as f32,
                    Item::Ball(a, ..) | Item::Glow(a, ..) => cam.see(*a).1,
                };
                (far + bias, k)
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let fog = |c: Color32, far: f32| match self.fog {
            Some((to, near, end)) => {
                let t = ((far - near) / (end - near).max(1e-3)).clamp(0.0, 1.0);
                between(c, clear(to, c.a() as f32 / 255.0), t)
            }
            None => c,
        };
        let mut m = Mesh::default();
        for (_, k) in order {
            match self.items[k].0 {
                Item::Quad(q, c) => {
                    let seen = q.map(|q| cam.see(q));
                    quad_into(&mut m, seen.map(|s| s.0), std::array::from_fn(|k| fog(c[k], seen[k].1)));
                }
                Item::Line(a, b, w, c) => {
                    let ((a, far), (b, _)) = (cam.see(a), cam.see(b));
                    let side = (b - a).normalized().rot90() * w * 0.5;
                    quad_into(&mut m, [a + side, b + side, b - side, a - side], [fog(c, far); 4]);
                }
                Item::Shine(a, n, w, reach, c) => {
                    let line: Vec<Pos2> = self.points[a..a + n].iter().map(|q| cam.see(*q).0).collect();
                    neon_into(&mut m, &line, w, reach, c);
                }
                Item::Ball(a, r, c, gloss) => {
                    let (at, far) = cam.see(a);
                    ball_into(&mut m, at, r * cam.size_at(a), fog(c, far), gloss);
                }
                Item::Glow(a, r, c) => {
                    let (at, far) = cam.see(a);
                    glow_into(&mut m, at, r * cam.size_at(a), fog(c, far));
                }
            }
        }
        p.add(Shape::mesh(m));
    }
}

/// Light that fades out towards the edge.
pub fn glow_into(m: &mut Mesh, c: Pos2, r: f32, color: Color32) {
    const N: u32 = 24;
    let mid = put(m, c, color);
    for (t, a) in [(0.3, 0.68), (0.6, 0.25), (0.82, 0.06), (1.0, 0.0)] {
        for i in 0..N {
            put(m, around(c, r * t, i as f32 / N as f32 * TAU), clear(color, a));
        }
    }
    fan(m, mid, N);
    weave(m, mid + 1, N, 4);
}

/// Four corners, with a thin band around them that fades out and keeps the edges smooth. Glass and
/// shadows go without it: where two such areas meet, the bands would show as lines.
fn quad_into(m: &mut Mesh, q: [Pos2; 4], c: [Color32; 4]) {
    let first = m.vertices.len() as u32;
    let mid = (q[0].to_vec2() + q[1].to_vec2() + q[2].to_vec2() + q[3].to_vec2()) * 0.25;
    for k in 0..4 {
        put(m, q[k], c[k]);
    }
    m.indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    if c.iter().any(|c| c.a() < 250) {
        return;
    }
    for k in 0..4 {
        let out = q[k].to_vec2() - mid;
        put(m, q[k] + out * (0.8 / out.length().max(0.8)), clear(c[k], 0.0));
    }
    weave(m, first, 4, 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_sees_from_the_front_and_above() {
        let cam = Camera::new(pos2(100.0, 100.0), 10.0).turn(0.0, 0.4);
        assert_eq!(cam.see(p3(0.0, 0.0, 0.0)).0, pos2(100.0, 100.0));
        assert!(cam.see(p3(1.0, 0.0, 0.0)).0.x > 100.0);
        assert!(cam.see(p3(0.0, 1.0, 0.0)).0.y < 100.0);
        // What stands nearer is lower in the picture and larger.
        assert!(cam.see(p3(0.0, 0.0, 1.0)).0.y > 100.0);
        assert!(cam.size_at(p3(0.0, 0.0, 1.0)) > cam.size_at(p3(0.0, 0.0, -1.0)));
    }

    #[test]
    fn a_block_shows_at_most_three_sides() {
        for k in 0..40 {
            let mut s = Scene::new(Camera::new(pos2(0.0, 0.0), 10.0).turn(k as f32 * 0.3, 0.2));
            s.block(p3(-0.5, 0.0, -0.5), p3(0.5, 1.0, 0.5), Color32::RED);
            assert!((1..=3).contains(&s.items.len()), "{} sides", s.items.len());
            // The top is always seen from above, and it is the brightest or nearly so.
            assert!(s.items.iter().any(|(i, _)| matches!(i, Item::Quad(q, _) if q.iter().all(|q| q.y == 1.0))));
        }
    }

    #[test]
    fn outlines_go_around_the_box() {
        let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(100.0, 50.0));
        for (at, n) in outline(r, 8.0, 0.0) {
            assert!(r.expand(0.01).contains(at));
            assert!(n.dot(at - r.center()) > 0.0, "{n:?} does not point outwards at {at:?}");
        }
        // Shrunk to less than nothing it stays in the middle.
        assert!(outline(r, 8.0, -80.0).all(|(at, _)| r.contains(at)));
    }

    #[test]
    fn light_keeps_the_opacity() {
        let c = Color32::from_rgba_unmultiplied(200, 100, 50, 80);
        for k in [0.0, 0.5, 1.0, 1.4] {
            assert_eq!(lit(c, k).a(), c.a());
        }
    }
}

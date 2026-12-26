//! The instruments of the cloth as wood cuts. Round bodies are turned like on a lathe and seen a
//! little from above; their dark side is made of cuts that grow wider towards the edge, as a
//! carver does it. Everything of one instrument is one mesh.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use wright_core::face::light::Shape;
use wright_core::face::*;

type Xy = (f32, f32);

/// The knife: `c` is what is printed, `g` is cut out. `skin` and `mark` are the lighter and the
/// darker of the two.
struct Knife {
    points: Vec<(Pos2, Color32)>,
    corners: Vec<u32>,
    o: Pos2,
    c: Color32,
    g: Color32,
    skin: Color32,
    mark: Color32,
    /// The last stroke: place on the radius of the head, and how fresh it is.
    hit: Xy,
}

/// A turned body. Its line goes from the upper to the lower end: heights and half widths.
struct Body {
    line: Vec<Xy>,
    /// How round the ends look, 0 from the side, 1 from above.
    tilt: f32,
    at: Xy,
    turn: Xy,
}

impl Body {
    fn new(at: Xy, line: &[Xy], tilt: f32) -> Self {
        Self { line: line.to_vec(), tilt, at, turn: (0.0, 1.0) }
    }

    /// Bends the line softly through its points.
    fn round(mut self) -> Self {
        let p = &self.line;
        let get = |k: isize| p[k.clamp(0, p.len() as isize - 1) as usize];
        let mut out = Vec::with_capacity(p.len() * 5);
        for k in 0..p.len() as isize - 1 {
            let (a, b, c, d) = (get(k - 1), get(k), get(k + 1), get(k + 2));
            for i in 0..5 {
                let t = i as f32 / 5.0;
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
                };
                out.push((b.0 + (c.0 - b.0) * t, f(a.1, b.1, c.1, d.1).max(0.5)));
            }
        }
        out.push(p[p.len() - 1]);
        self.line = out;
        self
    }

    /// Lays it over: at 90 degrees the upper end looks to the right.
    fn lie(mut self, degrees: f32) -> Self {
        self.turn = degrees.to_radians().sin_cos();
        self
    }

    fn put(&self, x: f32, y: f32) -> Xy {
        let (s, c) = self.turn;
        (self.at.0 + x * c - y * s, self.at.1 + x * s + y * c)
    }

    fn r(&self, y: f32) -> f32 {
        let l = &self.line;
        let k = l.windows(2).position(|w| y <= w[1].0).unwrap_or(l.len() - 2);
        let ((y0, r0), (y1, r1)) = (l[k], l[k + 1]);
        r0 + (r1 - r0) * ((y - y0) / (y1 - y0).max(1e-3)).clamp(0.0, 1.0)
    }

    /// A place on the surface: 0 is in front, a quarter turn is the right edge.
    fn on(&self, y: f32, a: f32) -> Xy {
        let r = self.r(y);
        self.put(r * a.sin(), y + self.tilt * r * a.cos())
    }

    fn top(&self) -> f32 {
        self.line[0].0
    }

    fn low(&self) -> f32 {
        self.line[self.line.len() - 1].0
    }
}

/// Evenly from `a` to `b`, `n` places.
fn span(a: f32, b: f32, n: usize) -> impl Iterator<Item = f32> + Clone {
    (0..n).map(move |k| a + (b - a) * k as f32 / (n - 1).max(1) as f32)
}

fn ring(at: Xy, rx: f32, ry: f32) -> Vec<Xy> {
    (0..36).map(|k| (k as f32 / 36.0 * TAU).sin_cos()).map(|(s, c)| (at.0 + rx * c, at.1 + ry * s)).collect()
}

impl Knife {
    fn put(&mut self, p: Pos2, c: Color32) {
        self.points.push((p, c));
    }

    fn add_triangle(&mut self, a: u32, b: u32, c: u32) {
        self.corners.extend([a, b, c]);
    }

    /// An area without dents, with soft edges.
    fn area(&mut self, points: &[Xy], c: Color32) {
        let n = points.len();
        let at: Vec<Pos2> = points.iter().map(|q| self.o + vec2(q.0, q.1)).collect();
        let round: f32 = (0..n).map(|k| at[k].to_vec2().rot90().dot(at[(k + 1) % n].to_vec2())).sum();
        let first = self.points.len() as u32;
        for k in 0..n {
            let side = |a: Pos2, b: Pos2| (b - a).normalized().rot90() * if round > 0.0 { 1.0 } else { -1.0 };
            let (u, v) = (side(at[(k + n - 1) % n], at[k]), side(at[k], at[(k + 1) % n]));
            let mid = (u + v) * 0.5;
            let out = mid / mid.length_sq().max(0.3) * 0.5;
            self.put(at[k] - out, c);
            self.put(at[k] + out, Color32::TRANSPARENT);
        }
        for k in 1..n as u32 - 1 {
            self.add_triangle(first, first + 2 * k, first + 2 * k + 2);
        }
        for k in 0..n as u32 {
            let (a, b) = (first + 2 * k, first + 2 * ((k + 1) % n as u32));
            self.add_triangle(a, a + 1, b);
            self.add_triangle(b, a + 1, b + 1);
        }
    }

    fn oval(&mut self, at: Xy, rx: f32, ry: f32, c: Color32) {
        self.area(&ring(at, rx, ry), c);
    }

    /// A stroke of the knife that changes its width on the way.
    fn cut(&mut self, points: impl Iterator<Item = Xy> + Clone, width: impl Fn(f32) -> f32, c: Color32) {
        let at: Vec<Pos2> = points.map(|q| self.o + vec2(q.0, q.1)).collect();
        let last = at.len() - 1;
        let first = self.points.len() as u32;
        for k in 0..=last {
            let side = (at[(k + 1).min(last)] - at[k.saturating_sub(1)]).normalized().rot90();
            let w = width(k as f32 / last.max(1) as f32) * 0.5;
            // Thinner than a point is paler instead.
            let c = clear(c, (w * 2.0).min(1.0));
            let (inner, outer) = ((w - 0.5).max(0.0), w.max(0.5) + 0.5);
            for (d, c) in [(-outer, Color32::TRANSPARENT), (-inner, c), (inner, c), (outer, Color32::TRANSPARENT)] {
                self.put(at[k] + side * d, c);
            }
        }
        for k in 0..last as u32 {
            for i in 0..3 {
                let a = first + 4 * k + i;
                self.add_triangle(a, a + 1, a + 4);
                self.add_triangle(a + 4, a + 1, a + 5);
            }
        }
    }

    fn line(&mut self, points: &[Xy], w: f32, c: Color32) {
        self.cut(points.iter().copied(), |_| w, c);
    }

    /// A stick with a gap around it, so that it stands off from what lies behind.
    fn stick(&mut self, a: Xy, b: Xy, w0: f32, w1: f32) {
        let (c, g) = (self.c, self.g);
        self.cut([a, b].into_iter(), |t| w0 + (w1 - w0) * t + 3.4, g);
        self.cut([a, b].into_iter(), |t| w0 + (w1 - w0) * t, c);
        for (at, w) in [(a, w0), (b, w1)] {
            self.oval(at, w * 0.5, w * 0.5, c);
        }
        if w0.max(w1) > 3.6 {
            // The dark side of a round stick.
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy).max(1.0);
            let (nx, ny) = if dx > 0.0 { (-dy / l, dx / l) } else { (dy / l, -dx / l) };
            let k = 0.22;
            let p = |q: Xy, w: f32| (q.0 + nx * w * k, q.1 + ny * w * k);
            self.cut([p(a, w0), p(b, w1)].into_iter(), |t| 0.9 + 0.5 * (t * PI).sin(), clear(g, 0.8));
        }
    }

    fn knob(&mut self, at: Xy, r: f32) {
        let (c, g) = (self.c, self.g);
        self.oval(at, r + 1.8, r + 1.8, g);
        self.oval(at, r, r, c);
        for k in 0..3 {
            let q = r * (0.42 + 0.24 * k as f32);
            self.cut(
                span(-0.15, 1.75, 7).map(|a| (at.0 + q * a.cos(), at.1 + q * a.sin())),
                |t| (0.5 + 0.16 * r.min(8.0)) * (t * PI).sin(),
                g,
            );
        }
    }

    /// The surface of a body with its dark side.
    fn turned(&mut self, b: &Body, every: f32) {
        let (c, g) = (self.c, self.g);
        self.plain(b);
        let (top, low) = (b.top(), b.low());
        let n = ((low - top) / every) as usize;
        for k in 1..n.max(1) {
            let y = top + (low - top) * k as f32 / n as f32;
            let from = [0.62f32, 0.95][k % 2];
            self.cut(span(from, 1.5, 6).map(|a| b.on(y, a)), |t| 0.2 + 1.7 * t, g);
        }
        // One light cut along the left edge keeps the body off the ground.
        let edge = clear(between(c, g, 0.5), 0.5);
        self.cut(span(top + 2.0, low - 1.0, 14).map(|y| b.on(y, -1.18)), |t| 1.1 * (t * PI).sin(), edge);
    }

    fn plain(&mut self, b: &Body) {
        const N: usize = 13;
        let c = self.c;
        let dark = between(c, self.g, 0.20);
        let first = self.points.len() as u32;
        for (y, _) in &b.line {
            for a in span(-FRAC_PI_2, FRAC_PI_2, N) {
                let q = b.on(*y, a);
                let color = between(c, dark, ((a + 0.3) / 1.6).clamp(0.0, 1.0));
                self.put(self.o + vec2(q.0, q.1), color);
            }
        }
        for j in 0..b.line.len() as u32 - 1 {
            for i in 0..N as u32 - 1 {
                let a = first + j * N as u32 + i;
                self.add_triangle(a, a + 1, a + N as u32);
                self.add_triangle(a + N as u32, a + 1, a + N as u32 + 1);
            }
        }
        for (a, c) in [(-FRAC_PI_2, c), (FRAC_PI_2, dark)] {
            self.cut(b.line.iter().map(|q| b.on(q.0, a)), |_| 1.0, c);
        }
        self.cut(span(-FRAC_PI_2, FRAC_PI_2, N).map(|a| b.on(b.low(), a)), |_| 1.0, c);
    }

    /// A line around the body.
    fn band(&mut self, b: &Body, y: f32, w: f32, c: Color32) {
        self.cut(span(-1.54, 1.54, 13).map(|a| b.on(y, a)), |_| w, c);
    }

    /// A rope that goes up and down around the body, `n` times.
    fn rope(&mut self, b: &Body, y0: f32, y1: f32, n: usize, w: f32, c: Color32) {
        let all: Vec<Xy> = span(-1.45, 1.45, 2 * n + 1).enumerate().map(|(k, a)| b.on(if k % 2 == 0 { y0 } else { y1 }, a)).collect();
        for q in all.windows(2) {
            self.cut([q[0], q[1]].into_iter(), |_| w, c);
        }
    }

    /// Triangles around the body, cut with a wide knife.
    fn teeth(&mut self, b: &Body, y0: f32, y1: f32, n: usize) {
        let g = self.g;
        let all: Vec<f32> = span(-1.35, 1.35, n + 1).collect();
        for w in all.windows(2) {
            self.area(&[b.on(y0, w[0] + 0.03), b.on(y0, w[1] - 0.03), b.on(y1, (w[0] + w[1]) * 0.5)], g);
        }
    }

    fn diamonds(&mut self, b: &Body, y: f32, high: f32, n: usize) {
        let g = self.g;
        let all: Vec<f32> = span(-1.3, 1.3, n + 1).collect();
        for w in all.windows(2) {
            let mid = (w[0] + w[1]) * 0.5;
            self.area(&[b.on(y, w[0] + 0.05), b.on(y - high, mid), b.on(y, w[1] - 0.05), b.on(y + high, mid)], g);
        }
    }

    /// A hoop around the upper end (or the lower one) and the skin in it.
    fn head(&mut self, b: &Body, more: f32, high: f32) {
        let y = b.top();
        let r = b.r(y) + more;
        let hoop = Body { line: vec![(y - 0.5, r), (y + high, r)], tilt: b.tilt * b.r(y) / r, at: b.at, turn: b.turn };
        let g = self.g;
        self.cut(span(-1.5, 1.5, 13).map(|a| hoop.on(y + high + 1.2, a)), |_| 1.6, g);
        self.plain(&hoop);
        self.skin(b, y, r);
    }

    fn hoop(&mut self, b: &Body, y: f32, more: f32, high: f32) {
        let r = b.r(y) + more;
        let hoop = Body { line: vec![(y, r), (y + high, r)], tilt: b.tilt * b.r(y) / r, at: b.at, turn: b.turn };
        let g = self.g;
        for y in [y - 1.2, y + high + 1.2] {
            self.cut(span(-1.5, 1.5, 13).map(|a| hoop.on(y, a)), |_| 1.6, g);
        }
        self.plain(&hoop);
    }

    /// Points around the end of a body, `r` from its middle.
    fn around(&self, b: &Body, y: f32, r: f32) -> Vec<Xy> {
        let t = b.tilt * b.r(y);
        let wide = b.r(y).max(0.1);
        (0..40).map(|k| (k as f32 / 40.0 * TAU).sin_cos()).map(|(s, c)| b.put(r * s, y + t * r / wide * c)).collect()
    }

    fn skin(&mut self, b: &Body, y: f32, r: f32) {
        let (c, g, skin, mark) = (self.c, self.g, self.skin, self.mark);
        // Every ring keeps the same width all around, also where one sees the skin at a low angle.
        let high = b.tilt * b.r(y) * r / b.r(y).max(0.1);
        for (d, c) in [(0.0, c), (1.7, g), (3.0, skin)] {
            let all: Vec<Xy> = ring((0.0, y), r - d, high - d).into_iter().map(|q| b.put(q.0, q.1)).collect();
            self.area(&all, c);
        }
        let r = r - 3.0;
        // The hoop throws a shadow on the skin from the upper left.
        let t = (high - 3.0) / r;
        self.cut(
            span(PI * 0.85, PI * 1.75, 14).map(|a| b.put((r - 1.6) * a.sin(), y + t * (r - 1.6) * a.cos())),
            |t| 2.6 * (t * PI).sin(),
            clear(mark, 0.30),
        );
        self.waves(|q, a| b.put(r * q * a.sin(), y + t * r * q * a.cos()));
    }

    /// Where the hand came down, and the waves that run over the skin from there.
    fn waves(&mut self, place: impl Fn(f32, f32) -> Xy) {
        let (at, fresh) = self.hit;
        if fresh < 0.02 {
            return;
        }
        let mark = self.mark;
        for k in 0..3 {
            let q = at + (1.0 - fresh) * 0.5 - 0.24 * k as f32;
            if (0.06..0.97).contains(&q) {
                let c = clear(mark, fresh * (0.95 - 0.25 * k as f32));
                self.cut((0..=36).map(|i| place(q, i as f32 / 36.0 * TAU)), |_| 1.9 - 0.4 * k as f32, c);
            }
        }
    }

    /// A flat drum that looks at us: skin in a hoop with some depth to the lower right.
    fn frame(&mut self, at: Xy, r: f32, deep: f32, wide: f32) {
        let (c, g, skin, mark) = (self.c, self.g, self.skin, self.mark);
        for k in 0..=3 {
            let q = deep * (1.0 - k as f32 / 3.0);
            self.oval((at.0 + q, at.1 + q * 0.7), r, r, between(c, g, 0.28));
        }
        // Cuts across the side of the hoop.
        for a in span(-0.55, 1.95, 15) {
            let (s, co) = a.sin_cos();
            let p = (at.0 + r * co, at.1 + r * s);
            self.cut([(p.0, p.1), (p.0 + deep, p.1 + deep * 0.7)].into_iter(), |t| 1.0 + 0.8 * t, g);
        }
        self.oval(at, r + 1.2, r + 1.2, g);
        self.oval(at, r, r, c);
        self.oval(at, r - wide, r - wide, g);
        let r = r - wide - 1.2;
        self.oval(at, r, r, skin);
        self.cut(
            span(PI * 0.95, PI * 1.6, 14).map(|a| (at.0 + (r - 1.6) * a.cos(), at.1 + (r - 1.6) * a.sin())),
            |t| 3.0 * (t * PI).sin(),
            clear(mark, 0.28),
        );
        self.waves(|q, a| (at.0 + r * q * a.sin(), at.1 + r * q * a.cos()));
    }

    /// A box with its upper and right side.
    fn brick(&mut self, (x, y): Xy, w: f32, h: f32, dx: f32, dy: f32) {
        let (c, g) = (self.c, self.g);
        self.area(&[(x, y), (x + w, y), (x + w + dx, y - dy), (x + dx, y - dy)], between(c, g, 0.12));
        self.area(&[(x + w, y), (x + w + dx, y - dy), (x + w + dx, y + h - dy), (x + w, y + h)], between(c, g, 0.35));
        let n = (h / 4.0) as usize;
        for k in 0..n {
            let q = y + (k as f32 + 0.5) * h / n as f32;
            self.cut([(x + w + 1.0, q), (x + w + dx, q - dy)].into_iter(), |t| 0.8 + 1.4 * t, g);
        }
        self.area(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c);
        self.line(&[(x, y), (x + w, y), (x + w, y + h)], 1.4, g);
        self.line(&[(x + w, y), (x + w + dx, y - dy)], 1.4, g);
    }

    /// A pair of small metal plates in a slot of a hoop.
    fn jingle(&mut self, at: Xy, a: f32, r: f32) {
        let (c, g) = (self.c, self.g);
        let (s, co) = a.sin_cos();
        let slot: Vec<Xy> = [(-r - 2.0, -4.0), (r + 2.0, -4.0), (r + 2.0, 4.0), (-r - 2.0, 4.0)]
            .iter()
            .map(|(u, v)| (at.0 - s * u + co * v, at.1 + co * u + s * v))
            .collect();
        self.area(&slot, g);
        let shake = 1.2 * self.hit.1;
        for v in [-1.7 - shake, 1.7 + shake] {
            let (x, y) = (at.0 + co * v, at.1 + s * v);
            self.line(&[(x + s * r, y - co * r), (x - s * r, y + co * r)], 2.2, c);
        }
        self.oval(at, 1.2, 1.2, c);
    }

    fn spiral(&mut self, at: Xy, r: f32, from: f32, turns: f32, w: f32, c: Color32) {
        self.cut(
            span(0.0, 1.0, 26).map(|t| (t, from + t * turns * TAU)).map(|(t, a)| (at.0 + r * t * a.cos(), at.1 + r * t * a.sin())),
            |t| w * (0.45 + 0.55 * t),
            c,
        );
    }

    /// A finger or an arm: round at both ends, with a gap around it.
    fn limb(&mut self, points: &[Xy], w: f32) {
        let g = self.g;
        self.flesh(points, w + 2.6, g);
        self.flesh(points, w, self.c);
    }

    fn flesh(&mut self, points: &[Xy], w: f32, c: Color32) {
        self.cut(points.iter().copied(), |_| w, c);
        for q in points {
            self.oval(*q, w * 0.5, w * 0.5, c);
        }
    }
}

/// Instrument `kind` around the place (x, y), about 80 wide and high. `stroke` is the last of the
/// five strokes and `fresh` how long ago it was: 1 now, 0 long ago.
pub fn icon(pn: &Panel, kind: usize, (x, y): Xy, c: Color32, g: Color32, stroke: usize, fresh: f32) {
    let light = |c: Color32| c.r() as u32 * 3 + c.g() as u32 * 6 + c.b() as u32;
    let (skin, mark) = if light(c) > light(g) { (c, g) } else { (g, c) };
    let at = [0.62, 0.84, 0.10, 0.55, 0.42][stroke.min(4)];
    let mut k =
        Knife { points: Vec::with_capacity(3000), corners: Vec::with_capacity(12_000), o: pn.at(x, y), c, g, skin, mark, hit: (at, fresh) };
    // The shadow on the ground, printed in a darker ink.
    let ground = shade(g, -0.30);
    let (sx, wide) = match kind {
        0 | 9 | 34 => (6.0, 24.0),
        1 | 5 | 14 | 24 => (6.0, 40.0),
        4 | 11 | 25 | 26 | 28 | 31 | 32 => (0.0, 0.0),
        _ => (6.0, 33.0),
    };
    if wide > 0.0 {
        k.oval((sx, 40.0), wide, 5.0, clear(ground, 0.5));
        k.oval((sx, 40.0), wide * 0.8, 3.4, ground);
    }
    draw(&mut k, kind);
    let mut shape = Shape::Mesh(Arc::default());
    if let Shape::Mesh(m) = &mut shape {
        let m = Arc::make_mut(m);
        m.reserve_vertices(k.points.len());
        k.points.iter().for_each(|(p, c)| m.colored_vertex(*p, *c));
        m.indices = k.corners;
    }
    pn.p.add(shape);
}

fn draw(k: &mut Knife, kind: usize) {
    let (c, g, skin, mark) = (k.c, k.g, k.skin, k.mark);
    match kind {
        0 => {
            // Conga: a long barrel with its hooks.
            let b = Body::new((0.0, 0.0), &[(-35.0, 17.0), (-14.0, 22.5), (6.0, 21.0), (37.0, 13.0)], 0.24).round();
            k.turned(&b, 4.2);
            k.teeth(&b, -8.0, 3.0, 7);
            k.band(&b, 6.5, 1.8, g);
            k.band(&b, 24.0, 1.8, g);
            for a in [-1.0, -0.35, 0.35, 1.0] {
                k.line(&[b.on(-31.0, a), b.on(-19.0, a)], 2.6, g);
                k.line(&[b.on(-31.0, a), b.on(-20.0, a)], 1.2, c);
            }
            k.head(&b, 2.0, 3.0);
        }
        1 => {
            k.area(&[(-6.0, 2.0), (6.0, 2.0), (6.0, 13.0), (-6.0, 13.0)], c);
            for (x, r) in [(-20.0, 15.5), (17.0, 20.0)] {
                let b = Body::new((x, 0.0), &[(-15.0, r), (24.0, r * 0.84)], 0.27);
                k.turned(&b, 4.4);
                k.teeth(&b, 1.0, 11.0, 5);
                k.band(&b, 15.0, 1.8, g);
                for a in [-0.8, 0.0, 0.8] {
                    k.line(&[b.on(-11.0, a), b.on(-2.0, a)], 2.4, g);
                }
                k.head(&b, 2.0, 3.0);
            }
        }
        2 => {
            // Djembe: a cup on a foot, held by its rope.
            let b =
                Body::new((0.0, 0.0), &[(-31.0, 30.0), (-18.0, 28.0), (-4.0, 17.0), (5.0, 9.5), (14.0, 10.0), (37.0, 18.0)], 0.22).round();
            k.turned(&b, 4.2);
            k.rope(&b, -25.0, -7.0, 8, 1.7, g);
            k.band(&b, -6.0, 1.6, g);
            k.hoop(&b, 5.0, 1.0, 3.0);
            k.teeth(&b, 21.0, 31.0, 5);
            k.head(&b, 2.0, 3.0);
        }
        3 => {
            // Goblet drum: a smooth neck and tiles.
            let b =
                Body::new((0.0, 0.0), &[(-31.0, 25.0), (-17.0, 23.5), (-5.0, 12.0), (4.0, 7.5), (20.0, 9.0), (37.0, 19.0)], 0.24).round();
            k.turned(&b, 4.2);
            k.diamonds(&b, -17.0, 5.0, 7);
            k.band(&b, -9.0, 1.5, g);
            k.band(&b, 1.0, 1.5, g);
            k.diamonds(&b, 27.0, 4.0, 6);
            k.head(&b, 1.0, 3.4);
        }
        4 => {
            // Frame drum with small rings behind the skin.
            k.frame((-3.0, -2.0), 36.0, 7.0, 5.0);
            for i in 0..8 {
                let (s, co) = (i as f32 / 8.0 * TAU + 0.2).sin_cos();
                let (px, py) = (-3.0 + co * 16.0, -2.0 + s * 16.0);
                k.area(
                    &[(px - s * 3.6, py + co * 3.6), (-3.0 + co * 25.0, -2.0 + s * 25.0), (px + s * 3.6, py - co * 3.6)],
                    clear(mark, 0.85),
                );
            }
            k.oval((-3.0, -2.0), 8.0, 8.0, mark);
            k.oval((-3.0, -2.0), 5.0, 5.0, skin);
        }
        5 => {
            // Low drum: wide, with ropes.
            let b = Body::new((0.0, 2.0), &[(-19.0, 34.0), (25.0, 34.0)], 0.24);
            k.turned(&b, 4.4);
            k.rope(&b, -13.0, 18.0, 6, 2.0, g);
            k.hoop(&b, 18.0, 1.6, 5.0);
            k.head(&b, 2.0, 5.0);
        }
        6 => {
            let b = Body::new((0.0, 2.0), &[(-20.0, 22.0), (4.0, 27.5), (26.0, 29.0), (31.0, 27.0)], 0.32).round();
            k.turned(&b, 4.4);
            straps(k, &b, -14.0, 24.0, 8);
            for a in [-1.0f32, -0.33, 0.33, 1.0] {
                let q = b.on(8.0, a);
                k.brick((q.0 - 5.0 * a.cos(), q.1 - 4.0), 10.0 * a.cos(), 8.0, 0.0, 0.0);
            }
            k.head(&b, 2.0, 3.0);
            spot(k, &b, 0.0, 0.0);
        }
        7 => {
            let b = Body::new((0.0, 0.0), &[(-21.0, 28.0), (-7.0, 34.5), (8.0, 34.0), (22.0, 25.0), (29.0, 16.0)], 0.30).round();
            let foot = Body::new((0.0, 0.0), &[(27.0, 21.0), (34.0, 24.0)], 0.28);
            k.turned(&foot, 3.4);
            k.turned(&b, 4.0);
            straps(k, &b, -15.0, 19.0, 9);
            k.head(&b, 2.0, 3.4);
            spot(k, &b, 7.0, -0.5);
        }
        8 => {
            // Cajon: a box to sit on, with its hole.
            k.brick((-26.0, -28.0), 43.0, 66.0, 13.0, 9.0);
            k.line(&[(-22.0, -24.0), (13.0, -24.0), (13.0, 34.0), (-22.0, 34.0), (-22.0, -24.0)], 1.6, g);
            k.oval((-4.5, 12.0), 10.0, 10.0, g);
            k.cut(
                span(PI * 1.05, PI * 1.95, 10).map(|a| (-4.5 + 8.4 * a.cos(), 12.0 + 8.4 * a.sin())),
                |t| 2.0 * (t * PI).sin(),
                clear(c, 0.4),
            );
            for i in 0..5 {
                let x = -20.0 + 6.2 * i as f32;
                k.area(&[(x, -20.0), (x + 6.0, -20.0), (x + 3.0, -10.0)], g);
            }
            // The wires behind the front shake with the stroke.
            let shake = 1.6 * k.hit.1;
            for i in 0..4 {
                let x = -13.0 + 5.7 * i as f32;
                k.line(&[(x - shake, -7.0), (x + shake, 0.0)], 1.2, clear(g, 0.8));
            }
        }
        9 => {
            let b = Body::new(
                (0.0, 0.0),
                &[(-34.0, 12.0), (-29.0, 8.0), (-20.0, 8.0), (-10.0, 21.0), (6.0, 32.0), (21.0, 29.0), (36.0, 14.0)],
                0.22,
            )
            .round();
            k.turned(&b, 4.0);
            k.band(&b, -18.0, 1.6, g);
            k.teeth(&b, 14.0, 23.0, 8);
            k.band(&b, 11.0, 1.5, g);
            k.band(&b, 26.0, 1.5, g);
            let hole = b.on(-3.0, 0.15);
            k.oval(hole, 6.6, 5.8, g);
            k.cut(span(PI, PI * 1.9, 9).map(|a| (hole.0 + 8.4 * a.cos(), hole.1 + 7.4 * a.sin())), |t| 1.4 * (t * PI).sin(), g);
            let rim = k.around(&b, -34.0, 13.5);
            k.area(&rim, c);
            let rim = k.around(&b, -34.0, 9.5);
            k.area(&rim, g);
        }
        10 => {
            for (x, y, turn) in [(17.0, -4.0, 20.0), (-15.0, 3.0, -16.0)] {
                let b = Body::new(
                    (x, y),
                    &[(-32.0, 2.0), (-29.0, 9.0), (-17.0, 14.5), (-5.0, 11.0), (2.0, 4.0), (8.0, 3.2), (34.0, 3.6)],
                    0.16,
                )
                .round()
                .lie(turn);
                k.cut(span(-31.0, 34.0, 20).map(|y| b.on(y, -FRAC_PI_2)), |_| 3.0, g);
                k.turned(&b, 3.8);
                k.band(&b, -11.0, 2.0, g);
                k.teeth(&b, -22.0, -14.0, 5);
                k.band(&b, 1.0, 1.6, g);
            }
        }
        11 => {
            k.frame((-2.0, -2.0), 36.0, 7.0, 10.0);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.39;
                k.jingle((-2.0 + 31.0 * a.cos(), -2.0 + 31.0 * a.sin()), a, 5.0);
            }
            for i in 0..8 {
                let (s, co) = (i as f32 / 8.0 * TAU).sin_cos();
                k.area(
                    &[
                        (-2.0 + co * 6.0, -2.0 + s * 6.0),
                        (-2.0 + co * 13.0 - s * 3.4, -2.0 + s * 13.0 + co * 3.4),
                        (-2.0 + co * 20.0, -2.0 + s * 20.0),
                        (-2.0 + co * 13.0 + s * 3.4, -2.0 + s * 13.0 - co * 3.4),
                    ],
                    clear(mark, 0.85),
                );
            }
        }
        12 => {
            for (x, y, turn) in [(-2.0, 4.0, 118.0), (2.0, -2.0, 55.0)] {
                let b = Body::new((x, y), &[(-38.0, 6.0), (38.0, 6.0)], 0.34).lie(turn);
                for a in [-FRAC_PI_2, FRAC_PI_2] {
                    k.cut(span(-38.0, 38.0, 4).map(|y| b.on(y, a)), |_| 5.0, g);
                }
                k.turned(&b, 5.0);
                k.band(&b, -29.0, 1.6, g);
                k.band(&b, 31.0, 1.6, g);
                let end = k.around(&b, -38.0, 6.0);
                k.area(&end, c);
                let end = k.around(&b, -38.0, 4.0);
                k.area(&end, g);
                let end = k.around(&b, -38.0, 2.0);
                k.area(&end, c);
            }
        }
        13 => {
            for (y, wide) in [(8.0, 27.0), (-24.0, 31.0)] {
                k.brick((-wide - 4.0, y), 2.0 * wide, 23.0, 9.0, 7.0);
                k.area(&[(-wide + 4.0, y + 8.0), (wide - 11.0, y + 8.0), (wide - 11.0, y + 13.0), (-wide + 4.0, y + 13.0)], g);
                k.line(&[(-wide + 5.0, y + 14.8), (wide - 11.0, y + 14.8)], 1.0, clear(g, 0.6));
                // The grain of the wood.
                for (dy, a, b) in [(3.4, 0.0, 0.7), (18.6, 0.25, 1.0)] {
                    let x = |t: f32| -wide + 1.0 + t * (2.0 * wide - 10.0);
                    k.cut(span(x(a), x(b), 9).map(|x| (x, y + dy + 0.8 * (x * 0.3).sin())), |t| 1.3 * (t * PI).sin(), g);
                }
            }
            k.stick((38.0, 24.0), (12.0, -34.0), 3.0, 3.0);
            k.knob((12.0, -34.0), 5.6);
        }
        14 => {
            k.line(&[(-17.0, -14.0), (-14.0, -29.0), (-4.0, -35.0), (8.0, -34.0), (17.0, -28.0), (19.0, -14.0)], 4.4, c);
            k.line(&[(-14.0, -14.0), (-12.0, -27.0), (-3.0, -33.0)], 1.2, g);
            for (x, y, s) in [(-17.0, 6.0, 1.0f32), (19.0, 1.0, 0.74)] {
                let b = Body::new((x, y), &[(-29.0 * s, 17.0 * s), (-10.0 * s, 13.0 * s), (22.0 * s, 4.0)], 0.34).lie(180.0);
                k.turned(&b, 4.0);
                k.band(&b, -15.0 * s, 1.8, g);
                k.band(&b, 6.0 * s, 1.6, g);
                let rim = k.around(&b, -29.0 * s, 17.0 * s + 1.0);
                k.area(&rim, c);
                let rim = k.around(&b, -29.0 * s, 17.0 * s - 1.4);
                k.area(&rim, g);
                k.cut(
                    span(-0.9, 0.9, 7).map(|a| b.put(11.0 * s * a.sin(), -29.0 * s - 2.2 * s * a.cos())),
                    |t| 1.6 * (t * PI).sin(),
                    clear(c, 0.5),
                );
            }
        }
        15 => {
            // Guiro: a gourd with its notches and the stick.
            let b = Body::new(
                (0.0, 4.0),
                &[(-39.0, 3.0), (-33.0, 9.0), (-16.0, 15.0), (6.0, 16.0), (24.0, 11.0), (34.0, 5.0), (41.0, 3.0)],
                0.22,
            )
            .round()
            .lie(97.0);
            k.turned(&b, 5.0);
            for y in span(-24.0, 18.0, 13) {
                k.cut(span(-1.15, 0.9, 9).map(|a| b.on(y, a)), |t| 2.2 * (t * PI).sin().sqrt(), g);
            }
            k.stick((-26.0, -34.0), (13.0, 8.0), 4.6, 2.6);
        }
        16 => {
            // Two hands that meet.
            let gap = 1.5 + 5.0 * (1.0 - k.hit.1);
            for s in [1.0f32, -1.0] {
                let x = |x: f32| s * (x + gap);
                let fingers = [(17.0f32, -17.0f32), (12.4, -27.0), (7.6, -31.0), (3.0, -26.0)];
                for (dx, top) in fingers {
                    k.limb(&[(x(dx * 0.86 + 1.6), 6.0), (x(dx + 0.6), top)], 6.0);
                }
                // Thumb, hand and arm are one piece.
                k.limb(&[(x(14.0), 21.0), (x(24.0), 9.0), (x(26.0), -3.0)], 6.4);
                k.area(&[(x(-0.4), 3.0), (x(19.6), 3.0), (x(21.0), 12.0), (x(17.0), 24.0), (x(5.0), 26.0), (x(-0.6), 14.0)], c);
                k.flesh(&[(x(9.0), 4.0), (x(11.0), 20.0), (x(15.0), 40.0)], 12.0, c);
                for (dx, top) in fingers {
                    // Creases of the joints, and what parts the fingers.
                    k.line(&[(x(dx - 1.4), top * 0.45), (x(dx + 2.4), top * 0.45 - 0.4)], 1.0, g);
                    k.line(&[(x(dx - 1.4), top * 0.72), (x(dx + 2.4), top * 0.72 - 0.4)], 1.0, g);
                }
                k.cut([(x(1.0), 9.0), (x(8.0), 8.0), (x(15.0), 4.0)].into_iter(), |t| 1.8 * (t * PI).sin(), g);
                k.cut([(x(1.0), 14.0), (x(8.0), 14.4), (x(14.0), 18.0)].into_iter(), |t| 1.8 * (t * PI).sin(), g);
                k.cut([(x(16.6), 8.0), (x(12.0), 13.0), (x(11.0), 22.0)].into_iter(), |t| 1.9 * (t * PI).sin(), g);
                k.area(&[(x(6.4), 29.0), (x(20.6), 26.4), (x(22.4), 33.4), (x(8.2), 36.0)], g);
                k.area(&[(x(7.0), 30.6), (x(20.4), 28.1), (x(21.6), 32.0), (x(8.0), 34.4)], c);
            }
        }
        17 => {
            let p = [(-20.0, 27.0), (30.0, 27.0), (0.0, -23.0), (-26.0, 20.0)];
            k.line(&[(0.0, -23.0), (3.0, -30.0), (0.0, -38.0), (-3.0, -30.0), (0.0, -23.0)], 1.4, c);
            for (a, b) in [(p[0], p[1]), (p[2], p[3]), (p[1], p[2])] {
                k.stick(a, b, 6.0, 6.0);
            }
            for q in [p[1], p[2]] {
                k.oval(q, 3.6, 3.6, c);
            }
            k.stick((-38.0, -16.0), (-8.0, 21.0), 3.2, 3.2);
            if k.hit.1 > 0.02 {
                let c = clear(c, k.hit.1);
                for r in [9.0, 14.0] {
                    k.cut(span(2.6, 5.4, 9).map(|a| (-8.0 + r * a.cos(), 20.0 + r * a.sin())), |t| 1.8 * (t * PI).sin(), c);
                }
            }
        }
        18 => {
            // Tupan: a large drum on a strap, a heavy stick for one side and a switch for the other.
            k.cut(span(PI * 1.02, PI * 1.98, 20).map(|a| (-2.0 + 27.0 * a.cos(), -12.0 + 28.0 * a.sin())), |_| 3.4, c);
            let b = Body::new((-2.0, 5.0), &[(-19.0, 31.0), (19.0, 31.0)], 0.30).lie(72.0);
            k.turned(&b, 4.2);
            k.rope(&b, -12.0, 13.0, 6, 2.0, g);
            k.hoop(&b, 13.0, 1.4, 5.0);
            k.head(&b, 2.0, 5.0);
            // The heavy one is bent at its end.
            k.stick((39.0, -30.0), (24.0, -7.0), 4.4, 5.0);
            k.stick((24.0, -7.0), (17.0, -6.0), 5.4, 6.4);
            k.stick((-39.0, -24.0), (-23.0, 24.0), 2.4, 1.4);
        }
        19 => {
            // Dhol: a barrel across the body, with a bent stick.
            k.cut(span(0.0, 1.0, 14).map(|t| (-24.0 + 46.0 * t, -14.0 - 24.0 * (t * PI).sin())), |_| 3.0, c);
            let b = Body::new((-2.0, 5.0), &[(-29.0, 21.0), (-12.0, 27.5), (10.0, 27.5), (29.0, 21.0)], 0.32).round().lie(82.0);
            k.turned(&b, 4.2);
            k.rope(&b, -21.0, 21.0, 6, 1.9, g);
            k.band(&b, 0.0, 3.6, g);
            k.band(&b, 0.0, 1.6, c);
            k.hoop(&b, 23.0, 1.6, 4.4);
            k.head(&b, 2.4, 4.4);
            let bend = [(40.0, -34.0), (36.0, -22.0), (31.0, -13.0), (30.0, -5.0), (34.0, 2.0)];
            k.cut(bend.into_iter(), |_| 6.8, g);
            k.cut(bend.into_iter(), |_| 3.6, c);
            // A tassel at the rope.
            k.line(&[(-14.0, 30.0), (-16.0, 38.0)], 3.2, c);
            k.area(&[(-18.0, 36.0), (-13.0, 36.0), (-11.0, 44.0), (-20.0, 44.0)], c);
        }
        20 => {
            // Taiko: a barrel on its stand, the skin held by nails.
            k.stick((-30.0, 40.0), (14.0, 8.0), 5.4, 5.4);
            k.stick((26.0, 40.0), (-18.0, 8.0), 5.4, 5.4);
            let b = Body::new((-4.0, 3.0), &[(-18.0, 27.0), (0.0, 33.0), (18.0, 27.0)], 0.66).round().lie(38.0);
            k.turned(&b, 4.0);
            nails(k, &b, -13.5, 12);
            let ringed = b.on(3.0, -0.25);
            k.cut(span(0.0, TAU, 16).map(|a| (ringed.0 + 5.0 * a.cos(), ringed.1 + 5.0 * a.sin())), |_| 1.8, g);
            k.head(&b, 0.6, 2.0);
            // Three drops that chase each other.
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU + 0.5;
                let t = b.tilt;
                let q = |r: f32, a: f32| b.put(r * a.sin(), -18.0 + t * r * a.cos());
                let o = q(8.4, a);
                k.oval(o, 4.4, 4.0, mark);
                k.cut(span(0.0, 1.0, 10).map(|u| q(10.4 + 2.6 * u, a + 0.25 + 1.45 * u)), |u| 5.4 * (1.0 - u), mark);
            }
            k.stick((-40.0, -34.0), (-6.0, -21.0), 4.6, 4.0);
        }
        21 => {
            // Timbales: two shells of metal on a stand, a bell between them.
            k.stick((0.0, 6.0), (0.0, 26.0), 4.0, 4.0);
            k.stick((0.0, 24.0), (-20.0, 41.0), 3.2, 3.2);
            k.stick((0.0, 24.0), (20.0, 41.0), 3.2, 3.2);
            for (x, y, r) in [(20.0, -3.0, 17.0), (-18.0, 0.0, 20.5)] {
                let b = Body::new((x, y), &[(-13.0, r), (15.0, r)], 0.28);
                k.turned(&b, 3.4);
                for a in [-1.15, -0.4, 0.4, 1.15] {
                    k.line(&[b.on(-8.0, a), b.on(11.0, a)], 3.0, g);
                    k.line(&[b.on(-9.0, a), b.on(10.0, a)], 1.3, c);
                }
                k.head(&b, 2.0, 4.0);
            }
            k.stick((-1.0, -14.0), (-1.0, -26.0), 2.4, 2.4);
            k.brick((-8.0, -39.0), 13.0, 13.0, 5.0, 3.0);
            k.stick((40.0, -36.0), (18.0, -17.0), 3.0, 2.4);
        }
        22 => {
            // Talking drum: the cords between the skins are pressed under the arm.
            let press = 2.6 * k.hit.1;
            let b = Body::new((-4.0, 1.0), &[(-31.0, 23.0), (-22.0, 17.0), (0.0, 8.0), (22.0, 17.0), (31.0, 23.0)], 0.28).round().lie(12.0);
            k.turned(&b, 5.0);
            for a in span(-1.5, 1.5, 10) {
                let wide = 23.0 * a.sin();
                let deep = 0.28 * 23.0 * a.cos();
                let mid = 0.80 - press * 0.05;
                let p = [b.put(wide, -30.0 + deep), b.put(wide * mid, deep), b.put(wide, 30.0 + deep)];
                k.line(&p, 3.0, g);
                k.line(&p, 1.5, c);
            }
            k.hoop(&b, 27.0, 1.6, 4.0);
            k.head(&b, 2.0, 4.4);
            // The hooked stick.
            let hook = [(38.0, 24.0), (30.0, -8.0), (27.0, -22.0), (22.0, -29.0), (13.0, -29.0)];
            k.cut(hook.into_iter(), |t| 7.4 - 1.0 * t, g);
            k.cut(hook.into_iter(), |t| 4.4 - 0.6 * t, c);
            k.oval((13.0, -29.0), 3.4, 2.4, c);
        }
        23 => {
            // Cuica: cut open, so that one sees the stick inside that is rubbed.
            let b = Body::new((0.0, 1.0), &[(-25.0, 25.0), (31.0, 25.0)], 0.26);
            k.turned(&b, 4.0);
            let open: Vec<Xy> = span(-0.86, 0.86, 9).map(|a| b.on(-12.0, a)).chain(span(0.86, -0.86, 9).map(|a| b.on(26.0, a))).collect();
            k.area(&open, g);
            k.cut(open.iter().copied().take(9), |_| 2.4, clear(c, 0.4));
            k.stick((0.0, -6.0), (0.0, 30.0), 4.0, 4.0);
            let slide = 6.0 * k.hit.0 - 2.0;
            for (i, x) in [-5.0f32, -1.0, 3.0].into_iter().enumerate() {
                k.limb(&[(14.0, 22.0 + slide + i as f32 * 3.0), (x, 13.0 + slide + i as f32 * 4.6)], 4.8);
            }
            for a in [-1.25, 1.25] {
                k.line(&[b.on(-18.0, a), b.on(26.0, a)], 3.0, g);
                k.line(&[b.on(-19.0, a), b.on(26.0, a)], 1.4, c);
            }
            k.head(&b, 2.4, 4.0);
            k.oval((0.0, -24.0), 3.0, 1.7, mark);
        }
        24 => {
            // Surdo: the large bass of the parade.
            let b = Body::new((-3.0, 2.0), &[(-24.0, 31.0), (30.0, 31.0)], 0.25);
            k.turned(&b, 4.0);
            for a in [-1.25, -0.75, -0.25, 0.25, 0.75, 1.25] {
                k.line(&[b.on(-19.0, a), b.on(24.0, a)], 3.6, g);
                k.line(&[b.on(-20.0, a), b.on(25.0, a)], 1.6, c);
                let q = b.on(2.0, a);
                k.oval(q, 2.8, 3.4, c);
            }
            k.hoop(&b, 25.0, 1.6, 4.4);
            k.head(&b, 2.4, 4.6);
            k.stick((41.0, -8.0), (16.0, -31.0), 3.0, 3.0);
            k.knob((14.0, -32.0), 8.0);
        }
        25 => {
            // Tamborim: as large as a hand, struck with a bundle of rods.
            k.frame((-8.0, 4.0), 27.0, 8.0, 4.0);
            for i in 0..6 {
                let (s, co) = (i as f32 / 6.0 * TAU + 0.5).sin_cos();
                k.oval((-8.0 + 25.0 * co, 4.0 + 25.0 * s), 2.0, 2.0, g);
            }
            k.oval((-8.0, 4.0), 6.0, 6.0, clear(mark, 0.85));
            k.oval((-8.0, 4.0), 3.6, 3.6, skin);
            for d in [-5.0f32, 0.0, 5.0] {
                let bend = [(35.0, -34.0), (18.0 + d * 0.5, -23.0 + d * 0.6), (-2.0 + d * 0.7, -8.0 + d)];
                k.cut(bend.into_iter(), |_| 4.4, g);
                k.cut(bend.into_iter(), |t| 2.4 - 0.6 * t, c);
            }
            k.stick((41.0, -38.0), (28.0, -30.0), 6.0, 5.0);
        }
        26 => {
            // Bodhran: a deep frame with nails, three spirals and the double stick.
            k.frame((-3.0, -2.0), 35.0, 9.0, 3.6);
            for i in 0..18 {
                let (s, co) = (i as f32 / 18.0 * TAU).sin_cos();
                k.oval((-3.0 + 33.2 * co, -2.0 + 33.2 * s), 1.0, 1.0, g);
            }
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU - FRAC_PI_2;
                let q = (-3.0 + 11.0 * a.cos(), -2.0 + 11.0 * a.sin());
                k.spiral(q, 9.4, a + 2.4, 1.6, 2.4, mark);
            }
            k.stick((38.0, -4.0), (10.0, 33.0), 4.0, 4.0);
            k.knob((38.0, -5.0), 4.6);
            k.knob((9.0, 34.0), 4.6);
        }
        27 => {
            // Castanets: two pairs of shells of hard wood on their cord.
            for (x, y, turn, wide) in [(-17.0, 4.0, -0.28f32, 1.0f32), (18.0, 2.0, 0.30, 1.0)] {
                let (s, co) = turn.sin_cos();
                let put = |u: f32, v: f32| (x + u * co - v * s, y + u * s + v * co);
                let shell = |r: f32, dx: f32, dy: f32| -> Vec<Xy> {
                    (0..30)
                        .map(|i| i as f32 / 30.0 * TAU)
                        .map(|a| {
                            let narrow = 1.0 - 0.30 * (-a.sin()).max(0.0).powi(2);
                            put(dx + r * wide * a.cos() * narrow, dy + r * 1.14 * a.sin())
                        })
                        .collect()
                };
                // The far shell stands open.
                let open = 5.5 - 4.0 * k.hit.1;
                let far = shell(17.0, open, 4.0 + open * 0.3);
                k.area(&far, between(c, g, 0.3));
                for i in 0..6 {
                    let a = -0.3 + 0.28 * i as f32;
                    k.line(&[put(open + 14.0 * a.cos(), 4.0 + 17.0 * a.sin()), put(open + 17.0 * a.cos(), 5.0 + 20.0 * a.sin())], 1.5, g);
                }
                let gap = shell(18.4, 0.0, 4.0);
                k.area(&gap, g);
                let near = shell(17.0, 0.0, 4.0);
                k.area(&near, c);
                // Hollowed out.
                let hollow = shell(11.0, 0.0, 7.0);
                k.area(&hollow, g);
                k.cut(span(0.35, 2.5, 12).map(|a| put(8.6 * a.cos(), 7.0 + 9.8 * a.sin())), |t| 2.4 * (t * PI).sin(), clear(c, 0.75));
                for u in [-5.0, 5.0] {
                    let q = put(u, -11.0);
                    k.oval(q, 1.6, 1.6, g);
                }
                k.line(&[put(-5.0, -11.0), put(-7.0, -24.0), put(0.0, -34.0), put(7.0, -24.0), put(5.0, -11.0)], 2.0, c);
                k.oval(put(0.0, -34.0), 2.8, 2.8, c);
            }
        }
        28 => {
            // Finger cymbals: two small plates that are about to touch.
            let near = 8.0 * k.hit.1;
            for (x, y, turn) in [(6.0, 19.0 - near * 0.4, 8.0), (-5.0, -10.0 + near, -14.0)] {
                let b = Body::new(
                    (x, y),
                    &[(-7.0, 2.0), (-6.4, 6.0), (-4.4, 9.4), (-1.6, 11.6), (-0.4, 13.4), (0.8, 21.0), (3.2, 32.0), (4.4, 32.0)],
                    0.36,
                )
                .lie(turn);
                let around = k.around(&b, 3.4, 34.0);
                k.area(&around, g);
                k.plain(&b);
                for r in [28.0, 23.5, 19.0] {
                    let l: Vec<Xy> = span(0.15, 1.5, 9).map(|a| b.put(r * a.sin(), 1.6 + 0.36 * r * a.cos())).collect();
                    k.cut(l.iter().copied(), |t| 1.8 * (t * PI).sin(), g);
                    let l: Vec<Xy> = span(-1.45, -0.7, 7).map(|a| b.put(r * a.sin(), 1.6 + 0.36 * r * a.cos())).collect();
                    k.cut(l.iter().copied(), |t| 1.0 * (t * PI).sin(), g);
                }
                k.cut(span(-1.4, 1.4, 11).map(|a| b.on(-3.0, a)), |t| 1.6 * (t * PI).sin(), g);
                // The loop for the finger.
                let l = [(-3.0, -9.0), (-7.0, -17.0), (0.0, -22.0), (7.0, -17.0), (3.0, -9.0)].map(|q| b.put(q.0, q.1));
                k.cut(l.iter().copied(), |_| 2.4, c);
            }
        }
        29 => {
            // Janggu: an hourglass with skins that are much wider than the body.
            let b = Body::new((-2.0, 2.0), &[(-31.0, 22.0), (-20.0, 20.0), (-6.0, 8.0), (6.0, 8.0), (20.0, 20.0), (31.0, 22.0)], 0.30)
                .round()
                .lie(84.0);
            k.turned(&b, 4.0);
            k.band(&b, -14.0, 1.6, g);
            k.band(&b, 14.0, 1.6, g);
            let edge = |y: f32, a: f32| b.put(28.0 * a.sin(), y + 0.30 * 28.0 * a.cos());
            let cord: Vec<Xy> = span(-1.45, 1.45, 13).enumerate().map(|(i, a)| edge(if i % 2 == 0 { -29.0 } else { 27.0 }, a)).collect();
            for q in cord.windows(2) {
                k.line(q, 3.0, g);
                k.line(q, 1.5, c);
            }
            k.hoop(&b, 27.0, 6.4, 3.4);
            k.head(&b, 7.0, 3.6);
            k.stick((41.0, -37.0), (24.0, -2.0), 2.6, 2.0);
        }
        30 => {
            // Mridangam: a barrel with a wide and a narrow end, tightened with straps.
            let b =
                Body::new((-2.0, 3.0), &[(-33.0, 16.0), (-14.0, 23.5), (6.0, 26.5), (20.0, 24.5), (33.0, 19.0)], 0.36).round().lie(80.0);
            k.turned(&b, 4.2);
            straps(k, &b, -26.0, 28.0, 9);
            for a in [-0.9f32, -0.2, 0.5] {
                let q = b.on(-12.0, a);
                k.oval(q, 5.4, 3.6, g);
                k.oval(q, 4.2, 2.5, c);
            }
            k.hoop(&b, 28.0, 1.6, 4.0);
            k.head(&b, 2.4, 4.0);
            spot(k, &b, 0.0, 0.0);
        }
        31 => {
            // Riq: a small frame with five double pairs of plates and an inlay.
            k.frame((-2.0, -2.0), 35.0, 9.0, 11.0);
            for i in 0..10 {
                let a = i as f32 / 10.0 * TAU + TAU / 20.0 - FRAC_PI_2;
                let q = (-2.0 + 30.0 * a.cos(), -2.0 + 30.0 * a.sin());
                if i % 2 == 0 {
                    for d in [-0.13, 0.13] {
                        k.jingle((-2.0 + 30.0 * (a + d).cos(), -2.0 + 30.0 * (a + d).sin()), a + d, 3.0);
                    }
                } else {
                    let (s, co) = a.sin_cos();
                    for u in [-4.4f32, 0.0, 4.4] {
                        let o = (q.0 - s * u, q.1 + co * u);
                        k.area(
                            &[
                                (o.0 + co * 3.4, o.1 + s * 3.4),
                                (o.0 - s * 2.2, o.1 + co * 2.2),
                                (o.0 - co * 3.4, o.1 - s * 3.4),
                                (o.0 + s * 2.2, o.1 - co * 2.2),
                            ],
                            g,
                        );
                    }
                }
            }
            for i in 0..12 {
                let (s, co) = (i as f32 / 12.0 * TAU).sin_cos();
                k.area(
                    &[
                        (-2.0 + co * 17.0, -2.0 + s * 17.0),
                        (-2.0 + co * 11.0 - s * 2.2, -2.0 + s * 11.0 + co * 2.2),
                        (-2.0 + co * 11.0 + s * 2.2, -2.0 + s * 11.0 - co * 2.2),
                    ],
                    clear(mark, 0.85),
                );
            }
            k.cut(
                (0..=30).map(|i| i as f32 / 30.0 * TAU).map(|a| (-2.0 + 7.0 * a.cos(), -2.0 + 7.0 * a.sin())),
                |_| 1.8,
                clear(mark, 0.85),
            );
        }
        32 => {
            // Finger snap: the middle finger falls from the thumb onto the ball of the hand.
            let fall = 7.0 * k.hit.1;
            k.limb(&[(17.0, 8.0), (23.0, -4.0), (16.0, -11.0)], 7.6);
            k.limb(&[(12.0, 6.0), (17.0, -12.0), (8.0, -18.0)], 8.0);
            k.limb(&[(4.0, 8.0), (6.0, -18.0 + fall * 0.4), (-11.0, -23.0 + fall)], 8.4);
            k.limb(&[(-3.0, 8.0), (-12.0, -20.0), (-16.0, -38.0)], 8.4);
            k.area(&[(-8.0, 8.0), (3.0, 1.0), (19.0, 4.0), (22.0, 14.0), (18.0, 28.0), (4.0, 28.0), (-6.0, 18.0)], c);
            k.flesh(&[(9.0, 18.0), (12.0, 44.0)], 16.0, c);
            k.limb(&[(6.0, 19.0), (-10.0, 8.0), (-17.0, -11.0 + fall * 0.3)], 9.0);
            k.flesh(&[(3.0, 17.0), (9.0, 21.0)], 10.0, c);
            // Creases, the nail of the thumb and the cuff.
            for (a, b) in
                [((-16.2, -24.0), (-9.6, -25.4)), ((2.2, -11.0), (9.0, -11.0)), ((13.0, -7.0), (18.6, -5.4)), ((-14.6, 1.0), (-8.6, -1.0))]
            {
                k.line(&[a, b], 1.2, g);
            }
            k.cut([(14.0, 6.0), (17.0, 14.0), (14.0, 24.0)].into_iter(), |t| 2.0 * (t * PI).sin(), g);
            k.cut([(18.0, 8.0), (20.0, 14.0), (17.4, 22.0)].into_iter(), |t| 2.0 * (t * PI).sin(), g);
            k.area(&[(0.6, 32.0), (20.6, 29.6), (22.0, 38.0), (2.0, 40.4)], g);
            k.area(&[(1.0, 33.6), (20.6, 31.2), (21.6, 36.4), (2.0, 38.8)], c);
            for i in 0..5 {
                let (s, co) = (PI * (0.86 + 0.13 * i as f32)).sin_cos();
                let far = 11.0 + 5.0 * k.hit.1 + 2.0 * (i % 2) as f32;
                k.line(&[(-26.0 + co * 4.0, -15.0 + s * 4.0), (-26.0 + co * far, -15.0 + s * far)], 2.2, c);
            }
        }
        33 => {
            // Stomp: a boot on boards.
            for i in 0..4 {
                let y = 31.0 + 4.6 * i as f32;
                k.line(&[(-42.0 - i as f32, y), (42.0 + i as f32, y)], 1.4, clear(c, 0.75));
            }
            for (x, y) in [(-26.0, 31.0), (8.0, 35.6), (-8.0, 40.2), (30.0, 31.0)] {
                k.line(&[(x, y), (x - 1.6, y + 4.6)], 1.4, clear(c, 0.75));
            }
            let up = 5.0 * (1.0 - k.hit.1);
            let y = |y: f32| y - up;
            let b = Body::new((-9.0, -up), &[(-37.0, 14.5), (-20.0, 13.0), (0.0, 12.0), (12.0, 13.0)], 0.22).round();
            // The foot, then the shaft, then the sole.
            k.area(
                &[(-21.0, y(8.0)), (2.0, y(2.0)), (13.0, y(9.0)), (26.0, y(12.0)), (33.0, y(17.0)), (34.0, y(24.0)), (-22.0, y(24.0))],
                c,
            );
            k.turned(&b, 4.2);
            for i in 0..4 {
                let q = 3.0 * i as f32;
                k.cut([(6.0 + q, y(15.0 - i as f32)), (15.0 + q * 1.6, y(20.0)), (30.0, y(21.4))].into_iter(), |t| 1.5 * (t * PI).sin(), g);
            }
            k.area(&[(-22.0, y(25.4)), (35.0, y(25.4)), (35.0, y(30.0)), (2.0, y(30.0)), (-22.0, y(30.0))], c);
            k.area(&[(-22.0, y(28.0)), (-4.0, y(28.0)), (-5.0, y(35.0)), (-22.0, y(35.0))], c);
            for i in 0..4 {
                let q = -20.0 + 8.0 * i as f32;
                k.line(&[(-3.0, y(q)), (4.0, y(q + 3.0))], 1.8, g);
                k.line(&[(4.0, y(q)), (-3.0, y(q + 3.0))], 1.8, g);
            }
            k.band(&b, -31.0, 1.6, g);
            let rim = k.around(&b, -37.0, 14.5);
            k.area(&rim, c);
            let rim = k.around(&b, -37.0, 11.5);
            k.area(&rim, g);
            for (s, x) in [(-1.0f32, -28.0f32), (1.0, 41.0)] {
                for i in 0..3 {
                    let q = i as f32;
                    let far = 5.0 + 6.0 * k.hit.1;
                    k.line(
                        &[(x + s * q, 27.0 - 5.0 * q), (x + s * (q + far * (1.0 - 0.25 * q)), 25.0 - 7.0 * q - far * 0.5)],
                        2.0,
                        clear(c, 0.35 + 0.65 * k.hit.1),
                    );
                }
            }
        }
        34 => {
            // Shekere: a gourd in a net of beads.
            let b = Body::new(
                (0.0, 0.0),
                &[(-38.0, 8.0), (-28.0, 6.0), (-17.0, 7.5), (-6.0, 19.0), (10.0, 30.0), (24.0, 27.0), (37.0, 12.0)],
                0.22,
            )
            .round();
            k.turned(&b, 5.0);
            k.band(&b, -20.0, 2.0, g);
            let rows = [-14.0f32, -5.0, 4.0, 13.0, 22.0, 30.0];
            let shake = 1.4 * k.hit.1;
            let n = 7;
            let at = |j: usize, i: usize| {
                let a = -1.42 + 2.84 * (i as f32 + 0.5 * (j % 2) as f32) / (n as f32 - 0.5);
                b.on(rows[j] + shake * ((i + j) % 2) as f32, a.min(1.42))
            };
            for j in 0..rows.len() - 1 {
                for i in 0..n {
                    let o = at(j, i);
                    let next = if j % 2 == 0 { [i.checked_sub(1), Some(i)] } else { [Some(i), Some(i + 1)] };
                    for q in next.into_iter().flatten().filter(|q| *q < n) {
                        k.line(&[o, at(j + 1, q)], 1.2, g);
                    }
                }
            }
            for j in 0..rows.len() {
                for i in 0..n {
                    let q = at(j, i);
                    k.oval(q, 3.0, 3.0, g);
                    k.oval(q, 1.9, 1.9, c);
                }
            }
            let rim = k.around(&b, -38.0, 9.0);
            k.area(&rim, c);
            let rim = k.around(&b, -38.0, 6.4);
            k.area(&rim, g);
        }
        35 => {
            // Shime daiko: small and very tight, the ropes go from skin to skin.
            k.stick((-25.0, 41.0), (-14.0, 14.0), 4.4, 4.4);
            k.stick((29.0, 41.0), (16.0, 14.0), 4.4, 4.4);
            k.line(&[(-22.0, 33.0), (24.0, 33.0)], 3.0, c);
            let b = Body::new((0.0, 3.0), &[(-14.0, 22.0), (0.0, 25.0), (14.0, 22.0)], 0.40).round().lie(14.0);
            k.turned(&b, 4.0);
            let edge = |y: f32, a: f32| b.put(33.0 * a.sin(), y + 0.40 * 33.0 * a.cos());
            let cord: Vec<Xy> = span(-1.5, 1.5, 17).enumerate().map(|(i, a)| edge(if i % 2 == 0 { -14.0 } else { 14.0 }, a)).collect();
            for q in cord.windows(2) {
                k.line(q, 4.4, g);
                k.line(q, 2.6, c);
            }
            // The rope around the middle that pulls them together.
            let belt = |d: f32| span(-1.5, 1.5, 15).map(move |a| (31.0 * a.sin(), d + 12.4 * a.cos()));
            for (d, w, c) in [(0.0, 7.0, g), (-1.8, 2.4, c), (1.8, 2.4, c)] {
                let l: Vec<Xy> = belt(d).map(|q| b.put(q.0, q.1)).collect();
                k.cut(l.iter().copied(), |_| w, c);
            }
            k.hoop(&b, 13.0, 11.0, 3.4);
            k.head(&b, 12.0, 4.0);
            let mid = k.around(&b, -14.0, 9.0);
            k.area(&mid, clear(mark, 0.85));
            k.stick((41.0, -36.0), (10.0, -18.0), 4.2, 3.2);
            k.stick((-41.0, -34.0), (-9.0, -19.0), 4.2, 3.2);
        }
        _ => {}
    }
}

/// Straps from one end to the other, a little to and fro.
fn straps(k: &mut Knife, b: &Body, y0: f32, y1: f32, n: usize) {
    let g = k.g;
    let all: Vec<f32> = span(-1.45, 1.45, 2 * n + 1).collect();
    for (i, w) in all.windows(2).enumerate() {
        let (a, e) = if i % 2 == 0 { (w[0], w[1]) } else { (w[1], w[0]) };
        let l: Vec<Xy> = span(0.0, 1.0, 5).map(|t| b.on(y0 + (y1 - y0) * t, a + (e - a) * t)).collect();
        k.cut(l.iter().copied(), |_| 1.5, g);
    }
}

fn nails(k: &mut Knife, b: &Body, y: f32, n: usize) {
    let g = k.g;
    for a in span(-1.4, 1.4, n) {
        let q = b.on(y, a);
        k.oval(q, 1.7, 1.7, g);
    }
}

/// The dark paste in the middle of a skin.
fn spot(k: &mut Knife, b: &Body, dx: f32, dy: f32) {
    let (mark, skin) = (k.mark, k.skin);
    let r = b.r(b.top()) * 0.46;
    for (r, c) in [(r, mark), (r - 1.4, skin), (r - 2.2, mark)] {
        let l: Vec<Xy> = k.around(b, b.top(), r).into_iter().map(|q| (q.0 + dx, q.1 + dy)).collect();
        k.area(&l, c);
    }
}

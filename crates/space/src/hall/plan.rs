//! The architect's drawing: every space in one-point perspective, to scale, with a person in it.

use super::first::Shape;
use super::kinds::Sight;
use wright_core::face::*;
use wright_dsp::Rng;

pub const RED: Color32 = rgb(0xb5452c);
pub const BLUE: Color32 = rgb(0x2d6a8c);
const WASH: Color32 = rgb(0xc9a877);

type Pt = (f32, f32);

/// A pinhole camera that looks into a box of `w` by `h` by `d` metres.
#[derive(Clone, Copy)]
struct Eye {
    x: f32,
    y: f32,
    scale: f32,
    /// Distance of the camera from the open front.
    back: f32,
    high: f32,
}

impl Eye {
    /// Across from the middle, up from the floor, along from the front.
    fn at(&self, x: f32, y: f32, z: f32) -> Pt {
        let s = self.scale * self.back / (self.back + z).max(0.05);
        (self.x + x * s, self.y - (y - self.high) * s)
    }
}

pub struct Sheet {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

struct Pen<'a, 'b> {
    pn: &'a Panel<'b>,
    e: Eye,
    ink: Color32,
}

impl Pen<'_, '_> {
    fn line(&self, a: [f32; 3], b: [f32; 3], w: f32, alpha: f32) {
        self.pn.line(self.e.at(a[0], a[1], a[2]), self.e.at(b[0], b[1], b[2]), w, clear(self.ink, alpha));
    }
    fn path(&self, points: &[[f32; 3]], w: f32, alpha: f32) {
        let q: Vec<Pt> = points.iter().map(|p| self.e.at(p[0], p[1], p[2])).collect();
        self.pn.path(&q, w, clear(self.ink, alpha));
    }
    fn face(&self, points: &[[f32; 3]], c: Color32) {
        let q: Vec<Pt> = points.iter().map(|p| self.e.at(p[0], p[1], p[2])).collect();
        self.pn.shape(&q, c);
    }
    /// An arch across the room: springs at `y0`, rises by `r`; `sharp` makes it gothic.
    fn arch(&self, x0: f32, x1: f32, y0: f32, r: f32, z: f32, sharp: bool, w: f32, alpha: f32) {
        self.path(&bow(x0, x1, y0, r, sharp).map(|(x, y)| [x, y, z]), w, alpha);
    }
    /// The same along a side wall.
    fn side_arch(&self, x: f32, z0: f32, z1: f32, y0: f32, r: f32, sharp: bool, w: f32, alpha: f32) {
        self.path(&bow(z0, z1, y0, r, sharp).map(|(z, y)| [x, y, z]), w, alpha);
    }
}

fn bow(a: f32, b: f32, y0: f32, r: f32, sharp: bool) -> [(f32, f32); 17] {
    std::array::from_fn(|k| {
        let t = k as f32 / 16.0;
        let x = a + (b - a) * t;
        let u = (2.0 * t - 1.0).abs();
        let y = if sharp { ((4.0 - (1.0 + u).powi(2)).max(0.0) / 3.0).sqrt() } else { (1.0 - u * u).max(0.0).sqrt() };
        (x, y0 + r * y)
    })
}

/// Draws the space. `level` is how loud the echo is now, `time` runs in seconds.
pub fn draw(pn: &Panel, at: &Sheet, sight: Sight, shape: &Shape, level: f32, build: f32, rays: bool) {
    let ink = pn.th.ink;
    let Sheet { x, y, w, h } = *at;
    let (rw, rh, rd) = (shape.wide, shape.high, shape.deep);
    let back = 0.75 * rw.max(rh * 1.5);
    let scale = (w * 0.86 / rw).min(h * 0.80 / rh);
    let high = rh * 0.42;
    let e = Eye { x: x + w * 0.5, y: y + h * 0.50 + rh * scale * 0.08, scale, back, high };
    let p = Pen { pn, e, ink };
    let hw = rw / 2.0;
    let box_like = matches!(
        sight,
        Sight::Room
            | Sight::Stage
            | Sight::Tiles
            | Sight::Hall
            | Sight::Opera
            | Sight::Church
            | Sight::Cathedral
            | Sight::Booth
            | Sight::Chance
    );
    if box_like {
        // Walls get a thin wash, darker to the back.
        p.face(&[[-hw, 0.0, 0.0], [hw, 0.0, 0.0], [hw, 0.0, rd], [-hw, 0.0, rd]], clear(WASH, 0.34));
        p.face(&[[-hw, 0.0, 0.0], [-hw, 0.0, rd], [-hw, rh, rd], [-hw, rh, 0.0]], clear(WASH, 0.17));
        p.face(&[[hw, 0.0, 0.0], [hw, 0.0, rd], [hw, rh, rd], [hw, rh, 0.0]], clear(WASH, 0.24));
        if !matches!(sight, Sight::Church | Sight::Cathedral) {
            p.face(&[[-hw, rh, 0.0], [hw, rh, 0.0], [hw, rh, rd], [-hw, rh, rd]], clear(WASH, 0.10));
        }
        p.face(&[[-hw, 0.0, rd], [hw, 0.0, rd], [hw, rh, rd], [-hw, rh, rd]], clear(WASH, 0.30));
        for (sx, sy) in [(-hw, 0.0), (hw, 0.0), (-hw, rh), (hw, rh)] {
            p.line([sx, sy, 0.0], [sx, sy, rd], 1.2, 0.85);
        }
        for z in [0.0, rd] {
            p.path(&[[-hw, 0.0, z], [hw, 0.0, z], [hw, rh, z], [-hw, rh, z], [-hw, 0.0, z]], if z == 0.0 { 1.9 } else { 1.1 }, 0.9);
        }
    }
    let boards = |across: usize, alpha: f32| {
        for k in 1..across {
            let bx = -hw + rw * k as f32 / across as f32;
            p.line([bx, 0.0, 0.0], [bx, 0.0, rd], 0.7, alpha);
        }
    };
    let rows = |n: usize, alpha: f32| {
        for k in 1..n {
            // Rows look even in perspective if they are drawn denser at the back.
            let z = rd * k as f32 / n as f32;
            p.line([-hw, 0.0, z], [hw, 0.0, z], 0.7, alpha);
        }
    };
    match sight {
        Sight::Room => {
            boards(14, 0.25);
            // Window on the right, door at the back, a carpet.
            for (a, b) in [(0.22, 0.42), (0.52, 0.72)] {
                let (z0, z1) = (rd * a, rd * b);
                p.face(&[[hw, rh * 0.35, z0], [hw, rh * 0.35, z1], [hw, rh * 0.82, z1], [hw, rh * 0.82, z0]], clear(BLUE, 0.16));
                p.path(
                    &[[hw, rh * 0.35, z0], [hw, rh * 0.35, z1], [hw, rh * 0.82, z1], [hw, rh * 0.82, z0], [hw, rh * 0.35, z0]],
                    1.1,
                    0.8,
                );
                p.line([hw, rh * 0.35, (z0 + z1) / 2.0], [hw, rh * 0.82, (z0 + z1) / 2.0], 0.7, 0.6);
                p.line([hw, rh * 0.6, z0], [hw, rh * 0.6, z1], 0.7, 0.6);
            }
            let (dx, dh) = (-hw * 0.55, 2.05f32.min(rh * 0.82));
            p.path(&[[dx, 0.0, rd], [dx, dh, rd], [dx + 0.85, dh, rd], [dx + 0.85, 0.0, rd]], 1.1, 0.85);
            p.face(
                &[[-hw * 0.5, 0.0, rd * 0.25], [hw * 0.45, 0.0, rd * 0.25], [hw * 0.45, 0.0, rd * 0.75], [-hw * 0.5, 0.0, rd * 0.75]],
                clear(RED, 0.13),
            );
            p.path(
                &[
                    [-hw * 0.5, 0.0, rd * 0.25],
                    [hw * 0.45, 0.0, rd * 0.25],
                    [hw * 0.45, 0.0, rd * 0.75],
                    [-hw * 0.5, 0.0, rd * 0.75],
                    [-hw * 0.5, 0.0, rd * 0.25],
                ],
                0.9,
                0.5,
            );
        }
        Sight::Stage => {
            boards(26, 0.3);
            for k in 0..14 {
                let z = rd * (k as f32 / 14.0).powf(1.0);
                for sx in [-hw, hw] {
                    p.line([sx, 0.0, z], [sx, rh, z], 0.7, 0.35);
                }
            }
            for k in 1..6 {
                let z = rd * k as f32 / 6.0;
                p.path(&[[-hw, rh, z], [-hw * 0.5, rh * 0.9, z], [hw * 0.5, rh * 0.9, z], [hw, rh, z]], 1.8, 0.6);
            }
            for k in 1..11 {
                let bx = -hw + rw * k as f32 / 11.0;
                p.line([bx, 0.0, rd], [bx, rh, rd], 0.6, 0.35);
            }
        }
        Sight::Tiles => {
            let step = (rw / 9.0).max(0.3);
            boards(9, 0.4);
            rows((rd / step) as usize, 0.4);
            let high = (rh / step) as usize;
            for k in 1..=high {
                let ty = k as f32 * step;
                if ty < rh {
                    for sx in [-hw, hw] {
                        p.line([sx, ty, 0.0], [sx, ty, rd], 0.6, 0.28);
                    }
                    p.line([-hw, ty, rd], [hw, ty, rd], 0.6, 0.35);
                }
            }
            for k in 1..(rd / step) as usize {
                let z = k as f32 * step;
                for sx in [-hw, hw] {
                    p.line([sx, 0.0, z], [sx, rh, z], 0.6, 0.28);
                }
            }
            for k in 1..9 {
                let bx = -hw + rw * k as f32 / 9.0;
                p.line([bx, 0.0, rd], [bx, rh, rd], 0.6, 0.35);
            }
        }
        Sight::Hall => {
            // Stage and organ at the back, seats in front, balconies along the sides.
            let sz = rd * 0.74;
            let sh = rh * 0.06;
            p.face(&[[-hw * 0.8, sh, sz], [hw * 0.8, sh, sz], [hw * 0.8, sh, rd], [-hw * 0.8, sh, rd]], clear(WASH, 0.5));
            p.path(&[[-hw * 0.8, 0.0, sz], [-hw * 0.8, sh, sz], [hw * 0.8, sh, sz], [hw * 0.8, 0.0, sz]], 1.2, 0.85);
            for k in 0..23 {
                let t = k as f32 / 22.0;
                let bx = (t - 0.5) * rw * 0.62;
                let top = rh * (0.42 + 0.36 * (1.0 - (2.0 * t - 1.0).powi(2)) + if k % 2 == 0 { 0.03 } else { 0.0 });
                p.line([bx, rh * 0.24, rd], [bx, top, rd], 1.6, 0.55);
            }
            for level in [0.33, 0.62] {
                for s in [-1.0, 1.0] {
                    let (a, b) = (s * hw, s * hw * 0.80);
                    let by = rh * level;
                    p.face(&[[b, by, 0.0], [b, by, sz], [b, by + rh * 0.055, sz], [b, by + rh * 0.055, 0.0]], clear(WASH, 0.6));
                    p.path(&[[b, by + rh * 0.055, 0.0], [b, by + rh * 0.055, sz], [a, by + rh * 0.055, sz]], 1.0, 0.8);
                    p.path(&[[b, by, 0.0], [b, by, sz], [a, by, sz]], 1.0, 0.8);
                }
            }
            for k in 0..15 {
                let z = sz * (0.05 + 0.86 * k as f32 / 15.0);
                for s in [-1.0, 1.0] {
                    p.line([s * hw * 0.08, rh * 0.03, z], [s * hw * 0.74, rh * 0.03, z], 1.3, 0.45);
                }
            }
            for k in 1..8 {
                let z = rd * k as f32 / 8.0;
                p.line([-hw, rh, z], [hw, rh, z], 0.7, 0.4);
            }
            for k in 1..6 {
                let bx = -hw + rw * k as f32 / 6.0;
                p.line([bx, rh, 0.0], [bx, rh, rd], 0.7, 0.4);
            }
        }
        Sight::Opera => {
            // Tiers of boxes, and a curtain.
            for tier in 0..4 {
                let by = rh * (0.10 + 0.19 * tier as f32);
                for s in [-1.0, 1.0] {
                    p.line([s * hw * 0.92, by, 0.0], [s * hw * 0.92, by, rd], 1.4, 0.75);
                    for k in 0..9 {
                        let (z0, z1) = (rd * (k as f32 + 0.12) / 9.0, rd * (k as f32 + 0.88) / 9.0);
                        p.side_arch(s * hw * 0.92, z0, z1, by + rh * 0.09, rh * 0.06, false, 0.9, 0.7);
                        p.line([s * hw * 0.92, by, z0], [s * hw * 0.92, by + rh * 0.09, z0], 0.8, 0.6);
                    }
                }
            }
            for k in 0..19 {
                let t = k as f32 / 18.0 * 2.0 - 1.0;
                let sway = 0.03 * (k as f32 * 1.9).sin();
                p.line([t * hw * 0.66, rh * 0.06, rd], [(t * 0.98 + sway) * hw * 0.66, rh * 0.68, rd], 2.6, 0.0);
                pn.line(
                    p.e.at(t * hw * 0.66, rh * 0.06, rd),
                    p.e.at((t + sway) * hw * 0.66, rh * 0.68, rd),
                    3.0,
                    clear(RED, 0.32 + 0.2 * (k as f32 * 2.3).sin()),
                );
            }
            p.arch(-hw * 0.7, hw * 0.7, rh * 0.62, rh * 0.18, rd, false, 1.6, 0.9);
            for z in [0.2, 0.32, 0.44, 0.56, 0.68] {
                p.path(&bow(-hw * 0.7, hw * 0.7, 0.0, rd * 0.05, false).map(|(x, q)| [x, rh * 0.03, rd * z + q]), 1.2, 0.45);
            }
        }
        Sight::Church | Sight::Cathedral => {
            let sharp = sight == Sight::Cathedral;
            let spring = rh * if sharp { 0.55 } else { 0.60 };
            let rise = rh - spring;
            let bays = if sharp { 9 } else { 6 };
            let aisle = hw * 0.56;
            for k in 0..=bays {
                let z = rd * k as f32 / bays as f32;
                let fade = 1.0 - 0.45 * k as f32 / bays as f32;
                p.arch(-aisle, aisle, spring, rise, z, sharp, 1.3, 0.8 * fade);
                for s in [-1.0, 1.0] {
                    // Bundled columns.
                    let cw = rw * 0.012;
                    for o in [-cw, 0.0, cw] {
                        p.line([s * aisle + o, 0.0, z], [s * aisle + o, spring, z], 1.0, 0.75 * fade);
                    }
                    p.line([s * aisle - 2.0 * cw, spring, z], [s * aisle + 2.0 * cw, spring, z], 1.5, 0.8 * fade);
                    if k < bays {
                        let z1 = rd * (k + 1) as f32 / bays as f32;
                        p.side_arch(s * aisle, z, z1, spring * 0.62, spring * 0.26, sharp, 1.0, 0.7 * fade);
                        let (a, b) = (z + (z1 - z) * 0.3, z + (z1 - z) * 0.7);
                        p.path(&[[s * hw, rh * 0.26, a], [s * hw, rh * 0.46, a]], 0.8, 0.6 * fade);
                        p.side_arch(s * hw, a, b, rh * 0.46, rh * 0.06, sharp, 0.8, 0.6 * fade);
                        p.path(&[[s * hw, rh * 0.46, b], [s * hw, rh * 0.26, b], [s * hw, rh * 0.26, a]], 0.8, 0.6 * fade);
                        if sharp {
                            // Ribs of the vault cross in every bay.
                            let top = [0.0, rh, (z + z1) / 2.0];
                            for q in [z, z1] {
                                p.path(
                                    &[[s * aisle, spring, q], [s * aisle * 0.62, spring + rise * 0.66, q + (top[2] - q) * 0.4], top],
                                    0.7,
                                    0.45 * fade,
                                );
                            }
                        }
                    }
                }
            }
            if sharp {
                p.line([0.0, rh, 0.0], [0.0, rh, rd], 0.9, 0.6);
            }
            // The rose above the altar.
            let c = p.e.at(0.0, rh * 0.62, rd);
            let r = (p.e.at(aisle * 0.5, 0.0, rd).0 - c.0).abs();
            pn.circle(c.0, c.1, r, clear(BLUE, 0.22));
            pn.ring(c.0, c.1, r, 1.2, clear(ink, 0.8));
            pn.ring(c.0, c.1, r * 0.4, 0.9, clear(ink, 0.7));
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                pn.line((c.0 + r * 0.4 * a.cos(), c.1 + r * 0.4 * a.sin()), (c.0 + r * a.cos(), c.1 + r * a.sin()), 0.8, clear(ink, 0.7));
            }
            for k in 0..16 {
                let z = rd * (0.05 + 0.7 * k as f32 / 16.0);
                for s in [-1.0, 1.0] {
                    p.line([s * hw * 0.07, 0.4, z], [s * hw * 0.46, 0.4, z], 1.4, 0.4);
                }
            }
        }
        Sight::Arena => {
            p.face(&[[-hw, 0.0, 0.0], [hw, 0.0, 0.0], [hw, 0.0, rd], [-hw, 0.0, rd]], clear(WASH, 0.2));
            for ring in 0..9 {
                let t = ring as f32 / 8.0;
                let (a, b) = (hw * (0.42 + 0.58 * t), rd * (0.22 + 0.27 * t));
                let y = rh * 0.62 * t.powf(1.3);
                let q: Vec<[f32; 3]> = (0..=48)
                    .map(|k| {
                        let g = k as f32 / 48.0 * std::f32::consts::PI;
                        [a * g.cos(), y, rd * 0.5 + b * g.sin()]
                    })
                    .collect();
                p.path(&q, if ring == 0 { 1.6 } else { 1.0 }, 0.75);
                let q: Vec<[f32; 3]> = (0..=12)
                    .flat_map(|k| {
                        let g = std::f32::consts::PI * (1.0 + 0.11 * k as f32 / 12.0);
                        [[a * g.cos(), y, rd * 0.5 + b * g.sin()]]
                    })
                    .collect();
                p.path(&q, 0.9, 0.6);
                let q: Vec<[f32; 3]> = q.iter().map(|v| [-v[0], v[1], v[2]]).collect();
                p.path(&q, 0.9, 0.6);
            }
            for k in 0..=16 {
                let g = k as f32 / 16.0 * std::f32::consts::PI;
                p.line(
                    [hw * 0.42 * g.cos(), 0.0, rd * (0.5 + 0.22 * g.sin())],
                    [hw * g.cos(), rh * 0.62, rd * (0.5 + 0.49 * g.sin())],
                    0.7,
                    0.45,
                );
            }
            // The roof is a net of ropes.
            for k in 0..=10 {
                let g = k as f32 / 10.0 * std::f32::consts::PI;
                p.line([hw * g.cos(), rh * 0.66, rd * (0.5 + 0.49 * g.sin())], [0.0, rh, rd * 0.55], 0.8, 0.5);
            }
        }
        Sight::Tunnel => {
            let bays = 11;
            for k in 0..=bays {
                let z = rd * (k as f32 / bays as f32).powf(1.5);
                let fade = 1.0 - 0.5 * k as f32 / bays as f32;
                let q: Vec<[f32; 3]> = (0..=24)
                    .map(|j| {
                        let g = std::f32::consts::PI * (j as f32 / 24.0 * 1.24 - 0.12);
                        [hw * g.cos(), rh * (0.42 + 0.58 * g.sin()).max(0.0), z]
                    })
                    .collect();
                p.path(&q, if k == 0 { 2.0 } else { 1.1 }, 0.85 * fade);
                p.line([-hw * 0.9, 0.0, z], [hw * 0.9, 0.0, z], 1.0, 0.5 * fade);
            }
            for j in [2, 5, 8, 12, 16, 19, 22] {
                let g = std::f32::consts::PI * (j as f32 / 24.0 * 1.24 - 0.12);
                p.line([hw * g.cos(), rh * (0.42 + 0.58 * g.sin()), 0.0], [hw * g.cos(), rh * (0.42 + 0.58 * g.sin()), rd], 0.7, 0.4);
            }
            // Rails only where a train would fit.
            if rh > 3.0 {
                for s in [-0.28, 0.28] {
                    p.line([s * hw, 0.05, 0.0], [s * hw, 0.05, rd], 1.8, 0.8);
                }
                for k in 0..26 {
                    let z = rd * (k as f32 / 26.0).powf(1.7);
                    p.line([-hw * 0.42, 0.0, z], [hw * 0.42, 0.0, z], 1.5, 0.45);
                }
            }
            let end = p.e.at(0.0, rh * 0.42, rd);
            pn.glow(end.0, end.1, 26.0, clear(rgb(0xfff6d8), 0.9));
        }
        Sight::Cave => {
            let mut rng = Rng::new(5);
            for k in (0..9).rev() {
                let z = rd * (k as f32 / 8.0).powf(1.4);
                let fade = 1.0 - 0.5 * k as f32 / 8.0;
                let bumps: [f32; 7] = std::array::from_fn(|_| rng.both());
                let q: Vec<[f32; 3]> = (0..=60)
                    .map(|j| {
                        let t = j as f32 / 60.0;
                        let g = std::f32::consts::PI * (1.06 - 1.12 * t);
                        let r = 0.86 + (0..7).map(|b| bumps[b] * 0.05 * (g * (b as f32 * 1.7 + 2.0) + b as f32).sin()).sum::<f32>();
                        [hw * r * g.cos() * 1.05, (rh * r * g.sin()).max(-0.1 * rh), z]
                    })
                    .collect();
                p.face(&[q[0], q[15], q[30], q[45], q[60]], clear(WASH, 0.10));
                p.path(&q, 1.3, 0.8 * fade);
                for j in [9usize, 17, 22, 31, 38, 46] {
                    if rng.unit() < 0.6 {
                        let a = q[j];
                        let long = rh * (0.06 + 0.2 * rng.unit());
                        let wide = rw * 0.012;
                        p.path(&[[a[0] - wide, a[1], z], [a[0], a[1] - long, z], [a[0] + wide, a[1], z]], 1.0, 0.7 * fade);
                    }
                }
            }
            for k in 0..9 {
                let z = rd * 0.08 * k as f32;
                let s = 0.16 + 0.05 * k as f32;
                let wave = 0.01 * (pn.time as f32 * 1.4 + k as f32).sin() * (1.0 + 8.0 * level);
                p.line([-hw * (s + 0.18) + hw * 0.1, wave * rh, z], [hw * s + hw * 0.1, wave * rh, z], 1.1, 0.0);
                pn.line(p.e.at(-hw * (s + 0.18) + hw * 0.1, wave * rh, z), p.e.at(hw * s + hw * 0.1, wave * rh, z), 1.2, clear(BLUE, 0.55));
            }
        }
        Sight::Canyon | Sight::Trees => {
            let ground = p.e.at(0.0, 0.0, rd * 6.0).1;
            if sight == Sight::Canyon {
                pn.ring(x + w * 0.60, y + h * 0.27, 17.0, 1.1, clear(RED, 0.8));
                pn.circle(x + w * 0.60, y + h * 0.27, 17.0, clear(RED, 0.18));
                let mut rng = Rng::new(9);
                for (s, deep) in [(-1.0, 0.0f32), (1.0, 0.1), (-1.0, 0.45), (1.0, 0.6), (-1.0, 1.2), (1.0, 1.5)] {
                    let z = rd * deep;
                    let inner = 0.62 - 0.16 * deep;
                    let mut edge: Vec<Pt> = Vec::new();
                    for k in 0..=9 {
                        let t = k as f32 / 9.0;
                        let step = if k % 2 == 0 { 0.05 } else { 0.0 };
                        edge.push(p.e.at(s * hw * (inner + 0.34 * t + step + 0.03 * rng.both()), rh * t * (1.0 - 0.15 * deep), z));
                    }
                    let far = (if s < 0.0 { x + 8.0 } else { x + w - 8.0 }, edge[9].1);
                    for k in 0..9 {
                        let (a, b) = (edge[k], edge[k + 1]);
                        pn.shape(&[a, b, (far.0, b.1), (far.0, a.1)], clear(WASH, 0.16 + 0.05 * (k % 3) as f32));
                        // Strata.
                        pn.line(a, (far.0, a.1), 0.8, clear(ink, 0.35));
                    }
                    pn.path(&edge, 1.5, clear(ink, 0.85));
                    pn.line(edge[9], far, 1.5, clear(ink, 0.85));
                }
                let river: Vec<Pt> = (0..=20)
                    .map(|k| {
                        let t = k as f32 / 20.0;
                        p.e.at(hw * 0.22 * (t * 7.0).sin() * (1.0 - 0.3 * t), 0.0, rd * 2.4 * t * t)
                    })
                    .collect();
                pn.path(&river, 2.6, clear(BLUE, 0.55));
            } else {
                let mut rng = Rng::new(21);
                let mut all: Vec<(f32, f32, f32)> = (0..64).map(|_| (rng.unit(), rng.both(), rng.unit())).collect();
                all.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (deep, side, tall) in all {
                    let z = rd * (0.03 + 1.6 * deep * deep);
                    let tx = side * hw * (1.0 + deep * 1.6);
                    if tx.abs() < rw * 0.045 && deep < 0.35 {
                        continue;
                    }
                    let top = rh * (0.5 + 0.35 * tall);
                    let alpha = 0.85 - 0.6 * deep;
                    p.line([tx, 0.0, z], [tx, top, z], 1.6 - deep, alpha);
                    for k in 0..7 {
                        let t = k as f32 / 7.0;
                        let ty = top * (0.34 + 0.66 * t);
                        let out = rh * 0.11 * (1.0 - t) + rh * 0.012;
                        p.path(&[[tx - out, ty - out * 0.45, z], [tx, ty, z], [tx + out, ty - out * 0.45, z]], 0.9, alpha * 0.8);
                    }
                }
            }
            pn.line((x + 10.0, ground), (x + w - 10.0, ground), 0.8, clear(ink, 0.35));
        }
        Sight::Sheet | Sight::Foil | Sight::Disc => plate(pn, at, sight, level),
        Sight::Coils => coils(pn, at, level),
        Sight::Gate | Sight::Reverse => steps(pn, at, sight, level),
        Sight::Bloom => bloom(pn, at, level, build),
        Sight::Stairs => spiral(pn, at, level),
        Sight::Endless => endless(pn, at, level),
        Sight::Chance => {
            let mut rng = Rng::new(14);
            for k in 0..46 {
                let q: [[f32; 3]; 2] = std::array::from_fn(|_| [hw * 0.92 * rng.both(), rh * rng.unit(), rd * rng.unit()]);
                let t = pn.time as f32 * 0.12 + k as f32;
                let m = |v: [f32; 3], s: f32| [v[0] + rw * 0.03 * (t * s).sin(), v[1] + rh * 0.03 * (t * s * 1.3).cos(), v[2]];
                p.line(m(q[0], 1.0), m(q[1], 1.7), 1.1, 0.55);
                if k % 5 == 0 {
                    let c = p.e.at(q[0][0], q[0][1], q[0][2]);
                    pn.circle(c.0, c.1, 2.6, clear(RED, 0.75));
                }
            }
        }
        Sight::Racks => racks(pn, at, level),
        Sight::Booth => {
            for k in 1..6 {
                let t = k as f32 / 6.0;
                for sx in [-hw, hw] {
                    p.line([sx, rh * t, 0.0], [sx, rh * t, rd], 0.9, 0.5);
                }
                p.line([-hw, rh * t, rd], [hw, rh * t, rd], 0.9, 0.5);
            }
            for t in [0.33, 0.66] {
                for sx in [-hw, hw] {
                    p.line([sx, 0.0, rd * t], [sx, rh, rd * t], 0.9, 0.5);
                }
                p.line([-hw + rw * t, 0.0, rd], [-hw + rw * t, rh, rd], 0.9, 0.5);
            }
            p.path(
                &[
                    [-hw * 0.5, rh * 0.45, rd],
                    [-hw * 0.5, rh * 0.72, rd],
                    [hw * 0.1, rh * 0.72, rd],
                    [hw * 0.1, rh * 0.45, rd],
                    [-hw * 0.5, rh * 0.45, rd],
                ],
                1.6,
                0.9,
            );
        }
        Sight::Wave => {}
    }
    if !(box_like || matches!(sight, Sight::Arena | Sight::Tunnel | Sight::Cave | Sight::Canyon | Sight::Trees)) {
        return;
    }
    // Source, listener, and the way of the first reflections between them.
    let (s, l) = shape.places();
    // The source stands on the far side, where a stage is.
    let (s, l) = ([s[0] - hw, s[1], rd - s[2]], [l[0] - hw, l[1], rd - l[2]]);
    if rays {
        let glow = (level * 6.0).sqrt().min(1.0);
        let bounce = |axis: usize, wall: f32| {
            // Mirror the source at the wall; the line to the image meets the wall there.
            let mut image = s;
            image[axis] = 2.0 * wall - s[axis];
            let t = (wall - l[axis]) / (image[axis] - l[axis]);
            std::array::from_fn::<f32, 3, _>(|k| l[k] + (image[k] - l[k]) * t)
        };
        for (k, (axis, wall)) in [(0, -hw), (0, hw), (1, 0.0), (1, rh), (2, rd)].into_iter().enumerate() {
            let m = bounce(axis, wall);
            let (a, b, c) = (p.e.at(s[0], s[1], s[2]), p.e.at(m[0], m[1], m[2]), p.e.at(l[0], l[1], l[2]));
            pn.path(&[a, b, c], 1.0, clear(RED, 0.28 + 0.5 * glow));
            pn.circle(b.0, b.1, 1.8, clear(RED, 0.6));
            let t = (pn.time as f32 * 0.55 + k as f32 * 0.21).fract();
            let dot = if t < 0.5 {
                (a.0 + (b.0 - a.0) * t * 2.0, a.1 + (b.1 - a.1) * t * 2.0)
            } else {
                (b.0 + (c.0 - b.0) * (t * 2.0 - 1.0), b.1 + (c.1 - b.1) * (t * 2.0 - 1.0))
            };
            pn.circle(dot.0, dot.1, 2.4, clear(RED, 0.15 + 0.85 * glow));
        }
    }
    let q = p.e.at(s[0], s[1], s[2]);
    pn.circle(q.0, q.1, 5.0, RED);
    pn.circle(q.0, q.1, 2.0, pn.th.panel);
    person(&p, l[0], l[2]);
}

/// The space from above, with the source, the listener and the first reflections. Returns the
/// distance that the listener was dragged to.
pub fn floor(pn: &mut Panel, at: &Sheet, shape: &Shape, level: f32) -> Option<f32> {
    let ink = pn.th.ink;
    let k = ((at.w - 48.0) / shape.wide).min((at.h - 58.0) / shape.deep);
    let (w, h) = (shape.wide * k, shape.deep * k);
    let (x, y) = (at.x + (at.w - w) / 2.0 + 8.0, at.y + 30.0 + (at.h - 58.0 - h) / 2.0);
    pn.fill(x, y, w, h, 0.0, clear(WASH, 0.28));
    let (s, l) = shape.places();
    let place = |v: [f32; 3]| (x + v[0] * k, y + v[2] * k);
    let (p, q) = (place(s), place(l));
    let glow = (level * 6.0).sqrt().min(1.0);
    // Circles of the sound around the source, clipped to the room.
    let clip = pn.p.clip_rect();
    pn.p.set_clip_rect(pn.rect(x, y, w, h));
    for j in 0..5 {
        let r = ((pn.time as f32 * 0.25 + j as f32 * 0.2).fract()) * h.max(w) * 1.2;
        pn.ring(p.0, p.1, r, 1.0, clear(RED, (0.10 + 0.5 * glow) * (1.0 - r / (h.max(w) * 1.2))));
    }
    pn.p.set_clip_rect(clip);
    let sides = [(-p.0 + 2.0 * x, p.1), (2.0 * (x + w) - p.0, p.1), (p.0, 2.0 * y - p.1), (p.0, 2.0 * (y + h) - p.1)];
    for (j, m) in sides.into_iter().enumerate() {
        let t = match j {
            0 => (x - q.0) / (m.0 - q.0),
            1 => (x + w - q.0) / (m.0 - q.0),
            2 => (y - q.1) / (m.1 - q.1),
            _ => (y + h - q.1) / (m.1 - q.1),
        };
        let b = (q.0 + (m.0 - q.0) * t, q.1 + (m.1 - q.1) * t);
        pn.path(&[p, b, q], 1.0, clear(RED, 0.5));
        pn.circle(b.0, b.1, 1.8, clear(RED, 0.8));
    }
    pn.frame(x, y, w, h, 0.0, 2.4, clear(ink, 0.95));
    // Measures as on a drawing: a line with a short stroke at each end.
    let name = |v: f32| if v < 10.0 { format!("{v:.1} m") } else { format!("{v:.0} m") };
    let my = y + h + 11.0;
    pn.line((x, my), (x + w, my), 0.8, clear(ink, 0.7));
    for e in [x, x + w] {
        pn.line((e - 3.0, my + 3.0), (e + 3.0, my - 3.0), 1.2, ink);
    }
    pn.text(x + w / 2.0, my + 9.0, 9.5, Al::Mid, ink, &name(shape.wide));
    let mx = x - 11.0;
    pn.line((mx, y), (mx, y + h), 0.8, clear(ink, 0.7));
    for e in [y, y + h] {
        pn.line((mx - 3.0, e + 3.0), (mx + 3.0, e - 3.0), 1.2, ink);
    }
    pn.text(mx - 5.0, y + h / 2.0, 9.5, Al::Right, ink, &name(shape.deep));
    pn.circle(p.0, p.1, 4.5, RED);
    pn.circle(p.0, p.1, 1.8, pn.th.panel);
    let r = pn.touch("listener", Rect::from_center_size(pn.at(q.0, q.1), Vec2::splat(26.0)), Sense::drag());
    pn.circle(q.0, q.1, if r.hovered() || r.dragged() { 7.0 } else { 5.5 }, BLUE);
    pn.circle(q.0, q.1, 2.4, pn.th.panel);
    if r.hovered() || r.dragged() {
        pn.ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    let to = r.dragged().then(|| r.interact_pointer_pos()).flatten()?;
    let along = ((to - pn.origin).y - y) / h;
    Some(((along - 0.2) / 0.66).clamp(0.0, 1.0))
}

/// Somebody who shows how large the place is.
fn person(p: &Pen, x: f32, z: f32) {
    let c = clear(p.ink, 0.95);
    let at = |dx: f32, y: f32| p.e.at(x + dx, y, z);
    let s = (at(0.0, 0.0).1 - at(0.0, 1.0).1).abs();
    let head = at(0.0, 1.62);
    let r = (0.12 * s).max(1.3);
    p.pn.circle(head.0, head.1, r, c);
    let w = (0.16 * s).clamp(1.2, 40.0);
    p.pn.line(at(0.0, 1.42), at(0.0, 0.82), w * 1.4, c);
    p.pn.line(at(-0.03, 0.85), at(-0.13, 0.0), w * 0.8, c);
    p.pn.line(at(0.03, 0.85), at(0.13, 0.0), w * 0.8, c);
    p.pn.line(at(-0.1, 1.36), at(-0.26, 0.8), w * 0.55, c);
    p.pn.line(at(0.1, 1.36), at(0.26, 0.8), w * 0.55, c);
}

fn plate(pn: &Panel, s: &Sheet, sight: Sight, level: f32) {
    let ink = pn.th.ink;
    let (cx, cy) = (s.x + s.w * 0.5, s.y + s.h * 0.47);
    let shake = (level * 9.0).min(2.5) * (pn.time as f32 * 60.0).sin();
    if sight == Sight::Disc {
        let r = s.h * 0.36;
        for dx in [-0.35, 0.35] {
            pn.line((cx + dx * r, s.y + 10.0), (cx + dx * r + shake, cy - r * 0.94), 1.2, clear(ink, 0.8));
        }
        pn.circle(cx + shake, cy, r, clear(WASH, 0.55));
        for k in 0..16 {
            pn.ring(
                cx + shake,
                cy,
                r * (1.0 - k as f32 / 16.0),
                if k == 0 { 1.8 } else { 0.7 },
                clear(ink, if k == 0 { 0.9 } else { 0.35 }),
            );
        }
        pn.circle(cx + shake, cy, r * 0.16, clear(WASH, 0.7));
        return;
    }
    let foil = sight == Sight::Foil;
    let (w, h) = if foil { (s.h * 0.66, s.h * 0.66) } else { (s.w * 0.72, s.h * 0.62) };
    let (x, y) = (cx - w / 2.0, cy - h / 2.0);
    // The frame of steel tubes, with the sheet hanging in it.
    for o in [16.0, 24.0] {
        pn.frame(x - o, y - o, w + 2.0 * o, h + 2.0 * o, 3.0, 1.4, clear(ink, 0.85));
    }
    pn.fill(x, y, w, h, 0.0, clear(if foil { rgb(0xd9b04c) } else { WASH }, 0.42));
    pn.frame(x, y, w, h, 0.0, 1.3, clear(ink, 0.9));
    for (px, py, dx, dy) in [(x, y, -1.0, -1.0), (x + w, y, 1.0, -1.0), (x, y + h, -1.0, 1.0), (x + w, y + h, 1.0, 1.0)] {
        let q: Vec<Pt> = (0..=14)
            .map(|k| {
                let t = k as f32 / 14.0 * 15.0;
                let z = if k % 2 == 0 { 1.8 } else { -1.8 };
                (px + dx * t + z * dy, py + dy * t - z * dx)
            })
            .collect();
        pn.path(&q, 0.9, clear(ink, 0.9));
    }
    // Lines of rest on a sheet that swings, as sand would draw them.
    let loud = 0.22 + (level * 5.0).sqrt().min(0.65);
    let (m, n) = if foil { (5.0, 3.0) } else { (7.0, 4.0) };
    let grid = 90;
    let pi = std::f32::consts::PI;
    let field = |u: f32, v: f32| (m * pi * u).cos() * (n * pi * v).cos() + 0.8 * (n * pi * u).cos() * ((m - 1.0) * pi * v).cos();
    for j in 0..(grid * 2 / 3) {
        for i in 0..grid {
            let (u, v) = ((i as f32 + 0.5) / grid as f32, (j as f32 + 0.5) / (grid * 2 / 3) as f32);
            if field(u, v).abs() < 0.10 {
                pn.circle(x + u * w + shake * 0.3, y + v * h, 1.0, clear(ink, loud));
            }
        }
    }
    // Driver and two pickups.
    let d = (x + w * 0.44, y + h * 0.52);
    pn.circle(d.0, d.1, 9.0, pn.th.panel);
    pn.ring(d.0, d.1, 9.0, 1.4, RED);
    pn.circle(d.0, d.1, 3.0, RED);
    for q in [(0.16, 0.34), (0.83, 0.38)] {
        let c = (x + w * q.0, y + h * q.1);
        pn.fill(c.0 - 5.0, c.1 - 8.0, 10.0, 16.0, 1.0, pn.th.panel);
        pn.frame(c.0 - 5.0, c.1 - 8.0, 10.0, 16.0, 1.0, 1.3, BLUE);
    }
    pn.text(d.0, d.1 + 20.0, 10.0, Al::Mid, RED, "driver");
    pn.text(x + w * 0.16, y + h * 0.34 + 18.0, 10.0, Al::Mid, BLUE, "left");
    pn.text(x + w * 0.83, y + h * 0.38 + 18.0, 10.0, Al::Mid, BLUE, "right");
}

fn coils(pn: &Panel, s: &Sheet, level: f32) {
    let ink = pn.th.ink;
    let (x, y, w, h) = (s.x + s.w * 0.07, s.y + s.h * 0.13, s.w * 0.86, s.h * 0.66);
    pn.fill(x, y, w, h, 3.0, clear(WASH, 0.30));
    pn.frame(x, y, w, h, 3.0, 1.8, clear(ink, 0.9));
    pn.frame(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 2.0, 0.8, clear(ink, 0.5));
    for ex in [x + 16.0, x + w - 38.0] {
        pn.fill(ex, y + 16.0, 22.0, h - 32.0, 1.0, clear(BLUE, 0.16));
        pn.frame(ex, y + 16.0, 22.0, h - 32.0, 1.0, 1.1, clear(ink, 0.8));
    }
    for j in 0..4 {
        let cy = y + h * (0.17 + 0.22 * j as f32);
        let (a, b) = (x + 40.0, x + w - 40.0);
        let turns = 58 + 5 * j;
        let r = 8.5 + (j % 2) as f32 * 1.6;
        let n = turns * 10;
        let q: Vec<Pt> = (0..=n)
            .map(|k| {
                let t = k as f32 / n as f32;
                // A wave runs along the coil while it sounds.
                let wave = (level * 60.0).min(9.0) * (t * 21.0 - pn.time as f32 * 17.0 + j as f32).sin() * (t * std::f32::consts::PI).sin();
                let g = t * turns as f32 * std::f32::consts::TAU;
                (a + (b - a) * t + 2.4 * g.cos() + wave * 0.6, cy + r * g.sin() + wave * 0.5)
            })
            .collect();
        pn.path(&q, 1.0, clear(ink, 0.82));
        for ex in [a, b] {
            pn.circle(ex, cy, 3.4, if ex == a { RED } else { BLUE });
        }
    }
    pn.text(x + 27.0, y + h + 13.0, 10.0, Al::Mid, RED, "in");
    pn.text(x + w - 27.0, y + h + 13.0, 10.0, Al::Mid, BLUE, "out");
}

/// Blocks in parallel projection whose height is the loudness of the burst.
fn steps(pn: &Panel, s: &Sheet, sight: Sight, level: f32) {
    let ink = pn.th.ink;
    let n = 13;
    let (bw, slope) = (s.w * 0.052, s.h * 0.012);
    let base = s.y + s.h * 0.80;
    let left = s.x + s.w * 0.12;
    let (dx, dy) = (bw * 0.55, -bw * 0.34);
    for k in (0..n).rev() {
        let t = k as f32 / (n - 1) as f32;
        let high = s.h * 0.52 * if sight == Sight::Gate { 1.0 - 0.22 * t } else { 0.05 + 0.95 * (t * 1.9 - 1.9).exp() * t.powf(0.3) };
        let (x, y) = (left + k as f32 * bw * 1.08, base - k as f32 * slope);
        let c = |a: f32| clear(if k == n - 1 { RED } else { WASH }, a);
        pn.shape(&[(x, y), (x + bw, y), (x + bw, y - high), (x, y - high)], c(0.35));
        pn.shape(&[(x, y - high), (x + bw, y - high), (x + bw + dx, y - high + dy), (x + dx, y - high + dy)], c(0.18));
        pn.shape(&[(x + bw, y), (x + bw + dx, y + dy), (x + bw + dx, y - high + dy), (x + bw, y - high)], c(0.6));
        pn.path(&[(x, y), (x + bw, y), (x + bw, y - high), (x, y - high), (x, y)], 1.1, clear(ink, 0.85));
        pn.path(
            &[(x, y - high), (x + dx, y - high + dy), (x + bw + dx, y - high + dy), (x + bw + dx, y + dy), (x + bw, y)],
            1.1,
            clear(ink, 0.85),
        );
        pn.line((x + bw, y - high), (x + bw + dx, y - high + dy), 1.1, clear(ink, 0.85));
    }
    // What stops the sound.
    let gx = left + n as f32 * bw * 1.08 + bw * 0.75;
    let (gy, gh) = (base - n as f32 * slope - s.h * 0.62, s.h * 0.66);
    pn.fill(gx, gy, bw * 1.6, gh, 1.0, clear(BLUE, 0.12));
    pn.frame(gx, gy, bw * 1.6, gh, 1.0, 1.8, clear(ink, 0.9));
    let drop = (1.0 - (level * 5.0).min(1.0)) * gh * 0.4;
    for k in 1..5 {
        let q = gx + bw * 1.6 * k as f32 / 5.0;
        pn.line((q, gy), (q, gy + gh * 0.55 + drop), 1.5, clear(ink, 0.8));
        pn.shape(&[(q - 3.0, gy + gh * 0.55 + drop), (q + 3.0, gy + gh * 0.55 + drop), (q, gy + gh * 0.55 + drop + 8.0)], clear(ink, 0.8));
    }
    for k in 1..6 {
        let q = gy + (gh * 0.55 + drop) * k as f32 / 6.0;
        pn.line((gx, q), (gx + bw * 1.6, q), 1.0, clear(ink, 0.6));
    }
}

fn bloom(pn: &Panel, s: &Sheet, level: f32, build: f32) {
    let ink = pn.th.ink;
    let (cx, cy) = (s.x + s.w * 0.5, s.y + s.h * 0.47);
    let open = 0.55 + 0.25 * (build / 4.0).min(1.0) + 0.2 * (level * 5.0).min(1.0);
    for ring in (1..=6).rev() {
        let r = s.h * 0.072 * ring as f32;
        let petals = 6 + ring * 2;
        for k in 0..petals {
            let a = (k as f32 + 0.5 * (ring % 2) as f32) / petals as f32 * std::f32::consts::TAU
                + 0.02 * pn.time as f32 * if ring % 2 == 0 { 1.0 } else { -1.0 };
            let (d, wide) = ((a.cos(), a.sin()), r * 0.42);
            let tip = (cx + d.0 * r * (1.0 + open * 0.35), cy + d.1 * r * (1.0 + open * 0.35));
            let q = |t: f32, side: f32| {
                let l = r * 0.25 + (r * (1.0 + open * 0.35) - r * 0.25) * t;
                let b = wide * open * (t * std::f32::consts::PI).sin().powf(0.8) * side;
                (cx + d.0 * l - d.1 * b, cy + d.1 * l + d.0 * b)
            };
            let mut line: Vec<Pt> = (0..=10).map(|j| q(j as f32 / 10.0, 1.0)).collect();
            line.extend((0..=10).rev().map(|j| q(j as f32 / 10.0, -1.0)));
            pn.shape(&line, clear(between(RED, WASH, ring as f32 / 6.0), 0.13));
            pn.path(&line, 0.9, clear(ink, 0.7));
            pn.line((cx + d.0 * r * 0.3, cy + d.1 * r * 0.3), tip, 0.5, clear(ink, 0.3));
        }
    }
    // The circles of the compass stay visible.
    for k in 1..=6 {
        pn.ring(cx, cy, s.h * 0.072 * k as f32, 0.5, clear(BLUE, 0.35));
    }
    pn.line((cx - s.h * 0.62, cy), (cx + s.h * 0.62, cy), 0.6, clear(BLUE, 0.35));
    pn.line((cx, cy - s.h * 0.45), (cx, cy + s.h * 0.45), 0.6, clear(BLUE, 0.35));
}

/// A stair that winds up and up.
fn spiral(pn: &Panel, s: &Sheet, level: f32) {
    let ink = pn.th.ink;
    let cx = s.x + s.w * 0.5;
    let (bottom, top) = (s.y + s.h * 0.93, s.y + s.h * 0.03);
    let turns = 5.5;
    let n = 132;
    let turn = pn.time as f32 * (0.10 + 0.5 * (level * 4.0).min(1.0));
    let step = |k: usize| {
        let t = k as f32 / n as f32;
        let a = t * turns * std::f32::consts::TAU + turn;
        let r = s.w * 0.27 * (1.0 - 0.55 * t);
        (a, r, bottom + (top - bottom) * t)
    };
    for back in [true, false] {
        for k in 0..n {
            let ((a, r, y), (b, q, z)) = (step(k), step(k + 1));
            if (a.sin() < 0.0) != back {
                continue;
            }
            let flat = 0.24;
            let (p0, p1) = ((cx + r * a.cos(), y + r * flat * a.sin()), (cx + q * b.cos(), z + q * flat * b.sin()));
            let (i0, i1) = ((cx + 6.0 * a.cos(), y + 1.5 * a.sin()), (cx + 6.0 * b.cos(), z + 1.5 * b.sin()));
            let alpha = if back { 0.35 } else { 0.9 };
            pn.shape(&[i0, p0, p1, i1], clear(if k % 12 == 0 { RED } else { WASH }, if back { 0.14 } else { 0.42 }));
            pn.line(i0, p0, 0.7, clear(ink, alpha * 0.8));
            pn.line(p0, p1, 1.4, clear(ink, alpha));
            pn.line((p0.0, p0.1 - 17.0), (p1.0, p1.1 - 17.0), 1.1, clear(ink, alpha * 0.8));
            if k % 3 == 0 {
                pn.line(p0, (p0.0, p0.1 - 17.0), 0.7, clear(ink, alpha * 0.7));
            }
        }
        if back {
            pn.fill(cx - 5.0, top, 10.0, bottom - top, 0.0, pn.th.panel);
            pn.line((cx - 5.0, top), (cx - 5.0, bottom), 1.2, clear(ink, 0.9));
            pn.line((cx + 5.0, top), (cx + 5.0, bottom), 1.2, clear(ink, 0.9));
        }
    }
}

/// Three beams that cannot exist.
fn endless(pn: &Panel, s: &Sheet, level: f32) {
    let ink = pn.th.ink;
    let (cx, cy) = (s.x + s.w * 0.5, s.y + s.h * 0.53);
    let glow = (level * 4.0).sqrt().min(1.0);
    let u = s.h * 0.074;
    // Corners in units of a beam's width, on a grid of triangles.
    let h = 0.866_025_4;
    let base: [(f32, f32); 6] = [(-3.5, 2.0), (2.5, 2.0), (3.0, 1.0), (0.5, -4.0), (-0.5, -4.0), (-1.0, -3.0)];
    let _ = base;
    let turn = |p: Pt, k: usize| {
        let a = k as f32 * std::f32::consts::TAU / 3.0;
        (p.0 * a.cos() - p.1 * a.sin(), p.0 * a.sin() + p.1 * a.cos())
    };
    // One beam: an L of constant width; the three copies make the figure.
    let r = 1.0;
    let low = 5.0 * h / 3.0 * r + h * 0.5;
    let beam = [
        (-4.0 * r, low),
        (3.0 * r, low),
        (3.5 * r, low - h * r),
        (-1.5 * r, low - h * r),
        (0.0, low - 4.0 * h * r),
        (-0.5 * r, low - 5.0 * h * r),
    ];
    for (k, c) in [WASH, BLUE, RED].into_iter().enumerate() {
        let q: Vec<Pt> = beam.iter().map(|p| turn(*p, k)).map(|p| (cx + p.0 * u, cy + p.1 * u - s.h * 0.02)).collect();
        // Not convex, so in two pieces.
        let alpha = 0.25 + 0.35 * glow;
        pn.shape(&[q[0], q[1], q[2], q[3]], clear(c, alpha));
        pn.shape(&[q[0], q[3], q[4], q[5]], clear(c, alpha));
        let mut line = q.clone();
        line.push(q[0]);
        pn.path(&line, 1.6, clear(ink, 0.95));
        let t = (pn.time as f32 * 0.2 + k as f32 / 3.0).fract();
        let at = (q[0].0 + (q[1].0 - q[0].0) * t, q[0].1 + (q[1].1 - q[0].1) * t);
        pn.circle(at.0, at.1, 3.0, clear(RED, 0.3 + 0.7 * glow));
    }
    for k in 1..=4 {
        pn.ring(cx, cy, s.h * 0.115 * k as f32, 0.5, clear(BLUE, 0.3));
    }
}

fn racks(pn: &Panel, s: &Sheet, level: f32) {
    let ink = pn.th.ink;
    let (x, y, w) = (s.x + s.w * 0.16, s.y + s.h * 0.06, s.w * 0.68);
    let u = s.h * 0.148;
    pn.frame(x - 14.0, y - 8.0, w + 28.0, 6.0 * u + 12.0, 1.0, 1.8, clear(ink, 0.9));
    for k in 0..6 {
        let uy = y + k as f32 * u;
        pn.fill(x, uy + 1.0, w, u - 4.0, 1.0, clear(if k % 3 == 1 { BLUE } else { WASH }, 0.24));
        pn.frame(x, uy + 1.0, w, u - 4.0, 1.0, 1.2, clear(ink, 0.85));
        for sx in [x - 7.0, x + w + 7.0] {
            pn.ring(sx, uy + u * 0.28, 2.0, 0.9, clear(ink, 0.8));
            pn.ring(sx, uy + u * 0.72, 2.0, 0.9, clear(ink, 0.8));
        }
        match k % 3 {
            0 => {
                for j in 0..8 {
                    let fx = x + w * (0.34 + 0.075 * j as f32);
                    pn.line((fx, uy + 8.0), (fx, uy + u - 9.0), 1.0, clear(ink, 0.7));
                    let t = 0.5 + 0.35 * (j as f32 * 2.1 + k as f32 + pn.time as f32 * 0.05).sin();
                    pn.fill(fx - 5.0, uy + 8.0 + (u - 24.0) * t, 10.0, 6.0, 1.0, clear(ink, 0.85));
                }
                pn.fill(x + 14.0, uy + 9.0, w * 0.2, u - 22.0, 1.0, clear(ink, 0.85));
                pn.seven(x + 20.0, uy + 13.0, u - 31.0, rgb(0xff7a4a), ["2.2", "4.8"][k / 3]);
            }
            1 => {
                for j in 0..26 {
                    let on = (j as f32 / 26.0) < (level * 5.0).sqrt().min(1.0) * (0.8 + 0.2 * (j as f32).sin().abs());
                    pn.fill(
                        x + w * 0.06 + j as f32 * w * 0.021,
                        uy + u * 0.40,
                        w * 0.013,
                        u * 0.2,
                        0.0,
                        if on { RED } else { clear(ink, 0.25) },
                    );
                }
                for j in 0..5 {
                    pn.ring(x + w * (0.68 + 0.065 * j as f32), uy + u * 0.48, u * 0.17, 1.2, clear(ink, 0.8));
                    let a = 2.4 + j as f32 * 1.1;
                    pn.line(
                        (x + w * (0.68 + 0.065 * j as f32), uy + u * 0.48),
                        (x + w * (0.68 + 0.065 * j as f32) + u * 0.15 * a.cos(), uy + u * 0.48 + u * 0.15 * a.sin()),
                        1.2,
                        clear(ink, 0.8),
                    );
                }
            }
            _ => {
                for j in 0..40 {
                    pn.line(
                        (x + w * (0.05 + 0.0225 * j as f32), uy + 9.0),
                        (x + w * (0.05 + 0.0225 * j as f32), uy + u - 12.0),
                        1.4,
                        clear(ink, 0.45),
                    );
                }
            }
        }
    }
}

//! The face of Squeezewright: red lacquer, mother of pearl, and on a small stage the instrument
//! itself, in space: its bellows open like a fan with the wind it needs, and light comes out
//! between the folds as the pressure rises.

use super::P::*;
use super::hands::{CHORDS, Hit, RHYTHMS};
use super::reeds::{BUILDS, Shape};
use super::{CLOSED, DRAWN, FOUND, LONG, MODELS, PAST, PAST_AT, PLACE, RANKS, REGISTERS, SHAKES, SOUNDING, STROKES, WAY, WIND};
use wright_core::face::light::{self, Camera, P3, Scene, p3};
use wright_core::face::*;

const PEARL: Color32 = rgb(0xf4ead8);
const LACQUER: Color32 = rgb(0xa5121f);
const GOLD: Color32 = rgb(0xf2c14e);
const TEAL: Color32 = rgb(0x49b6a6);
const DARK: Color32 = rgb(0x22060b);
const TAU: f32 = std::f32::consts::TAU;
const NOTES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

pub fn draw(pn: &mut Panel) {
    let shape = BUILDS[pn.pick_of(MODEL).min(15)].shape;
    stage(pn, 16.0, 10.0, 1168.0, 206.0);
    match shape {
        Shape::Box | Shape::Hand => squeezebox(pn, 30.0, 18.0, 860.0, 190.0, shape == Shape::Hand),
        Shape::Mouth => mouth(pn, 30.0, 18.0, 860.0, 190.0),
        Shape::Table => table(pn, 30.0, 18.0, 860.0, 190.0),
    }
    title(pn, 906.0, 18.0, 266.0, 190.0);
    registers(pn, 16.0, 224.0);
    zones(pn, 24.0, 298.0, 1152.0);
    pn.keys(24.0, 310.0, 1152.0, 56.0, 24, 96);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Reeds and body", "Bellows and breath", "Left hand"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 154.0, 376.0, 150.0, 26.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    let hint = [
        "The tongues beat against each other when they are not quite equal",
        "Pressure makes steel louder, brighter and a little flat",
        "Hold a chord below the split and the left hand accompanies",
    ][tab.min(2)];
    pn.text(1184.0, 390.0, 12.0, Al::Right, pn.th.dim, hint);
    match tab {
        0 => steel(pn, 412.0),
        1 => wind(pn, 412.0),
        _ => left(pn, 412.0),
    }
}

/// A dark stage with a lamp above it and a floor of lacquer.
fn stage(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let wind = pn.probe(WIND).clamp(0.0, 1.0);
    let area = pn.rect(x, y, w, h);
    pn.grad(x, y, w, h, 14.0, rgb(0x2a0810), rgb(0x12030a));
    light::field(&pn.p, area.shrink(1.0), 13.0, 28, 18, |u, v| {
        let (dx, dy) = ((u - 0.38) / 0.46, (v - 0.45) / 0.75);
        let lamp = (1.0 - dx * dx - dy * dy).max(0.0);
        let back = between(rgb(0x1b050b), rgb(0x7c2130), lamp * (0.62 + 0.38 * wind));
        if v < 0.80 { back } else { between(back, rgb(0x0c0206), 0.40 + 0.35 * (v - 0.80) / 0.20) }
    });
    light::inner_shadow(&pn.p, area, 14.0, 12.0, 0.55);
}

/// Pearl: patches of light that slide into each other, always at the same places.
fn pearl(pn: &Panel, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    pn.grad(x, y, w, h, 8.0, shade(c, 0.22), shade(c, -0.22));
    let mut s = 7u32;
    let mut next = || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (s >> 8) as f32 / 16_777_216.0
    };
    for _ in 0..(w * h / 260.0) as usize {
        let (px, py, r) = (x + 5.0 + next() * (w - 10.0), y + 5.0 + next() * (h - 10.0), 3.0 + 9.0 * next());
        let (a, t) = (next() * TAU, next());
        let far =
            |q: f32, d: f32| ((px + q * (a + d).cos()).clamp(x + 2.0, x + w - 2.0), (py + q * (a + d).sin()).clamp(y + 2.0, y + h - 2.0));
        pn.shape(
            &[far(r, 0.0), far(r * 0.6, 1.4), far(r, 2.9), far(r * 0.5, 4.4)],
            clear(shade(c, if t > 0.5 { 0.45 } else { -0.35 }), 0.16),
        );
    }
}

/// How strongly the notes from one key to another sound.
fn heard(pn: &Panel, from: usize, to: usize) -> f32 {
    (from..to.min(128)).map(|k| pn.probe(SOUNDING + k)).fold(0.0, f32::max)
}

/// One wooden side of the instrument in space: `at` is where the bellows meet it, and it leans.
struct Side {
    cam: Camera,
    origin: Pos2,
    at: P3,
    lean: f32,
    /// How far it reaches to the left and to the right of `at`.
    from: f32,
    to: f32,
}

const HIGH: f32 = 128.0;
const DEEP: f32 = 88.0;

impl Side {
    fn put(&self, u: f32, v: f32, z: f32) -> P3 {
        let (s, c) = self.lean.sin_cos();
        self.at + p3(u * c - v * s, u * s + v * c, z)
    }

    /// A place on the front in the window: from 0 to 1 to the right and downwards.
    fn front(&self, u: f32, v: f32) -> (f32, f32) {
        let q = self.cam.see(self.put(self.from + (self.to - self.from) * u, HIGH * (0.5 - v), DEEP * 0.5)).0 - self.origin;
        (q.x, q.y)
    }

    /// The outline with round corners, clockwise from the upper left, smaller by `less`.
    fn outline(&self, less: f32) -> Vec<(f32, f32)> {
        let round = 13.0 - less * 0.6;
        let (l, r, b, t) = (self.from + less, self.to - less, -HIGH * 0.5 + less, HIGH * 0.5 - less);
        let corners =
            [(l + round, t - round, 0.5), (r - round, t - round, 0.25), (r - round, b + round, 0.0), (l + round, b + round, -0.25)];
        corners
            .iter()
            .flat_map(|(x, y, turn)| {
                (0..5).map(move |k| ((turn - k as f32 / 16.0) * TAU).sin_cos()).map(move |(s, c)| (x + round * c, y + round * s))
            })
            .collect()
    }

    fn body(&self, s: &mut Scene, color: Color32) {
        let (rim, face) = (self.outline(0.0), self.outline(5.0));
        let n = rim.len();
        let z = DEEP * 0.5;
        let tint = |q: (f32, f32)| {
            // Lacquer: light at the upper left, deep red at the lower right.
            let u = (q.0 - self.from) / (self.to - self.from);
            let v = 0.5 - q.1 / HIGH;
            shade(color, 0.26 - 0.22 * u - 0.36 * v)
        };
        for k in 0..n {
            let (a, b) = (rim[k], rim[(k + 1) % n]);
            let (c, d) = (face[k], face[(k + 1) % n]);
            s.solid(&[[self.put(b.0, b.1, z - 5.0), self.put(b.0, b.1, -z), self.put(a.0, a.1, -z), self.put(a.0, a.1, z - 5.0)]], color);
            s.bias = -12.0;
            // A soft edge between the side and the front, which catches the light.
            s.quad(
                [self.put(a.0, a.1, z - 5.0), self.put(b.0, b.1, z - 5.0), self.put(d.0, d.1, z), self.put(c.0, c.1, z)],
                shade(color, 0.30),
            );
            let mid = ((self.from + self.to) * 0.5, 0.0);
            s.bias = -14.0;
            s.plain(
                [self.put(mid.0, mid.1, z), self.put(c.0, c.1, z), self.put(d.0, d.1, z), self.put(d.0, d.1, z)],
                [tint(mid), tint(c), tint(d), tint(d)],
            );
            s.bias = 0.0;
        }
    }

    fn quad(&self, pn: &Panel, u: f32, v: f32, w: f32, h: f32, c: Color32) {
        pn.shape(&[self.front(u, v), self.front(u + w, v), self.front(u + w, v + h), self.front(u, v + h)], c);
    }

    /// Pearl in the lacquer and a line of gold.
    fn finish(&self, pn: &Panel, color: Color32) {
        let mut s = 7u32;
        let mut next = || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 8) as f32 / 16_777_216.0
        };
        let wide = self.to - self.from;
        for _ in 0..(wide * HIGH / 330.0) as usize {
            let (u, v, r) = (0.06 + next() * 0.88, 0.07 + next() * 0.86, 3.0 + 9.0 * next());
            let (a, t) = (next() * TAU, next());
            let far = |q: f32, d: f32| {
                self.front((u + q * (a + d).cos() / wide).clamp(0.04, 0.96), (v + q * (a + d).sin() / HIGH).clamp(0.05, 0.95))
            };
            pn.shape(
                &[far(r, 0.0), far(r * 0.6, 1.4), far(r, 2.9), far(r * 0.5, 4.4)],
                clear(shade(color, if t > 0.5 { 0.50 } else { -0.35 }), 0.17),
            );
        }
        let line = |less: f32| -> Vec<(f32, f32)> {
            let mut all = self.outline(less);
            all.push(all[0]);
            all.into_iter().map(|q| self.front((q.0 - self.from) / wide, 0.5 - q.1 / HIGH)).collect()
        };
        pn.path(&line(9.5), 2.2, clear(DARK, 0.45));
        pn.path(&line(9.0), 1.4, GOLD);
    }
}

/// The folds between the two sides. `ends` are the middles of the first and the last ring.
fn folds(s: &mut Scene, from: P3, to: P3, bend: f32, wind: f32, color: Color32) {
    const N: usize = 34;
    let cloth = between(shade(color, -0.25), rgb(0x3a1216), 0.45);
    // Light from inside, where the cloth is thin.
    let warm = between(cloth, rgb(0xff8a3a), 0.38 * wind.min(1.0));
    let ring = |k: usize| -> [P3; 8] {
        let t = k as f32 / N as f32;
        let tip = k % 2 == 1;
        let lean = bend * (1.0 - 2.0 * t);
        let (sn, cs) = lean.sin_cos();
        // The middle hangs higher than the ends, like a fan that opens downwards.
        let mid = from + (to - from) * t + p3(0.0, (to.x - from.x) * bend * 0.5 * 2.0 * t * (1.0 - t), 0.0);
        let (h, d) = if tip { (HIGH * 0.5 + 3.0, DEEP * 0.5 + 3.0) } else { (HIGH * 0.5 - 9.0, DEEP * 0.5 - 9.0) };
        let c = 11.0;
        [(h, d - c), (h - c, d), (c - h, d), (-h, d - c), (-h, c - d), (c - h, -d), (h - c, -d), (h, c - d)]
            .map(|(y, z)| mid + p3(-y * sn, y * cs, z))
    };
    let mut last = ring(0);
    for k in 1..=N {
        let next = ring(k);
        for i in 0..8 {
            let j = (i + 1) % 8;
            // The corners are of metal.
            let c = if i % 2 == 0 {
                GOLD
            } else if k % 2 == 1 {
                cloth
            } else {
                warm
            };
            s.solid(&[[last[i], last[j], next[j], next[i]]], c);
        }
        if k % 2 == 1 {
            // Tape along the outer edge of each fold.
            s.bias = -5.0;
            s.path(&[next[1], next[2]], 1.6, shade(color, 0.28));
            s.path(&[next[0], next[7]], 1.4, shade(color, 0.40));
            s.bias = 0.0;
        }
        last = next;
    }
}

fn squeezebox(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, small: bool) {
    let place = pn.probe(PLACE).clamp(0.0, 1.0);
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let open = 0.30 + 0.70 * place;
    let (sw, lw) = if small { (150.0, 150.0) } else { (230.0, 176.0) };
    let middle = (w - sw - lw - 40.0) * open;
    let color = [LACQUER, rgb(0x20242c), rgb(0x1f5f8c), rgb(0x2f7a4a)][pn.pick_of(MODEL).min(3)];
    let color = if pn.pick_of(MODEL) == 15 {
        rgb(0xe08a1c)
    } else if small {
        rgb(0x6a3c20)
    } else {
        color
    };

    // It leans to and fro with the hands and follows the mouse a little.
    let area = pn.rect(x - 14.0, y - 8.0, w + 28.0, h + 16.0);
    let sway = pn.sway(area);
    let cam = Camera::new(pn.at(x + w * 0.5, y + 88.0), 1.0).away(1150.0).turn(0.10 * (place - 0.5) + 0.12 * sway.x, 0.27 + 0.10 * sway.y);
    let bend = 0.05 + 0.20 * place;
    let edge = (sw - lw) * 0.5;
    let (rx0, rx1) = (-middle * 0.5 - edge, middle * 0.5 - edge);
    let low = -4.0 - 10.0 * place;
    let bass = Side { cam, origin: pn.origin, at: p3(rx0, low, 0.0), lean: bend * 0.8, from: -lw, to: 0.0 };
    let treble = Side { cam, origin: pn.origin, at: p3(rx1, low, 0.0), lean: -bend * 0.8, from: 0.0, to: sw };
    let mut s = Scene::new(cam);
    s.gloss = 0.55;
    s.ambient = 0.34;
    let floor = -HIGH * 0.5 - 24.0;
    s.shadow(p3(0.0, floor, 0.0), (middle + sw + lw) * 1.15, DEEP * 2.6, 0.75);
    folds(&mut s, p3(rx0 - 1.0, low, 0.0), p3(rx1 + 1.0, low, 0.0), bend, wind, color);
    bass.body(&mut s, color);
    treble.body(&mut s, color);
    s.mirror(floor, 60.0, 0.20);
    s.show(&pn.p.with_clip_rect(area));
    bass.finish(pn, color);
    treble.finish(pn, color);
    let found = pn.probe(FOUND);
    if small {
        for (side, from, to) in [(&bass, 36, 60), (&treble, 60, 100)] {
            let (px, py) = side.front(0.5, 0.5);
            end_plate(pn, px, py, 50.0, from, to);
        }
    } else {
        for col in 0..12 {
            for row in 0..5 {
                let (bx, by) = bass.front(0.13 + col as f32 * 0.0645 + row as f32 * 0.010, 0.20 + row as f32 * 0.135);
                // The columns go in fifths, as on the real thing.
                let class = (col * 7 + 3) % 12;
                let lit = if row < 2 {
                    (28..40).filter(|k| k % 12 == class).map(|k| pn.probe(SOUNDING + k)).fold(0.0, f32::max)
                } else if found >= 0.0 && found as usize % 12 == class && (found as usize / 12).min(2) == row - 2 {
                    heard(pn, 55, 67)
                } else {
                    0.0
                };
                pn.circle(bx + 1.4, by + 2.2, 4.8, Color32::from_black_alpha(130));
                light::ball(&pn.p, pn.at(bx, by), 4.4, between(PEARL, TEAL, lit.min(1.0)), 0.7);
                if lit > 0.05 {
                    pn.glow(bx, by, 13.0, clear(TEAL, 0.7 * lit.min(1.0)));
                }
            }
        }
        let (bx, by) = bass.front(0.5, 0.875);
        pn.write(Face::Poster, bx, by, 11.5, Al::Mid, GOLD, "BASS");
        treble_side(pn, &treble);
    }
    arrow(pn, x + w * 0.5 - edge, y + h + 1.0);
}

/// Grille and keys on the side of the right hand.
fn treble_side(pn: &Panel, side: &Side) {
    // Grille with sound behind it.
    let loud = heard(pn, 40, 110).min(1.0);
    let at = |u: f32, v: f32| side.front(0.065 + 0.44 * u, 0.115 + 0.77 * v);
    pn.shape(
        &[at(0.05, 0.0), at(0.95, 0.0), at(1.0, 0.06), at(1.0, 0.94), at(0.95, 1.0), at(0.05, 1.0), at(0.0, 0.94), at(0.0, 0.06)],
        rgb(0x0e0306),
    );
    let (mx, my) = at(0.5, 0.5);
    pn.glow(mx, my, 62.0, clear(rgb(0xff9a3c), 0.16 + 0.50 * loud));
    for k in 0..6 {
        let wave = |dy: f32| -> Vec<(f32, f32)> {
            (0..=24)
                .map(|i| i as f32 / 24.0)
                .map(|u| at(0.02 + 0.96 * u, 0.13 + 0.148 * k as f32 + 0.050 * (u * 12.6 + k as f32 * 1.1).sin()))
                .map(|q| (q.0 + 0.4 * dy, q.1 + dy))
                .collect()
        };
        pn.path(&wave(2.0), 4.2, Color32::from_black_alpha(150));
        pn.path(&wave(0.0), 3.6, shade(GOLD, -0.28));
        pn.path(&wave(-0.8), 1.5, shade(GOLD, 0.35));
    }
    // The keyboard, seen as the player holds it.
    let build = &BUILDS[pn.pick_of(MODEL).min(15)];
    let (low, high) = build.keys;
    let (kx, kw, ky, long) = (0.555, 0.385, 0.075, 0.85);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    if matches!(pn.pick_of(MODEL), 2 | 3) {
        for k in low..=high {
            let i = (k - low) as usize;
            let (bx, by) = side.front(kx + 0.065 + (i % 3) as f32 * 0.118, ky + 0.045 + i as f32 / (high - low) as f32 * (long - 0.09));
            let on = pn.probe(SOUNDING + k as usize).min(1.0);
            pn.circle(bx + 1.5, by + 2.4, 6.4, Color32::from_black_alpha(140));
            light::ball(&pn.p, pn.at(bx, by), 6.0, between(if black(k) { rgb(0x2a2024) } else { PEARL }, TEAL, on), 0.8);
            if on > 0.05 {
                pn.glow(bx, by, 15.0, clear(TEAL, 0.6 * on));
            }
        }
        return;
    }
    side.quad(pn, kx - 0.012, ky - 0.012, kw + 0.024, long + 0.024, rgb(0x12050a));
    let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
    let step = long / whites;
    for (at, k) in (low..=high).filter(|k| !black(*k)).enumerate() {
        let on = pn.probe(SOUNDING + k as usize).min(1.0);
        let v = ky + at as f32 * step;
        side.quad(pn, kx, v, kw, step * 0.90, between(PEARL, TEAL, on));
        // The front edge of the key, which goes down when it is played.
        side.quad(pn, kx + kw - 0.022 * (1.0 - 0.7 * on), v, 0.022 * (1.0 - 0.7 * on), step * 0.90, Color32::from_black_alpha(60));
    }
    let mut at = 0.0;
    for k in low..=high {
        if black(k) {
            let on = pn.probe(SOUNDING + k as usize).min(1.0);
            let v = ky + at * step - step * 0.32;
            side.quad(pn, kx, v + step * 0.18, kw * 0.63, step * 0.62, Color32::from_black_alpha(90));
            side.quad(pn, kx, v, kw * 0.60, step * 0.62, between(rgb(0x160a0c), TEAL, on));
            side.quad(pn, kx, v + step * 0.08, kw * 0.55, step * 0.14, Color32::from_white_alpha(60));
        } else {
            at += 1.0;
        }
    }
}

/// Which way the bellows go.
fn arrow(pn: &Panel, x: f32, y: f32) {
    if pn.probe(WIND) < 0.02 {
        return;
    }
    let way = if pn.probe(WAY) >= 0.0 { 1.0 } else { -1.0 };
    for side in [-1.0, 1.0] {
        let d = side * way;
        let ax = x + side * 22.0;
        pn.shape(&[(ax, y - 4.0), (ax + d * 9.0, y), (ax, y + 4.0)], GOLD);
    }
}

/// Six corners with fretwork and buttons, the end of a small instrument.
fn end_plate(pn: &Panel, x: f32, y: f32, r: f32, from: usize, to: usize) {
    if r <= 0.0 {
        return;
    }
    let corner = |q: f32| {
        (0..8)
            .map(|k| {
                let a = (k as f32 + 0.5) / 8.0 * TAU;
                (x + q * a.cos(), y + q * a.sin())
            })
            .collect::<Vec<_>>()
    };
    pn.shape(&corner(r + 6.0), shade(GOLD, -0.3));
    pn.shape(&corner(r + 3.0), rgb(0xcfd3d6));
    pn.shape(&corner(r - 2.0), rgb(0x9a9fa5));
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let (px, py) = (x + (r - 12.0) * a.cos(), y + (r - 12.0) * a.sin());
        pn.circle(px, py, 4.2, rgb(0x1a0a0c));
        pn.circle(px + 3.0 * (a + 1.3).cos(), py + 3.0 * (a + 1.3).sin(), 2.0, rgb(0x9a9fa5));
    }
    let n = 24usize;
    for k in 0..n {
        let (col, row) = (k % 6, k / 6);
        let (bx, by) = (x - 32.0 + col as f32 * 12.6 + (row % 2) as f32 * 4.0 - 2.0, y - 20.0 + row as f32 * 13.0);
        let on = heard(pn, from + k * (to - from) / n, from + (k + 1) * (to - from) / n).min(1.0);
        pn.circle(bx, by, 4.6, rgb(0x33363a));
        pn.circle(bx, by - 0.6, 3.8, between(PEARL, TEAL, on));
    }
}

/// A scene on the stage that follows the mouse a little.
fn on_stage(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, down: f32, pitch: f32) -> (Scene, Rect) {
    let area = pn.rect(x - 14.0, y - 8.0, w + 28.0, h + 16.0);
    let sway = pn.sway(area);
    let cam = Camera::new(pn.at(x + w * 0.5, y + down), 1.0).away(1150.0).turn(0.14 * sway.x, pitch + 0.10 * sway.y);
    let mut s = Scene::new(cam);
    s.gloss = 0.5;
    s.ambient = 0.34;
    (s, area)
}

/// Keys as blocks on a level: white ones in front of `back`, black ones on top of them.
fn keyboard(pn: &Panel, s: &mut Scene, keys: (u8, u8), (x0, x1): (f32, f32), y: f32, (back, front): (f32, f32)) {
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (keys.0..=keys.1).filter(|k| !black(*k)).count() as f32;
    let step = (x1 - x0) / whites;
    let mut at = 0.0;
    for k in keys.0..=keys.1 {
        let on = pn.probe(SOUNDING + k as usize).min(1.0);
        let kx = x0 + at * step;
        if black(k) {
            let c = between(rgb(0x2a1a1e), TEAL, on);
            s.bias = -16.0;
            s.block(p3(kx - step * 0.30, y + 6.0, back), p3(kx + step * 0.30, y + 15.0 - 6.0 * on, back + (front - back) * 0.60), c);
            s.bias = 0.0;
        } else {
            s.block(p3(kx + 0.6, y, back), p3(kx + step - 0.6, y + 8.0 - 4.0 * on, front), between(PEARL, TEAL, on));
            if on > 0.05 {
                s.glow(p3(kx + step * 0.5, y + 12.0, front - 8.0), step * 1.6, clear(TEAL, 0.4 * on));
            }
            at += 1.0;
        }
    }
}

/// A mouth organ, or whatever else is blown, between two hands that open and close.
fn mouth(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let model = pn.pick_of(MODEL).min(15);
    let build = &BUILDS[model];
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let closed = pn.probe(CLOSED).clamp(0.0, 1.0);
    let (low, high) = (build.keys.0 as usize, build.keys.1 as usize);
    pn.glow(x + w * 0.5, y + h * 0.5, 300.0, clear(rgb(0xffa24a), 0.05 + 0.16 * wind));
    if model == 14 {
        return bamboo(pn, x, y, w, h, low, high);
    }
    let (mut s, area) = on_stage(pn, x, y, w, h, 86.0, 0.44);
    let floor = -72.0;
    if model == 11 {
        // A melodica: a box with keys and a mouthpiece.
        s.shadow(p3(0.0, floor, 0.0), 700.0, 190.0, 0.7);
        s.block(p3(-270.0, -30.0, -44.0), p3(270.0, 6.0, 44.0), rgb(0x1f6f8f));
        s.block(p3(-270.0, 6.0, -44.0), p3(270.0, 15.0, -12.0), rgb(0x2b8bb0));
        s.lathe(
            p3(-270.0, -10.0, -16.0),
            &[(0.0, 13.0), (10.0, 12.0), (14.0, 7.0), (54.0, 6.0), (62.0, 8.0), (80.0, 7.0), (80.0, 0.0)],
            18,
            PEARL,
            |q| p3(-q.y, q.x, q.z),
        );
        keyboard(pn, &mut s, build.keys, (-258.0, 258.0), 6.0, (-10.0, 46.0));
        s.mirror(floor + 14.0, 70.0, 0.18);
        s.show(&pn.p.with_clip_rect(area));
        return;
    }
    const HALF: f32 = 270.0;
    const DEEP: f32 = 36.0;
    s.shadow(p3(0.0, floor, 10.0), 860.0, 210.0, 0.75);
    s.block(p3(-HALF - 6.0, -13.0, -DEEP), p3(HALF + 6.0, 13.0, DEEP), rgb(0x3a1512));
    // The covers, with the room running over the metal.
    s.gloss = 0.9;
    let ends = [(0.0, 0.0), (0.012, 0.62), (0.04, 1.0), (0.25, 1.0), (0.5, 1.0), (0.75, 1.0), (0.96, 1.0), (0.988, 0.62), (1.0, 0.0f32)];
    let shine = [0x8f979f, 0xe9edf0, 0xfdfefe, 0xaab2ba, 0xd3d9de, 0xf4f6f8, 0x9aa2aa, 0x737b84, 0x5c636b].map(rgb);
    for up in [-1.0f32, 1.0] {
        s.sheet(
            ends.len(),
            shine.len(),
            |i, j| {
                let (sn, c) = (j as f32 / (shine.len() - 1) as f32 * std::f32::consts::PI).sin_cos();
                p3(-HALF + 2.0 * HALF * ends[i].0, up * (13.0 + 27.0 * ends[i].1 * sn.powf(0.75)), (DEEP - 3.0) * c)
            },
            |_, j| if up > 0.0 { shine[j] } else { shade(shine[j], -0.30) },
        );
    }
    s.gloss = 0.5;
    let holes = match model {
        7 => 10,
        8 => 12,
        9 => 20,
        10 => 14,
        _ => 18,
    };
    let step = (2.0 * HALF - 16.0) / holes as f32;
    s.bias = -8.0;
    for k in 0..holes {
        let hx = -HALF + 8.0 + k as f32 * step;
        let on = heard(pn, low + k * (high + 1 - low) / holes, low + (k + 1) * (high + 1 - low) / holes).min(1.0);
        let q = |dx: f32, y: f32| p3(hx + dx, y, DEEP + 0.5);
        let (up, down) = (between(rgb(0x050102), TEAL, on), between(rgb(0x1c0a0a), shade(TEAL, 0.35), on));
        s.plain([q(2.5, 9.5), q(step - 2.5, 9.5), q(step - 2.5, -9.5), q(2.5, -9.5)], [up, up, down, down]);
        if on > 0.02 {
            // Breath that comes out of the hole.
            s.glow(p3(hx + step * 0.5, 0.0, DEEP + 12.0), 28.0 + 12.0 * wind, clear(TEAL, 0.55 * on));
        }
    }
    s.bias = 0.0;
    for side in [-1.0f32, 1.0] {
        // A hand from each side: fingers over the upper cover, the thumb below, the palm outside.
        let at = side * (HALF + 54.0 - 40.0 * closed);
        let skin = rgb(0xe0a578);
        s.gloss = 0.06;
        s.ambient = 0.50;
        // A finger is a round limb along a bow, thinner at its tip.
        let limb = |s: &mut Scene, from: P3, over: P3, to: P3, r0: f32, r1: f32, c: Color32| {
            let line = |t: f32| from * ((1.0 - t) * (1.0 - t)) + over * (2.0 * t * (1.0 - t)) + to * (t * t);
            const N: usize = 13;
            const M: usize = 15;
            s.sheet(
                M,
                N,
                |i, j| {
                    let t = j as f32 / (N - 1) as f32;
                    let mid = line(t);
                    let along = (line((t + 0.02).min(1.0)) - line((t - 0.02).max(0.0))).unit();
                    let a = along.cross(p3(0.0, 0.0, 1.0)).unit();
                    let b = along.cross(a);
                    // Round at the tip.
                    let tip = ((1.0 - t) / 0.16).min(1.0);
                    let r = (r0 + (r1 - r0) * t) * (1.0 - (1.0 - tip).powi(2)).max(0.0).sqrt();
                    let (sn, cs) = (i as f32 / (M - 1) as f32 * TAU).sin_cos();
                    mid + a * (r * cs) + b * (r * sn)
                },
                |_, j| between(shade(c, -0.10), rgb(0xf0b08c), (j as f32 / N as f32).powi(3)),
            );
        };
        // The back of the hand and the arm in its sleeve.
        limb(&mut s, p3(at + side * 150.0, -6.0, -8.0), p3(at + side * 70.0, 4.0, -8.0), p3(at - side * 6.0, 4.0, -4.0), 30.0, 43.0, skin);
        for f in (0..4).rev() {
            let q = f as f32;
            let long = 92.0 - 8.0 * (q - 1.4).abs();
            let z = 36.0 - 24.0 * q;
            let knuckle = p3(at + side * 26.0, 24.0 + 4.0 * (q - 1.5).cos(), z * 0.9);
            let tip = p3(at + side * 26.0 - side * long, 37.0 - 0.10 * z, z);
            limb(&mut s, knuckle, p3(at - side * 24.0, 60.0, z), tip, 14.0, 10.5, shade(skin, 0.05 - 0.04 * q));
        }
        limb(
            &mut s,
            p3(at + side * 34.0, -18.0, 24.0),
            p3(at - side * 8.0, -44.0, 42.0),
            p3(at - side * 62.0, -24.0, 40.0),
            18.0,
            12.0,
            skin,
        );
    }
    let cam = s.cam;
    s.show(&pn.p.with_clip_rect(area));
    let put = |q: P3| {
        let q = cam.see(q).0 - pn.origin;
        (q.x, q.y)
    };
    if holes <= 14 {
        for k in 0..holes {
            let q = put(p3(-HALF + 8.0 + (k as f32 + 0.5) * step, 30.0, 26.0));
            pn.text(q.0, q.1, 11.5, Al::Mid, rgb(0x22272d), &(k + 1).to_string());
        }
    }
}

/// Bamboo pipes that stand in a round bowl of lacquer.
fn bamboo(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, low: usize, high: usize) {
    const N: usize = 17;
    let (mut s, area) = on_stage(pn, x, y, w, h, 128.0, 0.30);
    s.shadow(p3(0.0, -46.0, 0.0), 330.0, 250.0, 0.75);
    s.gloss = 0.85;
    let bowl = [(-46.0, 0.0), (-46.0, 40.0), (-40.0, 44.0), (-32.0, 40.0), (-20.0, 74.0), (-4.0, 92.0), (8.0, 96.0), (12.0, 95.0)];
    s.lathe(p3(0.0, 0.0, 0.0), &bowl, 40, rgb(0x8c1f1c), |q| q);
    s.lathe(p3(0.0, 0.0, 0.0), &[(8.0, 98.0), (14.0, 98.0), (14.0, 0.0)], 40, GOLD, |q| q);
    s.lathe(
        p3(88.0, -8.0, 26.0),
        &[(0.0, 13.0), (30.0, 9.0), (64.0, 8.0), (70.0, 10.0), (74.0, 9.0), (74.0, 0.0)],
        18,
        rgb(0x5a1512),
        |q| p3(q.y, q.x + 0.22 * q.y, q.z + 0.3 * q.y),
    );
    s.gloss = 0.35;
    for k in 0..N {
        let a = (k as f32 + 0.5) / N as f32 * TAU;
        let (sn, c) = a.sin_cos();
        let (px, pz) = (78.0 * c, 78.0 * sn);
        let tall = 58.0 + 36.0 * (0.5 - 0.5 * (a * 2.0 + 0.7).cos());
        let on = heard(pn, low + k * (high - low) / N, low + (k + 1) * (high - low) / N).min(1.0);
        let cane = between(rgb(0xd2a95c), rgb(0xfff0b8), on);
        s.lathe(
            p3(px, 14.0, pz),
            &[(0.0, 10.0), (tall * 0.38, 9.4), (tall * 0.40, 10.6), (tall * 0.43, 9.4), (tall, 9.0), (tall, 5.6)],
            12,
            cane,
            |q| q,
        );
        s.lathe(p3(px, 14.0, pz), &[(tall - 1.0, 5.6), (tall - 1.0, 0.0)], 12, rgb(0x2a1808), |q| q);
        if sn > -0.35 {
            // The hole for the finger.
            s.bias = -14.0;
            let out = p3(c, 0.0, sn);
            let q = |u: f32, v: f32| p3(px, 14.0 + 15.0 + v, pz) + out * 9.8 + p3(-sn, 0.0, c) * u;
            let ink = between(rgb(0x1a0f06), TEAL, on);
            s.plain([q(-2.2, 6.0), q(2.2, 6.0), q(2.2, -6.0), q(-2.2, -6.0)], [ink; 4]);
            s.bias = 0.0;
        }
        if on > 0.03 {
            // The pipe breathes out at its upper end.
            s.glow(p3(px, 18.0 + tall, pz), 26.0, clear(rgb(0xffd890), 0.55 * on));
        }
    }
    s.mirror(-46.0, 50.0, 0.20);
    s.show(&pn.p.with_clip_rect(area));
}

/// A harmonium, its bellows behind the keys: they stand open as far as there is wind in them.
fn table(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let wind = pn.probe(WIND).clamp(0.0, 1.2);
    let place = pn.probe(PLACE).clamp(0.0, 1.0);
    let wood = if pn.pick_of(MODEL) == 13 { rgb(0x6b3318) } else { rgb(0xa35a28) };
    let (mut s, area) = on_stage(pn, x, y, w, h, 90.0, 0.50);
    const HALF: f32 = 318.0;
    let (low, top, back, front) = (-60.0, 0.0, -74.0, 74.0);
    s.shadow(p3(0.0, low, 8.0), 860.0, 300.0, 0.75);
    s.block(p3(-HALF, low, back), p3(HALF, top, front), wood);
    // Side boards and the rail in front of the keys.
    for side in [-1.0, 1.0] {
        s.block(p3(side * HALF, top, -20.0), p3(side * (HALF - 18.0), top + 16.0, front), shade(wood, 0.10));
    }
    s.block(p3(-HALF, top, -22.0), p3(HALF, top + 18.0, -10.0), shade(wood, 0.14));
    keyboard(pn, &mut s, BUILDS[pn.pick_of(MODEL).min(15)].keys, (-HALF + 20.0, HALF - 20.0), top, (-8.0, 70.0));
    // The bellows at the back.
    let rise = 16.0 + 40.0 * place;
    const FOLDS: usize = 5;
    let warm = between(rgb(0x6e1f24), rgb(0xff8a3a), 0.35 * wind.min(1.0));
    s.bias = 30.0;
    for k in 0..FOLDS {
        let at = |t: f32| top + rise * (k as f32 + t) / FOLDS as f32;
        let ring = |y: f32, less: f32| {
            let (hx, z0, z1) = (HALF - 26.0 - less, back + 2.0 + less, -26.0 - less);
            [p3(-hx, y, z1), p3(hx, y, z1), p3(hx, y, z0), p3(-hx, y, z0)]
        };
        for (y0, l0, y1, l1, c) in [(at(0.0), 7.0, at(0.5), 0.0, warm), (at(0.5), 0.0, at(1.0), 7.0, rgb(0x8f2a30))] {
            let (a, b) = (ring(y0, l0), ring(y1, l1));
            let sides: [[P3; 4]; 4] = std::array::from_fn(|i| [a[i], a[(i + 1) % 4], b[(i + 1) % 4], b[i]]);
            s.solid(&sides, c);
        }
    }
    s.block(p3(-HALF + 18.0, top + rise, back - 2.0), p3(HALF - 18.0, top + rise + 9.0, -22.0), shade(wood, 0.06));
    s.bias = 0.0;
    // Grain of the wood.
    s.bias = -4.0;
    for k in 0..9 {
        let q = k as f32;
        let gy = low + 5.0 + q * 6.2;
        let from = -HALF + 6.0 + (q * 137.0) % 190.0;
        let line: Vec<P3> = (0..=12)
            .map(|i| i as f32 / 12.0)
            .map(|u| p3(from + u * (430.0 - 30.0 * (q % 3.0)), gy + 1.6 * (u * 9.0 + q).sin(), front + 0.4))
            .collect();
        s.path(&line, 1.1, clear(shade(wood, -0.45), 0.55));
    }
    // Sound holes, with the light of the tongues behind them.
    for k in 0..7 {
        let gx = -HALF + 54.0 + k as f32 * (2.0 * HALF - 108.0) / 6.0;
        let at = |r: f32, a: f32, z: f32| p3(gx + r * a.cos(), low + 28.0 + r * a.sin(), front + z);
        let ink = between(rgb(0x140604), rgb(0xffa040), 0.75 * wind.min(1.0));
        for i in 0..12 {
            let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU);
            s.plain(
                [at(0.0, a, 0.6), at(15.0, a, 0.6), at(15.0, b, 0.6), at(15.0, b, 0.6)],
                [ink, rgb(0x140604), rgb(0x140604), rgb(0x140604)],
            );
        }
        s.bias = -8.0;
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU + 0.26;
            s.path(&[at(0.0, a, 1.0), at(15.0, a, 1.0)], 2.6, shade(wood, 0.22));
        }
        let ring: Vec<P3> = (0..=20).map(|i| at(15.5, i as f32 / 20.0 * TAU, 1.0)).collect();
        s.path(&ring, 1.8, GOLD);
        if wind > 0.03 {
            s.glow(at(0.0, 0.0, 6.0), 34.0, clear(rgb(0xff9a3c), 0.40 * wind));
        }
        s.bias = -4.0;
    }
    s.bias = 0.0;
    s.mirror(low, 60.0, 0.20);
    s.show(&pn.p.with_clip_rect(area));
}

fn title(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pearl(pn, x, y, w, h, LACQUER);
    pn.frame(x + 5.0, y + 5.0, w - 10.0, h - 10.0, 7.0, 1.5, GOLD);
    pn.write(Face::Poster, x + w / 2.0, y + 38.0, 26.0, Al::Mid, PEARL, "SQUEEZEWRIGHT");
    for s in [-1.0, 1.0] {
        pn.line((x + w / 2.0 + s * 12.0, y + 62.0), (x + w / 2.0 + s * 100.0, y + 62.0), 1.5, GOLD);
    }
    pn.circle(x + w / 2.0, y + 62.0, 3.5, GOLD);
    pn.pick_bare(MODEL, x + 24.0, y + 80.0, w - 48.0);
    // Wind gauge.
    let p = pn.probe(WIND).clamp(0.0, 1.2) / 1.2;
    let (cx, cy, r) = (x + w / 2.0, y + 176.0, 52.0);
    let arc = |from: f32, to: f32| {
        (0..=20)
            .map(|k| {
                let a = std::f32::consts::PI * (1.0 + from + (to - from) * k as f32 / 20.0);
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect::<Vec<_>>()
    };
    pn.path(&arc(0.0, 1.0), 6.0, clear(DARK, 0.8));
    pn.path(&arc(0.0, p.max(0.002)), 6.0, GOLD);
    let a = std::f32::consts::PI * (1.0 + p);
    pn.line((cx, cy - 2.0), (cx + (r - 10.0) * a.cos(), cy + (r - 10.0) * a.sin()), 2.0, PEARL);
    pn.circle(cx, cy - 2.0, 4.0, PEARL);
    pn.text(x + 34.0, y + 170.0, 11.0, Al::Left, PEARL, "Wind");
    let _ = MODELS;
}

/// The register buttons with their dots: three fields for 4, 8 and 16 foot.
fn registers(pn: &mut Panel, x: f32, y: f32) {
    let now = pn.pick_of(REGISTER);
    let bw = 1168.0 / 13.0;
    for k in 0..13 {
        let bx = x + k as f32 * bw;
        let r = pn.touch(("register", k), pn.rect(bx, y, bw - 4.0, 66.0), Sense::click());
        if r.clicked() {
            pn.set(REGISTER, k as f32);
        }
        let on = now == k;
        pn.grad(
            bx,
            y,
            bw - 4.0,
            66.0,
            8.0,
            if on {
                rgb(0xfff8ea)
            } else if r.hovered() {
                rgb(0xd9c8b0)
            } else {
                rgb(0xbfae97)
            },
            if on { rgb(0xe6cfa4) } else { rgb(0x96846e) },
        );
        if on {
            pn.frame(bx, y, bw - 4.0, 66.0, 8.0, 2.0, GOLD);
        }
        let mask = if k == 0 { (0..RANKS).fold(0u8, |m, i| m | (pn.on(R1 as usize + i) as u8) << i) } else { DRAWN[k] };
        let (cx, cy, q) = (bx + bw / 2.0 - 2.0, y + 26.0, 20.0);
        pn.circle(cx, cy, q + 1.5, DARK);
        pn.circle(cx, cy, q, PEARL);
        for d in [-1.0f32, 1.0] {
            let half = (q * q - (d * 6.7) * (d * 6.7)).sqrt();
            pn.line((cx - half, cy + d * 6.7), (cx + half, cy + d * 6.7), 1.0, DARK);
        }
        let dot = |dx: f32, dy: f32| pn.circle(cx + dx, cy + dy, 3.0, DARK);
        for (i, (dx, dy)) in [(0.0, 13.0), (0.0, 0.0), (8.0, 0.0), (-8.0, 0.0), (0.0, -13.0)].into_iter().enumerate() {
            if mask >> i & 1 == 1 {
                dot(dx, dy);
            }
        }
        pn.text(cx, y + 56.0, 10.5, Al::Mid, DARK, REGISTERS[k]);
    }
}

fn zones(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let black = |k: i32| matches!(k.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
    let whites = (24..=96).filter(|k| !black(*k)).count() as f32;
    let place = |k: i32| x + w * (24..k.clamp(24, 97)).filter(|j| !black(*j)).count() as f32 / whites;
    let split = pn.v(SPLIT) as i32;
    let parts = match pn.pick_of(LEFT) {
        0 => vec![(24, 97, "Right hand", GOLD)],
        1 => vec![(24, split, "Free bass", TEAL), (split, 97, "Right hand", GOLD)],
        2 => vec![
            (24, 36, "Thirds", rgb(0x2f8a7c)),
            (36, split.min(48), "Bass notes", TEAL),
            (48, split, "Chords", rgb(0x86d6ca)),
            (split, 97, "Right hand", GOLD),
        ],
        _ => vec![(24, split, "Chords for the left hand", TEAL), (split, 97, "Right hand", GOLD)],
    };
    for (a, b, name, c) in parts {
        let (l, r) = (place(a), place(b));
        if r - l > 4.0 {
            pn.fill(l + 1.0, y - 3.0, r - l - 2.0, 13.0, 3.0, shade(c, -0.1));
            if r - l > 54.0 {
                pn.text((l + r) / 2.0, y + 3.2, 10.0, Al::Mid, DARK, name);
            }
        }
    }
}

fn steel(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 572.0, 278.0, "Tongues");
    // The five ranks as plates with their tongues; a click opens them by hand.
    let mask = if pn.pick_of(REGISTER) == 0 {
        (0..RANKS).fold(0u8, |m, i| m | (pn.on(R1 as usize + i) as u8) << i)
    } else {
        DRAWN[pn.pick_of(REGISTER).min(12)]
    };
    let tremolo = pn.v(MUSETTE);
    for k in 0..RANKS {
        let (bx, by) = (30.0 + k as f32 * 110.0, y + 34.0);
        let on = mask >> k & 1 == 1;
        let r = pn.touch(("rank", k), pn.rect(bx, by, 102.0, 60.0), Sense::click());
        if r.clicked() {
            // The hand takes over what the register had drawn.
            for i in 0..RANKS {
                let is = mask >> i & 1 == 1;
                pn.set(R1 as usize + i, (is != (i == k)) as u8 as f32);
            }
            pn.set(REGISTER, 0.0);
        }
        pn.grad(bx, by, 102.0, 60.0, 5.0, if on { rgb(0xdfe3e6) } else { rgb(0x6d6468) }, if on { rgb(0x9da3a8) } else { rgb(0x4a4246) });
        let long = [82.0, 60.0, 60.0, 60.0, 40.0][k];
        let wind = if on { pn.probe(WIND).min(1.0) } else { 0.0 };
        for i in 0..2 {
            let ty = by + 13.0 + i as f32 * 20.0;
            pn.fill(bx + 10.0, ty, long, 11.0, 1.0, rgb(0x171012));
            // The tongue swings when there is wind.
            let shake =
                if wind > 0.02 { 2.4 * wind * (pn.time as f32 % 100.0 * (34.0 + 9.0 * k as f32) + i as f32 * 2.0).sin() } else { 0.0 };
            pn.shape(
                &[
                    (bx + 10.0, ty + 1.5),
                    (bx + 10.0 + long * 0.97, ty + 3.0 + shake),
                    (bx + 10.0 + long * 0.97, ty + 8.0 + shake),
                    (bx + 10.0, ty + 9.5),
                ],
                if on { rgb(0xb9d2dc) } else { rgb(0x857d80) },
            );
            pn.circle(bx + 9.0, ty + 5.5, 4.0, rgb(0xb08a3a));
        }
        let cents = match k {
            0 => -pn.v(OCTAVE),
            2 => tremolo,
            3 => -0.9 * tremolo,
            4 => pn.v(OCTAVE),
            _ => 0.0,
        };
        pn.text(
            bx + 51.0,
            by + 52.0,
            11.0,
            Al::Mid,
            if on { DARK } else { PEARL },
            &format!("{}  {cents:+.0} c", ["16'", "8'", "8'", "8'", "4'"][k]),
        );
        pn.knob(V1 as usize + k, bx + 51.0, y + 124.0, 17.0);
    }
    pn.line((30.0, y + 168.0), (574.0, y + 168.0), 1.0, clear(th.ink, 0.15));
    // The beating of the tongues is what one hears first.
    pn.knob(MUSETTE, 66.0, y + 209.0, 27.0);
    pn.knob_grid(
        &[EVEN as usize, OCTAVE as usize, AGE as usize, SPEAK as usize, EDGE as usize, DROP as usize],
        108.0,
        y + 212.0,
        474.0,
        6,
        19.0,
        70.0,
    );

    pn.group(596.0, y, 588.0, 134.0, "Body and hands");
    pn.knob(BODY, 648.0, y + 66.0, 27.0);
    pn.knob_grid(
        &[CHAMBER as usize, GRILLE as usize, HANDS as usize, FLUTTER as usize, FLUTTER_SPEED as usize, WIDTH as usize],
        692.0,
        y + 69.0,
        486.0,
        6,
        19.0,
        70.0,
    );
    pn.group(596.0, y + 142.0, 210.0, 136.0, "Noises");
    pn.knob_grid(&[AIR as usize, CLACK as usize, CREAK as usize], 602.0, y + 206.0, 198.0, 3, 19.0, 70.0);
    pn.group(814.0, y + 142.0, 370.0, 136.0, "Microphone and amp");
    pn.pick_bare(CABINET, 1000.0, y + 150.0, 172.0);
    pn.knob_grid(&[AMP as usize, DRIVE as usize, BASS as usize, TREBLE as usize, LEVEL as usize], 820.0, y + 212.0, 358.0, 5, 19.0, 70.0);
}

fn wind(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 640.0, 278.0, "Bellows");
    pn.choice(SOURCE, 30.0, y + 34.0, 612.0, 27.0);
    pn.knob_grid(
        &[PRESS as usize, TOUCH as usize, PHRASE as usize, PHRASE_TIME as usize, LENGTH as usize, TURN as usize],
        24.0,
        y + 104.0,
        624.0,
        6,
        22.0,
        70.0,
    );
    // What the wind did in the last seconds.
    pn.glass(30.0, y + 160.0, 612.0, 104.0);
    let at = pn.probe(PAST_AT) as usize;
    let line: Vec<(f32, f32)> = (0..LONG)
        .map(|k| {
            (34.0 + k as f32 * 604.0 / (LONG - 1) as f32, y + 258.0 - 88.0 * (pn.probe(PAST + (at + 1 + k) % LONG) / 1.2).clamp(0.0, 1.0))
        })
        .collect();
    pn.path(&line, 2.2, GOLD);
    pn.text(40.0, y + 172.0, 11.0, Al::Left, th.dim, "The wind of the last five seconds");

    pn.group(664.0, y, 520.0, 136.0, "Bellows shake");
    pn.choice(SHAKE, 676.0, y + 34.0, 496.0, 25.0);
    let shake = pn.pick_of(SHAKE).min(5);
    let strokes = STROKES[shake];
    for k in 0..12 {
        let high = if shake == 0 { 0.0 } else { strokes[k % strokes.len()] };
        let bx = 680.0 + k as f32 * 19.0;
        pn.fill(bx, y + 72.0, 15.0, 50.0, 2.0, clear(DARK, 0.6));
        pn.fill(bx, y + 122.0 - 50.0 * high, 15.0, 50.0 * high, 2.0, if k % 2 == 0 { GOLD } else { TEAL });
    }
    pn.pick(SHAKE_STEP, 924.0, y + 88.0, 134.0);
    pn.knob(SHAKE_DEEP, 1122.0, y + 94.0, 18.0);
    let _ = SHAKES;
    pn.group(664.0, y + 144.0, 520.0, 134.0, "Mouth");
    pn.knob_grid(
        &[VIB_DEEP as usize, VIB_SPEED as usize, VIB_WAIT as usize, SCOOP as usize, SCOOP_TIME as usize, BESIDE as usize],
        670.0,
        y + 198.0,
        508.0,
        6,
        19.0,
        70.0,
    );
    pn.switch(LEGATO, 780.0, y + 258.0);
}

fn left(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 700.0, 278.0, "Left hand");
    pn.choice(LEFT, 30.0, y + 34.0, 420.0, 26.0);
    let found = pn.probe(FOUND);
    let name =
        if found >= 0.0 { format!("{} {}", NOTES[found as usize % 12], CHORDS[(found as usize / 12).min(9)].0) } else { "no chord".into() };
    pn.glass(462.0, y + 32.0, 240.0, 30.0);
    pn.write(Face::Round, 582.0, y + 47.0, 16.0, Al::Mid, if found >= 0.0 { GOLD } else { th.dim }, &name);
    pn.text(32.0, y + 84.0, 11.5, Al::Left, th.dim, "Rhythm");
    let now = pn.pick_of(RHYTHM);
    for k in 0..RHYTHMS.len() {
        if pn.button(RHYTHMS[k].name, 30.0 + (k % 7) as f32 * 96.6, y + 96.0 + (k / 7) as f32 * 28.0, 93.0, 25.0, now == k) {
            pn.set(RHYTHM, k as f32);
        }
    }
    // The pattern as a small score: basses below, chords above.
    let r = &RHYTHMS[now.min(RHYTHMS.len() - 1)];
    pn.glass(30.0, y + 160.0, 672.0, 104.0);
    let x = |beat: f32| 78.0 + beat / r.beats * 612.0;
    for (k, name) in ["Chord", "Fifth", "Third", "Root"].iter().enumerate() {
        pn.text(38.0, y + 176.0 + k as f32 * 24.0, 11.0, Al::Left, th.dim, name);
        pn.line((78.0, y + 188.0 + k as f32 * 24.0), (692.0, y + 188.0 + k as f32 * 24.0), 1.0, clear(th.ink, 0.07));
    }
    for k in 0..=(r.beats as usize) {
        pn.line((x(k as f32), y + 166.0), (x(k as f32), y + 258.0), 1.0, clear(th.ink, if k == 0 { 0.3 } else { 0.12 }));
    }
    for (when, what, long, vel) in r.hits {
        let row = match what {
            Hit::Chord => 0.0,
            Hit::Fifth => 1.0,
            Hit::Third => 2.0,
            Hit::Root => 3.0,
        };
        let w = (long / r.beats * 612.0).max(6.0) - 2.0;
        pn.fill(x(*when) + 1.0, y + 168.0 + row * 24.0, w, 16.0, 4.0, clear(if row == 0.0 { TEAL } else { GOLD }, 0.35 + 0.65 * vel));
    }
    if r.hits.is_empty() {
        pn.text(384.0, y + 212.0, 13.0, Al::Mid, th.dim, "The chord sounds as long as it is held");
    }

    pn.group(724.0, y, 460.0, 136.0, "Bass and chords");
    pn.choice(L_REG, 736.0, y + 34.0, 436.0, 25.0);
    pn.knob_grid(&[SPLIT as usize, SWING as usize, L_LEVEL as usize, C_LEVEL as usize], 730.0, y + 92.0, 448.0, 4, 18.0, 70.0);
    pn.group(724.0, y + 144.0, 460.0, 134.0, "Drones");
    pn.choice(DRONE, 736.0, y + 178.0, 436.0, 25.0);
    pn.knob_grid(&[DRONE_KEY as usize, D_LEVEL as usize], 730.0, y + 236.0, 224.0, 2, 18.0, 70.0);
    pn.text(964.0, y + 232.0, 11.5, Al::Left, th.dim, "They sound while any key is held,");
    pn.text(964.0, y + 248.0, 11.5, Al::Left, th.dim, "as long as the bellows move.");
}

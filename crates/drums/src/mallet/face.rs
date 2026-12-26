//! The face of Malletwright: a blueprint that has come to life. The two bodies stand on the drawing
//! board as models in space, with the spring between them. They bend the way they swing, only
//! slower, the spring carries the push from one to the other, and what strikes, hears and joins
//! them can be moved.

use super::P::*;
use super::bodies::{self, MOST, OWN, Partial};
use super::couple::{BOTH, Joined};
use super::{DEFS, P, PER_BODY, Shape};
use wright_core::face::light::{self, Camera, P3, Scene, p3};
use wright_core::face::*;

const BOARD: Color32 = rgb(0x0f3b6d);
const PALE: Color32 = rgb(0xf2f7ff);
const CORAL: Color32 = rgb(0xffb38a);
/// Half the width of a body in the drawing.
const HALF: f32 = 168.0;

fn of(p: P, b: usize) -> usize {
    p as usize + b * PER_BODY
}

pub fn draw(pn: &mut Panel) {
    let hz = pn.probe(0);
    if hz > 5.0 {
        pn.set_num("hz", hz);
    } else if pn.num("hz") < 5.0 {
        pn.set_num("hz", 261.63);
    }
    let shape = Shape::of(&|p| pn.v(p));
    let own = pn.shared.array("own").filter(|t| t.len() >= 2 * OWN).unwrap_or_else(bodies::drawing);
    let mut list = [Joined::default(); BOTH];
    let n = shape.solve(pn.num("hz"), 48_000.0, &own, &mut list);
    let list = &list[..n];

    board(pn, 16.0, 12.0, 1088.0, 368.0);
    let area = pn.rect(21.0, 17.0, 1078.0, 358.0);
    let sway = pn.sway(area);
    // One unit is one point in the middle of the board.
    let cam = Camera::new(pn.at(560.0, 196.0), 1.0).away(1500.0).turn(0.07 * sway.x, 0.46 + 0.07 * sway.y);
    let mut s = Scene::new(cam);
    s.gloss = 0.35;
    s.ambient = 0.46;
    floor(&mut s);
    let marks = [body(pn, &mut s, 0, &shape, &own, list), body(pn, &mut s, 1, &shape, &own, list)];
    let push = list.iter().enumerate().map(|(k, _)| pn.probe(100 + k).max(0.0)).sum::<f32>().sqrt().min(1.0);
    spring(pn, &mut s, [&marks[0], &marks[1]], push);
    s.show(&pn.p.with_clip_rect(area));
    marks.iter().for_each(|m| tools(pn, m));
    middle(pn, 560.0);
    partials(pn, 30.0, 306.0, 1060.0, 62.0, list);

    knobs_of(pn, 0, 16.0, 390.0);
    knobs_of(pn, 1, 566.0, 390.0);
    exciters(pn, 16.0, 506.0);
}

fn board(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, rgb(0x0f3b6d));
    for k in 1..(w / 16.0) as usize {
        pn.line((x + k as f32 * 16.0, y), (x + k as f32 * 16.0, y + h), 1.0, clear(PALE, if k % 5 == 0 { 0.09 } else { 0.04 }));
    }
    for k in 1..=(h / 16.0) as usize {
        pn.line((x, y + k as f32 * 16.0), (x + w, y + k as f32 * 16.0), 1.0, clear(PALE, if k % 5 == 0 { 0.09 } else { 0.04 }));
    }
    pn.frame(x, y, w, h, 0.0, 1.5, clear(PALE, 0.8));
    pn.frame(x + 4.0, y + 4.0, w - 8.0, h - 8.0, 0.0, 1.0, clear(PALE, 0.35));
}

/// A box with its name written into the frame, as on a drawing.
fn sheet(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y, w, h, 0.0, clear(rgb(0x0f3b6d), 0.55));
    pn.frame(x, y, w, h, 0.0, 1.0, clear(PALE, 0.55));
    let wide = name.len() as f32 * 7.4 + 12.0;
    pn.fill(x + 10.0, y - 7.0, wide, 14.0, 0.0, pn.th.back);
    pn.title(x + 16.0, y, 12.5, Al::Left, PALE, name);
}

fn middle(pn: &mut Panel, cx: f32) {
    pn.slider(SHARE, cx - 88.0, 40.0, 176.0);
    pn.slider(BLEND, cx - 88.0, 78.0, 176.0);
    // How firmly the two hold on to each other is what this instrument is about.
    pn.knob(COUPLE, cx, 148.0, 36.0);
    pn.knob(WEIGHT, cx - 76.0, 196.0, 15.0);
    pn.knob(SPREAD, cx + 76.0, 196.0, 15.0);
}

/// Radius of the skins in the drawing.
const SKIN: f32 = 132.0;

/// Where a place on a body lies in space, from its middle. `side` is -1 or 1.
fn place(kind: usize, pos: f32, side: f32) -> P3 {
    let round = |line| {
        let (r, y) = flank(line, pos);
        p3(side * r, -y, 0.0)
    };
    match kind {
        // From the rim up to the crown.
        8 => round(BELL_LINE),
        9 => round(BOWL_LINE),
        10 => round(GLASS_LINE),
        5 | 6 => p3(side * SKIN * (1.0 - pos), 0.0, 0.0),
        _ => p3(side * HALF * (1.0 - pos), 0.0, 0.0),
    }
}

/// Half widths and heights of round things from the open edge on.
const BELL_LINE: &[(f32, f32)] = &[(104.0, 62.0), (86.0, 44.0), (70.0, 14.0), (62.0, -24.0), (52.0, -56.0), (30.0, -72.0), (0.0, -76.0)];
const BOWL_LINE: &[(f32, f32)] = &[(118.0, -34.0), (120.0, -10.0), (108.0, 20.0), (80.0, 44.0), (44.0, 56.0), (0.0, 58.0)];
const GLASS_LINE: &[(f32, f32)] = &[(54.0, -80.0), (64.0, -48.0), (62.0, -18.0), (42.0, 10.0), (12.0, 22.0), (5.0, 26.0)];

fn flank(line: &[(f32, f32)], pos: f32) -> (f32, f32) {
    let at = pos.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (at as usize).min(line.len() - 2);
    let f = at - i as f32;
    (line[i].0 + (line[i + 1].0 - line[i].0) * f, line[i].1 + (line[i + 1].1 - line[i].1) * f)
}

/// What acts on a body, for the things that are drawn over the scene.
struct Marks {
    kind: usize,
    side: f32,
    /// Where it is struck and heard, in the window.
    hit: (f32, f32),
    ear: (f32, f32),
    struck: f32,
    heard: f32,
    /// Where the spring is fixed, and from where on its wire goes down.
    joint: P3,
    down: P3,
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    (0..=48)
        .map(|k| (from + (to - from) * k as f32 / 48.0) * std::f32::consts::TAU)
        .map(|a| (cx + rx * a.cos(), cy + ry * a.sin()))
        .collect()
}

/// Puts a body into the scene and lets the hand move what acts on it.
fn body(pn: &mut Panel, s: &mut Scene, b: usize, shape: &Shape, own: &[f32], list: &[Joined]) -> Marks {
    let middle = p3(if b == 0 { -324.0 } else { 324.0 }, 0.0, 0.0);
    let (cx, cy) = (560.0 + middle.x, 196.0);
    let kind = pn.pick_of(of(A_KIND, b));
    let color = if b == 0 { PALE } else { CORAL };
    let side = if b == 0 { -1.0 } else { 1.0 };
    pn.title(
        if b == 0 { 32.0 } else { 1088.0 },
        38.0,
        24.0,
        if b == 0 { Al::Left } else { Al::Right },
        color,
        if b == 0 { "I" } else { "II" },
    );
    pn.pick_bare(of(A_KIND, b), if b == 0 { 58.0 } else { 902.0 }, 27.0, 150.0);

    // How much each of the first ways of swinging moves now, taken from the sound.
    let mut parts = [Partial::default(); MOST];
    let count = shape.partials(b, own, &mut parts);
    let note = pn.num("hz") * ((pn.v(of(A_TUNE, b)) + pn.v(of(A_FINE, b)) / 100.0) / 12.0).exp2();
    let mut swing = [0f32; 6];
    for (i, s) in swing.iter_mut().enumerate().take(count) {
        let f = note * parts[i].ratio;
        let near = list.iter().enumerate().min_by(|x, y| (x.1.freq - f).abs().total_cmp(&(y.1.freq - f).abs()));
        if let Some((k, o)) = near {
            let share = if b == 0 { 1.0 - o.second } else { o.second };
            let turn = (pn.time as f32 * (0.9 + 0.7 * i as f32)).fract() * std::f32::consts::TAU;
            *s = (pn.probe(100 + k).max(0.0).sqrt() * share.sqrt()).min(1.2) * turn.sin() / (1.0 + 0.6 * i as f32);
        }
    }
    let still = pn.time == 0.0;
    if still {
        swing = [0.0; 6];
    }
    if kind == 13 {
        pencil(pn, cx, cy, color, own);
    } else {
        s.shadow(middle + p3(10.0, FLOOR, 0.0), 420.0, 190.0, 0.42);
        model(s, kind, middle, color, &swing);
    }

    // Things that can be moved: the mallet, the ear, the spring.
    let marks = [(A_HIT, side, -1.0), (A_HEAR, -side, -1.0), (if b == 0 { A_TOUCH } else { B_TOUCH }, -side, 1.0)];
    let slot = |k: usize| if k == 2 { marks[2].0 as usize } else { of(marks[k].0, b) };
    let (cam, origin) = (s.cam, pn.origin);
    let seen = move |pos: f32, side: f32| {
        let q = cam.see(middle + place(kind, pos, side)).0 - origin;
        (q.x, q.y)
    };
    let spots: [(f32, f32); 3] = std::array::from_fn(|k| seen(pn.v(slot(k)), marks[k].1));
    if kind != 13 {
        let r = pn.touch(("body", b), pn.rect(cx - HALF - 14.0, cy - 128.0, 2.0 * HALF + 28.0, 220.0), Sense::click_and_drag());
        let at = r.interact_pointer_pos().or(r.hover_pos()).map(|q| q - pn.origin);
        let name = if b == 0 { "held_a" } else { "held_b" };
        let nearest = |q: Vec2| {
            (0..3)
                .map(|k| (k, (q.x - spots[k].0).hypot(q.y - (spots[k].1 + [-34.0, -34.0, 24.0][k]))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|x| x.1 < 46.0)
                .map(|x| x.0)
        };
        if r.is_pointer_button_down_on() || r.dragged() {
            if pn.num(name) == 0.0
                && let Some(k) = at.and_then(nearest)
            {
                pn.set_num(name, k as f32 + 1.0);
            }
        } else {
            pn.set_num(name, 0.0);
        }
        if pn.num(name) > 0.0
            && let Some(q) = at
        {
            let k = pn.num(name) as usize - 1;
            // The place on the body that is nearest to the hand.
            let best = (0..=50).map(|i| i as f32 / 50.0).min_by(|x, y| {
                let far = |pos: f32| {
                    let (px, py) = seen(pos, marks[k].1);
                    (q.x - px).abs() + 0.6 * (q.y - py - [-34.0, -34.0, 24.0][k]).abs()
                };
                far(*x).total_cmp(&far(*y))
            });
            if let Some(x) = best {
                pn.set_norm(slot(k), x);
            }
        }
        let hot = if pn.num(name) > 0.0 { Some(pn.num(name) as usize - 1) } else { at.and_then(nearest) };
        if let Some(k) = hot {
            let i = slot(k);
            pn.text(cx, cy - 128.0, 11.5, Al::Mid, PALE, &format!("{} {}", DEFS[i].name, DEFS[i].text(pn.v(i), DEFS)));
        }
    }
    let struck = (std::f32::consts::FRAC_PI_4 * (1.0 + pn.v(SHARE))).sin_cos();
    let struck = if b == 0 { struck.1 } else { struck.0 };
    let heard = (std::f32::consts::FRAC_PI_4 * (1.0 + pn.v(BLEND))).sin_cos();
    let heard = if b == 0 { heard.1 } else { heard.0 };
    let at = middle + place(kind, pn.v(slot(2)), marks[2].1);
    let (joint, down) = match kind {
        // Over the skin to its edge and down there.
        5 | 6 => (at + p3(0.0, 5.0, 0.0), middle + p3(-side * 126.0, 5.0, 62.0)),
        8..=10 => (at, p3(at.x, at.y, 62.0)),
        13 => (at + p3(0.0, -46.0, 0.0), p3(at.x, -46.0, 62.0)),
        _ => (at + p3(0.0, -10.0, 0.0), p3(at.x, at.y - 10.0, 62.0)),
    };
    Marks { kind, side, hit: spots[0], ear: spots[1], struck, heard, joint, down }
}

/// The mallet, the air, the bow and the ear, over the scene.
fn tools(pn: &mut Panel, m: &Marks) {
    if m.kind == 13 {
        return;
    }
    // The ear: a small microphone that hangs from above.
    let (ex, ey) = m.ear;
    let c = clear(PALE, 0.30 + 0.70 * m.heard);
    let at = pn.at(ex, ey - 36.0);
    pn.line((ex, ey - 44.0), (ex, ey - 74.0), 2.4, c);
    light::ball(&pn.p, at, 9.0, between(BOARD, rgb(0xb9cbe4), 0.35 + 0.65 * m.heard), 1.0);
    for k in [-1.0f32, 0.0, 1.0] {
        let half = (81.0 - 14.0 * k * k).sqrt() - 1.5;
        pn.line((ex - half, ey - 36.0 + 3.6 * k), (ex + half, ey - 36.0 + 3.6 * k), 1.0, clear(BOARD, 0.55));
    }
    pn.fill(ex - 6.0, ey - 47.0, 12.0, 4.0, 1.5, c);
    for k in 0..3 {
        pn.path(
            &oval(ex, ey - 25.0, 7.0 + 6.0 * k as f32, 4.0 + 4.0 * k as f32, 0.08, 0.42),
            1.2,
            clear(PALE, m.heard * (0.7 - 0.2 * k as f32)),
        );
    }
    let ((x, y), side, level) = (m.hit, m.side, m.struck);
    if level < 0.03 {
        return;
    }
    let fresh = pn.probe(1).clamp(0.0, 1.0);
    let c = clear(PALE, 0.2 + 0.8 * level);
    if pn.v(MALLET) > -47.5 {
        // A soft mallet is large and fluffy, a hard one small.
        let hard = pn.v(HARD);
        let r = 15.0 - 8.0 * hard;
        let up = if pn.time == 0.0 { 20.0 } else { 3.0 + 24.0 * (1.0 - fresh) };
        let (hx, hy) = (x, y - r - up);
        // Its shadow on the body comes closer with it.
        light::halo(
            &pn.p,
            pn.at(x + 0.4 * up, y + 1.0),
            3.0,
            8.0 + 0.4 * up,
            Color32::from_black_alpha((110.0 * level * (1.0 - up / 50.0)) as u8),
        );
        if fresh > 0.02 {
            for k in 0..2 {
                let q = (1.0 - fresh) * 46.0 + 8.0 + 12.0 * k as f32;
                pn.path(&oval(x, y, q, q * 0.42, 0.0, 1.0), 1.6, clear(pn.th.accent, fresh * (0.9 - 0.4 * k as f32)));
            }
        }
        let (ox, oy) = (hx + side * 104.0, (hy - 50.0).max(60.0));
        pn.line((hx + 1.0, hy + 2.0), (ox + 1.0, oy + 2.0), 5.0, Color32::from_black_alpha((70.0 * level) as u8));
        pn.line((hx, hy), (ox, oy), 4.6, between(BOARD, rgb(0xa8bbd6), level));
        pn.line((hx, hy - 1.2), (ox, oy - 1.2), 1.4, between(BOARD, PALE, level));
        let wool = between(BOARD, between(rgb(0xffcf6a), rgb(0xeaf2ff), hard), level);
        if hard < 0.4 {
            light::halo(&pn.p, pn.at(hx, hy), r - 1.0, 5.0, clear(wool, 0.5));
        }
        light::ball(&pn.p, pn.at(hx, hy), r, wool, hard);
        for k in 0..(5.0 * (1.0 - hard)) as usize {
            // Yarn that is wound around it.
            let a = -0.9 + 0.42 * k as f32;
            pn.path(&oval(hx + 2.0 * a, hy, r * (0.30 + 0.16 * k as f32), r * 0.93, 0.28, 0.72), 1.0, clear(BOARD, 0.22 * level));
        }
    }
    if pn.v(AIR) > -47.5 {
        let lit = 0.35 + 0.65 * pn.probe(3).clamp(0.0, 1.0).sqrt();
        for k in 0..18 {
            let t = (pn.time as f32 * 0.9 + k as f32 * 0.618).fract();
            let spread = (k as f32 * 2.4).sin() * 20.0;
            let (px, py) = (x + spread * (0.3 + 0.7 * (1.0 - t)), y - 74.0 + 70.0 * t);
            pn.circle(px, py, 1.2 + 1.2 * t, clear(PALE, lit * level * (1.0 - t * 0.5)));
        }
    }
    if pn.v(BOW) > 0.003 {
        let go = (pn.time as f32 * 0.5).sin() * 26.0 * pn.probe(2).clamp(0.0, 1.0);
        let a = (x - 84.0 + go, y - 18.0);
        let e = (x + 84.0 + go, y + 8.0);
        pn.line(a, e, 3.4, clear(PALE, 0.35 * level));
        pn.line(a, e, 1.4, c);
        let points: Vec<(f32, f32)> = (0..=20)
            .map(|k| k as f32 / 20.0)
            .map(|t| (a.0 + (e.0 - a.0) * t, a.1 + (e.1 - a.1) * t - 6.0 - 12.0 * (t * std::f32::consts::PI).sin()))
            .collect();
        pn.path(&points, 4.0, between(BOARD, rgb(0xd08a4a), level));
        pn.path(&points.iter().map(|q| (q.0, q.1 - 1.2)).collect::<Vec<_>>(), 1.0, clear(PALE, 0.6 * level));
    }
}

/// Height of the drawing board under the bodies.
const FLOOR: f32 = -84.0;

/// The lines of the board run away into the depth.
fn floor(s: &mut Scene) {
    s.bias = 400.0;
    let line = |s: &mut Scene, a: P3, b: P3, strong: f32| {
        // Four pieces, so that both ends fade.
        let at = |t: f32| a + (b - a) * t;
        for (t0, t1, f) in [(0.0, 0.12, 0.3), (0.12, 0.3, 0.75), (0.3, 0.7, 1.0), (0.7, 0.88, 0.75), (0.88, 1.0, 0.3)] {
            s.path(&[at(t0), at(t1)], 1.0, clear(PALE, strong * f));
        }
    };
    for k in -14..=14 {
        let x = k as f32 * 44.0;
        line(s, p3(x, FLOOR, -230.0), p3(x, FLOOR, 104.0), if k % 5 == 0 { 0.26 } else { 0.11 });
    }
    for k in 0..=7 {
        let z = 102.0 - k as f32 * 44.0;
        line(s, p3(-660.0, FLOOR, z), p3(660.0, FLOOR, z), if k % 4 == 1 { 0.26 } else { 0.11 });
    }
    s.bias = 0.0;
}

/// A body as a model: pale (or coral) stuff with the lines of the drawing along its edges.
fn model(s: &mut Scene, kind: usize, o: P3, color: Color32, swing: &[f32; 6]) {
    let pi = std::f32::consts::PI;
    let wave = |f: &dyn Fn(usize, f32) -> f32, u: f32| swing.iter().enumerate().map(|(i, a)| a * f(i, u)).sum::<f32>().clamp(-1.6, 1.6);
    // Its dark sides stay blue (or red) and do not become grey.
    let stuff = if color == PALE { rgb(0x9fc3ee) } else { rgb(0xf0936c) };
    let glass = clear(between(stuff, color, 0.4), 0.42);
    let dark = if color == PALE { rgb(0x1d4f8c) } else { rgb(0x6d3226) };
    let dim = |x: f32| between(dark, stuff, x);
    let faint = clear(color, 0.45);
    // An edge lies on top of the areas that meet there.
    let edge = |s: &mut Scene, points: &[P3], w: f32, c: Color32| {
        s.bias = -6.0;
        s.path(points, w, c);
        s.bias = 0.0;
    };
    let leg = |s: &mut Scene, x: f32, top: f32| {
        s.lathe(o + p3(x, FLOOR, 0.0), &[(0.0, 15.0), (4.0, 14.0), (6.0, 4.0), (top - FLOOR, 3.4)], 12, dim(0.42), |q| q);
    };
    match kind {
        0 => {
            // A string over two bridges on a sounding board.
            s.block(o + p3(-HALF - 18.0, -46.0, -30.0), o + p3(HALF + 18.0, -30.0, 30.0), dim(0.42));
            for x in [-HALF, HALF] {
                let q = |dx: f32, y: f32, z: f32| o + p3(x + dx, y, z);
                s.solid(
                    &[
                        [q(-9.0, -30.0, 22.0), q(9.0, -30.0, 22.0), q(0.0, 0.0, 16.0), q(0.0, 0.0, 16.0)],
                        [q(9.0, -30.0, 22.0), q(9.0, -30.0, -22.0), q(0.0, 0.0, -16.0), q(0.0, 0.0, 16.0)],
                        [q(-9.0, -30.0, -22.0), q(-9.0, -30.0, 22.0), q(0.0, 0.0, 16.0), q(0.0, 0.0, -16.0)],
                    ],
                    stuff,
                );
            }
            let y = |u: f32| 24.0 * wave(&|i, u| ((i + 1) as f32 * pi * u).sin(), u);
            let line = |k: f32| -> Vec<P3> {
                (0..=48).map(|i| i as f32 / 48.0).map(|u| o + p3(-HALF + 2.0 * HALF * u, 1.0 + k * y(u), 0.0)).collect()
            };
            for k in [-1.0, -0.5, 0.5] {
                edge(s, &line(k), 1.2, clear(color, 0.25));
            }
            edge(s, &line(1.0), 3.0, color);
        }
        1..=4 => {
            // A bar that lies on its cords, thinner in the middle: the hollow below decides on the
            // second partial.
            const N: usize = 28;
            const DEEP: f32 = 38.0;
            let held = kind == 4;
            let y = |u: f32| {
                17.0 * if held {
                    wave(&|i, u| bodies::held(i + 1, u as f64) * 0.6, u)
                } else {
                    wave(&|i, u| bodies::free(i + 1, u.min(1.0 - u) as f64) * if u > 0.5 && i % 2 == 1 { -0.7 } else { 0.7 }, u)
                }
            };
            let thick = |u: f32| match kind {
                2 => 9.0 + 13.0 * ((u - 0.5).abs() * 2.6 - 0.35).clamp(0.0, 1.0),
                3 => 13.0 + 9.0 * ((u - 0.5).abs() * 3.4 - 0.35).clamp(0.0, 1.0),
                4 => 7.0 + 6.0 * u,
                _ => 15.0,
            };
            let at = |i: usize, low: bool, z: f32| {
                let u = i as f32 / N as f32;
                o + p3(-HALF + 2.0 * HALF * u, y(u) - if low { thick(u) } else { 0.0 }, z)
            };
            // The top is a cloth of its own, so that the light runs over its bend.
            s.sheet(
                N + 1,
                3,
                |i, j| at(i, false, DEEP * (j as f32 - 1.0)),
                |i, j| shade(stuff, 0.10 * ((i * 7 + j * 5) as f32).sin() * 0.4 + 0.06),
            );
            for i in 0..N {
                s.quad([at(i, true, DEEP), at(i + 1, true, DEEP), at(i + 1, false, DEEP), at(i, false, DEEP)], stuff);
            }
            s.solid(
                &[
                    [at(0, true, -DEEP), at(0, true, DEEP), at(0, false, DEEP), at(0, false, -DEEP)],
                    [at(N, true, DEEP), at(N, true, -DEEP), at(N, false, -DEEP), at(N, false, DEEP)],
                ],
                stuff,
            );
            let along = |low: bool, z: f32| (0..=N).map(|i| at(i, low, z)).collect::<Vec<_>>();
            edge(s, &along(false, DEEP), 1.8, color);
            edge(s, &along(true, DEEP), 1.4, color);
            edge(s, &along(false, -DEEP), 1.2, faint);
            for i in [0, N] {
                edge(s, &[at(i, true, DEEP), at(i, false, DEEP), at(i, false, -DEEP)], 1.4, color);
            }
            // The end that looks to the middle shows its lower and its far edge too.
            let i = if o.x < 0.0 { N } else { 0 };
            edge(s, &[at(i, true, DEEP), at(i, true, -DEEP), at(i, false, -DEEP)], 1.0, faint);
            if held {
                s.block(o + p3(HALF - 16.0, -40.0, -52.0), o + p3(HALF + 22.0, 26.0, 52.0), dim(0.40));
                s.block(o + p3(HALF - 16.0, FLOOR, -30.0), o + p3(HALF + 22.0, -40.0, 30.0), dim(0.32));
            } else {
                // Held up where it stays still: a cord over two pairs of posts.
                for u in [0.224f32, 0.776] {
                    let x = -HALF + 2.0 * HALF * u;
                    for z in [-DEEP - 9.0, DEEP + 9.0] {
                        s.lathe(o + p3(x, FLOOR, z), &[(0.0, 9.0), (3.0, 8.0), (5.0, 3.0), (-FLOOR - 4.0, 2.6)], 10, dim(0.45), |q| q);
                    }
                    s.path(&[o + p3(x, -5.0, DEEP + 9.0), at((u * N as f32) as usize, true, DEEP)], 2.0, PALE);
                    edge(s, &[at((u * N as f32) as usize, false, DEEP), at((u * N as f32) as usize, false, -DEEP)], 1.0, clear(BOARD, 0.5));
                }
            }
        }
        5 | 6 => {
            // A skin on a shell, or over a kettle.
            let z = |r: f32| 24.0 * wave(&|i, r| ((i as f32 + 0.5) * pi * r).cos() * (1.0 - r * r), r);
            if kind == 6 {
                let line: Vec<(f32, f32)> = (0..=8)
                    .map(|i| i as f32 / 8.0)
                    .map(|t| (-78.0 * (1.0 - t), SKIN * (1.0 - (1.0 - t).powi(3)).max(0.0).powf(0.55).max(0.12)))
                    .collect();
                s.lathe(o, &line, 36, stuff, |q| q);
            } else {
                s.lathe(o, &[(-58.0, SKIN), (0.0, SKIN)], 40, stuff, |q| q);
                for k in 0..10 {
                    let (sn, c) = (k as f32 / 10.0 * 2.0 * pi).sin_cos();
                    if sn > -0.1 {
                        let at = |y: f32| o + p3(c * (SKIN + 5.0), y, sn * (SKIN + 5.0));
                        edge(s, &[at(-52.0), at(-6.0)], 3.0, between(stuff, color, 0.3));
                    }
                }
            }
            s.lathe(o, &[(-9.0, SKIN + 5.0), (2.0, SKIN + 5.0), (2.0, SKIN - 2.0)], 40, dim(0.45), |q| q);
            let ring = |r: f32, k: usize| {
                let (sn, c) = (k as f32 / 40.0 * 2.0 * pi).sin_cos();
                o + p3(c * r * (SKIN - 3.0), 2.0 + z(r), sn * r * (SKIN - 3.0))
            };
            s.bias = -4.0;
            s.sheet(41, 9, |i, j| ring(j as f32 / 8.0, i), |_, _| between(stuff, color, 0.7));
            s.bias = 0.0;
            for j in 1..=4 {
                let r = j as f32 / 4.0;
                let line: Vec<P3> = (0..=40).map(|k| ring(r, k)).collect();
                s.bias = -14.0;
                s.path(&line, if j == 4 { 2.0 } else { 1.0 }, if j == 4 { color } else { clear(BOARD, 0.35) });
                s.bias = 0.0;
            }
        }
        7 => {
            // A plate on one post.
            let y = |u: f32, v: f32| {
                18.0 * swing
                    .iter()
                    .enumerate()
                    .map(|(i, a)| a * ((i % 3 + 1) as f32 * pi * u).sin() * ((i / 2 + 1) as f32 * pi * v).sin())
                    .sum::<f32>()
                    .clamp(-1.6, 1.6)
            };
            let at = |u: f32, v: f32| o + p3(2.0 * HALF * (u - 0.5), y(u, v), 170.0 * (v - 0.5));
            leg(s, 0.0, -2.0);
            s.sheet(25, 13, |i, j| at(i as f32 / 24.0, j as f32 / 12.0), |_, _| stuff);
            for k in 0..=6 {
                let t = k as f32 / 6.0;
                let (w, c) = if k == 0 || k == 6 { (2.0, color) } else { (1.0, clear(BOARD, 0.35)) };
                edge(s, &(0..=24).map(|i| at(i as f32 / 24.0, t)).collect::<Vec<_>>(), w, c);
                edge(s, &(0..=12).map(|i| at(t, i as f32 / 12.0)).collect::<Vec<_>>(), w, c);
            }
        }
        8..=10 => {
            let line = [BELL_LINE, BOWL_LINE, GLASS_LINE][kind - 8];
            // The open edge becomes an egg, first one way and then the other.
            let wide = 0.12 * swing[0].clamp(-1.0, 1.0);
            let at = |u: f32, k: usize| {
                let (r, y) = flank(line, u);
                let (sn, c) = (k as f32 / 36.0 * 2.0 * pi).sin_cos();
                let egg = wide * (1.0 - u);
                o + p3(c * r * (1.0 + egg), -y, sn * r * (1.0 - egg))
            };
            s.sheet(37, 15, |i, j| at(j as f32 / 14.0, i), |_, _| if kind == 10 { glass } else { stuff });
            for (u, w, c) in
                [(0.0, 2.2, color), (0.10, 1.0, clear(BOARD, 0.30)), (0.5, 1.0, clear(BOARD, 0.30)), (0.55, 1.0, clear(BOARD, 0.30))]
            {
                edge(s, &(0..=36).filter(|k| u == 0.0 || *k <= 18).map(|k| at(u, k)).collect::<Vec<_>>(), w, c);
            }
            match kind {
                8 => {
                    let loop_: Vec<P3> = (0..=16)
                        .map(|k| (k as f32 / 16.0 * 2.0 * pi).sin_cos())
                        .map(|(a, b)| o + p3(10.0 * a, 87.0 + 10.0 * b, 0.0))
                        .collect();
                    s.path(&loop_, 4.0, stuff);
                    s.path(&[o + p3(0.0, 97.0, 0.0), o + p3(0.0, 150.0, 0.0)], 1.6, faint);
                    s.ball(o + p3(7.0 * wide * 8.0, -62.0, 20.0), 11.0, stuff);
                }
                10 => {
                    s.lathe(o + p3(0.0, FLOOR, 0.0), &[(0.0, 46.0), (3.0, 44.0), (9.0, 8.0), (14.0, 4.0), (57.0, 4.6)], 24, glass, |q| q);
                }
                _ => {
                    s.lathe(o + p3(0.0, FLOOR, 0.0), &[(0.0, 62.0), (12.0, 58.0), (22.0, 40.0), (26.0, 30.0)], 28, dim(0.40), |q| q);
                }
            }
        }
        11 | 12 => {
            // A tube of glass. The air in it moves to and fro most where the bright rings stand.
            let closed = kind == 12;
            const R: f32 = 34.0;
            let f = |i: usize, u: f32| if closed { ((i as f32 + 0.5) * pi * u).sin() } else { ((i + 1) as f32 * pi * u).sin() };
            let air = |i: usize, u: f32| if closed { ((i as f32 + 0.5) * pi * u).cos() } else { ((i + 1) as f32 * pi * u).cos() };
            for x in [-HALF * 0.6, HALF * 0.6] {
                s.block(o + p3(x - 6.0, FLOOR, -26.0), o + p3(x + 6.0, -R + 4.0, 26.0), dim(0.36));
            }
            let round = |u: f32, r: f32| -> Vec<P3> {
                (0..=28)
                    .map(|k| (k as f32 / 28.0 * 2.0 * pi).sin_cos())
                    .map(|(a, b)| o + p3(-HALF + 2.0 * HALF * u, r * b, r * a))
                    .collect()
            };
            for k in 0..15 {
                let u = (k as f32 + 0.5) / 15.0;
                let press = wave(&f, u);
                let x = u + 0.035 * wave(&air, u);
                s.path(
                    &round(x, R * (0.62 + 0.22 * press.clamp(-1.0, 1.0))),
                    1.4 + 1.6 * press.abs(),
                    clear(color, 0.16 + 0.55 * press.abs().min(1.0)),
                );
            }
            for (part, strong) in [(0, 0.26), (1, 0.34)] {
                // First the far half, then what is in it, then the near half.
                s.bias = if part == 0 { 60.0 } else { -40.0 };
                let from = if part == 0 { pi } else { 0.0 };
                s.sheet(
                    13,
                    9,
                    |i, j| {
                        let (a, b) = (from + j as f32 / 8.0 * pi).sin_cos();
                        o + p3(-HALF + 2.0 * HALF * i as f32 / 12.0, R * b, R * a)
                    },
                    |_, _| clear(color, strong),
                );
            }
            // Light that runs along the glass.
            s.bias = -60.0;
            let along = |a: f32| [o + p3(-HALF + 6.0, R * a.cos(), R * a.sin()), o + p3(HALF - 10.0, R * a.cos(), R * a.sin())];
            s.path(&along(0.75), 3.0, Color32::from_white_alpha(120));
            s.path(&along(1.0), 1.2, Color32::from_white_alpha(70));
            s.path(&round(0.0, R), 2.2, color);
            s.bias = 0.0;
            if closed {
                s.lathe(o + p3(HALF, 0.0, 0.0), &[(-7.0, 0.0), (-7.0, R + 4.0), (7.0, R + 4.0), (7.0, 0.0)], 28, stuff, |q| {
                    p3(q.y, q.x, q.z)
                });
            } else {
                s.path(&round(1.0, R), 2.2, color);
            }
        }
        _ => {}
    }
}

/// Partials that are drawn by hand: a line for each, its place the pitch, its height the strength.
fn pencil(pn: &mut Panel, cx: f32, cy: f32, color: Color32, own: &[f32]) {
    let (x, y, w, h) = (cx - HALF, cy - 118.0, 2.0 * HALF, 158.0);
    // Six octaves from one below the note.
    let to_x = |ratio: f32| x + (ratio.max(0.25).log2() + 1.0) / 6.0 * w;
    pn.line((x, y + h), (x + w, y + h), 1.6, color);
    for k in 0..=6 {
        let lx = x + k as f32 / 6.0 * w;
        pn.line((lx, y), (lx, y + h), 1.0, clear(color, 0.18));
        pn.text(lx, y + h + 11.0, 11.0, Al::Mid, clear(color, 0.8), &format!("{}", 2f32.powi(k - 1)));
    }
    let r = pn.touch("pencil", pn.rect(x - 6.0, y - 4.0, w + 12.0, h + 8.0), Sense::click_and_drag());
    let at = r.interact_pointer_pos().or(r.hover_pos()).map(|q| q - pn.origin);
    let near = |q: Vec2| (0..OWN).min_by(|a, b| (to_x(own[*a]) - q.x).abs().total_cmp(&(to_x(own[*b]) - q.x).abs())).unwrap_or(0);
    if r.is_pointer_button_down_on() || r.dragged() {
        if let Some(q) = at {
            if pn.num("line") == 0.0 {
                pn.set_num("line", near(q) as f32 + 1.0);
            }
            let k = pn.num("line") as usize - 1;
            let ratio = (((q.x - x) / w).clamp(0.0, 1.0) * 6.0 - 1.0).exp2();
            pn.shared.edit("own", k, ratio, bodies::drawing);
            pn.shared.edit("own", OWN + k, ((y + h - q.y) / h).clamp(0.0, 1.0), bodies::drawing);
            pn.mem.touched = true;
        }
    } else {
        pn.set_num("line", 0.0);
    }
    let hot = if pn.num("line") > 0.0 { Some(pn.num("line") as usize - 1) } else { at.map(near) };
    for k in 0..OWN {
        let lx = to_x(own[k]);
        let top = y + h - own[OWN + k].clamp(0.0, 1.0) * h;
        let on = hot == Some(k);
        pn.line((lx, y + h), (lx, top), if on { 3.0 } else { 2.0 }, if on { pn.th.accent } else { color });
        pn.circle(lx, top, if on { 5.0 } else { 3.5 }, if on { pn.th.accent } else { color });
    }
    if let Some(k) = hot {
        pn.text(cx, y - 10.0, 11.0, Al::Mid, PALE, &format!("{:.2} times the note, {:.0} %", own[k], own[OWN + k] * 100.0));
    }
}

/// The spring from one body to the other: a real coil. A stiff one has a thick wire and is wound
/// tightly, and the push of the sound runs along it.
fn spring(pn: &Panel, s: &mut Scene, [a, b]: [&Marks; 2], push: f32) {
    const TURNS: usize = 26;
    const EACH: usize = 12;
    let k = pn.v(COUPLE);
    let y = FLOOR + 24.0;
    let c = if k < 0.002 { clear(PALE, 0.30) } else { pn.th.accent };
    let (l, r) = (p3(a.down.x, y, 62.0), p3(b.down.x, y, 62.0));
    for (m, e) in [(a, l), (b, r)] {
        s.bias = -30.0;
        s.path(&[m.joint, m.down, e], 1.4 + 2.0 * k, c);
        s.ball(if matches!(m.kind, 5 | 6) { m.joint } else { m.down }, 5.0, c);
        s.bias = 0.0;
    }
    if k < 0.002 {
        // Nothing between them.
        return;
    }
    let round = 17.0 - 6.0 * k;
    let n = TURNS * EACH;
    let time = pn.time as f32;
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        let edge = (t * 14.0).min((1.0 - t) * 14.0).min(1.0);
        let (sn, cs) = (i as f32 / EACH as f32 * std::f32::consts::TAU).sin_cos();
        let run = 16.0 * push * edge * (t * 22.0 - time * 9.0).sin();
        p3(l.x + (r.x - l.x) * t + run, y + round * edge * cs, 62.0 + round * edge * sn)
    };
    s.shadow(p3((l.x + r.x) * 0.5, FLOOR, 66.0), (r.x - l.x).abs() * 1.1, 60.0, 0.40);
    let points: Vec<P3> = (0..=n).map(at).collect();
    for (i, w) in points.windows(2).enumerate() {
        // The front of each winding catches the light, its back lies in the shade.
        let front = 0.5 + 0.5 * ((i as f32 + 0.5) / EACH as f32 * std::f32::consts::TAU + 0.6).sin();
        s.path(w, 1.8 + 2.6 * k, between(between(BOARD, c, 0.42), between(c, Color32::WHITE, 0.25), front * front));
    }
}

/// All partials of the pair: the pitch across, the strength up, the colour tells whose it is.
fn partials(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, list: &[Joined]) {
    pn.line((x, y + h - 12.0), (x + w, y + h - 12.0), 1.0, clear(PALE, 0.6));
    let to_x = |f: f32| x + (f / 30.0).max(1e-3).log2() / (18_000f32 / 30.0).log2() * w;
    for (f, name) in [
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1000.0, "1 k"),
        (2000.0, "2 k"),
        (5000.0, "5 k"),
        (10_000.0, "10 k"),
    ] {
        pn.line((to_x(f), y + h - 12.0), (to_x(f), y + h - 9.0), 1.0, clear(PALE, 0.6));
        pn.text(to_x(f), y + h - 1.0, 11.0, Al::Mid, clear(PALE, 0.7), name);
    }
    let size = |o: &Joined| o.hit.abs() * o.left.hypot(o.right);
    let most = list.iter().map(size).fold(1e-6, f32::max);
    for (k, o) in list.iter().enumerate() {
        let level = (1.0 + (size(o) / most).max(1e-4).log10() / 3.0).clamp(0.02, 1.0);
        let c = between(PALE, CORAL, o.second);
        let lx = to_x(o.freq);
        if lx < x || lx > x + w {
            continue;
        }
        let live = pn.probe(100 + k).clamp(0.0, 1.0).sqrt();
        let top = y + h - 12.0 - level * (h - 16.0);
        if live > 0.02 {
            pn.line((lx, y + h - 12.0), (lx, top), 7.0, clear(c, 0.35 * live));
        }
        // A long partial is drawn stronger than a short one.
        pn.line((lx, y + h - 12.0), (lx, top), 1.4, clear(c, (0.35 + 0.25 * (o.t60 * 4.0).max(0.01).log2() * 0.4).clamp(0.3, 1.0)));
        pn.circle(lx, top, 1.8, c);
    }
}

fn knobs_of(pn: &mut Panel, b: usize, x: f32, y: f32) {
    let w = 538.0;
    pn.fill(x, y, w, 100.0, 0.0, clear(rgb(0x0f3b6d), 0.55));
    pn.frame(x, y, w, 100.0, 0.0, 1.0, clear(if b == 0 { PALE } else { CORAL }, 0.65));
    let names = ["Tuning", "Fine", "Decay", "Softness", "Stretch", "Partials", "Damper", "Keys"];
    for (k, p) in [A_TUNE, A_FINE, A_DECAY, A_SOFT, A_STRETCH, A_COUNT, A_DAMP, A_KEYS].into_iter().enumerate() {
        small(pn, of(p, b), x + 36.0 + k as f32 * 66.5, y + 31.0, if k == 0 || k == 2 { 21.0 } else { 16.5 }, names[k]);
    }
    pn.switch(of(A_FIX, b), x + 14.0, y + 84.0);
    let hint = if b == 0 { "Decay in seconds at middle C" } else { "A damper of 10 s lets it ring" };
    pn.text(x + w - 12.0, y + 84.0, 11.0, Al::Right, pn.th.dim, hint);
}

/// A knob with a short name, which shows its value while it is turned.
fn small(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32, name: &str) {
    let low = if r > 16.0 { 35.0 } else { r + 13.0 };
    let th = pn.th;
    let (_, near) = pn.bare_knob(th.knob, th.cap, i, x, y, r);
    let text = if near { DEFS[i].text(pn.v(i), DEFS) } else { name.into() };
    pn.text(x, y + low, 11.0, Al::Mid, if near { th.accent } else { th.ink }, &text);
}

fn exciters(pn: &mut Panel, x: f32, y: f32) {
    let h = 162.0;
    let (r, y1, y2) = (14.5, y + 36.0, y + 110.0);
    sheet(pn, x, y, 290.0, h, "Mallet");
    for (k, (p, name)) in
        [(MALLET, "Level"), (HARD, "Hard"), (HARD_VEL, "by force"), (HARD_KEY, "by key"), (KNOCK, "Knock")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 56.5, y1, r, name);
    }
    for (k, (p, name)) in [(SCRATCH, "Rough"), (BOUNCE, "Bounce"), (ROLL, "Roll"), (ROLL_SOFT, "Roll level")].into_iter().enumerate() {
        small(pn, p as usize, x + 32.0 + k as f32 * 66.0, y2, r, name);
    }
    let x = x + 302.0;
    sheet(pn, x, y, 312.0, h, "Air");
    for (k, (p, name)) in
        [(AIR, "Level"), (AIR_CUT, "Cutoff"), (AIR_PEAK, "Peak"), (AIR_KEY, "Keys"), (GRAINS, "Density")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 61.0, y1, r, name);
    }
    for (k, (p, name)) in
        [(AIR_ATTACK, "Attack"), (AIR_DECAY, "Decay"), (AIR_SUSTAIN, "Sustain"), (AIR_RELEASE, "Release")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 52.0, y2, r, name);
    }
    pn.choice(AIR_KIND, x + 218.0, y2 - 12.0, 86.0, 22.0);
    let x = x + 324.0;
    sheet(pn, x, y, 136.0, h, "Bow");
    for (k, (p, name)) in [(BOW, "Pressure"), (BOW_LEVEL, "Speed"), (BOW_ATTACK, "Attack"), (BOW_ROUGH, "Hair")].into_iter().enumerate() {
        small(pn, p as usize, x + 36.0 + (k % 2) as f32 * 64.0, if k < 2 { y1 } else { y2 }, r, name);
    }
    let x = x + 148.0;
    sheet(pn, x, y, 1104.0 - x, h, "Playing");
    for (k, (p, name)) in
        [(TOUCH, "Touch"), (TENSION, "Tension"), (WOBBLE, "Vibrato"), (WOBBLE_RATE, "Rate"), (LEVEL, "Output")].into_iter().enumerate()
    {
        small(pn, p as usize, x + 32.0 + k as f32 * 62.0, y1, r, name);
    }
    for (k, (p, name)) in [(FAN, "Motor"), (FAN_RATE, "Rate"), (SLIDE, "Slide"), (OCTAVE, "Octave")].into_iter().enumerate() {
        small(pn, p as usize, x + 32.0 + k as f32 * 52.0, y2, r, name);
    }
    pn.pick_bare(MODE, x + 218.0, y2 - 12.0, 1104.0 - x - 226.0);
}

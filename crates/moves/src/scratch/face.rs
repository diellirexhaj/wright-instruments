//! The face of Scratchwright: a white studio deck on an orange table, photographed from above. The
//! record can be taken with the mouse. Beside it every scratch stands as a small drawing of what
//! the two hands do: the line is the place of the record, the black below is the closed fader.

use super::P::*;
use super::hands::{self, CUTS, DRAWN, Go, POINTS, SCRATCHES};
use super::vinyl::{self, SHAPE, SHAPES};
use super::*;
use std::f32::consts::TAU;
use wright_core::face::light::{Camera, P3, Scene, p3};
use wright_core::face::*;

const INK: Color32 = rgb(0x1d1b1a);
const ORANGE: Color32 = rgb(0xff4a1c);
const GREY: Color32 = rgb(0x7d776f);
const WHITE: Color32 = rgb(0xfbf9f4);
const STEEL: Color32 = rgb(0xc4c6c9);

/// Height of the picture and its width.
const TALL: f32 = 402.0;
const WIDE: f32 = 800.0;

pub fn draw(pn: &mut Panel) {
    let hand = table(pn, "hand", hands::first_hand());
    let cuts = table(pn, "fader", hands::first_fader());
    let routine = table(pn, "routine", FIRST_ROUTINE);
    deck(pn);
    dictionary(pn, &hand, &cuts, &routine);
    match pn.pick_of(KEY_MODE) {
        2 => whole_record(pn),
        3 => routine_strip(pn, &hand, &cuts, &routine),
        _ => strip(pn, &hand, &cuts),
    }
    controls(pn);
}

fn table<const N: usize>(pn: &Panel, name: &str, first: [f32; N]) -> [f32; N] {
    let mut out = first;
    pn.shared.copy(name, &mut out);
    out
}

// ---- the deck ----

/// Middle of the platter, and heights of things.
const CX: f32 = -0.62;
const TOP: f32 = 0.34;
const DISC: f32 = TOP + 0.20;
const EDGE: f32 = 1.52;
/// Seconds of one turn.
const TURN: f32 = 1.8;
const PIVOT: (f32, f32) = (1.72, -1.16);
const ARM: f32 = 2.42;

/// The place on a level plane that lies under the mouse.
fn on_plane(cam: &Camera, at: Pos2, y: f32) -> (f32, f32) {
    let (mut x, mut z) = (0.0, 0.0);
    for _ in 0..6 {
        let (o, a, b) = (cam.see(p3(x, y, z)).0, cam.see(p3(x + 0.01, y, z)).0, cam.see(p3(x, y, z + 0.01)).0);
        let (u, v, w) = ((a - o) * 100.0, (b - o) * 100.0, at - o);
        let det = u.x * v.y - u.y * v.x;
        if det.abs() < 1e-3 {
            break;
        }
        x += (w.x * v.y - w.y * v.x) / det;
        z += (u.x * w.y - u.y * w.x) / det;
    }
    (x, z)
}

/// A flat box with round corners, seen from above.
fn slab(s: &mut Scene, a: P3, b: P3, round: f32, color: Color32) {
    let mut line = Vec::with_capacity(28);
    for (k, (x, z)) in [(b.x - round, b.z - round), (a.x + round, b.z - round), (a.x + round, a.z + round), (b.x - round, a.z + round)]
        .into_iter()
        .enumerate()
    {
        for j in 0..=6 {
            let (sn, cs) = ((k as f32 + j as f32 / 6.0) * TAU / 4.0).sin_cos();
            line.push((x + round * cs, z + round * sn, cs, sn));
        }
    }
    let n = line.len();
    let mid = (a + b) * 0.5;
    let up = s.light_on(color, p3(0.0, 1.0, 0.0));
    s.bias = 6.0;
    for k in 0..n {
        let (p, q) = (line[k], line[(k + 1) % n]);
        let (cp, cq) = (s.light_on(color, p3(p.2, 0.0, p.3)), s.light_on(color, p3(q.2, 0.0, q.3)));
        s.plain([p3(p.0, a.y, p.1), p3(q.0, a.y, q.1), p3(q.0, b.y - 0.03, q.1), p3(p.0, b.y - 0.03, p.1)], [cp, cq, cq, cp]);
    }
    // The edge catches the light, then the top.
    s.bias = 3.0;
    for k in 0..n {
        let (p, q) = (line[k], line[(k + 1) % n]);
        let (cp, cq) = (s.light_on(color, p3(p.2, 1.0, p.3)), s.light_on(color, p3(q.2, 1.0, q.3)));
        let i = 0.03;
        let (pi, qi) = ((p.0 - i * p.2, p.1 - i * p.3), (q.0 - i * q.2, q.1 - i * q.3));
        s.plain(
            [p3(p.0, b.y - 0.03, p.1), p3(q.0, b.y - 0.03, q.1), p3(qi.0, b.y, qi.1), p3(pi.0, b.y, pi.1)],
            [cp, cq, shade(up, 0.06), shade(up, 0.06)],
        );
        // Brighter where the lamp stands.
        let far = |x: f32, z: f32| shade(up, 0.05 - 0.035 * ((x + 2.4).hypot(z + 1.6)));
        s.plain(
            [p3(mid.x, b.y, mid.z), p3(pi.0, b.y, pi.1), p3(qi.0, b.y, qi.1), p3(mid.x, b.y, mid.z)],
            [far(mid.x, mid.z), far(pi.0, pi.1), far(qi.0, qi.1), far(mid.x, mid.z)],
        );
    }
    s.bias = 0.0;
}

/// Colour of the label of a record.
fn label(kind: usize) -> Color32 {
    [0xff4a1c, 0x2b59ff, 0xf6c21c, 0x18a06a, 0xe8517e, 0x7a4be0, 0x12a5b8, 0xef7d1a].map(rgb)[kind % 8]
}

fn deck(pn: &mut Panel) {
    let field = pn.rect(0.0, 0.0, WIDE, TALL);
    let sway = pn.sway(field);
    let cam = Camera::new(pn.at(WIDE * 0.5 - 2.0, TALL * 0.5 + 13.0), pn.rect(0.0, 0.0, 113.0, 1.0).width())
        .turn(0.05 * sway.x, 0.92 - 0.05 * sway.y)
        .away(12.0);
    let speed = pn.probe(cell::SPEED);
    let place = pn.probe(cell::PLACE);
    let long = pn.probe(cell::LONG).max(0.1);
    let kind = pn.pick_of(RECORD);

    // The mouse takes the record.
    let (c, reach) = (cam.see(p3(CX, DISC, 0.0)).0, cam.size_at(p3(CX, DISC, 0.0)) * EDGE);
    let area = Rect::from_center_size(c, vec2(2.0 * reach, 1.55 * reach));
    let r = pn.touch("record", area, Sense::drag()).on_hover_cursor(CursorIcon::Grab);
    let mut taken = pn.num("taken");
    if r.drag_started() {
        taken = 0.0;
    }
    if r.dragged()
        && let Some(now) = r.interact_pointer_pos()
    {
        let turn = |at: Pos2| {
            let (x, z) = on_plane(&cam, at, DISC);
            z.atan2(x - CX)
        };
        let by = turn(now) - turn(now - r.drag_delta());
        // The short way around, and clockwise is forwards.
        taken += (by - (by / TAU).round() * TAU) / TAU * TURN;
    }
    pn.set_num("taken", taken);
    pn.shared.probe[cell::TAKEN].set(taken);
    pn.shared.probe[cell::HELD].set(r.dragged() as u8 as f32);

    let paint = pn.p.with_clip_rect(field.intersect(pn.p.clip_rect()));
    // The table, with the lamp at the upper left.
    light::field(&paint, field, 0.0, 12, 8, |u, v| {
        let d = ((u - 0.18) * 1.5).hypot(v - 0.05);
        between(rgb(0xff6a35), rgb(0xb92a08), (d * 0.85).clamp(0.0, 1.0))
    });

    let mut s = Scene::new(cam);
    (s.ambient, s.gloss) = (0.55, 0.10);
    s.bias = 30.0;
    s.shadow(p3(0.16, 0.0, 0.18), 6.5, 4.7, 0.55);
    s.bias = 0.0;
    for (x, z) in [(-2.35, -1.45), (2.35, -1.45), (-2.35, 1.45), (2.35, 1.45)] {
        s.bias = 12.0;
        s.lathe(p3(x, 0.0, z), &[(0.0, 0.22), (0.10, 0.22)], 16, INK, |q| q);
    }
    slab(&mut s, p3(-2.8, 0.09, -1.88), p3(2.8, TOP, 1.88), 0.22, rgb(0xf4f1ea));
    s.show(&paint);

    // Holes, slots and the shadow of the platter.
    let mut s = Scene::new(cam);
    s.ambient = 0.5;
    s.shadow(p3(CX + 0.06, TOP, 0.07), 3.75, 3.75, 0.55);
    s.show(&paint);

    // The platter with its dots, which stand still when it runs as it should.
    let turns = place / TURN;
    let mut s = Scene::new(cam);
    (s.gloss, s.ambient) = (0.55, 0.40);
    s.lathe(p3(CX, TOP, 0.0), &[(0.0, 1.62), (0.10, 1.64), (0.14, 1.61), (0.15, 1.50)], 72, STEEL, |q| q);
    s.bias = -1.0;
    for k in 0..84 {
        let a = (k as f32 / 84.0 + turns) * TAU;
        if a.sin() > 0.03 {
            let at = |d: f32, y: f32| {
                let (sn, cs) = (a + d).sin_cos();
                p3(CX + 1.645 * cs, TOP + y, 1.645 * sn)
            };
            let c = shade(INK, 0.05);
            s.plain([at(-0.017, 0.025), at(0.017, 0.025), at(0.017, 0.075), at(-0.017, 0.075)], [c; 4]);
        }
    }
    s.show(&paint);
    record_on(pn, &paint, cam, turns, kind);
    arm(pn, &paint, cam, place / long);
    knobs_on_deck(pn, &paint, cam);

    // What is on it, and what happens now.
    pn.pick_bare(RECORD, 24.0, 14.0, 150.0);
    if pn.button("Load a sound …", 182.0, 14.0, 112.0, 22.0, kind == vinyl::OWN) && pn.open_audio("own", vinyl::LONGEST) {
        if let Some(file) = pn.shared.array("own") {
            pn.shared.set_array("own", vinyl::slim(&file));
        }
        pn.set(RECORD, vinyl::OWN as f32);
    }
    let busy = pn.probe(cell::ACTIVE) > 0.5;
    let what = pn.probe(cell::SCRATCH);
    let text = if !busy {
        "Take the record with the mouse, or play a key"
    } else if what < -1.5 {
        "Your hand"
    } else if what < 0.0 {
        "The record runs"
    } else {
        SCRATCHES[(what as usize).min(DRAWN)].name
    };
    pn.text(WIDE - 18.0, 24.0, 12.5, Al::Right, WHITE, text);
    if busy {
        pn.text(WIDE - 18.0, 42.0, 11.0, Al::Right, rgb(0xffe3d6), &format!("{speed:+.2} ×"));
    }
}

/// The black disc: grooves that shine in two wedges, brighter where the record is loud.
fn record_on(pn: &mut Panel, paint: &Painter, cam: Camera, turns: f32, kind: usize) {
    const RINGS: usize = 26;
    const PARTS: usize = 72;
    let mut s = Scene::new(cam);
    (s.gloss, s.ambient) = (0.4, 0.4);
    s.lathe(p3(CX, TOP, 0.0), &[(0.15, EDGE), (0.19, EDGE + 0.01), (0.20, EDGE - 0.01)], 72, rgb(0x141416), |q| q);
    s.show(paint);
    let mut s = Scene::new(cam);
    let circle: Vec<(f32, f32, f32)> = (0..=PARTS)
        .map(|k| {
            let a = k as f32 / PARTS as f32 * TAU;
            // The lamp shines along the grooves from the upper left; a second, weaker one from the right.
            let near = |to: f32, p: i32| ((a - to).cos().abs()).powi(p);
            // Every record is a little bent, so the light trembles as it turns.
            let bent = 0.030 * (a - turns * TAU).sin();
            (a.cos(), a.sin(), near(0.86 + bent, 26) + 0.32 * near(2.35 - bent, 60) + 0.10 * near(0.86, 4))
        })
        .collect();
    let ring = |k: usize| 0.56 + (EDGE - 0.02 - 0.56) * k as f32 / RINGS as f32;
    for k in 0..RINGS {
        // From the edge to the middle as the sound goes on.
        let t = 1.0 - (k as f32 + 0.5) / RINGS as f32;
        let loud = pn.probe(SHAPE + ((t * SHAPES as f32) as usize).min(SHAPES - 1)).clamp(0.0, 1.0);
        let groove = 0.055 + 0.10 * loud + if k % 2 == 0 { 0.02 } else { 0.0 };
        let color = |sheen: f32| {
            let x = groove + (0.42 + 0.30 * loud) * sheen;
            Color32::from_rgb((x * 262.0).min(255.0) as u8, (x * 255.0).min(255.0) as u8, (x * 250.0).min(255.0) as u8)
        };
        let (a, b) = (ring(k), ring(k + 1));
        for w in circle.windows(2) {
            let ((c0, s0, l0), (c1, s1, l1)) = (w[0], w[1]);
            let at = |c: f32, sn: f32, r: f32| p3(CX + c * r, DISC, sn * r);
            s.plain([at(c0, s0, a), at(c1, s1, a), at(c1, s1, b), at(c0, s0, b)], [color(l0), color(l1), color(l1), color(l0)]);
        }
    }
    s.show(paint);

    // The label turns, and so does the tape that a DJ puts on to see where a sound begins.
    let mut s = Scene::new(cam);
    let tint = label(kind);
    let ground = turns * TAU;
    let wedge = |s: &mut Scene, from: f32, to: f32, r0: f32, r1: f32, n: usize, up: f32, c: Color32| {
        for k in 0..n {
            let (a, b) = (ground + from + (to - from) * k as f32 / n as f32, ground + from + (to - from) * (k + 1) as f32 / n as f32);
            let at = |a: f32, r: f32| p3(CX + a.cos() * r, DISC + up, a.sin() * r);
            let lit = |a: f32, r: f32| shade(c, 0.10 * (1.0 - r / 0.6) - 0.10 * (a - 3.9).cos().min(0.0) * -1.0 - 0.04);
            s.plain([at(a, r0), at(b, r0), at(b, r1), at(a, r1)], [lit(a, r0), lit(b, r0), lit(b, r1), lit(a, r1)]);
        }
    };
    s.bias = 0.0;
    wedge(&mut s, 0.0, TAU, 0.0, 0.54, 48, 0.004, tint);
    s.bias = -1.0;
    wedge(&mut s, 0.0, TAU, 0.505, 0.52, 48, 0.006, WHITE);
    wedge(&mut s, 0.35, TAU / 2.0 - 0.35, 0.22, 0.45, 20, 0.006, WHITE);
    wedge(&mut s, TAU / 2.0 + 0.25, TAU / 2.0 + 1.1, 0.26, 0.33, 8, 0.006, WHITE);
    wedge(&mut s, TAU / 2.0 + 0.25, TAU / 2.0 + 1.8, 0.38, 0.42, 12, 0.006, WHITE);
    let (sn, cs) = ground.sin_cos();
    let along = |r: f32, side: f32| p3(CX + cs * r - sn * side, DISC + 0.006, sn * r + cs * side);
    s.plain(
        [along(0.56, -0.032), along(1.47, -0.032), along(1.47, 0.032), along(0.56, 0.032)],
        [shade(ORANGE, 0.08), ORANGE, ORANGE, shade(ORANGE, 0.08)],
    );
    s.show(paint);
    let mut s = Scene::new(cam);
    s.gloss = 0.9;
    s.lathe(p3(CX, DISC, 0.0), &[(0.0, 0.055), (0.012, 0.05), (0.013, 0.03), (0.10, 0.028), (0.125, 0.015), (0.13, 0.0)], 16, STEEL, |q| q);
    s.show(paint);
}

/// The arm follows the groove: outside at the beginning, inside at the end.
fn arm(pn: &mut Panel, paint: &Painter, cam: Camera, along: f32) {
    let busy = pn.probe(cell::ACTIVE) > 0.5;
    let up = pn.smooth("arm up", if busy { 0.0 } else { 1.0 }, 0.10);
    let drops = pn.probe(cell::DROPS);
    let bounce = pn.spring("arm drops", drops, 0.16, 0.7) - drops;
    let along = pn.smooth("arm along", along.clamp(-0.02, 1.0), 0.05);
    // An arm that shakes shows that the needle works.
    let shake = 0.010 * pn.level() * (pn.time as f32 * 61.0).sin();
    let r = 1.44 - 0.80 * along + shake;
    let (dx, dz) = (CX - PIVOT.0, -PIVOT.1);
    let d = dx.hypot(dz);
    let open = ((d * d + ARM * ARM - r * r) / (2.0 * d * ARM)).clamp(-1.0, 1.0).acos();
    let a = dz.atan2(dx) - open;
    let high = TOP + 0.40;
    let dir = p3(a.cos(), 0.0, a.sin());
    let side = p3(-a.sin(), 0.0, a.cos());
    let foot = p3(PIVOT.0, 0.0, PIVOT.1);
    let tip = DISC + 0.06 + 0.13 * up + 0.25 * bounce.abs().min(0.4);
    let at = |l: f32, s: f32, y: f32| foot + dir * l + side * s + p3(0.0, y, 0.0);
    let height = |l: f32| high + (tip + 0.05 - high) * (l / ARM).max(-0.2);

    // Its shadow lies on the record, farther away the higher it is.
    let mut s = Scene::new(cam);
    let dark = Color32::from_black_alpha(80);
    let off = p3(0.07 + 0.10 * up, 0.0, 0.10 + 0.10 * up);
    s.path(&[at(0.2, 0.0, DISC + 0.01) + off, at(ARM - 0.25, 0.0, DISC + 0.01) + off], 6.0, dark);
    s.path(&[at(ARM - 0.30, 0.0, DISC + 0.01) + off, at(ARM + 0.02, 0.0, DISC + 0.01) + off], 15.0, dark);
    s.shadow(foot + p3(0.08, TOP, 0.08), 1.15, 1.15, 0.45);
    s.show(paint);

    let mut s = Scene::new(cam);
    (s.gloss, s.ambient) = (0.7, 0.42);
    s.bias = 4.0;
    s.lathe(foot + p3(0.0, TOP, 0.0), &[(0.0, 0.42), (0.05, 0.42), (0.07, 0.39), (0.075, 0.26)], 40, rgb(0xe3e0d9), |q| q);
    s.bias = 2.0;
    s.lathe(foot + p3(0.0, TOP + 0.07, 0.0), &[(0.0, 0.25), (0.10, 0.25), (0.13, 0.22), (0.135, 0.0)], 32, STEEL, |q| q);
    s.bias = 0.0;
    s.lathe(foot + p3(0.0, TOP + 0.20, 0.0), &[(0.0, 0.12), (0.26, 0.12), (0.29, 0.09), (0.292, 0.0)], 24, INK, |q| q);
    s.show(paint);

    // Tube: dark, light and a thin shine, so that it is round.
    let line = |s: &mut Scene, a: f32, b: f32, w: f32, c: Color32, lift: f32| {
        s.path(&[at(a, 0.0, height(a) + lift), at(b, 0.0, height(b) + lift)], w, c);
    };
    let k = cam.scale / 113.0;
    for (w, c, lift) in [(10.0, rgb(0x6f7276), 0.0), (7.4, rgb(0xb9bcc0), 0.012), (2.2, Color32::WHITE, 0.024)] {
        let mut s = Scene::new(cam);
        line(&mut s, -0.30, ARM - 0.24, w * k, c, lift);
        s.show(paint);
    }
    for (w, c, lift) in [(33.0, rgb(0x0f0f10), 0.0), (27.0, rgb(0x2c2c2e), 0.02), (5.0, rgb(0x8c8c90), 0.09)] {
        let mut s = Scene::new(cam);
        line(&mut s, -0.52, -0.24, w * k, c, lift);
        s.show(paint);
    }
    // Head with the cartridge, and its finger lift.
    let mut s = Scene::new(cam);
    let (l0, l1) = (ARM - 0.30, ARM + 0.06);
    let box_of = |s: &mut Scene, l: (f32, f32), w: f32, y: (f32, f32), c: Color32| {
        let q = |l: f32, sd: f32, y: f32| at(l, sd, y);
        let (n1, n2) = (side, dir);
        let top = s.light_on(c, p3(0.0, 1.0, 0.0));
        let (f, e) = (s.light_on(c, n1), s.light_on(c, n2));
        s.plain([q(l.0, w, y.0), q(l.1, w, y.0), q(l.1, w, y.1), q(l.0, w, y.1)], [f; 4]);
        s.plain([q(l.0, -w, y.0), q(l.1, -w, y.0), q(l.1, -w, y.1), q(l.0, -w, y.1)], [s.light_on(c, -n1); 4]);
        s.plain([q(l.1, -w, y.0), q(l.1, w, y.0), q(l.1, w, y.1), q(l.1, -w, y.1)], [e; 4]);
        s.bias = -0.3;
        s.plain([q(l.0, -w, y.1), q(l.1, -w, y.1), q(l.1, w, y.1), q(l.0, w, y.1)], [top, shade(top, 0.08), top, shade(top, -0.05)]);
        s.bias = 0.0;
    };
    box_of(&mut s, (l0 + 0.07, l1 - 0.02), 0.075, (tip, tip + 0.10), ORANGE);
    s.show(paint);
    let mut s = Scene::new(cam);
    box_of(&mut s, (l0, l1), 0.09, (tip + 0.10, tip + 0.14), INK);
    s.path(&[at(l1 - 0.03, 0.09, tip + 0.13), at(l1 + 0.05, 0.24, tip + 0.17)], 4.0 * k, STEEL);
    s.show(paint);
    let glow = pn.probe(cell::LOUD).clamp(0.0, 1.0) * (1.0 - up);
    if glow > 0.02 {
        let mut s = Scene::new(cam);
        s.glow(at(ARM, 0.0, DISC + 0.03), 0.38, clear(rgb(0xffc09a), 0.75 * glow));
        s.show(paint);
    }
}

/// Pitch fader, the fader that cuts and the lamp: they are parts of the deck.
fn knobs_on_deck(pn: &mut Panel, paint: &Painter, cam: Camera) {
    let slot = |s: &mut Scene, a: P3, b: P3| {
        s.path(&[a, b], 9.0, rgb(0xb9b4aa));
        s.bias = -0.5;
        s.path(&[a, b], 5.0, rgb(0x24211f));
        s.bias = 0.0;
    };
    let cap = |s: &mut Scene, at: P3, w: f32, d: f32, across: bool, c: Color32| {
        s.shadow(at + p3(0.05, 0.002, 0.06), w * 2.9, d * 2.9, 0.45);
        s.bias = -2.0;
        s.block(at + p3(-w, 0.02, -d), at + p3(w, 0.17, d), c);
        s.bias = -4.0;
        let y = 0.172;
        let line = if across { [at + p3(-w, y, 0.0), at + p3(w, y, 0.0)] } else { [at + p3(0.0, y, -d), at + p3(0.0, y, d)] };
        s.path(&line, 2.4, WHITE);
        s.bias = 0.0;
    };
    // Pitch: towards you is faster, as on every deck.
    let (z0, z1) = (-0.36, 1.02);
    let px = 2.38;
    let (a, b) = (cam.see(p3(px, TOP, z0)).0, cam.see(p3(px, TOP, z1)).0);
    let r = pn
        .touch("pitch on deck", Rect::from_two_pos(a, b).expand(16.0), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeVertical);
    if (r.dragged() || r.clicked())
        && let Some(at) = r.interact_pointer_pos()
    {
        let n = ((on_plane(&cam, at, TOP + 0.1).1 - z0) / (z1 - z0)).clamp(0.0, 1.0);
        pn.set_norm(PITCH as usize, if (n - 0.5).abs() < 0.03 { 0.5 } else { n });
    }
    if r.double_clicked() {
        pn.set_norm(PITCH as usize, 0.5);
    }
    let mut s = Scene::new(cam);
    s.ambient = 0.5;
    slot(&mut s, p3(px, TOP + 0.004, z0), p3(px, TOP + 0.004, z1));
    for k in 0..=8 {
        let z = z0 + (z1 - z0) * k as f32 / 8.0;
        let w = if k == 4 { 0.16 } else { 0.10 };
        s.path(
            &[p3(px + 0.12, TOP + 0.004, z), p3(px + 0.12 + w, TOP + 0.004, z)],
            if k == 4 { 2.2 } else { 1.2 },
            if k == 4 { ORANGE } else { GREY },
        );
    }
    s.show(paint);
    let mut s = Scene::new(cam);
    s.ambient = 0.5;
    cap(&mut s, p3(px, TOP, z0 + (z1 - z0) * pn.norm(PITCH)), 0.13, 0.085, true, INK);
    s.show(paint);

    // The fader that cuts. It jumps with the sound.
    let (x0, x1) = (1.32, 2.42);
    let z = 1.52;
    let (a, b) = (cam.see(p3(x0, TOP, z)).0, cam.see(p3(x1, TOP, z)).0);
    let r = pn
        .touch("fader on deck", Rect::from_two_pos(a, b).expand(16.0), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    if (r.dragged() || r.clicked())
        && let Some(at) = r.interact_pointer_pos()
    {
        pn.set(FADER, ((on_plane(&cam, at, TOP + 0.1).0 - x0) / (x1 - x0)).clamp(0.0, 1.0));
    }
    let busy = pn.probe(cell::ACTIVE) > 0.5 && !r.dragged();
    let want = if busy { pn.probe(cell::GATE).clamp(0.0, 1.0).min(pn.v(FADER).max(0.05)) } else { pn.v(FADER) };
    let now = pn.smooth("fader now", want, 0.018);
    let mut s = Scene::new(cam);
    s.ambient = 0.5;
    slot(&mut s, p3(x0, TOP + 0.004, z), p3(x1, TOP + 0.004, z));
    s.show(paint);
    let mut s = Scene::new(cam);
    s.ambient = 0.5;
    cap(&mut s, p3(x0 + (x1 - x0) * now, TOP, z), 0.075, 0.15, false, ORANGE);
    s.show(paint);

    // The switch of the motor, lit while something turns.
    let on = pn.smooth("motor lamp", (pn.probe(cell::ACTIVE) > 0.5) as u8 as f32, 0.12);
    let mut s = Scene::new(cam);
    (s.gloss, s.ambient) = (0.5, 0.48);
    let at = p3(-2.38, TOP, 1.46);
    s.shadow(at + p3(0.04, 0.002, 0.05), 0.72, 0.72, 0.4);
    s.lathe(at, &[(0.0, 0.25), (0.05, 0.25), (0.07, 0.23), (0.072, 0.0)], 32, rgb(0xd9d5cc), |q| q);
    s.show(paint);
    let mut s = Scene::new(cam);
    s.lathe(at + p3(0.0, 0.07, 0.0), &[(0.0, 0.06), (0.015, 0.055), (0.02, 0.0)], 16, between(rgb(0x8f3a22), rgb(0xff6a3a), on), |q| q);
    if on > 0.02 {
        s.glow(at + p3(0.0, 0.09, 0.0), 0.32, clear(ORANGE, 0.8 * on));
    }
    s.show(paint);
}

// ---- drawings of the hands ----

/// Line of the hand and blocks of the fader in a box. Returns the lowest and highest place.
#[allow(clippy::too_many_arguments)]
fn notation(
    pn: &Panel,
    k: usize,
    at: (f32, f32, f32, f32),
    n: usize,
    width: f32,
    colors: (Color32, Color32),
    hand: &[f32; POINTS],
    cuts: &[f32; CUTS],
) -> (f32, f32) {
    let (x, y, w, h) = at;
    let s = &SCRATCHES[k];
    let (round, seconds) = (pn.v(TURNS), (s.beats * 0.5).max(0.25));
    let place = |u: f32| hands::place(k, u, 1.0, round, seconds, 0.3, hand);
    let all: Vec<f32> = (0..=n).map(|j| place(j as f32 / n as f32)).collect();
    let (mut low, mut high) = (0f32, 1f32);
    if s.hand.iter().any(|g| matches!(g.1, Go::Speed(..))) {
        high = 0.3;
    }
    for a in &all {
        (low, high) = (low.min(*a), high.max(*a));
    }
    let up = |a: f32| y + h - (a - low) / (high - low) * h;
    let bar = (h * 0.12).clamp(2.5, 9.0);
    // One line for every stretch in which the fader stays where it is.
    let mut line: Vec<(f32, f32)> = Vec::with_capacity(n + 1);
    let mut was = true;
    for (j, a) in all.iter().enumerate() {
        let open = hands::is_open(k, ((j as f32 + 0.5) / n as f32).min(1.0), cuts);
        line.push((x + w * j as f32 / n as f32, up(*a)));
        if (open != was || j == n) && line.len() > 1 {
            pn.path(&line, width, if was { colors.0 } else { clear(colors.0, 0.28) });
            line.drain(..line.len() - 1);
        }
        was = open;
    }
    let shut = |a: f32, b: f32| pn.fill(x + w * a, y + h + bar * 0.8, (w * (b - a)).max(1.2), bar, 0.0, colors.1);
    if k == DRAWN {
        (0..CUTS).filter(|j| cuts[*j] <= 0.5).for_each(|j| shut(j as f32 / CUTS as f32, (j as f32 + 1.0) / CUTS as f32));
    } else {
        s.shut.iter().for_each(|(a, b)| shut(*a, *b));
    }
    (low, high)
}

const RX: f32 = 814.0;

/// Every scratch as a drawing. A click takes it.
fn dictionary(pn: &mut Panel, hand: &[f32; POINTS], cuts: &[f32; CUTS], routine: &[f32; 8]) {
    let mode = pn.pick_of(KEY_MODE);
    let step = (pn.num("step") as usize).min(7);
    let now = if mode == 3 { routine[step] as usize } else { pn.pick_of(SCRATCH) }.min(DRAWN);
    let playing = if pn.probe(cell::ACTIVE) > 0.5 { pn.probe(cell::SCRATCH) } else { -1.0 };
    let (w, h) = (51.0, 54.0);
    let mut over = None;
    for k in 0..SCRATCHES.len() {
        let (x, y) = (RX + (k % 7) as f32 * (w + 2.3), 54.0 + (k / 7) as f32 * (h + 3.0));
        let r = pn.touch(("scratch", k), pn.rect(x, y, w, h), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.hovered() {
            over = Some(k);
        }
        if r.clicked() {
            if mode == 3 {
                let first = || FIRST_ROUTINE.to_vec();
                pn.shared.edit("routine", step, k as f32, first);
                pn.mem.touched = true;
            } else {
                pn.set(SCRATCH, k as f32);
                if mode == 2 {
                    pn.set(KEY_MODE, 0.0);
                }
            }
        }
        let lit = playing == k as f32;
        let chosen = k == now && (mode == 0 || mode == 3);
        let warm = pn.smooth(("cell", k), if lit { 1.0 } else { 0.0 }, 0.05);
        let ground = between(if chosen { INK } else { WHITE }, ORANGE, warm);
        pn.fill(x, y, w, h, 4.0, ground);
        if !chosen {
            pn.frame(x, y, w, h, 4.0, 1.0, if r.hovered() { ORANGE } else { rgb(0xcfc9bf) });
        }
        let ink = if chosen || warm > 0.5 { WHITE } else { INK };
        let low = if mode == 1 { 13.0 } else { 7.0 };
        notation(pn, k, (x + 6.0, y + 8.0, w - 12.0, h - 16.0 - low), 32, 1.4, (ink, if warm > 0.5 { WHITE } else { ORANGE }), hand, cuts);
        if mode == 1 {
            let key = 36 + k;
            let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][key % 12];
            pn.text(x + w - 5.0, y + h - 7.0, 9.5, Al::Right, clear(ink, 0.75), &format!("{name}{}", key / 12 - 1));
        }
    }
    let shown = over.unwrap_or(if playing >= 0.0 { playing as usize } else { now }).min(DRAWN);
    let quiet = mode == 2 && over.is_none();
    pn.title(RX, 32.0, 23.0, Al::Left, INK, if quiet { "The record itself" } else { SCRATCHES[shown].name });
    let hint = match mode {
        1 => "from E4 up: the record itself".to_string(),
        2 => "the keys tune it".to_string(),
        3 => format!("for step {}", step + 1),
        _ => "C4 is as recorded".to_string(),
    };
    pn.text(1176.0, 33.0, 11.0, Al::Right, GREY, &hint);

    let (a, b, w) = (RX, RX + 189.0, 175.0);
    for (k, row) in [[KEY_MODE, ROUND], [REPEAT, DECK], [END, WHEEL]].into_iter().enumerate() {
        let y = 308.0 + 45.0 * k as f32;
        pn.pick(row[0], a, y, w);
        pn.pick(row[1], b, y, w);
    }
    pn.pick(BEND, a, 443.0, w);
    pn.switch(SNAP, b, 447.0);
    pn.switch(CUTTING, b, 468.0);
    pn.switch(AROUND, a, 494.0);
    pn.switch(BACKWARDS, b, 494.0);
}

const SY: f32 = 414.0;
const SH: f32 = 98.0;
const SX: f32 = 24.0;
const SW: f32 = 764.0;

fn paper(pn: &Panel) {
    let r = pn.rect(SX, SY, SW, SH);
    pn.p.rect_filled(r, 5.0, WHITE);
    light::inner_shadow(&pn.p, r, 5.0, 5.0, 0.16);
}

/// What the record holds, as a wave between two places.
fn wave(pn: &Panel, x: f32, y: f32, w: f32, h: f32, color: Color32) {
    let step = w / SHAPES as f32;
    for k in 0..SHAPES {
        let a = pn.probe(SHAPE + k).clamp(0.0, 1.0) * h * 0.5;
        pn.fill(x + k as f32 * step, y + h * 0.5 - a.max(0.6), step * 0.62, 2.0 * a.max(0.6), 0.0, color);
    }
}

/// The scratch that is chosen, large. The own one can be drawn here.
fn strip(pn: &mut Panel, hand: &[f32; POINTS], cuts: &[f32; CUTS]) {
    paper(pn);
    let busy = pn.probe(cell::ACTIVE) > 0.5 && pn.probe(cell::SCRATCH) >= 0.0;
    let k = if busy { pn.probe(cell::SCRATCH) as usize } else { pn.pick_of(SCRATCH) }.min(DRAWN);
    let (x, y, w, h) = (SX + 14.0, SY + 12.0, SW - 150.0, SH - 36.0);
    for j in 0..=16 {
        let gx = x + w * j as f32 / 16.0;
        pn.line((gx, y - 4.0), (gx, y + h + 16.0), 1.0, clear(INK, if j % 4 == 0 { 0.16 } else { 0.06 }));
    }
    let own = k == DRAWN;
    if own {
        let r = pn.touch("draw", pn.rect(x, y - 6.0, w, h + 24.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
        if (r.dragged() || r.clicked())
            && let Some(at) = r.interact_pointer_pos()
        {
            let to = |at: Pos2| {
                ((at - pn.at(x, y)).x / pn.rect(0.0, 0.0, w, 1.0).width(), (at - pn.at(x, y)).y / pn.rect(0.0, 0.0, 1.0, h).height())
            };
            let (b, a) = (to(at), to(at - r.drag_delta()));
            if r.drag_started() || r.clicked() {
                pn.set_num("in fader", (a.1 > 1.06) as u8 as f32);
                // Where it was pressed decides, not where the mouse has got to since.
                let i = ((a.0.clamp(0.0, 1.0) * CUTS as f32) as usize).min(CUTS - 1);
                pn.set_num("fader to", 1.0 - (cuts[i] > 0.5) as u8 as f32);
            }
            let fader = pn.num("in fader") > 0.5;
            let n = if fader { CUTS as f32 } else { (POINTS - 1) as f32 };
            // Everything between the last place of the mouse and this one.
            for s in 0..=8 {
                let t = s as f32 / 8.0;
                let u = (a.0 + (b.0 - a.0) * t).clamp(0.0, 1.0);
                if fader {
                    let to = pn.num("fader to");
                    pn.shared.edit("fader", ((u * n) as usize).min(CUTS - 1), to, || hands::first_fader().to_vec());
                } else {
                    let v = (1.0 - (a.1 + (b.1 - a.1) * t)).clamp(0.0, 1.0);
                    pn.shared.edit("hand", (u * n).round() as usize, v, || hands::first_hand().to_vec());
                }
            }
            pn.mem.touched = true;
        }
    }
    let (low, high) = notation(pn, k, (x, y, w, h), 128, 2.6, (INK, INK), hand, cuts);
    if busy {
        let u = pn.probe(cell::ROUND);
        let seconds = (SCRATCHES[k].beats * 0.5).max(0.25);
        let a = hands::place(k, u, 1.0, pn.v(TURNS), seconds, 0.3, hand);
        let gx = x + w * u;
        pn.line((gx, y - 6.0), (gx, y + h + 18.0), 1.5, ORANGE);
        pn.circle(gx, y + h - (a - low) / (high - low) * h, 5.0, ORANGE);
    }
    let rx = SX + SW - 122.0;
    pn.text(rx, SY + 18.0, 11.0, Al::Left, INK, "Line: the record");
    pn.text(rx, SY + 34.0, 11.0, Al::Left, INK, "Black: fader shut");
    if own {
        pn.text(rx, SY + 54.0, 11.0, Al::Left, ORANGE, "Draw both here");
        if pn.button("Start again", rx, SY + 66.0, 108.0, 22.0, false) {
            pn.shared.set_array("hand", hands::first_hand().to_vec());
            pn.shared.set_array("fader", hands::first_fader().to_vec());
            pn.mem.touched = true;
        }
    } else if pn.button("Draw it further", rx, SY + 66.0, 108.0, 22.0, false) {
        let seconds = SCRATCHES[k].beats * 0.5;
        let at = |j: usize| hands::place(k, j as f32 / (POINTS - 1) as f32, 1.0, pn.v(TURNS), seconds, 0.3, hand).clamp(0.0, 1.0);
        pn.shared.set_array("hand", (0..POINTS).map(at).collect());
        pn.shared.set_array("fader", (0..CUTS).map(|j| hands::is_open(k, (j as f32 + 0.5) / CUTS as f32, cuts) as u8 as f32).collect());
        pn.set(SCRATCH, DRAWN as f32);
        pn.mem.touched = true;
    }
}

/// Eight scratches one after the other.
fn routine_strip(pn: &mut Panel, hand: &[f32; POINTS], cuts: &[f32; CUTS], routine: &[f32; 8]) {
    paper(pn);
    let w = SW / 8.0;
    let chosen = (pn.num("step") as usize).min(7);
    let playing = if pn.probe(cell::ACTIVE) > 0.5 { pn.probe(cell::STEP) as usize } else { 99 };
    for (j, k) in routine.iter().enumerate() {
        let k = (*k as usize).min(DRAWN);
        let x = SX + w * j as f32;
        let r = pn.touch(("step", j), pn.rect(x, SY, w, SH), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set_num("step", j as f32);
        }
        if j == playing {
            pn.fill(x + 1.0, SY + 1.0, w - 2.0, SH - 2.0, 5.0, clear(ORANGE, 0.16));
        }
        if j == chosen {
            pn.frame(x + 2.0, SY + 2.0, w - 4.0, SH - 4.0, 4.0, 2.0, INK);
        } else if j > 0 && j != chosen + 1 {
            pn.line((x, SY + 8.0), (x, SY + SH - 8.0), 1.0, rgb(0xd8d2c8));
        }
        pn.text(x + 9.0, SY + 14.0, 10.5, Al::Left, if j == playing { ORANGE } else { GREY }, &format!("{}", j + 1));
        notation(pn, k, (x + 11.0, SY + 26.0, w - 22.0, 34.0), 40, 1.8, (INK, ORANGE), hand, cuts);
        let mut name = SCRATCHES[k].name.replace(" clicks", "").replace(" click", "");
        if name.chars().count() > 14 {
            name = name.chars().take(13).collect::<String>() + "…";
        }
        pn.text(x + w * 0.5, SY + SH - 14.0, 10.5, Al::Mid, INK, &name);
        if j == playing {
            let gx = x + 11.0 + (w - 22.0) * pn.probe(cell::ROUND);
            pn.line((gx, SY + 22.0), (gx, SY + 72.0), 1.5, ORANGE);
        }
    }
}

/// The whole record, and where the needle is. A click sets the cue.
fn whole_record(pn: &mut Panel) {
    paper(pn);
    let (x, w) = (SX + 14.0, SW - 28.0);
    let r = pn.touch("cue", pn.rect(x, SY, w, SH), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    if (r.dragged() || r.clicked())
        && let Some(at) = r.interact_pointer_pos()
    {
        pn.set(CUE, ((at - pn.at(x, SY)).x / pn.rect(0.0, 0.0, w, 1.0).width()).clamp(0.0, 1.0));
    }
    wave(pn, x, SY + 14.0, w, SH - 32.0, INK);
    let cue = x + w * pn.v(CUE) * 0.98;
    pn.line((cue, SY + 8.0), (cue, SY + SH - 8.0), 2.0, rgb(0x2b59ff));
    pn.text(
        if pn.v(CUE) > 0.9 { cue - 6.0 } else { cue + 6.0 },
        SY + SH - 11.0,
        10.5,
        if pn.v(CUE) > 0.9 { Al::Right } else { Al::Left },
        rgb(0x2b59ff),
        "Cue",
    );
    if pn.probe(cell::ACTIVE) > 0.5 {
        let long = pn.probe(cell::LONG).max(0.1);
        let at = pn.probe(cell::PLACE) / long;
        let at = if pn.on(AROUND) { at - at.floor() } else { at };
        if (0.0..=1.0).contains(&at) {
            pn.line((x + w * at, SY + 6.0), (x + w * at, SY + SH - 6.0), 2.0, ORANGE);
        }
    }
}

fn controls(pn: &mut Panel) {
    let y = 524.0;
    let groups: [(&str, &[P]); 6] = [
        ("Record", &[CUE, TUNE]),
        ("Hands", &[HAND, REACH, QUICK, TIGHT, TURNS, SLIP]),
        ("Fader", &[SHARP, BLEED]),
        ("Motor", &[START, STOP, WOW]),
        ("Needle", &[TONE, WEAR, DIRT, NOISE, THUMP]),
        ("Play", &[TOUCH, LEVEL]),
    ];
    let step = 57.6;
    let mut x = 24.0;
    for (name, all) in groups {
        let w = step * all.len() as f32;
        pn.fill(x + 3.0, y, w - 6.0, 2.0, 0.0, INK);
        pn.text(x + 4.0, y + 13.0, 11.5, Al::Left, INK, name);
        for (k, p) in all.iter().enumerate() {
            pn.knob(*p, x + step * (k as f32 + 0.5), y + 47.0, 17.0);
        }
        x += w;
    }
    pn.keys(24.0, 630.0, 1152.0, 58.0, 36, 95);
}

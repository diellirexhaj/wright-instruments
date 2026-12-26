//! The window of Bendwright: a heavy red pedal on a dark stage, in space, with a treadle that tips
//! when it is pulled. Behind it the sound runs past as a wave: what was played comes from the left,
//! and what leaves the pedal on the right is squeezed or stretched by just as much as it was bent.

use super::P::*;
use super::{STEPS, seen, start_steps};
use crate::kit::called;
use wright_core::face::light::{Camera, P3, Scene, p3};
use wright_core::face::*;

const GOLD: Color32 = rgb(0xffc93c);
const CREAM: Color32 = rgb(0xfff3dc);
const BLACK: Color32 = rgb(0x17110f);

pub fn draw(pn: &mut Panel) {
    pedal(pn, 366.0, 14.0, 328.0, 430.0);
    left(pn);
    right(pn);
    bottom(pn);
}

/// Cast iron, painted, with a chipped edge.
fn block(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    let r = pn.rect(x, y, w, h);
    light::shadow(&pn.p, r, 9.0, 8.0, 0.60);
    light::lit_box(&pn.p, r, 9.0, rgb(0xae1a21), 0.09);
    if !name.is_empty() {
        pn.title(x + 14.0, y + 17.0, 17.0, Al::Left, GOLD, name);
    }
}

fn dial(pn: &mut Panel, p: super::P, x: f32, y: f32, r: f32, name: &str) {
    let (_, near) = pn.bare_knob(Knob::Chicken, BLACK, p as usize, x, y, r);
    let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
    pn.text(x, y + r + 12.0, 11.0, Al::Mid, if near { GOLD } else { CREAM }, &text);
}

fn signed(x: f32) -> String {
    if x.abs() < 0.005 {
        "0".into()
    } else if (x - x.round()).abs() < 0.005 {
        format!("{x:+.0}")
    } else {
        format!("{x:+.1}")
    }
}

/// The wave of a sound that runs along the stage: `bend` is the shift in semitones.
fn wave(from: f32, to: f32, bend: f32, high: f32, phase: f32, tall: f32) -> Vec<P3> {
    let turns = 3.1 * (bend.clamp(-24.0, 24.0) / 12.0).exp2();
    let n = ((to - from) * turns * 13.0).clamp(24.0, 170.0) as usize;
    (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let px = from + (to - from) * t;
            // It fades out at the edge of the stage.
            let edge = ((px.abs() - 2.35) / -0.9).clamp(0.0, 1.0);
            p3(px, high + tall * (0.25 + 0.75 * edge) * ((px * turns - phase) * std::f32::consts::TAU / 2.0).sin(), -2.3)
        })
        .collect()
}

fn pedal(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    // The stage: black and polished, with one lamp above.
    let field = pn.rect(x, y, w, h);
    light::shadow(&pn.p, field, 18.0, 9.0, 0.6);
    light::field(&pn.p, field, 18.0, 9, 14, |u, v| {
        let d = ((u - 0.5) * 1.5).powi(2) + ((v - 0.62) * 1.25).powi(2);
        between(rgb(0x120807), rgb(0x5a2a20), (1.0 - d * 2.3).clamp(0.0, 1.0).powi(2))
    });
    light::rim(&pn.p, field, 18.0, 1.3, 0.35);
    let t = pn.probe(seen::PEDAL);
    let shift = pn.probe(seen::SHIFT);
    // A display between two lamps.
    pn.fill(x + 95.0, y + 14.0, w - 190.0, 56.0, 7.0, rgb(0x160505));
    light::inner_shadow(&pn.p, pn.rect(x + 95.0, y + 14.0, w - 190.0, 56.0), 7.0, 8.0, 0.7);
    light::rim(&pn.p, pn.rect(x + 94.0, y + 13.0, w - 188.0, 58.0), 8.0, 1.2, -0.4);
    let words = signed((shift * 10.0).round() / 10.0).replace('+', "");
    // It is drawn from its left upper corner.
    let wide = 34.0 * 0.52 * (1.42 * words.chars().filter(|c| *c != '.').count() as f32 - 0.42);
    pn.seven(x + (w - wide) / 2.0, y + 25.0, 34.0, rgb(0xff5a3c), &words);
    let pick = pn.probe(seen::PICK);
    pn.led(x + 48.0, y + 34.0, 8.0, GOLD, pick);
    pn.text(x + 48.0, y + 55.0, 11.0, Al::Mid, CREAM, "pick");
    let hold = pn.on(HOLD);
    pn.led(x + w - 48.0, y + 34.0, 8.0, rgb(0x6fd3ff), if hold { 1.0 } else { 0.0 });
    pn.text(x + w - 48.0, y + 55.0, 11.0, Al::Mid, CREAM, "hold");

    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(field.shrink(2.0).intersect(whole.clip_rect()));
    let sway = pn.sway(field);
    let cx = x + w / 2.0;
    let cam = Camera::new(pn.at(cx - 2.0, y + 268.0), 82.0).turn(-0.40 + 0.10 * sway.x, 0.66 - 0.06 * sway.y).away(9.0);
    let level = pn.level();

    // The wave: played on the left, bent on the right, with a thinner one for every other voice.
    let run = (pn.time as f32 * 1.6).fract() * 2.0 * (level > 0.0) as u8 as f32;
    let tall = 0.13 + 0.20 * level;
    let air = Camera::new(pn.at(cx, y + 204.0), 66.0).turn(0.05 * sway.x, 0.0).away(14.0);
    let mut waves = Scene::new(air);
    waves.neon(&wave(-2.75, 0.02, 0.0, 1.62, run, tall), 2.0, 9.0, rgb(0xffe9c4));
    for p in [seen::SECOND, seen::THIRD] {
        let d = pn.probe(p);
        if pn.pick_of(HARMONY) > 0 && d.abs() < 90.0 {
            waves.neon(&wave(0.0, 2.75, d, 1.62, run, tall * 0.7), 1.2, 6.0, rgb(0xff7a4a));
        }
    }
    waves.neon(&wave(0.0, 2.75, shift, 1.62, run, tall), 2.2, 11.0, GOLD);
    waves.show(&pn.p);
    pn.text(x + 14.0, y + 82.0, 11.0, Al::Left, rgb(0xf3dfc0), "played");
    pn.text(x + w - 14.0, y + 82.0, 11.0, Al::Right, GOLD, "bent");

    // The housing: cast iron with cut corners.
    let red = rgb(0xd0202a);
    let ring = |hx: f32, hz: f32, cut: f32, up: f32| -> [P3; 8] {
        [
            p3(-hx + cut, up, hz),
            p3(hx - cut, up, hz),
            p3(hx, up, hz - cut),
            p3(hx, up, -hz + cut),
            p3(hx - cut, up, -hz),
            p3(-hx + cut, up, -hz),
            p3(-hx, up, -hz + cut),
            p3(-hx, up, hz - cut),
        ]
    };
    let mut body = Scene::new(cam);
    (body.gloss, body.ambient) = (0.55, 0.30);
    let rings = [ring(1.10, 1.92, 0.26, 0.0), ring(1.10, 1.92, 0.26, 0.40), ring(1.00, 1.82, 0.24, 0.52)];
    for pair in rings.windows(2) {
        for k in 0..8 {
            let j = (k + 1) % 8;
            body.solid(&[[pair[0][k], pair[0][j], pair[1][j], pair[1][k]]], red);
        }
    }
    let top = rings[2];
    body.bias = -0.5;
    for q in [[0, 1, 2, 7], [7, 2, 3, 6], [6, 3, 4, 5]] {
        body.solid(&[q.map(|k: usize| top[k])], shade(red, -0.28));
    }
    body.mirror(0.0, 0.9, 0.35);
    body.bias = 0.0;
    body.shadow(p3(0.12, 0.0, 0.1), 4.0, 5.6, 0.75);
    body.show(&pn.p);
    let mut edge: Vec<_> = top.iter().map(|q| cam.see(*q).0).collect();
    edge.push(edge[0]);
    pn.p.add(egui::Shape::line(edge, egui::Stroke::new(1.2, clear(rgb(0xffb0a0), 0.55))));

    // Light gets out from below the treadle with every pick.
    let shine = (0.25 + 0.75 * level.max(pick)).min(1.0);
    let mut lamp = Scene::new(cam);
    let toe_open = 1.0 - t;
    lamp.glow(p3(0.0, 0.62, -1.25), 0.95, clear(GOLD, shine * (0.18 + 0.55 * toe_open)));
    lamp.glow(p3(0.0, 0.62, 1.30), 0.95, clear(GOLD, shine * (0.18 + 0.55 * t)));
    lamp.show(&pn.p);

    // The axle and what carries it.
    let steel = rgb(0xc4c9d1);
    let mut axle = Scene::new(cam);
    axle.gloss = 0.8;
    for side in [-1.0f32, 1.0] {
        axle.block(p3(side * 0.93, 0.50, -0.24), p3(side * 1.05, 1.00, 0.24), shade(red, -0.06));
        axle.lathe(p3(side * 1.05 - 0.06, 0.88, 0.0), &[(0.0, 0.10), (0.16, 0.10), (0.18, 0.06), (0.18, 0.0)], 14, steel, |q| {
            p3(q.y, q.x, q.z)
        });
    }
    axle.show(&pn.p);

    // The treadle turns around the axle: heel down is no bend, toe down all of it.
    let lean = pn.spring("treadle", 0.25 * (1.0 - 2.0 * t), 0.16, 0.35);
    let (sin, cos) = lean.sin_cos();
    let on = |px: f32, along: f32, up: f32| p3(px, 0.93 - along * sin + up * cos, along * cos + up * sin);
    let half = |along: f32| 0.88 - 0.035 * along;
    let slab = |s: &mut Scene, a: f32, b: f32, inset: f32, low: f32, high: f32, color: Color32| {
        let c = |right: f32, along: f32, up: f32| on(right * (half(along) - inset), along, up);
        s.solid(
            &[
                [c(-1.0, b, low), c(1.0, b, low), c(1.0, b, high), c(-1.0, b, high)],
                [c(1.0, a, low), c(-1.0, a, low), c(-1.0, a, high), c(1.0, a, high)],
                [c(1.0, b, low), c(1.0, a, low), c(1.0, a, high), c(1.0, b, high)],
                [c(-1.0, a, low), c(-1.0, b, low), c(-1.0, b, high), c(-1.0, a, high)],
                [c(-1.0, b, high), c(1.0, b, high), c(1.0, a, high), c(-1.0, a, high)],
            ],
            color,
        );
    };
    let mut plate = Scene::new(cam);
    (plate.gloss, plate.ambient) = (0.9, 0.36);
    slab(&mut plate, -1.72, 1.72, 0.0, 0.0, 0.13, steel);
    plate.show(&pn.p);
    let mut pad = Scene::new(cam);
    (pad.gloss, pad.ambient) = (0.35, 0.40);
    slab(&mut pad, -1.62, 1.62, 0.08, 0.13, 0.15, rgb(0x171413));
    pad.show(&pn.p);
    let mut ribs = Scene::new(cam);
    (ribs.gloss, ribs.ambient) = (0.55, 0.42);
    for k in 0..15 {
        let a = -1.54 + k as f32 * 0.206;
        // Gold at both ends says where one stands.
        let color = if k == 0 || k == 14 { GOLD } else { rgb(0x3b3532) };
        slab(&mut ribs, a, a + 0.125, 0.13, 0.15, 0.215, color);
    }
    ribs.show(&pn.p);

    // Toe and heel say where they lead.
    for (along, value, right, near) in [(-1.72, pn.v(TOE), true, t), (1.72, pn.v(HEEL), false, 1.0 - t)] {
        let end = cam.see(on(if right { half(along) } else { -half(along) }, along, 0.10)).0 - pn.origin;
        let tx = if right { (end.x + 62.0).min(x + w - 34.0) } else { (end.x - 34.0).max(x + 34.0) };
        let ty = end.y + if right { 32.0 - 40.0 * t } else { 8.0 };
        light::shadow(&pn.p, pn.rect(tx - 26.0, ty - 12.0, 52.0, 24.0), 5.0, 5.0, 0.6);
        light::lit_box(&pn.p, pn.rect(tx - 26.0, ty - 12.0, 52.0, 24.0), 5.0, between(rgb(0xb98a1f), GOLD, 0.35 + 0.65 * near), 0.08);
        pn.title(tx, ty + 0.5, 16.0, Al::Mid, BLACK, &signed(value));
    }
    pn.p = whole;

    let (top, bottom) = (y + 140.0, y + h - 36.0);
    let r = pn
        .touch("treadle", pn.rect(cx - 134.0, top, 268.0, bottom - top), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeVertical);
    let hand = pn.pick_of(HAND);
    if r.dragged() && r.drag_delta().y != 0.0 {
        // Pulled towards the toe it goes to the toe.
        let new = (pn.v(PEDAL) - r.drag_delta().y / (bottom - top) * 1.2).clamp(0.0, 1.0);
        pn.set(PEDAL, new);
    }
    if r.double_clicked() {
        let new = if pn.v(PEDAL) > 0.5 { 0.0 } else { 1.0 };
        pn.set(PEDAL, new);
    }
    let words = match (pn.pick_of(MOTION), hand) {
        (1, _) => "moves by itself at every pick",
        (2 | 3, _) => "moves by itself with the beat",
        (_, 1) => "waits for the wheel or a pedal",
        (_, 2) => "waits for the pitch wheel",
        (_, 3) => "C4 on the keys is no shift",
        _ => "pull the treadle, double click for toe or heel",
    };
    pn.text(cx, y + h - 17.0, 11.5, Al::Mid, CREAM, words);
}

fn left(pn: &mut Panel) {
    block(pn, 14.0, 14.0, 338.0, 104.0, "");
    pn.choice(METHOD, 28.0, 26.0, 310.0, 26.0);
    dial(pn, TIGHT, 62.0, 80.0, 15.0, "Tight");
    dial(pn, SENSE, 128.0, 80.0, 15.0, "Feels picks");
    let words = ["whole chords, hardly any delay", "one string at a time, the cleanest", "two heads that take turns, warbling"]
        [pn.pick_of(METHOD).min(2)];
    pn.text(178.0, 76.0, 11.0, Al::Left, rgb(0xf7cdb4), words);

    block(pn, 14.0, 128.0, 338.0, 192.0, "TREADLE");
    pn.pick_bare(HAND, 118.0, 134.0, 108.0);
    pn.pick_bare(STEPPED, 232.0, 134.0, 108.0);
    pn.choice(MOTION, 28.0, 166.0, 310.0, 24.0);
    dial(pn, HEEL, 60.0, 222.0, 23.0, "Heel");
    dial(pn, TOE, 124.0, 222.0, 23.0, "Toe");
    let motion = pn.pick_of(MOTION);
    let (a, b) = if motion == 1 { ((TIME, "Takes"), (SHAPE, "Curve")) } else { ((RISE, "Up"), (FALL, "Down")) };
    dial(pn, a.0, 182.0, 225.0, 15.0, a.1);
    dial(pn, b.0, 230.0, 225.0, 15.0, b.1);
    if matches!(motion, 2 | 3) {
        dial(pn, SHAPE, 276.0, 225.0, 15.0, "Curve");
        pn.pick_bare(BEAT, 282.0, 282.0, 58.0);
        pn.text(276.0, 293.0, 11.0, Al::Right, CREAM, "there in");
    }
    // The way of the treadle as a line.
    way(pn, 28.0, 268.0, if matches!(motion, 2 | 3) { 180.0 } else { 310.0 }, 42.0);

    block(pn, 14.0, 330.0, 338.0, 114.0, "VOICES");
    pn.pick_bare(HARMONY, 108.0, 336.0, 124.0);
    let how = pn.pick_of(HARMONY);
    if how == 3 || pn.pick_of(STEPPED) == 2 {
        pn.pick_bare(KEY, 238.0, 336.0, 42.0);
        pn.pick_bare(SCALE, 284.0, 336.0, 58.0);
    }
    match how {
        0 => pn.text(183.0, 398.0, 12.0, Al::Mid, rgb(0xf7cdb4), "One voice. Choose more above."),
        1 => {
            dial(pn, CENTS, 130.0, 394.0, 18.0, "Cents");
            dial(pn, SPREAD, 230.0, 394.0, 18.0, "Spread");
        }
        _ => {
            for (k, (p, name)) in
                [(DIST_1, "Second"), (LEVEL_1, "Level"), (DIST_2, "Third"), (LEVEL_2, "Level"), (SPREAD, "Spread")].into_iter().enumerate()
            {
                dial(pn, p, 44.0 + 53.0 * k as f32, 396.0, 15.0, name);
            }
            pn.switch_named(FOLLOW, 303.0, 396.0, "");
            pn.text(317.0, 423.0, 11.0, Al::Mid, CREAM, "They follow");
        }
    }
}

/// What was played, and where it was bent to, over the last seconds.
fn lines(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let head = pn.probe(seen::HEAD) as usize;
    let at = |ago: usize| {
        let k = seen::WAY + 2 * ((head + seen::LONG - ago) % seen::LONG);
        let note = pn.probe(k);
        (note > 0.0).then(|| (note, note + pn.probe(k + 1)))
    };
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for (a, b) in (0..seen::LONG).filter_map(at) {
        (low, high) = (low.min(a).min(b), high.max(a).max(b));
    }
    if low > high {
        return;
    }
    let (low, high) = ((low - 2.0).min(high - 14.0), high + 2.0);
    let place = |note: f32| y + h - (note - low) / (high - low) * h;
    let mut octave = (low / 12.0).ceil() * 12.0;
    while octave < high {
        pn.line((x, place(octave)), (x + w, place(octave)), 1.0, clear(CREAM, 0.14));
        pn.text(x + w - 2.0, place(octave) - 6.0, 11.0, Al::Right, clear(CREAM, 0.4), &called(octave));
        octave += 12.0;
    }
    for (bent, color, wide) in [(false, clear(CREAM, 0.6), 1.3), (true, GOLD, 2.2)] {
        let mut part: Vec<(f32, f32)> = Vec::new();
        for ago in 0..=seen::LONG {
            let point = if ago < seen::LONG { at(ago) } else { None };
            match point {
                Some((a, b)) => part.push((x + w * (1.0 - ago as f32 / seen::LONG as f32), place(if bent { b } else { a }))),
                None => {
                    if part.len() > 2 {
                        pn.path(&part, wide, color);
                    }
                    part.clear();
                }
            }
        }
    }
}

/// How the treadle will go, with a dot where it is.
fn way(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    light::hollow(&pn.p, pn.rect(x, y, w, h), 4.0, rgb(0x1a0607), 9.0);
    let (motion, k) = (pn.pick_of(MOTION), 4f32.powf(pn.v(SHAPE)));
    let line: Vec<(f32, f32)> = (0..=48)
        .map(|i| {
            let t = i as f32 / 48.0;
            let s = match motion {
                1 | 2 => t.powf(k),
                3 => (1.0 - (2.0 * t - 1.0).abs()).powf(k),
                _ => t,
            };
            (x + 6.0 + t * (w - 12.0), y + h - 6.0 - s * (h - 12.0))
        })
        .collect();
    let now = pn.probe(seen::PEDAL);
    if matches!(motion, 1..=3) {
        pn.path(&line, 1.8, GOLD);
    } else {
        pn.line((x + 6.0, y + h / 2.0), (x + w - 6.0, y + h / 2.0), 1.0, clear(GOLD, 0.3));
    }
    let py = if matches!(motion, 1..=3) { y + h - 6.0 - now * (h - 12.0) } else { y + h / 2.0 };
    let px = if motion == 1 || motion == 2 { x + 6.0 + now.powf(1.0 / k) * (w - 12.0) } else { x + 6.0 + now * (w - 12.0) };
    pn.glow(px, py, 9.0, GOLD);
    pn.circle(px, py, 3.5, CREAM);
}

fn right(pn: &mut Panel) {
    block(pn, 708.0, 14.0, 338.0, 104.0, "SHARDS");
    pn.pick_bare(SYNC, 812.0, 20.0, 84.0);
    pn.switch_named(BACK, 916.0, 32.0, "Backwards");
    let length = if pn.pick_of(SYNC) == 0 { (SPLICE, "Length") } else { (SPLICE, "(synced)") };
    for (k, (p, name)) in [(SHARDS, "Shards"), length, (SHARD_PITCH, "Pitch"), (REPEAT, "Repeats")].into_iter().enumerate() {
        dial(pn, p, 752.0 + 82.0 * k as f32, 70.0, 18.0, name);
    }
    block(pn, 708.0, 128.0, 338.0, 92.0, "METAL");
    pn.switch_named(TRACK, 812.0, 145.0, "Bell follows the note");
    for (k, (p, name)) in [(SLIP, "Slip"), (RING, "Ring"), (RING_HZ, "Bell")].into_iter().enumerate() {
        dial(pn, p, 768.0 + 108.0 * k as f32, 180.0, 16.0, name);
    }
    block(pn, 708.0, 230.0, 164.0, 90.0, "BODY");
    dial(pn, KEEP, 752.0, 280.0, 16.0, "Keep");
    dial(pn, THROAT, 826.0, 280.0, 16.0, "Size");
    let hold = pn.on(HOLD);
    block(pn, 882.0, 230.0, 164.0, 90.0, "");
    let r = pn.touch("hold", pn.rect(894.0, 240.0, 140.0, 68.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let y = if hold { 3.0 } else { 0.0 };
    pn.circle(964.0, 272.0 + 3.0, 28.0, rgb(0x4e070b));
    pn.circle(964.0, 270.0 + y, 26.0, rgb(0xc9ccd1));
    pn.circle(964.0, 268.5 + y, 22.0, if r.hovered() { rgb(0xf4f6f8) } else { rgb(0xe3e6ea) });
    pn.ring(964.0, 268.5 + y, 17.0, 1.0, clear(Color32::BLACK, 0.18));
    pn.title(964.0, 268.5 + y, 13.0, Al::Mid, if hold { rgb(0x1879a8) } else { BLACK }, "HOLD");
    pn.text(964.0, 309.0, 11.0, Al::Mid, CREAM, if hold { "the chord stays" } else { "keeps the chord" });
    if r.clicked() {
        pn.set(HOLD, !hold as u8 as f32);
    }
    block(pn, 708.0, 330.0, 338.0, 114.0, "AMP");
    for (k, (p, name)) in [(DRIVE, "Drive"), (DARK, "Darker"), (ROOM, "Room"), (DRY, "Dry"), (WET, "Bent")].into_iter().enumerate() {
        dial(
            pn,
            p,
            740.0 + 64.0 * k as f32 + if p == WET { 10.0 } else { 0.0 },
            if p == WET { 383.0 } else { 388.0 },
            if p == WET { 24.0 } else { 18.0 },
            name,
        );
    }
}

fn bottom(pn: &mut Panel) {
    let (x, y, w, h) = (14.0, 456.0, 1032.0, 170.0);
    block(pn, x, y, w, h, "");
    // What goes in and what comes out, on a scale of notes.
    let gx = 30.0;
    light::hollow(&pn.p, pn.rect(gx, y + 14.0, 306.0, h - 28.0), 5.0, rgb(0x1a0607), 12.0);
    let chords = pn.pick_of(METHOD) == 0;
    if !chords {
        lines(pn, gx + 6.0, y + 46.0, 294.0, h - 68.0);
    }
    let bars = if chords { 48 } else { 0 };
    for k in 0..bars {
        let l = pn.probe(seen::BANDS + k);
        let bx = gx + 6.0 + k as f32 * 6.13;
        let tall = l * (h - 66.0);
        let foot = y + h - 22.0;
        // At rest a row of small lamps is left.
        pn.fill(bx, foot - 2.0, 4.6, 3.0, 1.0, rgb(0x8a2320));
        if tall > 1.0 {
            pn.grad(bx, foot - tall, 4.6, tall, 1.0, between(rgb(0xd8432f), rgb(0xffe08a), l), rgb(0x7a1015));
            pn.fill(bx, foot - tall - 1.0, 4.6, 2.0, 1.0, between(rgb(0xff7a4a), rgb(0xfff3c8), l));
        }
    }
    let note = pn.probe(seen::NOTE);
    let name = |n: f32| if (12.0..120.0).contains(&n) { called(n) } else { "-".into() };
    let mut words =
        if note > 0.0 { format!("{}  to  {}", name(note), name(note + pn.probe(seen::SHIFT))) } else { "no single note".to_owned() };
    for p in [seen::SECOND, seen::THIRD] {
        let d = pn.probe(p);
        if note > 0.0 && d < 90.0 {
            words += &format!("  {}", name(note + d));
        }
    }
    pn.write(Face::Mono, gx + 10.0, y + 30.0, 13.0, Al::Left, if note > 0.0 { CREAM } else { rgb(0xc08d80) }, &words);

    // The steps.
    let on = pn.pick_of(MOTION) == 4;
    pn.title(356.0, y + 24.0, 17.0, Al::Left, if on { GOLD } else { rgb(0xffdf94) }, "STEPS");
    if !on && pn.button("Walk", 424.0, y + 13.0, 66.0, 22.0, false) {
        pn.set(MOTION, 4.0);
    }
    if on && pn.button("Walking", 424.0, y + 13.0, 76.0, 22.0, true) {
        pn.set(MOTION, 0.0);
    }
    if pn.shared.array(STEPS).is_none() {
        pn.shared.set_array(STEPS, start_steps());
    }
    let (sx, sy, sw, sh) = (356.0, y + 42.0, 512.0, h - 66.0);
    let count = pn.v(COUNT) as usize;
    let now = pn.probe(seen::STEP) as usize;
    let cell = sw / 16.0;
    let mut steps = pn.shared.array(STEPS).unwrap_or_else(start_steps);
    steps.resize(16, 0.0);
    light::hollow(&pn.p, pn.rect(sx, sy, sw, sh), 4.0, rgb(0x1a0607), 12.0);
    for line in [-12.0f32, 0.0, 12.0] {
        let ly = sy + sh / 2.0 - line / 24.0 * (sh / 2.0 - 6.0);
        pn.line((sx, ly), (sx + sw, ly), 1.0, clear(CREAM, if line == 0.0 { 0.35 } else { 0.12 }));
    }
    let r = pn.touch("steps", pn.rect(sx, sy, sw, sh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    if let Some(p) = r.interact_pointer_pos()
        && (r.dragged() || r.drag_started() || r.clicked())
    {
        let k = (((p.x - pn.origin.x - sx) / cell).max(0.0) as usize).min(15);
        let new = (-(p.y - pn.origin.y - sy - sh / 2.0) / (sh / 2.0 - 6.0) * 24.0).clamp(-24.0, 24.0).round();
        if steps[k] != new {
            pn.shared.edit(STEPS, k, new, start_steps);
            pn.mem.touched = true;
            steps[k] = new;
        }
    }
    for (k, s) in steps.iter().enumerate() {
        let (cx, used) = (sx + k as f32 * cell, k < count);
        let middle = sy + sh / 2.0;
        let to = middle - s / 24.0 * (sh / 2.0 - 6.0);
        let lit = on && k == now;
        if lit {
            pn.fill(cx + 1.0, sy, cell - 2.0, sh, 2.0, clear(GOLD, 0.16));
        }
        let color = if !used {
            clear(CREAM, 0.14)
        } else if lit {
            GOLD
        } else if on {
            rgb(0xe8545a)
        } else {
            rgb(0x8a3a3a)
        };
        pn.fill(cx + 4.0, to.min(middle), cell - 8.0, (to - middle).abs().max(1.0), 1.0, clear(color, 0.35));
        pn.fill(cx + 3.0, to - 3.0, cell - 6.0, 6.0, 2.0, color);
        pn.text(cx + cell / 2.0, sy + sh + 10.0, 11.0, Al::Mid, if used { CREAM } else { clear(CREAM, 0.62) }, &signed(*s));
    }
    dial(pn, COUNT, 912.0, y + 48.0, 16.0, "Count");
    dial(pn, SLIDE, 992.0, y + 48.0, 16.0, "Slide");
    dial(pn, CHOP, 912.0, y + 116.0, 16.0, "Chop");
    pn.pick(PACE, 950.0, y + 112.0, 84.0);
}

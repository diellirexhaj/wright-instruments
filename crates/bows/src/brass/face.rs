//! The face of Brasswright: a jazz poster of cut paper, on which polished brass plays. The louder,
//! the further the rays from the bell.

use super::P::*;
use super::kinds::{GROUPS, KINDS, MUTES, NAMES, parts};
use super::play::TONGUES;
use super::{LIGHTS, POOL, STEP, STEP_NAMES, STEPS};
use crate::player::switch_base;
use wright_core::face::*;

const INK: Color32 = rgb(0x1a1512);
const CREAM: Color32 = rgb(0xfaf0d8);
const RED: Color32 = rgb(0xd8361f);
const TEAL: Color32 = rgb(0x17627a);
const YELLOW: Color32 = rgb(0xf0a81c);
const BRASS: [Color32; 3] = [rgb(0xfff1b8), rgb(0xe0a32e), rgb(0x7a4a0e)];
const SIGNS: [&str; 12] = ["touch", "short", "stab", "accent", "swell", "flutter", "double", "fall", "doit", "mute", "shake", "growl"];

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    poster(pn, 16.0, 14.0, 640.0, 332.0);
    let (x, w) = (672.0, 492.0);
    // Headlines instead of tabs.
    for (k, name) in ["Playing", "Lips", "Horn", "Pattern", "Stage"].iter().enumerate() {
        let bx = x + k as f32 * 99.0;
        let on = pn.num("tab") as usize == k;
        let hit = pn.touch(("tab", k), pn.rect(bx, 14.0, 95.0, 30.0), Sense::click());
        if hit.clicked() {
            pn.set_num("tab", k as f32);
        }
        pn.fill(
            bx,
            14.0,
            95.0,
            30.0,
            0.0,
            if on {
                INK
            } else if hit.hovered() {
                YELLOW
            } else {
                clear(YELLOW, 0.55)
            },
        );
        pn.title(bx + 47.5, 29.5, 15.0, Al::Mid, if on { CREAM } else { INK }, name);
    }
    let (y, h) = (50.0, 296.0);
    pn.fill(x, y, w, h, 0.0, th.panel);
    pn.fill(x, y, w, 5.0, 0.0, RED);
    match pn.num("tab") as usize {
        0 => playing(pn, x, y, w),
        1 => lips(pn, x, y, w),
        2 => horn(pn, x, y, w),
        3 => pattern(pn, x, y, w),
        _ => stage(pn, x, y, w),
    }

    tongues(pn, 16.0, 358.0, 640.0);
    // Who plays.
    pn.fill(16.0, 424.0, 312.0, 92.0, 0.0, TEAL);
    pn.title(28.0, 440.0, 13.0, Al::Left, YELLOW, "Who plays");
    light_pick(pn, KIND, 28.0, 470.0, 138.0);
    light_pick(pn, GROUP, 178.0, 470.0, 138.0);
    pn.fill(336.0, 424.0, 320.0, 92.0, 0.0, YELLOW);
    pn.title(348.0, 440.0, 13.0, Al::Left, INK, "In the bell");
    pn.pick_bare(MUTE_, 348.0, 456.0, 142.0);
    pn.pick_bare(HAND, 502.0, 456.0, 142.0);
    let mute = pn.pick_of(MUTE_);
    pn.write(
        Face::Sans,
        348.0,
        496.0,
        11.0,
        Al::Left,
        INK,
        [
            "Nothing: the whole sound",
            "Bright and pinched",
            "Round and far away",
            "Thin silver line",
            "Hand over the stem: wah",
            "Rubber cup: it speaks",
            "Soft cloth: a warm glow",
            "A fist: metal and buzz",
        ][mute.min(7)],
    );
    pn.write(
        Face::Sans,
        502.0,
        496.0,
        11.0,
        Al::Left,
        clear(INK, if mute == 4 || mute == 5 { 1.0 } else { 0.4 }),
        "moves stem and plunger",
    );

    pn.fill(672.0, 358.0, 492.0, 158.0, 0.0, th.panel);
    pn.fill(672.0, 358.0, 5.0, 158.0, 0.0, TEAL);
    pn.title(688.0, 374.0, 13.0, Al::Left, RED, "Expression");
    pn.pick(FROM_, 688.0, 404.0, 142.0);
    pn.pick(VOICES_, 842.0, 404.0, 142.0);
    pn.pick(PEDAL, 996.0, 404.0, 152.0);
    for (p, x) in [(DYNAMICS, 714.0), (RANGE, 773.0), (FEELING, 831.0), (WHEEL, 912.0), (LEVEL, 990.0)] {
        pn.knob(p, x, 466.0, 19.0);
    }
    pn.pick(SWITCH, 1042.0, 466.0, 106.0);

    keys(pn, 16.0, 530.0, 1148.0, 116.0);
}

/// A choice on a dark ground.
fn light_pick(pn: &mut Panel, p: super::P, x: f32, y: f32, w: f32) {
    pn.pick_bare(p, x, y - 8.0, w);
    let name = if p as usize == KIND as usize { "Instrument" } else { "Group" };
    pn.write(Face::Sans, x, y + 26.0, 10.5, Al::Left, clear(CREAM, 0.8), name);
}

fn keys(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (low, high) = (21u8, 108u8);
    pn.keys(x, y + 6.0, w, h - 6.0, low, high);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let white = |k: u8| (low..k).filter(|j| !black(*j)).count() as f32;
    let step = w / white(high + 1);
    let middle = |k: u8| x + white(k) * step + if black(k) { 0.0 } else { step / 2.0 };
    if let Some(base) = switch_base(pn.pick_of(SWITCH)) {
        let now = pn.probe(4) as usize;
        for (k, name) in SIGNS.iter().enumerate() {
            let key = base + k as u8;
            if key < low || key > high {
                continue;
            }
            let on = k < 7 && [0, 3, 4, 2, 5, 7, 8][k] == now;
            pn.fill(middle(key) - 4.5, y + 9.0, 9.0, 9.0, 0.0, if on { RED } else { TEAL });
            if on {
                pn.write(Face::Sans, middle(key), y - 3.0, 10.0, Al::Mid, RED, name);
            }
        }
    }
    let group = pn.pick_of(GROUP);
    let k = &KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)];
    let (a, b) = if group < 2 { (k.low, k.top) } else { (24, 96) };
    let (a, b) = (middle(a.max(low)) - step * 0.4, middle(b.min(high)) + step * 0.4);
    pn.fill(a, y, b - a, 4.0, 0.0, RED);
}

fn tongues(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let now = pn.probe(4) as usize;
    let step = w / TONGUES.len() as f32;
    let papers = [CREAM, rgb(0xf3d9a0)];
    for (k, name) in TONGUES.iter().enumerate() {
        let bx = x + k as f32 * step;
        let on = pn.pick_of(TONGUE) == k;
        let hit = pn.touch(("tongue", k), pn.rect(bx, y, step, 58.0), Sense::click());
        if hit.clicked() {
            pn.set(TONGUE, k as f32);
        }
        pn.fill(
            bx,
            y,
            step,
            58.0,
            0.0,
            if on {
                INK
            } else if hit.hovered() {
                YELLOW
            } else {
                papers[k % 2]
            },
        );
        if now == k && !on {
            pn.fill(bx, y + 54.0, step, 4.0, 0.0, RED);
        }
        let c = if on { YELLOW } else { INK };
        sign(pn, k, bx + step / 2.0, y + 20.0, c);
        pn.write(Face::Sans, bx + step / 2.0, y + 45.0, 11.0, Al::Mid, if on { CREAM } else { INK }, name);
    }
}

/// The shape of a tone in time, as a cut piece of paper.
fn sign(pn: &Panel, k: usize, x: f32, y: f32, c: Color32) {
    let block = |x0: f32, x1: f32, a: f32, b: f32| pn.shape(&[(x + x0, y - a), (x + x1, y - b), (x + x1, y + b), (x + x0, y + a)], c);
    match k {
        0 => {
            block(-20.0, -8.0, 2.0, 4.0);
            block(-5.0, 6.0, 4.0, 7.0);
            block(9.0, 20.0, 7.0, 11.0);
        }
        1 => block(-20.0, 20.0, 7.0, 7.0),
        2 => block(-18.0, 18.0, 11.0, 3.0),
        3 => block(-7.0, 7.0, 7.0, 7.0),
        4 => block(-4.0, 6.0, 12.0, 9.0),
        5 => {
            block(-20.0, -13.0, 11.0, 4.0);
            block(-13.0, 20.0, 1.5, 12.0);
        }
        6 => block(-20.0, 20.0, 0.5, 6.0),
        7 => (0..6).for_each(|j| block(-20.0 + 7.0 * j as f32, -15.5 + 7.0 * j as f32, 8.0, 8.0)),
        _ => (0..4).for_each(|j| {
            block(-19.0 + 10.0 * j as f32, -12.5 + 10.0 * j as f32, if j % 2 == 0 { 9.0 } else { 6.0 }, if j % 2 == 0 { 9.0 } else { 6.0 })
        }),
    }
}

/// A round tube along points, shaded like metal under a lamp from above.
fn metal(pn: &Panel, points: &[(f32, f32)], r: impl Fn(f32) -> f32, c: [Color32; 3]) {
    let mut long = vec![0.0f32];
    for p in points.windows(2) {
        long.push(long[long.len() - 1] + ((p[1].0 - p[0].0).powi(2) + (p[1].1 - p[0].1).powi(2)).sqrt());
    }
    let all = long[long.len() - 1].max(1.0);
    let at = |d: f32| {
        let k = long.iter().position(|l| *l >= d).unwrap_or(long.len() - 1).max(1);
        let q = ((d - long[k - 1]) / (long[k] - long[k - 1]).max(1e-3)).clamp(0.0, 1.0);
        (points[k - 1].0 + (points[k].0 - points[k - 1].0) * q, points[k - 1].1 + (points[k].1 - points[k - 1].1) * q)
    };
    for (off, wide, color) in
        [(0.0, 1.18, INK), (0.0, 1.0, c[2]), (-0.10, 0.80, between(c[1], c[2], 0.35)), (-0.20, 0.62, c[1]), (-0.36, 0.28, c[0])]
    {
        let mut d = 0.0;
        while d <= all {
            let rr = r(d / all);
            let (x, y) = at(d);
            pn.circle(x, y + off * rr, rr * wide, color);
            d += (rr * 0.35).clamp(0.8, 5.0);
        }
    }
}

/// Points on a soft curve through the given corners.
fn curve(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = p.len();
    let mut out = Vec::with_capacity(n * 12);
    for k in 0..n - 1 {
        let (a, b, c, d) = (p[k.saturating_sub(1)], p[k], p[k + 1], p[(k + 2).min(n - 1)]);
        for j in 0..12 {
            let t = j as f32 / 12.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out.push(p[n - 1]);
    out
}

fn poster(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let sound = pn.probe(2) > 0.0003;
    let e = if sound { pn.probe(3).clamp(0.0, 1.0) } else { 0.0 };
    let time = pn.time as f32;
    pn.fill(x, y, w, h, 0.0, RED);
    // Cut papers.
    pn.shape(&[(x, y), (x + w * 0.44, y), (x + w * 0.31, y + h), (x, y + h)], YELLOW);
    pn.shape(&[(x, y + h * 0.60), (x + w * 0.62, y + h * 0.78), (x + w * 0.58, y + h), (x, y + h)], TEAL);
    pn.shape(&[(x + w * 0.80, y), (x + w, y), (x + w, y + h * 0.42)], INK);
    pn.shape(&[(x + w * 0.70, y + h), (x + w, y + h * 0.66), (x + w, y + h)], CREAM);
    let kind = pn.pick_of(KIND).min(KINDS.len() - 1);
    let group = pn.pick_of(GROUP);
    // In a group, the instrument that sounds loudest is shown.
    let kind = if group >= 2 {
        let (all, _) = parts(group, kind);
        let mut best = (0.0, all[0].kind);
        for q in 0..POOL {
            let v = pn.probe(LIGHTS + q);
            let j = ((v / 2.0) as usize).min(4);
            if v - 2.0 * j as f32 > best.0 {
                best = (v - 2.0 * j as f32, all[j].kind);
            }
        }
        best.1
    } else {
        kind
    };
    let (cx, cy) = (x + w * 0.5, y + h * 0.5);
    // Where the bell is, which way it points, and how wide it is.
    let (bell, dir, wide) = match kind {
        0..=3 => ((cx + 160.0, cy - 18.0), 0.0f32, [56.0, 42.0, 50.0, 62.0][kind]),
        4..=6 => ((cx + 176.0, cy - 58.0), 0.0, 62.0),
        7 | 8 => ((cx + 96.0, cy + 44.0), 0.5, 78.0),
        9 | 10 => ((cx + 60.0, cy - 104.0), -1.25, 80.0),
        _ => ((cx + 222.0, cy + 58.0), -0.12, 40.0),
    };
    // Rays: more and longer when it is loud.
    let mute = pn.probe(7) as usize;
    let rays = 11;
    for k in 0..rays {
        let q = k as f32 / (rays - 1) as f32 * 2.0 - 1.0;
        let a = dir + q * 0.62;
        let shiver = 1.0 + 0.10 * (time * 9.0 + k as f32 * 2.1).sin() * e;
        let long =
            if sound { (24.0 + 190.0 * e) * shiver * if k % 2 == 0 { 1.0 } else { 0.62 } * if mute > 0 { 0.6 } else { 1.0 } } else { 15.0 };
        let (r0, r1) = (24.0, 24.0 + long);
        let side = 2.0 + 5.0 * e;
        let (s, c) = a.sin_cos();
        let o = (
            bell.0 - s * q * 0.0 + (dir + std::f32::consts::FRAC_PI_2).cos() * q * wide * 0.8,
            bell.1 + (dir + std::f32::consts::FRAC_PI_2).sin() * q * wide * 0.8,
        );
        let tip = (o.0 + c * r1, o.1 + s * r1);
        let color = [CREAM, YELLOW, INK][k % 3];
        let inside = |p: (f32, f32)| (p.0.clamp(x, x + w), p.1.clamp(y, y + h));
        pn.shape(
            &[
                inside((o.0 + c * r0, o.1 + s * r0)),
                inside((tip.0 - s * side, tip.1 + c * side)),
                inside((tip.0 + s * side, tip.1 - c * side)),
            ],
            color,
        );
    }
    match kind {
        0..=3 => trumpet(pn, cx, cy, kind, wide),
        4..=6 => trombone(pn, cx, cy, wide),
        7 | 8 => french(pn, cx, cy, wide),
        9 | 10 => tuba(pn, cx, cy, wide),
        _ => alphorn(pn, cx, cy),
    }
    in_the_bell(pn, mute, bell, dir, wide);
    // Letters.
    pn.write(Face::Poster, x + 18.0, y + 34.0, 37.0, Al::Left, INK, "BRASS");
    pn.write(Face::Poster, x + 18.0, y + 72.0, 37.0, Al::Left, RED, "WRIGHT");
    pn.write(Face::Poster, x + 18.0, y + h - 22.0, 17.0, Al::Left, CREAM, if group < 2 { NAMES[kind] } else { GROUPS[group.min(4)] });
    let players = if group == 0 {
        "tonight: solo".to_owned()
    } else if group == 2 {
        "tonight: five friends".to_owned()
    } else {
        format!("tonight: {} players and up", pn.v(PLAYERS) as usize)
    };
    pn.write(Face::Sans, x + w - 16.0, y + h - 18.0, 12.0, Al::Right, INK, &players);
    if mute > 0 {
        pn.write(Face::Sans, x + w - 16.0, y + 20.0, 12.0, Al::Right, CREAM, MUTES[mute.min(7)]);
    }
}

fn flare(pn: &Panel, x0: f32, x1: f32, y: f32, r0: f32, r1: f32) {
    // A bell from the side: narrow for long, then suddenly wide.
    let n = 90;
    let r = |t: f32| r0 + (r1 - r0) * (0.10 * t + 0.90 * t.powf(5.5));
    for k in 0..n {
        let t = k as f32 / n as f32;
        let (px, h, sw) = (x0 + (x1 - x0) * t, r(t), (x1 - x0) / n as f32 + 0.6);
        pn.fill(px, y - h - 1.6, sw, 2.0 * h + 3.2, 0.0, INK);
    }
    for k in 0..n {
        let t = k as f32 / n as f32;
        let (px, h, sw) = (x0 + (x1 - x0) * t, r(t), (x1 - x0) / n as f32 + 0.6);
        for (a, b, c, d) in [
            (-1.0, -0.62, BRASS[1], BRASS[0]),
            (-0.62, -0.30, BRASS[0], BRASS[1]),
            (-0.30, 0.45, BRASS[1], BRASS[2]),
            (0.45, 1.0, BRASS[2], between(BRASS[2], BRASS[1], 0.5)),
        ] {
            draw::down(&pn.p, pn.rect(px, y + h * a, sw, h * (b - a) + 0.4), c, d);
        }
    }
    // One line along each edge hides the steps between the strips.
    for side in [-1.0, 1.0] {
        let edge: Vec<_> = (0..=n).map(|k| k as f32 / n as f32).map(|t| (x0 + (x1 - x0) * t, y + side * (r(t) + 0.6))).collect();
        pn.path(&edge, 2.4, INK);
    }
    pn.fill(x1 - 2.0, y - r1 - 3.0, 6.0, 2.0 * r1 + 6.0, 3.0, INK);
    pn.fill(x1 - 1.0, y - r1 - 1.5, 3.6, 2.0 * r1 + 3.0, 2.0, BRASS[0]);
}

fn valves(pn: &Panel, x: f32, y: f32, gap: f32, long: f32, r: f32) {
    let sound = pn.probe(2) > 0.0003;
    let key = pn.probe(5).round() as i32;
    // How many half tones below the open tube: 1st two, 2nd one, 3rd three.
    let down = [0, 2, 1, 3, 6, 5, 7][((58 - key).rem_euclid(7)) as usize];
    for k in 0..3 {
        let on = sound && down >> k & 1 == 1;
        let vx = x + k as f32 * gap;
        let push = if on { 9.0 } else { 0.0 };
        pn.fill(vx - 2.5, y - long * 0.5 - 17.0 + push, 5.0, 18.0, 0.0, INK);
        pn.fill(vx - r - 0.5, y - long * 0.5 - 21.0 + push, r * 2.0 + 1.0, 6.0, 2.0, INK);
        pn.fill(vx - r + 1.0, y - long * 0.5 - 20.0 + push, r * 2.0 - 2.0, 3.5, 1.5, if on { RED } else { CREAM });
        pn.fill(vx - r - 1.6, y - long * 0.5 - 1.6, 2.0 * r + 3.2, long + 3.2, 3.0, INK);
        draw::across(&pn.p, pn.rect(vx - r, y - long * 0.5, r * 0.8, long), BRASS[2], BRASS[0]);
        draw::across(&pn.p, pn.rect(vx - r * 0.2, y - long * 0.5, r * 1.2, long), BRASS[0], BRASS[2]);
        for q in [0.08, 0.86] {
            pn.fill(vx - r - 1.0, y - long * 0.5 + long * q, 2.0 * r + 2.0, 4.0, 1.0, BRASS[1]);
        }
    }
}

fn trumpet(pn: &Panel, cx: f32, cy: f32, kind: usize, wide: f32) {
    let s = [1.0, 0.82, 0.90, 1.05][kind];
    let (l, r) = (cx - 190.0 * s, cx + 160.0);
    let top = cy - 18.0;
    metal(
        pn,
        &curve(&[
            (cx + 60.0, top + 48.0),
            (cx + 104.0 * s, top + 47.0),
            (cx + 122.0 * s, top + 24.0),
            (cx + 104.0 * s, top + 1.0),
            (cx + 50.0, top),
        ]),
        |_| 5.4,
        BRASS,
    );
    metal(
        pn,
        &curve(&[
            (cx - 60.0, top),
            (cx - 116.0 * s, top + 1.0),
            (cx - 134.0 * s, top + 24.0),
            (cx - 116.0 * s, top + 47.0),
            (cx - 20.0, top + 48.0),
        ]),
        |_| 5.4,
        BRASS,
    );
    metal(pn, &[(l + 14.0, top), (cx - 40.0, top)], |_| 4.8, BRASS);
    metal(pn, &[(l - 16.0, top), (l + 14.0, top)], |t| 9.0 - 5.5 * t.min(0.5) * 2.0, [rgb(0xffffff), rgb(0xc9ced2), rgb(0x5a6066)]);
    metal(pn, &[(cx - 60.0, top + 48.0), (cx + 60.0, top + 48.0)], |_| 5.4, BRASS);
    flare(pn, cx - 20.0, r, top, if kind == 3 { 9.0 } else { 6.0 }, wide);
    valves(pn, cx - 34.0, top + 22.0, 27.0, 82.0, 10.5);
    pn.ring(cx + 60.0, top + 24.0, 10.0, 3.0, BRASS[2]);
}

fn trombone(pn: &Panel, cx: f32, cy: f32, wide: f32) {
    let sound = pn.probe(2) > 0.0003;
    // Seven positions of the slide.
    let key = pn.probe(5);
    let place = if sound { (58.0 - key).rem_euclid(7.0) } else { 0.0 };
    let out = 16.0 * place;
    let top = cy - 58.0;
    let low = cy + 24.0;
    metal(
        pn,
        &curve(&[
            (cx + 20.0, top),
            (cx - 170.0, top),
            (cx - 218.0, top + 22.0),
            (cx - 218.0, top + 60.0),
            (cx - 170.0, low),
            (cx - 90.0, low),
        ]),
        |t| 9.0 - 3.0 * t,
        BRASS,
    );
    flare(pn, cx - 60.0, cx + 176.0, top, 8.5, wide);
    let end = cx + 128.0 + out;
    for dy in [0.0, 42.0] {
        metal(pn, &[(cx - 100.0, low + dy), (cx + 150.0, low + dy)], |_| 3.4, [rgb(0xffffff), rgb(0xc9ced2), rgb(0x5a6066)]);
        metal(pn, &[(cx - 20.0 + out, low + dy), (end, low + dy)], |_| 5.2, BRASS);
    }
    metal(
        pn,
        &curve(&[(end, low), (end + 24.0, low + 6.0), (end + 32.0, low + 21.0), (end + 24.0, low + 36.0), (end, low + 42.0)]),
        |_| 5.2,
        BRASS,
    );
    metal(pn, &[(cx - 14.0 + out, low), (cx - 14.0 + out, low + 42.0)], |_| 3.0, BRASS);
    metal(pn, &[(cx - 90.0, low), (cx - 90.0, low + 42.0)], |_| 3.0, BRASS);
    metal(
        pn,
        &[(cx - 130.0, low + 42.0), (cx - 100.0, low + 42.0)],
        |t| 10.0 - 6.0 * (t * 2.0).min(1.0),
        [rgb(0xffffff), rgb(0xc9ced2), rgb(0x5a6066)],
    );
}

fn french(pn: &Panel, cx: f32, cy: f32, wide: f32) {
    let ring = |r: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        (0..=40)
            .map(|k| {
                let a = from + (to - from) * k as f32 / 40.0;
                (cx - 14.0 + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    metal(pn, &ring(98.0, 0.9, 6.6), |t| 6.0 + 6.0 * t, BRASS);
    metal(pn, &ring(74.0, 0.0, std::f32::consts::TAU), |_| 5.6, BRASS);
    metal(pn, &ring(52.0, 0.4, 5.6), |_| 5.0, BRASS);
    metal(
        pn,
        &curve(&[(cx - 196.0, cy - 74.0), (cx - 140.0, cy - 72.0), (cx - 90.0, cy - 56.0), (cx - 60.0, cy - 30.0)]),
        |t| 3.4 + 2.0 * t,
        BRASS,
    );
    metal(pn, &[(cx - 212.0, cy - 75.0), (cx - 190.0, cy - 74.0)], |t| 8.0 - 4.6 * t, [rgb(0xffffff), rgb(0xc9ced2), rgb(0x5a6066)]);
    valves(pn, cx - 44.0, cy - 6.0, 27.0, 52.0, 10.0);
    // The bell looks at us.
    let (bx, by) = (cx + 96.0, cy + 44.0);
    pn.circle(bx, by, wide + 4.0, INK);
    draw::disc(&pn.p, pn.at(bx, by), wide, |r, a| {
        let light = (a + 2.2).cos() * 0.5 + 0.5;
        let c = between(BRASS[2], BRASS[1], light);
        if r < 0.36 {
            INK
        } else if r > 0.93 {
            BRASS[0]
        } else {
            between(between(INK, BRASS[2], 0.4), c, ((r - 0.36) / 0.4).clamp(0.0, 1.0))
        }
    });
}

fn tuba(pn: &Panel, cx: f32, cy: f32, wide: f32) {
    metal(
        pn,
        &curve(&[
            (cx + 60.0, cy - 60.0),
            (cx + 66.0, cy + 40.0),
            (cx + 40.0, cy + 118.0),
            (cx - 30.0, cy + 124.0),
            (cx - 72.0, cy + 78.0),
            (cx - 74.0, cy - 20.0),
            (cx - 40.0, cy - 62.0),
        ]),
        |t| 34.0 - 22.0 * t,
        BRASS,
    );
    metal(pn, &curve(&[(cx - 40.0, cy - 62.0), (cx - 6.0, cy - 40.0), (cx - 6.0, cy + 40.0), (cx - 30.0, cy + 70.0)]), |_| 9.0, BRASS);
    metal(pn, &curve(&[(cx - 66.0, cy - 36.0), (cx - 118.0, cy - 66.0), (cx - 150.0, cy - 56.0)]), |t| 6.0 - 2.0 * t, BRASS);
    metal(pn, &[(cx - 166.0, cy - 51.0), (cx - 148.0, cy - 57.0)], |t| 11.0 - 6.0 * t, [rgb(0xffffff), rgb(0xc9ced2), rgb(0x5a6066)]);
    valves(pn, cx - 34.0, cy + 22.0, 24.0, 74.0, 9.5);
    // The bell, seen from the side and a bit from above.
    let n = 60;
    for pass in 0..2 {
        for k in 0..n {
            let t = k as f32 / n as f32;
            let r = 34.0 + (wide - 34.0) * t.powf(3.2);
            let py = cy - 56.0 - 48.0 * t;
            if pass == 0 {
                pn.fill(cx + 60.0 - r - 2.0, py - 1.0, 2.0 * r + 4.0, 2.4, 0.0, INK);
            } else {
                draw::across(&pn.p, pn.rect(cx + 60.0 - r, py - 0.4, r * 0.7, 1.4), BRASS[2], BRASS[0]);
                draw::across(&pn.p, pn.rect(cx + 60.0 - r * 0.3, py - 0.4, r * 1.3, 1.4), BRASS[0], BRASS[2]);
            }
        }
    }
    let oval = |a: f32, b: f32| -> Vec<(f32, f32)> {
        (0..40)
            .map(|k| {
                let t = k as f32 / 40.0 * std::f32::consts::TAU;
                (cx + 60.0 + a * t.cos(), cy - 104.0 + b * t.sin())
            })
            .collect()
    };
    pn.shape(&oval(wide + 4.0, 19.0), INK);
    pn.shape(&oval(wide, 15.5), BRASS[0]);
    pn.shape(&oval(wide - 6.0, 12.0), BRASS[2]);
    pn.shape(&oval(wide * 0.6, 7.0), INK);
}

fn alphorn(pn: &Panel, cx: f32, cy: f32) {
    let wood = [rgb(0xffe2ae), rgb(0xc98a43), rgb(0x5f3713)];
    metal(
        pn,
        &curve(&[
            (cx - 236.0, cy - 58.0),
            (cx - 80.0, cy - 4.0),
            (cx + 90.0, cy + 56.0),
            (cx + 160.0, cy + 78.0),
            (cx + 206.0, cy + 72.0),
            (cx + 222.0, cy + 52.0),
        ]),
        |t| 5.0 + 27.0 * t.powf(2.2),
        wood,
    );
    pn.circle(cx + 224.0, cy + 48.0, 25.0, INK);
    for j in 0..6 {
        let t = 0.1 + 0.13 * j as f32;
        let (px, py) = (cx - 236.0 + 400.0 * t, cy - 58.0 + 140.0 * t);
        pn.line((px - 2.0, py - 9.0 - 8.0 * t), (px - 6.0, py + 9.0 + 10.0 * t), 3.0, rgb(0xe9cf96));
    }
}

/// What is in the bell.
fn in_the_bell(pn: &Panel, mute: usize, bell: (f32, f32), dir: f32, wide: f32) {
    if mute == 0 {
        return;
    }
    let (s, c) = dir.sin_cos();
    let at = |along: f32, across: f32| (bell.0 + c * along - s * across, bell.1 + s * along + c * across);
    let piece = |a: f32, ra: f32, b: f32, rb: f32, color: Color32| pn.shape(&[at(a, -ra), at(b, -rb), at(b, rb), at(a, ra)], color);
    let r = wide * 0.62;
    let steel = rgb(0xc3cbd0);
    let hand = 1.0 - pn.probe(6).clamp(0.0, 1.0);
    match mute {
        1 => {
            piece(-14.0, r * 0.55, 30.0, r, INK);
            piece(-12.0, r * 0.50, 28.0, r * 0.93, steel);
            piece(-12.0, r * 0.50, 28.0, -r * 0.1, clear(rgb(0xffffff), 0.35));
        }
        2 => {
            piece(-14.0, r * 0.5, 16.0, r * 0.8, INK);
            piece(8.0, r * 0.9, 30.0, r * 1.35, INK);
            piece(10.0, r * 0.88, 28.0, r * 1.27, RED);
        }
        3 | 4 => {
            piece(-14.0, r * 0.5, 14.0, r * 0.95, INK);
            piece(14.0, r * 0.95, 34.0, r * 0.7, INK);
            piece(-12.0, r * 0.45, 14.0, r * 0.88, steel);
            piece(14.0, r * 0.88, 32.0, r * 0.64, rgb(0x8f989e));
            if mute == 4 {
                piece(30.0, 5.0, 50.0, 5.0, INK);
                piece(48.0, 9.0, 54.0, 13.0, steel);
                let (hx, hy) = at(58.0 + 26.0 * (1.0 - hand), 26.0 * (1.0 - hand));
                pn.circle(hx, hy, 17.0, INK);
                pn.circle(hx, hy, 15.0, rgb(0xb9764a));
            }
        }
        5 => {
            let (d, o) = (6.0 + 34.0 * (1.0 - hand), 30.0 * (1.0 - hand));
            let p = |along: f32, across: f32| at(along, across + o);
            pn.shape(&[p(d, -r * 1.05), p(d + 26.0, -r * 0.45), p(d + 26.0, r * 0.45), p(d, r * 1.05)], INK);
            pn.shape(&[p(d + 3.0, -r * 0.95), p(d + 23.0, -r * 0.40), p(d + 23.0, r * 0.05), p(d + 3.0, r * 0.1)], RED);
        }
        6 => {
            piece(4.0, r * 1.2, 40.0, r * 1.05, INK);
            piece(7.0, r * 1.12, 37.0, r * 0.97, TEAL);
        }
        _ => {
            let (hx, hy) = at(6.0, 10.0);
            pn.circle(hx, hy, r * 0.72, INK);
            pn.circle(hx, hy, r * 0.66, rgb(0xb9764a));
            for j in 0..4 {
                let (fx, fy) = at(2.0, -r * 0.35 + j as f32 * r * 0.27);
                pn.circle(fx, fy, r * 0.17, rgb(0xd29163));
            }
        }
    }
}

fn playing(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let step = (w - 20.0) / 6.0;
    let x0 = x + 10.0 + step / 2.0;
    pn.knobs(&[ATTACK as usize, RELEASE as usize, SHORT as usize, AIR as usize, REPEAT as usize, GLIDE as usize], x0, y + 52.0, 21.0, step);
    pn.pick(START, x + 16.0, y + 134.0, 148.0);
    pn.pick(ENDING, x + 180.0, y + 134.0, 148.0);
    pn.pick(SLUR, x + 344.0, y + 134.0, 132.0);
    pn.knobs(&[START_SIZE as usize, END_TIME as usize], x0 + 14.0, y + 222.0, 21.0, 104.0);
    pn.pick(REPEAT_BEAT, x + 224.0, y + 212.0, 104.0);
    pn.switch(GLIDE_TOUCH, x + 224.0, y + 262.0);
    let th = pn.th;
    pn.text(x + 344.0, y + 222.0, 11.0, Al::Left, th.dim, "for \"Double\"");
}

fn lips(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let step = (w - 20.0) / 5.0;
    let x0 = x + 10.0 + step / 2.0;
    pn.knobs(&[VIBRATO as usize, VIB_RATE as usize, VIB_DELAY as usize, WILD as usize, FLUTTER as usize], x0, y + 56.0, 23.0, step);
    pn.knobs(&[GROWL as usize, SHAKE as usize, SHAKE_RATE as usize, TRILL_RATE as usize], x0, y + 156.0, 23.0, step);
    pn.pick(GROWL_STEP, x + 16.0, y + 248.0, 150.0);
    pn.pick(TRILL, x + 184.0, y + 248.0, 150.0);
}

/// How the wave changes in the tube, from soft to loud.
fn horn(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 14.0, y + 20.0, w - 28.0, 128.0);
    pn.fill(gx, gy, gw, gh, 0.0, INK);
    let k = &KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)];
    let e = if pn.probe(2) > 0.0003 { pn.probe(3) } else { 0.7 };
    let wave = |p: f32, push: f32| -> f32 {
        let steep = 1.0 - (-(0.22 + 2.9 * push.powf(1.5) * k.brassy * 2f32.powf(pn.v(BRASSY) * 1.3))).exp();
        let b = steep * 0.98 / (std::f32::consts::TAU * 1.42);
        let f = |q: f32| {
            let (s, c) = (q * std::f32::consts::TAU).sin_cos();
            s * (1.0 + 0.34 * c)
        };
        let mut q = p;
        for _ in 0..14 {
            q = p + b * f(q);
        }
        f(q)
    };
    for (j, push) in [0.1f32, 0.4, 0.7, 1.0].into_iter().enumerate() {
        let near = 1.0 - ((push - e).abs() * 3.0).min(0.75);
        let c = [TEAL, CREAM, YELLOW, RED][j];
        pn.plot(gx + 8.0, gy + 8.0, gw - 16.0, gh - 16.0, 220, clear(c, near), false, |i| {
            0.5 + (0.12 + 0.30 * push) * wave(i as f32 / 219.0 * 2.0, push)
        });
    }
    pn.write(
        Face::Sans,
        gx + 10.0,
        gy + gh - 11.0,
        10.5,
        Al::Left,
        clear(CREAM, 0.8),
        "the wave at the bell: round when soft, a steep front when loud",
    );
    let _ = th;
    let step = (w - 20.0) / 4.0;
    pn.knobs(&[SIZE as usize, VOICE as usize, BRIGHT as usize, BRASSY as usize], x + 10.0 + step / 2.0, y + 200.0, 24.0, step);
    pn.pick(HAND_BEAT, x + 16.0, y + 262.0, 140.0);
    pn.text(x + 170.0, y + 272.0, 11.0, Al::Left, pn.th.dim, "beat of the plunger when the hand moves in time");
}

fn pattern(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let mut steps = pn.shared.array("riff").unwrap_or_else(|| super::sounds::RIFF.to_vec());
    steps.resize(STEPS, 0.0);
    let used = pn.v(RIFF_STEPS) as usize;
    let now = if pn.pick_of(RIFF) > 0 && pn.probe(2) > 0.0003 { pn.probe(STEP) as usize } else { usize::MAX };
    let sw = (w - 28.0) / STEPS as f32;
    let colors = [clear(INK, 0.10), TEAL, INK, YELLOW, RED, rgb(0x8a3b7a)];
    for k in 0..STEPS {
        let bx = x + 14.0 + k as f32 * sw;
        let kind = (steps[k].round() as usize).min(5);
        let hit = pn.touch(("riff", k), pn.rect(bx, y + 24.0, sw, 120.0), Sense::click());
        if hit.clicked() || hit.secondary_clicked() {
            steps[k] = ((kind + if hit.secondary_clicked() { 5 } else { 1 }) % 6) as f32;
            pn.shared.set_array("riff", steps.clone());
            pn.mem.touched = true;
        }
        let dim = if k < used { 1.0 } else { 0.3 };
        pn.fill(bx + 1.5, y + 24.0, sw - 3.0, 120.0, 0.0, clear(INK, if k % 4 == 0 { 0.13 } else { 0.07 }));
        let tall = [0.0, 58.0, 84.0, 66.0, 112.0, 96.0][kind];
        let (l, r, b) = (bx + 3.5, bx + sw - 3.5, y + 142.0);
        let c = clear(colors[kind], dim);
        match kind {
            0 => {}
            1 => pn.fill(l, b - tall, (r - l) * 0.55, tall, 0.0, c),
            3 => pn.fill(l, b - tall, r - l + 3.5, tall, 0.0, c),
            5 => pn.shape(&[(l, b - tall), (r + 3.0, b - 12.0), (r + 3.0, b), (l, b)], c),
            _ => pn.fill(l, b - tall, r - l, tall, 0.0, c),
        }
        if now == k {
            pn.fill(bx + 1.5, y + 146.0, sw - 3.0, 5.0, 0.0, RED);
        }
        if hit.hovered() {
            pn.frame(bx + 1.5, y + 24.0, sw - 3.0, 120.0, 0.0, 1.5, INK);
        }
        pn.write(Face::Sans, bx + sw * 0.5, y + 160.0, 9.5, Al::Mid, clear(th.ink, dim), STEP_NAMES[kind]);
    }
    pn.text(x + 14.0, y + 182.0, 11.0, Al::Left, th.dim, "Click a step for the next kind of note, right click for the one before.");
    pn.pick(RIFF, x + 14.0, y + 226.0, 150.0);
    pn.pick(RIFF_BEAT, x + 180.0, y + 226.0, 110.0);
    pn.knobs(&[RIFF_STEPS as usize, RIFF_SWING as usize], x + 340.0, y + 230.0, 21.0, 84.0);
}

fn stage(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let (gx, gy, gw, gh) = (x + 14.0, y + 20.0, w - 28.0, 150.0);
    pn.fill(gx, gy, gw, gh, 0.0, TEAL);
    pn.shape(&[(gx + 40.0, gy + gh), (gx + 90.0, gy + 26.0), (gx + gw - 90.0, gy + 26.0), (gx + gw - 40.0, gy + gh)], rgb(0x0f4a5e));
    let hit = pn.touch("stage", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if hit.dragged() {
        let d = hit.drag_delta();
        let (far, wide) = (pn.v(DISTANCE), pn.v(WIDE));
        pn.set_norm(DISTANCE as usize, (far - d.y / 90.0).clamp(0.0, 1.0));
        pn.set_norm(WIDE as usize, (wide + d.x / 150.0).clamp(0.0, 1.0));
    }
    let group = pn.pick_of(GROUP);
    let (all, n) = parts(group, pn.pick_of(KIND));
    let mut lights = [[0f32; 16]; 5];
    let mut used = [0usize; 5];
    for q in 0..POOL {
        let v = pn.probe(LIGHTS + q);
        if v > 0.0 {
            let j = ((v / 2.0) as usize).min(4);
            if used[j] < 16 {
                lights[j][used[j]] = v - 2.0 * j as f32;
                used[j] += 1;
            }
        }
    }
    let colors = [YELLOW, RED, CREAM, rgb(0xf08a4a), rgb(0x9fd0c8)];
    for j in 0..n {
        let p = all[j];
        let many = if group == 0 || group == 2 { 1 } else { (pn.v(PLAYERS) * p.share).round().max(1.0) as usize };
        let py = gy + gh - 40.0 - (p.seat.1 - 1.6) * 16.0 - 34.0 * pn.v(DISTANCE);
        for m in 0..many.min(16) {
            let q = if many > 1 { (m as f32 + 0.5) / many as f32 * 2.0 - 1.0 } else { 0.0 };
            let px =
                gx + gw * 0.5 + (p.seat.0 / 4.6 * 190.0 + q * if n == 1 { 170.0 } else { 9.0 * many as f32 }) * (0.25 + 0.75 * pn.v(WIDE));
            let level = if m < used[j] { lights[j][m] } else { 0.0 };
            let c = colors[j];
            // A figure of paper: head, body, and a horn that flashes.
            pn.circle(px, py - 11.0, 5.0, INK);
            pn.shape(&[(px - 6.0, py - 5.0), (px + 6.0, py - 5.0), (px + 8.0, py + 12.0), (px - 8.0, py + 12.0)], c);
            if level > 0.01 {
                let long = 6.0 + 16.0 * level;
                pn.shape(
                    &[(px - 1.5, py - 7.0), (px + 1.5, py - 7.0), (px + long * 0.6, py + 6.0 + long), (px - long * 0.6, py + 6.0 + long)],
                    clear(rgb(0xffe9a0), 0.85),
                );
            }
        }
    }
    pn.write(Face::Sans, gx + 10.0, gy + 13.0, 10.5, Al::Left, clear(CREAM, 0.8), "drag: width and distance");
    let step = (w - 20.0) / 7.0;
    pn.knobs(
        &[PLAYERS as usize, WIDE as usize, DISTANCE as usize, ROOM as usize, ROOM_SIZE as usize, TIMING as usize, TUNE as usize],
        x + 10.0 + step / 2.0,
        y + 216.0,
        19.0,
        step,
    );
    pn.switch(DIVISI, x + 16.0, y + 276.0);
}

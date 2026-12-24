//! The face of Stringwright: an instrument in its velvet case, with the bow that plays it.

use super::P::*;
use super::parts::{GROUPS, KINDS, NAMES, parts};
use super::play::STROKES;
use super::{CURVE, CURVE_POINTS, LIGHTS, NOTE_OF, POOL, SWING};
use crate::player::switch_base;
use wright_core::face::*;

const BRASS: Color32 = rgb(0xc9a24e);
const HORSE: Color32 = rgb(0xf1e6cc);
/// What the twelve key switches do, in short.
const KEYS: [&str; 12] = ["touch", "stac", "spic", "acc", "trem", "pizz", "snap", "legno", "harm", "mute", "turn", "trill"];

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    picture(pn, 16.0, 14.0, 706.0, 330.0);
    let x = 736.0;
    for (k, name) in ["Bow", "Left hand", "Instrument", "Stage"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, x + k as f32 * 107.5, 14.0, 103.5, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    let (y, w, h) = (48.0, 428.0, 296.0);
    pn.group(x, y, w, h, "");
    match pn.num("tab") as usize {
        0 => bow(pn, x, y, w),
        1 => hand(pn, x, y, w),
        2 => instrument(pn, x, y, w),
        _ => stage(pn, x, y, w),
    }

    pn.group(16.0, 356.0, 330.0, 152.0, "Players");
    pn.pick(KIND, 32.0, 402.0, 142.0);
    pn.pick(GROUP, 188.0, 402.0, 142.0);
    pn.knob(PLAYERS, 62.0, 460.0, 20.0);
    pn.knob(LEVEL, 126.0, 460.0, 20.0);
    pn.switch(DIVISI, 176.0, 452.0);
    pn.text(
        330.0,
        490.0,
        10.5,
        Al::Right,
        th.dim,
        ["alone in the room", "all play the same", "every note finds its player", "about twenty players", "about forty players"]
            [pn.pick_of(GROUP).min(4)],
    );

    pn.group(358.0, 356.0, 806.0, 152.0, "Expression");
    pn.pick(FROM_, 374.0, 402.0, 150.0);
    pn.pick(VOICES_, 374.0, 454.0, 150.0);
    pn.knobs(&[DYNAMICS as usize, RANGE as usize, FEELING as usize, WHEEL as usize], 566.0, 434.0, 24.0, 76.0);
    hairpin(pn, 844.0, 372.0, 146.0, 122.0);
    pn.pick(PEDAL, 1006.0, 402.0, 142.0);
    pn.pick(SWITCH, 1006.0, 454.0, 142.0);

    keys(pn, 16.0, 526.0, 1148.0, 118.0);
}

/// The keys, with signs above those that switch.
fn keys(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (low, high) = (12u8, 108u8);
    pn.keys(x, y + 6.0, w, h - 6.0, low, high);
    let white = |k: u8| (low..k).filter(|j| !matches!(j % 12, 1 | 3 | 6 | 8 | 10)).count() as f32;
    let step = w / white(high + 1);
    let is_black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let middle = |k: u8| x + white(k) * step + if is_black(k) { 0.0 } else { step / 2.0 };
    if let Some(base) = switch_base(pn.pick_of(SWITCH)) {
        let now = pn.probe(4) as usize;
        for (k, name) in KEYS.iter().enumerate() {
            let key = base + k as u8;
            if key < low || key + 1 > high {
                continue;
            }
            let on = match k {
                8 => pn.probe(7) > 0.5,
                9 => pn.probe(6) > 0.5,
                10 | 11 => false,
                _ => [0, 3, 4, 2, 6, 7, 8, 9][k] == now,
            };
            let c = if on { pn.th.accent } else { rgb(0x4e7a66) };
            pn.fill(middle(key) - 4.5, y + 8.0, 9.0, 9.0, 2.0, c);
            if on {
                pn.write(Face::Sans, middle(key), y - 3.0, 10.0, Al::Mid, pn.th.accent, name);
            }
        }
    }
    // The range of who plays.
    let k = &KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)];
    let (a, b) = if pn.pick_of(GROUP) < 2 { (k.strings[0], k.top) } else { (24, 105) };
    let (a, b) = (middle(a.max(low)) - step * 0.4, middle(b.min(high)) + step * 0.4);
    pn.fill(a, y + 1.0, b - a, 2.5, 1.0, clear(BRASS, 0.8));
}

/// Half the width of the body at `t` of its length, from the bottom to the neck.
fn outline(form: usize, t: f32) -> f32 {
    const VIOLIN: &[(f32, f32)] = &[
        (0.0, 0.0),
        (0.004, 0.075),
        (0.02, 0.15),
        (0.05, 0.212),
        (0.10, 0.258),
        (0.16, 0.284),
        (0.22, 0.292),
        (0.28, 0.283),
        (0.33, 0.262),
        (0.365, 0.243),
        (0.385, 0.252),
        (0.395, 0.226),
        (0.42, 0.188),
        (0.46, 0.163),
        (0.51, 0.154),
        (0.56, 0.158),
        (0.60, 0.176),
        (0.63, 0.205),
        (0.64, 0.226),
        (0.655, 0.212),
        (0.70, 0.224),
        (0.76, 0.234),
        (0.82, 0.232),
        (0.88, 0.211),
        (0.93, 0.172),
        (0.965, 0.126),
        (0.99, 0.070),
        (1.0, 0.03),
    ];
    const VIOL: &[(f32, f32)] = &[
        (0.0, 0.0),
        (0.004, 0.08),
        (0.02, 0.155),
        (0.05, 0.215),
        (0.10, 0.262),
        (0.17, 0.288),
        (0.23, 0.290),
        (0.29, 0.274),
        (0.34, 0.246),
        (0.365, 0.236),
        (0.375, 0.222),
        (0.40, 0.183),
        (0.45, 0.160),
        (0.51, 0.155),
        (0.56, 0.166),
        (0.595, 0.190),
        (0.605, 0.208),
        (0.63, 0.212),
        (0.70, 0.205),
        (0.77, 0.180),
        (0.84, 0.142),
        (0.90, 0.104),
        (0.95, 0.072),
        (1.0, 0.045),
    ];
    const BLOCK: &[(f32, f32)] = &[
        (0.0, 0.0),
        (0.005, 0.10),
        (0.03, 0.17),
        (0.08, 0.197),
        (0.20, 0.200),
        (0.32, 0.186),
        (0.42, 0.150),
        (0.48, 0.138),
        (0.56, 0.150),
        (0.66, 0.176),
        (0.80, 0.180),
        (0.93, 0.166),
        (0.985, 0.13),
        (1.0, 0.06),
    ];
    let p = [VIOLIN, VIOL, BLOCK][form.min(2)];
    let k = p.iter().position(|q| q.0 >= t).unwrap_or(p.len() - 1).max(1);
    let (a, b) = (p[k - 1], p[k]);
    let q = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    // Round off the kinks between the points, but leave the corners.
    if k >= 2 && k + 1 < p.len() && (b.1 - a.1) * (a.1 - p[k - 2].1) > 0.0 && (b.1 - a.1) * (p[k + 1].1 - b.1) > 0.0 {
        let (m0, m1) = ((b.1 - p[k - 2].1) / (b.0 - p[k - 2].0) * (b.0 - a.0), (p[k + 1].1 - a.1) / (p[k + 1].0 - a.0) * (b.0 - a.0));
        let (q2, q3) = (q * q, q * q * q);
        return (2.0 * q3 - 3.0 * q2 + 1.0) * a.1 + (q3 - 2.0 * q2 + q) * m0 + (3.0 * q2 - 2.0 * q3) * b.1 + (q3 - q2) * m1;
    }
    a.1 + (b.1 - a.1) * q
}

/// Everything about how an instrument looks: outline, varnish in the middle and at the edge.
fn look(kind: usize) -> (usize, u32, u32, f32) {
    match kind {
        0 => (0, 0xd8782c, 0x64200c, 1.0),
        1 => (0, 0xc96426, 0x561a0c, 1.02),
        2 => (0, 0xb9501f, 0x47140a, 1.06),
        3 => (1, 0xa9602c, 0x3a1a0c, 1.10),
        4 => (0, 0xdc9a48, 0x7a4418, 1.0),
        5 => (0, 0xe0b060, 0x8a5a20, 0.96),
        6 => (2, 0xcf9a55, 0x7d4d22, 0.86),
        7 => (1, 0xd59a50, 0x80501e, 0.92),
        8 => (1, 0xc58238, 0x66340f, 1.0),
        9 => (3, 0xa9834f, 0x3a2416, 1.0),
        10 => (2, 0x8e5426, 0x3a1c0c, 1.0),
        _ => (1, 0x8c5228, 0x2c140a, 1.16),
    }
}

/// The instrument from above, lying on its side: the bow can be dragged.
fn picture(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    // The case: velvet with folds, and a brass rim.
    draw::corners(&pn.p, pn.rect(x, y, w, h), [rgb(0x21493a), rgb(0x143227), rgb(0x0d241c), rgb(0x0a1b15)]);
    pn.surface(x, y, w, h, Surface::Felt, clear(rgb(0x1a4031), 0.55));
    pn.frame(x, y, w, h, 6.0, 3.0, rgb(0x0a120f));
    pn.frame(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 4.0, 1.0, clear(BRASS, 0.55));
    let kind = pn.pick_of(KIND).min(KINDS.len() - 1);
    // In a group the window shows a violin, the instrument that most of them play.
    let group = pn.pick_of(GROUP);
    let kind = if group >= 2 { 0 } else { kind };
    let k = &KINDS[kind];
    let (form, mid, edge, wide) = look(kind);
    let (bx, cy) = (x + 30.0, y + h * 0.5);
    let long = 452.0;
    let (bridge, nut) = (bx + long * 0.445, x + w - 34.0);
    let at = |t: f32| (bx + long * t, outline(form, t) * long * wide * 1.02);
    if form == 3 {
        drum(pn, bx + 40.0, cy, 150.0, mid, edge);
    } else {
        body(pn, &at, cy, bx, long, mid, edge, form);
    }
    let n = k.strings.len();
    // Fingerboard, narrower at the nut.
    let (near, far) = (if form == 3 { bx + 210.0 } else { bx + long * 0.70 }, x + w - 6.0);
    let (wn, wf) = (13.0 + 3.4 * n as f32, 8.0 + 3.0 * n as f32);
    if form == 3 {
        pn.fill(near - 22.0, cy - 5.0, far - near + 22.0, 10.0, 4.0, rgb(0x1d0f0a));
        pn.fill(near - 22.0, cy - 4.0, far - near + 22.0, 3.0, 2.0, rgb(0x5d3521));
    } else {
        pn.shape(
            &[(near + 3.0, cy - wn + 6.0), (far, cy - wf + 6.0), (far, cy + wf + 8.0), (near + 3.0, cy + wn + 8.0)],
            Color32::from_black_alpha(90),
        );
        pn.shape(&[(near, cy - wn), (far, cy - wf), (far, cy + wf), (near, cy + wn)], rgb(0x15100e));
        pn.shape(&[(near, cy - wn), (far, cy - wf), (far, cy - wf * 0.2), (near, cy - wn * 0.2)], rgb(0x231b18));
        pn.fill(nut, cy - wf - 1.0, 4.0, wf * 2.0 + 2.0, 1.0, rgb(0xe6dcc3));
        if matches!(kind, 7 | 8) {
            // Frets of gut.
            for f in 1..=7 {
                let fx = bridge + (nut - bridge) * 2f32.powf(-(f as f32) / 12.0);
                pn.line((fx, cy - wf - 2.0), (fx, cy + wf + 2.0), 1.6, rgb(0xb79a66));
            }
        }
        if kind == 6 {
            for f in 0..9 {
                pn.fill(near + 14.0 + f as f32 * 24.0, cy + wf - 2.0, 13.0, 9.0, 2.0, rgb(0xcbb083));
            }
        }
    }
    // Tailpiece and bridge.
    if form != 3 {
        pn.shape(
            &[(bx + 26.0, cy - 8.0), (bridge - 58.0, cy - 17.0), (bridge - 52.0, cy), (bridge - 58.0, cy + 17.0), (bx + 26.0, cy + 8.0)],
            rgb(0x17100d),
        );
        pn.line((bx + 30.0, cy - 5.0), (bridge - 60.0, cy - 13.0), 1.2, clear(rgb(0xffffff), 0.16));
        pn.line((bx + 2.0, cy - 3.0), (bx + 28.0, cy - 5.0), 1.6, rgb(0x2a1d15));
        pn.line((bx + 2.0, cy + 3.0), (bx + 28.0, cy + 5.0), 1.6, rgb(0x2a1d15));
        let half = 15.0 + 3.8 * n as f32;
        pn.fill(bridge + 3.0, cy - half + 5.0, 8.0, half * 2.0, 3.0, Color32::from_black_alpha(90));
        pn.fill(bridge - 4.0, cy - half, 8.0, half * 2.0, 3.0, rgb(0xb98a4e));
        pn.fill(bridge - 3.0, cy - half + 1.0, 3.0, half * 2.0 - 2.0, 2.0, rgb(0xe8c88d));
        if pn.probe(6) > 0.5 {
            pn.fill(
                bridge - 7.0,
                cy - half + 5.0,
                14.0,
                half * 2.0 - 10.0,
                4.0,
                if pn.probe(6) > 1.5 { rgb(0x3b3b40) } else { rgb(0x1a1412) },
            );
        }
    }
    // Strings: the highest in front.
    let start = if form == 3 { bridge - 84.0 } else { bridge - 56.0 };
    for s in 0..n {
        let q = if n > 1 { s as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        let (yb, yn) = (cy - q * (6.0 + 3.4 * n as f32), cy - q * (3.0 + 2.6 * n as f32));
        let thick = 2.4 - 1.6 * s as f32 / n as f32;
        let level = (pn.probe(SWING + s) * 6.0).sqrt().min(1.0);
        pn.line((start, cy - q * 14.0), (bridge, yb), thick, clear(rgb(0xcfd0cf), 0.8));
        let fret = (pn.probe(NOTE_OF + s) - k.strings[s] as f32).max(0.0);
        let stop = bridge + (nut - bridge) * 2f32.powf(-fret / 12.0);
        let y_at = |px: f32| yb + (yn - yb) * (px - bridge) / (nut - bridge);
        pn.line((bridge, yb + 1.5), (nut, yn + 1.5), thick, Color32::from_black_alpha(80));
        pn.line((bridge, yb), (nut, yn), thick, if s < n / 2 { rgb(0xb9bcbc) } else { rgb(0xe4e4dd) });
        if level > 0.02 {
            // To the eye a bowed string is a blurred lens.
            let lens: Vec<_> = (0..=24)
                .map(|j| {
                    let t = j as f32 / 24.0;
                    let px = bridge + (stop - bridge) * t;
                    (px, 4.0 * t * (1.0 - t) * 6.5 * level)
                })
                .collect();
            for side in [-1.0, 1.0] {
                let p: Vec<_> = lens.iter().map(|(px, a)| (*px, y_at(*px) + side * a)).collect();
                pn.path(&p, 3.5, clear(rgb(0xffcf7a), 0.20 * level));
                pn.path(&p, 1.2, clear(rgb(0xfff0c8), 0.25 + 0.6 * level));
            }
            if fret > 0.3 {
                pn.glow(stop, y_at(stop), 17.0, clear(pn.th.accent, 0.55 * level));
                pn.circle(stop, y_at(stop), 5.5, rgb(0xe7b08c));
                pn.circle(stop - 1.0, y_at(stop) - 1.5, 2.6, rgb(0xf7d3b8));
            }
        }
    }
    bow_over(pn, x, y, w, h, bridge, nut);
    let ink = pn.th.ink;
    pn.title(x + w - 20.0, y + 28.0, 20.0, Al::Right, BRASS, "Stringwright");
    pn.text(x + w - 20.0, y + 47.0, 10.5, Al::Right, clear(ink, 0.6), "drag the bow: place and pressure");
    let who = if group < 2 { NAMES[kind] } else { GROUPS[group.min(4)] };
    pn.title(x + w - 20.0, y + h - 24.0, 15.0, Al::Right, clear(ink, 0.85), who);
}

/// The top of a body: spruce under varnish that is darker towards the edge.
#[allow(clippy::too_many_arguments)]
fn body(pn: &Panel, at: &dyn Fn(f32) -> (f32, f32), cy: f32, bx: f32, long: f32, mid: u32, edge: u32, form: usize) {
    let (mid, edge) = (rgb(mid), rgb(edge));
    let strips = 150;
    // Shadow on the velvet.
    for k in 0..strips {
        let (px, half) = at((k as f32 + 0.5) / strips as f32);
        pn.fill(
            px - long / strips as f32 * 0.5 + 6.0,
            cy - half + 9.0,
            long / strips as f32 + 0.6,
            half * 2.0,
            0.0,
            Color32::from_black_alpha(70),
        );
    }
    let color = |t: f32, s: f32| {
        // Sun in the middle, dark along the edges, light from the upper left on the arching.
        let far = (s.abs().powf(2.6) + ((t - 0.5).abs() * 2.0).powf(5.0)).min(1.0);
        let base = between(mid, edge, far * 0.92);
        let arch = (1.0 - s.abs()) * 0.10;
        let shine = (-((s + 0.52) / 0.16).powi(2) - ((t - 0.30) / 0.17).powi(2)).exp() * 0.30
            + (-((s + 0.45) / 0.15).powi(2) - ((t - 0.80) / 0.09).powi(2)).exp() * 0.22;
        shade(base, arch - 0.10 * s + shine)
    };
    let bands = 16;
    for k in 0..strips {
        let (t0, t1) = (k as f32 / strips as f32, (k + 1) as f32 / strips as f32);
        let half = at((t0 + t1) * 0.5).1;
        for b in 0..bands {
            let (s0, s1) = (b as f32 / bands as f32 * 2.0 - 1.0, (b + 1) as f32 / bands as f32 * 2.0 - 1.0);
            let r = pn.rect(bx + long * t0, cy + half * s0, long * (t1 - t0) + 0.4, half * (s1 - s0) + 0.4);
            draw::corners(&pn.p, r, [color(t0, s0), color(t1, s0), color(t1, s1), color(t0, s1)]);
        }
    }
    // Grain along the length: fine in the middle, wider outside.
    for g in 1..34 {
        let off = (g as f32 / 34.0).powf(1.15) * 0.29 * long;
        for side in [-1.0, 1.0] {
            let mut run: Vec<(f32, f32)> = Vec::new();
            for k in 0..=60 {
                let t = k as f32 / 60.0;
                let (px, half) = at(t);
                if half > off + 7.0 {
                    run.push((px, cy + side * (off + 0.8 * (t * 9.0 + g as f32).sin())));
                } else if run.len() > 1 {
                    pn.path(&run, 0.7, clear(rgb(0x3a1406), 0.20));
                    run.clear();
                } else {
                    run.clear();
                }
            }
            if run.len() > 1 {
                pn.path(&run, 0.7, clear(rgb(0x3a1406), 0.20));
            }
        }
    }
    // Edge and the inlaid double line.
    for (inset, width, c) in [
        (0.0, 3.4, shade(edge, -0.35)),
        (1.6, 1.0, clear(rgb(0xffd9a0), 0.35)),
        (8.0, 1.6, clear(rgb(0x1c0a05), 0.85)),
        (9.4, 0.7, clear(rgb(0xf2cf95), 0.5)),
    ] {
        for side in [-1.0, 1.0] {
            let p: Vec<_> = (0..=170)
                .map(|k| {
                    let t = (k as f32 / 170.0).clamp(0.0, 1.0);
                    let (px, half) = at(t);
                    let mid = bx + long * 0.5;
                    (px + (mid - px).signum() * inset * (1.0 - (half / 60.0).min(1.0)), cy + side * (half - inset).max(0.0))
                })
                .collect();
            pn.path(&p, width, c);
        }
    }
    // Sound holes: f, or c for the older family.
    let (hx, hy) = (bx + long * 0.435, if form == 2 { 34.0 } else { 47.0 });
    for side in [-1.0f32, 1.0] {
        let f = |q: f32| {
            // q from the lower to the upper eye.
            let u = q * 2.0 - 1.0;
            if form == 0 {
                (hx + u * 41.0, cy + side * (hy + 1.0 + (u * 2.6).sin() * -7.5 - u * 4.0))
            } else {
                (hx + u * 34.0, cy + side * (hy + 10.0 - 14.0 * (1.0 - u * u)))
            }
        };
        for k in 0..36 {
            let (a, b) = (f(k as f32 / 36.0), f((k + 1) as f32 / 36.0));
            let u = (k as f32 + 0.5) / 18.0 - 1.0;
            pn.line(a, b, 1.8 + 4.6 * (1.0 - u * u), rgb(0x0d0503));
        }
        let (a, b) = (f(0.0), f(1.0));
        let out = if form == 0 { 2.0 } else { 0.0 };
        pn.circle(a.0 + 1.0, a.1 - side * out, 4.6, rgb(0x0d0503));
        pn.circle(b.0 - 1.0, b.1 + side * out, 3.6, rgb(0x0d0503));
        if form == 0 {
            let m = f(0.5);
            pn.line((m.0 - 1.0, m.1 - 6.0), (m.0 + 1.0, m.1 + 6.0), 1.2, rgb(0x0d0503));
        }
    }
}

/// The six-sided drum of an erhu, covered with skin.
fn drum(pn: &Panel, x: f32, cy: f32, size: f32, mid: u32, edge: u32) {
    let six = |r: f32| -> Vec<(f32, f32)> {
        (0..6)
            .map(|k| {
                let a = std::f32::consts::PI * (k as f32 / 3.0 + 1.0 / 6.0);
                (x + size * 0.62 + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    let shadow: Vec<_> = six(size * 0.66).iter().map(|p| (p.0 + 7.0, p.1 + 10.0)).collect();
    pn.shape(&shadow, Color32::from_black_alpha(90));
    pn.shape(&six(size * 0.66), shade(rgb(edge), -0.2));
    pn.shape(&six(size * 0.63), rgb(edge));
    pn.shape(&six(size * 0.56), rgb(mid));
    // Scales.
    for r in 0..13 {
        for c in 0..13 {
            let (px, py) = (x + size * 0.62 + (c as f32 - 6.0) * 13.0 + if r % 2 == 1 { 6.5 } else { 0.0 }, cy + (r as f32 - 6.0) * 12.0);
            let (dx, dy) = ((px - x - size * 0.62).abs(), (py - cy).abs());
            if dx < size * 0.44 && dy < size * 0.49 - dx * 0.577 * 0.35 {
                let dark = ((r * 7 + c * 5) % 9) < 4 && (r as i32 - 6).abs() < 4;
                pn.shape(
                    &[(px - 6.0, py), (px, py - 5.5), (px + 6.0, py), (px, py + 5.5)],
                    if dark { rgb(0x3d2a1a) } else { rgb(0xc7a56d) },
                );
            }
        }
    }
    let mut line = six(size * 0.56);
    line.push(line[0]);
    pn.path(&line, 2.0, rgb(0x1c0f08));
}

/// The bow across the strings.
fn bow_over(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, bridge: f32, nut: f32) {
    let place = pn.norm(PLACE);
    let press = pn.v(PRESS);
    let full = nut - bridge;
    let px = bridge + 12.0 + full * 0.40 * place;
    let r = pn.touch("bow", pn.rect(bridge + 4.0, y + 8.0, full * 0.46, h - 16.0), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        pn.set_norm(PLACE as usize, (place + d.x / (full * 0.40)).clamp(0.0, 1.0));
        pn.set(PRESS, (press - d.y / 130.0).clamp(-1.0, 1.0));
    }
    let stroke = pn.probe(4) as usize;
    if (7..=8).contains(&stroke) {
        // No bow: the finger that plucks.
        let c = pn.probe(2);
        pn.glow(px + 40.0, y + h * 0.5, 34.0, clear(HORSE, 0.10 + 0.5 * (c * 5.0).min(1.0)));
        pn.title(px + 40.0, y + 34.0, 15.0, Al::Mid, clear(HORSE, 0.75), if stroke == 7 { "pizzicato" } else { "snap pizzicato" });
        return;
    }
    let travel = pn.probe(0) * 330.0;
    let (top, bottom) = (y + 4.0, y + h - 4.0);
    // 640 long: tip above, frog below.
    let (tip, frog) = (y + h * 0.5 - 330.0 + travel, y + h * 0.5 + 330.0 + travel);
    let (a, b) = (tip.max(top), frog.min(bottom));
    let wide = 5.0 + 4.0 * (press + 1.0) * 0.5 + 2.0 * (pn.probe(3)).min(1.0);
    let lit = if r.hovered() { 0.16 } else { 0.0 };
    let wood = stroke >= 9;
    let (hair_x, stick_x) = if wood { (px + 15.0, px) } else { (px, px + 14.0) };
    pn.fill(stick_x + 3.0, a + 4.0, 6.0, b - a - 4.0, 2.0, Color32::from_black_alpha(80));
    pn.fill(hair_x - wide * 0.5 + 3.0, a + 4.0, wide, b - a - 4.0, 1.0, Color32::from_black_alpha(70));
    pn.fill(hair_x - wide * 0.5, a, wide, b - a, 0.5, shade(HORSE, lit - 0.04));
    for j in 0..3 {
        let hx = hair_x - wide * 0.3 + wide * 0.3 * j as f32;
        pn.line((hx, a), (hx, b), 0.7, clear(rgb(0x9c8a63), 0.55));
    }
    let (s0, s1) = (rgb(0x5b1f0f), rgb(0x9c4a26));
    pn.fill(stick_x - 3.0, a, 6.5, b - a, 2.0, shade(s0, lit));
    pn.fill(stick_x - 2.0, a, 2.2, b - a, 1.0, shade(s1, lit));
    if tip > top {
        pn.shape(&[(hair_x - 5.0, tip + 2.0), (stick_x + 4.0, tip - 4.0), (stick_x + 4.0, tip + 14.0), (hair_x + 3.0, tip + 8.0)], s0);
        pn.fill(hair_x - 5.5, tip + 1.0, 3.0, 9.0, 1.0, rgb(0xf0ead9));
    }
    let frog_top = frog - 74.0;
    if frog_top < bottom {
        let fh = (bottom - frog_top).min(46.0);
        pn.fill(hair_x - 9.0, frog_top, 26.0, fh, 3.0, rgb(0x120d0b));
        pn.fill(hair_x - 9.0, frog_top, 26.0, fh.min(4.0), 2.0, rgb(0xc9ccd0));
        if frog_top + 24.0 < bottom - 6.0 {
            pn.circle(hair_x + 2.0, frog_top + 24.0, 6.0, rgb(0xbfd8d2));
            pn.circle(hair_x + 0.5, frog_top + 22.5, 3.0, rgb(0xeef6f0));
        }
    }
    let _ = x + w;
}

/// How loud it is, drawn as the sign that grows and fades.
fn hairpin(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let e = pn.probe(3).clamp(0.0, 1.0);
    let sound = pn.probe(2) > 0.0005;
    let mid = y + h * 0.46;
    let open = |t: f32| 3.0 + 33.0 * t;
    let (x0, x1) = (x + 12.0, x + w - 12.0);
    let ex = x0 + (x1 - x0) * e;
    if sound {
        pn.shape(&[(x0, mid), (ex, mid - open(e)), (ex, mid + open(e))], clear(th.accent, 0.35));
    }
    pn.line((x0, mid), (x1, mid - open(1.0)), 1.6, clear(th.ink, 0.75));
    pn.line((x0, mid), (x1, mid + open(1.0)), 1.6, clear(th.ink, 0.75));
    if sound {
        pn.line((ex, mid - open(e)), (ex, mid + open(e)), 2.2, th.accent);
        pn.glow(ex, mid, 12.0 + 18.0 * e, clear(th.accent, 0.35));
    }
    let names = ["pp", "p", "mp", "mf", "f", "ff"];
    for (k, n) in names.iter().enumerate() {
        let on = sound && (e * 5.99) as usize == k;
        pn.write(
            Face::Serif,
            x0 + 6.0 + (x1 - x0 - 12.0) * k as f32 / 5.0,
            y + h - 14.0,
            14.0,
            Al::Mid,
            if on { th.accent } else { clear(th.ink, 0.45) },
            n,
        );
    }
}

fn bow(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    // Strokes as their signs.
    let now = pn.probe(4) as usize;
    let gap = (w - 24.0) / 6.0;
    for (k, name) in STROKES.iter().enumerate() {
        let (c, r) = ((k % 6) as f32, (k / 6) as f32);
        let (bx, by) = (x + 12.0 + c * gap, y + 12.0 + r * 50.0);
        let on = pn.pick_of(STROKE) == k;
        let hit = pn.touch(("stroke", k), pn.rect(bx, by, gap - 5.0, 45.0), Sense::click());
        if hit.clicked() {
            pn.set(STROKE, k as f32);
        }
        pn.fill(
            bx,
            by,
            gap - 5.0,
            45.0,
            4.0,
            if on {
                clear(th.accent, 0.92)
            } else if hit.hovered() {
                shade(th.panel, 0.10)
            } else {
                shade(th.panel, 0.05)
            },
        );
        pn.frame(bx, by, gap - 5.0, 45.0, 4.0, 1.0, if now == k && !on { th.accent } else { th.line });
        let ink = if on { rgb(0x1a120a) } else { th.ink };
        sign(pn, k, bx + (gap - 5.0) / 2.0, by + 15.0, ink);
        let short = ["By touch", "Long", "Accent", "Staccato", "Spiccato", "Thrown", "Tremolo", "Pluck", "Snap", "Wood hit", "Wood rub"][k];
        pn.write(Face::Sans, bx + (gap - 5.0) / 2.0, by + 36.0, 10.5, Al::Mid, clear(ink, 0.9), short);
        let _ = name;
    }
    // The last field is a habit, not a stroke.
    let (bx, by) = (x + 12.0 + 5.0 * gap, y + 62.0);
    let on = pn.on(LIFT);
    if pn.touch("lift", pn.rect(bx, by, gap - 5.0, 45.0), Sense::click()).clicked() {
        pn.set(LIFT, !on as u8 as f32);
    }
    pn.frame(bx, by, gap - 5.0, 45.0, 4.0, 1.0, if on { th.accent } else { th.line });
    pn.led(bx + (gap - 5.0) / 2.0, by + 12.0, 3.5, th.accent, on as u8 as f32);
    pn.write(Face::Sans, bx + (gap - 5.0) / 2.0, by + 27.0, 10.5, Al::Mid, if on { th.ink } else { th.dim }, "Stays on");
    pn.write(Face::Sans, bx + (gap - 5.0) / 2.0, by + 38.0, 10.5, Al::Mid, if on { th.ink } else { th.dim }, "the string");
    let all = [PRESS, PLACE, SPEED, SAFE, ROSIN, NOISE, ATTACK, BITE, RELEASE, HAIR, TREM_RATE];
    for (k, p) in all.into_iter().enumerate() {
        let (c, r) = ((k % 6) as f32, (k / 6) as f32);
        pn.knob(p, x + 12.0 + (gap - 5.0) / 2.0 + c * gap, y + 146.0 + r * 86.0, 20.0);
    }
    pn.pick(TREM_BEAT, x + 12.0 + 5.0 * gap - 2.0, y + 238.0, gap - 1.0);
}

/// Signs as in a score.
fn sign(pn: &Panel, k: usize, x: f32, y: f32, c: Color32) {
    let note = |x: f32, y: f32| {
        pn.circle(x, y + 6.0, 3.4, c);
        pn.line((x + 3.0, y + 6.0), (x + 3.0, y - 9.0), 1.3, c);
    };
    match k {
        0 => {
            pn.path(&[(x - 11.0, y + 5.0), (x - 4.0, y - 6.0), (x + 2.0, y + 2.0), (x + 11.0, y - 8.0)], 1.8, c);
            pn.circle(x + 11.0, y - 8.0, 2.4, c);
        }
        1 => {
            note(x, y);
            pn.line((x - 8.0, y + 12.5), (x + 8.0, y + 12.5), 1.8, c);
        }
        2 => {
            note(x - 6.0, y);
            pn.path(&[(x + 3.0, y - 4.0), (x + 12.0, y), (x + 3.0, y + 4.0)], 1.7, c);
        }
        3 => {
            note(x, y);
            pn.circle(x, y + 12.5, 1.7, c);
        }
        4 => {
            note(x - 6.0, y);
            pn.shape(&[(x + 5.0, y - 7.0), (x + 9.0, y - 7.0), (x + 7.0, y + 5.0)], c);
        }
        5 => {
            for j in 0..4 {
                pn.circle(x - 10.0 + 6.5 * j as f32, y + 6.0 - [0.0, 7.0, 5.0, 2.0][j] * 1.6 + 2.0, 2.5 - 0.35 * j as f32, c);
            }
        }
        6 => {
            note(x, y);
            for j in 0..3 {
                pn.line((x - 3.0, y - 1.0 - 3.6 * j as f32), (x + 9.0, y - 4.0 - 3.6 * j as f32), 1.5, c);
            }
        }
        7 => {
            pn.line((x, y - 10.0), (x, y + 4.0), 1.8, c);
            pn.line((x - 6.0, y - 3.0), (x + 6.0, y - 3.0), 1.8, c);
        }
        8 => {
            pn.ring(x, y + 1.0, 6.0, 1.8, c);
            pn.line((x, y - 11.0), (x, y + 1.0), 1.8, c);
        }
        _ => {
            pn.line((x - 12.0, y + 6.0), (x + 12.0, y - 8.0), 3.2, c);
            if k == 9 {
                pn.circle(x + 2.0, y + 7.0, 2.6, c)
            } else {
                pn.path(&[(x - 10.0, y - 6.0), (x - 4.0, y - 9.0), (x + 2.0, y - 4.0)], 1.4, c)
            }
        }
    }
}

fn hand(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    pn.glass(x + 14.0, y + 14.0, w - 28.0, 76.0);
    // Vibrato as it will be: when it starts, how deep and how even.
    let (depth, rate, wait, wild) = (pn.v(VIBRATO), pn.v(VIB_RATE), pn.v(VIB_DELAY), pn.v(WILD));
    let (gx, gy, gw, gh) = (x + 20.0, y + 20.0, w - 40.0, 64.0);
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(th.ink, 0.15));
    let scoop = pn.v(SCOOP);
    pn.plot(gx, gy, gw, gh, 260, th.accent, false, |k| {
        let t = k as f32 / 260.0 * 2.0;
        let rise = ((t - wait * 0.6) / (0.09 + wait * 0.5)).clamp(0.0, 1.0);
        let wander = wild * ((t * 5.1).sin() * 0.05 + (t * 2.3 + 1.0).sin() * 0.06);
        let from = -scoop * (-t / 0.09).exp();
        0.5 + 0.17
            * depth.min(2.6)
            * rise
            * rise
            * (3.0 - 2.0 * rise)
            * (1.0 + 2.0 * wander)
            * (t * rate * 5.9 * std::f32::consts::TAU).sin()
            + 0.3 * wander
            + 0.4 * from
    });
    pn.text(x + 22.0, y + 27.0, 10.0, Al::Left, th.dim, "pitch during two seconds");
    let step = (w - 28.0) / 5.0;
    pn.knobs(
        &[VIBRATO as usize, VIB_RATE as usize, VIB_DELAY as usize, WILD as usize, SCOOP as usize],
        x + 14.0 + step / 2.0,
        y + 126.0,
        20.0,
        step,
    );
    pn.knobs(&[GLIDE as usize, TRILL_RATE as usize], x + 14.0 + step / 2.0, y + 212.0, 20.0, step);
    pn.switch(GLIDE_TOUCH, x + 16.0, y + 270.0);
    pn.pick(POSITION, x + 14.0 + step * 2.0 + 14.0, y + 202.0, step * 3.0 - 14.0);
    pn.pick(TRILL, x + 14.0 + step * 3.0 + 6.0, y + 252.0, step - 6.0);
    pn.pick(HARMONIC, x + 14.0 + step * 4.0 + 6.0, y + 252.0, step - 6.0);
}

fn instrument(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 14.0, y + 14.0, w - 28.0, 100.0);
    pn.glass(gx, gy, gw, gh);
    for (f, name) in [(100.0f32, "100"), (300.0, "300"), (1000.0, "1k"), (3000.0, "3k"), (8000.0, "8k")] {
        let px = gx + 4.0 + (gw - 8.0) * (f / 40.0).ln() / 250f32.ln();
        pn.line((px, gy + 3.0), (px, gy + gh - 3.0), 1.0, clear(th.ink, 0.09));
        pn.text(px + 3.0, gy + gh - 9.0, 9.0, Al::Left, th.dim, name);
    }
    pn.plot(gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0, CURVE_POINTS, th.accent, true, |k| {
        ((20.0 * pn.probe(CURVE + k).max(1e-4).log10() + 34.0) / 56.0).clamp(0.0, 1.0)
    });
    pn.text(gx + 8.0, gy + 11.0, 10.0, Al::Left, th.dim, "what the wood makes of the string");
    let step = (w - 28.0) / 6.0;
    pn.knobs(
        &[SIZE as usize, AIR as usize, HILL as usize, BRIGHT as usize, RING as usize, SYMPATHY as usize],
        x + 14.0 + step / 2.0,
        y + 156.0,
        20.0,
        step,
    );
    pn.pick(STRING, x + 14.0, y + 246.0, 128.0);
    pn.pick(MUTE, x + 156.0, y + 246.0, 128.0);
    pn.knob(LETRING, x + 350.0, y + 244.0, 21.0);
}

/// The seats seen from above; every player has a lamp on the desk.
fn stage(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 12.0, y + 12.0, w - 24.0, 126.0);
    pn.fill(gx, gy, gw, gh, 4.0, rgb(0x3b2614));
    pn.surface(gx, gy, gw, gh, Surface::Wood, rgb(0x5d3d20));
    pn.frame(gx, gy, gw, gh, 4.0, 1.5, rgb(0x0c0806));
    let r = pn.touch("stage", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (far, wide) = (pn.v(DISTANCE), pn.v(WIDE));
        pn.set_norm(DISTANCE as usize, (far + d.y / 110.0).clamp(0.0, 1.0));
        pn.set_norm(WIDE as usize, (wide + d.x / 160.0).clamp(0.0, 1.0));
    }
    let (all, n) = parts(pn.pick_of(GROUP), pn.pick_of(KIND), pn.pick_of(SEATS_));
    let mut lights = [[0f32; 24]; 5];
    let mut used = [0usize; 5];
    for q in 0..POOL {
        let v = pn.probe(LIGHTS + q);
        if v > 0.0 {
            let j = ((v / 2.0) as usize).min(4);
            if used[j] < 24 {
                lights[j][used[j]] = v - 2.0 * j as f32;
                used[j] += 1;
            }
        }
    }
    let (cx, front) = (gx + gw * 0.5, gy + gh - 22.0);
    let wide = 0.35 + 0.65 * pn.v(WIDE);
    let colors = [th.accent, rgb(0xe8c45c), rgb(0x7fc4a0), rgb(0xd8694a), rgb(0x9c86d8)];
    for j in 0..n {
        let p = all[j];
        let count = match pn.pick_of(GROUP) {
            0 | 2 => 1,
            _ => (pn.v(PLAYERS) * p.share).round().max(1.0) as usize,
        };
        let middle = (cx + p.seat.0 * 34.0 * wide, front - 6.0 - (p.seat.1 - 1.6) * 21.0);
        for m in 0..count.min(24) {
            let columns = if n == 1 { 8.min(count) } else { 4.min(count.div_ceil(2)).max(1) };
            let (c, row) = ((m % columns) as f32 - (columns - 1) as f32 * 0.5, (m / columns) as f32);
            let step = if n == 1 { 36.0 * wide } else { 15.0 };
            let bend = (c * c) * if n == 1 { 1.1 } else { 0.0 };
            let (px, py) = (middle.0 + c * step + if row as usize % 2 == 1 { 4.0 } else { 0.0 }, middle.1 - row * 15.0 + bend + 6.0);
            let (px, py) = (px.clamp(gx + 9.0, gx + gw - 9.0), py.clamp(gy + 10.0, gy + gh - 10.0));
            let level = if m < used[j] { lights[j][m] } else { 0.0 };
            pn.circle(px + 1.5, py + 2.5, 5.6, Color32::from_black_alpha(110));
            if level > 0.01 {
                pn.glow(px, py, 9.0 + 13.0 * level, clear(colors[j], 0.75));
            }
            pn.circle(px, py, 5.4, between(shade(colors[j], -0.55), shade(colors[j], 0.25), (level * 1.6).min(1.0)));
            pn.ring(px, py, 5.4, 1.0, clear(rgb(0x000000), 0.6));
        }
    }
    // Who listens.
    let mic = (front + 6.0 + 9.0 * pn.v(DISTANCE)).min(gy + gh - 7.0);
    for side in [-1.0, 1.0] {
        pn.circle(cx + side * (6.0 + 14.0 * pn.v(WIDE)), mic, 3.0, rgb(0xe7e9ea));
    }
    pn.text(gx + 8.0, gy + 11.0, 10.0, Al::Left, clear(rgb(0xffe9c8), 0.6), "drag: width and distance");
    pn.knobs(
        &[WIDE as usize, DISTANCE as usize, ROOM as usize, ROOM_SIZE as usize, TIMING as usize, TUNE as usize],
        x + 46.0,
        y + 170.0,
        18.0,
        67.0,
    );
    pn.pick(SEATS_, x + 12.0, y + 246.0, 126.0);
    pn.knobs(&[FIRST as usize, SECOND as usize, VIOLAS as usize, CELLOS as usize, BASSES as usize], x + 172.0, y + 248.0, 15.0, 56.0);
}

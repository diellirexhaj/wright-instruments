//! The window of the compressor: a cream steel plate with a big needle and paper that runs.

use super::{FILTERS, LOOKS, Law, P, S, STYLES, at, cell, side_chain};
use crate::kit::hand::{begin, end, fine, inside, slide, wheel};
use crate::kit::scope::{DOTS, dot_hz, hz_at, place};
use wright_core::face::*;

const INK: u32 = 0x2b2620;
const RED: u32 = 0xb8432b;
const PAPER: u32 = 0xf6eed8;

const WORDS: [&str; 12] = [
    "Exact times, no colour. For everything that should not be heard.",
    "Lets the first moment through and grips after it. Drums, bass, anything that hits.",
    "Averages a little and holds on with a slow second part. Voices.",
    "Hears loudness instead of peaks, lets go in two steps. Whole mixes.",
    "Hears its own output and glues groups together, as the consoles did.",
    "Grips in a moment and works faster the harder it is pushed.",
    "Follows like a lamp: soft, and it remembers how long it was bright.",
    "The ratio grows with the level, as in a valve that is turned down.",
    "Slow, wide and round. Never grabs.",
    "Straight and quick to let go, made to be heard.",
    "Leaves peaks alone and turns up what is quiet.",
    "Presses down from above and lifts from below.",
];

pub fn draw(pn: &mut Panel) {
    // Enamel on steel: a bright edge above, a dark one below, and printed lines around the knobs.
    pn.line((0.0, 1.0), (1120.0, 1.0), 1.5, clear(Color32::WHITE, 0.6));
    pn.line((0.0, 639.0), (1120.0, 639.0), 1.5, clear(Color32::BLACK, 0.25));
    pn.frame(20.0, 316.0, 726.0, 180.0, 6.0, 1.0, clear(rgb(INK), 0.35));
    pn.frame(758.0, 316.0, 342.0, 180.0, 6.0, 1.0, clear(rgb(INK), 0.35));
    for (x, y) in [(12.0, 12.0), (1108.0, 12.0), (12.0, 628.0), (1108.0, 628.0)] {
        pn.screw(x, y, 5.0);
    }
    instrument(pn);
    if pn.num("view") == 1.0 {
        filters(pn);
    } else {
        paper(pn);
    }
    law(pn);
    styles(pn);
    knobs(pn);
    below(pn);
}

/// Place of a level on the scale of the needle, which is even in volts: 0 at the left end.
fn volts(db: f32) -> f32 {
    0.72 * 10f32.powf(db / 20.0)
}

fn instrument(pn: &mut Panel) {
    let (x, y, w, h) = (28.0, 24.0, 356.0, 206.0);
    pn.fill(x - 9.0, y - 9.0, w + 18.0, h + 18.0, 8.0, rgb(0x1c1916));
    pn.frame(x - 9.0, y - 9.0, w + 18.0, h + 18.0, 8.0, 1.5, rgb(0x5a5145));
    // The paper is lit by a small lamp from above.
    pn.grad(x, y, w, h, 3.0, rgb(0xfdf0c8), rgb(0xe2cf9c));
    inside(pn, x, y, w, h, |pn| pn.glow(x + w / 2.0, y + 40.0, 170.0, clear(rgb(0xfffbe8), 0.45)));
    let what = (pn.num("needle") as usize).min(2);
    let t = match what {
        0 => volts(if pn.probe(cell::LESS_R).abs() > pn.probe(cell::NOW).abs() { pn.probe(cell::LESS_R) } else { pn.probe(cell::NOW) }),
        k => volts(pn.probe(if k == 1 { cell::LOUD_IN } else { cell::LOUD_OUT }) + 18.0),
    };
    let (cx, cy, r) = (x + w / 2.0, y + h + 62.0, 214.0);
    let place = |t: f32, r: f32| {
        let a = (t - 0.5) * 84f32.to_radians();
        (cx + r * a.sin(), cy - r * a.cos())
    };
    let (ink, red) = (rgb(0x2a2118), rgb(0xb8321d));
    let arc =
        |from: f32, to: f32, r: f32| -> Vec<(f32, f32)> { (0..=40).map(|k| place(from + (to - from) * k as f32 / 40.0, r)).collect() };
    pn.path(&arc(volts(-20.0), 1.0, r), 1.4, ink);
    pn.path(&arc(volts(0.0), 1.0, r + 3.0), 6.0, red);
    for (d, name) in [
        (-20.0, "20"),
        (-10.0, "10"),
        (-7.0, "7"),
        (-5.0, "5"),
        (-3.0, "3"),
        (-2.0, "2"),
        (-1.0, "1"),
        (0.0, "0"),
        (1.0, "1"),
        (2.0, "2"),
        (2.8, "3"),
    ] {
        let c = if d > 0.0 { red } else { ink };
        let q = volts(d);
        pn.line(place(q, r), place(q, r + 12.0), 1.6, c);
        let (tx, ty) = place(q, r + 23.0);
        pn.text(tx, ty, 13.5, Al::Mid, c, name);
    }
    for d in [-15.0, -8.5, -6.0, -4.0, -2.5, -1.5, -0.5] {
        pn.line(place(volts(d), r), place(volts(d), r + 6.0), 1.0, ink);
    }
    // Percent of full voltage below the line, as on the originals.
    for k in 1..=5 {
        let q = 0.72 * k as f32 / 5.0;
        pn.line(place(q, r - 5.0), place(q, r), 1.0, clear(ink, 0.7));
        let (tx, ty) = place(q, r - 12.0);
        pn.text(tx, ty, 8.0, Al::Mid, clear(ink, 0.75), &format!("{}", 20 * k));
    }
    pn.write(Face::Serif, cx, y + 118.0, 24.0, Al::Mid, ink, if what == 0 { "dB" } else { "VU" });
    pn.text(cx, y + 138.0, 10.0, Al::Mid, clear(ink, 0.8), ["taken away", "level in, 0 = -18 dB", "level out, 0 = -18 dB"][what]);
    inside(pn, x, y, w, h - 30.0, |pn| {
        let t = t.clamp(-0.03, 1.04);
        let (a, b) = (place(t, 40.0), place(t, r + 9.0));
        pn.line((a.0 + 3.0, a.1 + 3.0), (b.0 + 3.0, b.1 + 3.0), 2.0, Color32::from_black_alpha(45));
        pn.line(a, b, 1.7, rgb(0x15100c));
    });
    pn.shape(&[(x, y), (x + w * 0.42, y), (x + w * 0.22, y + h), (x, y + h)], Color32::from_white_alpha(16));
    pn.fill(x, y + h - 30.0, w, 30.0, 0.0, rgb(0x1c1916));
    for (k, name) in ["Reduction", "In", "Out"].into_iter().enumerate() {
        let bx = x + 67.0 + k as f32 * 76.0;
        let r = pn.touch(("needle", k), pn.rect(bx, y + h - 26.0, 70.0, 22.0), Sense::click());
        let on = what == k;
        pn.text(
            bx + 35.0,
            y + h - 15.0,
            11.5,
            Al::Mid,
            if on {
                rgb(0xf4e6bf)
            } else if r.hovered() {
                rgb(0xd9cda9)
            } else {
                rgb(0x9c9176)
            },
            name,
        );
        if on {
            pn.fill(bx + 17.0, y + h - 6.0, 36.0, 2.0, 1.0, rgb(RED));
        }
        if r.clicked() {
            pn.set_num("needle", k as f32);
        }
    }
}

const PX: f32 = 412.0;
const PY: f32 = 24.0;
const PW: f32 = 468.0;
const PH: f32 = 206.0;

fn sheet(pn: &Panel) {
    pn.fill(PX - 9.0, PY - 9.0, PW + 18.0, PH + 18.0, 8.0, rgb(0x1c1916));
    pn.frame(PX - 9.0, PY - 9.0, PW + 18.0, PH + 18.0, 8.0, 1.5, rgb(0x5a5145));
    pn.grad(PX, PY, PW, PH, 2.0, rgb(0xfbf5e4), rgb(PAPER));
}

/// Switches between the paper and the filters.
fn tabs(pn: &mut Panel) {
    for (k, name) in ["Paper", "What it hears"].into_iter().enumerate() {
        let (x, w) = (PX + 8.0 + k as f32 * 56.0, if k == 0 { 50.0 } else { 88.0 });
        let on = pn.num("view") == k as f32;
        let r = pn.touch(("tab", k), pn.rect(x, PY + 6.0, w, 18.0), Sense::click());
        pn.fill(x, PY + 6.0, w, 18.0, 3.0, if on { rgb(INK) } else { clear(rgb(INK), if r.hovered() { 0.22 } else { 0.12 }) });
        pn.text(x + w / 2.0, PY + 15.0, 10.5, Al::Mid, rgb(if on { PAPER } else { INK }), name);
        if r.clicked() {
            pn.set_num("view", k as f32);
        }
    }
}

fn paper(pn: &mut Panel) {
    sheet(pn);
    let ink = rgb(INK);
    let level = |db: f32| PY + PH * (0.10 + 0.90 * (-db / 54.0).clamp(0.0, 1.0));
    let head = pn.probe(cell::HEAD) as usize;
    // The lines on the paper run with it.
    let step = PW / 12.0;
    let shift = (head as f32 / cell::COLUMNS as f32 * PW) % step;
    inside(pn, PX, PY, PW, PH, |pn| {
        for k in 0..=12 {
            let x = PX + k as f32 * step - shift + step;
            pn.line((x, PY), (x, PY + PH), 1.0, clear(rgb(0x3f7f86), 0.18));
        }
        for d in [0.0, -6.0, -12.0, -18.0, -24.0, -36.0, -48.0] {
            pn.line((PX, level(d)), (PX + PW, level(d)), 1.0, clear(rgb(0x3f7f86), 0.18));
            pn.text(PX + PW - 5.0, level(d) + 6.0, 8.5, Al::Right, clear(rgb(0x2f6f73), 0.9), &format!("{d:.0}"));
        }
        let row = |pn: &Panel, from: usize, y: &dyn Fn(f32) -> f32| -> Vec<(f32, f32)> {
            (0..cell::COLUMNS)
                .map(|k| (PX + PW * k as f32 / (cell::COLUMNS - 1) as f32, y(pn.probe(from + (head + k) % cell::COLUMNS))))
                .collect()
        };
        let base = PY + PH;
        let under = |pn: &Panel, l: &[(f32, f32)], a: Color32, b: Color32| {
            let all: Vec<_> = l.iter().map(|(x, y)| pn.at(*x, *y)).collect();
            draw::under(&pn.p, &all, pn.at(0.0, base).y, a, b);
        };
        let before = row(pn, cell::IN, &level);
        under(pn, &before, clear(ink, 0.20), clear(ink, 0.12));
        let after = row(pn, cell::OUT, &level);
        under(pn, &after, clear(rgb(0x2f6f73), 0.55), clear(rgb(0x2f6f73), 0.40));
        pn.path(&after, 1.0, clear(ink, 0.55));
        // Reduction hangs from the top, a lift stands on the line below it.
        let zero = PY + PH * 0.10;
        let less = row(pn, cell::LESS, &|g| zero - g * PH / 40.0);
        for w in less.windows(2) {
            pn.fill(w[0].0, zero.min(w[0].1), w[1].0 - w[0].0 + 0.2, (w[0].1 - zero).abs(), 0.0, clear(rgb(RED), 0.16));
        }
        pn.path(&less, 1.6, rgb(RED));
        let t = level(pn.probe(cell::THRESHOLD));
        for k in 0..39 {
            pn.line((PX + k as f32 * 12.0, t), (PX + k as f32 * 12.0 + 6.0, t), 1.2, clear(rgb(RED), 0.65));
        }
    });
    tabs(pn);
    pn.pick_bare(P::SPEED, PX + PW - 84.0, PY + 5.0, 56.0);
}

/// Curve of what the compressor hears, with six points on it.
fn filters(pn: &mut Panel) {
    sheet(pn);
    let y_of = |db: f32| PY + PH * (0.5 - db / 48.0);
    let ink = rgb(INK);
    let teal = rgb(0x2f6f73);
    let page = pn.touch("filters", pn.rect(PX, PY, PW, PH), Sense::click());
    if page.double_clicked()
        && let Some(q) = page.interact_pointer_pos()
        && let Some(i) = (0..FILTERS).find(|i| !pn.on(at(*i, S::ON)))
    {
        let f = hz_at((q.x - pn.origin.x - PX) / PW).clamp(20.0, 20_000.0);
        let shape = if f < 150.0 {
            2.0
        } else if f > 9000.0 {
            4.0
        } else {
            0.0
        };
        let gain = if shape == 0.0 { ((0.5 - (q.y - pn.origin.y - PY) / PH) * 48.0).clamp(-24.0, 24.0) } else { 0.0 };
        for (s, v) in [
            (S::SHAPE, shape),
            (S::FREQ, f),
            (S::GAIN, gain),
            (S::Q, if shape == 0.0 { 1.0 } else { 0.707 }),
            (S::SLOPE, 1.0),
            (S::PLACE, 0.0),
            (S::ON, 1.0),
        ] {
            pn.set(at(i, s), v);
        }
        pn.set_num("filter", i as f32);
    }
    inside(pn, PX, PY, PW, PH, |pn| {
        for f in [20.0f32, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 20_000.0] {
            let x = PX + PW * place(f);
            pn.line((x, PY), (x, PY + PH), 1.0, clear(teal, 0.2));
            let name = if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) };
            pn.text(x + 3.0, PY + PH - 7.0, 8.5, Al::Left, teal, &name);
        }
        for d in [-18.0, -12.0, -6.0, 0.0, 6.0, 12.0, 18.0] {
            pn.line((PX, y_of(d)), (PX + PW, y_of(d)), 1.0, clear(teal, if d == 0.0 { 0.5 } else { 0.16 }));
        }
        let l: Vec<_> = (0..DOTS)
            .map(|k| {
                (
                    PX + PW * k as f32 / (DOTS - 1) as f32,
                    PY + PH * (1.0 - ((pn.probe(cell::KEY + k) + 4.0 * (dot_hz(k as f32) / 1000.0).log2() + 84.0) / 96.0).clamp(0.0, 1.0)),
                )
            })
            .collect();
        let all: Vec<_> = l.iter().map(|(x, y)| pn.at(*x, *y)).collect();
        draw::under(&pn.p, &all, pn.at(0.0, PY + PH).y, clear(ink, 0.24), clear(ink, 0.10));
        let chains: Vec<_> = (0..FILTERS).filter_map(|i| side_chain(i, |k| pn.v(k))).collect();
        let sum: Vec<_> = (0..DOTS)
            .map(|k| {
                (
                    PX + PW * k as f32 / (DOTS - 1) as f32,
                    y_of(chains.iter().map(|c| 10.0 * c.power(dot_hz(k as f32) as f64).max(1e-9).log10()).sum::<f64>() as f32),
                )
            })
            .collect();
        pn.path(&sum, 2.0, rgb(RED));
    });
    for i in 0..FILTERS {
        if !pn.on(at(i, S::ON)) {
            continue;
        }
        let shape = pn.pick_of(at(i, S::SHAPE));
        let has_gain = matches!(shape, 0 | 1 | 3);
        let high = if has_gain { pn.v(at(i, S::GAIN)) } else { 0.0 };
        let (x, y) = (PX + PW * place(pn.v(at(i, S::FREQ))), y_of(high));
        let r = pn.touch(("filter", i), pn.rect(x - 11.0, y - 11.0, 22.0, 22.0), Sense::click_and_drag());
        let ways = [at(i, S::FREQ), at(i, if has_gain { S::GAIN } else { S::Q })];
        if r.double_clicked() {
            pn.set(at(i, S::ON), 0.0);
            continue;
        }
        if r.clicked() || r.drag_started() {
            pn.set_num("filter", i as f32);
        }
        if r.drag_started() {
            begin(pn, &ways);
        }
        if r.dragged() {
            let slow = if fine(pn) { 0.12 } else { 1.0 };
            let d = r.drag_delta();
            let f = pn.v(ways[0]) * 3000f32.powf(d.x * slow / PW);
            slide(pn, ways[0], f.clamp(20.0, 20_000.0));
            let now = pn.v(ways[1]);
            slide(
                pn,
                ways[1],
                if has_gain {
                    (now - d.y * slow * 48.0 / PH).clamp(-24.0, 24.0)
                } else {
                    (now * 1.02f32.powf(-d.y * slow)).clamp(0.1, 20.0)
                },
            );
        }
        if r.drag_stopped() {
            end(pn, &ways);
        }
        let w = wheel(pn);
        if r.hovered() && w != 0.0 {
            let q = pn.v(at(i, S::Q));
            pn.set(at(i, S::Q), q * 1.12f32.powf(w));
        }
        let strong = pn.num("filter") == i as f32;
        pn.circle(x, y, if strong { 10.0 } else { 8.0 }, ink);
        pn.circle(x, y, if strong { 8.4 } else { 6.6 }, rgb(if strong { RED } else { 0xd9ccaa }));
        pn.text(x, y, 9.5, Al::Mid, rgb(if strong { PAPER } else { INK }), &format!("{}", i + 1));
    }
    if (0..FILTERS).all(|i| !pn.on(at(i, S::ON))) {
        pn.text(PX + PW / 2.0, PY + PH / 2.0 - 16.0, 12.0, Al::Mid, teal, "Double-click to add a filter");
    }
    tabs(pn);
}

/// What goes in against what comes out. Dragging moves threshold and ratio.
fn law(pn: &mut Panel) {
    let (x, y, s) = (908.0, 24.0, 188.0);
    let ink = rgb(INK);
    pn.fill(x - 9.0, y - 9.0, s + 18.0, PH + 18.0, 8.0, rgb(0x1c1916));
    pn.frame(x - 9.0, y - 9.0, s + 18.0, PH + 18.0, 8.0, 1.5, rgb(0x5a5145));
    pn.grad(x, y, s, PH, 2.0, rgb(0xfbf5e4), rgb(PAPER));
    let to = |a: f32, b: f32| (x + s * (a + 60.0) / 60.0, y + PH - 18.0 - (PH - 18.0) * (b + 60.0) / 60.0);
    let ways = [P::THRESHOLD as usize, P::RATIO as usize];
    let r = pn.touch("law", pn.rect(x, y, s, PH), Sense::click_and_drag());
    if r.drag_started() {
        begin(pn, &ways);
    }
    if r.dragged() {
        let slow = if fine(pn) { 0.12 } else { 1.0 };
        let d = r.drag_delta();
        let t = pn.v(P::THRESHOLD) + d.x * slow * 60.0 / s;
        slide(pn, ways[0], t.clamp(-60.0, 0.0));
        let ratio = pn.v(P::RATIO) * 1.02f32.powf(d.y * slow);
        slide(pn, ways[1], ratio.clamp(1.0, 100.0));
    }
    if r.drag_stopped() {
        end(pn, &ways);
    }
    let mut law = Law::read(|i| pn.v(i));
    law.threshold = if pn.on(P::AUTO_THRESHOLD) { pn.probe(cell::THRESHOLD) } else { law.threshold };
    inside(pn, x, y, s, PH, |pn| {
        for d in [-48.0, -36.0, -24.0, -12.0] {
            pn.line(to(d, -60.0), to(d, 0.0), 1.0, clear(rgb(0x3f7f86), 0.18));
            pn.line(to(-60.0, d), to(0.0, d), 1.0, clear(rgb(0x3f7f86), 0.18));
            pn.text(to(d, -60.0).0, y + PH - 8.0, 8.5, Al::Mid, rgb(0x2f6f73), &format!("{d:.0}"));
        }
        pn.line(to(-60.0, -60.0), to(0.0, 0.0), 1.0, clear(ink, 0.35));
        let t = law.threshold;
        pn.line(to(t, -60.0), to(t, 0.0), 1.0, clear(rgb(RED), 0.45));
        let curve: Vec<_> = (0..=120).map(|k| -60.0 + k as f32 * 0.5).map(|l| to(l, law.out(l))).collect();
        pn.path(&curve, 2.4, ink);
        let now = pn.probe(cell::LEVEL).clamp(-60.0, 0.0);
        let (cx, cy) = to(now, law.out(now));
        pn.circle(cx, cy, 5.0, rgb(RED));
    });
}

fn styles(pn: &mut Panel) {
    let now = pn.pick_of(P::STYLE).min(11);
    let (x, y, w) = (20.0, 254.0, 1080.0 / 12.0);
    pn.fill(x - 2.0, y - 2.0, 1084.0, 34.0, 5.0, rgb(0x1c1916));
    for (k, name) in STYLES.iter().enumerate() {
        let bx = x + k as f32 * w;
        let r = pn.touch(("style", k), pn.rect(bx, y, w, 30.0), Sense::click());
        let on = k == now;
        let base = rgb(if on { RED } else { 0xe9dfc6 });
        let lift = if r.hovered() { 0.10 } else { 0.04 };
        pn.grad(bx + 1.0, y, w - 2.0, 30.0, 3.0, shade(base, if on { -0.06 } else { lift }), shade(base, if on { 0.04 } else { -0.10 }));
        pn.write(Face::Serif, bx + w / 2.0, y + 15.0, 13.0, Al::Mid, rgb(if on { 0xfff6e2 } else { INK }), name);
        if r.clicked() {
            pn.set(P::STYLE, k as f32);
        }
    }
    pn.write(Face::Serif, 560.0, 303.0, 12.5, Al::Mid, pn.th.dim, WORDS[now]);
}

/// A large knob with printed ticks around it.
fn large(pn: &mut Panel, p: P, x: f32, y: f32, r: f32, name: &str, marks: &[(f32, &str)]) {
    let ink = pn.th.ink;
    for (v, text) in marks {
        let t = pn.defs[p as usize].norm(*v, pn.defs.len());
        let a = (0.375 + 0.75 * t) * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        pn.line((x + c * r * 1.2, y + s * r * 1.2), (x + c * r * 1.34, y + s * r * 1.34), 1.2, ink);
        pn.text(x + c * r * 1.62, y + s * r * 1.58, 9.5, Al::Mid, ink, text);
    }
    pn.bare_knob(Knob::Chicken, rgb(0x26231f), p as usize, x, y, r);
    pn.write(Face::Serif, x, y + r + 28.0, 14.0, Al::Mid, ink, name);
    let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
    pn.text(x, y + r + 45.0, 11.0, Al::Mid, pn.th.dim, &text);
}

fn small(pn: &mut Panel, p: P, x: f32, y: f32, name: &str) {
    pn.bare_knob(Knob::Chicken, rgb(0x26231f), p as usize, x, y, 20.0);
    pn.text(x, y + 31.0, 11.0, Al::Mid, pn.th.ink, name);
    let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
    pn.text(x, y + 45.0, 10.5, Al::Mid, pn.th.dim, &text);
}

fn knobs(pn: &mut Panel) {
    let y = 382.0;
    large(
        pn,
        P::THRESHOLD,
        92.0,
        y,
        36.0,
        "Threshold",
        &[(-60.0, "60"), (-48.0, "48"), (-36.0, "36"), (-24.0, "24"), (-12.0, "12"), (0.0, "0")],
    );
    large(pn, P::RATIO, 236.0, y, 36.0, "Ratio", &[(1.0, "1"), (2.0, "2"), (4.0, "4"), (10.0, "10"), (20.0, "20"), (100.0, "all")]);
    large(
        pn,
        P::ATTACK,
        380.0,
        y,
        36.0,
        "Attack",
        &[(0.000_02, ".02"), (0.000_1, ".1"), (0.001, "1"), (0.010, "10"), (0.030, "30"), (0.3, "300")],
    );
    large(pn, P::RELEASE, 524.0, y, 36.0, "Release", &[(0.005, "5"), (0.02, "20"), (0.1, "100"), (0.4, "400"), (1.5, "1.5"), (5.0, "5 s")]);
    large(pn, P::GAIN, 668.0, y, 36.0, "Gain", &[(-36.0, "36"), (-18.0, "18"), (0.0, "0"), (18.0, "18"), (36.0, "36")]);
    pn.switch_named(P::AUTO_THRESHOLD, 48.0, y + 98.0, "follows");
    pn.switch_named(P::AUTO_RELEASE, 484.0, y + 98.0, "by itself");
    pn.switch_named(P::AUTO_GAIN, 628.0, y + 98.0, "by itself");
    for (k, (p, name)) in
        [(P::KNEE, "Knee"), (P::RANGE, "Range"), (P::HOLD, "Hold"), (P::MIX, "Mix"), (P::LINK, "Link")].into_iter().enumerate()
    {
        small(pn, p, 800.0 + k as f32 * 66.0, 346.0, name);
    }
    pn.pick(P::LOOK, 778.0, 434.0, 90.0);
    pn.pick(P::PLACE, 882.0, 434.0, 130.0);
    let need = pn.probe(cell::NEED);
    let late = need > pn.probe(cell::TOLD) + 0.5;
    let text = if need == 0.0 { "no delay".into() } else { format!("{need:.0} samples") };
    pn.text(1024.0, 445.0, 10.5, Al::Left, pn.th.dim, &text);
    if late {
        pn.text(1090.0, 468.0, 9.5, Al::Right, pn.th.accent, "stop and start the host to line up");
    }
    let _ = LOOKS;
}

fn below(pn: &mut Panel) {
    let th = pn.th;
    let y = 506.0;
    pn.group(20.0, y, 640.0, 118.0, "Side");
    pn.group(672.0, y, 428.0, 118.0, "Colour");
    pn.pick(P::TRIGGER, 36.0, y + 44.0, 122.0);
    if pn.pick_of(P::TRIGGER) == 2 {
        pn.pick(P::BEAT, 36.0, y + 86.0, 122.0);
    } else {
        pn.switch_named(P::LISTEN, 36.0, y + 93.0, "Hear it");
    }
    if pn.pick_of(P::TRIGGER) == 1 && pn.probe(cell::SIDE_ON) < 0.5 {
        pn.text(100.0, y + 93.0, 10.0, Al::Left, th.accent, "nothing there");
    }
    small(pn, P::SIDE_GAIN, 200.0, y + 52.0, "Side gain");
    let i = (pn.num("filter") as usize).min(FILTERS - 1);
    for k in 0..FILTERS {
        let (x, on) = (252.0 + k as f32 * 29.0, pn.on(at(k, S::ON)));
        if pn.button(&format!("{}", k + 1), x, y + 26.0, 26.0, 22.0, k == i) {
            pn.set_num("filter", k as f32);
            pn.set_num("view", 1.0);
        }
        pn.circle(x + 13.0, y + 54.0, 2.4, if on { th.accent } else { th.line });
    }
    pn.switch_named(at(i, S::ON), 440.0, y + 37.0, "On");
    pn.pick_bare(at(i, S::SHAPE), 252.0, y + 78.0, 92.0);
    pn.pick_bare(at(i, S::SLOPE), 350.0, y + 78.0, 88.0);
    pn.pick_bare(at(i, S::PLACE), 444.0, y + 78.0, 70.0);
    for (k, (s, name)) in [(S::FREQ, "Frequency"), (S::Q, "Q")].into_iter().enumerate() {
        let x = 556.0 + k as f32 * 66.0;
        pn.bare_knob(Knob::Chicken, rgb(0x26231f), at(i, s), x, y + 52.0, 20.0);
        pn.text(x, y + 83.0, 11.0, Al::Mid, th.ink, name);
        let v = pn.v(at(i, s));
        pn.text(x, y + 97.0, 10.5, Al::Mid, th.dim, &if s == S::Q { format!("{v:.2}") } else { crate::kit::hand::hz_text(v) });
    }

    let kind = pn.pick_of(P::COLOR);
    for (k, name) in ["None", "Tube", "Diode", "Bright", "Iron"].into_iter().enumerate() {
        if pn.button(name, 688.0 + k as f32 * 50.0, y + 30.0, 47.0, 24.0, kind == k) {
            pn.set(P::COLOR, k as f32);
        }
    }
    pn.pick(P::COLOR_FIRST, 688.0, y + 82.0, 110.0);
    pn.pick(P::OVER, 812.0, y + 82.0, 110.0);
    small(pn, P::HEAT, 976.0, y + 52.0, "Heat");
    let hot = if kind > 0 { ((pn.probe(cell::LOUD_IN) + 30.0 + pn.v(P::HEAT)) / 40.0).clamp(0.0, 1.0) } else { 0.0 };
    lamp(pn, 1054.0, y + 62.0, hot);
}

/// A valve that glows with the heat.
fn lamp(pn: &Panel, x: f32, y: f32, hot: f32) {
    let glass = rgb(0x4a453c);
    pn.fill(x - 14.0, y - 34.0, 28.0, 62.0, 13.0, clear(glass, 0.5));
    pn.glow(x, y, 34.0 * hot + 1.0, clear(rgb(0xff8a30), 0.75 * hot));
    pn.fill(x - 7.0, y - 18.0, 14.0, 32.0, 3.0, rgb(0x2b2620));
    pn.line((x, y - 14.0), (x, y + 10.0), 2.5, between(rgb(0x5a3a28), rgb(0xffb050), hot));
    pn.frame(x - 14.0, y - 34.0, 28.0, 62.0, 13.0, 1.2, rgb(0x6b6354));
    pn.fill(x - 16.0, y + 24.0, 32.0, 10.0, 3.0, rgb(0x1c1916));
    pn.line((x - 8.0, y - 26.0), (x - 8.0, y + 4.0), 2.0, clear(Color32::WHITE, 0.25));
}

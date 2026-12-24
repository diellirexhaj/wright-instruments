//! The face of Exciterwright: a champagne bar. Every band is a glass, and the fuller it is, the
//! more harmonics rise from it.

use super::P::*;
use super::*;
use crate::parts;
use wright_dsp::{Rng, to_db};

const GOLD: Color32 = rgb(0xffd66b);
const PALE: Color32 = rgb(0xfff3cf);
const AMBER: Color32 = rgb(0xc98a24);
const BOTTLE: Color32 = rgb(0x16200f);
const WINE: Color32 = rgb(0x8c2f3a);

pub fn draw(pn: &mut Panel) {
    // Light falls on the bar from above.
    pn.glow(520.0, 210.0, 520.0, clear(Color32::WHITE, 0.35));
    counter(pn, 16.0, 14.0, 1008.0, 190.0);

    card(pn, 16.0, 214.0, 500.0, 372.0, "Harmonics");
    pn.text(502.0, 231.0, 10.5, Al::Right, pn.th.dim, "drag a glass to fill it");
    for b in 0..BANDS {
        glass(pn, b, 78.0 + 125.0 * b as f32, 246.0);
    }
    pn.slider(DENSE, 32.0, 534.0, 142.0);
    pn.slider(FOLLOW, 195.0, 534.0, 142.0);
    pn.slider(TOP, 358.0, 534.0, 142.0);
    let text = if pn.v(FOLLOW) > 0.5 {
        "Quiet notes sparkle as much as loud ones"
    } else {
        "The louder it plays, the more it sparkles, as in a real machine"
    };
    pn.text(266.0, 569.0, 10.5, Al::Mid, pn.th.dim, text);

    card(pn, 526.0, 214.0, 236.0, 190.0, "Air");
    sun(pn, MID_AIR, 0, "Presence", 588.0, 285.0);
    sun(pn, HIGH_AIR, 1, "Air", 700.0, 285.0);
    parts::short(pn, QUIET, "Quiet only", 566.0, 366.0, 15.0);
    parts::short(pn, AIR_TUNE, "Place", 644.0, 366.0, 15.0);
    parts::short(pn, CALM, "Calm s", 722.0, 366.0, 15.0);

    card(pn, 772.0, 214.0, 252.0, 190.0, "Bass");
    cone(pn, 832.0, 285.0, 36.0);
    parts::short(pn, BASS_F, "Speaker from", 914.0, 272.0, 17.0);
    parts::short(pn, BASS_COLOR, "Colour", 982.0, 272.0, 17.0);
    colours(pn, 892.0, 312.0, 112.0, 24.0);
    parts::short(pn, SUB, "Octave below", 818.0, 366.0, 15.0);
    parts::short(pn, KEEP, "Deep stays", 898.0, 366.0, 15.0);
    parts::short(pn, STEADY, "Steady", 978.0, 366.0, 15.0);

    card(pn, 526.0, 414.0, 498.0, 172.0, "Output");
    pn.pick_bare(LISTEN, 872.0, 421.0, 138.0);
    pn.choice(PLACE, 539.0, 453.0, 472.0, 24.0);
    pn.slider(TRIM, 542.0, 505.0, 146.0);
    pn.slider(MIX, 708.0, 505.0, 146.0);
    pn.switch(MATCH, 872.0, 508.0);
    pn.line((540.0, 531.0), (1010.0, 531.0), 1.0, pn.th.line);
    let bubbles = (0..BANDS).map(|b| pn.probe(AT_NOW + b)).fold(0.0, f32::max);
    let shown = |x: f32| if x < 1e-3 { "none".to_owned() } else { format!("{:.0} dB", to_db(x)) };
    let air = pn.probe(AT_NOW + 4).max(pn.probe(AT_NOW + 5));
    let even = pn.probe(AT_NOW + 8).max(1e-3);
    for (k, (name, text)) in [
        ("Harmonics", shown(bubbles)),
        ("Air", if air < 0.05 { "none".to_owned() } else { format!("+{air:.1} dB") }),
        ("Bass", shown(pn.probe(AT_NOW + 6).max(pn.probe(AT_NOW + 7)))),
        ("Loudness", if pn.on(MATCH) { format!("{:+.1} dB", to_db(even)) } else { "as it is".to_owned() }),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 599.0 + 117.0 * k as f32;
        pn.title(x, 549.0, 15.0, Al::Mid, pn.th.ink, &text);
        pn.text(x, 569.0, 10.5, Al::Mid, pn.th.dim, name);
    }
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    draw::shadow(&pn.p, pn.rect(x, y + 3.0, w, h), 10.0, 9.0, clear(rgb(0x6b4a14), 0.28));
    // The soft box alone may leave a pixel open where its triangles meet.
    pn.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 9.0, rgb(0xf5e8c8));
    pn.grad(x, y, w, h, 10.0, rgb(0xfdf6e2), rgb(0xecdab0));
    pn.frame(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 10.0, 1.0, clear(rgb(0xb8862b), 0.55));
    pn.title(x + 15.0, y + 18.0, 16.0, Al::Left, pn.th.ink, name);
}

/// What goes in, what is new, and what the air does.
fn counter(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 10.0, BOTTLE);
    draw::down(&pn.p, pn.rect(x + 2.0, y + 8.0, w - 4.0, h - 16.0), rgb(0x24331a), rgb(0x10180b));
    let (px, py, pw, ph) = (x + 12.0, y + 26.0, w - 24.0, h - 34.0);
    let place = |f: f32| px + pw * Panel::freq_place(f);
    for (f, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10_000.0, "10k")]
    {
        pn.line((place(f), py), (place(f), py + ph), 1.0, clear(PALE, 0.07));
        pn.text(place(f) + 3.0, py + ph - 7.0, 9.0, Al::Left, clear(PALE, 0.45), name);
    }
    pn.spectrum(AT_IN, px, py, pw, ph, rgb(0x8fa36a), true);
    pn.spectrum(AT_NEW, px, py, pw, ph, GOLD, true);
    // Sparks where new sound is strongest.
    let mut rng = Rng::new(5);
    for k in 1..127 {
        let v = pn.probe(AT_NEW + k);
        let (a, b) = (rng.unit(), rng.unit());
        if v > 0.12 && v >= pn.probe(AT_NEW + k - 1) && v >= pn.probe(AT_NEW + k + 1) {
            let (sx, sy) = (px + pw * k as f32 / 127.0, py + ph * (1.0 - v));
            star(pn, sx, sy, 3.0 + 7.0 * v * (0.6 + 0.4 * a), 0.55 + 0.45 * b);
        }
    }
    // How far the air lifts, on a scale of its own: 24 dB for the whole height.
    let lift = [pn.probe(AT_NOW + 4), pn.probe(AT_NOW + 5)];
    if lift[0] > 0.05 || lift[1] > 0.05 {
        let r = 2f32.powf(pn.v(AIR_TUNE) / 12.0);
        let g = lift.map(|d| wright_dsp::db(d) - 1.0);
        let base = py + ph * 0.45;
        let curve: Vec<_> = (0..=96)
            .map(|k| {
                let f = 20.0 * 1000f32.powf(k as f32 / 96.0);
                let (a, b) = (f / (4200.0 * r), f / (11_000.0 * r));
                let bell = 1.0 / (1.0 + (0.7 * (a - 1.0 / a)).powi(2)).sqrt();
                let high = b * b / (1.0 + b * b);
                (px + pw * k as f32 / 96.0, base - to_db(1.0 + g[0] * bell + g[1] * high) * ph / 24.0)
            })
            .collect();
        pn.path(&curve, 1.6, clear(PALE, 0.9));
        pn.text(px + pw - 4.0, base + 10.0, 9.5, Al::Right, clear(PALE, 0.7), "lift of the air");
    }
    // The edges between the glasses.
    let edges = [X1, X2, X3];
    let at: Vec<f32> = edges.iter().map(|e| place(pn.v(*e))).collect();
    for b in 0..BANDS {
        let (from, to) = (if b == 0 { px } else { at[b - 1] }, if b == 3 { px + pw } else { at[b] });
        if to - from > 24.0 {
            pn.title(
                (from + to) * 0.5,
                y + 34.0,
                12.0,
                Al::Mid,
                if pn.v(of_band(b)[0]) > 0.0 { GOLD } else { clear(PALE, 0.45) },
                ["1", "2", "3", "4"][b],
            );
        }
    }
    for (k, e) in edges.into_iter().enumerate() {
        edge(pn, e, at[k], (py - 18.0, ph + 18.0), GOLD, py - 11.0);
    }
    if pn.v(BASS) > 0.0 || pn.v(KEEP) < 1.0 {
        let bx = place(pn.v(BASS_F));
        pn.fill(px, py, bx - px, ph, 0.0, clear(WINE, 0.30));
        edge(pn, BASS_F, bx, (py, ph), rgb(0xff9f8f), py + ph - 22.0);
        if bx - px > 90.0 {
            pn.text((px + bx) * 0.5, py + 26.0, 9.5, Al::Mid, rgb(0xffc4b8), "too deep for speakers");
        }
    }
    pn.circle(x + 16.0, y + 13.0, 3.5, rgb(0x8fa36a));
    pn.text(x + 24.0, y + 13.0, 10.5, Al::Left, clear(PALE, 0.8), "What goes in");
    pn.circle(x + 98.0, y + 13.0, 3.5, GOLD);
    pn.text(x + 106.0, y + 13.0, 10.5, Al::Left, clear(PALE, 0.8), "What is new");
    pn.frame(x, y, w, h, 10.0, 1.5, rgb(0xb8862b));
}

/// A frequency that can be dragged.
fn edge(pn: &mut Panel, p: P, x: f32, (y, h): (f32, f32), color: Color32, label: f32) {
    let i = p as usize;
    let hit = pn.touch(("edge", i), pn.rect(x - 6.0, y, 12.0, h), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    if hit.dragged() {
        let to = pn.v(i) * 1000f32.powf(hit.drag_delta().x / 984.0);
        pn.set(i, to);
    }
    if hit.double_clicked() {
        let d = pn.defs[i].default();
        pn.set(i, d);
    }
    let near = hit.hovered() || hit.dragged();
    pn.line((x, y + 4.0), (x, y + h - 4.0), if near { 2.0 } else { 1.0 }, clear(color, if near { 1.0 } else { 0.6 }));
    if near {
        let text = pn.defs[i].text(pn.v(i), pn.defs);
        pn.fill(x - 30.0, label - 8.0, 60.0, 16.0, 8.0, color);
        pn.text(x, label, 10.0, Al::Mid, BOTTLE, &text);
    } else {
        pn.circle(x, label, 3.5, color);
    }
}

/// A point of light with four rays.
fn star(pn: &Panel, x: f32, y: f32, r: f32, bright: f32) {
    let color = clear(PALE, bright);
    let q = r * 0.16;
    pn.glow(x, y, r * 1.3, clear(GOLD, 0.35 * bright));
    pn.shape(&[(x, y - r), (x + q, y), (x, y + r), (x - q, y)], color);
    pn.shape(&[(x - r, y), (x, y - q), (x + r, y), (x, y + q)], color);
}

/// Half the width of a glass at the height `t`, 0 at the bottom of the bowl and 1 at the rim.
fn half(t: f32) -> f32 {
    26.0 * (1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)).powf(0.55) * (1.0 - 0.17 * t * t)
}

fn glass(pn: &mut Panel, b: usize, x: f32, y: f32) {
    let [amount, kind, even, wide] = of_band(b);
    let (tall, foot) = (118.0, y + 152.0);
    let full = pn.norm(amount);
    let heard = pn.falling(("glass", b), pn.probe(AT_NOW + b));
    // Shadow, foot and stem.
    draw::glow(&pn.p, pn.at(x, foot + 2.0), 30.0, clear(rgb(0x6b4a14), 0.18));
    pn.path(
        &(0..=24).map(|k| k as f32 / 24.0 * std::f32::consts::TAU).map(|a| (x + 21.0 * a.cos(), foot + 3.6 * a.sin())).collect::<Vec<_>>(),
        1.4,
        clear(AMBER, 0.75),
    );
    pn.fill(x - 1.7, y + tall - 2.0, 3.4, foot - y - tall + 3.0, 1.0, clear(AMBER, 0.55));
    pn.fill(x - 0.6, y + tall, 1.2, foot - y - tall, 0.0, clear(Color32::WHITE, 0.8));
    // The drink: brighter in the middle and at the top.
    let level = full * 0.93;
    let rows = 59;
    for k in 0..rows {
        let t = (k as f32 + 0.5) / rows as f32;
        let (w, ry) = (half(t), y + tall * (1.0 - t) - 1.0);
        if t < level {
            let deep = between(rgb(0xe0982a), rgb(0xffe08a), t / level.max(0.05));
            draw::across(&pn.p, pn.rect(x - w, ry, w * 0.9, 2.2), shade(deep, -0.10), shade(deep, 0.28));
            draw::across(&pn.p, pn.rect(x - w * 0.1, ry, w * 1.1, 2.2), shade(deep, 0.28), shade(deep, -0.18));
        } else {
            draw::across(&pn.p, pn.rect(x - w, ry, w * 2.0, 2.2), clear(Color32::WHITE, 0.55), clear(Color32::WHITE, 0.18));
        }
    }
    if full > 0.003 {
        // Bubbles rise, the more the louder the harmonics are.
        let time = pn.ui.input(|i| i.time) as f32;
        let mut rng = Rng::new(31 + b as u32);
        let busy = (0.25 + 0.75 * (heard * 14.0).min(1.0)) * full.sqrt();
        for _ in 0..(26.0 * busy) as usize {
            let (lane, speed, phase, size) = (rng.both(), 0.16 + 0.26 * rng.unit(), rng.unit(), 0.8 + 1.5 * rng.unit());
            let t = (phase + time * speed).fract() * level;
            let bx = x + lane * half(t) * 0.75 + (t * 21.0 + phase * 9.0).sin() * 1.2;
            pn.circle(bx, y + tall * (1.0 - t), size, clear(Color32::WHITE, 0.75));
        }
        // The surface and what jumps above it.
        let (sw, sy) = (half(level), y + tall * (1.0 - level));
        pn.path(
            &(0..=20).map(|k| k as f32 / 20.0 * std::f32::consts::TAU).map(|a| (x + sw * a.cos(), sy + 2.4 * a.sin())).collect::<Vec<_>>(),
            1.2,
            rgb(0xfff0b8),
        );
        if heard > 0.012 {
            star(pn, x + 9.0, sy - 7.0, 4.0 + 5.0 * (heard * 8.0).min(1.0), 0.95);
        }
    }
    let side = |s: f32| -> Vec<(f32, f32)> { (0..=40).map(|k| k as f32 / 40.0).map(|t| (x + s * half(t), y + tall * (1.0 - t))).collect() };
    pn.path(&side(-1.0), 1.5, clear(AMBER, 0.85));
    pn.path(&side(1.0), 1.5, clear(AMBER, 0.85));
    pn.path(
        &(0..=24)
            .map(|k| k as f32 / 24.0 * std::f32::consts::TAU)
            .map(|a| (x + half(1.0) * a.cos(), y + 2.6 * a.sin()))
            .collect::<Vec<_>>(),
        1.2,
        clear(AMBER, 0.85),
    );
    pn.path(
        &(4..=16).map(|k| k as f32 / 20.0).map(|t| (x - half(t) + 5.0, y + tall * (1.0 - t))).collect::<Vec<_>>(),
        2.0,
        clear(Color32::WHITE, 0.75),
    );

    parts::turn(pn, amount, x, y + tall * 0.5, 56.0);
    pn.title(x + 34.0, y + tall - 8.0, 14.0, Al::Left, pn.th.ink, &format!("{:.0}", pn.v(amount) * 100.0));
    pn.title(x - 34.0, y + tall - 8.0, 14.0, Al::Right, AMBER, ["1", "2", "3", "4"][b]);
    pn.pick_bare(kind, x - 48.0, 408.0, 96.0);
    parts::short(pn, even, "Odd, even", x - 28.0, 460.0, 15.0);
    parts::short(pn, wide, "Width", x + 29.0, 460.0, 15.0);
}

/// Both parts of the air: a sun whose rays grow with what is lifted at this moment.
fn sun(pn: &mut Panel, p: P, band: usize, name: &str, x: f32, y: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    let lift = pn.falling(("sun", band), pn.probe(AT_NOW + 4 + band));
    let rays = 24;
    pn.glow(x, y, 46.0, clear(GOLD, 0.25 + 0.5 * n));
    for k in 0..rays {
        let turn = 0.375 + 0.75 * k as f32 / (rays - 1) as f32;
        let lit = k as f32 / (rays - 1) as f32 <= n && n > 0.0;
        let long = 5.0 + if lit { (lift * 0.75).min(9.0) } else { 0.0 };
        let c = parts::clock(turn);
        pn.line(
            (x + c.0 * 28.0, y + c.1 * 28.0),
            (x + c.0 * (28.0 + long), y + c.1 * (28.0 + long)),
            2.0,
            if lit { AMBER } else { clear(AMBER, 0.28) },
        );
    }
    draw::disc(&pn.p, pn.at(x, y), 24.0, |a, t| {
        between(rgb(0xfff6d6), rgb(0xf0bb4a), (t * t * (0.75 + 0.25 * (a * std::f32::consts::TAU - 0.8).cos())).clamp(0.0, 1.0))
    });
    pn.ring(x, y, 24.0, 1.2, AMBER);
    parts::turn(pn, i, x, y, 32.0);
    pn.title(x, y, 17.0, Al::Mid, pn.th.ink, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x, y + 41.0, 11.5, Al::Mid, pn.th.ink, name);
}

/// The bass as a loudspeaker that moves with it.
fn cone(pn: &mut Panel, x: f32, y: f32, r: f32) {
    let i = BASS as usize;
    let n = pn.norm(i);
    let push = pn.falling("cone", (pn.probe(AT_NOW + 6).max(pn.probe(AT_NOW + 7)) * 3.0).min(1.0));
    draw::arc(&pn.p, pn.at(x, y), r + 5.0, 0.375, 1.125, 3.5, clear(AMBER, 0.28));
    if n > 0.002 {
        draw::arc(&pn.p, pn.at(x, y), r + 5.0, 0.375, 0.375 + 0.75 * n, 3.5, WINE);
    }
    pn.circle(x, y, r, rgb(0x4a3216));
    for k in 0..4 {
        pn.ring(x, y, r * (0.92 - 0.13 * k as f32) + push * 1.5, 1.2, clear(GOLD, 0.35 + 0.1 * k as f32));
    }
    let cap = r * (0.46 + 0.10 * push);
    draw::disc(&pn.p, pn.at(x, y), cap, |a, t| {
        between(rgb(0xffe7a6), rgb(0xb67a1f), (t * (0.7 + 0.3 * (a * std::f32::consts::TAU - 0.8).cos())).clamp(0.0, 1.0))
    });
    parts::turn(pn, i, x, y, r);
    pn.title(x, y, 15.0, Al::Mid, pn.th.ink, &format!("{:.0}", pn.v(i) * 100.0));
}

/// Which harmonics of a deep note are made, and how strong each of them is.
fn colours(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let all = bass::weights(pn.v(BASS_COLOR));
    let on = pn.v(BASS) > 0.0;
    pn.line((x, y + h), (x + w, y + h), 1.0, clear(AMBER, 0.6));
    for (k, v) in [1.0].into_iter().chain(all).enumerate() {
        let bx = x + 12.0 + k as f32 * (w - 24.0) / 4.0;
        let tall = h * v * if k == 0 { pn.v(KEEP) } else { 1.0 };
        let color = if k == 0 {
            rgb(0xa89a78)
        } else if on {
            WINE
        } else {
            clear(WINE, 0.35)
        };
        pn.fill(bx - 4.0, y + h - tall, 8.0, tall, 1.5, color);
        pn.text(bx, y + h + 7.0, 8.5, Al::Mid, pn.th.dim, ["1", "2", "3", "4", "5"][k]);
    }
}

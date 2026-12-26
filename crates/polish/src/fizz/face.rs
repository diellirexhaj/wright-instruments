//! The face of Exciterwright: a champagne bar. Every band is a glass, and the fuller it is, the
//! more harmonics rise from it. In the dark bottle above, the new sound is the golden drink that
//! sparkles in front of what goes in.

use super::P::*;
use super::*;
use crate::parts;
use wright_core::face::light;
use wright_dsp::{Rng, to_db};

const GOLD: Color32 = rgb(0xffd66b);
const PALE: Color32 = rgb(0xfff3cf);
const AMBER: Color32 = rgb(0xc98a24);
const BOTTLE: Color32 = rgb(0x16200f);
const WINE: Color32 = rgb(0x8c2f3a);
/// Amber that is dark enough for letters on the light card.
const HONEY: Color32 = rgb(0x85560c);

pub fn draw(pn: &mut Panel) {
    pn.th.dim = rgb(0x6f5a2e);
    // Light falls on the bar from above.
    pn.glow(520.0, 210.0, 520.0, clear(Color32::WHITE, 0.35));
    counter(pn, 16.0, 14.0, 1008.0, 190.0);

    card(pn, 16.0, 214.0, 500.0, 372.0, "Harmonics");
    pn.text(502.0, 231.0, 11.0, Al::Right, pn.th.dim, "drag a glass to fill it");
    for b in 0..BANDS {
        glass(pn, b, 78.0 + 125.0 * b as f32, 247.0);
    }
    pn.slider(DENSE, 32.0, 539.0, 142.0);
    pn.slider(FOLLOW, 195.0, 539.0, 142.0);
    pn.slider(TOP, 358.0, 539.0, 142.0);
    let text = if pn.v(FOLLOW) > 0.5 {
        "Quiet notes sparkle as much as loud ones"
    } else {
        "The louder it plays, the more it sparkles, as in a real machine"
    };
    pn.text(266.0, 572.0, 11.0, Al::Mid, pn.th.dim, text);

    card(pn, 526.0, 214.0, 236.0, 190.0, "Air");
    sun(pn, MID_AIR, 0, "Presence", 588.0, 284.0);
    sun(pn, HIGH_AIR, 1, "Air", 700.0, 284.0);
    parts::short(pn, QUIET, "Quiet only", 566.0, 366.0, 15.0);
    parts::short(pn, AIR_TUNE, "Place", 644.0, 366.0, 15.0);
    parts::short(pn, CALM, "Calm s", 722.0, 366.0, 15.0);

    card(pn, 772.0, 214.0, 252.0, 190.0, "Bass");
    cone(pn, 830.0, 286.0, 38.0);
    parts::short(pn, BASS_F, "Speaker from", 916.0, 272.0, 17.0);
    parts::short(pn, BASS_COLOR, "Colour", 982.0, 272.0, 17.0);
    colours(pn, 892.0, 311.0, 112.0, 19.0);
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
        pn.text(x, 569.0, 11.0, Al::Mid, pn.th.dim, name);
    }
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    light::haze(&pn.p, pn.rect(x + 2.0, y + 6.0, w, h), 10.0, 12.0, clear(rgb(0x5a3a08), 0.36));
    // The soft box alone may leave a pixel open where its triangles meet.
    pn.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 9.0, rgb(0xf5e8c8));
    pn.grad(x, y, w, h, 10.0, rgb(0xfdf6e2), rgb(0xecdab0));
    pn.frame(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 10.0, 1.0, clear(rgb(0xb8862b), 0.55));
    pn.fill(x + 8.0, y + 1.5, w - 16.0, 1.5, 0.7, clear(Color32::WHITE, 0.8));
    pn.title(x + 15.0, y + 18.0, 16.0, Al::Left, pn.th.ink, name);
}

/// One of the two spectra as a line, with a place between every two measured ones so that it flows.
fn wave(pn: &Panel, from: usize, (px, py, pw, ph): (f32, f32, f32, f32)) -> Vec<(f32, f32)> {
    let v = |k: i32| pn.probe(from + k.clamp(0, 127) as usize);
    (0..255)
        .map(|n| {
            let k = n / 2;
            let y = if n % 2 == 0 { v(k) } else { (9.0 * (v(k) + v(k + 1)) - v(k - 1) - v(k + 2)) / 16.0 };
            (px + pw * n as f32 / 254.0, py + ph * (1.0 - y.clamp(0.0, 1.0)))
        })
        .collect()
}

/// What goes in, what is new, and what the air does.
fn counter(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    // Thick dark glass in a frame of brass, with the lamps of the bar behind it.
    let r = pn.rect(x, y, w, h);
    light::haze(&pn.p, r.translate(vec2(2.0, 6.0)), 10.0, 12.0, clear(rgb(0x5a3a08), 0.45));
    light::lit_box(&pn.p, r, 10.0, rgb(0xc99a3c), 0.30);
    let inner = r.shrink(4.0);
    light::field(&pn.p, inner, 7.0, 15, 7, |u, v| {
        let lamp = |at: f32| (-((u - at) * 5.0).powi(2) - ((v - 0.25) * 1.5).powi(2)).exp();
        between(rgb(0x0b1207), rgb(0x3d5628), 0.85 * (lamp(0.18) + 0.8 * lamp(0.55) + 0.9 * lamp(0.88)).min(1.0))
    });
    let (px, py, pw, ph) = (x + 12.0, y + 26.0, w - 24.0, h - 47.0);
    let place = |f: f32| px + pw * Panel::freq_place(f);
    for (f, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10_000.0, "10k")]
    {
        pn.line((place(f), py), (place(f), py + ph), 1.0, clear(PALE, 0.07));
        pn.text(place(f), py + ph + 9.0, 11.0, Al::Mid, clear(PALE, 0.8), name);
    }
    let ground = py + ph;
    let came = wave(pn, AT_IN, (px, py, pw, ph));
    parts::weave(&pn.p, came.len(), 4, |k, j| {
        let (sx, sy) = came[k];
        let tall = ground - sy;
        (
            pn.at(sx, sy + [0.0, 10f32.min(tall), tall * 0.6 + 4f32.min(tall * 0.4), tall][j]),
            clear(rgb([0xc3dc94, 0x93ad66, 0x5f7a3c, 0x35491f][j]), [0.62, 0.42, 0.30, 0.22][j]),
        )
    });
    // The new sound: a golden drink that shines into the glass around it.
    let new = wave(pn, AT_NEW, (px, py, pw, ph));
    parts::weave(&pn.p, new.len(), 2, |k, j| {
        let (sx, sy) = new[k];
        (pn.at(sx, sy - 26.0 * j as f32), clear(GOLD, if j == 0 { 0.42 * ((ground - sy) / 22.0).min(1.0) } else { 0.0 }))
    });
    parts::weave(&pn.p, new.len(), 4, |k, j| {
        let (sx, sy) = new[k];
        let tall = ground - sy;
        (
            pn.at(sx, sy + [0.0, 6f32.min(tall), tall * 0.55 + 3f32.min(tall * 0.45), tall][j]),
            clear(rgb([0xfff4c4, 0xffcf5a, 0xe79a22, 0xa35c0c][j]), [1.0, 0.95, 0.88, 0.80][j]),
        )
    });
    // Where the drink stands higher, the line still shows what came in.
    pn.path(&came, 1.3, rgb(0xc4dc98));
    pn.path(&new, 1.8, rgb(0xfff1bb));
    // Bubbles rise through it and burst a little above its surface.
    let mut rng = Rng::new(77);
    for _ in 0..90 {
        let (place, speed, phase, size) = (rng.unit(), 0.22 + 0.35 * rng.unit(), rng.unit(), 0.7 + 1.3 * rng.unit());
        let (sx, sy) = new[(place * 254.0) as usize];
        let tall = ground - sy;
        if tall > 9.0 {
            let t = (phase + pn.time as f32 * speed).fract() * 1.16;
            let gone = ((1.16 - t) / 0.16).min(1.0);
            pn.circle(sx + (t * 17.0 + phase * 9.0).sin() * 1.5, ground - tall * t, size, clear(Color32::WHITE, 0.62 * gone));
        }
    }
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
        parts::weave(&pn.p, curve.len(), 2, |k, j| {
            let (cx, cy) = curve[k];
            (
                pn.at(cx, if j == 0 { cy } else { base }),
                clear(PALE, if j == 0 { 0.38 * ((base - cy) / 12.0).clamp(0.0, 1.0) } else { 0.03 }),
            )
        });
        pn.path(&curve, 1.8, clear(PALE, 0.95));
        pn.text(px + pw - 4.0, base + 11.0, 11.0, Al::Right, clear(PALE, 0.9), "lift of the air");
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
                14.0,
                Al::Mid,
                if pn.v(of_band(b)[0]) > 0.0 { GOLD } else { clear(PALE, 0.7) },
                ["1", "2", "3", "4"][b],
            );
        }
    }
    for (k, e) in edges.into_iter().enumerate() {
        edge(pn, e, at[k], (py - 18.0, ph + 18.0), GOLD, py - 11.0);
    }
    if pn.v(BASS) > 0.0 || pn.v(KEEP) < 1.0 {
        let bx = place(pn.v(BASS_F));
        draw::across(&pn.p, pn.rect(px, py, bx - px, ph), clear(WINE, 0.50), clear(WINE, 0.16));
        edge(pn, BASS_F, bx, (py, ph), rgb(0xff9f8f), py + ph - 22.0);
        if bx - px > 90.0 {
            pn.text((px + bx) * 0.5, py + 26.0, 11.0, Al::Mid, rgb(0xffc4b8), "too deep for speakers");
        }
    }
    pn.circle(x + 16.0, y + 13.0, 3.5, rgb(0x8fa36a));
    pn.text(x + 24.0, y + 13.0, 11.0, Al::Left, clear(PALE, 0.8), "What goes in");
    pn.circle(x + 98.0, y + 13.0, 3.5, GOLD);
    pn.text(x + 106.0, y + 13.0, 11.0, Al::Left, clear(PALE, 0.8), "What is new");
    light::inner_shadow(&pn.p, inner, 7.0, 14.0, 0.55);
    light::gloss(&pn.p, inner, 7.0, 0.10);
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
        pn.fill(x - 34.0, label - 8.0, 68.0, 16.0, 8.0, color);
        pn.text(x, label, 11.0, Al::Mid, BOTTLE, &text);
    } else {
        light::shadow_round(&pn.p, pn.at(x, label), 5.0, 4.0, 0.5);
        light::ball(&pn.p, pn.at(x, label), 5.0, color, 0.7);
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
    31.0 * (1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)).powf(0.55) * (1.0 - 0.17 * t * t)
}

fn glass(pn: &mut Panel, b: usize, x: f32, y: f32) {
    let [amount, kind, even, wide] = of_band(b);
    let (tall, foot) = (124.0, y + 158.0);
    let full = pn.norm(amount);
    let heard = pn.falling(("glass", b), pn.probe(AT_NOW + b));
    let level = full * 0.93;
    let round = std::f32::consts::TAU;
    // A flat patch on the table: its middle, how wide and high it is, and its light.
    let patch = |cx: f32, cy: f32, rx: f32, ry: f32, c: Color32, strength: f32| {
        parts::weave(&pn.p, 21, 3, |k, j| {
            let a = k as f32 / 20.0 * round;
            let t = [0.0, 0.55, 1.0][j];
            (pn.at(cx + a.cos() * rx * t, cy + a.sin() * ry * t), clear(c, strength * [1.0, 0.55, 0.0][j]))
        });
    };
    // The shadow falls to the right, and in it lies the light that came through the drink.
    patch(x + 9.0, foot + 2.5, 40.0, 9.0, rgb(0x5a3a08), 0.42);
    patch(x + 17.0, foot + 1.5, 13.0 + 20.0 * full, 5.0 + 2.0 * full, rgb(0xffb52e), 0.95 * full.sqrt());
    // Foot and stem.
    parts::weave(&pn.p, 25, 3, |k, j| {
        let a = k as f32 / 24.0 * round;
        let t = [0.0, 0.8, 1.0][j];
        let shine = 0.35 + 0.55 * (a + 2.4).cos().max(0.0);
        (pn.at(x + 23.0 * a.cos() * t, foot + 4.2 * a.sin() * t), clear(between(AMBER, Color32::WHITE, shine), [0.75, 0.30, 0.80][j]))
    });
    let ring = |cy: f32, rx: f32, ry: f32, w: f32, c: Color32| {
        pn.path(&(0..=24).map(|k| k as f32 / 24.0 * round).map(|a| (x + rx * a.cos(), cy + ry * a.sin())).collect::<Vec<_>>(), w, c);
    };
    ring(foot, 23.0, 4.2, 1.2, clear(AMBER, 0.80));
    parts::weave(&pn.p, 5, 3, |k, j| {
        let (at, c) = [(-1.0, AMBER), (-0.4, Color32::WHITE), (0.1, rgb(0xf1d9a0)), (0.6, AMBER), (1.0, rgb(0x9a6614))][k];
        (pn.at(x + at * [4.5, 1.8, 4.5][j], [y + tall - 3.0, y + tall + 14.0, foot][j]), clear(c, 0.85))
    });
    // The bowl: thin in the middle, thick where one looks along the glass.
    const ACROSS: [f32; 11] = [-1.0, -0.94, -0.8, -0.55, -0.3, 0.0, 0.3, 0.55, 0.8, 0.94, 1.0];
    parts::weave(&pn.p, ACROSS.len(), 22, |k, j| {
        let (u, t) = (ACROSS[k], j as f32 / 21.0);
        let edge = u.abs().powi(6);
        (pn.at(x + u * half(t), y + tall * (1.0 - t)), clear(between(Color32::WHITE, rgb(0xd9a743), 0.75 * edge), 0.34 + 0.36 * edge))
    });
    if full > 0.003 {
        // The drink: a light in its middle, dark where it is deep.
        parts::weave(&pn.p, ACROSS.len(), 16, |k, j| {
            let (u, up) = (ACROSS[k] * 0.955, (j as f32 / 15.0).powf(1.4));
            let t = up * level;
            let deep = between(rgb(0xd07f12), rgb(0xffd560), up.powf(0.8));
            let lit = 0.42 * (-((u + 0.30) / 0.30).powi(2)).exp() - 0.34 * u.abs().powi(4) + 0.12 * (-((u - 0.62) / 0.14).powi(2)).exp();
            (pn.at(x + u * half(t), y + tall * (1.0 - t)), shade(deep, lit))
        });
        // Bubbles rise, the more the louder the harmonics are.
        let time = pn.time as f32;
        let mut rng = Rng::new(31 + b as u32);
        let busy = (0.25 + 0.75 * (heard * 14.0).min(1.0)) * full.sqrt();
        for _ in 0..(34.0 * busy) as usize {
            let (lane, speed, phase, size) = (rng.both(), 0.16 + 0.26 * rng.unit(), rng.unit(), 0.8 + 1.6 * rng.unit());
            let t = (phase + time * speed).fract() * level;
            let bx = x + lane * half(t) * 0.75 + (t * 21.0 + phase * 9.0).sin() * 1.2;
            pn.circle(bx, y + tall * (1.0 - t), size, clear(Color32::WHITE, 0.80));
        }
        // The surface with its foam, and what jumps above it.
        let (sw, sy) = (half(level) * 0.955, y + tall * (1.0 - level));
        pn.glow(x, sy, 26.0 + 14.0 * (heard * 8.0).min(1.0), clear(GOLD, 0.30 + 0.45 * (heard * 8.0).min(1.0)));
        parts::weave(&pn.p, 21, 2, |k, j| {
            let a = k as f32 / 20.0 * round;
            let t = j as f32;
            (pn.at(x + sw * a.cos() * t, sy + 3.4 * a.sin() * t), rgb([0xffe48e, 0xfff6d2][j]))
        });
        for _ in 0..14 {
            let (a, size) = (rng.unit() * round, 0.8 + 1.1 * rng.unit());
            pn.circle(x + sw * 0.93 * a.cos(), sy + 2.9 * a.sin(), size, clear(Color32::WHITE, 0.9));
        }
        if heard > 0.012 {
            star(pn, x + 9.0, sy - 8.0, 5.0 + 6.0 * (heard * 8.0).min(1.0), 0.95);
        }
    }
    let side = |s: f32| -> Vec<(f32, f32)> { (0..=28).map(|k| k as f32 / 28.0).map(|t| (x + s * half(t), y + tall * (1.0 - t))).collect() };
    pn.path(&side(-1.0), 1.3, clear(rgb(0xb8862b), 0.80));
    pn.path(&side(1.0), 1.5, clear(rgb(0x9a6614), 0.85));
    ring(y, half(1.0), 3.2, 1.2, clear(rgb(0xa8741c), 0.85));
    // Two windows mirror in it.
    for (at, wide, from, to, strength) in [(-0.70, 0.13, 0.26, 0.90, 0.85), (0.72, 0.06, 0.40, 0.84, 0.60)] {
        parts::weave(&pn.p, 3, 8, |k, j| {
            let q = j as f32 / 7.0;
            let t = from + (to - from) * q;
            let a = strength * (q * std::f32::consts::PI).sin().powf(0.5) * [0.0, 1.0, 0.0][k];
            (pn.at(x + (at + (k as f32 - 1.0) * wide) * half(t), y + tall * (1.0 - t)), clear(Color32::WHITE, a))
        });
    }

    parts::turn(pn, amount, x, y + tall * 0.5, 56.0);
    pn.title(x + 33.0, y + tall - 6.0, 16.0, Al::Left, pn.th.ink, &format!("{:.0}", pn.v(amount) * 100.0));
    pn.title(x - 33.0, y + tall - 6.0, 15.0, Al::Right, HONEY, ["1", "2", "3", "4"][b]);
    pn.pick_bare(kind, x - 48.0, 414.0, 96.0);
    parts::short(pn, even, "Odd, even", x - 28.0, 466.0, 15.0);
    parts::short(pn, wide, "Width", x + 29.0, 466.0, 15.0);
}

/// Both parts of the air: a sun whose rays grow with what is lifted at this moment.
fn sun(pn: &mut Panel, p: P, band: usize, name: &str, x: f32, y: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    let lift = pn.falling(("sun", band), pn.probe(AT_NOW + 4 + band));
    let rays = 24;
    light::corona(&pn.p, pn.at(x, y), 27.0, 16.0 + 2.0 * lift.min(9.0), clear(rgb(0xffc23a), 0.25 + 0.65 * n));
    light::halo(&pn.p, pn.at(x + 2.0, y + 5.0), 27.0, 8.0, clear(rgb(0x5a3a08), 0.35));
    for k in 0..rays {
        let turn = 0.375 + 0.75 * k as f32 / (rays - 1) as f32;
        let lit = k as f32 / (rays - 1) as f32 <= n && n > 0.0;
        let long = 5.0 + if lit { (lift * 0.75).min(9.0) } else { 0.0 };
        let c = parts::clock(turn);
        pn.line(
            (x + c.0 * 32.0, y + c.1 * 32.0),
            (x + c.0 * (32.0 + long), y + c.1 * (32.0 + long)),
            2.0,
            if lit { AMBER } else { clear(AMBER, 0.28) },
        );
    }
    draw::disc(&pn.p, pn.at(x, y), 28.0, |a, t| {
        let toward = -((a - 0.64) * std::f32::consts::TAU).cos() * t;
        between(rgb(0xfffbe8), between(rgb(0xe3c98c), rgb(0xf2ab26), n.sqrt()), (0.34 + 0.52 * toward + 0.22 * t.powi(4)).clamp(0.0, 1.0))
    });
    pn.ring(x, y, 28.0, 1.2, AMBER);
    parts::turn(pn, i, x, y, 36.0);
    pn.title(x, y, 20.0, Al::Mid, pn.th.ink, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x, y + 47.0, 12.0, Al::Mid, pn.th.ink, name);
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
    // A paper cone that goes down into the box: the side away from the lamp is lit.
    light::halo(&pn.p, pn.at(x + 2.0, y + 5.0), r, 9.0, clear(rgb(0x5a3a08), 0.45));
    let mid = -2.0 * push;
    draw::disc(&pn.p, pn.at(x, y), r, |a, t| {
        let toward = ((a - 0.64) * std::f32::consts::TAU).cos();
        let rubber = t > 0.86;
        let c = if rubber { rgb(0x2a1c0c) } else { between(rgb(0x2e1d0b), rgb(0x7a5526), t) };
        shade(c, if rubber { 0.22 * toward } else { -0.30 * toward * t })
    });
    for k in 0..4 {
        let at = 0.90 - 0.12 * k as f32;
        pn.ring(x, y + mid * (1.0 - at), r * at + push * 1.5, 1.2, clear(GOLD, 0.30 + 0.10 * k as f32));
    }
    let cap = r * (0.46 + 0.10 * push);
    light::shadow_round(&pn.p, pn.at(x, y + mid), cap, 5.0 + 5.0 * push, 0.6);
    draw::disc(&pn.p, pn.at(x, y + mid), cap, |a, t| {
        let toward = -((a - 0.64) * std::f32::consts::TAU).cos() * t;
        between(rgb(0xfff0c2), rgb(0xb67a1f), (0.36 + 0.60 * toward).clamp(0.0, 1.0))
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
        pn.text(bx, y + h + 7.0, 11.0, Al::Mid, pn.th.dim, ["1", "2", "3", "4", "5"][k]);
    }
}

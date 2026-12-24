//! The face of Choirwright: a dark church at night. The round window is the mouth of the choir, and
//! every singer is a pane that lights up when it sings.

use super::P::*;
use super::kinds::{GROUPS, KINDS, NAMES, parts};
use super::sing::MANNERS;
use super::speech::{self, CONSONANTS, PARTS, PHONES, SYLLABLES, TABLE};
use super::{LIGHTS, POOL};
use crate::player::switch_base;
use std::f32::consts::{PI, TAU};
use wright_core::face::*;

const LEAD: Color32 = rgb(0x0b0a10);
const STONE: Color32 = rgb(0x35303c);
const CANDLE: Color32 = rgb(0xffd98a);
const GLASS: [Color32; 5] = [rgb(0xc8283c), rgb(0x2f6fd0), rgb(0xe8a92c), rgb(0x2c9a62), rgb(0x7d48b8)];
const SIGNS: [&str; 12] = ["a", "e", "i", "o", "u", "mm", "words", "start", "again", "short", "accent", "swell"];

pub fn draw(pn: &mut Panel) {
    wall(pn, 16.0, 14.0, 664.0, 368.0);
    rose(pn, 194.0, 198.0, 168.0);
    lancets(pn, 382.0, 30.0, 284.0, 336.0);

    let (x, w) = (692.0, 472.0);
    for (k, name) in ["Voice", "Singing", "Throat", "Church"].iter().enumerate() {
        let bx = x + k as f32 * 119.0;
        let on = pn.num("tab") as usize == k;
        let hit = pn.touch(("tab", k), pn.rect(bx, 14.0, 115.0, 34.0), Sense::click());
        if hit.clicked() {
            pn.set_num("tab", k as f32);
        }
        let c = GLASS[k];
        arch(pn, bx, 14.0, 115.0, 34.0, 12.0, LEAD);
        arch(pn, bx + 2.0, 16.0, 111.0, 32.0, 11.0, if on { c } else { between(LEAD, c, if hit.hovered() { 0.45 } else { 0.24 }) });
        pn.title(bx + 57.5, 34.0, 15.0, Al::Mid, if on { rgb(0xffffff) } else { pn.th.ink }, name);
    }
    let (y, h) = (48.0, 334.0);
    pn.fill(x, y, w, h, 3.0, pn.th.panel);
    pn.fill(x, y, w, 2.5, 0.0, GLASS[(pn.num("tab") as usize).min(3)]);
    match pn.num("tab") as usize {
        0 => voice(pn, x, y, w),
        1 => singing(pn, x, y, w),
        2 => throat(pn, x, y, w),
        _ => church(pn, x, y, w),
    }
    words(pn, 16.0, 390.0, 1148.0, 88.0);
    strip(pn, 16.0, 486.0, 1148.0, 92.0);
    keys(pn, 16.0, 590.0, 1148.0, 82.0);
    palette(pn);
}

/// Points of a pointed arch over a rectangle, clockwise.
fn pointed(x: f32, y: f32, w: f32, h: f32, tip: f32) -> Vec<(f32, f32)> {
    let mut p = vec![(x, y + h), (x, y + tip)];
    let n = 8;
    for k in 1..n {
        let t = k as f32 / n as f32;
        p.push((x + w * 0.5 * (1.0 - (1.0 - t * t).sqrt().max(0.0) * 0.4 - (1.0 - t) * 0.6), y + tip * (1.0 - t).powf(0.72)));
    }
    p.push((x + w * 0.5, y));
    for k in (1..n).rev() {
        let t = k as f32 / n as f32;
        p.push((x + w - w * 0.5 * (1.0 - (1.0 - t * t).sqrt().max(0.0) * 0.4 - (1.0 - t) * 0.6), y + tip * (1.0 - t).powf(0.72)));
    }
    p.push((x + w, y + tip));
    p.push((x + w, y + h));
    p
}

fn arch(pn: &Panel, x: f32, y: f32, w: f32, h: f32, tip: f32, c: Color32) {
    pn.shape(&pointed(x, y, w, h, tip), c);
}

/// Blocks of stone with the light of a few candles from below.
fn wall(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 3.0, rgb(0x1f1c25));
    let row: f32 = 26.0;
    let mut k = 0;
    let mut py = 0.0;
    while py < h {
        let tall = row.min(h - py);
        let mut px = if k % 2 == 0 { 0.0 } else { -38.0 };
        let mut j = 0;
        while px < w {
            let wide = 62.0 + 22.0 * (((k * 7 + j * 13) % 5) as f32 / 4.0);
            let (a, b) = (px.max(0.0), (px + wide).min(w));
            if b > a {
                let shade = ((k * 31 + j * 17) % 7) as f32 / 7.0;
                let light = 0.10 + 0.20 * (py / h).powi(2) + 0.09 * shade;
                pn.fill(x + a + 0.7, y + py + 0.7, b - a - 1.4, tall - 1.4, 1.5, between(rgb(0x17141c), STONE, light * 2.2));
                pn.fill(x + a + 0.7, y + py + 0.7, b - a - 1.4, 1.0, 0.0, clear(CANDLE, 0.05));
            }
            px += wide;
            j += 1;
        }
        py += row;
        k += 1;
    }
}

/// Where a vowel lies in the round window.
fn spot(x: f32, y: f32) -> (f32, f32) {
    // The square of tongue and jaw becomes a disc.
    let (a, b) = (x * 2.0 - 1.0, y * 2.0 - 1.0);
    ((a * (1.0 - b * b / 2.0).sqrt()), (b * (1.0 - a * a / 2.0).sqrt()))
}

/// The way back.
fn square(u: f32, v: f32) -> (f32, f32) {
    let r = (u * u + v * v).sqrt();
    let (u, v) = if r > 1.0 { (u / r, v / r) } else { (u, v) };
    let s2 = 2.0 * std::f32::consts::SQRT_2;
    let root = |x: f32| x.max(0.0).sqrt();
    let a = 0.5 * root(2.0 + u * u - v * v + s2 * u) - 0.5 * root(2.0 + u * u - v * v - s2 * u);
    let b = 0.5 * root(2.0 - u * u + v * v + s2 * v) - 0.5 * root(2.0 - u * u + v * v - s2 * v);
    ((a.clamp(-1.0, 1.0) + 1.0) / 2.0, (b.clamp(-1.0, 1.0) + 1.0) / 2.0)
}

fn color_of(x: f32, y: f32) -> Color32 {
    // Bright vowels are gold and green, dark ones blue and violet, open ones red.
    let front = between(GLASS[1], GLASS[3], x);
    let open = between(GLASS[0], GLASS[2], x);
    between(between(GLASS[4], front, 0.35 + 0.65 * x), open, y)
}

/// The vowel pad.
fn rose(pn: &mut Panel, cx: f32, cy: f32, r: f32) {
    let sound = pn.probe(2) > 0.0002;
    let glow = if sound { 0.35 + 0.65 * pn.probe(3) } else { 0.12 };
    let own = (pn.v(TONGUE), pn.v(JAW));
    let now = if sound { (pn.probe(6), pn.probe(7)) } else { own };
    let inner = r * 0.70;
    let hit = pn.touch("rose", pn.rect(cx - inner, cy - inner, inner * 2.0, inner * 2.0), Sense::click_and_drag());
    if (hit.dragged() || hit.is_pointer_button_down_on())
        && let Some(at) = hit.interact_pointer_pos()
    {
        let o = pn.at(cx, cy);
        let scale = (pn.at(cx + 100.0, cy).x - o.x) / 100.0;
        let (x, y) = square((at.x - o.x) / scale / inner / 0.93, (at.y - o.y) / scale / inner / 0.93);
        pn.set_norm(TONGUE as usize, x);
        pn.set_norm(JAW as usize, y);
    }
    // Stone ring.
    pn.circle(cx, cy, r + 9.0, rgb(0x0d0b12));
    pn.circle(cx, cy, r + 7.0, between(STONE, rgb(0x6b6275), 0.5));
    pn.circle(cx, cy, r + 2.0, LEAD);
    // Petals: one for every vowel, brighter the nearer the mouth is.
    let ring: [u8; 12] = [6, 13, 10, 8, 9, 2, 1, 3, 5, 11, 4, 7];
    // Clockwise from the top right, where the tongue is in front and the jaw closed.
    let around: [f32; 12] = [-0.62, -1.18, -2.42, -2.95, 2.75, 2.25, 1.70, 1.10, 0.62, 0.16, -0.22, -0.42];
    let mut order: Vec<usize> = (0..12).collect();
    order.sort_by(|a, b| around[*a].total_cmp(&around[*b]));
    for (slot, k) in order.into_iter().enumerate() {
        let id = ring[k];
        let speech::Kind::Vowel(vx, vy, _) = speech::phone(id).kind else { continue };
        let a0 = -PI + 0.18 + slot as f32 * TAU / 12.0;
        let mid = a0 + TAU / 24.0;
        let d = ((vx - now.0).powi(2) + (vy - now.1).powi(2)).sqrt();
        let near = (1.0 - d * 2.2).max(0.0);
        let c = color_of(vx, vy);
        let lit = between(between(LEAD, c, 0.42), between(c, rgb(0xffffff), 0.30), near * glow.max(0.3));
        let (r0, r1) = (inner + 5.0, r - 1.0);
        let mut p = Vec::with_capacity(20);
        for j in 0..=6 {
            let a = a0 + 0.022 + (TAU / 12.0 - 0.044) * j as f32 / 6.0;
            p.push((cx + r0 * a.cos(), cy + r0 * a.sin()));
        }
        // Rounded outside, like the petals of a rose window.
        for j in 0..=8 {
            let t = 1.0 - j as f32 / 8.0;
            let a = a0 + 0.03 + (TAU / 12.0 - 0.06) * t;
            let out = r1 - 13.0 * (2.0 * t - 1.0).abs().powi(3);
            p.push((cx + out * a.cos(), cy + out * a.sin()));
        }
        // Two halves keep the shape convex.
        let o = (cx + (r0 + r1) * 0.5 * mid.cos(), cy + (r0 + r1) * 0.5 * mid.sin());
        for j in 0..p.len() {
            pn.shape(&[o, p[j], p[(j + 1) % p.len()]], lit);
        }
        if near > 0.2 {
            pn.glow(o.0, o.1, 34.0, clear(c, 0.55 * near * glow));
        }
        pn.write(
            Face::Serif,
            o.0,
            o.1,
            17.0,
            Al::Mid,
            if near > 0.4 { rgb(0xffffff) } else { clear(rgb(0xfff4dc), 0.72) },
            speech::phone(id).name,
        );
    }
    // Small panes inside, held by lead.
    let rings = 5;
    for q in 0..rings {
        let (a, b) = (inner * q as f32 / rings as f32, inner * (q + 1) as f32 / rings as f32);
        let n = [6, 12, 18, 24, 30][q];
        for k in 0..n {
            let (t0, t1) = (k as f32 / n as f32 * TAU + 0.1 * q as f32, (k + 1) as f32 / n as f32 * TAU + 0.1 * q as f32);
            let mid = (t0 + t1) * 0.5;
            let m = (a + b) * 0.5 / inner;
            let (vx, vy) = square(m * mid.cos(), m * mid.sin());
            let d = ((vx - now.0).powi(2) + (vy - now.1).powi(2)).sqrt();
            let near = (-(d / 0.20).powi(2)).exp();
            let grain = ((k * 37 + q * 11) % 9) as f32 / 9.0;
            let c = color_of(vx, vy);
            let c = between(between(LEAD, c, 0.30 + 0.16 * grain), between(c, rgb(0xfff6e0), 0.45), near * glow.max(0.25));
            let (g, s) = (0.9, 0.9 / (m * inner).max(8.0));
            let at = |r: f32, t: f32| (cx + r * t.cos(), cy + r * t.sin());
            let tm = mid;
            pn.shape(&[at((a + g).max(0.0), t0 + s), at(b - g, t0 + s), at(b - g, tm), at(b - g, t1 - s), at((a + g).max(0.0), t1 - s)], c);
        }
    }
    pn.ring(cx, cy, inner + 2.0, 3.0, between(STONE, rgb(0x857b90), 0.4));
    // The light that is dragged, and where the choir really is.
    let place = |(x, y): (f32, f32)| {
        let (u, v) = spot(x, y);
        (cx + u * inner * 0.93, cy + v * inner * 0.93)
    };
    if sound {
        let (x, y) = place(now);
        pn.glow(x, y, 46.0, clear(CANDLE, 0.55 * glow));
        pn.ring(x, y, 5.0, 1.5, clear(rgb(0xffffff), 0.7));
    }
    let (x, y) = place(own);
    pn.circle(x, y, 9.5, LEAD);
    pn.circle(x, y, 7.5, CANDLE);
    pn.circle(x - 1.8, y - 1.8, 3.0, rgb(0xfffbee));
    let th = pn.th;
    pn.write(Face::Serif, 28.0, 31.0, 18.0, Al::Left, CANDLE, "Choirwright");
    pn.write(Face::Light, 28.0, 349.0, 10.5, Al::Left, th.dim, "Drag the light:");
    pn.write(Face::Light, 28.0, 363.0, 10.5, Al::Left, th.dim, "tongue and jaw");
}

/// Five tall windows; every pane is a singer.
fn lancets(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let group = pn.pick_of(GROUP);
    let (all, n) = parts(group, pn.pick_of(KIND));
    let mut lights = [[0f32; POOL]; 5];
    let mut used = [0usize; 5];
    for q in 0..POOL {
        let v = pn.probe(LIGHTS + q);
        if v > 0.0 {
            let j = ((v / 2.0) as usize).min(4);
            lights[j][used[j]] = v - 2.0 * j as f32;
            used[j] += 1;
        }
    }
    let gap = 10.0;
    let ww = ((w - gap * (n - 1) as f32) / n as f32).min(150.0);
    let x0 = x + (w - ww * n as f32 - gap * (n - 1) as f32) * 0.5;
    let alone = matches!(group, 0 | 7);
    for j in 0..n {
        let px = x0 + j as f32 * (ww + gap);
        let kind = &KINDS[all[j].kind];
        let c = GLASS[j % 5];
        let whole = if alone { 1.0 } else { pn.v(SINGERS) * all[j].share };
        let (top, tall) = (y, h - 24.0);
        let tip = ww * 0.95;
        arch(pn, px - 6.0, top - 7.0, ww + 12.0, tall + 13.0, tip + 4.0, between(STONE, rgb(0x6b6275), 0.45));
        arch(pn, px - 1.5, top - 1.5, ww + 3.0, tall + 3.0, tip, LEAD);
        // Rows of panes that fit into the arch, one for every singer.
        let count = (whole.round() as usize).clamp(1, 60);
        let cols = if count == 1 { 1 } else { ((count as f32 * ww / (tall * 0.95)).sqrt().ceil() as usize).max(2) };
        let rows = count.div_ceil(cols).max(1);
        let body = tall - tip * 0.62;
        let rh = body / rows as f32;
        let mut total = 0.0;
        for k in 0..count {
            let level = if k < used[j] { lights[j][k] } else { 0.0 };
            total += level;
            let (r, cc) = (k / cols, k % cols);
            let cw = ww / cols as f32;
            let (qx, qy) = (px + cc as f32 * cw, top + tip * 0.62 + r as f32 * rh);
            let grain = ((k * 29 + j * 7) % 5) as f32 / 5.0;
            let hue = between(c, GLASS[(j + 1 + k % 3) % 5], 0.16 * ((k * 13) % 4) as f32);
            let light = (level * 1.5).min(1.0);
            let color = between(between(LEAD, hue, 0.34 + 0.12 * grain), between(hue, rgb(0xfff3d4), 0.42), light);
            pn.shape(&[(qx + 1.2, qy + 1.2), (qx + cw - 1.2, qy + 1.2), (qx + cw - 1.2, qy + rh - 1.2), (qx + 1.2, qy + rh - 1.2)], color);
            // A figure in the glass: head and gown.
            let (mx, s) = (qx + cw * 0.5, (cw * 0.5).min(rh * 0.36));
            let skin = between(between(LEAD, rgb(0xe7c39a), 0.45), rgb(0xffe9cc), light);
            let gown = between(between(LEAD, rgb(0xf0e6d0), 0.40), rgb(0xffffff), light);
            pn.shape(
                &[
                    (mx - s * 0.62, qy + rh - 1.6),
                    (mx - s * 0.34, qy + rh * 0.5),
                    (mx + s * 0.34, qy + rh * 0.5),
                    (mx + s * 0.62, qy + rh - 1.6),
                ],
                gown,
            );
            pn.circle(mx, qy + rh * 0.36, s * 0.33, skin);
            // The mouth opens with the vowel.
            if light > 0.02 {
                pn.circle(mx, qy + rh * 0.36 + s * 0.12, s * (0.05 + 0.10 * pn.probe(7) * light), LEAD);
            }
        }
        // The tip of the arch, lit by the whole voice.
        let light = (total / count as f32 * 1.6).min(1.0);
        let head = pointed(px + 2.0, top + 2.0, ww - 4.0, tip * 0.62 - 3.0, tip * 0.60 - 3.0);
        let o = (px + ww * 0.5, top + tip * 0.42);
        for k in 0..head.len() {
            let t = k as f32 / head.len() as f32;
            pn.shape(
                &[o, head[k], head[(k + 1) % head.len()]],
                between(between(LEAD, between(c, GLASS[2], (t * 5.0).fract() * 0.5), 0.42), between(c, CANDLE, 0.6), light),
            );
        }
        for k in 0..head.len() {
            if k % 3 == 0 {
                pn.line(o, head[k], 1.2, LEAD);
            }
        }
        pn.circle(o.0, o.1, ww * 0.10, LEAD);
        pn.circle(o.0, o.1, ww * 0.075, between(between(LEAD, CANDLE, 0.45), rgb(0xffffff), light));
        if light > 0.02 {
            pn.glow(px + ww * 0.5, top + tall * 0.55, ww * 1.1, clear(c, 0.28 * light));
        }
        pn.write(Face::Light, px + ww * 0.5, y + h - 5.0, if n > 3 { 10.5 } else { 12.0 }, Al::Mid, pn.th.ink, kind.name);
    }
}

/// What throat and mouth make of the folds, with the same numbers as the sound.
fn curve(pn: &Panel, hz: f32) -> f32 {
    let k = &KINDS[parts(pn.pick_of(GROUP), pn.pick_of(KIND)).0[0].kind];
    let (x, y) = if pn.probe(2) > 0.0002 { (pn.probe(6), pn.probe(7)) } else { (pn.v(TONGUE), pn.v(JAW)) };
    let f = super::sing::Singer::vowel(x, y, pn.v(LIPS));
    let big = (pn.v(SHIFT) / 12.0).exp2();
    let all = [(f[0] * k.scale.0, 80.0), (f[1] * k.scale.1, 95.0), (f[2] * k.above[0], 130.0), (k.above[1], 150.0), (k.above[2], 220.0)];
    let mut db = 0.0;
    for (c, wide) in all {
        let (c, wide) = (c * big, wide * big);
        let q = hz / c;
        db -= 10.0 * ((1.0 - q * q).powi(2) + (q * wide / c).powi(2)).log10();
    }
    // The folds fall by 6 dB for every octave.
    db - 20.0 * (hz / 200.0).max(0.5).log10() * 0.5
}

fn voice(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 12.0, y + 14.0, w - 24.0, 104.0);
    pn.glass(gx, gy, gw, gh);
    let at = |i: usize| 120.0 * 50f32.powf(i as f32 / 219.0);
    let all: Vec<f32> = (0..220).map(|i| curve(pn, at(i))).collect();
    let c =
        color_of(if pn.probe(2) > 0.0002 { pn.probe(6) } else { pn.v(TONGUE) }, if pn.probe(2) > 0.0002 { pn.probe(7) } else { pn.v(JAW) });
    pn.plot(gx + 2.0, gy + 4.0, gw - 4.0, gh - 6.0, 220, light_of(c), true, |i| ((all[i] + 38.0) / 72.0).clamp(0.0, 1.0));
    for (hz, name) in [(200.0f32, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (4000.0, "4k")] {
        let t = (hz / 120.0).ln() / 50f32.ln();
        pn.line((gx + gw * t, gy + 4.0), (gx + gw * t, gy + gh - 14.0), 1.0, clear(th.ink, 0.07));
        pn.write(Face::Light, gx + gw * t, gy + gh - 7.0, 9.5, Al::Mid, th.dim, name);
    }
    pn.write(Face::Light, gx + 9.0, gy + 11.0, 10.5, Al::Left, clear(th.ink, 0.7), "formants of this vowel");
    let step = (w - 16.0) / 6.0;
    let x0 = x + 8.0 + step / 2.0;
    pn.knobs(&[SHIFT as usize, BREATH as usize, TENSE as usize, BRIGHT as usize, RING as usize, EVEN as usize], x0, y + 156.0, 20.0, step);
    pn.knobs(&[LIPS as usize, MOUTH as usize, OPENS as usize, WANDER as usize], x0, y + 244.0, 20.0, step);
    pn.pick(SOURCE, x + 8.0 + step * 4.0 + 10.0, y + 240.0, step * 2.0 - 22.0);
}

fn light_of(c: Color32) -> Color32 {
    between(c, rgb(0xffffff), 0.35)
}

/// The way a tone is taken: pitch as a ribbon of light, wide where it is loud.
fn singing(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 12.0, y + 14.0, w - 24.0, 76.0);
    pn.glass(gx, gy, gw, gh);
    for k in 0..4 {
        pn.line((gx + 10.0, gy + 16.0 + k as f32 * 15.0), (gx + gw - 10.0, gy + 16.0 + k as f32 * 15.0), 1.0, clear(GLASS[0], 0.55));
    }
    let manner = pn.probe(9) as usize;
    let (attack, scoop, depth, rate, delay) = (pn.v(ATTACK), pn.v(SCOOP), pn.v(VIBRATO), pn.v(VIB_RATE) * 5.5, pn.v(VIB_DELAY));
    let shape = |t: f32| -> (f32, f32) {
        let mut pitch = -(1.0 + 1.6 * scoop) * scoop.min(1.0) * (-t / 0.08).exp();
        if manner == 4 {
            pitch = -5.0 * (1.0 - (t / 0.25).min(1.0));
        }
        if manner == 5 && t > 1.6 {
            pitch -= 5.0 * (t - 1.6);
        }
        pitch += 0.55 * depth * ((t - delay) / 0.4).clamp(0.0, 1.0) * (TAU * rate * t).sin();
        let mut loud = 1.0 - (-t / (0.012 + 0.9 * attack * attack)).exp();
        loud *= match manner {
            1 => {
                if t > pn.v(SHORT) {
                    0.0
                } else {
                    1.0
                }
            }
            2 => 0.55 + 0.45 * (-t / 0.2).exp(),
            3 => {
                if t < 0.13 {
                    0.9
                } else {
                    0.25 + 0.75 * ((t - 0.13) / 1.6).min(1.0).powi(2)
                }
            }
            _ => 0.8,
        };
        if t > 1.8 {
            loud *= (-(t - 1.8) / (0.02 + 0.6 * pn.v(RELEASE))).exp();
        }
        (pitch, loud)
    };
    let n = 150;
    let at = |i: usize| {
        let t = i as f32 / n as f32 * 2.3;
        let (p, l) = shape(t);
        (gx + 12.0 + (gw - 24.0) * i as f32 / n as f32, gy + 40.0 - p * 7.0, 0.6 + 8.0 * l)
    };
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        pn.shape(&[(a.0, a.1 - a.2), (b.0, b.1 - b.2), (b.0, b.1 + b.2), (a.0, a.1 + a.2)], clear(CANDLE, 0.9));
    }
    pn.write(Face::Light, gx + gw - 10.0, gy + gh - 9.0, 10.5, Al::Right, clear(th.ink, 0.7), "one tone in two seconds");
    // Manners as small panes.
    let mw = (w - 24.0) / MANNERS.len() as f32;
    for (k, name) in MANNERS.iter().enumerate() {
        let bx = x + 12.0 + k as f32 * mw;
        let on = pn.pick_of(MANNER) == k;
        let hit = pn.touch(("manner", k), pn.rect(bx, y + 98.0, mw, 26.0), Sense::click());
        if hit.clicked() {
            pn.set(MANNER, k as f32);
        }
        let c = GLASS[k % 5];
        pn.fill(bx + 1.0, y + 98.0, mw - 2.0, 26.0, 2.0, if on { c } else { between(LEAD, c, if hit.hovered() { 0.40 } else { 0.22 }) });
        if manner == k && !on {
            pn.frame(bx + 1.0, y + 98.0, mw - 2.0, 26.0, 2.0, 1.5, CANDLE);
        }
        pn.write(Face::Light, bx + mw / 2.0, y + 111.5, 11.5, Al::Mid, if on { rgb(0xffffff) } else { th.ink }, name);
    }
    let step = (w - 16.0) / 6.0;
    let x0 = x + 8.0 + step / 2.0;
    pn.knobs(
        &[ATTACK as usize, RELEASE as usize, SHORT as usize, SCOOP as usize, GLIDE as usize, RASP as usize],
        x0,
        y + 160.0,
        19.0,
        step,
    );
    pn.knobs(&[VIBRATO as usize, VIB_RATE as usize, VIB_DELAY as usize, WILD as usize], x0, y + 242.0, 19.0, step);
    pn.switch(GLIDE_TOUCH, x + 14.0, y + 304.0);
}

/// The partials of a deep voice as candles; the one the tongue picks burns brightest.
fn throat(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 12.0, y + 14.0, w - 24.0, 124.0);
    pn.glass(gx, gy, gw, gh);
    let over = pn.v(OVER);
    let n = pn.v(OVER_N).round() as usize;
    let sound = pn.probe(2) > 0.0002;
    for k in 1..=18usize {
        let bx = gx + gw * (k as f32 - 0.5) / 18.0;
        let far = (k as f32 - n as f32).abs();
        let base = (0.75 / (k as f32).powf(0.45)) * (1.0 - 0.55 * over);
        let level = base.max(over * (1.0 - far * 1.6).max(0.0)) * if sound { 0.85 + 0.15 * pn.probe(3) } else { 0.8 };
        let tall = 14.0 + 66.0 * level;
        let b = gy + gh - 20.0;
        let lit = over > 0.05 && far < 0.5;
        pn.fill(bx - 5.0, b - tall * 0.72, 10.0, tall * 0.72, 1.5, if lit { rgb(0xfff2d6) } else { rgb(0xb9ab90) });
        pn.fill(bx - 5.0, b - tall * 0.72, 3.0, tall * 0.72, 1.5, clear(rgb(0xffffff), 0.35));
        let f = 5.0 + 14.0 * level;
        let wave = if sound { 1.2 * (pn.time as f32 * 7.0 + k as f32 * 1.7).sin() } else { 0.0 };
        let top = b - tall * 0.72;
        pn.shape(
            &[(bx - 3.2, top - f * 0.32), (bx + wave, top - f * 1.25), (bx + 3.2, top - f * 0.32), (bx, top - 0.5)],
            if lit { rgb(0xffffff) } else { clear(rgb(0xffb347), 0.85) },
        );
        pn.glow(bx, top - f * 0.5, if lit { 26.0 } else { 9.0 + 10.0 * level }, clear(CANDLE, if lit { 0.8 } else { 0.28 }));
        pn.write(Face::Light, bx, b + 9.0, 10.0, Al::Mid, if lit { CANDLE } else { th.dim }, &k.to_string());
        let hit = pn.touch(("partial", k), pn.rect(bx - gw / 36.0, gy, gw / 18.0, gh), Sense::click_and_drag());
        if hit.clicked() || hit.is_pointer_button_down_on() {
            pn.set(OVER_N, (k as f32).clamp(4.0, 16.0));
        }
    }
    pn.write(Face::Light, gx + gw - 10.0, gy + 12.0, 10.5, Al::Right, clear(th.ink, 0.7), "partials: click the one that whistles");
    let step = (w - 16.0) / 5.0;
    let x0 = x + 8.0 + step / 2.0;
    pn.knobs(&[OVER as usize, OVER_N as usize, THROAT as usize, LOW_ALSO as usize, HIGH_ALSO as usize], x0, y + 186.0, 23.0, step);
    pn.pick(OVER_BY, x + 14.0, y + 262.0, 150.0);
    pn.text(x + 178.0, y + 266.0, 11.0, Al::Left, th.dim, "\"Keys above\": hold a deep note and play the");
    pn.text(x + 178.0, y + 281.0, 11.0, Al::Left, th.dim, "whistle with the other hand, two octaves up.");
}

fn church(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 12.0, y + 14.0, w - 24.0, 140.0);
    pn.glass(gx, gy, gw, gh);
    // Seen from above: nave, transept, apse.
    let (mx, line) = (gx + gw * 0.5, clear(rgb(0xb9aec4), 0.55));
    let plan = [
        (mx - 200.0, gy + 34.0),
        (mx - 70.0, gy + 34.0),
        (mx - 70.0, gy + 10.0),
        (mx + 0.0, gy + 10.0),
        (mx + 0.0, gy + 34.0),
        (mx + 120.0, gy + 34.0),
    ];
    let mut upper: Vec<(f32, f32)> = plan.to_vec();
    for k in 0..=12 {
        let a = -PI / 2.0 + PI * k as f32 / 12.0;
        upper.push((mx + 120.0 + 36.0 * a.cos() * 1.5, gy + 70.0 + 36.0 * a.sin()));
    }
    let mut whole = upper.clone();
    whole.extend(plan.iter().rev().map(|p| (p.0, gy + 140.0 - (p.1 - gy))));
    whole.push(plan[0]);
    pn.path(&whole, 3.0, line);
    for k in 0..9 {
        let px = mx - 184.0 + k as f32 * 33.0;
        if (px - (mx - 35.0)).abs() > 30.0 {
            pn.circle(px, gy + 47.0, 2.6, line);
            pn.circle(px, gy + 93.0, 2.6, line);
        }
    }
    let hit = pn.touch("church", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if hit.dragged() {
        let d = hit.drag_delta();
        let (far, wide) = (pn.v(DISTANCE), pn.v(WIDE));
        pn.set_norm(DISTANCE as usize, (far + d.x / 260.0).clamp(0.0, 1.0));
        pn.set_norm(WIDE as usize, (wide - d.y / 90.0).clamp(0.0, 1.0));
    }
    let far = pn.v(DISTANCE);
    let ear = mx - 170.0;
    let stage = ear + 60.0 + 225.0 * far;
    pn.circle(ear, gy + 66.0, 3.0, rgb(0xffffff));
    pn.circle(ear, gy + 74.0, 3.0, rgb(0xffffff));
    let (all, n) = parts(pn.pick_of(GROUP), pn.pick_of(KIND));
    let mut seen = [0usize; 5];
    for q in 0..POOL {
        let v = pn.probe(LIGHTS + q);
        if v <= 0.0 {
            continue;
        }
        let j = ((v / 2.0) as usize).min(n - 1);
        let k = seen[j] as f32;
        seen[j] += 1;
        let across = (all[j].seat.0 + if n == 1 { 0.9 } else { 0.32 } * ((k * 0.618).fract() * 2.0 - 1.0)) * pn.v(WIDE);
        let deep = all[j].seat.1 * 26.0 + (k * 0.38).fract() * 18.0;
        let (px, py) = (stage + deep - 8.0 * across.abs(), gy + 70.0 + 27.0 * across);
        let level = (v - 2.0 * j as f32).min(1.0);
        pn.glow(px, py, 6.0 + 8.0 * level, clear(GLASS[j % 5], 0.7));
        pn.circle(px, py, 2.0, between(GLASS[j % 5], rgb(0xffffff), 0.4 + 0.6 * level));
    }
    if pn.probe(2) <= 0.0002 {
        for j in 0..n {
            pn.circle(stage + all[j].seat.1 * 26.0, gy + 70.0 + 27.0 * all[j].seat.0 * pn.v(WIDE), 4.0, clear(GLASS[j % 5], 0.8));
        }
    }
    pn.write(Face::Light, gx + 10.0, gy + 12.0, 10.5, Al::Left, clear(th.ink, 0.7), "drag: distance and width");
    let step = (w - 16.0) / 4.0;
    let x0 = x + 8.0 + step / 2.0;
    pn.knobs(&[ROOM as usize, ROOM_SIZE as usize, DISTANCE as usize, WIDE as usize], x0, y + 192.0, 20.0, step);
    pn.knobs(&[TIMING as usize, TUNE as usize, UNLIKE as usize], x0, y + 274.0, 20.0, step);
}

/// Fixes the kind of the window for a closure that draws into it.
fn inside<U, R, F: FnOnce(&mut U) -> R>(_: &U, f: F) -> F {
    f
}

fn table(pn: &Panel) -> Vec<f32> {
    let mut t = pn.shared.array("words").unwrap_or_else(|| speech::read(super::sounds::TEXT));
    t.resize(TABLE, 0.0);
    t
}

fn words(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.fill(x, y, w, h, 3.0, th.panel);
    pn.title(x + 14.0, y + 17.0, 14.0, Al::Left, CANDLE, "Words");
    // The text as it is typed.
    let mut text = pn.shared.array("text").map_or_else(|| super::sounds::TEXT.to_owned(), |t| speech::text(&t));
    let was = text.clone();
    let field = pn.rect(x + 14.0, y + 34.0, 330.0, 26.0);
    pn.fill(x + 14.0, y + 34.0, 330.0, 26.0, 2.0, LEAD);
    let ink = th.ink;
    let write = inside(&*pn.ui, |ui| {
        ui.visuals_mut().extreme_bg_color = LEAD;
        ui.visuals_mut().override_text_color = Some(ink);
        ui.text_edit_singleline(&mut text)
    });
    pn.ui.put(field, write);
    if text != was {
        pn.shared.set_array("text", speech::letters(&text));
        pn.shared.set_array("words", speech::read(&text));
        pn.mem.touched = true;
        pn.set_num("pane", 0.0);
    }
    pn.text(x + 14.0, y + 74.0, 10.5, Al::Left, th.dim, "syllables with - or spaces, a dot is the vowel of the window");

    // One pane for every syllable.
    let t = table(pn);
    let count = (t[0] as usize).min(SYLLABLES);
    let (px, pw) = (x + 362.0, 470.0);
    let step = (pw / count.max(1) as f32).min(58.0);
    let now = pn.probe(4) as usize;
    let sings = pn.pick_of(STEP) > 0;
    let sound = pn.probe(2) > 0.0002;
    for k in 0..count {
        let s = speech::take(&t, k);
        let bx = px + k as f32 * step;
        let hit = pn.touch(("pane", k), pn.rect(bx, y + 8.0, step, h - 16.0), Sense::click());
        if hit.clicked() {
            let same = pn.num("pane") as usize == k + 1;
            pn.set_num("pane", if same { 0.0 } else { k as f32 + 1.0 });
        }
        let vowel = speech::phone(s[3]).kind;
        let c = match vowel {
            speech::Kind::Vowel(vx, vy, _) if s[3] > 0 => color_of(vx, vy),
            speech::Kind::Vowel(..) => color_of(pn.v(TONGUE), pn.v(JAW)),
            speech::Kind::Consonant(_) => rgb(0x8a8494),
        };
        let lit = sings && sound && now == k;
        let open = pn.num("pane") as usize == k + 1;
        arch(pn, bx + 1.0, y + 8.0, step - 2.0, h - 16.0, 16.0, if open { CANDLE } else { between(STONE, rgb(0x6b6275), 0.4) });
        arch(pn, bx + 2.5, y + 10.0, step - 5.0, h - 19.5, 15.0, LEAD);
        arch(
            pn,
            bx + 3.5,
            y + 11.5,
            step - 7.0,
            h - 22.0,
            14.5,
            if lit {
                between(c, rgb(0xffffff), 0.38)
            } else {
                between(
                    LEAD,
                    c,
                    if !sings {
                        0.18
                    } else if hit.hovered() {
                        0.62
                    } else {
                        0.42
                    },
                )
            },
        );
        if lit {
            pn.glow(bx + step * 0.5, y + h * 0.5, 34.0, clear(c, 0.5));
        }
        let name = speech::write(&s);
        let size = if name.len() > 5 {
            9.5
        } else if step < 34.0 {
            11.0
        } else {
            14.0
        };
        pn.write(Face::Serif, bx + step * 0.5, y + h * 0.54, size, Al::Mid, if lit { LEAD } else { rgb(0xfff4dc) }, &name);
    }
    if count == 0 {
        pn.text(px, y + h * 0.5, 12.0, Al::Left, th.dim, "Nothing to sing yet: type \"glo-ri-a\" on the left.");
    }
    pn.pick(STEP, x + 852.0, y + 30.0, 118.0);
    for (p, dx) in [(AGAIN, 1004.0), (SPEAK, 1064.0), (HASTE, 1118.0)] {
        pn.knob(p, x + dx, y + 36.0, 16.0);
    }
}

/// All sounds of speech, to put together the syllable that was clicked.
fn palette(pn: &mut Panel) {
    let open = pn.num("pane") as usize;
    if open == 0 {
        return;
    }
    let mut t = table(pn);
    let k = open - 1;
    if k >= t[0] as usize {
        pn.set_num("pane", 0.0);
        return;
    }
    let (x, y, w, h) = (300.0, 196.0, 620.0, 188.0);
    // Nothing behind it may be touched.
    let _ = pn.touch("palette", pn.rect(x, y, w, h), Sense::click_and_drag());
    pn.fill(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 5.0, CANDLE);
    pn.fill(x, y, w, h, 4.0, rgb(0x1c1924));
    let mut s = speech::take(&t, k);
    let slot = (pn.num("slot") as usize).min(PARTS - 1);
    let names = ["before", "before", "before", "vowel", "turns to", "after", "after", "after"];
    pn.title(x + 14.0, y + 17.0, 14.0, Al::Left, CANDLE, &format!("Syllable {open}"));
    let sw = 56.0;
    for (j, name) in names.iter().enumerate() {
        let bx = x + 112.0 + j as f32 * (sw + 3.0);
        let hit = pn.touch(("slot", j), pn.rect(bx, y + 6.0, sw, 36.0), Sense::click());
        if hit.clicked() {
            pn.set_num("slot", j as f32);
        }
        pn.fill(bx, y + 6.0, sw, 36.0, 2.0, if j == slot { between(LEAD, CANDLE, 0.45) } else { LEAD });
        pn.write(
            Face::Serif,
            bx + sw * 0.5,
            y + 18.0,
            14.0,
            Al::Mid,
            pn.th.ink,
            if s[j] == 0 { if j == 3 { "window" } else { "-" } } else { speech::phone(s[j]).name },
        );
        pn.write(Face::Light, bx + sw * 0.5, y + 34.0, 9.5, Al::Mid, pn.th.dim, name);
    }
    let vowels = slot == 3 || slot == 4;
    let list: Vec<usize> = std::iter::once(0)
        .chain(if vowels { 1..CONSONANTS } else { CONSONANTS..PHONES.len() })
        .chain(if slot == 3 { 15..18 } else { 0..0 })
        .collect();
    let cols = 9;
    let (cw, ch) = ((w - 24.0) / cols as f32, 42.0);
    let mut chosen = None;
    for (n, id) in list.into_iter().enumerate() {
        let (bx, by) = (x + 12.0 + (n % cols) as f32 * cw, y + 52.0 + (n / cols) as f32 * (ch + 2.0));
        let hit = pn.touch(("phone", id), pn.rect(bx, by, cw - 3.0, ch), Sense::click());
        let c = match PHONES[id].kind {
            speech::Kind::Vowel(vx, vy, _) if id > 0 => color_of(vx, vy),
            _ => rgb(0x5a5466),
        };
        let on = s[slot] as usize == id;
        pn.fill(
            bx,
            by,
            cw - 3.0,
            ch,
            2.0,
            if on { between(c, rgb(0xffffff), 0.2) } else { between(LEAD, c, if hit.hovered() { 0.75 } else { 0.45 }) },
        );
        let (name, example) = if id == 0 {
            (if slot == 3 { "window" } else { "-" }, if slot == 3 { "vowel pad" } else { "nothing" })
        } else {
            (PHONES[id].name, PHONES[id].example)
        };
        pn.write(Face::Serif, bx + cw * 0.5 - 1.5, by + 15.0, 15.0, Al::Mid, rgb(0xfff8e8), name);
        pn.write(Face::Light, bx + cw * 0.5 - 1.5, by + 32.0, 9.5, Al::Mid, clear(rgb(0xffffff), 0.7), example);
        if hit.clicked() {
            chosen = Some(id as u8);
        }
    }
    if let Some(id) = chosen {
        s[slot] = id;
        for (j, id) in s.iter().enumerate() {
            t[1 + k * PARTS + j] = *id as f32;
        }
        let text: Vec<String> = (0..t[0] as usize).map(|n| speech::write(&speech::take(&t, n))).collect();
        pn.shared.set_array("words", t);
        pn.shared.set_array("text", speech::letters(&text.join("-")));
        pn.mem.touched = true;
    }
    if pn.button("Done", x + w - 60.0, y + 8.0, 50.0, 24.0, true) {
        pn.set_num("pane", 0.0);
    }
}

fn strip(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.fill(x, y, w, h, 3.0, th.panel);
    pn.pick(GROUP, x + 14.0, y + 22.0, 126.0);
    let group = pn.pick_of(GROUP);
    if group < 2 {
        pn.pick(KIND, x + 14.0, y + 65.0, 126.0);
    } else {
        pn.text(x + 14.0, y + 57.0, 11.0, Al::Left, th.dim, "Voices");
        pn.text(
            x + 14.0,
            y + 74.0,
            11.5,
            Al::Left,
            th.ink,
            [
                "",
                "",
                "high and low women",
                "tenors and basses",
                "all five voices",
                "boys, four men's voices",
                "girls and boys",
                "one of each",
            ][group.min(GROUPS.len() - 1)],
        );
    }
    pn.knobs(&[SINGERS as usize], x + 178.0, y + 34.0, 20.0, 60.0);
    pn.switch(DIVISI, x + 224.0, y + 24.0);
    pn.pick(VOICES_, x + 224.0, y + 65.0, 146.0);
    pn.pick(FROM_, x + 392.0, y + 22.0, 140.0);
    pn.pick(PEDAL, x + 392.0, y + 65.0, 140.0);
    pn.knobs(&[DYNAMICS as usize, RANGE as usize, FEELING as usize, WHEEL as usize, LEVEL as usize], x + 588.0, y + 36.0, 21.0, 76.0);
    pn.pick(SWITCH, x + 952.0, y + 22.0, 180.0);
    let last = if group < 2 { NAMES[pn.pick_of(KIND).min(NAMES.len() - 1)] } else { GROUPS[group] };
    pn.write(Face::Serif, x + 1132.0, y + 74.0, 17.0, Al::Right, CANDLE, last);
}

fn keys(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (low, high) = (21u8, 108u8);
    pn.keys(x, y, w, h, low, high);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let white = |k: u8| (low..k).filter(|j| !black(*j)).count() as f32;
    let step = w / white(high + 1);
    let middle = |k: u8| x + white(k) * step + if black(k) { 0.0 } else { step / 2.0 };
    let (all, n) = parts(pn.pick_of(GROUP), pn.pick_of(KIND));
    // Who sings where.
    for j in 0..n {
        let k = &KINDS[all[j].kind];
        let (a, b) = if n == 1 { (k.low, k.top) } else { (all[j].keys.0.max(k.low), all[j].keys.1.min(k.top)) };
        let (a, b) = (middle(a.max(low)) - step * 0.45, middle(b.min(high)) + step * 0.45);
        pn.fill(a, y - 8.0 + 3.0 * (j % 2) as f32, b - a, 2.5, 1.0, GLASS[j % 5]);
    }
    if let Some(base) = switch_base(pn.pick_of(SWITCH)) {
        for (k, name) in SIGNS.iter().enumerate() {
            let key = base + k as u8;
            if key < low || key > high {
                continue;
            }
            pn.fill(middle(key) - 4.0, y + 3.0, 8.0, 8.0, 2.0, GLASS[k % 5]);
            pn.write(
                Face::Light,
                middle(key),
                y + if black(key) { 18.0 } else { h * 0.66 },
                8.5,
                Al::Mid,
                if black(key) { rgb(0xffffff) } else { LEAD },
                name,
            );
        }
    }
}

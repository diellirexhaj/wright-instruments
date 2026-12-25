//! The face of Phasewright: a living room of the seventies. Curved stripes run through the
//! window, and on the record in the middle turns what the machines do to the sound: around it the
//! frequencies, from the rim to the middle the last seconds.

use super::P::*;
use super::machine::{BUILDS, Sort};
use super::styles::{PLACES, STYLES, Style};
use super::*;
use crate::curve::{BANKS, LIBRARY};
use crate::editor::{self, Look};

const BROWN: Color32 = rgb(0x24100c);
const CREAM: Color32 = rgb(0xfbe9c6);
const ORANGE: Color32 = rgb(0xf2772c);
const MUSTARD: Color32 = rgb(0xf2b33d);
const PLUM: Color32 = rgb(0x8c2f6b);
const TEAL: Color32 = rgb(0x2f9c92);
const RED: Color32 = rgb(0xc93a26);
const PAIR: [Color32; 2] = [ORANGE, TEAL];

pub fn draw(pn: &mut Panel) {
    wall(pn);
    unit(pn, 0, 14.0, 12.0);
    unit(pn, 1, 882.0, 12.0);
    record(pn, 590.0, 206.0, 192.0);
    ways(pn, 316.0, 406.0, 548.0);
    sweep(pn, 0, 14.0, 452.0, 372.0);
    sweep(pn, 1, 794.0, 452.0, 372.0);
    all(pn, 402.0, 452.0, 376.0);
}

/// Stripes that come from the left, turn once and leave to the right.
fn wall(pn: &Panel) {
    pn.fill(0.0, 0.0, 1180.0, 690.0, 0.0, rgb(0x3a1a12));
    let colours = [rgb(0x5d2417), RED, ORANGE, MUSTARD, rgb(0xe9d2a0), rgb(0x5d2417)];
    let w = 26.0;
    for (k, c) in colours.into_iter().enumerate() {
        let o = k as f32 * w;
        let r = 150.0 + o;
        let c = between(rgb(0x3a1a12), c, 0.55);
        let mut way = vec![(-20.0, 640.0 - o)];
        // A quarter up, half a round over the record, and out again.
        for i in 0..=40 {
            let a = std::f32::consts::PI * (0.5 - 0.5 * i as f32 / 40.0);
            way.push((180.0 + (r - 20.0) * a.cos(), 640.0 - o - (r - 20.0) + (r - 20.0) * a.sin()));
        }
        way.push((180.0 + r - 20.0, 230.0));
        for i in 0..=60 {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 60.0);
            let big = 590.0 - 180.0 - r + 20.0;
            way.push((590.0 + big * a.cos(), 230.0 + big * a.sin()));
        }
        way.push((590.0 + 590.0 - 180.0 - r + 20.0, 700.0));
        pn.path(&way, w + 1.0, c);
    }
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 3.0, y + 5.0, w, h, 26.0, clear(Color32::BLACK, 0.35));
    pn.fill(x, y, w, h, 26.0, rgb(0x4a2116));
    pn.frame(x + 4.0, y + 4.0, w - 8.0, h - 8.0, 22.0, 1.5, rgb(0x7a4026));
}

/// A round button like a sticker.
fn dot(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool, color: Color32) -> bool {
    let r = pn.touch(("dot", name, x as i32, y as i32), pn.rect(x, y, w, h), Sense::click());
    let base = if lit {
        color
    } else if r.hovered() {
        rgb(0x7a4026)
    } else {
        rgb(0x5f2d1c)
    };
    pn.fill(x, y, w, h, h / 2.0, base);
    let ink = if lit && light(color) > 0.45 { BROWN } else { CREAM };
    pn.text(x + w / 2.0, y + h / 2.0, 11.0, Al::Mid, ink, name);
    r.clicked()
}

const SORTS: [(Sort, &str); 3] = [(Sort::Phaser, "Phasers"), (Sort::Flanger, "Flangers"), (Sort::Chorus, "Choruses")];
/// Which of the three is looked through, one more than its number, and for which machine.
const TAB: [&str; 2] = ["tab a", "tab b"];
const TAB_OF: [&str; 2] = ["tab of a", "tab of b"];

/// The style that a unit is set to, if nothing was moved since.
fn style_of(pn: &Panel, base: usize) -> Option<usize> {
    let set: [f32; 9] = std::array::from_fn(|k| pn.v(base + PLACES[k]));
    let kind = pn.pick_of(base + 1);
    STYLES.iter().position(|s| s.kind == kind && s.set.iter().zip(&set).all(|(a, b)| (a - b).abs() < 2e-3))
}

fn take(pn: &mut Panel, base: usize, s: &Style) {
    pn.set(base + 1, s.kind as f32);
    for (k, x) in PLACES.into_iter().zip(s.set) {
        pn.set(base + k, x);
    }
}

/// The name of the style between two arrows, and under it everything that can be chosen: the
/// machines, or the list of styles.
fn choose(pn: &mut Panel, j: usize, x: f32, y: f32, w: f32, bottom: f32, color: Color32) -> bool {
    let base = UNITS[j] as usize;
    let kind = pn.pick_of(base + 1).min(KINDS.len() - 1);
    let style = style_of(pn, base);
    let mut open = pn.num("styles") as usize == j + 1;
    // The name.
    pn.fill(x, y, w, 22.0, 11.0, BROWN);
    for (sign, step, ax) in [("<", STYLES.len() - 1, x), (">", 1, x + w - 26.0)] {
        let r = pn.touch(("style", sign, j), pn.rect(ax, y, 26.0, 22.0), Sense::click());
        let c = if r.hovered() { CREAM } else { color };
        let (px, d) = (ax + 13.0, if sign == "<" { 3.0 } else { -3.0 });
        pn.path(&[(px + d, y + 6.5), (px - d, y + 11.0), (px + d, y + 15.5)], 1.8, c);
        if r.clicked() {
            // Without a style, the first one of this machine.
            let at = style.map_or_else(|| STYLES.iter().position(|s| s.kind == kind).unwrap_or(0), |s| (s + step) % STYLES.len());
            take(pn, base, &STYLES[at]);
        }
    }
    let r = pn.touch(("styles", j), pn.rect(x + 28.0, y, w - 56.0, 22.0), Sense::click());
    let name = match (open, style) {
        (true, _) => "Close the list",
        (_, Some(s)) => STYLES[s].name,
        _ => "Styles",
    };
    pn.text(x + w / 2.0, y + 11.0, 12.0, Al::Mid, if r.hovered() || open { color } else { CREAM }, name);
    if r.clicked() {
        open = !open;
        pn.set_num("styles", if open { (j + 1) as f32 } else { 0.0 });
    }
    // The three sorts.
    let own = SORTS.iter().position(|s| s.0 == BUILDS[kind].sort).unwrap_or(0);
    let mut tab = own;
    if pn.num(TAB_OF[j]) as usize == kind + 1 {
        tab = (pn.num(TAB[j]) as usize).saturating_sub(1).min(2);
    }
    let tw = (w + 4.0) / 3.0;
    let ty = y + 28.0;
    for (k, (_, name)) in SORTS.into_iter().enumerate() {
        let tx = x + k as f32 * tw;
        let r = pn.touch(("sort", j, k), pn.rect(tx, ty, tw - 4.0, 18.0), Sense::click());
        let c = if k == tab || r.hovered() { CREAM } else { rgb(0xd9a878) };
        pn.text(tx + (tw - 4.0) / 2.0, ty + 8.0, 11.5, Al::Mid, c, name);
        pn.fill(tx, ty + 17.0, tw - 4.0, 2.0, 1.0, if k == tab { color } else { rgb(0x5f2d1c) });
        if k == own {
            pn.circle(tx + 5.0, ty + 8.0, 2.5, color);
        }
        if r.clicked() {
            pn.set_num(TAB[j], (k + 1) as f32);
            pn.set_num(TAB_OF[j], (kind + 1) as f32);
        }
    }
    let top = ty + 25.0;
    if open {
        let all: Vec<usize> = (0..STYLES.len()).filter(|s| BUILDS[STYLES[*s].kind].sort == SORTS[tab].0).collect();
        let rows = all.len().div_ceil(2).max(12);
        let (cw, ch) = ((w + 4.0) / 2.0, (bottom - top) / rows as f32);
        for (i, s) in all.into_iter().enumerate() {
            let (cx, cy) = (x + (i / rows) as f32 * cw, top + (i % rows) as f32 * ch);
            let r = pn.touch(("take", j, s), pn.rect(cx, cy, cw - 4.0, ch - 1.0), Sense::click());
            let lit = style == Some(s);
            if lit || r.hovered() {
                pn.fill(cx, cy, cw - 4.0, ch - 1.0, 7.0, if lit { color } else { rgb(0x7a4026) });
            }
            let ink = if lit && light(color) > 0.45 { BROWN } else { CREAM };
            pn.text(cx + 8.0, cy + ch / 2.0 - 0.5, 11.0, Al::Left, ink, STYLES[s].name);
            if r.clicked() {
                take(pn, base, &STYLES[s]);
            }
            r.on_hover_text(KINDS[STYLES[s].kind]);
        }
        return true;
    }
    let bw = (w + 4.0) / 4.0;
    for (i, k) in (0..KINDS.len()).filter(|k| BUILDS[*k].sort == SORTS[tab].0).enumerate() {
        let (bx, by) = (x + (i % 4) as f32 * bw, top + (i / 4) as f32 * 23.0);
        if dot(pn, BUILDS[k].short, bx, by, bw - 4.0, 20.0, k == kind, color) {
            pn.set(base + 1, k as f32);
        }
        pn.touch(("tip", j, k), pn.rect(bx, by, bw - 4.0, 20.0), Sense::hover()).on_hover_text(BUILDS[k].tip);
    }
    pn.text(x + w / 2.0, top + 4.0 * 23.0 + 7.0, 10.5, Al::Mid, rgb(0xd9a878), BUILDS[kind].tip);
    false
}

fn unit(pn: &mut Panel, j: usize, x: f32, y: f32) {
    let (w, h) = (284.0, 424.0);
    let base = UNITS[j] as usize;
    let color = PAIR[j];
    card(pn, x, y, w, h);
    let on = pn.on(base);
    pn.circle(x + 34.0, y + 32.0, 17.0, if on { color } else { rgb(0x7a4026) });
    pn.title(x + 34.0, y + 32.0, 20.0, Al::Mid, if on { Color32::WHITE } else { rgb(0xb98a62) }, ["A", "B"][j]);
    let kind = pn.pick_of(base + 1).min(KINDS.len() - 1);
    pn.title(x + 60.0, y + 32.0, 18.0, Al::Left, if on { CREAM } else { rgb(0xb98a62) }, KINDS[kind]);
    if dot(pn, if on { "on" } else { "off" }, x + w - 58.0, y + 22.0, 42.0, 20.0, on, color) {
        pn.set_norm(base, !on as u8 as f32);
    }
    if choose(pn, j, x + 16.0, y + 56.0, w - 32.0, y + h - 14.0, color) {
        return;
    }
    let ky = y + 262.0;
    pn.knob_as(Knob::Plastic, color, base + 3, x + 52.0, ky, 25.0);
    pn.knob_as(Knob::Plastic, color, base + 4, x + 118.0, ky, 25.0);
    pn.knob_as(Knob::Plastic, color, base + 5, x + 184.0, ky, 25.0);
    pn.knob_as(Knob::Plastic, color, base + 9, x + 242.0, ky + 4.0, 19.0);
    let small = ky + 74.0;
    if machine::has_stages(kind) {
        pn.knob_as(Knob::Plastic, MUSTARD, base + 2, x + 38.0, small, 14.0);
    } else {
        let (word, text) = machine::told(kind, pn.v(base + 3));
        pn.text(x + 38.0, small - 6.0, 10.0, Al::Mid, rgb(0xd9a878), word);
        pn.text(x + 38.0, small + 8.0, 11.5, Al::Mid, CREAM, &text);
    }
    for (k, p) in [6usize, 7, 8, 12].into_iter().enumerate() {
        pn.knob_as(Knob::Plastic, MUSTARD, base + p, x + 90.0 + 52.0 * k as f32, small, 14.0);
    }
    let by = y + h - 32.0;
    pn.pick_bare(base + 11, x + 18.0, by - 2.0, 122.0);
    let turned = pn.on(base + 10);
    let word = match machine::is_endless(kind) {
        true if machine::voices(kind) == 2 => "Sides swapped",
        true => "Falling",
        false => "Turned round",
    };
    if dot(pn, word, x + 150.0, by - 1.0, 116.0, 20.0, turned, PLUM) {
        pn.set_norm(base + 10, !turned as u8 as f32);
    }
}

fn blend_of(pn: &Panel, j: usize, rate: f32) -> (usize, usize, Blend, bool) {
    let base = UNITS[j] as usize;
    let kind = pn.pick_of(base + 1).min(KINDS.len() - 1);
    let g = |k: usize| pn.v(base + k);
    let turned = pn.on(base + 10) && !is_endless(kind);
    (kind, (g(2) as usize / 2 * 2).clamp(2, 24), Blend::new(kind, g(5), g(6), g(7), g(8), g(9), turned, rate), pn.on(base))
}

/// Colour of a gain: dark holes, warm middle, light peaks.
fn heat(g: f32) -> Color32 {
    let t = (g / 1.5).clamp(0.0, 1.0);
    let stops = [(0.0, BROWN), (0.22, rgb(0x5a1d4c)), (0.45, RED), (0.64, ORANGE), (0.82, MUSTARD), (1.0, CREAM)];
    for w in stops.windows(2) {
        if t <= w[1].0 {
            return between(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    CREAM
}

/// Around: 30 Hz at the bottom to 16 kHz at the top, left ear on the left. Inwards: the past.
fn record(pn: &mut Panel, cx: f32, cy: f32, r: f32) {
    const N: usize = 56;
    pn.circle(cx + 4.0, cy + 7.0, r + 13.0, clear(Color32::BLACK, 0.35));
    pn.circle(cx, cy, r + 12.0, rgb(0x5d2417));
    pn.circle(cx, cy, r + 8.0, MUSTARD);
    pn.circle(cx, cy, r + 4.0, BROWN);
    let rate = pn.probe(SHOW_RATE);
    let inner = 40.0;
    let on = pn.on(A_ON) || pn.on(B_ON);
    if rate > 1000.0 && on {
        let units = [blend_of(pn, 0, rate), blend_of(pn, 1, rate)];
        let route = pn.pick_of(ROUTE);
        let newest = pn.probe(SHOW_NEWEST) as usize;
        let part = pn.probe(SHOW_BETWEEN).clamp(0.0, 1.0);
        let step = (r - inner) / (RINGS as f32 - 1.0);
        let turn = |k: usize, side: usize| {
            // From the bottom up along each side.
            let t = 0.5 * k as f32 / N as f32;
            std::f32::consts::TAU * if side == 0 { 0.25 + t } else { 0.25 - t }
        };
        let edge: Vec<Vec<(f32, f32)>> = (0..2).map(|s| (0..=N).map(|k| (turn(k, s).cos(), turn(k, s).sin())).collect()).collect();
        for ring in 0..RINGS {
            let at = SHOW_RINGS + (newest + RINGS - ring) % RINGS * RING;
            let from = if ring == 0 { SHOW_MOVES } else { at };
            let (o, i) = (r - step * (ring as f32 - 1.0 + part), r - step * (ring as f32 + part));
            let (o, i) = (o.clamp(inner, r), (i - 0.7).clamp(inner - 0.7, r));
            // The seventh number is never 0 once something was heard.
            if o - i < 0.8 || pn.probe(from + 6) == 0.0 {
                continue;
            }
            let fade = 1.0 - 0.45 * ring as f32 / RINGS as f32;
            for side in 0..2 {
                let mut gains = [1f32; 2];
                let mut moves = [[0f32; 8]; 2];
                let mut turns = [0f32; 2];
                for j in 0..2 {
                    for (m, x) in moves[j].iter_mut().enumerate() {
                        *x = pn.probe(from + 18 * j + 8 * side + m);
                    }
                    turns[j] = pn.probe(from + 18 * j + 16 + side);
                }
                let mut mesh: Vec<Color32> = Vec::with_capacity(N);
                for k in 0..N {
                    let f = 30.0 * (16_000.0f32 / 30.0).powf((k as f32 + 0.5) / N as f32);
                    for j in 0..2 {
                        let (kind, stages, blend, live) = &units[j];
                        gains[j] = if *live { machine::response(*kind, side, *stages, &moves[j], blend, turns[j], f, rate) } else { 1.0 };
                    }
                    let g = match route {
                        0 => gains[0] * gains[1],
                        1 if units[0].3 && units[1].3 => 0.5 * (gains[0] + gains[1]),
                        1 => gains[0] * gains[1],
                        2 | 3 => gains[side],
                        _ => 1.0,
                    };
                    mesh.push(between(BROWN, heat(g), fade));
                }
                for (k, c) in mesh.into_iter().enumerate() {
                    let (a, b) = (edge[side][k], edge[side][k + 1]);
                    // A little over the edge, so that no line shows between two pieces.
                    let b = (b.0 + (b.0 - a.0) * 0.3, b.1 + (b.1 - a.1) * 0.3);
                    pn.shape(
                        &[
                            (cx + a.0 * o, cy + a.1 * o),
                            (cx + b.0 * o, cy + b.1 * o),
                            (cx + b.0 * i, cy + b.1 * i),
                            (cx + a.0 * i, cy + a.1 * i),
                        ],
                        c,
                    );
                }
            }
        }
    }
    for (f, name) in [(100.0f32, "100"), (1000.0, "1k"), (5000.0, "5k")] {
        let t = 0.5 * (f / 30.0).ln() / (16_000.0f32 / 30.0).ln();
        for s in [-1.0f32, 1.0] {
            let a = std::f32::consts::TAU * (0.25 + t * s);
            let (px, py) = (cx + a.cos() * (r + 24.0), cy + a.sin() * (r + 24.0));
            pn.text(px, py, 10.0, Al::Mid, CREAM, name);
        }
    }
    // The label of the record.
    pn.circle(cx, cy, inner, ORANGE);
    pn.ring(cx, cy, inner - 5.0, 1.5, CREAM);
    pn.title(cx, cy - 14.0, 12.0, Al::Mid, BROWN, "L      R");
    let hold = pn.on(HOLD);
    let hit = pn.touch("record", pn.rect(cx - inner, cy - inner, inner * 2.0, inner * 2.0), Sense::click());
    if hit.clicked() {
        pn.set_norm(HOLD as usize, !hold as u8 as f32);
    }
    pn.text(cx, cy + 16.0, 10.5, Al::Mid, BROWN, if hold { "held" } else { "hold" });
    pn.circle(cx, cy, 4.5, BROWN);
    hit.on_hover_text("Stops both sweeps where they are");
}

fn ways(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let now = pn.pick_of(ROUTE);
    let bw = 116.0;
    let from = x + (w - 4.0 * bw - 12.0) / 2.0;
    pn.fill(from - 6.0, y, 4.0 * bw + 24.0, 32.0, 16.0, rgb(0x4a2116));
    for (k, name) in ROUTES.iter().enumerate() {
        if dot(pn, name, from + k as f32 * (bw + 4.0), y + 5.0, bw, 22.0, k == now, MUSTARD) {
            pn.set(ROUTE, k as f32);
        }
    }
}

fn sweep(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32) {
    let h = 226.0;
    card(pn, x, y, w, h);
    let base = SWEEPS[k] as usize;
    let color = [MUSTARD, rgb(0xe86a8a)][k];
    pn.title(x + 22.0, y + 22.0, 16.0, Al::Left, color, ["Sweep 1", "Sweep 2"][k]);
    let shop = pn.num("shop") as usize == k + 1;
    if dot(pn, "Library", x + w - 90.0, y + 12.0, 70.0, 20.0, shop, color) {
        pn.set_num("shop", if shop { 0.0 } else { (k + 1) as f32 });
    }
    let p = editor::load(pn, TABLES[k], &|| at_first(k));
    let mut new = None;
    for (i, (name, bw)) in [("Flip", 44.0), ("Mirror", 56.0), ("Chance", 58.0)].into_iter().enumerate() {
        let bx = x + 106.0 + [0.0, 48.0, 108.0][i];
        if dot(pn, name, bx, y + 12.0, bw, 20.0, false, color) {
            new = Some(match i {
                0 => curve::flipped(&p),
                1 => curve::mirrored(&p),
                _ => curve::chance((pn.time * 5003.0) as u32 ^ 0x91c3, 8),
            });
        }
    }
    if let Some(points) = new {
        editor::save(pn, TABLES[k], &points);
    }
    let (ex, ey, ew, eh) = (x + 16.0, y + 40.0, w - 32.0, 96.0);
    pn.fill(ex, ey, ew, eh, 14.0, BROWN);
    if shop {
        library(pn, k, ex, ey, ew, eh, color);
    } else {
        for i in 1..8 {
            pn.line(
                (ex + 10.0 + (ew - 20.0) * i as f32 / 8.0, ey + 4.0),
                (ex + 10.0 + (ew - 20.0) * i as f32 / 8.0, ey + eh - 4.0),
                1.0,
                clear(CREAM, if i == 4 { 0.16 } else { 0.07 }),
            );
        }
        let look =
            Look { line: color, fill: clear(color, 0.22), point: CREAM, ink: BROWN, width: 2.6, square: false, grid: 16, pencil: false };
        editor::edit(pn, TABLES[k], &|| at_first(k), ex + 10.0, ey + 10.0, ew - 20.0, eh - 20.0, &look);
        let px = ex + 10.0 + (ew - 20.0) * pn.probe(SHOW_PHASE + k);
        pn.line((px, ey + 3.0), (px, ey + eh - 3.0), 1.6, clear(CREAM, 0.85));
    }
    pn.pick(base, x + 20.0, y + 162.0, 86.0);
    pn.pick(base + 2, x + 116.0, y + 162.0, 98.0);
    if pn.pick_of(base) == 0 {
        pn.slider(base + 1, x + 20.0, y + 204.0, 194.0);
    } else {
        pn.text(x + 20.0, y + 200.0, 11.0, Al::Left, rgb(0xd9a878), "in time with the song");
    }
    pn.knob_as(Knob::Plastic, color, base + 3, x + 262.0, y + 172.0, 17.0);
    pn.knob_as(Knob::Plastic, color, base + 4, x + 322.0, y + 172.0, 17.0);
}

fn library(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, h: f32, color: Color32) {
    let bank = (pn.num("bank") as usize).min(BANKS.len() - 1);
    for (b, name) in BANKS.iter().enumerate() {
        let bw = (w - 16.0) / BANKS.len() as f32;
        if dot(pn, name, x + 8.0 + bw * b as f32, y + 5.0, bw - 3.0, 17.0, b == bank, color) {
            pn.set_num("bank", b as f32);
        }
    }
    let all: Vec<_> = LIBRARY.iter().filter(|r| r.bank == BANKS[bank]).collect();
    let cols = 9;
    let rows = all.len().div_ceil(cols).max(2);
    let (cw, ch) = ((w - 14.0) / cols as f32, (h - 28.0) / rows as f32);
    for (i, r) in all.iter().enumerate() {
        let (cx, cy) = (x + 7.0 + (i % cols) as f32 * cw, y + 25.0 + (i / cols) as f32 * ch);
        let points = (r.make)();
        let touch = pn.touch(("ready", k, r.name), pn.rect(cx, cy, cw - 3.0, ch - 3.0), Sense::click());
        pn.fill(cx, cy, cw - 3.0, ch - 3.0, 6.0, if touch.hovered() { rgb(0x7a4026) } else { rgb(0x43190f) });
        editor::show(pn, &points, cx + 5.0, cy + 5.0, cw - 13.0, ch - 13.0, 1.6, color, clear(color, 0.2));
        if touch.clicked() {
            editor::save(pn, TABLES[k], &points);
        }
        touch.on_hover_text(r.name);
    }
}

fn all(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let h = 226.0;
    card(pn, x, y, w, h);
    pn.title(x + 22.0, y + 22.0, 16.0, Al::Left, ORANGE, "Level and all");
    let level = pn.probe(SHOW_LEVEL);
    // A row of bulbs shows the level.
    for k in 0..10 {
        let lit = level * 10.0 > k as f32 + 0.02;
        let c = if k > 7 { RED } else { MUSTARD };
        pn.circle(x + 170.0 + 19.0 * k as f32, y + 22.0, 6.0, if lit { c } else { rgb(0x5f2d1c) });
        if lit {
            pn.circle(x + 168.5 + 19.0 * k as f32, y + 20.5, 1.8, CREAM);
        }
    }
    pn.pick(F_FROM, x + 20.0, y + 60.0, 100.0);
    pn.slider(F_SENSE, x + 20.0, y + 104.0, 100.0);
    for (k, p) in [F_UP, F_DOWN, F_SPEED].into_iter().enumerate() {
        pn.knob(p, x + 160.0 + 74.0 * k as f32, y + 72.0, 18.0);
    }
    pn.line((x + 20.0, y + 126.0), (x + w - 20.0, y + 126.0), 1.0, rgb(0x7a4026));
    for (k, p) in [HAND, KEEP, PUSH].into_iter().enumerate() {
        pn.knob(p, x + 50.0 + 74.0 * k as f32, y + 162.0, if k == 0 { 21.0 } else { 18.0 });
    }
    pn.slider(SENSE, x + 244.0, y + 162.0, 112.0);
    let hit = pn.probe(SHOW_HIT);
    pn.circle(x + 252.0, y + 190.0, 5.0, between(rgb(0x5f2d1c), RED, hit));
    pn.text(x + 264.0, y + 190.0, 10.5, Al::Left, rgb(0xd9a878), "a stroke");
}

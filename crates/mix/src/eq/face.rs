//! The window of the equaliser: one large curve on which everything is dragged. Every band is a
//! lamp on it: its light falls into the field, and the sound below takes its colour where the band
//! changes it.

use super::fit::{bands_for, difference};
use super::{B, BANDS, P, PER, PLACES, Plan, SHAPES, at, cell};
use crate::kit::design::{Chain, Shape};
use crate::kit::hand::{begin, dial, end, fine, hz_of, hz_text, inside, note_name, note_of, slide, weave, wheel};
use crate::kit::scope::{DOTS, dot_hz, hz_at, place, spectrum_of};
use crate::kit::targets::{TARGETS, smooth};
use wright_core::face::light;
use wright_core::face::*;

const W: f32 = 1180.0;
const TOP: f32 = 38.0;
const HIGH: f32 = 402.0;
const LOW: f32 = TOP + HIGH;
const KEYS: f32 = 20.0;

const COLORS: [u32; 8] = [0x5fd0ff, 0xffb454, 0x7ee787, 0xff7b9c, 0xb79bff, 0x4fe0c0, 0xffe066, 0xff8a5c];

fn hue(k: usize) -> Color32 {
    let c = rgb(COLORS[k % 8]);
    // The second and third round is a little different, so that neighbours can be told apart.
    [c, between(c, Color32::WHITE, 0.35), between(c, rgb(0x3050ff), 0.3)][k / 8 % 3]
}

const RANGES: [f32; 4] = [3.0, 6.0, 12.0, 30.0];

struct View {
    range: f32,
    bottom: f32,
    tilt: f32,
}

impl View {
    /// Half the height of the curve.
    fn half(&self) -> f32 {
        (self.bottom - TOP) / 2.0
    }

    fn y(&self, db: f32) -> f32 {
        TOP + self.half() * (1.0 - db / self.range * 0.92)
    }

    fn db(&self, y: f32) -> f32 {
        (1.0 - (y - TOP) / self.half()) * self.range / 0.92
    }

    /// Height of a level in the spectrum.
    fn level(&self, k: usize, db: f32) -> f32 {
        let db = db + self.tilt * (dot_hz(k as f32) / 1000.0).log2();
        self.bottom - ((db + 84.0) / 90.0).clamp(-0.02, 1.05) * (self.bottom - TOP)
    }
}

/// A band is there if it is on, or if somebody has set it and turned it off.
fn exists(pn: &Panel, k: usize) -> bool {
    pn.on(at(k, B::ON)) || pn.v(at(k, B::GAIN)).abs() > 0.01 || pn.v(at(k, B::SHAPE)) != 0.0 || (pn.v(at(k, B::FREQ)) - 1000.0).abs() > 0.5
}

fn reset(pn: &mut Panel, k: usize) {
    for i in at(k, B::ON)..at(k, B::ON) + PER {
        let start = pn.defs[i].default();
        if (pn.v(i) - start).abs() > 1e-6 {
            pn.set(i, start);
        }
    }
}

fn plan(pn: &Panel, k: usize) -> Plan {
    Plan::read(k, |i| pn.v(i))
}

fn put(pn: &mut Panel, k: usize, p: &Plan) {
    reset(pn, k);
    for (b, v) in [
        (B::SHAPE, p.shape as usize as f32),
        (B::FREQ, p.freq),
        (B::GAIN, p.gain),
        (B::Q, p.q),
        (B::SLOPE, p.slope as f32 - 1.0),
        (B::PLACE, p.place as f32),
        (B::ON, 1.0),
    ] {
        pn.set(at(k, b), v);
    }
}

fn free(pn: &Panel) -> Option<usize> {
    (0..BANDS).find(|k| !exists(pn, *k))
}

/// The bands that are marked, one bit for each.
fn chosen(pn: &Panel) -> u32 {
    pn.num("chosen") as u32
}

/// `band` is the number of the band whose settings are shown, from 1.
fn choose(pn: &mut Panel, k: usize, more: bool) {
    let mask = if more { chosen(pn) ^ (1 << k) } else { 1 << k };
    pn.set_num("chosen", mask as f32);
    if mask & (1 << k) != 0 {
        pn.set_num("band", k as f32 + 1.0);
    }
}

/// How high the point of a band lies, in dB of the curve.
fn height(p: &Plan, range: f32) -> f32 {
    match p.shape {
        Shape::Bell | Shape::TiltShelf | Shape::FlatTilt => p.gain,
        Shape::LowShelf | Shape::HighShelf => p.gain * 0.5,
        Shape::LowCut | Shape::HighCut => (20.0 * p.q.log10()).clamp(-range * 0.9, range * 0.9),
        _ => range * 0.8 * (p.q.ln() / 40f32.ln()),
    }
}

/// The other way round: gain or Q for a height.
fn from_height(shape: Shape, db: f32, range: f32) -> f32 {
    match shape {
        Shape::Bell | Shape::TiltShelf | Shape::FlatTilt => db.clamp(-30.0, 30.0),
        Shape::LowShelf | Shape::HighShelf => (db * 2.0).clamp(-30.0, 30.0),
        Shape::LowCut | Shape::HighCut => 10f32.powf(db / 20.0).clamp(0.1, 10.0),
        _ => (db / (range * 0.8) * 40f32.ln()).exp().clamp(0.05, 40.0),
    }
}

pub fn draw(pn: &mut Panel) {
    if pn.num("band") == 0.0
        && let Some(k) = (0..BANDS).find(|k| pn.on(at(*k, B::ON)))
    {
        choose(pn, k, false);
    }
    let v = View {
        range: RANGES[pn.pick_of(P::RANGE).min(3)],
        bottom: if pn.on(P::KEYS) { LOW - KEYS } else { LOW },
        tilt: [0.0, 3.0, 4.5, 6.0][pn.pick_of(P::TILT).min(3)],
    };
    strip(pn);
    graph(pn, &v);
    if pn.on(P::KEYS) {
        keys(pn);
    }
    if pn.num("panel") == 1.0 {
        matching(pn);
    } else {
        band(pn);
    }
    foot(pn);
}

/// Name with a coloured lamp that turns something in the display on or off.
fn lamp(pn: &mut Panel, p: P, x: f32, color: Color32, name: &str) -> f32 {
    let w = 24.0 + name.len() as f32 * 6.0;
    let r = pn.touch(("lamp", p as usize), pn.rect(x, 8.0, w, 22.0), Sense::click());
    if r.clicked() {
        let on = pn.on(p);
        pn.set(p, !on as u8 as f32);
    }
    let on = pn.on(p);
    let th = pn.th;
    pn.circle(x + 7.0, 19.0, 4.0, if on { color } else { th.line });
    if on {
        pn.glow(x + 7.0, 19.0, 10.0, clear(color, 0.35));
    }
    pn.text(x + 17.0, 19.0, 11.5, Al::Left, if on || r.hovered() { th.ink } else { th.dim }, name);
    x + w
}

fn strip(pn: &mut Panel) {
    let th = pn.th;
    let mut x = 14.0;
    for (p, c, name) in [
        (P::SHOW_IN, rgb(0x6d7f99), "Before"),
        (P::SHOW_OUT, th.accent, "After"),
        (P::SHOW_SIDE, th.second, "Second input"),
        (P::COLLIDE, rgb(0xff4d5e), "Collisions"),
        (P::KEYS, rgb(0xd8dee8), "Keys"),
    ] {
        x = lamp(pn, p, x, c, name) + 8.0;
    }
    pn.pick_bare(P::SPEED, 452.0, 8.0, 86.0);
    pn.pick_bare(P::TILT, 546.0, 8.0, 104.0);
    pn.pick_bare(P::RANGE, 658.0, 8.0, 74.0);
    let tool = pn.num("tool");
    for (k, (name, x, w)) in
        [("Grab", 826.0, 62.0), ("Draw", 892.0, 62.0), ("Freeze", 958.0, 66.0), ("Match", 1028.0, 66.0), ("Clear all", 1098.0, 70.0)]
            .into_iter()
            .enumerate()
    {
        let lit = match k {
            0 | 1 => tool == k as f32 + 1.0,
            2 => pn.num("frozen") == 1.0,
            3 => pn.num("panel") == 1.0,
            _ => false,
        };
        if !pn.button(name, x, 7.0, w, 24.0, lit) {
            continue;
        }
        match k {
            0 | 1 => pn.set_num("tool", if lit { 0.0 } else { k as f32 + 1.0 }),
            2 => {
                pn.set_num("frozen", !lit as u8 as f32);
                let now: Vec<f32> = (0..DOTS).map(|j| pn.probe(cell::OUT + j)).collect();
                let key = pn.ui.scope_id().with("frozen");
                pn.ui.data_mut(|d| d.insert_temp(key, now));
            }
            3 => pn.set_num("panel", !lit as u8 as f32),
            _ => {
                (0..BANDS).for_each(|k| reset(pn, k));
                pn.set_num("chosen", 0.0);
                pn.set_num("band", 0.0);
            }
        }
    }
}

/// The curve of all bands in dB: way 0 is left and middle, way 1 right and sides.
fn total(chains: &[(usize, Chain)], way: usize, f: f64) -> f32 {
    let sum: f64 = chains.iter().filter(|(p, _)| *p == 0 || (*p + 1) % 2 == way).map(|(_, c)| 10.0 * c.power(f).max(1e-12).log10()).sum();
    sum as f32
}

/// What the mouse does on the free area.
struct Page {
    at: Option<(f32, f32)>,
    delta: (f32, f32),
    started: bool,
    dragged: bool,
    stopped: bool,
    clicked: bool,
    double: bool,
    hovered: bool,
}

fn graph(pn: &mut Panel, v: &View) {
    let th = pn.th;
    let bottom = v.bottom;
    // A night sky that is a little brighter around the line of 0 dB.
    light::field(&pn.p, pn.rect(0.0, TOP, W, HIGH), 0.0, 9, 9, |u, y| {
        let near = (-((u - 0.5) * 1.9).powi(2) - ((y - 0.5) * 2.6).powi(2)).exp();
        between(rgb(0x05070b), rgb(0x14202f), near)
    });
    // The page behind everything, for new bands and for drawing.
    let r = pn.touch("page", pn.rect(0.0, TOP, W, bottom - TOP), Sense::click_and_drag());
    let page = Page {
        at: r.hover_pos().or(r.interact_pointer_pos()).map(|q| (q.x - pn.origin.x, q.y - pn.origin.y)),
        delta: (r.drag_delta().x, r.drag_delta().y),
        started: r.drag_started(),
        dragged: r.dragged(),
        stopped: r.drag_stopped(),
        clicked: r.clicked(),
        double: r.double_clicked(),
        hovered: r.hovered(),
    };
    let mut names = Vec::new();
    inside(pn, 0.0, TOP, W, bottom - TOP, |pn| {
        for f in [20.0f32, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 20_000.0] {
            let x = W * place(f);
            pn.line((x, TOP), (x, bottom), 1.0, clear(th.ink, 0.075));
            let name = if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) };
            names.push((x + 4.0, name));
        }
        for f in [30.0f32, 40.0, 60.0, 80.0, 300.0, 400.0, 600.0, 800.0, 3000.0, 4000.0, 6000.0, 8000.0] {
            let x = W * place(f);
            pn.line((x, TOP), (x, bottom), 1.0, clear(th.ink, 0.028));
        }
        let step = v.range / 3.0;
        for k in -3i32..=3 {
            let y = v.y(k as f32 * step);
            pn.line((0.0, y), (W, y), 1.0, clear(th.ink, if k == 0 { 0.2 } else { 0.06 }));
        }
        spectra(pn, v);
        for (x, name) in &names {
            pn.text(*x, bottom - 10.0, 11.0, Al::Left, rgb(0xa9b6c9), name);
        }
    });
    curves(pn, v);
    for k in -3i32..=3 {
        let db = k as f32 * v.range / 3.0;
        let text = if k == 0 { "0 dB".into() } else { format!("{db:+.0}") };
        let w = 8.0 + 6.6 * text.len() as f32;
        pn.fill(W - 4.0 - w, v.y(db) - 17.0, w, 15.0, 3.0, clear(rgb(0x05070b), 0.72));
        pn.text(W - 8.0, v.y(db) - 9.0, 11.0, Al::Right, rgb(0x8fd0f0), &text);
    }
    page_moves(pn, v, &page);
    points(pn, v);
}

fn line_of(v: &View, value: impl Fn(usize) -> f32) -> Vec<(f32, f32)> {
    (0..DOTS).map(|k| (W * k as f32 / (DOTS - 1) as f32, v.level(k, value(k)))).collect()
}

fn under(pn: &Panel, points: &[(f32, f32)], base: f32, color: Color32, strength: f32) {
    let all: Vec<_> = points.iter().map(|(x, y)| pn.at(*x, *y)).collect();
    draw::under(&pn.p, &all, pn.at(0.0, base).y, clear(color, strength), clear(color, strength * 0.12));
}

/// A body of light under a line: bright at its upper edge.
fn body(pn: &Panel, line: &[(f32, f32)], base: f32, color: impl Fn(usize) -> Color32, strength: f32) {
    weave(&pn.p, line.len(), 4, |k, j| {
        let (x, y) = line[k];
        let tall = (base - y).max(0.0);
        let down = [0.0, tall.min(16.0), tall * 0.55 + 8.0_f32.min(tall * 0.4), tall][j];
        (pn.at(x, y + down), clear(color(k), strength * [1.0, 0.62, 0.30, 0.08][j]))
    });
}

/// The colour that every place of the spectrum gets from the bands that change it.
fn colours(pn: &Panel) -> Vec<Color32> {
    const STEP: usize = 6;
    let bands: Vec<(Color32, Chain)> = (0..BANDS)
        .filter(|k| pn.on(at(*k, B::ON)))
        .map(|k| (k, plan(pn, k)))
        .filter(|(_, p)| p.shape != Shape::AllPass)
        .map(|(k, p)| (hue(k), p.chain(pn.probe(cell::DYN + k))))
        .collect();
    let few: Vec<Color32> = (0..DOTS / STEP + 2)
        .map(|k| {
            let f = dot_hz((k * STEP) as f32) as f64;
            bands.iter().fold(rgb(0x3f8fb8), |c, (hue, chain)| {
                let db = 10.0 * chain.power(f).max(1e-6).log10() as f32;
                between(c, *hue, (db.abs() / 5.0).min(0.85))
            })
        })
        .collect();
    (0..DOTS).map(|k| between(few[k / STEP], few[k / STEP + 1], (k % STEP) as f32 / STEP as f32)).collect()
}

fn spectra(pn: &mut Panel, v: &View) {
    let th = pn.th;
    let has_side = pn.probe(cell::SIDE_ON) > 0.5;
    if pn.on(P::SHOW_IN) {
        let l = line_of(v, |k| pn.probe(cell::IN + k));
        body(pn, &l, v.bottom, |_| rgb(0x77879f), 0.42);
        pn.path(&l, 1.0, clear(rgb(0x9fb0c9), 0.65));
    }
    if pn.on(P::SHOW_SIDE) && has_side {
        let l = line_of(v, |k| pn.probe(cell::SIDE + k));
        under(pn, &l, v.bottom, th.second, 0.16);
        pn.path(&l, 1.0, clear(th.second, 0.7));
    }
    if pn.on(P::SHOW_OUT) {
        let l = line_of(v, |k| pn.probe(cell::OUT + k));
        let c = colours(pn);
        body(pn, &l, v.bottom, |k| c[k], 0.50);
        if pn.on(P::SHOW_IN) {
            // What a band has added shines in its colour, what it took is left dark.
            let before = line_of(v, |k| pn.probe(cell::IN + k));
            weave(&pn.p, DOTS, 2, |k, j| {
                let more = before[k].1 - l[k].1;
                let a = if more > 0.0 { (more / 8.0).min(1.0) * 0.75 } else { (-more / 8.0).min(1.0) * 0.55 };
                (
                    pn.at(l[k].0, if j == 0 { l[k].1 } else { before[k].1 }),
                    if more > 0.0 { clear(c[k], a) } else { Color32::from_black_alpha((a * 255.0) as u8) },
                )
            });
        }
        pn.path(&l, 1.6, clear(shade(th.accent, 0.35), 0.85));
    }
    if pn.num("frozen") == 1.0 {
        let key = pn.ui.scope_id().with("frozen");
        if let Some(old) = pn.ui.data(|d| d.get_temp::<Vec<f32>>(key)) {
            let l = line_of(v, |k| old[k]);
            pn.path(&l, 1.2, clear(rgb(0xffffff), 0.5));
        }
    }
    if pn.on(P::COLLIDE) && has_side {
        // Both loud at the same place: they hide each other.
        let tilted = |k: usize, l: f32| l + 4.5 * (dot_hz(k as f32) / 1000.0).log2();
        let both: Vec<f32> = (0..DOTS).map(|k| tilted(k, pn.probe(cell::OUT + k)).min(tilted(k, pn.probe(cell::SIDE + k)))).collect();
        let most = both.iter().copied().fold(-60.0, f32::max);
        for (k, l) in both.iter().enumerate() {
            let t = ((l - most + 14.0) / 14.0).clamp(0.0, 1.0);
            if t > 0.0 {
                let w = W / (DOTS - 1) as f32;
                pn.grad(
                    w * (k as f32 - 0.5),
                    TOP,
                    w + 0.5,
                    v.bottom - TOP,
                    0.0,
                    clear(rgb(0xff4d5e), 0.02),
                    clear(rgb(0xff4d5e), 0.42 * t),
                );
            }
        }
    }
}

fn curves(pn: &mut Panel, v: &View) {
    let th = pn.th;
    let all: Vec<(usize, Plan)> = (0..BANDS).filter(|k| pn.on(at(*k, B::ON))).map(|k| (k, plan(pn, k))).collect();
    let mask = chosen(pn);
    let main = pn.num("band") as usize;
    let hz: Vec<f64> = (0..DOTS * 2 - 1).map(|k| dot_hz(k as f32 / 2.0) as f64).collect();
    let xy = |k: usize, db: f32| (W * k as f32 / (hz.len() - 1) as f32, v.y(db.clamp(-90.0, 60.0)));
    let shape = |c: &Chain| -> Vec<(f32, f32)> {
        hz.iter().enumerate().map(|(i, f)| xy(i, 10.0 * c.power(*f).max(1e-12).log10() as f32)).collect()
    };
    let zero = v.y(0.0);
    let live: Vec<(usize, Chain)> = all.iter().map(|(k, p)| (p.place, p.chain(pn.probe(cell::DYN + k)))).collect();
    let bottom = v.bottom;
    inside(pn, 0.0, TOP, W, bottom - TOP, |pn| {
        for (k, p) in &all {
            let strong = mask & (1 << k) != 0 || main == k + 1;
            let l = shape(&p.chain(0.0));
            if p.shape != Shape::AllPass {
                glow_to(pn, &l, zero, hue(*k), if strong { 0.52 } else { 0.26 });
            }
            if strong {
                pn.path(&l, 1.2, clear(hue(*k), 0.8));
            }
            let range = pn.v(at(*k, B::DYN));
            if range != 0.0 && p.shape.has_gain() {
                let l = shape(&p.chain(range));
                for pair in l.chunks(4) {
                    if let [a, b, ..] = pair {
                        pn.line(*a, *b, 1.2, clear(hue(*k), if strong { 0.95 } else { 0.4 }));
                    }
                }
            }
        }
        // What the spectral bands are doing right now.
        let moved: Vec<f32> = (0..DOTS).map(|k| pn.probe(cell::MOVED + k)).collect();
        if moved.iter().any(|m| m.abs() > 0.05) {
            let l: Vec<_> = moved.iter().enumerate().map(|(k, m)| (W * k as f32 / (DOTS - 1) as f32, v.y(*m))).collect();
            fill_to(pn, &l, zero, clear(rgb(0xffffff), 0.14));
            pn.path(&l, 1.0, clear(rgb(0xffffff), 0.5));
        }
        let split = all.iter().any(|(_, p)| p.place != 0);
        for way in (0..if split { 2 } else { 1 }).rev() {
            let l: Vec<_> = hz.iter().enumerate().map(|(i, f)| xy(i, total(&live, way, *f))).collect();
            let c = if way == 1 { rgb(0xff8fa8) } else { rgb(0xf4f8ff) };
            // It hangs in front of the spectrum and throws a shadow on it.
            weave(&pn.p, l.len() / 2, 3, |k, j| {
                let q = l[2 * k];
                (pn.at(q.0 + 2.0, q.1 + [2.0, 6.0, 11.0][j]), Color32::from_black_alpha([0, 100, 0][j]))
            });
            let line: Vec<_> = l.iter().step_by(2).map(|q| pn.at(q.0, q.1)).collect();
            light::neon(&pn.p, &line, 2.0, 15.0, if way == 1 { c } else { th.accent });
            pn.path(&l, 2.3, c);
        }
    });
}

/// The light of a band: strong at its curve and fading towards the level line, on both sides of it.
fn glow_to(pn: &Panel, points: &[(f32, f32)], base: f32, color: Color32, strength: f32) {
    weave(&pn.p, points.len(), 4, |k, j| {
        let (x, y) = points[k];
        let there = strength * ((y - base).abs() / 10.0).min(1.0);
        (pn.at(x, y + (base - y) * [0.0, 0.22, 0.6, 1.0][j]), clear(color, there * [1.0, 0.62, 0.28, 0.06][j]))
    });
}

/// Fills between a curve and a level line, on both sides of it.
fn fill_to(pn: &Panel, points: &[(f32, f32)], base: f32, color: Color32) {
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a.1 - base).abs() + (b.1 - base).abs() > 0.6 {
            if (a.1 - b.1).abs() < 1.5 {
                let (top, low) = (a.1.min(b.1).min(base), a.1.max(b.1).max(base));
                pn.fill(a.0, top, b.0 - a.0, low - top, 0.0, color);
            } else {
                pn.shape(&[a, b, (b.0, base), (a.0, base)], color);
            }
        }
    }
}

/// The highest point of the spectrum near a place.
fn summit(pn: &Panel, x: f32, from: usize) -> usize {
    let k = (x / W * (DOTS - 1) as f32) as i32;
    let tilted = |k: i32| pn.probe(from + k as usize) + 4.5 * (dot_hz(k as f32) / 1000.0).log2();
    ((k - 7).max(1)..(k + 8).min(DOTS as i32 - 1)).max_by(|a, b| tilted(*a).total_cmp(&tilted(*b))).unwrap_or(1) as usize
}

fn page_moves(pn: &mut Panel, v: &View, page: &Page) {
    let Some((x, y)) = page.at else {
        return;
    };
    let th = pn.th;
    match pn.num("tool") as usize {
        1 => grab(pn, v, page, x),
        2 => sketch(pn, v, page, x, y),
        _ if page.double => {
            let Some(b) = free(pn) else { return };
            let f = hz_at(x / W).clamp(10.0, 30_000.0);
            // The edges want something else than the middle.
            let (shape, slope) = match f {
                f if f < 32.0 => (Shape::LowCut, 4),
                f if f < 75.0 => (Shape::LowShelf, 2),
                f if f > 14_000.0 => (Shape::HighCut, 4),
                f if f > 8500.0 => (Shape::HighShelf, 2),
                _ => (Shape::Bell, 2),
            };
            let gain = if shape.has_gain() { from_height(shape, v.db(y), v.range) } else { 0.0 };
            put(
                pn,
                b,
                &Plan {
                    on: true,
                    shape,
                    freq: f,
                    gain: (gain * 10.0).round() / 10.0,
                    q: if shape == Shape::Bell { 1.0 } else { 0.707 },
                    slope,
                    place: 0,
                },
            );
            choose(pn, b, false);
        }
        _ if page.clicked => pn.set_num("chosen", 0.0),
        _ if page.hovered => {
            let f = hz_at(x / W);
            pn.text(
                14.0,
                TOP + 14.0,
                11.0,
                Al::Left,
                clear(th.dim, 0.95),
                &format!("{}   {}   {:+.1} dB", hz_text(f), note_name(f), v.db(y)),
            );
        }
        _ => {}
    }
}

/// Takes hold of a hill in the spectrum.
fn grab(pn: &mut Panel, v: &View, page: &Page, x: f32) {
    let from = if pn.on(P::SHOW_OUT) { cell::OUT } else { cell::IN };
    let k = summit(pn, x, from);
    let f = dot_hz(k as f32);
    let (px, py) = (W * k as f32 / (DOTS - 1) as f32, v.level(k, pn.probe(from + k)));
    let white = rgb(0xffffff);
    pn.ring(px, py, 7.0, 1.5, white);
    pn.line((px, py + 8.0), (px, v.bottom), 1.0, clear(white, 0.35));
    pn.text(px, py - 16.0, 11.0, Al::Mid, white, &format!("{}  {}", hz_text(f), note_name(f)));
    if (page.started || page.clicked)
        && let Some(b) = free(pn)
    {
        // As wide as the hill: down to 6 dB below its top.
        let top = pn.probe(from + k);
        let wide = (1..24)
            .find(|d| pn.probe(from + (k + d).min(DOTS - 1)) < top - 6.0 && pn.probe(from + k.saturating_sub(*d)) < top - 6.0)
            .unwrap_or(24);
        let octaves = 2.0 * wide as f32 * 11.55 / DOTS as f32;
        put(pn, b, &Plan { on: true, shape: Shape::Bell, freq: f, gain: -3.0, q: (1.41 / octaves).clamp(0.5, 12.0), slope: 2, place: 0 });
        choose(pn, b, false);
        pn.set_num("tool", 0.0);
    }
}

/// The curve is drawn by hand and bands are found for it.
fn sketch(pn: &mut Panel, v: &View, page: &Page, x: f32, y: f32) {
    let key = pn.ui.scope_id().with("sketch");
    let mut line: Vec<f32> = pn.ui.data(|d| d.get_temp(key)).unwrap_or_default();
    if page.started || line.len() != DOTS {
        line = vec![f32::NAN; DOTS];
    }
    let of_dot = |k: usize| W * k as f32 / (DOTS - 1) as f32;
    if page.dragged {
        let (x0, y0) = (x - page.delta.0, y - page.delta.1);
        let (a, b) = (x0.min(x) / W * (DOTS - 1) as f32, x0.max(x) / W * (DOTS - 1) as f32);
        for k in (a.floor().max(0.0) as usize)..=(b.ceil().max(0.0) as usize).min(DOTS - 1) {
            let t = if (x - x0).abs() < 0.5 { 1.0 } else { ((of_dot(k) - x0) / (x - x0)).clamp(0.0, 1.0) };
            line[k] = v.db(y0 + (y - y0) * t);
        }
    }
    let drawn: Vec<_> = line.iter().enumerate().filter(|(_, d)| !d.is_nan()).map(|(k, d)| (of_dot(k), v.y(*d))).collect();
    if drawn.len() > 1 {
        pn.path(&drawn, 3.0, pn.th.second);
    } else {
        pn.text(x, y - 18.0, 11.0, Al::Mid, pn.th.ink, "Draw the curve you want");
    }
    if page.stopped {
        let chains: Vec<(usize, Chain)> =
            (0..BANDS).filter(|k| pn.on(at(*k, B::ON))).map(|k| plan(pn, k)).map(|p| (p.place, p.chain(0.0))).collect();
        let want: Vec<f32> =
            line.iter().enumerate().map(|(k, d)| if d.is_nan() { 0.0 } else { d - total(&chains, 0, dot_hz(k as f32) as f64) }).collect();
        let left = (0..BANDS).filter(|k| !exists(pn, *k)).count();
        for p in bands_for(&smooth(&want, 2), left.min(8)) {
            if let Some(b) = free(pn) {
                put(pn, b, &p);
                choose(pn, b, false);
            }
        }
        line.clear();
        pn.set_num("tool", 0.0);
    }
    pn.ui.data_mut(|d| d.insert_temp(key, line));
}

fn points(pn: &mut Panel, v: &View) {
    let th = pn.th;
    let main = pn.num("band") as usize;
    let mut mask = chosen(pn);
    let all: Vec<usize> = (0..BANDS).filter(|k| exists(pn, *k)).collect();
    if all.is_empty() {
        pn.text(W / 2.0, v.y(0.0) - 22.0, 13.0, Al::Mid, th.dim, "Double-click anywhere to add a band");
    }
    let y_of = |db: f32| v.y(db).clamp(TOP + 9.0, v.bottom - 9.0);
    for &k in &all {
        let p = plan(pn, k);
        let on = pn.on(at(k, B::ON));
        let (x, y) = (W * place(p.freq), y_of(height(&p, v.range)));
        let r = pn.touch(("point", k), pn.rect(x - 13.0, y - 13.0, 26.0, 26.0), Sense::click_and_drag());
        let more = pn.ui.input(|i| i.modifiers.command);
        if r.double_clicked() {
            reset(pn, k);
            pn.set_num("chosen", (mask & !(1 << k)) as f32);
            pn.set_num("band", 0.0);
            continue;
        }
        if r.clicked() || (r.drag_started() && mask & (1 << k) == 0) {
            choose(pn, k, more);
            mask = chosen(pn);
        }
        if r.secondary_clicked() {
            pn.set(at(k, B::ON), !on as u8 as f32);
        }
        // Everything that is marked moves together.
        let group: Vec<usize> = (0..BANDS).filter(|j| *j == k || (mask & (1 << j) != 0 && all.contains(j))).collect();
        let ways: Vec<usize> =
            group.iter().flat_map(|j| [at(*j, B::FREQ), at(*j, if plan(pn, *j).shape.has_gain() { B::GAIN } else { B::Q })]).collect();
        let n = ways.len();
        let key = r.id.with("start");
        if r.drag_started() {
            begin(pn, &ways);
            let from: Vec<f32> = ways.iter().map(|i| pn.v(*i)).chain([0.0, 0.0]).collect();
            pn.ui.data_mut(|d| d.insert_temp(key, from));
        }
        if r.dragged()
            && let Some(mut from) = pn.ui.data(|d| d.get_temp::<Vec<f32>>(key))
            && from.len() == n + 2
        {
            let (d, slow) = (r.drag_delta(), if fine(pn) { 0.12 } else { 1.0 });
            from[n] += d.x * slow;
            from[n + 1] += d.y * slow;
            let (dx, dy) = (from[n], from[n + 1]);
            let only = pn.ui.input(|i| i.modifiers.alt);
            let (dx, dy) = if !only {
                (dx, dy)
            } else if dx.abs() > dy.abs() {
                (dx, 0.0)
            } else {
                (0.0, dy)
            };
            let scale = pn.v(P::SCALE).max(0.05);
            for (g, j) in group.iter().enumerate() {
                let shape = plan(pn, *j).shape;
                let old = from[2 * g + 1];
                let start = Plan { gain: old, q: old, ..p };
                slide(pn, ways[2 * g], hz_at(place(from[2 * g]) + dx / W).clamp(10.0, 30_000.0));
                let to = height(&Plan { shape, ..start }, v.range) + v.db(v.y(0.0) + dy) / if shape.has_gain() { scale } else { 1.0 };
                slide(pn, ways[2 * g + 1], from_height(shape, to, v.range));
                // Beyond the edge there is a larger range.
                let wide = pn.pick_of(P::RANGE);
                if shape.has_gain() && to.abs() * scale > v.range * 1.04 && wide < 3 && *j == k {
                    pn.set(P::RANGE, wide as f32 + 1.0);
                }
            }
            pn.ui.data_mut(|d| d.insert_temp(key, from));
        }
        if r.drag_stopped() {
            end(pn, &ways);
        }
        if r.hovered() {
            let w = wheel(pn);
            if w != 0.0 {
                let i = at(k, if more { B::DYN } else { B::Q });
                let now = pn.v(i);
                pn.set(i, if more { now + w } else { now * 1.12f32.powf(w) });
            }
        }
        let near = r.hovered() || r.dragged();
        let c = if on { hue(k) } else { th.dim };
        let live = pn.probe(cell::DYN + k);
        if on && live.abs() > 0.05 {
            let moved = y_of(height(&Plan { gain: p.gain + live, ..p }, v.range));
            pn.line((x, y), (x, moved), 2.0, c);
            pn.circle(x, moved, 3.0, rgb(0xffffff));
        }
        let strong = mask & (1 << k) != 0 || main == k + 1;
        let big = if strong { 11.5 } else { 9.0 };
        if on {
            // The lamp, its light in the field, and a thread to its note.
            let lit = if strong || near { 1.0 } else { 0.45 };
            pn.glow(x, y, 74.0, clear(c, 0.16 * lit));
            pn.glow(x, y, 30.0, clear(c, 0.42 * lit));
            pn.p.line_segment([pn.at(x, y + big), pn.at(x, v.bottom)], light::Stroke::new(1.0, clear(c, 0.30 * lit)));
        }
        light::shadow_round(&pn.p, pn.at(x, y), big, 7.0, 0.6);
        pn.circle(x, y, big + 1.0, rgb(0x05070a));
        let disc = Rect::from_center_size(pn.at(x, y), Vec2::splat(2.0 * big - 1.0));
        light::lit_box(&pn.p, disc, big, if on { c } else { between(rgb(0x05070a), c, 0.55) }, 0.14);
        pn.text(x, y, if strong { 12.0 } else { 11.0 }, Al::Mid, rgb(0x0a0d12), &format!("{}", k + 1));
        if near {
            let what = if p.shape.has_gain() { format!("{:+.1} dB", p.gain) } else { format!("Q {:.2}", p.q) };
            let text = format!("{}   {}   {what}", hz_text(p.freq), note_name(p.freq));
            let w = text.len() as f32 * 6.0 + 14.0;
            let (bx, by) = ((x - w / 2.0).clamp(4.0, W - w - 4.0), if y > TOP + 60.0 { y - 42.0 } else { y + 20.0 });
            pn.fill(bx, by, w, 22.0, 5.0, clear(rgb(0x10151d), 0.94));
            pn.frame(bx, by, w, 22.0, 5.0, 1.0, clear(c, 0.7));
            pn.text(bx + w / 2.0, by + 11.0, 11.0, Al::Mid, th.ink, &text);
        }
    }
}

/// Piano keys under the curve. A dot that is dragged here stays on the notes.
fn keys(pn: &mut Panel) {
    let y = LOW - KEYS;
    let edge = |n: f32| W * place(hz_of(n));
    for n in 15..=136i32 {
        let (a, b) = (edge(n as f32 - 0.5), edge(n as f32 + 0.5));
        let black = [1, 3, 6, 8, 10].contains(&n.rem_euclid(12));
        let c = rgb(if black { 0x161b25 } else { 0x3a4454 });
        pn.grad(a, y, b - a - 0.8, KEYS, 0.0, shade(c, if black { 0.10 } else { 0.0 }), shade(c, if black { -0.2 } else { 0.10 }));
    }
    for n in (24..=132).step_by(12) {
        pn.text(edge(n as f32 - 0.5) + 1.0, y + KEYS - 7.0, 11.0, Al::Left, rgb(0xe9f0fa), &format!("C{}", n / 12 - 1));
    }
    for k in (0..BANDS).filter(|k| exists(pn, *k)).collect::<Vec<_>>() {
        let i = at(k, B::FREQ);
        let x = W * place(pn.v(i));
        let r = pn.touch(("note", k), pn.rect(x - 7.0, y, 14.0, KEYS), Sense::click_and_drag());
        if r.drag_started() {
            begin(pn, &[i]);
            choose(pn, k, false);
        }
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            let note = note_of(hz_at((q.x - pn.origin.x) / W)).round();
            slide(pn, i, hz_of(note).clamp(10.0, 30_000.0));
        }
        if r.drag_stopped() {
            end(pn, &[i]);
        }
        pn.circle(x, y + 7.0, 4.6, rgb(0x05070a));
        pn.circle(x, y + 7.0, if r.hovered() { 4.4 } else { 3.6 }, hue(k));
    }
}

/// A small picture of what a shape does.
fn icon(pn: &Panel, s: usize, x: f32, y: f32, w: f32, h: f32, color: Color32) {
    let f = |t: f32| -> f32 {
        let step = |t: f32| 1.0 / (1.0 + (-14.0 * t).exp());
        match s {
            0 => 0.75 * (-(t * 5.0).powi(2)).exp() + 0.1,
            1 => 0.75 * step(-t) + 0.1,
            2 => 0.75 * step(t + 0.15),
            3 => 0.75 * step(t) + 0.1,
            4 => 0.75 * step(0.15 - t),
            5 => 0.8 - 0.8 * (-(t * 9.0).powi(2)).exp(),
            6 => 0.85 * (-(t * 4.5).powi(2)).exp(),
            7 => 0.2 + 0.6 * step(t),
            8 => 0.5 + 0.7 * t,
            _ => 0.5,
        }
    };
    let points: Vec<_> = (0..=24).map(|k| (x + w * k as f32 / 24.0, y + h * (1.0 - f(k as f32 / 24.0 - 0.5)))).collect();
    pn.path(&points, 1.6, color);
    if s == 9 {
        pn.ring(x + w / 2.0, y + h / 2.0, 3.6, 1.4, color);
    }
}

fn card(pn: &Panel, x: f32, w: f32) {
    let r = pn.rect(x, LOW + 10.0, w, 162.0);
    light::shadow(&pn.p, r, 7.0, 7.0, 0.5);
    light::lit_box(&pn.p, r, 7.0, pn.th.panel, 0.05);
}

/// Shown while there is no band.
fn first_steps(pn: &mut Panel) {
    let th = pn.th;
    let y = LOW + 10.0;
    card(pn, 12.0, W - 24.0);
    pn.text(W / 2.0, y + 34.0, 13.0, Al::Mid, th.dim, "Double-click in the curve, or start with one of these");
    for s in 0..10 {
        let x = W / 2.0 - 460.0 + s as f32 * 92.0 + 4.0;
        let r = pn.touch(("start", s), pn.rect(x, y + 58.0, 84.0, 70.0), Sense::click());
        pn.fill(x, y + 58.0, 84.0, 70.0, 6.0, between(th.panel, th.ink, if r.hovered() { 0.14 } else { 0.06 }));
        icon(pn, s, x + 22.0, y + 68.0, 40.0, 26.0, hue(s));
        pn.text(x + 42.0, y + 113.0, 11.0, Al::Mid, th.ink, SHAPES[s]);
        if r.clicked()
            && let Some(b) = free(pn)
        {
            let freq = [600.0, 90.0, 40.0, 7000.0, 15_000.0, 900.0, 900.0, 900.0, 900.0, 200.0][s];
            let gain = [3.0, 3.0, 0.0, 3.0, 0.0, 0.0, 0.0, 3.0, 1.5, 0.0][s];
            let q = [1.0, 0.707, 0.707, 0.707, 0.707, 6.0, 1.0, 0.707, 0.707, 0.707][s];
            put(pn, b, &Plan { on: true, shape: Shape::of(s), freq, gain, q, slope: if matches!(s, 2 | 4) { 4 } else { 2 }, place: 0 });
            choose(pn, b, false);
        }
    }
}

fn band(pn: &mut Panel) {
    let k = pn.num("band") as usize;
    if k == 0 || !exists(pn, k - 1) {
        first_steps(pn);
        return;
    }
    let th = pn.th;
    let y = LOW + 10.0;
    let k = k - 1;
    let c = hue(k);
    let p = plan(pn, k);
    card(pn, 12.0, 266.0);
    card(pn, 288.0, 340.0);
    card(pn, 638.0, W - 650.0);

    // Which band, and what kind.
    pn.circle(34.0, y + 22.0, 11.0, c);
    pn.text(34.0, y + 22.0, 12.0, Al::Mid, rgb(0x0a0d12), &format!("{}", k + 1));
    let all: Vec<usize> = (0..BANDS).filter(|k| exists(pn, *k)).collect();
    let here = all.iter().position(|j| *j == k).unwrap_or(0);
    if pn.button("<", 52.0, y + 10.0, 20.0, 24.0, false) {
        choose(pn, all[(here + all.len() - 1) % all.len()], false);
    }
    if pn.button(">", 75.0, y + 10.0, 20.0, 24.0, false) {
        choose(pn, all[(here + 1) % all.len()], false);
    }
    crate::kit::hand::switch(pn, at(k, B::ON), 104.0, y + 22.0, "On");
    let solo = pn.probe(cell::SOLO) == k as f32 + 1.0;
    if pn.button("Listen", 160.0, y + 10.0, 50.0, 24.0, solo) {
        pn.shared.probe[cell::SOLO].set(if solo { 0.0 } else { k as f32 + 1.0 });
    }
    if pn.button("Remove", 213.0, y + 10.0, 58.0, 24.0, false) {
        reset(pn, k);
        if solo {
            pn.shared.probe[cell::SOLO].set(0.0);
        }
        let next = (0..BANDS).find(|k| exists(pn, *k));
        pn.set_num("band", next.map_or(0.0, |k| k as f32 + 1.0));
        return;
    }
    let mut named = (p.shape as usize, th.dim);
    for s in 0..10 {
        let (x, sy) = (22.0 + (s % 5) as f32 * 49.6, y + 42.0 + (s / 5) as f32 * 30.0);
        let r = pn.touch(("shape", s), pn.rect(x, sy, 46.0, 27.0), Sense::click());
        let now = p.shape as usize == s;
        pn.fill(
            x,
            sy,
            46.0,
            27.0,
            4.0,
            if now { clear(c, 0.25) } else { between(th.panel, th.ink, if r.hovered() { 0.14 } else { 0.05 }) },
        );
        if now {
            pn.frame(x, sy, 46.0, 27.0, 4.0, 1.0, c);
        }
        icon(pn, s, x + 10.0, sy + 5.0, 26.0, 17.0, if now { rgb(0xffffff) } else { th.dim });
        if r.clicked() {
            pn.set(at(k, B::SHAPE), s as f32);
        }
        if r.hovered() {
            named = (s, th.ink);
        }
    }
    pn.text(147.0, y + 112.0, 11.0, Al::Mid, named.1, SHAPES[named.0]);
    if p.shape != Shape::FlatTilt {
        pn.pick_bare(at(k, B::SLOPE), 22.0, y + 128.0, 118.0);
    }
    for (j, short) in ["All", "L", "R", "M", "S"].into_iter().enumerate() {
        if pn.button(short, 148.0 + j as f32 * 24.6, y + 127.0, 23.0, 24.0, p.place == j) {
            pn.set(at(k, B::PLACE), j as f32);
        }
        if pn.ui.rect_contains_pointer(pn.rect(148.0 + j as f32 * 24.6, y + 128.0, 23.0, 22.0)) {
            pn.fill(180.0, y + 104.0, 90.0, 16.0, 3.0, th.panel);
            pn.text(268.0, y + 112.0, 11.0, Al::Right, th.ink, PLACES[j]);
        }
    }

    // The three that matter most.
    let cap = pn.th.cap;
    for (j, b) in [B::FREQ, B::GAIN, B::Q].into_iter().enumerate() {
        let i = at(k, b);
        let x = 344.0 + j as f32 * 114.0;
        let usable = b != B::GAIN || p.shape.has_gain();
        if usable {
            pn.bare_knob(Knob::Arc, cap, i, x, y + 65.0, 37.0);
        } else {
            pn.ring(x, y + 65.0, 35.0, 1.0, th.line);
        }
        pn.text(x, y + 15.0, 11.5, Al::Mid, th.dim, pn.defs[i].name);
        let value = pn.v(i);
        let text = match b {
            _ if !usable => "–".into(),
            B::FREQ => hz_text(value),
            B::GAIN => format!("{value:+.1} dB"),
            _ => format!("{value:.2}"),
        };
        pn.text(x, y + 115.0, 16.0, Al::Mid, if usable { th.ink } else { th.dim }, &text);
        if b == B::FREQ {
            pn.text(x, y + 138.0, 11.0, Al::Mid, th.dim, &note_name(value));
        }
    }
    if p.shape.has_gain() && pn.button("Turn over", 418.0, y + 129.0, 80.0, 24.0, false) {
        let i = at(k, B::GAIN);
        let g = pn.v(i);
        pn.set(i, -g);
    }
    if pn.button("Double", 532.0, y + 129.0, 80.0, 24.0, false)
        && let Some(b) = free(pn)
    {
        for j in 0..PER {
            let x = pn.v(at(k, B::ON) + j);
            pn.set(at(b, B::ON) + j, x);
        }
        // Stereo becomes middle and sides, anything else lands beside the first.
        if p.place == 0 {
            pn.set(at(k, B::PLACE), 3.0);
            pn.set(at(b, B::PLACE), 4.0);
        } else {
            pn.set(at(b, B::FREQ), (p.freq * 1.3).min(30_000.0));
        }
        choose(pn, b, false);
    }
    movement(pn, k, &p, c);
}

fn movement(pn: &mut Panel, k: usize, p: &Plan, c: Color32) {
    let th = pn.th;
    let y = LOW + 10.0;
    let usable = p.shape.has_gain();
    pn.text(652.0, y + 18.0, 12.0, Al::Left, if usable { th.ink } else { th.dim }, "Movement with the loudness");
    if !usable {
        pn.text(907.0, y + 84.0, 12.0, Al::Mid, th.dim, "Bells, shelves and tilts can move. This shape has no gain.");
        return;
    }
    let cap = th.cap;
    let range = pn.v(at(k, B::DYN));
    crate::kit::hand::switch(pn, at(k, B::SPECTRAL), 862.0, y + 18.0, "Each partial");
    crate::kit::hand::switch(pn, at(k, B::SIDE), 1000.0, y + 18.0, "Follow second input");
    let live = pn.probe(cell::DYN + k);
    let ink = if range == 0.0 { th.dim } else { th.ink };
    for (b, kx, r, name) in [
        (B::DYN, 690.0, 32.0, "Range"),
        (B::RATIO, 934.0, 24.0, "Ratio"),
        (B::ATTACK, 1018.0, 24.0, "Attack"),
        (B::RELEASE, 1102.0, 24.0, "Release"),
    ] {
        let i = at(k, b);
        pn.bare_knob(Knob::Arc, cap, i, kx, y + 72.0, r);
        if b == B::DYN && range != 0.0 {
            pn.text(kx, y + 72.0, 11.0, Al::Mid, c, &format!("{live:+.1}"));
        }
        pn.text(kx, y + 116.0, 13.0, Al::Mid, ink, &pn.defs[i].text(pn.v(i), pn.defs));
        pn.text(kx, y + 138.0, 11.0, Al::Mid, th.dim, name);
    }
    // Loudness of the band against the threshold.
    let (mx, mw) = (752.0, 130.0);
    let auto = pn.on(at(k, B::AUTO));
    let bar = if auto { pn.probe(cell::BAR + k) } else { pn.v(at(k, B::THRESHOLD)) };
    let t = |db: f32| ((db + 80.0) / 80.0).clamp(0.0, 1.0);
    pn.fill(mx, y + 52.0, mw, 10.0, 3.0, rgb(0x0a0e14));
    let heard = pn.probe(cell::HEARD + k);
    let level = if heard < 0.0 { t(heard) } else { 0.0 };
    pn.fill(mx, y + 52.0, mw * level, 10.0, 3.0, if range != 0.0 && heard > bar { c } else { clear(c, 0.45) });
    pn.fill(mx + mw * t(bar) - 1.0, y + 47.0, 2.0, 20.0, 0.0, rgb(0xffffff));
    crate::kit::hand::switch(pn, at(k, B::AUTO), mx, y + 86.0, "By itself");
    if auto {
        pn.text(mx, y + 116.0, 13.0, Al::Left, ink, &if range == 0.0 { "–".into() } else { format!("{bar:.0} dB") });
        pn.text(mx, y + 138.0, 11.0, Al::Left, th.dim, "Threshold");
    } else {
        pn.slider(at(k, B::THRESHOLD), mx, y + 118.0, mw);
    }
}

/// Makes this sound like another one.
fn matching(pn: &mut Panel) {
    let th = pn.th;
    let y = LOW + 10.0;
    card(pn, 12.0, 400.0);
    card(pn, 422.0, 430.0);
    card(pn, 862.0, W - 874.0);
    pn.text(28.0, y + 18.0, 12.0, Al::Left, th.ink, "1  Listen to this track");
    let learning = pn.probe(cell::LEARN) > 0.5;
    if pn.button(if learning { "Stop" } else { "Listen" }, 28.0, y + 32.0, 90.0, 26.0, learning) {
        if learning {
            if pn.probe(cell::COUNT) > 0.4 {
                let take = |pn: &Panel, from: usize| (0..DOTS).map(|k| pn.probe(from + k)).collect::<Vec<f32>>();
                pn.shared.set_array("own", take(pn, cell::MEAN));
                if pn.probe(cell::SIDE_ON) > 0.5 && (30..DOTS - 30).any(|k| pn.probe(cell::MEAN_SIDE + k) > -90.0) {
                    pn.shared.set_array("other", take(pn, cell::MEAN_SIDE));
                }
            }
        } else {
            pn.shared.probe[cell::COUNT].set(0.0);
        }
        pn.shared.probe[cell::LEARN].set(!learning as u8 as f32);
    }
    let own = if learning {
        Some((0..DOTS).map(|k| pn.probe(cell::MEAN + k)).collect::<Vec<f32>>()).filter(|_| pn.probe(cell::COUNT) > 0.2)
    } else {
        pn.shared.array("own")
    };
    let state = if learning {
        format!("{:.0} seconds so far", pn.probe(cell::COUNT))
    } else if own.is_some() {
        "Heard. Listen again at any time.".into()
    } else {
        "Play the loudest part for some seconds.".into()
    };
    pn.text(130.0, y + 45.0, 11.0, Al::Left, th.dim, &state);
    pn.text(28.0, y + 82.0, 12.0, Al::Left, th.ink, "2  What it should sound like");
    if pn.button("A recording…", 28.0, y + 96.0, 104.0, 24.0, false) && pn.open_audio("reference", 90.0) {
        // Only the curve is kept, so that the project stays small.
        let heard = pn.shared.array("reference").and_then(|t| spectrum_of(&t));
        let mut all = pn.shared.arrays();
        all.remove("reference");
        if let Some(h) = heard {
            all.insert("other".into(), h);
        }
        pn.shared.set_arrays(all);
        pn.set_num("target", 0.0);
    }
    pn.text(142.0, y + 108.0, 11.0, Al::Left, th.dim, "or the second input, while listening");
    let step = |pn: &mut Panel, d: usize| {
        let k = (pn.num("target") as usize + d) % (TARGETS.len() + 1);
        pn.set_num("target", k as f32);
        if k > 0 {
            pn.shared.set_array("other", TARGETS[k - 1].curve());
        }
    };
    pn.text(28.0, y + 142.0, 11.0, Al::Left, th.dim, "or a style");
    if pn.button("<", 96.0, y + 131.0, 22.0, 22.0, false) {
        step(pn, TARGETS.len());
    }
    pn.fill(122.0, y + 131.0, 180.0, 22.0, 4.0, rgb(0x0a0e14));
    let now = pn.num("target") as usize;
    pn.text(212.0, y + 142.0, 11.5, Al::Mid, th.ink, if now == 0 { "none" } else { TARGETS[now - 1].name });
    if pn.button(">", 306.0, y + 131.0, 22.0, 22.0, false) {
        step(pn, 1);
    }

    // Both curves, laid over each other.
    let (gx, gy, gw, gh) = (434.0, y + 12.0, 406.0, 138.0);
    pn.fill(gx, gy, gw, gh, 4.0, rgb(0x080b11));
    let shown = |c: &[f32]| -> Vec<f32> {
        let c: Vec<f32> = smooth(c, 4).iter().enumerate().map(|(k, x)| x + 4.0 * (dot_hz(k as f32) / 1000.0).log2()).collect();
        let mean = c[60..190].iter().sum::<f32>() / 130.0;
        c.iter().map(|x| ((x - mean) / 60.0 + 0.55).clamp(0.0, 1.0)).collect()
    };
    let (own, other) = (own.filter(|c| c.len() == DOTS), pn.shared.array("other").filter(|c| c.len() == DOTS));
    for (curve, color, fill) in [(&other, th.second, true), (&own, th.accent, false)] {
        if let Some(c) = curve {
            let c = shown(c);
            pn.plot(gx, gy, gw, gh, DOTS, color, fill, |k| c[k]);
        }
    }
    pn.text(gx + 10.0, gy + 13.0, 11.0, Al::Left, th.accent, "this track");
    pn.text(gx + 74.0, gy + 13.0, 11.0, Al::Left, th.second, "the other one");
    if own.is_none() || other.is_none() {
        pn.text(
            gx + gw / 2.0,
            gy + gh / 2.0,
            12.0,
            Al::Mid,
            th.dim,
            if own.is_none() { "Listen first" } else { "Choose what it should sound like" },
        );
    }

    pn.text(880.0, y + 18.0, 12.0, Al::Left, th.ink, "3  Set the bands");
    let w = W - 910.0;
    let strength = dial(pn, "strength", "Strength", 880.0, y + 48.0, w, (0.0, 1.0), 0.7, |v| format!("{:.0} %", v * 100.0));
    let count = dial(pn, "count", "At most", 880.0, y + 86.0, w, (2.0, 16.0), 8.0, |v| format!("{:.0} bands", v.round())).round() as usize;
    let (Some(a), Some(b)) = (&own, &other) else {
        pn.text(880.0 + w / 2.0, y + 132.0, 11.0, Al::Mid, th.dim, "Two curves are needed");
        return;
    };
    if pn.button("Set the bands", 880.0, y + 118.0, w, 28.0, true) {
        // The last attempt makes place for the new one.
        for k in pn.shared.array("matched").unwrap_or_default() {
            reset(pn, (k as usize).min(BANDS - 1));
        }
        let mut used = Vec::new();
        for p in bands_for(&difference(a, b, strength), count) {
            if let Some(k) = free(pn) {
                put(pn, k, &p);
                used.push(k as f32);
            }
        }
        pn.shared.set_array("matched", used);
        pn.set_num("chosen", 0.0);
    }
}

fn foot(pn: &mut Panel) {
    let th = pn.th;
    let y = 624.0;
    pn.choice(P::PHASE, 12.0, y, 234.0, 24.0);
    if pn.pick_of(P::PHASE) == 2 {
        pn.pick_bare(P::DETAIL, 252.0, y + 1.0, 100.0);
    }
    let need = pn.probe(cell::NEED);
    let rate = pn.probe(cell::RATE).max(1.0);
    let late = need > pn.probe(cell::TOLD) + 0.5;
    let text = if need == 0.0 { "no delay".into() } else { format!("{:.0} samples, {:.1} ms", need, need / rate * 1000.0) };
    let x = if pn.pick_of(P::PHASE) == 2 { 362.0 } else { 256.0 };
    pn.text(x, y + if late { 6.0 } else { 12.0 }, 11.0, Al::Left, th.dim, &text);
    if late {
        pn.text(x, y + 19.0, 11.0, Al::Left, th.second, "restart playback to line up");
    }
    pn.choice(P::CHARACTER, 492.0, y, 164.0, 24.0);
    pn.slider(P::SCALE, 674.0, y + 10.0, 84.0);
    pn.slider(P::BALANCE, 776.0, y + 10.0, 76.0);
    let y = y + 12.0;
    crate::kit::hand::switch(pn, P::AUTO_GAIN, 872.0, y, "Keep loudness");
    crate::kit::hand::switch(pn, P::Q_FOLLOWS, 990.0, y, "Q follows gain");
    crate::kit::hand::switch(pn, P::INVERT, 1106.0, y, "Invert");
    if pn.on(P::AUTO_GAIN) {
        pn.text(904.0, y + 14.0, 11.0, Al::Left, th.dim, &format!("{:+.1} dB", pn.probe(cell::AUTO)));
    }
}

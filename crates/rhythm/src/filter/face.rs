//! The face of Filterwright: a small modular rack. Silver modules with screws and sockets; what
//! moves what is a cable that hangs between two sockets and can be pulled with the mouse. In the
//! middle the filters are a landscape: its front edge is now, behind it lie the last seconds, and
//! where sound comes through the ground glows.

use super::P::*;
use super::*;
use crate::curve::{BANKS, LIBRARY};
use crate::editor::{self, Look};
use light::Shape;

const INK: Color32 = rgb(0x16181b);
const SILVER: Color32 = rgb(0xd9dbdc);
/// Filter A, filter B.
const PAIR: [Color32; 2] = [rgb(0xe2502b), rgb(0x118a92)];
/// Cables take their colour from where they start.
const CORD: [Color32; 11] = [
    rgb(0x555555),
    rgb(0xe0453a),
    rgb(0xf08c1e),
    rgb(0xe8bf1a),
    rgb(0x3aa655),
    rgb(0x8a5bd0),
    rgb(0x2c7fd6),
    rgb(0xd95d9c),
    rgb(0x8d5a36),
    rgb(0x1fa3a8),
    rgb(0x59636e),
];
const CREAM: Color32 = rgb(0xe9f3e6);

pub fn draw(pn: &mut Panel) {
    // On the brushed metal names have to be a little darker than elsewhere.
    let dim = std::mem::replace(&mut pn.th.dim, rgb(0x41474d));
    rack(pn);
    let mut out = [(0f32, 0f32); 11];
    let mut to = [(0f32, 0f32); 13];
    filter(pn, 0, 8.0, 10.0, &mut to);
    filter(pn, 1, 984.0, 10.0, &mut to);
    screen(pn, 222.0, 10.0, 756.0, 340.0, &mut to);

    let y = 360.0;
    curve_module(pn, 0, 8.0, y, 236.0, &mut out);
    curve_module(pn, 1, 250.0, y, 236.0, &mut out);
    steps(pn, 492.0, y, 236.0, &mut out);
    small(pn, 734.0, y, &mut out);
    hand(pn, 1016.0, y, 176.0, &mut out);
    cables(pn, &out, &to);
    pn.th.dim = dim;
}

const LOW: f32 = 320.0;

/// Rails and holes behind the modules.
fn rack(pn: &Panel) {
    pn.fill(0.0, 0.0, 1200.0, 690.0, 0.0, rgb(0x1d1f23));
    for y in [0.0, 350.0, 680.0] {
        pn.grad(0.0, y, 1200.0, 10.0, 0.0, rgb(0x3b3e44), rgb(0x1a1b1f));
    }
}

fn module(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str, color: Color32) {
    let r = pn.rect(x, y, w, h);
    light::shadow(&pn.p, r, 2.0, 7.0, 0.6);
    pn.grad(x, y, w, h, 2.0, rgb(0xe9ebec), rgb(0xc2c6c9));
    light::texture(&pn.p, r, 2.0, Surface::Brushed, 0.40);
    light::rim(&pn.p, r, 2.0, 1.6, 0.8);
    for (sx, sy) in [(9.0, 9.0), (w - 9.0, 9.0), (9.0, h - 9.0), (w - 9.0, h - 9.0)] {
        pn.screw(x + sx, y + sy, 4.2);
    }
    pn.write(Face::Sans, x + 22.0, y + 15.0, 14.0, Al::Left, INK, name);
    pn.fill(x + 22.0, y + 25.0, w - 44.0, 2.0, 0.0, color);
    pn.fill(x + 22.0, y + 27.0, w - 44.0, 1.0, 0.0, clear(Color32::WHITE, 0.6));
}

/// A field that is milled into the plate, for the sockets that belong together.
fn milled(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    light::hollow(&pn.p, pn.rect(x, y, w, h), 3.0, rgb(0xb4b8bb), 8.0);
    pn.text(x + w / 2.0, y + 10.5, 11.0, Al::Mid, rgb(0x2c3136), "Moved by");
}

/// A socket with its name below. The dark ones give, the light ones take.
fn socket(pn: &Panel, x: f32, y: f32, name: &str, gives: bool, lit: Option<Color32>) {
    if gives {
        let r = pn.rect(x - 24.0, y - 14.0, 48.0, 41.0);
        light::shadow(&pn.p, r, 3.0, 3.0, 0.35);
        light::lit_box(&pn.p, r, 3.0, rgb(0x2b2d32), 0.10);
    }
    let c = pn.at(x, y);
    light::shadow_round(&pn.p, c, 10.0, 4.0, 0.5);
    pn.circle(x, y, 10.0, rgb(0xb3b8bc));
    light::rim_round(&pn.p, c, 10.0, 2.6, 0.9);
    pn.ring(x, y, 7.4, 1.2, rgb(0xf4f6f7));
    pn.circle(x, y, 5.8, rgb(0x0b0c0e));
    if let Some(c) = lit {
        pn.circle(x, y, 3.4, c);
    }
    pn.text(x, y + 19.0, 11.0, Al::Mid, if gives { SILVER } else { INK }, name);
}

fn flat(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, lit: bool, color: Color32) -> bool {
    let r = pn.touch(("flat", name, x as i32, y as i32), pn.rect(x, y, w, 19.0), Sense::click());
    let base = if lit {
        color
    } else if r.hovered() {
        rgb(0xf4f5f5)
    } else {
        rgb(0xe9ebeb)
    };
    let area = pn.rect(x, y, w, 19.0);
    if lit {
        light::hollow(&pn.p, area, 2.0, base, 5.0);
    } else {
        light::shadow(&pn.p, area, 2.0, 2.0, 0.35);
        light::lit_box(&pn.p, area, 2.0, base, 0.06);
    }
    pn.frame(x, y, w, 19.0, 2.0, 1.0, rgb(0x7b8085));
    let ink = if lit && light(color) < 0.55 { Color32::WHITE } else { INK };
    pn.text(x + w / 2.0, y + 9.5, 11.0, Al::Mid, ink, name);
    r.clicked()
}

fn filter(pn: &mut Panel, j: usize, x: f32, y: f32, to: &mut [(f32, f32); 13]) {
    let w = 208.0;
    let base = FILTER[j] as usize;
    let color = PAIR[j];
    module(pn, x, y, w, 340.0, ["Filter A", "Filter B"][j], color);
    let on = pn.on(base);
    let r = pn.touch(("on", j), pn.rect(x + w - 62.0, y + 5.0, 40.0, 19.0), Sense::click());
    if r.clicked() {
        pn.set_norm(base, !on as u8 as f32);
    }
    light::hollow(&pn.p, pn.rect(x + w - 62.0, y + 5.0, 40.0, 19.0), 9.5, if on { color } else { rgb(0x9a9ea2) }, 6.0);
    let slide = pn.smooth(("on", j), on as u8 as f32, 0.15);
    let knob = pn.at(x + w - 52.0 + 20.0 * slide, y + 14.5);
    light::shadow_round(&pn.p, knob, 7.5, 4.0, 0.5);
    light::ball(&pn.p, knob, 7.5, rgb(0xf2f3f4), 0.2);
    pn.pick_bare(base + 1, x + 14.0, y + 36.0, w - 28.0);
    pn.knob(base + 2, x + w / 2.0, y + 112.0, 37.0);
    pn.knob(base + 3, x + 32.0, y + 100.0, 17.0);
    pn.knob(base + 4, x + w - 32.0, y + 100.0, 17.0);
    for (k, p) in [5, 6, 7].into_iter().enumerate() {
        pn.knob(base + p, x + 38.0 + 66.0 * k as f32, y + 203.0, 15.0);
    }
    milled(pn, x + 10.0, y + 252.0, w - 20.0, 62.0);
    for (k, name) in ["Freq", "Peak", "Drive", "Level", "Place"].into_iter().enumerate() {
        let (sx, sy) = (x + 28.0 + 38.0 * k as f32, y + 285.0);
        socket(pn, sx, sy, name, false, None);
        to[1 + 5 * j + k] = (sx, sy);
    }
}

fn screen(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, to: &mut [(f32, f32); 13]) {
    module(pn, x, y, w, h, "What the filters do", INK);
    let shop = pn.num("shop") as usize;
    let (gx, gy, gw, gh) = (x + 14.0, y + 34.0, w - 28.0, 208.0);
    pn.glass(gx, gy, gw, gh);
    if shop > 0 {
        library(pn, shop - 1, gx, gy, gw, gh);
    } else {
        picture(pn, gx, gy, gw, gh);
        light::inner_shadow(&pn.p, pn.rect(gx, gy, gw, gh), 3.0, 9.0, 0.7);
        light::gloss(&pn.p, pn.rect(gx, gy, gw, gh), 3.0, 0.09);
    }
    let by = y + 254.0;
    let route = pn.pick_of(ROUTE);
    for k in 0..ROUTES.len() {
        let (bx, bw) = (x + 14.0 + k as f32 * 60.0, 57.0);
        let r = pn.touch(("route", k), pn.rect(bx, by, bw, 46.0), Sense::click());
        if r.clicked() {
            pn.set(ROUTE, k as f32);
        }
        let lit = k == route;
        pn.fill(
            bx,
            by,
            bw,
            46.0,
            2.0,
            if lit {
                INK
            } else if r.hovered() {
                rgb(0xf4f5f5)
            } else {
                rgb(0xe9ebeb)
            },
        );
        pn.frame(bx, by, bw, 46.0, 2.0, 1.0, rgb(0x7b8085));
        way(pn, k, bx, by, bw, 46.0, if lit { CREAM } else { INK });
    }
    pn.text(x + 14.0, by + 62.0, 11.0, Al::Left, INK, ROUTES[route.min(5)]);
    let kx = x + 424.0;
    if route == 5 {
        pn.knob(SPLIT, kx, by + 20.0, 15.0);
    } else {
        pn.text(kx, by + 15.0, 11.0, Al::Mid, rgb(0x3c4146), "Cables");
        for (k, name) in ["all", "thin", "off"].into_iter().enumerate() {
            if flat(pn, name, kx - 38.0 + 26.0 * k as f32, by + 24.0, 25.0, pn.num("cords") as usize == k, INK) {
                pn.set_num("cords", k as f32);
            }
        }
    }
    pn.knob(LOOP, kx + 70.0, by + 20.0, 15.0);
    pn.knob(MIX, kx + 134.0, by + 20.0, 15.0);
    let link = pn.on(LINK);
    if flat(pn, "B follows A", kx + 24.0 - 62.0, by + 54.0, 76.0, link, PAIR[1]) {
        pn.set_norm(LINK as usize, !link as u8 as f32);
    }
    milled(pn, x + w - 142.0, by - 2.0, 128.0, 62.0);
    for (k, (name, t)) in [("A and B", 11), ("Mix", 12)].into_iter().enumerate() {
        let (sx, sy) = (x + w - 108.0 + 60.0 * k as f32, by + 31.0);
        socket(pn, sx, sy, name, false, None);
        to[t] = (sx, sy);
    }
}

/// How the sound runs through the two filters, as a drawing.
fn way(pn: &Panel, k: usize, x: f32, y: f32, w: f32, h: f32, ink: Color32) {
    let m = y + h / 2.0;
    let (l, r) = (x + 6.0, x + w - 6.0);
    let a = |cx: f32, cy: f32| {
        pn.fill(cx - 7.0, cy - 6.0, 14.0, 12.0, 1.0, PAIR[0]);
        pn.text(cx, cy, 9.0, Al::Mid, Color32::WHITE, "A");
    };
    let b = |cx: f32, cy: f32| {
        pn.fill(cx - 7.0, cy - 6.0, 14.0, 12.0, 1.0, PAIR[1]);
        pn.text(cx, cy, 9.0, Al::Mid, Color32::WHITE, "B");
    };
    let c = x + w / 2.0;
    if k == 0 {
        pn.line((l, m), (r, m), 1.4, ink);
        a(c - 11.0, m);
        b(c + 11.0, m);
        return;
    }
    let (up, down) = (m - 10.0, m + 10.0);
    if k == 2 {
        pn.line((l, up), (r, up), 1.4, ink);
        pn.line((l, down), (r, down), 1.4, ink);
        pn.text(l + 2.0, up - 7.0, 8.0, Al::Left, ink, "L");
        pn.text(l + 2.0, down + 7.0, 8.0, Al::Left, ink, "R");
    } else {
        pn.path(&[(l, m), (l + 7.0, m), (l + 7.0, up), (r - 7.0, up), (r - 7.0, m), (r, m)], 1.4, ink);
        pn.path(&[(l + 7.0, m), (l + 7.0, down), (r - 7.0, down), (r - 7.0, m)], 1.4, ink);
    }
    let marks = match k {
        3 => ("M", "S"),
        4 => ("+", "−"),
        5 => ("lo", "hi"),
        _ => ("", ""),
    };
    pn.text(r - 8.0, up - 7.0, 8.0, Al::Right, ink, marks.0);
    pn.text(r - 8.0, down + 7.0, 8.0, Al::Right, ink, marks.1);
    a(c, up);
    b(c, down);
}

/// Points across the landscape, and rows of the past behind the one of now.
const WIDE: usize = 61;
const ROWS: usize = 26;
/// Seconds between two rows.
const EACH: f32 = 0.07;
/// Points of a curve; every fourth one belongs to the landscape.
const N: usize = 4 * (WIDE - 1) + 1;

/// One row: the height of the ground from 0 to 1, how much of it is the work of filter A, and the
/// sound that comes through there.
type Row = [[f32; 3]; WIDE];

/// The filters as a landscape, whose front edge is now. The points at the edge can be dragged.
fn picture(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let old = pn.p.clone();
    pn.p = old.with_clip_rect(pn.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0));
    let (top, bottom) = (24.0f32, -48.0f32);
    // The front edge has a scale; what lies behind it is higher up in the picture.
    let (fy, fh) = (y + 50.0, h - 50.0);
    let part = |db: f32| (db - bottom) / (top - bottom);
    let height = |db: f32| fy + fh * (1.0 - part(db)).clamp(-0.1, 1.1);
    let rate = 192_000.0;
    let mut each = [[0f32; N]; 2];
    let mut dots = [(0.0, 0.0); 2];
    let on = [pn.on(A_ON), pn.on(B_ON)];
    let mut cuts = [0f32; 2];
    for j in 0..2 {
        let base = FILTER[j] as usize;
        if !on[j] {
            continue;
        }
        let kind = pn.pick_of(base + 1).min(KINDS.len() - 1);
        // Where cables have moved it to; without sound nothing moves yet.
        let live = pn.probe(SHOW_CUT + 2 * j);
        let (cut, res) = if live > 1.0 { (live, pn.probe(SHOW_CUT + 2 * j + 1)) } else { (pn.v(base + 2), pn.v(base + 3)) };
        let c = Coef::new(kind, cut, res, rate);
        let level = pn.v(base + 5);
        for (k, db) in each[j].iter_mut().enumerate() {
            *db = cell::response(kind, &c, 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32), rate) + level;
        }
        cuts[j] = cut;
        let still = Coef::new(kind, pn.v(base + 2), pn.v(base + 3), rate);
        let at = cell::response(kind, &still, pn.v(base + 2), rate) + level;
        dots[j] = (x + w * Panel::freq_place(pn.v(base + 2)).clamp(0.0, 1.0), height(at.clamp(-42.0, 21.0)));
    }
    // Both together, as the way through them says.
    let route = pn.pick_of(ROUTE);
    let split = Panel::freq_place(pn.v(SPLIT));
    let both = |k: usize| {
        let (a, b) = (each[0][k], each[1][k]);
        match (on[0], on[1]) {
            (true, false) => a,
            (false, true) => b,
            (false, false) => 0.0,
            _ => match route {
                0 => a + b,
                5 if k as f32 / ((N - 1) as f32) < split => a,
                5 => b,
                _ => a.max(b),
            },
        }
    };
    let whose = |k: usize| match (on[0], on[1]) {
        (true, false) => 1.0,
        (false, true) => 0.0,
        (false, false) => 0.5,
        // What is lower with one than with the other is the work of that one.
        _ => (0.5 + (each[1][k] - each[0][k]) * if route == 0 { 0.05 } else { -0.05 }).clamp(0.0, 1.0),
    };
    let bands = wright_dsp::analyse::BANDS;
    let mut now: Row = [[0.0; 3]; WIDE];
    for (i, q) in now.iter_mut().enumerate() {
        let band = i * (bands - 1) / (WIDE - 1);
        let sound = (band.saturating_sub(1)..=(band + 1).min(bands - 1)).map(|k| pn.probe(SHOW_OUT + k)).fold(0f32, f32::max);
        *q = [part(both(4 * i)).clamp(0.0, 1.06), whose(4 * i), sound.clamp(0.0, 1.0)];
    }
    // The rows of the past. They move only while the clock of the window does.
    let slot = pn.ui.scope_id().with("landscape");
    let step = pn.dt() / EACH;
    let (rows, between_rows) = pn.ui.data_mut(|d| {
        let (rows, part) = d.get_temp_mut_or_insert_with(slot, || (vec![now; ROWS], 0f32));
        *part += step;
        while *part >= 1.0 {
            *part -= 1.0;
            rows.rotate_right(1);
            rows[0] = now;
        }
        (rows.clone(), *part)
    });
    let sway = pn.sway(pn.rect(x, y, w, h));
    let middle = x + w / 2.0;
    // Place in the window of a point `far` back, 0 to 1.
    let place = |q: f32, up: f32, far: f32| {
        let far = far * 1.35 / (1.0 + 0.35 * far);
        let small = 1.0 - 0.27 * far;
        (middle + (q - 0.5) * w * small + 16.0 * sway.x * far, fy + fh - (72.0 - 8.0 * sway.y) * far - up * fh * small)
    };
    let night = rgb(0x0b1211);
    let ground = |rows: [&Row; 2], i: usize, far: f32, behind: f32| {
        let [up, a, sound] = rows[0][i];
        let hue = between(PAIR[1], PAIR[0], a);
        // The light comes from the left: slopes that rise to the right catch it.
        let across = rows[0][(i + 1).min(WIDE - 1)][0] - rows[0][i.saturating_sub(1)][0];
        let along = rows[0][i][0] - rows[1][i][0];
        let light = (across * 3.4 - along * 1.6).clamp(-0.42, 0.40);
        let c = shade(between(rgb(0x18201e), hue, 0.16 + 0.70 * up.min(1.0)), light);
        let heat = (sound * 1.5 - 0.25).clamp(0.0, 1.0) * (up * 2.2).min(1.0);
        between(between(c, rgb(0xffe9c4), 0.72 * heat * (1.0 - 0.45 * far)), night, (0.80 * behind).min(1.0))
    };
    let mut shape = Shape::Mesh(Arc::default());
    if let Shape::Mesh(m) = &mut shape {
        let m = Arc::make_mut(m);
        // From the back to the front, so that hills hide what lies behind them.
        for r in (0..=ROWS).rev() {
            let far = if r == 0 { 0.0 } else { ((r - 1) as f32 + between_rows) / ROWS as f32 };
            let here = if r == 0 { &now } else { &rows[r - 1] };
            let next = &rows[r.min(ROWS - 1)];
            for i in 0..WIDE {
                let (px, py) = place(i as f32 / (WIDE - 1) as f32, here[i][0], far);
                m.colored_vertex(pn.at(px, py), ground([here, next], i, far, far * far));
            }
            if r < ROWS {
                let b = m.vertices.len() as u32 - WIDE as u32;
                let a = b - WIDE as u32;
                for i in 0..WIDE as u32 - 1 {
                    m.add_triangle(a + i, a + i + 1, b + i);
                    m.add_triangle(b + i, a + i + 1, b + i + 1);
                }
            }
        }
    }
    pn.p.add(shape);
    // The cut through the ground at the front edge.
    let line = |f: &dyn Fn(usize) -> f32| -> Vec<Pos2> { (0..N).map(|k| pn.at(x + w * k as f32 / (N - 1) as f32, height(f(k)))).collect() };
    let edge = line(&both);
    let hue = match on {
        [true, false] => PAIR[0],
        [false, true] => PAIR[1],
        _ => rgb(0xd8c9a4),
    };
    draw::under(&pn.p, &edge, pn.at(0.0, y + h).y, between(hue, night, 0.62), rgb(0x0d100f));
    for (f, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        let gx = x + w * Panel::freq_place(f);
        pn.line((gx, y + h - 20.0), (gx, y + h), 1.0, clear(CREAM, 0.25));
        pn.text(gx + 4.0, y + h - 9.0, 11.0, Al::Left, clear(CREAM, 0.80), name);
    }
    pn.spectrum(SHOW_IN, x, fy, w, fh, clear(CREAM, 0.30), false);
    pn.spectrum(SHOW_OUT, x, fy, w, fh, rgb(0xffe9c4), true);
    for db in [12.0, 0.0, -12.0, -24.0, -36.0] {
        pn.line((x, height(db)), (x + if db == 0.0 { w } else { 8.0 }, height(db)), 1.0, clear(CREAM, 0.30));
        pn.text(x + w - 5.0, height(db) - if db == 0.0 { 8.0 } else { 0.0 }, 11.0, Al::Right, clear(CREAM, 0.80), &format!("{db:.0}"));
    }
    if on[0] && on[1] {
        for j in 0..2 {
            pn.p.add(Shape::line(line(&|k| each[j][k]), light::Stroke::new(1.8, shade(PAIR[j], 0.3))));
        }
    }
    light::neon(&pn.p, &edge, 2.4, 10.0, shade(hue, 0.18));
    for j in (0..2).filter(|j| on[*j]) {
        let cx = x + w * Panel::freq_place(cuts[j]).clamp(0.0, 1.0);
        pn.line((cx, fy - 20.0), (cx, y + h), 1.0, clear(shade(PAIR[j], 0.4), 0.7));
    }
    pn.p = old;
    for j in 0..2 {
        let base = FILTER[j] as usize;
        if !pn.on(base) {
            continue;
        }
        let (cx, cy) = dots[j];
        let r = pn.touch(("point", j), pn.rect(cx - 11.0, cy - 11.0, 22.0, 22.0), Sense::click_and_drag());
        if r.dragged() {
            let d = r.drag_delta();
            pn.set_norm(base + 2, (pn.norm(base + 2) + d.x / w).clamp(0.0, 1.0));
            pn.set_norm(base + 3, (pn.norm(base + 3) - d.y / 130.0).clamp(0.0, 1.0));
        }
        let near = r.hovered() || r.dragged();
        let size = if near { 12.0 } else { 10.5 };
        light::shadow_round(&pn.p, pn.at(cx, cy), size, 8.0, 0.7);
        pn.circle(cx, cy, size, Color32::WHITE);
        light::ball(&pn.p, pn.at(cx, cy), size - 1.8, shade(PAIR[j], -0.12), 0.3);
        pn.text(cx, cy, 11.0, Al::Mid, Color32::WHITE, ["A", "B"][j]);
        if near {
            let f = pn.v(base + 2);
            let text = format!(
                "{}  peak {:.0} %",
                if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.2} kHz", f / 1000.0) },
                pn.v(base + 3) * 100.0
            );
            let (tx, ty) = (cx.clamp(x + 70.0, x + w - 70.0), if cy < y + 34.0 { cy + 22.0 } else { cy - 22.0 });
            pn.fill(tx - 64.0, ty - 9.0, 128.0, 18.0, 3.0, INK);
            pn.text(tx, ty, 11.0, Al::Mid, CREAM, &text);
        }
    }
}

/// All ready curves, in place of the picture.
fn library(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, h: f32) {
    let bank = (pn.num("bank") as usize).min(BANKS.len() - 1);
    for (b, name) in BANKS.iter().enumerate() {
        if flat(pn, name, x + 10.0 + 74.0 * b as f32, y + 8.0, 70.0, b == bank, PAIR[0]) {
            pn.set_num("bank", b as f32);
        }
    }
    if flat(pn, "Close", x + w - 66.0, y + 8.0, 56.0, false, INK) {
        pn.set_num("shop", 0.0);
    }
    let all: Vec<_> = LIBRARY.iter().filter(|r| r.bank == BANKS[bank]).collect();
    let cols = 9;
    let rows = all.len().div_ceil(cols).max(2);
    let (cw, ch) = ((w - 16.0) / cols as f32, (h - 42.0) / rows as f32);
    let now = pn.shared.array(TABLES[k]).unwrap_or_default();
    for (i, r) in all.iter().enumerate() {
        let (cx, cy) = (x + 9.0 + (i % cols) as f32 * cw, y + 36.0 + (i / cols) as f32 * ch);
        let points = (r.make)();
        let lit = curve::write(&points) == now;
        let touch = pn.touch(("ready", r.name), pn.rect(cx, cy, cw - 4.0, ch - 4.0), Sense::click());
        pn.fill(
            cx,
            cy,
            cw - 4.0,
            ch - 4.0,
            2.0,
            if lit {
                shade(PAIR[0], -0.4)
            } else if touch.hovered() {
                rgb(0x2c3a33)
            } else {
                rgb(0x1a231e)
            },
        );
        editor::show(pn, &points, cx + 6.0, cy + 5.0, cw - 16.0, ch - 24.0, 1.6, CREAM, clear(CREAM, 0.14));
        pn.text(cx + (cw - 4.0) / 2.0, cy + ch - 12.0, 9.5, Al::Mid, clear(CREAM, 0.85), r.name);
        if touch.clicked() {
            editor::save(pn, TABLES[k], &points);
        }
    }
}

fn curve_module(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, out: &mut [(f32, f32); 11]) {
    let color = CORD[1 + k];
    module(pn, x, y, w, LOW, ["Curve 1", "Curve 2"][k], color);
    out[1 + k] = (x + w - 34.0, y + 272.0);
    socket(pn, x + w - 34.0, y + 272.0, "Out", true, Some(light_of(pn, 1 + k)));
    let base = CURVES[k] as usize;
    let (ex, ey, ew, eh) = (x + 14.0, y + 34.0, w - 28.0, 112.0);
    pn.glass(ex, ey, ew, eh);
    for i in 1..8 {
        let gx = ex + 7.0 + (ew - 14.0) * i as f32 / 8.0;
        pn.line((gx, ey + 2.0), (gx, ey + eh - 2.0), 1.0, clear(CREAM, if i % 2 == 0 { 0.16 } else { 0.07 }));
    }
    let mid = ey + eh / 2.0;
    pn.line((ex + 2.0, mid), (ex + ew - 2.0, mid), 1.0, clear(CREAM, 0.22));
    let look = Look {
        line: shade(color, 0.15),
        fill: clear(color, 0.2),
        point: CREAM,
        ink: rgb(0x0f1512),
        width: 2.0,
        square: false,
        grid: if pn.num("free") > 0.5 { 0 } else { 16 },
        pencil: false,
    };
    editor::edit(pn, TABLES[k], &|| at_first(k), ex + 7.0, ey + 8.0, ew - 14.0, eh - 16.0, &look);
    let px = ex + 7.0 + (ew - 14.0) * pn.probe(SHOW_PHASE + k);
    pn.line((px, ey + 2.0), (px, ey + eh - 2.0), 1.2, clear(CREAM, 0.8));
    let open = pn.num("shop") as usize == k + 1;
    if flat(pn, "Library", x + 14.0, y + 152.0, 58.0, open, color) {
        pn.set_num("shop", if open { 0.0 } else { (k + 1) as f32 });
    }
    let p = editor::load(pn, TABLES[k], &|| at_first(k));
    let mut new = None;
    if flat(pn, "Flip", x + 76.0, y + 152.0, 40.0, false, color) {
        new = Some(curve::flipped(&p));
    }
    if flat(pn, "Mirror", x + 120.0, y + 152.0, 48.0, false, color) {
        new = Some(curve::mirrored(&p));
    }
    if flat(pn, "Chance", x + 172.0, y + 152.0, 50.0, false, color) {
        new = Some(curve::chance((pn.time * 6007.0) as u32 ^ 0x77a1, 16));
    }
    if let Some(points) = new {
        editor::save(pn, TABLES[k], &points);
    }
    pn.pick(base, x + 14.0, y + 192.0, 92.0);
    pn.pick(base + 3, x + 122.0, y + 192.0, 100.0);
    pn.pick(base + 4, x + 14.0, y + 240.0, 92.0);
    if pn.pick_of(base) == 0 {
        pn.slider(base + 1, x + 14.0, y + 284.0, 92.0);
    } else {
        pn.slider(base + 2, x + 14.0, y + 284.0, 92.0);
    }
    let v = pn.probe(SHOW_SOURCE + 1 + k);
    needle(pn, x + 122.0, y + 250.0, 44.0, v, color);
}

/// Colour of the small lamp in a socket: how much comes out.
fn light_of(pn: &Panel, source: usize) -> Color32 {
    let v = pn.probe(SHOW_SOURCE + source).abs().min(1.0);
    between(rgb(0x1b1d20), shade(CORD[source], 0.35), v)
}

/// A small upright meter around zero.
fn needle(pn: &Panel, x: f32, y: f32, h: f32, v: f32, color: Color32) {
    pn.fill(x, y, 12.0, h, 2.0, rgb(0x2a2c31));
    let mid = y + h / 2.0;
    let to = mid - v.clamp(-1.0, 1.0) * (h / 2.0 - 2.0);
    pn.fill(x + 2.0, mid.min(to), 8.0, (mid - to).abs().max(1.5), 0.0, color);
}

fn steps(pn: &mut Panel, x: f32, y: f32, w: f32, out: &mut [(f32, f32); 11]) {
    let color = CORD[3];
    module(pn, x, y, w, LOW, "Steps", color);
    out[3] = (x + w - 34.0, y + 272.0);
    socket(pn, x + w - 34.0, y + 272.0, "Out", true, Some(light_of(pn, 3)));
    let (ex, ey, ew, eh) = (x + 14.0, y + 34.0, w - 28.0, 112.0);
    pn.glass(ex, ey, ew, eh);
    let count = (pn.v(ST_COUNT) as usize).clamp(1, STEPS);
    let table = pn.shared.array("steps").unwrap_or_else(first_steps);
    let (cw, mid) = ((ew - 10.0) / count as f32, ey + eh / 2.0);
    let now = pn.probe(SHOW_STEP) as usize;
    let r = pn.touch("steps", pn.rect(ex, ey, ew, eh), Sense::click_and_drag());
    let origin = pn.origin;
    if let Some(at) = r.interact_pointer_pos() {
        let q = at - origin;
        let i = (((q.x - ex - 5.0) / cw) as usize).min(count - 1);
        let mut v = ((mid - q.y) / (eh / 2.0 - 6.0)).clamp(-1.0, 1.0);
        if r.secondary_clicked() || pn.ui.input(|i| i.pointer.secondary_down()) || v.abs() < 0.04 {
            v = 0.0;
        }
        pn.shared.edit("steps", i, v, first_steps);
        pn.mem.touched = true;
    }
    for i in 0..count {
        let v = table.get(i).copied().unwrap_or(0.0);
        let bx = ex + 5.0 + cw * i as f32;
        if i / 4 % 2 == 1 {
            pn.fill(bx, ey + 2.0, cw, eh - 4.0, 0.0, clear(CREAM, 0.05));
        }
        let to = mid - v * (eh / 2.0 - 6.0);
        let c = if i == now { CREAM } else { color };
        pn.fill(bx + 1.0, mid.min(to) - 1.0, (cw - 2.0).max(1.5), (mid - to).abs() + 2.0, 1.0, c);
    }
    pn.line((ex + 2.0, mid), (ex + ew - 2.0, mid), 1.0, clear(CREAM, 0.3));
    let mut new = None;
    let old = |k: usize| table.get(k).copied().unwrap_or(0.0);
    if flat(pn, "Chance", x + 14.0, y + 152.0, 52.0, false, color) {
        let mut rng = Rng::new((pn.time * 7001.0) as u32 ^ 0x1d3);
        new = Some((0..STEPS).map(|_| rng.both()).collect());
    }
    if flat(pn, "<", x + 70.0, y + 152.0, 24.0, false, color) {
        new = Some((0..STEPS).map(|k| if k < count { old((k + 1) % count) } else { old(k) }).collect());
    }
    if flat(pn, ">", x + 97.0, y + 152.0, 24.0, false, color) {
        new = Some((0..STEPS).map(|k| if k < count { old((k + count - 1) % count) } else { old(k) }).collect());
    }
    if flat(pn, "Flip", x + 125.0, y + 152.0, 40.0, false, color) {
        new = Some((0..STEPS).map(|k| -old(k)).collect());
    }
    if flat(pn, "Clear", x + 169.0, y + 152.0, 53.0, false, color) {
        new = Some(vec![0.0; STEPS]);
    }
    if let Some(t) = new {
        pn.shared.set_array("steps", t);
        pn.mem.touched = true;
    }
    pn.pick(ST_LEN, x + 14.0, y + 192.0, 92.0);
    pn.slider(ST_COUNT, x + 122.0, y + 196.0, 100.0);
    if pn.pick_of(ST_LEN) == 0 {
        pn.slider(ST_FREE, x + 14.0, y + 240.0, 92.0);
    } else {
        pn.slider(ST_SWING, x + 14.0, y + 240.0, 92.0);
    }
    pn.slider(ST_GLIDE, x + 14.0, y + 284.0, 92.0);
    needle(pn, x + 122.0, y + 250.0, 44.0, pn.probe(SHOW_SOURCE + 3), color);
}

/// Follower, envelope, random and keys: four half modules.
fn small(pn: &mut Panel, x: f32, y: f32, out: &mut [(f32, f32); 11]) {
    let (w, h) = (276.0, LOW);
    module(pn, x, y, w, h, "Follower, envelope, chance, keys", CORD[4]);
    // The follower.
    pn.pick(F_FROM, x + 14.0, y + 52.0, 92.0);
    pn.knob_grid(&[F_SENSE as usize, F_UP as usize, F_DOWN as usize, F_LOW as usize], x + 8.0, y + 104.0, 188.0, 4, 13.0, 0.0);
    needle(pn, x + 122.0, y + 38.0, 38.0, pn.probe(SHOW_SOURCE + 4), CORD[4]);
    let level = pn.probe(SHOW_HIT);
    pn.led(x + 172.0, y + 50.0, 5.0, CORD[6], level);
    pn.text(x + 172.0, y + 65.0, 9.5, Al::Mid, INK, "Stroke");
    pn.line((x + 12.0, y + 143.0), (x + w - 12.0, y + 143.0), 1.0, rgb(0x8d9296));
    // The envelope.
    pn.pick(E_BY, x + 14.0, y + 166.0, 84.0);
    pn.slider(SENSE, x + 112.0, y + 170.0, 82.0);
    pn.knob_grid(&[E_A as usize, E_D as usize, E_S as usize, E_R as usize], x + 8.0, y + 212.0, 188.0, 4, 13.0, 0.0);
    pn.line((x + 12.0, y + 252.0), (x + 200.0, y + 252.0), 1.0, rgb(0x8d9296));
    pn.pick(R_LEN, x + 14.0, y + 280.0, 84.0);
    if pn.pick_of(R_LEN) == 0 {
        pn.slider(R_FREE, x + 112.0, y + 284.0, 82.0);
    } else {
        pn.slider(R_GLIDE, x + 112.0, y + 284.0, 82.0);
    }
    let sx = x + w - 38.0;
    for (s, name, sy) in [(4, "Level", 56.0), (6, "Env", 104.0), (5, "Chance", 292.0 - 8.0), (7, "Key", 176.0), (8, "Velocity", 224.0)] {
        socket(pn, sx, y + sy, name, true, Some(light_of(pn, s)));
        out[s] = (sx, y + sy);
    }
}

fn hand(pn: &mut Panel, x: f32, y: f32, w: f32, out: &mut [(f32, f32); 11]) {
    module(pn, x, y, w, LOW, "Hand", CORD[9]);
    pn.fill(x + 14.0, y + 36.0, w - 28.0, 148.0, 3.0, rgb(0xb4b8bb));
    pn.frame(x + 14.0, y + 36.0, w - 28.0, 148.0, 3.0, 1.0, rgb(0x7b8085));
    light::inner_shadow(&pn.p, pn.rect(x + 14.0, y + 36.0, w - 28.0, 148.0), 3.0, 14.0, 0.4);
    pn.xy(X, Y, x + 14.0, y + 36.0, w - 28.0, 148.0);
    pn.knob(X, x + 50.0, y + 214.0, 13.0);
    pn.knob(Y, x + w - 50.0, y + 214.0, 13.0);
    for (k, name) in ["Across", "Up"].into_iter().enumerate() {
        let sx = x + 50.0 + k as f32 * (w - 100.0);
        socket(pn, sx, y + 272.0, name, true, Some(light_of(pn, 9 + k)));
        out[9 + k] = (sx, y + 272.0);
    }
}

/// A point of a cable that hangs between two sockets.
fn hang(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    // Between two low sockets there is less room below.
    let room = (900.0 - 0.6 * (a.1 + b.1) - 0.35 * a.1.max(b.1)).clamp(12.0, 400.0);
    let sag = (26.0 + 0.16 * (a.0 - b.0).hypot(a.1 - b.1)).min(room);
    let u = 1.0 - t;
    let (c1, c2) = ((a.0 + (b.0 - a.0) * 0.1, a.1 + sag * 1.3), (b.0 + (a.0 - b.0) * 0.1, b.1 + sag * 1.3));
    let mix = |p: f32, q: f32, r: f32, s: f32| u * u * u * p + 3.0 * u * u * t * q + 3.0 * u * t * t * r + t * t * t * s;
    // No cable hangs out of the window.
    (mix(a.0, c1.0, c2.0, b.0), mix(a.1, c1.1, c2.1, b.1).min(684.0))
}

fn cord(pn: &Panel, a: (f32, f32), b: (f32, f32), color: Color32, thin: bool) {
    let way: Vec<_> = (0..=40).map(|k| hang(a, b, k as f32 / 40.0)).collect();
    if thin {
        pn.path(&way, 1.6, clear(color, 0.75));
        return;
    }
    // It hangs in front of the modules: the lower, the further its shadow falls.
    for (wide, k) in [(9.0, 0.10), (5.5, 0.16)] {
        let shadow: Vec<_> = way
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let off = (i as f32 / 40.0 * std::f32::consts::PI).sin();
                (q.0 + 2.0 + 5.0 * off, q.1 + 3.0 + 9.0 * off)
            })
            .collect();
        pn.path(&shadow, wide, clear(Color32::BLACK, k));
    }
    // A round cord: dark at its edges, with a line of light on the side of the lamp.
    let mut shape = Shape::Mesh(Arc::default());
    if let Shape::Mesh(m) = &mut shape {
        let m = Arc::make_mut(m);
        const ACROSS: [f32; 7] = [-3.8, -3.1, -1.6, 0.0, 1.6, 3.1, 3.8];
        for (k, q) in way.iter().enumerate() {
            let (a, b) = (way[k.saturating_sub(1)], way[(k + 1).min(way.len() - 1)]);
            let side = vec2(b.0 - a.0, b.1 - a.1).normalized().rot90();
            for (i, d) in ACROSS.into_iter().enumerate() {
                let look = side * (d / 3.4);
                let up = (1.0 - look.length_sq()).max(0.0).sqrt();
                let lamp = look.dot(light::FROM) * 0.75 + up * 0.66;
                let c = shade(color, 0.62 * lamp - 0.42);
                let c = between(c, Color32::WHITE, 0.75 * lamp.clamp(0.0, 1.0).powi(14));
                m.colored_vertex(pn.at(q.0, q.1) + side * d, if i == 0 || i == 6 { Color32::TRANSPARENT } else { c });
            }
            if k > 0 {
                let b = 7 * k as u32;
                for i in 0..6 {
                    m.add_triangle(b - 7 + i, b - 6 + i, b + i);
                    m.add_triangle(b + i, b - 6 + i, b + 1 + i);
                }
            }
        }
    }
    pn.p.add(shape);
}

fn plug(pn: &Panel, at: (f32, f32), color: Color32) {
    let c = pn.at(at.0, at.1);
    light::shadow_round(&pn.p, c, 8.0, 7.0, 0.6);
    light::ball(&pn.p, c, 8.2, color, 0.7);
    light::ball(&pn.p, c, 3.4, rgb(0xd7dadc), 0.8);
}

fn cables(pn: &mut Panel, out: &[(f32, f32); 11], to: &[(f32, f32); 13]) {
    let first = K1_FROM as usize;
    let look = pn.num("cords") as usize;
    let near =
        |all: &[(f32, f32)], q: Vec2| all.iter().enumerate().skip(1).find(|(_, s)| (s.0 - q.x).hypot(s.1 - q.y) < 17.0).map(|(k, _)| k);
    let origin = pn.origin;
    let free = (0..CABLES).find(|c| pn.pick_of(first + 3 * c) == 0 || pn.pick_of(first + 3 * c + 1) == 0);
    let used: Vec<_> = (0..CABLES)
        .map(|c| (c, pn.pick_of(first + 3 * c).min(10), pn.pick_of(first + 3 * c + 1).min(12)))
        .filter(|c| c.1 > 0 && c.2 > 0)
        .collect();
    if look < 2 {
        for (c, from, end) in &used {
            let color = CORD[*from];
            // Ends of several cables in one socket lie a little apart.
            let same = used.iter().filter(|o| o.0 < *c && o.2 == *end).count() as f32;
            let b = (to[*end].0 + 3.0 * same, to[*end].1 - 3.0 * same);
            cord(pn, out[*from], b, color, look == 1);
            plug(pn, out[*from], color);
            plug(pn, b, color);
        }
        for (c, from, end) in &used {
            let i = first + 3 * c + 2;
            let (tx, ty) = hang(out[*from], to[*end], 0.4 + 0.035 * (*c % 6) as f32);
            let r = pn.touch(("tag", *c), pn.rect(tx - 19.0, ty - 9.0, 38.0, 18.0), Sense::click_and_drag());
            if r.dragged() {
                let step = if pn.ui.input(|i| i.modifiers.shift) { 0.0008 } else { 0.004 };
                pn.set_norm(i, (pn.norm(i) - r.drag_delta().y * step).clamp(0.0, 1.0));
            }
            if r.double_clicked() || r.secondary_clicked() {
                pn.set(first + 3 * c, 0.0);
                pn.set(first + 3 * c + 1, 0.0);
            }
            let busy = r.hovered() || r.dragged();
            pn.fill(tx - 19.0, ty - 9.0, 38.0, 18.0, 9.0, if busy { INK } else { Color32::WHITE });
            pn.frame(tx - 19.0, ty - 9.0, 38.0, 18.0, 9.0, 1.4, CORD[*from]);
            pn.text(tx, ty, 11.0, Al::Mid, if busy { Color32::WHITE } else { INK }, &format!("{:+.0}", pn.v(i) * 100.0));
            r.on_hover_text(format!("{} moves {}: drag up or down, double click takes the cable away", SOURCES[*from], TARGETS[*end]));
        }
    }
    // A new cable starts at a socket that gives and ends at one that takes.
    for (s, at) in out.iter().enumerate().skip(1) {
        let r = pn.touch(("out", s), pn.rect(at.0 - 13.0, at.1 - 13.0, 26.0, 26.0), Sense::drag());
        let Some(c) = free else {
            continue;
        };
        if r.drag_started() {
            pn.set_num("pull", s as f32);
        }
        if let Some(q) = r.interact_pointer_pos().filter(|_| r.dragged()) {
            let q = q - origin;
            let end = near(to, q);
            let place = end.map_or((q.x, q.y), |e| to[e]);
            cord(pn, *at, place, CORD[s], false);
            plug(pn, *at, CORD[s]);
            plug(pn, place, CORD[s]);
            for (k, t) in to.iter().enumerate().skip(1) {
                pn.ring(t.0, t.1, 12.5, 2.0, if end == Some(k) { Color32::WHITE } else { CORD[s] });
            }
            pn.set_num("over", end.unwrap_or(0) as f32);
        }
        if r.drag_stopped() {
            let end = pn.num("over") as usize;
            if end > 0 {
                pn.set(first + 3 * c, s as f32);
                pn.set(first + 3 * c + 1, end as f32);
                pn.set(first + 3 * c + 2, 0.4);
            }
            pn.set_num("over", 0.0);
        } else {
            r.on_hover_text(format!("{}: pull a cable from here to a light socket", SOURCES[s]));
        }
    }
}

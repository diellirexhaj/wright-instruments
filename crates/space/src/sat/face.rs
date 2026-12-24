//! The face of Satwright: a furnace. Every band is a pot of molten metal between two steel
//! walls; the more it is driven, the higher and whiter it glows.

use super::P::*;
use super::styles::{Family, OWN, STYLES};
use super::{BANDS, CURVES, P, POINTS, PULSES, STEPS, drawn, first_curves, of};
use wright_core::face::draw::under;
use wright_core::face::*;
use wright_dsp::analyse::BANDS as SHOWN;
use wright_dsp::{Rng, db};

const STEEL: Color32 = rgb(0x4a4542);
/// How far the curve window reaches beyond full level, except for a drawn curve.
const FAR: f64 = 1.6;

/// Colour of something that is this hot, 0 to 1.
fn hot(t: f32) -> Color32 {
    const STOPS: [(f32, u32); 6] =
        [(0.0, 0x1c0806), (0.25, 0x6a1207), (0.5, 0xd23a0c), (0.72, 0xff7a1e), (0.88, 0xffc552), (1.0, 0xfff4d8)];
    let t = t.clamp(0.0, 1.0);
    let k = STOPS.iter().rposition(|s| s.0 <= t).unwrap_or(0).min(STOPS.len() - 2);
    let ((a, ca), (b, cb)) = (STOPS[k], STOPS[k + 1]);
    between(rgb(ca), rgb(cb), (t - a) / (b - a))
}

fn tint(f: Family) -> Color32 {
    match f {
        Family::Tubes => rgb(0xffb25e),
        Family::Iron => rgb(0xb9b2aa),
        Family::Tape => rgb(0xd99a6c),
        Family::Transistors => rgb(0x9fc6b4),
        Family::Diodes => rgb(0xff7d6b),
        Family::Amps => rgb(0xffd98a),
        Family::Pedals => rgb(0xe08ad0),
        Family::Folds => rgb(0x86b8ff),
        Family::Numbers => rgb(0x7ae0d8),
        Family::Broken => rgb(0xc9a0ff),
        Family::Own => rgb(0xffffff),
    }
}

pub fn draw(pn: &mut Panel) {
    // The heat of the furnace shines onto the room.
    let level = pn.probe(20).min(1.0);
    pn.glow(550.0, 275.0, 620.0, clear(rgb(0x7a1c06), 0.20 + 0.22 * level));
    let count = pn.v(COUNT).round().clamp(1.0, BANDS as f32) as usize;
    let chosen = (pn.num("band") as usize).min(count - 1);
    top(pn, count);
    furnace(pn, 16.0, 40.0, 1068.0, 234.0, count, chosen);
    curve(pn, 16.0, 286.0, 240.0, 240.0, chosen);
    list(pn, 268.0, 286.0, 392.0, 240.0, chosen);
    band(pn, 672.0, 286.0, 412.0, 240.0, chosen);
    strip(pn, 16.0, 538.0, 90.0);
}

fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 5.0, rgb(0x150f0d));
    pn.frame(x, y, w, h, 5.0, 1.0, rgb(0x32241d));
    pn.line((x + 6.0, y + 1.0), (x + w - 6.0, y + 1.0), 1.0, clear(rgb(0xff9a50), 0.10));
}

fn dial(pn: &mut Panel, p: usize, x: f32, y: f32, r: f32, name: &str) {
    let (second, ink, cap) = (pn.th.second, pn.th.ink, pn.th.cap);
    let (_, near) = pn.bare_knob(Knob::Lamps, cap, p, x, y, r);
    if near {
        let text = pn.defs[p].text(pn.v(p), pn.defs);
        pn.text(x, y + r + 14.0, 11.0, Al::Mid, second, &text);
    } else {
        pn.text(x, y + r + 14.0, 11.0, Al::Mid, ink, name);
    }
}

fn small(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, lit: bool) -> bool {
    let r = pn.touch(("small", name, x as i32), pn.rect(x, y, w, 18.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    pn.fill(
        x,
        y,
        w,
        18.0,
        3.0,
        if lit {
            hot(0.66)
        } else if r.hovered() {
            rgb(0x3a2a22)
        } else {
            rgb(0x221815)
        },
    );
    pn.text(x + w / 2.0, y + 9.0, 10.5, Al::Mid, if lit { rgb(0x180804) } else { pn.th.ink }, name);
    r.clicked()
}

fn top(pn: &mut Panel, count: usize) {
    pn.text(20.0, 24.0, 11.5, Al::Left, pn.th.dim, "Bands");
    for k in 1..=BANDS {
        if small(pn, ["1", "2", "3", "4", "5", "6"][k - 1], 62.0 + 26.0 * (k - 1) as f32, 15.0, 23.0, k == count) {
            pn.set(COUNT, k as f32);
        }
    }
    pn.text(270.0, 24.0, 10.5, Al::Left, clear(pn.th.dim, 0.8), "Pull a pot up to heat it, pull a wall to move the border");
    pn.switch(MATCH, 730.0, 24.0);
    pn.text(908.0, 24.0, 11.5, Al::Right, pn.th.dim, "Clock");
    pn.choice(QUALITY_, 916.0, 14.0, 168.0, 20.0);
}

fn furnace(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, count: usize, chosen: usize) {
    pn.fill(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 6.0, rgb(0x2c2522));
    pn.grad(x, y, w, h, 4.0, rgb(0x0a0605), rgb(0x1a0b07));
    let time = pn.time as f32;
    let mut edge = [x; BANDS + 1];
    for (k, e) in edge.iter_mut().enumerate().take(count).skip(1) {
        *e = x + w * Panel::freq_place(pn.probe(20 + k).max(20.0)).clamp(0.0, 1.0);
    }
    edge[count] = x + w;
    let alone = (0..count).any(|k| pn.on(of(SOLO1, k)));
    let clip = pn.p.clip_rect();
    pn.p.set_clip_rect(pn.rect(x, y, w, h));
    for k in 0..count {
        let (a, b) = (edge[k], edge[k + 1]);
        let r = pn
            .touch(("pot", k), pn.rect(a + 5.0, y + 26.0, (b - a - 10.0).max(2.0), h - 40.0), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::ResizeVertical);
        let drive = of(DRIVE1, k);
        if r.clicked() || r.drag_started() {
            pn.set_num("band", k as f32);
        }
        if r.dragged() {
            // The way up is the square root, as it is drawn.
            let up = ((pn.v(drive) / 48.0).max(0.0).sqrt() - r.drag_delta().y / (0.80 * (h - 60.0))).clamp(0.0, 1.0);
            pn.set(drive, 48.0 * up * up);
        }
        let on = pn.on(of(ON1, k)) && (!alone || pn.on(of(SOLO1, k)));
        pot(pn, k, (a, b), (y, h), on, time, r.hovered() || (chosen == k && count > 1));
    }
    // The spectrum floats above as hot air.
    pn.spectrum(100, x, y + 30.0, w, h - 34.0, clear(rgb(0xfff0d8), 0.22), false);
    pn.spectrum(100 + SHOWN, x, y + 30.0, w, h - 34.0, clear(rgb(0xfff4e4), 0.85), false);
    pn.p.set_clip_rect(clip);
    for (f, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10_000.0, "10k")]
    {
        let gx = x + w * Panel::freq_place(f);
        pn.text(gx, y + h - 8.0, 10.0, Al::Mid, clear(rgb(0xffe6c8), 0.55), name);
    }
    for (k, gx) in edge.into_iter().enumerate().take(count).skip(1) {
        let p = CUT1 as usize + k - 1;
        let r = pn.touch(("wall", k), pn.rect(gx - 7.0, y, 14.0, h), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            let t = ((q.x - pn.origin.x - x) / w).clamp(0.0, 1.0);
            pn.set(p, (20.0 * 1000f32.powf(t)).clamp(30.0, 16_000.0));
        }
        let held = r.hovered() || r.dragged();
        let c = if held { shade(STEEL, 0.25) } else { STEEL };
        pn.grad(gx - 3.5, y, 7.0, h, 0.0, shade(c, 0.12), shade(c, -0.12));
        pn.line((gx - 3.0, y), (gx - 3.0, y + h), 1.0, clear(rgb(0xff9040), 0.5));
        pn.line((gx + 3.0, y), (gx + 3.0, y + h), 1.0, clear(rgb(0xff9040), 0.5));
        for q in 0..3 {
            pn.circle(gx, y + 40.0 + (h - 80.0) * q as f32 / 2.0, 1.7, rgb(0x1a1512));
        }
        if held {
            let text = pn.defs[p].text(pn.probe(20 + k), pn.defs);
            pn.fill(gx - 28.0, y + h - 34.0, 56.0, 17.0, 3.0, rgb(0x120c0a));
            pn.text(gx, y + h - 25.5, 10.5, Al::Mid, pn.th.second, &text);
        }
    }
}

/// One pot of metal.
fn pot(pn: &mut Panel, k: usize, (a, b): (f32, f32), (y, h): (f32, f32), on: bool, time: f32, chosen: bool) {
    let heat = pn.v(HEAT) + 24.0 * pn.probe(19);
    let drive = ((pn.v(of(DRIVE1, k)) + heat) / 48.0).clamp(0.0, 1.0);
    let loud = (pn.probe(6 + k) * 1.6).clamp(0.0, 1.0).sqrt();
    let level = y + h - (h - 60.0) * (0.14 + 0.80 * drive.sqrt());
    let warm = if on { 0.40 + 0.38 * drive + 0.22 * loud } else { 0.10 };
    let wide = b - a;
    if on {
        // Hot air above the metal.
        let tall = 34.0 + 80.0 * drive.sqrt() + 30.0 * loud;
        pn.grad(a, level - tall, wide, tall, 0.0, clear(hot(0.35), 0.0), clear(hot(0.42), 0.45));
    }
    let wild = if on { 1.5 + 6.0 * loud + 4.0 * drive } else { 0.0 };
    let n = ((wide / 6.0) as usize).clamp(6, 180);
    let seed = k as f32 * 2.7;
    for layer in 0..3 {
        let f = layer as f32;
        let line: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let px = a + wide * i as f32 / n as f32;
                let u = px * 0.021;
                let wave = (u * (1.1 + 0.4 * f) + time * (0.7 + 0.3 * f) + seed + f).sin()
                    + 0.6 * (u * (2.3 - 0.3 * f) - time * 1.3 + 2.0 * f).sin()
                    + 0.35 * (u * 5.1 + time * 2.1 + seed).sin();
                (px, level + (f - 1.0) * 7.0 + wave * wild * 0.5)
            })
            .collect();
        let points: Vec<_> = line.iter().map(|q| pn.at(q.0, q.1)).collect();
        let base = pn.at(0.0, y + h).y;
        let c = hot(warm * [0.72, 0.86, 1.0][layer]);
        under(&pn.p, &points, base, clear(c, [0.55, 0.75, 1.0][layer]), hot(warm * 0.42));
        if layer == 2 {
            // The skin glows.
            for (thick, alpha) in [(9.0, 0.10), (5.0, 0.22), (2.0, 0.9)] {
                pn.path(&line, thick, clear(hot(warm + 0.22), alpha * if on { 1.0 } else { 0.4 }));
            }
        }
    }
    if on {
        let mut rng = Rng::new(31 + k as u32);
        let most = (wide / 26.0) as usize + 2;
        for _ in 0..most {
            // Bubbles rise and burst at the skin.
            let (px, speed, size, off) =
                (a + 8.0 + rng.unit() * (wide - 16.0).max(1.0), 0.06 + 0.16 * rng.unit(), 1.5 + 5.0 * rng.unit() * rng.unit(), rng.unit());
            let t = (time * speed + off).fract();
            let py = y + h - 6.0 - (y + h - 12.0 - level).max(0.0) * t;
            let size = size * (0.5 + 0.8 * t) * (0.6 + 0.6 * loud);
            pn.circle(px, py, size, clear(hot(warm + 0.12), 0.35));
            pn.ring(px, py, size, 0.8, clear(hot(warm + 0.35), 0.5));
        }
        for j in 0..(6.0 * loud * (0.3 + drive)) as usize {
            // Sparks.
            let run = time * (0.9 + 0.13 * j as f32) + 0.37 * j as f32 + seed;
            let t = run.fract();
            let px = a + wide * (j as f32 * 0.618 + seed + run.floor() * 0.31).fract();
            pn.circle(px + 8.0 * t, level - 60.0 * t * (1.4 - t), 1.4 * (1.0 - t), clear(rgb(0xffe0a0), 1.0 - t));
        }
    }
    // What the dynamics do right now.
    let change = pn.probe(12 + k);
    if on && change.abs() > 0.3 {
        let tall = (change.abs() * 2.2).min(70.0);
        let up = change > 0.0;
        pn.fill(b - 11.0, if up { level - tall } else { level }, 3.0, tall, 1.0, if up { rgb(0x9fe0c8) } else { rgb(0x86b8ff) });
    }
    if chosen {
        pn.frame(a + 5.0, y + 3.0, wide - 10.0, h - 6.0, 3.0, 1.2, clear(rgb(0xffe6c8), 0.40));
    }
    // Name and lamp.
    let p = of(ON1, k);
    let lamp = pn.touch(("lamp", k), pn.rect(a + 7.0, y + 5.0, 20.0, 20.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if lamp.clicked() {
        pn.set(p, !pn.on(p) as u8 as f32);
        pn.set_num("band", k as f32);
    }
    pn.led(a + 17.0, y + 15.0, 4.0, rgb(0xff8a30), if pn.on(p) { 1.0 } else { 0.05 });
    if wide > 60.0 {
        let s = &STYLES[pn.pick_of(of(STYLE1, k)).min(STYLES.len() - 1)];
        let most = ((wide - 38.0) / 6.0) as usize;
        let name: String = s.name.chars().take(most).collect();
        pn.text(a + 28.0, y + 15.0, 11.5, Al::Left, if on { rgb(0xfff0dc) } else { pn.th.dim }, &name);
    }
}

fn curve(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, k: usize) {
    plate(pn, x, y, w, h);
    let (gx, gy, gw, gh) = (x + 10.0, y + 10.0, w - 20.0, h - 44.0);
    pn.fill(gx, gy, gw, gh, 3.0, rgb(0x080504));
    let which = pn.pick_of(of(STYLE1, k)).min(STYLES.len() - 1);
    let own = which == OWN;
    let far = if own { 1.0 } else { FAR };
    let mut table = pn.shared.array(CURVES).filter(|t| t.len() >= BANDS * POINTS).unwrap_or_else(first_curves);
    let mine: Vec<f32> = table[k * POINTS..(k + 1) * POINTS].to_vec();
    let f = |u: f64| if own { drawn(&mine, u) } else { (STYLES[which].curve)(u) };
    for q in 0..=8 {
        let c = clear(rgb(0xffb070), if q == 4 { 0.22 } else { 0.07 });
        let (a, b) = (gx + gw * q as f32 / 8.0, gy + gh * q as f32 / 8.0);
        pn.line((a, gy), (a, gy + gh), 1.0, c);
        pn.line((gx, b), (gx + gw, b), 1.0, c);
    }
    let most = if own { 1.05 } else { (0..=60).map(|i| f((i as f64 / 30.0 - 1.0) * far).abs()).fold(0.5, f64::max) * 1.08 };
    let to = |u: f64| (gx + gw * (0.5 + 0.5 * (u / far) as f32), gy + gh * (0.5 - 0.5 * (f(u) / most) as f32));
    let line: Vec<(f32, f32)> = (0..=160).map(|i| to((i as f64 / 80.0 - 1.0) * far)).collect();
    pn.path(&line, 5.0, clear(rgb(0xff5a14), 0.18));
    pn.path(&line, 1.8, rgb(0xc8481a));
    // The part of the curve that is in use glows.
    let s = &STYLES[which];
    let drive = s.push + pn.v(of(DRIVE1, k)) + pn.v(HEAT) + 24.0 * pn.probe(19) + pn.probe(12 + k);
    let reach = ((pn.probe(k) * db(drive)) as f64).min(far);
    if reach > 0.01 && pn.on(of(ON1, k)) {
        let shift = 0.8 * pn.v(of(BIAS1, k)) as f64;
        let used: Vec<(f32, f32)> = (0..=80).map(|i| to(((i as f64 / 40.0 - 1.0) * reach + shift).clamp(-far, far))).collect();
        pn.path(&used, 7.0, clear(rgb(0xff8a30), 0.25));
        pn.path(&used, 2.6, rgb(0xffe2a8));
        let (ex, ey) = used[80];
        pn.glow(ex, ey, 12.0, rgb(0xffc060));
    }
    let r = pn.touch("curve", pn.rect(gx, gy, gw, gh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
    if (r.dragged() || r.clicked())
        && let Some(q) = r.interact_pointer_pos()
    {
        let q = q - pn.origin;
        if !own {
            // Whoever draws on a curve takes it over into the own one of this band.
            for (i, t) in table[k * POINTS..(k + 1) * POINTS].iter_mut().enumerate() {
                *t = (f((i as f64 / (POINTS - 1) as f64 * 2.0 - 1.0) * far) / most * 1.05).clamp(-1.0, 1.0) as f32;
            }
            pn.set(of(STYLE1, k), OWN as f32);
        }
        let at = |x: f32| (((x - gx) / gw).clamp(0.0, 1.0) * (POINTS - 1) as f32).round() as usize;
        let value = ((1.0 - 2.0 * (q.y - gy) / gh) * 1.05).clamp(-1.0, 1.0);
        let (a, b) = (at(q.x - r.drag_delta().x), at(q.x));
        let was = table[k * POINTS + a];
        let steps = a.abs_diff(b).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let i = (a as f32 + (b as f32 - a as f32) * t).round() as usize;
            table[k * POINTS + i.min(POINTS - 1)] = if a == b { value } else { was + (value - was) * t };
        }
        pn.shared.set_array(CURVES, table);
        pn.mem.touched = true;
        return;
    }
    if !own {
        pn.text(gx + gw / 2.0, y + h - 18.0, 10.5, Al::Mid, pn.th.dim, "Draw here to make it your own");
        return;
    }
    let mut new: Option<Vec<f32>> = None;
    let last = POINTS - 1;
    if small(pn, "Straight", gx, y + h - 27.0, 52.0, false) {
        new = Some((0..POINTS).map(|i| i as f32 / last as f32 * 2.0 - 1.0).collect());
    }
    if small(pn, "Even", gx + 56.0, y + h - 27.0, 52.0, false) {
        // Both halves become alike.
        new = Some((0..POINTS).map(|i| 0.5 * (mine[i] - mine[last - i])).collect());
    }
    if small(pn, "Smooth", gx + 112.0, y + h - 27.0, 52.0, false) {
        new = Some((0..POINTS).map(|i| 0.25 * mine[i.saturating_sub(1)] + 0.5 * mine[i] + 0.25 * mine[(i + 1).min(last)]).collect());
    }
    if small(pn, "Flip", gx + 168.0, y + h - 27.0, 52.0, false) {
        new = Some(mine.iter().map(|m| -m).collect());
    }
    if let Some(new) = new {
        table[k * POINTS..(k + 1) * POINTS].copy_from_slice(&new);
        pn.shared.set_array(CURVES, table);
        pn.mem.touched = true;
    }
}

fn list(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, k: usize) {
    plate(pn, x, y, w, h);
    let p = of(STYLE1, k);
    let now = pn.pick_of(p);
    let (cw, ch) = ((w - 12.0) / 4.0, (h - 12.0) / 11.0);
    for (i, s) in STYLES.iter().enumerate() {
        let (cx, cy) = (x + 6.0 + cw * (i / 11) as f32, y + 6.0 + ch * (i % 11) as f32);
        let r = pn.touch(("style", i), pn.rect(cx, cy, cw, ch), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set(p, i as f32);
        }
        let c = tint(s.family);
        if i == now {
            pn.grad(cx + 1.0, cy + 1.0, cw - 2.0, ch - 2.0, 3.0, hot(0.80), hot(0.62));
        } else if r.hovered() {
            pn.fill(cx + 1.0, cy + 1.0, cw - 2.0, ch - 2.0, 3.0, rgb(0x33231c));
        }
        pn.fill(cx + 4.0, cy + ch / 2.0 - 4.0, 2.5, 8.0, 1.0, if i == now { rgb(0x180804) } else { c });
        pn.text(cx + 11.0, cy + ch / 2.0, 10.8, Al::Left, if i == now { rgb(0x180804) } else { between(pn.th.ink, c, 0.45) }, s.name);
    }
}

fn band(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, k: usize) {
    plate(pn, x, y, w, h);
    dial(pn, of(DRIVE1, k), x + 54.0, y + 52.0, 32.0, "Drive");
    for (i, (p, name)) in [(BIAS1, "Bias"), (DYN1, "Dynamics"), (TONE1, "Tone"), (MIX1, "Mix")].into_iter().enumerate() {
        dial(pn, of(p, k), x + 138.0 + 76.0 * i as f32, y + 46.0, 21.0, name);
    }
    for (i, (p, name)) in [(BACK1, "Feedback"), (PITCH1, "Its pitch"), (LEVEL1, "Level")].into_iter().enumerate() {
        dial(pn, of(p, k), x + 138.0 + 76.0 * i as f32, y + 128.0, 21.0, name);
    }
    let s = &STYLES[pn.pick_of(of(STYLE1, k)).min(STYLES.len() - 1)];
    pn.text(x + 54.0, y + 126.0, 12.0, Al::Mid, pn.th.second, &format!("Band {}", k + 1));
    pn.text(x + 54.0, y + 143.0, 10.5, Al::Mid, pn.th.dim, s.name);
    // Level before and after.
    let (mx, my) = (x + 356.0, y + 102.0);
    pn.meter(mx, my, 8.0, 58.0, pn.probe(k));
    pn.meter(mx + 13.0, my, 8.0, 58.0, pn.probe(6 + k));
    pn.text(mx + 10.0, my + 69.0, 9.5, Al::Mid, pn.th.dim, "in  out");
    pn.line((x + 12.0, y + h - 50.0), (x + w - 12.0, y + h - 50.0), 1.0, rgb(0x32241d));
    pn.text(x + 14.0, y + h - 26.0, 11.0, Al::Left, pn.th.dim, "Where");
    pn.choice(of(SIDE1, k), x + 54.0, y + h - 37.0, 250.0, 22.0);
    pn.switch_named(of(SOLO1, k), x + 318.0, y + h - 26.0, "Listen");
}

fn strip(pn: &mut Panel, x: f32, y: f32, h: f32) {
    // Six plates side by side: 104 + 2 · 196 + 178 + 250 + 104 and the gaps.
    let start = |k: usize| x + [0.0, 112.0, 316.0, 520.0, 706.0, 964.0][k];
    for (k, wide) in [104.0, 196.0, 196.0, 178.0, 250.0, 104.0].into_iter().enumerate() {
        plate(pn, start(k), y, wide, h);
    }
    let a = start(0);
    dial(pn, IN as usize, a + 29.0, y + 34.0, 17.0, "Input");
    dial(pn, HEAT as usize, a + 76.0, y + 34.0, 17.0, "Heat");
    for k in 0..2 {
        let a = start(1 + k);
        let p = |first: P| first as usize + 5 * k;
        pn.pick_bare(p(F1_KIND), a + 8.0, y + 9.0, 84.0);
        pn.pick_bare(p(F1_AT), a + 8.0, y + 36.0, 84.0);
        pn.text(a + 50.0, y + 74.0, 10.5, Al::Mid, pn.th.dim, ["Filter 1", "Filter 2"][k]);
        for (i, (q, name)) in [(F1_FREQ, "Pitch"), (F1_GAIN, "Gain"), (F1_Q, "Width")].into_iter().enumerate() {
            dial(pn, p(q), a + 107.0 + 34.0 * i as f32, y + 36.0, 12.0, name);
        }
    }
    let a = start(3);
    pn.pick_bare(BODY, a + 8.0, y + 9.0, 162.0);
    pn.text(a + 40.0, y + 74.0, 10.5, Al::Mid, pn.th.dim, "Body");
    dial(pn, BODY_SIZE as usize, a + 96.0, y + 52.0, 12.0, "Size");
    dial(pn, BODY_MIX as usize, a + 144.0, y + 52.0, 12.0, "Mix");
    let a = start(4);
    pn.fill(a + 8.0, y + 9.0, 140.0, 58.0, 2.0, rgb(0x080504));
    let one = 140.0 / STEPS as f32;
    let busy = pn.v(PULSE).abs() > 0.01;
    pn.fill(a + 8.0 + one * pn.probe(18).floor(), y + 9.0, one, 58.0, 0.0, clear(rgb(0xff8a30), if busy { 0.28 } else { 0.08 }));
    pn.line((a + 8.0, y + 38.0), (a + 148.0, y + 38.0), 1.0, clear(rgb(0xffb070), 0.25));
    pn.bars(PULSES, a + 8.0, y + 10.0, 140.0, 56.0, STEPS, (-1.0, 1.0), 0.0, hot(0.70));
    pn.text(a + 78.0, y + 77.0, 10.5, Al::Mid, pn.th.dim, "Rhythm of heat");
    pn.pick_bare(PULSE_SYNC, a + 156.0, y + 9.0, 86.0);
    dial(pn, PULSE as usize, a + 178.0, y + 52.0, 12.0, "Depth");
    dial(pn, PULSE_GLIDE as usize, a + 222.0, y + 52.0, 12.0, "Glide");
    let a = start(5);
    dial(pn, MIX as usize, a + 29.0, y + 34.0, 17.0, "Mix");
    dial(pn, OUT as usize, a + 76.0, y + 34.0, 17.0, "Output");
}

//! The face of Hammerwright: a grand piano from above, whose strings light up while they ring.

use super::P::*;
use super::{PER_KEY, VIEWS};
use wright_core::face::*;

const GOLD: Color32 = rgb(0xb8893c);

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    piano(pn, 16.0, 14.0, 724.0, 330.0);
    let x = 756.0;
    // Three pages of controls on the right.
    for (k, name) in ["Hammers", "Strings", "Every key", "Second"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, x + k as f32 * 97.0, 14.0, 93.0, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    match pn.num("tab") as usize {
        0 => {
            pn.group(x, 48.0, 388.0, 296.0, "");
            pn.pick(MODEL, x + 16.0, 76.0, 200.0);
            pn.slider(DYNAMICS, x + 234.0, 82.0, 138.0);
            pn.title(x + 16.0, 122.0, 14.0, Al::Left, th.accent, "Felt");
            felt(pn, x + 16.0, 136.0, 356.0, 92.0);
            pn.knobs(&[SOFT as usize, MEDIUM as usize, LOUD as usize], x + 46.0, 272.0, 23.0, 82.0);
            pn.line((x + 262.0, 246.0), (x + 262.0, 330.0), 1.0, th.line);
            pn.knobs(&[STRIKE as usize, KNOCK as usize], x + 294.0, 272.0, 19.0, 56.0);
        }
        1 => {
            pn.group(x, 48.0, 388.0, 296.0, "");
            let all = [SIZE, STIFF, STRETCH, UNISON, CHARACTER, DECAY, AFTER, CLANG, SYMPATHY, DUPLEX];
            for (k, p) in all.into_iter().enumerate() {
                let (c, r) = ((k % 5) as f32, (k / 5) as f32);
                pn.knob(p, x + 42.0 + c * 76.0, 98.0 + r * 88.0, 22.0);
            }
            pn.title(x + 16.0, 250.0, 14.0, Al::Left, th.accent, "Dampers");
            pn.knobs(&[DAMPER as usize, CORDA as usize, LIFT as usize, PEDAL as usize], x + 62.0, 290.0, 19.0, 88.0);
        }
        2 => every_key(pn, x, 48.0, 388.0, 296.0),
        _ => second(pn, x, 48.0, 388.0, 296.0),
    }

    // Sound board and microphones below.
    pn.group(16.0, 356.0, 420.0, 146.0, "Sound board");
    pn.knobs(&[BODY as usize, BRIGHT as usize, RING as usize, LID as usize, LEVEL as usize], 62.0, 430.0, 24.0, 82.0);
    pn.group(448.0, 356.0, 696.0, 146.0, "Microphones");
    pn.pick(VIEW, 466.0, 402.0, 140.0);
    pn.text(466.0, 446.0, 11.0, Al::Left, th.dim, "Seen from above; drag the");
    pn.text(466.0, 461.0, 11.0, Al::Left, th.dim, "microphones to move them.");
    stage(pn, 626.0, 368.0, 190.0, 122.0);
    pn.knobs(&[DISTANCE as usize, SPREAD as usize, ROOM as usize, ROOM_SIZE as usize], 868.0, 430.0, 24.0, 78.0);
    pn.keys(16.0, 518.0, 1128.0, 108.0, 21, 108);
}

/// The iron plate with all strings.
fn piano(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let ink = pn.th.ink;
    pn.surface(x, y, w, h, Surface::Wood, rgb(0x3a1c10));
    pn.fill(x, y, w, h, 0.0, clear(Color32::BLACK, 0.25));
    pn.frame(x, y, w, h, 5.0, 5.0, rgb(0x070505));
    // The outline of the case: long on the left, for the bass, and short on the right.
    let edge = |t: f32| {
        let s = t * t * (3.0 - 2.0 * t);
        y + 16.0 + (h - 104.0) * (0.72 * s + 0.10 * (1.0 - (1.0 - t).powi(3)))
    };
    let (x0, x1, base) = (x + 18.0, x + w - 18.0, y + h - 24.0);
    let mut outline = vec![pn.at(x0, base)];
    for k in 0..=40 {
        let t = k as f32 / 40.0;
        outline.push(pn.at(x0 + (x1 - x0) * t, edge(t)));
    }
    outline.push(pn.at(x1, base));
    draw::under(&pn.p, &outline[1..42], pn.at(0.0, base).y, rgb(0xd9ab58), rgb(0x8a6128));
    // Sound board seen between the ribs of the plate.
    let board: Vec<_> = (0..=40).map(|k| pn.at(x0 + 12.0 + (x1 - x0 - 24.0) * k as f32 / 40.0, edge(k as f32 / 40.0) + 13.0)).collect();
    draw::under(&pn.p, &board, pn.at(0.0, base - 62.0).y, rgb(0x6d4522), rgb(0x5a381b));
    for k in 1..5 {
        let t = k as f32 / 5.0 - 0.02;
        let bx = x0 + (x1 - x0) * t;
        pn.line((bx, edge(t) + 8.0), (bx - 8.0, base), 9.0, rgb(0x8d642b));
        pn.line((bx - 1.5, edge(t) + 8.0), (bx - 9.5, base), 5.0, rgb(0xcf9f4d));
    }
    // Bridge.
    let bridge: Vec<_> = (0..=40)
        .map(|k| {
            let t = 0.10 + 0.88 * k as f32 / 40.0;
            (x0 + (x1 - x0) * t, edge(t) + 30.0)
        })
        .collect();
    pn.path(&bridge, 8.0, rgb(0x2b1a0c));
    pn.path(&bridge, 5.0, rgb(0x9a6a35));
    for key in 21..=108usize {
        let t = (key as f32 - 21.0) / 87.0;
        let bx = x0 + 16.0 + (x1 - x0 - 32.0) * t;
        let top = edge(t.max(0.02)) + if key < 44 { 22.0 } else { 27.0 };
        // Bass strings cross the others.
        let slant = if key < 44 { 26.0 * (1.0 - t) } else { -10.0 * (1.0 - t) };
        let level = (pn.probe(key).max(pn.probe(128 + key)) * 9.0).sqrt().min(1.0);
        let (a, b) = ((bx + slant, top), (bx, base - 8.0));
        let copper = key < 44;
        let color = if copper { rgb(0xb66a35) } else { rgb(0xcfd2d6) };
        let strings = if key < 32 {
            1
        } else if key < 46 {
            2
        } else {
            3
        };
        for j in 0..strings {
            let o = (j as f32 - (strings - 1) as f32 / 2.0) * 1.5;
            pn.line((a.0 + o, a.1), (b.0 + o, b.1), if copper { 1.7 } else { 0.7 }, clear(color, 0.85));
        }
        if level > 0.02 {
            let swing = 5.0 * level;
            let points: Vec<_> = (0..=16)
                .map(|k| {
                    let q = k as f32 / 16.0;
                    let wave = (q * std::f32::consts::PI * 3.0).sin() * (pn.time as f32 * 31.0 + key as f32).sin();
                    (a.0 + (b.0 - a.0) * q + swing * wave, a.1 + (b.1 - a.1) * q)
                })
                .collect();
            pn.path(&points, 4.5, clear(rgb(0xffd27a), 0.22 * level));
            pn.path(&points, 1.4, clear(rgb(0xfff2cf), 0.35 + 0.65 * level));
        }
        // Damper.
        if key < 90 {
            let up = pn.shared.is_held(key as u8);
            pn.fill(bx - 2.7, base - 58.0 - if up { 7.0 } else { 0.0 }, 5.4, 15.0, 1.0, if up { rgb(0xefe6d6) } else { rgb(0x17120f) });
        }
        pn.circle(bx, base - 8.0, 1.7, rgb(0x2a2a2c));
        pn.circle(bx - 0.4, base - 8.4, 0.9, rgb(0xb8bcc2));
    }
    pn.grad(x0, base - 3.0, x1 - x0, 20.0, 0.0, rgb(0x6f1520), rgb(0x3b0a11));
    pn.title(x + w - 28.0, y + 30.0, 21.0, Al::Right, GOLD, "Hammerwright");
    pn.text(x + w - 28.0, y + 50.0, 10.5, Al::Right, clear(ink, 0.45), "every string is calculated");
}

/// How hard the felt is for soft and loud notes.
fn felt(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let (a, b, c) = (pn.v(SOFT), pn.v(MEDIUM), pn.v(LOUD));
    let at = move |t: f32| if t < 0.5 { a + (b - a) * t * 2.0 } else { b + (c - b) * (t * 2.0 - 1.0) };
    pn.line((x + 6.0, y + h / 2.0), (x + w - 6.0, y + h / 2.0), 1.0, clear(th.ink, 0.12));
    pn.plot(x + 6.0, y + 6.0, w - 12.0, h - 12.0, 61, th.accent, true, |k| 0.5 + 0.46 * at(k as f32 / 60.0));
    for (k, p) in [SOFT, MEDIUM, LOUD].into_iter().enumerate() {
        let (px, py) = (x + 6.0 + (w - 12.0) * k as f32 / 2.0, y + h / 2.0 - pn.v(p) * 0.46 * (h - 12.0));
        let r = pn.touch(("felt", k), Rect::from_center_size(pn.at(px, py), Vec2::splat(22.0)), Sense::drag());
        if r.dragged() {
            let n = pn.norm(p) - r.drag_delta().y / (h - 12.0);
            pn.set_norm(p as usize, n.clamp(0.0, 1.0));
        }
        pn.circle(px.clamp(x + 8.0, x + w - 8.0), py, if r.hovered() { 6.0 } else { 4.5 }, th.ink);
    }
    pn.text(x + 12.0, y + 11.0, 10.0, Al::Left, th.dim, "hard");
    pn.text(x + 12.0, y + h - 10.0, 10.0, Al::Left, th.dim, "soft");
    pn.text(x + w - 12.0, y + h - 10.0, 10.0, Al::Right, th.dim, "how hard you play →");
}

/// Another instrument beside, above or inside the first.
fn second(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    let mode = pn.pick_of(SECOND);
    pn.pick(MODEL, x + 16.0, y + 28.0, 170.0);
    pn.pick(MODEL2, x + 202.0, y + 28.0, 170.0);
    pn.text(x + 16.0, y + 74.0, 11.0, Al::Left, th.dim, "Use the second one as");
    pn.choice(SECOND, x + 16.0, y + 86.0, w - 32.0, 26.0);
    let (gx, gy, gw, gh) = (x + 16.0, y + 124.0, w - 32.0, 62.0);
    pn.glass(gx, gy, gw, gh);
    let blue = rgb(0x7fb2c9);
    let (balance, point, from) = (pn.v(BALANCE), pn.v(POINT), pn.v(FROM));
    let words = match mode {
        0 => "Only the first instrument plays.",
        1 => "Both play every note.",
        2 => "The second one plays the keys on the left.",
        3 => "The second one plays the hard notes.",
        _ => "One instrument with traits of both.",
    };
    // 52 small white keys in the colours of whoever plays them.
    for k in 0..52 {
        let t = k as f32 / 52.0;
        let key = 21.0 + 88.0 * t;
        let kx = gx + 8.0 + (gw - 16.0) * t;
        let kw = (gw - 16.0) / 52.0 - 1.0;
        let (first, other) = match mode {
            0 => (1.0, 0.0),
            1 => ((2.0 - 2.0 * balance).min(1.0), (2.0 * balance).min(1.0)),
            2 => ((key >= point) as u8 as f32, (key < point) as u8 as f32),
            3 => (from, 1.0 - from),
            _ => (1.0 - balance, balance),
        };
        let height = 28.0;
        match mode {
            4 => pn.fill(kx, gy + 8.0, kw, height, 1.0, between(th.accent, blue, balance)),
            3 => {
                pn.fill(kx, gy + 8.0, kw, height * (1.0 - from), 1.0, blue);
                pn.fill(kx, gy + 8.0 + height * (1.0 - from), kw, height * from, 1.0, th.accent);
            }
            _ => {
                pn.fill(kx, gy + 8.0, kw, height / 2.0 - 1.0, 1.0, clear(blue, 0.12 + 0.88 * other));
                pn.fill(kx, gy + 8.0 + height / 2.0, kw, height / 2.0, 1.0, clear(th.accent, 0.12 + 0.88 * first));
            }
        }
    }
    pn.text(gx + 10.0, gy + gh - 12.0, 10.5, Al::Left, th.dim, words);
    pn.knobs(&[BALANCE as usize, POINT as usize, FROM as usize, OCTAVE2 as usize], x + 62.0, y + 236.0, 23.0, 88.0);
}

/// Tables with one bar for each of the 88 keys.
fn every_key(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    let which = (pn.num("which") as usize).min(PER_KEY.len() - 1);
    for (k, (_, name, ..)) in PER_KEY.iter().enumerate() {
        let (c, r) = ((k % 4) as f32, (k / 4) as f32);
        if pn.button(name, x + 14.0 + c * 91.0, y + 12.0 + r * 27.0, 88.0, 24.0, which == k) {
            pn.set_num("which", k as f32);
        }
    }
    let (table, name, low, high) = PER_KEY[which];
    let (gx, gy, gw, gh) = (x + 14.0, y + 74.0, w - 28.0, h - 132.0);
    pn.glass(gx, gy, gw, gh);
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(th.ink, 0.15));
    let hit = pn.bars(table, gx + 5.0, gy + 5.0, gw - 10.0, gh - 10.0, 88, (low, high), 0.0, th.accent);
    let data = pn.shared.array(table).unwrap_or_else(|| vec![0.0; 88]);
    let text = match hit {
        Some(k) => {
            let key = k + 21;
            let v = data.get(k).copied().unwrap_or(0.0);
            let unit = match which {
                0 => format!("{v:+.1} dB"),
                1 => format!("{v:+.1} cents"),
                _ => format!("{:+.0} %", v * 100.0),
            };
            format!("{}{}: {unit}", wright_core::NOTES[key % 12], key / 12 - 1)
        }
        None => format!("Draw the {} of each key", name.to_lowercase()),
    };
    pn.text(gx, y + h - 40.0, 11.5, Al::Left, if hit.is_some() { th.accent } else { th.dim }, &text);
    let by = y + h - 30.0;
    if pn.button("Smooth", x + w - 210.0, by - 6.0, 62.0, 24.0, false) {
        let s: Vec<f32> = (0..88usize).map(|k| (0..5usize).map(|j| data[(k + j).saturating_sub(2).min(87)]).sum::<f32>() / 5.0).collect();
        pn.shared.set_array(table, s);
        pn.mem.touched = true;
    }
    if pn.button("Chance", x + w - 144.0, by - 6.0, 62.0, 24.0, false) {
        let seed = (pn.time * 1000.0) as u32;
        let mut rng = wright_dsp::Rng::new(seed | 1);
        pn.shared.set_array(table, data.iter().map(|v| (v + rng.bell() * (high - low) * 0.05).clamp(low, high)).collect());
        pn.mem.touched = true;
    }
    if pn.button("Reset", x + w - 78.0, by - 6.0, 62.0, 24.0, false) {
        pn.shared.set_array(table, vec![0.0; 88]);
        pn.mem.touched = true;
    }
}

/// Where the microphones stand around the piano.
fn stage(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let (cx, cy) = (x + w * 0.40, y + h * 0.30);
    let case = [(-26.0, 22.0), (-26.0, -20.0), (-16.0, -24.0), (-6.0, -16.0), (2.0, 0.0), (18.0, 8.0), (26.0, 12.0), (26.0, 22.0)];
    let points: Vec<_> = case.iter().map(|q| (cx + q.0 * 1.2, cy + q.1 * 1.1)).collect();
    // The outline is not convex, so it is painted in two pieces.
    pn.shape(&[points[0], points[1], points[2], points[3], points[4], (points[4].0, points[0].1)], rgb(0x2c211c));
    pn.shape(&[(points[4].0, points[0].1), points[4], points[5], points[6], points[7]], rgb(0x2c211c));
    let mut closed = points.clone();
    closed.push(points[0]);
    pn.path(&closed, 1.2, GOLD);
    pn.fill(cx - 29.0, cy + 25.0, 58.0, 5.0, 1.0, rgb(0xe9e3d6));
    let (view, d, s) = (pn.pick_of(VIEW), pn.v(DISTANCE), pn.v(SPREAD));
    let (dx, dy, base, gap) = [
        (0.0, 1.0, 30.0, 24.0),
        (0.9, 0.5, 46.0, 14.0),
        (0.1, -0.1, 4.0, 22.0),
        (-0.1, -0.2, 0.0, 14.0),
        (0.9, 0.7, 60.0, 0.0),
        (0.8, 0.6, 30.0, 34.0),
    ][view.min(5)];
    let far = base + d * 34.0;
    let (mx, my) = (cx + dx * far, cy + dy * far);
    let r = pn.touch("mics", pn.rect(x, y, w, h), Sense::click_and_drag());
    if r.dragged() {
        let m = r.drag_delta();
        let along = (m.x * dx + m.y * dy) / 60.0;
        pn.set_norm(DISTANCE as usize, (d + along).clamp(0.0, 1.0));
        let across = (m.x * dy.abs() - m.y * dx.abs() * 0.4) / 90.0;
        pn.set_norm(SPREAD as usize, (s + across).clamp(0.0, 1.0));
    }
    let off = gap * (0.2 + 0.8 * s);
    let (px, py) = if dy.abs() > 0.8 { (1.0, 0.0) } else { (0.5, -0.85) };
    for side in [-1.0, 1.0] {
        if view == 4 && side > 0.0 {
            continue;
        }
        let (ax, ay) = ((mx + px * off * side).clamp(x + 8.0, x + w - 8.0), (my + py * off * side).clamp(y + 8.0, y + h - 8.0));
        pn.glow(ax, ay, 14.0, clear(th.accent, 0.5));
        pn.circle(ax, ay, 4.5, th.accent);
        pn.circle(ax, ay, 2.0, rgb(0x1a1310));
    }
    pn.text(x + w - 8.0, y + h - 10.0, 10.0, Al::Right, th.dim, VIEWS[view.min(5)]);
}

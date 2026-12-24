//! The face of Duckwright: a poster with two shapes. The green one is the sound that needs room,
//! the red one is moved. Where both want the same place it gets dark.

use super::P::*;
use super::make::band_hz;
use super::*;

const RED: Color32 = rgb(0xe2532f);
const GREEN: Color32 = rgb(0x14746f);
const BOTH: Color32 = rgb(0x4a2420);
const INK: Color32 = rgb(0x26221d);

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    shapes(pn, 20.0, 18.0, 1016.0, 300.0);
    // How much every part of the spectrum counts.
    pn.fill(20.0, 326.0, 1016.0, 44.0, 0.0, rgb(0xe7dac0));
    pn.line((20.0, 348.0), (1036.0, 348.0), 1.0, clear(INK, 0.25));
    let hit = pn.bars(WEIGHT, 20.0, 328.0, 1016.0, 40.0, WEIGHTS, (0.0, 2.0), 1.0, rgb(0xe9b44c));
    let text = match hit {
        Some(k) => format!("{:.0} %", 100.0 * pn.shared.array(WEIGHT).and_then(|t| t.get(k).copied()).unwrap_or(1.0)),
        None => "Draw how much each part counts, right button resets".into(),
    };
    pn.text(28.0, 337.0, 10.5, Al::Left, INK, &text);

    let top = 382.0;
    // The dial: a red circle that a green one pushes away.
    dial(pn, AMOUNT, 104.0, top + 104.0, 76.0);
    head(pn, 206.0, top, 296.0, "What");
    pn.choice(WAY, 205.0, top + 24.0, 298.0, 25.0);
    for (k, (p, name)) in [(RANGE, "At most"), (LEVEL, "Starts at"), (CLASH, "Clash only"), (TOGETHER, "As one"), (BLUR, "Soft edges")]
        .into_iter()
        .enumerate()
    {
        parts::short(pn, p, name, 234.0 + k as f32 * 60.0, top + 92.0, 20.0);
    }
    pn.text(206.0, top + 154.0, 11.0, Al::Left, th.dim, "Bands");
    pn.choice(BANDS, 250.0, top + 143.0, 252.0, 23.0);
    small(pn, 206.0, top + 196.0, SELF);

    head(pn, 524.0, top, 262.0, "When");
    pn.knobs(&[ATTACK as usize, HOLD as usize, RELEASE as usize], 556.0, top + 58.0, 20.0, 78.0);
    let live = parts::way(pn, 0).0 == 2;
    pn.knob(SLOW, 556.0, top + 130.0, 20.0);
    pn.knob(AHEAD, 634.0, top + 130.0, 20.0);
    if live {
        pn.text(634.0, top + 176.0, 10.0, Al::Mid, RED, "not in Live");
    }
    let frozen = pn.on(FREEZE);
    if pn.button("Freeze", 676.0, top + 116.0, 74.0, 28.0, frozen) {
        pn.set(FREEZE, !frozen as u8 as f32);
    }

    head(pn, 808.0, top, 228.0, "Where and how");
    pn.pick_bare(PLACE, 808.0, top + 24.0, 122.0);
    pn.slider(LINK, 808.0, top + 62.0, 106.0);
    pn.slider(FOCUS, 808.0, top + 94.0, 106.0);
    pn.pick_bare(LISTEN, 936.0, top + 24.0, 100.0);
    pn.slider(MIX, 930.0, top + 62.0, 106.0);
    pn.slider(TRIM, 930.0, top + 94.0, 106.0);
    pn.slider(GAIN, 808.0, top + 126.0, 106.0);
    pn.choice(QUALITY, 929.0, top + 119.0, 108.0, 20.0);
    parts::way_buttons(pn, 0, 807.0, top + 156.0, 230.0, 23.0);
}

fn head(pn: &Panel, x: f32, y: f32, w: f32, name: &str) {
    pn.fill(x, y, w, 3.0, 0.0, INK);
    pn.title(x, y + 13.0, 14.0, Al::Left, INK, name);
}

/// A switch as a square that is filled or not.
fn small(pn: &mut Panel, x: f32, y: f32, p: P) {
    let name = pn.defs[p as usize].name;
    pn.switch_named(p, x, y, name);
}

fn dial(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    pn.circle(x, y, r, RED);
    // The green disc comes in from the left as the knob is turned up.
    let clip = pn.p.clone();
    pn.p = pn.p.with_clip_rect(pn.rect(x - r, y - r, 2.0 * r, 2.0 * r));
    let gx = x - r * (2.0 - 1.2 * n);
    lens(pn, (gx, y, r * 0.98), (x, y, r));
    pn.p = clip;
    pn.ring(x, y, r + 5.0, 2.0, INK);
    let a = (0.375 + 0.75 * n) * std::f32::consts::TAU;
    pn.line((x + a.cos() * (r + 5.0), y + a.sin() * (r + 5.0)), (x + a.cos() * (r - 14.0), y + a.sin() * (r - 14.0)), 5.0, INK);
    pn.title(x + 8.0, y - 4.0, 38.0, Al::Mid, rgb(0xfbf6ea), &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x + 8.0, y + 24.0, 12.0, Al::Mid, rgb(0xfbf6ea), pn.defs[i].name);
    parts::turn(pn, i, x, y, r);
}

/// The part that two discs share, painted green.
fn lens(pn: &Panel, a: (f32, f32, f32), b: (f32, f32, f32)) {
    let d = b.0 - a.0;
    if d >= a.2 + b.2 || d <= 1.0 {
        return;
    }
    // Distance from the middle of the first disc to the line through both corners.
    let m = (d * d + a.2 * a.2 - b.2 * b.2) / (2.0 * d);
    let h = (a.2 * a.2 - m * m).max(0.0).sqrt();
    let (from_a, from_b) = (h.atan2(m), h.atan2(d - m));
    let mut all: Vec<(f32, f32)> =
        (0..=24).map(|k| from_a * (k as f32 / 12.0 - 1.0)).map(|t| (a.0 + a.2 * t.cos(), a.1 + a.2 * t.sin())).collect();
    all.extend((1..24).map(|k| from_b * (1.0 - k as f32 / 12.0)).map(|t| (b.0 - b.2 * t.cos(), b.1 + b.2 * t.sin())));
    pn.shape(&all, GREEN);
}

fn shapes(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.fill(x, y, w, h, 0.0, th.glass);
    let fx = |f: f32| x + w * ((f / 25.0).ln() / 800f32.ln()).clamp(0.0, 1.0);
    for (f, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10_000.0, "10k")]
    {
        pn.line((fx(f), y), (fx(f), y + h), 1.0, clear(INK, 0.10));
        pn.text(fx(f) + 4.0, y + h / 2.0, 9.5, Al::Left, clear(INK, 0.45), name);
    }
    let state = pn.probe(AT_STATE) as usize;
    let columns = (pn.probe(AT_STATE + 1) as usize).clamp(1, COLUMNS);
    let step = w / columns as f32;
    let gap = if columns > 40 { 0.0 } else { 1.5 };
    let tall = |db: f32| ((db + 78.0) / 72.0).clamp(0.0, 1.0) * h * 0.66;
    let split = pn.v(LINK) < 0.999 || pn.v(FOCUS) != 0.0;
    for k in 0..columns {
        let cx = x + k as f32 * step;
        let f = band_hz(k, columns);
        // Loud lows would hide the rest.
        let lift = 2.5 * (f / 1000.0).log2();
        let side = tall(pn.probe(AT_SIDE + k) + lift);
        let main = pn.probe(AT_MAIN + k) + lift;
        let (a, b) = (pn.probe(AT_MOVE + k), pn.probe(AT_MOVE + COLUMNS + k));
        let moved = if split { if a.abs() > b.abs() { a } else { b } } else { a };
        let after = if main < -78.0 { 0.0 } else { tall(main + moved) };
        let before = tall(main);
        let (cw, cy) = (step - gap, y + h);
        if state > 0 {
            pn.fill(cx, y, cw, side, 0.0, GREEN);
        }
        pn.fill(cx, cy - after, cw, after, 0.0, RED);
        let over = after + side - h;
        if over > 0.0 && state > 0 {
            pn.fill(cx, cy - after, cw, over, 0.0, BOTH);
        }
        if (before - after).abs() > 1.0 {
            // Where it was before.
            let (from, to) = (cy - before, cy - after);
            pn.fill(cx, from.min(to), cw, (to - from).abs(), 0.0, clear(RED, 0.20));
            pn.fill(cx, from - 1.0, cw, 2.0, 0.0, RED);
        }
    }
    // The part of the spectrum that is worked on.
    for (p, left) in [(LOW, true), (HIGH, false)] {
        let at = fx(pn.v(p));
        if left {
            pn.fill(x, y, (at - x).max(0.0), h, 0.0, clear(rgb(0xf1e7d3), 0.72));
        } else {
            pn.fill(at, y, (x + w - at).max(0.0), h, 0.0, clear(rgb(0xf1e7d3), 0.72));
        }
        let hit = pn.touch(("edge", left), pn.rect(at - 9.0, y, 18.0, h), Sense::click_and_drag());
        if hit.dragged() {
            let to = 25.0 * 800f32.powf(((at + hit.drag_delta().x - x) / w).clamp(0.0, 1.0));
            pn.set(p, if to < 26.0 { 20.0 } else { to });
        }
        if hit.double_clicked() {
            let d = pn.defs[p as usize].default();
            pn.set(p, d);
        }
        let near = hit.hovered() || hit.dragged();
        let ex = at.clamp(x + 1.5, x + w - 1.5);
        pn.line((ex, y), (ex, y + h), if near { 4.0 } else { 3.0 }, INK);
        let gy = y + h * 0.82;
        let s = if left { 1.0 } else { -1.0 };
        pn.shape(&[(ex, gy - 11.0), (ex + 13.0 * s, gy), (ex, gy + 11.0)], INK);
        if near {
            pn.fill(ex + if left { 16.0 } else { -84.0 }, gy - 11.0, 68.0, 22.0, 0.0, INK);
            let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
            pn.text(ex + if left { 50.0 } else { -50.0 }, gy, 11.5, Al::Mid, th.glass, &text);
        }
    }
    // Numbers for the band under the mouse.
    let o = pn.at(0.0, 0.0);
    if let Some(q) = pn.ui.input(|i| i.pointer.hover_pos()).map(|q| (q.x - o.x, q.y - o.y)) {
        if q.0 > x && q.0 < x + w && q.1 > y && q.1 < y + h && state > 1 {
            let k = (((q.0 - x) / step) as usize).min(columns - 1);
            let f = band_hz(k, columns);
            let level = |at: usize| {
                let l = pn.probe(at + k);
                if l < -100.0 { "silent".to_owned() } else { format!("{l:.0} dB") }
            };
            let hz = if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.2} kHz", f / 1000.0) };
            let text =
                format!("{hz}: this track {}, the other {}, moved by {:+.1} dB", level(AT_MAIN), level(AT_SIDE), pn.probe(AT_MOVE + k));
            pn.fill(x + 10.0, y + 10.0, 372.0, 22.0, 0.0, INK);
            pn.text(x + 20.0, y + 21.0, 11.5, Al::Left, rgb(0xfbf6ea), &text);
        }
    }
    tag(pn, x + w - 142.0, y + 10.0, 132.0, GREEN, ["Not connected", "Silent", "Itself", "Needs the room"][state.min(3)]);
    tag(pn, x + w - 142.0, y + h - 32.0, 132.0, RED, "This track");
    if state < 2 {
        let (bx, by, bw, bh) = (x + w / 2.0 - 250.0, y + 74.0, 500.0, 112.0);
        pn.fill(bx, by, bw, bh, 0.0, INK);
        pn.circle(bx + 56.0, by + 56.0, 30.0, GREEN);
        pn.fill(bx + 53.0, by + 26.0, 6.0, 60.0, 0.0, INK);
        let (a, b) = if state == 0 {
            ("Nothing is connected", "Send the track that needs room into the second input")
        } else {
            ("The second input is silent", "It is connected, but nothing is coming in right now")
        };
        pn.title(bx + 108.0, by + 34.0, 24.0, Al::Left, rgb(0xfbf6ea), a);
        pn.text(bx + 108.0, by + 62.0, 12.5, Al::Left, rgb(0xe7dac0), b);
        pn.text(
            bx + 108.0,
            by + 81.0,
            12.5,
            Al::Left,
            rgb(0xe7dac0),
            if state == 0 {
                "(side chain) of this plugin. Until then the sound passes unchanged."
            } else {
                "in, so this track keeps all of its room."
            },
        );
    }
    pn.frame(x, y, w, h, 0.0, 3.0, INK);
}

fn tag(pn: &Panel, x: f32, y: f32, w: f32, color: Color32, name: &str) {
    pn.fill(x, y, w, 22.0, 0.0, color);
    pn.frame(x, y, w, 22.0, 0.0, 1.5, INK);
    pn.text(x + w / 2.0, y + 11.0, 11.5, Al::Mid, rgb(0xfbf6ea), name);
}

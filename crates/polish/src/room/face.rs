//! The face of Duckwright: a printed poster with two combs of paper. The green fingers hang from above
//! and are the sound that needs room, the red ones stand below and are moved. A sun rises where the
//! most room is made. Where both want the same place it gets dark.

use super::P::*;
use super::make::band_hz;
use super::*;
use crate::parts;
use wright_core::face::light;

const RED: Color32 = rgb(0xe2532f);
const GREEN: Color32 = rgb(0x14746f);
const BOTH: Color32 = rgb(0x4a2420);
const INK: Color32 = rgb(0x26221d);
const SUN: Color32 = rgb(0xe9b44c);
const PALE: Color32 = rgb(0xfbf6ea);
/// The red under small letters, dark enough to read them.
const PRINT: Color32 = rgb(0xc3401e);

pub fn draw(pn: &mut Panel) {
    pn.th.dim = rgb(0x6a6054);
    let th = pn.th;
    shapes(pn, 20.0, 18.0, 1016.0, 300.0);
    // How much every part of the spectrum counts.
    light::hollow(&pn.p, pn.rect(20.0, 326.0, 1016.0, 44.0), 0.0, rgb(0xe7dac0), 5.0);
    pn.line((20.0, 348.0), (1036.0, 348.0), 1.0, clear(INK, 0.25));
    let hit = pn.bars(WEIGHT, 20.0, 328.0, 1016.0, 40.0, WEIGHTS, (0.0, 2.0), 1.0, rgb(0xe9b44c));
    let text = match hit {
        Some(k) => format!("{:.0} %", 100.0 * pn.shared.array(WEIGHT).and_then(|t| t.get(k).copied()).unwrap_or(1.0)),
        None => "Draw how much each part counts, right button resets".into(),
    };
    pn.text(28.0, 337.0, 11.0, Al::Left, INK, &text);

    let top = 382.0;
    // The dial: a red circle that a green one pushes away.
    dial(pn, AMOUNT, 104.0, top + 104.0, 76.0);
    head(pn, 206.0, top, 296.0, "What");
    pn.choice(WAY, 205.0, top + 24.0, 298.0, 25.0);
    for (k, (p, name)) in [(RANGE, "At most"), (LEVEL, "Starts at"), (CLASH, "Clash only"), (TOGETHER, "As one"), (BLUR, "Soft edges")]
        .into_iter()
        .enumerate()
    {
        // How far and from where on is what one sets first.
        let (kx, ky, r) =
            if k < 2 { (236.0 + k as f32 * 68.0, top + 88.0, 26.0) } else { (314.0 + k as f32 * 54.5 - 54.0, top + 97.0, 17.0) };
        parts::short(pn, p, name, kx + if k == 4 { 2.0 } else { 0.0 }, ky, r);
    }
    pn.text(206.0, top + 154.0, 11.0, Al::Left, th.dim, "Bands");
    pn.choice(BANDS, 250.0, top + 142.0, 252.0, 24.0);
    small(pn, 206.0, top + 196.0, SELF);

    head(pn, 524.0, top, 262.0, "When");
    pn.knob(ATTACK, 556.0, top + 55.0, 25.0);
    pn.knob(HOLD, 634.0, top + 62.0, 18.0);
    pn.knob(RELEASE, 712.0, top + 55.0, 25.0);
    let live = parts::way(pn, 0).0 == 2;
    pn.knob(SLOW, 556.0, top + 136.0, 18.0);
    pn.knob(AHEAD, 634.0, top + 136.0, 18.0);
    if live {
        pn.text(634.0, top + 184.0, 11.0, Al::Mid, PRINT, "not in Live");
    }
    let frozen = pn.on(FREEZE);
    if pn.button("Freeze", 676.0, top + 122.0, 74.0, 28.0, frozen) {
        pn.set(FREEZE, !frozen as u8 as f32);
    }

    head(pn, 808.0, top, 228.0, "Where and how");
    pn.pick_bare(PLACE, 808.0, top + 24.0, 122.0);
    pn.slider(LINK, 808.0, top + 62.0, 106.0);
    pn.slider(FOCUS, 808.0, top + 94.0, 106.0);
    pn.pick_bare(LISTEN, 936.0, top + 24.0, 100.0);
    pn.slider(MIX, 930.0, top + 62.0, 106.0);
    pn.slider(TRIM, 930.0, top + 94.0, 106.0);
    pn.slider(GAIN, 808.0, top + 126.0, 94.0);
    pn.choice(QUALITY, 909.0, top + 115.0, 128.0, 24.0);
    parts::way_buttons(pn, 0, 807.0, top + 155.0, 230.0, 24.0);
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
    let mid = pn.at(x, y);
    light::shadow_round(&pn.p, mid, r + 5.0, 12.0, 0.36);
    pn.circle(x, y, r + 5.0, PALE);
    disc(&pn.p, mid, r, rgb(0xd44a26));
    // The green disc comes in from the left as the knob is turned up.
    let gx = x - r * (2.0 - 1.2 * n);
    lens(pn, (gx + 7.0, y + 4.0, r * 0.98), (x, y, r), light::tone(-0.10));
    lens(pn, (gx + 4.0, y + 2.0, r * 0.98), (x, y, r), light::tone(-0.14));
    lens(pn, (gx, y, r * 0.98), (x, y, r), GREEN);
    pn.ring(x, y, r + 5.0, 2.0, INK);
    let a = (0.375 + 0.75 * n) * std::f32::consts::TAU;
    pn.line((x + a.cos() * (r + 5.0), y + a.sin() * (r + 5.0)), (x + a.cos() * (r - 14.0), y + a.sin() * (r - 14.0)), 5.0, INK);
    pn.title(x + 8.0, y - 4.0, 40.0, Al::Mid, Color32::WHITE, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x + 8.0, y + 25.0, 13.0, Al::Mid, Color32::WHITE, pn.defs[i].name);
    parts::turn(pn, i, x, y, r);
}

/// A flat disc in the light: brighter at the upper left.
fn disc(p: &Painter, c: Pos2, r: f32, color: Color32) {
    p.circle_filled(c, r, color);
    let r = r - 0.7;
    light::field(p, Rect::from_center_size(c, Vec2::splat(2.0 * r)), r, 2, 24, |u, v| light::tone(0.16 - 0.10 * u - 0.24 * v));
}

/// The part that two discs share.
fn lens(pn: &Panel, a: (f32, f32, f32), b: (f32, f32, f32), color: Color32) {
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
    pn.shape(&all, color);
}

/// One finger of a comb between two heights: a strip of paper with a round tip.
fn finger(pn: &Panel, x: f32, w: f32, top: f32, bottom: f32, color: Color32, rich: bool) {
    let r = pn.rect(x, top, w, bottom - top);
    if rich {
        light::lit_box(&pn.p, r, w * 0.5, color, 0.11);
    } else {
        pn.p.rect_filled(r, (w * 0.5).min(4.0), color);
    }
}

/// The soft shadows of a whole comb in one mesh. `foot` is the middle of a finger at the edge it
/// grows from, `long` how far it reaches, upwards for negative numbers.
fn shade_comb(pn: &Panel, n: usize, foot: impl Fn(usize) -> (f32, f32), r: f32, long: impl Fn(usize) -> f32, strength: f32) {
    const ACROSS: [f32; 9] = [-1.2, -0.95, -0.75, -0.4, 0.0, 0.4, 0.75, 0.95, 1.2];
    parts::weave(&pn.p, n * ACROSS.len(), 3, |i, j| {
        let (k, t) = (i / ACROSS.len(), ACROSS[i % ACROSS.len()]);
        let ((x, y), long) = (foot(k), long(k));
        let round = r * (1.0 - (1.0 - t * t).max(0.0).sqrt());
        let inside = if t.abs() > 1.0 { 0.0 } else { strength };
        let (down, a) = [(0.0, inside), (long.abs() - round - 4.0, inside), (long.abs() - round + 5.0, 0.0)][j];
        (pn.at(x + r * t, y + long.signum() * down.max(0.0)), light::tone(-a))
    });
}

fn shapes(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let field = pn.rect(x, y, w, h);
    light::shadow(&pn.p, field, 0.0, 10.0, 0.30);
    light::field(&pn.p, field, 0.0, 2, 4, |u, v| shade(th.glass, 0.35 - 0.05 * v - 0.03 * u));
    let sway = pn.sway(field);
    let fx = |f: f32| x + w * ((f / 25.0).ln() / 800f32.ln()).clamp(0.0, 1.0);
    let state = pn.probe(AT_STATE) as usize;
    let columns = (pn.probe(AT_STATE + 1) as usize).clamp(1, COLUMNS);
    let step = w / columns as f32;
    let tall = |db: f32| ((db + 78.0) / 72.0).clamp(0.0, 1.0) * h * 0.66;
    let split = pn.v(LINK) < 0.999 || pn.v(FOCUS) != 0.0;
    struct Finger {
        side: f32,
        before: f32,
        after: f32,
    }
    let (mut most, mut place, mut mass, mut room) = ((0.0f32, 0), 0.0, 0.0f32, 0.0f32);
    let all: Vec<Finger> = (0..columns)
        .map(|k| {
            // Loud lows would hide the rest.
            let lift = 2.5 * (band_hz(k, columns) / 1000.0).log2();
            let main = pn.probe(AT_MAIN + k) + lift;
            let (a, b) = (pn.probe(AT_MOVE + k), pn.probe(AT_MOVE + COLUMNS + k));
            let moved = if split && b.abs() > a.abs() { b } else { a };
            if main > -72.0 && state > 1 {
                if moved.abs() > f32::abs(most.0) {
                    most = (moved, k);
                }
                let much = moved.abs().min(24.0);
                (place, mass, room) = (place + much * (k as f32 + 0.5), mass + much, room.max(much));
            }
            let after = if main < -78.0 { 0.0 } else { tall(main + moved) };
            Finger { side: if state > 0 { tall(pn.probe(AT_SIDE + k) + lift) } else { 0.0 }, before: tall(main), after }
        })
        .collect();

    let clip = pn.p.clone();
    pn.p = pn.p.with_clip_rect(field.intersect(pn.p.clip_rect()));
    // ---- the sun: where room is made, and how much ----
    let to = if mass > 1.0 { x + place / mass * step } else { x + w * 0.5 };
    let sx = pn.smooth("sun place", to.clamp(x + 150.0, x + w - 150.0), 0.35) - 9.0 * sway.x;
    let size = 96.0 + 66.0 * pn.smooth("sun size", (room / 12.0).min(1.0), 0.22);
    let sun = pn.at(sx, y + h * 0.5 - 5.0 * sway.y);
    light::halo(&pn.p, sun, size, size * 0.55, clear(SUN, 0.30));
    disc(&pn.p, sun, size, between(SUN, th.glass, 0.12));

    let round = step * 0.5;
    let (rich, gap) = (columns <= 64, if step > 12.0 { 3.0 } else { step * 0.12 });
    let fw = step - gap;
    // Without sound short tips are left, a row of half circles.
    let tip = round.min(12.0) + 5.0;
    let floor = y + h;
    // The red comb stands a little behind the green one.
    let (rx, gx) = (1.5 * sway.x, 4.0 * sway.x);
    if rich {
        // The shadow of a finger lies on the paper behind it.
        shade_comb(pn, columns, |k| (x + (k as f32 + 0.5) * step + rx + 4.0, floor), fw * 0.5, |k| 3.0 - all[k].after.max(tip), 0.13);
    }
    for (k, f) in all.iter().enumerate() {
        let cx = x + k as f32 * step + gap * 0.5 + rx;
        let (before, after) = (f.before.max(tip), f.after.max(tip));
        if before - after > 1.0 {
            // Where it was before: only the print of it is left.
            pn.fill(cx, floor - before, fw, before + 30.0, fw * 0.5, between(RED, th.glass, 0.66));
            if rich {
                pn.frame(cx, floor - before, fw, before + 30.0, fw * 0.5, 1.5, clear(RED, 0.75));
            } else {
                pn.fill(cx, floor - before - 1.0, fw, 2.0, 0.0, RED);
            }
        }
        finger(pn, cx, fw, floor - after, floor + 30.0, RED, rich);
        if after - before > 1.0 {
            // It was lifted by so much.
            pn.fill(cx + fw * 0.3, floor - before, fw * 0.4, 2.0, 1.0, clear(PALE, 0.9));
        }
    }
    if state > 0 {
        if rich {
            shade_comb(pn, columns, |k| (x + (k as f32 + 0.5) * step + gx + 4.5, y), fw * 0.5, |k| all[k].side.max(tip) + 8.0, 0.24);
        }
        for (k, f) in all.iter().enumerate() {
            let cx = x + k as f32 * step + gap * 0.5 + gx;
            let long = f.side.max(tip);
            finger(pn, cx, fw, y - 30.0, y + long, GREEN, rich);
            // Both want the same place: the two colours are printed on top of each other.
            let over = f.after + f.side - h;
            if over > 2.0 {
                finger(pn, cx, fw, y + long - over.max(fw), y + long, BOTH, rich);
            }
        }
    }
    for (f, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10_000.0, "10k")]
    {
        let wide = 11.0 + 6.5 * name.len() as f32;
        pn.fill(fx(f) - wide / 2.0, y + h * 0.5 - 8.0, wide, 16.0, 8.0, clear(PALE, 0.86));
        pn.text(fx(f), y + h * 0.5, 11.0, Al::Mid, INK, name);
    }
    pn.p = clip;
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
    // Numbers for the band under the mouse, else for the one that is moved most.
    let mut told = false;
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
            pn.text(x + 20.0, y + 21.0, 11.5, Al::Left, PALE, &text);
            told = true;
        }
    }
    if !told && most.0.abs() > 0.4 {
        let f = band_hz(most.1, columns);
        let hz = if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.1} kHz", f / 1000.0) };
        pn.fill(x + 10.0, y + 10.0, 152.0, 22.0, 0.0, INK);
        pn.text(x + 86.0, y + 21.0, 11.5, Al::Mid, PALE, &format!("{:+.1} dB at {hz}", most.0));
    }
    tag(pn, x + w - 142.0, y + 10.0, 132.0, GREEN, ["Not connected", "Silent", "Itself", "Needs the room"][state.min(3)]);
    tag(pn, x + w - 142.0, y + h - 32.0, 132.0, PRINT, "This track");
    if state < 2 {
        let (bx, by, bw, bh) = (x + w / 2.0 - 250.0, y + 74.0, 500.0, 112.0);
        let card = pn.rect(bx, by, bw, bh);
        light::shadow(&pn.p, card, 0.0, 14.0, 0.45);
        light::lit_box(&pn.p, card, 0.0, INK, 0.05);
        disc(&pn.p, pn.at(bx + 56.0, by + 56.0), 30.0, GREEN);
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

//! The window of the bands: a bright poster. Every band is a coloured column in which one takes
//! hold of the lines and of the fields above and below them.

use super::{B, Law, P, PER, at, borders, cell};
use crate::kit::hand::{begin, end, fine, hz_text, inside, slide};
use crate::kit::scope::{DOTS, dot_hz};
use crate::kit::split::MOST;
use wright_core::face::*;

const W: f32 = 1140.0;
const TOP: f32 = 44.0;
const H: f32 = 348.0;
const LOW: f32 = TOP + H;
const INK: u32 = 0x1d1b22;
/// Level at the bottom of the columns.
const DEEP: f32 = 72.0;

const COLORS: [u32; MOST] = [0xf0563a, 0xf7b32b, 0x35b37e, 0x2f86e0, 0x8659d6, 0xe85a9b];

fn x_of(f: f32) -> f32 {
    W * (f / 20.0).ln() / 1000f32.ln()
}

fn hz_at(x: f32) -> f32 {
    20.0 * 1000f32.powf(x / W)
}

fn y_of(level: f32) -> f32 {
    TOP + H * (-level / DEEP).clamp(0.0, 1.0)
}

fn paper(c: Color32, share: f32) -> Color32 {
    between(rgb(0xffffff), c, share)
}

/// The band whose settings are shown below.
fn chosen(pn: &Panel, count: usize) -> usize {
    (pn.num("band") as usize).clamp(1, count) - 1
}

pub fn draw(pn: &mut Panel) {
    let (cuts, count) = borders(|i| pn.v(i));
    let cuts = cuts[..count - 1].to_vec();
    strip(pn, count);
    columns(pn, &cuts, count);
    edges(pn, &cuts);
    band(pn, chosen(pn, count), count);
    all_bands(pn);
}

/// Sets the borders and where every band takes its settings from.
fn arrange(pn: &mut Panel, cuts: &[f32], from: &[usize]) {
    let old: Vec<Vec<f32>> = (0..MOST).map(|b| (0..PER).map(|k| pn.v(at(b, B::ON) + k)).collect()).collect();
    let put = |pn: &mut Panel, i: usize, v: f32| {
        if (pn.v(i) - v).abs() > 1e-6 * v.abs().max(1.0) {
            pn.set(i, v);
        }
    };
    for (k, f) in cuts.iter().enumerate() {
        put(pn, P::X1 as usize + k, *f);
    }
    for (b, source) in from.iter().enumerate() {
        for k in 0..PER {
            put(pn, at(b, B::ON) + k, old[*source][k]);
        }
    }
    put(pn, P::COUNT as usize, from.len() as f32 - 1.0);
}

fn strip(pn: &mut Panel, count: usize) {
    let th = pn.th;
    pn.choice(P::COUNT, 16.0, 10.0, 168.0, 24.0);
    pn.text(192.0, 22.0, 11.5, Al::Left, th.dim, "bands");
    pn.pick_bare(P::SLOPE, 240.0, 11.0, 96.0);
    pn.choice(P::PHASE, 346.0, 10.0, 150.0, 24.0);
    pn.text(512.0, 22.0, 11.5, Al::Left, th.dim, "looks ahead");
    pn.pick_bare(P::LOOK, 584.0, 11.0, 74.0);
    pn.text(672.0, 22.0, 11.5, Al::Left, th.dim, "inner rate");
    pn.pick_bare(P::OVER, 734.0, 11.0, 56.0);
    if pn.button("Set the lines by ear", 806.0, 10.0, 132.0, 24.0, false) {
        // Around what was heard in the last seconds.
        for b in 0..count {
            let mean = pn.probe(cell::MEAN + b);
            if mean > -70.0 {
                pn.set(at(b, B::HIGH), (mean + 1.0).clamp(-60.0, 0.0));
                pn.set(at(b, B::LOW), (mean - 10.0).clamp(-80.0, 0.0));
            }
        }
    }
    let need = pn.probe(cell::NEED);
    let late = need > pn.probe(cell::TOLD) + 0.5;
    let text = if need == 0.0 { "no delay".into() } else { format!("{:.1} ms late", need / pn.probe(cell::RATE).max(1.0) * 1000.0) };
    pn.text(W - 16.0, if late { 16.0 } else { 22.0 }, 11.0, Al::Right, th.dim, &text);
    if late {
        pn.text(W - 16.0, 30.0, 10.0, Al::Right, th.second, "restart playback to line up");
    }
}

/// An arrow whose length tells how strong it is. Points up for a positive `way`.
fn arrow(pn: &Panel, x: f32, y: f32, way: f32, color: Color32) {
    if way.abs() < 0.004 {
        pn.fill(x - 9.0, y - 1.5, 18.0, 3.0, 1.5, clear(color, 0.4));
        return;
    }
    let (s, long) = (-way.signum(), 5.0 + 17.0 * way.abs().min(1.0));
    let tip = y + s * (long + 6.0);
    let neck = y + s * (long - 5.0);
    let tail = y - s * long;
    pn.fill(x - 2.5, neck.min(tail), 5.0, (neck - tail).abs(), 1.0, color);
    pn.shape(&[(x - 9.0, neck), (x + 9.0, neck), (x, tip)], color);
}

fn columns(pn: &mut Panel, cuts: &[f32], count: usize) {
    let ink = rgb(INK);
    let any_solo = (0..count).any(|b| pn.on(at(b, B::SOLO)));
    let main = chosen(pn, count);
    for b in 0..count {
        let (x, right) = (if b == 0 { 0.0 } else { x_of(cuts[b - 1]) }, if b + 1 == count { W } else { x_of(cuts[b]) });
        let w = right - x;
        let c = rgb(COLORS[b]);
        let on = pn.on(at(b, B::ON));
        let heard = !pn.on(at(b, B::MUTE)) && (!any_solo || pn.on(at(b, B::SOLO)));
        let c = if on && heard { c } else { between(c, rgb(0xc9c4ba), 0.75) };
        let law = Law { amount: 1.0, ..Law::read(b, |i| pn.v(i)) };
        let (high, low) = (y_of(law.high), y_of(law.low));
        // ---- the free area chooses, a double click cuts ----
        let r = pn.touch(("column", b), pn.rect(x, TOP, w, H), Sense::click());
        if r.clicked() {
            pn.set_num("band", b as f32 + 1.0);
        }
        if r.double_clicked()
            && count < MOST
            && let Some(q) = r.interact_pointer_pos()
        {
            let mut new = cuts.to_vec();
            new.insert(b, hz_at(q.x - pn.origin.x));
            let from: Vec<usize> = (0..count).flat_map(|k| if k == b { vec![k, k] } else { vec![k] }).collect();
            arrange(pn, &new, &from);
            return;
        }
        pn.fill(x, TOP, w, H, 0.0, paper(c, 0.13));
        pn.fill(x, TOP, w, high - TOP, 0.0, paper(c, 0.30 + 0.62 * law.above.abs()));
        pn.fill(x, low, w, LOW - low, 0.0, paper(c, 0.22 + 0.50 * law.below.abs()));
        // Fine lines tell the lower field from the upper one, also without seeing colours.
        let mut y = low + 5.0;
        while y < LOW {
            pn.line((x, y), (right, y), 1.0, clear(Color32::WHITE, 0.45));
            y += 7.0;
        }

        // ---- the fields can be pulled up and down ----
        for (upper, y0, y1) in [(true, TOP, high - 7.0), (false, low + 7.0, LOW)] {
            if y1 - y0 < 12.0 {
                continue;
            }
            let p = at(b, if upper { B::ABOVE } else { B::BELOW });
            let r = pn.touch(("field", b, upper), pn.rect(x + 6.0, y0, (w - 12.0).max(2.0), y1 - y0), Sense::click_and_drag());
            if r.clicked() || r.drag_started() {
                pn.set_num("band", b as f32 + 1.0);
            }
            if r.double_clicked() {
                pn.set(p, 0.0);
            }
            if r.drag_started() {
                begin(pn, &[p]);
            }
            if r.dragged() {
                let d = r.drag_delta().y * if fine(pn) { 0.0008 } else { 0.006 } * if upper { 1.0 } else { -1.0 };
                let v = pn.v(p) + d;
                slide(pn, p, v.clamp(-1.0, 1.0));
            }
            if r.drag_stopped() {
                end(pn, &[p]);
            }
            if r.hovered() {
                pn.frame(x + 3.0, y0 + 2.0, w - 6.0, y1 - y0 - 4.0, 4.0, 1.5, clear(ink, 0.35));
            }
            let way = pn.v(p);
            let (mid, cx) = ((y0 + y1) / 2.0, x + w / 2.0 + if w > 110.0 { 12.0 } else { 6.0 });
            if y1 - y0 > 74.0 && w > 34.0 {
                // The words stand on the side of the line, away from the spectrum at the bottom.
                let side = if upper { 1.0 } else { -1.0 };
                arrow(pn, cx, mid - 8.0 * side, if upper { -way } else { way }, ink);
                if w > 74.0 {
                    pn.text(cx, mid + 32.0 * side, 12.0, Al::Mid, ink, &Law::ratio(way));
                }
            } else if w > 74.0 && y1 - y0 > 16.0 {
                pn.text(cx, mid, 12.0, Al::Mid, ink, &Law::ratio(way));
            }
        }

        // ---- what is heard and what becomes of it ----
        let (hear, moved) = (pn.probe(cell::HEARD + b), pn.probe(cell::MOVE + b));
        let bx = x + (w * 0.12).clamp(5.0, 18.0);
        let bw = (w * 0.05).clamp(4.0, 9.0);
        let (y0, y1) = (y_of(hear), y_of(hear + moved));
        pn.fill(bx, y0, bw, LOW - y0, 1.0, clear(ink, 0.85));
        pn.fill(bx + bw + 2.0, y1, bw, LOW - y1, 1.0, if heard { rgb(COLORS[b]) } else { rgb(0xaaa59b) });
        pn.frame(bx + bw + 2.0, y1, bw, LOW - y1, 1.0, 1.0, ink);

        // ---- the lines ----
        for (upper, y) in [(true, high), (false, low)] {
            let p = at(b, if upper { B::HIGH } else { B::LOW });
            let r = pn.touch(("line", b, upper), pn.rect(x + 4.0, y - 6.0, (w - 8.0).max(2.0), 12.0), Sense::click_and_drag());
            if r.drag_started() {
                begin(pn, &[at(b, B::HIGH), at(b, B::LOW)]);
                pn.set_num("band", b as f32 + 1.0);
            }
            if r.dragged() {
                let d = -r.drag_delta().y * DEEP / H * if fine(pn) { 0.12 } else { 1.0 };
                let (hi, lo) = (pn.v(at(b, B::HIGH)), pn.v(at(b, B::LOW)));
                // One line pushes the other along.
                if upper {
                    let v = (hi + d).clamp(-60.0, 0.0);
                    slide(pn, p, v);
                    slide(pn, at(b, B::LOW), lo.min(v));
                } else {
                    let v = (lo + d).clamp(-80.0, 0.0);
                    slide(pn, p, v);
                    slide(pn, at(b, B::HIGH), hi.max(v));
                }
            }
            if r.drag_stopped() {
                end(pn, &[at(b, B::HIGH), at(b, B::LOW)]);
            }
            let thick = if r.hovered() || r.dragged() { 4.0 } else { 2.5 };
            pn.fill(x, y - thick / 2.0, w, thick, 0.0, ink);
            if w > 60.0 {
                // Out of the way of each other when the lines are close.
                let ty = if upper || y > LOW - 20.0 { y - 9.0 } else { y + 11.0 };
                pn.text(right - 8.0, ty, 11.0, Al::Right, ink, &format!("{:.0} dB", pn.v(p)));
            }
        }
        if b == main {
            pn.frame(x + 1.5, TOP + 1.5, w - 3.0, H - 3.0, 0.0, 3.0, ink);
        }
        if w > 40.0 {
            let title = format!("{}", b + 1);
            pn.title(x + w - 12.0, TOP + 18.0, 20.0, Al::Right, ink, &title);
        }
        if w > 90.0 && on {
            pn.text(
                x + 12.0,
                TOP + 16.0,
                12.5,
                Al::Left,
                ink,
                &if moved.abs() < 0.05 { "0.0 dB".into() } else { format!("{moved:+.1} dB") },
            );
        }
        if w > 74.0 && !on {
            pn.text(x + 12.0, TOP + 16.0, 12.5, Al::Left, ink, "off");
        }
    }
    if pn.on(P::SHOW) {
        spectra(pn);
    }
    pn.line((0.0, TOP), (W, TOP), 1.5, ink);
    pn.line((0.0, LOW), (W, LOW), 1.5, ink);
}

fn spectra(pn: &mut Panel) {
    let ink = rgb(INK);
    inside(pn, 0.0, TOP, W, H, |pn| {
        for (from, width, c) in [(cell::IN, 1.0, clear(ink, 0.35)), (cell::OUT, 1.8, clear(ink, 0.85))] {
            // Tilted, so that usual music lies flat.
            let l: Vec<_> = (0..DOTS)
                .map(|k| {
                    (
                        x_of(dot_hz(k as f32)),
                        TOP + H * (-(pn.probe(from + k) + 3.0 * (dot_hz(k as f32) / 1000.0).log2() - 4.0) / DEEP).min(1.05),
                    )
                })
                .collect();
            pn.path(&l, width, c);
        }
    });
}

/// The borders, and their frequencies under the columns.
fn edges(pn: &mut Panel, cuts: &[f32]) {
    let ink = rgb(INK);
    for f in [30.0f32, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 16_000.0] {
        let x = x_of(f);
        if cuts.iter().all(|c| (x_of(*c) - x).abs() > 44.0) {
            pn.line((x, LOW), (x, LOW + 5.0), 1.0, clear(ink, 0.5));
            pn.text(x, LOW + 13.0, 10.0, Al::Mid, pn.th.dim, &if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) });
        }
    }
    for (k, f) in cuts.iter().enumerate() {
        let x = x_of(*f);
        let r = pn.touch(("edge", k), pn.rect(x - 6.0, TOP, 12.0, H + 22.0), Sense::click_and_drag());
        let near = r.hovered() || r.dragged();
        pn.fill(x - if near { 2.5 } else { 1.5 }, TOP, if near { 5.0 } else { 3.0 }, H + 4.0, 0.0, ink);
        pn.fill(x - 32.0, LOW + 4.0, 64.0, 18.0, 9.0, ink);
        pn.text(x, LOW + 13.0, 11.0, Al::Mid, Color32::WHITE, &hz_text(*f));
        if r.double_clicked() {
            // Without the border the band on its left goes on.
            let mut new = cuts.to_vec();
            new.remove(k);
            let from: Vec<usize> = (0..=cuts.len()).filter(|b| *b != k + 1).collect();
            arrange(pn, &new, &from);
            return;
        }
        let all: Vec<usize> = (0..cuts.len()).map(|j| P::X1 as usize + j).collect();
        if r.drag_started() {
            begin(pn, &all);
        }
        if r.dragged() {
            let to = hz_at(x + r.drag_delta().x * if fine(pn) { 0.12 } else { 1.0 });
            let least = if k == 0 { 20.0 } else { cuts[k - 1] * 1.16 };
            let most = cuts.get(k + 1).map_or(20_000.0, |f| f / 1.16);
            for (j, i) in all.iter().enumerate() {
                slide(pn, *i, if j == k { to.clamp(least, most.max(least)) } else { cuts[j] });
            }
        }
        if r.drag_stopped() {
            end(pn, &all);
        }
    }
}

fn knob(pn: &mut Panel, color: Color32, p: usize, x: f32, y: f32, r: f32, name: &str, text: Option<String>) {
    pn.bare_knob(Knob::Dot, color, p, x, y, r);
    pn.text(x, y - r - 11.0, 11.0, Al::Mid, pn.th.dim, name);
    let text = text.unwrap_or_else(|| pn.defs[p].text(pn.v(p), pn.defs));
    pn.text(x, y + r + 12.0, 12.0, Al::Mid, pn.th.ink, &text);
}

fn band(pn: &mut Panel, b: usize, count: usize) {
    let c = rgb(COLORS[b]);
    let ink = rgb(INK);
    let (x, y) = (16.0, 424.0);
    pn.fill(x, y, 806.0, 222.0, 8.0, Color32::WHITE);
    pn.fill(x, y, 158.0, 222.0, 8.0, c);
    pn.fill(x + 150.0, y, 8.0, 222.0, 0.0, c);
    pn.title(x + 18.0, y + 44.0, 58.0, Al::Left, ink, &format!("{}", b + 1));
    let (cuts, _) = borders(|i| pn.v(i));
    let from = if b == 0 { "0".to_string() } else { hz_text(cuts[b - 1]) };
    let to = if b + 1 == count { "the top".to_string() } else { hz_text(cuts[b]) };
    pn.text(x + 66.0, y + 32.0, 11.0, Al::Left, ink, &format!("from {from}"));
    pn.text(x + 66.0, y + 50.0, 11.0, Al::Left, ink, &format!("to {to}"));
    for (k, (p, name)) in [(B::ON, "Works"), (B::SOLO, "Alone"), (B::MUTE, "Silent")].into_iter().enumerate() {
        let i = at(b, p);
        let lit = pn.on(i);
        let ly = y + 82.0 + k as f32 * 29.0;
        let r = pn.touch(("state", b, k), pn.rect(x + 14.0, ly, 62.0, 24.0), Sense::click());
        pn.fill(x + 14.0, ly, 62.0, 24.0, 12.0, if lit { ink } else { clear(Color32::WHITE, if r.hovered() { 0.6 } else { 0.38 }) });
        pn.text(x + 45.0, ly + 12.0, 11.5, Al::Mid, if lit { Color32::WHITE } else { ink }, name);
        if r.clicked() {
            pn.set(i, !lit as u8 as f32);
        }
    }
    for (k, name) in ["<", ">"].into_iter().enumerate() {
        let r = pn.touch(("next", k), pn.rect(x + 14.0 + k as f32 * 33.0, y + 180.0, 29.0, 24.0), Sense::click());
        pn.fill(x + 14.0 + k as f32 * 33.0, y + 180.0, 29.0, 24.0, 12.0, clear(Color32::WHITE, if r.hovered() { 0.6 } else { 0.38 }));
        pn.text(x + 28.5 + k as f32 * 33.0, y + 192.0, 12.0, Al::Mid, ink, name);
        if r.clicked() {
            pn.set_num("band", ((b + count + 1 - 2 * (1 - k)) % count) as f32 + 1.0);
        }
    }
    // The curve of this band.
    let (gx, gy) = (x + 88.0, y + 82.0);
    pn.fill(gx - 4.0, gy, 64.0, 122.0, 5.0, clear(Color32::WHITE, 0.85));
    let law = Law { amount: if pn.on(at(b, B::ON)) { pn.v(P::AMOUNT) } else { 0.0 }, ..Law::read(b, |i| pn.v(i)) };
    let to = |l: f32, o: f32| (gx - 2.0 + 60.0 * (l + DEEP) / DEEP, gy + 120.0 - 118.0 * ((o + DEEP) / DEEP).clamp(0.0, 1.0));
    pn.line(to(-DEEP, -DEEP), to(0.0, 0.0), 1.0, clear(ink, 0.25));
    let curve: Vec<_> = (0..=72).map(|k| -DEEP + k as f32).map(|l| to(l, l + law.change(l))).collect();
    pn.path(&curve, 2.2, ink);
    let now = pn.probe(cell::HEARD + b).clamp(-DEEP, 0.0);
    let (px, py) = to(now, now + law.change(now));
    pn.circle(px, py, 4.5, ink);
    pn.circle(px, py, 3.0, c);

    let (kx, r) = (x + 206.0, 21.0);
    let step = 79.0;
    let way = |pn: &Panel, p: B| Some(Law::ratio(pn.v(at(b, p))));
    let row = y + 44.0;
    for (k, (p, name)) in [
        (B::HIGH, "Upper line"),
        (B::ABOVE, "Above it"),
        (B::LOW, "Lower line"),
        (B::BELOW, "Below it"),
        (B::KNEE, "Knee"),
        (B::RANGE, "At most"),
        (B::ATTACK, "Attack"),
        (B::RELEASE, "Release"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = if matches!(p, B::ABOVE | B::BELOW) { way(pn, p) } else { None };
        knob(pn, c, at(b, p), kx + k as f32 * step, row, r, name, text);
    }
    pn.line((x + 176.0, y + 98.0), (x + 790.0, y + 98.0), 1.0, rgb(0xe4dfd4));
    let row = y + 150.0;
    for (k, (p, name)) in [(B::GAIN, "Gain"), (B::HEAT, "Heat"), (B::WIDTH, "Width")].into_iter().enumerate() {
        knob(pn, c, at(b, p), kx + k as f32 * step, row, r, name, None);
    }
    let px = kx + 3.0 * step - 28.0;
    pn.text(px, row - 32.0, 11.0, Al::Left, pn.th.dim, "Colour");
    let kind = pn.pick_of(at(b, B::KIND));
    for (k, name) in ["None", "Tube", "Diode", "Bright", "Iron"].into_iter().enumerate() {
        let (cx, cw) = (px + k as f32 * 54.0, 51.0);
        let r = pn.touch(("kind", b, k), pn.rect(cx, row - 20.0, cw, 24.0), Sense::click());
        let on = kind == k;
        pn.fill(cx, row - 20.0, cw, 24.0, 12.0, if on { c } else { rgb(if r.hovered() { 0xe9e4d9 } else { 0xf3efe6 }) });
        pn.text(cx + cw / 2.0, row - 8.0, 11.5, Al::Mid, ink, name);
        if r.clicked() {
            pn.set(at(b, B::KIND), k as f32);
        }
    }
    pn.pick_bare(at(b, B::PLACE), px, row + 16.0, 110.0);
    pn.pick_bare(at(b, B::KEY), px + 120.0, row + 16.0, 120.0);
    if pn.pick_of(at(b, B::KEY)) == 1 && pn.probe(cell::SIDE_ON) < 0.5 {
        pn.text(px + 250.0, row + 27.0, 11.0, Al::Left, pn.th.second, "nothing comes in there");
    }
}

fn all_bands(pn: &mut Panel) {
    let (x, y) = (834.0, 424.0);
    let ink = rgb(INK);
    pn.fill(x, y, 290.0, 222.0, 8.0, ink);
    let white = Color32::WHITE;
    let pale = rgb(0xb9b4c2);
    let big = pn.v(P::AMOUNT);
    pn.bare_knob(Knob::Dot, rgb(COLORS[1]), P::AMOUNT as usize, x + 62.0, y + 66.0, 40.0);
    pn.text(x + 62.0, y + 16.0, 11.5, Al::Mid, pale, "Amount");
    pn.text(x + 62.0, y + 122.0, 15.0, Al::Mid, white, &format!("{:.0} %", 100.0 * big));
    for (k, (p, name, color)) in [
        (P::TIME, "Time", 0x35b37e),
        (P::LINK, "Link", 0x2f86e0),
        (P::MIX, "Mix", 0x8659d6),
        (P::INPUT, "Input", 0xf0563a),
        (P::OUTPUT, "Output", 0xe85a9b),
    ]
    .into_iter()
    .enumerate()
    {
        let (kx, ky) = if k < 3 { (x + 142.0 + k as f32 * 56.0, y + 48.0) } else { (x + 170.0 + (k - 3) as f32 * 56.0, y + 120.0) };
        pn.bare_knob(Knob::Dot, rgb(color), p as usize, kx, ky, 17.0);
        pn.text(kx, ky - 26.0, 11.0, Al::Mid, pale, name);
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(kx, ky + 27.0, 11.0, Al::Mid, white, &text);
    }
    for (k, (p, name)) in [(P::KEEP, "Keep loudness"), (P::SOFT_TOP, "Soft ceiling"), (P::SHOW, "Spectrum")].into_iter().enumerate() {
        let (sx, sy) = (x + 18.0 + (k % 2) as f32 * 140.0, y + 174.0 + (k / 2) as f32 * 26.0);
        let on = pn.on(p);
        let r = pn.touch(("all", k), pn.rect(sx, sy - 10.0, 130.0, 20.0), Sense::click());
        pn.fill(sx, sy - 7.0, 26.0, 14.0, 7.0, if on { rgb(COLORS[1]) } else { rgb(0x4a4752) });
        pn.circle(sx + if on { 19.0 } else { 7.0 }, sy, 5.0, white);
        pn.text(sx + 33.0, sy, 11.5, Al::Left, if on || r.hovered() { white } else { pale }, name);
        if r.clicked() {
            pn.set(p, !on as u8 as f32);
        }
    }
    if pn.on(P::KEEP) {
        pn.text(x + 158.0, y + 200.0, 11.0, Al::Left, pale, &format!("{:+.1} dB added", pn.probe(cell::KEPT)));
    }
}

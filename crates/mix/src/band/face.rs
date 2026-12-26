//! The window of the bands: a bright poster cut out of thick paper. Every band is a niche; one sheet
//! hangs into it from above, one stands in it, and one takes hold of both. The sound is a sheet of
//! white paper in front of them: what a band takes away sticks out of it dark, what it adds in colour.

use super::{B, Law, P, PER, at, borders, cell};
use crate::kit::hand::{begin, end, fine, hz_text, inside, slide, weave};
use crate::kit::scope::{DOTS, dot_hz};
use crate::kit::split::MOST;
use wright_core::face::light;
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
        pn.text(W - 16.0, 31.0, 11.0, Al::Right, shade(th.second, -0.25), "restart playback to line up");
    }
}

/// An arrow whose length tells how strong it is. Points up for a positive `way`.
fn arrow(pn: &Panel, x: f32, y: f32, way: f32, color: Color32) {
    if way.abs() < 0.004 {
        pn.fill(x - 9.0, y - 1.5, 18.0, 3.0, 1.5, clear(color, 0.4));
        return;
    }
    let (s, long) = (-way.signum(), 6.0 + 19.0 * way.abs().min(1.0));
    let tip = y + s * (long + 7.0);
    let neck = y + s * (long - 6.0);
    let tail = y - s * long;
    pn.fill(x - 3.5, neck.min(tail), 7.0, (neck - tail).abs(), 1.0, color);
    pn.shape(&[(x - 12.0, neck), (x + 12.0, neck), (x, tip)], color);
}

/// Words on a small piece of paper, so that they can be read over the spectrum.
fn tag(pn: &Panel, x: f32, y: f32, text: &str) {
    let w = 14.0 + 6.4 * text.chars().count() as f32;
    let r = pn.rect(x - w / 2.0, y - 9.5, w, 19.0);
    light::shadow(&pn.p, r, 9.5, 3.0, 0.22);
    light::lit_box(&pn.p, r, 9.5, rgb(0xfffdf8), 0.02);
    pn.text(x, y, 12.0, Al::Mid, rgb(INK), text);
}

/// The level of a band as a ball in a slot: it stands where the sound comes out, the ring where it
/// went in, and the band between them is what was taken or added.
fn lift(pn: &Panel, x: f32, r: f32, hear: f32, moved: f32, c: Color32) {
    let ink = rgb(INK);
    let (top, bottom) = (TOP + 34.0, LOW - 10.0);
    let slot = pn.rect(x - 2.5, top, 5.0, bottom - top);
    light::hollow(&pn.p, slot, 2.5, clear(ink, 0.20), 3.0);
    let (y0, y1) = (y_of(hear).clamp(top, bottom - r), y_of(hear + moved).clamp(top, bottom - r));
    pn.fill(x - 2.5, y1.max(y0), 5.0, bottom - y1.max(y0), 2.5, clear(ink, 0.80));
    if (y0 - y1).abs() > 0.5 {
        pn.fill(x - r * 0.62, y0.min(y1), r * 1.24, (y0 - y1).abs(), 1.0, if y1 > y0 { shade(c, -0.55) } else { c });
    }
    pn.fill(x - r - 3.0, y0 - 1.5, 2.0 * r + 6.0, 3.0, 1.5, ink);
    light::shadow_round(&pn.p, pn.at(x, y1), r, 7.0, 0.5);
    light::ball(&pn.p, pn.at(x, y1), r, c, 0.8);
    pn.ring(x, y1, r, 1.2, ink);
}

/// Where the back wall is: everything on it is this much smaller, seen towards this point.
struct Depth(f32, f32);

impl Depth {
    const FAR: f32 = 0.945;
    fn new(pn: &mut Panel) -> Depth {
        let sway = pn.sway(pn.rect(0.0, TOP, W, H));
        Depth(W / 2.0 + 150.0 * sway.x, TOP + H / 2.0 + 90.0 * sway.y)
    }
    fn x(&self, x: f32) -> f32 {
        self.0 + (x - self.0) * Self::FAR
    }
    fn y(&self, y: f32) -> f32 {
        self.1 + (y - self.1) * Self::FAR
    }
}

/// The niche of one band with its two sheets. `high` and `low` are their front edges.
fn niche(pn: &Panel, far: &Depth, (x, right): (f32, f32), (high, low): (f32, f32), c: Color32, law: &Law) {
    let w = right - x;
    let q = pn.p.with_clip_rect(pn.rect(x, TOP, w, H).intersect(pn.p.clip_rect()));
    let (up, down) = (paper(c, 0.34 + 0.60 * law.above.abs()), paper(c, 0.26 + 0.52 * law.below.abs()));
    // The wall, brighter where the light falls.
    let wall = pn.rect(x, TOP, w, H);
    light::field(&q, wall, 0.0, 2, 4, |u, v| paper(c, 0.20 - 0.10 * v - 0.05 * u));
    // The side of the niche that one sees.
    let (l, r) = (far.x(x), far.x(right));
    if l > x {
        light::field(&q, pn.rect(x, TOP, l - x, H), 0.0, 2, 2, |u, _| shade(paper(c, 0.42), -0.20 + 0.10 * u));
        light::field(&q, pn.rect(l, TOP, 12.0, H), 0.0, 2, 2, |u, _| light::tone(-0.13 * (1.0 - u)));
    }
    if r < right {
        light::field(&q, pn.rect(r, TOP, right - r, H), 0.0, 2, 2, |u, _| shade(paper(c, 0.34), 0.10 * u));
    }
    // What the hanging sheet throws onto the wall, and its lower side.
    let edge = far.y(high).max(high);
    light::field(&q, pn.rect(x, edge, w, 34.0), 0.0, 2, 5, |_, v| light::tone(-0.24 * (1.0 - v) * (1.0 - v)));
    if edge > high {
        light::field(&q, pn.rect(x, high, w, edge - high), 0.0, 2, 2, |_, v| shade(up, -0.42 + 0.12 * v));
    }
    light::field(&q, pn.rect(x, TOP, w, high - TOP), 0.0, 2, 3, |u, v| shade(up, 0.10 - 0.13 * v - 0.04 * u));
    // The standing sheet shows its upper side, which is in the light.
    let edge = far.y(low).min(low);
    if edge < low {
        light::field(&q, pn.rect(x, edge, w, low - edge), 0.0, 2, 2, |_, v| shade(down, 0.55 - 0.25 * v));
    }
    light::field(&q, pn.rect(x, low, w, LOW - low), 0.0, 2, 3, |u, v| shade(down, 0.06 - 0.10 * v - 0.04 * u));
}

fn columns(pn: &mut Panel, cuts: &[f32], count: usize) {
    let ink = rgb(INK);
    let any_solo = (0..count).any(|b| pn.on(at(b, B::SOLO)));
    let main = chosen(pn, count);
    let far = Depth::new(pn);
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
        niche(pn, &far, (x, right), (high, low), c, &law);
    }
    if pn.on(P::SHOW) {
        spectra(pn, cuts);
    }
    for b in 0..count {
        let (x, right) = (if b == 0 { 0.0 } else { x_of(cuts[b - 1]) }, if b + 1 == count { W } else { x_of(cuts[b]) });
        let w = right - x;
        let on = pn.on(at(b, B::ON));
        let heard = !pn.on(at(b, B::MUTE)) && (!any_solo || pn.on(at(b, B::SOLO)));
        let law = Law { amount: 1.0, ..Law::read(b, |i| pn.v(i)) };
        let (high, low) = (y_of(law.high), y_of(law.low));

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
                    tag(pn, cx, mid + 34.0 * side, &Law::ratio(way));
                }
            } else if w > 74.0 && y1 - y0 > 20.0 {
                tag(pn, cx, mid, &Law::ratio(way));
            }
        }

        // ---- what is heard and what becomes of it ----
        let (hear, moved) = (pn.probe(cell::HEARD + b), pn.probe(cell::MOVE + b));
        let full = if heard { rgb(COLORS[b]) } else { rgb(0xaaa59b) };
        lift(pn, x + (w * 0.12).clamp(9.0, 30.0), (w * 0.05).clamp(5.0, 11.0), hear, moved, full);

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
                let ty = if upper || y > LOW - 20.0 { y - 8.0 } else { y + 8.0 };
                pn.fill(right - 52.0, ty - 8.0, 52.0, 16.0, 0.0, ink);
                pn.text(right - 7.0, ty, 11.0, Al::Right, Color32::WHITE, &format!("{:.0} dB", pn.v(p)));
            }
        }
        if b == main {
            pn.frame(x + 1.5, TOP + 1.5, w - 3.0, H - 3.0, 0.0, 3.0, ink);
        }
        if w > 40.0 {
            let title = format!("{}", b + 1);
            pn.title(x + w - 12.0, TOP + if w > 90.0 { 25.0 } else { 18.0 }, if w > 90.0 { 34.0 } else { 20.0 }, Al::Right, ink, &title);
        }
        if w > 90.0 && on {
            pn.text(
                x + 12.0,
                TOP + 17.0,
                14.0,
                Al::Left,
                ink,
                &if moved.abs() < 0.05 { "0.0 dB".into() } else { format!("{moved:+.1} dB") },
            );
        }
        if w > 74.0 && !on {
            pn.text(x + 12.0, TOP + 16.0, 12.5, Al::Left, ink, "off");
        }
    }
    pn.line((0.0, TOP), (W, TOP), 1.5, ink);
    pn.line((0.0, LOW), (W, LOW), 1.5, ink);
}

/// What is left of the sound is a sheet of white paper. What was taken away sticks out of it dark,
/// what was added in the colour of the band.
fn spectra(pn: &mut Panel, cuts: &[f32]) {
    let ink = rgb(INK);
    let near = |k: usize| x_of(dot_hz(k as f32));
    let first = (0..DOTS).rfind(|k| near(*k) <= 0.0).unwrap_or(0);
    let last = (0..DOTS).find(|k| near(*k) >= W).unwrap_or(DOTS - 1);
    // Tilted, so that usual music lies flat.
    let line = |from: usize| -> Vec<(f32, f32)> {
        let y = |k: usize| TOP + H * (-(pn.probe(from + k) + 3.0 * (dot_hz(k as f32) / 1000.0).log2() - 4.0) / DEEP).clamp(0.0, 1.02);
        (first..=last).map(|k| (near(k), y(k))).collect()
    };
    let (came, went) = (line(cell::IN), line(cell::OUT));
    let kept = |k: usize| came[k].1.max(went[k].1);
    let n = came.len();
    inside(pn, 0.0, TOP, W, H, |pn| {
        // Its shadow on the sheets behind.
        weave(&pn.p, n, 3, |k, j| {
            let (x, top) = (came[k].0, came[k].1.min(went[k].1));
            (pn.at(x + 8.0, [top - 1.0, top + 11.0, LOW][j]), light::tone([0.0, -0.13, -0.13][j]))
        });
        weave(&pn.p, n, 2, |k, j| {
            let (x, y) = came[k];
            let c = rgb(COLORS[cuts.iter().filter(|f| x_of(**f) < x).count()]);
            let c = if y < went[k].1 { shade(c, -0.55) } else { c };
            (pn.at(x, if j == 0 { y.min(went[k].1) } else { kept(k) }), c)
        });
        weave(&pn.p, n, 2, |k, j| (pn.at(came[k].0, if j == 0 { kept(k) } else { LOW }), rgb([0xffffff, 0xece6da][j])));
        pn.path(&came, 1.0, clear(ink, 0.45));
        pn.path(&went, 2.0, ink);
    });
}

/// The borders, and their frequencies under the columns.
fn edges(pn: &mut Panel, cuts: &[f32]) {
    let ink = rgb(INK);
    for f in [30.0f32, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 16_000.0] {
        let x = x_of(f);
        if cuts.iter().all(|c| (x_of(*c) - x).abs() > 44.0) {
            pn.line((x, LOW), (x, LOW + 5.0), 1.0, clear(ink, 0.5));
            pn.text(x, LOW + 13.0, 11.0, Al::Mid, pn.th.dim, &if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) });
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
    let sheet = pn.rect(x, y, 806.0, 222.0);
    light::shadow(&pn.p, sheet, 8.0, 9.0, 0.30);
    light::lit_box(&pn.p, sheet, 8.0, rgb(0xfffefb), 0.03);
    // The coloured sheet lies on top of the white one.
    let cover = pn.rect(x, y, 158.0, 222.0);
    light::shadow(&pn.p, cover, 8.0, 5.0, 0.30);
    light::lit_box(&pn.p, cover, 8.0, c, 0.10);
    light::texture(&pn.p, cover, 8.0, Surface::Paper, 0.35);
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
    let hole = pn.rect(gx - 4.0, gy, 64.0, 122.0);
    light::hollow(&pn.p, hole, 5.0, paper(c, 0.12), 7.0);
    let law = Law { amount: if pn.on(at(b, B::ON)) { pn.v(P::AMOUNT) } else { 0.0 }, ..Law::read(b, |i| pn.v(i)) };
    let to = |l: f32, o: f32| (gx - 2.0 + 60.0 * (l + DEEP) / DEEP, gy + 120.0 - 118.0 * ((o + DEEP) / DEEP).clamp(0.0, 1.0));
    pn.line(to(-DEEP, -DEEP), to(0.0, 0.0), 1.0, clear(ink, 0.25));
    let curve: Vec<_> = (0..=72).map(|k| -DEEP + k as f32).map(|l| to(l, l + law.change(l))).collect();
    pn.path(&curve, 2.2, ink);
    let now = pn.probe(cell::HEARD + b).clamp(-DEEP, 0.0);
    let (px, py) = to(now, now + law.change(now));
    pn.circle(px, py, 4.5, ink);
    pn.circle(px, py, 3.0, c);

    // The two lines and what happens beyond them are the band; the rest is fine work.
    let (kx, step) = (x + 212.0, 88.0);
    let way = |pn: &Panel, p: B| Some(Law::ratio(pn.v(at(b, p))));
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
        let (kx, r) = if k < 4 { (kx + k as f32 * step, 28.0) } else { (x + 562.0 + (k - 4) as f32 * 67.0, 18.0) };
        knob(pn, c, at(b, p), kx, y + 52.0, r, name, text);
    }
    pn.line((x + 176.0, y + 109.0), (x + 790.0, y + 109.0), 1.0, rgb(0xe4dfd4));
    let (row, r) = (y + 160.0, 21.0);
    for (k, (p, name)) in [(B::GAIN, "Gain"), (B::HEAT, "Heat"), (B::WIDTH, "Width")].into_iter().enumerate() {
        knob(pn, c, at(b, p), kx + k as f32 * step, row, r, name, None);
    }
    let px = kx + 3.0 * step - 28.0 - 10.0;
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
        pn.text(px + 120.0, row + 49.0, 11.0, Al::Left, shade(pn.th.second, -0.25), "nothing comes in there");
    }
}

fn all_bands(pn: &mut Panel) {
    let (x, y) = (834.0, 424.0);
    let ink = rgb(INK);
    let sheet = pn.rect(x, y, 290.0, 222.0);
    light::shadow(&pn.p, sheet, 8.0, 9.0, 0.42);
    light::lit_box(&pn.p, sheet, 8.0, shade(ink, 0.05), 0.10);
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

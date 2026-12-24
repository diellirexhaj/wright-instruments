//! The face of Hallwright: an architect's sheet with the space to scale, and the decay as a
//! curve over the frequency.

use super::P::*;
use super::kinds::{How, KINDS, Sight};
use super::plan::{self, BLUE, RED};
use super::{A_BANDS, B_BANDS, D_BANDS, curve, metres, places};
use crate::eq;
use wright_core::face::*;
use wright_dsp::analyse::BANDS as SHOWN;

/// The drawing for a calculated place.
const PLACE_SIGHTS: [Sight; places::PLACES.len()] = [
    Sight::Room,
    Sight::Stage,
    Sight::Hall,
    Sight::Hall,
    Sight::Arena,
    Sight::Opera,
    Sight::Church,
    Sight::Cathedral,
    Sight::Church,
    Sight::Stairs,
    Sight::Tunnel,
    Sight::Tiles,
    Sight::Booth,
    Sight::Booth,
    Sight::Tunnel,
    Sight::Canyon,
    Sight::Trees,
    Sight::Sheet,
    Sight::Disc,
    Sight::Tunnel,
];

pub fn draw(pn: &mut Panel) {
    sheet(pn, 16.0, 12.0, 640.0, 338.0);
    algorithms(pn, 672.0, 12.0, 432.0, 164.0);
    main_knobs(pn, 672.0, 186.0, 432.0, 164.0);
    curves(pn, 16.0, 360.0, 640.0, 268.0);
    more(pn, 672.0, 360.0, 432.0, 268.0);
}

/// Paper with a border, as drawings have it.
fn paper(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.fill(x + 2.0, y + 3.0, w, h, 1.0, Color32::from_black_alpha(26));
    pn.fill(x, y, w, h, 1.0, th.panel);
    pn.frame(x, y, w, h, 1.0, 1.0, clear(th.ink, 0.55));
}

fn sheet(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    paper(pn, x, y, w, h);
    let kind = pn.pick_of(ALGO).min(KINDS.len() - 1);
    let k = &KINDS[kind];
    let place = pn.pick_of(PLACE).min(places::PLACES.len() - 1);
    let size = pn.v(SIZE);
    let m = metres(kind, place, size);
    let level = pn.probe(0);
    let level = pn.falling("hall level", level);
    let mut shape = super::shape_of(k, size, pn.v(DISTANCE));
    let mut sight = k.sight;
    if k.how == How::Place {
        sight = PLACE_SIGHTS[place];
        [shape.wide, shape.high, shape.deep] = m;
    }
    // Title block at the bottom right, a second view above it.
    let (bw, bh) = (222.0, 62.0);
    let (bx, by) = (x + w - 6.0 - bw, y + h - 6.0 - bh);
    let at = plan::Sheet { x: x + 6.0, y: y + 6.0, w: bx - x - 6.0, h: h - 12.0 };
    let clip = pn.p.clip_rect();
    pn.p.set_clip_rect(pn.rect(at.x, at.y, at.w, at.h));
    if k.how == How::Own {
        response(pn, x + 22.0, y + 66.0, at.w - 32.0, h - 110.0, level);
    } else {
        plan::draw(pn, &at, sight, &shape, level, pn.v(BUILD), k.early > 0.0 || k.how == How::Place);
    }
    pn.p.set_clip_rect(clip);
    pn.frame(x + 6.0, y + 6.0, w - 12.0, h - 12.0, 0.0, 1.6, clear(th.ink, 0.85));

    pn.fill(bx, by, bw, bh, 0.0, th.panel);
    pn.frame(bx, by, bw, bh, 0.0, 1.6, clear(th.ink, 0.85));
    pn.line((bx, by + 34.0), (bx + bw, by + 34.0), 0.8, clear(th.ink, 0.6));
    let name = if k.how == How::Place { places::PLACES[place].name } else { k.name };
    pn.title(bx + 10.0, by + 13.0, 16.0, Al::Left, th.ink, name);
    pn.text(bx + 10.0, by + 26.5, 9.5, Al::Left, th.dim, k.about);
    let real = matches!(
        sight,
        Sight::Room
            | Sight::Stage
            | Sight::Tiles
            | Sight::Hall
            | Sight::Opera
            | Sight::Arena
            | Sight::Church
            | Sight::Cathedral
            | Sight::Cave
            | Sight::Canyon
            | Sight::Tunnel
            | Sight::Chance
            | Sight::Booth
            | Sight::Trees
    );
    let facts = if real && k.how != How::Own {
        let n = |v: f32| if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        format!("{} × {} × {} m   ·   {} m³", n(m[0]), n(m[1]), n(m[2]), n(m[0] * m[1] * m[2]))
    } else if k.how == How::Own {
        "WAV, up to six seconds".into()
    } else {
        format!("Size {:.0} %", size * 100.0)
    };
    pn.text(bx + 10.0, by + 48.0, 11.0, Al::Left, th.ink, &facts);
    pn.line((bx, y + 6.0), (bx, by), 1.6, clear(th.ink, 0.85));
    let side = plan::Sheet { x: bx, y: y + 6.0, w: bw, h: by - y - 6.0 };
    if real && k.how != How::Own {
        pn.text(bx + 10.0, y + 20.0, 11.0, Al::Left, th.ink, "Plan");
        if !pn.on(FREEZE) {
            pn.text(x + w - 14.0, y + 20.0, 9.5, Al::Right, th.dim, "drag the listener");
        }
        if let Some(far) = plan::floor(pn, &side, &shape, level) {
            pn.set(DISTANCE, far);
        }
    } else {
        history(pn, &side);
    }
    if real && k.how != How::Own {
        // A scale from two centimetres to fifty metres.
        let per = (at.w * 0.86 / shape.wide).min(at.h * 0.80 / shape.high);
        let long = [50.0f32, 20.0, 10.0, 5.0, 2.0, 1.0, 0.5, 0.2, 0.1, 0.05, 0.02].into_iter().find(|m| m * per < 130.0).unwrap_or(0.02);
        let (sx, sy) = (x + 20.0, y + h - 22.0);
        pn.fill(sx - 6.0, sy - 16.0, long * per + 44.0, 26.0, 0.0, clear(th.panel, 0.85));
        for j in 0..4 {
            let part = long * per / 4.0;
            pn.fill(sx + part * j as f32, sy, part, 5.0, 0.0, if j % 2 == 0 { th.ink } else { th.panel });
        }
        pn.frame(sx, sy, long * per, 5.0, 0.0, 1.0, th.ink);
        pn.text(sx, sy - 8.0, 9.5, Al::Left, th.ink, "0");
        pn.text(
            sx + long * per,
            sy - 8.0,
            9.5,
            Al::Mid,
            th.ink,
            &if long < 1.0 { format!("{:.0} cm", long * 100.0) } else { format!("{long:.0} m") },
        );
    }
    match k.how {
        How::Place => pn.pick_bare(PLACE, x + 18.0, y + 18.0, 190.0),
        How::Own => {
            if pn.button("Load a WAV file…", x + 18.0, y + 18.0, 132.0, 25.0, true) && pn.open_audio(places::OWN, 6.0) {
                let tidy = places::tidy(&pn.shared.array(places::OWN).unwrap_or_default());
                pn.shared.set_array(places::OWN, tidy);
            }
            if pn.shared.array(places::OWN).is_some_and(|t| t.len() > 64) {
                if pn.button("Remove", x + 156.0, y + 18.0, 66.0, 25.0, false) {
                    pn.shared.set_array(places::OWN, Vec::new());
                    pn.mem.touched = true;
                }
                if pn.button("Rebuild it with lines", x + 228.0, y + 18.0, 146.0, 25.0, false) {
                    rebuild(pn);
                }
            }
        }
        _ => {}
    }
    if pn.on(FREEZE) {
        pn.write(Face::Serif, x + w - 16.0, y + 21.0, 15.0, Al::Right, BLUE, "frozen");
    }
}

/// How loud the echo was in the last three seconds, in dB from the top down.
fn history(pn: &Panel, at: &plan::Sheet) {
    let th = pn.th;
    pn.text(at.x + 10.0, at.y + 14.0, 11.0, Al::Left, th.ink, "The last three seconds");
    let (x, y, w, h) = (at.x + 12.0, at.y + 30.0, at.w - 40.0, at.h - 46.0);
    for (k, name) in ["0", "−20", "−40", "−60"].iter().enumerate() {
        let ly = y + h * k as f32 / 3.0;
        pn.line((x, ly), (x + w, ly), 0.6, clear(th.ink, 0.25));
        pn.text(x + w + 5.0, ly, 9.0, Al::Left, th.dim, name);
    }
    let newest = pn.probe(5) as usize;
    let line: Vec<(f32, f32)> = (0..64)
        .map(|k| {
            let v = pn.probe(400 + (newest + 1 + k) % 64);
            (x + w * k as f32 / 63.0, y + h * (-wright_dsp::to_db(v.max(1e-4)) / 60.0).clamp(0.0, 1.0))
        })
        .collect();
    let on: Vec<_> = line.iter().map(|q| pn.at(q.0, q.1)).collect();
    wright_core::face::draw::under(&pn.p, &on, pn.at(0.0, y + h).y, clear(BLUE, 0.35), clear(BLUE, 0.10));
    pn.path(&line, 1.4, BLUE);
}

/// Sets algorithm, decay and curve so that they come close to the loaded response.
fn rebuild(pn: &mut Panel) {
    let Some(table) = pn.shared.array(places::OWN).filter(|t| t.len() > 64) else {
        return;
    };
    let [l, _] = wright_core::audio::at_rate(&table, 48_000.0);
    let t = places::decay_of(&l, 48_000.0);
    let middle = (t[3] * t[4] * t[5]).cbrt().clamp(0.1, 60.0);
    // The kind whose natural length is nearest.
    let kind = if middle < 0.7 {
        1
    } else if middle < 1.3 {
        4
    } else if middle < 3.2 {
        6
    } else {
        14
    };
    pn.set(ALGO, kind as f32);
    pn.set(DECAY, middle);
    pn.set(SIZE, 1.0);
    for k in 0..D_BANDS {
        let f = [45.0, 150.0, 500.0, 1500.0, 4500.0, 11_000.0][k];
        let near = super::first::band_at(f);
        pn.set(D1_FREQ as usize + 3 * k, f);
        pn.set(D1_TIME as usize + 3 * k, (t[near] / middle / KINDS[kind].tilt[near]).clamp(0.25, 4.0));
        pn.set(D1_WIDE as usize + 3 * k, 1.0);
    }
    pn.shared.say("The algorithm now decays like the file");
}

fn response(pn: &Panel, x: f32, y: f32, w: f32, h: f32, level: f32) {
    let th = pn.th;
    let mid = y + h / 2.0;
    pn.line((x, mid), (x + w, mid), 0.8, clear(th.ink, 0.5));
    if pn.shared.array(places::OWN).is_none_or(|t| t.len() < 64) {
        pn.title(x + w / 2.0, mid - 22.0, 20.0, Al::Mid, th.ink, "No response yet");
        pn.text(
            x + w / 2.0,
            mid + 20.0,
            12.0,
            Al::Mid,
            th.dim,
            "A recording of a clap, a balloon or a sweep turned into an impulse, as a WAV file",
        );
        return;
    }
    let all: Vec<f32> = (0..96).map(|k| pn.probe(500 + k)).collect();
    let top = all.iter().fold(1e-9f32, |a, b| a.max(*b));
    for (k, v) in all.iter().enumerate() {
        // Loudness in dB, so that the tail is visible.
        let t = ((wright_dsp::to_db(v / top) + 60.0) / 60.0).clamp(0.0, 1.0);
        let gx = x + w * k as f32 / 96.0;
        let wave = 1.0 + 0.15 * (level * 5.0).min(1.0) * (pn.time as f32 * 20.0 - k as f32 * 0.6).sin();
        for (j, o) in [0.0, 0.33, 0.66].into_iter().enumerate() {
            let e = t * wave * h * 0.48 * [1.0, 0.72, 0.87][j];
            pn.line((gx + o * w / 96.0, mid - e), (gx + o * w / 96.0, mid + e), 1.1, clear(if k == 0 { RED } else { th.ink }, 0.8));
        }
    }
}

/// All algorithms at once, in four columns.
fn algorithms(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    paper(pn, x, y, w, h);
    let now = pn.pick_of(ALGO);
    let (cw, ch) = ((w - 16.0) / 4.0, (h - 12.0) / 7.0);
    for (k, kind) in KINDS.iter().enumerate() {
        let (cx, cy) = (x + 8.0 + (k / 7) as f32 * cw, y + 6.0 + (k % 7) as f32 * ch);
        let r = pn.touch(("algorithm", k), pn.rect(cx, cy, cw - 3.0, ch - 1.0), Sense::click());
        if r.clicked() {
            pn.set(ALGO, k as f32);
        }
        if k == now {
            pn.fill(cx, cy + 1.0, cw - 4.0, ch - 3.0, 1.0, RED);
        } else if r.hovered() {
            pn.fill(cx, cy + 1.0, cw - 4.0, ch - 3.0, 1.0, clear(RED, 0.14));
        }
        pn.text(cx + 7.0, cy + ch / 2.0 - 0.5, 11.0, Al::Left, if k == now { Color32::WHITE } else { th.ink }, kind.name);
    }
}

fn main_knobs(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    paper(pn, x, y, w, h);
    let how = KINDS[pn.pick_of(ALGO).min(KINDS.len() - 1)].how;
    let whole = matches!(how, How::Place | How::Own);
    let main = if whole { TIMES as usize } else { DECAY as usize };
    pn.knob(main, x + 62.0, y + 58.0, 38.0);
    let text = pn.defs[main].text(pn.v(main), pn.defs);
    pn.title(x + 62.0, y + 128.0, 21.0, Al::Mid, th.accent, &text);
    pn.text(x + 62.0, y + 147.0, 10.0, Al::Mid, th.dim, if whole { "of its own length" } else { "until 60 dB are gone" });
    pn.line((x + 124.0, y + 14.0), (x + 124.0, y + h - 14.0), 0.8, th.line);
    pn.knobs(&[SIZE as usize, DISTANCE as usize, MIX as usize], x + 164.0, y + 44.0, 24.0, 76.0);
    pn.knob(SPREAD, x + 392.0, y + 44.0, 24.0);
    pn.slider(PRE, x + 142.0, y + 112.0, 130.0);
    pn.pick_bare(PRE_SYNC, x + 142.0, y + 131.0, 130.0);
    pn.slider(PRE_BACK, x + 290.0, y + 112.0, 126.0);
    let on = pn.on(FREEZE);
    if pn.button("Freeze", x + 290.0, y + 131.0, 126.0, 22.0, on) {
        pn.set(FREEZE, !on as u8 as f32);
    }
}

fn curves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    paper(pn, x, y, w, h);
    let tab = pn.num("curve") as usize;
    for (k, name) in ["Decay", "Before", "After"].iter().enumerate() {
        if pn.button(name, x + 10.0 + k as f32 * 74.0, y + 9.0, 70.0, 22.0, tab == k) {
            pn.set_num("curve", k as f32);
        }
    }
    let hint = ["How long each pitch rings: drag the points, wheel for the width", "Equaliser before the space", "Equaliser of the echo"]
        [tab.min(2)];
    pn.text(x + w - 12.0, y + 20.0, 10.5, Al::Right, th.dim, hint);
    let (gx, gy, gw, gh) = (x + 10.0, y + 38.0, w - 20.0, h - 98.0);
    pn.glass(gx, gy, gw, gh);
    pn.freq_grid(gx, gy, gw, gh);
    pn.spectrum(SHOWN, gx, gy + 6.0, gw, gh - 6.0, clear(BLUE, 0.35), true);
    let place = |f: f32| gx + gw * Panel::freq_place(f);
    let freq = |q: f32| 20.0 * 1000f32.powf(((q - gx) / gw).clamp(0.0, 1.0));
    let (count, first, step) = [(D_BANDS, D1_FREQ as usize, 3), (B_BANDS, B1_FREQ as usize, 4), (A_BANDS, A1_FREQ as usize, 5)][tab.min(2)];
    let decays = tab == 0;
    // Height of a value on the glass: two octaves of time or 24 dB each way.
    let to_y = |v: f32| gy + gh * (0.5 - 0.46 * if decays { v.max(0.01).log2() / 2.0 } else { v / 24.0 });
    for t in if decays { [0.25f32, 0.5, 1.0, 2.0, 4.0] } else { [-24.0, -12.0, 0.0, 12.0, 24.0] } {
        let ly = to_y(t);
        pn.line((gx, ly), (gx + gw, ly), if t == if decays { 1.0 } else { 0.0 } { 1.2 } else { 0.6 }, clear(th.ink, 0.18));
        let name = if decays {
            let s = t * if matches!(KINDS[pn.pick_of(ALGO).min(KINDS.len() - 1)].how, How::Place | How::Own) { 1.0 } else { pn.v(DECAY) };
            if s < 1.0 { format!("{:.0} ms", s * 1000.0) } else { format!("{s:.1} s") }
        } else {
            format!("{t:+.0} dB")
        };
        pn.text(gx + 6.0, (ly - 7.0).max(gy + 9.0), 9.0, Al::Left, th.dim, &name);
    }
    let rate = 48_000.0;
    let mut bands = [[0f32; 3]; D_BANDS];
    for (k, b) in bands.iter_mut().enumerate() {
        for (j, v) in b.iter_mut().enumerate() {
            *v = pn.v(D1_FREQ as usize + 3 * k + j);
        }
    }
    let sum = |pn: &Panel, f: f32| -> f32 {
        (0..count)
            .map(|k| {
                let i = first + step * k - 1;
                eq::curve(pn.v(i) as usize, pn.v(i + 1), pn.v(i + 2), pn.v(i + 3), rate, f)
            })
            .sum()
    };
    let kind = &KINDS[pn.pick_of(ALGO).min(KINDS.len() - 1)];
    let color = [RED, BLUE, th.ink][tab.min(2)];
    let n = 121;
    let line: Vec<_> = (0..n)
        .map(|k| {
            let q = gx + gw * k as f32 / (n - 1) as f32;
            (q, to_y(if decays { curve(&bands, freq(q)) } else { sum(pn, freq(q)).clamp(-30.0, 30.0) }).clamp(gy + 1.0, gy + gh - 1.0))
        })
        .collect();
    if decays {
        // What the algorithm itself does to the course.
        let own: Vec<_> = (0..n)
            .map(|k| {
                let f = freq(gx + gw * k as f32 / (n - 1) as f32);
                let b = super::tank::CENTRES.iter().rposition(|c| *c <= f).unwrap_or(0).min(super::tank::BANDS - 2);
                let t = ((f / super::tank::CENTRES[b]).ln() / (super::tank::CENTRES[b + 1] / super::tank::CENTRES[b]).ln()).clamp(0.0, 1.0);
                let tilt = kind.tilt[b] * (kind.tilt[b + 1] / kind.tilt[b]).powf(t);
                (gx + gw * k as f32 / (n - 1) as f32, to_y(tilt * curve(&bands, f)).clamp(gy + 1.0, gy + gh - 1.0))
            })
            .collect();
        if !matches!(kind.how, How::Place | How::Own | How::Burst(_)) {
            let on: Vec<_> = own.iter().map(|q| pn.at(q.0, q.1)).collect();
            wright_core::face::draw::under(&pn.p, &on, pn.at(0.0, gy + gh).y, clear(RED, 0.16), clear(RED, 0.03));
            pn.path(&own, 1.0, clear(RED, 0.55));
        }
    }
    pn.path(&line, 2.0, color);
    let names = ["chosen decay", "chosen before", "chosen after"];
    let slot = names[tab.min(2)];
    let chosen = (pn.num(slot) as usize).min(count - 1);
    for k in 0..count {
        let i = first + step * k;
        let off = !decays && pn.v(i - 1) as usize == 0;
        let flat = !decays && matches!(pn.v(i - 1) as usize, 4..=6);
        let v = if flat || off { if decays { 1.0 } else { 0.0 } } else { pn.v(i + 1) };
        let (px, py) = (place(pn.v(i)), to_y(v).clamp(gy + 6.0, gy + gh - 6.0));
        let r = pn.touch(("point", tab, k), Rect::from_center_size(pn.at(px, py), Vec2::splat(20.0)), Sense::click_and_drag());
        if r.dragged() || r.clicked() {
            pn.set_num(slot, k as f32);
        }
        if r.dragged()
            && let Some(q) = r.interact_pointer_pos()
        {
            let q = q - pn.origin;
            pn.set(i, freq(q.x));
            if !flat && !off {
                let t = ((gy + gh * 0.5 - q.y) / (gh * 0.46)).clamp(-1.0, 1.0);
                pn.set(i + 1, if decays { (t * 2.0).exp2() } else { t * 24.0 });
            }
        }
        if r.double_clicked() {
            pn.set(i + 1, if decays { 1.0 } else { 0.0 });
        }
        if r.hovered() {
            let wheel = pn.ui.input(|u| u.smooth_scroll_delta.y);
            if wheel != 0.0 {
                let q = i + 2;
                let to = (pn.norm(q) + wheel * 0.0012).clamp(0.0, 1.0);
                pn.set_norm(q, to);
            }
        }
        let on = k == chosen;
        pn.circle(
            px,
            py,
            if on || r.hovered() { 8.5 } else { 7.0 },
            if off {
                th.panel
            } else if on {
                color
            } else {
                clear(color, 0.75)
            },
        );
        pn.ring(px, py, if on || r.hovered() { 8.5 } else { 7.0 }, 1.2, if off { th.dim } else { th.panel });
        pn.text(px, py, 9.5, Al::Mid, if off { th.dim } else { Color32::WHITE }, &format!("{}", k + 1));
    }
    // The chosen point in numbers.
    let i = first + step * chosen;
    let sy = y + h - 34.0;
    pn.title(x + 14.0, sy, 15.0, Al::Left, color, &format!("Point {}", chosen + 1));
    if decays {
        pn.slider(i, x + 84.0, sy - 2.0, 160.0);
        pn.slider(i + 1, x + 264.0, sy - 2.0, 160.0);
        pn.slider(i + 2, x + 444.0, sy - 2.0, 120.0);
        if pn.button("Flat", x + w - 62.0, sy - 10.0, 50.0, 22.0, false) {
            for k in 0..D_BANDS {
                pn.set(D1_TIME as usize + 3 * k, 1.0);
            }
        }
    } else {
        pn.pick_bare(i - 1, x + 80.0, sy - 10.0, 96.0);
        let wide = if tab == 2 { 108.0 } else { 134.0 };
        for j in 0..3 {
            pn.slider(i + j, x + 190.0 + (wide + 14.0) * j as f32, sy - 2.0, wide);
        }
        if tab == 2 {
            pn.pick_bare(i + 3, x + w - 82.0, sy - 10.0, 72.0);
        }
    }
}

fn more(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    paper(pn, x, y, w, h);
    let tab = pn.num("more") as usize;
    for (k, name) in ["Structure", "Pitch", "Dynamics", "Character"].iter().enumerate() {
        if pn.button(name, x + 10.0 + k as f32 * 103.5, y + 9.0, 100.0, 22.0, tab == k) {
            pn.set_num("more", k as f32);
        }
    }
    match tab {
        0 => {
            pn.knob_grid(
                &[
                    EARLY as usize,
                    LATE as usize,
                    SEND as usize,
                    CROSS as usize,
                    BUILD as usize,
                    DENSITY as usize,
                    MOTION as usize,
                    SPEED as usize,
                ],
                x + 6.0,
                y + 72.0,
                w - 12.0,
                4,
                25.0,
                92.0,
            );
            // The first quarter of a second: reflections as lines, then the tail.
            let (gx, gy, gw, gh) = (x + 12.0, y + 212.0, w - 24.0, 46.0);
            pn.glass(gx, gy, gw, gh);
            timeline(pn, gx + 4.0, gy + 3.0, gw - 8.0, gh - 6.0);
        }
        1 => {
            pn.knob(SHIMMER, x + 70.0, y + 92.0, 34.0);
            pn.knob(CLIMB, x + 176.0, y + 92.0, 24.0);
            pn.knob(BLEND, x + 270.0, y + 92.0, 24.0);
            pn.knob(SHIM_TONE, x + 364.0, y + 92.0, 24.0);
            for (k, p) in [VOICE1, VOICE2].into_iter().enumerate() {
                let by = y + 168.0 + 46.0 * k as f32;
                pn.slider(p, x + 18.0, by, 190.0);
                for (j, (name, v)) in [("−12", -12.0), ("+5", 5.0), ("+7", 7.0), ("+12", 12.0), ("+19", 19.0)].into_iter().enumerate() {
                    let on = (pn.v(p) - v).abs() < 0.05;
                    if pn.button(name, x + 222.0 + 39.0 * j as f32, by - 8.0, 36.0, 21.0, on) {
                        pn.set(p, v);
                    }
                }
            }
            pn.text(x + 18.0, y + 252.0, 10.5, Al::Left, th.dim, "Climbs on: how much goes round again and rises a further step each time");
        }
        2 => {
            pn.title(x + 16.0, y + 48.0, 14.0, Al::Left, BLUE, "Step back while the music plays");
            pn.knobs(&[DUCK as usize, DUCK_AT as usize, DUCK_TIME as usize], x + 50.0, y + 88.0, 22.0, 92.0);
            pn.switch_named(DUCK_SIDE, x + 290.0, y + 72.0, "By second input");
            let down = -pn.probe(2) / 30.0;
            pn.fill(x + 290.0, y + 92.0, 124.0, 8.0, 0.0, clear(th.ink, 0.12));
            pn.fill(x + 290.0, y + 92.0, 124.0 * down.clamp(0.0, 1.0), 8.0, 0.0, BLUE);
            pn.text(x + 290.0, y + 112.0, 10.0, Al::Left, th.dim, "taken away");
            pn.line((x + 14.0, y + 142.0), (x + w - 14.0, y + 142.0), 0.8, th.line);
            pn.switch_named(GATE, x + 16.0, y + 160.0, "Gate: cut the echo off");
            pn.led(x + w - 28.0, y + 160.0, 5.0, RED, if pn.on(GATE) { pn.probe(1) } else { 0.0 });
            pn.knobs(&[GATE_AT as usize, GATE_TIME as usize, GATE_FALL as usize], x + 50.0, y + 206.0, 22.0, 92.0);
            pn.pick(GATE_SYNC, x + 290.0, y + 198.0, 124.0);
        }
        _ => {
            pn.text(x + 16.0, y + 48.0, 11.0, Al::Left, th.dim, "Era of the machine");
            let names = super::ERA_NAMES;
            for (k, name) in names.iter().enumerate() {
                let (c, r) = ((k % 3) as f32, (k / 3) as f32);
                let on = pn.pick_of(ERA) == k;
                if pn.button(name, x + 14.0 + c * 136.0, y + 60.0 + r * 28.0, 132.0, 25.0, on) {
                    pn.set(ERA, k as f32);
                }
            }
            let about = [
                "Clean, as fine as the numbers are",
                "18 bits of patience, a little less treble",
                "Narrower, moving, a soft grain in the tail",
                "Eight kilohertz and coarse steps, dark and thick",
                "Tubes and transformers before and after",
                "A cheap box with a small loudspeaker",
            ][pn.pick_of(ERA).min(5)];
            pn.text(x + 16.0, y + 128.0, 11.0, Al::Left, th.ink, about);
            pn.line((x + 14.0, y + 148.0), (x + w - 14.0, y + 148.0), 0.8, th.line);
            pn.knob(THICK, x + 70.0, y + 194.0, 30.0);
            pn.text(x + 124.0, y + 186.0, 11.0, Al::Left, th.dim, "Saturates the echo and lifts its quiet parts,");
            pn.text(x + 124.0, y + 202.0, 11.0, Al::Left, th.dim, "so that it stays audible in a full mix.");
        }
    }
}

/// Reflections of the drawn room over time, with the course of the tail.
fn timeline(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let k = &KINDS[pn.pick_of(ALGO).min(KINDS.len() - 1)];
    let (size, decay) = (pn.v(SIZE), pn.v(DECAY));
    let span = (0.12 + 0.3 * decay).clamp(0.2, 4.0);
    let pre = pn.v(PRE).min(span * 0.4);
    let at = |t: f32| x + w * ((pre + t) / span).min(1.0);
    let begin = 0.001 * (k.lines.0 * size + 0.4 * k.build * pn.v(BUILD));
    let tail: Vec<_> = (0..=70)
        .map(|j| {
            let t = (span - pre) * j as f32 / 70.0;
            let rise = 1.0 - (-t / begin.max(0.002)).exp();
            pn.at(at(t), y + h * (1.0 - 0.72 * pn.v(LATE).min(1.25) * rise * 10f32.powf(-1.2 * t / decay.max(0.05))))
        })
        .collect();
    wright_core::face::draw::under(&pn.p, &tail, pn.at(0.0, y + h).y, clear(BLUE, 0.35), clear(BLUE, 0.12));
    if k.early > 0.0 {
        super::shape_of(k, size, pn.v(DISTANCE)).images(|t, level, _, order| {
            if pre + t < span {
                let high = h * (level * pn.v(EARLY) * k.early).min(1.0).powf(0.6);
                pn.line(
                    (at(t), y + h),
                    (at(t), y + h - high),
                    if order == 1 { 1.6 } else { 0.8 },
                    clear(RED, if order == 1 { 0.9 } else { 0.45 }),
                );
            }
        });
    }
    pn.line((x + 1.0, y), (x + 1.0, y + h), 1.6, th.ink);
    pn.text(x + w - 4.0, y + 8.0, 9.5, Al::Right, th.dim, &format!("first {span:.1} s"));
}

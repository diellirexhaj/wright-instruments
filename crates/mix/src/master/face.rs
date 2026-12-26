//! The window of the mastering chain: a broadcast instrument with green screens. The large one
//! shows the music as a glowing trace, and in colour where it has more or less than the model.

use super::{BANDS, D, P, PARTS, SPEC, T, assist, borders, cell, law, part, plan, reference, tone};
use crate::band::Law;
use crate::kit::hand::{begin, end, fine, hz_text, inside, slide, switch, weave, wheel};
use crate::kit::scope::{DOTS, dot_hz};
use crate::kit::targets::{TARGETS, smooth};
use crate::limit::TARGETS as GOALS;
use wright_core::face::light;
use wright_core::face::*;

const GREEN: u32 = 0x74f5a2;
const AMBER: u32 = 0xffb545;
const HOT: u32 = 0xff6a4d;
/// The screen in the middle.
const SX: f32 = 274.0;
const SY: f32 = 48.0;
const SW: f32 = 660.0;
const SH: f32 = 366.0;
const NAMES: [&str; PARTS] = ["Lows", "Low mids", "High mids", "Highs"];
/// How long the assistant listens, and then checks itself.
const LISTENS: f32 = 15.0;
const CHECKS: f32 = 8.0;

pub fn draw(pn: &mut Panel) {
    let (w, h) = (SPEC.size.0, SPEC.size.1);
    // Painted steel under a lamp.
    light::field(&pn.p, pn.rect(0.0, 0.0, w, h), 0.0, 9, 9, |u, v| {
        let near = (-((u - 0.5) * 1.5).powi(2) - (v * 1.3).powi(2)).exp();
        between(rgb(0x222826), rgb(0x4a5650), near)
    });
    pn.fill(0.0, 0.0, w, 1.0, 0.0, clear(Color32::WHITE, 0.12));
    pn.fill(0.0, 428.0, w, 1.0, 0.0, clear(Color32::BLACK, 0.45));
    pn.fill(0.0, 429.0, w, 1.0, 0.0, clear(Color32::WHITE, 0.08));
    helper(pn);
    numbers(pn);
    middle(pn);
    right(pn);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Chain", "Reference", "Assistant"].into_iter().enumerate() {
        if key(pn, ("tab", k), 24.0 + k as f32 * 112.0, 440.0, 106.0, 24.0, name, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    match tab {
        1 => references(pn),
        2 => assistant(pn),
        _ => chain(pn),
    }
}

/// A tube behind glass.
fn screen(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let r = pn.rect(x, y, w, h);
    light::rim(&pn.p, r.expand(5.0), 7.0, 2.5, -0.35);
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 5.0, rgb(0x121614));
    light::field(&pn.p, r, 3.0, 9, 9, |u, v| {
        let near = (-((u - 0.5) * 1.9).powi(2) - ((v - 0.55) * 1.9).powi(2)).exp();
        between(rgb(0x030a06), rgb(0x0d2a1a), near)
    });
    lines(pn, x, y, w, h);
    light::inner_shadow(&pn.p, r, 3.0, 14.0, 0.6);
}

/// The lines of the tube.
fn lines(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let rows = (h / 2.0) as usize;
    weave(&pn.p, 2, rows, |k, j| {
        (pn.at(x + w * k as f32, y + h * j as f32 / (rows - 1) as f32), Color32::from_black_alpha(if j % 2 == 0 { 0 } else { 46 }))
    });
}

/// The glass in front of a picture.
fn glass(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    lines(pn, x, y, w, h);
    light::gloss(&pn.p, pn.rect(x, y, w, h), 3.0, 0.07);
}

/// A key with a lamp in it.
#[allow(clippy::too_many_arguments)]
fn key(pn: &mut Panel, id: (&str, usize), x: f32, y: f32, w: f32, h: f32, name: &str, on: bool) -> bool {
    let r = pn.touch(id, pn.rect(x, y, w, h), Sense::click());
    let c = if on {
        rgb(0x2a7a4e)
    } else if r.hovered() {
        rgb(0x59675f)
    } else {
        rgb(0x4a554e)
    };
    // A cap that stands out of its frame, and lies deeper while it is on.
    let cap = pn.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0);
    if on {
        light::haze(&pn.p, pn.rect(x, y, w, h), 3.0, 9.0, clear(rgb(GREEN), 0.30));
    } else {
        pn.fill(x, y + 1.5, w, h, 3.0, Color32::from_black_alpha(90));
    }
    pn.fill(x, y, w, h, 3.0, rgb(0x141917));
    light::lit_box(&pn.p, cap, 2.5, c, if on { -0.06 } else { 0.10 });
    if on {
        weave(&pn.p, 9, 2, |k, j| {
            let t = k as f32 / 4.0 - 1.0;
            (pn.at(x + 1.0 + (w - 2.0) * (0.5 + 0.5 * t), y + 1.0 + (h - 2.0) * j as f32), clear(rgb(GREEN), 0.30 * (1.0 - t * t)))
        });
    }
    pn.text(x + w / 2.0, y + h / 2.0, 11.5, Al::Mid, if on { rgb(0xd6ffe6) } else { pn.th.ink }, name);
    r.clicked()
}

fn number(v: f32) -> String {
    if v <= -69.9 { "--.-".into() } else { format!("{v:.1}") }
}

fn goal(pn: &Panel) -> (&'static str, f32, f32) {
    GOALS[pn.pick_of(P::GOAL).min(GOALS.len() - 1)]
}

fn again(pn: &Panel) {
    let c = &pn.shared.probe[cell::AGAIN];
    c.set((c.get() + 1.0) % 1000.0);
}

// ---------------------------------------------------------------- left: the numbers

fn numbers(pn: &mut Panel) {
    let (x, y, w, h) = (24.0, 20.0, 236.0, 394.0);
    screen(pn, x, y, w, h);
    let (green, dim) = (rgb(GREEN), clear(rgb(GREEN), 0.62));
    let (_, aim, top) = goal(pn);
    let whole = pn.probe(cell::WHOLE);
    pn.text(x + 14.0, y + 18.0, 11.0, Al::Left, dim, "Loudness so far, LUFS");
    let away = whole - aim;
    let c = if whole <= -69.9 {
        dim
    } else if away.abs() <= 1.0 {
        green
    } else {
        rgb(AMBER)
    };
    let text = number(whole);
    let half = 0.5 * 0.6 * 50.0 * text.len() as f32;
    weave(&pn.p, 9, 7, |k, j| {
        let (u, v) = (k as f32 / 4.0 - 1.0, j as f32 / 3.0 - 1.0);
        let a = 0.20 * (1.0 - u * u) * (1.0 - v * v);
        (pn.at(x + 12.0 + half + u * (half + 10.0), y + 56.0 + v * 34.0), clear(c, a))
    });
    pn.write(Face::Mono, x + 12.0, y + 56.0, 50.0, Al::Left, c, &text);
    let words = if whole <= -69.9 {
        "waits for sound".into()
    } else if away.abs() < 0.5 {
        "on the goal".into()
    } else {
        format!("{:.1} LU {} the goal", away.abs(), if away > 0.0 { "above" } else { "below" })
    };
    pn.text(x + 14.0, y + 94.0, 11.5, Al::Left, c, &words);
    pn.pick_bare(P::GOAL, x + 14.0, y + 108.0, 140.0);
    pn.text(x + 14.0, y + 146.0, 11.0, Al::Left, dim, &format!("{aim:.0} LUFS, {top:.1} dBTP"));
    let peak = pn.probe(cell::TOP);
    let rows = [
        ("Momentary", number(pn.probe(cell::MOMENT)), false),
        ("Short", number(pn.probe(cell::SHORT)), false),
        ("Loudest short", number(pn.probe(cell::MOST_SHORT)), false),
        ("Range, LU", format!("{:.1}", pn.probe(cell::RANGE)), false),
        ("True peak", number(peak), peak > top + 0.05),
        ("Peak to loud", if whole > -69.9 { format!("{:.1}", peak - whole) } else { "--.-".into() }, false),
    ];
    for (k, (name, value, hot)) in rows.into_iter().enumerate() {
        let ry = y + 174.0 + k as f32 * 26.0;
        pn.text(x + 14.0, ry, 11.0, Al::Left, dim, name);
        pn.text(x + 168.0, ry, 14.0, Al::Right, if hot { rgb(HOT) } else { green }, &value);
        pn.line((x + 14.0, ry + 12.0), (x + 168.0, ry + 12.0), 1.0, clear(green, 0.10));
    }
    let t = pn.probe(cell::TIME) as i32;
    pn.text(x + 14.0, y + 339.0, 11.0, Al::Left, dim, &format!("heard for {}:{:02}", t / 60, t % 60));
    if key(pn, ("again", 0), x + 14.0, y + 356.0, 154.0, 24.0, "Start again", false) {
        again(pn);
    }
    // Two columns of light: momentary and short, over a scale around the goal.
    let (bx, by, bh) = (x + 200.0, y + 16.0, h - 46.0);
    let (hi, lo) = (aim + 9.0, aim - 18.0);
    let at = |l: f32| by + bh * ((hi - l) / (hi - lo)).clamp(0.0, 1.0);
    for (k, i) in [cell::MOMENT, cell::SHORT].into_iter().enumerate() {
        let from = at(pn.probe(i));
        let cx = bx + k as f32 * 14.0;
        shine(pn, cx, 11.0, from, by + bh, green);
        for s in 0..(bh / 4.0) as usize {
            let sy = by + s as f32 * 4.0;
            let l = hi - (hi - lo) * (s as f32 * 4.0) / bh;
            let c = if l > aim + 1.0 { rgb(AMBER) } else { green };
            pn.fill(cx, sy, 11.0, 3.0, 0.0, clear(c, if sy >= from { if l > aim - 1.0 { 1.0 } else { 0.72 } } else { 0.09 }));
        }
        pn.text(cx + 5.5, by + bh + 14.0, 11.0, Al::Mid, dim, ["M", "S"][k]);
    }
    let gy = at(aim);
    pn.line((bx - 5.0, gy), (bx + 30.0, gy), 1.5, rgb(0xeafff2));
    for d in [6.0, -6.0, -12.0] {
        pn.text(bx - 4.0, at(aim + d), 11.0, Al::Right, clear(green, 0.62), &format!("{d:+.0}"));
    }
}

/// The light that a column throws on the glass around it.
fn shine(pn: &Panel, x: f32, w: f32, from: f32, to: f32, color: Color32) {
    if to - from < 2.0 {
        return;
    }
    weave(&pn.p, 4, 4, |k, j| {
        let a = [0.0, 0.26, 0.26, 0.0][k] * [0.0, 1.0, 1.0, 0.0][j];
        (pn.at([x - 13.0, x, x + w, x + w + 13.0][k], [from - 14.0, from, to, to + 8.0][j]), clear(color, a))
    });
}

// ---------------------------------------------------------------- the screen in the middle

fn middle(pn: &mut Panel) {
    let now = pn.num("screen") as usize;
    for (k, name) in ["Spectrum", "Waterfall", "Stereo", "Dynamics"].into_iter().enumerate() {
        if key(pn, ("screen", k), SX - 3.0 + k as f32 * 92.0, 17.0, 88.0, 22.0, name, now == k) {
            pn.set_num("screen", k as f32);
        }
    }
    match now {
        0 => {
            pn.text(SX + 496.0, 28.0, 11.0, Al::Right, pn.th.dim, "Compared with");
            pn.pick_bare(P::COMPARE, SX + 505.0, 17.0, 158.0);
        }
        1 | 3 => {
            pn.text(SX + 580.0, 28.0, 11.0, Al::Right, pn.th.dim, "Shows");
            pn.pick_bare(P::SPEED, SX + 589.0, 17.0, 74.0);
        }
        _ => {}
    }
    screen(pn, SX, SY, SW, SH);
    match now {
        1 => waterfall(pn),
        2 => stereo(pn),
        3 => dynamics(pn),
        _ => inside(pn, SX, SY, SW, SH, spectrum),
    }
    glass(pn, SX, SY, SW, SH);
}

fn x_of(f: f32) -> f32 {
    SX + SW * (f / 20.0).ln() / 1000f32.ln()
}

fn hz_of(x: f32) -> f32 {
    20.0 * 1000f32.powf(((x - SX) / SW).clamp(0.0, 1.0))
}

/// Music falls by about 4.5 dB per octave; the screen lifts it, so that it lies level.
fn tilted(level: f32, f: f32) -> f32 {
    level + 4.5 * (f / 1000.0).log2()
}

fn y_of(level: f32) -> f32 {
    SY + SH * (-(level + 6.0) / 78.0)
}

/// Middle of the scale of the equaliser, and what a decibel is worth.
const ZERO: f32 = SY + SH * 0.5;
const STEP: f32 = SH * 0.42 / 15.0;

fn wanted(pn: &Panel) -> Option<Vec<f32>> {
    match pn.pick_of(P::COMPARE) {
        1 => Some(TARGETS[pn.pick_of(P::AIM).min(TARGETS.len() - 1)].curve()),
        2 => pn.shared.array(reference::FACTS[pn.pick_of(P::SLOT).min(3)]).and_then(|t| reference::facts(&t).map(|(_, s)| smooth(s, 4))),
        _ => None,
    }
}

fn spectrum(pn: &mut Panel) {
    let green = rgb(GREEN);
    let grid = clear(green, 0.09);
    let marks = [30.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0];
    for f in marks {
        let x = x_of(f);
        pn.line((x, SY), (x, SY + SH), 1.0, grid);
    }
    for d in [-12.0f32, -6.0, 0.0, 6.0, 12.0] {
        let y = ZERO - d * STEP;
        pn.line((SX, y), (SX + SW, y), 1.0, if d == 0.0 { clear(green, 0.22) } else { grid });
    }
    let own: Vec<f32> = (0..DOTS).map(|k| pn.probe(cell::OUT + k)).collect();
    // Which dots are on the screen, where they stand, and how far each is lifted.
    let seen: Vec<(usize, f32, f32)> = (0..DOTS)
        .map(|k| (k, dot_hz(k as f32)))
        .filter(|(_, f)| (18.0..21_000.0).contains(f))
        .map(|(k, f)| (k, x_of(f), tilted(0.0, f)))
        .collect();
    let line = |v: &[f32], more: f32| -> Vec<(f32, f32)> {
        seen.iter().map(|(k, x, lift)| (*x, y_of(v[*k] + more + lift).min(SY + SH + 4.0))).collect()
    };
    // The wanted balance is moved to where the music is, slowly, so that it does not jump.
    if let Some(want) = wanted(pn) {
        let heard: Vec<usize> = (0..DOTS).filter(|k| (60.0..12_000.0).contains(&dot_hz(*k as f32)) && own[*k] > -90.0).collect();
        if heard.len() > 40 {
            let now = heard.iter().map(|k| own[*k] - want[*k]).sum::<f32>() / heard.len() as f32;
            let old = pn.num("lift");
            let next = if old == 0.0 { now } else { old + (now - old) * 0.03 };
            pn.set_num("lift", next);
        }
        let lift = pn.num("lift");
        if lift != 0.0 {
            let ice = rgb(0xbfe8ff);
            let (high, middle, low) = (line(&want, lift + 4.0), line(&want, lift), line(&want, lift - 4.0));
            weave(&pn.p, middle.len(), 5, |k, j| {
                let y = [high[k].1 - 10.0, high[k].1, middle[k].1, low[k].1, low[k].1 + 10.0][j];
                (pn.at(middle[k].0, y), clear(ice, [0.0, 0.08, 0.17, 0.08, 0.0][j]))
            });
            // Where the music has more than the model, and where it has less.
            let is = line(&smooth(&own, 4), 0.0);
            let awake = if heard.len() > 40 { 0.55 } else { 0.0 };
            weave(&pn.p, middle.len(), 2, |k, j| {
                let more = middle[k].1 - is[k].1;
                let a = ((more.abs() - 9.0) / 40.0).clamp(0.0, 1.0) * awake;
                let y = if j == 0 { middle[k].1 } else { middle[k].1 - more.clamp(-90.0, 90.0) };
                (pn.at(middle[k].0, y), clear(if more > 0.0 { rgb(AMBER) } else { rgb(0x62b8ff) }, a * [0.35, 1.0][j]))
            });
            pn.path(&middle, 1.5, clear(ice, 0.9));
            for (k, (c, text)) in [(rgb(AMBER), "more than the model"), (rgb(0x8fccff), "less than the model")].into_iter().enumerate() {
                let y = SY + 42.0 + 15.0 * k as f32;
                pn.circle(SX + 16.0, y, 3.5, c);
                pn.text(SX + 25.0, y, 11.0, Al::Left, clear(c, 0.9), text);
            }
        }
    }
    let points = line(&own, 0.0);
    let base = SY + SH;
    weave(&pn.p, points.len(), 4, |k, j| {
        let (x, y) = points[k];
        let tall = (base - y).max(0.0);
        (pn.at(x, y + [0.0, 12f32.min(tall), tall * 0.5 + 6f32.min(tall * 0.5), tall][j]), clear(green, [0.55, 0.34, 0.17, 0.05][j]))
    });
    let trace: Vec<_> = points.iter().map(|q| pn.at(q.0, q.1)).collect();
    light::neon(&pn.p, &trace, 1.5, 11.0, green);
    crossings(pn);
    // The numbers lie on a dark strip, so that no line runs through them.
    pn.fill(SX, SY + SH - 17.0, SW, 17.0, 0.0, clear(rgb(0x06110b), 0.82));
    for f in marks {
        pn.text(
            x_of(f) + 4.0,
            SY + SH - 9.0,
            11.0,
            Al::Left,
            clear(green, 0.7),
            &if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) },
        );
    }
    for d in [-12.0f32, -6.0, 0.0, 6.0, 12.0] {
        let text = if d == 0.0 { "0".into() } else { format!("{d:+.0}") };
        let (y, w) = (ZERO - d * STEP - 9.0, 6.0 + 6.8 * text.len() as f32);
        pn.fill(SX + SW - 3.0 - w, y - 7.5, w, 15.0, 2.0, clear(rgb(0x06110b), 0.80));
        pn.text(SX + SW - 6.0, y, 11.0, Al::Right, rgb(AMBER), &text);
    }
    equaliser(pn);
}

/// The borders of the four parts, with what each part does at the top.
fn crossings(pn: &mut Panel) {
    let green = rgb(GREEN);
    let on = pn.on(P::PARTS_ON);
    let cuts = borders(|i| pn.v(i));
    let edge = [20.0, cuts[0], cuts[1], cuts[2], 20_000.0];
    for (k, p) in [P::X1, P::X2, P::X3].into_iter().enumerate() {
        let x = x_of(cuts[k]);
        let r = pn.touch(("border", k), pn.rect(x - 6.0, SY + SH - 40.0, 12.0, 24.0), Sense::click_and_drag());
        let i = p as usize;
        if r.drag_started() {
            begin(pn, &[i]);
        }
        if r.dragged() {
            let to = hz_of(x + r.drag_delta().x * if fine(pn) { 0.2 } else { 1.0 });
            slide(pn, i, to);
        }
        if r.drag_stopped() {
            end(pn, &[i]);
        }
        let c = clear(
            green,
            if r.hovered() || r.dragged() {
                0.9
            } else if on {
                0.42
            } else {
                0.18
            },
        );
        for s in 0..(SH / 8.0) as usize {
            pn.line((x, SY + s as f32 * 8.0), (x, SY + s as f32 * 8.0 + 3.0), 1.0, clear(c, 0.7));
        }
        pn.fill(x - 4.0, SY + SH - 38.0, 8.0, 20.0, 2.0, c);
        if r.hovered() || r.dragged() {
            pn.text(x + 9.0, SY + SH - 28.0, 11.0, Al::Left, green, &hz_text(cuts[k]));
        }
    }
    for k in 0..PARTS {
        let (a, b) = (x_of(edge[k]), x_of(edge[k + 1]));
        let m = 0.5 * (a + b);
        let moved = if on { pn.probe(cell::MOVE + k) } else { 0.0 };
        pn.text(
            m,
            SY + 12.0,
            11.0,
            Al::Mid,
            clear(green, if on { 0.85 } else { 0.60 }),
            &if moved.abs() > 0.05 { format!("{moved:+.1}") } else { NAMES[k].to_string() },
        );
        let w = (b - a - 20.0).min(90.0);
        pn.fill(m - w / 2.0, SY + 22.0, w, 3.0, 0.0, clear(green, 0.12));
        let part = w / 2.0 * (moved.abs() / 12.0).min(1.0);
        pn.fill(if moved < 0.0 { m - part } else { m }, SY + 22.0, part, 3.0, 0.0, if moved < 0.0 { rgb(AMBER) } else { green });
    }
}

fn equaliser(pn: &mut Panel) {
    let amber = rgb(AMBER);
    let on = pn.on(P::TONE_ON);
    // A double click on the empty screen sets a new band there.
    let back = pn.touch("curve", pn.rect(SX, SY + 30.0, SW, SH - 72.0), Sense::click());
    if back.double_clicked()
        && let Some(q) = back.interact_pointer_pos()
        && let Some(k) = (0..BANDS).find(|k| !pn.on(tone(*k, T::ON)))
    {
        let (x, y) = (q.x - pn.at(0.0, 0.0).x, q.y - pn.at(0.0, 0.0).y);
        for (t, v) in [(T::ON, 1.0), (T::SHAPE, 0.0), (T::FREQ, hz_of(x)), (T::GAIN, ((ZERO - y) / STEP).clamp(-15.0, 15.0)), (T::Q, 1.0)] {
            pn.set(tone(k, t), v);
        }
        pn.set(P::TONE_ON, 1.0);
        pn.set_num("tone", k as f32);
    }
    let chains: Vec<_> = (0..BANDS).map(|k| plan(k, |i| pn.v(i))).filter(|p| p.on).map(|p| p.chain(0.0)).collect();
    if !chains.is_empty() {
        let curve: Vec<(f32, f32)> = (0..=220)
            .map(|k| {
                let x = SX + SW * k as f32 / 220.0;
                let f = hz_of(x) as f64;
                let db: f64 = chains.iter().map(|c| 10.0 * c.power(f).max(1e-9).log10()).sum();
                (x, ZERO - db.clamp(-20.0, 20.0) as f32 * STEP)
            })
            .collect();
        weave(&pn.p, curve.len(), 3, |k, j| {
            let (x, y) = curve[k];
            let far = ((y - ZERO).abs() / 14.0).min(1.0);
            (pn.at(x, y + (ZERO - y) * [0.0, 0.4, 1.0][j]), clear(amber, far * [0.42, 0.18, 0.03][j]))
        });
        let wire: Vec<_> = curve.iter().step_by(2).map(|q| pn.at(q.0, q.1)).collect();
        light::neon(&pn.p, &wire, 2.0, 12.0, amber);
    }
    for k in 0..BANDS {
        if !pn.on(tone(k, T::ON)) {
            continue;
        }
        let shape = pn.pick_of(tone(k, T::SHAPE));
        let cut = shape == 2 || shape == 4;
        let (f, g) = (pn.v(tone(k, T::FREQ)), if cut { 0.0 } else { pn.v(tone(k, T::GAIN)) });
        let (x, y) = (x_of(f), ZERO - g * STEP);
        let r = pn.touch(("tone", k), pn.rect(x - 10.0, y - 10.0, 20.0, 20.0), Sense::click_and_drag());
        let all = [tone(k, T::FREQ), tone(k, T::GAIN)];
        if r.drag_started() {
            begin(pn, &all);
            pn.set_num("tone", k as f32);
        }
        if r.dragged() {
            let d = r.drag_delta() * if fine(pn) { 0.2 } else { 1.0 };
            slide(pn, all[0], hz_of(x + d.x));
            if !cut {
                slide(pn, all[1], (g - d.y / STEP).clamp(-15.0, 15.0));
            }
        }
        if r.drag_stopped() {
            end(pn, &all);
        }
        if r.clicked() {
            pn.set_num("tone", k as f32);
        }
        if r.double_clicked() {
            pn.set(tone(k, T::ON), 0.0);
        }
        if r.hovered() {
            let turned = wheel(pn);
            if turned.abs() > 0.001 {
                let q = pn.v(tone(k, T::Q)) * (turned * 0.15).exp();
                pn.set(tone(k, T::Q), q.clamp(0.2, 12.0));
            }
        }
        let chosen = pn.num("tone") as usize == k;
        if chosen || r.hovered() {
            pn.glow(x, y, 24.0, clear(amber, 0.30));
        }
        let body = if on { if chosen { rgb(0xffd693) } else { amber } } else { rgb(0x8f7a50) };
        let big = if chosen { 11.0 } else { 9.0 };
        light::shadow_round(&pn.p, pn.at(x, y), big, 6.0, 0.6);
        light::lit_box(&pn.p, Rect::from_center_size(pn.at(x, y), Vec2::splat(2.0 * big)), big, body, 0.14);
        pn.text(x, y, 11.0, Al::Mid, rgb(0x241703), &format!("{}", k + 1));
        if r.hovered() || r.dragged() {
            let text = if cut { hz_text(f) } else { format!("{}  {g:+.1} dB", hz_text(f)) };
            let left = x > SX + SW - 160.0;
            pn.text(if left { x - 14.0 } else { x + 14.0 }, y - 14.0, 11.0, if left { Al::Right } else { Al::Left }, rgb(0xffe2b0), &text);
        }
    }
}

fn heat(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.55 { between(rgb(0x06110b), rgb(0x1f9a58), t / 0.55) } else { between(rgb(0x1f9a58), rgb(0xf4ffd8), (t - 0.55) / 0.45) }
}

fn waterfall(pn: &mut Panel) {
    let (cols, rows) = (cell::FALL_COLUMNS, cell::FALL_ROWS);
    let head = pn.probe(cell::FALL_HEAD) as usize;
    let (x, y, w, h) = (SX + 44.0, SY + 8.0, SW - 56.0, SH - 32.0);
    // Only from 20 Hz to 20 kHz; the rows run from 10 Hz to 30 kHz.
    let row_hz = |r: f32| dot_hz(3.0 * r + 1.0);
    let y_at = |f: f32| y + h * (1.0 - (f / 20.0).ln() / 1000f32.ln());
    let cw = w / cols as f32;
    for c in 0..cols {
        let from = cell::FALL + (head + c) % cols * rows / 5;
        let mut last: Option<(f32, f32, u32)> = None;
        let cx = x + c as f32 * cw;
        for five in 0..rows / 5 {
            let mut v = pn.probe(from + five) as u32;
            for i in 0..5 {
                let level = v % 27;
                v /= 27;
                let r = (five * 5 + i) as f32;
                let (top, low) = (y_at(row_hz(r + 0.5)).clamp(y, y + h), y_at(row_hz(r - 0.5)).clamp(y, y + h));
                if low - top < 0.01 {
                    continue;
                }
                // Neighbours of the same colour are drawn as one piece.
                last = match last {
                    Some((_, b, l)) if l == level => Some((top, b, l)),
                    other => {
                        if let Some((t, b, l)) = other
                            && l > 0
                        {
                            pn.fill(cx, t, cw + 0.4, b - t + 0.4, 0.0, heat(l as f32 / 26.0));
                        }
                        Some((top, low, level))
                    }
                };
            }
        }
        if let Some((t, b, l)) = last
            && l > 0
        {
            pn.fill(cx, t, cw + 0.4, b - t + 0.4, 0.0, heat(l as f32 / 26.0));
        }
    }
    let dim = clear(rgb(GREEN), 0.62);
    for f in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0] {
        let gy = y_at(f);
        pn.line((x - 5.0, gy), (x, gy), 1.0, dim);
        pn.text(x - 8.0, gy, 11.0, Al::Right, dim, &if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) });
    }
    let seconds = [10.0, 30.0, 60.0, 180.0][pn.pick_of(P::SPEED).min(3)];
    for k in 0..=5 {
        let t = k as f32 / 5.0;
        pn.text(
            x + w * t,
            y + h + 13.0,
            11.0,
            if k == 0 {
                Al::Left
            } else if k == 5 {
                Al::Right
            } else {
                Al::Mid
            },
            dim,
            &if k == 5 { "now".into() } else { format!("-{:.0} s", seconds * (1.0 - t)) },
        );
    }
}

fn stereo(pn: &mut Panel) {
    let green = rgb(GREEN);
    let dim = clear(green, 0.62);
    // Left: single samples, middle upwards, sides across.
    let (cx, cy, r) = (SX + 176.0, SY + 186.0, 150.0);
    pn.ring(cx, cy, r, 1.0, clear(green, 0.16));
    pn.ring(cx, cy, r / 2.0, 1.0, clear(green, 0.09));
    for (a, b) in
        [((-1.0, 0.0), (1.0, 0.0)), ((0.0, -1.0), (0.0, 1.0)), ((-0.707, -0.707), (0.707, 0.707)), ((-0.707, 0.707), (0.707, -0.707))]
    {
        pn.line((cx + r * a.0, cy + r * a.1), (cx + r * b.0, cy + r * b.1), 1.0, clear(green, 0.09));
    }
    pn.text(cx, cy - r - 12.0, 11.0, Al::Mid, dim, "Middle");
    pn.text(cx - 0.707 * r - 8.0, cy - 0.707 * r - 6.0, 11.0, Al::Right, dim, "L");
    pn.text(cx + 0.707 * r + 8.0, cy - 0.707 * r - 6.0, 11.0, Al::Left, dim, "R");
    let points: Vec<(f32, f32)> = (0..cell::XY_COUNT)
        .map(|k| {
            let v = pn.probe(cell::XY + k) as u32;
            let q = |x: u32| x as f32 / 2047.5 - 1.0;
            if v == 0 { (0.0, 0.0) } else { (q(v >> 12), q(v & 4095)) }
        })
        .collect();
    let most = points.iter().fold(0.02f32, |m, (a, b)| m.max(a.hypot(*b)));
    let old = pn.num("zoom");
    let zoom = if old == 0.0 { most } else { old + (most - old) * if most > old { 0.4 } else { 0.03 } };
    pn.set_num("zoom", zoom);
    let head = pn.probe(cell::XY_HEAD) as usize;
    for k in 0..points.len() {
        let (m, s) = points[(head + k) % points.len()];
        let age = k as f32 / points.len() as f32;
        let (px, py) = (cx - s / zoom * r * 0.96, cy - m / zoom * r * 0.96);
        pn.circle(px, py, 4.0, clear(green, 0.05 + 0.12 * age));
        pn.circle(px, py, 1.3, clear(rgb(0xdcffe9), 0.25 + 0.75 * age));
    }
    pn.text(SX + 14.0, SY + SH - 14.0, 11.0, Al::Left, dim, &format!("circle is {:.0} dB", 20.0 * zoom.max(1e-4).log10()));
    // Right: how much both sides have in common.
    let (x, w) = (SX + 396.0, 236.0);
    pn.text(x, SY + 20.0, 11.0, Al::Left, dim, "What left and right have in common");
    let mark = |pn: &Panel, y: f32, v: f32, h: f32| {
        pn.fill(x, y, w, h, 0.0, clear(green, 0.08));
        let m = x + w / 2.0;
        let e = m + v * w / 2.0;
        pn.fill(m.min(e), y, (e - m).abs().max(1.0), h, 0.0, if v < 0.0 { rgb(HOT) } else { clear(green, 0.85) });
        pn.line((m, y - 2.0), (m, y + h + 2.0), 1.0, clear(green, 0.5));
    };
    let all = pn.probe(cell::TOGETHER);
    mark(pn, SY + 42.0, all, 14.0);
    for (t, name) in [(0.0, "-1"), (0.5, "0"), (1.0, "+1")] {
        pn.text(
            x + w * t,
            SY + 68.0,
            11.0,
            if t == 0.0 {
                Al::Left
            } else if t == 1.0 {
                Al::Right
            } else {
                Al::Mid
            },
            dim,
            name,
        );
    }
    for k in 0..PARTS {
        let y = SY + 94.0 + k as f32 * 58.0;
        let v = pn.probe(cell::TOGETHER + 1 + k);
        pn.text(x, y, 11.0, Al::Left, rgb(GREEN), NAMES[k]);
        pn.text(x + w, y, 11.0, Al::Right, if v < 0.0 { rgb(HOT) } else { green }, &format!("{v:+.2}"));
        mark(pn, y + 11.0, v, 7.0);
        // The width of this part can be set right here.
        let i = part(k, D::WIDE);
        let r = pn.touch(("wide", k), pn.rect(x, y + 20.0, w, 18.0), Sense::click_and_drag());
        if r.drag_started() {
            begin(pn, &[i]);
        }
        if r.dragged() {
            let to = pn.v(i) + r.drag_delta().x / 100.0 * if fine(pn) { 0.2 } else { 1.0 };
            slide(pn, i, to.clamp(0.0, 2.0));
        }
        if r.drag_stopped() {
            end(pn, &[i]);
        }
        if r.double_clicked() {
            pn.set(i, 1.0);
        }
        let wide = pn.v(i);
        pn.text(x, y + 29.0, 11.0, Al::Left, clear(rgb(AMBER), 0.85), "Width");
        pn.text(x + w, y + 29.0, 11.0, Al::Right, rgb(AMBER), &format!("{:.0} %", 100.0 * wide));
        pn.line((x + 44.0, y + 29.0), (x + 190.0, y + 29.0), 1.0, clear(rgb(AMBER), 0.35));
        pn.fill(x + 44.0 + 146.0 * wide / 2.0 - 3.0, y + 23.0, 6.0, 12.0, 1.0, rgb(AMBER));
    }
    let b = pn.probe(cell::BALANCE);
    pn.text(x, SY + 338.0, 11.0, Al::Left, dim, "Balance");
    pn.text(
        x + w,
        SY + 338.0,
        11.0,
        Al::Right,
        green,
        &if b.abs() < 0.05 {
            "in the middle".into()
        } else {
            format!("{:.1} dB to the {}", b.abs(), if b > 0.0 { "left" } else { "right" })
        },
    );
}

fn dynamics(pn: &mut Panel) {
    let green = rgb(GREEN);
    let dim = clear(green, 0.62);
    let (x, y, w, h) = (SX + 34.0, SY + 12.0, SW - 48.0, 208.0);
    let at = |l: f32| y + h * (-l / 48.0).clamp(0.0, 1.0);
    for l in [-6.0, -12.0, -18.0, -24.0, -36.0] {
        pn.line((x, at(l)), (x + w, at(l)), 1.0, clear(green, 0.09));
        pn.text(x - 6.0, at(l), 11.0, Al::Right, dim, &format!("{l:.0}"));
    }
    let head = pn.probe(cell::PAST_HEAD) as usize;
    let n = cell::PAST_COUNT;
    let past: Vec<[f32; 3]> = (0..n)
        .map(|k| {
            let v = pn.probe(cell::PAST + (head + k) % n) as u32;
            [((v >> 16) & 255) as f32 / 255.0 * 60.0 - 60.0, ((v >> 8) & 255) as f32 / 255.0 * 60.0 - 60.0, (v & 255) as f32 / 255.0 * 18.0]
        })
        .collect();
    let px = |k: usize| x + w * k as f32 / (n - 1) as f32;
    let row = |c: usize| -> Vec<(f32, f32)> { past.iter().enumerate().map(|(k, p)| (px(k), at(p[c]))).collect() };
    let moment = row(0);
    weave(&pn.p, moment.len(), 3, |k, j| {
        let (mx, my) = moment[k];
        (pn.at(mx, my + (y + h - my) * [0.0, 0.35, 1.0][j]), clear(green, [0.55, 0.24, 0.06][j]))
    });
    pn.path(&moment, 1.0, clear(green, 0.8));
    let short: Vec<_> = row(1).iter().step_by(2).map(|q| pn.at(q.0, q.1)).collect();
    light::neon(&pn.p, &short, 2.0, 10.0, rgb(0xb8ffd4));
    // The limiter pushes down from above.
    let less: Vec<(f32, f32)> = past.iter().enumerate().map(|(k, p)| (px(k), y + h * p[2] / 48.0)).collect();
    weave(&pn.p, less.len(), 2, |k, j| {
        (pn.at(less[k].0, if j == 0 { y } else { less[k].1 }), clear(rgb(AMBER), if less[k].1 > y + 0.3 { [0.30, 0.95][j] } else { 0.0 }))
    });
    let aim = goal(pn).1;
    for k in 0..(w / 10.0) as usize {
        pn.line((x + k as f32 * 10.0, at(aim)), (x + k as f32 * 10.0 + 5.0, at(aim)), 1.0, rgb(0xbfe8ff));
    }
    let ly = y + h + 14.0;
    for (dx, c, name) in [
        (0.0, clear(green, 0.8), "momentary"),
        (90.0, rgb(0xdcffe9), "short"),
        (150.0, rgb(AMBER), "limiter takes"),
        (268.0, rgb(0xbfe8ff), "goal"),
    ] {
        pn.text(x + dx, ly, 11.0, Al::Left, c, name);
    }
    // The four parts: level, both lines, and what is done.
    for k in 0..PARTS {
        let ry = SY + 256.0 + k as f32 * 26.0;
        let (bx, bw) = (x + 78.0, w - 218.0);
        let law = law(k, |i| pn.v(i));
        let place = |l: f32| bx + bw * ((l + 72.0) / 72.0).clamp(0.0, 1.0);
        pn.text(x - 20.0, ry + 6.0, 11.0, Al::Left, green, NAMES[k]);
        pn.fill(bx, ry, bw, 12.0, 0.0, clear(green, 0.08));
        pn.fill(bx, ry, place(pn.probe(cell::LEVEL + k)) - bx, 12.0, 0.0, clear(green, 0.6));
        for (d, l, c) in [(D::HIGH, law.high, rgb(AMBER)), (D::LOW, law.low, rgb(0xbfe8ff))] {
            let i = part(k, d);
            let r = pn.touch(("line", i), pn.rect(place(l) - 6.0, ry - 4.0, 12.0, 20.0), Sense::click_and_drag());
            if r.drag_started() {
                begin(pn, &[i]);
            }
            if r.dragged() {
                let to = pn.v(i) + r.drag_delta().x * 72.0 / bw * if fine(pn) { 0.2 } else { 1.0 };
                slide(pn, i, to.min(0.0));
            }
            if r.drag_stopped() {
                end(pn, &[i]);
            }
            pn.fill(place(l) - 1.5, ry - 4.0, 3.0, 20.0, 0.0, c);
        }
        let moved = pn.probe(cell::MOVE + k);
        pn.text(
            x + w,
            ry + 6.0,
            11.0,
            Al::Right,
            if moved < -0.05 { rgb(AMBER) } else { green },
            &if moved.abs() < 0.05 { "0.0 dB".into() } else { format!("{moved:+.1} dB") },
        );
        pn.text(
            bx + bw + 8.0,
            ry + 6.0,
            11.0,
            Al::Left,
            dim,
            &if law.above.abs() < 0.004 { "still".into() } else { Law::ratio(law.above) },
        );
    }
}

// ---------------------------------------------------------------- right: what one hears

fn right(pn: &mut Panel) {
    let (x, y, w) = (950.0, 20.0, 226.0);
    let green = rgb(GREEN);
    let dim = clear(green, 0.62);
    pn.text(x, y + 8.0, 11.0, Al::Left, pn.th.dim, "Hear");
    let now = pn.pick_of(P::LISTEN);
    let has = pn.probe(cell::REF_ON) > 0.5;
    for (k, name) in ["Master", "Before", "Reference"].into_iter().enumerate() {
        if key(pn, ("listen", k), x + k as f32 * 76.0, y + 20.0, 72.0, 32.0, name, now == k) {
            pn.set(P::LISTEN, k as f32);
        }
    }
    switch(pn, P::MATCH, x, y + 70.0, "Equally loud");
    let text = if now == 2 && !has {
        "nothing loaded".into()
    } else if now > 0 && pn.on(P::MATCH) {
        format!("{:+.1} dB", pn.probe(cell::MATCHED))
    } else {
        String::new()
    };
    pn.text(x + w, y + 70.0, 11.0, Al::Right, pn.th.dim, &text);
    // Peaks and the limiter.
    let (sy, sh) = (y + 90.0, 304.0);
    screen(pn, x, sy, w, sh);
    let (top, h) = (sy + 34.0, sh - 62.0);
    let at = |db: f32| top + h * (-db / 48.0).clamp(0.0, 1.0);
    let ceiling = pn.v(P::CEILING);
    for (k, i) in [cell::PEAK_L, cell::PEAK_R].into_iter().enumerate() {
        let bx = x + 46.0 + k as f32 * 34.0;
        let from = at(pn.probe(i));
        for s in 0..(h / 4.0) as usize {
            let ly = top + s as f32 * 4.0;
            let db = -48.0 * s as f32 * 4.0 / h;
            let c = if db > -1.0 {
                rgb(HOT)
            } else if db > -9.0 {
                rgb(AMBER)
            } else {
                green
            };
            pn.fill(bx, ly, 28.0, 3.0, 0.0, clear(c, if ly >= from - 1.0 { 0.9 } else { 0.08 }));
        }
        shine(pn, bx, 28.0, from, top + h, green);
        pn.text(bx + 14.0, sy + sh - 14.0, 11.0, Al::Mid, dim, ["L", "R"][k]);
        pn.text(bx + 14.0, sy + 18.0, 11.0, Al::Mid, green, &number(pn.probe(i)));
    }
    for d in [0.0, -6.0, -12.0, -24.0, -36.0] {
        pn.text(x + 38.0, at(d), 11.0, Al::Right, dim, &format!("{d:.0}"));
    }
    if pn.on(P::LIMIT_ON) {
        pn.line((x + 42.0, at(ceiling)), (x + 112.0, at(ceiling)), 1.5, rgb(0xeafff2));
    }
    let bx = x + 142.0;
    let less = pn.probe(cell::LESS).max(0.0);
    pn.text(bx + 14.0, sy + 18.0, 11.0, Al::Mid, rgb(AMBER), &format!("{less:.1}"));
    for s in 0..(h / 4.0) as usize {
        let ly = top + s as f32 * 4.0;
        let on = less > 0.05 && 12.0 * s as f32 * 4.0 / h < less;
        pn.fill(bx, ly, 28.0, 3.0, 0.0, clear(rgb(AMBER), if on { 0.95 } else { 0.08 }));
    }
    for d in [0.0, 3.0, 6.0, 9.0, 12.0] {
        pn.text(bx + 34.0, top + h * d / 12.0, 11.0, Al::Left, clear(rgb(AMBER), 0.7), &format!("{d:.0}"));
    }
    pn.text(bx + 14.0, sy + sh - 14.0, 11.0, Al::Mid, clear(rgb(AMBER), 0.8), "taken");
    shine(pn, bx, 28.0, top, top + h * (less / 12.0).min(1.0), rgb(AMBER));
    light::gloss(&pn.p, pn.rect(x, sy, w, sh), 3.0, 0.07);
}

// ---------------------------------------------------------------- below: the chain

fn dial(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32, name: &str, text: Option<String>) {
    pn.bare_knob(Knob::Metal, rgb(0xaab4ae), i, x, y, r);
    pn.text(x, y + r + 13.0, 11.0, Al::Mid, pn.th.dim, name);
    let text = text.unwrap_or_else(|| pn.defs[i].text(pn.v(i), pn.defs));
    pn.text(x, y + r + 27.0, 11.0, Al::Mid, pn.th.ink, &text);
}

fn module(pn: &Panel, x: f32, w: f32) {
    let r = pn.rect(x, 474.0, w, 206.0);
    light::shadow(&pn.p, r, 5.0, 8.0, 0.5);
    light::lit_box(&pn.p, r, 5.0, rgb(0x2f3733), 0.07);
    for (sx, sy) in [(x + 8.0, 673.0), (x + w - 8.0, 673.0)] {
        light::ball(&pn.p, pn.at(sx, sy), 3.0, rgb(0x6d7a73), 0.4);
    }
}

fn chain(pn: &mut Panel) {
    let th = pn.th;
    // ---- equaliser ----
    module(pn, 24.0, 320.0);
    switch(pn, P::TONE_ON, 36.0, 492.0, "Equaliser");
    let k = (pn.num("tone") as usize).min(BANDS - 1);
    for b in 0..BANDS {
        let (x, on) = (36.0 + b as f32 * 24.5, pn.on(tone(b, T::ON)));
        if key(pn, ("which tone", b), x, 510.0, 22.0, 22.0, &format!("{}", b + 1), b == k) {
            pn.set_num("tone", b as f32);
        }
        pn.led(x + 11.0, 541.0, 2.6, rgb(AMBER), if on { 1.0 } else { 0.0 });
    }
    pn.pick_bare(tone(k, T::SHAPE), 238.0, 510.0, 94.0);
    switch(pn, tone(k, T::ON), 238.0, 545.0, &format!("Band {}", k + 1));
    let cut = matches!(pn.pick_of(tone(k, T::SHAPE)), 2 | 4);
    let f = hz_text(pn.v(tone(k, T::FREQ)));
    dial(pn, tone(k, T::FREQ), 82.0, 594.0, 27.0, "Frequency", Some(f));
    dial(pn, tone(k, T::GAIN), 184.0, 594.0, 27.0, "Gain", cut.then(|| "none".into()));
    let q = format!("{:.2}", pn.v(tone(k, T::Q)));
    dial(pn, tone(k, T::Q), 286.0, 594.0, 27.0, "Q", Some(q));
    pn.text(184.0, 664.0, 11.0, Al::Mid, th.dim, "or double click on the spectrum");

    // ---- four bands ----
    module(pn, 354.0, 446.0);
    switch(pn, P::PARTS_ON, 366.0, 492.0, "Four bands");
    let k = (pn.num("part") as usize).min(PARTS - 1);
    for (b, name) in NAMES.iter().enumerate() {
        if key(pn, ("which part", b), 470.0 + b as f32 * 80.5, 481.0, 77.0, 22.0, name, b == k) {
            pn.set_num("part", b as f32);
        }
    }
    let above = Law::ratio(pn.v(part(k, D::ABOVE)));
    let below = Law::ratio(pn.v(part(k, D::BELOW)));
    for (n, (d, name, text)) in [
        (D::HIGH, "Upper line", None),
        (D::ABOVE, "Above it", Some(above)),
        (D::LOW, "Lower line", None),
        (D::BELOW, "Below it", Some(below)),
    ]
    .into_iter()
    .enumerate()
    {
        dial(pn, part(k, d), 412.0 + n as f32 * 110.0, 534.0, 18.0, name, text);
    }
    for (n, (i, name)) in [
        (part(k, D::GAIN), "Gain"),
        (part(k, D::WIDE), "Width"),
        (P::ATTACK as usize, "Attack, all"),
        (P::RELEASE as usize, "Release, all"),
    ]
    .into_iter()
    .enumerate()
    {
        dial(pn, i, 412.0 + n as f32 * 110.0, 620.0, 18.0, name, None);
    }

    // ---- colour ----
    module(pn, 810.0, 150.0);
    pn.text(822.0, 492.0, 12.0, Al::Left, th.ink, "Colour");
    pn.pick_bare(P::KIND, 872.0, 481.0, 78.0);
    dial(pn, P::HEAT as usize, 885.0, 540.0, 25.0, "Heat", None);
    dial(pn, P::COLOR_MIX as usize, 885.0, 624.0, 17.0, "Mix", None);

    // ---- limiter ----
    module(pn, 970.0, 206.0);
    switch(pn, P::LIMIT_ON, 982.0, 492.0, "Limiter");
    pn.pick_bare(P::STYLE, 1088.0, 481.0, 78.0);
    dial(pn, P::GAIN as usize, 1073.0, 546.0, 35.0, "Gain", None);
    dial(pn, P::CEILING as usize, 1020.0, 624.0, 17.0, "Ceiling", None);
    dial(pn, P::LET_GO as usize, 1126.0, 624.0, 17.0, "Release", None);
}

// ---------------------------------------------------------------- below: other records

fn references(pn: &mut Panel) {
    let green = rgb(GREEN);
    let dim = clear(green, 0.62);
    let now = pn.pick_of(P::SLOT);
    for k in 0..reference::SLOTS {
        let (x, y, w, h) = (24.0 + k as f32 * 216.0, 474.0, 206.0, 206.0);
        let r = pn.touch(("slot", k), pn.rect(x, y, w, 158.0), Sense::click());
        if r.clicked() {
            pn.set(P::SLOT, k as f32);
        }
        screen(pn, x + 3.0, y + 3.0, w - 6.0, h - 6.0);
        if now == k {
            pn.frame(x, y, w, h, 5.0, 2.0, green);
        }
        let name = pn
            .shared
            .array(reference::NAME[k])
            .filter(|t| !t.is_empty())
            .map_or(format!("Reference {}", k + 1), |t| reference::name(&t, 24));
        pn.text(x + 16.0, y + 22.0, 12.0, Al::Left, green, &name);
        let table = pn.shared.array(reference::FACTS[k]);
        let waits = pn.shared.array(reference::LOAD[k]).is_some_and(|t| !t.is_empty());
        match table.as_deref().and_then(reference::facts) {
            Some((f, spectrum)) => {
                let t = f.seconds as i32;
                for (n, (name, value)) in [
                    ("Loudness", format!("{:.1} LUFS", f.loudness)),
                    ("Range", format!("{:.1} LU", f.range)),
                    ("True peak", format!("{:.1} dB", f.top)),
                    ("Length", format!("{}:{:02}", t / 60, t % 60)),
                ]
                .into_iter()
                .enumerate()
                {
                    let ry = y + 46.0 + n as f32 * 18.0;
                    pn.text(x + 16.0, ry, 11.0, Al::Left, dim, name);
                    pn.text(x + w - 16.0, ry, 11.5, Al::Right, green, &value);
                }
                // Its balance in small.
                let most = (20..220).map(|k| tilted(spectrum[k], dot_hz(k as f32))).fold(-120.0f32, f32::max);
                let line: Vec<(f32, f32)> = (20..220)
                    .step_by(3)
                    .map(|k| {
                        (
                            x + 16.0 + (w - 32.0) * (k - 20) as f32 / 199.0,
                            y + 124.0 + 30.0 * ((most - tilted(spectrum[k], dot_hz(k as f32))) / 40.0).clamp(0.0, 1.0),
                        )
                    })
                    .collect();
                pn.path(&line, 1.3, clear(rgb(0xbfe8ff), 0.85));
            }
            None => {
                for (n, text) in [
                    if waits { "is being measured" } else { "empty" },
                    "",
                    "Load a finished record",
                    "that sounds the way",
                    "yours should sound.",
                ]
                .into_iter()
                .enumerate()
                {
                    pn.text(x + 16.0, y + 46.0 + n as f32 * 18.0, 11.0, Al::Left, dim, text);
                }
            }
        }
        if key(pn, ("load", k), x + 16.0, y + 168.0, 96.0, 24.0, "Load WAV", false) && pn.open_audio(reference::LOAD[k], reference::READ) {
            pn.set(P::SLOT, k as f32);
            let said = pn.shared.said();
            pn.shared.set_array(reference::NAME[k], reference::letters(said.strip_suffix(" is loaded").unwrap_or("")));
        }
        if table.is_some_and(|t| !t.is_empty()) && key(pn, ("clear", k), x + 118.0, y + 168.0, 72.0, 24.0, "Remove", false) {
            pn.shared.set_array(reference::SOUND[k], Vec::new());
            pn.shared.set_array(reference::FACTS[k], Vec::new());
            pn.shared.set_array(reference::NAME[k], Vec::new());
        }
    }
    let x = 896.0;
    pn.text(x, 484.0, 11.0, Al::Left, pn.th.dim, "The loudest 16 seconds are kept");
    pn.text(x, 499.0, 11.0, Al::Left, pn.th.dim, "and saved with the project.");
    dial(pn, P::START as usize, x + 60.0, 546.0, 22.0, "Starts at", None);
    dial(pn, P::LENGTH as usize, x + 190.0, 546.0, 22.0, "Loop", None);
    switch(pn, P::FOLLOW, x, 618.0, "Runs with the song");
    pn.fill(x, 640.0, 280.0, 6.0, 0.0, rgb(0x141a17));
    if pn.probe(cell::REF_ON) > 0.5 {
        pn.fill(x + 280.0 * pn.probe(cell::REF_AT) - 2.0, 638.0, 4.0, 10.0, 0.0, green);
    }
    pn.text(x, 664.0, 11.0, Al::Left, pn.th.dim, "Hear it with the key at the top right.");
}

// ---------------------------------------------------------------- below: the assistant

/// Steps of the assistant: nothing, listening, checking its own work, finished.
const IDLE: f32 = 0.0;
const LISTENING: f32 = 1.0;
const CHECKING: f32 = 2.0;
const DONE: f32 = 3.0;

/// The loaded reference, or the kind of music.
fn wish(pn: &Panel) -> assist::Wish {
    let own = pn
        .on(P::LIKE)
        .then(|| pn.shared.array(reference::FACTS[pn.pick_of(P::SLOT).min(3)]).and_then(|t| assist::Wish::like(&t)))
        .flatten();
    own.unwrap_or_else(|| assist::Wish::kind(&TARGETS[pn.pick_of(P::AIM).min(TARGETS.len() - 1)]))
}

/// Moves the assistant on. Runs with every picture, whatever is on the screen.
fn helper(pn: &mut Panel) {
    let step = pn.num("step");
    if step == LISTENING && pn.probe(cell::ASKED) >= LISTENS && pn.probe(cell::ASK) > 0.5 {
        pn.shared.probe[cell::ASK].set(0.0);
        let h = assist::Heard::read(&pn.shared);
        if h.loudness < -60.0 {
            pn.shared.say("The assistant heard nothing");
            pn.set_num("step", IDLE);
            return;
        }
        let aim = goal(pn);
        let all = assist::plan(&h, &wish(pn), (aim.1, aim.2), pn.v(P::STRENGTH), |i| pn.v(i));
        // As it was before, for taking everything back.
        let old: Vec<f32> = all.iter().flat_map(|(i, _)| [*i as f32, pn.v(*i)]).collect();
        pn.shared.set_array("my undo", old);
        for (i, x) in all {
            pn.set(i, x);
        }
        again(pn);
        pn.set_num("step", CHECKING);
    } else if step == CHECKING && pn.probe(cell::TIME) >= CHECKS {
        // The time runs on for a moment before the meter starts again.
        if pn.num("fresh") > 0.5 {
            let gain = assist::correct(pn.v(P::GAIN), pn.probe(cell::WHOLE), goal(pn).1);
            pn.set(P::GAIN, gain);
            again(pn);
            pn.set_num("fresh", 0.0);
            pn.set_num("step", DONE);
        }
    } else if step == CHECKING {
        pn.set_num("fresh", 1.0);
    }
}

fn assistant(pn: &mut Panel) {
    let th = pn.th;
    let green = rgb(GREEN);
    let dim = clear(green, 0.62);
    module(pn, 24.0, 330.0);
    let step = pn.num("step");
    let busy = step == LISTENING || step == CHECKING;
    if key(pn, ("ask", 0), 40.0, 490.0, 298.0, 46.0, if busy { "Stop" } else { "Listen and set the chain" }, busy) {
        if busy {
            pn.shared.probe[cell::ASK].set(0.0);
            pn.set_num("step", IDLE);
        } else {
            pn.shared.probe[cell::ASKED].set(0.0);
            pn.shared.probe[cell::ASK].set(1.0);
            pn.set_num("fresh", 0.0);
            pn.set_num("step", LISTENING);
        }
    }
    pn.text(40.0, 556.0, 11.0, Al::Left, th.dim, "Kind of music");
    pn.pick_bare(P::AIM, 170.0, 545.0, 168.0);
    pn.text(40.0, 583.0, 11.0, Al::Left, th.dim, "Goal");
    pn.pick_bare(P::GOAL, 170.0, 572.0, 168.0);
    let loaded = pn.shared.array(reference::FACTS[pn.pick_of(P::SLOT).min(3)]).is_some_and(|t| !t.is_empty());
    let name = format!("Like reference {}{}", pn.pick_of(P::SLOT) + 1, if loaded { "" } else { ", none loaded" });
    switch(pn, P::LIKE, 40.0, 606.0, &name);
    pn.slider(P::STRENGTH, 40.0, 630.0, 298.0);
    let undo = pn.shared.array("my undo").filter(|t| t.len() > 1);
    if let Some(old) = undo
        && !busy
        && key(pn, ("undo", 0), 40.0, 648.0, 298.0, 24.0, "Take everything back", false)
    {
        for q in old.chunks_exact(2) {
            if (q[0] as usize) < SPEC.defs.len() {
                pn.set(q[0] as usize, q[1]);
            }
        }
        pn.shared.set_array("my undo", Vec::new());
        pn.set_num("step", IDLE);
    }

    // What it heard, against what is wanted.
    let (x, y, w, h) = (370.0, 477.0, 440.0, 200.0);
    screen(pn, x, y, w, h);
    let want = wish(pn).curve;
    let own = smooth(&(0..DOTS).map(|k| pn.probe(cell::HEARD + k)).collect::<Vec<_>>(), 4);
    let heard: Vec<usize> = (0..DOTS).filter(|k| (60.0..12_000.0).contains(&dot_hz(*k as f32)) && own[*k] > -100.0).collect();
    let px = |f: f32| x + 10.0 + (w - 20.0) * (f / 20.0).ln() / 1000f32.ln();
    let mean = |v: &[f32]| {
        let (sum, n) = (0..DOTS)
            .filter(|k| (60.0..12_000.0).contains(&dot_hz(*k as f32)))
            .fold((0.0, 0.0), |s, k| (s.0 + tilted(v[k], dot_hz(k as f32)), s.1 + 1.0));
        sum / n
    };
    let line = |v: &[f32]| -> Vec<(f32, f32)> {
        let m = mean(v);
        (0..DOTS)
            .filter(|k| (22.0..19_000.0).contains(&dot_hz(*k as f32)))
            .map(|k| (px(dot_hz(k as f32)), y + 96.0 - 3.0 * (tilted(v[k], dot_hz(k as f32)) - m).clamp(-26.0, 24.0)))
            .collect()
    };
    for f in [50.0, 200.0, 1000.0, 5000.0] {
        pn.line((px(f), y), (px(f), y + h), 1.0, clear(green, 0.09));
        pn.text(
            px(f) + 4.0,
            y + h - 10.0,
            11.0,
            Al::Left,
            dim,
            &if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) },
        );
    }
    pn.path(&line(&want), 1.4, rgb(0xbfe8ff));
    pn.text(x + 12.0, y + 14.0, 11.0, Al::Left, rgb(0xbfe8ff), "wanted");
    if heard.len() > 40 {
        pn.path(&line(&own), 1.6, green);
        pn.text(x + 66.0, y + 14.0, 11.0, Al::Left, green, "heard before the chain");
    } else {
        pn.text(x + 66.0, y + 14.0, 11.0, Al::Left, dim, "nothing heard yet");
    }
    if step == LISTENING {
        let t = (pn.probe(cell::ASKED) / LISTENS).clamp(0.0, 1.0);
        pn.fill(x, y + h - 4.0, w * t, 4.0, 0.0, green);
    }

    // What it did, in words.
    let x = 830.0;
    let head = match step {
        s if s == LISTENING => format!("Listens, {:.0} of {LISTENS:.0} s", pn.probe(cell::ASKED).min(LISTENS)),
        s if s == CHECKING => "Checks its own work".into(),
        s if s == DONE => "This is what it set".into(),
        _ => "Play the loudest part of the song".into(),
    };
    pn.text(x, 490.0, 13.0, Al::Left, th.ink, &head);
    let lines = if step >= CHECKING {
        assist::words(&(0..SPEC.defs.len()).map(|i| (i, pn.v(i))).collect::<Vec<_>>())
    } else {
        [
            "Balance of the frequencies",
            "Loud moments of the four bands",
            "Width of each band",
            "Colour, gain and ceiling",
            "Everything stays in your hands",
        ]
        .map(String::from)
        .to_vec()
    };
    for (k, l) in lines.iter().enumerate() {
        let ly = 520.0 + k as f32 * 24.0;
        pn.led(x + 4.0, ly, 3.0, green, if step >= CHECKING { 1.0 } else { 0.25 });
        pn.text(x + 16.0, ly, 11.0, Al::Left, th.dim, l);
    }
}

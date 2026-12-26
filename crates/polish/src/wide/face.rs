//! The face of Widewright: deep space. The sound rises like a nebula over the horizon of a planet
//! and shows where it is: blue in the middle, violet towards the sides, red where it is out of
//! phase. The beams on the left show how wide every part of it is.

use super::P::*;
use super::*;
use crate::parts;
use wright_core::face::light;

const ICE: Color32 = rgb(0x5fe0ff);
const VIOLET: Color32 = rgb(0xb48cff);
const PALE: Color32 = rgb(0xdfe8ff);
const ALARM: Color32 = rgb(0xff7a90);

pub fn draw(pn: &mut Panel) {
    stage(pn, 16.0, 14.0, 314.0, 226.0);
    pane(pn, 16.0, 250.0, 314.0, 114.0);
    planet(pn, 100.0, 300.0, 38.0);
    pn.knob(MONO, 216.0, 296.0, 22.0);
    pn.knob(GUARD, 288.0, 296.0, 22.0);

    radar(pn, 342.0, 14.0, 376.0, 350.0);

    pane(pn, 730.0, 14.0, 314.0, 350.0);
    head(pn, 887.0, 150.0, 92.0);
    pn.choice(PAN_KIND, 744.0, 187.0, 286.0, 24.0);
    pn.knob(TURN, 782.0, 246.0, 21.0);
    parts::short(pn, OFFSET, "Apart", 852.0, 246.0, 21.0);
    pn.knob(ROOM, 922.0, 246.0, 21.0);
    pn.knob(ROOM_SIZE, 992.0, 246.0, 21.0);
    pn.line((744.0, 298.0), (1030.0, 298.0), 1.0, pn.th.line);
    pn.switch(SWAP, 746.0, 318.0);
    pn.switch(FLIP, 746.0, 343.0);
    line_up(pn, 886.0, 307.0, 144.0);

    pane(pn, 16.0, 374.0, 314.0, 236.0);
    name(pn, 30.0, 391.0, "Stereo maker");
    pn.text(316.0, 391.0, 11.0, Al::Right, pn.th.dim, "gone in mono, nothing is lost");
    pn.choice(KIND, 29.0, 406.0, 288.0, 24.0);
    comet(pn, 90.0, 500.0, 47.0);
    for (k, p) in [SIZE, MOTION].into_iter().enumerate() {
        pn.knob(p, 194.0 + k as f32 * 82.0, 466.0, 21.0);
    }
    for (k, p) in [MAKE_LOW, MAKE_HIGH].into_iter().enumerate() {
        pn.knob(p, 194.0 + k as f32 * 82.0, 548.0, 21.0);
    }

    curves(pn, 342.0, 374.0, 376.0, 236.0);

    pane(pn, 730.0, 374.0, 314.0, 236.0);
    name(pn, 744.0, 391.0, "Output");
    pn.pick_bare(LISTEN, 904.0, 380.0, 126.0);
    pn.slider(MIDDLE, 746.0, 432.0, 132.0);
    pn.slider(SIDES, 898.0, 432.0, 132.0);
    pn.slider(TRIM, 746.0, 470.0, 132.0);
    pn.slider(MIX, 898.0, 470.0, 132.0);
    pn.switch(MATCH, 746.0, 511.0);
    if pn.on(MATCH) {
        let even = pn.probe(AT_NOW + 3).max(1e-3);
        pn.text(1028.0, 511.0, 11.0, Al::Right, ICE, &format!("{:+.1} dB", to_db(even)));
    }
    pn.line((744.0, 530.0), (1030.0, 530.0), 1.0, pn.th.line);
    way(pn, 744.0, 543.0, 286.0, 24.0);
}

/// There is no spectrum in this plugin, so that only two ways make sense.
fn way(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (now, runs) = parts::way(pn, 0);
    for (k, (name, to)) in [("Straight phase", 0), ("Live, no delay", 2)].into_iter().enumerate() {
        let lit = (now == 0) == (to == 0);
        if pn.button(name, x + k as f32 * w * 0.5, y, w * 0.5 - 3.0, h, lit) && !lit {
            parts::set_way(pn, to);
        }
    }
    let delay = pn.probe(parts::AT_WAY + 1) / pn.probe(parts::AT_WAY + 2).max(1.0) * 1000.0;
    let text = if !runs {
        "Starts when the host switches the plugin on again".to_owned()
    } else {
        format!("{} Delay {delay:.1} ms", if now == 0 { "Sharper bands without turning the phase." } else { "Softer bands." })
    };
    pn.text(x + 2.0, y + h + 14.0, 11.0, Al::Left, if runs { pn.th.dim } else { VIOLET }, &text);
}

/// Two microphones hear the same sound at different times. This finds out how much, and puts it
/// right by delaying the side that is too early.
fn line_up(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let (late, sure) = (pn.probe(AT_LAG), pn.probe(AT_LAG + 1));
    let clear_answer = sure.abs() > 0.3;
    let done = (late - pn.v(OFFSET)).abs() < 0.00002 && sure > 0.0;
    if pn.button("Line up both sides", x, y - 1.0, w, 24.0, clear_answer && !done) && clear_answer {
        pn.set(OFFSET, late);
        if sure < 0.0 {
            let now = pn.on(FLIP);
            pn.set(FLIP, !now as u8 as f32);
        }
    }
    let side = if late > 0.0 { "right" } else { "left" };
    let text = if !clear_answer {
        "Both sides differ too much".to_owned()
    } else if done {
        "Both sides are in line".to_owned()
    } else {
        format!("The {side} side is {:.2} ms late{}", late.abs() * 1000.0, if sure < 0.0 { ", flipped" } else { "" })
    };
    pn.text(x + w, y + 36.0, 11.0, Al::Right, pn.th.dim, &text);
}

fn pane(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    light::shadow(&pn.p, pn.rect(x, y, w, h), 10.0, 9.0, 0.55);
    pn.grad(
        x,
        y,
        w,
        h,
        10.0,
        Color32::from_rgba_unmultiplied(0x18, 0x22, 0x4a, 205),
        Color32::from_rgba_unmultiplied(0x0c, 0x12, 0x2b, 225),
    );
    pn.frame(x, y, w, h, 10.0, 1.0, clear(ICE, 0.16));
    light::rim(&pn.p, pn.rect(x, y, w, h), 10.0, 1.6, 0.10);
}

/// A window into space, a little brighter around one place.
fn space(pn: &Panel, x: f32, y: f32, w: f32, h: f32, at: (f32, f32), glow: Color32) {
    light::field(&pn.p, pn.rect(x, y, w, h), 10.0, 11, 11, |u, v| {
        let near = (-((u - at.0) * 2.3).powi(2) - ((v - at.1) * 2.1).powi(2)).exp();
        between(rgb(0x03050f), glow, near)
    });
}

fn name(pn: &Panel, x: f32, y: f32, text: &str) {
    pn.title(x, y, 14.0, Al::Left, PALE, text);
}

/// The width of everything as a planet whose rings grow.
fn planet(pn: &mut Panel, x: f32, y: f32, r: f32) {
    let i = WIDTH as usize;
    let n = pn.norm(i);
    let w = r * (0.35 + 1.55 * n);
    use std::f32::consts::PI;
    let by = y - 2.0;
    // The rings: dust in several shades, from the inner edge to the outer one.
    let ring = |pn: &Panel, from: f32, to: f32| {
        const DUST: [(f32, u32, f32); 7] = [
            (0.70, 0x5fe0ff, 0.0),
            (0.76, 0x5fe0ff, 0.80),
            (0.83, 0x4a86d8, 0.45),
            (0.86, 0x20305c, 0.25),
            (0.90, 0xb48cff, 0.85),
            (0.97, 0xd9c4ff, 0.95),
            (1.00, 0xb48cff, 0.0),
        ];
        parts::weave(&pn.p, 41, DUST.len(), |k, j| {
            let a = from + (to - from) * k as f32 / 40.0;
            let (at, color, strength) = DUST[j];
            // Nearer to us it is brighter.
            let near = 0.62 + 0.38 * a.sin();
            (pn.at(x + a.cos() * w * at * 1.12, by + a.sin() * w * at * 0.30), clear(rgb(color), strength * near))
        });
    };
    let ball = r * 0.74;
    light::corona(&pn.p, pn.at(x, by), ball, r * 0.8, clear(ICE, 0.22));
    ring(pn, PI, 2.0 * PI);
    draw::disc(&pn.p, pn.at(x, by), ball, |a, t| {
        // The sun stands at the upper left; the edge shines a little through its air.
        let toward = -((a - 0.64) * 2.0 * PI).cos() * t;
        let day = between(rgb(0xbfe6ff), rgb(0x18235c), (0.42 + 0.62 * toward).clamp(0.0, 1.0));
        between(day, ICE, 0.35 * t.powi(6))
    });
    // The shadow of the rings on it.
    let band: Vec<_> = (0..=20)
        .map(|k| (k as f32 / 20.0 * 2.0 - 1.0) * ball * 0.96)
        .map(|dx| {
            let deep = (1.0 - (dx / (w * 1.0).max(ball)).powi(2)).max(0.0).sqrt();
            (x + dx, by + deep * w * 0.27 + 4.5)
        })
        .filter(|q| (q.0 - x).hypot(q.1 - by) < ball - 1.5)
        .collect();
    if band.len() > 2 {
        pn.path(&band, 4.0, Color32::from_black_alpha(70));
    }
    ring(pn, 0.0, PI);
    parts::turn(pn, i, x, y, r * 1.3);
    pn.text(x, y + 47.0, 13.0, Al::Mid, PALE, &format!("Width {}", pn.defs[i].text(pn.v(i), pn.defs)));
}

/// The strength of the stereo maker as a comet: the stronger, the longer its tail.
fn comet(pn: &mut Panel, x: f32, y: f32, r: f32) {
    let i = MAKE as usize;
    let n = pn.norm(i);
    light::halo(&pn.p, pn.at(x, y), r * 0.5, r * 0.8, Color32::from_black_alpha(90));
    draw::arc(&pn.p, pn.at(x, y), r, 0.375, 1.125, 4.0, rgb(0x2a3768));
    if n > 0.002 {
        // The tail gets wider and brighter towards the head, with a mist around it.
        for (wide, strength) in [(5.0, 0.30), (1.0, 1.0)] {
            parts::weave(&pn.p, 41, 3, |k, j| {
                let a = k as f32 / 40.0;
                let c = parts::clock(0.375 + 0.75 * n * a);
                let to = r + (j as f32 - 1.0) * (1.0 + 4.0 * a) * wide;
                let edge = if j == 1 {
                    1.0
                } else if wide > 2.0 {
                    0.0
                } else {
                    0.35
                };
                (pn.at(x + c.0 * to, y + c.1 * to), clear(between(VIOLET, ICE, a), strength * edge * (0.12 + 0.88 * a)))
            });
        }
    }
    let c = parts::clock(0.375 + 0.75 * n);
    let head = pn.at(x + c.0 * r, y + c.1 * r);
    light::corona(&pn.p, head, 6.0, 20.0, clear(ICE, 0.75));
    pearl(pn, head, 7.0, rgb(0xeafaff));
    parts::turn(pn, i, x, y, r * 1.1);
    pn.title(x, y - 1.0, 31.0, Al::Mid, PALE, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x, y + 22.0, 11.0, Al::Mid, pn.th.dim, "%");
    pn.text(x, y + r + 22.0, 12.0, Al::Mid, PALE, "Amount");
}

/// Every band is a beam of light: the wider the beam, the wider the sound.
fn stage(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pane(pn, x, y, w, h);
    let row = h / 4.0;
    // Names on the left, numbers on the right, beams between them.
    let mid = x + 175.0;
    let full = 84.0;
    let all = pn.v(WIDTH);
    // Lines at 0, 100 and 200 %.
    for t in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        pn.line((mid + full * t, y + 6.0), (mid + full * t, y + h - 6.0), 1.0, clear(ICE, 0.08));
    }
    let bands = [W1, W2, W3, W4];
    let edges = [X1, X2, X3];
    for b in 0..4 {
        // The highs on top.
        let by = y + (3 - b) as f32 * row;
        let p = bands[b] as usize;
        let (own, now) = (pn.v(p) * 0.5, (pn.v(p) * all * 0.5).min(1.0));
        let hit = pn.touch(("beam", b), pn.rect(x + 6.0, by + 9.0, w - 12.0, row - 18.0), Sense::click_and_drag());
        if hit.dragged() {
            let d = hit.drag_delta();
            let dir = hit.interact_pointer_pos().map_or(1.0, |q| if q.x < pn.at(mid, 0.0).x { -1.0 } else { 1.0 });
            pn.set_norm(p, (pn.norm(p) + d.x * dir / full).clamp(0.0, 1.0));
        }
        if hit.double_clicked() {
            pn.set(p, 1.0);
        } else if hit.hovered() {
            let turned = parts::wheel(pn);
            if turned != 0.0 {
                pn.set_norm(p, (pn.norm(p) + turned * 0.025).clamp(0.0, 1.0));
            }
        }
        let near = hit.hovered() || hit.dragged();
        let share = pn.falling(("share", b), pn.probe(AT_NOW + 4 + b).clamp(0.0, 1.0));
        let kept = pn.probe(AT_NOW + 8 + b);
        let color = between(ICE, VIOLET, b as f32 / 3.0);
        let (top, tall) = (by + 11.0, row - 22.0);
        // A beam: bright along the middle, open towards the edges.
        let beam = |half: f32, strength: f32, core: f32| {
            parts::weave(&pn.p, 17, 4, |k, j| {
                let t = k as f32 / 8.0 - 1.0;
                let c = between(color, Color32::WHITE, core * (-(t * 3.2).powi(2)).exp());
                let there = strength * (0.10 + 0.90 * (-(t * 1.7).powi(2)).exp()) * [0.35, 1.0, 1.0, 0.35][j];
                (pn.at(mid + t * half.max(1.0), top + tall * [0.0, 0.22, 0.78, 1.0][j]), clear(c, there))
            });
        };
        beam(full * now, if near { 0.62 } else { 0.46 }, 0.0);
        // What is really there right now.
        beam(full * now * share.sqrt(), 0.95, 0.75);
        for s in [-1.0, 1.0] {
            let wall = mid + s * full * own;
            parts::weave(&pn.p, 5, 4, |k, j| {
                let a = [0.0, 0.22, if near { 0.9 } else { 0.6 }, 0.22, 0.0][k] * [0.0, 1.0, 1.0, 0.0][j];
                (pn.at(wall + (k as f32 - 2.0) * 5.0, top + tall * [-0.18, 0.2, 0.8, 1.18][j]), clear(color, a))
            });
            pn.fill(wall - 1.5, top - 2.0, 3.0, tall + 4.0, 1.5, if near { Color32::WHITE } else { shade(color, 0.35) });
            if kept < 0.98 {
                pn.fill(mid + s * full * now * kept - 1.0, top, 2.0, tall, 0.0, ALARM);
            }
        }
        let text = ["Lows", "Low middle", "High middle", "Highs"][b];
        pn.text(x + 12.0, by + row * 0.5, 11.0, Al::Left, PALE, text);
        pn.text(
            x + w - 12.0,
            by + row * 0.5,
            11.0,
            Al::Right,
            if near { Color32::WHITE } else { PALE },
            &format!("{:.0} %", pn.v(p) * 100.0),
        );
        if b < 3 {
            // The frequency between two beams.
            let e = edges[b] as usize;
            let hit = pn.touch(("edge", b), pn.rect(mid - 60.0, by - 9.0, 120.0, 18.0), Sense::click_and_drag());
            if hit.dragged() {
                let to = pn.v(e) * 2f32.powf(hit.drag_delta().x / 45.0 - hit.drag_delta().y / 45.0);
                pn.set(e, to);
            }
            let near = hit.hovered() || hit.dragged();
            pn.line((x + 12.0, by), (mid - 36.0, by), 1.0, clear(PALE, 0.14));
            pn.line((mid + 36.0, by), (x + w - 12.0, by), 1.0, clear(PALE, 0.14));
            pn.fill(mid - 34.0, by - 8.0, 68.0, 16.0, 8.0, if near { rgb(0x2f3f7d) } else { rgb(0x1a2450) });
            pn.text(mid, by, 11.0, Al::Mid, if near { Color32::WHITE } else { PALE }, &pn.defs[e].text(pn.v(e), pn.defs));
        }
    }
}

fn radar(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    use std::f32::consts::{FRAC_PI_4, PI};
    light::shadow(&pn.p, pn.rect(x, y, w, h), 10.0, 9.0, 0.55);
    space(pn, x, y, w, h, (0.5, 0.56), rgb(0x16245c));
    let (cx, cy, r) = (x + w / 2.0, y + 212.0, 178.0);
    // Beyond left and right the two sides work against each other.
    for s in [-1.0f32, 1.0] {
        parts::weave(&pn.p, 13, 3, |k, j| {
            let a = s * (FRAC_PI_4 + FRAC_PI_4 * k as f32 / 12.0);
            let len = r * [0.15, 0.7, 1.0][j];
            (pn.at(cx + a.sin() * len, cy - a.cos() * len), clear(ALARM, [0.0, 0.05, 0.13][j] * k as f32 / 12.0))
        });
    }
    // Rings, and rays for left, middle and right.
    for k in 1..=4 {
        let rr = r * k as f32 / 4.0;
        let points: Vec<_> = (0..=48).map(|t| PI + PI * t as f32 / 48.0).map(|a| (cx + a.cos() * rr, cy + a.sin() * rr)).collect();
        pn.path(&points, 1.0, clear(ICE, if k == 4 { 0.45 } else { 0.14 }));
    }
    let ray = |turn: f32| (cx + turn.sin() * r, cy - turn.cos() * r);
    for turn in [-FRAC_PI_4, 0.0, FRAC_PI_4] {
        pn.line((cx, cy), ray(turn), 1.0, clear(ICE, 0.16));
    }
    for (turn, name) in [(-FRAC_PI_4, "L"), (0.0, "M"), (FRAC_PI_4, "R")] {
        let q = ray(turn);
        pn.text(cx + (q.0 - cx) * 1.06, cy + (q.1 - cy) * 1.06, 12.0, Al::Mid, PALE, name);
    }
    pn.line((cx - r, cy), (cx + r, cy), 1.0, clear(ICE, 0.30));
    // The beam of the radar goes round for the looks of it.
    let sweep = (pn.time as f32 * 0.35).fract() * 2.0 - 0.5;
    parts::weave(&pn.p, 13, 2, |k, j| {
        let a = ((sweep - 0.5 - k as f32 * 0.026) * PI).clamp(-PI * 0.5, PI * 0.5);
        let q = if j == 0 { (cx, cy) } else { ray(a) };
        (pn.at(q.0, q.1), clear(ICE, 0.12 * (1.0 - k as f32 / 12.0)))
    });
    // How loud it is in every direction.
    let loudest = (0..RAYS).map(|k| pn.probe(AT_RAY + k)).fold(1e-5f32, f32::max);
    let top = pn.falling("loudest", loudest);
    let lens: Vec<f32> = (0..RAYS)
        .map(|k| {
            let near = |i: i32| pn.probe(AT_RAY + (k as i32 + i).clamp(0, RAYS as i32 - 1) as usize);
            let e = 0.25 * near(-1) + 0.5 * near(0) + 0.25 * near(1);
            (1.0 + to_db((e / top).max(1e-6)) * 0.5 / 26.0).clamp(0.0, 1.0) * r * 0.97
        })
        .collect();
    // Twice as many directions as were measured, so that the edge is round.
    let many = 2 * RAYS - 1;
    let way = |k: usize| {
        let a = ((k as f32 * 0.5 + 0.5) / RAYS as f32 - 0.5) * PI;
        let len = if k % 2 == 0 {
            lens[k / 2]
        } else {
            let l = |i: i32| lens[(k as i32 / 2 + i).clamp(0, RAYS as i32 - 1) as usize];
            ((9.0 * (l(0) + l(1)) - l(-1) - l(2)) / 16.0).max(0.0)
        };
        (a, len)
    };
    let hue = |a: f32| {
        let side = a.abs() / FRAC_PI_4;
        if side < 1.0 { between(ICE, VIOLET, side) } else { between(VIOLET, ALARM, (side - 1.0) * 2.0) }
    };
    // A nebula: bright near its edge and at its source, with a mist around it.
    const CLOUD: [(f32, f32, f32); 6] =
        [(0.0, 0.0, 0.80), (0.35, 0.0, 0.42), (0.78, 0.0, 0.36), (1.0, 0.0, 0.74), (1.0, 7.0, 0.30), (1.0, 38.0, 0.0)];
    let awake = ((to_db(top) + 100.0) / 40.0).clamp(0.0, 1.0);
    parts::weave(&pn.p, many, CLOUD.len(), |k, j| {
        let (a, len) = way(k);
        let (part, more, strength) = CLOUD[j];
        let out = (len * part + more * (len / 40.0).min(1.0)).min(r);
        (pn.at(cx + a.sin() * out, cy - a.cos() * out), clear(hue(a), strength * awake * (len / 24.0).min(1.0)))
    });
    let line: Vec<_> = (0..many)
        .map(|k| {
            let (a, len) = way(k);
            (cx + a.sin() * len, cy - a.cos() * len)
        })
        .collect();
    pn.path(&line, 1.6, rgb(0xd6c6ff));
    // The sound itself, sample by sample.
    let next = pn.probe(AT_NEXT) as usize;
    let mut most = 0.05f32;
    for k in 0..DOTS {
        most = most.max(pn.probe(AT_DOT + 2 * k).abs()).max(pn.probe(AT_DOT + 2 * k + 1).abs());
    }
    let zoom = r / 1.42 / pn.falling("zoom", most).max(0.05);
    for k in 0..DOTS {
        let i = (next + 1 + k) % DOTS;
        let (a, b) = (pn.probe(AT_DOT + 2 * i), pn.probe(AT_DOT + 2 * i + 1));
        let (mut u, mut v) = ((b - a) * zoom, (a + b) * zoom);
        if v < 0.0 {
            (u, v) = (-u, -v);
        }
        if u * u + v * v > 9.0 && u.hypot(v) <= r * 1.42 {
            let age = k as f32 / DOTS as f32;
            let short = (r / u.hypot(v)).min(1.0);
            let young = age.powi(6);
            let c = between(hue((u / v.max(0.01)).atan()), Color32::WHITE, 0.35 + 0.65 * young);
            pn.circle(cx + u * short, cy - v * short, 0.8 + 0.6 * age + 0.7 * young, clear(c, 0.12 + 0.88 * age * age));
        }
    }
    // The horizon it rises from, lit by it.
    let same = pn.probe(AT_NOW);
    let lit = ((to_db(most) + 42.0) / 36.0).clamp(0.0, 1.0);
    let air = between(ICE, ALARM, (0.3 - 1.5 * same).clamp(0.0, 1.0));
    const DEPTH: [(f32, f32); 6] = [(-9.0, 0.0), (-1.5, 0.35), (0.0, 1.0), (2.5, 0.40), (12.0, 0.10), (40.0, 0.0)];
    let ground = |k: usize| {
        let dx = (k as f32 / 32.0 - 0.5) * (w - 2.0);
        (cx + dx, cy + dx * dx / 1900.0, (-(dx / (60.0 + 90.0 * lit)).powi(2)).exp())
    };
    parts::weave(&pn.p, 33, 3, |k, j| {
        let (gx, gy, _) = ground(k);
        (pn.at(gx, [gy, gy + 14.0, y + 262.0][j]), clear(rgb(0x060a1c), [1.0, 1.0, 0.0][j]))
    });
    parts::weave(&pn.p, 33, DEPTH.len(), |k, j| {
        let (gx, gy, near) = ground(k);
        let (down, strength) = DEPTH[j];
        (pn.at(gx, gy + down), clear(between(air, Color32::WHITE, 0.5 * near * lit), strength * (0.30 + 0.70 * near * (0.25 + 0.75 * lit))))
    });
    // Does it survive in mono?
    let (bx, by, bw) = (x + 24.0, y + 254.0, w - 48.0);
    pn.fill(bx, by, bw, 10.0, 5.0, rgb(0x141c3c));
    draw::across(&pn.p, pn.rect(bx + 5.0, by, bw * 0.5 - 5.0, 10.0), clear(ALARM, 0.55), clear(ALARM, 0.05));
    draw::across(&pn.p, pn.rect(bx + bw * 0.5, by, bw * 0.5 - 5.0, 10.0), clear(ICE, 0.05), clear(ICE, 0.45));
    let mx = bx + 5.0 + (bw - 10.0) * (0.5 + 0.5 * same.clamp(-1.0, 1.0));
    pn.glow(mx, by + 5.0, 16.0, clear(if same < 0.0 { ALARM } else { ICE }, 0.8));
    pearl(pn, pn.at(mx, by + 5.0), 8.0, if same < 0.0 { rgb(0xffc4ce) } else { rgb(0xd8f7ff) });
    for (t, text, al) in [(0.0, "-1  out of phase", Al::Left), (0.5, "0", Al::Mid), (1.0, "the same  +1", Al::Right)] {
        pn.text(bx + bw * t, by + 24.0, 11.0, al, pn.th.dim, text);
    }
    let loss = pn.probe(AT_NOW + 1);
    let word = if loss > -1.0 {
        "Safe in mono"
    } else if loss > -3.2 {
        "Fine in mono"
    } else if loss > -6.0 {
        "Gets quieter in mono"
    } else {
        "Mostly gone in mono"
    };
    pn.title(x + 24.0, y + h - 32.0, 17.0, Al::Left, if loss > -3.2 { PALE } else { ALARM }, word);
    pn.title(
        x + w - 24.0,
        y + h - 32.0,
        21.0,
        Al::Right,
        if loss > -3.2 { ICE } else { ALARM },
        &format!("{loss:.1} dB").replace("-0.0", "0.0"),
    );
}

/// A head seen from above, and the place of the sound around it.
fn head(pn: &mut Panel, x: f32, y: f32, r: f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let i = PAN as usize;
    let pan = pn.v(i);
    for k in 0..=2 {
        let rr = r * (0.55 + 0.225 * k as f32) * if k == 2 { 1.0 } else { 1.0 };
        let points: Vec<_> = (0..=40).map(|t| PI + PI * t as f32 / 40.0).map(|a| (x + a.cos() * rr, y + a.sin() * rr)).collect();
        pn.path(&points, 1.0, clear(ICE, if k == 2 { 0.5 } else { 0.13 }));
    }
    let a = pan * FRAC_PI_2;
    let (sx, sy) = (x + a.sin() * r, y - a.cos() * r);
    // Its light falls on the head, and reaches both ears.
    let by_head = pn.pick_of(PAN_KIND) == 2;
    let (dx, dy) = (x - sx, y - 2.0 - sy);
    let far = dx.hypot(dy).max(1.0);
    let (ux, uy) = (-dy / far, dx / far);
    parts::weave(&pn.p, 9, 2, |k, j| {
        let t = k as f32 / 4.0 - 1.0;
        let q = if j == 0 { (sx, sy) } else { (x + ux * t * 30.0, y - 2.0 + uy * t * 30.0) };
        (pn.at(q.0, q.1), clear(VIOLET, [0.50, 0.10][j] * (1.0 - t * t)))
    });
    for s in [-1.0f32, 1.0] {
        let ear = (x + s * 23.0, y - 2.0);
        let near = 0.5 + 0.5 * s * pan;
        pn.line((sx, sy), ear, 1.0 + 1.5 * near, clear(ICE, if by_head { 0.20 + 0.60 * near } else { 0.16 }));
    }
    let skull = pn.at(x, y - 2.0);
    light::shadow_round(&pn.p, skull, 20.0, 9.0, 0.6);
    pn.shape(&[(x - 6.0, y - 20.0), (x, y - 29.0), (x + 6.0, y - 20.0)], rgb(0x5a6fc4));
    for s in [-1.0, 1.0] {
        let near = 0.5 + 0.5 * s * pan;
        pn.fill(x + s * 21.5 - 3.0, y - 9.0, 6.0, 14.0, 3.0, between(rgb(0x3c4c94), ICE, 0.75 * near));
    }
    let lamp = (sx - x).atan2(y - sy);
    draw::disc(&pn.p, skull, 21.0, |t, k| {
        // The half that looks towards the sound is bright.
        let toward = ((t * 2.0 * PI + FRAC_PI_2) - lamp).cos() * k;
        between(rgb(0x18204c), rgb(0x8ea2f0), (0.36 + 0.60 * toward).clamp(0.0, 1.0))
    });
    light::corona(&pn.p, pn.at(sx, sy), 7.0, 24.0, clear(VIOLET, 0.8));
    pearl(pn, pn.at(sx, sy), 9.0, rgb(0xf3ecff));
    let hit = pn.touch("around", pn.rect(x - r - 14.0, y - r - 14.0, 2.0 * r + 28.0, r + 34.0), Sense::click_and_drag());
    if (hit.dragged() || hit.clicked()) && !hit.double_clicked() {
        if let Some(q) = hit.interact_pointer_pos() {
            let c = pn.at(x, y);
            let to = ((q.x - c.x).atan2((c.y - q.y).max(0.001)) / FRAC_PI_2).clamp(-1.0, 1.0);
            pn.set(PAN, if to.abs() < 0.03 { 0.0 } else { to });
        }
    }
    if hit.double_clicked() {
        pn.set(PAN, 0.0);
    } else if hit.hovered() {
        let w = parts::wheel(pn);
        if w != 0.0 {
            pn.set(PAN, (pan + w * 0.02).clamp(-1.0, 1.0));
        }
    }
    pn.text(
        x,
        y + 25.0,
        11.5,
        Al::Mid,
        PALE,
        &match (pan * 100.0).round() as i32 {
            0 => "Middle".to_owned(),
            p if p < 0 => format!("{} % left", -p),
            p => format!("{p} % right"),
        },
    );
    name(pn, 744.0, 31.0, "Place");
}

fn curves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    light::shadow(&pn.p, pn.rect(x, y, w, h), 10.0, 9.0, 0.55);
    space(pn, x, y, w, h, (0.5, 0.52), rgb(0x111b48));
    let (top, tall) = (y + 28.0, h - 50.0);
    let fx = |f: f32| x + 12.0 + (w - 24.0) * ((f / 20.0).ln() / 1000f32.ln()).clamp(0.0, 1.0);
    let gy = |db: f32| top + tall * (0.5 - db / 40.0);
    for db in [-12.0, 0.0, 12.0] {
        pn.line((x + 12.0, gy(db)), (x + w - 12.0, gy(db)), 1.0, clear(ICE, if db == 0.0 { 0.28 } else { 0.09 }));
        pn.text(
            x + w - 12.0,
            gy(db) - 9.0,
            11.0,
            Al::Right,
            clear(PALE, 0.62),
            &if db == 0.0 { "0 dB".to_owned() } else { format!("{db:+.0}") },
        );
    }
    for (f, name) in [(50.0, "50"), (200.0, "200"), (1000.0, "1k"), (5000.0, "5k"), (15_000.0, "15k")] {
        pn.line((fx(f), top), (fx(f), top + tall), 1.0, clear(ICE, 0.07));
        pn.text(fx(f), y + h - 11.0, 11.0, Al::Mid, clear(PALE, 0.62), name);
    }
    let mut about = None;
    for which in 0..2 {
        let color = [ICE, VIOLET][which];
        let set = curve(|p| pn.v(p as usize), which);
        let all = set.map(|s| coeffs(s, 48_000.0));
        let line: Vec<_> = (0..=120)
            .map(|k| {
                let f = 20.0 * 1000f32.powf(k as f32 / 120.0);
                let gain: f64 = all.iter().map(|c| 20.0 * c.magnitude(f as f64, 48_000.0).max(1e-6).log10()).sum();
                (fx(f), gy((gain as f32).clamp(-19.5, 19.5)))
            })
            .collect();
        // What it adds or takes away as light between the curve and 0 dB.
        parts::weave(&pn.p, line.len(), 3, |k, j| {
            let (lx, ly) = line[k];
            let far = ((ly - gy(0.0)).abs() / 14.0).min(1.0);
            (pn.at(lx, ly + (gy(0.0) - ly) * [0.0, 0.4, 1.0][j]), clear(color, far * [0.46, 0.20, 0.04][j]))
        });
        let thread: Vec<_> = line.iter().step_by(2).map(|q| pn.at(q.0, q.1)).collect();
        light::neon(&pn.p, &thread, 1.6, 10.0, color);
        let knobs =
            [[(M_LOW, M_LOW_F), (M_BELL, M_BELL_F), (M_HIGH, M_HIGH_F)], [(S_LOW, S_LOW_F), (S_BELL, S_BELL_F), (S_HIGH, S_HIGH_F)]][which];
        for (k, (g, f)) in knobs.into_iter().enumerate() {
            let (g, f) = (g as usize, f as usize);
            // Both sets start at the same height, so that the side ones stand a little apart.
            let (px, py) = (fx(pn.v(f)), gy(pn.v(g)));
            let hit = pn.touch(("star", which, k), pn.rect(px - 10.0, py - 10.0, 20.0, 20.0), Sense::click_and_drag());
            if hit.dragged() {
                let d = hit.drag_delta();
                pn.set(f, pn.v(f) * 1000f32.powf(d.x / (w - 24.0)));
                pn.set(g, (pn.v(g) - d.y / tall * 40.0).clamp(-18.0, 18.0));
            }
            if hit.double_clicked() {
                pn.set(g, 0.0);
            } else if hit.hovered() && k == 1 {
                let q = [M_BELL_Q, S_BELL_Q][which] as usize;
                let turned = parts::wheel(pn);
                if turned != 0.0 {
                    pn.set_norm(q, (pn.norm(q) + turned * 0.03).clamp(0.0, 1.0));
                }
            }
            let near = hit.hovered() || hit.dragged();
            if near {
                about = Some((which, k, g, f));
            }
            pn.glow(px, py, if near { 24.0 } else { 17.0 }, clear(color, 0.75));
            star(pn, px, py, if near { 10.0 } else { 8.0 }, if near { Color32::WHITE } else { color });
        }
    }
    match about {
        Some((which, k, g, f)) => {
            let q = [M_BELL_Q, S_BELL_Q][which] as usize;
            let narrow = if k == 1 { format!(", narrowness {:.1} (wheel)", pn.v(q)) } else { String::new() };
            let text = format!(
                "{} {}, {}{narrow}",
                ["Middle", "Sides"][which],
                pn.defs[f].text(pn.v(f), pn.defs),
                pn.defs[g].text(pn.v(g), pn.defs)
            );
            pn.text(x + 14.0, y + 15.0, 11.0, Al::Left, [ICE, VIOLET][which], &text);
        }
        None => {
            star(pn, x + 20.0, y + 15.0, 5.0, ICE);
            pn.text(x + 31.0, y + 15.0, 11.0, Al::Left, PALE, "Middle");
            star(pn, x + 92.0, y + 15.0, 5.0, VIOLET);
            pn.text(x + 103.0, y + 15.0, 11.0, Al::Left, PALE, "Sides");
            pn.text(x + w - 14.0, y + 15.0, 11.0, Al::Right, pn.th.dim, "Drag the stars");
        }
    }
    pn.frame(x, y, w, h, 10.0, 1.0, clear(ICE, 0.16));
}

/// A small lamp: white where the light is, coloured at its edge, never grey.
fn pearl(pn: &Panel, at: Pos2, r: f32, color: Color32) {
    light::shadow_round(&pn.p, at, r, r * 0.8, 0.5);
    draw::disc(&pn.p, at, r, |a, t| {
        let toward = -((a - 0.64) * std::f32::consts::TAU).cos() * t;
        between(Color32::WHITE, shade(color, -0.22), (0.30 + 0.75 * toward).clamp(0.0, 1.0))
    });
}

/// A star with four points.
fn star(pn: &Panel, x: f32, y: f32, r: f32, color: Color32) {
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
        let (a, b) = (dx * r, dy * r);
        let (c, d) = (dy * r * 0.28, dx * r * 0.28);
        pn.shape(&[(x - a, y - b), (x + c, y - d), (x + a, y + b), (x - c, y + d)], color);
    }
}

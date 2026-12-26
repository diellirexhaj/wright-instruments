//! The face of Clearwright: a tank of clean water with light from above. The sound is the ground.
//! What makes it murky lies dark on top of it, goes up in bubbles and hangs from the surface, and
//! the line in between says where to look.

use super::P::*;
use super::*;
use crate::parts;
use wright_core::face::light;

const DEEP: Color32 = rgb(0x2f6fb0);
const WATER: Color32 = rgb(0x79b4e3);
const CORAL: Color32 = rgb(0xe07a5f);
const SPAN: f32 = 26.0;

struct Pool {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Pool {
    fn fx(&self, f: f32) -> f32 {
        self.x + self.w * Panel::freq_place(f)
    }
    /// Place of an eagerness in dB.
    fn ey(&self, db: f32) -> f32 {
        self.y + self.h * (0.56 - 0.36 * (db / SPAN).clamp(-1.25, 1.1))
    }
}

pub fn draw(pn: &mut Panel) {
    pn.th.dim = rgb(0x54687a);
    let th = pn.th;
    let pool = Pool { x: 18.0, y: 14.0, w: 1004.0, h: 322.0 };
    display(pn, &pool);
    strip(pn, 18.0, 344.0, 1004.0, 48.0);

    card(pn, 18.0, 402.0, 330.0, 194.0, "What it finds");
    pn.knob(SHARP, 66.0, 457.0, 28.0);
    pn.knob(SELECT, 152.0, 457.0, 28.0);
    pn.knob(ATTACK, 230.0, 465.0, 20.0);
    pn.knob(RELEASE, 303.0, 465.0, 20.0);
    pn.line((36.0, 514.0), (330.0, 514.0), 1.0, th.line);
    pn.text(183.0, 529.0, 11.0, Al::Mid, th.dim, "Less for the lows and more for the highs, or reversed");
    for (k, p) in [TILT_SHARP, TILT_ATTACK, TILT_RELEASE].into_iter().enumerate() {
        pn.slider(p, 36.0 + k as f32 * 102.0, 562.0, 88.0);
    }

    // The big one.
    card(pn, 358.0, 402.0, 324.0, 194.0, "");
    big(pn, DEPTH, 443.0, 495.0, 66.0);
    pn.choice(MODE, 536.0, 420.0, 128.0, 24.0);
    let soft = pn.pick_of(MODE) == 0;
    pn.text(537.0, 458.0, 11.0, Al::Left, th.dim, if soft { "Judges by the sound" } else { "Judges by the level," });
    pn.text(537.0, 471.0, 11.0, Al::Left, th.dim, if soft { "around each frequency" } else { "stronger and quicker" });
    pn.slider(MAX, 537.0, 502.0, 126.0);
    let deepest = pn.falling("deepest", pn.probe(AT_LEVELS));
    pn.text(537.0, 536.0, 11.0, Al::Left, th.dim, "Now");
    pn.title(663.0, 551.0, 24.0, Al::Right, DEEP, &format!("{:.1} dB", -deepest).replace("-0.0", "0.0"));
    pn.fill(537.0, 570.0, 126.0, 5.0, 2.5, clear(WATER, 0.25));
    pn.fill(537.0, 570.0, 126.0 * (deepest / pn.v(MAX)).clamp(0.0, 1.0), 5.0, 2.5, DEEP);

    card(pn, 692.0, 402.0, 330.0, 194.0, "");
    pn.title(706.0, 419.0, 13.0, Al::Left, DEEP, "Stereo");
    pn.pick_bare(PLACE, 706.0, 431.0, 142.0);
    pn.slider(LINK, 706.0, 469.0, 142.0);
    pn.slider(FOCUS, 706.0, 497.0, 142.0);
    pn.title(866.0, 419.0, 13.0, Al::Left, DEEP, "Output");
    pn.pick_bare(LISTEN, 866.0, 431.0, 142.0);
    pn.slider(MIX, 866.0, 469.0, 142.0);
    pn.slider(TRIM, 866.0, 497.0, 142.0);
    pn.line((706.0, 516.0), (1008.0, 516.0), 1.0, th.line);
    parts::way_buttons_in(pn, 0, 703.0, 523.0, 163.0, 24.0, 300.0);
    pn.choice(QUALITY, 870.0, 523.0, 143.0, 24.0);
    pn.switch(SIDE, 706.0, 580.0);
    let there = pn.probe(AT_LEVELS + 1) > 0.5;
    pn.circle(1003.0, 580.0, 4.0, if there { rgb(0x3aa17e) } else { th.line });
    pn.text(992.0, 580.0, 11.0, Al::Right, th.dim, if there { "Side input is connected" } else { "No side input" });
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    let r = pn.rect(x, y, w, h);
    light::haze(&pn.p, r.translate(vec2(2.0, 5.0)), 14.0, 11.0, clear(rgb(0x3d6484), 0.30));
    light::lit_box(&pn.p, r, 14.0, pn.th.panel, 0.03);
    if !name.is_empty() {
        pn.title(x + 14.0, y + 17.0, 13.0, Al::Left, DEEP, name);
    }
}

/// A drop of water that fills up.
fn big(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let th = pn.th;
    let i = p as usize;
    let n = pn.norm(i);
    light::halo(&pn.p, pn.at(x + 3.0, y + 7.0), r, r * 0.30, clear(rgb(0x3d6484), 0.42));
    draw::disc(&pn.p, pn.at(x, y), r, |a, t| shade(rgb(0xf2f7fb), 0.10 * -(a * std::f32::consts::TAU).sin() * t));
    // The level of the water inside, with a small wave.
    let inside = r * 0.80;
    let level = 1.0 - 2.0 * n;
    if n > 0.001 {
        let wave =
            |t: f32| 0.025 * ((t * 9.0 + pn.time as f32 * 1.3).sin() + 0.5 * (t * 17.0 - pn.time as f32 * 0.9).sin()) * (1.0 - level.abs());
        let half = (1.0 - level * level).max(0.0).sqrt();
        let mut body: Vec<(f32, f32)> =
            (0..=30).map(|k| -half + 2.0 * half * k as f32 / 30.0).map(|u| (x + u * inside, y + (level + wave(u)) * inside)).collect();
        let from = level.asin();
        body.extend((1..48).map(|k| {
            let a = from + (std::f32::consts::PI - 2.0 * from) * k as f32 / 48.0;
            (x + a.cos() * inside, y + a.sin() * inside)
        }));
        pn.shape(&body, clear(rgb(0x5a9fd8), 0.85));
        body.iter_mut().for_each(|q| q.1 = q.1.max(y + (level + 0.35) * inside));
        pn.shape(&body, clear(DEEP, 0.30));
    }
    // It is behind glass that the light falls on.
    let shine = pn.at(x - inside * 0.30, y - inside * 0.52);
    light::halo(&pn.p, shine, 1.0, inside * 0.42, Color32::from_white_alpha(190));
    pn.ring(x, y, inside, 1.2, clear(DEEP, 0.35));
    draw::arc(&pn.p, pn.at(x, y), r * 0.92, 0.375, 1.125, 5.0, clear(WATER, 0.25));
    draw::arc(&pn.p, pn.at(x, y), r * 0.92, 0.375, 0.375 + 0.75 * n.max(0.004), 5.0, DEEP);
    parts::turn(pn, i, x, y, r);
    let ink = if n > 0.62 { Color32::WHITE } else { th.ink };
    pn.title(x, y - 3.0, 32.0, Al::Mid, ink, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x, y + 21.0, 12.0, Al::Mid, ink, pn.defs[i].name);
}

fn display(pn: &mut Panel, q: &Pool) {
    let th = pn.th;
    let tank = pn.rect(q.x, q.y, q.w, q.h);
    light::haze(&pn.p, tank.translate(vec2(2.0, 5.0)), 6.0, 11.0, clear(rgb(0x3d6484), 0.36));
    light::field(&pn.p, tank, 6.0, 5, 8, |u, v| {
        let c = between(rgb(0xedf8fe), rgb(0xa9cde4), v * v * (3.0 - 2.0 * v));
        shade(c, 0.35 * (1.0 - 1.6 * u).max(0.0) * (1.0 - v))
    });
    let clip = pn.p.clone();
    pn.p = pn.p.with_clip_rect(tank.intersect(pn.p.clip_rect()));
    let sway = pn.sway(tank);
    let time = pn.time as f32;
    // Light falls in from the upper left and moves with the waves.
    for k in 0..6 {
        let phase = k as f32 * 1.9;
        let from = q.x + q.w * (0.02 + 0.17 * k as f32) + 16.0 * (time * 0.31 + phase).sin() + 8.0 * sway.x;
        let (wide, a) = (30.0 + 12.0 * (phase * 2.3).sin(), 0.30 + 0.10 * (time * 0.43 + phase * 1.3).sin());
        parts::weave(&pn.p, 2, 5, |i, j| {
            let down = i as f32;
            let across = [-1.0, -0.45, 0.0, 0.45, 1.0][j];
            let a = a * [0.0, 0.7, 1.0, 0.7, 0.0][j] * (1.0 - down);
            (
                pn.at(from + 150.0 * down + across * wide * (1.0 + 1.3 * down), q.y + q.h * 0.92 * down),
                Color32::from_white_alpha((a * 255.0) as u8),
            )
        });
    }
    let grid = [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")];
    for (f, _) in grid {
        pn.line((q.fx(f), q.y), (q.fx(f), q.y + q.h), 1.0, Color32::from_white_alpha(80));
    }

    // The sound, tilted so that music looks level: what it was, and what is left of it.
    let ground = q.y + q.h;
    let px = |k: usize| q.x + q.w * k as f32 / (SHOWN - 1) as f32;
    let high = |db: f32, f: f32| {
        // The tilt would lift the silence of the highest notes.
        let t = ((db + 3.0 * (f / 1000.0).log2() + 80.0) / 76.0).clamp(0.0, 1.0) * wright_dsp::span(db, -100.0, -84.0, 0.0, 1.0);
        22.0 + t * q.h * 0.70
    };
    let taken = |k: usize| pn.probe(AT_CUT + k).max(0.0);
    let sound: Vec<(f32, f32)> = (0..SHOWN)
        .map(|k| {
            let (f, db) = (crate::spectral::place_hz(k, SHOWN), pn.probe(AT_SOUND + k));
            (high(db, f), high(db - taken(k), f))
        })
        .collect();
    let mean = |k: usize, wide: usize, of: fn(&(f32, f32)) -> f32| {
        let part = &sound[k.saturating_sub(wide)..(k + wide + 1).min(SHOWN)];
        part.iter().map(of).sum::<f32>() / part.len() as f32
    };
    // Two hills in the distance.
    for (wide, more, back, a) in [(22, 34.0, 15.0, 0.30), (9, 15.0, 8.0, 0.45)] {
        parts::weave(&pn.p, SHOWN, 3, |k, j| {
            let top = mean(k, wide, |q| q.0) + more + 5.0 * (k as f32 * 0.07 + more).sin();
            let c = [clear(rgb(0xffffff), a), clear(rgb(0xd3e8f4), a), clear(rgb(0xb4d3e7), a)][j];
            (pn.at(q.x - 20.0 + (px(k) - q.x) * 1.04 - back * sway.x, ground - top * [1.0, 0.8, 0.0][j]), c)
        });
    }
    // What made it murky.
    parts::weave(&pn.p, SHOWN, 3, |k, j| {
        let (all, left) = sound[k];
        let a = ((all - left) / 3.0).clamp(0.0, 1.0);
        (pn.at(px(k), ground - [all + 5.0, all - 1.0, left - 2.0][j]), clear(rgb(0x3b5064), a * [0.0, 0.74, 0.92][j]))
    });
    // The clean ground, lit from the upper left.
    parts::weave(&pn.p, SHOWN, 4, |k, j| {
        let (a, b) = (k.saturating_sub(2), (k + 2).min(SHOWN - 1));
        let slope = (sound[b].1 - sound[a].1) / (px(b) - px(a));
        let lamp = 0.5 + 0.5 * (slope * 1.4).clamp(-1.0, 1.0);
        let top = sound[k].1;
        let up = [top, top - 5.0, top * 0.55, 0.0][j];
        let c = [between(rgb(0x7fb4d6), rgb(0xffffff), lamp), between(rgb(0x9cc6e0), rgb(0xe6f5fd), lamp), rgb(0xc4e0f0), rgb(0xe2f0f8)][j];
        (pn.at(px(k), ground - up), c)
    });
    let edge: Vec<_> = (0..SHOWN).map(|k| (px(k), ground - sound[k].1)).collect();
    pn.path(&edge, 1.3, clear(DEEP, 0.60));

    // What is taken away hangs from the surface.
    let full = pn.v(MAX).max(6.0);
    let linked = pn.v(LINK) >= 0.999;
    let reach = |db: f32| (db / full).clamp(0.0, 1.0).powf(0.8) * q.h * 0.52;
    for c in (0..if linked { 1 } else { 2 }).rev() {
        let color = if c == 0 { WATER } else { CORAL };
        let deep = if c == 0 { DEEP } else { CORAL };
        let hang = |from: usize| -> Vec<f32> { (0..SHOWN).map(|k| reach(pn.probe(from + c * SHOWN + k))).collect() };
        let held = hang(AT_HELD);
        parts::weave(&pn.p, SHOWN, 2, |k, j| (pn.at(px(k), q.y + held[k] * j as f32), clear(color, [0.10, 0.40][j])));
        let cut = hang(AT_CUT);
        parts::weave(&pn.p, SHOWN, 6, |k, j| {
            let (a, b) = (k.saturating_sub(2), (k + 2).min(SHOWN - 1));
            // It is round, so one side is in the light.
            let lamp = ((cut[a] - cut[b]) / (px(b) - px(a)) * 0.45).clamp(-0.5, 0.5);
            let there = (cut[k] / 5.0).min(1.0);
            let down = [0.0, cut[k] * 0.45, cut[k] * 0.86, cut[k], cut[k], cut[k] + 13.0][j];
            let c = shade(deep, 0.18 + lamp);
            let c = [
                clear(shade(c, 0.5), 0.45),
                clear(shade(c, 0.12), 0.72),
                clear(c, 0.90),
                clear(shade(c, 0.30), 0.95),
                clear(deep, 0.30),
                clear(deep, 0.0),
            ][j];
            (pn.at(px(k), q.y + down), clear(c, there))
        });
        let line: Vec<_> = (0..SHOWN).map(|k| (px(k), q.y + 1.0 + cut[k])).collect();
        pn.path(&line, 1.6, if c == 0 { rgb(0x245a95) } else { shade(CORAL, -0.2) });
    }
    // On its way up.
    for i in 0..44 {
        let seed = |n: f32| ((i as f32 + 1.0) * n).fract();
        let k = (seed(0.618_034) * (SHOWN - 1) as f32) as usize;
        let much = (taken(k) / 8.0).min(1.0);
        if much < 0.08 {
            continue;
        }
        let t = (time * (0.10 + 0.10 * seed(0.754_878)) + seed(0.569_84)).fract();
        let (from, to) = (ground - sound[k].0, q.y + reach(taken(k)));
        let at = pn.at(px(k) + 5.0 * (t * 9.0 + i as f32).sin(), from + (to - from) * t);
        let r = (1.6 + 4.2 * much * (0.5 + 0.5 * seed(0.324_7))) * (0.7 + 0.3 * t);
        let a = (6.0 * t).min(1.0) * (6.0 * (1.0 - t)).min(1.0);
        light::ball(&pn.p, at, r, clear(between(rgb(0x3b5064), DEEP, t), 0.72 * a), 0.9 * a);
    }
    // The surface.
    let wave: Vec<_> = (0..=100)
        .map(|k| {
            (
                q.x + q.w * k as f32 / 100.0,
                q.y + 2.5 + 1.2 * (k as f32 * 0.55 + time * 0.9).sin() + 0.8 * (k as f32 * 1.27 - time * 0.7).sin(),
            )
        })
        .collect();
    pn.path(&wave, 3.0, Color32::from_white_alpha(210));
    for db in [6.0, 12.0, 24.0] {
        if db <= full {
            pn.text(q.x + q.w - 8.0, q.y + 2.0 + reach(db), 11.0, Al::Right, th.ink, &format!("-{db:.0}"));
        }
    }
    for (f, name) in grid {
        pn.text(q.fx(f) + 4.0, q.y + q.h - 9.0, 11.0, Al::Left, th.ink, name);
    }
    // How eager it is.
    let get = |i: usize| pn.v(i);
    let pick = (pn.num("point") as usize).min(POINTS);
    let split = (0..POINTS).any(|k| get(point(k, 0)) > 0.5 && get(point(k, 5)) > 0.5);
    for c in 0..if split { 2 } else { 1 } {
        let path: Vec<_> = (0..=250)
            .map(|k| {
                let f = 20.0 * 1000f32.powf(k as f32 / 250.0);
                (q.fx(f), q.ey(super::curve(&get, c, f)))
            })
            .collect();
        let below: Vec<_> = path.iter().map(|q| (q.0 + 1.5, q.1 + 4.0)).collect();
        pn.path(&below, 3.0, clear(rgb(0x24485f), 0.20));
        pn.path(&path, 2.4, if c == 0 { th.ink } else { shade(CORAL, -0.15) });
    }
    if pick > 0 && get(point(pick - 1, 0)) > 0.5 {
        let k = pick - 1;
        let area: Vec<_> = (0..=160)
            .map(|j| {
                let f = 20.0 * 1000f32.powf(j as f32 / 160.0);
                pn.at(q.fx(f), q.ey(super::shape(get(point(k, 1)) as usize, get(point(k, 2)), get(point(k, 3)), get(point(k, 4)), f)))
            })
            .collect();
        draw::under(&pn.p, &area, pn.at(0.0, q.ey(0.0)).y, clear(DEEP, 0.16), clear(DEEP, 0.10));
    }
    pn.p = clip;
    light::inner_shadow(&pn.p, tank, 6.0, 12.0, 0.16);
    pn.frame(q.x, q.y, q.w, q.h, 6.0, 1.0, rgb(0x9dbdd2));
    points(pn, q, pick);
}

fn points(pn: &mut Panel, q: &Pool, pick: usize) {
    let th = pn.th;
    let back = pn.touch("pool", pn.rect(q.x, q.y, q.w, q.h), Sense::click());
    let mut over = false;
    for k in 0..POINTS {
        if !pn.on(point(k, 0)) {
            continue;
        }
        let kind = pn.pick_of(point(k, 1));
        let gained = !matches!(kind, 0 | 4 | 5 | 6);
        let (x, y) =
            (q.fx(pn.v(point(k, 2))), q.ey(if gained { pn.v(point(k, 3)) * if kind == 1 || kind == 3 { 0.5 } else { 1.0 } } else { -3.0 }));
        let r = pn.touch(("point", k), Rect::from_center_size(pn.at(x, y), Vec2::splat(26.0)), Sense::click_and_drag());
        let near = r.hovered() || r.dragged();
        over |= near;
        if r.clicked() || r.drag_started() {
            pn.set_num("point", k as f32 + 1.0);
        }
        if r.dragged() {
            let d = r.drag_delta() * if pn.ui.input(|i| i.modifiers.shift) { 0.15 } else { 1.0 };
            let n = pn.norm(point(k, 2));
            pn.set_norm(point(k, 2), (n + d.x / q.w).clamp(0.0, 1.0));
            if gained {
                let g = pn.v(point(k, 3)) - d.y / (0.36 * q.h) * SPAN * if kind == 1 || kind == 3 { 2.0 } else { 1.0 };
                pn.set(point(k, 3), g.clamp(-24.0, 24.0));
            }
        }
        if r.double_clicked() {
            pn.set(point(k, 0), 0.0);
        }
        if near {
            let w = parts::wheel(pn);
            if w != 0.0 {
                let n = pn.norm(point(k, 4));
                pn.set_norm(point(k, 4), (n + w * 0.03).clamp(0.0, 1.0));
            }
        }
        let color = if pn.pick_of(point(k, 5)) == 2 { CORAL } else { DEEP };
        let big = if near || pick == k + 1 { 11.0 } else { 9.0 };
        light::shadow_round(&pn.p, pn.at(x, y), big, 8.0, 0.36);
        light::lit_box(
            &pn.p,
            Rect::from_center_size(pn.at(x, y), Vec2::splat(2.0 * big)),
            big,
            if pick == k + 1 { color } else { rgb(0xf8fcff) },
            0.10,
        );
        pn.ring(x, y, big, 2.0, color);
        pn.text(x, y, 11.0, Al::Mid, if pick == k + 1 { Color32::WHITE } else { th.ink }, &format!("{}", k + 1));
    }
    if let Some(at) = back.hover_pos().filter(|_| !over) {
        let at = at - pn.origin;
        let f = 20.0 * 1000f32.powf(((at.x - q.x) / q.w).clamp(0.0, 1.0));
        pn.text(
            q.x + 12.0,
            q.y + q.h - 26.0,
            11.0,
            Al::Left,
            th.dim,
            &if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.2} kHz", f / 1000.0) },
        );
        if back.double_clicked()
            && let Some(k) = (0..POINTS).find(|k| !pn.on(point(*k, 0)))
        {
            let t = (at.x - q.x) / q.w;
            let kind = if t < 0.06 {
                0.0
            } else if t > 0.95 {
                4.0
            } else {
                2.0
            };
            pn.set(point(k, 1), kind);
            pn.set(point(k, 2), f);
            pn.set(point(k, 3), (-(at.y - q.y - 0.56 * q.h) / (0.36 * q.h) * SPAN).clamp(-24.0, 24.0));
            pn.set(point(k, 4), 1.0);
            pn.set(point(k, 5), 0.0);
            pn.set(point(k, 0), 1.0);
            pn.set_num("point", k as f32 + 1.0);
        }
    }
}

/// The points in a row, and everything about the chosen one.
fn strip(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    card(pn, x, y, w, h, "");
    let pick = pn.num("point") as usize;
    for k in 0..POINTS {
        let (cx, cy) = (x + 26.0 + k as f32 * 31.0, y + h / 2.0);
        let r = pn.touch(("chip", k), Rect::from_center_size(pn.at(cx, cy), Vec2::splat(28.0)), Sense::click());
        if r.clicked() {
            pn.set_num("point", if pick == k + 1 { 0.0 } else { k as f32 + 1.0 });
        }
        let on = pn.on(point(k, 0));
        let color = if on { DEEP } else { th.line };
        pn.circle(cx, cy, 11.5, if pick == k + 1 { color } else { shade(color, 0.82) });
        pn.ring(cx, cy, 11.5, if r.hovered() { 2.2 } else { 1.4 }, color);
        pn.text(
            cx,
            cy,
            11.5,
            Al::Mid,
            if pick == k + 1 && on {
                Color32::WHITE
            } else if on {
                th.ink
            } else {
                th.dim
            },
            &format!("{}", k + 1),
        );
    }
    if pick == 0 || pick > POINTS {
        pn.set_num("solo", 0.0);
        pn.text(
            x + 290.0,
            y + h / 2.0 - 7.0,
            11.5,
            Al::Left,
            th.ink,
            "The dark line says where to look harder and where to leave the sound alone.",
        );
        pn.text(
            x + 290.0,
            y + h / 2.0 + 9.0,
            11.0,
            Al::Left,
            th.dim,
            "Double-click the water for a new point, drag it, turn the wheel for its width, double-click it to remove it.",
        );
    } else {
        let k = pick - 1;
        pn.switch_named(point(k, 0), x + 282.0, y + h / 2.0, "On");
        pn.pick_bare(point(k, 1), x + 346.0, y + h / 2.0 - 11.0, 104.0);
        pn.slider(point(k, 2), x + 468.0, y + 21.0, 122.0);
        pn.slider(point(k, 3), x + 606.0, y + 21.0, 108.0);
        pn.slider(point(k, 4), x + 730.0, y + 21.0, 100.0);
        pn.pick_bare(point(k, 5), x + 846.0, y + h / 2.0 - 11.0, 92.0);
        let on = pn.num("solo") > 0.5;
        if pn.button("Hear", x + 946.0, y + h / 2.0 - 11.0, 46.0, 22.0, on) {
            pn.set_num("solo", !on as u8 as f32);
        }
    }
    // The sound forgets this if the window is gone.
    let solo = if pn.num("solo") > 0.5 { pick as f32 } else { 0.0 };
    pn.shared.probe[AT_SOLO].set(solo);
    pn.shared.probe[AT_SOLO + 1].set(1.0);
}

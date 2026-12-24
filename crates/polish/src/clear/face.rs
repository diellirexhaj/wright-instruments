//! The face of Clearwright: clean water. What is taken away hangs down from the surface, the
//! sound rises from the ground like mist, and the line between them says where to look.

use super::P::*;
use super::*;
use crate::parts;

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
    let th = pn.th;
    let pool = Pool { x: 18.0, y: 14.0, w: 1004.0, h: 322.0 };
    display(pn, &pool);
    strip(pn, 18.0, 344.0, 1004.0, 48.0);

    card(pn, 18.0, 402.0, 330.0, 194.0, "What it finds");
    pn.knob(SHARP, 62.0, 462.0, 23.0);
    pn.knob(SELECT, 142.0, 462.0, 23.0);
    pn.knob(ATTACK, 222.0, 462.0, 23.0);
    pn.knob(RELEASE, 302.0, 462.0, 23.0);
    pn.line((36.0, 514.0), (330.0, 514.0), 1.0, th.line);
    pn.text(183.0, 529.0, 10.5, Al::Mid, th.dim, "Less for the lows, more for the highs, or the other way round");
    for (k, p) in [TILT_SHARP, TILT_ATTACK, TILT_RELEASE].into_iter().enumerate() {
        pn.slider(p, 36.0 + k as f32 * 102.0, 562.0, 88.0);
    }

    // The big one.
    card(pn, 358.0, 402.0, 324.0, 194.0, "");
    big(pn, DEPTH, 444.0, 490.0, 58.0);
    pn.choice(MODE, 536.0, 420.0, 128.0, 24.0);
    let soft = pn.pick_of(MODE) == 0;
    pn.text(537.0, 458.0, 10.5, Al::Left, th.dim, if soft { "Judges by the sound" } else { "Judges by the level," });
    pn.text(537.0, 471.0, 10.5, Al::Left, th.dim, if soft { "around each frequency" } else { "stronger and quicker" });
    pn.slider(MAX, 537.0, 502.0, 126.0);
    let deepest = pn.falling("deepest", pn.probe(AT_LEVELS));
    pn.text(537.0, 536.0, 10.5, Al::Left, th.dim, "Now");
    pn.title(663.0, 551.0, 24.0, Al::Right, DEEP, &format!("{:.1} dB", -deepest).replace("-0.0", "0.0"));
    pn.fill(537.0, 570.0, 126.0, 5.0, 2.5, clear(WATER, 0.25));
    pn.fill(537.0, 570.0, 126.0 * (deepest / pn.v(MAX)).clamp(0.0, 1.0), 5.0, 2.5, DEEP);

    card(pn, 692.0, 402.0, 330.0, 194.0, "");
    pn.title(706.0, 419.0, 13.0, Al::Left, th.accent, "Stereo");
    pn.pick_bare(PLACE, 706.0, 431.0, 142.0);
    pn.slider(LINK, 706.0, 470.0, 142.0);
    pn.slider(FOCUS, 706.0, 498.0, 142.0);
    pn.title(866.0, 419.0, 13.0, Al::Left, th.accent, "Output");
    pn.pick_bare(LISTEN, 866.0, 431.0, 142.0);
    pn.slider(MIX, 866.0, 470.0, 142.0);
    pn.slider(TRIM, 866.0, 498.0, 142.0);
    pn.line((706.0, 519.0), (1008.0, 519.0), 1.0, th.line);
    parts::way_buttons(pn, 0, 705.0, 526.0, 160.0, 21.0);
    pn.choice(QUALITY, 872.0, 526.0, 138.0, 21.0);
    pn.switch(SIDE, 706.0, 580.0);
    let there = pn.probe(AT_LEVELS + 1) > 0.5;
    pn.circle(1003.0, 580.0, 4.0, if there { rgb(0x3aa17e) } else { th.line });
    pn.text(992.0, 580.0, 10.5, Al::Right, th.dim, if there { "Side input is connected" } else { "No side input" });
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    draw::shadow(&pn.p, pn.rect(x, y + 3.0, w, h), 14.0, 7.0, clear(rgb(0x5b7c99), 0.35));
    pn.fill(x, y, w, h, 14.0, pn.th.panel);
    if !name.is_empty() {
        pn.title(x + 14.0, y + 17.0, 13.0, Al::Left, pn.th.accent, name);
    }
}

/// A drop of water that fills up.
fn big(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let th = pn.th;
    let i = p as usize;
    let n = pn.norm(i);
    pn.glow(x, y + 6.0, r * 1.45, clear(rgb(0x5b7c99), 0.35));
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
    pn.ring(x, y, inside, 1.2, clear(DEEP, 0.35));
    draw::arc(&pn.p, pn.at(x, y), r * 0.92, 0.375, 1.125, 5.0, clear(WATER, 0.25));
    draw::arc(&pn.p, pn.at(x, y), r * 0.92, 0.375, 0.375 + 0.75 * n.max(0.004), 5.0, DEEP);
    parts::turn(pn, i, x, y, r);
    let ink = if n > 0.62 { Color32::WHITE } else { th.ink };
    pn.title(x, y - 2.0, 27.0, Al::Mid, ink, &format!("{:.0}", pn.v(i) * 100.0));
    pn.text(x, y + 19.0, 11.0, Al::Mid, ink, pn.defs[i].name);
}

fn display(pn: &mut Panel, q: &Pool) {
    let th = pn.th;
    draw::shadow(&pn.p, pn.rect(q.x, q.y + 3.0, q.w, q.h), 6.0, 8.0, clear(rgb(0x5b7c99), 0.4));
    pn.grad(q.x, q.y, q.w, q.h, 6.0, rgb(0xffffff), rgb(0xf0f6fa));
    pn.freq_grid(q.x, q.y + 4.0, q.w, q.h - 6.0);
    let clip = pn.p.clone();
    pn.p = pn.p.with_clip_rect(pn.rect(q.x, q.y, q.w, q.h));
    // The sound, tilted so that music looks level.
    let ground = q.y + q.h - 16.0;
    let sound: Vec<_> = (0..SHOWN)
        .map(|k| {
            let f = crate::spectral::place_hz(k, SHOWN);
            let db = pn.probe(AT_SOUND + k);
            // The tilt would lift the silence of the highest notes.
            let t = ((db + 3.0 * (f / 1000.0).log2() + 80.0) / 76.0).clamp(0.0, 1.0) * wright_dsp::span(db, -100.0, -84.0, 0.0, 1.0);
            pn.at(q.x + q.w * k as f32 / (SHOWN - 1) as f32, ground - t * q.h * 0.72)
        })
        .collect();
    draw::under(&pn.p, &sound, pn.at(0.0, ground).y, clear(rgb(0x8fa9bd), 0.42), clear(rgb(0x8fa9bd), 0.05));
    // What is taken away.
    let full = pn.v(MAX).max(6.0);
    let linked = pn.v(LINK) >= 0.999;
    for c in (0..if linked { 1 } else { 2 }).rev() {
        let color = if c == 0 { WATER } else { CORAL };
        let hang = |from: usize| -> Vec<(f32, f32)> {
            (0..SHOWN)
                .map(|k| {
                    (
                        q.x + q.w * k as f32 / (SHOWN - 1) as f32,
                        q.y + 1.0 + (pn.probe(from + c * SHOWN + k) / full).clamp(0.0, 1.0).powf(0.8) * q.h * 0.52,
                    )
                })
                .collect()
        };
        let held: Vec<_> = hang(AT_HELD).iter().map(|c| pn.at(c.0, c.1)).collect();
        draw::under(&pn.p, &held, pn.at(0.0, q.y).y, clear(color, 0.34), clear(color, 0.12));
        let cut = hang(AT_CUT);
        let there: Vec<_> = cut.iter().map(|c| pn.at(c.0, c.1)).collect();
        draw::under(&pn.p, &there, pn.at(0.0, q.y).y, clear(if c == 0 { DEEP } else { CORAL }, 0.62), clear(color, 0.22));
        pn.path(&cut, 1.6, if c == 0 { DEEP } else { CORAL });
    }
    for db in [6.0, 12.0, 24.0] {
        if db <= full {
            let y = q.y + 2.0 + (db / full).powf(0.8) * q.h * 0.52;
            pn.text(q.x + q.w - 8.0, y, 9.0, Al::Right, clear(th.dim, 0.7), &format!("-{db:.0}"));
        }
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
        pn.path(&path, 2.2, if c == 0 { th.ink } else { clear(CORAL, 0.9) });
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
    pn.frame(q.x, q.y, q.w, q.h, 6.0, 1.0, th.line);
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
        pn.glow(x, y + 2.0, big * 1.7, clear(rgb(0x456480), 0.45));
        pn.circle(x, y, big, if pick == k + 1 { color } else { Color32::WHITE });
        pn.ring(x, y, big, 2.0, color);
        pn.text(x, y, 11.0, Al::Mid, if pick == k + 1 { Color32::WHITE } else { th.ink }, &format!("{}", k + 1));
    }
    if let Some(at) = back.hover_pos().filter(|_| !over) {
        let at = at - pn.origin;
        let f = 20.0 * 1000f32.powf(((at.x - q.x) / q.w).clamp(0.0, 1.0));
        pn.text(
            q.x + 12.0,
            q.y + q.h - 26.0,
            10.5,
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

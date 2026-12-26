//! The face of Windwright: a summer morning in curved lines, reeds that bend in the breath, and the
//! instrument in the middle with its keys moving. The winds of the world are in `pipes`, the list
//! of all instruments in `cabinet`.

mod cabinet;
mod pipes;

use super::P::*;
use super::kinds::{CLARINET_G, KINDS, NAMES, TARAGOT};
use super::play::TONGUES;
use super::{LIGHTS, WAVE, WAVE_POINTS};
use crate::player::switch_base;
use wright_core::face::*;

const GOLD: Color32 = rgb(0xc98a2b);
const DEEP: Color32 = rgb(0x1d3a44);
const SIGNS: [&str; 12] = ["touch", "short", "soft", "firm", "breath", "slap", "flutter", "repeat", "growl", "over", "ending", "trill"];

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    picture(pn, 16.0, 14.0, 690.0, 324.0);
    let (x, w) = (722.0, 422.0);
    for (k, name) in ["Breath", "Fingers", "Tube", "Room"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, x + k as f32 * 106.0, 14.0, 102.0, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    pn.group(x, 48.0, w, 290.0, "");
    match pn.num("tab") as usize {
        0 => breath(pn, x, 48.0, w),
        1 => fingers(pn, x, 48.0, w),
        2 => tube_page(pn, x, 48.0, w),
        _ => room(pn, x, 48.0, w),
    }

    // Tonguing in a row, each as a leaf.
    pn.group(16.0, 350.0, 690.0, 66.0, "");
    let now = pn.probe(4) as usize;
    let step = 674.0 / TONGUES.len() as f32;
    for (k, name) in TONGUES.iter().enumerate() {
        let bx = 24.0 + k as f32 * step;
        let on = pn.pick_of(TONGUE) == k;
        let hit = pn.touch(("tongue", k), pn.rect(bx, 356.0, step - 4.0, 54.0), Sense::click());
        if hit.clicked() {
            pn.set(TONGUE, k as f32);
        }
        if on || hit.hovered() {
            pn.fill(bx, 356.0, step - 4.0, 54.0, 14.0, if on { th.accent } else { clear(th.accent, 0.14) });
        } else if now == k {
            pn.frame(bx, 356.0, step - 4.0, 54.0, 14.0, 1.2, th.accent);
        }
        let ink = if on { rgb(0xffffff) } else { th.ink };
        shape_of(pn, k, bx + (step - 4.0) / 2.0, 375.0, ink);
        pn.write(Face::Sans, bx + (step - 4.0) / 2.0, 399.0, 11.0, Al::Mid, ink, name);
    }
    pn.group(722.0, 350.0, 422.0, 152.0, "Expression");
    pn.pick(FROM_, 738.0, 396.0, 124.0);
    pn.pick(VOICES_, 874.0, 396.0, 124.0);
    pn.pick(PEDAL, 1010.0, 396.0, 120.0);
    pn.knobs(&[DYNAMICS as usize, RANGE as usize, FEELING as usize, WHEEL as usize, LEVEL as usize], 770.0, 454.0, 19.0, 81.0);

    pn.group(16.0, 426.0, 690.0, 76.0, "");
    pn.pick(KIND, 32.0, 460.0, 176.0);
    pn.pick(SWITCH, 224.0, 460.0, 124.0);
    if !KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)].drones.is_empty() {
        pn.knobs(&[PLAYERS as usize, DRONES as usize, DRONE_KEY as usize], 392.0, 456.0, 17.0, 70.0);
    } else {
        pn.knob(PLAYERS, 392.0, 456.0, 17.0);
        for q in 0..pn.v(PLAYERS) as usize {
            let level = (0..24).filter(|p| pn.probe(LIGHTS + p) > 0.0).nth(q).map_or(0.0, |p| pn.probe(LIGHTS + p));
            let px = 446.0 + q as f32 * 22.0;
            pn.circle(px, 458.0, 7.0, between(th.line, GOLD, (level * 2.0).min(1.0)));
            if level > 0.01 {
                pn.glow(px, 458.0, 20.0, clear(GOLD, 0.7 * level));
            }
        }
    }
    // A round of the sound as it is now.
    let (gx, gy, gw, gh) = (590.0, 434.0, 106.0, 60.0);
    pn.glass(gx, gy, gw, gh);
    let top = (0..WAVE_POINTS).fold(0.02f32, |a, k| a.max(pn.probe(WAVE + k).abs()));
    pn.plot(gx + 4.0, gy + 5.0, gw - 8.0, gh - 10.0, WAVE_POINTS, th.accent, false, |k| 0.5 + 0.46 * pn.probe(WAVE + k) / top);

    keys(pn, 16.0, 516.0, 1128.0, 120.0);
    cabinet::show(pn, 16.0, 14.0, 690.0, 324.0);
}

fn keys(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let (low, high) = (21u8, 108u8);
    pn.keys(x, y + 6.0, w, h - 6.0, low, high);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let white = |k: u8| (low..k).filter(|j| !black(*j)).count() as f32;
    let step = w / white(high + 1);
    let middle = |k: u8| x + white(k) * step + if black(k) { 0.0 } else { step / 2.0 };
    if let Some(base) = switch_base(pn.pick_of(SWITCH)) {
        let now = pn.probe(4) as usize;
        for (k, name) in SIGNS.iter().enumerate() {
            let key = base + k as u8;
            if key < low || key > high {
                continue;
            }
            let on = k < 8 && [0, 3, 1, 2, 4, 5, 6, 7][k] == now;
            pn.circle(middle(key), y + 13.0, 4.5, if on { GOLD } else { rgb(0x4f9a98) });
            if on {
                pn.write(Face::Sans, middle(key), y - 3.0, 10.0, Al::Mid, GOLD, name);
            }
        }
    }
    let k = &KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)];
    let (a, b) = (middle(k.low.max(low)) - step * 0.4, middle(k.top.min(high)) + step * 0.4);
    pn.fill(a, y + 1.0, b - a, 3.0, 1.5, clear(pn.th.accent, 0.85));
}

/// How a tone begins and ends, as a small curve.
fn shape_of(pn: &Panel, k: usize, x: f32, y: f32, c: Color32) {
    let f = |t: f32| -> f32 {
        match k {
            0 => (t * 7.0).min(1.0) * (0.75 + 0.25 * (t * 9.0).sin()),
            1 => (t * 4.0).min(1.0) * (1.0 - ((t - 0.8) * 5.0).max(0.0)),
            2 => {
                if t < 0.06 {
                    t / 0.06
                } else {
                    0.62 + 0.38 * (-(t - 0.06) * 9.0).exp()
                }
            }
            3 => {
                if t < 0.05 {
                    t / 0.05
                } else if t < 0.35 {
                    1.0
                } else {
                    (1.0 - (t - 0.35) * 9.0).max(0.0)
                }
            }
            4 => t.powf(0.8) * (1.0 - ((t - 0.85) * 6.0).max(0.0)),
            5 => {
                if t < 0.03 {
                    t / 0.03
                } else {
                    (-(t - 0.03) * 7.0).exp()
                }
            }
            6 => 0.55 + 0.45 * (t * 60.0).sin(),
            7 => {
                if (t * 4.0).fract() < 0.6 {
                    0.95
                } else {
                    0.05
                }
            }
            _ => 0.35 + 0.25 * ((t * 91.0).sin() * (t * 57.0).cos()),
        }
    };
    let p: Vec<_> = (0..=48)
        .map(|j| {
            let t = j as f32 / 48.0;
            (x - 21.0 + 42.0 * t, y + 9.0 - 18.0 * f(t))
        })
        .collect();
    pn.path(&p, 1.8, c);
}

/// One long curved line as this style loves them: from a stem to a whip.
fn whip(pn: &Panel, x: f32, y: f32, long: f32, lean: f32, curl: f32, width: f32, c: Color32) -> (f32, f32) {
    let mut p = Vec::with_capacity(33);
    let (mut px, mut py, mut a) = (x, y, -std::f32::consts::FRAC_PI_2);
    for k in 0..=32 {
        p.push((px, py));
        let t = k as f32 / 32.0;
        a += lean * 0.05 + curl * 0.02 * t * t * 4.0;
        px += a.cos() * long / 32.0;
        py += a.sin() * long / 32.0;
    }
    for k in 0..32 {
        let t = k as f32 / 32.0;
        pn.line(p[k], p[k + 1], width * (1.0 - 0.75 * t) + 0.5, c);
    }
    (px, py)
}

fn picture(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let time = pn.time as f32;
    let press = pn.probe(6).clamp(0.0, 1.5) * if pn.probe(2) > 0.0003 { 1.0 } else { 0.0 };
    let e = pn.probe(3).clamp(0.0, 1.0) * press.min(1.0);
    // Sky over water.
    draw::down(&pn.p, pn.rect(x, y, w, h * 0.68), rgb(0x8cc5c0), rgb(0xf6e3b4));
    draw::down(&pn.p, pn.rect(x, y + h * 0.68, w, h * 0.32), rgb(0x7fb9b0), rgb(0x2f6f74));
    let (sx, sy) = (x + w * 0.5, y + h * 0.60);
    for k in (0..7).rev() {
        let r = 46.0 + 24.0 * k as f32 + 9.0 * e * (time * 2.0 + k as f32).sin();
        half_disc(pn, sx, y + h * 0.68, sy, r, clear(rgb(0xfff3cf), 0.13 + 0.03 * (6 - k) as f32));
    }
    half_disc(pn, sx, y + h * 0.68, sy, 44.0, rgb(0xffd98a));
    for k in 0..9 {
        let ly = y + h * 0.71 + k as f32 * 9.0;
        let wide = 70.0 + 26.0 * k as f32;
        let p: Vec<_> = (0..=20)
            .map(|j| {
                let t = j as f32 / 20.0 * 2.0 - 1.0;
                (sx + t * wide, ly + (t * 7.0 + k as f32 * 1.7 + time * 0.8).sin() * 1.6)
            })
            .collect();
        pn.path(&p, 1.3, clear(rgb(0xffefc4), 0.42 - 0.035 * k as f32));
    }
    // Reeds on both sides bend in the breath.
    for k in 0..16 {
        let left = k < 8;
        let j = (k % 8) as f32;
        let px = if left { x + 14.0 + j * 15.0 } else { x + w - 14.0 - j * 15.0 };
        let sway = 0.05 * (time * 0.9 + j).sin() + 0.55 * e * (0.8 + 0.2 * (time * 5.0 + j).sin());
        let long = 150.0 + 74.0 * ((j * 2.7).sin() * 0.5 + 0.5);
        let c = [rgb(0x2b6b5c), rgb(0x3f8268), rgb(0x235a5a)][k % 3];
        let tip = whip(pn, px, y + h - 3.0, long, if left { 0.25 + sway } else { -0.25 + sway }, if left { 1.5 } else { -1.5 }, 4.2, c);
        if k % 2 == 0 {
            pn.shape(&[(tip.0 - 3.5, tip.1), (tip.0, tip.1 - 15.0), (tip.0 + 3.5, tip.1), (tip.0, tip.1 + 13.0)], rgb(0x7a4a20));
        }
    }
    // The air on its way.
    if press > 0.01 {
        for k in 0..5 {
            let a = (press * 0.6).min(0.8) * (0.9 - 0.13 * k as f32);
            let p: Vec<_> = (0..=40)
                .map(|j| {
                    let t = j as f32 / 40.0;
                    let s = time * 1.6 + k as f32 * 1.3;
                    (
                        x + 60.0 + t * (w - 120.0),
                        y + 66.0 + k as f32 * 13.0 + (t * 6.0 - s).sin() * (6.0 + 12.0 * t) + (t * 13.0 - s * 1.7).sin() * 3.0 * t,
                    )
                })
                .collect();
            pn.path(&p, 1.5 + 1.2 * e, clear(rgb(0xffffff), a * 0.55));
        }
    }
    let kind = pn.pick_of(KIND).min(KINDS.len() - 1);
    instrument(pn, kind, x, y, w, h);
    // Frame with two corners that grow into flowers.
    for (r, c) in [(0.0, DEEP), (4.0, GOLD)] {
        pn.frame(x + r, y + r, w - 2.0 * r, h - 2.0 * r, 14.0 - r, if r == 0.0 { 4.0 } else { 1.3 }, c);
    }
    for s in [-1.0f32, 1.0] {
        let cx = if s < 0.0 { x + 10.0 } else { x + w - 10.0 };
        for k in 0..3 {
            let r = 17.0 + 13.0 * k as f32;
            let p: Vec<_> = (0..=14)
                .map(|j| {
                    let a = j as f32 / 14.0 * std::f32::consts::FRAC_PI_2;
                    (cx - s * r * a.sin() * 1.5, y + 10.0 + r * a.cos())
                })
                .collect();
            pn.path(&p, 1.8, clear(GOLD, 0.9 - 0.2 * k as f32));
        }
        pn.circle(cx - s * 13.0, y + 23.0, 4.5, rgb(0xf6e3b4));
        pn.circle(cx - s * 13.0, y + 23.0, 2.2, rgb(0xd8694a));
    }
    pn.title(x + w * 0.5, y + 27.0, 22.0, Al::Mid, DEEP, "Windwright");
    pn.title(x + w * 0.5, y + h - 20.0, 15.0, Al::Mid, rgb(0xfdf4d8), NAMES[kind]);
}

fn half_disc(pn: &Panel, x: f32, floor: f32, y: f32, r: f32, c: Color32) {
    let p: Vec<_> = (0..=40)
        .map(|k| {
            let a = std::f32::consts::PI * k as f32 / 40.0;
            (x + r * a.cos(), (y - r * a.sin()).min(floor))
        })
        .collect();
    pn.shape(&p, c);
}

/// Share of the holes that are covered for the key that sounds.
fn covered(pn: &Panel, kind: usize) -> f32 {
    if pn.probe(2) < 0.0003 {
        return 0.0;
    }
    let up = (pn.probe(5) - KINDS[kind].low as f32).max(0.0);
    1.0 - (up % 12.0) / 12.0
}

fn instrument(pn: &mut Panel, kind: usize, x: f32, y: f32, w: f32, h: f32) {
    let cy = y + h * 0.47;
    let (x0, x1) = (x + 96.0, x + w - 96.0);
    let shut = covered(pn, kind);
    let field = pn.rect(x, y, w, h);
    if pipes::show(pn, kind, field, shut) {
        return;
    }
    let silver = [rgb(0xf4f7f8), rgb(0x8f9ca3)];
    let black = [rgb(0x4a4d55), rgb(0x0d0e12)];
    let gold = [rgb(0xffe6a0), rgb(0x9a6414)];
    let wood = [rgb(0xe0a765), rgb(0x7a4417)];
    match kind {
        0 | 2 => tube(pn, x0 - 10.0, x1 + 10.0, cy, &[(0.0, 8.0), (1.0, 8.0)], silver, silver, 14, shut, 1),
        20 => {
            tube(pn, x0 + 6.0, x1 + 12.0, cy + 8.0, &[(0.0, 9.5), (1.0, 9.5)], silver, silver, 15, shut, 0);
            bend(pn, &[(x0 + 8.0, cy + 8.0), (x0 - 32.0, cy + 8.0), (x0 - 32.0, cy - 21.0), (x0 + 8.0, cy - 21.0)], 9.0, 9.0, silver);
            bend(pn, &[(x0 + 6.0, cy - 21.0), (x0 + 50.0, cy - 21.0), (x0 + 100.0, cy - 21.0), (x0 + 150.0, cy - 21.0)], 9.0, 9.0, silver);
            pn.fill(x0 + 86.0, cy - 31.0, 34.0, 14.0, 7.0, silver[0]);
            pn.fill(x0 + 95.0, cy - 27.5, 14.0, 6.5, 3.2, rgb(0x182024));
        }
        21 => {
            let red = [rgb(0x9a4526), rgb(0x330c07)];
            tube(pn, x0 - 6.0, x1 + 6.0, cy + 22.0, &[(0.0, 17.0), (1.0, 14.0)], red, silver, 14, shut, 0);
            tube(pn, x0 + 26.0, x1 + 6.0, cy - 14.0, &[(0.0, 12.0), (1.0, 13.0)], red, silver, 11, shut, 0);
            bend(pn, &[(x1 + 4.0, cy + 22.0), (x1 + 34.0, cy + 20.0), (x1 + 34.0, cy - 12.0), (x1 + 4.0, cy - 14.0)], 12.0, 12.0, silver);
            bend(pn, &[(x0 + 28.0, cy - 14.0), (x0 + 2.0, cy - 16.0), (x0, cy - 52.0), (x0 + 44.0, cy - 60.0)], 4.6, 2.6, silver);
        }
        22 => tube(
            pn,
            x0 + 60.0,
            x1 - 60.0,
            cy,
            &[(0.0, 3.5), (0.12, 9.0), (0.13, 11.5), (0.21, 11.5), (0.22, 9.5), (0.80, 10.5), (0.90, 13.5), (1.0, 26.0)],
            black,
            silver,
            14,
            shut,
            4,
        ),
        1 => tube(pn, x0 + 100.0, x1 - 100.0, cy, &[(0.0, 7.0), (0.3, 7.0), (0.3, 6.5), (1.0, 5.5)], black, silver, 11, shut, 1),
        3 => tube(
            pn,
            x0 + 30.0,
            x1 - 30.0,
            cy,
            &[(0.0, 9.0), (0.06, 13.0), (0.24, 15.0), (0.25, 12.0), (0.85, 9.0), (0.86, 13.0), (1.0, 12.0)],
            wood,
            wood,
            8,
            shut,
            3,
        ),
        4 => tube(pn, x0 + 60.0, x1 - 60.0, cy, &[(0.0, 8.0), (0.16, 8.0), (0.17, 6.5), (1.0, 6.5)], gold, gold, 6, shut, 3),
        9 => tube(
            pn,
            x0 - 10.0,
            x1 + 10.0,
            cy,
            &[(0.0, 4.0), (0.10, 11.0), (0.11, 14.0), (0.20, 14.0), (0.21, 11.5), (0.80, 12.5), (0.90, 16.0), (1.0, 31.0)],
            black,
            silver,
            15,
            shut,
            4,
        ),
        CLARINET_G => tube(
            pn,
            x0 - 28.0,
            x1 + 24.0,
            cy,
            &[
                (0.0, 4.0),
                (0.09, 12.0),
                (0.10, 15.5),
                (0.18, 15.5),
                (0.19, 12.5),
                (0.52, 13.0),
                (0.53, 15.5),
                (0.56, 15.5),
                (0.57, 13.5),
                (0.82, 14.0),
                (0.91, 18.0),
                (1.0, 36.0),
            ],
            [rgb(0x9a5a34), rgb(0x2c120a)],
            gold,
            12,
            shut,
            4,
        ),
        TARAGOT => tube(
            pn,
            x0 + 6.0,
            x1 - 2.0,
            cy,
            &[(0.0, 4.0), (0.09, 9.0), (0.10, 11.5), (0.15, 11.5), (0.16, 9.0), (0.84, 20.0), (0.92, 25.0), (0.98, 38.0), (1.0, 40.0)],
            [rgb(0xb06a3a), rgb(0x3a160a)],
            silver,
            14,
            shut,
            4,
        ),
        10 => {
            tube(pn, x0 + 24.0, x1 - 20.0, cy, &[(0.0, 14.0), (0.92, 15.0), (1.0, 16.0)], black, silver, 17, shut, 0);
            bend(pn, &[(x0 + 26.0, cy), (x0 - 4.0, cy - 2.0), (x0 - 16.0, cy - 26.0), (x0 - 44.0, cy - 34.0)], 6.0, 3.5, silver);
            bend(pn, &[(x1 - 22.0, cy), (x1 + 8.0, cy), (x1 + 22.0, cy - 22.0), (x1 + 20.0, cy - 62.0)], 13.0, 32.0, silver);
        }
        11 => tube(
            pn,
            x0 + 20.0,
            x1 - 20.0,
            cy,
            &[(0.0, 2.0), (0.10, 2.5), (0.11, 6.0), (0.80, 11.0), (0.90, 14.0), (1.0, 24.0)],
            black,
            silver,
            16,
            shut,
            5,
        ),
        12 => tube(
            pn,
            x0,
            x1,
            cy,
            &[(0.0, 2.0), (0.14, 3.0), (0.15, 7.0), (0.84, 12.0), (0.88, 14.0), (0.94, 24.0), (0.98, 22.0), (1.0, 13.0)],
            [rgb(0x7a4a3a), rgb(0x1c0c0a)],
            silver,
            16,
            shut,
            5,
        ),
        13 => {
            tube(
                pn,
                x0 + 10.0,
                x1 + 16.0,
                cy + 10.0,
                &[(0.0, 13.0), (0.30, 13.0), (0.31, 17.0), (0.36, 17.0), (0.37, 12.0), (0.94, 9.0), (0.95, 13.0), (1.0, 14.0)],
                [rgb(0xb8552a), rgb(0x4a130a)],
                silver,
                14,
                shut,
                0,
            );
            tube(pn, x0 + 60.0, x1 - 90.0, cy - 14.0, &[(0.0, 11.0), (1.0, 8.0)], [rgb(0xb8552a), rgb(0x4a130a)], silver, 7, shut, 0);
            bend(pn, &[(x1 - 90.0, cy - 14.0), (x1 - 66.0, cy - 16.0), (x1 - 60.0, cy - 54.0), (x1 - 96.0, cy - 66.0)], 4.0, 2.4, silver);
        }
        14 => tube(
            pn,
            x0 - 6.0,
            x1 + 6.0,
            cy,
            &[(0.0, 4.0), (0.08, 9.0), (0.10, 7.0), (0.85, 17.0), (0.93, 21.0), (1.0, 38.0)],
            gold,
            gold,
            16,
            shut,
            4,
        ),
        15..=17 => sax(pn, x + w * 0.5, cy, 1.0 + 0.09 * (kind - 15) as f32, gold, shut),
        5 => pan(pn, x + w * 0.5, cy, wood),
        8 => ocarina(pn, x + w * 0.5, cy, shut),
        18 => bagpipe(pn, x + w * 0.5, cy, shut),
        _ => tube(
            pn,
            x0 + 60.0,
            x1 - 60.0,
            cy,
            &[(0.0, 11.0), (0.20, 13.0), (0.21, 8.0), (0.24, 14.0), (0.90, 13.0), (1.0, 15.0)],
            [rgb(0xd98a4a), rgb(0x6a2d10)],
            wood,
            8,
            shut,
            6,
        ),
    }
}

/// A straight tube from left to right with light from above. `profile` gives half the width.
#[allow(clippy::too_many_arguments)]
fn tube(
    pn: &Panel,
    x0: f32,
    x1: f32,
    cy: f32,
    profile: &[(f32, f32)],
    body: [Color32; 2],
    metal: [Color32; 2],
    holes: usize,
    shut: f32,
    mouth: usize,
) {
    let long = x1 - x0;
    let half = |t: f32| {
        let k = profile.iter().position(|p| p.0 >= t).unwrap_or(profile.len() - 1).max(1);
        let (a, b) = (profile[k - 1], profile[k]);
        a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0).max(1e-3)).clamp(0.0, 1.0)
    };
    let strips = 130;
    for p in profile.windows(2) {
        let (a, b) = (p[0], p[1]);
        let (xa, xb) = (x0 + long * a.0 + 5.0, x0 + long * b.0 + 5.0);
        pn.shape(&[(xa, cy - a.1 + 13.0), (xb, cy - b.1 + 13.0), (xb, cy + b.1 + 13.0), (xa, cy + a.1 + 13.0)], clear(DEEP, 0.20));
    }
    for k in 0..strips {
        let t = (k as f32 + 0.5) / strips as f32;
        let (hx, hh) = (x0 + long * k as f32 / strips as f32, half(t));
        let sw = long / strips as f32 + 0.5;
        for (a, b, c, d) in [(-1.0, -0.55, 0.35, 0.05), (-0.55, -0.25, 0.05, 0.0), (-0.25, 0.35, 0.0, 0.62), (0.35, 1.0, 0.62, 1.0)] {
            draw::down(&pn.p, pn.rect(hx, cy + hh * a, sw, hh * (b - a) + 0.4), between(body[0], body[1], c), between(body[0], body[1], d));
        }
    }
    // Rings where parts meet.
    for p in profile.windows(2) {
        if p[1].0 - p[0].0 < 0.02 {
            let r = p[0].1.max(p[1].1) + 1.0;
            pn.grad(x0 + long * p[1].0 - 3.0, cy - r, 6.0, r * 2.0, 1.0, metal[0], metal[1]);
        }
    }
    // Keys or holes, closed from the mouth down.
    let (from, to) = if mouth == 5 || mouth == 4 {
        (0.26, 0.86)
    } else if mouth == 0 {
        (0.10, 0.90)
    } else {
        (0.34, 0.94)
    };
    for j in 0..holes {
        let t = from + (to - from) * j as f32 / (holes - 1).max(1) as f32;
        let hx = x0 + long * t;
        let hh = half(t);
        let on = shut > 0.0 && (j as f32 + 0.5) / (holes as f32) < shut;
        if mouth == 2 || mouth == 3 || mouth == 6 {
            pn.circle(hx, cy - hh * 0.25, 4.6, rgb(0x1a0e08));
            if on {
                pn.glow(hx, cy - hh * 0.25, 13.0, clear(GOLD, 0.8));
                pn.circle(hx, cy - hh * 0.25, 5.8, rgb(0xe9b48e));
            }
        } else {
            let r = if j % 5 == 3 { 5.2 } else { 7.6 };
            let up = if on { 0.0 } else { 3.6 };
            let ky = cy - hh * 0.35 - up;
            pn.fill(hx - 1.0, cy - hh - 3.0, 2.0, hh, 0.5, metal[1]);
            pn.circle(hx + 1.2, ky + 2.0, r + 0.8, clear(rgb(0x000000), 0.38));
            pn.circle(hx, ky, r, metal[1]);
            pn.circle(hx, ky, r - 1.1, between(metal[0], metal[1], if on { 0.45 } else { 0.15 }));
            pn.circle(hx - r * 0.2, ky - r * 0.25, r * 0.42, clear(rgb(0xffffff), if on { 0.25 } else { 0.7 }));
            if on {
                pn.glow(hx, ky, 15.0, clear(GOLD, 0.45));
            }
        }
    }
    if mouth != 2 && mouth != 3 && mouth != 6 {
        // The rod that all keys turn on.
        pn.fill(x0 + long * (from - 0.02), cy - half(0.5) - 3.6, long * (to - from + 0.04), 2.0, 1.0, metal[0]);
        pn.fill(x0 + long * (from - 0.02), cy - half(0.5) - 2.0, long * (to - from + 0.04), 0.9, 0.5, metal[1]);
    }
    match mouth {
        1 => {
            let mx = x0 + long * 0.13;
            pn.fill(mx - 17.0, cy - 11.0, 34.0, 16.0, 8.0, metal[1]);
            pn.fill(mx - 16.0, cy - 11.0, 32.0, 14.0, 7.0, metal[0]);
            pn.fill(mx - 7.0, cy - 7.5, 14.0, 6.5, 3.2, rgb(0x182024));
        }
        2 => pn.fill(x0 + long * 0.10 - 7.0, cy - half(0.1) * 0.75, 14.0, 8.0, 4.0, rgb(0x140b06)),
        3 => {
            let mx = x0 + long * 0.17;
            pn.fill(mx - 5.0, cy - half(0.17) * 0.8, 15.0, 8.5, 1.0, rgb(0x140b06));
            pn.shape(
                &[(mx + 2.0, cy - half(0.17) * 0.8), (mx + 10.0, cy - half(0.17) * 0.8), (mx + 10.0, cy - half(0.17) * 0.8 + 8.0)],
                body[0],
            );
        }
        4 => {
            pn.shape(
                &[(x0 - 2.0, cy + 1.0), (x0 + long * 0.075, cy + half(0.08) * 0.9), (x0 + long * 0.075, cy + half(0.08) * 0.3)],
                rgb(0xe9d9a4),
            );
            pn.fill(x0 + long * 0.055, cy - half(0.06) - 1.0, 13.0, half(0.06) * 2.0 + 2.0, 2.0, metal[1]);
        }
        5 | 6 => pn.shape(
            &[
                (x0 - 13.0, cy - if mouth == 6 { 12.0 } else { 5.0 }),
                (x0 + 5.0, cy - 3.0),
                (x0 + 5.0, cy + 3.0),
                (x0 - 13.0, cy + if mouth == 6 { 12.0 } else { 5.0 }),
            ],
            rgb(0xe6cf8e),
        ),
        _ => {}
    }
}

/// A round tube along a soft curve through four points.
fn bend(pn: &Panel, p: &[(f32, f32); 4], r0: f32, r1: f32, c: [Color32; 2]) {
    let at = |t: f32| {
        let u = 1.0 - t;
        let (a, b, d, e) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        (a * p[0].0 + b * p[1].0 + d * p[2].0 + e * p[3].0, a * p[0].1 + b * p[1].1 + d * p[2].1 + e * p[3].1)
    };
    let n = 70;
    for (off, wide, tone) in [(0.0, 1.0, 1.0f32), (-0.12, 0.80, 0.45), (-0.30, 0.42, 0.0)] {
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let r = r0 + (r1 - r0) * t.powf(3.0);
            let (px, py) = at(t);
            pn.circle(px + off * r * 0.6, py + off * r, r * wide, between(c[0], c[1], tone));
        }
    }
    let (px, py) = at(1.0);
    if r1 > r0 * 1.5 {
        pn.circle(px, py, r1 * 0.82, clear(rgb(0x000000), 0.45));
    }
}

fn sax(pn: &Panel, cx: f32, cy: f32, big: f32, c: [Color32; 2], shut: f32) {
    let s = big;
    let at = |x: f32, y: f32| (cx + x * s, cy + y * s);
    // Neck, body and bow with the bell.
    bend(pn, &[at(-196.0, -30.0), at(-160.0, -46.0), at(-140.0, -34.0), at(-128.0, -26.0)], 5.0, 7.0, c);
    pn.fill(cx - 224.0 * s, cy - 36.0 * s, 40.0 * s, 13.0 * s, 5.0, rgb(0x17181c));
    let n = 90;
    for (off, wide, tone) in [(0.0, 1.0, 1.0f32), (-0.12, 0.80, 0.45), (-0.32, 0.40, 0.0)] {
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let r = (8.0 + 13.0 * t) * s;
            let (px, py) = at(-128.0 + 250.0 * t, -26.0 + 38.0 * t);
            pn.circle(px, py + off * r, r * wide, between(c[0], c[1], tone));
        }
    }
    bend(pn, &[at(122.0, 12.0), at(190.0, 24.0), at(176.0, -56.0), at(82.0, -78.0)], 21.0 * s, 47.0 * s, c);
    for j in 0..13 {
        let t = 0.04 + 0.92 * j as f32 / 12.0;
        let (px, py) = at(-128.0 + 250.0 * t, -26.0 + 38.0 * t);
        let r = (5.5 + 8.0 * t) * s;
        let on = shut > 0.0 && (j as f32 + 0.5) / 13.0 < shut;
        let ky = py - (3.0 + if on { 0.0 } else { 4.5 }) * s;
        pn.circle(px + 1.5, ky + 2.5, r + 0.5, clear(rgb(0x000000), 0.35));
        pn.circle(px, ky, r, c[1]);
        pn.circle(px, ky, r - 1.4, between(c[0], c[1], if on { 0.35 } else { 0.05 }));
        pn.circle(px, ky, r * 0.42, rgb(0xf6f3e8));
        if on {
            pn.glow(px, ky, r * 2.1, clear(rgb(0xffffff), 0.35));
        }
    }
}

fn pan(pn: &Panel, cx: f32, cy: f32, c: [Color32; 2]) {
    let n = 18;
    let key = pn.probe(5);
    let on = pn.probe(2) > 0.0003;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let (px, long) = (cx + (t - 0.5) * 400.0, 172.0 * 0.40f32.powf(t));
        let top = cy - 74.0 + 26.0 * (t - 0.5) * (t - 0.5) * 4.0;
        let lit = on && (((key - 55.0) / 38.0 * (n - 1) as f32).round() as i32) == k as i32;
        pn.fill(px - 8.0, top + 9.0, 21.0, long, 6.0, clear(DEEP, 0.22));
        draw::across(&pn.p, pn.rect(px - 10.5, top, 7.0, long), c[1], c[0]);
        draw::across(&pn.p, pn.rect(px - 3.5, top, 14.0, long), c[0], c[1]);
        pn.fill(px - 7.5, top + 0.5, 15.0, 5.0, 2.5, rgb(0x2a1509));
        if lit {
            pn.glow(px, top, 34.0, rgb(0xffffff));
            pn.fill(px - 10.5, top, 21.0, long, 3.0, clear(rgb(0xfff2b0), 0.45));
        }
    }
    let p: Vec<_> = (0..=20)
        .map(|k| {
            let t = k as f32 / 20.0;
            (cx + (t - 0.5) * 424.0, cy - 30.0 + 14.0 * (t - 0.5) * (t - 0.5) * 4.0)
        })
        .collect();
    pn.path(&p, 11.0, c[1]);
    pn.path(&p, 6.0, c[0]);
}

fn ocarina(pn: &Panel, cx: f32, cy: f32, shut: f32) {
    let glaze = |a: f32| -> Vec<(f32, f32)> {
        (0..48)
            .map(|k| {
                let t = k as f32 / 48.0 * std::f32::consts::TAU;
                (cx + a * 168.0 * t.cos() * (1.0 - 0.10 * t.cos()), cy + 8.0 + a * 66.0 * t.sin() * (1.0 + 0.16 * t.cos()))
            })
            .collect()
    };
    let shadow: Vec<_> = glaze(1.0).iter().map(|p| (p.0 + 6.0, p.1 + 14.0)).collect();
    pn.shape(&shadow, clear(DEEP, 0.25));
    pn.shape(&[(cx + 20.0, cy + 40.0), (cx + 74.0, cy + 34.0), (cx + 66.0, cy + 108.0), (cx + 30.0, cy + 110.0)], rgb(0x1b5f74));
    for k in 0..14 {
        let t = k as f32 / 13.0;
        let p: Vec<_> = glaze(1.0 - 0.75 * t).iter().map(|p| (p.0 - 22.0 * t, p.1 - 20.0 * t)).collect();
        pn.shape(&p, between(rgb(0x145066), rgb(0x67c7cf), t));
    }
    for k in 0..10 {
        let (a, row) = ((k % 5) as f32, k / 5);
        let (px, py) = (cx - 106.0 + a * 46.0 + row as f32 * 12.0, cy - 16.0 + row as f32 * 40.0 - (a - 2.0).powi(2) * -2.0);
        let on = shut > 0.0 && (k as f32 + 0.5) / 10.0 < shut;
        pn.circle(px, py, 6.5, rgb(0x0a2630));
        if on {
            pn.glow(px, py, 17.0, clear(GOLD, 0.9));
            pn.circle(px, py, 8.0, rgb(0xe9b48e));
        }
    }
    pn.ring(cx + 122.0, cy + 6.0, 13.0, 2.0, rgb(0xf3e6bd));
    pn.circle(cx + 122.0, cy + 6.0, 5.0, rgb(0xd8694a));
}

fn bagpipe(pn: &Panel, cx: f32, cy: f32, shut: f32) {
    let dark = [rgb(0x5d4a44), rgb(0x120a08)];
    let ivory = [rgb(0xfff8e4), rgb(0xb9a67a)];
    for (dx, long) in [(-80.0, 150.0), (-30.0, 108.0), (16.0, 104.0)] {
        let a = (cx + dx, cy - 6.0);
        let b = (cx + dx - 0.42 * long, cy - 6.0 - long);
        for (w, c) in [(13.0, dark[1]), (8.0, dark[0])] {
            pn.line(a, b, w, c);
        }
        for t in [0.30, 0.62, 0.97] {
            let (px, py) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            pn.circle(px, py, 9.5, ivory[1]);
            pn.circle(px - 1.0, py - 1.0, 7.5, ivory[0]);
        }
        if pn.v(DRONES) > 0.0 && pn.probe(2) > 0.0003 {
            pn.glow(b.0, b.1, 26.0, clear(rgb(0xffffff), 0.7 * pn.v(DRONES)));
        }
    }
    let swell = 1.0 + 0.03 * (pn.time as f32 * 1.2).sin() * (pn.probe(2) > 0.0003) as u8 as f32;
    let bag = |a: f32| -> Vec<(f32, f32)> {
        (0..48)
            .map(|k| {
                let t = k as f32 / 48.0 * std::f32::consts::TAU;
                (cx - 14.0 + a * 150.0 * swell * t.cos(), cy + 34.0 + a * 52.0 * swell * t.sin() * (1.0 - 0.22 * t.cos()))
            })
            .collect()
    };
    let shadow: Vec<_> = bag(1.0).iter().map(|p| (p.0 + 5.0, p.1 + 13.0)).collect();
    pn.shape(&shadow, clear(DEEP, 0.28));
    for k in 0..10 {
        let t = k as f32 / 9.0;
        let p: Vec<_> = bag(1.0 - 0.8 * t).iter().map(|p| (p.0 - 26.0 * t, p.1 - 15.0 * t)).collect();
        pn.shape(&p, between(rgb(0x10403a), rgb(0x3f8a72), t));
    }
    // Crossed threads of the cloth.
    for k in 0..9 {
        let t = (k as f32 + 0.5) / 9.0 * 2.0 - 1.0;
        let half = (1.0 - t * t).sqrt();
        pn.line(
            (cx - 14.0 + t * 148.0, cy + 34.0 - 50.0 * half * (1.0 - 0.22 * t)),
            (cx - 14.0 + t * 148.0, cy + 34.0 + 50.0 * half * (1.0 - 0.22 * t)),
            if k % 3 == 1 { 3.0 } else { 1.0 },
            clear(rgb(0xd8402f), 0.55),
        );
        pn.line(
            (cx - 14.0 - 146.0 * half, cy + 34.0 + t * 48.0),
            (cx - 14.0 + 146.0 * half, cy + 34.0 + t * 48.0),
            if k % 3 == 1 { 3.0 } else { 1.0 },
            clear(rgb(0xf2c84b), 0.38),
        );
    }
    let (a, b) = ((cx + 128.0, cy + 42.0), (cx + 262.0, cy + 86.0));
    for (w, c) in [(17.0, dark[1]), (10.0, dark[0])] {
        pn.line(a, b, w, c);
    }
    for j in 0..8 {
        let t = 0.16 + 0.76 * j as f32 / 7.0;
        let (px, py) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t - 1.0);
        let on = shut > 0.0 && (j as f32 + 0.5) / 8.0 < shut;
        pn.circle(px, py, 3.4, rgb(0x000000));
        if on {
            pn.glow(px, py, 13.0, clear(GOLD, 0.9));
            pn.circle(px, py, 5.0, rgb(0xe9b48e));
        }
    }
    pn.circle(b.0 + 4.0, b.1 + 2.0, 13.0, ivory[1]);
    pn.circle(b.0 + 3.0, b.1 + 1.0, 10.5, ivory[0]);
    pn.circle(b.0 + 4.0, b.1 + 2.0, 5.0, rgb(0x16100c));
}

fn breath(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let step = (w - 24.0) / 5.0;
    let x0 = x + 12.0 + step / 2.0;
    pn.knobs(&[ATTACK as usize, RELEASE as usize, AIR as usize, INHALE as usize, OVER as usize], x0, y + 50.0, 23.0, step);
    pn.knobs(&[GROWL as usize, FLUTTER as usize], x0, y + 144.0, 23.0, step);
    pn.pick(GROWL_STEP, x + 12.0 + step * 2.0 + 8.0, y + 140.0, step * 2.0 - 10.0);
    pn.knob(REPEAT, x0, y + 236.0, 23.0);
    pn.pick(REPEAT_BEAT, x + 12.0 + step + 8.0, y + 232.0, step * 1.6);
    let th = pn.th;
    pn.text(x + 12.0 + step * 2.9, y + 232.0, 11.0, Al::Left, th.dim, "for \"Repeated\"");
}

fn fingers(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let step = (w - 24.0) / 5.0;
    let x0 = x + 12.0 + step / 2.0;
    pn.knobs(&[VIBRATO as usize, VIB_RATE as usize, VIB_DELAY as usize, VIB_KIND as usize, WILD as usize], x0, y + 46.0, 21.0, step);
    pn.knobs(&[GLIDE as usize, SCOOP as usize, KEYS as usize, TRILL_RATE as usize, END_TIME as usize], x0, y + 138.0, 21.0, step);
    pn.switch(GLIDE_TOUCH, x + 16.0, y + 206.0);
    pn.pick(TRILL, x + 16.0, y + 250.0, 180.0);
    pn.pick(ENDING, x + 212.0, y + 250.0, 190.0);
}

fn tube_page(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 14.0, y + 14.0, w - 28.0, 128.0);
    pn.glass(gx, gy, gw, gh);
    let k = &KINDS[pn.pick_of(KIND).min(KINDS.len() - 1)];
    for (f, name) in [(100.0f32, "100"), (300.0, "300"), (1000.0, "1k"), (3000.0, "3k"), (8000.0, "8k")] {
        let px = gx + 4.0 + (gw - 8.0) * (f / 60.0).ln() / 200f32.ln();
        pn.line((px, gy + 3.0), (px, gy + gh - 3.0), 1.0, clear(th.ink, 0.10));
        pn.text(px + 3.0, gy + gh - 9.0, 9.0, Al::Left, th.dim, name);
    }
    let (size, voice) = (pn.v(SIZE), pn.v(VOICE));
    let bright = 2f32.powf(pn.v(BRIGHT) * 1.5);
    for (j, (gleam, alpha)) in [(k.gleam.0, 0.45), (k.gleam.1, 1.0)].into_iter().enumerate() {
        pn.plot(gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0, 180, clear(if j == 0 { GOLD } else { th.accent }, alpha), j == 1, |i| {
            let f = 60.0 * 200f32.powf(i as f32 / 179.0);
            let mut d = -10.0 * (1.0 + (f / (gleam * bright)).powi(2)).log10() * 2.0;
            for (hz, g, q) in k.formants {
                let u = (f * size / hz - hz / (f * size)) * q * 1.4;
                d += g * voice * (0.6 + 0.6 * j as f32) / (1.0 + u * u);
            }
            0.62 + d / 44.0
        });
    }
    pn.text(gx + 8.0, gy + 11.0, 10.0, Al::Left, th.dim, "colour of the instrument, soft and loud");
    let step = (w - 24.0) / 5.0;
    pn.knobs(&[SIZE as usize, VOICE as usize, BRIGHT as usize, REED as usize, BORE as usize], x + 12.0 + step / 2.0, y + 196.0, 24.0, step);
}

fn room(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let th = pn.th;
    let (gx, gy, gw, gh) = (x + 14.0, y + 14.0, w - 28.0, 150.0);
    // A garden from above: the players around the pond, the listener in front.
    draw::down(&pn.p, pn.rect(gx, gy, gw, gh), rgb(0xcfe2c8), rgb(0xa9cdb4));
    pn.frame(gx, gy, gw, gh, 10.0, 1.6, th.line);
    let (cx, front) = (gx + gw * 0.5, gy + gh - 16.0);
    for k in 0..4 {
        let r = 1.0 - 0.2 * k as f32;
        let p: Vec<_> = (0..36)
            .map(|j| {
                let a = j as f32 / 36.0 * std::f32::consts::TAU;
                (cx + 96.0 * r * a.cos(), gy + gh * 0.52 + 25.0 * r * a.sin())
            })
            .collect();
        pn.shape(&p, between(rgb(0x8cc5c0), rgb(0x5aa3a6), k as f32 / 3.0));
    }
    let hit = pn.touch("garden", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if hit.dragged() {
        let d = hit.drag_delta();
        let (far, wide) = (pn.v(DISTANCE), pn.v(WIDE));
        pn.set_norm(DISTANCE as usize, (far - d.y / 90.0).clamp(0.0, 1.0));
        pn.set_norm(WIDE as usize, (wide + d.x / 150.0).clamp(0.0, 1.0));
    }
    let many = pn.v(PLAYERS) as usize;
    let py = front - 34.0 - 78.0 * pn.v(DISTANCE);
    for q in 0..many {
        let s = if many > 1 { (q as f32 + 0.5) / many as f32 * 2.0 - 1.0 } else { 0.0 };
        let px = cx + s * 170.0 * pn.v(WIDE);
        let level = (0..24).filter(|p| pn.probe(LIGHTS + p) > 0.0).nth(q).map_or(0.0, |p| pn.probe(LIGHTS + p));
        if level > 0.01 {
            pn.glow(px, py, 16.0 + 22.0 * level, clear(rgb(0xffffff), 0.9));
        }
        pn.circle(px + 1.5, py + 3.0, 8.5, clear(DEEP, 0.3));
        pn.circle(px, py, 8.5, between(rgb(0xd8694a), GOLD, (level * 2.0).min(1.0)));
        pn.circle(px - 2.0, py - 2.5, 3.0, clear(rgb(0xffffff), 0.6));
    }
    pn.circle(cx, front, 6.0, DEEP);
    pn.text(cx + 14.0, front, 10.0, Al::Left, DEEP, "you");
    pn.text(gx + 10.0, gy + 12.0, 10.0, Al::Left, clear(DEEP, 0.7), "drag: width and distance");
    let step = (w - 24.0) / 6.0;
    pn.knobs(
        &[WIDE as usize, DISTANCE as usize, ROOM as usize, ROOM_SIZE as usize, TIMING as usize, TUNE as usize],
        x + 12.0 + step / 2.0,
        y + 216.0,
        20.0,
        step,
    );
}

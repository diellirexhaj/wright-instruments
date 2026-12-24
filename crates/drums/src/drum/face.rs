//! The face of Drumwright: the kit as the drummer sees it. Whatever is hit lights up; a click
//! plays a piece and opens it.

use super::P::*;
use super::grooves::{self, GROOVES, ROWS, STEPS};
use super::pieces::*;
use super::{ABOVE, CHANNEL, CHANNELS, FAR, S, T, channel, piece};
use wright_core::face::*;

const NAMES: [&str; PIECES] = [
    "Kick",
    "Snare",
    "Tom 1",
    "Tom 2",
    "Tom 3",
    "Tom 4",
    "Hi-hat",
    "Crash 1",
    "Crash 2",
    "Ride",
    "China",
    "Splash",
    "Cowbell",
    "Tambourine",
];
/// Place on the stage and half the size: x, y, width, height, lean.
const SPOT: [(f32, f32, f32, f32, f32); PIECES] = [
    (404.0, 300.0, 88.0, 88.0, 0.0),
    (262.0, 344.0, 84.0, 38.0, 0.02),
    (322.0, 196.0, 58.0, 31.0, 0.07),
    (470.0, 192.0, 66.0, 35.0, -0.06),
    (560.0, 340.0, 84.0, 38.0, -0.03),
    (684.0, 288.0, 82.0, 37.0, -0.05),
    (118.0, 262.0, 82.0, 22.0, 0.03),
    (188.0, 108.0, 96.0, 25.0, 0.10),
    (596.0, 96.0, 104.0, 27.0, -0.10),
    (660.0, 186.0, 104.0, 28.0, -0.08),
    (712.0, 52.0, 66.0, 19.0, -0.14),
    (392.0, 84.0, 48.0, 13.0, 0.02),
    (396.0, 142.0, 25.0, 13.0, 0.0),
    (44.0, 164.0, 34.0, 24.0, 0.2),
];
/// Drawn from back to front.
const ORDER: [usize; PIECES] = [CHINA, CRASH, CRASH2, SPLASH, KICK, COWBELL, RIDE, TAMBOURINE, 2, 3, HAT, 5, 4, SNARE];
/// Keys that play the middle and the rim of a piece.
const KEYS: [(u8, u8); PIECES] = [
    (36, 36),
    (38, 40),
    (48, 50),
    (47, 45),
    (43, 43),
    (41, 41),
    (42, 46),
    (49, 49),
    (57, 57),
    (53, 51),
    (52, 28),
    (55, 55),
    (56, 56),
    (54, 58),
];
const BRASS: Color32 = rgb(0xd9a441);

pub fn draw(pn: &mut Panel) {
    stage(pn, 14.0, 12.0, 772.0, 424.0);
    side(pn, 798.0, 12.0, 388.0, 424.0);
    let y = 446.0;
    for (k, name) in ["Mixer", "Groove", "Playing", "Room and tape"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, 14.0 + k as f32 * 118.0, y, 114.0, 24.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    let run = pn.pick_of(RUNS);
    let now = grooves::NAMES[pn.pick_of(GROOVE).min(grooves::OWN)];
    let text = if run == 0 { format!("{now} is waiting") } else { format!("{now} · {}", grooves::PARTS[pn.pick_of(PART)].to_lowercase()) };
    pn.text(1036.0, y + 12.0, 11.5, Al::Right, pn.th.dim, &text);
    for (k, name) in ["Stop", "Host", "Play"].iter().enumerate() {
        if pn.button(name, 1044.0 + k as f32 * 48.0, y, 46.0, 24.0, run == k) {
            pn.set(RUNS, k as f32);
        }
    }
    let (y, h) = (476.0, 212.0);
    match pn.num("tab") as usize {
        0 => mixer(pn, 14.0, y, 1172.0, h),
        1 => groove(pn, 14.0, y, 1172.0, h),
        2 => playing(pn, 14.0, y, 1172.0, h),
        _ => room(pn, 14.0, y, 1172.0, h),
    }
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32, lean: f32) -> Vec<(f32, f32)> {
    (0..=44)
        .map(|k| {
            let a = k as f32 / 44.0 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            (cx + x * lean.cos() - y * lean.sin(), cy + x * lean.sin() + y * lean.cos())
        })
        .collect()
}

fn selected(pn: &Panel) -> usize {
    (pn.num("piece") as usize).min(PIECES - 1)
}

/// Colours of the seven shells, light and dark.
fn finish(shell: usize) -> (Color32, Color32) {
    [
        (rgb(0xd98f3d), rgb(0x6d3a12)),
        (rgb(0xe4c48c), rgb(0x8a6636)),
        (rgb(0xa5492c), rgb(0x45150c)),
        (rgb(0xb98a55), rgb(0x523519)),
        (rgb(0xc9d2d8), rgb(0x59646c)),
        (rgb(0xe6c25e), rgb(0x7a5517)),
        (rgb(0x3cc0c4), rgb(0x0f5560)),
    ][shell.min(6)]
}

fn skin(head: usize) -> (Color32, Color32) {
    [
        (rgb(0xd9dfdc), rgb(0xa3b1b2)),
        (rgb(0xfaf6ea), rgb(0xd8d1be)),
        (rgb(0xc4cfd0), rgb(0x8da0a4)),
        (rgb(0xf0e9d6), rgb(0xc6bda4)),
        (rgb(0xe6e5dd), rgb(0xb8b8b0)),
        (rgb(0x9fb7c6), rgb(0x64808f)),
        (rgb(0xead3a6), rgb(0xb8955f)),
    ][head.min(6)]
}

fn stage(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    // Wall, curtain and floor.
    pn.grad(x, y, w, h, 6.0, rgb(0x173a44), rgb(0x0b1a20));
    let clip = pn.p.clone();
    pn.p = clip.with_clip_rect(pn.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0));
    for k in 0..27 {
        let fx = x + k as f32 * 29.0 - 4.0;
        draw::corners(&pn.p, pn.rect(fx, y, 15.0, h * 0.66), [rgb(0x1f4c57), rgb(0x12313a), rgb(0x133640), rgb(0x0b2027)]);
        draw::corners(&pn.p, pn.rect(fx + 15.0, y, 14.0, h * 0.66), [rgb(0x12313a), rgb(0x1f4c57), rgb(0x0b2027), rgb(0x133640)]);
    }
    let fy = y + h * 0.64;
    draw::down(&pn.p, pn.rect(x, fy, w, h * 0.36), rgb(0x3a2a20), rgb(0x1c130e));
    for k in 0..9 {
        let t = k as f32 / 9.0;
        pn.line((x, fy + h * 0.36 * t * t), (x + w, fy + h * 0.36 * t * t), 1.0, clear(Color32::BLACK, 0.28));
    }
    // A rug, in perspective.
    let rug = |a: f32, b: f32| (x + w * (0.5 + (a - 0.5) * (0.78 + 0.30 * b)), fy + 10.0 + (h * 0.36 - 6.0) * b);
    let band = |pn: &Panel, i: f32, c: Color32| {
        pn.shape(&[rug(i, i * 0.9), rug(1.0 - i, i * 0.9), rug(1.0 - i, 1.0 - i * 0.9), rug(i, 1.0 - i * 0.9)], c)
    };
    for (i, c) in [
        (0.0, rgb(0x20404a)),
        (0.015, rgb(0xc9b98f)),
        (0.024, rgb(0x7d2a22)),
        (0.07, rgb(0xc9b98f)),
        (0.078, rgb(0x1e3c46)),
        (0.115, rgb(0xb0472f)),
        (0.13, rgb(0x6a211c)),
    ] {
        band(pn, i, c);
    }
    for k in 0..18 {
        let a = 0.045 + 0.91 * k as f32 / 17.0;
        for b in [0.045, 0.955] {
            let c = rug(a, b);
            pn.shape(&[(c.0 - 8.0, c.1), (c.0, c.1 - 3.5), (c.0 + 8.0, c.1), (c.0, c.1 + 3.5)], rgb(0xd7a24a));
        }
    }
    // Light from above.
    for (lx, c) in [(0.24, rgb(0xffd9a0)), (0.72, rgb(0xffb58a))] {
        pn.glow(x + w * lx, y + 6.0, 210.0, clear(c, 0.20));
    }
    // Stands.
    let steel = rgb(0x8d989d);
    for p in [CRASH, CRASH2, RIDE, CHINA, SPLASH, HAT] {
        let s = SPOT[p];
        let foot = match p {
            HAT => (x + 116.0, y + 404.0),
            CRASH => (x + 150.0, y + 330.0),
            CRASH2 => (x + 622.0, y + 300.0),
            RIDE => (x + 700.0, y + 330.0),
            CHINA => (x + 742.0, y + 300.0),
            _ => (x + 398.0, y + 200.0),
        };
        pn.line((x + s.0, y + s.1), foot, 5.0, rgb(0x20282c));
        pn.line((x + s.0 - 0.8, y + s.1), (foot.0 - 0.8, foot.1), 2.4, steel);
        if p == HAT || p == CRASH {
            for d in [-34.0, 30.0] {
                pn.line((foot.0, foot.1 - 34.0), (foot.0 + d, foot.1 + 6.0), 3.0, rgb(0x59656b));
            }
        }
    }
    let chosen = selected(pn);
    for p in ORDER {
        let s = SPOT[p];
        let at = (x + s.0, y + s.1, s.2, s.3, s.4);
        let flash = pn.probe(p).clamp(0.0, 1.0);
        match p {
            KICK => kick(pn, at, flash),
            1..6 => drum(pn, p, at, flash),
            6..12 => cymbal(pn, p, at, flash),
            COWBELL => {
                let (cx, cy) = (at.0, at.1);
                pn.shape(&[(cx - 18.0, cy - 9.0), (cx + 18.0, cy - 9.0), (cx + 26.0, cy + 14.0), (cx - 26.0, cy + 14.0)], rgb(0x15191b));
                pn.shape(&[(cx - 16.0, cy - 8.0), (cx + 16.0, cy - 8.0), (cx + 21.0, cy + 4.0), (cx - 21.0, cy + 4.0)], rgb(0x343b3f));
                pn.fill(cx - 25.0, cy + 9.0, 50.0, 5.0, 2.0, between(rgb(0x596267), th.accent, flash));
                pn.glow(cx, cy + 10.0, 44.0, clear(th.accent, 0.6 * flash));
            }
            _ => {
                pn.path(&oval(at.0, at.1, at.2, at.3, at.4), 9.0, rgb(0x2c1a10));
                pn.path(&oval(at.0, at.1 - 1.0, at.2, at.3, at.4), 6.0, between(rgb(0xb9803f), th.accent, flash * 0.8));
                for k in 0..7 {
                    let a = (k as f32 / 7.0 + 0.04) * std::f32::consts::TAU;
                    let q = (at.0 + at.2 * a.cos(), at.1 + at.3 * a.sin());
                    pn.circle(q.0, q.1, 4.6, rgb(0x5d430f));
                    pn.circle(q.0, q.1 - 0.7, 3.4, between(rgb(0xf0cf72), Color32::WHITE, flash));
                }
            }
        }
    }
    let s = SPOT[chosen];
    let low = if (1..6).contains(&chosen) { s.3 + 40.0 } else { s.3 + 10.0 };
    let name = NAMES[chosen];
    let nw = name.len() as f32 * 7.4 + 16.0;
    let (nx, ny) = ((x + s.0).clamp(x + nw / 2.0 + 4.0, x + w - nw / 2.0 - 4.0), (y + s.1 + low).min(y + h - 14.0));
    pn.fill(nx - nw / 2.0, ny - 9.0, nw, 18.0, 9.0, th.accent);
    pn.text(nx, ny, 11.5, Al::Mid, rgb(0x1b0d08), name);
    touch(pn, x, y);
    pn.p = clip;
    pn.frame(x, y, w, h, 6.0, 1.0, th.line);
}

fn touch(pn: &mut Panel, x: f32, y: f32) {
    // The last drawn piece lies on top.
    let r = pn.touch("stage", pn.rect(x, y, 772.0, 424.0), Sense::click_and_drag());
    let down = r.is_pointer_button_down_on();
    let was = pn.num("holding");
    if down && was == 0.0 {
        if let Some(at) = r.interact_pointer_pos() {
            let q = at - pn.origin;
            for p in ORDER.into_iter().rev() {
                let s = SPOT[p];
                let (dx, dy) = ((q.x - x - s.0) / s.2, (q.y - y - s.1) / s.3.max(14.0));
                let d = dx.hypot(dy);
                if d <= 1.08 {
                    let far = if p == RIDE { d < 0.25 } else { d < 0.74 };
                    let key = if far { KEYS[p].0 } else { KEYS[p].1 };
                    let soft = pn.ui.input(|i| i.modifiers.shift);
                    pn.shared.click(key, if soft { 0.45 } else { 0.85 });
                    pn.set_num("holding", key as f32);
                    pn.set_num("piece", p as f32);
                    pn.set_num("strip", [0.0, 1.0, 4.0, 5.0, 6.0, 7.0, 3.0, 10.0, 10.0, 8.0, 10.0, 10.0, 9.0, 9.0][p]);
                    pn.set_num("detail", 0.0);
                    break;
                }
            }
        }
    } else if !down && was > 0.0 {
        pn.shared.click(was as u8, 0.0);
        pn.set_num("holding", 0.0);
    }
}

/// Rings that run outwards on a head that swings.
fn waves(pn: &Panel, (cx, cy, rx, ry, lean): (f32, f32, f32, f32, f32), flash: f32) {
    if flash < 0.02 {
        return;
    }
    let c = pn.th.accent;
    pn.glow(cx, cy, rx * 1.15, clear(c, 0.55 * flash));
    for k in 0..3 {
        let t = ((1.0 - flash) * 1.2 + k as f32 * 0.3).fract();
        pn.path(&oval(cx, cy, rx * t, ry * t, lean), 1.8, clear(c, (1.0 - t) * flash.sqrt()));
    }
}

fn kick(pn: &Panel, at: (f32, f32, f32, f32, f32), flash: f32) {
    let (cx, cy, r, _, _) = at;
    let (light, dark) = finish(pn.pick_of(piece(KICK, T::SHELL)));
    let (top, low) = skin(pn.pick_of(piece(KICK, T::KIND)));
    pn.glow(cx, cy + r * 0.95, r * 1.2, clear(Color32::BLACK, 0.6));
    for (d, foot) in [(-1.0, -1.18), (1.0, 1.18)] {
        pn.line((cx + d * r * 0.8, cy + r * 0.4), (cx + foot * r, cy + r * 1.04), 4.0, rgb(0x78848a));
    }
    draw::disc(&pn.p, pn.at(cx, cy), r + 9.0, |a, _| between(light, dark, 0.5 + 0.5 * (a * std::f32::consts::TAU).sin()));
    draw::disc(&pn.p, pn.at(cx, cy), r + 2.0, |_, _| rgb(0x14181a));
    draw::disc(&pn.p, pn.at(cx, cy), r - 1.0, |a, t| {
        between(between(low, top, 0.5 - 0.5 * (a * std::f32::consts::TAU).sin()), rgb(0x22282a), 0.10 * t)
    });
    if pn.pick_of(piece(KICK, T::KIND)) == 4 {
        pn.circle(cx, cy, r * 0.3, rgb(0x1a1d1e));
    }
    pn.circle(cx, cy, 17.0, rgb(0x2b3235));
    pn.circle(cx, cy, 15.0, rgb(0x3a4347));
    waves(pn, at, flash);
    for k in 0..10 {
        let a = (k as f32 + 0.5) / 10.0 * std::f32::consts::TAU;
        let q = (cx + (r + 4.0) * a.cos(), cy + (r + 4.0) * a.sin());
        pn.circle(q.0, q.1, 4.2, rgb(0x20262a));
        pn.circle(q.0 - 0.6, q.1 - 0.8, 2.8, rgb(0xb9c3c8));
    }
    // Pedal and beater, which moves with the blow.
    let swing = flash.powi(3);
    let head = (cx, cy + 34.0 - 30.0 * swing);
    pn.line((cx, cy + r + 8.0), head, 3.0, rgb(0xaab4b9));
    pn.circle(head.0, head.1, 9.5, rgb(0x5f5145));
    pn.circle(head.0 - 1.5, head.1 - 2.0, 6.5, rgb(0xe8dcc6));
    pn.shape(
        &[(cx - 13.0, cy + r + 3.0), (cx + 13.0, cy + r + 3.0), (cx + 19.0, cy + r + 34.0), (cx - 19.0, cy + r + 34.0)],
        rgb(0x9aa5aa),
    );
    pn.shape(
        &[(cx - 10.0, cy + r + 6.0), (cx + 10.0, cy + r + 6.0), (cx + 15.0, cy + r + 31.0), (cx - 15.0, cy + r + 31.0)],
        rgb(0x2c3438),
    );
}

fn drum(pn: &Panel, p: usize, at: (f32, f32, f32, f32, f32), flash: f32) {
    let (cx, cy, rx, ry, lean) = at;
    let (light, dark) = finish(pn.pick_of(piece(p, T::SHELL)));
    let kind = pn.pick_of(piece(p, T::KIND));
    let (top, low) = skin(kind);
    let size = pn.v(piece(p, T::SIZE)).clamp(0.7, 1.25).powf(0.4);
    let (rx, ry) = (rx * size, ry * size);
    let deep = (if p == SNARE {
        24.0
    } else if p < 4 {
        44.0
    } else {
        78.0
    }) * pn.v(piece(p, T::DEPTH)).clamp(0.5, 1.6).powf(0.7);
    pn.glow(cx, cy + deep + ry * 0.8, rx * 1.1, clear(Color32::BLACK, 0.5));
    if p >= 4 {
        for d in [-0.86, 0.1, 0.84] {
            pn.line((cx + rx * d, cy + deep * 0.5), (cx + rx * d * 1.06, cy + deep + ry + 16.0), 4.5, rgb(0x6c787e));
        }
    }
    // The shell is cut into strips that catch the light differently.
    let n = 26;
    for k in 0..n {
        let edge = |k: usize| -1.0 + 2.0 * k as f32 / n as f32;
        let (a, b) = (edge(k), edge(k + 1));
        let down = |t: f32| ry * (1.0 - t * t).max(0.0).sqrt();
        let m = 0.5 * (a + b);
        let shine = (-(m + 0.45).powi(2) * 9.0).exp() * 0.9 + (-(m - 0.6).powi(2) * 20.0).exp() * 0.35;
        let c = between(dark, light, shine + 0.12);
        let c = if n % 2 == 0 && k % 3 == 0 { shade(c, 0.03) } else { c };
        pn.shape(
            &[
                (cx + a * rx, cy + lean * a * rx),
                (cx + b * rx + 0.6, cy + lean * b * rx),
                (cx + b * rx + 0.6, cy + down(b) + deep + lean * b * rx),
                (cx + a * rx, cy + down(a) + deep + lean * a * rx),
            ],
            c,
        );
    }
    let arc = |dy: f32, grow: f32| -> Vec<(f32, f32)> { oval(cx, cy + dy, rx * grow, ry * grow, lean).into_iter().take(23).collect() };
    pn.path(&arc(deep, 1.015), 6.0, rgb(0x2a3236));
    pn.path(&arc(deep - 1.0, 1.015), 3.0, rgb(0xc4ced3));
    for k in 0..5 {
        let a = (0.10 + 0.2 * k as f32) * std::f32::consts::PI;
        let (lx, ly) = (cx + rx * a.cos(), cy + ry * a.sin() + lean * rx * a.cos());
        pn.line((lx, ly + 5.0), (lx, ly + deep), 1.6, rgb(0xdde4e7));
        pn.fill(lx - 3.4, ly + deep * 0.36, 6.8, deep * 0.32, 2.5, rgb(0x5c676d));
        pn.fill(lx - 2.6, ly + deep * 0.36, 3.0, deep * 0.32, 1.5, rgb(0xdfe7ea));
    }
    pn.shape(&oval(cx, cy + 1.5, rx * 1.05, ry * 1.07, lean)[..44], rgb(0x1d2326));
    pn.shape(&oval(cx, cy, rx * 1.035, ry * 1.05, lean)[..44], rgb(0xbfc9ce));
    pn.shape(&oval(cx, cy + 1.0, rx * 0.985, ry * 0.985, lean)[..44], rgb(0x4a5357));
    let steps = 7;
    for k in 0..steps {
        let t = k as f32 / (steps - 1) as f32;
        pn.shape(
            &oval(cx - rx * 0.05 * t, cy - ry * 0.10 * t, rx * (0.96 - 0.30 * t), ry * (0.95 - 0.30 * t), lean)[..44],
            between(low, top, t),
        );
    }
    if kind == 4 {
        pn.shape(&oval(cx, cy, rx * 0.32, ry * 0.32, lean)[..44], rgb(0x22272a));
    }
    if pn.v(piece(p, T::RING)) < 0.35 {
        // Tape and gel on a head that must not ring.
        pn.shape(
            &[
                (cx + rx * 0.45, cy - ry * 0.62),
                (cx + rx * 0.70, cy - ry * 0.45),
                (cx + rx * 0.62, cy - ry * 0.22),
                (cx + rx * 0.37, cy - ry * 0.40),
            ],
            rgb(0x8f9a9b),
        );
    }
    waves(pn, (cx, cy, rx * 0.95, ry * 0.95, lean), flash);
    // Where the stick lands.
    if selected(pn) == p {
        let place = pn.v(piece(p, T::PLACE));
        pn.circle(cx - rx * 0.92 * place * 0.5, cy + ry * 0.92 * place * 0.86, 3.4, pn.th.accent);
    }
}

fn metal(kind: usize) -> (Color32, Color32) {
    [
        (rgb(0xf6d47c), rgb(0xa8741f)),
        (rgb(0xe0b45c), rgb(0x8a5c1c)),
        (rgb(0xb98946), rgb(0x5b3a15)),
        (rgb(0xa98a5a), rgb(0x57452a)),
        (rgb(0xcf9a4a), rgb(0x6b4a1c)),
        (rgb(0xf1c65e), rgb(0x9a6a16)),
    ][kind.min(5)]
}

fn plate(pn: &Panel, (cx, cy, rx, ry, lean): (f32, f32, f32, f32, f32), kind: usize, turned: bool) {
    let (light, dark) = metal(kind);
    pn.shape(&oval(cx, cy + 2.2, rx, ry, lean)[..44], shade(dark, -0.55));
    pn.shape(&oval(cx, cy, rx, ry, lean)[..44], dark);
    for k in 1..13 {
        let t = 1.0 - k as f32 / 13.5;
        let c = between(dark, light, 0.35 + 0.16 * (k as f32 * 1.7).sin() + 0.02 * k as f32);
        pn.shape(&oval(cx, cy - ry * 0.05 * (1.0 - t), rx * t, ry * t, lean)[..44], c);
    }
    // Light lies on turned metal as two opposite rays.
    let ray = |from: f32, wide: f32, alpha: f32| {
        for k in 0..5 {
            let s = wide * (1.0 - k as f32 / 5.0);
            let e = |a: f32, r: f32| {
                let (x, y) = (rx * r * a.cos(), ry * r * a.sin());
                (cx + x * lean.cos() - y * lean.sin(), cy + x * lean.sin() + y * lean.cos())
            };
            pn.shape(
                &[e(from, 0.16), e(from - s, 0.98), e(from - s * 0.5, 0.985), e(from, 0.985), e(from + s * 0.5, 0.985), e(from + s, 0.98)],
                clear(Color32::WHITE, alpha),
            );
        }
    };
    ray(-1.05, 0.42, 0.085);
    ray(2.1, 0.42, 0.075);
    ray(0.25, 0.20, 0.045);
    if turned {
        for t in [0.92, 0.80, 0.66, 0.52, 0.40] {
            pn.path(&oval(cx, cy, rx * t, ry * t, lean), 0.7, clear(dark, 0.7));
        }
    }
    // The bell.
    let up = ry * 0.30;
    pn.shape(&oval(cx, cy - up * 0.2, rx * 0.22, ry * 0.30, lean)[..44], shade(dark, 0.05));
    pn.shape(&oval(cx - rx * 0.01, cy - up * 0.5, rx * 0.18, ry * 0.26, lean)[..44], between(dark, light, 0.65));
    pn.shape(&oval(cx - rx * 0.03, cy - up * 0.8, rx * 0.09, ry * 0.12, lean)[..44], shade(light, 0.35));
    pn.fill(cx - 2.5, cy - up - 11.0, 5.0, 11.0, 1.5, rgb(0x30383c));
    pn.fill(cx - 5.0, cy - up - 5.0, 10.0, 4.0, 1.5, rgb(0xc9d2d6));
}

fn cymbal(pn: &Panel, p: usize, at: (f32, f32, f32, f32, f32), flash: f32) {
    let (cx, cy, rx, ry, lean) = at;
    let size = pn.v(piece(p, T::SIZE)).clamp(0.7, 1.25).powf(0.5);
    let kind = pn.pick_of(piece(p, T::KIND));
    // It rocks on its stand after a blow.
    let rock = lean + flash * flash * 0.12 * (pn.time as f32 * 21.0).sin();
    let at = (cx, cy, rx * size, ry * size * (1.0 + 0.15 * flash * (pn.time as f32 * 17.0).cos()), rock);
    if p == HAT {
        let gap = 5.0 + 11.0 * pn.probe(60);
        plate(pn, (cx, cy + gap, at.2, at.3, lean), kind, false);
        plate(pn, (cx, cy, at.2, at.3, rock), kind, true);
    } else {
        plate(pn, at, kind, true);
        if p == CHINA {
            pn.path(&oval(cx, cy, at.2 * 0.86, at.3 * 0.86, rock), 2.0, clear(rgb(0x3b270b), 0.8));
        }
    }
    if flash > 0.02 {
        pn.glow(cx, cy, rx * 1.1, clear(pn.th.second, 0.5 * flash));
        pn.path(&oval(cx, cy, at.2, at.3, rock), 2.5, clear(rgb(0xfff0c0), flash));
    }
}

fn note(hz: f32) -> String {
    let k = 69.0 + 12.0 * (hz / 440.0).log2();
    let n = k.round() as i32;
    format!("{hz:.0} Hz, {}{}", wright_core::NOTES[n.rem_euclid(12) as usize], n.div_euclid(12) - 1)
}

/// What belongs to the chosen piece or channel.
fn side(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    for (k, name) in ["Piece", "Channel"].iter().enumerate() {
        if pn.button(name, x + w - 150.0 + k as f32 * 70.0, y + 12.0, 66.0, 22.0, pn.num("detail") as usize == k) {
            pn.set_num("detail", k as f32);
        }
    }
    if pn.num("detail") > 0.5 {
        strip(pn, x, y, w, h);
        return;
    }
    let p = selected(pn);
    pn.title(x + 18.0, y + 28.0, 27.0, Al::Left, th.ink, &NAMES[p].to_uppercase());
    let of = |t: T| piece(p, t);
    // Head or plate from above, with the place of the blow.
    let (cx, cy, r) = (x + 88.0, y + 124.0, 62.0);
    if p < 12 {
        let place = pn.v(of(T::PLACE));
        let resp = pn.touch("aim", pn.rect(cx - r, cy - r, 2.0 * r, 2.0 * r), Sense::click_and_drag());
        if let Some(at) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
            let q = at - pn.origin;
            pn.set(of(T::PLACE), ((q.x - cx).hypot(q.y - cy) / r).clamp(0.0, 1.0));
        }
        let kind = pn.pick_of(of(T::KIND));
        if p < 6 {
            let (top, low) = skin(kind);
            draw::disc(&pn.p, pn.at(cx, cy), r + 6.0, |a, _| {
                shade(rgb(0xb4bec3), 0.3 * (a * std::f32::consts::TAU * 2.0 + 0.7).cos() - 0.05)
            });
            draw::disc(&pn.p, pn.at(cx, cy), r, |a, t| between(low, top, 0.75 - 0.35 * t * (a * std::f32::consts::TAU).sin()));
            if kind == 4 {
                pn.circle(cx, cy, r * 0.3, rgb(0x22272a));
            }
        } else {
            let (light, dark) = metal(kind);
            draw::disc(&pn.p, pn.at(cx, cy), r + 4.0, |a, t| {
                between(dark, light, 0.45 + 0.4 * (a * std::f32::consts::TAU * 2.0 + 0.9).cos() * (0.3 + 0.7 * t))
            });
            for t in [0.95, 0.8, 0.64, 0.48] {
                pn.ring(cx, cy, r * t, 0.8, clear(dark, 0.7));
            }
            draw::disc(&pn.p, pn.at(cx, cy), r * 0.24, |a, _| between(dark, light, 0.7 - 0.3 * (a * std::f32::consts::TAU).sin()));
        }
        let level = pn.probe(p);
        for k in 1..4 {
            pn.ring(cx, cy, r * place.max(0.04) * k as f32 / 3.0, 1.0, clear(th.accent, 0.35 + 0.5 * level));
        }
        let (dx, dy) = (cx + r * place * 0.707, cy + r * place * 0.707);
        pn.glow(dx, dy, 18.0, clear(Color32::BLACK, 0.5));
        pn.circle(dx, dy, 7.0, th.accent);
        pn.circle(dx, dy, 3.0, Color32::WHITE);
        let text = pn.defs[of(T::PLACE)].text(place, pn.defs);
        let names = if p < 6 { "from the middle" } else { "bell to edge" };
        pn.text(cx, cy + r + 17.0, 10.5, Al::Mid, th.dim, &format!("{text}, {names}"));
    } else {
        pn.knob(of(T::PLACE), cx, cy - 6.0, 34.0);
    }
    if p < 6 {
        let build: Build = std::array::from_fn(|k| pn.v(piece(p, T::LEVEL) + k) + if k == 1 { pn.v(KIT_TUNE) } else { 0.0 });
        pn.text(x + 184.0, y + 58.0, 12.0, Al::Left, th.second, &note(Drum::pitch(p, &build)));
    } else {
        pn.text(
            x + 184.0,
            y + 58.0,
            12.0,
            Al::Left,
            th.second,
            ["14 inches", "16 inches", "18 inches", "20 inches", "18 inches", "10 inches", "on a stand", "in the hand"][p - 6],
        );
    }
    pn.pick(of(T::KIND), x + 184.0, y + 88.0, w - 202.0);
    if p < 6 {
        pn.pick(of(T::SHELL), x + 184.0, y + 132.0, w - 202.0);
    } else {
        pn.slider(of(T::HARD), x + 184.0, y + 138.0, w - 202.0);
    }
    pn.slider(of(T::LEVEL), x + 184.0, y + 176.0, w - 202.0);
    let first: &[T] = &[T::TUNE, T::SIZE, T::DEPTH, T::RING];
    for (k, t) in first.iter().enumerate() {
        pn.knob(of(*t), x + 50.0 + k as f32 * 96.0, y + 246.0, 23.0);
    }
    pn.line((x + 16.0, y + 298.0), (x + w - 16.0, y + 298.0), 1.0, th.line);
    let mut more: Vec<usize> = if p < 6 { vec![of(T::BEND), of(T::HARD)] } else { vec![of(T::BEND), of(T::SHELL)] };
    let title = match p {
        KICK => {
            more.push(HEEL as usize);
            "Skin and beater"
        }
        SNARE => {
            more.extend([WIRES as usize, TENSION as usize, STRANDS as usize]);
            "Skin and wires"
        }
        HAT => {
            more.extend([OPEN as usize, TIGHT as usize, CHICK as usize]);
            "Metal and pedal"
        }
        2..6 => "Skin",
        COWBELL | TAMBOURINE => "Character",
        _ => "Metal",
    };
    pn.title(x + 18.0, y + 314.0, 14.0, Al::Left, th.accent, title);
    if (2..6).contains(&p) || p == SNARE {
        more.push(BUZZ as usize);
    }
    let room = w - if p == KICK { 150.0 } else { 0.0 };
    let step = room / more.len() as f32;
    for (k, i) in more.iter().enumerate() {
        pn.knob(*i, x + step * (k as f32 + 0.5), y + 362.0, 21.0);
    }
    if p == KICK {
        pn.pick(BEATER, x + w - 142.0, y + 352.0, 124.0);
    }
}

/// Everything about one channel, with its curve.
fn strip(pn: &mut Panel, x: f32, y: f32, w: f32, _h: f32) {
    let th = pn.th;
    let c = (pn.num("strip") as usize).min(CHANNELS - 1);
    let of = |s: S| channel(c, s);
    pn.title(x + 18.0, y + 28.0, 27.0, Al::Left, th.ink, &CHANNEL[c].to_uppercase());
    let (gx, gy, gw, gh) = (x + 16.0, y + 50.0, w - 32.0, 118.0);
    pn.glass(gx, gy, gw, gh);
    pn.freq_grid(gx, gy, gw, gh);
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(th.ink, 0.14));
    use wright_dsp::filters::Coeffs;
    let f = 48_000.0;
    let v = |s: S| pn.v(of(s)) as f64;
    let curve = [
        Coeffs::highpass(v(S::CUT).max(5.0), 0.707, f),
        Coeffs::low_shelf(110.0, v(S::LOW), f),
        Coeffs::peak(v(S::MID_AT), v(S::MID), 0.9, f),
        Coeffs::high_shelf(6000.0, v(S::HIGH), f),
    ];
    pn.plot(gx + 2.0, gy + 2.0, gw - 4.0, gh - 4.0, 90, th.accent, true, |k| {
        let hz = 20.0 * 1000f64.powf(k as f64 / 89.0);
        let g: f64 = curve.iter().skip((v(S::CUT) <= 10.5) as usize).map(|c| c.magnitude(hz, f)).product();
        (0.5 + 20.0 * g.max(1e-4).log10() / 44.0) as f32
    });
    for (k, s) in [S::CUT, S::LOW, S::MID, S::MID_AT, S::HIGH].iter().enumerate() {
        pn.knob(of(*s), x + 42.0 + k as f32 * 76.0, y + 206.0, 20.0);
    }
    pn.line((x + 16.0, y + 254.0), (x + w - 16.0, y + 254.0), 1.0, th.line);
    for (k, s) in [S::SNAP, S::COMP, S::DRIVE, S::SEND].iter().enumerate() {
        pn.knob(of(*s), x + 50.0 + k as f32 * 96.0, y + 292.0, 23.0);
    }
    pn.line((x + 16.0, y + 344.0), (x + w - 16.0, y + 344.0), 1.0, th.line);
    pn.knob(of(S::PAN), x + 50.0, y + 374.0, 19.0);
    pn.slider(of(S::LEVEL), x + 98.0, y + 372.0, 130.0);
    for (k, s) in [S::MUTE, S::SOLO, S::FLIP].iter().enumerate() {
        pn.switch(of(*s), x + 250.0, y + 360.0 + k as f32 * 20.0);
    }
}

fn mixer(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    let step = (w - 12.0) / CHANNELS as f32;
    let chosen = pn.num("strip") as usize;
    for c in 0..CHANNELS {
        let cx = x + 6.0 + c as f32 * step;
        let near = c == chosen;
        pn.grad(
            cx + 2.0,
            y + 6.0,
            step - 4.0,
            h - 12.0,
            4.0,
            if near { shade(th.panel, 0.13) } else { shade(th.panel, 0.05) },
            shade(th.panel, -0.12),
        );
        let r = pn.touch(("channel", c), pn.rect(cx + 2.0, y + 6.0, step - 4.0, 24.0), Sense::click());
        if r.clicked() {
            pn.set_num("strip", c as f32);
            pn.set_num("detail", 1.0);
        }
        let color = if c == ABOVE || c == FAR { th.second } else { th.accent };
        pn.title(cx + step / 2.0, y + 18.0, 14.0, Al::Mid, if near { color } else { th.ink }, CHANNEL[c]);
        pn.fill(cx + 12.0, y + 29.0, step - 24.0, 2.0, 1.0, clear(color, if near { 1.0 } else { 0.35 }));
        pn.fader(channel(c, S::LEVEL), cx + 36.0, y + 44.0, 116.0);
        let level = pn.probe(40 + c);
        let level = pn.falling(("strip", c), level);
        pn.meter(cx + 57.0, y + 42.0, 5.0, 120.0, level);
        pn.bare_knob(th.knob, th.cap, channel(c, S::PAN), cx + step - 18.0, y + 54.0, 10.0);
        for (k, (s, name, on)) in
            [(S::MUTE, "M", rgb(0xe0483a)), (S::SOLO, "S", rgb(0xf0c057)), (S::FLIP, "Ø", rgb(0x54b8c4))].into_iter().enumerate()
        {
            let i = channel(c, s);
            let lit = pn.on(i);
            let (bx, by) = (cx + step - 27.0, y + 80.0 + k as f32 * 27.0);
            let r = pn.touch(("ms", i), pn.rect(bx, by, 19.0, 21.0), Sense::click()).on_hover_text(pn.defs[i].name);
            if r.clicked() {
                pn.set_norm(i, !lit as u8 as f32);
            }
            pn.fill(bx, by, 19.0, 21.0, 3.0, if lit { on } else { shade(th.back, if r.hovered() { 0.16 } else { 0.05 }) });
            pn.text(bx + 9.5, by + 10.5, 11.0, Al::Mid, if lit { rgb(0x14100c) } else { th.dim }, name);
        }
    }
}

fn groove(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    pn.pick(GROOVE, x + 14.0, y + 26.0, 176.0);
    pn.pick(PART, x + 200.0, y + 26.0, 116.0);
    pn.pick(FILL_EVERY, x + 14.0, y + 70.0, 84.0);
    pn.pick(FILL, x + 106.0, y + 70.0, 130.0);
    pn.pick(SPEED, x + 244.0, y + 70.0, 72.0);
    pn.knobs(&[BUSY as usize, FORCE as usize, SWING as usize, LOOSE as usize, LEAN as usize], x + 38.0, y + 128.0, 19.0, 64.0);
    pn.switch(SENDS, x + 16.0, y + 188.0);
    let own = pn.pick_of(GROOVE) >= grooves::OWN;
    let which = pn.pick_of(GROOVE);
    if !own {
        if pn.button("Change this groove", x + 184.0, y + 177.0, 132.0, 22.0, false) {
            pn.shared.set_array("groove", grooves::table(which));
            pn.set(GROOVE, grooves::OWN as f32);
        }
    } else if pn.button("Clear all", x + 184.0, y + 177.0, 132.0, 22.0, false) {
        pn.shared.set_array("groove", vec![0.0; ROWS.len() * STEPS]);
        pn.mem.touched = true;
    }
    let data = if own { pn.shared.array("groove").unwrap_or_else(|| vec![0.0; ROWS.len() * STEPS]) } else { grooves::table(which) };
    let (gx, gy, gw, gh) = (x + 412.0, y + 9.0, w - 424.0, h - 18.0);
    let (cw, ch) = (gw / STEPS as f32, gh / ROWS.len() as f32);
    let playing = pn.pick_of(RUNS) > 0;
    let bars = GROOVES.get(which).map_or(2.0, |g| (g.bars * g.beats) as f32 / 4.0);
    let place = pn.probe(201) * bars / 2.0;
    for (line, (_, name)) in ROWS.iter().enumerate() {
        let ry = gy + line as f32 * ch;
        pn.text(gx - 8.0, ry + ch / 2.0, 10.0, Al::Right, th.dim, name);
        for s in 0..STEPS {
            let i = line * STEPS + s;
            let sx = gx + s as f32 * cw;
            let value = data.get(i).copied().unwrap_or(0.0);
            let color = if line < 4 {
                th.accent
            } else if line < 11 {
                th.second
            } else {
                rgb(0x54b8c4)
            };
            if own {
                if let Some(to) = pn.cell(("groove", i), sx + 1.0, ry + 1.0, cw - 2.0, ch - 2.0, value, color) {
                    pn.shared.edit("groove", i, to, || vec![0.0; ROWS.len() * STEPS]);
                }
            } else {
                let empty = clear(th.ink, if s / 4 % 2 == 0 { 0.07 } else { 0.035 });
                pn.fill(
                    sx + 1.0,
                    ry + 1.0,
                    cw - 2.0,
                    ch - 2.0,
                    2.0,
                    if value > 0.0 { between(th.panel, color, 0.25 + 0.75 * value) } else { empty },
                );
            }
        }
    }
    for k in [16] {
        pn.line((gx + k as f32 * cw, gy), (gx + k as f32 * cw, gy + gh), 1.0, clear(th.ink, 0.35));
    }
    if playing {
        let s = (place * STEPS as f32).floor().clamp(0.0, STEPS as f32 - 1.0);
        pn.fill(gx + s * cw, gy, cw, gh, 2.0, clear(th.ink, 0.16));
    }
}

fn playing(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let gap = 10.0;
    pn.group(x, y, 520.0, h, "Hands and feet");
    pn.pick(RIGHT, x + 16.0, y + 54.0, 150.0);
    pn.pick(LEFT, x + 16.0, y + 100.0, 150.0);
    pn.pick(BEATER, x + 16.0, y + 146.0, 150.0);
    pn.knobs(&[HUMAN as usize, DYNAMICS as usize, HEEL as usize], x + 236.0, y + 78.0, 27.0, 112.0);
    pn.text(x + 184.0, y + 152.0, 11.0, Al::Left, th.dim, "Quick notes change from hand to hand, each");
    pn.text(x + 184.0, y + 167.0, 11.0, Al::Left, th.dim, "with its own stick. No two blows are the same.");
    let x2 = x + 520.0 + gap;
    pn.group(x2, y, 310.0, h, "Snare wires");
    pn.knobs(&[WIRES as usize, TENSION as usize, STRANDS as usize, BUZZ as usize], x2 + 42.0, y + 84.0, 23.0, 75.0);
    pn.text(x2 + 16.0, y + 152.0, 11.0, Al::Left, th.dim, "Loose wires rattle long, tight ones are dry.");
    pn.text(x2 + 16.0, y + 167.0, 11.0, Al::Left, th.dim, "The other drums shake them too.");
    let x3 = x2 + 310.0 + gap;
    let w3 = x + w - x3;
    pn.group(x3, y, w3, h, "Hi-hat stand");
    pn.knobs(&[OPEN as usize, TIGHT as usize, CHICK as usize], x3 + 52.0, y + 84.0, 23.0, 108.0);
    pn.pick(MAP, x3 + 16.0, y + 146.0, 150.0);
    pn.text(x3 + 180.0, y + 150.0, 11.0, Al::Left, th.dim, "Controller 4 moves");
    pn.text(x3 + 180.0, y + 165.0, 11.0, Al::Left, th.dim, "the pedal.");
}

fn room(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let gap = 10.0;
    pn.group(x, y, 330.0, h, "Microphones");
    pn.knobs(&[BLEED as usize, HEIGHT as usize, SPREAD as usize], x + 56.0, y + 84.0, 27.0, 108.0);
    pn.text(x + 16.0, y + 158.0, 11.0, Al::Left, th.dim, "Seen from");
    pn.choice(SEEN_FROM, x + 90.0, y + 146.0, 220.0, 24.0);
    let x2 = x + 330.0 + gap;
    pn.group(x2, y, 500.0, h, "Room and plate");
    pn.pick(ROOM_KIND, x2 + 16.0, y + 64.0, 140.0);
    // The walls grow and shrink.
    let size = pn.v(ROOM_SIZE) * [0.34, 0.45, 0.62, 0.55, 0.72, 0.88, 1.0, 0.5][pn.pick_of(ROOM_KIND).min(7)];
    let (cx, cy) = (x2 + 86.0, y + 148.0);
    let (a, b) = (66.0 * size.min(1.25), 44.0 * size.min(1.1));
    pn.shape(&[(cx - a, cy - b), (cx + a, cy - b), (cx + a * 0.5, cy - b * 0.5), (cx - a * 0.5, cy - b * 0.5)], rgb(0x24454f));
    pn.shape(&[(cx - a, cy + b), (cx + a, cy + b), (cx + a * 0.5, cy + b * 0.5), (cx - a * 0.5, cy + b * 0.5)], rgb(0x4a3528));
    pn.shape(&[(cx - a, cy - b), (cx - a * 0.5, cy - b * 0.5), (cx - a * 0.5, cy + b * 0.5), (cx - a, cy + b)], rgb(0x1c3740));
    pn.shape(&[(cx + a, cy - b), (cx + a * 0.5, cy - b * 0.5), (cx + a * 0.5, cy + b * 0.5), (cx + a, cy + b)], rgb(0x1c3740));
    pn.shape(
        &[(cx - a * 0.5, cy - b * 0.5), (cx + a * 0.5, cy - b * 0.5), (cx + a * 0.5, cy + b * 0.5), (cx - a * 0.5, cy + b * 0.5)],
        rgb(0x2d5561),
    );
    pn.circle(cx, cy + b * 0.42, 4.0, th.accent);
    let far = pn.v(ROOM_FAR);
    for d in [-1.0, 1.0] {
        pn.circle(cx + d * a * (0.15 + 0.5 * far), cy + b * (0.5 + 0.4 * far), 3.0, BRASS);
    }
    pn.knobs(&[ROOM_SIZE as usize, ROOM_FAR as usize, GATE as usize, PLATE as usize], x2 + 210.0, y + 84.0, 25.0, 82.0);
    pn.slider(channel(FAR, S::LEVEL), x2 + 178.0, y + 160.0, 140.0);
    pn.text(x2 + 336.0, y + 157.0, 11.0, Al::Left, th.dim, "Each channel has its");
    pn.text(x2 + 336.0, y + 172.0, 11.0, Al::Left, th.dim, "own way to the plate.");
    let x3 = x2 + 500.0 + gap;
    pn.group(x3, y, x + w - x3, h, "Whole kit");
    pn.knobs(&[KIT_TUNE as usize, PRESS as usize, HEAT as usize, KIT_LEVEL as usize], x3 + 44.0, y + 84.0, 25.0, 78.0);
    let level = pn.shared.peaks[2].get().max(pn.shared.peaks[3].get());
    pn.meter(x3 + 18.0, y + 156.0, x + w - x3 - 36.0, 8.0, level);
    pn.text(x3 + 18.0, y + 180.0, 11.0, Al::Left, th.dim, "Peaks are rounded off, never cut.");
}

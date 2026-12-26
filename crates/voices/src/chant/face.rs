//! The face of Chantwright: a wall at night. The mouth on it says what is heard, and can be moved
//! by hand; what it says flies out of it, and everybody who sings along is on the wall too.

use super::P::{self, *};
use super::cuts::{self, LANES, STEPS, TABLES};
use super::{MOUTHS, breeze, show, sounds, speech};
use crate::paint::{Dot, grain, strip, tiles};
use wright_core::face::*;
use wright_dsp::Rng;

const PINK: Color32 = rgb(0xff3d7f);
const CYAN: Color32 = rgb(0x28d7e0);
const YELLOW: Color32 = rgb(0xffc93c);
const ORANGE: Color32 = rgb(0xff8a3c);
const VIOLET: Color32 = rgb(0x9b7bff);
const INK: Color32 = rgb(0x0b0c11);
const PAPER: Color32 = rgb(0xefe7d6);
const WALL: f32 = 322.0;
const TABS: [(&str, Color32); 5] = [("Voice", PINK), ("Pitch", CYAN), ("People", YELLOW), ("Cutter", ORANGE), ("Sound", VIOLET)];

pub fn draw(pn: &mut Panel) {
    let wide = pn.size.x;
    wall(pn, wide);
    let mouth = look(pn);
    people(pn, 566.0, 226.0);
    wave(pn, 556.0, 116.0, 620.0);
    big_mouth(pn, 318.0, 158.0, mouth);
    tags(pn, 330.0);
    let y = 392.0;
    let tab = (pn.num("tab") as usize).min(4);
    for (k, (name, color)) in TABS.iter().enumerate() {
        let x = 14.0 + k as f32 * 112.0;
        let hit = pn.touch(("tab", k), pn.rect(x, y, 106.0, 28.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if hit.clicked() {
            pn.set_num("tab", k as f32);
        }
        // A strip of coloured tape, torn at the end.
        let c = if k == tab { *color } else { between(rgb(0x2a2d39), *color, if hit.hovered() { 0.45 } else { 0.22 }) };
        pn.shape(
            &[(x + 1.0, y + 3.0), (x + 103.0, y), (x + 100.0, y + 8.0), (x + 105.0, y + 15.0), (x + 101.0, y + 27.0), (x + 3.0, y + 25.0)],
            c,
        );
        pn.title(x + 52.0, y + 14.0, 15.0, Al::Mid, if k == tab { INK } else { rgb(0xdcdce6) }, name);
    }
    let hint = match tab {
        0 => "Drag the big mouth to give every word its vowel",
        1 => "What the pitch does during one word",
        2 => "From one voice to two hundred",
        3 => "Click or paint the steps, scroll for fine changes",
        _ => "How it begins, how it ends, and where it is",
    };
    pn.text(wide - 16.0, y + 14.0, 11.5, Al::Right, pn.th.dim, hint);
    let (x, y, w, h) = (14.0, 426.0, wide - 28.0, 202.0);
    match tab {
        0 => voice(pn, x, y, w, h),
        1 => pitch(pn, x, y, w, h),
        2 => crowd(pn, x, y, w, h),
        3 => cutter(pn, x, y, w, h),
        _ => sound(pn, x, y, w, h),
    }
    pn.keys(17.0, 640.0, wide - 34.0, 56.0, 36, 96);
    if pn.pick_of(KEYS) > 0 {
        words_on_keys(pn, wide);
    }
}

/// Which word lies on which key.
fn words_on_keys(pn: &Panel, wide: f32) {
    let t = table(pn);
    let n = (t[0] as usize).max(1);
    let whites = |k: usize| (36..k).filter(|j| !matches!(j % 12, 1 | 3 | 6 | 8 | 10)).count() as f32;
    let step = (wide - 34.0) / 36.0;
    let top = if pn.pick_of(KEYS) == 1 { 96 } else { 60 };
    for k in (36..top).filter(|k| !matches!(k % 12, 1 | 3 | 6 | 8 | 10)) {
        let name = speech::write(&speech::take(&t, (k - 36) % n));
        let name: String = name.chars().take(4).collect();
        pn.write(Face::Sans, 17.0 + (whites(k) + 0.5) * step, 676.0, 9.0, Al::Mid, rgb(0xc2185b), &name);
    }
}

// ---- the wall ----

fn wall(pn: &mut Panel, wide: f32) {
    pn.fill(0.0, 0.0, wide, WALL + 60.0, 0.0, rgb(0x0e0f15));
    let lamps = [wide * 0.27, wide * 0.76];
    let sway = 10.0 * breeze(pn.time);
    let lit = |x: f32, y: f32| {
        lamps
            .iter()
            .map(|l| {
                let (dx, dy) = ((x - l - sway) / 330.0, (y + 40.0) / 330.0);
                (-(dx * dx + dy * dy)).exp()
            })
            .sum::<f32>()
            .min(1.0)
    };
    let (bw, bh) = (60.0, 21.0);
    let mut rng = Rng::new(8);
    let mut all = Vec::with_capacity(400);
    for row in 0..18 {
        let y = row as f32 * bh;
        let shift = if row % 2 == 0 { 0.0 } else { -bw * 0.5 };
        for k in 0..22 {
            let x = k as f32 * bw + shift;
            let own = rng.both();
            let base = between(rgb(0x2b2d3d), rgb(0x3c3346), 0.5 + 0.5 * own);
            let light = lit(x + 30.0, y + 10.0);
            let c = between(shade(base, -0.55 + 0.1 * own), between(shade(base, 0.10), rgb(0xd9a06b), 0.22), light);
            let (l, r) = (x.max(0.0), (x + bw - 2.5).min(wide));
            if r > l {
                all.push(([l, y, r - l, bh - 2.5], [shade(c, 0.07), shade(c, -0.16)]));
            }
        }
    }
    tiles(pn, all.into_iter());
    grain(pn, 0.0, 0.0, wide, WALL + 60.0, Surface::Paper, 1.0);
    // Somebody painted the wall before.
    for (x, y, r, c, a) in [
        (300.0, 160.0, 300.0, rgb(0x5a2bd0), 0.55),
        (170.0, 250.0, 190.0, rgb(0x0e8fa8), 0.42),
        (480.0, 60.0, 190.0, rgb(0xc2256e), 0.40),
        (900.0, 120.0, 300.0, rgb(0x3a1f8f), 0.40),
        (1090.0, 230.0, 210.0, rgb(0x0b7c92), 0.36),
    ] {
        pn.glow(x, y, r, clear(c, a));
    }
    // The light of the lamps on the wall, and their hoods.
    for l in lamps {
        pn.glow(l + sway, -30.0, 270.0, clear(rgb(0xffd9a0), 0.26));
        pn.shape(&[(l - 13.0, 0.0), (l + 13.0, 0.0), (l + 27.0, 13.0), (l - 27.0, 13.0)], rgb(0x15161c));
        pn.shape(&[(l - 23.0, 12.0), (l + 23.0, 12.0), (l + 15.0, 17.0), (l - 15.0, 17.0)], rgb(0xfff0c8));
        pn.glow(l, 16.0, 46.0, clear(rgb(0xffe2a8), 0.8));
    }
    // The pavement, where the wall ends and the paper begins.
    draw::down(&pn.p, pn.rect(0.0, WALL - 40.0, wide, 100.0), Color32::TRANSPARENT, pn.th.back);
    pn.fill(0.0, WALL + 60.0, wide, pn.size.y - WALL - 60.0, 0.0, pn.th.back);
}

// ---- the mouth ----

/// How a mouth is held: tongue from the back, how far it is open, how round.
#[derive(Clone, Copy)]
struct Pose {
    x: f32,
    open: f32,
    round: f32,
    /// Hiss between the teeth.
    teeth: f32,
}

/// The mouth that sounds now, or the one that waits.
fn look(pn: &mut Panel) -> Pose {
    let sounds = pn.probe(show::SOUND) > 0.5 && pn.probe(show::LEVEL) > 0.0008;
    let own = pn.v(OWN);
    let hand = (pn.v(TONGUE), pn.v(JAW), pn.v(LIPS));
    let to = if sounds {
        let f = [pn.probe(show::F), pn.probe(show::F + 1)];
        let voice = pn.probe(show::VOICE).clamp(0.0, 1.0);
        let y = ((f[0] - 290f32.log2()) / 1.27).clamp(0.0, 1.0);
        let back = 9.23 + y.powf(1.3) * 0.85;
        let front = 10.93 - y * 0.64;
        let x = ((f[1] - back) / (front - back).max(0.2)).clamp(0.0, 1.0);
        let round = ((1.0 - x) * (1.0 - y) * 1.3).clamp(0.0, 1.0);
        let shut = if f[0] < 8.05 { 0.0 } else { 1.0 };
        let (x, y, round) =
            (x + (hand.0 - x) * own, y + (hand.1 - y) * own, round + (hand.2.max((1.0 - hand.0) * (1.0 - hand.1)) - round) * own);
        Pose { x, open: (0.10 + 0.90 * y) * shut * (0.35 + 0.65 * voice), round, teeth: (1.0 - y) * x }
    } else if own > 0.5 {
        Pose { x: hand.0, open: 0.1 + 0.9 * hand.1, round: hand.2.max((1.0 - hand.0) * (1.0 - hand.1)), teeth: 0.0 }
    } else {
        Pose { x: 0.6, open: 0.13, round: 0.0, teeth: 0.0 }
    };
    // Lips have weight.
    let mut ease = |name: &'static str, to: f32| {
        let old = pn.num(name);
        let now = if old == 0.0 { to } else { old - 1.0 + (to - old + 1.0) * 0.42 };
        pn.set_num(name, now + 1.0);
        now
    };
    Pose { x: ease("mouth x", to.x), open: ease("mouth y", to.open), round: ease("mouth r", to.round), teeth: ease("mouth t", to.teeth) }
}

struct Lips {
    /// Outer edge above, inner edge above, inner below, outer below.
    rows: [Vec<(f32, f32)>; 4],
}

/// The outline of lips around `c`, `half` units from the middle to a corner.
fn lips(c: (f32, f32), half: f32, p: Pose, n: usize) -> Lips {
    let half_now = half * (0.86 + 0.16 * p.x * (1.0 - p.round) - 0.34 * p.round);
    let gap = half * (0.02 + 0.92 * p.open);
    let thick = half * (0.27 + 0.05 * p.round);
    let mut rows: [Vec<(f32, f32)>; 4] = Default::default();
    for k in 0..=n {
        let t = -1.0 + 2.0 * k as f32 / n as f32;
        // Points gather at the corners, where the line bends most.
        let t = (t * std::f32::consts::FRAC_PI_2).sin();
        let a = t.abs();
        let lift = -half * (0.10 - 0.05 * p.round) * a.powi(3) * (1.0 - 0.6 * p.open);
        let u = (a / 0.90).min(1.0);
        let up = -gap * 0.40 * (1.0 - u.powf(2.2)).powf(0.62);
        let down = gap * 0.60 * (1.0 - u.powf(2.3)).powf(0.58);
        let bow = 1.0 - 0.26 * (-(t / 0.13).powi(2)).exp() + 0.07 * (-((a - 0.30) / 0.17).powi(2)).exp();
        let top = up - thick * (1.0 - a.powf(2.3)).max(0.0).powf(0.72) * bow;
        let low = down + thick * 1.32 * (1.0 - a.powf(2.6)).max(0.0).powf(0.66);
        let x = c.0 + half_now * t;
        for (row, y) in rows.iter_mut().zip([top, up, down, low]) {
            row.push((x, c.1 + lift + y));
        }
    }
    Lips { rows }
}

fn dots(row: &[(f32, f32)], color: impl Fn(usize) -> Color32) -> Vec<Dot> {
    row.iter().enumerate().map(|(k, p)| (*p, color(k))).collect()
}

/// Everything around a mouth, once around.
fn outline(l: &Lips) -> Vec<(f32, f32)> {
    let mut all: Vec<_> = l.rows[0].clone();
    all.extend(l.rows[3].iter().rev().skip(1));
    all.push(l.rows[0][0]);
    all
}

fn grow(all: &[(f32, f32)], c: (f32, f32), by: f32) -> Vec<(f32, f32)> {
    all.iter()
        .map(|p| {
            let (dx, dy) = (p.0 - c.0, p.1 - c.1);
            let d = dx.hypot(dy).max(1.0);
            // Lips are wide, so the way out is steeper than the ray from the middle.
            let (nx, ny) = (dx / d * 0.75, dy / d * 1.25);
            let m = nx.hypot(ny).max(0.1);
            (p.0 + nx / m * by, p.1 + ny / m * by)
        })
        .collect()
}

fn big_mouth(pn: &mut Panel, cx: f32, cy: f32, p: Pose) {
    let half = 158.0;
    let c = (cx, cy - 62.0 * p.open + 32.0 * p.open);
    let l = lips(c, half, p, 40);
    let all = outline(&l);
    let level = pn.probe(show::LEVEL).min(0.6);
    // Cyan field, sprayed first and a little too far.
    let far = grow(&all, c, 17.0);
    for (w, a) in [(46.0, 0.08), (30.0, 0.14), (18.0, 0.30)] {
        pn.path(&far, w, clear(CYAN, a));
    }
    pn.path(&far, 9.0, CYAN);
    let mut rng = Rng::new(77);
    for _ in 0..170 {
        let q = far[(rng.bits() as usize) % far.len()];
        let (dx, dy) = (rng.bell() * 34.0, rng.bell() * 28.0);
        pn.circle(q.0 + dx, q.1 + dy, 0.6 + 1.3 * rng.unit(), clear(if rng.unit() < 0.7 { CYAN } else { PINK }, 0.55));
    }
    // Paint that ran down while it was wet.
    for (t, long, w) in [(0.24, 40.0, 4.0), (0.36, 22.0, 3.0), (0.47, 58.0, 5.0), (0.61, 30.0, 3.4), (0.70, 46.0, 4.2), (0.80, 18.0, 3.0)] {
        let q = l.rows[3][(t * 40.0) as usize];
        let color = between(PINK, ORANGE, t);
        let end = (q.1 + long).min(WALL - 4.0);
        pn.line((q.0, q.1 - 4.0), (q.0, end), w + 4.0, INK);
        pn.circle(q.0, end, w * 0.5 + 3.4, INK);
        pn.line((q.0, q.1 - 4.0), (q.0, end), w, color);
        pn.circle(q.0, end, w * 0.5 + 1.4, color);
    }
    pn.path(&grow(&all, c, 3.0), 13.0, INK);

    // Inside.
    let n = l.rows[1].len();
    strip(pn, &dots(&l.rows[1], |_| rgb(0x16030c)), &dots(&l.rows[2], |_| rgb(0x6d0f2c)));
    let gap = |k: usize| l.rows[2][k].1 - l.rows[1][k].1;
    // Tongue: forward for "i", back for "u", low for "a".
    let high = 0.24 + 0.34 * p.x * (1.0 - p.open);
    let mid = 0.5;
    let hump: Vec<(f32, f32)> = (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            let d = ((t - mid) / 0.36).abs().min(1.0);
            let (x, y) = l.rows[2][k];
            (x, y - gap(k) * (high + 0.10) * (1.0 - d.powf(2.6)).max(0.0).powf(0.6))
        })
        .collect();
    strip(pn, &dots(&hump, |_| rgb(0xff8fa6)), &dots(&l.rows[2], |_| rgb(0xc23a63)));
    let m = n / 2;
    if gap(m) > 24.0 {
        pn.line((hump[m].0, hump[m].1 + 4.0), (hump[m].0, l.rows[2][m].1 - 5.0), 2.4, clear(rgb(0x9c2149), 0.7));
        let shine: Vec<_> = (m - 9..m - 3).map(|k| (hump[k].0, hump[k].1 + 7.0)).collect();
        pn.path(&shine, 3.0, clear(Color32::WHITE, 0.55));
    }
    // Teeth, above always, below when the mouth is wide open or hisses.
    let bite = |row: &[(f32, f32)], sign: f32, deep: f32, n0: usize| {
        let (a, b) = (n0, n - 1 - n0);
        let edge: Vec<(f32, f32)> = (a..=b)
            .map(|k| {
                let t = (k - a) as f32 / (b - a) as f32 * 2.0 - 1.0;
                let long = (deep * (1.0 - 0.42 * t * t)).min(gap(k) * 0.72);
                (row[k].0, row[k].1 + sign * long)
            })
            .collect();
        let (white, cream) = (rgb(0xfffaf0), rgb(0xcfc4d8));
        strip(pn, &dots(&row[a..=b], |_| if sign > 0.0 { cream } else { white }), &dots(&edge, |_| if sign > 0.0 { white } else { cream }));
        pn.path(&edge, 2.0, INK);
        let mut x = row[a].0 + 8.0;
        let (mut k, mut wide) = (a, 13f32);
        let c0 = 0.5 * (row[a].0 + row[b].0);
        while x < row[b].0 - 6.0 {
            while k < b && row[k + 1].0 < x {
                k += 1;
            }
            let (p, q) = (row[k], edge[k - a]);
            pn.line((x, p.1), (x, q.1), 1.3, clear(INK, 0.55));
            wide += if x < c0 { 1.5 } else { -1.5 };
            x += wide.clamp(12.0, 24.0);
        }
    };
    if gap(m) > 9.0 {
        bite(&l.rows[1], 1.0, 13.0 + 12.0 * p.open + 8.0 * p.teeth, 5);
        if p.open > 0.45 || p.teeth > 0.4 {
            bite(&l.rows[2], -1.0, 10.0 + 6.0 * p.teeth, 8);
        }
    }
    // Lips, faded from pink to orange like every good letter on a wall.
    let along = |k: usize| k as f32 / (n - 1) as f32;
    strip(
        pn,
        &dots(&l.rows[0], |k| between(rgb(0xff4f9a), rgb(0xff6a4d), along(k))),
        &dots(&l.rows[1], |k| between(rgb(0xb00e55), rgb(0xc02a3a), along(k))),
    );
    strip(
        pn,
        &dots(&l.rows[2], |k| between(rgb(0xd01861), rgb(0xe04a3a), along(k))),
        &dots(&l.rows[3], |k| between(rgb(0xff4b86), rgb(0xffab3c), along(k))),
    );
    for row in [1, 2] {
        pn.path(&l.rows[row], 4.0, INK);
    }
    // Light on the lips.
    let mix = |a: usize, b: usize, q: f32, from: usize, to: usize| -> Vec<(f32, f32)> {
        (from..=to).map(|k| (l.rows[a][k].0, l.rows[a][k].1 + (l.rows[b][k].1 - l.rows[a][k].1) * q)).collect()
    };
    pn.path(&mix(2, 3, 0.42, 9, 17), 7.0, clear(Color32::WHITE, 0.9));
    pn.path(&mix(2, 3, 0.42, 19, 20), 6.0, clear(Color32::WHITE, 0.85));
    pn.path(&mix(0, 1, 0.34, 9, 14), 5.0, clear(Color32::WHITE, 0.8));
    pn.path(&mix(0, 1, 0.34, 25, 27), 4.0, clear(Color32::WHITE, 0.55));
    pn.path(&mix(2, 3, 0.74, 24, 33), 5.0, clear(rgb(0xffe08a), 0.55));
    let s = (l.rows[0][32].0 + 26.0, l.rows[0][32].1 - 18.0);
    for (a, b) in [((0.0, -15.0), (4.0, 0.0)), ((15.0, 0.0), (0.0, 4.0)), ((0.0, 15.0), (-4.0, 0.0)), ((-15.0, 0.0), (0.0, -4.0))] {
        pn.shape(&[(s.0 + a.0, s.1 + a.1), (s.0 + b.0, s.1 + b.1), (s.0 - b.0, s.1 - b.1)], Color32::WHITE);
    }
    if level > 0.01 {
        pn.glow(c.0, c.1 + 10.0, 190.0, clear(PINK, 0.35 * (level * 3.0).min(1.0)));
    }

    // The hand on the mouth.
    let area = pn.rect(cx - 176.0, 20.0, 352.0, WALL - 46.0);
    let r = pn.touch("mouth", area, Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
    if r.dragged() || r.is_pointer_button_down_on() {
        if let Some(at) = r.interact_pointer_pos() {
            let q = at - pn.origin;
            if pn.num("mouth held") == 0.0 {
                let home = pn.v(HOME) as u8;
                pn.shared.click(home, 0.8);
                pn.set_num("mouth held", home as f32);
            }
            if r.dragged() {
                pn.set_norm(TONGUE as usize, ((q.x - cx) / 280.0 + 0.5).clamp(0.0, 1.0));
                pn.set_norm(JAW as usize, ((q.y - 50.0) / 200.0).clamp(0.0, 1.0));
                if pn.v(OWN) < 0.5 {
                    pn.set(OWN, 1.0);
                }
            }
        }
    } else if pn.num("mouth held") > 0.0 {
        let key = pn.num("mouth held") as u8;
        pn.shared.click(key, 0.0);
        pn.set_num("mouth held", 0.0);
    }
    if r.hovered() || pn.v(OWN) > 0.02 {
        let own = pn.v(OWN);
        let text = if own > 0.02 { format!("your vowel, {:.0} %", own * 100.0) } else { "press: it speaks. drag: your vowel".into() };
        let w = text.len() as f32 * 6.1 + 20.0;
        pn.fill(cx - w / 2.0, WALL - 24.0, w, 20.0, 10.0, clear(INK, 0.82));
        pn.text(cx, WALL - 14.0, 11.0, Al::Mid, Color32::WHITE, &text);
    }
}

/// What comes out of the mouth: the last two seconds, sprayed.
fn wave(pn: &Panel, x: f32, y: f32, w: f32) {
    const N: usize = show::LONG;
    let at = pn.probe(show::AT) as usize;
    let mut top = 0.05f32;
    let raw: Vec<f32> = (0..N).map(|k| pn.probe(show::TRACE + (at + N - 1 - k) % N)).collect();
    raw.iter().for_each(|v| top = top.max(*v));
    let high = |k: usize| {
        let a = raw[k.saturating_sub(1)];
        let b = raw[(k + 1).min(N - 1)];
        let v = (0.5 * raw[k] + 0.25 * (a + b)) / top;
        let edge = (k as f32 / 6.0).min(1.0) * ((N - 1 - k) as f32 / 14.0).min(1.0);
        3.0 + 84.0 * v.powf(0.75) * edge * (1.0 - 0.35 * k as f32 / N as f32)
    };
    let place = |k: usize| x + w * k as f32 / (N - 1) as f32;
    let hue = |k: usize| {
        let t = k as f32 / (N - 1) as f32;
        if t < 0.45 { between(PINK, ORANGE, t / 0.45) } else { between(ORANGE, YELLOW, (t - 0.45) / 0.55) }
    };
    let row = |dx: f32, dy: f32, s: f32, c: &dyn Fn(usize) -> Color32| -> Vec<Dot> {
        (0..N).map(|k| ((place(k) + dx, y + dy + s * high(k)), c(k))).collect()
    };
    // Shadow of the letter, then the colour, then the outline.
    strip(pn, &row(7.0, 8.0, -1.0, &|_| clear(INK, 0.85)), &row(7.0, 8.0, 1.0, &|_| clear(INK, 0.85)));
    let edge = |s: f32| -> Vec<(f32, f32)> { (0..N).map(|k| (place(k), y + s * (high(k) + 2.0))).collect() };
    for (wide, a) in [(20.0, 0.07), (11.0, 0.16)] {
        pn.path(&edge(-1.0), wide, clear(PINK, a));
        pn.path(&edge(1.0), wide, clear(ORANGE, a));
    }
    strip(pn, &row(0.0, 0.0, -1.0, &|k| hue(k)), &row(0.0, 0.0, 0.0, &|k| shade(hue(k), 0.35)));
    strip(pn, &row(0.0, 0.0, 0.0, &|k| shade(hue(k), 0.35)), &row(0.0, 0.0, 1.0, &|k| shade(hue(k), -0.18)));
    for s in [-1.0, 1.0] {
        pn.path(&edge(s), 3.2, INK);
    }
    let inner: Vec<_> = (6..N - 10).map(|k| (place(k), y - 0.55 * high(k))).collect();
    pn.path(&inner, 1.6, clear(Color32::WHITE, 0.55));
}

/// Everybody who sings: small mouths from a stencil.
fn people(pn: &Panel, x: f32, y: f32) {
    let n = pn.v(PEOPLE) as usize;
    let alone = n < 2;
    let per = 20;
    let shown = n.min(MOUTHS);
    let mut loud: Vec<(f32, bool)> = (0..MOUTHS)
        .map(|q| pn.probe(show::MOUTHS + q))
        .filter(|v| *v > 0.0)
        .map(|v| if v >= 2.0 { (v - 2.0, true) } else { (v, false) })
        .collect();
    let woman = |k: usize| if pn.v(MIXED) > 0.3 { k % 2 == 1 } else { pn.v(GENDER) > 0.0 };
    loud.resize(shown.max(if alone { 0 } else { loud.len().min(shown) }), (0.0, false));
    if !alone {
        for k in 0..shown {
            let (level, _) = loud[k];
            let c = (x + 14.0 + (k % per) as f32 * 30.6, y + (k / per) as f32 * 30.0);
            let color = if woman(k) { PINK } else { CYAN };
            let p = Pose { x: 0.6, open: 0.10 + 0.85 * level, round: 0.0, teeth: 0.0 };
            let l = lips(c, 11.5, p, 14);
            let all = outline(&l);
            pn.path(&all, 5.0, clear(INK, 0.8));
            let c = between(shade(color, -0.35), shade(color, 0.12), 0.35 + 0.65 * level.sqrt());
            strip(pn, &dots(&l.rows[0], |_| c), &dots(&l.rows[1], |_| shade(c, -0.2)));
            strip(pn, &dots(&l.rows[1], |_| INK), &dots(&l.rows[2], |_| INK));
            strip(pn, &dots(&l.rows[2], |_| shade(c, -0.1)), &dots(&l.rows[3], |_| shade(c, 0.1)));
        }
    }
    if alone {
        // The word itself, sprayed under its wave.
        let t = table(pn);
        let k = pn.probe(show::WORD) as usize;
        let word = speech::write(&speech::take(&t, k.min((t[0] as usize).max(1) - 1))).to_uppercase();
        let live = if pn.probe(show::SOUND) > 0.5 { (pn.probe(show::LEVEL) * 4.0).min(1.0) } else { 0.0 };
        let (cx, cy) = (x + 306.0, y + 38.0);
        pn.glow(cx, cy, 150.0, clear(PINK, 0.12 + 0.3 * live));
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            pn.write(Face::Poster, cx + 5.0 * a.cos(), cy + 5.0 * a.sin(), 78.0, Al::Mid, INK, &word);
        }
        pn.write(Face::Poster, cx + 3.0, cy + 4.0, 78.0, Al::Mid, CYAN, &word);
        pn.write(Face::Poster, cx, cy, 78.0, Al::Mid, between(rgb(0xb9b2c4), Color32::WHITE, live), &word);
    }
    let text = if alone { "one voice".to_owned() } else { format!("{n} people") };
    let extra: Vec<&str> =
        [(ONCE, "claps"), (CLAPS, "applause"), (ROAR, "crowd")].iter().filter(|(p, _)| pn.v(*p) > 0.02).map(|e| e.1).collect();
    let text = if extra.is_empty() { text } else { format!("{text}, {}", extra.join(", ")) };
    pn.title(pn.size.x - 16.0, 24.0, 19.0, Al::Right, clear(Color32::WHITE, 0.92), &text);
}

// ---- words ----

fn table(pn: &Panel) -> Vec<f32> {
    let mut t = pn.shared.array("words").unwrap_or_else(|| speech::read(sounds::TEXT));
    t.resize(speech::TABLE, 0.0);
    t
}

/// Fixes the kind of the window for a closure that draws into it.
fn inside<U, R, F: FnOnce(&mut U) -> R>(_: &U, f: F) -> F {
    f
}

fn tags(pn: &mut Panel, y: f32) {
    // A sheet of paper to write on, glued to the wall.
    let (x, w) = (14.0, 330.0);
    pn.shape(&[(x + 4.0, y + 6.0), (x + w + 3.0, y + 4.0), (x + w + 5.0, y + 54.0), (x + 2.0, y + 56.0)], clear(INK, 0.55));
    pn.shape(&[(x, y + 2.0), (x + w, y), (x + w - 2.0, y + 51.0), (x + 2.0, y + 53.0)], PAPER);
    pn.text(x + 14.0, y + 13.0, 10.0, Al::Left, rgb(0x6d6455), "WHAT IT SAYS, WRITTEN AS IT SOUNDS");
    let mut text = pn.shared.array("text").map_or_else(|| sounds::TEXT.to_owned(), |t| speech::text(&t));
    let was = text.clone();
    let field = pn.rect(x + 12.0, y + 21.0, w - 26.0, 26.0);
    let write = inside(&*pn.ui, |ui| {
        ui.visuals_mut().extreme_bg_color = rgb(0xfffaf0);
        ui.visuals_mut().override_text_color = Some(rgb(0x1c1a18));
        ui.text_edit_singleline(&mut text)
    });
    pn.ui.put(field, write);
    if text != was {
        pn.shared.set_array("text", speech::letters(&text));
        pn.shared.set_array("words", speech::read(&text));
        pn.mem.touched = true;
    }
    // One sticker for every word.
    let t = table(pn);
    let count = (t[0] as usize).min(speech::SYLLABLES);
    let (x0, room) = (x + w + 16.0, pn.size.x - x - w - 32.0);
    let now = pn.probe(show::WORD) as usize;
    let sounds = pn.probe(show::SOUND) > 0.5 && pn.probe(show::LEVEL) > 0.0008;
    let step = (room / count.max(1) as f32).min(92.0);
    let rows = if step < 40.0 { 2 } else { 1 };
    let per = count.div_ceil(rows).max(1);
    let step = (room / per as f32).min(92.0);
    let h = 52.0 / rows as f32;
    for k in 0..count {
        let (bx, by) = (x0 + (k % per) as f32 * step, y + (k / per) as f32 * h);
        let lean = 2.2 * ((k * 7 % 5) as f32 - 2.0) / 2.0;
        let w = step - 6.0;
        let hit = pn.touch(("tag", k), pn.rect(bx, by, w, h - 3.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = sounds && now == k;
        let colors = [PAPER, rgb(0xffd44f), PAPER, rgb(0x7fe3e6), PAPER, rgb(0xffa8c4)];
        let c = if lit { PINK } else { shade(colors[k % 6], if hit.hovered() { 0.2 } else { -0.04 }) };
        let quad = |d: f32| {
            [
                (bx + d, by + 1.0 + lean + d),
                (bx + w + d, by - lean * 0.4 + 1.0 + d),
                (bx + w - 1.0 + d, by + h - 4.0 + lean * 0.5 + d),
                (bx + 1.0 + d, by + h - 4.0 - lean * 0.4 + d),
            ]
        };
        pn.shape(&quad(3.0), clear(INK, 0.6));
        pn.shape(&quad(0.0), c);
        let name = speech::write(&speech::take(&t, k));
        let size = ((w - 8.0) / name.chars().count().max(2) as f32 * 1.75).clamp(9.0, if rows == 1 { 25.0 } else { 15.0 });
        pn.write(Face::Poster, bx + w * 0.5, by + h * 0.47, size, Al::Mid, if lit { Color32::WHITE } else { rgb(0x17161a) }, &name);
        // A click says this word.
        if hit.is_pointer_button_down_on() && pn.num("tag held") == 0.0 {
            pn.set_num("tag held", 1.0);
            let turn = pn.shared.array("ask").and_then(|a| a.first().copied()).unwrap_or(0.0);
            pn.shared.set_array("ask", vec![(turn + 1.0) % 1000.0, k as f32]);
            let home = pn.v(HOME) as u8;
            pn.shared.click(home, 0.85);
            pn.set_num("tag key", home as f32);
        }
    }
    if pn.num("tag held") > 0.0 && !pn.ui.input(|i| i.pointer.primary_down()) {
        let key = pn.num("tag key") as u8;
        pn.shared.click(key, 0.0);
        pn.set_num("tag held", 0.0);
    }
    if count == 0 {
        pn.text(x0, y + 26.0, 12.0, Al::Left, pn.th.dim, "Nothing to say yet: write \"hey yeah woo\" on the paper.");
    }
}

// ---- the controls ----

/// A slab with a strip of colour along its left side.
fn slab(pn: &Panel, x: f32, y: f32, w: f32, h: f32, color: Color32, name: &str) {
    pn.fill(x + 2.0, y + 3.0, w, h, 5.0, clear(INK, 0.6));
    pn.grad(x, y, w, h, 5.0, rgb(0x2b2e3a), rgb(0x1f2129));
    pn.frame(x, y, w, h, 5.0, 1.0, rgb(0x3b3e4c));
    pn.fill(x, y + 8.0, 4.0, h - 16.0, 2.0, color);
    pn.title(x + 16.0, y + 17.0, 15.0, Al::Left, color, name);
}

/// Caps of spray cans: a coloured one with a dark hole in the middle of the light.
fn cap(pn: &mut Panel, p: P, x: f32, y: f32, r: f32, color: Color32) {
    pn.knob_as(Knob::Plastic, between(rgb(0x3a3d4b), color, 0.62), p, x, y, r);
}

fn caps(pn: &mut Panel, all: &[P], x: f32, y: f32, w: f32, r: f32, color: Color32) {
    for (k, p) in all.iter().enumerate() {
        cap(pn, *p, x + w * (k as f32 + 0.5) / all.len() as f32, y, r, color);
    }
}

fn voice(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let a = 440.0;
    slab(pn, x, y, a, h, YELLOW, "Words");
    pn.pick(KEYS, x + 16.0, y + 46.0, 176.0);
    pn.pick(NEXT_, x + 204.0, y + 46.0, 104.0);
    pn.pick(HELD, x + 320.0, y + 46.0, a - 334.0);
    caps(pn, &[LENGTH, SPEED, INSIDE, SPEAK], x + 10.0, y + 106.0, 290.0, 19.0, YELLOW);
    pn.slider(HOME, x + 320.0, y + 92.0, a - 336.0);
    pn.slider(AGAIN, x + 320.0, y + 126.0, a - 336.0);
    pn.switch(BACK, x + 320.0, y + 168.0);
    pn.text(x + 16.0, y + 172.0, 11.0, Al::Left, pn.th.dim, "a dot is your vowel, a space parts two words");
    let (bx, bw) = (x + a + 10.0, 524.0);
    slab(pn, bx, y, bw, h, PINK, "Voice");
    caps(pn, &[GENDER, SIZE, FOLLOW, EFFORT, BREATH], bx + 6.0, y + 60.0, bw - 12.0, 24.0, PINK);
    caps(pn, &[RASP, GROWL, BRIGHT, HUMAN], bx + 6.0, y + 144.0, 330.0, 19.0, PINK);
    pn.pick(SOURCE, bx + 356.0, y + 138.0, 150.0);
    let cx = bx + bw + 10.0;
    let cw = x + w - cx;
    slab(pn, cx, y, cw, h, CYAN, "Your vowel");
    caps(pn, &[OWN, LIPS], cx + 4.0, y + 60.0, cw - 8.0, 21.0, CYAN);
    caps(pn, &[TONGUE, JAW], cx + 4.0, y + 144.0, cw - 8.0, 19.0, CYAN);
}

fn glide_in(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn pitch(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let a = 430.0;
    slab(pn, x, y, a, h, CYAN, "One word");
    // The way of the pitch, whose ends can be dragged.
    let (gx, gy, gw, gh) = (x + 16.0, y + 32.0, a - 32.0, h - 48.0);
    pn.glass(gx, gy, gw, gh);
    let (from, from_t, ends, ends_t) = (pn.v(FROM), pn.v(FROM_T), pn.v(ENDS), pn.v(ENDS_T));
    let (first, last) = (0.30, 0.34);
    let (ft, et) = ((from_t / 1.0).sqrt() * first, (ends_t / 2.0).sqrt() * last);
    let high = |s: f32| gy + gh * 0.5 - s / 24.0 * gh * 0.44;
    for s in [-12.0, 0.0, 12.0] {
        pn.line((gx + 1.0, high(s)), (gx + gw - 1.0, high(s)), 1.0, clear(Color32::WHITE, if s == 0.0 { 0.16 } else { 0.07 }));
    }
    let tuned = pn.v(TUNED);
    let points: Vec<(f32, f32)> = (0..=220)
        .map(|k| {
            let t = k as f32 / 220.0;
            let come = 1.0 - glide_in((t - 0.02) / ft.max(0.004));
            let end = glide_in((t - 0.98 + et) / et.max(0.004));
            let sway = pn.v(VIBRATO) * glide_in((t - 0.25 - 0.2 * pn.v(VIB_DELAY)) / 0.12) * (t * pn.v(VIB_RATE) * 12.0).sin();
            let s = come * from + end * ends + sway;
            (gx + gw * t, high(s + (s.round() - s) * tuned))
        })
        .collect();
    for (wide, alpha) in [(12.0, 0.10), (6.0, 0.22)] {
        pn.path(&points, wide, clear(CYAN, alpha));
    }
    pn.path(&points, 2.4, shade(CYAN, 0.3));
    for (name, at, pitch, time, sign) in
        [("come", (gx + gw * (0.02 + ft * 0.15), high(from)), FROM, FROM_T, 1.0), ("end", (gx + gw * 0.98, high(ends)), ENDS, ENDS_T, -1.0)]
    {
        let r = pn.touch(name, pn.rect(at.0 - 14.0, at.1 - 14.0, 28.0, 28.0), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
        if r.dragged() {
            let d = r.drag_delta();
            let v = pn.v(pitch) - d.y / (gh * 0.44) * 24.0;
            pn.set(pitch, v.clamp(-24.0, 24.0));
            let n = pn.norm(time) + sign * d.x / (gw * 0.3);
            pn.set_norm(time as usize, n.clamp(0.0, 1.0));
        }
        pn.circle(at.0, at.1, if r.hovered() || r.dragged() { 7.0 } else { 5.0 }, INK);
        pn.circle(at.0, at.1, if r.hovered() || r.dragged() { 5.0 } else { 3.4 }, YELLOW);
    }
    pn.text(gx + gw - 8.0, high(12.0) - 8.0, 9.5, Al::Right, pn.th.dim, "an octave up");
    let (bx, bw) = (x + a + 10.0, 330.0);
    slab(pn, bx, y, bw, h, CYAN, "Way to the note");
    caps(pn, &[FROM, FROM_T, ENDS, ENDS_T], bx + 6.0, y + 60.0, bw - 12.0, 20.0, CYAN);
    caps(pn, &[SLIDE, TUNED], bx + 6.0, y + 142.0, 164.0, 20.0, CYAN);
    pn.pick(HANDS_, bx + 180.0, y + 138.0, bw - 196.0);
    let cx = bx + bw + 10.0;
    let cw = x + w - cx;
    slab(pn, cx, y, cw, h, VIOLET, "Vibrato");
    caps(pn, &[VIBRATO, VIB_RATE, VIB_DELAY], cx + 6.0, y + 84.0, cw - 12.0, 26.0, VIOLET);
    pn.text(cx + cw * 0.5, y + 158.0, 11.0, Al::Mid, pn.th.dim, "all of it down and pitch corrected up: the sound of the charts");
}

fn crowd(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let a = 470.0;
    slab(pn, x, y, a, h, YELLOW, "Who");
    caps(pn, &[PEOPLE, MIXED, UNLIKE], x + 6.0, y + 64.0, 292.0, 25.0, YELLOW);
    caps(pn, &[LATE, APART, SPREAD], x + 6.0, y + 146.0, 292.0, 19.0, YELLOW);
    // Seen from above, the ear below.
    let (gx, gy, gw, gh) = (x + 304.0, y + 14.0, a - 318.0, h - 28.0);
    pn.glass(gx, gy, gw, gh);
    let n = pn.v(PEOPLE) as usize;
    let (spread, far) = (pn.v(SPREAD), pn.v(DISTANCE));
    let r = pn.touch("stage", pn.rect(gx, gy, gw, gh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
    if r.dragged() {
        let d = r.drag_delta();
        let (s, f) = (pn.norm(SPREAD), pn.norm(DISTANCE));
        pn.set_norm(SPREAD as usize, (s + d.x / 90.0).clamp(0.0, 1.0));
        pn.set_norm(DISTANCE as usize, (f - d.y / 110.0).clamp(0.0, 1.0));
    }
    let clip = pn.p.clone();
    pn.p = clip.with_clip_rect(pn.rect(gx + 1.0, gy + 1.0, gw - 2.0, gh - 2.0));
    let mut rng = Rng::new(4);
    let mid = gx + gw * 0.5;
    for k in 0..n {
        let side = if n == 1 { 0.0 } else { rng.both() };
        let deep = rng.unit();
        let py = gy + gh - 40.0 - (gh - 70.0) * far - deep * (8.0 + 4.0 * (n as f32).sqrt());
        let px = mid + side * spread * gw * 0.45;
        let woman = if pn.v(MIXED) > 0.3 { k % 2 == 1 } else { pn.v(GENDER) > 0.0 };
        let c = if woman { PINK } else { CYAN };
        let level = pn.probe(show::MOUTHS + k % MOUTHS) % 2.0;
        pn.glow(px, py, 7.0 + 9.0 * level, clear(c, 0.55));
        pn.circle(px, py, 2.6, shade(c, 0.3 * level));
    }
    for d in [-6.0, 6.0] {
        pn.circle(mid + d, gy + gh - 12.0, 2.4, Color32::WHITE);
    }
    pn.p = clip;
    pn.text(gx + 8.0, gy + 11.0, 9.5, Al::Left, pn.th.dim, "drag: width, distance");
    let (bx, bw) = (x + a + 10.0, 372.0);
    slab(pn, bx, y, bw, h, PINK, "More of the same voice");
    caps(pn, &[DOUBLE, LOW, HIGH], bx + 6.0, y + 72.0, bw - 12.0, 25.0, PINK);
    pn.pick(HARMONY, bx + 20.0, y + 152.0, 160.0);
    pn.text(bx + 196.0, y + 163.0, 11.0, Al::Left, pn.th.dim, "one key, a whole chord");
    let cx = bx + bw + 10.0;
    let cw = x + w - cx;
    slab(pn, cx, y, cw, h, ORANGE, "Behind them");
    caps(pn, &[ONCE, CLAPS, ROAR], cx + 6.0, y + 84.0, cw - 12.0, 25.0, ORANGE);
    pn.text(cx + cw * 0.5, y + 158.0, 11.0, Al::Mid, pn.th.dim, "hands and a stadium, as long as a key is held");
}

fn cutter(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let a = 716.0;
    slab(pn, x, y, a, h, ORANGE, "Cutter");
    pn.choice(RUN, x + 90.0, y + 7.0, 330.0, 21.0);
    let chosen = (pn.num("lane") as usize).min(LANES - 2) + 1;
    for (k, t) in TABLES.iter().enumerate().skip(1) {
        if pn.button(t.1, x + 14.0, y + 72.0 + k as f32 * 21.0, 74.0, 19.0, k == chosen) {
            pn.set_num("lane", k as f32 - 1.0);
        }
    }
    let count = pn.v(COUNT) as usize;
    let (gx, gw) = (x + 98.0, a - 112.0);
    let step = gw / count.max(1) as f32;
    let now = pn.probe(show::STEP);
    pn.text(x + 14.0, y + 62.0, 11.0, Al::Left, pn.th.ink, "Loud");
    let row = |pn: &mut Panel, k: usize, ry: f32, rh: f32, color: Color32| {
        pn.glass(gx - 2.0, ry - 3.0, gw + 4.0, rh + 6.0);
        for s in 0..count {
            if s / 4 % 2 == 0 {
                pn.fill(gx + s as f32 * step, ry - 2.0, step, rh + 4.0, 0.0, clear(Color32::WHITE, 0.035));
            }
            if s as f32 == now {
                pn.fill(gx + s as f32 * step, ry - 2.0, step, rh + 4.0, 0.0, clear(YELLOW, 0.22));
            }
        }
        let t = TABLES[k];
        // The table always has all steps, the window shows those that are played.
        if pn.shared.array(t.0).is_none_or(|a| a.len() < STEPS) {
            let mut all = pn.shared.array(t.0).unwrap_or_default();
            all.resize(STEPS, t.3);
            pn.shared.set_array(t.0, all);
        }
        let under = pn.bars(t.0, gx, ry, gw, rh, count, t.2, t.3, color);
        (under, pn.shared.array(t.0).unwrap_or_default())
    };
    let _ = row(pn, cuts::LOUD, y + 38.0, 48.0, ORANGE);
    let (under, table) = row(pn, chosen, y + 98.0, 74.0, YELLOW);
    if let Some(v) = under.and_then(|k| table.get(k)) {
        let text = match chosen {
            cuts::PITCH | cuts::SIZES => format!("{v:+.0} half tones"),
            cuts::WORD if v.round() < 0.5 => "the next word".into(),
            cuts::WORD => format!("word {}", *v as usize),
            cuts::ROLL => format!("{:.0} times", v.round()),
            _ => format!("{:.0} %", v * 100.0),
        };
        pn.text(gx + gw - 6.0, y + h - 14.0, 11.0, Al::Right, YELLOW, &text);
    }
    for s in (0..count).step_by(4) {
        pn.text(gx + (s as f32 + 0.5) * step, y + h - 14.0, 9.5, Al::Mid, pn.th.dim, &format!("{}", s + 1));
    }
    let bx = x + a + 10.0;
    let bw = 218.0;
    slab(pn, bx, y, bw, h, ORANGE, "Every step");
    pn.pick(CUT, bx + 14.0, y + 46.0, 122.0);
    pn.pick(RATE, bx + 144.0, y + 46.0, bw - 158.0);
    caps(pn, &[COUNT, SWING], bx + 4.0, y + 98.0, 140.0, 16.0, ORANGE);
    caps(pn, &[GATE, EDGES], bx + 4.0, y + 162.0, 140.0, 16.0, ORANGE);
    pn.text(bx + 146.0, y + 92.0, 10.5, Al::Left, pn.th.dim, "hold a");
    pn.text(bx + 146.0, y + 106.0, 10.5, Al::Left, pn.th.dim, "chord and");
    pn.text(bx + 146.0, y + 120.0, 10.5, Al::Left, pn.th.dim, "it is cut in");
    pn.text(bx + 146.0, y + 134.0, 10.5, Al::Left, pn.th.dim, "time");
    let cx = bx + bw + 10.0;
    let cw = x + w - cx;
    slab(pn, cx, y, cw, h, PINK, "Stutter");
    pn.pick(STUTTER, cx + 16.0, y + 46.0, 90.0);
    cap(pn, TIMES, cx + cw - 52.0, y + 58.0, 19.0, PINK);
    caps(pn, &[EACH, FADE], cx + 6.0, y + 142.0, cw - 12.0, 20.0, PINK);
}

fn sound(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let a = 620.0;
    slab(pn, x, y, a, h, VIOLET, "Breath");
    pn.envelope([ATTACK as usize, DECAY as usize, SUSTAIN as usize, RELEASE as usize], x + 16.0, y + 32.0, 310.0, h - 48.0);
    caps(pn, &[ATTACK, DECAY, SUSTAIN], x + 334.0, y + 62.0, a - 344.0, 20.0, VIOLET);
    caps(pn, &[RELEASE, TOUCH], x + 334.0, y + 144.0, (a - 344.0) * 0.667, 20.0, VIOLET);
    let bx = x + a + 10.0;
    let bw = 330.0;
    slab(pn, bx, y, bw, h, CYAN, "Place");
    caps(pn, &[DISTANCE, ROOM, ROOM_SIZE], bx + 6.0, y + 84.0, bw - 12.0, 26.0, CYAN);
    pn.text(bx + bw * 0.5, y + 158.0, 11.0, Al::Mid, pn.th.dim, "halls, echoes and drive are under Effects");
    let cx = bx + bw + 10.0;
    let cw = x + w - cx;
    slab(pn, cx, y, cw, h, YELLOW, "Out");
    cap(pn, LEVEL, cx + cw * 0.5, y + 84.0, 34.0, YELLOW);
}

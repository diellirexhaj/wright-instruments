//! The face of Lowwright: a club at night, with the bass as a neon sign on the wall. Its strings
//! light up while they swing, and the pickups can be pushed along them.

use super::P::*;
use super::basses::*;
use super::{FIRST_SWITCH, SWITCH_NAMES, default_line, grooves};
use crate::parts::chords;
use grooves::How;
use wright_core::NOTES;
use wright_core::face::*;

const NUT: f32 = 74.0;
const BRIDGE: f32 = 1006.0;
const TALL: f32 = 250.0;
const MID: f32 = 128.0;
const GAP: f32 = 20.0;

const BLUE: Color32 = rgb(0x4cc3ff);
const PINK: Color32 = rgb(0xff5fa8);
const AMBER: Color32 = rgb(0xffc46b);

fn fret_x(f: f32) -> f32 {
    NUT + (BRIDGE - NUT) * (1.0 - (-f / 12.0).exp2())
}

/// A tube of glowing gas: wide and faint outside, thin and nearly white inside.
fn tube(pn: &Panel, points: &[(f32, f32)], w: f32, c: Color32, bright: f32) {
    let b = bright.clamp(0.0, 1.0);
    pn.path(points, w * 7.0, clear(c, 0.05 * b));
    pn.path(points, w * 4.0, clear(c, 0.12 * b));
    pn.path(points, w * 2.0, clear(c, 0.34 * b));
    pn.path(points, w, between(clear(c, 0.35), shade(c, 0.45), b));
}

pub fn draw(pn: &mut Panel) {
    wall(pn);
    let th = pn.th;
    for (k, name) in ["Playing", "Bass", "Hands", "Pickups", "Amp and room"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, 16.0 + k as f32 * 108.0, 258.0, 104.0, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    let b = &BASSES[pn.pick_of(BASS).min(BASSES.len() - 1)];
    let st = match pn.pick_of(STRINGS_) {
        0 => b.strings,
        s => s - 1,
    }
    .min(STRINGS.len() - 1);
    pn.text(
        1144.0,
        271.0,
        12.0,
        Al::Right,
        th.dim,
        &format!(
            "{}   ·   {:.0} inches   ·   {}   ·   {}",
            b.name,
            34.0 * b.scale * 1.21f32.powf(pn.v(SCALE)),
            STRINGS[st].name.to_lowercase(),
            TUNINGS[pn.pick_of(TUNING).min(TUNINGS.len() - 1)].0.to_lowercase()
        ),
    );
    match pn.num("tab") as usize {
        0 => playing(pn),
        1 => bass(pn),
        2 => hands(pn),
        3 => pickups(pn),
        _ => amplifier(pn),
    }
    keyboard(pn);
}

// -------------------------------------------------------------------------------- the wall

/// The outline of the body from the neck around to the bridge, as shares of its size.
fn outline(shape: Shape) -> &'static [(f32, f32)] {
    match shape {
        Shape::Classic => &[
            (0.02, -0.30),
            (-0.10, -0.62),
            (-0.24, -0.86),
            (-0.16, -1.02),
            (0.06, -0.90),
            (0.24, -0.72),
            (0.44, -0.70),
            (0.66, -0.94),
            (0.88, -0.98),
            (1.02, -0.70),
            (1.05, -0.20),
            (1.02, 0.36),
            (0.90, 0.88),
            (0.68, 1.02),
            (0.46, 0.82),
            (0.28, 0.66),
            (0.14, 0.78),
            (0.0, 0.92),
            (-0.06, 0.78),
            (0.0, 0.52),
            (0.04, 0.30),
        ],
        Shape::Slim => &[
            (0.02, -0.30),
            (-0.12, -0.66),
            (-0.28, -0.90),
            (-0.18, -1.02),
            (0.06, -0.84),
            (0.26, -0.66),
            (0.50, -0.76),
            (0.76, -0.96),
            (0.96, -0.86),
            (1.05, -0.44),
            (1.03, 0.10),
            (0.96, 0.62),
            (0.80, 1.0),
            (0.58, 0.98),
            (0.42, 0.70),
            (0.26, 0.60),
            (0.10, 0.80),
            (-0.02, 0.80),
            (0.02, 0.50),
            (0.04, 0.30),
        ],
        Shape::Modern => &[
            (0.02, -0.28),
            (-0.16, -0.62),
            (-0.34, -0.92),
            (-0.22, -0.98),
            (0.06, -0.72),
            (0.30, -0.58),
            (0.56, -0.66),
            (0.84, -0.84),
            (1.0, -0.58),
            (0.98, -0.10),
            (1.0, 0.40),
            (0.88, 0.82),
            (0.64, 0.80),
            (0.42, 0.58),
            (0.24, 0.56),
            (0.08, 0.82),
            (-0.04, 0.84),
            (0.0, 0.52),
            (0.04, 0.28),
        ],
        Shape::Hollow => &[
            (0.02, -0.28),
            (-0.06, -0.60),
            (0.0, -0.88),
            (0.18, -0.96),
            (0.34, -0.78),
            (0.50, -0.74),
            (0.68, -1.0),
            (0.92, -1.04),
            (1.06, -0.66),
            (1.08, 0.0),
            (1.06, 0.66),
            (0.92, 1.04),
            (0.68, 1.0),
            (0.50, 0.74),
            (0.34, 0.78),
            (0.18, 0.96),
            (0.0, 0.88),
            (-0.06, 0.60),
            (0.02, 0.28),
        ],
        Shape::Violin | Shape::Upright => &[
            (0.02, -0.26),
            (0.0, -0.60),
            (0.08, -0.82),
            (0.26, -0.84),
            (0.38, -0.66),
            (0.36, -0.52),
            (0.48, -0.44),
            (0.60, -0.52),
            (0.58, -0.72),
            (0.72, -0.98),
            (0.94, -1.0),
            (1.06, -0.60),
            (1.08, 0.0),
            (1.06, 0.60),
            (0.94, 1.0),
            (0.72, 0.98),
            (0.58, 0.72),
            (0.60, 0.52),
            (0.48, 0.44),
            (0.36, 0.52),
            (0.38, 0.66),
            (0.26, 0.84),
            (0.08, 0.82),
            (0.0, 0.60),
            (0.02, 0.26),
        ],
        Shape::Stick => &[
            (0.02, -0.32),
            (0.30, -0.42),
            (0.62, -0.44),
            (0.98, -0.42),
            (1.06, -0.30),
            (1.06, 0.30),
            (0.98, 0.42),
            (0.62, 0.44),
            (0.30, 0.42),
            (0.02, 0.32),
        ],
        Shape::Box => &[
            (0.0, -0.30),
            (-0.04, -0.62),
            (0.06, -0.88),
            (0.24, -0.92),
            (0.40, -0.76),
            (0.54, -0.76),
            (0.72, -1.0),
            (0.96, -1.0),
            (1.08, -0.60),
            (1.10, 0.0),
            (1.08, 0.60),
            (0.96, 1.0),
            (0.72, 1.0),
            (0.54, 0.76),
            (0.40, 0.76),
            (0.24, 0.92),
            (0.06, 0.88),
            (-0.04, 0.62),
            (0.0, 0.30),
        ],
    }
}

/// Rounds the corners of a line of points.
fn smooth(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let n = points.len();
    for i in 0..n - 1 {
        let g = |k: usize| points[k.min(n - 1)];
        let (a, b, c, d) = (g(i.saturating_sub(1)), g(i), g(i + 1), g(i + 2));
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out.push(points[n - 1]);
    out
}

fn wall(pn: &mut Panel) {
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(0.0, 0.0, 1160.0, TALL));
    let b = BASSES[pn.pick_of(BASS).min(BASSES.len() - 1)];
    let fretted = match pn.pick_of(FRETS) {
        1 => true,
        2 => false,
        _ => b.frets,
    };
    pn.grad(0.0, 0.0, 1160.0, TALL, 0.0, rgb(0x0b1330), rgb(0x070b1c));
    // Bricks.
    for r in 0..13 {
        let y = r as f32 * 20.0;
        let shift = if r % 2 == 0 { 0.0 } else { 27.0 };
        for c in 0..23 {
            let k = (r * 31 + c * 17) % 11;
            pn.fill(c as f32 * 54.0 - 40.0 + shift, y + 1.0, 52.0, 18.0, 1.5, clear(rgb(0x2b3c78), 0.10 + 0.012 * k as f32));
        }
    }
    // The light of the sign on the wall.
    let loud = (0..6).map(|s| pn.probe(s).max(0.0)).sum::<f32>();
    let glow = pn.falling("wall", (loud * 2.0).sqrt().min(1.0));
    pn.glow(880.0, MID, 330.0, clear(BLUE, 0.16 + 0.12 * glow));
    pn.glow(360.0, MID, 420.0, clear(PINK, 0.07 + 0.08 * glow));

    // The body.
    let (x0, long, high) = (668.0, 372.0, 112.0);
    let body = smooth(&outline(b.shape).iter().map(|(x, y)| (x0 + x * long, MID + y * high)).collect::<Vec<_>>());
    tube(pn, &body, 2.6, BLUE, 0.85 + 0.15 * glow);
    if matches!(b.shape, Shape::Hollow | Shape::Violin | Shape::Upright) {
        for up in [-1.0f32, 1.0] {
            let f: Vec<_> = (0..=14)
                .map(|k| {
                    let t = k as f32 / 14.0 - 0.5;
                    (898.0 + 84.0 * t, MID + up * (76.0 - 7.0 * (t * 6.3).sin()))
                })
                .collect();
            tube(pn, &f, 1.8, AMBER, 0.7);
        }
    }
    if b.shape == Shape::Box {
        let ring: Vec<_> = (0..=40)
            .map(|k| {
                let a = k as f32 / 40.0 * std::f32::consts::TAU;
                (812.0 + 46.0 * a.cos(), MID + 46.0 * a.sin())
            })
            .collect();
        tube(pn, &ring, 2.0, AMBER, 0.8);
    }
    // The neck and the head.
    let there: Vec<usize> = (0..6).filter(|s| TUNINGS[pn.pick_of(TUNING).min(TUNINGS.len() - 1)].1[*s] >= 0).collect();
    let half = (there.len() as f32 - 1.0) * GAP / 2.0 + 11.0;
    let end = fret_x(if b.shape == Shape::Upright { 27.0 } else { 20.5 });
    pn.fill(NUT, MID - half, end - NUT, half * 2.0, 2.0, clear(rgb(0x050817), 0.72));
    for up in [-1.0, 1.0] {
        tube(pn, &[(NUT, MID + up * half), (end, MID + up * half)], 1.8, PINK, 0.75);
    }
    tube(pn, &[(end, MID - half), (end, MID + half)], 1.4, PINK, 0.6);
    if b.shape != Shape::Stick {
        let head = smooth(&[
            (NUT, MID - half),
            (NUT - 14.0, MID - half - 12.0),
            (NUT - 52.0, MID - half - 16.0),
            (NUT - 66.0, MID - 6.0),
            (NUT - 54.0, MID + half + 10.0),
            (NUT - 16.0, MID + half + 7.0),
            (NUT, MID + half),
        ]);
        tube(pn, &head, 2.0, PINK, 0.8);
        for (k, _) in there.iter().enumerate() {
            let y = MID - half + 6.0 + k as f32 * (2.0 * half - 12.0) / (there.len() as f32 - 1.0).max(1.0);
            pn.ring(NUT - 38.0, y, 4.5, 1.4, clear(AMBER, 0.9));
        }
    }
    tube(pn, &[(NUT, MID - half), (NUT, MID + half)], 2.2, AMBER, 0.9);
    for f in 1..=20 {
        let x = fret_x(f as f32);
        if fretted {
            pn.line((x, MID - half + 2.0), (x, MID + half - 2.0), 3.0, clear(BLUE, 0.10));
            pn.line((x, MID - half + 2.0), (x, MID + half - 2.0), 1.1, clear(rgb(0xa9d8ff), 0.55));
        } else {
            pn.line((x, MID - half + 2.0), (x, MID + half - 2.0), 1.0, clear(BLUE, 0.16));
        }
    }
    for f in [3, 5, 7, 9, 15, 17, 19] {
        let x = 0.5 * (fret_x(f as f32) + fret_x(f as f32 - 1.0));
        pn.circle(x, MID + half + 9.0, 2.2, clear(PINK, 0.9));
    }
    for o in [-5.0, 5.0] {
        pn.circle(0.5 * (fret_x(12.0) + fret_x(11.0)) + o, MID + half + 9.0, 2.2, clear(PINK, 0.9));
    }
    coils(pn, &b, half);
    // The bridge.
    pn.frame(BRIDGE - 6.0, MID - half, 26.0, half * 2.0, 4.0, 2.0, clear(AMBER, 0.85));
    pn.fill(BRIDGE - 6.0, MID - half, 26.0, half * 2.0, 4.0, clear(AMBER, 0.08));

    let lines = pn.pick_of(MODE) == 1;
    for (k, s) in there.iter().copied().enumerate() {
        // The highest string is drawn above.
        let y = MID + ((there.len() as f32 - 1.0) / 2.0 - k as f32) * GAP;
        let level = pn.falling(("low string", s), (pn.probe(s).max(0.0) * 6.0).sqrt().min(1.0));
        let held = pn.probe(12 + s) > 0.5;
        let fret = pn.probe(6 + s);
        let from = if held && fret > 0.3 { fret_x(fret) } else { NUT };
        let thick = [3.6, 3.1, 2.6, 2.1, 1.7, 1.4][s];
        pn.line((NUT - 38.0, y), (from, y), thick * 0.7, clear(rgb(0xc9d6ff), 0.4));
        if level > 0.02 {
            let swing = 8.0 * level;
            let now = (pn.time as f32 * 41.0 + s as f32 * 1.9).sin();
            let wave = |side: f32| -> Vec<(f32, f32)> {
                (0..=30)
                    .map(|k| {
                        let q = k as f32 / 30.0;
                        (from + (BRIDGE - from) * q, y + side * swing * (std::f32::consts::PI * q).sin())
                    })
                    .collect()
            };
            pn.path(&wave(1.0), thick, clear(AMBER, 0.20));
            pn.path(&wave(-1.0), thick, clear(AMBER, 0.20));
            tube(pn, &wave(now), thick * 0.8, AMBER, 0.4 + 0.6 * level);
        } else {
            pn.line((from, y), (BRIDGE, y), thick, clear(rgb(0xd9e2ff), 0.8));
        }
        if held && fret > 0.3 {
            let x = if fretted { 0.5 * (fret_x(fret) + fret_x(fret - 1.0)) } else { fret_x(fret) };
            pn.glow(x, y, 26.0, clear(AMBER, 0.55));
            pn.circle(x, y, 7.0, AMBER);
            pn.circle(x, y, 3.0, rgb(0xfff6df));
        }
    }
    // The right hand.
    let place = 0.15 * 2.2f32.powf(pn.v(PLACE));
    let x = BRIDGE - (BRIDGE - NUT) * place;
    let r = pn.touch("low hand", pn.rect(x - 14.0, MID - half - 40.0, 28.0, 26.0), Sense::drag());
    if r.dragged() {
        let to = ((BRIDGE - (x + r.drag_delta().x)) / (BRIDGE - NUT)).clamp(0.069, 0.33);
        pn.set(PLACE, ((to / 0.15).ln() / 2.2f32.ln()).clamp(-1.0, 1.0));
    }
    let c = if r.hovered() || r.dragged() { rgb(0xffffff) } else { rgb(0xd9ffe8) };
    pn.glow(x, MID - half - 26.0, 24.0, clear(rgb(0x5dffa9), 0.35));
    pn.shape(&[(x - 9.0, MID - half - 34.0), (x + 9.0, MID - half - 34.0), (x, MID - half - 17.0)], c);
    // The sign says which bass hangs there.
    pn.write(Face::Poster, 26.0, 28.0, 21.0, Al::Left, shade(PINK, 0.3), b.name);
    if lines {
        let root = pn.probe(20);
        let text = if root < 0.0 {
            "play a chord".to_string()
        } else {
            format!("{}{}", NOTES[root as usize % 12], chords::TYPES.get(pn.probe(21) as usize).map_or("", |t| t.0))
        };
        pn.write(
            Face::Poster,
            1140.0,
            30.0,
            if root < 0.0 { 16.0 } else { 28.0 },
            Al::Right,
            if root < 0.0 { clear(AMBER, 0.6) } else { AMBER },
            &text,
        );
    } else {
        pn.write(Face::Poster, 1140.0, 28.0, 18.0, Al::Right, clear(AMBER, 0.85), SWITCH_NAMES[(pn.probe(24) as usize).min(9)]);
    }
    pn.p = whole;
    pn.fill(0.0, TALL, 1160.0, 1.0, 0.0, clear(BLUE, 0.35));
}

/// Both pickups; they can be pushed along the strings.
fn coils(pn: &mut Panel, b: &Bass, half: f32) {
    for (k, (at, kind, level)) in [(AT1, COIL1, LEVEL1), (AT2, COIL2, LEVEL2)].into_iter().enumerate() {
        let own = b.coils[k];
        let id = match pn.pick_of(kind) {
            0 => own.0,
            c => c - 1,
        };
        let loud = pn.v(level) * if k == 0 { b.mix.0 } else { b.mix.1 };
        if id == 7 || loud <= 0.0 {
            continue;
        }
        let place = own.1.max(0.05) * 1.8f32.powf(pn.v(at));
        let x = BRIDGE - (BRIDGE - NUT) * place;
        let w = 14.0 + COILS[id].4 * 560.0;
        let r = pn.touch(("coil", k), pn.rect(x - w / 2.0 - 4.0, MID - half - 8.0, w + 8.0, half * 2.0 + 16.0), Sense::drag());
        if r.dragged() {
            let to = (BRIDGE - (x + r.drag_delta().x)) / (BRIDGE - NUT);
            pn.set(at, ((to / own.1.max(0.05)).ln() / 1.8f32.ln()).clamp(-1.0, 1.0));
        }
        let c = if r.hovered() || r.dragged() { rgb(0xffffff) } else { rgb(0x9f7bff) };
        let boxes: Vec<(f32, f32)> =
            if id == 1 { vec![(x - 5.0, MID - half - 2.0), (x + 5.0, MID + 2.0)] } else { vec![(x, MID - half - 2.0)] };
        let h = if id == 1 { half } else { half * 2.0 + 4.0 };
        for (cx, cy) in boxes {
            pn.fill(cx - w / 2.0, cy, w, h, 3.0, clear(rgb(0x05060f), 0.85));
            for (e, a) in [(6.0, 0.08), (3.0, 0.16)] {
                pn.frame(cx - w / 2.0 - e / 2.0, cy - e / 2.0, w + e, h + e, 4.0, e, clear(c, a * (0.3 + loud)));
            }
            pn.frame(cx - w / 2.0, cy, w, h, 3.0, 1.8, clear(c, 0.35 + 0.65 * loud.min(1.0)));
        }
    }
}

// -------------------------------------------------------------------------------- the pages

const Y: f32 = 292.0;
const H: f32 = 236.0;

fn playing(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, Y, 236.0, H, "How it is played");
    pn.choice(MODE, 28.0, Y + 28.0, 212.0, 26.0);
    let lines = pn.pick_of(MODE) == 1;
    if lines {
        pn.pick(HOLD, 30.0, Y + 84.0, 98.0);
        pn.pick(START, 140.0, Y + 84.0, 98.0);
        pn.slider(LENGTH, 30.0, Y + 134.0, 98.0);
        pn.slider(ACCENT, 140.0, Y + 134.0, 98.0);
        pn.slider(HUMAN, 30.0, Y + 176.0, 98.0);
        pn.slider(DYNAMICS, 140.0, Y + 176.0, 98.0);
        pn.text(30.0, Y + 209.0, 10.0, Al::Left, th.dim, "One key is major, the black key below it");
        pn.text(30.0, Y + 222.0, 10.0, Al::Left, th.dim, "makes it minor, the white one a seventh.");
        lines_page(pn, 264.0, Y, 880.0, H);
        return;
    }
    pn.switch(MONO, 30.0, Y + 72.0);
    pn.pick(LEGATO, 30.0, Y + 104.0, 98.0);
    pn.slider(REACH, 140.0, Y + 110.0, 98.0);
    pn.slider(GLIDE, 30.0, Y + 156.0, 98.0);
    pn.slider(RELEASE, 140.0, Y + 156.0, 98.0);
    pn.slider(DYNAMICS, 30.0, Y + 200.0, 98.0);
    pn.slider(GHOST_BELOW, 140.0, Y + 200.0, 98.0);
    let (x, w) = (264.0, 880.0);
    pn.group(x, Y, w, H, "Key switches");
    pn.text(x + 122.0, Y + 17.0, 11.0, Al::Left, th.dim, "the keys from C0 to A0 change how the next notes are played");
    pn.pick_bare(SWITCHES, x + w - 126.0, Y + 8.0, 114.0);
    pn.pick_bare(FROM, x + w - 366.0, Y + 8.0, 230.0);
    let now = pn.probe(24) as usize;
    for (k, name) in SWITCH_NAMES.iter().enumerate() {
        let bw = (w - 28.0) / 10.0;
        let (bx, by) = (x + 14.0 + k as f32 * bw, Y + 40.0);
        let key = FIRST_SWITCH + k as u8;
        let lit = now == k || pn.shared.is_held(key);
        if pn.button("", bx + 2.0, by, bw - 4.0, 50.0, lit) {
            pn.set(SWITCHES, 1.0);
            pn.shared.click(key, 0.8);
            pn.shared.click(key, 0.0);
        }
        let ink = if lit { rgb(0x06101e) } else { th.ink };
        pn.text(bx + bw / 2.0, by + 19.0, 12.5, Al::Mid, ink, name);
        pn.text(bx + bw / 2.0, by + 37.0, 10.0, Al::Mid, clear(ink, 0.6), &format!("{}0", NOTES[k % 12]));
    }
    pn.knobs(
        &[
            PALM as usize,
            CLANK as usize,
            EDGE as usize,
            ALTERNATE as usize,
            SCRATCH as usize,
            VIB_DEPTH as usize,
            VIB_RATE as usize,
            SQUEAK as usize,
            LIFT as usize,
        ],
        x + 60.0,
        Y + 148.0,
        25.0,
        95.0,
    );
    pn.text(x + 14.0, Y + 218.0, 10.5, Al::Left, th.dim, "Two keys held together are tied. The mod wheel shakes the note, the pedal lets it ring. With slap and pop, loud or high notes are popped by themselves.");
}

fn lines_page(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "Line");
    pn.pick_bare(LINE, x + 54.0, y + 8.0, 216.0);
    pn.choice(PACE, x + 284.0, y + 8.0, 168.0, 22.0);
    pn.slider(SWING, x + 470.0, y + 17.0, 110.0);
    pn.pick_bare(SWING_ON, x + 594.0, y + 8.0, 96.0);
    let which = pn.pick_of(LINE);
    let own = which == 0;
    let table = pn.shared.array("line").unwrap_or_else(|| default_line().to_vec());
    let line = if own {
        let mut t = [0.0; grooves::STEPS * 2];
        for (a, b) in t.iter_mut().zip(&table) {
            *a = *b;
        }
        let n = pn.v(STEPS) as usize;
        super::own_line(&t, n, n as f32 / [4.0, 3.0, 2.0][pn.pick_of(GRID).min(2)])
    } else {
        grooves::read(&grooves::GROOVES[which - 1])
    };
    let how = pn.probe(25) as usize;
    let per = (line.n as f32 / line.beats).round().max(1.0) as usize;
    let (gx, gy, gw, gh) = (x + 42.0, y + 40.0, w - 56.0, 126.0);
    pn.glass(gx, gy, gw, gh);
    const LOW: i32 = -5;
    const ROWS: usize = 21;
    let (step, row) = (gw / line.n as f32, gh / ROWS as f32);
    for r in 0..ROWS {
        let semis = LOW + r as i32;
        let yy = gy + gh - (r as f32 + 1.0) * row;
        if matches!(semis, 0 | 12) {
            pn.fill(gx, yy, gw, row, 0.0, clear(PINK, 0.13));
            pn.text(gx - 8.0, yy + row / 2.0, 10.0, Al::Right, PINK, if semis == 0 { "root" } else { "8" });
        } else if semis == 7 {
            pn.fill(gx, yy, gw, row, 0.0, clear(BLUE, 0.08));
            pn.text(gx - 8.0, yy + row / 2.0, 10.0, Al::Right, th.dim, "5");
        }
    }
    let now = pn.probe(23) as usize;
    let on = pn.probe(20) >= 0.0;
    for i in 0..line.n {
        let sx = gx + i as f32 * step;
        if i % per == 0 {
            pn.line((sx, gy), (sx, gy + gh), 1.0, clear(BLUE, 0.35));
        } else {
            pn.line((sx, gy), (sx, gy + gh), 1.0, clear(BLUE, 0.09));
        }
        if on && now == i {
            pn.fill(sx, gy, step, gh, 0.0, clear(AMBER, 0.14));
        }
        let s = line.vary(i, how);
        let mut long = 1;
        while i + long < line.n && line.vary(i + long, how).how == How::Hold {
            long += 1;
        }
        let semis = s.semis as i32;
        let yy = gy + gh - ((semis - LOW).clamp(0, ROWS as i32 - 1) as f32 + 1.0) * row;
        let c = if s.loud { shade(BLUE, 0.35) } else { BLUE };
        let c = match s.how {
            How::Pop => PINK,
            How::Tie | How::Slide => rgb(0x5dffa9),
            _ => c,
        };
        match s.how {
            How::Rest | How::Hold => {}
            How::Ghost => pn.text(sx + step / 2.0, gy + gh - (0.5 - LOW as f32) * row, 11.0, Al::Mid, clear(th.ink, 0.6), "×"),
            _ => {
                let len = if s.how == How::Short { step * 0.45 } else { step * long as f32 - 2.0 };
                pn.fill(sx - 2.0, yy - 3.0, len + 6.0, row + 6.0, 4.0, clear(c, 0.18));
                pn.fill(sx + 1.0, yy, len, row, 2.0, c);
                if s.how == How::Slide {
                    pn.line((sx - 7.0, yy + row + 5.0), (sx + 2.0, yy + row / 2.0), 2.0, c);
                }
            }
        }
    }
    if own {
        let r = pn.touch("line grid", pn.rect(gx, gy, gw, gh), Sense::click());
        if let Some(at) = r.interact_pointer_pos().filter(|_| r.clicked() || r.secondary_clicked()) {
            let q = at - pn.origin;
            let i = (((q.x - gx) / step) as usize).min(line.n - 1);
            let semis = LOW + ((gy + gh - q.y) / row) as i32;
            let mut t = table.clone();
            t.resize(grooves::STEPS * 2, 0.0);
            if r.secondary_clicked() || (t[2 * i] >= 2.0 && t[2 * i + 1] as i32 == semis) {
                // The next kind of note.
                t[2 * i] = (t[2 * i] + 1.0) % 8.0;
            } else {
                t[2 * i] = 2.0;
                t[2 * i + 1] = semis as f32;
            }
            pn.shared.set_array("line", t);
            pn.mem.touched = true;
        }
        pn.slider(STEPS, x + 706.0, y + 17.0, 80.0);
        pn.pick_bare(GRID, x + 796.0, y + 8.0, 74.0);
        pn.text(x + 42.0, y + 218.0, 10.5, Al::Left, th.dim, "Click for a note. Click it again, or right click a step, for the next kind: silent, held, note, short, ghost, popped, tied, slid.");
    } else {
        pn.text(
            x + 42.0,
            y + 218.0,
            10.5,
            Al::Left,
            th.dim,
            "Thirds, fifths and sevenths follow the chord. The keys from C0 to A0 choose the variation while you play.",
        );
        if pn.button("Draw it", x + w - 98.0, y + 8.0, 84.0, 22.0, false) {
            let mut t = vec![0.0; grooves::STEPS * 2];
            for i in 0..line.n {
                let s = line.steps[i];
                t[2 * i] = super::HOWS.iter().position(|h| *h == s.how).unwrap_or(0) as f32;
                t[2 * i + 1] = s.semis as f32 - if s.open == 7 { 1.0 } else { 0.0 };
            }
            pn.shared.set_array("line", t);
            pn.set(STEPS, line.n as f32);
            pn.set(GRID, if per == 3 { 1.0 } else { 0.0 });
            pn.set(LINE, 0.0);
        }
    }
    for (k, name) in grooves::VARIATIONS.iter().enumerate() {
        let bw = (w - 56.0) / 7.0;
        if pn.button(name, gx + k as f32 * bw + 1.0, y + 176.0, bw - 2.0, 24.0, how == k) {
            pn.set(VARY, k as f32);
            pn.shared.click(12 + [0, 2, 4, 5, 7, 9, 10][k], 0.5);
            pn.shared.click(12 + [0, 2, 4, 5, 7, 9, 10][k], 0.0);
        }
    }
}

fn bass(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, Y, 772.0, H, "");
    let now = pn.pick_of(BASS);
    for (k, b) in BASSES.iter().enumerate() {
        let (c, r) = (k % 6, k / 6);
        let (x, y) = (24.0 + c as f32 * 126.5, Y + 7.0 + r as f32 * 56.0);
        let t = pn.touch(("bass", k), pn.rect(x, y, 122.0, 53.0), Sense::click());
        if t.clicked() {
            pn.set(BASS, k as f32);
        }
        let on = k == now;
        if on {
            pn.fill(x, y, 122.0, 53.0, 7.0, clear(PINK, 0.16));
            pn.frame(x, y, 122.0, 53.0, 7.0, 1.4, PINK);
        } else if t.hovered() {
            pn.fill(x, y, 122.0, 53.0, 7.0, clear(BLUE, 0.10));
        }
        let points = smooth(&outline(b.shape).iter().map(|(dx, dy)| (x + 72.0 + dx * 34.0, y + 19.0 + dy * 12.5)).collect::<Vec<_>>());
        let c = if on {
            shade(PINK, 0.35)
        } else if b.frets {
            BLUE
        } else {
            rgb(0x5dffa9)
        };
        pn.path(&points, 3.4, clear(c, 0.16));
        pn.path(&points, 1.2, c);
        pn.line((x + 14.0, y + 19.0), (x + 74.0, y + 19.0), 2.6, clear(c, 0.7));
        pn.fill(x + 8.0, y + 16.0, 9.0, 6.0, 1.5, clear(c, 0.8));
        pn.text(x + 61.0, y + 43.0, if b.name.len() > 22 { 8.8 } else { 10.0 }, Al::Mid, if on { th.ink } else { th.dim }, b.name);
    }
    pn.group(800.0, Y, 344.0, H, "Strings and neck");
    pn.pick(STRINGS_, 814.0, Y + 46.0, 152.0);
    pn.pick(TUNING, 978.0, Y + 46.0, 152.0);
    pn.pick(FRETS, 814.0, Y + 96.0, 152.0);
    pn.switch(OPEN, 978.0, Y + 107.0);
    pn.slider(HAND_AT, 1040.0 - 62.0, Y + 146.0, 152.0);
    pn.slider(ACTION, 814.0, Y + 146.0, 152.0);
    pn.knobs(&[AGE as usize, GAUGE as usize, SCALE as usize, MWAH as usize, LEVEL as usize], 840.0, Y + 194.0, 19.0, 66.0);
}

fn hands(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, Y, 558.0, H, "Right hand");
    pn.pick(HAND, 32.0, Y + 46.0, 128.0);
    pn.pick(POP, 32.0, Y + 96.0, 128.0);
    pn.slider(GHOST_BELOW, 32.0, Y + 146.0, 128.0);
    pn.text(32.0, Y + 184.0, 10.5, Al::Left, th.dim, "Drag the green mark over");
    pn.text(32.0, Y + 198.0, 10.5, Al::Left, th.dim, "the strings to move the");
    pn.text(32.0, Y + 212.0, 10.5, Al::Left, th.dim, "hand, or the pickups.");
    pn.knobs(&[PLACE as usize, EDGE as usize, PALM as usize, DYNAMICS as usize], 216.0, Y + 64.0, 26.0, 96.0);
    pn.knobs(&[ALTERNATE as usize, CLANK as usize, SCRATCH as usize, HUMAN as usize], 216.0, Y + 168.0, 26.0, 96.0);
    pn.group(586.0, Y, 558.0, H, "Left hand");
    pn.pick(LEGATO, 602.0, Y + 46.0, 128.0);
    pn.slider(REACH, 602.0, Y + 98.0, 128.0);
    pn.slider(GLIDE, 602.0, Y + 144.0, 128.0);
    pn.switch(MONO, 602.0, Y + 186.0);
    pn.switch(OPEN, 602.0, Y + 212.0);
    pn.knobs(&[VIB_DEPTH as usize, VIB_RATE as usize, VIB_SELF as usize], 796.0, Y + 64.0, 26.0, 112.0);
    pn.knobs(&[SQUEAK as usize, LIFT as usize, RELEASE as usize], 796.0, Y + 168.0, 26.0, 112.0);
}

fn pickups(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, Y, 350.0, H, "Pickups");
    for (k, (kind, at, level)) in [(COIL1, AT1, LEVEL1), (COIL2, AT2, LEVEL2)].into_iter().enumerate() {
        let y = Y + 50.0 + k as f32 * 96.0;
        pn.pick(kind, 30.0, y, 124.0);
        pn.slider(at, 30.0, y + 48.0, 124.0);
        pn.knob(level, 196.0, y + 18.0, 23.0);
    }
    pn.line((236.0, Y + 30.0), (236.0, Y + H - 16.0), 1.0, th.line);
    pn.knob(PIEZO, 300.0, Y + 68.0, 26.0);
    pn.knob(TONE, 300.0, Y + 164.0, 26.0);
    pn.group(378.0, Y, 330.0, H, "Electronics");
    // The curve of the three knobs.
    let (x, y, w, h) = (392.0, Y + 32.0, 302.0, 86.0);
    pn.glass(x, y, w, h);
    let r = 48_000.0;
    let extra = if BASSES[pn.pick_of(BASS).min(BASSES.len() - 1)].active { 3.0 } else { 0.0 };
    let f = [
        wright_dsp::filters::Coeffs::low_shelf(75.0, (pn.v(PRE_BASS) + extra) as f64, r),
        wright_dsp::filters::Coeffs::peak(pn.v(PRE_AT) as f64, pn.v(PRE_MID) as f64, 0.8, r),
        wright_dsp::filters::Coeffs::high_shelf(3200.0, (pn.v(PRE_TREBLE) + extra) as f64, r),
    ];
    pn.line((x + 2.0, y + h / 2.0), (x + w - 2.0, y + h / 2.0), 1.0, clear(th.ink, 0.15));
    pn.plot(x + 2.0, y + 3.0, w - 4.0, h - 6.0, 81, BLUE, true, |k| {
        let hz = 25.0 * 400f64.powf(k as f64 / 80.0);
        let db: f64 = f.iter().map(|c| 20.0 * c.magnitude(hz, r).log10()).sum();
        (0.5 + db as f32 / 40.0).clamp(0.0, 1.0)
    });
    pn.knobs(&[PRE_BASS as usize, PRE_MID as usize, PRE_AT as usize, PRE_TREBLE as usize], 430.0, Y + 168.0, 25.0, 76.0);
    pn.group(720.0, Y, 424.0, H, "Pedals");
    // Two boxes on the floor.
    for (x, w, c, name) in [(734.0, 168.0, rgb(0x6d3fd1), "Octaves"), (912.0, 218.0, rgb(0xd13f86), "Touch filter")] {
        pn.grad(x, Y + 32.0, w, H - 46.0, 9.0, shade(c, -0.25), shade(c, -0.55));
        pn.frame(x, Y + 32.0, w, H - 46.0, 9.0, 1.4, clear(shade(c, 0.4), 0.8));
        pn.write(Face::Poster, x + w / 2.0, Y + H - 34.0, 15.0, Al::Mid, rgb(0xffffff), name);
    }
    pn.knobs(&[OCT_ONE as usize, OCT_TWO as usize], 778.0, Y + 72.0, 21.0, 80.0);
    pn.knob(OCT_UP, 818.0, Y + 138.0, 21.0);
    pn.knobs(&[FOLLOW as usize, FOLLOW_TOUCH as usize], 966.0, Y + 72.0, 21.0, 110.0);
    pn.knobs(&[FOLLOW_RANGE as usize, FOLLOW_SHARP as usize], 966.0, Y + 138.0, 21.0, 110.0);
}

fn amplifier(pn: &mut Panel) {
    let th = pn.th;
    let (x, w) = (16.0, 760.0);
    let wire = pn.v(DI);
    pn.group(x, Y, w, H, "");
    // The head: a strip of buttons and lamps above the cloth.
    pn.grad(x + 10.0, Y + 10.0, w - 20.0, 104.0, 8.0, rgb(0x1c2856), rgb(0x0e1533));
    pn.frame(x + 10.0, Y + 10.0, w - 20.0, 104.0, 8.0, 1.6, clear(BLUE, 0.7));
    pn.knobs(
        &[GAIN as usize, LOWS as usize, MIDDLE as usize, TREBLE as usize, PRESENCE as usize, MASTER as usize],
        x + 60.0,
        Y + 52.0,
        24.0,
        84.0,
    );
    pn.pick(AMP, x + 548.0, Y + 38.0, 126.0);
    pn.led(x + 712.0, Y + 48.0, 7.0, PINK, if wire < 0.999 { 1.0 } else { 0.0 });
    pn.slider(DI, x + 548.0, Y + 84.0, 186.0);
    // The box and its microphone.
    let (cx, cy, cw, ch) = (x + 10.0, Y + 122.0, 344.0, H - 132.0);
    pn.fill(cx, cy, cw, ch, 6.0, rgb(0x070b1b));
    let which = pn.pick_of(CAB).min(7);
    let (count, r) = [(8, 21.0), (4, 26.0), (4, 26.0), (2, 34.0), (2, 38.0), (1, 44.0), (1, 47.0), (4, 30.0)][which];
    let per = if count == 8 { 4 } else { count };
    let rows = count / per;
    let spread = if count == 8 { 48.0 } else { 74.0 };
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(cx, cy, cw, ch));
    let mut first = (0.0, 0.0);
    for k in 0..count {
        let (c, rr) = (k % per, k / per);
        let sx = cx + cw / 2.0 - 20.0 + (c as f32 - (per as f32 - 1.0) / 2.0) * spread;
        let sy = cy + ch / 2.0 + (rr as f32 - (rows as f32 - 1.0) / 2.0) * 47.0;
        if k == 0 {
            first = (sx, sy);
        }
        pn.glow(sx, sy, r * 1.5, clear(BLUE, 0.12));
        pn.ring(sx, sy, r, 2.0, clear(BLUE, 0.85));
        pn.ring(sx, sy, r * 0.72, 1.0, clear(BLUE, 0.4));
        pn.ring(sx, sy, r * 0.3, 1.4, clear(BLUE, 0.7));
    }
    if matches!(which, 2 | 3) {
        let hx = cx + cw - 36.0;
        pn.frame(hx - 12.0, cy + 20.0, 24.0, ch - 40.0, 4.0, 1.8, clear(AMBER, 0.3 + 0.7 * pn.v(HORN)));
        pn.line((hx, cy + 26.0), (hx, cy + ch - 26.0), 2.0, clear(AMBER, 0.3 + 0.7 * pn.v(HORN)));
    }
    let (off, far) = (pn.v(CAB_OFF), pn.v(CAB_FAR));
    let (mx, my) = (first.0 - off * r * 0.92, first.1 + 3.0 + far * 26.0);
    pn.line((mx, my), (mx - 14.0, cy + ch + 14.0), 5.0, clear(PINK, 0.35));
    pn.glow(mx, my, 20.0, clear(PINK, 0.5));
    pn.circle(mx, my, 6.5, PINK);
    pn.circle(mx, my, 2.6, rgb(0xffe9f3));
    pn.p = whole;
    let t = pn.touch("low cab", pn.rect(cx, cy, cw, ch), Sense::drag());
    if t.dragged()
        && let Some(at) = t.interact_pointer_pos()
    {
        let q = at - pn.origin;
        pn.set(CAB_OFF, ((first.0 - q.x) / (r * 0.92)).clamp(0.0, 1.0));
        pn.set(CAB_FAR, ((q.y - first.1 - 3.0) / 26.0).clamp(0.0, 1.0));
    }
    pn.frame(cx, cy, cw, ch, 6.0, 1.4, clear(BLUE, 0.4));
    let bx = cx + cw + 16.0;
    pn.pick(CAB, bx, cy + 20.0, 150.0);
    pn.pick(CAB_MIC, bx + 164.0, cy + 20.0, 150.0);
    pn.slider(HORN, bx, cy + 66.0, 150.0);
    pn.slider(CAB_FAR, bx + 164.0, cy + 66.0, 150.0);
    pn.text(bx, cy + 96.0, 10.5, Al::Left, th.dim, "Drag the pink microphone in front of the cone.");
    let b = &BASSES[pn.pick_of(BASS).min(BASSES.len() - 1)];
    pn.group(788.0, Y, 356.0, H, "Microphone and room");
    pn.pick(MIC, 802.0, Y + 46.0, 140.0);
    if b.air == 0.0 {
        pn.text(802.0, Y + 88.0, 10.5, Al::Left, th.dim, "Solid wood: only hollow");
        pn.text(802.0, Y + 102.0, 10.5, Al::Left, th.dim, "and upright basses have");
        pn.text(802.0, Y + 116.0, 10.5, Al::Left, th.dim, "air for a microphone.");
    } else {
        pn.text(802.0, Y + 88.0, 10.5, Al::Left, th.dim, "The body speaks into");
        pn.text(802.0, Y + 102.0, 10.5, Al::Left, th.dim, "this microphone.");
    }
    pn.knobs(&[AIR as usize, DISTANCE as usize], 996.0, Y + 64.0, 26.0, 96.0);
    pn.knobs(&[BRIGHT as usize, ROOM as usize, ROOM_SIZE as usize, LEVEL as usize], 840.0, Y + 172.0, 26.0, 84.0);
}

fn keyboard(pn: &mut Panel) {
    let (x, y, w, h) = (16.0, 552.0, 1128.0, 76.0);
    let (low, high) = (12u8, 84u8);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
    let step = w / whites;
    let place = |k: u8| x + (low..k).filter(|j| !black(*j)).count() as f32 * step;
    let zone = |pn: &Panel, a: u8, b: u8, color: Color32, name: &str| {
        let (l, r) = (place(a), place(b) + if black(b) { step * 0.5 } else { step });
        pn.fill(l + 1.0, y - 16.0, r - l - 2.0, 12.0, 3.0, clear(color, 0.85));
        pn.text(0.5 * (l + r), y - 10.0, 9.5, Al::Mid, rgb(0x060a18), name);
    };
    if pn.pick_of(MODE) == 1 {
        zone(pn, 12, 21, PINK, "variations");
        zone(pn, 23, 84, BLUE, "chords for the line: the bass finds its own octave");
    } else {
        let open = TUNINGS[pn.pick_of(TUNING).min(TUNINGS.len() - 1)].1;
        let (a, b) = open.iter().filter(|o| **o >= 0).fold((99, 0), |m, o| (m.0.min(*o), m.1.max(*o)));
        if pn.pick_of(SWITCHES) < 2 {
            zone(pn, 12, 21, PINK, "key switches");
        }
        zone(pn, a.clamp(23, 80) as u8, (b + 24).clamp(24, 84) as u8, AMBER, "the bass");
    }
    pn.keys(x, y, w, h, low, high);
}

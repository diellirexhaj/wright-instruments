//! The face of Fretwright: a close look at the guitar that plays, with strings that move, the
//! grip of the left hand, and a pick that can be dragged between bridge and neck.

use super::P::*;
use super::guitars::*;
use super::{EACH, FIRST_SWITCH, STRUM_KEYS, SWITCH_NAMES, chords, patterns};
use wright_core::NOTES;
use wright_core::face::*;

/// Nut and bridge in the picture.
const NUT: f32 = 44.0;
const BRIDGE: f32 = 1036.0;
const TALL: f32 = 262.0;
const MID: f32 = 131.0;
const GAP: f32 = 25.0;

const CREAM: Color32 = rgb(0xf3e3c0);

fn fret_x(f: f32) -> f32 {
    NUT + (BRIDGE - NUT) * (1.0 - (-f / 12.0).exp2())
}

/// Centre, middle and edge of the finish, for every guitar.
fn finish(g: usize) -> [Color32; 3] {
    let c = |a, b, d| [rgb(a), rgb(b), rgb(d)];
    match g {
        0 => c(0xf2b04c, 0xc45f1d, 0x2a0f08),
        1 => c(0xf0c987, 0xdda75c, 0xb87a35),
        2 => c(0xf5c766, 0xd98a2e, 0x6b2f10),
        3 => c(0xc98a4b, 0x9b5a2a, 0x57290f),
        4 => c(0xefbd62, 0xbd4a1c, 0x3a0d0c),
        5 => c(0xe09a52, 0xc87637, 0x934a1d),
        6 => c(0xf4d596, 0xe6b768, 0xc58c3e),
        7 => c(0xeeb45a, 0xcf8230, 0x7d3f14),
        8 => c(0xe9a13a, 0x9c3f16, 0x1c0a07),
        9 => c(0xe3e6ea, 0xa9aeb6, 0x5b6068),
        10 => c(0xa8672f, 0x6d3a18, 0x2b1409),
        11 => c(0x9fd8c6, 0x7cc1ad, 0x5a9d8b),
        12 => c(0xf0b23e, 0xc0471b, 0x4a0d10),
        13 => c(0xf3d78c, 0xe5bd62, 0xc8973a),
        14 => c(0xd9b04a, 0xb98a2a, 0x7e5a14),
        15 => c(0xd1382e, 0xa51d1d, 0x4b0a0d),
        16 => c(0xe8a950, 0xa9571f, 0x31130a),
        17 => c(0x8fb7cf, 0x5f8fae, 0x2e5470),
        18 => c(0xd8432f, 0xb32a20, 0x650f10),
        19 => c(0x4a4d55, 0x2b2d33, 0x121317),
        _ => c(0xcfe0e6, 0x8fb2bf, 0x4c7280),
    }
}

pub fn draw(pn: &mut Panel) {
    picture(pn);
    let names = ["Playing", "Guitar", "Each string", "Hands", "Sound"];
    for (k, name) in names.iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, 16.0 + k as f32 * 98.0, 272.0, 94.0, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    let th = pn.th;
    let g = pn.pick_of(GUITAR).min(GUITARS.len() - 1);
    pn.title(518.0, 285.0, 17.0, Al::Left, th.ink, GUITARS[g].name);
    let coil = pn.pick_of(COIL);
    let strings = pn.pick_of(STRINGS_);
    let st = STRINGS[if strings == 0 { GUITARS[g].strings } else { strings - 1 }.min(STRINGS.len() - 1)].name;
    let sounds = if GUITARS[g].electric {
        COILS[if coil == 0 { GUITARS[g].coil } else { coil - 1 }.min(COILS.len() - 1)].0
    } else {
        "with microphones"
    };
    let line = format!(
        "{} strings, {}, {}",
        st.to_lowercase(),
        TUNINGS[pn.pick_of(TUNING).min(TUNINGS.len() - 1)].0.to_lowercase(),
        sounds.to_lowercase()
    );
    pn.text(1144.0, 285.0, 11.5, Al::Right, th.dim, &line);
    match pn.num("tab") as usize {
        0 => playing(pn),
        1 => guitar(pn),
        2 => each(pn),
        3 => hands(pn),
        _ => sound(pn),
    }
    keyboard(pn);
}

// -------------------------------------------------------------------------------- the picture

fn picture(pn: &mut Panel) {
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(0.0, 0.0, 1160.0, TALL));
    let g = pn.pick_of(GUITAR).min(GUITARS.len() - 1);
    let guitar = GUITARS[g];
    let [light_, mid, edge] = finish(g);
    pn.grad(0.0, 0.0, 1160.0, TALL, 0.0, rgb(0x120a06), rgb(0x24150c));
    // Soft light on the wall behind.
    pn.glow(300.0, 40.0, 420.0, clear(rgb(0xf0a63c), 0.07));
    // The body: a large round, cut off by the window.
    let c = pn.at(1166.0, MID);
    pn.p.circle_filled(c + vec2(-8.0, 6.0), 566.0, Color32::from_black_alpha(110));
    draw::disc(&pn.p, c, 562.0, |_, t| shade(edge, -0.25 * t));
    draw::disc(
        &pn.p,
        c,
        554.0,
        |_, t| if t < 0.5 { between(light_, mid, t * 1.2) } else { between(mid, edge, ((t - 0.5) * 2.0).powf(1.5)) },
    );
    pn.p.circle_stroke(c, 553.0, line_of(3.0, CREAM));
    pn.p.circle_stroke(c, 549.0, line_of(1.2, rgb(0x1a0e08)));
    if !matches!(g, 9 | 11 | 17 | 19 | 20) {
        // Grain of the wood.
        for k in 0..64 {
            let y = k as f32 * 4.2 + 1.5 * ((k * 7919 % 13) as f32 / 13.0);
            let a = 0.05 + 0.10 * ((k * 104_729 % 17) as f32 / 17.0);
            let half = (549.0f32.powi(2) - (y - MID).powi(2)).max(0.0).sqrt();
            pn.line((1166.0 - half, y), (1160.0, y + 0.7), 0.9, clear(rgb(0x3a1606), a));
        }
    }
    pn.glow(980.0, -30.0, 300.0, clear(Color32::WHITE, 0.13));
    if guitar.electric {
        plank(pn, g);
    } else {
        hole(pn, g);
    }
    neck(pn);
    bridge(pn, &guitar);
    strings(pn, &guitar);
    pick(pn, &guitar);
    // What is played, in the corner above the neck.
    let mode = pn.pick_of(MODE);
    if mode > 0 {
        let root = pn.probe(20);
        let name = if root < 0.0 { "play a chord".to_string() } else { chord_name(pn) };
        let size = if root < 0.0 { 15.0 } else { 27.0 };
        pn.title(48.0, 27.0, size, Al::Left, if root < 0.0 { clear(CREAM, 0.45) } else { rgb(0xffd58a) }, &name);
    } else {
        pn.title(48.0, 27.0, 17.0, Al::Left, clear(CREAM, 0.75), SWITCH_NAMES[(pn.probe(24) as usize).min(8)]);
    }
    pn.p = whole;
    pn.fill(0.0, TALL, 1160.0, 1.5, 0.0, rgb(0x0a0503));
}

fn line_of(w: f32, c: Color32) -> (f32, Color32) {
    (w, c)
}

fn chord_name(pn: &Panel) -> String {
    let (root, kind, bass) = (pn.probe(20) as usize % 12, pn.probe(21) as usize, pn.probe(22) as usize % 12);
    let kind = chords::TYPES.get(kind).map_or("?", |t| t.0);
    if bass == root { format!("{}{kind}", NOTES[root]) } else { format!("{}{kind}/{}", NOTES[root], NOTES[bass]) }
}

fn hole(pn: &Panel, g: usize) {
    let c = pn.at(806.0, MID);
    match g {
        8 => {
            // Two long openings, as on a violin.
            for up in [-1.0f32, 1.0] {
                let y = MID + up * 104.0;
                let points: Vec<(f32, f32)> = (0..=24)
                    .map(|k| {
                        let t = k as f32 / 24.0 - 0.5;
                        (846.0 + 190.0 * t, y + up * -11.0 * (t * 6.0).sin())
                    })
                    .collect();
                pn.path(&points, 13.0, rgb(0x100704));
                pn.circle(points[0].0, points[0].1, 11.0, rgb(0x100704));
                pn.circle(points[24].0, points[24].1, 11.0, rgb(0x100704));
            }
        }
        9 => {
            // The cover of the cone.
            let c = pn.at(930.0, MID);
            draw::disc(&pn.p, c, 128.0, |a, t| shade(rgb(0xc8ccd2), 0.28 * (a * 25.13 + 0.8).cos() * (0.3 + 0.7 * t) + 0.05));
            pn.p.circle_stroke(c, 127.0, line_of(2.0, rgb(0x3c4046)));
            pn.p.circle_stroke(c, 92.0, line_of(1.5, clear(rgb(0x3c4046), 0.6)));
            for k in 0..8 {
                let a = (k as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
                for (r, w) in [(110.0f32, 7.0), (76.0, 9.0), (56.0, 6.0)] {
                    pn.p.circle_filled(draw::around(c, r, a), w, rgb(0x15171a));
                    pn.p.circle_filled(draw::around(c, r, a + 0.24), w * 0.6, rgb(0x15171a));
                }
            }
        }
        _ => {
            let r = if g == 7 { 58.0 } else { 78.0 };
            for (k, (w, color)) in
                [(4.0, rgb(0x20100a)), (2.0, CREAM), (7.0, rgb(0x7a3a16)), (2.0, CREAM), (3.0, rgb(0x20100a))].into_iter().enumerate()
            {
                pn.p.circle_stroke(c, r + 20.0 - k as f32 * 4.4, line_of(w, color));
            }
            for k in 0..44 {
                let a = k as f32 / 44.0 * std::f32::consts::TAU;
                pn.p.circle_filled(draw::around(c, r + 11.2, a), 1.7, if k % 2 == 0 { rgb(0xe9cf9a) } else { rgb(0x2f8f86) });
            }
            draw::disc(&pn.p, c, r, |a, t| {
                between(rgb(0x0b0504), rgb(0x3c2010), (0.55 * (0.5 - 0.5 * (a * std::f32::consts::TAU).sin()) * t).clamp(0.0, 1.0))
            });
            // A brace that shows inside.
            pn.fill(790.0, MID - r * 0.8, 9.0, r * 1.6, 1.0, clear(rgb(0x6b4322), 0.35));
            if g != 5 && g != 6 {
                pn.shape(&[(838.0, 216.0), (930.0, 214.0), (962.0, 262.0), (850.0, 262.0)], clear(rgb(0x1a0a06), 0.75));
            }
        }
    }
}

/// The front of an electric guitar with its coils.
fn plank(pn: &mut Panel, g: usize) {
    if matches!(g, 15 | 16 | 17) {
        for up in [-1.0f32, 1.0] {
            let points: Vec<(f32, f32)> = (0..=20)
                .map(|k| {
                    let t = k as f32 / 20.0 - 0.5;
                    (838.0 + 150.0 * t, MID + up * 113.0 + up * -8.0 * (t * 6.0).sin())
                })
                .collect();
            pn.path(&points, 10.0, rgb(0x0d0605));
        }
    }
    let guard = match g {
        11 => Some(rgb(0xf6efdf)),
        13 => Some(rgb(0x18120f)),
        12 | 18 => Some(rgb(0xefdfb8)),
        14 => Some(rgb(0xf4e8cb)),
        _ => None,
    };
    if let Some(c) = guard {
        pn.shape(&[(716.0, 190.0), (1010.0, 206.0), (1062.0, 236.0), (1074.0, 262.0), (742.0, 262.0)], shade(c, -0.12));
        pn.shape(&[(717.0, 192.0), (1008.0, 208.0), (1058.0, 237.0), (1069.0, 262.0), (745.0, 262.0)], c);
        for (x, y) in [(734.0, 206.0), (996.0, 220.0), (1050.0, 246.0)] {
            pn.screw(x, y, 3.6);
        }
    }
    let kind = match pn.pick_of(COIL) {
        0 => GUITARS[g].coil,
        c => c - 1,
    };
    let chosen = SWITCHED[pn.pick_of(SELECTOR).min(6)];
    for k in 0..3 {
        let x = BRIDGE - (BRIDGE - NUT) * COIL_PLACES[k];
        let on = chosen[k] != 0.0;
        let (w, h) = (
            if matches!(kind, 3 | 4 | 6) {
                44.0
            } else if kind == 5 {
                34.0
            } else {
                20.0
            },
            158.0,
        );
        let shell = match kind {
            0 | 1 => rgb(0xf5efe2),
            2 => rgb(0x15110e),
            3 => rgb(0xc6cacf),
            4 => rgb(0x16161a),
            5 => rgb(0xd8b45a),
            _ => rgb(0x202126),
        };
        pn.fill(x - w / 2.0 - 2.0, MID - h / 2.0 + 3.0, w + 6.0, h + 2.0, 7.0, Color32::from_black_alpha(120));
        pn.grad(x - w / 2.0, MID - h / 2.0, w, h, 6.0, shade(shell, 0.12), shade(shell, -0.14));
        if kind == 5 {
            for j in 0..9 {
                pn.shape(
                    &[
                        (x - 11.0, MID - 66.0 + j as f32 * 15.0),
                        (x, MID - 73.0 + j as f32 * 15.0),
                        (x + 11.0, MID - 66.0 + j as f32 * 15.0),
                        (x, MID - 59.0 + j as f32 * 15.0),
                    ],
                    rgb(0x6d5117),
                );
            }
        } else if kind < 5 {
            for s in 0..6 {
                let y = MID + (s as f32 - 2.5) * GAP;
                let xs: &[f32] = if w > 30.0 { &[-10.0, 10.0] } else { &[0.0] };
                for o in xs {
                    pn.circle(x + o, y, 4.0, rgb(0x3b3d42));
                    pn.circle(x + o - 0.8, y - 0.8, 2.6, rgb(0xb9bec4));
                }
            }
        }
        if on {
            pn.frame(x - w / 2.0 - 3.0, MID - h / 2.0 - 3.0, w + 6.0, h + 6.0, 8.0, 2.0, clear(rgb(0xffc861), 0.95));
        } else {
            pn.fill(x - w / 2.0, MID - h / 2.0, w, h, 6.0, Color32::from_black_alpha(95));
        }
    }
}

fn neck(pn: &Panel) {
    let (top, h) = (MID - 78.0, 156.0);
    let end = 706.0;
    pn.fill(0.0, top + 8.0, end + 4.0, h + 4.0, 3.0, Color32::from_black_alpha(130));
    pn.grad(0.0, top, end, h, 2.0, rgb(0x4b2d1b), rgb(0x2f1a10));
    for k in 0..30 {
        let y = top + 3.0 + k as f32 * 5.1;
        pn.line((0.0, y), (end, y + 0.8 * ((k * 31 % 7) as f32 - 3.0)), 1.0, clear(rgb(0x160a05), 0.16 + 0.03 * (k % 4) as f32));
    }
    pn.line((0.0, top + 0.8), (end, top + 0.8), 1.6, CREAM);
    pn.line((0.0, top + h - 0.8), (end, top + h - 0.8), 1.6, CREAM);
    // Before the nut the head begins.
    pn.grad(0.0, top - 4.0, NUT - 6.0, h + 8.0, 0.0, rgb(0x23130b), rgb(0x130a06));
    pn.grad(NUT - 7.0, top - 1.0, 7.0, h + 2.0, 1.0, rgb(0xfffaf0), rgb(0xcdbf9f));
    for f in [3, 5, 7, 9, 12, 15, 17] {
        let x = 0.5 * (fret_x(f as f32) + fret_x(f as f32 - 1.0));
        let shell = [rgb(0xf0ece2), rgb(0xbfd8d4)];
        if f == 12 {
            pn.shape(&[(x - 8.0, MID - 38.0), (x, MID - 50.0), (x + 8.0, MID - 38.0), (x, MID - 26.0)], shell[0]);
            pn.shape(&[(x - 8.0, MID + 38.0), (x, MID + 26.0), (x + 8.0, MID + 38.0), (x, MID + 50.0)], shell[0]);
        } else {
            pn.shape(&[(x - 8.0, MID), (x, MID - 13.0), (x + 8.0, MID), (x, MID + 13.0)], shell[0]);
            pn.shape(&[(x - 8.0, MID), (x, MID - 13.0), (x, MID + 13.0)], shell[1]);
        }
    }
    let capo = pn.v(CAPO);
    for f in 1..=19 {
        let x = fret_x(f as f32);
        pn.fill(x - 1.0, top + 1.0, 4.4, h - 2.0, 1.0, Color32::from_black_alpha(120));
        pn.grad(x - 2.2, top + 1.0, 4.0, h - 2.0, 1.0, rgb(0xf0ead9), rgb(0x9c927d));
    }
    if capo > 0.0 {
        let x = 0.5 * (fret_x(capo) + fret_x(capo - 1.0)) + 4.0;
        pn.fill(x - 8.0, top - 8.0, 20.0, h + 20.0, 6.0, Color32::from_black_alpha(130));
        pn.grad(x - 10.0, top - 10.0, 19.0, h + 20.0, 6.0, rgb(0x4b4e54), rgb(0x17181b));
        pn.fill(x - 5.0, top - 6.0, 3.0, h + 12.0, 1.5, clear(Color32::WHITE, 0.25));
    }
}

fn bridge(pn: &Panel, g: &Guitar) {
    if g.electric {
        pn.fill(BRIDGE - 8.0, MID - 78.0, 46.0, 162.0, 4.0, Color32::from_black_alpha(120));
        pn.grad(BRIDGE - 10.0, MID - 82.0, 44.0, 162.0, 4.0, rgb(0xe3e6ea), rgb(0x858b93));
        for s in 0..6 {
            let y = MID + (s as f32 - 2.5) * GAP;
            pn.grad(BRIDGE - 6.0, y - 8.0, 26.0, 16.0, 2.0, rgb(0xf7f8f9), rgb(0xa1a7ae));
            pn.circle(BRIDGE + 26.0, y, 3.4, rgb(0x33363b));
        }
    } else if pn.pick_of(GUITAR) != 9 {
        pn.fill(BRIDGE - 14.0, MID - 104.0, 52.0, 214.0, 9.0, Color32::from_black_alpha(120));
        pn.grad(BRIDGE - 18.0, MID - 108.0, 50.0, 214.0, 9.0, rgb(0x4a2a18), rgb(0x241209));
        pn.grad(BRIDGE - 5.0, MID - 74.0, 7.0, 148.0, 2.0, rgb(0xfffaf0), rgb(0xcdbf9f));
        for s in 0..6 {
            let y = MID + (s as f32 - 2.5) * GAP;
            pn.circle(BRIDGE + 19.0, y + 1.5, 5.4, Color32::from_black_alpha(130));
            pn.circle(BRIDGE + 19.0, y, 4.8, rgb(0xefe4cb));
            pn.circle(BRIDGE + 19.0, y, 1.7, rgb(0x2b6f66));
        }
    } else {
        pn.grad(BRIDGE - 5.0, MID - 74.0, 9.0, 148.0, 3.0, rgb(0x5a3a22), rgb(0x2d190d));
    }
}

fn strings(pn: &mut Panel, g: &Guitar) {
    let mode = pn.pick_of(MODE);
    let st = match pn.pick_of(STRINGS_) {
        0 => g.strings,
        s => s - 1,
    }
    .min(STRINGS.len() - 1);
    let capo = pn.v(CAPO);
    let playing = pn.probe(20) >= 0.0;
    for s in 0..6 {
        // The highest string is drawn above, as in tablature.
        let y = MID + (2.5 - s as f32) * GAP;
        let level = pn.falling(("string", s), (pn.probe(s) * 5.0).sqrt().min(1.0));
        let held = pn.probe(12 + s) > 0.5;
        let fret = pn.probe(6 + s) + capo;
        let from = if held && fret > 0.0 {
            fret_x(fret)
        } else if capo > 0.0 {
            fret_x(capo)
        } else {
            NUT
        };
        let wound = s < STRINGS[st].wound;
        let thick = [3.4, 2.9, 2.4, 1.9, 1.5, 1.2][s];
        let color = match st {
            3 | 4 => {
                if wound {
                    rgb(0xd9cdb8)
                } else {
                    rgb(0xf6f1e4)
                }
            }
            5..=7 => {
                if wound {
                    rgb(0xc9ccd0)
                } else {
                    rgb(0xeef1f4)
                }
            }
            _ => {
                if wound {
                    rgb(0xd59a55)
                } else {
                    rgb(0xeef0f2)
                }
            }
        };
        let two = if g.twelve { 2 } else { 1 };
        for t in 0..two {
            let y = y + if two == 2 { t as f32 * 5.0 - 2.5 } else { 0.0 };
            let thick = if t == 1 { thick * 0.5 } else { thick };
            pn.line((0.0, y + 4.0), (BRIDGE, y + 5.0), thick, Color32::from_black_alpha(90));
            pn.line((0.0, y), (from, y), thick, shade(color, -0.12));
            if level > 0.02 {
                let swing = 7.0 * level * (1.0 + 0.5 * (2.5 - s as f32) / 5.0);
                let shape = |q: f32| {
                    (std::f32::consts::PI * q).sin()
                        + 0.35 * (std::f32::consts::PI * 2.0 * q + pn.time as f32 * 9.0).sin() * (std::f32::consts::PI * q).sin()
                };
                // The eye sees both ends of the swing.
                for side in [-1.0f32, 1.0] {
                    let points: Vec<_> = (0..=28)
                        .map(|k| {
                            let q = k as f32 / 28.0;
                            (from + (BRIDGE - from) * q, y + side * swing * shape(q))
                        })
                        .collect();
                    pn.path(&points, thick * 0.8, clear(shade(color, 0.1), 0.45));
                }
                let now = (pn.time as f32 * 47.0 + s as f32 * 1.7).sin();
                let points: Vec<_> = (0..=28)
                    .map(|k| {
                        let q = k as f32 / 28.0;
                        (from + (BRIDGE - from) * q, y + now * swing * shape(q))
                    })
                    .collect();
                pn.path(&points, thick * 2.4, clear(rgb(0xffca70), 0.22 * level));
                pn.path(&points, thick, shade(color, 0.15));
            } else {
                pn.line((from, y), (BRIDGE, y), thick, color);
            }
            if wound {
                pn.line((0.0, y - thick * 0.2), (BRIDGE, y - thick * 0.2), 0.7, clear(Color32::WHITE, 0.28));
            }
        }
        let grip = pn.probe(30 + s);
        if mode > 0 && playing && grip < 0.0 {
            pn.text(NUT - 22.0, y, 14.0, Al::Mid, rgb(0xd4532b), "×");
        } else if (mode > 0 && playing && grip == 0.0) || (held && fret <= capo) {
            pn.ring(NUT - 22.0, y, 5.0, 1.8, rgb(0xffd58a));
        }
        let shown = if mode > 0 && playing {
            grip + capo
        } else if held {
            fret
        } else {
            -1.0
        };
        if shown > capo {
            let x = 0.5 * (fret_x(shown) + fret_x((shown - 1.0).max(0.0)));
            let r = (0.5 * (fret_x(shown) - fret_x(shown - 1.0)) - 2.0).clamp(6.0, 11.0);
            pn.circle(x + 1.5, y + 3.0, r, Color32::from_black_alpha(130));
            draw::disc(&pn.p, pn.at(x, y), r, |a, t| shade(rgb(0xf0a63c), 0.2 - 0.25 * t - 0.12 * (a * std::f32::consts::TAU).sin()));
            pn.p.circle_stroke(pn.at(x, y), r, line_of(1.2, rgb(0x5b2a08)));
        }
    }
}

/// The pick sits where the string is plucked, and can be moved.
fn pick(pn: &mut Panel, g: &Guitar) {
    let place = (g.place * 2.2f32.powf(pn.v(PLACE))).clamp(0.025, 0.5);
    let x = BRIDGE - (BRIDGE - NUT) * place;
    let below = pn.probe(26) > 0.0 && pn.probe(27) > 0.0;
    let id = pn.ui.scope_id().with("pick moves");
    let y = pn.ui.ctx().animate_value_with_time(id, if below { 216.0 } else { 26.0 }, 0.09);
    let r = pn.touch("pick", pn.rect(x - 24.0, y - 24.0, 48.0, 48.0), Sense::drag());
    if r.dragged() {
        let to = ((BRIDGE - (x + r.drag_delta().x)) / (BRIDGE - NUT)).clamp(0.03, 0.5);
        pn.set(PLACE, ((to / g.place).ln() / 2.2f32.ln()).clamp(-1.0, 1.0));
    }
    let near = r.hovered() || r.dragged();
    let hand = match pn.pick_of(HAND) {
        0 => g.hand,
        h => h - 1,
    };
    let color = if matches!(hand, 0 | 1 | 6) {
        rgb(0xe8b48c)
    } else {
        [rgb(0xf4efe4), rgb(0xf4efe4), rgb(0xf7a21b), rgb(0xc8372b), rgb(0x26262b), rgb(0xe9d9b0)][hand.min(5)]
    };
    let drop = |o: f32, s: f32| -> Vec<(f32, f32)> {
        (0..36)
            .map(|k| {
                let a = k as f32 / 36.0 * std::f32::consts::TAU;
                let rad = 17.0 * s * (1.0 + 0.16 * (3.0 * a - std::f32::consts::FRAC_PI_2).sin());
                (x + o + rad * a.cos() * 0.92, y + o + rad * a.sin())
            })
            .collect()
    };
    pn.shape(&drop(3.0, 1.0), Color32::from_black_alpha(130));
    pn.shape(&drop(0.0, 1.0), shade(color, -0.15));
    pn.shape(&drop(-0.6, 0.86), if near { shade(color, 0.12) } else { color });
    pn.line((x - 5.0, y - 4.0), (x + 5.0, y - 4.0), 1.4, clear(Color32::BLACK, 0.3));
    pn.line((x - 3.5, y), (x + 3.5, y), 1.4, clear(Color32::BLACK, 0.3));
}

// -------------------------------------------------------------------------------- the pages

fn playing(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, 306.0, 268.0, 224.0, "How it is played");
    pn.choice(MODE, 28.0, 334.0, 244.0, 26.0);
    let mode = pn.pick_of(MODE);
    if mode == 0 {
        pn.pick(LEGATO, 30.0, 390.0, 112.0);
        pn.slider(REACH, 158.0, 396.0, 112.0);
        pn.pick(BENDS, 30.0, 436.0, 112.0);
        pn.slider(GLIDE, 158.0, 442.0, 112.0);
        pn.slider(RELEASE, 30.0, 492.0, 112.0);
        pn.slider(DYNAMICS, 158.0, 492.0, 112.0);
        switches(pn, 296.0, 306.0, 848.0, 224.0);
        return;
    }
    pn.pick(STYLE, 30.0, 390.0, 112.0);
    pn.pick(HOLD, 158.0, 390.0, 112.0);
    pn.slider(POSITION, 30.0, 438.0, 112.0);
    pn.slider(DYNAMICS, 158.0, 438.0, 112.0);
    pn.switch(ROOT_BASS, 30.0, 482.0);
    if mode == 1 {
        pn.switch(AUTO, 30.0, 508.0);
    }
    pattern(pn, 296.0, 306.0, 560.0, 224.0, mode == 2);
    pn.group(868.0, 306.0, 276.0, 224.0, "The strum");
    pn.knobs(&[SPREAD as usize, STROKE_TOUCH as usize, UP_LEVEL as usize], 914.0, 366.0, 24.0, 92.0);
    pn.knobs(&[ACCENT as usize, HUMAN as usize, PALM as usize], 914.0, 462.0, 24.0, 92.0);
    let _ = th;
}

/// One sign of a pattern as a guitarist writes it.
fn sign(pn: &Panel, x: f32, y: f32, w: f32, h: f32, c: u8, color: Color32) {
    let mid = x + w / 2.0;
    let arrow = |down: bool, tall: f32, color: Color32| {
        let (a, b) = (y + h / 2.0 - tall / 2.0, y + h / 2.0 + tall / 2.0);
        let (tip, tail, s) = if down { (b, a, -1.0) } else { (a, b, 1.0) };
        pn.line((mid, tail), (mid, tip + s * 6.0), 2.4, color);
        pn.shape(&[(mid - 5.5, tip + s * 8.0), (mid + 5.5, tip + s * 8.0), (mid, tip)], color);
    };
    let red = rgb(0xe0704a);
    let soft = clear(color, 0.6);
    let word = |t: &str, c: Color32| pn.title(mid, y + h / 2.0, (w * 0.62).min(16.0), Al::Mid, c, t);
    match c {
        b'D' => arrow(true, h * 0.76, color),
        b'd' => arrow(true, h * 0.48, soft),
        b'U' => arrow(false, h * 0.76, color),
        b'u' => arrow(false, h * 0.48, soft),
        b'M' | b'm' | b'n' => {
            arrow(c != b'n', h * if c == b'M' { 0.6 } else { 0.42 }, if c == b'M' { color } else { soft });
            pn.text(mid, y + 7.0, 7.5, Al::Mid, th_dim(pn), "PM");
        }
        b'X' => word("×", red),
        b'x' => word("×", clear(red, 0.65)),
        b'S' => pn.fill(mid - 4.5, y + h / 2.0 - 4.5, 9.0, 9.0, 1.0, soft),
        b'.' => pn.circle(mid, y + h / 2.0, 1.6, clear(color, 0.25)),
        b'q' => word("B1", color),
        b'w' => word("B2", color),
        b'e' => word("B3", color),
        b'c' => word("∴", soft),
        b'C' => word("∴", color),
        c => word(std::str::from_utf8(&[c]).unwrap_or(""), color),
    }
}

fn th_dim(pn: &Panel) -> Color32 {
    pn.th.dim
}

fn pattern(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, on: bool) {
    let th = pn.th;
    pn.group(x, y, w, h, "Pattern");
    if !on {
        // The right hand waits for its keys.
        pn.text(x + 14.0, y + 40.0, 12.0, Al::Left, th.ink, "The right hand plays with the keys above the chords, or three octaves lower:");
        let all = [
            ("C", "down"),
            ("C#", "down, palm"),
            ("D", "up"),
            ("D#", "other bass"),
            ("E", "string 6"),
            ("F", "string 5"),
            ("F#", "dead, down"),
            ("G", "string 4"),
            ("G#", "dead, up"),
            ("A", "string 3"),
            ("A#", "stop"),
            ("B", "string 2"),
            ("C", "string 1"),
        ];
        for (k, (note, what)) in all.iter().enumerate() {
            let (c, r) = (k % 5, k / 5);
            let (cx, cy) = (x + 14.0 + c as f32 * 107.0, y + 62.0 + r as f32 * 50.0);
            let key = STRUM_KEYS + k as u8;
            let held = pn.shared.is_held(key) || pn.shared.is_held(key - 48);
            if pn.button(&format!("{note}  {what}"), cx, cy, 102.0, 40.0, held) {
                pn.shared.click(key, 0.8);
                pn.shared.click(key, 0.0);
            }
        }
        return;
    }
    pn.pick_bare(GROOVE, x + 84.0, y + 8.0, 188.0);
    pn.pick_bare(START, x + 284.0, y + 8.0, 126.0);
    pn.choice(PACE, x + 418.0, y + 8.0, 130.0, 22.0);
    let groove = pn.pick_of(GROOVE);
    let own = groove == 0;
    let own_steps = pn.v(STEPS) as usize;
    let table = pn.shared.array("strokes").unwrap_or_else(|| super::default_strokes().iter().map(|x| *x as f32).collect());
    let (signs, beats): (Vec<u8>, f32) = if own {
        (
            (0..own_steps)
                .map(|i| patterns::SIGNS[(table.get(i).copied().unwrap_or(0.0) as usize).min(patterns::SIGNS.len() - 1)])
                .collect(),
            own_steps as f32 / [4.0, 3.0, 2.0][pn.pick_of(GRID).min(2)],
        )
    } else {
        let (s, b) = patterns::steps(groove - 1);
        (s.to_vec(), b)
    };
    let how = pn.probe(25) as usize;
    let n = signs.len();
    let per = (n as f32 / beats).round().max(1.0) as usize;
    let rows = if n > 18 { 2 } else { 1 };
    let cols = n.div_ceil(rows);
    let (gx, gy, gw, gh) = (x + 12.0, y + 40.0, w - 24.0, 78.0);
    pn.glass(gx, gy, gw, gh);
    let step = (gw - 10.0) / cols as f32;
    let tall = (gh - 8.0) / rows as f32;
    let now = pn.probe(23) as usize;
    let playing = pn.probe(20) >= 0.0;
    for (i, s) in signs.iter().enumerate() {
        let (c, r) = (i % cols, i / cols);
        let (cx, cy) = (gx + 5.0 + c as f32 * step, gy + 4.0 + r as f32 * tall);
        let here = playing && now == i;
        let base = if here {
            clear(th.accent, 0.35)
        } else if (i / per) % 2 == 0 {
            clear(th.ink, 0.07)
        } else {
            clear(th.ink, 0.03)
        };
        pn.fill(cx + 1.0, cy + 1.0, step - 2.0, tall - 2.0, 3.0, base);
        let shown = patterns::vary(*s, i, n, beats, how);
        sign(pn, cx, cy, step, tall, shown, if here { shade(th.accent, 0.4) } else { rgb(0xffd58a) });
        if own {
            let r = pn.touch(("stroke", i), pn.rect(cx, cy, step, tall), Sense::click());
            let turn = if r.clicked() {
                1
            } else if r.secondary_clicked() {
                patterns::SIGNS.len() - 1
            } else {
                0
            };
            if turn > 0 {
                let mut table = table.clone();
                table.resize(patterns::STEPS, 0.0);
                table[i] = ((table[i] as usize + turn) % patterns::SIGNS.len()) as f32;
                pn.shared.set_array("strokes", table);
                pn.mem.touched = true;
            }
        }
    }
    // Seven ways to play it, on the white keys from C5.
    let short = ["As it is", "Sparse", "Busy", "Muted", "Hits", "Fill", "Stops"];
    for (k, name) in short.iter().enumerate() {
        let bw = (w - 24.0) / 7.0;
        if pn.button(name, x + 12.0 + k as f32 * bw + 1.0, y + 124.0, bw - 2.0, 22.0, how == k) {
            pn.set(VARY, k as f32);
            pn.shared.click([72, 74, 76, 77, 79, 81, 83][k], 0.5);
            pn.shared.click([72, 74, 76, 77, 79, 81, 83][k], 0.0);
        }
    }
    pn.slider(SWING, x + 14.0, y + 176.0, 110.0);
    pn.pick(SWING_ON, x + 138.0, y + 172.0, 100.0);
    if own {
        pn.slider(STEPS, x + 256.0, y + 176.0, 110.0);
        pn.pick(GRID, x + 382.0, y + 172.0, 100.0);
        pn.text(x + 14.0, y + 211.0, 10.5, Al::Left, th.dim, "Click a step for the next sign, right click for the one before.");
    } else {
        pn.text(x + 256.0, y + 172.0, 10.5, Al::Left, th.dim, "The keys C to B above the chords choose how it is");
        pn.text(x + 256.0, y + 187.0, 10.5, Al::Left, th.dim, "played. C# stops, D# dead, F# one stroke, A# waits.");
        if pn.button("Copy into the drawn pattern", x + 14.0, y + 198.0, 190.0, 20.0, false) {
            let mut t: Vec<f32> = signs.iter().map(|c| patterns::SIGNS.iter().position(|s| s == c).unwrap_or(0) as f32).collect();
            t.resize(patterns::STEPS, 0.0);
            pn.shared.set_array("strokes", t);
            pn.set(STEPS, n as f32);
            pn.set(GRID, if per == 3 { 1.0 } else { 0.0 });
            pn.set(GROOVE, 0.0);
        }
    }
}

/// The keys far below the guitar and what they do.
fn switches(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "Key switches");
    pn.text(x + 120.0, y + 17.0, 11.0, Al::Left, th.dim, "the keys from C1 to A#1 change how the next notes are played");
    pn.pick_bare(FROM, x + w - 366.0, y + 8.0, 230.0);
    pn.pick_bare(SWITCHES, x + w - 126.0, y + 8.0, 114.0);
    let now = pn.probe(24) as usize;
    for (k, name) in SWITCH_NAMES.iter().enumerate() {
        let bw = (w - 28.0) / 6.0;
        let (c, r) = (k % 6, k / 6);
        let (bx, by) = (x + 14.0 + c as f32 * bw, y + 42.0 + r as f32 * 52.0);
        let key = FIRST_SWITCH + k as u8;
        if pn.button("", bx + 2.0, by, bw - 4.0, 46.0, now == k || pn.shared.is_held(key)) {
            pn.set(SWITCHES, 1.0);
            pn.shared.click(key, 0.8);
            pn.shared.click(key, 0.0);
        }
        let ink = if now == k || pn.shared.is_held(key) { rgb(0x1d1006) } else { th.ink };
        pn.text(bx + bw / 2.0, by + 17.0, 13.0, Al::Mid, ink, name);
        pn.text(bx + bw / 2.0, by + 34.0, 10.0, Al::Mid, clear(ink, 0.6), &format!("{}1", NOTES[k % 12]));
    }
    let bw = (w - 28.0) / 6.0;
    let bx = x + 14.0 + 5.0 * bw;
    pn.text(bx + 8.0, y + 112.0, 10.5, Al::Left, th.dim, "Mod wheel: vibrato");
    pn.text(bx + 8.0, y + 127.0, 10.5, Al::Left, th.dim, "Pedal: lets it ring");
    pn.knobs(
        &[
            VIB_DEPTH as usize,
            VIB_RATE as usize,
            VIB_SELF as usize,
            PICK_SPEED as usize,
            PALM as usize,
            SQUEAK as usize,
            LIFT as usize,
            SCRATCH as usize,
            EDGE as usize,
        ],
        x + 56.0,
        y + 176.0,
        18.0,
        92.0,
    );
}

/// A tiny guitar for the gallery.
fn small(pn: &Panel, x: f32, y: f32, s: f32, g: usize) {
    let [a, b, c] = finish(g);
    let e = GUITARS[g].electric;
    let at = |dx: f32, dy: f32| (x + dx * s, y + dy * s);
    // Head, neck.
    let (nx, ny) = at(-29.0, -1.6);
    pn.fill(nx, ny, 34.0 * s, 3.2 * s, 0.5, rgb(0x5a3620));
    let (hx, hy) = at(-36.0, -2.8);
    pn.fill(hx, hy, 8.0 * s, 5.6 * s, 1.0, rgb(0x2a160c));
    if g == 20 {
        let (bx, by) = at(2.0, -6.0);
        pn.grad(bx, by, 30.0 * s, 12.0 * s, 3.0, a, c);
    } else {
        let (ux, uy) = at(10.0, 0.0);
        let (lx, ly) = at(25.0, 0.0);
        let (ru, rl) = if e && !matches!(g, 15..=17) {
            (8.4, 9.8)
        } else if g == 3 {
            (8.0, 10.6)
        } else if matches!(g, 2 | 4 | 10) {
            (10.0, 14.0)
        } else {
            (9.4, 12.4)
        };
        pn.circle(ux + 1.0, uy + 2.0, ru * s, Color32::from_black_alpha(90));
        pn.circle(lx + 1.0, ly + 2.0, rl * s, Color32::from_black_alpha(90));
        draw::disc(&pn.p, pn.at(ux, uy), ru * s, |_, t| between(b, c, t * t));
        draw::disc(&pn.p, pn.at(lx, ly), rl * s, |_, t| between(a, c, t * t));
        pn.circle(x + 17.0 * s, y, 7.0 * s, between(a, b, 0.6));
        if e && !matches!(g, 16) {
            // Horns of the body.
            for up in [-1.0f32, 1.0] {
                let (tx, ty) = at(3.0, up * 7.6);
                pn.circle(tx, ty, 3.0 * s, b);
                pn.line((tx, ty), at(12.0, up * 5.0), 5.0 * s, b);
            }
        }
    }
    if e {
        for k in 0..if matches!(g, 11 | 18) { 3 } else { 2 } {
            let (px, py) = at(12.0 + k as f32 * if matches!(g, 11 | 18) { 5.0 } else { 9.0 }, -4.0);
            pn.fill(px, py, 3.0 * s, 8.0 * s, 0.6, rgb(0x1b1512));
        }
    } else if g == 8 {
        for up in [-1.0f32, 1.0] {
            pn.line(at(16.0, up * 6.0), at(26.0, up * 7.5), 1.6 * s, rgb(0x120805));
        }
    } else if g == 9 {
        let (px, py) = at(22.0, 0.0);
        pn.circle(px, py, 7.0 * s, rgb(0xe8ebef));
        pn.ring(px, py, 5.0 * s, 1.0, rgb(0x60656c));
    } else {
        let (px, py) = at(12.5, 0.0);
        pn.circle(px, py, 4.0 * s, rgb(0x120805));
        pn.ring(px, py, 4.6 * s, 0.8, CREAM);
    }
    let (px, py) = at(27.0, -4.0);
    pn.fill(px, py, 2.4 * s, 8.0 * s, 0.8, if e { rgb(0xc9ced4) } else { rgb(0x2a150b) });
    pn.line(at(-30.0, 0.0), at(28.0, 0.0), 0.7, clear(Color32::WHITE, 0.6));
}

fn guitar(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, 306.0, 756.0, 224.0, "");
    let now = pn.pick_of(GUITAR);
    for (g, one) in GUITARS.iter().enumerate() {
        let (c, r) = (g % 7, g / 7);
        let (x, y) = (24.0 + c as f32 * 106.0, 313.0 + r as f32 * 71.0);
        let t = pn.touch(("guitar", g), pn.rect(x, y, 102.0, 67.0), Sense::click());
        if t.clicked() {
            pn.set(GUITAR, g as f32);
        }
        if g == now {
            pn.grad(x, y, 102.0, 67.0, 6.0, clear(th.accent, 0.34), clear(th.accent, 0.16));
            pn.frame(x, y, 102.0, 67.0, 6.0, 1.5, th.accent);
        } else if t.hovered() {
            pn.fill(x, y, 102.0, 67.0, 6.0, clear(th.ink, 0.08));
        }
        small(pn, x + 50.0, y + 27.0, 1.24, g);
        pn.text(
            x + 51.0,
            y + 58.0,
            if one.name.len() > 19 { 8.8 } else { 10.0 },
            Al::Mid,
            if g == now { th.ink } else { th.dim },
            one.name,
        );
    }
    pn.group(784.0, 306.0, 360.0, 224.0, "Strings and wood");
    pn.pick(STRINGS_, 798.0, 351.0, 104.0);
    pn.pick(TUNING, 912.0, 351.0, 116.0);
    pn.slider(CAPO, 1040.0, 357.0, 90.0);
    pn.knobs(&[AGE as usize, SYMPATHY as usize, ACTION as usize, DETUNE as usize], 832.0, 409.0, 20.0, 88.0);
    pn.knobs(&[SIZE as usize, BRIGHT as usize, RING as usize, LEVEL as usize], 832.0, 486.0, 20.0, 88.0);
}

/// The notes of the open strings, from the lowest.
fn open_strings(pn: &Panel) -> [i32; 6] {
    let g = GUITARS[pn.pick_of(GUITAR).min(GUITARS.len() - 1)];
    let turned = pn.shared.array(EACH[3].0).unwrap_or_default();
    let notes = TUNINGS[pn.pick_of(TUNING).min(TUNINGS.len() - 1)].1;
    std::array::from_fn(|s| notes[s] + g.pitch + pn.v(CAPO) as i32 + turned.get(s).copied().unwrap_or(0.0).round() as i32)
}

/// Four small boards with a bar for every string, the lowest on the left.
fn each(pn: &mut Panel) {
    let th = pn.th;
    let names = open_strings(pn).map(|n| format!("{}{}", NOTES[n.rem_euclid(12) as usize], n.div_euclid(12) - 1));
    for (k, (table, name, low, high)) in EACH.iter().enumerate() {
        let x = 16.0 + k as f32 * 284.0;
        pn.group(x, 306.0, 276.0, 224.0, name);
        let (bx, by, bw, bh) = (x + 14.0, 340.0, 248.0, 142.0);
        pn.glass(bx, by, bw, bh);
        let zero = by + bh * high / (high - low);
        // The strings stand behind the bars, the low ones thicker.
        for s in 0..6 {
            let sx = bx + bw * (s as f32 + 0.5) / 6.0;
            pn.line((sx, by + 3.0), (sx, by + bh - 3.0), 3.2 - 0.45 * s as f32, clear(rgb(0xd8b06a), 0.34));
        }
        pn.line((bx, zero), (bx + bw, zero), 1.0, clear(th.ink, 0.25));
        let under = pn.bars(table, bx, by, bw, bh, 6, (*low, *high), 0.0, if k == 3 { th.second } else { th.accent });
        let set = pn.shared.array(table).unwrap_or_default();
        for (s, note) in names.iter().enumerate() {
            pn.text(bx + bw * (s as f32 + 0.5) / 6.0, 494.0, 10.5, Al::Mid, if under == Some(s) { th.ink } else { th.dim }, note);
        }
        let line = match under {
            Some(s) => {
                let x = set.get(s).copied().unwrap_or(0.0);
                match k {
                    0 => format!("{x:+.1} dB"),
                    3 => format!("{:+.0} semitones", x.round()),
                    _ => format!("{:+.0} %", 100.0 * x),
                }
            }
            None => [
                "Draw with the mouse, right button for the middle.",
                "Longer above the line, shorter below.",
                "Newer strings above, darker below.",
                "Any tuning you like; the grips follow.",
            ][k]
                .to_owned(),
        };
        pn.text(bx, 516.0, 10.0, Al::Left, th.dim, &line);
        if set.iter().any(|x| x.abs() > 0.01) && pn.button("Reset", x + 212.0, 312.0, 50.0, 18.0, false) {
            pn.shared.set_array(table, vec![0.0; 6]);
        }
    }
}

fn hands(pn: &mut Panel) {
    let th = pn.th;
    pn.group(16.0, 306.0, 558.0, 224.0, "Right hand");
    pn.pick(HAND, 32.0, 353.0, 128.0);
    pn.text(32.0, 396.0, 10.5, Al::Left, th.dim, "Drag the pick over the");
    pn.text(32.0, 410.0, 10.5, Al::Left, th.dim, "strings to move the hand.");
    stroke(pn, 32.0, 426.0, 128.0, 90.0);
    pn.knobs(&[PLACE as usize, EDGE as usize, ANGLE as usize, SCRATCH as usize], 214.0, 366.0, 25.0, 96.0);
    pn.knobs(&[PALM as usize, DYNAMICS as usize, PICK_SPEED as usize, HUMAN as usize], 214.0, 464.0, 25.0, 96.0);
    pn.group(586.0, 306.0, 558.0, 224.0, "Left hand");
    pn.pick(LEGATO, 602.0, 353.0, 128.0);
    pn.pick(BENDS, 602.0, 402.0, 128.0);
    pn.slider(REACH, 602.0, 452.0, 128.0);
    pn.slider(GLIDE, 602.0, 494.0, 128.0);
    pn.knobs(&[VIB_DEPTH as usize, VIB_RATE as usize, VIB_SELF as usize], 790.0, 366.0, 25.0, 112.0);
    pn.knobs(&[SQUEAK as usize, LIFT as usize, RELEASE as usize], 790.0, 464.0, 25.0, 112.0);
}

/// The string at the moment it is let go: a corner, more or less round.
fn stroke(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.glass(x, y, w, h);
    let g = GUITARS[pn.pick_of(GUITAR).min(GUITARS.len() - 1)];
    let place = (g.place * 2.2f32.powf(pn.v(PLACE))).clamp(0.03, 0.5);
    let hand = match pn.pick_of(HAND) {
        0 => g.hand,
        h => h - 1,
    }
    .min(HANDS.len() - 1);
    let round = (HANDS[hand].1 * 4f32.powf(-pn.v(EDGE)) * 0.16).clamp(0.01, 0.4);
    let at = |t: f32| {
        // Distance from the bridge, drawn on the right.
        let q = 1.0 - t;
        let a = if q < place { q / place } else { (1.0 - q) / (1.0 - place) };
        let d = ((q - place) / round).powi(2);
        a - round * 1.3 * (-d).exp() * (0.4 + 0.6 * a)
    };
    let points: Vec<(f32, f32)> = (0..=60)
        .map(|k| {
            let t = k as f32 / 60.0;
            (x + 8.0 + (w - 16.0) * t, y + h - 14.0 - (h - 34.0) * at(t).max(0.0))
        })
        .collect();
    pn.path(&points, 4.0, clear(th.accent, 0.25));
    pn.path(&points, 1.8, rgb(0xffd58a));
    pn.fill(x + w - 9.0, y + h - 24.0, 4.0, 16.0, 1.0, rgb(0xf1e6cd));
    pn.fill(x + 5.0, y + h - 24.0, 4.0, 16.0, 1.0, rgb(0xf1e6cd));
}

fn sound(pn: &mut Panel) {
    let th = pn.th;
    let g = GUITARS[pn.pick_of(GUITAR).min(GUITARS.len() - 1)];
    let route = match pn.pick_of(ROUTE) {
        0 if g.electric => 3,
        0 => 1,
        r => r,
    };
    let (mics, wire) = (matches!(route, 1 | 4), route >= 2);
    pn.group(16.0, 306.0, 330.0, 224.0, "");
    pn.text(30.0, 322.0, 10.5, Al::Left, th.dim, "You hear");
    pn.pick_bare(ROUTE, 86.0, 312.0, 130.0);
    if route == 4 {
        pn.slider(BLEND, 230.0, 322.0, 104.0);
    }
    pn.title(30.0, 352.0, 13.0, Al::Left, if mics { th.accent } else { th.dim }, "Microphones");
    pn.pick_bare(MIC, 126.0, 341.0, 90.0);
    pn.knobs(&[DISTANCE as usize, MIC_WIDTH as usize, ROOM as usize, ROOM_SIZE as usize], 54.0, 392.0, 17.0, 84.0);
    pn.line((26.0, 434.0), (336.0, 434.0), 1.0, th.line);
    pn.title(30.0, 450.0, 13.0, Al::Left, if wire { th.accent } else { th.dim }, "Pickups");
    pn.pick(COIL, 30.0, 478.0, 104.0);
    pn.pick(SELECTOR, 144.0, 478.0, 112.0);
    pn.knob(TONE, 306.0, 480.0, 17.0);
    if !wire {
        pn.fill(17.0, 435.0, 328.0, 94.0, 6.0, clear(th.panel, 0.55));
    }
    if !mics {
        pn.fill(17.0, 336.0, 328.0, 26.0, 0.0, clear(th.panel, 0.45));
    }
    amplifier(pn, 358.0, 306.0, 786.0, 224.0, route >= 3);
}

/// The amp: cloth in front, a panel with pointed knobs above it.
fn amplifier(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, on: bool) {
    let kind = pn.pick_of(AMP);
    let hide = [rgb(0x24252a), rgb(0xc9a566), rgb(0x1f2a24), rgb(0x18181a), rgb(0x3a0f12)][kind.min(4)];
    let front = [rgb(0xb8bcc2), rgb(0x7a4a22), rgb(0xd8b45a), rgb(0xd7b65c), rgb(0x1b1c20)][kind.min(4)];
    let dark = light(front) > 0.4;
    pn.surface(x, y, w, h, if kind == 1 { Surface::Tweed } else { Surface::Tolex }, hide);
    // Calms the grain, so that the writing on it can be read.
    pn.fill(x, y, w, h, 6.0, clear(shade(hide, -0.3), 0.5));
    pn.frame(x, y, w, h, 6.0, 2.0, shade(hide, -0.4));
    pn.surface(x + 12.0, y + 10.0, w - 24.0, 96.0, Surface::Brushed, front);
    pn.frame(x + 12.0, y + 10.0, w - 24.0, 96.0, 3.0, 1.0, shade(front, -0.4));
    // The controls stand on metal and need ink that can be read there.
    let old = pn.th;
    let (ink, dim) = if dark { (rgb(0x17120c), rgb(0x3a3024)) } else { (rgb(0xf6ecd8), rgb(0xd5c8b0)) };
    pn.th = Theme { ink, dim, ..old };
    let cap = if dark { rgb(0x1c1c1f) } else { rgb(0xe9dcc0) };
    for (k, p) in [BOOST, GAIN, BASS, MIDDLE, TREBLE, PRESENCE, MASTER, SPRING].into_iter().enumerate() {
        pn.knob_as(Knob::Chicken, cap, p, x + 58.0 + k as f32 * 82.0, y + 46.0, 21.0);
    }
    pn.th = old;
    pn.led(x + w - 40.0, y + 40.0, 8.0, rgb(0xff5a36), if on { 1.0 } else { 0.0 });
    pn.write(Face::Sans, x + w - 40.0, y + 66.0, 9.5, Al::Mid, ink, if on { "on" } else { "off" });
    // Cloth.
    let cloth = [rgb(0x4d5157), rgb(0x8a5b32), rgb(0x6d4a2a), rgb(0x24221f), rgb(0x141414)][kind.min(4)];
    let (cx, cy, cw, ch) = (x + 12.0, y + 114.0, 352.0, h - 124.0);
    pn.fill(cx, cy, cw, ch, 4.0, shade(cloth, -0.3));
    let count = [1, 2, 4, 1][pn.pick_of(CAB).min(3)];
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(cx, cy, cw, ch));
    let r = [44.0, 42.0, 40.0, 30.0][pn.pick_of(CAB).min(3)];
    for k in 0..count {
        let sx = cx + cw / 2.0 + (k as f32 - (count - 1) as f32 / 2.0) * 86.0;
        let sy = cy + ch / 2.0;
        draw::disc(&pn.p, pn.at(sx, sy), r, |a, t| {
            shade(cloth, if t > 0.9 { 0.12 } else { -0.22 + 0.16 * t } + 0.05 * (a * std::f32::consts::TAU).sin())
        });
        draw::disc(&pn.p, pn.at(sx, sy), r * 0.32, |_, t| shade(cloth, 0.06 - 0.10 * t));
    }
    for k in 0..60 {
        pn.line((cx + k as f32 * 6.0, cy), (cx + k as f32 * 6.0, cy + ch), 1.0, clear(shade(cloth, 0.3), 0.22));
    }
    for k in 0..18 {
        pn.line((cx, cy + k as f32 * 6.0), (cx + cw, cy + k as f32 * 6.0), 1.0, clear(shade(cloth, 0.3), 0.16));
    }
    // The microphone, which can be moved: across the cone, and away from it.
    let first = cx + cw / 2.0 - (count - 1) as f32 / 2.0 * 86.0;
    let (off, far) = (pn.v(CAB_OFF), pn.v(CAB_FAR));
    let (mx, my) = (first - off * r * 0.92, cy + ch / 2.0 + 4.0 + far * 30.0);
    pn.line((mx, my), (mx - 16.0, cy + ch + 20.0), 7.0, rgb(0x101012));
    pn.circle(mx + 1.0, my + 2.0, 9.0, Color32::from_black_alpha(140));
    draw::disc(&pn.p, pn.at(mx, my), 8.5, |a, t| shade(rgb(0xb7bcc2), 0.25 * (a * 25.0).cos() * t));
    pn.p = whole;
    let t = pn.touch("cab mic", pn.rect(cx, cy, cw, ch), Sense::drag());
    if t.dragged()
        && let Some(at) = t.interact_pointer_pos()
    {
        let q = at - pn.origin;
        pn.set(CAB_OFF, ((first - q.x) / (r * 0.92)).clamp(0.0, 1.0));
        pn.set(CAB_FAR, ((q.y - cy - ch / 2.0 - 4.0) / 30.0).clamp(0.0, 1.0));
    }
    pn.frame(cx, cy, cw, ch, 4.0, 2.0, shade(hide, 0.25));
    let bx = cx + cw + 10.0;
    pn.fill(bx, cy, x + w - 12.0 - bx, ch, 4.0, clear(rgb(0x120a06), 0.82));
    let right = Theme { ink: rgb(0xf6e7cd), dim: rgb(0xcbb394), ..old };
    pn.th = right;
    pn.pick(AMP, bx + 12.0, cy + 20.0, 116.0);
    pn.pick(CAB, bx + 138.0, cy + 20.0, 124.0);
    pn.pick(CAB_MIC, bx + 272.0, cy + 20.0, 116.0);
    pn.pick(WAH_KIND, bx + 12.0, cy + 66.0, 116.0);
    pn.slider(WAH, bx + 138.0, cy + 72.0, 124.0);
    pn.text(bx + 272.0, cy + 70.0, 10.0, Al::Left, right.dim, "Drag the microphone");
    pn.text(bx + 272.0, cy + 83.0, 10.0, Al::Left, right.dim, "in front of the cone.");
    pn.th = old;
    if !on {
        pn.fill(x, y, w, h, 6.0, clear(rgb(0x1c1109), 0.55));
    }
}

/// The piano keys, with coloured strips for what they do.
fn keyboard(pn: &mut Panel) {
    let (x, y, w, h) = (16.0, 556.0, 1128.0, 72.0);
    let (low, high) = (24u8, 100u8);
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (low..=high).filter(|k| !black(*k)).count() as f32;
    let step = w / whites;
    let place = |k: u8| x + (low..k).filter(|j| !black(*j)).count() as f32 * step;
    let zone = |pn: &Panel, a: u8, b: u8, color: Color32, name: &str| {
        let (l, r) = (place(a), place(b) + step);
        pn.fill(l + 1.0, y - 17.0, r - l - 2.0, 13.0, 3.0, color);
        pn.text(0.5 * (l + r), y - 10.5, 9.5, Al::Mid, if light(color) > 0.45 { rgb(0x1a0f07) } else { rgb(0xf6e7cd) }, name);
    };
    let red = rgb(0xa8412a);
    let gold = rgb(0xe0a040);
    let green = rgb(0x4c7a5a);
    if pn.pick_of(MODE) == 0 {
        let open = open_strings(pn);
        if pn.pick_of(SWITCHES) < 2 {
            zone(pn, 24, 34, red, "key switches");
        }
        let low = (open[0].clamp(35, 60)) as u8;
        zone(pn, low, (open[5] + 22).clamp(61, 100) as u8, gold, "the guitar");
    } else {
        zone(pn, 24, 36, red, "right hand");
        zone(pn, 37, 71, gold, "chords: one key is major, the black key below makes it minor, the white one a seventh");
        zone(pn, 72, 84, if pn.pick_of(MODE) == 1 { red } else { green }, if pn.pick_of(MODE) == 1 { "right hand" } else { "variations" });
        zone(pn, 85, 100, rgb(0x6a5a86), "single notes");
    }
    pn.keys(x, y, w, h, low, high);
}

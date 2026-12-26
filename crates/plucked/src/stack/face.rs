//! The face of Basswright: a black head with a silver panel, tubes behind the cloth, and below it
//! whatever is worked on: the three bands, the pedals on the floor, the loudspeaker or the sliders.

use super::P::{self, *};
use super::{AMPS, BANDS, BESIDE, CABS, cab};
use wright_core::NOTES;
use wright_core::face::light::{self, Camera, P3, Scene, p3};
use wright_core::face::*;
use wright_dsp::{db, to_db};

const ORANGE: Color32 = rgb(0xff9a3c);
const RED: Color32 = rgb(0xe23b2e);
const YELLOW: Color32 = rgb(0xffd76a);

pub fn draw(pn: &mut Panel) {
    pn.grad(0.0, 0.0, 1180.0, 660.0, 0.0, rgb(0x1b1a1c), rgb(0x0f0f11));
    head(pn);
    for (k, name) in ["Three bands", "Pedals", "Loudspeaker", "Equaliser and room"].iter().enumerate() {
        let x = 16.0 + k as f32 * 176.0;
        let on = pn.num("tab") as usize == k;
        let r = pn.touch(("stack tab", k), pn.rect(x, 234.0, 170.0, 26.0), Sense::click());
        if r.clicked() {
            pn.set_num("tab", k as f32);
        }
        // Jewel lamps like those on a head.
        pn.circle(x + 12.0, 247.0, 6.5, rgb(0x050505));
        pn.circle(x + 12.0, 247.0, 4.6, if on { ORANGE } else { rgb(0x4a2a14) });
        if on {
            pn.glow(x + 12.0, 247.0, 20.0, clear(ORANGE, 0.6));
        }
        let c = if on {
            pn.th.ink
        } else if r.hovered() {
            ORANGE
        } else {
            pn.th.dim
        };
        pn.write(Face::Poster, x + 26.0, 247.0, 16.0, Al::Left, c, name);
    }
    pn.line((16.0, 264.0), (1164.0, 264.0), 1.0, pn.th.line);
    match pn.num("tab") as usize {
        0 => bands(pn),
        1 => floor(pn),
        2 => speaker(pn),
        _ => sliders(pn),
    }
}

// -------------------------------------------------------------------------------------- the head

fn head(pn: &mut Panel) {
    let whole = pn.rect(13.0, 7.0, 1154.0, 216.0);
    light::shadow(&pn.p, whole, 11.0, 12.0, 0.75);
    light::lit_box(&pn.p, whole, 11.0, rgb(0x222123), 0.30);
    light::texture(&pn.p, whole.shrink(2.0), 9.0, Surface::Tolex, 0.10);
    // The white cord around the front, which lies deeper than the box.
    let front = pn.rect(24.0, 16.0, 1132.0, 198.0);
    light::hollow(&pn.p, front, 7.0, rgb(0x0a0a0b), 10.0);
    pn.frame(23.0, 15.0, 1134.0, 200.0, 7.0, 3.0, rgb(0x6f6b60));
    pn.frame(23.0, 14.6, 1134.0, 200.0, 7.0, 1.3, rgb(0xd8d2c2));
    tubes(pn, 30.0, 22.0, 800.0, 104.0);
    tuner(pn, 842.0, 22.0, 308.0, 104.0);
    // Silver panel.
    let (x, y, w, h) = (30.0, 134.0, 1120.0, 74.0);
    pn.surface(x, y, w, h, Surface::Brushed, rgb(0xb9b8b3));
    pn.line((x, y), (x + w, y), 1.2, rgb(0xf0efe9));
    pn.line((x, y + h), (x + w, y + h), 1.2, rgb(0x55544f));
    for sx in [x + 8.0, x + w - 8.0] {
        pn.screw(sx, y + 9.0, 3.4);
        pn.screw(sx, y + h - 9.0, 3.4);
    }
    let th = pn.th;
    pn.th.ink = rgb(0x111112);
    pn.th.dim = rgb(0x34332f);
    pn.th.accent = RED;
    let on = pn.pick_of(AMP) > 0;
    pn.knob(INPUT, 74.0, 160.0, 17.0);
    for (k, p) in [GAIN, BASS, MIDDLE, TREBLE, PRESENCE, MASTER].iter().enumerate() {
        pn.knob(*p, 386.0 + k as f32 * 92.0, 160.0, 17.0);
    }
    pn.line((118.0, 142.0), (118.0, 200.0), 1.0, rgb(0x8a8983));
    pn.line((334.0, 142.0), (334.0, 200.0), 1.0, rgb(0x8a8983));
    pn.line((900.0, 142.0), (900.0, 200.0), 1.0, rgb(0x8a8983));
    pn.knob(DI, 954.0, 160.0, 17.0);
    pn.knob(LEVEL, 1054.0, 160.0, 17.0);
    if !on {
        pn.fill(336.0, y + 1.0, 562.0, h - 2.0, 0.0, clear(rgb(0xb9b8b3), 0.6));
    }
    pn.th = th;
    pn.pick_bare(AMP, 128.0, 142.0, 196.0);
    pn.pick_bare(AMP_GETS, 128.0, 174.0, 196.0);
}

/// Tubes behind black cloth. They glow, and flare up when the amp works.
fn tubes(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x, y, w, h, 3.0, rgb(0x0a0706), rgb(0x1c0f08));
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(x, y, w, h));
    let amp = pn.pick_of(AMP);
    let level = pn.falling("tubes", (pn.probe(9) * 1.5).min(1.0));
    let hot = if amp == 0 { 0.0 } else { 0.62 + 0.25 * pn.v(GAIN) * level + 0.3 * level };
    let glass = amp != 4;
    for k in 0..9 {
        let cx = x + 52.0 + k as f32 * 87.0;
        // Three small ones in front, six power tubes.
        let small = k < 3;
        let (tw, tall) = if small { (24.0, 62.0) } else { (42.0, 88.0) };
        let top = y + h - tall - 4.0;
        let flicker = 1.0 + 0.03 * ((pn.time as f32 * (7.0 + k as f32)).sin());
        let heat = hot * flicker;
        if heat > 0.0 {
            pn.glow(cx, top + tall * 0.55, tall * 0.9, clear(ORANGE, 0.75 * heat));
        }
        if !glass {
            // Transistors have cooling fins instead.
            for f in 0..5 {
                pn.grad(cx - 26.0 + f as f32 * 11.0, y + 30.0, 7.0, h - 34.0, 1.0, rgb(0x5a5a5c), rgb(0x1c1c1e));
            }
            continue;
        }
        // The glass is round: dark in the middle, light runs along both edges.
        let bulb = pn.rect(cx - tw / 2.0, top, tw, tall);
        light::field(&pn.p, bulb, tw * 0.46, 8, 3, |u, _| {
            let edge = (2.0 * u - 1.0).abs().powi(3);
            clear(between(rgb(0xffb070), rgb(0xd5e2e8), edge), 0.05 + 0.34 * edge)
        });
        // Grey plates, round as well, with the red hot wire between them.
        let plates = pn.rect(cx - tw * 0.31, top + tall * 0.24, tw * 0.62, tall * 0.54);
        light::field(&pn.p, plates, 2.5, 6, 2, |u, v| {
            let round = 1.0 - (2.0 * u - 0.75).powi(2);
            between(rgb(0x17161a), rgb(0x8d8a8c), 0.15 + 0.65 * round.max(0.0) - 0.22 * v)
        });
        pn.glow(cx, top + tall * 0.52, tall * 0.42, clear(rgb(0xff8a30), 0.75 * heat.min(1.2)));
        let wire = [pn.at(cx, top + tall * 0.21), pn.at(cx, top + tall * 0.81)];
        light::neon(&pn.p, &wire, 2.4, 12.0 * heat.clamp(0.1, 1.3), between(rgb(0x3a1d10), rgb(0xffb65a), heat.min(1.0)));
        for s in [-1.0, 1.0] {
            pn.fill(cx + s * tw * 0.19 - 1.0, top + tall * 0.27, 2.0, tall * 0.48, 1.0, clear(rgb(0xff7a2a), 0.85 * heat.min(1.0)));
            pn.fill(cx + s * tw * 0.36 - 0.7, top + tall * 0.16, 1.4, tall * 0.70, 0.7, clear(rgb(0xb8b4ae), 0.45));
        }
        // The silver getter at the top and light on the glass.
        pn.grad(cx - tw * 0.36, top + 3.0, tw * 0.72, tall * 0.16, 6.0, clear(rgb(0xf2f6f8), 0.75), clear(rgb(0xb8c0c4), 0.05));
        pn.fill(cx - tw * 0.40, top + tall * 0.16, 2.6, tall * 0.62, 1.3, clear(Color32::WHITE, 0.50));
        pn.fill(cx + tw * 0.33, top + tall * 0.24, 1.4, tall * 0.46, 0.7, clear(Color32::WHITE, 0.26));
        // The socket.
        light::lit_box(&pn.p, pn.rect(cx - tw * 0.58, y + h - 10.0, tw * 1.16, 12.0), 2.0, rgb(0x3b2a20), 0.8);
    }
    // Cloth.
    let mut gx = x;
    while gx < x + w {
        pn.line((gx, y), (gx, y + h), 1.0, Color32::from_black_alpha(46));
        gx += 5.0;
    }
    let mut gy = y;
    while gy < y + h {
        pn.line((x, gy), (x + w, gy), 1.0, Color32::from_black_alpha(34));
        gy += 5.0;
    }
    pn.fill(x + 12.0, y + 9.0, 210.0, 28.0, 3.0, Color32::from_black_alpha(190));
    pn.write(Face::Poster, x + 22.0, y + 23.0, 21.0, Al::Left, rgb(0xe9e4d6), AMPS[amp.min(AMPS.len() - 1)]);
    pn.p = whole;
    light::inner_shadow(&pn.p, pn.rect(x, y, w, h), 3.0, 14.0, 0.85);
    pn.frame(x, y, w, h, 3.0, 1.4, rgb(0x050505));
}

fn tuner(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.glass(x, y, w, h);
    let hz = pn.probe(1);
    let a4 = pn.v(TUNE_A);
    if hz > 0.0 {
        pn.set_num("tuner hz", hz);
        pn.set_num("tuner time", pn.time as f32);
    }
    let fresh = pn.time as f32 - pn.num("tuner time") < 1.2 && pn.num("tuner hz") > 0.0;
    let (cx, sy) = (x + w / 2.0, y + 70.0);
    for k in -10i32..=10 {
        let tx = cx + k as f32 * 13.0;
        let tall = if k == 0 {
            11.0
        } else if k % 5 == 0 {
            8.0
        } else {
            5.0
        };
        pn.line((tx, sy - tall), (tx, sy + tall), if k == 0 { 2.0 } else { 1.0 }, clear(pn.th.ink, if k == 0 { 0.7 } else { 0.25 }));
    }
    if fresh {
        let note = 69.0 + 12.0 * (pn.num("tuner hz") / a4).log2();
        let near = note.round();
        let cents = (note - near) * 100.0;
        let good = cents.abs() < 3.0;
        let c = if good { rgb(0x7ee08a) } else { ORANGE };
        pn.write(Face::Poster, cx, y + 28.0, 38.0, Al::Mid, c, NOTES[(near as i32).rem_euclid(12) as usize]);
        pn.text(cx + 34.0, y + 38.0, 12.0, Al::Left, pn.th.dim, &format!("{}", near as i32 / 12 - 1));
        pn.text(x + w - 12.0, y + 20.0, 11.0, Al::Right, pn.th.dim, &format!("{:.1} Hz", pn.num("tuner hz")));
        pn.text(x + w - 12.0, y + 38.0, 11.0, Al::Right, c, &format!("{cents:+.0} cents"));
        let px = cx + cents * 2.6;
        pn.glow(px, sy, 22.0, clear(c, 0.5));
        pn.fill(px - 2.5, sy - 13.0, 5.0, 26.0, 2.0, c);
    } else {
        pn.text(cx, y + 30.0, 12.0, Al::Mid, pn.th.dim, "Play a string to tune it");
    }
    pn.switch_named(MUTE, x + 12.0, y + 20.0, "Silent");
    let semis = pn.v(TRANSPOSE);
    pn.text(x + 12.0, y + h - 11.0, 11.0, Al::Left, pn.th.dim, "Transpose");
    for (dx, by, sign) in [(76.0, -1.0, "−"), (138.0, 1.0, "+")] {
        if pn.button(sign, x + dx, y + h - 20.0, 20.0, 17.0, false) {
            pn.set(TRANSPOSE, (semis.round() + by).clamp(-12.0, 12.0));
        }
    }
    pn.text(x + 117.0, y + h - 11.0, 12.0, Al::Mid, if semis.round() == 0.0 { pn.th.dim } else { ORANGE }, &format!("{semis:+.0}"));
    concert(pn, x + w - 12.0, y + h - 11.0);
}

/// Concert pitch of the tuner, to be pulled up and down.
fn concert(pn: &mut Panel, x: f32, y: f32) {
    let r = pn
        .touch("concert a", pn.rect(x - 58.0, y - 9.0, 62.0, 18.0), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeVertical)
        .on_hover_text("Concert A of the tuner. Drag it up or down, double-click for 440.");
    if r.dragged() {
        pn.set(TUNE_A, (pn.v(TUNE_A) - 0.2 * r.drag_delta().y).clamp(415.0, 466.0));
    }
    if r.double_clicked() {
        pn.set(TUNE_A, 440.0);
    }
    let c = if r.hovered() || r.dragged() { pn.th.ink } else { pn.th.dim };
    pn.text(x, y, 11.0, Al::Right, c, &format!("A = {:.0} Hz", pn.v(TUNE_A)));
}

// ----------------------------------------------------------------------------------- three bands

fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str, c: Color32) {
    let area = pn.rect(x, y, w, h);
    light::shadow(&pn.p, area, 7.0, 8.0, 0.6);
    pn.grad(x, y, w, h, 7.0, rgb(0x343338), rgb(0x1c1c20));
    light::rim(&pn.p, area.shrink(0.5), 7.0, 1.2, 0.22);
    pn.glow(x + 40.0, y + 21.0, 70.0, clear(c, 0.10));
    pn.fill(x + 7.0, y + 0.5, w - 14.0, 2.4, 1.2, c);
    pn.write(Face::Poster, x + 14.0, y + 21.0, 17.0, Al::Left, c, name);
}

fn bands(pn: &mut Panel) {
    let (x, y, w, h) = (16.0, 274.0, 1148.0, 134.0);
    let area = pn.rect(x, y, w, h);
    light::hollow(&pn.p, area, 8.0, rgb(0x0b0a0c), 14.0);
    let split = pn.on(SPLIT);
    let (a, b) = (pn.v(CROSS), pn.v(CROSS_TOP).max(pn.v(CROSS) * 1.6));
    let bands: [(Color32, f32, f32); 3] =
        [(RED, pn.v(LOW_LEVEL), pn.probe(5)), (ORANGE, pn.v(MID_LEVEL), pn.probe(6)), (YELLOW, pn.v(TOP_LEVEL), pn.probe(7))];
    hills(pn, (x, y, w, h), split, (a, b), bands);
    for (k, (p, f)) in [(CROSS, a), (CROSS_TOP, b)].into_iter().enumerate() {
        let fx = x + w * Panel::freq_place(f);
        let t =
            pn.touch(("cross", k), pn.rect(fx - 9.0, y, 18.0, h), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
        if t.dragged() {
            if let Some(q) = t.interact_pointer_pos() {
                let place = ((q.x - pn.origin.x - x) / w).clamp(0.0, 1.0);
                let (low, high) = if k == 0 { (60.0, 1000.0) } else { (500.0, 6000.0) };
                pn.set(p, (20.0 * 1000f32.powf(place)).clamp(low, high));
            }
        }
        let c = if t.hovered() || t.dragged() { pn.th.ink } else { clear(pn.th.ink, 0.55) };
        light::neon(&pn.p, &[pn.at(fx, y + 24.0), pn.at(fx, y + h - 4.0)], 1.6, 7.0, c);
        light::shadow(&pn.p, pn.rect(fx - 31.0, y + 5.0, 62.0, 19.0), 9.5, 4.0, 0.6);
        light::lit_box(&pn.p, pn.rect(fx - 31.0, y + 5.0, 62.0, 19.0), 9.5, rgb(0x3a393e), 0.7);
        pn.text(fx, y + 14.5, 11.0, Al::Mid, pn.th.ink, &if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.2} kHz", f / 1000.0) });
    }
    let (py, ph) = (418.0, 232.0);
    plate(pn, 16.0, py, 300.0, ph, "Low end", RED);
    pn.switch_named(SPLIT, 224.0, py + 21.0, "Split");
    pn.knobs(&[LOW_COMP as usize, LOW_WARM as usize, LOW_LEVEL as usize], 66.0, py + 80.0, 25.0, 100.0);
    pn.text(30.0, py + 148.0, 11.0, Al::Left, pn.th.dim, "held back");
    held(pn, 96.0, py + 144.0, 206.0, -pn.probe(8));
    pn.slider(CROSS, 30.0, py + 186.0, 272.0);
    let two = [
        ("Middle", ORANGE, MID_KIND, [MID_DRIVE, MID_TONE, MID_BLEND, MID_LEVEL], GRUNT, "Grunt: weight in the distortion"),
        ("Treble", YELLOW, TOP_KIND, [TOP_DRIVE, TOP_TONE, TOP_BLEND, TOP_LEVEL], ATTACK, "Attack: click of the strings"),
    ];
    for (k, (name, c, kind, all, choice, what)) in two.into_iter().enumerate() {
        let px = 326.0 + k as f32 * 424.0;
        plate(pn, px, py, 414.0, ph, name, c);
        pn.pick_bare(kind, px + 120.0, py + 10.0, 180.0);
        let cap = [rgb(0x9a4a1c), rgb(0x8a6a1c)][k];
        for (j, p) in all.into_iter().enumerate() {
            pn.knob_as(Knob::Chicken, cap, p, px + 56.0 + j as f32 * 100.0, py + 80.0, 25.0);
        }
        pn.text(px + 14.0, py + 150.0, 11.0, Al::Left, pn.th.dim, what);
        pn.choice(choice, px + 14.0, py + 164.0, 386.0, 26.0);
    }
    if !split {
        pn.fill(326.0, py, 838.0, ph, 5.0, clear(rgb(0x141416), 0.62));
        pn.text(745.0, py + 212.0, 12.0, Al::Mid, pn.th.ink, "Not split: the whole sound goes straight into the amp");
    }
}

/// The three bands as hills of light. Each one swells with what it hears, and rolls away to the
/// back. Not split, they are one long hill that swells with the whole sound.
fn hills(pn: &mut Panel, (x, y, w, h): (f32, f32, f32, f32), split: bool, (a, b): (f32, f32), bands: [(Color32, f32, f32); 3]) {
    const NX: usize = 97;
    const NZ: usize = 8;
    const DEEP: f32 = 150.0;
    let sway = pn.sway(pn.rect(x, y, w, h));
    let mut s = Scene::new(Camera::new(pn.at(x + w * 0.5, y + h - 16.0), 1.0).away(2600.0).turn(0.02 * sway.x, 0.34 + 0.06 * sway.y));
    s.ambient = 0.55;
    s.gloss = 0.45;
    let whole = pn.probe(9);
    let heard: [f32; 3] =
        std::array::from_fn(|k| pn.falling(("band", k), ((if split { bands[k].2 } else { whole }) * 1.6).clamp(0.0, 1.0)).sqrt());
    let low = |hz: f32, c: f32| 1.0 / (1.0 + (hz / c).powi(4));
    let time = pn.time as f32;
    // Height and colour of the front edge.
    let edge: Vec<(f32, Color32)> = (0..NX)
        .map(|i| {
            let t = i as f32 / (NX - 1) as f32;
            let hz = 20.0 * 1000f32.powf(t);
            let part = [low(hz, a), (1.0 - low(hz, a)) * low(hz, b), (1.0 - low(hz, a)) * (1.0 - low(hz, b))];
            let (mut high, mut c) = (0.0f32, [0.0f32; 3]);
            for k in 0..3 {
                let up = if split { ((bands[k].1 + 24.0) / 34.0).clamp(0.05, 1.0) } else { 0.72 };
                let swell = 0.62 + 0.38 * heard[k] * (1.0 + 0.10 * (time * (9.0 + 5.0 * k as f32) + t * (40.0 + 50.0 * k as f32)).sin());
                high += part[k] * up * swell;
                let color = if split { bands[k].0 } else { between(ORANGE, bands[k].0, 0.35) };
                let glow = 0.66 + 0.34 * heard[k];
                for (sum, v) in c.iter_mut().zip([color.r(), color.g(), color.b()]) {
                    *sum += part[k] * v as f32 * glow;
                }
            }
            // The valley where one band hands over to the next.
            let deep = if split { 1.0 - 1.35 * part.iter().fold(1.0, |m: f32, p| m - p * p).max(0.0) } else { 1.0 };
            // Every hill has its top in the middle of its band.
            let place = |hz: f32| Panel::freq_place(hz);
            let (from, to) = match (split, hz < a, hz < b) {
                (false, ..) => (-0.25, 1.25),
                (_, true, _) => (-0.25, place(a)),
                (_, _, true) => (place(a), place(b)),
                _ => (place(b), 1.25),
            };
            let dome = 0.72 + 0.28 * ((t - from) / (to - from).max(1e-3) * std::f32::consts::PI).sin();
            (high * deep * dome * (h - 34.0), Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8))
        })
        .collect();
    let at = |i: usize, z: f32| -> P3 {
        let t = i as f32 / (NX - 1) as f32;
        let back = z / DEEP;
        let roll = 0.10 * (t * 38.0 + back * 7.0 - time * 0.5).sin() * back;
        p3((t - 0.5) * w, edge[i].0 * ((1.0 - back * back) * (1.0 + roll)).max(0.0), -z)
    };
    s.sheet(NX, NZ, |i, j| at(i, j as f32 / (NZ - 1) as f32 * DEEP), |i, j| shade(edge[i].1, -0.10 * j as f32));
    // The cut at the front, clear towards the floor.
    s.bias = -200.0;
    for i in 0..NX - 1 {
        let (p, q) = (at(i, 0.0), at(i + 1, 0.0));
        let (c, d) = (edge[i].1, edge[i + 1].1);
        s.plain(
            [p, q, p3(q.x, 0.0, 0.0), p3(p.x, 0.0, 0.0)],
            [clear(c, 0.80), clear(d, 0.80), clear(shade(d, -0.6), 0.75), clear(shade(c, -0.6), 0.75)],
        );
    }
    // Lines along the hills, fainter towards the back, and light on the front edge.
    s.bias = -6.0;
    for j in 1..NZ - 2 {
        let z = j as f32 / (NZ - 1) as f32 * DEEP;
        for i in (0..NX - 2).step_by(2) {
            s.path(&[at(i, z), at(i + 2, z)], 1.0, clear(shade(edge[i].1, 0.5), 0.34 - 0.05 * j as f32));
        }
    }
    let cam = s.cam;
    let inside = pn.p.with_clip_rect(pn.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0));
    s.show(&inside);
    let front: Vec<Pos2> = (0..NX).map(|i| cam.see(at(i, 0.0)).0).collect();
    let part = |hz: f32| ((Panel::freq_place(hz) * (NX - 1) as f32) as usize).clamp(1, NX - 2);
    for (k, (from, to)) in [(0, part(a)), (part(a), part(b)), (part(b), NX - 1)].into_iter().enumerate() {
        if to > from {
            let color = if split { bands[k].0 } else { between(ORANGE, bands[k].0, 0.35) };
            light::neon(&inside, &front[from..=to], 2.2, 7.0 + 9.0 * heard[k], color);
        }
    }
    // The names of the frequencies stand on the hills.
    for (hz, name) in
        [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k"), (10000.0, "10k")]
    {
        let fx = x + w * Panel::freq_place(hz);
        if ((fx - x - w * Panel::freq_place(a)).abs() > 20.0) && ((fx - x - w * Panel::freq_place(b)).abs() > 20.0) {
            pn.text(fx, y + h - 8.0, 11.0, Al::Mid, pn.th.ink, name);
        }
    }
}

/// How far a compressor pulls down, from the right to the left.
fn held(pn: &Panel, x: f32, y: f32, w: f32, down: f32) {
    pn.fill(x, y, w, 7.0, 3.0, rgb(0x0c0c0e));
    let t = (down / 18.0).clamp(0.0, 1.0);
    pn.fill(x + w * (1.0 - t), y, w * t, 7.0, 3.0, ORANGE);
}

// ------------------------------------------------------------------------------------ the floor

struct Box_ {
    name: &'static str,
    color: Color32,
    /// The amount that the foot switch turns on, and how much it turns on.
    main: P,
    off: f32,
    on: f32,
    knobs: &'static [P],
    pick: Option<P>,
}

fn floor(pn: &mut Panel) {
    pn.surface(0.0, 266.0, 1180.0, 394.0, Surface::Wood, rgb(0x3b2a1f));
    let all = [
        Box_ { name: "Gate", color: rgb(0x8d9196), main: GATE, off: -90.0, on: -52.0, knobs: &[GATE, GATE_TIME], pick: None },
        Box_ { name: "Compressor", color: rgb(0x2f6fb5), main: COMP, off: 0.0, on: 0.5, knobs: &[COMP, COMP_MIX], pick: Some(COMP_KIND) },
        Box_ {
            name: "Octaves",
            color: rgb(0x6d4a9c),
            main: OCT_ONE,
            off: 0.0,
            on: 0.7,
            knobs: &[OCT_DRY, OCT_ONE, OCT_TWO, OCT_UP],
            pick: None,
        },
        Box_ {
            name: "Touch filter",
            color: rgb(0x3f8a4a),
            main: FOLLOW,
            off: 0.0,
            on: 0.8,
            knobs: &[FOLLOW, FOLLOW_TOUCH, FOLLOW_FROM, FOLLOW_RANGE, FOLLOW_SHARP, FOLLOW_BACK],
            pick: Some(FOLLOW_KIND),
        },
        Box_ {
            name: "Chorus",
            color: rgb(0x2c9aa0),
            main: CHORUS,
            off: 0.0,
            on: 0.5,
            knobs: &[CHORUS, CHORUS_RATE, CHORUS_DEPTH],
            pick: None,
        },
        Box_ { name: "Echo", color: rgb(0xc78a2a), main: ECHO, off: 0.0, on: 0.3, knobs: &[ECHO, ECHO_TIME, ECHO_BACK], pick: None },
    ];
    // The cable that joins them.
    pn.path(&[(0.0, 330.0), (1180.0, 330.0)], 7.0, rgb(0x0a0a0a));
    for (k, b) in all.iter().enumerate() {
        let (x, y, w, h) = (18.0 + k as f32 * 192.0, 278.0, 180.0, 368.0);
        let body = pn.rect(x, y, w, h);
        light::shadow(&pn.p, body, 11.0, 14.0, 0.85);
        light::lit_box(&pn.p, body, 11.0, shade(b.color, -0.08), 0.26);
        light::gloss(&pn.p, body.shrink(3.0), 9.0, 0.06);
        light::rim(&pn.p, body.shrink(1.0), 10.0, 2.0, 0.45);
        let on = if matches!(b.main, GATE) {
            pn.v(b.main) > -89.0
        } else if matches!(b.main, OCT_ONE) {
            pn.v(OCT_ONE) + pn.v(OCT_TWO) + pn.v(OCT_UP) > 0.0
        } else {
            pn.v(b.main) > 0.0
        };
        pn.write(Face::Poster, x + 14.0, y + 22.0, 19.0, Al::Left, rgb(0x0e0e10), b.name);
        pn.led(x + w - 18.0, y + 21.0, 5.0, RED, if on { 1.0 } else { 0.0 });
        let th = pn.th;
        pn.th.ink = rgb(0xfaf7ee);
        pn.th.dim = rgb(0xf0ecdf);
        pn.th.accent = YELLOW;
        for (j, p) in b.knobs.iter().enumerate() {
            pn.knob_as(Knob::Plastic, rgb(0x151517), *p, x + 48.0 + (j % 2) as f32 * 84.0, y + 66.0 + (j / 2) as f32 * 76.0, 19.0);
        }
        pn.th = th;
        if let Some(p) = b.pick {
            pn.pick_bare(p, x + 14.0, y + if b.knobs.len() > 4 { 274.0 } else { 134.0 }, w - 28.0);
        }
        // What the pedal does at this moment.
        match k {
            0 => held(pn, x + 14.0, y + 146.0, w - 28.0, -to_db(pn.probe(2).max(1e-4)) * 0.3),
            1 => held(pn, x + 14.0, y + 174.0, w - 28.0, -pn.probe(3)),
            3 => {
                let t = pn.falling("filter", pn.probe(4).clamp(0.0, 1.0));
                pn.fill(x + 14.0, y + 304.0, w - 28.0, 5.0, 2.0, rgb(0x0c0c0e));
                pn.fill(x + 14.0, y + 304.0, (w - 28.0) * t, 5.0, 2.0, YELLOW);
            }
            _ => {}
        }
        picture(pn, k, x + 20.0, y + 214.0, w - 40.0, 92.0, on);
        let (fx, fy) = (x + w / 2.0, y + h - 32.0);
        let r = pn.touch(("foot", k), pn.rect(fx - 19.0, fy - 19.0, 38.0, 38.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        pn.circle(fx, fy, 19.0, rgb(0x161618));
        light::rim_round(&pn.p, pn.at(fx, fy), 19.0, 1.4, 0.4);
        light::shadow_round(&pn.p, pn.at(fx, fy), 14.0, 5.0, 0.7);
        light::ball(&pn.p, pn.at(fx, fy), 14.0, shade(rgb(0xb4b7bc), if r.hovered() { 0.15 } else { 0.0 }), 0.9);
        if r.clicked() {
            if on {
                pn.set(b.main, b.off);
                if matches!(b.main, OCT_ONE) {
                    pn.set(OCT_TWO, 0.0);
                    pn.set(OCT_UP, 0.0);
                }
            } else {
                pn.set(b.main, b.on);
            }
        }
    }
}

/// What is printed on a pedal: a drawing of what it does to a wave.
fn picture(pn: &Panel, k: usize, x: f32, y: f32, w: f32, h: f32, on: bool) {
    let c = if on { rgb(0xfff4d8) } else { clear(rgb(0x0e0e10), 0.55) };
    let mid = y + h / 2.0;
    let wave = |a: &dyn Fn(f32) -> f32, thick: f32, c: Color32| {
        let points: Vec<(f32, f32)> = (0..=90)
            .map(|i| {
                let t = i as f32 / 90.0;
                (x + w * t, mid - 0.5 * h * a(t))
            })
            .collect();
        pn.path(&points, thick, c);
    };
    let turn = std::f32::consts::TAU;
    match k {
        // A note, and nothing after it.
        0 => {
            wave(&|t| if t < 0.55 { (turn * 11.0 * t).sin() * 0.85 * (1.0 - t) } else { 0.0 }, 2.0, c);
            pn.line((x + w * 0.55, y + 4.0), (x + w * 0.55, y + h - 4.0), 3.0, c);
        }
        // Peaks between two lines.
        1 => {
            wave(&|t| ((turn * 7.0 * t).sin() * 1.5 * (-2.0 * t).exp()).clamp(-0.48, 0.48), 2.0, c);
            for side in [-1.0, 1.0] {
                pn.line((x, mid + side * h * 0.31), (x + w, mid + side * h * 0.31), 1.4, clear(c, 0.6));
            }
        }
        // The same note, half as fast and half as fast again.
        2 => {
            wave(&|t| 0.62 + 0.22 * (turn * 8.0 * t).sin(), 1.6, c);
            wave(&|t| 0.25 * (turn * 4.0 * t).sin(), 2.2, c);
            wave(&|t| -0.62 + 0.28 * (turn * 2.0 * t).sin(), 3.0, c);
        }
        4 => {
            for j in 0..3 {
                let late = j as f32 * 0.055;
                wave(
                    &move |t| 0.6 * (turn * (2.0 * t - late) + 0.8 * (turn * t).sin() * j as f32 * 0.4).sin(),
                    2.4 - 0.6 * j as f32,
                    clear(c, 1.0 - 0.28 * j as f32),
                );
            }
        }
        5 => {
            for j in 0..5 {
                let size = 0.62f32.powi(j);
                let cx = x + 18.0 + j as f32 * (w - 36.0) / 4.4;
                pn.line((cx, mid - 0.45 * h * size), (cx, mid + 0.45 * h * size), 5.0 * size + 1.5, clear(c, 0.35 + 0.65 * size));
            }
        }
        _ => {}
    }
}

// ------------------------------------------------------------------------------ the loudspeaker

/// Cones across and down, their size against the largest, and whether there is a horn.
fn cones(which: usize) -> (usize, usize, f32, bool) {
    match which {
        1 => (2, 4, 0.62, false),
        2 => (2, 2, 0.86, false),
        3 => (2, 2, 0.80, true),
        4 => (2, 1, 0.94, true),
        5 => (2, 1, 1.05, false),
        6 => (1, 1, 1.45, false),
        7 => (1, 1, 1.72, false),
        8 => (2, 2, 1.0, false),
        _ => (0, 0, 1.0, false),
    }
}

fn speaker(pn: &mut Panel) {
    let which = pn.pick_of(CAB).min(CABS.len() - 1);
    let (x, y, w, h) = (16.0, 274.0, 452.0, 376.0);
    let outside = pn.rect(x, y, w, h);
    light::shadow(&pn.p, outside, 9.0, 12.0, 0.75);
    light::lit_box(&pn.p, outside, 9.0, rgb(0x222123), 0.30);
    light::texture(&pn.p, outside.shrink(2.0), 8.0, Surface::Tolex, 0.10);
    let (cx0, cy0, cw, ch) = (x + 16.0, y + 16.0, w - 32.0, h - 32.0);
    light::hollow(&pn.p, pn.rect(cx0, cy0, cw, ch), 5.0, rgb(0x121214), 16.0);
    pn.frame(cx0, cy0, cw, ch, 5.0, 1.4, rgb(0x8f8a7c));
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(cx0, cy0, cw, ch));
    let (cols, rows, size, horn) = cones(which);
    let level = pn.falling("cone", pn.probe(9).min(1.0));
    // Lying on its side when it is higher than wide.
    let (across, down) = if rows > cols { (rows, cols) } else { (cols, rows) };
    let r = 92.0 * size;
    let gap = (cw / across.max(1) as f32).min(r * 2.12);
    let row = (ch / down.max(1) as f32).min(r * 2.02);
    let r = r.min(gap * 0.48).min(row * 0.48);
    let push = 2.0 * level * (pn.time as f32 * 60.0).sin();
    let mut first = (cx0 + cw / 2.0, cy0 + ch / 2.0);
    for i in 0..across {
        for j in 0..down {
            let cx = cx0 + cw / 2.0 + (i as f32 - (across as f32 - 1.0) / 2.0) * gap;
            let cy = cy0 + ch / 2.0 + (j as f32 - (down as f32 - 1.0) / 2.0) * row;
            if i == across / 2 && j == 0 {
                first = (cx, cy);
            }
            cone(pn, cx, cy, r, push, level);
        }
    }
    if horn {
        let hx = cx0 + cw / 2.0;
        let hy = cy0 + ch / 2.0;
        pn.grad(hx - 42.0, hy - 21.0, 84.0, 42.0, 4.0, rgb(0x050505), rgb(0x3a3a3e));
        pn.frame(hx - 42.0, hy - 21.0, 84.0, 42.0, 4.0, 2.0, clear(ORANGE, 0.25 + 0.6 * pn.v(HORN)));
    }
    if which == 0 || which == CABS.len() - 1 {
        let (a, b) = if which == 0 {
            ("No loudspeaker", "The amp goes straight out, for a real cabinet or another plugin")
        } else {
            ("Your own response", "A WAV file with the response of a cabinet; left and right count as the two microphones")
        };
        pn.write(Face::Poster, cx0 + cw / 2.0, cy0 + ch / 2.0 - 34.0, 26.0, Al::Mid, ORANGE, a);
        pn.text(cx0 + cw / 2.0, cy0 + ch / 2.0 - 6.0, 11.0, Al::Mid, pn.th.dim, b);
        if which > 0 {
            let has = pn.shared.array("own").is_some_and(|a| a.len() > 65);
            pn.text(
                cx0 + cw / 2.0,
                cy0 + ch / 2.0 + 14.0,
                11.0,
                Al::Mid,
                if has { YELLOW } else { pn.th.ink },
                if has { "One is loaded" } else { "None is loaded yet" },
            );
            pn.p = whole.clone();
            if pn.button("Load a file", cx0 + cw / 2.0 - 60.0, cy0 + ch / 2.0 + 30.0, 120.0, 28.0, false) {
                pn.open_audio("own", 0.4);
            }
            pn.p = whole.with_clip_rect(pn.rect(cx0, cy0, cw, ch));
        }
    } else {
        // The two microphones in front of one cone: sideways is off the centre, down is away.
        let reach = r * 0.95;
        let there = if pn.pick_of(BESIDE_IT) > 0 { 1 } else { 2 };
        for (k, (off, far, c)) in [(OFF1, FAR1, ORANGE), (OFF2, FAR2, YELLOW)].into_iter().enumerate().take(there) {
            let s = if k == 0 { 1.0 } else { -1.0 };
            let (mx, my) = (first.0 + s * pn.v(off) * reach, first.1 + pn.v(far) * (ch - (first.1 - cy0) - 24.0).max(60.0) * 0.85);
            let t =
                pn.touch(("mic", k), pn.rect(mx - 16.0, my - 16.0, 32.0, 32.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
            if t.dragged() {
                let d = t.drag_delta();
                pn.set(off, (pn.v(off) + s * d.x / reach).clamp(0.0, 1.0));
                pn.set(far, (pn.v(far) + d.y / ((ch - (first.1 - cy0) - 24.0).max(60.0) * 0.85)).clamp(0.0, 1.0));
            }
            pn.line((mx, my + 12.0), (mx + s * 24.0, my + 150.0), 3.0, rgb(0x6c6c70));
            pn.glow(mx, my, 24.0, clear(c, 0.35));
            draw::disc(&pn.p, pn.at(mx, my), 13.0, |a, t| shade(rgb(0xb8babd), 0.25 * (a * std::f32::consts::TAU).sin() * -t));
            pn.ring(mx, my, 13.0, 2.0, c);
            pn.write(Face::Poster, mx, my, 13.0, Al::Mid, rgb(0x111113), ["1", "2"][k]);
        }
    }
    if pn.pick_of(BESIDE_IT) > 0 && which > 0 {
        beside(pn, cx0 + cw - 150.0, cy0 + ch - 136.0);
    }
    pn.p = whole;
    // Choice of boxes.
    for (k, name) in CABS.iter().enumerate() {
        let (bx, by) = (480.0 + (k % 5) as f32 * 137.6, 274.0 + (k / 5) as f32 * 32.0);
        if pn.button(name, bx, by, 133.6, 28.0, k == which) {
            pn.set(CAB, k as f32);
        }
    }
    let dim = which == 0 || which == CABS.len() - 1;
    // What the microphones hear.
    let (gx, gy, gw, gh) = (480.0, 346.0, 684.0, 112.0);
    pn.glass(gx, gy, gw, gh);
    pn.freq_grid(gx, gy, gw, gh);
    if !dim {
        for (k, (mic, off, far, c)) in [(MIC1, OFF1, FAR1, ORANGE), (MIC2, OFF2, FAR2, YELLOW)].into_iter().enumerate() {
            let spot = cab::Spot { mic: pn.pick_of(mic), off: pn.v(off) as f64, far: pn.v(far) as f64, horn: pn.v(HORN) as f64 };
            let share = if k == 0 { 1.0 - pn.v(BLEND) } else { pn.v(BLEND) };
            let other = pn.pick_of(BESIDE_IT);
            let curve = curve_of(pn, k, if k == 1 && other > 0 { other } else { which }, spot);
            pn.plot(gx, gy, gw, gh, curve.len(), clear(c, 0.30 + 0.7 * share), k == 0, |j| (curve[j] + 36.0) / 54.0);
        }
    }
    plate(pn, 480.0, 468.0, 218.0, 182.0, "First", ORANGE);
    plate(pn, 706.0, 468.0, 218.0, 182.0, "Second", YELLOW);
    for (k, (mic, off, far)) in [(MIC1, OFF1, FAR1), (MIC2, OFF2, FAR2)].into_iter().enumerate() {
        let px = 480.0 + k as f32 * 226.0;
        pn.pick_bare(mic, px + 82.0, 474.0, 126.0);
        pn.slider(off, px + 14.0, 540.0, 190.0);
        pn.slider(far, px + 14.0, 581.0, 190.0);
    }
    pn.text(720.0, 512.0, 11.0, Al::Left, pn.th.dim, "In front of");
    pn.pick_bare(BESIDE_IT, 788.0, 501.0, 126.0);
    pn.slider(BLEND, 494.0, 622.0, 190.0);
    pn.slider(APART, 720.0, 622.0, 190.0);
    plate(pn, 932.0, 468.0, 232.0, 182.0, "More", pn.th.ink);
    pn.pick_bare(CAB_GETS, 1006.0, 478.0, 148.0);
    pn.knobs(&[HORN as usize, SUB as usize], 994.0, 556.0, 25.0, 108.0);
}

/// One loudspeaker: basket with screws, rubber ring, paper cone that goes down to the dust cap.
/// It pushes to and fro with the sound.
fn cone(pn: &Panel, cx: f32, cy: f32, r: f32, push: f32, level: f32) {
    let turn = std::f32::consts::TAU;
    // How much a ring that looks up or down at this angle catches of the light from the upper left.
    let sun = |a: f32| (a * turn + 2.3).cos();
    let c = pn.at(cx, cy);
    light::shadow_round(&pn.p, c, r, 0.10 * r, 0.8);
    draw::disc(&pn.p, c, r, |a, _| shade(rgb(0x59595e), -0.10 - 0.34 * sun(a)));
    draw::disc(&pn.p, c, r * 0.93, |a, _| shade(rgb(0x2a2a2d), 0.12 * sun(a)));
    for k in 0..8 {
        let a = (k as f32 + 0.5) / 8.0 * turn;
        pn.circle(cx + r * 0.955 * a.cos(), cy + r * 0.955 * a.sin(), (r * 0.028).max(1.0), rgb(0xb5b5ba));
    }
    // The rubber ring stands out: its inner side looks away from its outer side.
    draw::disc(&pn.p, c, r * 0.89, |a, _| shade(rgb(0x3b3a3e), -0.06 - 0.30 * sun(a)));
    draw::disc(&pn.p, c, r * 0.83, |a, _| shade(rgb(0x2b2a2d), 0.20 * sun(a)));
    // The paper goes down into the dark.
    draw::disc(&pn.p, c, r * 0.77 + 0.3 * push, |a, t| {
        let rib = 0.035 * (t * 30.0).sin();
        shade(rgb(0x4a4540), 0.30 * sun(a) * t - 0.52 * (1.0 - t) - 0.08 + rib)
    });
    pn.glow(cx, cy, r * 0.75, clear(ORANGE, 0.16 * level));
    let cap = r * 0.29 + push;
    light::shadow_round(&pn.p, c, cap, 0.10 * r, 0.7);
    light::ball(&pn.p, c, cap, rgb(0x4e4d53), 0.55);
}

/// The second box, small, in the corner, with its microphone.
fn beside(pn: &mut Panel, x: f32, y: f32) {
    let k = pn.pick_of(BESIDE_IT);
    let (cols, rows, size, _) = cones(k);
    let (w, h) = (140.0, 126.0);
    pn.glow(x + w / 2.0, y + h / 2.0, 100.0, Color32::from_black_alpha(190));
    pn.fill(x, y, w, h, 4.0, rgb(0x232325));
    pn.fill(x + 5.0, y + 5.0, w - 10.0, h - 28.0, 2.0, rgb(0x0b0b0d));
    let (across, down) = if rows > cols { (rows, cols) } else { (cols, rows) };
    let (gap, row) = ((w - 14.0) / across.max(1) as f32, (h - 34.0) / down.max(1) as f32);
    let r = (gap.min(row) * 0.46).min(44.0 * size);
    for i in 0..across {
        for j in 0..down {
            let (cx, cy) = (x + 7.0 + (i as f32 + 0.5) * gap, y + 8.0 + (j as f32 + 0.5) * row);
            cone(pn, cx, cy, r, 0.0, 0.0);
        }
    }
    let (mx, my) = (x + w / 2.0 + pn.v(OFF2) * r, y + 8.0 + row * 0.5);
    pn.circle(mx, my, 8.0, rgb(0xb8babd));
    pn.ring(mx, my, 8.0, 1.6, YELLOW);
    pn.write(Face::Poster, mx, my, 11.0, Al::Mid, rgb(0x111113), "2");
    pn.text(x + w / 2.0, y + h - 12.0, 11.0, Al::Mid, YELLOW, BESIDE[k.min(BESIDE.len() - 1)]);
}

/// Curve of a microphone in dB. It is worked out only when something has moved.
fn curve_of(pn: &mut Panel, k: usize, which: usize, spot: cab::Spot) -> Vec<f32> {
    let key = (which, spot.mic, (spot.off * 200.0) as i32, (spot.far * 200.0) as i32, (spot.horn * 100.0) as i32);
    let id = pn.ui.scope_id().with(("mic curve", k));
    type Kept = ((usize, usize, i32, i32, i32), std::sync::Arc<Vec<f32>>);
    if let Some((old, curve)) = pn.ui.data(|d| d.get_temp::<Kept>(id)) {
        if old == key {
            return curve.to_vec();
        }
    }
    let curve = std::sync::Arc::new(cab::curve_of(&cab::BASS[(which - 1).min(cab::BASS.len() - 1)], &spot, 140));
    pn.ui.data_mut(|d| d.insert_temp(id, (key, curve.clone())));
    curve.to_vec()
}

// ---------------------------------------------------------------------------- sliders and room

fn sliders(pn: &mut Panel) {
    plate(pn, 16.0, 274.0, 800.0, 376.0, "Equaliser", ORANGE);
    let (gx, gy, gw, gh) = (30.0, 310.0, 772.0, 96.0);
    pn.glass(gx, gy, gw, gh);
    pn.freq_grid(gx, gy, gw, gh);
    pn.line((gx, gy + gh / 2.0), (gx + gw, gy + gh / 2.0), 1.0, clear(pn.th.ink, 0.15));
    let gains: Vec<f32> = (0..9).map(|k| pn.v(EQ1 as usize + k)).collect();
    let (low, high) = (pn.v(LOW_CUT), pn.v(HIGH_CUT));
    let peaks: Vec<_> =
        gains.iter().zip(BANDS).map(|(g, f)| wright_dsp::filters::Coeffs::peak(f as f64, *g as f64, 1.1, 96_000.0)).collect();
    pn.plot(gx, gy, gw, gh, 200, ORANGE, true, |j| {
        let f = 20.0 * 1000f64.powf(j as f64 / 199.0);
        let mut y: f64 = peaks.iter().map(|c| to_db(c.magnitude(f, 96_000.0) as f32) as f64).sum();
        if low > 15.5 {
            y -= 10.0 * (1.0 + (low as f64 / f).powi(4)).log10();
        }
        if high < 19_900.0 {
            y -= 10.0 * (1.0 + (f / high as f64).powi(4)).log10();
        }
        0.5 + y as f32 / 40.0
    });
    for k in 0..9 {
        pn.fader(EQ1 as usize + k, 58.0 + k as f32 * 62.0, 424.0, 176.0);
    }
    pn.knob(LOW_CUT, 668.0, 470.0, 28.0);
    pn.knob(HIGH_CUT, 754.0, 470.0, 28.0);
    pn.knob(CLICK, 648.0, 600.0, 16.0);
    pn.knob(CLICK_TEMPO, 712.0, 600.0, 16.0);
    pn.knob(CLICK_BAR, 772.0, 600.0, 16.0);
    if pn.button("All flat", 640.0, 536.0, 142.0, 26.0, false) {
        for k in 0..9 {
            pn.set(EQ1 as usize + k, 0.0);
        }
        pn.set(LOW_CUT, 15.0);
        pn.set(HIGH_CUT, 20_000.0);
    }
    plate(pn, 826.0, 274.0, 338.0, 376.0, "Room", YELLOW);
    let (rx, ry, rw, rh) = (842.0, 312.0, 306.0, 190.0);
    pn.fill(rx, ry, rw, rh, 4.0, rgb(0x0f0d0c));
    // A room in perspective that grows with its size, with the box at the far wall.
    let size = pn.v(ROOM_SIZE);
    let inner = 0.62 - 0.40 * size;
    let (cx, cy) = (rx + rw / 2.0, ry + rh * 0.46);
    let (iw, ih) = (rw * inner, rh * inner);
    let far =
        [(cx - iw / 2.0, cy - ih / 2.0), (cx + iw / 2.0, cy - ih / 2.0), (cx + iw / 2.0, cy + ih / 2.0), (cx - iw / 2.0, cy + ih / 2.0)];
    let near = [(rx, ry), (rx + rw, ry), (rx + rw, ry + rh), (rx, ry + rh)];
    let light_ = 0.2 + 0.8 * pn.v(ROOM);
    let shades = [0x3a2f28u32, 0x2c241f, 0x4a3526, 0x2c241f];
    for k in 0..4 {
        let j = (k + 1) % 4;
        pn.shape(&[near[k], near[j], far[j], far[k]], between(rgb(0x0f0d0c), rgb(shades[k]), light_));
    }
    pn.fill(far[0].0, far[0].1, iw, ih, 0.0, between(rgb(0x0f0d0c), rgb(0x4d3e33), light_));
    let (bw, bh) = (iw * 0.22 + 10.0, ih * 0.5 + 10.0);
    pn.fill(cx - bw / 2.0, cy + ih / 2.0 - bh + 4.0, bw, bh, 2.0, rgb(0x0a0a0a));
    let pulse = pn.falling("room pulse", pn.probe(9).min(1.0));
    for k in 0..3 {
        let q = (pn.time as f32 * 0.7 + k as f32 / 3.0).fract();
        pn.ring(cx, cy + ih / 2.0 - bh / 2.0, 14.0 + q * rw * 0.42, 1.4, clear(YELLOW, 0.4 * (1.0 - q) * pulse * light_));
    }
    pn.knobs(&[ROOM as usize, ROOM_SIZE as usize], 930.0, 556.0, 30.0, 130.0);
    let _ = db;
}

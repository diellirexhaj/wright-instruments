//! The face of Analogwright: black panels between two boards of wood, and under the lid the green
//! boards with their trimmers.

use super::osc::picture;
use super::{
    ALL, ARP, CHAIN, ENV1, KINDS, LFO1, MATRIX, O, OSC, P, PLACES, SLOTS, SOURCES, TRIM, TRIMS, WAVE_TABLES, env_at, factory, lfo_at,
    response,
};
use crate::kit::env::E;
use crate::kit::lfo::L;
use crate::kit::synth::{show, src};
use crate::kit::ui::{self, Links};
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
const LEFT: f32 = 34.0;
const RIGHT: f32 = 1206.0;
const CREAM: Color32 = rgb(0xf1ebdc);

pub fn draw(pn: &mut Panel) {
    pn.grad(LEFT - 8.0, 0.0, RIGHT - LEFT + 16.0, 720.0, 0.0, rgb(0x222325), rgb(0x131415));
    for x in [LEFT - 8.0, RIGHT + 8.0] {
        pn.line((x, 0.0), (x, 720.0), 2.0, Color32::from_black_alpha(160));
    }
    let tab = ui::tabs(pn, "tab", &["Panel", "Boards", "Matrix", "Effects", "Arpeggiator"], LEFT, 10.0, 460.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = LINKS.color(pn, source);
        pn.led(LEFT + 478.0, 23.0, 4.0, c, 1.0);
        pn.text(
            LEFT + 492.0,
            23.0,
            11.5,
            Al::Left,
            c,
            &format!("Turn what {} should move. Click it again when you are done.", SOURCES[source]),
        );
    } else {
        pn.text(LEFT + 478.0, 23.0, 11.5, Al::Left, pn.th.dim, "Click a source, then turn what it should move.");
    }
    match tab {
        0 => panel(pn),
        1 => boards(pn),
        2 => {
            chips(pn, LEFT, 48.0, RIGHT - LEFT);
            LINKS.page_names(pn, LEFT, 112.0, RIGHT - LEFT);
            LINKS.page(pn, LEFT, 122.0, RIGHT - LEFT, 380.0);
            wave_box(pn, LEFT, 512.0, RIGHT - LEFT, 126.0, true);
        }
        3 => ui::chain_page(pn, &LINKS, CHAIN, PLACES, LEFT, 48.0, RIGHT - LEFT + 8.0, 590.0),
        _ => ui::arpeggiator(pn, &LINKS, ARP, LEFT, 48.0, RIGHT - LEFT, 590.0, pn.probe(show::STEP)),
    }
    pn.keys(LEFT, 648.0, RIGHT - LEFT, 64.0, 24, 108);
}

/// A field of the panel: a cream line around it that opens for the name.
fn field(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y, w, h, 3.0, Color32::from_black_alpha(70));
    pn.frame(x, y, w, h, 3.0, 1.2, clear(CREAM, 0.30));
    if !name.is_empty() {
        pn.fill(x, y, w, 21.0, 3.0, pn.th.accent);
        pn.title(x + 9.0, y + 10.5, 14.0, Al::Left, rgb(0x17120c), &name.to_uppercase());
    }
}

fn chips(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let n = 12;
    let step = w / n as f32;
    for s in 1..SOURCES.len() {
        let k = s - 1;
        LINKS.chip(pn, s, SOURCES[s], x + (k % n) as f32 * step, y + (k / n) as f32 * 26.0, step - 5.0, 21.0);
    }
}

fn panel(pn: &mut Panel) {
    let th = pn.th;
    let o = |k: usize, o: O| OSC + k * O::N + o as usize;
    // Oscillators.
    let (x, y, w) = (LEFT, 48.0, 540.0);
    field(pn, x, y, w, 296.0, "Oscillators");
    pn.pick_bare(P::MODEL, x + w - 122.0, y - 1.0, 122.0);
    pn.text(x + w - 130.0, y + 10.5, 11.0, Al::Right, rgb(0x2b1a08), "Built with");
    for k in 0..3 {
        let ry = y + 28.0 + 90.0 * k as f32;
        if k > 0 {
            pn.line((x + 10.0, ry - 3.0), (x + w - 10.0, ry - 3.0), 1.0, clear(CREAM, 0.14));
        }
        pn.title(x + 12.0, ry + 27.0, 30.0, Al::Left, clear(CREAM, 0.9), &format!("{}", k + 1));
        ui::pictures(pn, o(k, O::WAVE), 7, x + 38.0, ry + 4.0, 224.0, 28.0, th.accent, |j, t| picture(j, 0.5, t));
        pn.switch_named(o(k, O::KEYS), x + 40.0, ry + 56.0, "Follows keys");
        if k > 0 {
            pn.switch_named(o(k, O::SYNC), x + 156.0, ry + 56.0, "Sync to 1");
        }
        LINKS.knobs(pn, &[o(k, O::OCTAVE), o(k, O::SEMI), o(k, O::FINE), o(k, O::WIDTH)], x + 292.0, ry + 30.0, 16.5, 53.0);
        LINKS.knob(pn, o(k, O::LEVEL), x + 505.0, ry + 30.0, 21.0);
    }
    // Mixer.
    let (mx, mw) = (x + w + 8.0, 158.0);
    field(pn, mx, y, mw, 296.0, "Mixer");
    LINKS.knobs(pn, &[P::BEND1 as usize, P::BEND2 as usize], mx + 42.0, y + 52.0, 17.0, 74.0);
    LINKS.knobs(pn, &[P::RING as usize, P::BACK as usize], mx + 42.0, y + 116.0, 17.0, 74.0);
    LINKS.knob(pn, P::NOISE as usize, mx + 42.0, y + 180.0, 17.0);
    pn.pick_bare(P::NOISE_KIND, mx + 72.0, y + 169.0, 78.0);
    pn.line((mx + 10.0, y + 216.0), (mx + mw - 10.0, y + 216.0), 1.0, clear(CREAM, 0.14));
    pn.pick_bare(P::HIGH_KIND, mx + 72.0, y + 241.0, 78.0);
    LINKS.knob(pn, P::HIGH as usize, mx + 42.0, y + 252.0, 17.0);

    // Filter.
    let (fx, fw) = (mx + mw + 8.0, RIGHT - mx - mw - 8.0);
    field(pn, fx, y, fw, 296.0, "Filter");
    pn.pick_bare(P::KIND, fx + fw - 128.0, y - 1.0, 128.0);
    let (gx, gy, gw, gh) = (fx + 12.0, y + 32.0, 280.0, 120.0);
    pn.glass(gx, gy, gw, gh);
    pn.freq_grid(gx + 2.0, gy + 2.0, gw - 4.0, gh - 4.0);
    pn.spectrum(show::SPECTRUM, gx + 3.0, gy + 3.0, gw - 6.0, gh - 6.0, clear(th.second, 0.20), true);
    let live = pn.probe(show::OWN);
    let hz = if live > 0.0 { live } else { pn.v(P::HZ) };
    const N: usize = 90;
    let list: Vec<f32> = (0..N).map(|k| 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32)).collect();
    let gain = response(pn.pick_of(P::KIND), hz, pn.v(P::RES), pn.v(P::COLOUR), &list);
    pn.plot(gx + 3.0, gy + 3.0, gw - 6.0, gh - 6.0, N, th.second, true, |k| (0.66 + gain[k] / 72.0).clamp(0.0, 1.0));
    let r = pn.touch("response", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(P::HZ) + d.x / gw, pn.norm(P::RES) - d.y / gh);
        pn.set_norm(P::HZ as usize, a.clamp(0.0, 1.0));
        pn.set_norm(P::RES as usize, b.clamp(0.0, 1.0));
    }
    let bx = gx + gw + 76.0;
    LINKS.knob(pn, P::HZ as usize, bx, gy + 54.0, 42.0);
    LINKS.knobs(
        pn,
        &[P::RES as usize, P::DRIVE as usize, P::COLOUR as usize, P::BY_ENV as usize, P::BY_KEY as usize, P::BY_OSC as usize],
        fx + 42.0,
        y + 206.0,
        24.0,
        75.0,
    );
    pn.text(fx + 14.0, y + 280.0, 10.5, Al::Left, th.dim, note(pn.pick_of(P::KIND)));

    // Envelopes as faders.
    let y = 352.0;
    let h = 288.0;
    for k in 0..3 {
        let (ex, ew) = (LEFT + 176.0 * k as f32, 170.0);
        field(pn, ex, y, ew, h, ["Loudness", "Filter env", "Free env"][k]);
        LINKS.chip(pn, ENV1 + k, "Move", ex + ew - 50.0, y + 2.0, 46.0, 17.0);
        for (j, e) in [E::ATTACK, E::DECAY, E::SUSTAIN, E::RELEASE].into_iter().enumerate() {
            LINKS.fader(pn, env_at(k) + e as usize, ex + [23.0, 61.0, 103.0, 147.0][j], y + 36.0, 124.0);
        }
        for (j, e) in [E::DELAY, E::HOLD, E::RISE, E::FALL].into_iter().enumerate() {
            LINKS.knob(pn, env_at(k) + e as usize, ex + [23.0, 61.0, 103.0, 147.0][j], y + 208.0, 12.0);
        }
        let now = pn.probe(show::ENV + k).clamp(0.0, 1.0);
        for j in 0..14 {
            let on = now * 14.0 > j as f32 + 0.2;
            pn.fill(
                ex + 10.0 + j as f32 * 10.9,
                y + h - 27.0,
                8.0,
                14.0,
                1.0,
                if on { if j > 11 { rgb(0xff5236) } else { th.accent } } else { rgb(0x33241a) },
            );
        }
    }
    let lx = LEFT + 528.0;
    wave_box(pn, lx, y, 300.0, h, false);
    // Playing.
    let (vx, vw) = (lx + 308.0, RIGHT - lx - 308.0);
    field(pn, vx, y, vw, h, "Playing");
    pn.pick_bare(P::MODE, vx + vw - 104.0, y - 1.0, 104.0);
    LINKS.knobs(
        pn,
        &[P::COUNT as usize, P::COPIES as usize, P::DETUNE as usize, P::WIDTH as usize, P::GLIDE as usize],
        vx + 36.0,
        y + 52.0,
        17.0,
        65.0,
    );
    LINKS.knobs(
        pn,
        &[P::TOUCH as usize, P::PUSH as usize, P::AGE as usize, P::TUNE as usize, P::LEVEL as usize],
        vx + 36.0,
        y + 116.0,
        17.0,
        65.0,
    );
    pn.switch_named(P::GLIDE_ALL, vx + 16.0, y + 164.0, "Always glide");
    tube(pn, vx + vw - 62.0, y + 226.0, 52.0);
    let all = [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Press"),
        (src::SLIDE, "Slide"),
        (src::CHANCE, "Chance"),
        (src::MACRO, "M1"),
        (src::MACRO + 1, "M2"),
        (src::MACRO + 2, "M3"),
        (src::MACRO + 3, "M4"),
        (src::OTHER, "Other"),
        (src::LANE, "Steps"),
    ];
    for (k, (s, name)) in all.into_iter().enumerate() {
        LINKS.chip(pn, s, name, vx + 12.0 + (k % 4) as f32 * 52.0, y + 188.0 + (k / 4) as f32 * 24.0, 49.0, 20.0);
    }
    pn.text(vx + 14.0, y + h - 16.0, 10.5, Al::Left, th.dim, "M1 to M4: page Movement");
    debug_assert!(ALL.len() > MATRIX && KINDS.len() == 18);
}

/// What the colour knob does and where a circuit is from.
fn note(kind: usize) -> &'static str {
    match kind {
        0..=3 => "Transistors on top of each other. Colour keeps the bass when the resonance rises.",
        4..=7 => "Four amplifiers in a row, clear and round. Colour keeps the bass.",
        8 => "Diodes on top of each other, wild and thin. Colour makes up for the lost level.",
        9 => "Diodes with a high-pass in the feedback, for acid. Colour makes up for the lost level.",
        10 | 11 => "Two steps with a feedback that diodes cut off. It screams. Colour adds level.",
        12 => "High-pass and low-pass in a row. Colour moves them together.",
        17 => "Two integrators in a ring. Colour goes from low over a notch to high.",
        _ => "Two integrators in a ring, smooth and quick.",
    }
}

/// A round screen with the wave that comes out.
fn tube(pn: &Panel, x: f32, y: f32, r: f32) {
    pn.circle(x, y, r + 5.0, rgb(0x2b2c2e));
    pn.ring(x, y, r + 5.0, 1.0, clear(CREAM, 0.35));
    pn.circle(x, y, r, rgb(0x07140c));
    let green = pn.th.second;
    for k in -2i32..=2 {
        let d = k as f32 * r * 0.36;
        let e = (r * r - d * d).sqrt();
        pn.line((x - e, y + d), (x + e, y + d), 1.0, clear(green, 0.14));
        pn.line((x + d, y - e), (x + d, y + e), 1.0, clear(green, 0.14));
    }
    let n = 100;
    let line: Vec<_> = (0..n)
        .map(|k| {
            let t = 2.0 * k as f32 / (n - 1) as f32 - 1.0;
            let e = (1.0 - t * t).max(0.0).sqrt() * r * 0.92;
            (x + t * r * 0.95, y - (pn.probe(show::SCOPE + 2 * k) * r * 1.5).clamp(-e, e))
        })
        .collect();
    pn.path(&line, 5.0, clear(green, 0.18));
    pn.path(&line, 1.7, shade(green, 0.25));
}

fn wave_box(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, flat: bool) {
    let th = pn.th;
    field(pn, x, y, w, h, "Slow waves");
    pn.fill(x + 100.0, y + 1.0, 90.0, 19.0, 3.0, rgb(0x17120c));
    let k = ui::tabs(pn, "lfo", &["1", "2", "3"], x + 104.0, y + 2.0, 84.0, 17.0);
    LINKS.chip(pn, LFO1 + k, "Move", x + w - 50.0, y + 2.0, 46.0, 17.0);
    let i = |l: L| lfo_at(k) + l as usize;
    let turn = pn.probe(show::TURN + k);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    let (picks, knobs) = if flat {
        ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 10.0, y + 28.0, 470.0, h - 38.0, turn, th.second);
        ui::wave_starts(pn, WAVE_TABLES[k], x + 490.0, y + 28.0, 176.0, h - 38.0, 4, th.second);
        ((x + 680.0, y + 44.0), (x + 960.0, y + 62.0))
    } else {
        ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 10.0, y + 28.0, w - 104.0, 116.0, turn, th.second);
        ui::wave_starts(pn, WAVE_TABLES[k], x + w - 88.0, y + 28.0, 84.0, 118.0, 3, th.second);
        ((x + 10.0, y + 166.0), (x + 36.0, y + 230.0))
    };
    pn.pick(i(L::SYNC), picks.0, picks.1, 76.0);
    pn.pick(i(L::MODE), picks.0 + 80.0, picks.1, 66.0);
    pn.pick(i(L::KIND), picks.0 + 150.0, picks.1, if flat { 100.0 } else { 74.0 });
    let (gx, gy) = if flat { (picks.0, picks.1 + 32.0) } else { (picks.0 + 228.0, picks.1) };
    if pn.button(&format!("Grid {}", ui::GRIDS[grid]), gx, gy, 52.0, 22.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], knobs.0, knobs.1, 17.0, if flat { 56.0 } else { 74.0 });
}

/// Under the lid: sixteen boards with three trimmers each.
fn boards(pn: &mut Panel) {
    let th = pn.th;
    let (x, y, w, h) = (LEFT, 48.0, 880.0, 590.0);
    pn.fill(x, y, w, h, 4.0, rgb(0x0a0b0b));
    let busy = pn.probe(show::OWN + 1);
    let (cw, ch) = ((w - 18.0) / 8.0, (h - 18.0) / 2.0);
    for v in 0..TRIMS {
        let (cx, cy) = (x + 9.0 + (v % 8) as f32 * cw, y + 9.0 + (v / 8) as f32 * ch);
        let (bw, bh) = (cw - 7.0, ch - 8.0);
        pn.grad(cx, cy, bw, bh, 3.0, rgb(0x1f6a43), rgb(0x134a2e));
        // Copper lines under the lacquer.
        for j in 0..7 {
            let lx = cx + 10.0 + j as f32 * (bw - 20.0) / 6.0;
            let bend = cy + 70.0 + ((v * 5 + j * 3) % 7) as f32 * 9.0;
            let over = lx + if (v + j) % 2 == 0 { 7.0 } else { -7.0 };
            pn.path(&[(lx, cy + 34.0), (lx, bend), (over, bend + 7.0), (over, cy + bh - 14.0)], 1.6, rgb(0x2f8a59));
            pn.circle(lx, cy + 34.0, 2.2, rgb(0xc9b46a));
            pn.fill(cx + 6.0 + j as f32 * (bw - 12.0) / 7.0, cy + bh - 11.0, (bw - 12.0) / 7.0 - 3.0, 11.0, 0.0, rgb(0xc8a13c));
        }
        // The chip with the number of the voice.
        pn.fill(cx + 12.0, cy + 12.0, bw - 24.0, 26.0, 2.0, rgb(0x161718));
        for j in 0..8 {
            let px = cx + 16.0 + j as f32 * (bw - 32.0) / 7.0;
            pn.fill(px - 1.5, cy + 8.0, 3.0, 5.0, 0.0, rgb(0xb9bcc0));
            pn.fill(px - 1.5, cy + 37.0, 3.0, 5.0, 0.0, rgb(0xb9bcc0));
        }
        pn.write(Face::Mono, cx + bw / 2.0, cy + 25.0, 11.0, Al::Mid, rgb(0xcfd2d5), &format!("VOICE {}", v + 1));
        pn.led(cx + bw - 12.0, cy + 52.0, 3.4, rgb(0xff4a30), if busy as i32 == v as i32 { 1.0 } else { 0.0 });
        for (k, table) in TRIM.into_iter().enumerate() {
            let (px, py) = (cx + bw / 2.0, cy + 76.0 + k as f32 * 68.0);
            let mut data = pn.shared.array(table).filter(|t| t.len() == TRIMS).unwrap_or_else(|| factory(k));
            let r = pn.touch(("trim", v, k), Rect::from_center_size(pn.at(px, py), Vec2::splat(38.0)), Sense::click_and_drag());
            let new = if r.double_clicked() {
                Some(0.0)
            } else if r.dragged() {
                Some((data[v] + (r.drag_delta().x - r.drag_delta().y) / 110.0).clamp(-1.0, 1.0))
            } else {
                None
            };
            if let Some(n) = new {
                data[v] = (n * 1000.0).round() / 1000.0;
                pn.shared.set_array(table, data.clone());
                pn.mem.touched = true;
            }
            trimmer(pn, px, py, data[v], [rgb(0x2d6fd0), rgb(0xe07a1f), rgb(0xd9d3c2)][k], r.hovered() || r.dragged());
            let shown = if r.hovered() || r.dragged() {
                match k {
                    0 => format!("{:+.0} ct", data[v] * 25.0),
                    1 => format!("{:+.0} ct", data[v] * 600.0),
                    _ => format!("{:+.0} %", data[v] * 100.0),
                }
            } else {
                ["Pitch", "Corner", "Place"][k].into()
            };
            pn.text(px, py + 27.0, 10.5, Al::Mid, rgb(0xe9f4e6), &shown);
        }
    }
    let (px, pw) = (x + w + 8.0, RIGHT - x - w - 8.0);
    field(pn, px, y, pw, 408.0, "Tolerances");
    LINKS.knob(pn, P::AGE as usize, px + pw / 2.0, y + 78.0, 40.0);
    for (k, p) in [P::OFF_TUNE, P::OFF_HZ, P::OFF_TIME, P::OFF_WIDTH, P::WANDER, P::SPREAD].into_iter().enumerate() {
        LINKS.knob(pn, p as usize, px + 58.0 + (k % 3) as f32 * 84.0, y + 178.0 + (k / 3) as f32 * 76.0, 20.0);
    }
    pn.text(px + 16.0, y + 316.0, 11.0, Al::Left, th.dim, "Worked out for each sample");
    pn.choice(P::FINE, px + 14.0, y + 328.0, pw - 28.0, 26.0);
    pn.text(px + 16.0, y + 376.0, 11.0, Al::Left, th.dim, "Age turns everything up at once.");
    field(pn, px, y + 416.0, pw, 174.0, "Trimmers");
    pn.text(px + 16.0, y + 446.0, 11.0, Al::Left, th.dim, "Drag a trimmer, double click for the middle.");
    for (k, name) in ["Another machine", "All perfect", "From the factory"].into_iter().enumerate() {
        if !pn.button(name, px + 14.0, y + 464.0 + 38.0 * k as f32, pw - 28.0, 30.0, false) {
            continue;
        }
        let seed = (pn.ui.input(|i| i.time) * 1000.0) as u32;
        for (j, table) in TRIM.into_iter().enumerate() {
            let new = match k {
                0 => {
                    let mut r = wright_dsp::Rng::new(seed + 7 * j as u32);
                    r.bits();
                    (0..TRIMS).map(|_| (r.bell() * 70.0).clamp(-100.0, 100.0).round() / 100.0).collect()
                }
                1 => vec![0.0; TRIMS],
                _ => factory(j),
            };
            pn.shared.set_array(table, new);
        }
        pn.mem.touched = true;
    }
}

fn trimmer(pn: &Panel, x: f32, y: f32, v: f32, color: Color32, near: bool) {
    pn.fill(x - 16.0, y - 16.0, 32.0, 32.0, 3.0, Color32::from_black_alpha(90));
    pn.grad(x - 15.0, y - 16.0, 30.0, 30.0, 3.0, shade(color, if near { 0.25 } else { 0.12 }), shade(color, -0.2));
    pn.circle(x, y - 1.0, 10.5, shade(color, -0.35));
    pn.circle(x, y - 1.0, 9.0, rgb(0xd8d9da));
    let a = v * 2.3 - std::f32::consts::FRAC_PI_2;
    let (dx, dy) = (a.cos() * 7.5, a.sin() * 7.5);
    pn.line((x - dx, y - 1.0 - dy), (x + dx, y - 1.0 + dy), 2.6, rgb(0x2a2b2d));
    pn.circle(x + dx, y - 1.0 + dy, 1.7, rgb(0xd8422a));
}

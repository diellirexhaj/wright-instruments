//! The face of Cloudwright: a wide morning sky in which every grain is a drop of light, with
//! panes of white glass below it.

use super::source::{self, NAMES, OWN};
use super::{
    ARP, CHAIN, ENV1, GRAINS_SHOWN, LFO1, MATRIX, P, PLACES, SEEN, SLOTS, SOURCES, VOICES_SHOWN, WAVE_TABLES, WEATHER, Y, cloud_at, env_at,
    lfo_at,
};
use crate::kit::filter;
use crate::kit::lfo::L;
use crate::kit::synth::{show, src};
use crate::kit::ui::{self, Links};
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
const LEFT: f32 = 16.0;
const WIDE: f32 = 1208.0;
const CORAL: Color32 = rgb(0xe8705f);
const BLUE: Color32 = rgb(0x4678c4);
const CLOUD: [Color32; 2] = [CORAL, BLUE];

pub fn draw(pn: &mut Panel) {
    heaven(pn);
    let tab = ui::tabs(pn, "tab", &["Clouds", "Movement", "Matrix", "Effects", "Arpeggiator"], LEFT, 11.0, 500.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = shade(LINKS.color(pn, source), -0.35);
        pn.text(
            LEFT + 520.0,
            24.0,
            12.0,
            Al::Left,
            c,
            &format!("Turn what {} should move. Click it again when you are done.", SOURCES[source]),
        );
    } else {
        pn.text(LEFT + 520.0, 24.0, 12.0, Al::Left, pn.th.ink, "Pull in the sky to choose the place from which the grains come.");
    }
    match tab {
        0 => clouds(pn),
        1 => movement(pn),
        2 => {
            pane(pn, LEFT, 46.0, WIDE, 606.0, "");
            let step = (WIDE - 24.0) / 9.0;
            for s in 1..SOURCES.len() {
                LINKS.chip(
                    pn,
                    s,
                    SOURCES[s],
                    LEFT + 12.0 + ((s - 1) % 9) as f32 * step,
                    54.0 + ((s - 1) / 9) as f32 * 25.0,
                    step - 5.0,
                    21.0,
                );
            }
            LINKS.page_names(pn, LEFT + 10.0, 138.0, WIDE - 20.0);
            LINKS.page(pn, LEFT + 10.0, 148.0, WIDE - 20.0, 498.0);
        }
        3 => ui::chain_page(pn, &LINKS, CHAIN, PLACES, LEFT, 48.0, WIDE + 8.0, 600.0),
        _ => ui::arpeggiator(pn, &LINKS, ARP, LEFT, 48.0, WIDE, 600.0, pn.probe(show::STEP)),
    }
    pn.keys(LEFT, 662.0, WIDE, 66.0, 21, 103);
}

/// The sky behind everything, with clouds that drift slowly.
fn heaven(pn: &Panel) {
    pn.grad(0.0, 0.0, 1240.0, 420.0, 0.0, rgb(0x8fb0e2), rgb(0xe6d9ec));
    pn.grad(0.0, 420.0, 1240.0, 320.0, 0.0, rgb(0xe6d9ec), rgb(0xffd8c2));
    let t = pn.ui.input(|i| i.time) as f32;
    for k in 0..7 {
        let q = k as f32;
        let y = 40.0 + (q * 157.0) % 640.0;
        let x = (q * 311.0 + t * (2.0 + 0.7 * (k % 3) as f32)) % 1500.0 - 130.0;
        puff(pn, x, y, 60.0 + 14.0 * (k % 4) as f32, 0.16);
    }
}

fn puff(pn: &Panel, x: f32, y: f32, r: f32, strength: f32) {
    let c = clear(Color32::WHITE, strength);
    for (dx, dy, s) in [(-1.1, 0.25, 0.8), (-0.4, -0.1, 1.1), (0.4, -0.25, 1.25), (1.1, 0.1, 0.95), (1.8, 0.35, 0.6), (0.2, 0.35, 1.2)] {
        pn.glow(x + dx * r, y + dy * r, r * s, c);
    }
}

/// A pane of milky glass.
fn pane(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 3.0, w, h, 14.0, clear(rgb(0x3a4a7c), 0.10));
    pn.fill(x, y, w, h, 14.0, Color32::from_white_alpha(168));
    pn.frame(x, y, w, h, 14.0, 1.0, Color32::from_white_alpha(210));
    if !name.is_empty() {
        pn.write(Face::Round, x + 16.0, y + 17.0, 14.0, Al::Left, pn.th.ink, name);
    }
}

fn at(k: usize, y: Y) -> usize {
    cloud_at(k) + y as usize
}

/// Outline of the sound of cloud `k`. A recording is only looked at again when something changed.
fn hills(pn: &Panel, k: usize) -> Option<[f32; 128]> {
    let which = pn.pick_of(at(k, Y::SOURCE));
    let Some(own) = source::own_number(which) else {
        return source::peek(which);
    };
    let changed = pn.shared.changed.load(Relaxed);
    let place = pn.ui.scope_id().with(("outline", own));
    let kept: Option<(u32, [f32; 128])> = pn.ui.data(|d| d.get_temp(place));
    if let Some((when, o)) = kept
        && when == changed
    {
        return Some(o);
    }
    let o = source::peek_own(&pn.shared.array(OWN[own])?);
    pn.ui.data_mut(|d| d.insert_temp(place, (changed, o)));
    Some(o)
}

fn sky(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y + 2.0, w, h, 16.0, clear(rgb(0x3a4a7c), 0.14));
    pn.grad(x, y, w, h * 0.62, 16.0, rgb(0x6f97da), rgb(0xc9cdee));
    pn.grad(x, y + h * 0.60, w, h * 0.40, 16.0, rgb(0xc9cdee), rgb(0xffdccb));
    let balance = pn.v(P::BALANCE);
    let loud = [((1.0 - balance) * 0.5).sqrt(), ((1.0 + balance) * 0.5).sqrt()];
    let (gx, gw) = (x + 14.0, w - 28.0);
    for k in [1usize, 0] {
        let c = CLOUD[k];
        let on = 0.25 + 0.75 * loud[k];
        if loud[k] < 0.02 {
            continue;
        }
        // The sound as hills at the horizon.
        if let Some(o) = hills(pn, k) {
            pn.plot(gx, y + h - 78.0, gw, 74.0, 128, clear(c, 0.30 * on), true, |i| 0.08 + 0.82 * o[i.min(127)]);
        }
        let travel = pn.probe(show::OWN + k);
        let wind = 0.35 * pn.v(P::W_PLACE) * pn.probe(show::OWN + 2);
        let here = (pn.v(at(k, Y::PLACE)) + travel + wind).rem_euclid(1.0);
        let spray = pn.v(at(k, Y::SPRAY)).powf(1.5);
        // From where the grains may come: a band of light around the place.
        for q in 0..24 {
            let t = (q as f32 + 0.5) / 12.0 - 1.0;
            let p = (here + t * spray).rem_euclid(1.0);
            pn.fill(gx + p * gw - 1.5, y + 10.0, 3.0, h - 20.0, 1.5, clear(c, 0.05 * on * (1.2 - t.abs())));
        }
        pn.fill(gx + here * gw - 1.0, y + 8.0, 2.0, h - 16.0, 1.0, clear(c, 0.75 * on));
        pn.circle(gx + here * gw, y + h - 12.0, 5.0, clear(c, on));
        pn.circle(gx + here * gw, y + h - 12.0, 2.0, Color32::WHITE);
    }
    // Every grain is a drop of light: from the left to the right its place, upwards its pitch.
    for v in 0..VOICES_SHOWN {
        for g in 0..GRAINS_SHOWN {
            let i = show::MORE + (v * SEEN + g) * 3;
            let bright = pn.probe(i + 2);
            if bright <= 0.01 {
                continue;
            }
            let (place, pitch) = (pn.probe(i), pn.probe(i + 1));
            let second = place >= 2.0;
            let px = gx + (place - if second { 2.0 } else { 0.0 }).clamp(0.0, 1.0) * gw;
            let py = y + h - 30.0 - ((pitch - 24.0) / 84.0).clamp(0.0, 1.0) * (h - 56.0);
            let c = if second { rgb(0xd8e8ff) } else { rgb(0xfff0dc) };
            pn.glow(px, py, 10.0 + 22.0 * bright, clear(c, 0.55 * bright));
            pn.glow(px, py, 5.0 + 5.0 * bright, clear(CLOUD[second as usize], 0.8 * bright));
            pn.circle(px, py, 1.6 + 1.4 * bright, clear(Color32::WHITE, bright.sqrt()));
        }
    }
    // The hand takes the cloud that is nearer, or the one that is louder.
    let r = pn.touch("sky", pn.rect(x, y, w, h), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
    if let Some(p) = r.interact_pointer_pos() {
        let q = ((p.x - pn.origin.x - gx) / gw).clamp(0.0, 1.0);
        if r.drag_started() || r.clicked() {
            let far = |k: usize| {
                if loud[k] < 0.02 {
                    9.0
                } else {
                    let d = (pn.v(at(k, Y::PLACE)) + pn.probe(show::OWN + k) - q).rem_euclid(1.0);
                    d.min(1.0 - d)
                }
            };
            pn.set_num("hand", (far(1) < far(0)) as u8 as f32);
        }
        let k = pn.num("hand") as usize & 1;
        if r.dragged() {
            let v = (pn.v(at(k, Y::PLACE)) + r.drag_delta().x / gw).rem_euclid(1.0);
            pn.set(at(k, Y::PLACE), v);
            let v = (pn.v(at(k, Y::SPRAY)) - r.drag_delta().y / 260.0).clamp(0.0, 1.0);
            pn.set(at(k, Y::SPRAY), v);
        }
    }
}

fn clouds(pn: &mut Panel) {
    let th = pn.th;
    sky(pn, LEFT, 46.0, 808.0, 318.0);
    pn.text(LEFT + 16.0, 62.0, 12.0, Al::Left, Color32::WHITE, "Pull sideways for the place, up and down for the spray");
    for k in 0..2 {
        cloud(pn, k, LEFT + k as f32 * 408.0, 372.0, 400.0, 280.0);
    }
    let (x, w) = (LEFT + 816.0, WIDE - 816.0);
    let mut y = 46.0;
    pane(pn, x, y, w, 106.0, "Together");
    let sw = 200.0;
    pn.text(x + 124.0, y + 18.0, 11.0, Al::Left, CORAL, "First");
    pn.text(x + w - 14.0, y + 18.0, 11.0, Al::Right, BLUE, "Second");
    ui_balance(pn, x + 160.0, y + 12.0, sw - 20.0);
    pn.pick(P::SCALE, x + 14.0, y + 56.0, 150.0);
    pn.pick(P::KEY, x + 172.0, y + 56.0, 60.0);
    pn.switch(P::FREEZE, x + 250.0, y + 67.0);
    y += 112.0;
    pane(pn, x, y, w, 106.0, "Weather");
    for (j, name) in ["Gust 1", "Gust 2", "Gust 3"].into_iter().enumerate() {
        LINKS.chip(pn, WEATHER + j, name, x + 160.0 + j as f32 * 74.0, y + 7.0, 70.0, 20.0);
    }
    LINKS.knobs(
        pn,
        &[P::W_SPEED as usize, P::W_PLACE as usize, P::W_SIZE as usize, P::W_COLOUR as usize, P::W_BALANCE as usize, P::W_PITCH as usize],
        x + 38.0,
        y + 58.0,
        15.0,
        63.0,
    );
    y += 112.0;
    pane(pn, x, y, w, 100.0, "Drone");
    pn.pick_bare(P::DRONE, x + 80.0, y + 7.0, 160.0);
    pn.pick(P::D_CHORD, x + 14.0, y + 50.0, 150.0);
    LINKS.knobs(pn, &[P::D_KEY as usize, P::D_WANDER as usize], x + 210.0, y + 58.0, 15.0, 74.0);
    let n = pn.probe(show::OWN + 8);
    for j in 0..6 {
        pn.circle(x + 262.0 + j as f32 * 18.0, y + 17.0, 4.0, if (j as f32) < n { th.accent } else { clear(th.dim, 0.25) });
    }
    y += 106.0;
    pane(pn, x, y, w, 100.0, "Blur");
    LINKS.knobs(pn, &[P::BLUR as usize, P::B_TIME as usize, P::B_WIDE as usize], x + 112.0, y + 38.0, 17.0, 82.0);
    pn.switch(P::B_HOLD, x + 14.0, y + 64.0);
    y += 106.0;
    pane(pn, x, y, w, 170.0, "Sky");
    pn.pick(P::INTERVAL, x + 14.0, y + 118.0, 150.0);
    pn.switch(P::S_HOLD, x + 300.0, y + 129.0);
    LINKS.knobs(
        pn,
        &[P::SKY as usize, P::S_SIZE as usize, P::S_DECAY as usize, P::S_TONE as usize, P::SHIMMER as usize],
        x + 46.0,
        y + 62.0,
        18.0,
        75.0,
    );
    LINKS.knobs(pn, &[P::LEVEL as usize], x + 216.0, y + 126.0, 13.0, 60.0);
}

/// A thin line with a ball on it, from the first cloud to the second one.
fn ui_balance(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let v = pn.v(P::BALANCE);
    let r = pn
        .touch("balance", pn.rect(x - 8.0, y - 6.0, w + 16.0, 26.0), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    if r.dragged()
        && let Some(p) = r.interact_pointer_pos()
    {
        pn.set(P::BALANCE, (2.0 * (p.x - pn.origin.x - x) / w - 1.0).clamp(-1.0, 1.0));
    } else if r.double_clicked() {
        pn.set(P::BALANCE, 0.0);
    }
    pn.fill(x, y + 4.0, w / 2.0, 4.0, 2.0, clear(CORAL, 0.55));
    pn.fill(x + w / 2.0, y + 4.0, w / 2.0, 4.0, 2.0, clear(BLUE, 0.55));
    let px = x + (v + 1.0) / 2.0 * w;
    pn.circle(px, y + 6.0, 8.0, Color32::WHITE);
    pn.ring(px, y + 6.0, 8.0, 1.6, mix_color(v));
}

fn mix_color(v: f32) -> Color32 {
    between(CORAL, BLUE, (v + 1.0) / 2.0)
}

fn cloud(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pane(pn, x, y, w, h, "");
    pn.circle(x + 18.0, y + 19.0, 6.0, CLOUD[k]);
    pn.write(Face::Round, x + 32.0, y + 19.0, 14.0, Al::Left, th.ink, ["First", "Second"][k]);
    pn.pick_bare(at(k, Y::SOURCE), x + 92.0, y + 8.0, 190.0);
    let which = pn.pick_of(at(k, Y::SOURCE));
    if let Some(own) = source::own_number(which) {
        if pn.button("Open…", x + 290.0, y + 8.0, 96.0, 22.0, false) {
            pn.open_audio(OWN[own], 30.0);
        }
    } else {
        let n = NAMES.len();
        for (j, name) in ["<", ">"].into_iter().enumerate() {
            if pn.button(name, x + 290.0 + j as f32 * 50.0, y + 8.0, 46.0, 22.0, false) {
                pn.set(at(k, Y::SOURCE), ((which + if j == 0 { n - 1 } else { 1 }) % n) as f32);
            }
        }
    }
    let rows: [[Y; 5]; 3] = [
        [Y::PLACE, Y::SPEED, Y::SPRAY, Y::SIZE, Y::DENSITY],
        [Y::SEMI, Y::FINE, Y::DETUNE, Y::SCATTER, Y::OFTEN],
        [Y::JITTER, Y::REVERSE, Y::SPREAD, Y::DARK, Y::LEVEL],
    ];
    for (j, row) in rows.iter().enumerate() {
        LINKS.knobs(pn, &row.map(|q| at(k, q)), x + 42.0, y + 62.0 + j as f32 * 60.0, 15.0, 79.0);
    }
    // How a grain grows and fades.
    let kind = pn.pick_of(at(k, Y::SHAPE));
    let py = y + h - 44.0;
    pn.fill(x + 14.0, py - 4.0, 74.0, 36.0, 9.0, clear(CLOUD[k], 0.13));
    pn.plot(x + 18.0, py, 66.0, 28.0, 60, CLOUD[k], true, |i| 0.04 + 0.9 * super::shape(kind, i as f32 / 59.0));
    pn.pick(at(k, Y::SHAPE), x + 98.0, py + 6.0, 96.0);
    pn.pick(at(k, Y::SYNC), x + 202.0, py + 6.0, 74.0);
    pn.switch(at(k, Y::FOLLOW), x + 286.0, py + 16.0);
}

fn movement(pn: &mut Panel) {
    let th = pn.th;
    let y = 46.0;
    let w = 500.0;
    pane(pn, LEFT, y, w, 240.0, "Filter");
    pn.pick_bare(P::KIND, LEFT + 80.0, y + 7.0, 170.0);
    let (gx, gy, gw, gh) = (LEFT + 14.0, y + 38.0, w - 28.0, 110.0);
    pn.fill(gx, gy, gw, gh, 10.0, rgb(0xdce5f6));
    pn.spectrum(show::SPECTRUM, gx + 4.0, gy + 6.0, gw - 8.0, gh - 8.0, clear(BLUE, 0.35), true);
    const N: usize = 90;
    let list: Vec<f32> = (0..N).map(|k| 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32)).collect();
    let hz = (pn.v(P::HZ) * (6.0 * pn.v(P::BY_ENV) * pn.probe(show::ENV + 1) + 2.5 * pn.v(P::W_COLOUR) * pn.probe(show::OWN + 4)).exp2())
        .clamp(20.0, 20_000.0);
    let set = filter::Set { kind: pn.pick_of(P::KIND), hz, res: pn.v(P::RES), drive: 0.0, more: pn.v(P::MORE) };
    let gain = filter::response(&set, &list);
    pn.plot(gx + 4.0, gy + 6.0, gw - 8.0, gh - 8.0, N, CORAL, false, |k| (0.66 + gain[k] / 72.0).clamp(0.0, 1.0));
    let r = pn.touch("response", pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(P::HZ) + d.x / gw, pn.norm(P::RES) - d.y / gh);
        pn.set_norm(P::HZ as usize, a.clamp(0.0, 1.0));
        pn.set_norm(P::RES as usize, b.clamp(0.0, 1.0));
    }
    LINKS.knobs(
        pn,
        &[P::HZ as usize, P::RES as usize, P::PUSH as usize, P::BY_KEY as usize, P::BY_ENV as usize],
        LEFT + 50.0,
        y + 190.0,
        18.0,
        80.0,
    );
    LINKS.knob(pn, P::MORE as usize, LEFT + 450.0, y + 190.0, 18.0);
    let third = filter::third(set.kind);
    pn.text(LEFT + w - 14.0, y + 18.0, 11.0, Al::Right, th.dim, &format!("The third knob is: {third}"));

    pane(pn, LEFT, y + 248.0, w, 104.0, "Keys");
    pn.pick(P::MODE, LEFT + 14.0, y + 300.0, 130.0);
    pn.switch(P::GLIDE_ALL, LEFT + 80.0, y + 265.0);
    LINKS.knobs(
        pn,
        &[P::COUNT as usize, P::GLIDE as usize, P::TOUCH as usize, P::TUNE as usize, P::LEVEL as usize],
        LEFT + 184.0,
        y + 292.0,
        16.0,
        70.0,
    );

    pane(pn, LEFT, y + 360.0, w, 246.0, "What moves");
    let all = [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Pressure"),
        (src::SLIDE, "Slide"),
        (src::BEND, "Bend"),
        (src::PEDAL, "Pedal"),
        (src::CHANCE, "Chance"),
        (src::OTHER, "Every other"),
        (src::LANE, "Step lane"),
        (src::VOICE, "Voice"),
        (src::LOUD, "Loudness"),
        (src::MACRO, "Macro 1"),
        (src::MACRO + 1, "Macro 2"),
        (src::MACRO + 2, "Macro 3"),
        (src::MACRO + 3, "Macro 4"),
        (ENV1, "Envelope 1"),
        (ENV1 + 1, "Envelope 2"),
        (ENV1 + 2, "Envelope 3"),
        (LFO1, "LFO 1"),
        (LFO1 + 1, "LFO 2"),
        (LFO1 + 2, "LFO 3"),
        (LFO1 + 3, "LFO 4"),
        (WEATHER, "Gust 1"),
        (WEATHER + 1, "Gust 2"),
        (WEATHER + 2, "Gust 3"),
    ];
    for (j, (s, name)) in all.into_iter().enumerate() {
        LINKS.chip(pn, s, name, LEFT + 14.0 + (j % 5) as f32 * 95.0, y + 392.0 + (j / 5) as f32 * 30.0, 90.0, 24.0);
    }
    pn.text(LEFT + 14.0, y + 588.0, 11.5, Al::Left, th.dim, "Click one, then turn the knobs that it should move.");

    let x = LEFT + w + 8.0;
    let w = WIDE - w - 8.0;
    pane(pn, x, y, w, 296.0, "Envelopes");
    let e = ui::tabs(pn, "env", &["1 Loudness", "2 Filter", "3"], x + 110.0, y + 6.0, 260.0, 22.0);
    LINKS.chip(pn, ENV1 + e, "Move", x + w - 72.0, y + 7.0, 58.0, 20.0);
    ui::envelope(pn, env_at(e), x + 14.0, y + 38.0, w - 28.0, 126.0, pn.probe(show::ENV + e), CORAL);
    for j in 0..8 {
        LINKS.knob(pn, env_at(e) + j, x + 52.0 + j as f32 * 85.0, y + 210.0, 17.0);
    }
    pn.text(
        x + 14.0,
        y + 276.0,
        11.5,
        Al::Left,
        th.dim,
        "The first one is the loudness, the second one opens the filter. All of them can move anything.",
    );

    let y = y + 304.0;
    pane(pn, x, y, w, 302.0, "Slow waves");
    let k = ui::tabs(pn, "lfo", &["1", "2", "3", "4"], x + 110.0, y + 6.0, 150.0, 22.0);
    LINKS.chip(pn, LFO1 + k, "Move", x + w - 72.0, y + 7.0, 58.0, 20.0);
    let i = |l: L| lfo_at(k) + l as usize;
    ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 14.0, y + 38.0, 460.0, 138.0, pn.probe(show::TURN + k), BLUE);
    ui::wave_starts(pn, WAVE_TABLES[k], x + 484.0, y + 38.0, w - 498.0, 138.0, 3, BLUE);
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], x + 46.0, y + 222.0, 18.0, 72.0);
    pn.pick(i(L::SYNC), x + 320.0, y + 214.0, 90.0);
    pn.pick(i(L::MODE), x + 418.0, y + 214.0, 90.0);
    pn.pick(i(L::KIND), x + 516.0, y + 214.0, 130.0);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    if pn.button(&format!("Grid {}", ui::GRIDS[grid]), x + 516.0, y + 262.0, 100.0, 22.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
}

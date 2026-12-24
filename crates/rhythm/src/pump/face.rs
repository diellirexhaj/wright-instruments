//! The face of Pumpwright: flat, loud colours, thick lines, and the wave as large as possible.

use super::P::*;
use super::*;
use crate::curve::{BANKS, LIBRARY};
use crate::editor::{self, Look};

const INK: Color32 = rgb(0x1c1238);
const PAPER: Color32 = rgb(0xfff8e1);
const PINK: Color32 = rgb(0xff2f7e);
const BLUE: Color32 = rgb(0x2a5bff);
/// One colour for each lane.
const COLOURS: [Color32; LANES] =
    [PINK, rgb(0xff8a1f), rgb(0xffd52e), rgb(0x31c96b), rgb(0x19c5d9), rgb(0x8f5bff), BLUE, rgb(0xff6b4a), rgb(0x12b89a)];
const TITLES: [&str; LANES] = ["1", "2", "3", "4", "5", "6", "Pan", "Filter", "Width"];
const GRIDS: [usize; 6] = [0, 4, 8, 12, 16, 32];

pub fn draw(pn: &mut Panel) {
    dots(pn);
    let count = pn.pick_of(COUNT) + 1;
    let mut lane = (pn.num("lane") as usize).min(LANES - 1);
    if lane >= count && lane < BANDS {
        lane = 0;
    }
    pn.shared.probe[LOOKS_AT].set(lane as f32);
    let slot = if pn.pick_of(SLOT_BY) == 0 || pn.num("pinned") > 0.5 { pn.pick_of(SLOT) } else { pn.probe(SHOW_SLOT) as usize }.min(7);

    lanes(pn, lane, count);
    slots(pn, slot);
    let name = table(slot, lane);
    let start = first_of(pn, slot, lane);
    stage(pn, &name, &start, lane, 16.0, 58.0, 906.0, 330.0);
    toolbar(pn, &name, &start, 16.0, 400.0, 906.0);
    library(pn, &name, 938.0, 58.0, 206.0, 370.0);

    this_curve(pn, lane, 16.0, 444.0, 372.0, 204.0);
    timing(pn, 404.0, 444.0, 320.0, 204.0);
    more(pn, count, 740.0, 444.0, 404.0, 204.0);
}

/// What a lane plays when it has no curve: the same rule as in the sound.
fn first_of(pn: &Panel, slot: usize, lane: usize) -> Vec<Point> {
    let has = |s: usize, l: usize| pn.shared.array(&table(s, l)).map(|t| curve::points(&t));
    let in_slot = |s: usize| has(s, lane).or_else(|| (lane < BANDS).then(|| has(s, 0)).flatten());
    in_slot(slot).or_else(|| in_slot(0)).unwrap_or_else(|| at_first(lane))
}

/// Printed dots that grow towards a corner.
fn dots(pn: &Panel) {
    let deep = rgb(0xffc400);
    for j in 0..34 {
        for i in 0..60 {
            let (x, y) = (i as f32 * 20.0 + if j % 2 == 0 { 0.0 } else { 10.0 }, j as f32 * 20.0);
            let r = 8.5 * ((x / 1160.0) * 0.55 + (y / 664.0) * 0.6 - 0.12).clamp(0.0, 1.0);
            if r > 0.8 {
                pn.circle(x, y, r, deep);
            }
        }
    }
}

/// A flat box with a thick edge and a hard shadow.
fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, fill: Color32) {
    pn.fill(x + 5.0, y + 5.0, w, h, 0.0, INK);
    pn.fill(x, y, w, h, 0.0, fill);
    pn.frame(x, y, w, h, 0.0, 2.5, INK);
}

fn tag(pn: &Panel, x: f32, y: f32, w: f32, text: &str, fill: Color32) {
    pn.fill(x, y, w, 24.0, 0.0, INK);
    pn.title(x + 10.0, y + 12.0, 15.0, Al::Left, fill, text);
}

fn chip(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool, color: Color32) -> bool {
    let r = pn.touch(("chip", name, x as i32, y as i32), pn.rect(x, y, w, h), Sense::click());
    let base = if lit {
        color
    } else if r.hovered() {
        between(PAPER, color, 0.35)
    } else {
        PAPER
    };
    pn.fill(x, y, w, h, 0.0, base);
    pn.frame(x, y, w, h, 0.0, 2.0, INK);
    let ink = if lit && light(color) < 0.52 { Color32::WHITE } else { INK };
    pn.text(x + w / 2.0, y + h / 2.0, 11.5, Al::Mid, ink, name);
    r.clicked()
}

fn lanes(pn: &mut Panel, lane: usize, count: usize) {
    let mut x = 16.0;
    for k in 0..LANES {
        let shown = k < count || k >= BANDS;
        if !shown {
            continue;
        }
        let w = if k < BANDS { if count == 1 { 92.0 } else { 44.0 } } else { 78.0 };
        if k == BANDS {
            x += 14.0;
        }
        let r = pn.touch(("lane", k), pn.rect(x, 12.0, w, 34.0), Sense::click());
        if r.clicked() {
            pn.set_num("lane", k as f32);
        }
        let on = k == lane;
        let live = k < BANDS || pn.on([PAN_ON, FILTER_ON, WIDTH_ON][k - BANDS]);
        if on {
            pn.fill(x + 4.0, 16.0, w, 34.0, 0.0, INK);
        }
        pn.fill(x, 12.0, w, 34.0, 0.0, if live { COLOURS[k] } else { between(PAPER, COLOURS[k], if r.hovered() { 0.5 } else { 0.2 }) });
        pn.frame(x, 12.0, w, 34.0, 0.0, if on { 3.5 } else { 2.0 }, INK);
        let ink = if live && light(COLOURS[k]) < 0.5 { Color32::WHITE } else { INK };
        let text = if k == 0 && count == 1 { "Volume" } else { TITLES[k] };
        pn.title(x + w / 2.0, 29.0, 17.0, Al::Mid, ink, text);
        if k < BANDS && pn.v(LANE[k] as usize + 6) > 0.5 {
            pn.line((x + 5.0, 41.0), (x + w - 5.0, 17.0), 3.0, INK);
        }
        x += w + 7.0;
    }
    x += 10.0;
    pn.text(x, 29.0, 11.5, Al::Left, INK, "Split into");
    for k in 0..6 {
        if chip(pn, ["1", "2", "3", "4", "5", "6"][k], x + 58.0 + k as f32 * 23.0, 17.0, 24.0, 24.0, k + 1 == count, INK) {
            pn.set(COUNT, k as f32);
        }
    }
}

fn slots(pn: &mut Panel, slot: usize) {
    let by = pn.pick_of(SLOT_BY);
    let x = 938.0;
    for k in 0..8 {
        let playing = by > 0 && pn.probe(SHOW_SLOT) as usize == k;
        if chip(pn, SLOTS[k], x + k as f32 * 26.0, 12.0, 25.0, 34.0, k == slot, PINK) {
            pn.set(SLOT, k as f32);
            pn.set_num("pinned", if by > 0 { 1.0 } else { 0.0 });
        }
        if playing {
            pn.fill(x + k as f32 * 26.0 + 5.0, 38.0, 15.0, 4.0, 0.0, BLUE);
        }
    }
}

/// The wave before and after, and the curve on it.
fn stage(pn: &mut Panel, name: &str, start: &[Point], lane: usize, x: f32, y: f32, w: f32, h: f32) {
    card(pn, x, y, w, h, INK);
    let grid = GRIDS[(pn.num_or("grid", 4.0) as usize).min(5)];
    let parts = if grid == 0 { 4 } else { grid };
    let (ix, iy, iw, ih) = (x + 14.0, y + 16.0, w - 28.0, h - 32.0);
    for k in 0..parts {
        if k % 2 == 1 {
            pn.fill(ix + iw * k as f32 / parts as f32, y + 3.0, iw / parts as f32, h - 6.0, 0.0, rgb(0x271a4c));
        }
    }
    for k in 1..4 {
        pn.line((x + 3.0, iy + ih * k as f32 / 4.0), (x + w - 3.0, iy + ih * k as f32 / 4.0), 1.0, rgb(0x3a2b66));
    }
    let color = COLOURS[lane];
    let mid = iy + ih / 2.0;
    let wave = |pn: &Panel, from: usize, color: Color32, tall: f32| {
        let up: Vec<_> = (0..COLUMNS)
            .map(|k| pn.at(ix + iw * (k as f32 + 0.5) / COLUMNS as f32, mid - tall * pn.probe(from + k).min(1.2).powf(0.55) * ih * 0.5))
            .collect();
        let down: Vec<_> = up.iter().map(|q| pos2(q.x, 2.0 * pn.at(0.0, mid).y - q.y)).collect();
        draw::under(&pn.p, &up, pn.at(0.0, mid).y, color, color);
        draw::under(&pn.p, &down, pn.at(0.0, mid).y, color, color);
    };
    if pn.pick_of(START) == 3 || pn.pick_of(FOLLOW_FROM) == 1 && pn.v(FOLLOW) != 0.0 {
        wave(pn, SHOW_SIDE, rgb(0x2f4bb8), 0.98);
    }
    wave(pn, SHOW_IN, rgb(0x5d4a94), 0.95);
    wave(pn, SHOW_OUT, color, 0.95);
    // Where the song is.
    let phase = pn.probe(SHOW_PHASE + lane);
    let px = ix + iw * phase;
    pn.fill(px - 1.5, y + 3.0, 3.0, h - 6.0, 0.0, Color32::WHITE);
    let line = if light(color) > 0.5 && lane == 2 { Color32::WHITE } else { rgb(0xffe95c) };
    let look = Look {
        line,
        fill: clear(Color32::WHITE, 0.10),
        point: Color32::WHITE,
        ink: INK,
        width: 3.6,
        square: false,
        grid,
        pencil: pn.num("pencil") > 0.5,
    };
    let points = start.to_vec();
    let mouse = editor::edit(pn, name, &|| points.clone(), ix, iy, iw, ih, &look);
    let hit = pn.probe(SHOW_HIT);
    if hit > 0.03 && pn.pick_of(START) > 0 {
        pn.circle(x + w - 22.0, y + 22.0, 5.0 + 6.0 * hit, PINK);
    }
    if let Some((mx, my)) = mouse {
        let text = match lane {
            0..BANDS => {
                if pn.pick_of(LAW) == 1 {
                    format!("{:.0} dB", -48.0 * (1.0 - my))
                } else if my < 0.01 {
                    "silent".into()
                } else {
                    format!("{:.1} dB", 20.0 * my.log10())
                }
            }
            6 => format!("{} {:.0} %", if my < 0.5 { "left" } else { "right" }, (my * 200.0 - 100.0).abs()),
            7 => {
                let f = pn.v(FILTER_FROM) * (pn.v(FILTER_TO) / pn.v(FILTER_FROM)).powf(my);
                if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.1} kHz", f / 1000.0) }
            }
            _ => format!("{:.0} % wide", 200.0 * my),
        };
        let tx = (ix + iw * mx + 14.0).min(x + w - 80.0);
        let ty = (iy + ih * (1.0 - my) - 16.0).max(y + 14.0);
        pn.fill(tx - 6.0, ty - 10.0, 72.0, 20.0, 0.0, Color32::WHITE);
        pn.text(tx + 30.0, ty, 11.5, Al::Mid, INK, &text);
    }
}

fn toolbar(pn: &mut Panel, name: &str, start: &[Point], x: f32, y: f32, w: f32) {
    let pencil = pn.num("pencil") > 0.5;
    if chip(pn, "Points", x, y, 62.0, 28.0, !pencil, BLUE) {
        pn.set_num("pencil", 0.0);
    }
    if chip(pn, "Pencil", x + 60.0, y, 62.0, 28.0, pencil, BLUE) {
        pn.set_num("pencil", 1.0);
    }
    pn.text(x + 136.0, y + 14.0, 11.5, Al::Left, INK, "Grid");
    let now = pn.num_or("grid", 4.0) as usize;
    for (k, g) in ["off", "4", "8", "12", "16", "32"].into_iter().enumerate() {
        if chip(pn, g, x + 166.0 + k as f32 * 32.0, y, 34.0, 28.0, k == now, INK) {
            pn.set_num("grid", k as f32);
        }
    }
    let p = editor::load(pn, name, &|| start.to_vec());
    let grid = GRIDS[now.min(5)].max(4);
    let mut new = None;
    let all = [("<", 28.0), (">", 28.0), ("Mirror", 58.0), ("Flip", 46.0), ("Double", 58.0), ("Halve", 52.0), ("Chance", 62.0)];
    let mut at = x + 382.0;
    for (k, (text, bw)) in all.into_iter().enumerate() {
        if chip(pn, text, at, y, bw, 28.0, false, PINK) {
            new = Some(match k {
                0 => curve::turned(&p, -1.0 / grid as f32),
                1 => curve::turned(&p, 1.0 / grid as f32),
                2 => curve::mirrored(&p),
                3 => curve::flipped(&p),
                4 => curve::doubled(&p),
                5 => curve::halved(&p),
                _ => curve::chance((pn.time * 7919.0) as u32 ^ 0x5bd1, grid),
            });
        }
        at += bw - 2.0;
    }
    if chip(pn, "Copy", x + w - 180.0, y, 52.0, 28.0, false, BLUE) {
        pn.shared.set_array("my curve", curve::write(&p));
    }
    if chip(pn, "Paste", x + w - 130.0, y, 54.0, 28.0, false, BLUE) {
        new = pn.shared.array("my curve").map(|t| curve::points(&t));
    }
    if chip(pn, "Reset", x + w - 78.0, y, 56.0 + 22.0, 28.0, false, BLUE) {
        new = Some(curve::ready("Classic"));
    }
    if let Some(points) = new {
        editor::save(pn, name, &points);
    }
}

fn library(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, h: f32) {
    card(pn, x, y, w, h, PAPER);
    let bank = (pn.num("bank") as usize).min(BANKS.len() - 1);
    for (k, b) in BANKS.iter().enumerate() {
        let (c, r) = ((k % 3) as f32, (k / 3) as f32);
        if chip(pn, b, x + 8.0 + c * 63.0, y + 9.0 + r * 25.0, 65.0, 27.0, k == bank, COLOURS[k]) {
            pn.set_num("bank", k as f32);
        }
    }
    let all: Vec<_> = LIBRARY.iter().filter(|r| r.bank == BANKS[bank]).collect();
    let (cols, cw) = (3, 63.0);
    let ch = ((h - 92.0) / all.len().div_ceil(3) as f32 + 4.0).min(72.0);
    let now = pn.shared.array(name).unwrap_or_default();
    let mut hovered = None;
    for (k, r) in all.iter().enumerate() {
        let (cx, cy) = (x + 9.0 + (k % cols) as f32 * cw, y + 68.0 + (k / cols) as f32 * (ch - 4.0));
        let points = (r.make)();
        let lit = curve::write(&points) == now;
        let touch = pn.touch(("ready", r.name), pn.rect(cx, cy, cw - 3.0, ch - 8.0), Sense::click());
        pn.fill(
            cx,
            cy,
            cw - 3.0,
            ch - 8.0,
            0.0,
            if lit {
                INK
            } else if touch.hovered() {
                between(PAPER, COLOURS[bank], 0.4)
            } else {
                Color32::WHITE
            },
        );
        pn.frame(cx, cy, cw - 3.0, ch - 8.0, 0.0, 1.5, INK);
        editor::show(
            pn,
            &points,
            cx + 5.0,
            cy + 6.0,
            cw - 13.0,
            ch - 20.0,
            1.8,
            if lit { rgb(0xffe95c) } else { INK },
            clear(COLOURS[bank], 0.55),
        );
        if touch.hovered() {
            hovered = Some(r.name);
        }
        if touch.clicked() {
            editor::save(pn, name, &points);
        }
    }
    let shown = all.iter().find(|r| curve::write(&(r.make)()) == now).map(|r| r.name);
    pn.text(x + w / 2.0, y + h - 13.0, 11.5, Al::Mid, INK, hovered.or(shown).unwrap_or("Drawn by hand"));
}

fn this_curve(pn: &mut Panel, lane: usize, x: f32, y: f32, w: f32, h: f32) {
    card(pn, x, y, w, h, PAPER);
    let base = LANE[lane] as usize;
    let title = match lane {
        0..BANDS if pn.pick_of(COUNT) == 0 => "Volume".into(),
        0..BANDS => format!("Band {}", lane + 1),
        _ => TITLES[lane].to_owned(),
    };
    tag(pn, x, y, w, &title, COLOURS[lane]);
    pn.pick(base, x + 16.0, y + 52.0, 116.0);
    if pn.pick_of(base) == 0 {
        pn.slider(base + 1, x + 16.0, y + 96.0, 116.0);
    } else {
        let beats = QUARTERS[pn.pick_of(base).min(23)];
        pn.text(
            x + 16.0,
            y + 92.0,
            11.0,
            Al::Left,
            pn.th.dim,
            &if beats == 1.0 {
                "one beat".into()
            } else if beats > 1.0 {
                format!("{beats:.3} beats").replace(".000", "").replace("500 ", "5 ")
            } else {
                format!("1/{:.0} of a beat", 1.0 / beats)
            },
        );
        pn.text(x + 16.0, y + 107.0, 11.0, Al::Left, pn.th.dim, "in time with the song");
    }
    let filter = lane == 7;
    pn.knob(base + 2, x + if filter { 172.0 } else { 180.0 }, y + 72.0, 27.0);
    pn.knob(base + 3, x + if filter { 234.0 } else { 252.0 }, y + 72.0, if filter { 17.0 } else { 20.0 });
    if lane < BANDS {
        pn.knob(base + 4, x + 322.0, y + 72.0, 20.0);
        for (k, (name, color)) in [("Solo", rgb(0xffd52e)), ("Mute", PINK)].into_iter().enumerate() {
            let on = pn.on(base + 5 + k);
            if chip(pn, name, x + 16.0 + k as f32 * 60.0, y + 158.0, 58.0, 28.0, on, color) {
                pn.set_norm(base + 5 + k, !on as u8 as f32);
            }
        }
        pn.text(x + 146.0, y + 164.0, 11.0, Al::Left, pn.th.dim, "Now");
        let g = pn.probe(SHOW_GAIN + lane);
        pn.fill(x + 176.0, y + 158.0, 180.0, 12.0, 0.0, clear(INK, 0.12));
        pn.fill(x + 176.0, y + 158.0, 180.0 * (g / 2.0).sqrt().min(1.0), 12.0, 0.0, COLOURS[lane]);
        pn.frame(x + 176.0, y + 158.0, 180.0, 12.0, 0.0, 1.5, INK);
        pn.text(
            x + 356.0,
            y + 182.0,
            11.0,
            Al::Right,
            INK,
            &if g < 0.004 { "silent".into() } else { format!("{:+.1} dB", 20.0 * g.log10()) },
        );
        return;
    }
    let on = [PAN_ON, FILTER_ON, WIDTH_ON][lane - BANDS];
    let lit = pn.on(on);
    if chip(
        pn,
        if lit { "On" } else { "Off: click to use it" },
        x + 16.0,
        y + 158.0,
        if lit { 60.0 } else { 140.0 },
        28.0,
        lit,
        COLOURS[lane],
    ) {
        pn.set_norm(on as usize, !lit as u8 as f32);
    }
    if lane == 7 {
        pn.pick(FILTER_KIND, x + 170.0, y + 162.0, 110.0);
        pn.knob(FILTER_FROM, x + 288.0, y + 72.0, 17.0);
        pn.knob(FILTER_TO, x + 342.0, y + 72.0, 17.0);
        pn.knob(FILTER_RES, x + 326.0, y + 152.0, 17.0);
    } else {
        pn.text(
            x + 170.0,
            y + 172.0,
            11.0,
            Al::Left,
            pn.th.dim,
            if lane == 6 { "Up is right, down is left." } else { "Up is wide, down is mono." },
        );
    }
}

fn timing(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    card(pn, x, y, w, h, PAPER);
    tag(pn, x, y, w, "Start and time", rgb(0x19c5d9));
    pn.pick(START, x + 16.0, y + 52.0, 88.0);
    pn.pick(PLAY, x + 112.0, y + 52.0, 104.0);
    pn.pick(SLOT_BY, x + 16.0, y + 100.0, 88.0);
    pn.pick(LAW, x + 112.0, y + 100.0, 104.0);
    pn.pick(SWING_UNIT, x + 16.0, y + 148.0, 88.0);
    if pn.pick_of(SLOT_BY) == 2 {
        pn.slider(ROUNDS, x + 112.0, y + 152.0, 104.0);
    } else {
        pn.slider(TOUCH, x + 112.0, y + 152.0, 104.0);
    }
    pn.knob(DEPTH, x + 268.0, y + 56.0, 20.0);
    pn.knob(SWING, x + 242.0, y + 118.0, 15.0);
    pn.knob(SMOOTH, x + 292.0, y + 118.0, 15.0);
    let late = pn.v(SMOOTH);
    pn.text(x + 268.0, y + 176.0, 10.5, Al::Mid, pn.th.dim, &format!("edges {:.1} ms", late * 1000.0));
}

fn more(pn: &mut Panel, count: usize, x: f32, y: f32, w: f32, h: f32) {
    card(pn, x, y, w, h, PAPER);
    pn.fill(x, y, w, 24.0, 0.0, INK);
    let tab = (pn.num("more") as usize).min(2);
    for (k, name) in ["Bands", "Listen", "Compressor"].into_iter().enumerate() {
        let (tx, tw) = (x + 8.0 + k as f32 * 92.0, 86.0);
        let r = pn.touch(("more", k), pn.rect(tx, y, tw, 24.0), Sense::click());
        if r.clicked() {
            pn.set_num("more", k as f32);
        }
        if k == tab {
            pn.fill(tx, y + 3.0, tw, 24.0, 0.0, PAPER);
        }
        pn.title(
            tx + tw / 2.0,
            y + 13.0,
            14.0,
            Al::Mid,
            if k == tab {
                INK
            } else if r.hovered() {
                Color32::WHITE
            } else {
                rgb(0xffd52e)
            },
            name,
        );
    }
    match tab {
        0 => bands(pn, count, x + 12.0, y + 36.0, w - 24.0, h - 48.0),
        1 => {
            pn.slider(SENSE, x + 16.0, y + 50.0, 172.0);
            pn.slider(LISTEN_LOW, x + 16.0, y + 86.0, 172.0);
            pn.slider(LISTEN_HIGH, x + 16.0, y + 122.0, 172.0);
            pn.slider(WAIT, x + 16.0, y + 158.0, 172.0);
            pn.fill(x + 201.0, y + 34.0, 2.0, h - 46.0, 0.0, INK);
            pn.pick(FOLLOW_FROM, x + 216.0, y + 52.0, 94.0);
            pn.knob(FOLLOW, x + 354.0, y + 62.0, 22.0);
            pn.knob(FOLLOW_UP, x + 240.0, y + 124.0, 17.0);
            pn.knob(FOLLOW_DOWN, x + 296.0, y + 124.0, 17.0);
            let e = pn.probe(SHOW_FOLLOW);
            pn.fill(x + 334.0, y + 118.0, 52.0, 12.0, 0.0, clear(INK, 0.12));
            pn.fill(x + 334.0, y + 118.0, 52.0 * e.sqrt().min(1.0), 12.0, 0.0, BLUE);
            pn.frame(x + 334.0, y + 118.0, 52.0, 12.0, 0.0, 1.5, INK);
            pn.text(x + 216.0, y + 178.0, 10.5, Al::Left, pn.th.dim, "Right ducks, left opens.");
        }
        _ => {
            let on = pn.on(COMP);
            if chip(pn, if on { "On" } else { "Off" }, x + 16.0, y + 42.0, 60.0, 26.0, on, PINK) {
                pn.set_norm(COMP as usize, !on as u8 as f32);
            }
            pn.pick(COMP_FROM, x + 92.0, y + 46.0, 104.0);
            // Turned down to the left, as on a ruler.
            let less = -pn.probe(SHOW_COMP);
            pn.fill(x + 212.0, y + 46.0, 176.0, 14.0, 0.0, clear(INK, 0.12));
            pn.fill(x + 212.0 + 176.0 * (1.0 - (less / 24.0).min(1.0)), y + 46.0, 176.0 * (less / 24.0).min(1.0), 14.0, 0.0, PINK);
            pn.frame(x + 212.0, y + 46.0, 176.0, 14.0, 0.0, 1.5, INK);
            for k in 0..=4 {
                pn.text(x + 388.0 - 44.0 * k as f32, y + 69.0, 9.5, if k == 0 { Al::Right } else { Al::Mid }, INK, &format!("{}", k * 6));
            }
            pn.knob_grid(
                &[COMP_AT as usize, COMP_RATIO as usize, COMP_UP as usize, COMP_DOWN as usize, COMP_GAIN as usize],
                x + 8.0,
                y + 124.0,
                w - 16.0,
                5,
                23.0,
                0.0,
            );
        }
    }
}

fn bands(pn: &mut Panel, count: usize, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, INK);
    let place = |f: f32| x + w * Panel::freq_place(f).clamp(0.0, 1.0);
    let mut edges = vec![x];
    for k in 0..count - 1 {
        edges.push(place(pn.v(CUT1 as usize + k)));
    }
    edges.push(x + w);
    let old = pn.p.clone();
    for b in 0..count {
        let (a, e) = (edges[b], edges[b + 1].max(edges[b]));
        pn.p = old.with_clip_rect(pn.rect(a, y, e - a, h));
        let points: Vec<_> =
            (0..128).map(|k| pn.at(x + w * k as f32 / 127.0, y + h * (1.0 - 0.94 * pn.probe(SHOW_SPECTRUM + k)))).collect();
        draw::under(&pn.p, &points, pn.at(0.0, y + h).y, COLOURS[b], COLOURS[b]);
    }
    pn.p = old;
    for (f, name) in [(100.0, "100"), (1000.0, "1k"), (10_000.0, "10k")] {
        pn.text(place(f), y + h - 9.0, 9.5, Al::Mid, Color32::WHITE, name);
    }
    if count == 1 {
        pn.text(x + w / 2.0, y + 16.0, 11.0, Al::Mid, Color32::WHITE, "One band: choose more at the top");
    }
    for k in 0..count - 1 {
        let i = CUT1 as usize + k;
        let cx = edges[k + 1];
        let r = pn.touch(("cut", k), pn.rect(cx - 8.0, y, 16.0, h), Sense::drag());
        if r.dragged() {
            let to = pn.norm(i) + r.drag_delta().x / w * (1000f32).ln() / (16_000.0f32 / 30.0).ln();
            pn.set_norm(i, to.clamp(0.0, 1.0));
        }
        let near = r.hovered() || r.dragged();
        pn.fill(cx - 1.5, y, 3.0, h, 0.0, Color32::WHITE);
        let ty = y + 14.0 + (k % 2) as f32 * 22.0;
        pn.fill(cx - 26.0, ty - 9.0, 52.0, 18.0, 0.0, if near { rgb(0xffd52e) } else { Color32::WHITE });
        let f = pn.v(i);
        let text = if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.1} kHz", f / 1000.0) };
        pn.text(cx, ty, 10.5, Al::Mid, INK, &text);
    }
}

/// Numbers of the window that do not start at zero.
trait Or {
    fn num_or(&self, name: &'static str, start: f32) -> f32;
}

impl Or for Panel<'_> {
    fn num_or(&self, name: &'static str, start: f32) -> f32 {
        self.mem.nums.get(name).copied().unwrap_or(start)
    }
}

//! The face of Wheelwright: a walnut console with its drawbars, the box with the horn beside it,
//! and below the keys everything that is inside.

use super::P::*;
use super::{CALLED, DRUM, HORN, HORN_SPEED, HOT, SETS, TABLES, WHEEL_AT, factory};
use wright_core::face::*;

const IVORY: Color32 = rgb(0xf1e9d6);
const BROWN: Color32 = rgb(0x6b3a22);
const BLACK: Color32 = rgb(0x1b1917);
const BRASS: Color32 = rgb(0xd9b15c);
const RED: Color32 = rgb(0xb5302a);
const TAU: f32 = std::f32::consts::TAU;

pub fn draw(pn: &mut Panel) {
    bed(pn, 16.0, 12.0, 942.0, 202.0);
    cabinet(pn, 970.0, 12.0, 194.0, 202.0);
    zones(pn, 24.0, 222.0, 1132.0);
    pn.keys(24.0, 234.0, 1132.0, 66.0, 24, 96);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Wheels and contacts", "Valves and speaker", "Preset keys"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 142.0, 312.0, 138.0, 25.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    let hint = [
        "Every wheel turns all the time; the bright ones are connected",
        "Drag the microphones around the box",
        "Draw the levels; click a name to use it",
    ][tab.min(2)];
    pn.text(1164.0, 325.0, 11.0, Al::Right, pn.th.dim, hint);
    match tab {
        0 => inside(pn, 346.0),
        1 => behind(pn, 346.0),
        _ => presets(pn, 346.0),
    }
}

fn called(pn: &Panel, manual: usize) -> usize {
    let k = match pn.pick_of([U_SET, L_SET][manual]) {
        0 if pn.on(CALL) => pn.probe(CALLED + manual) as usize,
        k => k,
    };
    k.min(12)
}

/// The panel with the drawbars and the tabs between them.
fn bed(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    draw::shadow(&pn.p, pn.rect(x, y + 3.0, w, h), 5.0, 10.0, Color32::BLACK);
    pn.surface(x, y, w, h, Surface::Wood, rgb(0x4a2a17));
    pn.frame(x, y, w, h, 3.0, 1.5, shade(BRASS, -0.35));
    pn.fill(x + 8.0, y + 34.0, w - 16.0, h - 42.0, 3.0, rgb(0x120c08));
    pn.grad(x + 8.0, y + 34.0, w - 16.0, 14.0, 3.0, clear(Color32::BLACK, 0.7), clear(Color32::BLACK, 0.0));
    let names = ["16", "5\u{2153}", "8", "4", "2\u{2154}", "2", "1\u{2157}", "1\u{2153}", "1"];
    let colors = [BROWN, BROWN, IVORY, IVORY, BLACK, IVORY, BLACK, BLACK, IVORY];
    for (manual, (first, set, bx, name)) in
        [(U1, U_SET, x + 20.0, "Upper manual"), (L1, L_SET, x + 636.0, "Lower manual")].into_iter().enumerate()
    {
        pn.write(Face::Serif, bx, y + 18.0, 15.0, Al::Left, BRASS, name);
        pn.pick_bare(set, bx + 180.0, y + 7.0, 104.0);
        for k in 0..9 {
            pn.drawbar(first as usize + k, bx + 14.0 + k as f32 * 32.0, y + 42.0, 108.0, colors[k], names[k]);
        }
        let now = called(pn, manual);
        if now > 0 {
            // A preset key takes the drawbars out of the way.
            pn.fill(bx - 6.0, y + 92.0, 300.0, 26.0, 4.0, clear(rgb(0x120c08), 0.92));
            pn.frame(bx - 6.0, y + 92.0, 300.0, 26.0, 4.0, 1.0, RED);
            pn.text(bx + 144.0, y + 105.0, 12.0, Al::Mid, IVORY, &format!("Preset key {} plays instead of the drawbars", SETS[now]));
        }
    }
    pn.write(Face::Serif, x + 582.0, y + 18.0, 15.0, Al::Mid, BRASS, "Pedals");
    pn.drawbar(P16, x + 564.0, y + 42.0, 108.0, BROWN, "16");
    pn.drawbar(P8, x + 600.0, y + 42.0, 108.0, IVORY, "8");

    // Percussion and scanner.
    let mx = x + 326.0;
    pn.write(Face::Serif, mx, y + 18.0, 15.0, Al::Left, BRASS, "Percussion");
    for (k, (p, words)) in
        [(PERC, ["Off", "On"]), (PERC_SOFT, ["Normal", "Soft"]), (PERC_FAST, ["Slow", "Fast"]), (PERC_THIRD, ["Second", "Third"])]
            .into_iter()
            .enumerate()
    {
        rocker(pn, p, words, mx + k as f32 * 52.0, y + 42.0, 48.0, 50.0);
    }
    pn.write(Face::Serif, mx, y + 109.0, 13.0, Al::Left, BRASS, "Vibrato and chorus");
    rocker(pn, VIB_UP, ["Upper", "Upper"], mx, y + 122.0, 48.0, 50.0);
    rocker(pn, VIB_LOW, ["Lower", "Lower"], mx + 52.0, y + 122.0, 48.0, 50.0);
    pn.bare_knob(Knob::Chicken, rgb(0x2a2420), VIB as usize, mx + 158.0, y + 150.0, 19.0);
    for (k, name) in super::VIBS.iter().enumerate() {
        let a = (-135.0 + 270.0 * k as f32 / 5.0f32).to_radians();
        let on = pn.pick_of(VIB) == k;
        pn.text(
            mx + 158.0 + 34.0 * a.sin(),
            y + 150.0 - 32.0 * a.cos(),
            10.5,
            Al::Mid,
            if on { pn.th.accent } else { clear(IVORY, 0.6) },
            name,
        );
    }
}

/// A tab that tips up and down.
fn rocker(pn: &mut Panel, p: super::P, words: [&str; 2], x: f32, y: f32, w: f32, h: f32) {
    let on = pn.on(p);
    let r = pn.touch(("rocker", p as usize), pn.rect(x, y, w, h), Sense::click());
    if r.clicked() {
        pn.set(p, !on as u8 as f32);
    }
    let base = if on { RED } else { rgb(0x2a2420) };
    pn.fill(x, y, w, h, 4.0, rgb(0x050302));
    let (hi, lo) = (shade(base, if on { -0.25 } else { 0.28 }), shade(base, if on { 0.22 } else { -0.2 }));
    pn.grad(x + 1.5, y + 1.5, w - 3.0, h * 0.5 - 1.5, 3.0, hi, shade(base, 0.02));
    pn.grad(x + 1.5, y + h * 0.5, w - 3.0, h * 0.5 - 1.5, 3.0, shade(base, 0.02), lo);
    if r.hovered() {
        pn.frame(x + 1.5, y + 1.5, w - 3.0, h - 3.0, 3.0, 1.0, clear(IVORY, 0.4));
    }
    pn.text(
        x + w / 2.0,
        y + if on { h * 0.68 } else { h * 0.32 },
        11.0,
        Al::Mid,
        if on { Color32::WHITE } else { clear(IVORY, 0.8) },
        words[on as usize],
    );
}

/// The box with the horn above and the drum below.
fn cabinet(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    draw::shadow(&pn.p, pn.rect(x, y + 3.0, w, h), 5.0, 10.0, Color32::BLACK);
    pn.surface(x, y, w, h, Surface::Wood, rgb(0x5a3018));
    pn.frame(x, y, w, h, 3.0, 1.5, rgb(0x20110a));
    let (gx, gw) = (x + 12.0, w - 24.0);
    let glow = pn.falling("horn", pn.shared.peaks[2].get().max(pn.shared.peaks[3].get())).min(1.0);
    let rooms = [(y + 10.0, 76.0), (y + 94.0, 66.0)];
    for (gy, gh) in rooms {
        pn.fill(gx, gy, gw, gh, 3.0, rgb(0x0b0705));
        pn.glow(gx + gw / 2.0, gy + gh / 2.0, 62.0, clear(rgb(0xff9a3c), 0.10 + 0.30 * glow));
    }
    let (cx, cy) = (gx + gw / 2.0, y + 50.0);
    let a = pn.probe(HORN) * TAU;
    // Two horns, only one of them sounds; the other is a weight.
    pn.grad(cx - 5.0, cy, 10.0, 34.0, 1.0, rgb(0x6a6259), rgb(0x2d2925));
    let mut both = [(a, IVORY), (a + TAU / 2.0, rgb(0xb9ae98))];
    if both[0].0.sin() > 0.0 {
        both.swap(0, 1);
    }
    for (a, c) in both {
        let (across, toward) = (a.cos(), a.sin());
        let ex = cx + 62.0 * across;
        let size = 17.0 + 4.0 * toward;
        let c = shade(c, 0.10 * toward - 0.08);
        pn.shape(&[(cx, cy - 5.0), (ex, cy - size), (ex, cy + size), (cx, cy + 5.0)], c);
        // The mouth is a circle seen from the side.
        let wide = size * toward.abs().max(0.12);
        let circle = |q: f32| -> Vec<(f32, f32)> {
            (0..20)
                .map(|k| {
                    let t = k as f32 / 20.0 * TAU;
                    (ex + q * wide * t.cos(), cy + q * size * t.sin())
                })
                .collect()
        };
        pn.shape(&circle(1.0), shade(c, 0.12));
        if toward > 0.0 {
            pn.shape(&circle(0.8), between(rgb(0x1a100a), rgb(0xff9a3c), 0.35 * glow));
        }
    }
    pn.circle(cx, cy, 8.0, rgb(0x3a332c));
    pn.circle(cx, cy, 4.0, BRASS);
    // The drum with its scoop.
    let b = pn.probe(DRUM) * TAU;
    let (dy, dh) = (y + 103.0, 48.0);
    pn.grad(cx - 52.0, dy, 104.0, dh, 4.0, rgb(0x8f7250), rgb(0x4e3c29));
    for k in 0..10 {
        let q = b + k as f32 * TAU / 10.0;
        if q.sin() > 0.0 {
            pn.line((cx + 52.0 * q.cos(), dy + 2.0), (cx + 52.0 * q.cos(), dy + dh - 2.0), 1.0, clear(Color32::BLACK, 0.4 * q.sin()));
        }
    }
    if b.sin() > -0.2 {
        let sx = cx + 40.0 * b.cos();
        let half = 18.0 * (b.sin() + 0.2) / 1.2;
        let (l, r) = ((sx - half).max(cx - 52.0), (sx + half).min(cx + 52.0));
        pn.grad(l, dy + 7.0, (r - l).max(1.0), dh - 14.0, 3.0, rgb(0x0d0805), rgb(0x2b1c10));
    }
    // Slats in front.
    for (gy, gh) in rooms {
        for k in 0..(gh / 12.0) as usize {
            pn.grad(gx, gy + 7.0 + k as f32 * 12.0, gw, 2.6, 0.0, rgb(0x7a4524), rgb(0x3c1f0f));
        }
    }
    pn.choice(TURN, x + 10.0, y + h - 32.0, w - 20.0, 24.0);
}

/// Shows which part of the keyboard plays which manual.
fn zones(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let black = |k: i32| matches!(k.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
    let whites = (24..=96).filter(|k| !black(*k)).count() as f32;
    let place = |k: i32| x + w * (24..k.clamp(24, 97)).filter(|j| !black(*j)).count() as f32 / whites;
    let mut parts: Vec<(i32, i32, &str, Color32)> = Vec::new();
    match pn.pick_of(PLAY) {
        0 => parts.push((24, 97, "Upper manual", BRASS)),
        1 => {
            let feet = pn.v(FEET_BELOW) as i32;
            let split = (pn.v(SPLIT) as i32).max(feet);
            parts.push((24, feet, "Pedals", BROWN));
            parts.push((feet.max(24), split, "Lower manual", RED));
            parts.push((split.max(24), 97, "Upper manual", BRASS));
        }
        _ => parts.push((24, 97, "Channel 1 upper, channel 2 lower, channel 3 pedals", BRASS)),
    }
    if pn.on(CALL) {
        parts.push((24, 36, "Presets", rgb(0xe8e2d4)));
    }
    for (a, b, name, c) in parts {
        let (l, r) = (place(a), place(b));
        if r - l < 4.0 {
            continue;
        }
        pn.fill(l + 1.0, y - 3.0, r - l - 2.0, 13.0, 2.0, shade(c, -0.15));
        if r - l > 60.0 {
            pn.text((l + r) / 2.0, y + 3.2, 10.0, Al::Mid, if light(c) > 0.45 { rgb(0x1c100a) } else { IVORY }, name);
        }
    }
}

fn inside(pn: &mut Panel, y: f32) {
    let th = pn.th;
    // The generator: wheels in two rows, slowed down a hundred times.
    pn.glass(16.0, y, 1148.0, 92.0);
    let combo = pn.pick_of(MODEL) > 0;
    let time = pn.time as f32;
    let step = 1132.0 / 46.0;
    for w in 0..91usize {
        let (row, col) = (w % 2, w / 2);
        let cx = 24.0 + step * (col as f32 + 0.38 + 0.25 * row as f32);
        let cy = y + 22.0 + 32.0 * row as f32;
        let level = (pn.probe(WHEEL_AT + w) * 1.4).sqrt().min(1.0);
        let r = 9.6;
        if level > 0.02 {
            pn.glow(cx, cy, 20.0, clear(th.accent, 0.75 * level));
        }
        if combo {
            // Boards with parts instead of wheels.
            pn.fill(cx - 7.0, cy - 9.0, 14.0, 18.0, 1.5, between(rgb(0x1f3a2a), rgb(0x8fe0a0), level));
            pn.fill(cx - 3.5, cy - 5.0, 7.0, 6.0, 1.0, rgb(0x0d0d0d));
            continue;
        }
        let metal = between(rgb(0x6d665c), rgb(0xffe9b8), level);
        let teeth = (2usize << (w / 12)).min(14);
        let turn = time * (0.25 + 0.03 * (w % 12) as f32) * if row == 0 { 1.0 } else { -1.0 };
        let half = TAU / (2 * teeth) as f32;
        for k in 0..teeth {
            let a = TAU * turn + 2.0 * half * k as f32;
            let b = a + half;
            pn.shape(&[(cx, cy), (cx + r * a.cos(), cy + r * a.sin()), (cx + r * b.cos(), cy + r * b.sin())], metal);
        }
        pn.circle(cx, cy, r * 0.78, shade(metal, -0.12));
        pn.circle(cx, cy, 2.0, rgb(0x15100c));
        let a = TAU * turn;
        pn.line((cx + 3.0 * a.cos(), cy + 3.0 * a.sin()), (cx + 6.0 * a.cos(), cy + 6.0 * a.sin()), 1.2, rgb(0x2a211a));
    }
    pn.text(26.0, y + 81.0, 10.0, Al::Left, th.dim, if combo { "Dividers, from low to high" } else { "Wheel 1, 33 Hz" });
    pn.text(1154.0, y + 81.0, 10.0, Al::Right, th.dim, if combo { "" } else { "Wheel 91, 5925 Hz" });

    let y = y + 102.0;
    let h = 230.0;
    pn.group(16.0, y, 640.0, h, "Generator and contacts");
    pn.choice(MODEL, 30.0, y + 32.0, 612.0, 26.0);
    pn.knob_grid(
        &[AGE as usize, LEAK as usize, HUM as usize, ROB as usize, CLICK as usize, CLICK_OFF as usize, STAGGER as usize],
        24.0,
        y + 92.0,
        624.0,
        7,
        21.0,
        70.0,
    );
    pn.line((32.0, y + 146.0), (640.0, y + 146.0), 1.0, clear(th.ink, 0.12));
    pn.switch(GEARS, 32.0, y + 170.0);
    pn.switch(FOLD, 32.0, y + 198.0);
    pn.knobs(&[VIB_SPEED as usize, PERC_LEVEL as usize, PERC_TIME as usize], 212.0, y + 178.0, 19.0, 74.0);
    pn.switch(PERC_EACH, 404.0, y + 170.0);
    pn.pick_bare(TAB, 404.0, y + 188.0, 130.0);
    pn.knob(REEDS, 594.0, y + 178.0, 19.0);

    pn.group(668.0, y, 496.0, h, "Manuals");
    pn.choice(PLAY, 682.0, y + 32.0, 468.0, 26.0);
    pn.knob_grid(
        &[SPLIT as usize, FEET_BELOW as usize, LOWER_UP as usize, L_LEVEL as usize, P_LEVEL as usize, P_RING as usize],
        676.0,
        y + 92.0,
        480.0,
        6,
        21.0,
        70.0,
    );
    pn.line((684.0, y + 146.0), (1148.0, y + 146.0), 1.0, clear(th.ink, 0.12));
    pn.switch(CALL, 684.0, y + 170.0);
    let hint = "The lowest octave then chooses registrations instead of playing.";
    pn.text(684.0, y + 200.0, 11.0, Al::Left, th.dim, hint);
}

fn behind(pn: &mut Panel, y: f32) {
    let th = pn.th;
    let h = 332.0;
    // The swell pedal.
    pn.group(16.0, y, 128.0, h, "Swell pedal");
    let r = pn.touch("treadle", pn.rect(34.0, y + 34.0, 92.0, 240.0), Sense::click_and_drag());
    let mut n = pn.v(SWELL);
    if (r.dragged() || r.is_pointer_button_down_on())
        && let Some(at) = r.interact_pointer_pos()
    {
        n = (1.0 - (at.y - pn.at(0.0, y + 50.0).y) / 208.0).clamp(0.0, 1.0);
        pn.set(SWELL, n);
    }
    pn.fill(38.0, y + 38.0, 84.0, 232.0, 5.0, rgb(0x080504));
    let (a, b) = (10.0 + 12.0 * n, 22.0 - 12.0 * n);
    pn.shape(
        &[
            (38.0 + b * 0.6, y + 46.0 + a * 0.4),
            (122.0 - b * 0.6, y + 46.0 + a * 0.4),
            (122.0 - a * 0.6, y + 262.0 - b * 0.4),
            (38.0 + a * 0.6, y + 262.0 - b * 0.4),
        ],
        rgb(0x3b3632),
    );
    for k in 0..15 {
        let ly = y + 62.0 + k as f32 * 13.0;
        pn.line((54.0, ly), (106.0, ly), 4.0, rgb(0x191614));
        pn.line((54.0, ly - 1.5), (106.0, ly - 1.5), 1.0, clear(IVORY, 0.12 + 0.2 * n));
    }
    pn.fill(52.0, y + 50.0 + 200.0 * (1.0 - n), 56.0, 6.0, 2.0, BRASS);
    pn.text(80.0, y + 288.0, 12.0, Al::Mid, th.ink, &pn.defs[SWELL as usize].text(n, pn.defs));
    pn.text(80.0, y + 306.0, 10.5, Al::Mid, th.dim, "also controller 11");

    // Valves with their glow.
    pn.group(156.0, y, 404.0, 158.0, "Valves");
    let hot = pn.falling("hot", pn.probe(HOT)).min(1.0);
    for k in 0..3 {
        let vx = 186.0 + k as f32 * 36.0;
        pn.glow(vx, y + 74.0, 30.0, clear(rgb(0xff7a2a), 0.25 + 0.6 * hot));
        pn.grad(vx - 11.0, y + 42.0, 22.0, 58.0, 9.0, clear(rgb(0xcfd8dc), 0.30), clear(rgb(0x7f8a90), 0.12));
        pn.frame(vx - 11.0, y + 42.0, 22.0, 58.0, 9.0, 1.0, clear(IVORY, 0.35));
        pn.fill(vx - 5.0, y + 56.0, 10.0, 34.0, 1.0, rgb(0x4a4642));
        pn.fill(vx - 1.5, y + 54.0, 3.0, 38.0, 1.0, between(rgb(0xb8431a), rgb(0xffd98a), hot));
        pn.fill(vx - 10.0, y + 100.0, 20.0, 10.0, 1.0, rgb(0x1a1512));
    }
    pn.knobs(&[DRIVE as usize, BASS as usize, TREBLE as usize, SPRING as usize, LEVEL as usize], 314.0, y + 72.0, 19.0, 53.0);
    pn.text(358.0, y + 138.0, 11.0, Al::Mid, th.dim, "The swell pedal stands before the valves: more of it is more drive.");

    let y2 = y + 170.0;
    pn.group(156.0, y2, 236.0, 162.0, "");
    pn.switch_named(WAH, 170.0, y2 + 21.0, "Wah");
    pn.pick_bare(WAH_KIND, 250.0, y2 + 10.0, 130.0);
    pn.knob_grid(&[WAH_DEPTH as usize, WAH_PEAK as usize, WAH_SPEED as usize], 162.0, y2 + 84.0, 224.0, 3, 21.0, 70.0);
    pn.group(404.0, y2, 156.0, 162.0, "");
    pn.switch_named(DIRT, 416.0, y2 + 21.0, "Dirt");
    pn.pick_bare(DIRT_KIND, 474.0, y2 + 10.0, 78.0);
    pn.knob_grid(&[DIRT_AMOUNT as usize, DIRT_TONE as usize], 408.0, y2 + 84.0, 148.0, 2, 21.0, 70.0);

    // The box from above.
    pn.group(572.0, y, 592.0, h, "Turning speaker");
    pn.pick_bare(SPEAKER, 960.0, y + 7.0, 190.0);
    pn.glass(584.0, y + 32.0, 250.0, 236.0);
    let (cx, cy) = (709.0, y + 92.0);
    let per = 38.0;
    let half = pn.v(MIC_ANGLE).to_radians() / 2.0;
    pn.surface(cx - 40.0, cy - 40.0, 80.0, 80.0, Surface::Wood, rgb(0x6a3a1e));
    pn.circle(cx, cy, 34.0, rgb(0x120b07));
    // Straight to the front is down in the picture.
    let turned = pn.probe(HORN) * TAU;
    for (a, c) in [(turned + TAU / 2.0, rgb(0x8a8070)), (turned, IVORY)] {
        let (dx, dy) = (a.sin(), a.cos());
        pn.shape(
            &[
                (cx - dy * 3.0, cy + dx * 3.0),
                (cx + dx * 30.0 - dy * 11.0, cy + dy * 30.0 + dx * 11.0),
                (cx + dx * 30.0 + dy * 11.0, cy + dy * 30.0 - dx * 11.0),
                (cx + dy * 3.0, cy - dx * 3.0),
            ],
            c,
        );
    }
    pn.circle(cx, cy, 4.0, BRASS);
    let reach = 48.0 + pn.v(MIC_FAR) * per;
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (mx, my) = (cx + reach * (half * side).sin(), cy + reach * (half * side).cos());
        pn.line((cx, cy), (mx, my), 1.0, clear(th.accent, 0.35));
        let r = pn.touch(("mic", k), pn.rect(mx - 15.0, my - 15.0, 30.0, 30.0), Sense::click_and_drag());
        if r.dragged()
            && let Some(at) = r.interact_pointer_pos()
        {
            let q = at - pn.at(cx, cy);
            pn.set(MIC_FAR, ((q.length() - 48.0) / per).clamp(0.1, 3.0));
            pn.set(MIC_ANGLE, (q.x.atan2(q.y).abs().to_degrees() * 2.0).clamp(0.0, 180.0));
        }
        pn.circle(mx, my, 10.0, if r.hovered() { rgb(0x4a4640) } else { rgb(0x2a2622) });
        pn.ring(mx, my, 10.0, 1.5, BRASS);
        pn.text(mx, my, 10.5, Al::Mid, IVORY, ["L", "R"][k]);
    }
    pn.text(709.0, y + 258.0, 10.5, Al::Mid, th.dim, &format!("The horn turns {:.1} times a second", pn.probe(HORN_SPEED)));
    pn.knob_grid(
        &[
            HORN_SLOW as usize,
            HORN_FAST as usize,
            DRUM_SLOW as usize,
            DRUM_FAST as usize,
            INERTIA as usize,
            MIC_FAR as usize,
            MIC_ANGLE as usize,
            BALANCE as usize,
            WOOD as usize,
            MOTOR as usize,
            ROTOR as usize,
        ],
        842.0,
        y + 62.0,
        314.0,
        4,
        21.0,
        82.0,
    );
    pn.text(598.0, y + 298.0, 11.5, Al::Left, th.dim, "\u{201c}Share\u{201d} turned down lets this speaker be heard instead:");
    pn.pick_bare(CABINET, 950.0, y + 287.0, 200.0);
}

fn presets(pn: &mut Panel, y: f32) {
    let th = pn.th;
    for manual in 0..2 {
        let table = TABLES[manual];
        let gy = y + manual as f32 * 168.0;
        pn.group(16.0, gy, 1148.0, 160.0, "");
        pn.write(Face::Serif, 30.0, gy + 40.0, 15.0, Al::Left, BRASS, ["Upper", "Lower"][manual]);
        if pn.shared.array(table).is_none_or(|d| d.len() != 108) {
            pn.shared.set_array(table, factory(manual));
        }
        let (gx, gw) = (92.0, 1062.0);
        let step = gw / 12.0;
        pn.glass(gx, gy + 32.0, gw, 92.0);
        for k in 1..12 {
            pn.fill(gx + step * k as f32 - 0.7, gy + 34.0, 1.4, 88.0, 0.0, clear(th.ink, 0.25));
        }
        pn.bars(table, gx + 2.0, gy + 34.0, gw - 4.0, 88.0, 108, (0.0, 8.0), 0.0, if manual == 0 { BRASS } else { RED });
        let mut data = pn.shared.array(table).unwrap_or_else(|| factory(manual));
        let now = called(pn, manual);
        for k in 0..12 {
            let kx = gx + step * k as f32;
            if small(pn, ("call", manual, k), SETS[k + 1], kx + 3.0, gy + 7.0, 34.0, now == k + 1) {
                pn.set([U_SET, L_SET][manual], if now == k + 1 { 0.0 } else { (k + 1) as f32 });
            }
            if small(pn, ("take", manual, k), "Take", kx + 40.0, gy + 7.0, 44.0, false) {
                for f in 0..9 {
                    data[k * 9 + f] = pn.v([U1, L1][manual] as usize + f);
                }
                pn.shared.set_array(table, data.clone());
                pn.mem.touched = true;
            }
            let sum: String = (0..9).map(|f| char::from(b'0' + data[k * 9 + f].round().clamp(0.0, 8.0) as u8)).collect();
            pn.write(
                Face::Mono,
                kx + step / 2.0,
                gy + 141.0,
                11.0,
                Al::Mid,
                if now == k + 1 { th.accent } else { th.dim },
                &format!("{} {} {}", &sum[..2], &sum[2..6], &sum[6..]),
            );
        }
        for (k, line) in ["\u{201c}Take\u{201d}", "copies the", "drawbars", "into it"].iter().enumerate() {
            pn.text(30.0, gy + 62.0 + 14.0 * k as f32, 10.5, Al::Left, th.dim, line);
        }
    }
}

/// A button whose name may appear more than once.
fn small(pn: &mut Panel, id: (&str, usize, usize), name: &str, x: f32, y: f32, w: f32, lit: bool) -> bool {
    let r = pn.touch(id, pn.rect(x, y, w, 20.0), Sense::click());
    let c = if lit { pn.th.accent } else { shade(pn.th.panel, if r.hovered() { 0.16 } else { 0.08 }) };
    pn.fill(x, y, w, 20.0, 3.0, c);
    pn.text(x + w / 2.0, y + 10.0, 11.0, Al::Mid, if lit { rgb(0x1c100a) } else { pn.th.ink }, name);
    r.clicked()
}

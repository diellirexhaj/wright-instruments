//! The window of Bendwright: a heavy red pedal seen from above, with a treadle that tips when it
//! is pulled, and a small stage around it.

use super::P::*;
use super::{STEPS, seen, start_steps};
use crate::kit::called;
use wright_core::face::*;

const GOLD: Color32 = rgb(0xffc93c);
const CREAM: Color32 = rgb(0xfff3dc);
const BLACK: Color32 = rgb(0x17110f);

pub fn draw(pn: &mut Panel) {
    pedal(pn, 366.0, 14.0, 328.0, 430.0);
    left(pn);
    right(pn);
    bottom(pn);
}

/// Cast iron, painted, with a chipped edge.
fn block(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x + 1.0, y + 4.0, w, h, 9.0, clear(Color32::BLACK, 0.4));
    pn.grad(x, y, w, h, 9.0, rgb(0xc3222a), rgb(0x9a1218));
    pn.frame(x, y, w, h, 9.0, 1.4, rgb(0x4e070b));
    pn.frame(x + 1.5, y + 1.5, w - 3.0, h - 3.0, 8.0, 1.0, clear(Color32::WHITE, 0.16));
    if !name.is_empty() {
        pn.title(x + 14.0, y + 17.0, 17.0, Al::Left, GOLD, name);
    }
}

fn dial(pn: &mut Panel, p: super::P, x: f32, y: f32, r: f32, name: &str) {
    let (_, near) = pn.bare_knob(Knob::Chicken, BLACK, p as usize, x, y, r);
    let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
    pn.text(x, y + r + 12.0, 11.0, Al::Mid, if near { GOLD } else { CREAM }, &text);
}

fn signed(x: f32) -> String {
    if x.abs() < 0.005 {
        "0".into()
    } else if (x - x.round()).abs() < 0.005 {
        format!("{x:+.0}")
    } else {
        format!("{x:+.1}")
    }
}

fn pedal(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    // The housing.
    pn.fill(x + 2.0, y + 7.0, w, h, 26.0, clear(Color32::BLACK, 0.5));
    pn.grad(x, y, w, h, 26.0, rgb(0xd9262e), rgb(0x8c0f15));
    pn.frame(x, y, w, h, 26.0, 1.6, rgb(0x4e070b));
    pn.frame(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 24.0, 1.2, clear(Color32::WHITE, 0.22));
    let t = pn.probe(seen::PEDAL);
    let shift = pn.probe(seen::SHIFT);
    // A display between two lamps.
    pn.fill(x + 92.0, y + 14.0, w - 184.0, 58.0, 7.0, rgb(0x4e070b));
    pn.fill(x + 95.0, y + 17.0, w - 190.0, 52.0, 5.0, rgb(0x1a0607));
    let words = signed((shift * 10.0).round() / 10.0).replace('+', "");
    // It is drawn from its left upper corner.
    let wide = 34.0 * 0.52 * (1.42 * words.chars().filter(|c| *c != '.').count() as f32 - 0.42);
    pn.seven(x + (w - wide) / 2.0, y + 26.0, 34.0, rgb(0xff5a3c), &words);
    pn.led(x + 52.0, y + 34.0, 8.0, GOLD, pn.probe(seen::PICK));
    pn.text(x + 52.0, y + 54.0, 10.0, Al::Mid, CREAM, "pick");
    let hold = pn.on(HOLD);
    pn.led(x + w - 52.0, y + 34.0, 8.0, rgb(0x6fd3ff), if hold { 1.0 } else { 0.0 });
    pn.text(x + w - 52.0, y + 54.0, 10.0, Al::Mid, CREAM, "hold");

    // The treadle: the end that is pressed down is farther away and smaller.
    let (cx, top, bottom) = (x + w / 2.0, y + 96.0, y + h - 50.0);
    let toe = 104.0 - 13.0 * t;
    let heel = 91.0 + 13.0 * t;
    let (top, bottom) = (top + 9.0 * t, bottom - 9.0 * (1.0 - t));
    let edge = |s: f32, grow: f32| {
        let half = toe + (heel - toe) * s + grow;
        let py = top + (bottom - top) * s;
        (cx - half, cx + half, py)
    };
    // Its shadow falls longer where it stands up.
    for k in 0..4 {
        let g = k as f32 * 3.0;
        pn.shape(
            &[
                (cx - toe - g, top + 8.0 + 9.0 * (1.0 - t)),
                (cx + toe + g, top + 8.0 + 9.0 * (1.0 - t)),
                (cx + heel + g, bottom + 6.0 + 11.0 * t),
                (cx - heel - g, bottom + 6.0 + 11.0 * t),
            ],
            clear(Color32::BLACK, 0.16),
        );
    }
    let (a, b) = (edge(0.0, 5.0), edge(1.0, 5.0));
    pn.shape(&[(a.0, a.2 - 5.0), (a.1, a.2 - 5.0), (b.1, b.2 + 5.0), (b.0, b.2 + 5.0)], rgb(0xc9ccd1));
    pn.path(&[(a.0, a.2 - 5.0), (a.1, a.2 - 5.0)], 1.5, Color32::WHITE);
    let (a, b) = (edge(0.0, 0.0), edge(1.0, 0.0));
    pn.shape(&[(a.0, a.2), (a.1, a.2), (b.1, b.2), (b.0, b.2)], rgb(0x1d1a19));
    // Rubber ribs that catch the light where the treadle faces it.
    for k in 0..19 {
        let s = (k as f32 + 0.6) / 19.4;
        let (l, r, py) = edge(s, -9.0);
        let light = 0.16 + 0.22 * (1.0 - (s - t).abs());
        pn.line((l, py), (r, py), 5.0, rgb(0x0c0a0a));
        pn.line((l, py - 2.0), (r, py - 2.0), 1.4, clear(Color32::WHITE, light));
    }
    let (_, _, middle) = edge(0.5, 0.0);
    pn.fill(cx - 62.0, middle - 19.0, 124.0, 38.0, 5.0, rgb(0x1d1a19));
    pn.frame(cx - 62.0, middle - 19.0, 124.0, 38.0, 5.0, 1.2, clear(GOLD, 0.7));
    pn.title(cx, middle, 24.0, Al::Mid, GOLD, "PITCH");
    // Toe and heel say where they lead.
    pn.fill(cx - 32.0, top + 8.0, 64.0, 22.0, 4.0, GOLD);
    pn.title(cx, top + 19.0, 15.0, Al::Mid, BLACK, &signed(pn.v(TOE)));
    pn.fill(cx - 32.0, bottom - 30.0, 64.0, 22.0, 4.0, GOLD);
    pn.title(cx, bottom - 19.0, 15.0, Al::Mid, BLACK, &signed(pn.v(HEEL)));

    let r = pn
        .touch("treadle", pn.rect(cx - 104.0, top, 208.0, bottom - top), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::ResizeVertical);
    let hand = pn.pick_of(HAND);
    if r.dragged() && r.drag_delta().y != 0.0 {
        // Pulled towards the toe it goes to the toe.
        let new = (pn.v(PEDAL) - r.drag_delta().y / (bottom - top) * 1.2).clamp(0.0, 1.0);
        pn.set(PEDAL, new);
    }
    if r.double_clicked() {
        let new = if pn.v(PEDAL) > 0.5 { 0.0 } else { 1.0 };
        pn.set(PEDAL, new);
    }
    let words = match (pn.pick_of(MOTION), hand) {
        (1, _) => "moves by itself at every pick",
        (2 | 3, _) => "moves by itself with the beat",
        (_, 1) => "waits for the wheel or a pedal",
        (_, 2) => "waits for the pitch wheel",
        (_, 3) => "C4 on the keys is no shift",
        _ => "pull the treadle, double click for toe or heel",
    };
    pn.text(cx, y + h - 20.0, 11.0, Al::Mid, CREAM, words);
}

fn left(pn: &mut Panel) {
    block(pn, 14.0, 14.0, 338.0, 104.0, "");
    pn.choice(METHOD, 28.0, 26.0, 310.0, 26.0);
    dial(pn, TIGHT, 62.0, 80.0, 15.0, "Tight");
    dial(pn, SENSE, 128.0, 80.0, 15.0, "Feels picks");
    let words = ["whole chords, hardly any delay", "one string at a time, the cleanest", "two heads that take turns, warbling"]
        [pn.pick_of(METHOD).min(2)];
    pn.text(178.0, 76.0, 11.0, Al::Left, rgb(0xf7cdb4), words);

    block(pn, 14.0, 128.0, 338.0, 192.0, "TREADLE");
    pn.pick_bare(HAND, 118.0, 134.0, 108.0);
    pn.pick_bare(STEPPED, 232.0, 134.0, 108.0);
    pn.choice(MOTION, 28.0, 166.0, 310.0, 24.0);
    dial(pn, HEEL, 54.0, 222.0, 19.0, "Heel");
    dial(pn, TOE, 112.0, 222.0, 19.0, "Toe");
    let motion = pn.pick_of(MOTION);
    let (a, b) = if motion == 1 { ((TIME, "Takes"), (SHAPE, "Curve")) } else { ((RISE, "Up"), (FALL, "Down")) };
    dial(pn, a.0, 170.0, 222.0, 15.0, a.1);
    dial(pn, b.0, 222.0, 222.0, 15.0, b.1);
    if matches!(motion, 2 | 3) {
        dial(pn, SHAPE, 268.0, 222.0, 13.0, "Curve");
        pn.pick_bare(BEAT, 282.0, 282.0, 58.0);
        pn.text(276.0, 293.0, 11.0, Al::Right, CREAM, "there in");
    }
    // The way of the treadle as a line.
    way(pn, 28.0, 266.0, if matches!(motion, 2 | 3) { 180.0 } else { 310.0 }, 42.0);

    block(pn, 14.0, 330.0, 338.0, 114.0, "VOICES");
    pn.pick_bare(HARMONY, 108.0, 336.0, 124.0);
    let how = pn.pick_of(HARMONY);
    if how == 3 || pn.pick_of(STEPPED) == 2 {
        pn.pick_bare(KEY, 238.0, 336.0, 42.0);
        pn.pick_bare(SCALE, 284.0, 336.0, 58.0);
    }
    match how {
        0 => pn.text(183.0, 398.0, 12.0, Al::Mid, rgb(0xf7cdb4), "One voice. Choose more above."),
        1 => {
            dial(pn, CENTS, 130.0, 394.0, 18.0, "Cents");
            dial(pn, SPREAD, 230.0, 394.0, 18.0, "Spread");
        }
        _ => {
            for (k, (p, name)) in
                [(DIST_1, "Second"), (LEVEL_1, "Level"), (DIST_2, "Third"), (LEVEL_2, "Level"), (SPREAD, "Spread")].into_iter().enumerate()
            {
                dial(pn, p, 48.0 + 54.0 * k as f32, 396.0, 15.0, name);
            }
            pn.switch(FOLLOW, 306.0, 392.0);
        }
    }
}

/// What was played, and where it was bent to, over the last seconds.
fn lines(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let head = pn.probe(seen::HEAD) as usize;
    let at = |ago: usize| {
        let k = seen::WAY + 2 * ((head + seen::LONG - ago) % seen::LONG);
        let note = pn.probe(k);
        (note > 0.0).then(|| (note, note + pn.probe(k + 1)))
    };
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for (a, b) in (0..seen::LONG).filter_map(at) {
        (low, high) = (low.min(a).min(b), high.max(a).max(b));
    }
    if low > high {
        return;
    }
    let (low, high) = ((low - 2.0).min(high - 14.0), high + 2.0);
    let place = |note: f32| y + h - (note - low) / (high - low) * h;
    let mut octave = (low / 12.0).ceil() * 12.0;
    while octave < high {
        pn.line((x, place(octave)), (x + w, place(octave)), 1.0, clear(CREAM, 0.14));
        pn.text(x + w - 2.0, place(octave) - 6.0, 9.0, Al::Right, clear(CREAM, 0.4), &called(octave));
        octave += 12.0;
    }
    for (bent, color, wide) in [(false, clear(CREAM, 0.6), 1.3), (true, GOLD, 2.2)] {
        let mut part: Vec<(f32, f32)> = Vec::new();
        for ago in 0..=seen::LONG {
            let point = if ago < seen::LONG { at(ago) } else { None };
            match point {
                Some((a, b)) => part.push((x + w * (1.0 - ago as f32 / seen::LONG as f32), place(if bent { b } else { a }))),
                None => {
                    if part.len() > 2 {
                        pn.path(&part, wide, color);
                    }
                    part.clear();
                }
            }
        }
    }
}

/// How the treadle will go, with a dot where it is.
fn way(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 4.0, rgb(0x1a0607));
    let (motion, k) = (pn.pick_of(MOTION), 4f32.powf(pn.v(SHAPE)));
    let line: Vec<(f32, f32)> = (0..=48)
        .map(|i| {
            let t = i as f32 / 48.0;
            let s = match motion {
                1 | 2 => t.powf(k),
                3 => (1.0 - (2.0 * t - 1.0).abs()).powf(k),
                _ => t,
            };
            (x + 6.0 + t * (w - 12.0), y + h - 6.0 - s * (h - 12.0))
        })
        .collect();
    let now = pn.probe(seen::PEDAL);
    if matches!(motion, 1..=3) {
        pn.path(&line, 1.8, GOLD);
    } else {
        pn.line((x + 6.0, y + h / 2.0), (x + w - 6.0, y + h / 2.0), 1.0, clear(GOLD, 0.3));
    }
    let py = if matches!(motion, 1..=3) { y + h - 6.0 - now * (h - 12.0) } else { y + h / 2.0 };
    let px = if motion == 1 || motion == 2 { x + 6.0 + now.powf(1.0 / k) * (w - 12.0) } else { x + 6.0 + now * (w - 12.0) };
    pn.glow(px, py, 9.0, GOLD);
    pn.circle(px, py, 3.5, CREAM);
}

fn right(pn: &mut Panel) {
    block(pn, 708.0, 14.0, 338.0, 104.0, "SHARDS");
    pn.pick_bare(SYNC, 812.0, 20.0, 84.0);
    pn.switch_named(BACK, 916.0, 32.0, "Backwards");
    let length = if pn.pick_of(SYNC) == 0 { (SPLICE, "Length") } else { (SPLICE, "(synced)") };
    for (k, (p, name)) in [(SHARDS, "Shards"), length, (SHARD_PITCH, "Pitch"), (REPEAT, "Repeats")].into_iter().enumerate() {
        dial(pn, p, 752.0 + 82.0 * k as f32, 70.0, 18.0, name);
    }
    block(pn, 708.0, 128.0, 338.0, 92.0, "METAL");
    pn.switch_named(TRACK, 812.0, 145.0, "Bell follows the note");
    for (k, (p, name)) in [(SLIP, "Slip"), (RING, "Ring"), (RING_HZ, "Bell")].into_iter().enumerate() {
        dial(pn, p, 768.0 + 108.0 * k as f32, 180.0, 16.0, name);
    }
    block(pn, 708.0, 230.0, 164.0, 90.0, "BODY");
    dial(pn, KEEP, 752.0, 280.0, 16.0, "Keep");
    dial(pn, THROAT, 826.0, 280.0, 16.0, "Size");
    let hold = pn.on(HOLD);
    block(pn, 882.0, 230.0, 164.0, 90.0, "");
    let r = pn.touch("hold", pn.rect(894.0, 240.0, 140.0, 68.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let y = if hold { 3.0 } else { 0.0 };
    pn.circle(964.0, 272.0 + 3.0, 28.0, rgb(0x4e070b));
    pn.circle(964.0, 270.0 + y, 26.0, rgb(0xc9ccd1));
    pn.circle(964.0, 268.5 + y, 22.0, if r.hovered() { rgb(0xf4f6f8) } else { rgb(0xe3e6ea) });
    pn.ring(964.0, 268.5 + y, 17.0, 1.0, clear(Color32::BLACK, 0.18));
    pn.title(964.0, 268.5 + y, 13.0, Al::Mid, if hold { rgb(0x1879a8) } else { BLACK }, "HOLD");
    pn.text(964.0, 309.0, 10.5, Al::Mid, CREAM, if hold { "the chord stays" } else { "keeps the chord" });
    if r.clicked() {
        pn.set(HOLD, !hold as u8 as f32);
    }
    block(pn, 708.0, 330.0, 338.0, 114.0, "AMP");
    for (k, (p, name)) in [(DRIVE, "Drive"), (DARK, "Darker"), (ROOM, "Room"), (DRY, "Dry"), (WET, "Bent")].into_iter().enumerate() {
        dial(pn, p, 744.0 + 66.0 * k as f32, 388.0, 18.0, name);
    }
}

fn bottom(pn: &mut Panel) {
    let (x, y, w, h) = (14.0, 456.0, 1032.0, 170.0);
    block(pn, x, y, w, h, "");
    // What goes in and what comes out, on a scale of notes.
    let gx = 30.0;
    pn.fill(gx, y + 14.0, 306.0, h - 28.0, 5.0, rgb(0x1a0607));
    let chords = pn.pick_of(METHOD) == 0;
    if !chords {
        lines(pn, gx + 6.0, y + 46.0, 294.0, h - 68.0);
    }
    let bars = if chords { 48 } else { 0 };
    for k in 0..bars {
        let l = pn.probe(seen::BANDS + k);
        let bx = gx + 6.0 + k as f32 * 6.13;
        let tall = l * (h - 66.0);
        pn.fill(bx, y + h - 22.0 - tall, 4.6, tall, 1.0, between(rgb(0x8c0f15), GOLD, l));
    }
    let note = pn.probe(seen::NOTE);
    let name = |n: f32| if (12.0..120.0).contains(&n) { called(n) } else { "-".into() };
    let mut words =
        if note > 0.0 { format!("{}  to  {}", name(note), name(note + pn.probe(seen::SHIFT))) } else { "no single note".to_owned() };
    for p in [seen::SECOND, seen::THIRD] {
        let d = pn.probe(p);
        if note > 0.0 && d < 90.0 {
            words += &format!("  {}", name(note + d));
        }
    }
    pn.write(Face::Mono, gx + 10.0, y + 30.0, 13.0, Al::Left, if note > 0.0 { CREAM } else { rgb(0x8a5a50) }, &words);

    // The steps.
    let on = pn.pick_of(MOTION) == 4;
    pn.title(356.0, y + 24.0, 17.0, Al::Left, if on { GOLD } else { clear(GOLD, 0.5) }, "STEPS");
    if !on && pn.button("Walk", 424.0, y + 13.0, 66.0, 22.0, false) {
        pn.set(MOTION, 4.0);
    }
    if on && pn.button("Walking", 424.0, y + 13.0, 76.0, 22.0, true) {
        pn.set(MOTION, 0.0);
    }
    if pn.shared.array(STEPS).is_none() {
        pn.shared.set_array(STEPS, start_steps());
    }
    let (sx, sy, sw, sh) = (356.0, y + 42.0, 512.0, h - 66.0);
    let count = pn.v(COUNT) as usize;
    let now = pn.probe(seen::STEP) as usize;
    let cell = sw / 16.0;
    let mut steps = pn.shared.array(STEPS).unwrap_or_else(start_steps);
    steps.resize(16, 0.0);
    pn.fill(sx, sy, sw, sh, 4.0, rgb(0x1a0607));
    for line in [-12.0f32, 0.0, 12.0] {
        let ly = sy + sh / 2.0 - line / 24.0 * (sh / 2.0 - 6.0);
        pn.line((sx, ly), (sx + sw, ly), 1.0, clear(CREAM, if line == 0.0 { 0.35 } else { 0.12 }));
    }
    let r = pn.touch("steps", pn.rect(sx, sy, sw, sh), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    if let Some(p) = r.interact_pointer_pos()
        && (r.dragged() || r.drag_started() || r.clicked())
    {
        let k = (((p.x - pn.origin.x - sx) / cell).max(0.0) as usize).min(15);
        let new = (-(p.y - pn.origin.y - sy - sh / 2.0) / (sh / 2.0 - 6.0) * 24.0).clamp(-24.0, 24.0).round();
        if steps[k] != new {
            pn.shared.edit(STEPS, k, new, start_steps);
            pn.mem.touched = true;
            steps[k] = new;
        }
    }
    for (k, s) in steps.iter().enumerate() {
        let (cx, used) = (sx + k as f32 * cell, k < count);
        let middle = sy + sh / 2.0;
        let to = middle - s / 24.0 * (sh / 2.0 - 6.0);
        let lit = on && k == now;
        if lit {
            pn.fill(cx + 1.0, sy, cell - 2.0, sh, 2.0, clear(GOLD, 0.16));
        }
        let color = if !used {
            clear(CREAM, 0.14)
        } else if lit {
            GOLD
        } else if on {
            rgb(0xe8545a)
        } else {
            rgb(0x8a3a3a)
        };
        pn.fill(cx + 4.0, to.min(middle), cell - 8.0, (to - middle).abs().max(1.0), 1.0, clear(color, 0.35));
        pn.fill(cx + 3.0, to - 3.0, cell - 6.0, 6.0, 2.0, color);
        pn.text(cx + cell / 2.0, sy + sh + 10.0, 10.0, Al::Mid, if used { CREAM } else { clear(CREAM, 0.35) }, &signed(*s));
    }
    dial(pn, COUNT, 912.0, y + 48.0, 16.0, "Count");
    dial(pn, SLIDE, 992.0, y + 48.0, 16.0, "Slide");
    dial(pn, CHOP, 912.0, y + 116.0, 16.0, "Chop");
    pn.pick(PACE, 950.0, y + 112.0, 84.0);
}

//! The window of Harmonywright: a sheet of paper on which every voice leaves a stroke of
//! watercolour.

use super::P::*;
use super::{PATH, STEPS, VOICES, seen, start_steps};
use crate::kit::called;
use crate::scales::belongs;
use wright_core::face::*;

const INKS: [Color32; VOICES] =
    [rgb(0xc8553d), rgb(0xd9962b), rgb(0x7d8f35), rgb(0x2f8f7f), rgb(0x3079a8), rgb(0x4f519c), rgb(0x8d4b90), rgb(0xcf5f80)];
const INK: Color32 = rgb(0x2b2a33);

pub fn draw(pn: &mut Panel) {
    let path = pn.pick_of(DELAY) as f32;
    if pn.shared.array(PATH).and_then(|t| t.first().copied()).unwrap_or(0.0) != path {
        pn.shared.set_array(PATH, vec![path]);
        pn.shared.say("The host learns the new delay when it starts the audio again");
    }
    pn.choice(SOURCE, 20.0, 12.0, 500.0, 26.0);
    pn.pick_bare(KEY, 536.0, 14.0, 62.0);
    pn.pick_bare(SCALE, 606.0, 14.0, 152.0);
    pn.text(
        1100.0,
        25.0,
        11.5,
        Al::Right,
        pn.th.dim,
        &if path > 0.5 {
            "the lead passes at once, the voices follow 29 ms later".to_owned()
        } else {
            format!("delay {:.0} ms", pn.probe(seen::DELAY) * 1000.0)
        },
    );
    paper(pn, 20.0, 50.0, 660.0, 292.0);
    side(pn);
    chords(pn);
    for k in 0..VOICES {
        strip(pn, k, 20.0 + 135.5 * k as f32, 392.0);
    }
}

/// A knob with a shorter name than the host shows.
fn dial(pn: &mut Panel, p: super::P, x: f32, y: f32, r: f32, color: Color32, name: &str) {
    let (_, near) = pn.bare_knob(Knob::Sketch, color, p as usize, x, y, r);
    let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
    pn.text(x, y + r + 11.0, 10.5, Al::Mid, if near { pn.th.accent } else { pn.th.dim }, &text);
}

/// A stroke with a wet brush: pale inside, darker where the water dried.
fn stroke(pn: &Panel, points: &[(f32, f32, f32)], color: Color32) {
    if points.len() < 2 {
        return;
    }
    let line: Vec<(f32, f32)> = points.iter().map(|p| (p.0, p.1)).collect();
    let wide = points.iter().map(|p| p.2).sum::<f32>() / points.len() as f32;
    pn.path(&line, wide * 2.3, clear(color, 0.07));
    pn.path(&line, wide * 1.5, clear(color, 0.16));
    let upper: Vec<_> = points.iter().map(|p| pn.at(p.0, p.1 - p.2 * 0.5)).collect();
    let lower: Vec<_> = points.iter().map(|p| pn.at(p.0, p.1 + p.2 * 0.5)).collect();
    for k in 1..points.len() {
        let wet = 0.32 + 0.10 * ((points[k].0 * 0.083).sin() + (points[k].0 * 0.031 + points[k].1 * 0.05).sin());
        draw::polygon(&pn.p, vec![upper[k - 1], upper[k], lower[k], lower[k - 1]], clear(color, wet));
    }
    for edge in [upper, lower] {
        pn.p.add(egui::Shape::line(edge, egui::Stroke::new(1.0, clear(color, 0.55))));
    }
}

/// A drop that fell on the paper.
fn blot(pn: &Panel, x: f32, y: f32, r: f32, color: Color32, strength: f32) {
    for k in 0..6 {
        let a = k as f32 * 1.047 + x * 0.13;
        let far = r * (0.30 + 0.13 * (k as f32 * 2.3 + x).sin());
        pn.circle(x + a.cos() * far, y + a.sin() * far, r * 0.74, clear(color, 0.12 * strength));
    }
    pn.circle(x, y, r * 0.86, clear(color, 0.35 * strength));
    pn.ring(x, y, r * 0.9, 1.0, clear(color, 0.5 * strength));
}

fn paper(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 2.0, y + 3.0, w, h, 4.0, clear(INK, 0.10));
    pn.fill(x, y, w, h, 3.0, rgb(0xfffcf4));
    pn.frame(x, y, w, h, 3.0, 1.0, rgb(0xd9cfbb));
    let head = pn.probe(seen::HEAD) as usize;
    let all: Vec<f32> = (0..9 * seen::COLUMNS).map(|i| pn.probe(seen::STREAM + i)).collect();
    let at = |ago: usize, k: usize| all[9 * ((head + seen::COLUMNS * 2 - 1 - ago) % seen::COLUMNS) + k];
    // The view follows what is sung.
    let (mut low, mut high) = (127f32, 0f32);
    for ago in 0..seen::COLUMNS {
        for k in 0..9 {
            let n = at(ago, k);
            if n > 0.0 {
                (low, high) = (low.min(n), high.max(n));
            }
        }
    }
    let empty = high == 0.0;
    if empty {
        (low, high) = (50.0, 74.0);
    }
    let (goal_low, goal_high) = ((low - 3.0).min((low + high) / 2.0 - 10.0), (high + 3.0).max((low + high) / 2.0 + 10.0));
    let (mut a, mut b) = (pn.num("low"), pn.num("high"));
    if b == 0.0 {
        (a, b) = (goal_low, goal_high);
    }
    a += (goal_low - a) * 0.12;
    b += (goal_high - b) * 0.12;
    pn.set_num("low", a);
    pn.set_num("high", b);
    let place = |n: f32| y + h - (n - a) / (b - a) * h;
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(x, y, w, h));
    let row = h / (b - a);
    for n in a.floor() as i32..=b.ceil() as i32 {
        if !belongs(pn.pick_of(SCALE), pn.pick_of(KEY), n) {
            continue;
        }
        let home = (n - pn.pick_of(KEY) as i32).rem_euclid(12) == 0;
        pn.line(
            (x + 34.0, place(n as f32)),
            (x + w, place(n as f32)),
            if home { 1.2 } else { 0.7 },
            clear(INK, if home { 0.20 } else { 0.09 }),
        );
        if (row > 7.0 || home) && place(n as f32) > y + 7.0 && place(n as f32) < y + h - 7.0 {
            pn.text(x + 28.0, place(n as f32), 9.5, Al::Right, clear(INK, if home { 0.75 } else { 0.4 }), &called(n as f32));
        }
    }
    let step = (w - 64.0) / seen::COLUMNS as f32;
    let right = x + w - 26.0;
    for k in (0..9).rev() {
        let color = if k == 0 { INK } else { INKS[k - 1] };
        let wide = if k == 0 { 2.6 } else { 5.0 + 8.0 * pn.norm(LEVEL_1 as usize + 7 * (k - 1)) };
        let mut part: Vec<(f32, f32, f32)> = Vec::new();
        for ago in 0..seen::COLUMNS - 1 {
            let n = at(ago, k);
            let far = part.last().is_some_and(|l| (l.1 - place(n)).abs() > row * 1.6);
            if n <= 0.0 || far {
                stroke(pn, &part, color);
                part.clear();
            }
            if n > 0.0 {
                // The brush is never held quite still.
                let shake = 1.0 + 0.16 * ((head as f32 - ago as f32) * 0.21 + k as f32).sin();
                part.push((right - ago as f32 * step, place(n), wide * shake));
            }
        }
        stroke(pn, &part, color);
        let n = at(0, k);
        if n > 0.0 && k > 0 {
            blot(pn, right + 6.0, place(n), 7.0, color, 1.6);
        } else if n > 0.0 {
            pn.circle(right + 6.0, place(n), 3.5, INK);
        }
    }
    if empty {
        pn.title(x + w / 2.0 + 14.0, y + h / 2.0 - 12.0, 22.0, Al::Mid, INK, "Sing, and the others join in");
        let words = if pn.pick_of(SOURCE) >= 2 {
            "Hold a chord on the keyboard: every key becomes a voice."
        } else {
            "Every voice paints its own line. The thin dark one is yours."
        };
        pn.text(x + w / 2.0 + 14.0, y + h / 2.0 + 14.0, 12.5, Al::Mid, pn.th.dim, words);
    }
    pn.p = whole;
}

/// What is set for everybody.
fn side(pn: &mut Panel) {
    let (x, w) = (696.0, 404.0);
    let group = |pn: &Panel, y: f32, h: f32, name: &str| {
        pn.frame(x, y, w, h, 8.0, 1.0, rgb(0xd9cfbb));
        pn.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 7.0, clear(rgb(0xfffcf4), 0.55));
        pn.title(x + 12.0, y + 15.0, 14.0, Al::Left, INK, name);
    };
    let paper = rgb(0xfbf7ee);
    group(pn, 50.0, 90.0, "Lead");
    for (k, (p, name)) in
        [(LEAD, "Level"), (LEAD_PAN, "Side"), (LEAD_TUNE, "Tuned"), (DOUBLE, "Double"), (DOUBLE_WIDE, "Its width")].into_iter().enumerate()
    {
        dial(pn, p, 776.0 + k as f32 * 70.0, 88.0, 18.0, paper, name);
    }
    group(pn, 146.0, 98.0, "People");
    pn.text(790.0, 162.0, 10.5, Al::Left, pn.th.dim, "in every voice");
    pn.choice(CHOIR, 872.0, 152.0, 216.0, 20.0);
    for (k, (p, name)) in [
        (LOOSE, "Pitch"),
        (TIMING, "Timing"),
        (SIZES, "Throats"),
        (SCOOP, "Scoops"),
        (WIDE, "Spread"),
        (VIB_RATE, "Vibrato"),
        (VIB_DELAY, "Begins"),
    ]
    .into_iter()
    .enumerate()
    {
        dial(pn, p, 727.0 + k as f32 * 57.0, 196.0, 16.0, paper, name);
    }
    group(pn, 250.0, 92.0, "All voices");
    for (k, (p, name)) in [
        (CROWD, "Level"),
        (THROATS, "Throat"),
        (DARK, "Softer"),
        (HISS, "S, breath"),
        (IN_TUNE, "In tune"),
        (FOLLOW, "Follow"),
        (GLIDE, "Glide"),
    ]
    .into_iter()
    .enumerate()
    {
        dial(pn, p, 727.0 + k as f32 * 57.0, 292.0, 16.0, paper, name);
    }
    pn.switch_named(EVEN, 972.0, 264.0, "Keep the loudness");
}

/// The row between paper and voices: chords, or the keyboard.
fn chords(pn: &mut Panel) {
    let y = 353.0;
    if pn.pick_of(SOURCE) < 2 {
        pn.title(20.0, y + 14.0, 14.0, Al::Left, INK, "Chord");
        let now = pn.probe(seen::SCENE) as usize;
        for k in 0..6 {
            let lit = pn.pick_of(SCENE) == k || now == k;
            if pn.button(&format!("{}", k + 1), 70.0 + k as f32 * 38.0, y + 1.0, 34.0, 26.0, lit) {
                pn.set(SCENE, k as f32);
            }
        }
        pn.switch_named(LOW_KEYS, 316.0, y + 14.0, "C1 to F1 choose it");
        pn.text(476.0, y + 14.0, 11.0, Al::Left, pn.th.dim, "Drag the numbers below");
    } else {
        pn.keys(20.0, y, 500.0, 30.0, 36, 96);
        pn.switch(LATCH, 536.0, y + 14.0);
        pn.text(622.0, y + 14.0, 11.0, Al::Left, pn.th.dim, "Bend");
        pn.slider(BEND, 624.0, y + 12.0, 62.0);
    }
    let on = pn.on(FREEZE);
    let ice = rgb(0x5aa9c9);
    let r = pn.touch("freeze", pn.rect(696.0, y, 160.0, 28.0), Sense::click());
    pn.fill(696.0, y, 160.0, 28.0, 14.0, if on { ice } else { clear(ice, if r.hovered() { 0.35 } else { 0.2 }) });
    pn.frame(696.0, y, 160.0, 28.0, 14.0, 1.0, ice);
    pn.title(
        776.0,
        y + 14.0,
        14.0,
        Al::Mid,
        if on { Color32::WHITE } else { rgb(0x23627c) },
        if on { "Frozen" } else { "Freeze the sound" },
    );
    if r.clicked() {
        pn.set(FREEZE, !on as u8 as f32);
    }
    dial_beside(pn, MOVE, 884.0, y + 14.0, "Movement");
    pn.choice(DELAY, 990.0, y + 2.0, 110.0, 24.0);
}

fn dial_beside(pn: &mut Panel, p: super::P, x: f32, y: f32, name: &str) {
    let (_, near) = pn.bare_knob(Knob::Sketch, rgb(0xfbf7ee), p as usize, x, y, 12.0);
    let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
    pn.text(x + 19.0, y, 10.5, Al::Left, if near { pn.th.accent } else { pn.th.dim }, &text);
}

/// Everything about one voice.
fn strip(pn: &mut Panel, k: usize, x: f32, y: f32) {
    let (w, h) = (131.0, 276.0);
    let color = INKS[k];
    let at = ON_1 as usize + 7 * k;
    let on = pn.on(at);
    pn.fill(x + 1.5, y + 2.5, w, h, 6.0, clear(INK, 0.08));
    pn.fill(x, y, w, h, 5.0, if on { rgb(0xfffcf4) } else { rgb(0xf0e9da) });
    pn.frame(x, y, w, h, 5.0, 1.0, if on { clear(color, 0.55) } else { rgb(0xd9cfbb) });
    // The drop of paint switches the voice.
    let r = pn.touch(("voice", k), pn.rect(x + 6.0, y + 6.0, 38.0, 38.0), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.clicked() {
        pn.set(at, !on as u8 as f32);
    }
    let level = pn.probe(seen::LEVEL + k);
    if on {
        blot(pn, x + 25.0, y + 25.0, 15.0 + 4.0 * level, color, 1.5);
    } else {
        pn.ring(x + 25.0, y + 25.0, 13.0, 1.2, clear(color, if r.hovered() { 0.9 } else { 0.45 }));
    }
    pn.title(x + 25.0, y + 25.0, 15.0, Al::Mid, if on { Color32::WHITE } else { clear(INK, 0.45) }, &format!("{}", k + 1));
    let note = pn.probe(seen::NOTE + k);
    let sings = on && note > 0.0 && level > 0.02;
    if pn.pick_of(SOURCE) < 2 {
        distance(pn, k, x + 48.0, y + 6.0, w - 54.0, on);
    } else {
        pn.title(
            x + 86.0,
            y + 25.0,
            19.0,
            Al::Mid,
            if sings { color } else { clear(INK, 0.3) },
            &if sings { called(note) } else { "-".into() },
        );
    }
    let base = if on { rgb(0xfbf7ee) } else { rgb(0xf0e9da) };
    let cells = [(1, "Level"), (2, "Side"), (3, "Throat"), (4, "Late"), (5, "Detune"), (6, "Vibrato")];
    for (j, (p, name)) in cells.into_iter().enumerate() {
        let (cx, cy) = (x + 34.0 + (j % 2) as f32 * 63.0, y + 78.0 + (j / 2) as f32 * 68.0);
        let (_, near) = pn.bare_knob(Knob::Sketch, base, at + p, cx, cy, 18.0);
        let text = if near { pn.defs[at + p].text(pn.v(at + p), pn.defs) } else { name.to_owned() };
        pn.text(
            cx,
            cy + 30.0,
            10.5,
            Al::Mid,
            if near {
                color
            } else if on {
                pn.th.dim
            } else {
                clear(pn.th.dim, 0.6)
            },
            &text,
        );
    }
}

/// The distance of a voice in the chosen chord: drag it, or turn the wheel.
fn distance(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, on: bool) {
    let scene = (pn.probe(seen::SCENE) as usize).min(5);
    let steps = pn.shared.array(STEPS).unwrap_or_else(start_steps);
    let i = scene * VOICES + k;
    let value = steps.get(i).copied().unwrap_or(0.0);
    let r = pn.touch(("distance", k), pn.rect(x, y, w, 40.0), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeVertical);
    let near = r.hovered() || r.dragged();
    if near {
        pn.fill(x, y, w, 40.0, 4.0, clear(INKS[k], 0.12));
    }
    let fixed = pn.pick_of(SOURCE) == 1;
    let id = egui::Id::unique(("distance from", k));
    if r.drag_started() {
        pn.ui.data_mut(|d| d.insert_temp(id, value));
    }
    let mut new = value;
    if r.dragged()
        && let (Some(a), Some(b)) = (pn.ui.input(|i| i.pointer.press_origin()), r.interact_pointer_pos())
    {
        let from: f32 = pn.ui.data(|d| d.get_temp(id)).unwrap_or(value);
        let fine = fixed && pn.ui.input(|i| i.modifiers.shift);
        new = from + (a.y - b.y) / if fine { 80.0 } else { 9.0 };
        new = if fine { (new * 20.0).round() / 20.0 } else { new.round() };
    } else if near {
        let turn = pn.ui.input(|i| i.smooth_scroll_delta.y);
        if turn.abs() > 6.0 {
            new += turn.signum();
        }
    }
    if r.double_clicked() {
        new = 0.0;
    }
    let new = new.clamp(-24.0, 24.0);
    if new != value {
        pn.shared.edit(STEPS, i, new, start_steps);
        pn.mem.touched = true;
    }
    let text = if new.fract() != 0.0 {
        format!("{new:+.2}")
    } else if new == 0.0 {
        "0".into()
    } else {
        format!("{new:+.0}")
    };
    pn.title(x + w / 2.0, y + 15.0, 20.0, Al::Mid, if on { INK } else { clear(INK, 0.4) }, &text);
    let under = if fixed { "semitones".to_owned() } else { name_of(new as i32) };
    pn.text(x + w / 2.0, y + 32.0, 9.5, Al::Mid, if on { pn.th.dim } else { clear(pn.th.dim, 0.6) }, &under);
}

/// "third above" for two steps of a scale.
fn name_of(steps: i32) -> String {
    const NAMES: [&str; 8] = ["unison", "second", "third", "fourth", "fifth", "sixth", "seventh", "octave"];
    let size = steps.unsigned_abs() as usize;
    let where_ = if steps > 0 { "above" } else { "below" };
    match size {
        0 => "same note".into(),
        1..=7 => format!("{} {where_}", NAMES[size]),
        14 => format!("2 octaves {where_}"),
        _ if size > 14 => format!("{size} {where_}"),
        _ => format!("oct. + {}", NAMES[size - 7]),
    }
}

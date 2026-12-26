//! The song page: every note that was sung, along the time of the host, to be moved by hand.

use super::P::*;
use super::face::{CYAN, PINK, STEEL, aimed, bezel, lanes};
use super::notes::{self, LINE, Note};
use super::seen;
use super::track::{self, FINE, Track};
use crate::kit::{called, shine, slide, wheel};
use egui::{CursorIcon, Id, Key};
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;

const X: f32 = 16.0;
const Y: f32 = 78.0;
const W: f32 = 1148.0;
const H: f32 = 424.0;
/// Width of the small keyboard, and height of the bar with the bars.
const SIDE: f32 = 44.0;
const RULER: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    /// Notes go up and down: the note that was taken, and where all of them were.
    Move(usize),
    From(usize),
    To(usize),
    Frame((f32, f32)),
    Pan,
}

/// What the mouse is doing, and how the notes were before.
#[derive(Clone, Debug)]
struct Hand {
    held: Held,
    start: (f32, f32),
    notes: Vec<Note>,
}

struct View {
    left: f64,
    zoom: f32,
    low: f32,
    high: f32,
}

impl View {
    fn x(&self, beat: f64) -> f32 {
        X + SIDE + ((beat - self.left) * self.zoom as f64) as f32
    }
    fn beat(&self, x: f32) -> f64 {
        self.left + ((x - X - SIDE) / self.zoom) as f64
    }
    fn y(&self, note: f32) -> f32 {
        Y + RULER + (H - RULER) * (self.high - note) / (self.high - self.low)
    }
    fn note(&self, y: f32) -> f32 {
        self.high - (y - Y - RULER) / (H - RULER) * (self.high - self.low)
    }
}

fn chosen(pn: &Panel) -> Vec<usize> {
    pn.ui.data(|d| d.get_temp(Id::unique("chosen notes"))).unwrap_or_default()
}

fn choose(pn: &Panel, all: Vec<usize>) {
    pn.ui.data_mut(|d| d.insert_temp(Id::unique("chosen notes"), all));
}

/// Where an untouched note goes by itself.
fn alone(pn: &Panel, note: f32) -> f32 {
    let k = note.round() as i32;
    (k - 6..=k + 6)
        .filter(|k| aimed(pn, *k) == 1)
        .min_by(|a, b| (*a as f32 - note).abs().total_cmp(&(*b as f32 - note).abs()))
        .map_or(note, |k| k as f32)
}

/// A note that is changed for the first time begins where the automatic side has it.
fn adopt(pn: &Panel, n: &mut Note) {
    if !n.mine {
        n.mine = true;
        if pn.pick_of(OUTSIDE) == 0 {
            n.target = alone(pn, n.sung);
            n.drift = 0.3;
        }
    }
}

pub fn draw(pn: &mut Panel) {
    let track = track::of(pn.shared);
    let mut all = notes::load(pn.shared);
    let mut now = chosen(pn);
    now.retain(|k| *k < all.len());
    let before = all.clone();
    tools(pn, &track, &mut all, &mut now);
    let view = look(pn, &track, &all);
    roll(pn, &track, &mut all, &mut now, &view);
    inspector(pn, &track, &mut all, &mut now);
    if all != before {
        notes::save(pn.shared, &mut all);
        pn.mem.touched = true;
    }
    choose(pn, now);
}

/// Buttons above the roll.
fn tools(pn: &mut Panel, track: &Track, all: &mut Vec<Note>, now: &mut Vec<usize>) {
    let y = 46.0;
    let tool = pn.num("tool") as usize;
    let mut x = X;
    for (k, (name, hint)) in [("Move", 58.0), ("Cut", 46.0), ("Draw", 52.0)].iter().enumerate() {
        if pn.button(name, x, y, *hint, 24.0, tool == k) {
            pn.set_num("tool", k as f32);
        }
        x += hint + 4.0;
    }
    x += 14.0;
    let some = !now.is_empty();
    let whole: Vec<usize> = if some { now.clone() } else { (0..all.len()).collect() };
    let of = if some { "chosen" } else { "all" };
    if pn.button(&format!("Tune {of}"), x, y, 92.0, 24.0, false) {
        for k in &whole {
            let n = &mut all[*k];
            let to = alone(pn, n.sung);
            *n = Note { target: to, drift: 0.2, mine: true, ..*n };
        }
    }
    x += 96.0;
    if pn.button("Flatten", x, y, 66.0, 24.0, false) && some {
        for k in &whole {
            adopt(pn, &mut all[*k]);
            all[*k].wobble = 0.0;
            all[*k].drift = 0.0;
        }
    }
    x += 70.0;
    if pn.button("Join", x, y, 50.0, 24.0, false) && some {
        // From behind, so that the numbers in front stay right.
        let (first, last) = (now.iter().copied().min().unwrap_or(0), now.iter().copied().max().unwrap_or(0));
        adopt(pn, &mut all[first]);
        for _ in first..last.max(first + 1) {
            if !notes::join(all, first) {
                break;
            }
        }
        *now = vec![first];
    }
    x += 54.0;
    if pn.button("Mute", x, y, 50.0, 24.0, some && whole.iter().all(|k| all[*k].mute)) && some {
        let on = !whole.iter().all(|k| all[*k].mute);
        for k in &whole {
            adopt(pn, &mut all[*k]);
            all[*k].mute = on;
        }
    }
    x += 54.0;
    if pn.button("As sung", x, y, 70.0, 24.0, false) && some {
        for k in &whole {
            let n = &mut all[*k];
            *n = Note { mine: true, ..Note::new(n.from, n.to, n.sung) };
        }
    }
    x += 74.0;
    if pn.button("Automatic", x, y, 82.0, 24.0, false) && some {
        for k in &whole {
            all[*k] = Note::new(all[*k].from, all[*k].to, all[*k].sung);
        }
    }
    x += 86.0;
    if pn.shared.array(LINE).is_some_and(|l| l.first().is_some_and(|c| *c > 0.0)) && pn.button("Erase the line", x, y, 100.0, 24.0, false) {
        pn.shared.set_array(LINE, vec![0.0]);
        pn.mem.touched = true;
    }
    pn.switch_named(DRAWN, 746.0, y + 12.0, "Use these notes");
    pn.switch_named(LISTEN, 886.0, y + 12.0, "Listen");
    let sure = pn.num("sure to forget") > pn.time as f32;
    if pn.button("Find again", 966.0, y, 86.0, 24.0, false) {
        *all = Vec::new();
        now.clear();
        notes::fill(track, all, track.end.load(Relaxed), false);
        pn.shared.say(format!("{} notes were found", all.len()));
    }
    if pn.button(if sure { "Really?" } else { "Forget all" }, 1056.0, y, 108.0, 24.0, sure) {
        if sure {
            track.forget();
            all.clear();
            now.clear();
            pn.shared.set_array("my track", Vec::new());
            pn.shared.set_array(LINE, vec![0.0]);
            pn.set_num("sure to forget", 0.0);
        } else {
            let until = pn.time as f32 + 2.5;
            pn.set_num("sure to forget", until);
        }
    }
}

/// Which part of the song is shown, after wheel and following.
fn look(pn: &mut Panel, track: &Track, all: &[Note]) -> View {
    let end = (track.end.load(Relaxed) as f64 / FINE).max(all.last().map_or(0.0, |n| n.to));
    if pn.num("zoom") == 0.0 && end > 0.0 {
        // First look: everything if it is short, the beginning of the singing if it is long.
        let first = all.first().map_or(0.0, |n| n.from).floor();
        let (low, high) = all.iter().fold((127f32, 0f32), |a, n| (a.0.min(n.sung), a.1.max(n.sung)));
        pn.set_num("left", first as f32);
        pn.set_num("zoom", ((W - SIDE) / (end - first).clamp(4.0, 24.0) as f32).max(20.0));
        if high > 0.0 {
            pn.set_num("mid", (low + high) / 2.0);
            pn.set_num("tall", (high - low + 7.0).clamp(12.0, 36.0));
        }
    }
    let area = pn.rect(X, Y, W, H);
    let turn = wheel(pn, area);
    let mut zoom = if pn.num("zoom") == 0.0 { 60.0 } else { pn.num("zoom") };
    let mut left = pn.num("left") as f64;
    let mut mid = if pn.num("mid") == 0.0 { 60.0 } else { pn.num("mid") };
    let mut tall = if pn.num("tall") == 0.0 { 18.0 } else { pn.num("tall") };
    let (command, shift, at) = pn.ui.input(|i| (i.modifiers.command, i.modifiers.shift, i.pointer.hover_pos()));
    let pinch = if pn.ui.rect_contains_pointer(area) { pn.ui.input(|i| i.zoom_delta()) } else { 1.0 };
    if pinch != 1.0 || (command && turn.y != 0.0) {
        let by = if pinch != 1.0 { pinch } else { (turn.y * 0.004).exp() };
        let mouse = at.map_or(X + W / 2.0, |p| p.x - pn.origin.x);
        let beat = left + ((mouse - X - SIDE) / zoom) as f64;
        zoom = (zoom * by).clamp(6.0, 900.0);
        left = beat - ((mouse - X - SIDE) / zoom) as f64;
    } else if turn != Vec2::ZERO {
        if shift || turn.x != 0.0 {
            left -= ((turn.x + if shift { turn.y } else { 0.0 }) / zoom) as f64;
        } else {
            mid += turn.y * tall / H;
        }
    }
    // Plus and minus in the corner, for the height of a lane.
    for (k, (name, by)) in [("+", 0.8f32), ("-", 1.25)].into_iter().enumerate() {
        if pn.button(name, X + W - 50.0 + k as f32 * 24.0, Y + H - 28.0, 20.0, 20.0, false) {
            tall *= by;
        }
    }
    tall = tall.clamp(7.0, 60.0);
    mid = mid.clamp(20.0, 110.0);
    let playing = pn.probe(seen::PLAYING) > 0.5;
    let beat = pn.probe(seen::BEAT) as f64;
    if playing && pn.num("stay") < 0.5 {
        let wide = ((W - SIDE) / zoom) as f64;
        if beat < left || beat > left + wide * 0.92 {
            left = beat - wide * 0.08;
        }
    }
    left = left.max(-0.5);
    pn.set_num("zoom", zoom);
    pn.set_num("left", left as f32);
    pn.set_num("mid", mid);
    pn.set_num("tall", tall);
    View { left, zoom, low: mid - tall / 2.0, high: mid + tall / 2.0 }
}

fn roll(pn: &mut Panel, track: &Track, all: &mut Vec<Note>, now: &mut Vec<usize>, view: &View) {
    bezel(pn, X, Y, W, H);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(X, Y, W, H));
    let _ = lanes(pn, X, Y + RULER, W, H - RULER, view.low, view.high);
    let right = view.beat(X + W);
    // Bars and beats. Four quarters are taken for a bar, because nobody tells what it is.
    pn.fill(X, Y, W, RULER, 0.0, rgb(0x10141b));
    let every = if view.zoom > 36.0 {
        1
    } else if view.zoom > 9.0 {
        4
    } else {
        16
    };
    let mut b = (view.left / every as f64).floor().max(0.0) as i64 * every;
    while (b as f64) < right {
        let x = view.x(b as f64);
        let bar = b % 4 == 0;
        if x >= X + SIDE {
            pn.line((x, Y + if bar { 0.0 } else { RULER - 6.0 }), (x, Y + H), 1.0, clear(STEEL, if bar { 0.22 } else { 0.08 }));
        }
        if bar && x > X + 30.0 {
            pn.text(x + 5.0, Y + RULER / 2.0, 11.0, Al::Left, STEEL, &format!("{}", b / 4 + 1));
        }
        b += every;
    }
    let clip = pn.rect(X + SIDE, Y + RULER, W - SIDE, H - RULER);
    let inner = whole.with_clip_rect(clip);
    pn.p = inner;
    for (k, n) in all.iter().enumerate() {
        if n.to > view.left && n.from < right {
            blob(pn, track, n, view, now.contains(&k));
        }
    }
    curves(pn, track, all, view);
    pn.p = whole.with_clip_rect(pn.rect(X, Y, W, H));
    if pn.probe(seen::PLAYING) > 0.5 || pn.probe(seen::BEAT) > 0.0 {
        let x = view.x(pn.probe(seen::BEAT) as f64);
        if x > X + SIDE {
            pn.line((x, Y), (x, Y + H), 1.4, Color32::WHITE);
            pn.shape(&[(x - 5.0, Y), (x + 5.0, Y), (x, Y + 7.0)], Color32::WHITE);
        }
    }
    if all.is_empty() && track.end.load(Relaxed) == 0 {
        let cx = X + W / 2.0;
        pn.fill(cx - 300.0, Y + 150.0, 600.0, 128.0, 8.0, clear(rgb(0x05070c), 0.86));
        pn.title(cx, Y + 178.0, 21.0, Al::Mid, rgb(0xe9edf2), "Play the song once");
        pn.text(cx, Y + 208.0, 12.0, Al::Mid, STEEL, "Every note that is sung is written down here, at its place in the song.");
        pn.text(
            cx,
            Y + 226.0,
            12.0,
            Al::Mid,
            STEEL,
            "Then move, cut, join, flatten or mute it. The next time the host plays, it is sung that way.",
        );
        pn.text(cx, Y + 252.0, 11.0, Al::Mid, clear(STEEL, 0.6), "Needs a host with a time line. Your changes are saved with the project.");
    }
    hands(pn, track, all, now, view);
    pn.p = whole;
}

/// A note as a body whose thickness is its loudness.
fn blob(pn: &Panel, track: &Track, n: &Note, view: &View, on: bool) {
    let row = (H - RULER) / (view.high - view.low);
    let target = if n.mine {
        n.target
    } else if pn.pick_of(OUTSIDE) == 0 {
        alone(pn, n.sung)
    } else {
        n.sung
    };
    let (x0, x1, y) = (view.x(n.from), view.x(n.to), view.y(target));
    if x1 < X || x0 > X + W {
        return;
    }
    let color = if n.mute {
        rgb(0x555c67)
    } else if on {
        PINK
    } else if n.mine {
        CYAN
    } else {
        STEEL
    };
    let steps = ((x1 - x0) / 3.0).clamp(4.0, 160.0) as usize;
    let mut top = Vec::with_capacity(steps + 1);
    let mut bottom = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let t = k as f64 / steps as f64;
        let place = ((n.from + (n.to - n.from) * t) * FINE) as usize;
        let level = [place.saturating_sub(1), place, place + 1].iter().map(|i| track.sung(*i).level).sum::<f32>() / 3.0;
        let ends = ((t.min(1.0 - t) as f32) * (x1 - x0) / 5.0).min(1.0).sqrt();
        let thick = (row.clamp(7.0, 34.0) * (0.16 + 0.55 * ((level - 0.35) / 0.6).clamp(0.0, 1.0)) * ends).max(0.8);
        let x = x0 + (x1 - x0) * t as f32;
        top.push(pn.at(x, y - thick));
        bottom.push(pn.at(x, y + thick));
    }
    let base = pn.at(0.0, y).y;
    let strong = if n.mute {
        0.16
    } else if n.mine || on {
        0.55
    } else {
        0.30
    };
    draw::under(&pn.p, &top, base, clear(color, strong * 0.55), clear(color, strong));
    draw::under(&pn.p, &bottom, base, clear(color, strong * 0.45), clear(color, strong * 0.9));
    pn.p.add(egui::Shape::line(top, egui::Stroke::new(1.0, clear(color, 0.9))));
    pn.p.add(egui::Shape::line(bottom, egui::Stroke::new(1.0, clear(color, 0.7))));
    // The ends of the note, to take hold of.
    for x in [x0, x1] {
        pn.line((x, y - row.min(18.0) * 0.55), (x, y + row.min(18.0) * 0.55), 1.0, clear(color, 0.7));
    }
    if x1 - x0 > 30.0 && row > 8.0 {
        let off = (n.sung - target) * 100.0;
        let text = if n.mute { "muted".into() } else { format!("{} {off:+.0}", called(target)) };
        pn.text(x0 + 4.0, y - row.clamp(9.0, 34.0) * 0.75 - 5.0, 11.0, Al::Left, clear(color, 0.95), &text);
    }
}

/// What was sung, what comes out, and what was drawn by hand.
fn curves(pn: &Panel, track: &Track, all: &[Note], view: &View) {
    let step = (1.5 / view.zoom as f64 * FINE).max(1.0);
    let wide = (0.13 * (pn.probe(seen::TEMPO).max(30.0) as f64 / 60.0) * FINE) as usize;
    let mut sung: Vec<(f32, f32)> = Vec::new();
    let mut out: Vec<(f32, f32)> = Vec::new();
    let flush = |part: &mut Vec<(f32, f32)>, bright: bool| {
        // What lasted only for a moment was a breath and no note.
        let long = part.first().zip(part.last()).is_some_and(|(a, b)| (b.0 - a.0) / view.zoom > 0.07);
        if long && bright {
            shine(pn, part, 1.7, CYAN);
        } else if long {
            pn.path(part, 1.2, clear(Color32::WHITE, 0.55));
        }
        part.clear();
    };
    let mut at = (view.left * FINE).max(0.0);
    let end = (view.beat(X + W) * FINE).min(track.end.load(Relaxed) as f64);
    let mut k = 0;
    while at < end {
        let place = at as usize;
        let beat = place as f64 / FINE;
        while k < all.len() && all[k].to <= beat {
            k += 1;
        }
        let s = track.sung(place).note;
        let x = view.x(beat);
        if s > 0.0 {
            sung.push((x, view.y(s)));
        } else if !sung.is_empty() {
            flush(&mut sung, false);
        }
        let inside = all.get(k).filter(|n| n.from <= beat && n.mine);
        let new = if s <= 0.0 {
            0.0
        } else if let Some(n) = inside {
            s + n.shift(s, track.slow(place, wide).unwrap_or(s))
        } else {
            track.out(place).note
        };
        let far = out.last().is_some_and(|l| (l.1 - view.y(new)).abs() > 80.0);
        if (new <= 0.0 || far || inside.is_some_and(|n| n.mute)) && !out.is_empty() {
            flush(&mut out, true);
        }
        if new > 0.0 && !inside.is_some_and(|n| n.mute) {
            out.push((x, view.y(new)));
        }
        at += step;
    }
    flush(&mut sung, false);
    flush(&mut out, true);
    let line = pn.shared.array(LINE).unwrap_or_default();
    let mut part: Vec<(f32, f32)> = Vec::new();
    let mut last = f32::MIN;
    for q in line.get(1..).unwrap_or(&[]).chunks_exact(2) {
        if q[0] - last > 8.0 {
            pn.path(&part, 2.4, PINK);
            part.clear();
        }
        last = q[0];
        part.push((view.x(q[0] as f64 / FINE), view.y(q[1])));
    }
    pn.path(&part, 2.4, PINK);
}

/// The mouse and the keys.
fn hands(pn: &mut Panel, track: &Track, all: &mut Vec<Note>, now: &mut Vec<usize>, view: &View) {
    let r = pn.touch("roll", pn.rect(X + SIDE, Y, W - SIDE, H - 30.0), Sense::click_and_drag());
    let id = Id::unique("hand on notes");
    let (shift, command, right) =
        pn.ui.input(|i| (i.modifiers.shift, i.modifiers.command, i.pointer.secondary_down() || i.pointer.middle_down()));
    let mouse = r.interact_pointer_pos().or(r.hover_pos()).map(|p| (p.x - pn.origin.x, p.y - pn.origin.y));
    let row = (H - RULER) / (view.high - view.low);
    let shown = |pn: &Panel, n: &Note| {
        if n.mine {
            n.target
        } else if pn.pick_of(OUTSIDE) == 0 {
            alone(pn, n.sung)
        } else {
            n.sung
        }
    };
    let under = |pn: &Panel, all: &[Note], q: (f32, f32)| {
        all.iter()
            .enumerate()
            .find(|(_, n)| {
                q.0 >= view.x(n.from) - 4.0 && q.0 <= view.x(n.to) + 4.0 && (q.1 - view.y(shown(pn, n))).abs() < (row * 0.7).max(9.0)
            })
            .map(|(k, n)| {
                let (a, b) = (q.0 - view.x(n.from), view.x(n.to) - q.0);
                let edge = ((b + a) * 0.25).min(7.0);
                (
                    k,
                    if a < edge {
                        -1
                    } else if b < edge {
                        1
                    } else {
                        0
                    },
                )
            })
    };
    let tool = pn.num("tool") as usize;
    if let Some(q) = mouse
        && r.hovered()
    {
        let icon = match (tool, under(pn, all, q)) {
            _ if q.1 < Y + RULER => CursorIcon::Grab,
            (1, Some(_)) => CursorIcon::VerticalText,
            (2, _) => CursorIcon::Crosshair,
            (0, Some((_, 0))) => CursorIcon::ResizeVertical,
            (0, Some(_)) => CursorIcon::ResizeHorizontal,
            _ => CursorIcon::Default,
        };
        pn.ui.set_cursor_icon(icon);
        if tool == 1 && q.1 > Y + RULER {
            pn.line((q.0, Y + RULER), (q.0, Y + H), 1.0, clear(PINK, 0.8));
        }
    }
    if tool == 2 && !right && (r.dragged() || r.clicked()) {
        if let Some(q) = mouse
            && q.1 > Y + RULER
        {
            let d = r.drag_delta();
            pen(pn, view, (q.0 - d.x, q.1 - d.y), q, !shift);
        }
        return;
    }
    if r.drag_started()
        && let Some(q) = pn.ui.input(|i| i.pointer.press_origin()).map(|p| (p.x - pn.origin.x, p.y - pn.origin.y))
    {
        let held = if right || q.1 < Y + RULER {
            Held::Pan
        } else if let Some((k, end)) = under(pn, all, q).filter(|_| tool == 0) {
            if !now.contains(&k) {
                if !(command || shift) {
                    now.clear();
                }
                now.push(k);
            }
            for k in now.iter() {
                adopt(pn, &mut all[*k]);
            }
            match end {
                -1 => Held::From(k),
                1 => Held::To(k),
                _ => Held::Move(k),
            }
        } else {
            Held::Frame(q)
        };
        let hand = Hand { held, start: q, notes: all.clone() };
        pn.ui.data_mut(|d| d.insert_temp(id, hand));
    }
    let hand: Option<Hand> = pn.ui.data(|d| d.get_temp(id));
    if r.dragged()
        && let (Some(hand), Some(q)) = (hand.clone(), mouse)
    {
        match hand.held {
            Held::Move(k) if k < hand.notes.len() => {
                let was = hand.notes[k].target;
                let free = was + (hand.start.1 - q.1) / row;
                // Notes snap to the scale; with Shift they stop anywhere.
                let to = if shift {
                    free
                } else if (free - was).abs() < 0.3 {
                    was
                } else {
                    alone(pn, free)
                };
                for j in now.iter().filter(|j| **j < hand.notes.len()) {
                    let own = hand.notes[*j].target + to - was;
                    all[*j].target = if shift || *j == k || (to - was).abs() < 0.01 { own } else { alone(pn, own) }.clamp(12.0, 115.0);
                }
                pn.text(
                    q.0 + 14.0,
                    q.1 - 14.0,
                    12.0,
                    Al::Left,
                    Color32::WHITE,
                    &format!("{}  {:+.2} st", called(to), to - hand.notes[k].sung),
                );
            }
            Held::From(k) if k < all.len() => {
                let least = if k > 0 { hand.notes[k - 1].from + 0.05 } else { 0.0 };
                let to = view.beat(q.0).min(hand.notes[k].to - 0.05).max(least);
                all[k].from = to;
                // A neighbour that touched it still does.
                if k > 0 && (hand.notes[k - 1].to - hand.notes[k].from).abs() < 0.03 {
                    all[k - 1].to = to;
                }
            }
            Held::To(k) if k < all.len() => {
                let most = hand.notes.get(k + 1).map_or(1e9, |n| n.to - 0.05);
                let to = view.beat(q.0).min(most).max(hand.notes[k].from + 0.05);
                all[k].to = to;
                if k + 1 < all.len() && ((hand.notes[k + 1].from - hand.notes[k].to).abs() < 0.03 || to > hand.notes[k + 1].from) {
                    all[k + 1].from = to;
                }
            }
            Held::Frame(a) => {
                let (x0, x1, y0, y1) = (a.0.min(q.0), a.0.max(q.0), a.1.min(q.1), a.1.max(q.1));
                pn.fill(x0, y0, x1 - x0, y1 - y0, 0.0, clear(PINK, 0.10));
                pn.frame(x0, y0, x1 - x0, y1 - y0, 0.0, 1.0, PINK);
                *now = (0..all.len())
                    .filter(|k| view.x(all[*k].to) > x0 && view.x(all[*k].from) < x1 && (y0..y1).contains(&view.y(shown(pn, &all[*k]))))
                    .collect();
            }
            Held::Pan => {
                let d = r.drag_delta();
                pn.set_num("left", (view.left as f32 - d.x / view.zoom).max(-0.5));
                pn.set_num("mid", (view.low + view.high) / 2.0 + d.y / row);
                pn.set_num("stay", 1.0);
            }
            // The notes changed while the mouse was down.
            _ => {}
        }
    }
    if r.drag_stopped() {
        pn.ui.data_mut(|d| d.remove::<Hand>(id));
    }
    if r.double_clicked()
        && let Some((k, _)) = mouse.and_then(|q| under(pn, all, q))
        && tool == 0
    {
        let to = alone(pn, all[k].sung);
        adopt(pn, &mut all[k]);
        all[k].target = to;
    } else if r.clicked()
        && let Some(q) = mouse
    {
        match under(pn, all, q) {
            Some((k, _)) if tool == 1 => {
                adopt(pn, &mut all[k]);
                if notes::split(track, all, k, view.beat(q.0)) {
                    *now = vec![k + 1];
                }
            }
            Some((k, _)) if command || shift => {
                if now.contains(&k) {
                    now.retain(|j| *j != k)
                } else {
                    now.push(k)
                }
            }
            Some((k, _)) => *now = vec![k],
            None => now.clear(),
        }
    }
    if pn.ui.memory(|m| m.focused()).is_none() {
        let (up, down, every, gone, fine) = pn.ui.input(|i| {
            (
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.modifiers.command && i.key_pressed(Key::A),
                i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                i.modifiers.shift,
            )
        });
        if every {
            *now = (0..all.len()).collect();
        }
        if up || down {
            for k in now.iter() {
                adopt(pn, &mut all[*k]);
                all[*k].target += if up { 1.0 } else { -1.0 } * if fine { 0.05 } else { 1.0 };
            }
        }
        if gone && !now.is_empty() {
            let mut k = 0;
            all.retain(|_| {
                k += 1;
                !now.contains(&(k - 1))
            });
            now.clear();
        }
    }
}

/// Draws a piece of the line, or takes it away with Shift.
fn pen(pn: &mut Panel, view: &View, a: (f32, f32), b: (f32, f32), on: bool) {
    let place = |x: f32| (view.beat(x).max(0.0) * FINE).round() as i64;
    let (a, b) = if a.0 <= b.0 { (a, b) } else { (b, a) };
    let (from, to) = (place(a.0), place(b.0));
    let old = pn.shared.array(LINE).unwrap_or_default();
    let mut all: Vec<(f32, f32)> =
        old.get(1..).unwrap_or(&[]).chunks_exact(2).map(|q| (q[0], q[1])).filter(|q| (q.0 as i64) < from || (q.0 as i64) > to).collect();
    if on {
        for k in from..=to {
            let t = if to > from { (k - from) as f32 / (to - from) as f32 } else { 1.0 };
            all.push((k as f32, view.note(a.1 + (b.1 - a.1) * t)));
        }
    }
    all.sort_by(|p, q| p.0.total_cmp(&q.0));
    all.truncate(super::DRAWN);
    let table: Vec<f32> = std::iter::once(all.len() as f32).chain(all.iter().flat_map(|q| [q.0, q.1])).collect();
    pn.shared.set_array(LINE, table);
    pn.mem.touched = true;
}

/// What can be set for the chosen notes, below the roll.
fn inspector(pn: &mut Panel, track: &Track, all: &mut Vec<Note>, now: &mut Vec<usize>) {
    let (y, h) = (512.0, 134.0);
    pn.grad(X, y, W, h, 7.0, rgb(0x1d2026), rgb(0x101216));
    pn.frame(X, y, W, h, 7.0, 1.0, rgb(0x2c313a));
    let x = X + 16.0;
    let Some(first) = now.first().map(|k| all[*k]) else {
        let mine = all.iter().filter(|n| n.mine).count();
        pn.title(
            x,
            y + 24.0,
            16.0,
            Al::Left,
            pn.th.ink,
            &if all.is_empty() { "No notes yet".to_owned() } else { format!("{} notes, {mine} changed by hand", all.len()) },
        );
        for (k, line) in [
            "Drag a note up or down: it stops at the notes of the scale, with Shift anywhere. Drag its ends to make it longer or shorter.",
            "Click with Cut to divide a note. Draw paints a pitch line of your own, Shift erases it. Double click tunes a note.",
            "Wheel: up and down. Shift and wheel: along the song. Ctrl and wheel: zoom. Right button: move the view.",
        ]
        .iter()
        .enumerate()
        {
            pn.text(x, y + 54.0 + k as f32 * 18.0, 11.5, Al::Left, pn.th.dim, line);
        }
        pn.pick(OUTSIDE, 960.0, y + 54.0, 190.0);
        let stay = pn.num("stay") > 0.5;
        if pn.button(if stay { "Follow the song" } else { "Stay here" }, 960.0, y + 92.0, 190.0, 24.0, false) {
            pn.set_num("stay", !stay as u8 as f32);
        }
        return;
    };
    let title = if now.len() == 1 {
        format!("{}, sung {:+.0} ct from {}", called(first.target), (first.sung - first.sung.round()) * 100.0, called(first.sung))
    } else {
        format!("{} notes", now.len())
    };
    pn.title(x, y + 22.0, 16.0, Al::Left, PINK, &title);
    let seconds = (first.to - first.from) * 60.0 / pn.probe(seen::TEMPO).max(30.0) as f64;
    pn.text(1148.0, y + 22.0, 11.0, Al::Right, pn.th.dim, &format!("bar {:.2}, {:.0} ms long", first.from / 4.0 + 1.0, seconds * 1000.0));
    let _ = track;
    let step = 187.0;
    let w = 162.0;
    let mut change = |pn: &mut Panel,
                      slot: usize,
                      name: &str,
                      value: f32,
                      range: (f32, f32),
                      home: f32,
                      text: &str,
                      set: &dyn Fn(&mut Note, f32, f32)| {
        let (sx, sy) = (x + (slot % 6) as f32 * step, y + 66.0 + (slot / 6) as f32 * 40.0);
        if let Some(new) = slide(pn, name, value, range, home, sx, sy, w, text) {
            for k in now.iter() {
                adopt(pn, &mut all[*k]);
                set(&mut all[*k], new, new - value);
            }
        }
    };
    let away = first.target - first.sung;
    change(pn, 0, "Pitch", away, (-12.0, 12.0), 0.0, &format!("{away:+.2} st"), &|n, _, d| n.target += d);
    change(pn, 1, "Vibrato", first.wobble, (-1.0, 3.0), 1.0, &format!("{:.0} %", first.wobble * 100.0), &|n, v, _| n.wobble = v);
    change(pn, 2, "Drift", first.drift, (-1.0, 2.0), 1.0, &format!("{:.0} %", first.drift * 100.0), &|n, v, _| n.drift = v);
    change(pn, 3, "Throat", first.throat, (-12.0, 12.0), 0.0, &format!("{:+.1} st", first.throat), &|n, v, _| n.throat = v);
    change(pn, 4, "Level", first.gain, (-24.0, 12.0), 0.0, &format!("{:+.1} dB", first.gain), &|n, v, _| n.gain = v);
    change(pn, 5, "Slide into it", first.glide, (0.004, 0.4), 0.06, &format!("{:.0} ms", first.glide * 1000.0), &|n, v, _| n.glide = v);
    pn.text(x, y + 112.0, 11.0, Al::Left, pn.th.dim, "Double click sets a slider back. Arrow keys move the notes by a semitone, with Shift by 5 cents. Delete removes the note, and the automatic side takes over.");
}

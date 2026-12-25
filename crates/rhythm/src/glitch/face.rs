//! The face of Glitchwright: a terminal in the dark. Everything is made of square dots, each lane
//! has a colour of its own, and above the grid runs what comes out.

use super::P::*;
use super::*;
use crate::curve::LIBRARY;
use crate::editor::{self, Look};

const INK: Color32 = rgb(0xd6f5e3);
const DIM: Color32 = rgb(0x6f8f86);
const DARK: Color32 = rgb(0x1f3a38);
const PIT: Color32 = rgb(0x04060a);
const GREEN: Color32 = rgb(0x3dff9e);
const PINK: Color32 = rgb(0xff3d9a);
const COLORS: [u32; LANES] =
    [0xff3d9a, 0xff6b3d, 0xffa53d, 0xffdf3d, 0xb8ff3d, 0x3dff9e, 0x3dffe0, 0x3dc6ff, 0x3d86ff, 0x7f6bff, 0xb06bff, 0xe86bff, 0xff9ade];

/// Left edge and size of the grid.
const GX: f32 = 176.0;
const GY: f32 = 124.0;
const GW: f32 = 1024.0;
const RH: f32 = 25.0;

fn tint(lane: usize) -> Color32 {
    rgb(COLORS[lane])
}

pub fn draw(pn: &mut Panel) {
    pn.fill(0.0, 0.0, 1240.0, 700.0, 0.0, rgb(0x07090d));
    for k in 0..31 {
        // Dots of an old screen that never quite go out.
        for j in 0..18 {
            pn.fill(k as f32 * 40.0 + 19.0, j as f32 * 40.0 + 9.0, 2.0, 2.0, 0.0, rgb(0x101a1c));
        }
    }
    let shown = scene_shown(pn);
    scenes(pn, shown);
    scope(pn);
    links(pn);
    grid_of(pn, shown);
    lane_box(pn, shown);
    maker(pn, shown);
    pattern(pn);
}

/// A key made of dots.
fn key(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool, color: Color32) -> bool {
    let r = pn.touch(("key", name, x as i32, y as i32), pn.rect(x, y, w, h), Sense::click());
    let (back, ink) = if lit {
        (color, PIT)
    } else if r.hovered() {
        (rgb(0x182a2b), INK)
    } else {
        (rgb(0x0d1518), INK)
    };
    pn.fill(x, y, w, h, 0.0, back);
    pn.frame(x, y, w, h, 0.0, 1.0, if lit { color } else { DARK });
    pn.text(x + w / 2.0, y + h / 2.0, 8.0, Al::Mid, ink, name);
    r.clicked()
}

fn flag(pn: &mut Panel, p: P, name: &str, x: f32, y: f32, w: f32) {
    let on = pn.on(p);
    if key(pn, name, x, y, w, 22.0, on, GREEN) {
        pn.set_norm(p as usize, !on as u8 as f32);
    }
}

/// The scene on the screen: the one that plays, or the one that was picked to work on.
fn scene_shown(pn: &mut Panel) -> usize {
    let pinned = pn.num("glitch pin") as usize;
    if pinned > 0 {
        return pinned.min(SCENES) - 1;
    }
    let live = pn.probe(SHOW_SCENE);
    if live >= 0.0 { live as usize % SCENES } else { (pn.v(SCENE) as usize).clamp(1, SCENES) - 1 }
}

fn table(pn: &Panel, scene: usize) -> Vec<f32> {
    let mut t = pn.shared.array(NAMES[scene]).unwrap_or_default();
    t.resize(TABLE, 0.0);
    t
}

fn save(pn: &mut Panel, scene: usize, t: Vec<f32>) {
    pn.shared.set_array(NAMES[scene], t);
    pn.mem.touched = true;
}

fn scenes(pn: &mut Panel, shown: usize) {
    pn.text(14.0, 21.0, 8.0, Al::Left, DIM, "SCENE");
    let live = pn.probe(SHOW_SCENE);
    let pinned = pn.num("glitch pin") as usize;
    for k in 0..SCENES {
        let x = 56.0 + 45.0 * k as f32;
        let filled = pn.shared.array(NAMES[k]).is_some_and(|t| t.iter().any(|x| *x > 0.0));
        let name = format!("{:02}", k + 1);
        if key(pn, &name, x, 8.0, 41.0, 26.0, k == shown, if pinned > 0 { PINK } else { GREEN }) {
            pn.set(SCENE, (k + 1) as f32);
            if pinned > 0 {
                pn.set_num("glitch pin", (k + 1) as f32);
            }
        }
        if filled && k != shown {
            pn.fill(x + 34.0, 11.0, 4.0, 4.0, 0.0, DIM);
        }
        if live == k as f32 {
            pn.fill(x, 37.0, 41.0, 3.0, 0.0, GREEN);
        }
    }
    if key(pn, if pinned > 0 { "STAYS" } else { "FOLLOWS" }, 602.0, 8.0, 58.0, 26.0, pinned > 0, PINK) {
        pn.set_num("glitch pin", if pinned > 0 { 0.0 } else { (shown + 1) as f32 });
    }
    pn.pick(NOTE, 676.0, 18.0, 144.0);
    pn.pick(STARTS, 830.0, 18.0, 102.0);
    pn.pick(ORDER, 942.0, 18.0, 104.0);
    pn.slider(LAST, 1058.0, 14.0, 78.0);
    pn.slider(ROUNDS, 1150.0, 14.0, 78.0);
}

/// What came out along the pattern, in columns of dots, and how far back it was taken from.
fn scope(pn: &mut Panel) {
    let (y, h) = (50.0, 40.0);
    pn.fill(GX, y, GW, h, 0.0, PIT);
    pn.frame(GX - 1.0, y - 1.0, GW + 2.0, h + 2.0, 0.0, 1.0, DARK);
    let steps = COUNT[pn.pick_of(STEPS_).min(6)] as f32;
    let place = pn.probe(SHOW_PLACE) / steps;
    let now = (place * COLUMNS as f32) as usize;
    let w = GW / COLUMNS as f32;
    let down = pn.probe(SHOW_DOWN);
    for c in 0..COLUMNS {
        // What was played longer ago is darker.
        let age = ((now + COLUMNS - c) % COLUMNS) as f32 / COLUMNS as f32;
        let level = (pn.probe(SHOW_WAVE + c).min(1.0) * 1.1).powf(0.7).min(1.0);
        let dots = (level * h / 2.0 / 4.0).round();
        let color = between(GREEN, rgb(0x0e3b2c), age);
        if dots > 0.0 {
            pn.fill(GX + c as f32 * w, y + h / 2.0 - dots * 4.0, w - 1.0, dots * 8.0, 0.0, color);
        } else {
            pn.fill(GX + c as f32 * w, y + h / 2.0 - 1.0, w - 1.0, 2.0, 0.0, color);
        }
        let back = pn.probe(SHOW_WAY + c);
        if back > 0.02 {
            let up = (back / 8.0).clamp(0.0, 1.0) * (h - 6.0);
            pn.fill(GX + c as f32 * w, y + 1.0 + (up / 3.0).round() * 3.0, w, 3.0, 0.0, between(PINK, rgb(0x4a1230), age));
        }
    }
    for k in (0..steps as usize).step_by(4) {
        pn.fill(GX + GW * k as f32 / steps, y, 1.0, h, 0.0, clear(INK, 0.12));
    }
    pn.fill(GX + GW * place, y, 2.0, h, 0.0, INK);
    // The prompt.
    let blink = (pn.time * 2.0).fract() < 0.5;
    let word = if down >= 0.0 { ALL[down as usize % LANES].name.to_uppercase() } else { "LIVE".into() };
    pn.text(14.0, 54.0, 8.0, Al::Left, DIM, &format!("ROUND {:04}", (pn.probe(SHOW_ROUND).max(0.0) as i32) % 10_000));
    pn.text(14.0, 67.0, 8.0, Al::Left, DIM, &format!("BACK {:5.2} STEPS", pn.probe(SHOW_BACK).clamp(0.0, 99.0)));
    let color = if down >= 0.0 { tint(down as usize % LANES) } else { GREEN };
    pn.text(14.0, 84.0, 15.0, Al::Left, color, &format!("> {word}{}", if blink { "_" } else { "" }));
}

/// The effects in the order in which the sound goes through them. They can be dragged, or moved by
/// their arrows.
fn links(pn: &mut Panel) {
    const Y: f32 = 97.0;
    const H: f32 = 20.0;
    const GAP: f32 = 18.0;
    const W: f32 = (GW + GAP) / LINKS as f32 - GAP;
    let old = Chain::read(&pn.shared.array(CHAIN).unwrap_or_default());
    let mut new = None;
    pn.text(14.0, Y + H / 2.0, 8.0, Al::Left, DIM, "ORDER");
    if old != USUAL && key(pn, "AS USUAL", 84.0, Y, 80.0, H, false, GREEN) {
        new = Some(USUAL);
    }
    // The one that is held, and where it would go.
    let held = (pn.num("glitch link") as usize).checked_sub(1).filter(|_| pn.ui.input(|i| i.pointer.any_down()));
    let mouse = pn.ui.input(|i| i.pointer.latest_pos()).map_or(0.0, |at| (at - pn.origin).x);
    let left = mouse - pn.num("glitch grip");
    let goal = (((left - GX + GAP / 2.0) / (W + GAP) + 0.5).floor().max(0.0) as usize).min(LINKS - 1);
    let shown = held.map_or(old, |l| old.moved(old.place(l), goal));
    for (place, l) in shown.links.into_iter().enumerate() {
        let floats = held == Some(l);
        let x = if floats { left.clamp(GX, GX + GW - W) } else { GX + place as f32 * (W + GAP) };
        let r = pn.touch(("link", l), pn.rect(x, Y, W, H), Sense::click_and_drag());
        if r.drag_started()
            && let Some(at) = pn.ui.input(|i| i.pointer.press_origin())
        {
            pn.set_num("glitch link", (l + 1) as f32);
            pn.set_num("glitch grip", (at - pn.origin).x - x);
        }
        if r.drag_stopped() && pn.num("glitch link") > 0.0 {
            pn.set_num("glitch link", 0.0);
            new = Some(old.moved(old.place(l), goal));
        }
        let lane = if l == CUTS { (pn.num("glitch lane") as usize).min(TIMES - 1) } else { chain::lane(l) };
        if r.clicked() {
            pn.set_num("glitch lane", lane as f32);
        }
        let lanes = if l == CUTS { 0..TIMES } else { lane..lane + 1 };
        let glows = lanes.clone().map(|k| pn.probe(SHOW_LANES + k)).fold(0f32, f32::max).clamp(0.0, 1.0);
        let on = lanes.clone().any(|k| pn.on(ON0 as usize + k));
        let c = if on { if l == CUTS { PINK } else { tint(lane) } } else { DIM };
        let back = if floats || r.hovered() { rgb(0x182a2b) } else { rgb(0x0d1518) };
        pn.fill(x, Y, W, H, 0.0, between(back, c, 0.3 * glows));
        pn.frame(x, Y, W, H, 0.0, 1.0, if floats { INK } else { between(DARK, c, 0.35 + 0.65 * glows) });
        pn.text(x + W / 2.0, Y + H / 2.0, 8.0, Al::Mid, c, &chain::name(l).to_uppercase());
        for (side, to) in [("<", place.checked_sub(1)), (">", Some(place + 1).filter(|k| *k < LINKS))] {
            let Some(to) = to else { continue };
            let ax = if side == "<" { x } else { x + W - 18.0 };
            let a = pn.touch(("link to", side, l), pn.rect(ax, Y, 18.0, H), Sense::click());
            pn.text(ax + 9.0, Y + H / 2.0, 8.0, Al::Mid, if a.hovered() { INK } else { DIM }, side);
            if a.clicked() {
                new = Some(old.moved(place, to));
            }
            a.on_hover_text(if side == "<" { "Earlier" } else { "Later" });
        }
        r.on_hover_text(if l == CUTS {
            "Everything that cuts the tape: Stutter to Scratch. What stands before is cut, too. Drag it"
        } else {
            "What comes later works on what comes out here. Drag it"
        });
    }
    for place in 0..LINKS - 1 {
        let x = GX + place as f32 * (W + GAP) + W;
        if shown.joint() == Some(place) && held.is_none() {
            // Neighbours that only add something can also hear the same sound.
            let r = pn.touch("glitch joint", pn.rect(x + 1.0, Y, GAP - 2.0, H), Sense::click());
            let c = if r.hovered() { INK } else { GREEN };
            if shown.through {
                pn.fill(x + 3.0, Y + H / 2.0 - 1.0, GAP - 6.0, 2.0, 0.0, c);
            } else {
                pn.fill(x + 5.0, Y + H / 2.0 - 1.0, 8.0, 2.0, 0.0, c);
                pn.fill(x + 8.0, Y + H / 2.0 - 4.0, 2.0, 8.0, 0.0, c);
            }
            if r.clicked() {
                new = Some(Chain { through: !old.through, ..old });
            }
            r.on_hover_text(if shown.through {
                "The second one also hears the first one. Click: side by side"
            } else {
                "Both hear the same sound. Click: one after the other"
            });
        } else {
            pn.fill(x + 3.0, Y + H / 2.0 - 1.0, GAP - 6.0, 2.0, 0.0, DARK);
        }
    }
    if let Some(c) = new
        && c != old
    {
        pn.shared.set_array(CHAIN, c.write());
        pn.mem.touched = true;
    }
}

fn grid_of(pn: &mut Panel, shown: usize) {
    let steps = COUNT[pn.pick_of(STEPS_).min(6)];
    let cw = GW / steps as f32;
    let mut t = table(pn, shown);
    let live = pn.probe(SHOW_SCENE) == shown as f32;
    let place = pn.probe(SHOW_PLACE);
    let round = pn.probe(SHOW_ROUND) as i64;
    let sel = (pn.num("glitch lane") as usize % LANES, pn.num("glitch step") as usize % STEPS);

    for lane in 0..LANES {
        let y = GY + lane as f32 * RH;
        let c = tint(lane);
        let on = pn.on(ON0 as usize + lane);
        // Name, switch and chance.
        let chosen = lane == sel.0;
        let r = pn.touch(("lane", lane), pn.rect(30.0, y, 88.0, RH - 2.0), Sense::click());
        if r.clicked() {
            pn.set_num("glitch lane", lane as f32);
        }
        r.on_hover_text(ALL[lane].what);
        if chosen {
            pn.fill(12.0, y, GX - 16.0, RH - 2.0, 0.0, rgb(0x14201f));
        }
        let lamp = pn.touch(("lamp", lane), pn.rect(12.0, y, 18.0, RH - 2.0), Sense::click());
        if lamp.clicked() {
            pn.set_norm(ON0 as usize + lane, !on as u8 as f32);
        }
        let glows = pn.probe(SHOW_LANES + lane).clamp(0.0, 1.0);
        pn.frame(15.0, y + 6.0, 11.0, 11.0, 0.0, 1.0, if on { c } else { DARK });
        if on {
            pn.fill(18.0, y + 9.0, 5.0, 5.0, 0.0, between(shade(c, -0.25), INK, glows));
        }
        pn.text(34.0, y + 12.0, 8.0, Al::Left, if on { c } else { DIM }, &ALL[lane].name.to_uppercase());
        let i = CH0 as usize + lane;
        let r = pn.touch(("chance", lane), pn.rect(118.0, y, 46.0, RH - 2.0), Sense::click_and_drag());
        if r.dragged() {
            let n = pn.norm(i) - r.drag_delta().y / 120.0;
            pn.set_norm(i, n.clamp(0.0, 1.0));
        }
        if r.double_clicked() {
            pn.set_norm(i, 1.0);
        }
        let chance = pn.v(i);
        let hot = r.hovered() || r.dragged();
        pn.fill(120.0, y + 16.0, 42.0, 3.0, 0.0, DARK);
        pn.fill(120.0, y + 16.0, (42.0 * chance / 3.0).round() * 3.0, 3.0, 0.0, if on { c } else { DIM });
        pn.text(162.0, y + 8.0, 8.0, Al::Right, if hot { INK } else { DIM }, &format!("{:.0}", chance * 100.0));
        r.on_hover_text("Chance that a block of this lane plays");

        // The empty cells.
        for s in 0..steps {
            let quarter = s % 4 == 0;
            let band = (s / 4) % 2 == 0;
            let back = if band { rgb(0x0f1619) } else { rgb(0x0a1013) };
            pn.fill(GX + s as f32 * cw, y, cw - 1.0, RH - 2.0, 0.0, if quarter { shade(back, 0.02) } else { back });
        }
        // The blocks.
        let seed = pn.v(SEED) as u32;
        let fresh = pn.on(FRESH);
        let mut s = 0;
        while s < steps {
            let Some(b) = grid::block(&t, lane, s, steps).filter(|b| b.first == s) else {
                s += 1;
                continue;
            };
            let (x, w) = (GX + s as f32 * cw, b.steps as f32 * cw - 1.0);
            let plays = on && grid::dice(seed, lane, s, if fresh { round } else { 0 }).unit() < chance;
            let over = live && place >= s as f32 && place < (s + b.steps) as f32;
            let base = if plays { c } else { rgb(0x4a5a58) };
            pn.fill(x, y, w, RH - 2.0, 0.0, between(rgb(0x0a1013), base, if over && plays { 0.55 } else { 0.28 }));
            // The value fills the block in rows of dots.
            let rows = (b.value * 7.0).round();
            for q in 0..=rows as usize {
                pn.fill(x, y + RH - 5.0 - 3.0 * q as f32, w, 2.0, 0.0, if over && plays { between(base, INK, 0.5) } else { base });
            }
            pn.fill(x, y, 3.0, RH - 2.0, 0.0, base);
            let word = grid::say(lane, b.value).replace(" %", "");
            if draw::dots_width(&word, 7.0) + 8.0 < w {
                pn.fill(x + 5.0, y + 3.0, draw::dots_width(&word, 7.0) + 4.0, 11.0, 0.0, clear(PIT, 0.75));
                pn.text(x + 7.0, y + 8.0, 8.0, Al::Left, if plays { INK } else { DIM }, &word);
            }
            if (lane, s) == sel {
                pn.frame(x - 1.0, y - 1.0, w + 2.0, RH, 0.0, 1.0, INK);
            }
            s += b.steps;
        }
    }
    if live {
        pn.fill(GX + place.floor() * cw, GY, cw - 1.0, RH * LANES as f32 - 2.0, 0.0, clear(INK, 0.06));
        pn.fill(GX + place * cw, GY, 2.0, RH * LANES as f32 - 2.0, 0.0, clear(INK, 0.8));
    }
    hands(pn, shown, &mut t, steps, cw);
}

/// Click and pull for a new block, pull a block up and down for its value, pull its end for its
/// length, the right button or a double click takes it away.
fn hands(pn: &mut Panel, shown: usize, t: &mut Vec<f32>, steps: usize, cw: f32) {
    let ground = pn.touch("glitch grid", pn.rect(GX, GY, GW, RH * LANES as f32), Sense::click_and_drag());
    let origin = pn.origin;
    let cell = |q: Vec2| {
        (
            (((q.y - GY) / RH).floor().clamp(0.0, LANES as f32 - 1.0)) as usize,
            (((q.x - GX) / cw).floor().clamp(0.0, steps as f32 - 1.0)) as usize,
        )
    };
    let slot = ground.id.with("before");
    let mouse = ground.interact_pointer_pos().or(ground.hover_pos());
    let pressed = pn.ui.input(|i| i.pointer.press_origin());

    if (ground.secondary_clicked() || ground.double_clicked())
        && let Some(at) = mouse
    {
        let (lane, step) = cell(at - origin);
        if let Some(b) = grid::block(t, lane, step, steps) {
            clean(t, lane, b.first, b.steps);
            save(pn, shown, t.clone());
        }
        return;
    }
    if (ground.drag_started() || ground.clicked())
        && let Some(at) = pressed.or(mouse)
    {
        let (lane, step) = cell(at - origin);
        let found = grid::block(t, lane, step, steps);
        let mode = match found {
            Some(b) => {
                let end = GX + (b.first + b.steps) as f32 * cw;
                pn.set_num("glitch step", b.first as f32);
                pn.set_num("glitch value", b.value);
                if end - (at - origin).x < (cw * 0.3).min(8.0) { 3.0 } else { 2.0 }
            }
            None => {
                // The value of the block that was worked on last in this lane, or a good one.
                let good = [0.35, 0.05, 0.05, 1.0, 0.25, 0.1, 0.5, 0.85, 0.7, 0.6, 0.5, 0.9, 0.9][lane];
                let old = if pn.num("glitch lane") as usize == lane && pn.num("glitch used") > 0.0 { pn.num("glitch value") } else { good };
                t[lane * STEPS + step] = 1.0 + old;
                pn.set_num("glitch step", step as f32);
                pn.set_num("glitch value", old);
                save(pn, shown, t.clone());
                1.0
            }
        };
        pn.set_num("glitch lane", lane as f32);
        pn.set_num("glitch used", 1.0);
        pn.set_num("glitch mode", mode);
        pn.ui.data_mut(|d| d.insert_temp(slot, t.clone()));
    }
    if ground.dragged()
        && let Some(at) = mouse
    {
        let (lane, first) = (pn.num("glitch lane") as usize % LANES, pn.num("glitch step") as usize % STEPS);
        if pn.num("glitch mode") == 2.0 {
            let v = (pn.num("glitch value") - ground.drag_delta().y / 90.0).clamp(0.0, 1.0);
            pn.set_num("glitch value", v);
            t[lane * STEPS + first] = 1.0 + v;
            save(pn, shown, t.clone());
        } else {
            let before: Option<Vec<f32>> = pn.ui.data(|d| d.get_temp(slot));
            if let Some(mut new) = before {
                let value = new[lane * STEPS + first];
                if let Some(b) = grid::block(&new, lane, first, steps) {
                    clean(&mut new, lane, b.first, b.steps);
                }
                let (_, end) = cell(at - origin);
                let end = end.max(first);
                let row = &mut new[lane * STEPS..(lane + 1) * STEPS];
                row[first] = value.max(1.0);
                row[first + 1..=end].fill(-1.0);
                // What is left of a block that was covered goes too.
                for x in row[end + 1..].iter_mut().take_while(|x| **x < 0.0) {
                    *x = 0.0;
                }
                if new != *t {
                    save(pn, shown, new);
                }
            }
        }
    }
    if ground.dragged()
        && pn.num("glitch mode") == 2.0
        && let Some(at) = mouse
    {
        let lane = pn.num("glitch lane") as usize % LANES;
        let word = grid::say(lane, pn.num("glitch value"));
        let (x, y) = ((at - origin).x + 14.0, (at - origin).y - 14.0);
        let w = draw::dots_width(&word, 14.0) + 12.0;
        pn.fill(x, y - 12.0, w, 24.0, 0.0, PIT);
        pn.frame(x, y - 12.0, w, 24.0, 0.0, 1.0, tint(lane));
        pn.text(x + 6.0, y, 16.0, Al::Left, INK, &word);
    }
}

fn clean(t: &mut [f32], lane: usize, first: usize, n: usize) {
    t[lane * STEPS + first..lane * STEPS + first + n].fill(0.0);
}

fn frame_of(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str, color: Color32) {
    pn.fill(x, y, w, h, 0.0, rgb(0x0b1114));
    pn.frame(x, y, w, h, 0.0, 1.0, DARK);
    // The name interrupts the frame, as in old programs.
    let tw = draw::dots_width(name, 7.0);
    pn.fill(x + 12.0, y - 6.0, tw + 12.0, 12.0, 0.0, rgb(0x07090d));
    pn.text(x + 18.0, y, 8.0, Al::Left, color, name);
}

/// Everything about the lane that was touched last.
fn lane_box(pn: &mut Panel, shown: usize) {
    let (x, y, w, h) = (12.0, 466.0, 560.0, 222.0);
    let lane = pn.num("glitch lane") as usize % LANES;
    let c = tint(lane);
    let info = &ALL[lane];
    frame_of(pn, x, y, w, h, &info.name.to_uppercase(), c);
    pn.text(x + 16.0, y + 22.0, 8.0, Al::Left, DIM, info.what);

    // The value of the block that was touched last.
    let step = pn.num("glitch step") as usize % STEPS;
    let mut t = table(pn, shown);
    let here = grid::block(&t, lane, step, STEPS).filter(|b| b.first == step);
    let mut new = None;
    if info.list.is_empty() {
        let (bx, bw) = (x + 16.0, w - 32.0);
        let r = pn.touch("glitch amount", pn.rect(bx, y + 36.0, bw, 20.0), Sense::click_and_drag());
        if (r.dragged() || r.clicked())
            && let Some(at) = r.interact_pointer_pos()
        {
            new = Some((((at - pn.origin).x - bx) / bw).clamp(0.0, 1.0));
        }
        let value = here.map_or(0.0, |b| b.value);
        for k in 0..44 {
            let lit = here.is_some() && (k as f32) < value * 44.0;
            pn.fill(bx + k as f32 * bw / 44.0, y + 38.0, bw / 44.0 - 3.0, 16.0, 0.0, if lit { c } else { rgb(0x152124) });
        }
        pn.text(
            x + w - 16.0,
            y + 22.0,
            8.0,
            Al::Right,
            INK,
            &here.map_or("no block chosen".into(), |b| format!("{:.0} %", b.value * 100.0)),
        );
    } else {
        let n = info.list.len();
        let bw = (w - 32.0) / n as f32;
        for (k, name) in info.list.iter().enumerate() {
            let lit = here.is_some_and(|b| grid::index(b.value, n) == k);
            if key(pn, name, x + 16.0 + bw * k as f32, y + 36.0, bw - 4.0, 20.0, lit, c) {
                new = Some((k as f32 + 0.5) / n as f32);
            }
        }
    }
    if let (Some(v), Some(b)) = (new, here) {
        t[lane * STEPS + b.first] = 1.0 + v;
        pn.set_num("glitch value", v);
        save(pn, shown, t);
    }

    let ky = y + 112.0;
    let row = |pn: &mut Panel, from: f32, all: &[P]| {
        let step = if all.len() < 4 { 104.0 } else { 86.0 };
        for (k, p) in all.iter().enumerate() {
            pn.knob_as(Knob::Pixel, c, *p, x + from + step * k as f32, ky, 24.0);
        }
    };
    match lane {
        STUTTER => {
            row(pn, 60.0, &[ST_PITCH, ST_LESS]);
            hint(
                pn,
                x + 220.0,
                y + 84.0,
                &["Each repeat can be higher or lower", "than the one before, and quieter.", "The first one is always the original."],
            );
        }
        SLICE => hint(
            pn,
            x + 16.0,
            y + 84.0,
            &[
                "Takes the place of this step what was played some steps ago.",
                "Several blocks with different numbers deal a loop again,",
                "always in time, because every cut lies on the grid.",
            ],
        ),
        REVERSE => hint(
            pn,
            x + 16.0,
            y + 84.0,
            &[
                "Whole: from the start of the block back into what was before.",
                "In pieces: each piece starts at the present and runs back.",
            ],
        ),
        TAPE => {
            for (k, name) in DECKS.iter().enumerate() {
                let lit = pn.pick_of(TA_KIND) == k;
                if key(pn, name, x + 16.0 + 96.0 * k as f32, y + 84.0, 90.0, 24.0, lit, c) {
                    pn.set(TA_KIND, k as f32);
                }
            }
            hint(pn, x + 16.0, y + 134.0, &["The value is how much of the block the motor needs."]);
        }
        SPEED => hint(
            pn,
            x + 16.0,
            y + 84.0,
            &[
                "Slower: starts at the present and falls behind.",
                "Faster: starts in the past and arrives at the end of the block.",
                "With PITCH above it the notes can stay where they were.",
            ],
        ),
        SCRATCH => scratch(pn, x, y, w, here.map_or(0, |b| grid::index(b.value, 4))),
        GATE => {
            row(pn, 60.0, &[GA_CHOPS, GA_SOFT]);
            hint(
                pn,
                x + 220.0,
                y + 84.0,
                &["The value is how long each part stays", "open. Edges are rounded, and their", "middle lies exactly on the beat."],
            );
        }
        PITCH => {
            row(pn, 60.0, &[PI_FINE, PI_MIX]);
            hint(pn, x + 220.0, y + 84.0, &["Semitones. The speed stays the same."]);
        }
        CRUSH => row(pn, 60.0, &[CR_BITS, CR_RATE, CR_PUSH, CR_MIX]),
        FILTER => {
            pn.pick(FI_KIND, x + 16.0, y + 88.0, 130.0);
            row(pn, 210.0, &[FI_PEAK, FI_SWEEP, FI_MIX]);
            hint(pn, x + 16.0, y + 180.0, &["The value is the frequency, the sweep moves it within the block."]);
        }
        SWIRL => {
            pn.pick(SW_KIND, x + 16.0, y + 88.0, 130.0);
            row(pn, 210.0, &[SW_FEED, SW_HZ, SW_DEPTH, SW_MIX]);
            hint(pn, x + 16.0, y + 180.0, &["The value is the place around which it turns."]);
        }
        ECHO => {
            pn.pick(EC_TIME, x + 16.0, y + 88.0, 110.0);
            flag(pn, EC_PING, "SIDE TO SIDE", x + 16.0, y + 126.0, 110.0);
            row(pn, 200.0, &[EC_FEED, EC_TONE, EC_MIX]);
            hint(pn, x + 16.0, y + 180.0, &["Blocks throw sound into the echo, which goes on after them."]);
        }
        _ => {
            row(pn, 60.0, &[RO_TIME, RO_SIZE, RO_TONE, RO_MIX]);
            hint(pn, x + 16.0, y + 180.0, &["Blocks throw sound into the room, which rings on after them."]);
        }
    }
}

fn hint(pn: &Panel, x: f32, y: f32, lines: &[&str]) {
    for (k, l) in lines.iter().enumerate() {
        pn.text(x, y + 15.0 * k as f32, 8.0, Al::Left, DIM, l);
    }
}

fn scratch(pn: &mut Panel, x: f32, y: f32, w: f32, slot: usize) {
    let c = tint(SCRATCH);
    pn.pick(SC_REACH, x + 16.0, y + 84.0, 92.0);
    let start = || drawn_first(slot);
    let mut new = None;
    let p = editor::load(pn, CURVES[slot], &start);
    for (k, (name, bw)) in [("<", 21.0), (">", 21.0), ("FLIP", 44.0), ("TURN", 44.0), ("DICE", 92.0)].into_iter().enumerate() {
        let (bx, by) = [(0.0, 0.0), (24.0, 0.0), (48.0, 0.0), (0.0, 24.0), (0.0, 48.0)][k];
        let bw = if name == "TURN" { 92.0 } else { bw };
        if key(pn, name, x + 16.0 + bx, y + 118.0 + by, bw, 20.0, false, c) {
            let n = LIBRARY.len();
            let at = pn.num("glitch shelf") as usize;
            new = Some(match k {
                0 | 1 => {
                    let at = if k == 0 { (at + n - 1) % n } else { (at + 1) % n };
                    pn.set_num("glitch shelf", at as f32);
                    (LIBRARY[at].make)()
                }
                2 => curve::flipped(&p),
                3 => curve::mirrored(&p),
                _ => curve::chance((pn.time * 5003.0) as u32 ^ 0x51d7, 8),
            });
        }
    }
    if let Some(points) = new {
        editor::save(pn, CURVES[slot], &points);
    }
    let shelf = pn.num("glitch shelf") as usize % LIBRARY.len();
    pn.text(x + 16.0, y + 204.0, 8.0, Al::Left, DIM, LIBRARY[shelf].name);
    let (ex, ey, ew, eh) = (x + 176.0, y + 74.0, w - 192.0, 134.0);
    pn.fill(ex, ey, ew, eh, 0.0, PIT);
    pn.frame(ex, ey, ew, eh, 0.0, 1.0, DARK);
    for k in 1..8 {
        pn.fill(ex + 8.0 + (ew - 16.0) * k as f32 / 8.0, ey + 1.0, 1.0, eh - 2.0, 0.0, clear(INK, if k == 4 { 0.16 } else { 0.07 }));
    }
    let look = Look { line: c, fill: clear(c, 0.16), point: INK, ink: PIT, width: 2.0, square: true, grid: 16, pencil: false };
    editor::edit(pn, CURVES[slot], &start, ex + 8.0, ey + 8.0, ew - 16.0, eh - 16.0, &look);
    pn.text(ex - 6.0, ey + 8.0, 8.0, Al::Right, DIM, "NOW");
    pn.text(ex - 6.0, ey + eh - 8.0, 8.0, Al::Right, DIM, "PAST");
}

/// Patterns by themselves, and tools for the whole scene.
fn maker(pn: &mut Panel, shown: usize) {
    let (x, y, w, h) = (584.0, 466.0, 300.0, 222.0);
    frame_of(pn, x, y, w, h, "PATTERN MAKER", PINK);
    let style = pn.num("glitch style") as usize % STYLES.len();
    for (k, name) in STYLES.iter().enumerate() {
        let (c, r) = ((k % 2) as f32, (k / 2) as f32);
        if key(pn, name, x + 14.0 + 137.0 * c, y + 16.0 + 24.0 * r, 133.0, 20.0, k == style, PINK) {
            pn.set_num("glitch style", k as f32);
        }
    }
    // How full: five sizes.
    let full = pn.num("glitch full");
    let full = if full == 0.0 { 3.0 } else { full };
    pn.text(x + 151.0, y + 98.0, 8.0, Al::Left, DIM, "FULL");
    for k in 1..=5 {
        if key(pn, ["", "1", "2", "3", "4", "5"][k], x + 180.0 + 21.0 * (k - 1) as f32, y + 88.0, 19.0, 20.0, k as f32 == full, PINK) {
            pn.set_num("glitch full", k as f32);
        }
    }
    let steps = COUNT[pn.pick_of(STEPS_).min(6)];
    let lane = pn.num("glitch lane") as usize % LANES;
    let old = table(pn, shown);
    let mut new: Option<Vec<f32>> = None;
    let seed = (pn.time * 7919.0) as u32 ^ 0x3c5d;
    let slot = pn.ui.scope_id().with("glitch copy");
    let tools = ["NEW PATTERN", "ONLY THIS LANE", "CLEAR", "<", ">", "DOUBLE", "COPY", "PASTE"];
    let places = [
        (0.0, 0.0, 133.0, 30.0),
        (137.0, 0.0, 133.0, 30.0),
        (0.0, 36.0, 64.0, 22.0),
        (68.0, 36.0, 30.0, 22.0),
        (102.0, 36.0, 31.0, 22.0),
        (137.0, 36.0, 133.0, 22.0),
        (0.0, 62.0, 133.0, 22.0),
        (137.0, 62.0, 133.0, 22.0),
    ];
    for (k, (name, (bx, by, bw, bh))) in tools.into_iter().zip(places).enumerate() {
        if !key(pn, name, x + 14.0 + bx, y + 122.0 + by, bw, bh, false, PINK) {
            continue;
        }
        match k {
            // Lanes that are switched off are left alone.
            0 => {
                let on: Vec<bool> = (0..LANES).map(|l| pn.on(ON0 as usize + l)).collect();
                new = Some(grid::invent(style, seed, 0.35 + 0.2 * full, steps, &old, |l| !on[l]));
            }
            1 => new = Some(one_lane(&old, lane, seed, full, steps)),
            2 => new = Some(vec![0.0; TABLE]),
            3 => new = Some(moved(&old, steps, steps - 1)),
            4 => new = Some(moved(&old, steps, 1)),
            5 => {
                let i = COUNT.iter().position(|c| *c == steps * 2);
                if let Some(i) = i {
                    let mut t = old.clone();
                    for l in 0..LANES {
                        t.copy_within(l * STEPS..l * STEPS + steps, l * STEPS + steps);
                    }
                    pn.set(STEPS_, i as f32);
                    new = Some(t);
                }
            }
            6 => {
                pn.ui.data_mut(|d| d.insert_temp(slot, old.clone()));
            }
            _ => new = pn.ui.data(|d| d.get_temp(slot)),
        }
    }
    if let Some(t) = new {
        save(pn, shown, t);
    }
}

fn one_lane(old: &[f32], lane: usize, seed: u32, full: f32, steps: usize) -> Vec<f32> {
    let mut r = wright_dsp::Rng::new(seed | 1);
    r.bits();
    let mut t = old.to_vec();
    t[lane * STEPS..(lane + 1) * STEPS].fill(0.0);
    let list = ALL[lane].list.len();
    let mut s = 0;
    while s < steps {
        let n = [1, 2, 2, 4][(r.unit() * 4.0) as usize & 3].min(steps - s);
        if s % n == 0 && r.unit() < 0.12 * full {
            let v = r.unit();
            t[lane * STEPS + s] = 1.0 + if list > 0 { (grid::index(v, list) as f32 + 0.5) / list as f32 } else { v };
            t[lane * STEPS + s + 1..lane * STEPS + s + n].fill(-1.0);
        }
        s += n;
    }
    t
}

/// All lanes turned to the right. A block that is cut by the edge begins again on the other side.
fn moved(old: &[f32], steps: usize, by: usize) -> Vec<f32> {
    let mut t = old.to_vec();
    for l in 0..LANES {
        let row = &old[l * STEPS..l * STEPS + steps];
        for s in 0..steps {
            t[l * STEPS + (s + by) % steps] = row[s];
        }
        if t[l * STEPS] < 0.0 {
            let from = (steps - by) % steps;
            t[l * STEPS] = grid::block(old, l, from, steps).map_or(0.0, |b| 1.0 + b.value);
        }
    }
    t
}

fn pattern(pn: &mut Panel) {
    let (x, y, w, h) = (896.0, 466.0, 332.0, 222.0);
    frame_of(pn, x, y, w, h, "TIME AND CHANCE", GREEN);
    pn.text(x + 16.0, y + 24.0, 8.0, Al::Left, DIM, "Steps");
    let now = pn.pick_of(STEPS_);
    for (k, name) in COUNTS.iter().enumerate() {
        if key(pn, name, x + 54.0 + 38.0 * k as f32, y + 14.0, 34.0, 20.0, k == now, GREEN) {
            pn.set(STEPS_, k as f32);
        }
    }
    pn.pick(UNIT, x + 16.0, y + 60.0, 86.0);
    flag(pn, FRESH, "NEW EACH ROUND", x + 16.0, y + 92.0, 116.0);
    pn.slider(SEED, x + 116.0, y + 58.0, 88.0);
    for (k, p) in [SWING, FADE].into_iter().enumerate() {
        pn.knob_as(Knob::Pixel, GREEN, p, x + 236.0 + 62.0 * k as f32, y + 72.0, 18.0);
    }
    for (k, p) in [STRAY, LEVEL, MIX].into_iter().enumerate() {
        pn.knob_as(Knob::Pixel, GREEN, p, x + 40.0 + 62.0 * k as f32, y + 160.0, 20.0);
    }
    hint(pn, x + 206.0, y + 136.0, &["Same dice, same", "place in the song:", "the same sound."]);
}

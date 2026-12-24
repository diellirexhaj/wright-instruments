//! The window of Voicewright: black glass in a chrome frame, with the voice as a line of light.

use super::P::*;
use super::track::{self, LIVE};
use super::{PATH, seen, song};
use crate::kit::{black, called, shine};
use crate::scales::belongs;
use wright_core::NOTES;
use wright_core::face::*;

pub const CYAN: Color32 = rgb(0x35e0ff);
pub const PINK: Color32 = rgb(0xff4fa3);
pub const STEEL: Color32 = rgb(0xaeb6c2);

pub fn draw(pn: &mut Panel) {
    remember_path(pn);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Live", "Scale and vibrato", "Song"].iter().enumerate() {
        let on = tab == k;
        if pn.button(name, 16.0 + k as f32 * 138.0, 10.0, 132.0, 26.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
    status(pn);
    match tab {
        0 => {
            stage(pn, 16.0, 46.0, 1148.0, 304.0);
            controls(pn);
        }
        1 => fine(pn),
        _ => song::draw(pn),
    }
}

/// The host asks for the delay before it hands over the parameters, so it is kept in a table.
fn remember_path(pn: &mut Panel) {
    let now = pn.pick_of(DELAY) as f32;
    if pn.shared.array(PATH).and_then(|t| t.first().copied()).unwrap_or(0.0) != now {
        pn.shared.set_array(PATH, vec![now]);
        pn.shared.say("The host learns the new delay when it starts the audio again");
    }
}

/// Chrome around a dark window.
pub fn bezel(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x - 4.0, y - 4.0, w + 8.0, h + 8.0, 10.0, rgb(0xe8edf3), rgb(0x59606b));
    pn.grad(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 9.0, rgb(0x6c737e), rgb(0xcdd3db));
    pn.fill(x - 1.5, y - 1.5, w + 3.0, h + 3.0, 7.5, rgb(0x020304));
    pn.grad(x, y, w, h, 6.0, rgb(0x05070c), rgb(0x090d14));
}

/// A black plate with a bright upper edge.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.grad(x, y, w, h, 7.0, rgb(0x1d2026), rgb(0x101216));
    pn.frame(x, y, w, h, 7.0, 1.0, rgb(0x2c313a));
    pn.fill(x + 7.0, y, w - 14.0, 1.0, 0.0, clear(Color32::WHITE, 0.25));
    if !name.is_empty() {
        pn.title(x + 14.0, y + 17.0, 13.5, Al::Left, rgb(0xd5dbe4), name);
    }
}

fn status(pn: &mut Panel) {
    let (sung, out) = (pn.probe(seen::SUNG), pn.probe(seen::OUT));
    let x = 1164.0;
    if sung > 0.0 {
        pn.title(x, 23.0, 21.0, Al::Right, CYAN, &called(out));
        pn.text(x - 52.0, 24.0, 12.0, Al::Right, pn.th.dim, &format!("moved {:+.0} ct", (out - sung) * 100.0));
    } else {
        pn.title(x, 23.0, 21.0, Al::Right, clear(pn.th.dim, 0.5), "-");
    }
    pn.text(x - 170.0, 24.0, 12.0, Al::Right, pn.th.dim, &format!("delay {:.0} ms", pn.probe(seen::DELAY) * 1000.0));
}

/// Whether a key is aimed at with the present settings: 0 no, 1 yes, 2 left alone.
pub fn aimed(pn: &Panel, key: i32) -> usize {
    match pn.pick_of(NOTE_C as usize + key.rem_euclid(12) as usize) {
        0 => belongs(pn.pick_of(SCALE), pn.pick_of(KEY), key) as usize,
        1 => 1,
        3 => 2,
        _ => 0,
    }
}

/// Lanes for the notes with a small keyboard on the left. Gives the place of a note.
pub fn lanes(pn: &Panel, x: f32, y: f32, w: f32, h: f32, low: f32, high: f32) -> impl Fn(f32) -> f32 + use<> {
    let step = h / (high - low);
    let place = move |note: f32| y + h - (note - low) * step;
    for k in low.floor() as i32..=high.ceil() as i32 {
        let top = place(k as f32 + 0.5).max(y);
        let bottom = place(k as f32 - 0.5).min(y + h);
        if bottom - top < 1.0 {
            continue;
        }
        let aim = aimed(pn, k);
        let lane = match aim {
            1 => rgb(if black(k) { 0x0f1722 } else { 0x121c28 }),
            2 => rgb(0x1f1220),
            _ => rgb(0x06080c),
        };
        pn.fill(x + 44.0, top, w - 44.0, bottom - top - 0.5, 0.0, lane);
        if aim == 1 {
            pn.fill(x + 44.0, place(k as f32) - 0.5, w - 44.0, 1.0, 0.0, clear(STEEL, 0.13));
        }
        let ivory = if black(k) { rgb(0x15171b) } else { rgb(0xdfe4ea) };
        let held = pn.shared.is_held(k.clamp(0, 127) as u8);
        let c = if held { CYAN } else { ivory };
        pn.fill(x, top, if black(k) { 30.0 } else { 42.0 }, bottom - top - 0.8, 1.0, c);
        if aim != 1 {
            pn.fill(x, top, 4.0, bottom - top - 0.8, 0.0, if aim == 2 { PINK } else { rgb(0x4a505a) });
        }
        // A name that would be cut in half at the edge is left out.
        let whole = place(k as f32) > y + 6.0 && place(k as f32) < y + h - 6.0;
        if whole && step >= 9.0 && (!black(k)) && (k.rem_euclid(12) == 0 || step > 13.0) {
            pn.text(
                x + 39.0,
                place(k as f32),
                (step * 0.72).clamp(8.0, 10.5),
                Al::Right,
                if held { rgb(0x001018) } else { rgb(0x3a4048) },
                &called(k as f32),
            );
        }
    }
    place
}

fn stage(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    bezel(pn, x, y, w, h);
    let track = track::of(pn.shared);
    // The view follows the voice, but only when it leaves the middle.
    let mut centre = pn.num("centre");
    let (mut sum, mut count) = (0.0, 0.0);
    for ago in (0..LIVE).step_by(8) {
        let s = track.live(ago).1;
        if s.note > 0.0 {
            let weight = 1.0 / (1.0 + ago as f32 * 0.01);
            sum += s.note * weight;
            count += weight;
        }
    }
    let wanted = if count > 0.0 { sum / count } else { 60.0 };
    if centre == 0.0 || (wanted - centre).abs() > 9.0 {
        centre = wanted;
    } else if (wanted - centre).abs() > 4.0 {
        centre += (wanted - centre) * 0.06;
    }
    pn.set_num("centre", centre);
    let (low, high) = (centre - 10.0, centre + 10.0);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(pn.rect(x, y, w, h));
    let place = lanes(pn, x, y, w, h, low, high);
    let right = x + w - 70.0;
    let step = (right - x - 44.0) / 640.0;
    for s in 1..7 {
        let gx = right - s as f32 * 100.0 * step;
        pn.line((gx, y), (gx, y + h), 1.0, clear(STEEL, 0.07));
        pn.text(gx + 4.0, y + h - 9.0, 9.0, Al::Left, clear(STEEL, 0.4), &format!("-{s} s"));
    }
    for (which, color) in [(0, clear(STEEL, 0.75)), (1, CYAN)] {
        let mut part: Vec<(f32, f32)> = Vec::new();
        // What lasted only for a moment was a breath and no note.
        let flush = |pn: &Panel, part: &[(f32, f32)]| {
            if part.len() < 7 {
                return;
            }
            if which == 0 { pn.path(part, 1.3, color) } else { shine(pn, part, 2.0, color) }
        };
        for ago in 0..=640usize {
            let q = track.live(ago);
            let note = if which == 0 { q.0.note } else { q.1.note };
            let at = (right - ago as f32 * step, place(note));
            let far = part.last().is_some_and(|l| (l.1 - at.1).abs() > 60.0);
            if note <= 0.0 || far {
                flush(pn, &part);
                part.clear();
            }
            if note > 0.0 {
                part.push(at);
            }
        }
        flush(pn, &part);
    }
    pn.line((right, y), (right, y + h), 1.0, clear(CYAN, 0.35));
    let (sung, out, goal) = (pn.probe(seen::SUNG), pn.probe(seen::OUT), pn.probe(seen::GOAL));
    if sung > 0.0 {
        if goal > 0.0 {
            let gy = place(goal);
            pn.fill(right + 1.0, gy - 7.0, 60.0, 14.0, 2.0, clear(CYAN, 0.14));
            pn.text(right + 54.0, gy, 11.0, Al::Right, CYAN, &called(goal));
        }
        pn.glow(right, place(out), 22.0, clear(CYAN, 0.6));
        pn.circle(right, place(out), 4.0, Color32::WHITE);
        pn.ring(right, place(sung), 4.5, 1.4, STEEL);
    } else if count == 0.0 {
        pn.title(x + w / 2.0, y + h / 2.0 - 12.0, 20.0, Al::Mid, STEEL, "Sing something");
        pn.text(
            x + w / 2.0,
            y + h / 2.0 + 14.0,
            12.0,
            Al::Mid,
            clear(STEEL, 0.6),
            "The grey line is what comes in, the bright one what goes out.",
        );
    }
    pn.p = whole;
    pn.fill(x + 56.0, y + 10.0, 150.0, 18.0, 4.0, clear(rgb(0x05070c), 0.8));
    pn.line((x + 62.0, y + 19.0), (x + 78.0, y + 19.0), 1.4, STEEL);
    pn.text(x + 84.0, y + 19.0, 10.5, Al::Left, STEEL, "sung");
    pn.line((x + 120.0, y + 19.0), (x + 136.0, y + 19.0), 2.0, CYAN);
    pn.text(x + 142.0, y + 19.0, 10.5, Al::Left, CYAN, "corrected");
}

/// One octave whose keys switch the notes of the scale.
fn octave(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let step = w / 7.0;
    let place = |k: i32| -> f32 { [0.0, 0.65, 1.0, 1.65, 2.0, 3.0, 3.6, 4.0, 4.62, 5.0, 5.66, 6.0][k as usize] * step };
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 4.0, rgb(0x020304));
    for pass in [false, true] {
        for k in (0..12).filter(|k| black(*k) == pass) {
            let (kx, kw, kh) = if pass { (x + place(k), step * 0.7, h * 0.60) } else { (x + place(k), step - 1.5, h) };
            // The lower end of a white key and the whole black key are in reach.
            let area = if pass { pn.rect(kx, y, kw, kh) } else { pn.rect(kx, y + h * 0.6, kw, h * 0.4) };
            let i = NOTE_C as usize + k as usize;
            let r = pn.touch(("key of scale", k), area, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let aim = aimed(pn, k);
            if r.clicked() {
                // On, off, left alone, and back to what the scale says.
                let inside = belongs(pn.pick_of(SCALE), pn.pick_of(KEY), k);
                let next = match (pn.pick_of(i), inside) {
                    (0, true) => 2.0,
                    (0, false) => 1.0,
                    (1 | 2, _) => 3.0,
                    _ => 0.0,
                };
                pn.set(i, next);
            }
            let base = if pass { rgb(0x17191e) } else { rgb(0xe3e8ee) };
            let c = match aim {
                1 => {
                    if pass {
                        between(rgb(0x0d3a48), CYAN, 0.45)
                    } else {
                        between(base, CYAN, 0.62)
                    }
                }
                2 => between(base, PINK, 0.6),
                _ => {
                    if pass {
                        base
                    } else {
                        rgb(0x7b828c)
                    }
                }
            };
            let c = if r.hovered() { shade(c, 0.15) } else { c };
            pn.grad(kx, y, kw, kh, 2.5, shade(c, if pass { 0.12 } else { -0.12 }), c);
            let ink = if pass && aim == 0 { rgb(0x8d95a1) } else { rgb(0x05141a) };
            pn.text(kx + kw / 2.0, y + kh - 11.0, 10.0, Al::Mid, ink, NOTES[k as usize]);
            // How much of the song was on this note.
            let share = pn.probe(seen::SHARE + k as usize);
            if share > 0.004 {
                let bar = (share * 90.0).min(26.0);
                pn.fill(kx + kw / 2.0 - 3.0, y - 8.0 - bar, 6.0, bar, 1.0, clear(PINK, 0.85));
            }
            if goal_is(pn, k) {
                pn.glow(kx + kw / 2.0, y + kh * 0.5, 16.0, clear(Color32::WHITE, 0.5));
            }
        }
    }
}

fn goal_is(pn: &Panel, k: i32) -> bool {
    pn.probe(seen::SUNG) > 0.0 && pn.probe(seen::GOAL) > 0.0 && (pn.probe(seen::GOAL).round() as i32).rem_euclid(12) == k
}

/// The large dial for the speed.
fn retune(pn: &mut Panel, x: f32, y: f32, r: f32) {
    for k in 0..=40 {
        let a = (0.375 + k as f32 / 40.0 * 0.75) * std::f32::consts::TAU;
        let on = k as f32 / 40.0 <= pn.norm(SPEED);
        let long = if k % 5 == 0 { 11.0 } else { 6.0 };
        let q = |d: f32| (x + a.cos() * (r + d), y + a.sin() * (r + d));
        pn.line(q(6.0), q(6.0 + long), 1.6, if on { CYAN } else { rgb(0x3a414c) });
    }
    pn.bare_knob(Knob::Metal, rgb(0xc3c9d2), SPEED as usize, x, y, r);
    let text = pn.defs[SPEED as usize].text(pn.v(SPEED), pn.defs);
    // The words stand under the two ends of the scale.
    let end = (r + 17.0) * std::f32::consts::FRAC_1_SQRT_2;
    pn.text(x - end - 4.0, y + end + 11.0, 10.5, Al::Mid, pn.th.dim, "machine");
    pn.text(x + end + 4.0, y + end + 11.0, 10.5, Al::Mid, pn.th.dim, "human");
    pn.title(x, y + r + 40.0, 18.0, Al::Mid, pn.th.ink, &text);
}

fn controls(pn: &mut Panel) {
    let (y, h) = (364.0, 282.0);
    // Key and scale.
    plate(pn, 16.0, y, 372.0, h, "Notes");
    pn.pick(KEY, 30.0, y + 48.0, 62.0);
    pn.pick(SCALE, 102.0, y + 48.0, 152.0);
    pn.pick(TYPE, 264.0, y + 48.0, 112.0);
    octave(pn, 32.0, y + 118.0, 340.0, 92.0);
    let sure = pn.probe(seen::SURE);
    let (key, minor) = (pn.probe(seen::KEY) as usize % 12, pn.probe(seen::MINOR) > 0.5);
    let ky = y + 246.0;
    if sure > 0.05 {
        pn.text(32.0, ky - 8.0, 11.0, Al::Left, pn.th.dim, "The song sounds like");
        pn.title(32.0, ky + 11.0, 16.0, Al::Left, PINK, &format!("{} {}", NOTES[key], if minor { "minor" } else { "major" }));
        pn.fill(152.0, ky + 8.0, 86.0, 5.0, 2.0, rgb(0x07080b));
        pn.fill(152.0, ky + 8.0, 86.0 * sure, 5.0, 2.0, PINK);
        if pn.button("Use this key", 262.0, ky - 10.0, 110.0, 26.0, false) {
            pn.set(KEY, key as f32);
            pn.set(SCALE, if minor { 2.0 } else { 1.0 });
            for k in 0..12 {
                pn.set(NOTE_C as usize + k, 0.0);
            }
        }
    } else {
        pn.text(32.0, ky, 11.0, Al::Left, pn.th.dim, "Sing or play a few bars and the key is found here.");
    }
    // Correction.
    plate(pn, 400.0, y, 500.0, h, "Correction");
    pn.choice(MODE, 720.0, y + 8.0, 166.0, 22.0);
    retune(pn, 512.0, y + 116.0, 60.0);
    for (k, p) in [HUMAN, GLIDE, AMOUNT, FLEX, SLACK, OWN_VIB].into_iter().enumerate() {
        pn.knob(p, 672.0 + (k % 3) as f32 * 86.0, y + 84.0 + (k / 3) as f32 * 92.0, 24.0);
    }
    pn.switch(STEADY, 418.0, y + h - 20.0);
    // Voice.
    plate(pn, 912.0, y, 252.0, h, "Voice");
    pn.switch(KEEP, 1024.0, y + 18.0);
    for (k, p) in [THROAT, TRANSPOSE, DETUNE, BLEND, STRICT].into_iter().enumerate() {
        pn.knob(p, 956.0 + (k % 3) as f32 * 82.0, y + 84.0 + (k / 3) as f32 * 92.0, 24.0);
    }
    pn.text(1120.0, y + 148.0, 10.5, Al::Mid, pn.th.dim, "Delay");
    for (k, name) in ["Studio", "Live"].into_iter().enumerate() {
        if pn.button(name, 1086.0, y + 160.0 + k as f32 * 26.0, 68.0, 22.0, pn.pick_of(DELAY) == k) {
            pn.set(DELAY, k as f32);
        }
    }
    pn.switch(IN_KEY, 930.0, y + h - 20.0);
}

fn fine(pn: &mut Panel) {
    // The vibrato that is added.
    plate(pn, 16.0, 46.0, 560.0, 330.0, "Added vibrato");
    pn.choice(VIB_SHAPE, 250.0, 54.0, 312.0, 24.0);
    bezel(pn, 34.0, 96.0, 524.0, 112.0);
    let (delay, rise, rate, shape) = (pn.v(VIB_DELAY), pn.v(VIB_RISE), pn.v(VIB_RATE), pn.pick_of(VIB_SHAPE));
    let depth = pn.v(VIB_DEPTH) / 200.0;
    let wander = pn.v(VIB_WANDER);
    if shape > 0 {
        let points: Vec<_> = (0..=520)
            .map(|k| {
                let t = k as f32 / 520.0 * 3.0;
                let on = ((t - delay) / rise.max(0.001)).clamp(0.0, 1.0);
                let turn = (t * rate).floor();
                let loose = 1.0 + 0.5 * wander * ((turn * 2.7).sin() + (turn * 1.3).cos()) * 0.6;
                (36.0 + k as f32, 152.0 - 48.0 * on * loose * depth.sqrt() * wright_dsp::osc::slow([0, 1, 4, 2][shape - 1], t * rate))
            })
            .collect();
        shine(pn, &points, 1.8, CYAN);
    } else {
        pn.line((36.0, 152.0), (556.0, 152.0), 1.4, clear(STEEL, 0.5));
        pn.text(296.0, 134.0, 11.5, Al::Mid, clear(STEEL, 0.7), "Choose a shape. The mod wheel adds vibrato as well.");
    }
    for s in 1..3 {
        pn.text(36.0 + 520.0 * s as f32 / 3.0, 200.0, 9.0, Al::Mid, clear(STEEL, 0.5), &format!("{s} s"));
    }
    for (k, p) in [VIB_RATE, VIB_DEPTH, VIB_LOUD, VIB_THROAT, VIB_DELAY, VIB_RISE, VIB_WANDER].into_iter().enumerate() {
        pn.knob(p, 62.0 + k as f32 * 77.5, 262.0, 24.0);
    }
    pn.slider(OWN_VIB, 34.0, 336.0, 250.0);
    pn.slider(WHEEL, 308.0, 336.0, 250.0);
    // The keyboard.
    plate(pn, 16.0, 388.0, 560.0, 258.0, "Notes from the keyboard");
    pn.choice(KEYS, 34.0, 420.0, 524.0, 28.0);
    let words = [
        ["Keys do not change anything.", "Play this plugin from a MIDI track to use the other three."],
        ["Only notes that are held may be sung, in every octave.", "Hold a chord, and the voice is pulled to its notes."],
        ["The voice sings the key that was pressed last, wherever it is.", "Speech becomes singing, and one voice becomes any melody."],
        ["The voice sings the closest of the held keys in its own range.", "Lines can be played with one hand, in any octave."],
    ][pn.pick_of(KEYS)];
    pn.text(34.0, 466.0, 11.5, Al::Left, pn.th.ink, words[0]);
    pn.text(34.0, 484.0, 11.5, Al::Left, pn.th.dim, words[1]);
    pn.pick(EMPTY, 34.0, 520.0, 160.0);
    pn.slider(BEND, 220.0, 526.0, 160.0);
    pn.slider(GLIDE, 400.0, 526.0, 158.0);
    pn.keys(36.0, 566.0, 520.0, 66.0, 36, 84);
    // Fine tuning.
    plate(pn, 588.0, 46.0, 576.0, 330.0, "Tuning");
    pn.pick(TEMPER, 606.0, 96.0, 190.0);
    pn.slider(CONCERT, 820.0, 102.0, 200.0);
    let off = pn.probe(seen::OFF);
    if pn.button("As the singer", 1038.0, 92.0, 110.0, 26.0, false) {
        pn.set(CONCERT, 440.0 * (off / 12.0).exp2());
    }
    pn.text(1148.0, 130.0, 10.5, Al::Right, pn.th.dim, &format!("the singer is {:+.0} ct from 440 Hz", off * 100.0));
    pn.text(606.0, 158.0, 11.5, Al::Left, pn.th.ink, "Every note by itself, in cents");
    pn.text(1148.0, 158.0, 10.5, Al::Right, pn.th.dim, "draw with the mouse, right button sets back");
    bezel(pn, 610.0, 176.0, 532.0, 150.0);
    pn.line((610.0, 251.0), (1142.0, 251.0), 1.0, clear(STEEL, 0.3));
    let under = pn.bars("cents", 614.0, 180.0, 524.0, 142.0, 12, (-50.0, 50.0), 0.0, clear(CYAN, 0.85));
    let cents = pn.shared.array("cents").unwrap_or_else(|| vec![0.0; 12]);
    for k in 0..12 {
        let x = 614.0 + 524.0 * (k as f32 + 0.5) / 12.0;
        let c = cents.get(k).copied().unwrap_or(0.0);
        let lit = under == Some(k);
        pn.text(x, 340.0, 11.0, Al::Mid, if lit { CYAN } else { pn.th.ink }, NOTES[k]);
        pn.text(x, 356.0, 9.5, Al::Mid, if lit { CYAN } else { pn.th.dim }, &format!("{c:+.0}"));
    }
    // What the key finder heard.
    plate(pn, 588.0, 388.0, 576.0, 258.0, "What was sung so far");
    bezel(pn, 610.0, 424.0, 340.0, 176.0);
    for k in 0..12 {
        let x = 616.0 + k as f32 * 28.0;
        let share = pn.probe(seen::SHARE + k);
        let bar = (share * 420.0).min(158.0);
        let aim = aimed(pn, k as i32);
        let c = [rgb(0x4a505a), CYAN, PINK][aim];
        pn.grad(x + 2.0, 594.0 - bar, 20.0, bar.max(1.0), 2.0, shade(c, 0.2), shade(c, -0.45));
        pn.text(x + 12.0, 614.0, 11.0, Al::Mid, if aim == 1 { pn.th.ink } else { pn.th.dim }, NOTES[k]);
    }
    let sure = pn.probe(seen::SURE);
    pn.text(972.0, 440.0, 11.0, Al::Left, pn.th.dim, "Most likely key");
    let name = if sure > 0.05 {
        format!("{} {}", NOTES[pn.probe(seen::KEY) as usize % 12], if pn.probe(seen::MINOR) > 0.5 { "minor" } else { "major" })
    } else {
        "not yet".into()
    };
    pn.title(972.0, 468.0, 25.0, Al::Left, if sure > 0.05 { PINK } else { pn.th.dim }, &name);
    for (k, line) in [
        "Blue bars are notes of the scale,",
        "grey ones are switched off, pink",
        "ones are left alone. A tall grey bar",
        "means that the scale is wrong or",
        "the singer likes a blue note.",
    ]
    .iter()
    .enumerate()
    {
        pn.text(972.0, 504.0 + k as f32 * 17.0, 11.0, Al::Left, pn.th.dim, line);
    }
}

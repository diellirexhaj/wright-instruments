//! The face of Chipwright: everything in whole pixels. On a small screen a town of the spectrum
//! stands behind four little creatures that jump when their track plays.

use super::sound::{CHIPS, DRUMS, WAVE_NAMES, chip, heights, quarter};
use super::track::{self, COMMANDS, FIELD, PATTERNS, ROWS, TRACKS};
use super::{
    ALL, ARP, BOXES, CHAIN, ENV, ENV1, LFO1, LIST_NAMES, LIST_RANGE, LIST_TABLES, LISTS, LONGEST, MATRIX, OWN, P, PLACES, SLOTS, SOURCES,
    T, WAVE_TABLES, lfo_at, track_at,
};
use crate::kit::lfo::L;
use crate::kit::pixel::Dots;
use crate::kit::synth::{show, src};
use crate::kit::ui::{self, Links};
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
const LEFT: f32 = 16.0;
const WIDE: f32 = 1208.0;
/// Colours of the tracks.
const COLORS: [Color32; TRACKS] = [rgb(0x58e858), rgb(0xf83880), rgb(0x3cbcfc), rgb(0xf8b800)];

pub fn draw(pn: &mut Panel) {
    let tab = ui::tabs(pn, "tab", &["Tracks", "Pattern", "Machine", "Matrix", "Effects", "Arpeggio"], LEFT, 10.0, 640.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = LINKS.color(pn, source);
        pn.say(LEFT + 660.0, 23.0, 11.0, Al::Left, c, &format!("Turn what {} should move, then click it again", SOURCES[source]));
    } else {
        pn.say(LEFT + 660.0, 23.0, 11.0, Al::Left, pn.th.dim, "Every note is made of numbers that change with the clock");
    }
    match tab {
        0 => tracks(pn),
        1 => pattern(pn),
        2 => machine(pn),
        3 => {
            let step = WIDE / (SOURCES.len() - 1).div_ceil(2) as f32;
            let n = (SOURCES.len() - 1).div_ceil(2);
            for s in 1..SOURCES.len() {
                LINKS.chip(pn, s, SOURCES[s], LEFT + ((s - 1) % n) as f32 * step, 48.0 + ((s - 1) / n) as f32 * 26.0, step - 5.0, 21.0);
            }
            LINKS.page_names(pn, LEFT, 112.0, WIDE);
            LINKS.page(pn, LEFT, 122.0, WIDE, 516.0);
        }
        4 => ui::chain_page(pn, &LINKS, CHAIN, PLACES, LEFT, 48.0, WIDE + 8.0, 590.0),
        _ => ui::arpeggiator(pn, &LINKS, ARP, LEFT, 48.0, WIDE, 590.0, pn.probe(show::STEP)),
    }
    pn.keys(LEFT, 648.0, WIDE, 64.0, 24, 108);
}

/// A box with a double edge, light on top and dark below, as in old games.
fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str, color: Color32) {
    let th = pn.th;
    pn.fill(x, y, w, h, 0.0, shade(th.panel, -0.5));
    pn.fill(x, y, w - 3.0, h - 3.0, 0.0, shade(th.panel, 0.25));
    pn.fill(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 0.0, th.panel);
    if !name.is_empty() {
        pn.say(x + 14.0, y + 17.0, 16.0, Al::Left, color, name);
    }
}

fn field(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 0.0, shade(pn.th.panel, -0.45));
    pn.fill(x, y, w, h, 0.0, pn.th.glass);
}

/// Pictures of letters: `#` is the colour, `o` a lighter one, `x` black, `w` white.
fn sprite(pn: &Panel, rows: &[&str], x: f32, y: f32, u: f32, color: Color32) {
    for (j, row) in rows.iter().enumerate() {
        for (i, c) in row.bytes().enumerate() {
            let c = match c {
                b'#' => color,
                b'o' => shade(color, 0.45),
                b'd' => shade(color, -0.45),
                b'w' => Color32::WHITE,
                b'x' => rgb(0x08081c),
                _ => continue,
            };
            pn.fill(x + i as f32 * u, y + j as f32 * u, u + 0.02, u + 0.02, 0.0, c);
        }
    }
}

const CREATURES: [[&str; 10]; TRACKS] = [
    [
        "...#..#...",
        "....##....",
        "..######..",
        ".##w##w##.",
        ".##x##x##.",
        "##########",
        "##.####.##",
        "#..#..#..#",
        "...#..#...",
        "..##..##..",
    ],
    [
        "..######..",
        ".#oo#####.",
        "#oo#######",
        "##ww##ww##",
        "##xw##xw##",
        "##########",
        "##xxxxxx##",
        "##########",
        "#.##..##.#",
        "#..#..#..#",
    ],
    [
        "....##....",
        "...#oo#...",
        "..#o####..",
        ".########.",
        "##w####w##",
        "##x####x##",
        "##########",
        ".##xxxx##.",
        "..######..",
        ".##....##.",
    ],
    [
        ".#......#.",
        "###....###",
        ".########.",
        ".#wx##wx#.",
        ".########.",
        "..##xx##..",
        "...####...",
        ".########.",
        "#..####..#",
        "..##..##..",
    ],
];

/// The little screen.
fn screen(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.fill(x - 6.0, y - 6.0, w + 12.0, h + 12.0, 0.0, shade(th.panel, -0.55));
    pn.fill(x - 6.0, y - 6.0, w + 9.0, h + 9.0, 0.0, shade(th.panel, 0.2));
    pn.fill(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 0.0, rgb(0x08081c));
    let u = 4.0;
    let (cols, rows) = ((w / u) as usize, (h / u) as usize);
    // Evening sky in four colours with a pattern of dots between them.
    let sky = [rgb(0x0c0c30), rgb(0x24185c), rgb(0x5c2078), rgb(0xa83c78), rgb(0xf08058)];
    for j in 0..rows - 10 {
        let t = j as f32 / (rows - 10) as f32 * 4.0;
        let k = (t as usize).min(3);
        pn.fill(x, y + j as f32 * u, w, u + 0.02, 0.0, sky[k]);
        let rest = t - k as f32;
        if rest > 0.6 {
            for i in (0..cols).filter(|i| (i + j) % 2 == 0) {
                pn.fill(x + i as f32 * u, y + j as f32 * u, u, u, 0.0, sky[k + 1]);
            }
        }
    }
    let time = pn.ui.input(|i| i.time) as f32;
    for k in 0..26usize {
        let (i, j) = ((k * 47 + 13) % cols, (k * 29 + 5) % (rows / 2));
        if (time * 1.3 + k as f32 * 0.61).sin() > -0.4 {
            pn.fill(
                x + i as f32 * u,
                y + j as f32 * u,
                if k % 5 == 0 { u } else { 2.0 },
                if k % 5 == 0 { u } else { 2.0 },
                0.0,
                rgb(0xf4f4e0),
            );
        }
    }
    sprite(
        pn,
        &["..ooo#..", ".oooo##.", "ooooo###", "oo#oo###", "ooooo#d#", "oooo####", ".ooo###.", "..o###.."],
        x + w - 64.0,
        y + 14.0,
        u,
        rgb(0xf8d878),
    );
    // The town: each house is a part of the spectrum, with lights in the windows.
    let ground = y + h - 9.0 * u;
    let houses = 30;
    let hw = w / houses as f32;
    for k in 0..houses {
        let a = 6 + k * 118 / houses;
        let level = (a..a + 4).map(|b| pn.probe(show::SPECTRUM + b)).fold(0.0, f32::max).clamp(0.0, 1.0);
        let level = pn.falling(("house", k), level);
        let tall = (2.0 + level * (rows as f32 - 16.0)).round() * u;
        let hx = (x + k as f32 * hw).round();
        let c = between(rgb(0x181848), rgb(0x3c3c84), (k * 7 % 5) as f32 / 5.0);
        pn.fill(hx, ground - tall, hw.ceil(), tall, 0.0, c);
        pn.fill(hx, ground - tall, hw.ceil(), 2.0, 0.0, shade(c, 0.35));
        let mut wy = ground - tall + 6.0;
        let mut n = k;
        while wy < ground - 5.0 {
            for i in 0..2 {
                n = n * 5 + 3;
                if n % 7 > 2 {
                    pn.fill(hx + 4.0 + i as f32 * 6.0, wy, 3.0, 4.0, 0.0, rgb(0xf8d058));
                }
            }
            wy += 9.0;
        }
    }
    // The ground runs along while something plays.
    let busy = pn.probe(show::BUSY) > 0.0 || (0..TRACKS).any(|k| pn.probe(show::OWN + k) > 0.001);
    let walk = pn.num("walk") + if busy { pn.ui.input(|i| i.stable_dt).min(0.1) * 60.0 } else { 0.0 };
    pn.set_num("walk", walk % 4000.0);
    pn.fill(x, ground, w, 9.0 * u, 0.0, rgb(0x3c1c10));
    pn.fill(x, ground, w, u, 0.0, rgb(0x58d854));
    for i in 0..cols {
        let far = i + (walk / u) as usize;
        pn.fill(x + i as f32 * u, ground + u, u + 0.02, if far * 7 % 5 < 2 { 2.0 * u } else { u }, 0.0, rgb(0x00a800));
        if far % 16 == 0 {
            pn.fill(x + i as f32 * u, ground + 4.0 * u, u, 5.0 * u, 0.0, rgb(0x240c04));
        }
        if (far + 8) % 16 == 0 {
            pn.fill(x + i as f32 * u, ground + 4.0 * u, u, u, 0.0, rgb(0x7c4020));
        }
    }
    for (k, rows) in CREATURES.iter().enumerate() {
        let on = pn.on(track_at(k) + T::ON as usize);
        let level = pn.falling(("jump", k), pn.probe(show::OWN + k).sqrt());
        let jump = (level * 12.0).round() * u;
        let cx = x + w * (0.13 + 0.235 * k as f32);
        let color = if on { COLORS[k] } else { rgb(0x606080) };
        pn.fill(cx + 3.0, ground - 1.0, 34.0 - (jump / 5.0).min(16.0), 3.0, 0.0, rgb(0x006800));
        sprite(pn, rows, cx, ground - 10.0 * u - jump, u, color);
        if level > 0.02 {
            pn.fill(cx + 16.0, ground - 11.0 * u - jump - 14.0, 8.0, 3.0, 0.0, rgb(0xf4f4e0));
            pn.fill(cx + 21.0, ground - 11.0 * u - jump - 14.0, 3.0, 12.0, 0.0, rgb(0xf4f4e0));
            pn.fill(cx + 15.0, ground - 11.0 * u - jump - 5.0, 9.0, 6.0, 0.0, rgb(0xf4f4e0));
        }
    }
    // The wave itself, as a line of dots at the top.
    pn.graph(x + 8.0, y + 8.0, 150.0, 45.0, 160, rgb(0xf4f4e0), false, |k| 0.5 + 0.45 * pn.probe(show::SCOPE + k).clamp(-1.0, 1.0));
}

/// Height of the wave of a chip, for its picture. `t` from 0 to 1 is one turn.
fn height(kind: usize, t: f32, duty: f32, wave: &[f32; 32]) -> f32 {
    let i = (t * 32.0) as usize & 31;
    let noise = |n: usize| ((n * 7919 + 13) * 104_729 % 1009) as f32 / 504.5 - 1.0;
    match kind {
        chip::PULSE => {
            if t < quarter(duty) {
                0.8
            } else {
                -0.8
            }
        }
        chip::ARCADE => {
            if t < 0.5 {
                0.8
            } else {
                -0.8
            }
        }
        chip::WIDE => {
            if t < duty {
                0.8
            } else {
                -0.8
            }
        }
        chip::BIT => {
            if t * 3.0 % 1.0 < duty * 0.7 {
                0.8
            } else {
                -0.8
            }
        }
        chip::STAIRS => {
            if i < 16 {
                0.9 - i as f32 * 0.12
            } else {
                (i - 16) as f32 * 0.12 - 0.9
            }
        }
        chip::WAVE => (wave[i] - 7.5) / 8.2,
        chip::SAW => 0.9 - 1.8 * t,
        chip::TRIANGLE => 1.8 * (2.0 * t - 1.0).abs() - 0.9,
        chip::MIXED => (1.8 * (2.0 * t - 1.0).abs() - 1.6 * duty).max(-0.1) - 0.5,
        chip::NOISE => {
            if noise(i) > 0.0 {
                0.8
            } else {
                -0.8
            }
        }
        chip::HOME_NOISE => 0.85 * noise(i + 40),
        chip::FM2 => 0.85 * (std::f32::consts::TAU * t + 1.7 * (std::f32::consts::TAU * t).sin()).sin(),
        chip::FM4 => {
            0.85 * (std::f32::consts::TAU * t + 1.6 * (std::f32::consts::TAU * 2.0 * t).sin() + (std::f32::consts::TAU * 4.0 * t).sin())
                .sin()
        }
        _ => noise(i + 7) * (1.0 - t).powi(2),
    }
}

fn own(pn: &Panel, k: usize) -> [f32; 32] {
    let which = pn.pick_of(track_at(k) + T::WAVE as usize);
    if which > 0 {
        return heights(which);
    }
    let start = heights(0);
    let own = pn.shared.array(OWN[k]).unwrap_or_default();
    std::array::from_fn(|i| own.get(i).copied().unwrap_or(start[i]))
}

fn tracks(pn: &mut Panel) {
    let th = pn.th;
    screen(pn, LEFT + 6.0, 54.0, 460.0, 196.0);
    let now = (pn.num("track") as usize).min(TRACKS - 1);
    let x0 = LEFT + 484.0;
    let step = (LEFT + WIDE - x0) / TRACKS as f32;
    for k in 0..TRACKS {
        let i = |t: T| track_at(k) + t as usize;
        let (x, w) = (x0 + k as f32 * step, step - 6.0);
        let color = if pn.on(i(T::ON)) { COLORS[k] } else { th.dim };
        card(pn, x, 48.0, w, 208.0, "", color);
        if k == now {
            pn.frame(x, 48.0, w, 208.0, 0.0, 3.0, color);
        }
        // A click on the head or the picture opens the track below.
        let r = pn.touch(("track", k), pn.rect(x, 48.0, w - 50.0, 26.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set_num("track", k as f32);
        }
        pn.say(x + 14.0, 65.0, 16.0, Al::Left, color, &format!("Track {}", k + 1));
        pn.onoff(i(T::ON), x + w - 38.0, 65.0, "");
        pn.list(i(T::CHIP), x + 12.0, 82.0, w - 24.0);
        field(pn, x + 14.0, 114.0, w - 28.0, 54.0);
        let (kind, duty, wave) = (pn.pick_of(i(T::CHIP)), pn.v(i(T::DUTY)), own(pn, k));
        pn.graph(x + 17.0, 117.0, w - 34.0, 48.0, 256, color, false, |j| 0.5 + 0.48 * height(kind, (j as f32 / 128.0) % 1.0, duty, &wave));
        let r = pn.touch(("picture", k), pn.rect(x + 14.0, 114.0, w - 28.0, 54.0), Sense::click());
        if r.clicked() {
            pn.set_num("track", k as f32);
        }
        LINKS.knobs(pn, &[i(T::LEVEL), i(T::PAN), i(T::DUTY)], x + 34.0, 202.0, 15.0, 54.0);
        let level = pn.probe(show::OWN + k);
        for j in 0..15 {
            let lit = level.sqrt() * 15.0 > j as f32 + 0.5;
            pn.fill(
                x + 14.0 + j as f32 * (w - 28.0) / 15.0,
                242.0,
                (w - 28.0) / 15.0 - 2.0,
                5.0,
                0.0,
                if lit { color } else { shade(th.panel, -0.4) },
            );
        }
    }
    chosen(pn, now);
}

const ICONS: usize = 7;

fn chosen(pn: &mut Panel, k: usize) {
    let th = pn.th;
    let color = COLORS[k];
    let i = |t: T| track_at(k) + t as usize;
    let (y, h) = (264.0, 374.0);
    card(pn, LEFT, y, 262.0, h, &format!("Chip of track {}", k + 1), color);
    let kind = pn.pick_of(i(T::CHIP));
    let (bw, bh) = (34.0, 30.0);
    for c in 0..CHIPS.len() {
        let (bx, by) = (LEFT + 13.0 + (c % ICONS) as f32 * bw, y + 34.0 + (c / ICONS) as f32 * bh);
        let r = pn.touch(("chip", k, c), pn.rect(bx, by, bw - 3.0, bh - 3.0), Sense::click()).on_hover_text(CHIPS[c]);
        if r.clicked() {
            pn.set(i(T::CHIP), c as f32);
        }
        let on = c == kind;
        pn.fill(bx, by, bw - 3.0, bh - 3.0, 0.0, if on { color } else { shade(th.panel, if r.hovered() { 0.25 } else { -0.35 }) });
        let wave = heights(1);
        pn.graph(bx + 3.0, by + 3.0, bw - 9.0, bh - 9.0, 64, if on { rgb(0x08081c) } else { th.ink }, false, |j| {
            0.5 + 0.48 * height(c, j as f32 / 64.0, 0.4, &wave)
        });
    }
    pn.say(LEFT + 14.0, y + 104.0, 11.0, Al::Left, th.ink, CHIPS[kind]);
    // The wave of 32 steps can be drawn here.
    let (gx, gy, gw, gh) = (LEFT + 19.0, y + 118.0, 224.0, 128.0);
    field(pn, gx, gy, gw, gh);
    let wave = own(pn, k);
    if kind == chip::WAVE {
        for j in 0..32 {
            let v = wave[j].clamp(0.0, 15.0);
            let bx = gx + j as f32 * 7.0;
            pn.fill(bx, gy + (15.0 - v) * 8.0, 6.0, (v + 1.0) * 8.0, 0.0, clear(color, 0.25));
            pn.fill(bx, gy + (15.0 - v) * 8.0, 6.0, 7.0, 0.0, color);
        }
        let r = pn.touch(("own", k), pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
        if (r.dragged() || r.is_pointer_button_down_on())
            && let Some(at) = r.interact_pointer_pos()
        {
            let q = at - pn.origin;
            let j = ((q.x - gx) / 7.0).clamp(0.0, 31.0) as usize;
            let from = ((q.x - r.drag_delta().x - gx) / 7.0).clamp(0.0, 31.0) as usize;
            let v = (15.0 - (q.y - gy) / 8.0 + 0.5).clamp(0.0, 15.0).floor();
            // Drawing into a given wave makes a copy of it that is the player's own.
            let mut new = wave;
            new[j.min(from)..=j.max(from)].fill(v);
            pn.shared.set_array(OWN[k], new.to_vec());
            pn.set(i(T::WAVE), 0.0);
            pn.mem.touched = true;
        }
        pn.list(i(T::WAVE), LEFT + 14.0, y + 254.0, 116.0);
        for (j, (name, f)) in TOOLS.iter().enumerate() {
            if pn.key(name, LEFT + 134.0 + j as f32 * 39.0, y + 254.0, 36.0, 22.0, false) {
                pn.shared.set_array(OWN[k], f(&wave));
                pn.set(i(T::WAVE), 0.0);
                pn.mem.touched = true;
            }
        }
        pn.say(LEFT + 14.0, y + 290.0, 11.0, Al::Left, th.dim, "Draw the 32 steps yourself.");
    } else if kind == chip::DRUMS {
        for (j, name) in DRUMS.iter().enumerate() {
            let (tx, ty) = (gx + 6.0 + (j / 6) as f32 * 112.0, gy + 12.0 + (j % 6) as f32 * 20.0);
            let note = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][j];
            pn.say(tx, ty, 11.0, Al::Left, color, note);
            pn.say(tx + 18.0, ty, 11.0, Al::Left, th.ink, name);
        }
        pn.say(LEFT + 14.0, y + 262.0, 11.0, Al::Left, th.dim, "Twelve drums in every octave.");
        pn.say(LEFT + 14.0, y + 276.0, 11.0, Al::Left, th.dim, "Octave and Semi change the speed.");
    } else {
        let duty = pn.v(i(T::DUTY));
        pn.graph(gx + 1.0, gy + 4.0, gw - 2.0, gh - 8.0, 256, color, true, |j| {
            0.5 + 0.48 * height(kind, (j as f32 / 128.0) % 1.0, duty, &wave)
        });
        let [a, b] = match kind {
            chip::PULSE => ["Width knows four steps:", "1/8, 1/4, 1/2 and 3/4."],
            chip::STAIRS => ["The triangle has no loudness,", "it is only on or off."],
            chip::NOISE => ["Width above one half turns the", "noise into a metal tone."],
            chip::MIXED => ["Triangle and pulse at once.", "Width decides what is left."],
            chip::ARCADE => ["Width above one half lets", "its envelope buzz."],
            chip::BIT => ["Two tones take turns on", "a single wire."],
            chip::FM2 | chip::FM4 => ["Ratio, depth, fade and feedback", "belong to this chip."],
            chip::HOME_NOISE => ["Eight bits of a long", "shift register."],
            _ => ["Goes well with filter, ring", "and sync."],
        };
        pn.say(LEFT + 14.0, y + 262.0, 11.0, Al::Left, th.dim, a);
        pn.say(LEFT + 14.0, y + 276.0, 11.0, Al::Left, th.dim, b);
    }
    pn.onoff(i(T::FILTER), LEFT + 14.0, y + 316.0, "Through the filter");
    pn.onoff(i(T::RING), LEFT + 14.0, y + 336.0, if k == 0 { "Ring (needs a track before)" } else { "Ring with the track before" });
    pn.onoff(i(T::SYNC), LEFT + 14.0, y + 356.0, if k == 0 { "Sync (needs a track before)" } else { "Sync to the track before" });

    let x = LEFT + 270.0;
    let w = 344.0;
    card(pn, x, y, w, h, "Numbers", color);
    let rows: [&[T]; 4] = [
        &[T::OCTAVE, T::SEMI, T::FINE, T::SLIDE, T::DUTY],
        &[T::ATTACK, T::DECAY, T::SUSTAIN, T::RELEASE, T::SPEED],
        &[T::VIB, T::VIB_HZ, T::VIB_WAIT],
        &[T::RATIO, T::INDEX, T::FADE, T::BACK],
    ];
    for (j, row) in rows.iter().enumerate() {
        let all: Vec<usize> = row.iter().map(|t| i(*t)).collect();
        let fm = j == 3 && kind != chip::FM2 && kind != chip::FM4;
        LINKS.knobs(pn, &all, x + 40.0, y + 62.0 + j as f32 * 80.0, 16.0, 66.0);
        if fm {
            pn.fill(x + 6.0, y + 276.0, w - 12.0, 74.0, 0.0, clear(th.panel, 0.55));
        }
    }
    pn.say(x + 216.0, y + 216.0, 11.0, Al::Left, th.dim, "The vibrato waits");
    pn.say(x + 216.0, y + 230.0, 11.0, Al::Left, th.dim, "for its delay.");

    let x = x + w + 8.0;
    let w = LEFT + WIDE - x;
    card(pn, x, y, w, h, "Lists", color);
    pn.say(x + 92.0, y + 18.0, 11.0, Al::Left, th.dim, "Draw. The bar below sets the end, the right button the way back.");
    let ticks = pn.probe(show::OWN + 4);
    let at = if ticks >= 0.0 && pn.probe(show::OWN + k) > 0.0 { (ticks / pn.v(i(T::SPEED)).max(1.0)) as usize } else { usize::MAX };
    for j in 0..LISTS {
        list(pn, k, j, x + 14.0, y + 36.0 + j as f32 * 84.0, w - 28.0, 76.0, at, color);
    }
}

type Tool = (&'static str, fn(&[f32; 32]) -> Vec<f32>);
/// Small helpers for the wave that is drawn.
const TOOLS: [Tool; 3] = [
    ("Soft", |w| (0..32).map(|i| ((w[(i + 31) % 32] + 2.0 * w[i] + w[(i + 1) % 32]) / 4.0).round()).collect()),
    ("Flip", |w| (0..32).map(|i| 15.0 - w[i]).collect()),
    ("Fold", |w| (0..32).map(|i| w[i * 2 % 32]).collect()),
];

type Idea = (&'static str, &'static [f32], f32);
/// Lists to start from, with the step they go back to.
pub const IDEAS: [&[Idea]; LISTS] = [
    &[
        ("Pluck", &[15.0, 13.0, 11.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0], -1.0),
        ("Echo", &[15.0, 10.0, 6.0, 3.0, 9.0, 6.0, 3.0, 1.0, 5.0, 3.0, 1.0, 0.0, 2.0, 1.0, 0.0], -1.0),
        ("Swell", &[1.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 13.0, 14.0, 15.0], -1.0),
        ("Shiver", &[15.0, 12.0, 9.0, 12.0], 0.0),
        ("Gate", &[15.0, 15.0, 15.0, 0.0, 0.0, 0.0], 0.0),
        ("Hard", &[15.0, 15.0, 10.0, 8.0, 7.0], -1.0),
    ],
    &[
        ("Major", &[0.0, 4.0, 7.0], 0.0),
        ("Minor", &[0.0, 3.0, 7.0], 0.0),
        ("Octave", &[0.0, 12.0], 0.0),
        ("Fifth", &[0.0, 7.0, 12.0, 7.0], 0.0),
        ("Seventh", &[0.0, 4.0, 7.0, 11.0], 0.0),
        ("Sad seventh", &[0.0, 3.0, 7.0, 10.0], 0.0),
        ("Kick", &[24.0, 14.0, 7.0, 2.0, -3.0, -7.0, -10.0, -12.0], -1.0),
        ("Flick", &[12.0, 0.0], -1.0),
    ],
    &[
        ("Sweep", &[1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 5.0, 5.0, 4.0, 4.0, 3.0, 3.0, 2.0, 2.0], 0.0),
        ("Bite", &[1.0, 2.0, 4.0], -1.0),
        ("Turns", &[1.0, 2.0, 4.0, 2.0], 0.0),
        ("Thin", &[4.0, 4.0, 2.0, 2.0, 1.0], -1.0),
    ],
    &[
        ("Shake", &[0.0, 12.0, 20.0, 12.0, 0.0, -12.0, -20.0, -12.0], 0.0),
        ("Scoop", &[-90.0, -60.0, -36.0, -18.0, -8.0, 0.0], -1.0),
        ("Fall", &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -6.0, -16.0, -30.0, -50.0, -74.0, -100.0], -1.0),
        ("Out of tune", &[8.0, -8.0], 0.0),
    ],
];

/// The numbers of an idea as a table.
pub fn pack(steps: &[f32], back: f32) -> Vec<f32> {
    let mut out = vec![0.0; LONGEST + 2];
    let n = steps.len().min(LONGEST);
    (out[0], out[1]) = (n as f32, back);
    out[2..2 + n].copy_from_slice(&steps[..n]);
    out
}

#[allow(clippy::too_many_arguments)]
fn list(pn: &mut Panel, k: usize, j: usize, x: f32, y: f32, w: f32, h: f32, now: usize, color: Color32) {
    let th = pn.th;
    let table = LIST_TABLES[k][j];
    let (low, high) = LIST_RANGE[j];
    let mut data = pn.shared.array(table).unwrap_or_default();
    data.resize(LONGEST + 2, 0.0);
    if data[0] == 0.0 {
        data[1] = -1.0;
    }
    let (n, back) = (data[0] as usize, data[1]);
    let gx = x + 74.0;
    let step = ((w - 74.0) / LONGEST as f32).floor();
    let gh = h - 12.0;
    pn.say(x, y + 7.0, 11.0, Al::Left, if n > 0 { color } else { th.dim }, LIST_NAMES[j]);
    let ideas = IDEAS[j];
    let idea = pn.num(["idea 1", "idea 2", "idea 3", "idea 4"][j]) as usize;
    if pn.key("Idea", x, y + 18.0, 64.0, 20.0, false) {
        let (name, steps, back) = ideas[idea % ideas.len()];
        pn.set_num(["idea 1", "idea 2", "idea 3", "idea 4"][j], ((idea + 1) % ideas.len()) as f32);
        pn.shared.set_array(table, pack(steps, back));
        pn.shared.say(name);
        pn.mem.touched = true;
    }
    if pn.key("Clear", x, y + 42.0, 64.0, 20.0, false) {
        pn.shared.set_array(table, vec![0.0; LONGEST + 2]);
        pn.mem.touched = true;
    }
    field(pn, gx, y, step * LONGEST as f32, gh);
    let zero = y + gh * high / (high - low);
    let shown = if n > 0 {
        if now < n {
            now
        } else if back >= 0.0 && now != usize::MAX {
            back as usize + (now - n) % (n - back as usize).max(1)
        } else if now != usize::MAX {
            n - 1
        } else {
            usize::MAX
        }
    } else {
        usize::MAX
    };
    for s in 0..LONGEST {
        let bx = gx + s as f32 * step;
        if s % 8 == 0 {
            pn.fill(bx, y, 1.0, gh, 0.0, clear(th.ink, 0.14));
        }
        if s >= n {
            continue;
        }
        let c = if s == shown {
            Color32::WHITE
        } else if back >= 0.0 && s >= back as usize {
            shade(color, 0.15)
        } else {
            color
        };
        let v = data[2 + s];
        let top = y + gh * (high - v) / (high - low);
        pn.fill(bx + 1.0, top.min(zero), step - 2.0, (top - zero).abs(), 0.0, clear(c, 0.3));
        pn.fill(bx + 1.0, (top - 2.0).clamp(y, y + gh - 4.0), step - 2.0, 4.0, 0.0, c);
    }
    if low < 0.0 {
        pn.fill(gx, zero, step * LONGEST as f32, 1.0, 0.0, clear(th.ink, 0.25));
    }
    // Draws the steps; a stroke behind the end makes the list longer.
    let r = pn.touch(("list", k, j), pn.rect(gx, y, step * LONGEST as f32, gh), Sense::click_and_drag());
    if let Some(at) = r.interact_pointer_pos().filter(|_| r.dragged() || r.is_pointer_button_down_on()).or(r.hover_pos()) {
        let q = at - pn.origin;
        let s = ((q.x - gx) / step).clamp(0.0, LONGEST as f32 - 1.0) as usize;
        let v = (high - (q.y - y) / gh * (high - low)).round().clamp(low, high);
        if r.dragged() || r.is_pointer_button_down_on() {
            let from = ((q.x - r.drag_delta().x - gx) / step).clamp(0.0, LONGEST as f32 - 1.0) as usize;
            for i in s.min(from)..=s.max(from) {
                data[2 + i] = v;
            }
            data[0] = data[0].max((s.max(from) + 1) as f32);
            pn.shared.set_array(table, data.clone());
            pn.mem.touched = true;
        }
        pn.say(
            gx + step * LONGEST as f32 - 4.0,
            y + 8.0,
            11.0,
            Al::Right,
            th.ink,
            &format!("{:X}: {}", s, if r.dragged() || s >= n { v } else { data[2 + s] }),
        );
    }
    let by = y + gh + 3.0;
    pn.fill(gx, by, step * LONGEST as f32, 7.0, 0.0, shade(th.panel, -0.4));
    if n > 0 {
        pn.fill(gx, by, step * n as f32, 7.0, 0.0, clear(color, 0.4));
        pn.fill(gx + step * n as f32 - 5.0, by, 5.0, 7.0, 0.0, th.ink);
        if back >= 0.0 {
            pn.fill(gx + step * back, by, step * (n as f32 - back) - 5.0, 7.0, 0.0, color);
        }
    }
    let r = pn.touch(("end", k, j), pn.rect(gx, by - 1.0, step * LONGEST as f32, 10.0), Sense::click_and_drag());
    if let Some(at) = r.interact_pointer_pos()
        && (r.dragged() || r.is_pointer_button_down_on() || r.clicked() || r.secondary_clicked())
    {
        let s = ((at.x - pn.origin.x - gx) / step).clamp(0.0, LONGEST as f32 - 1.0) as usize;
        if pn.ui.input(|i| i.pointer.secondary_down() || i.pointer.secondary_released()) {
            data[1] = if s < n && back != s as f32 || r.dragged() { s.min(n.saturating_sub(1)) as f32 } else { -1.0 };
        } else {
            data[0] = (s + 1) as f32;
            if data[1] > s as f32 {
                data[1] = s as f32;
            }
        }
        pn.shared.set_array(table, data);
        pn.mem.touched = true;
    }
}

const ROW_H: f32 = 17.0;

fn pattern(pn: &mut Panel) {
    let th = pn.th;
    let (y, h) = (48.0, 590.0);
    let w = 830.0;
    card(pn, LEFT, y, w, h, "", th.ink);
    let playing = pn.probe(show::OWN + 12);
    let heard = pn.probe(show::OWN + 13) as usize;
    let mut open = (pn.num("pattern") as usize).min(PATTERNS - 1);
    if pn.num("follow") > 0.5 && playing >= 0.0 && heard != open {
        open = heard.min(PATTERNS - 1);
        pn.set_num("pattern", open as f32);
    }
    let table = track::TABLES[open];
    let mut data = pn.shared.array(table).filter(|d| d.len() == track::LEN).unwrap_or_else(track::empty);
    let before = data.clone();
    let rows = pn.v(P::LENGTH) as usize;
    let top = y + 34.0;
    let (cx, cw) = (LEFT + 44.0, (w - 56.0) / TRACKS as f32);
    let cursor = ((pn.num("row") as usize).min(ROWS - 1), (pn.num("column") as usize).min(TRACKS * 3 - 1));
    for k in 0..TRACKS {
        let on = pn.on(track_at(k) + T::ON as usize);
        let color = if on { COLORS[k] } else { th.dim };
        pn.say(cx + k as f32 * cw + 6.0, y + 18.0, 16.0, Al::Left, color, &(k + 1).to_string());
        pn.say(cx + k as f32 * cw + 24.0, y + 19.0, 11.0, Al::Left, th.dim, CHIPS[pn.pick_of(track_at(k) + T::CHIP as usize)]);
        pn.onoff(track_at(k) + T::ON as usize, cx + (k + 1) as f32 * cw - 34.0, y + 18.0, "");
    }
    field(pn, LEFT + 12.0, top, w - 24.0, ROWS as f32 * ROW_H);
    if playing >= 0.0 && heard == open {
        pn.fill(LEFT + 12.0, top + playing * ROW_H, w - 24.0, ROW_H, 0.0, rgb(0x34349c));
    }
    let wheel = pn.ui.input(|i| i.smooth_scroll_delta().y);
    for row in 0..ROWS {
        let ry = top + row as f32 * ROW_H;
        if row % 4 == 0 {
            pn.fill(LEFT + 12.0, ry, w - 24.0, ROW_H, 0.0, clear(th.ink, if row % 16 == 0 { 0.10 } else { 0.05 }));
        }
        let live = row < rows;
        let my = ry + ROW_H / 2.0;
        pn.say(LEFT + 20.0, my, 11.0, Al::Left, if row % 4 == 0 { th.ink } else { th.dim }, &format!("{row:02}"));
        for k in 0..TRACKS {
            let at = (row * TRACKS + k) * FIELD;
            let color = if live { COLORS[k] } else { clear(COLORS[k], 0.3) };
            let faint = clear(th.dim, if live { 0.45 } else { 0.2 });
            // Three places in a track: note, loudness, command.
            let places = [(6.0, 40.0), (62.0, 24.0), (100.0, 40.0)];
            for (c, (px, pw)) in places.into_iter().enumerate() {
                let bx = cx + k as f32 * cw + px;
                let mark = (row, k * 3 + c);
                let r = pn.touch(("cell", row, k, c), pn.rect(bx - 6.0, ry, pw + 12.0, ROW_H), Sense::click_and_drag());
                if r.is_pointer_button_down_on() || r.clicked() {
                    pn.set_num("row", row as f32);
                    pn.set_num("column", mark.1 as f32);
                }
                if mark == cursor {
                    pn.fill(bx - 4.0, ry + 1.0, pw + 6.0, ROW_H - 2.0, 0.0, clear(color, 0.35));
                    pn.frame(bx - 4.0, ry + 1.0, pw + 6.0, ROW_H - 2.0, 0.0, 1.0, color);
                } else if r.hovered() {
                    pn.fill(bx - 4.0, ry + 1.0, pw + 6.0, ROW_H - 2.0, 0.0, clear(th.ink, 0.12));
                }
                let mut turn = 0;
                if r.hovered() && wheel.abs() > 0.5 {
                    turn = wheel.signum() as i32;
                }
                if r.dragged() {
                    let far = pn.num("pull") - r.drag_delta().y;
                    turn = (far / 7.0) as i32;
                    pn.set_num("pull", far - turn as f32 * 7.0);
                } else if r.drag_stopped() {
                    pn.set_num("pull", 0.0);
                }
                let wipe = r.secondary_clicked();
                match c {
                    0 => {
                        if wipe {
                            data[at] = 0.0;
                        } else if r.double_clicked() {
                            data[at] = if data[at] == track::OFF { 0.0 } else { track::OFF };
                        } else if turn != 0 {
                            data[at] = if data[at] < 1.0 { 60.0 } else { (data[at] + turn as f32).clamp(12.0, 119.0) };
                        }
                        let v = data[at];
                        pn.say(
                            bx,
                            my,
                            11.0,
                            Al::Left,
                            if v == 0.0 {
                                faint
                            } else if v < 0.0 {
                                th.second
                            } else {
                                color
                            },
                            &track::name(v),
                        );
                    }
                    1 => {
                        if wipe {
                            data[at + 1] = -1.0;
                        } else if turn != 0 {
                            data[at + 1] = if data[at + 1] < 0.0 { 12.0 } else { (data[at + 1] + turn as f32).clamp(0.0, 15.0) };
                        }
                        let v = data[at + 1];
                        let text = if v < 0.0 { "..".to_owned() } else { format!("V{:X}", v as u8) };
                        pn.say(bx, my, 11.0, Al::Left, if v < 0.0 { faint } else { th.ink }, &text);
                    }
                    _ => {
                        // The left part turns the letter, the right one its two numbers.
                        let left = r.interact_pointer_pos().or(r.hover_pos()).is_some_and(|q| q.x - pn.origin.x < bx + 9.0);
                        if wipe {
                            (data[at + 2], data[at + 3]) = (0.0, 0.0);
                        } else if turn != 0 && (left || data[at + 2] == 0.0) {
                            data[at + 2] = (data[at + 2] + turn as f32).clamp(0.0, COMMANDS.len() as f32 - 1.0);
                        } else if turn != 0 {
                            data[at + 3] = (data[at + 3] + turn as f32).clamp(0.0, 255.0);
                        }
                        let what = data[at + 2] as usize;
                        let text = if what == 0 {
                            "...".to_owned()
                        } else {
                            format!("{}{:02X}", COMMANDS[what.min(COMMANDS.len() - 1)].0, data[at + 3] as u8)
                        };
                        pn.say(bx, my, 11.0, Al::Left, if what == 0 { faint } else { rgb(0x80d8f8) }, &text);
                    }
                }
            }
        }
    }
    for k in 1..TRACKS {
        pn.fill(cx + k as f32 * cw - 8.0, top, 2.0, ROWS as f32 * ROW_H, 0.0, th.panel);
    }
    if rows < ROWS {
        pn.fill(LEFT + 12.0, top + rows as f32 * ROW_H - 1.0, w - 24.0, 2.0, 0.0, th.second);
    }
    // While "Write" is lit, the keys write into the row that is chosen.
    let held = (0..128u8).filter(|k| pn.shared.is_held(*k)).fold(0u128, |m, k| m | 1 << k);
    let id = pn.ui.scope_id().with("held");
    let was: u128 = pn.ui.data(|d| d.get_temp(id)).unwrap_or(held);
    pn.ui.data_mut(|d| d.insert_temp(id, held));
    let new = held & !was;
    if pn.num("write") > 0.5 && new != 0 {
        let mut k = cursor.1 / 3;
        for key in (0..128u32).filter(|k| new >> k & 1 == 1) {
            data[(cursor.0 * TRACKS + k) * FIELD] = key as f32;
            k = (k + 1) % TRACKS;
        }
        let jump = pn.num("jump") as usize + 1;
        pn.set_num("row", ((cursor.0 + jump) % rows.max(1)) as f32);
    }

    let x = LEFT + w + 8.0;
    let w = LEFT + WIDE - x;
    card(pn, x, y, w, h, "Pattern", th.accent);
    for k in 0..PATTERNS {
        let full = pn.shared.array(track::TABLES[k]).is_some_and(|d| d.iter().step_by(FIELD).any(|n| *n > 0.0));
        let bw = (w - 26.0) / PATTERNS as f32;
        if pn.key(&(k + 1).to_string(), x + 14.0 + k as f32 * bw, y + 34.0, bw - 4.0, 26.0, k == open) {
            pn.set_num("pattern", k as f32);
        }
        if full {
            pn.fill(x + 14.0 + k as f32 * bw + 3.0, y + 62.0, bw - 10.0, 3.0, 0.0, th.second);
        }
    }
    let half = (w - 34.0) / 2.0;
    pn.list_named(P::RUN as usize, x + 14.0, y + 88.0, half);
    pn.list_named(P::ROW as usize, x + 20.0 + half, y + 88.0, half);
    LINKS.knobs(pn, &[P::LENGTH as usize, P::SWING as usize, P::PARTS as usize], x + 58.0, y + 144.0, 16.0, 116.0);
    pn.say(x + 14.0, y + 196.0, 11.0, Al::Left, th.ink, "Order of the patterns");
    let mut order = pn.shared.array(track::ORDER_TABLE).unwrap_or_else(|| (0..track::ORDER).map(|k| (k % PATTERNS) as f32).collect());
    order.resize(track::ORDER, 0.0);
    let parts = pn.v(P::PARTS) as usize;
    for k in 0..track::ORDER {
        let ow = (w - 28.0) / 8.0;
        let (ox, oy) = (x + 14.0 + (k % 8) as f32 * ow, y + 208.0 + (k / 8) as f32 * 28.0);
        let r = pn.touch(("order", k), pn.rect(ox, oy, ow - 4.0, 24.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let on = k < parts;
        pn.fill(ox, oy, ow - 4.0, 24.0, 0.0, if on { shade(th.panel, 0.18) } else { shade(th.panel, -0.3) });
        pn.say(ox + ow / 2.0 - 2.0, oy + 12.0, 11.0, Al::Mid, if on { th.accent } else { th.dim }, &(order[k] as usize + 1).to_string());
        let turn = if r.clicked() {
            1
        } else if r.secondary_clicked() {
            PATTERNS - 1
        } else {
            0
        };
        if turn > 0 {
            order[k] = ((order[k] as usize + turn) % PATTERNS) as f32;
            pn.shared.set_array(track::ORDER_TABLE, order.clone());
            pn.mem.touched = true;
        }
    }
    let row_y = y + 280.0;
    for (j, (name, id)) in [("Write", "write"), ("Follow", "follow")].into_iter().enumerate() {
        let on = pn.num(id) > 0.5;
        if pn.key(name, x + 14.0 + j as f32 * 84.0, row_y, 80.0, 24.0, on) {
            pn.set_num(id, !on as u8 as f32);
        }
    }
    let jump = pn.num("jump") as usize;
    if pn.key(&format!("Step on {}", jump + 1), x + 182.0, row_y, w - 196.0, 24.0, false) {
        pn.set_num("jump", ((jump + 1) % 8) as f32);
    }
    let bw = (w - 28.0) / 4.0;
    let edit = |data: &mut Vec<f32>, f: &dyn Fn(f32) -> f32, only: Option<usize>| {
        for (i, v) in data.iter_mut().enumerate() {
            if i % FIELD == 0 && *v > 0.0 && only.is_none_or(|k| i / FIELD % TRACKS == k) {
                *v = f(*v).clamp(12.0, 119.0);
            }
        }
    };
    let column = cursor.1 / 3;
    for (j, name) in ["Up 1", "Down 1", "Up 12", "Down 12", "Copy", "Paste", "Clear", "Rotate"].into_iter().enumerate() {
        if !pn.key(name, x + 14.0 + (j % 4) as f32 * bw, y + 312.0 + (j / 4) as f32 * 28.0, bw - 4.0, 24.0, false) {
            continue;
        }
        let kept = pn.ui.scope_id().with("copied");
        match j {
            0 => edit(&mut data, &|v| v + 1.0, Some(column)),
            1 => edit(&mut data, &|v| v - 1.0, Some(column)),
            2 => edit(&mut data, &|v| v + 12.0, Some(column)),
            3 => edit(&mut data, &|v| v - 12.0, Some(column)),
            4 => {
                pn.ui.data_mut(|d| d.insert_temp(kept, data.clone()));
            }
            5 => {
                if let Some(d) = pn.ui.data(|d| d.get_temp::<Vec<f32>>(kept)) {
                    data = d;
                }
            }
            6 => data = track::empty(),
            _ => {
                let n = rows.max(1) * TRACKS * FIELD;
                data[..n].rotate_right(TRACKS * FIELD);
            }
        }
    }
    if pn.key("Make up a new pattern", x + 14.0, y + 372.0, w - 28.0, 28.0, false) {
        let seed = (pn.ui.input(|i| i.time) * 1000.0) as u32;
        data = compose(seed, rows, std::array::from_fn(|k| pn.pick_of(track_at(k) + T::CHIP as usize)));
    }
    pn.say(x + 14.0, y + 418.0, 11.0, Al::Left, th.ink, "Commands");
    for (k, (letter, what)) in COMMANDS.iter().enumerate().skip(1) {
        let ty = y + 434.0 + (k - 1) as f32 * 13.0;
        pn.say(x + 14.0, ty, 11.0, Al::Left, rgb(0x80d8f8), letter);
        pn.say(x + 32.0, ty, 11.0, Al::Left, th.dim, what);
    }
    pn.say(x + 14.0, y + 556.0, 11.0, Al::Left, th.dim, "Pull a field up or down, right");
    pn.say(x + 14.0, y + 569.0, 11.0, Al::Left, th.dim, "click empties it, a double click");
    pn.say(x + 14.0, y + 582.0, 11.0, Al::Left, th.dim, "on a note writes an end.");
    if data != before {
        pn.shared.set_array(table, data);
        pn.mem.touched = true;
    }
}

/// Four bars of music by simple rules: chords, a bass that follows them, a tune that likes the
/// notes of the chord on the beat, and drums.
pub fn compose(seed: u32, rows: usize, chips: [usize; TRACKS]) -> Vec<f32> {
    let mut rng = wright_dsp::Rng::new(seed | 1);
    (0..4).for_each(|_| {
        rng.bits();
    });
    let mut pick = |n: usize| (rng.bits() >> 8) as usize % n;
    let mut out = track::empty();
    let minor = pick(2) == 0;
    let scale: [i32; 7] = if minor { [0, 2, 3, 5, 7, 8, 10] } else { [0, 2, 4, 5, 7, 9, 11] };
    let root = 45 + pick(8) as i32;
    let chords: [usize; 4] = [[0, 5, 2, 6], [0, 3, 4, 4], [0, 4, 5, 3], [5, 3, 0, 4], [0, 6, 5, 4]][pick(5)];
    let note = |degree: i32, up: i32| root + up + scale[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7);
    let beat = [[1u8, 0, 0, 1, 0, 0, 1, 0], [1, 0, 1, 1, 0, 1, 1, 0], [1, 0, 1, 0, 1, 0, 1, 1], [1, 1, 0, 1, 1, 0, 1, 0]][pick(4)];
    let mut at = 4 + pick(4) as i32;
    let drums = chips.iter().position(|c| matches!(*c, chip::DRUMS | chip::NOISE | chip::HOME_NOISE)).unwrap_or(3);
    let others: Vec<usize> = (0..TRACKS).filter(|k| *k != drums).collect();
    for row in 0..rows.min(ROWS) {
        let chord = chords[row / 8 % 4] as i32;
        let mut put = |k: usize, n: i32, loud: f32, what: f32, value: f32| {
            let i = (row * TRACKS + k) * FIELD;
            out[i..i + FIELD].copy_from_slice(&[n as f32, loud, what, value]);
        };
        if beat[row % 8] == 1 {
            // The tune goes in small steps and lands on the chord at the start of a bar.
            at = if row % 8 == 0 { chord + [0, 2, 4, 7][pick(4)] } else { at + pick(5) as i32 - 2 };
            at = at.clamp(1, 12);
            put(others[0], note(at, 12), 11.0 + (row % 4 == 0) as u8 as f32 * 3.0, 0.0, 0.0);
        }
        if row % 8 == 0 {
            let third = note(chord + 2, 0) - note(chord, 0);
            let fifth = note(chord + 4, 0) - note(chord, 0);
            put(others[1], note(chord, 12), 9.0, 1.0, (third * 16 + fifth) as f32);
        }
        if matches!(row % 8, 0 | 3 | 6) || row % 2 == 0 && pick(3) == 0 {
            put(others[2], note(chord, -12) + if row % 8 == 6 { 12 } else { 0 }, 13.0, 0.0, 0.0);
        }
        let hit = match row % 8 {
            0 => Some(0),
            4 => Some(2),
            _ if row % 2 == 0 => Some(6),
            5 if pick(3) == 0 => Some(0),
            _ if pick(4) == 0 => Some(6),
            _ => None,
        };
        if let Some(hit) = hit {
            if chips[drums] == chip::DRUMS {
                put(drums, 60 + hit, if hit == 6 { 8.0 } else { 14.0 }, 0.0, 0.0);
            } else {
                put(
                    drums,
                    match hit {
                        0 => 36,
                        2 => 72,
                        _ => 96,
                    },
                    if hit == 6 { 6.0 } else { 13.0 },
                    6.0,
                    match hit {
                        0 => 4.0,
                        2 => 7.0,
                        _ => 2.0,
                    },
                );
            }
        }
    }
    out
}

const PICTURES: [[&str; 12]; 6] = [
    [
        "............",
        "............",
        ".....ww.....",
        "....w.......",
        "w.w.w.wwwwww",
        "wwwww.......",
        "w.w.w.wwwwww",
        "....w.......",
        ".....ww.....",
        "............",
        "............",
        "............",
    ],
    [
        "............",
        "............",
        "oooooooooooo",
        "o##########o",
        "o#xxxx##w##o",
        "oooooooooooo",
        "dddddddddddd",
        "............",
        ".##......##.",
        "#ww######ww#",
        "##########d.",
        ".##......##.",
    ],
    [
        "..oooooooo..",
        "..#xxxxxx#..",
        "..#x....x#..",
        "..#x.ww.x#..",
        "..#x....x#..",
        "..#xxxxxx#..",
        "..########..",
        "..#w###ww#..",
        "..www##ww#..",
        "..#w######..",
        "..######dd..",
        "..dddddddd..",
    ],
    [
        "..oooooooo..",
        "..oxxxxxxo..",
        "..ox.ww.xo..",
        "..oxw..wxo..",
        "..oxxxxxxo..",
        "..oooooooo..",
        ".....dd.....",
        "oooooooooooo",
        "ow.w.w.w.w.o",
        "o.w.w.w.w.wo",
        "o..wwwwww..o",
        "dddddddddddd",
    ],
    [
        "..########..",
        "..#wwwwww#..",
        "..########..",
        "..#xxxxxx#..",
        "..#x.ww.x#..",
        "..#xw..wx#..",
        "..#xxxxxx#..",
        ".##########.",
        ".#.w..##..#.",
        ".##########.",
        "..#......#..",
        "..########..",
    ],
    [
        "...o....o...",
        "....o..o....",
        ".....oo.....",
        "oooooooooooo",
        "oxxxxxxxx##o",
        "ox.wwww.x#wo",
        "oxw....wx##o",
        "oxw....wx#wo",
        "ox.wwww.x##o",
        "oxxxxxxxx##o",
        "oooooooooooo",
        "..dd....dd..",
    ],
];

fn machine(pn: &mut Panel) {
    let th = pn.th;
    let y = 48.0;
    card(pn, LEFT, y, 590.0, 238.0, "Machine", th.accent);
    for k in 0..BOXES.len() {
        let bx = LEFT + 16.0 + k as f32 * 94.0;
        let on = pn.pick_of(P::BOX) == k;
        let r = pn
            .touch(("box", k), pn.rect(bx, y + 32.0, 88.0, 92.0), Sense::click())
            .on_hover_text(BOXES[k])
            .on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set(P::BOX, k as f32);
        }
        pn.fill(bx, y + 32.0, 88.0, 92.0, 0.0, if on { th.accent } else { shade(th.panel, if r.hovered() { 0.2 } else { -0.35 }) });
        pn.fill(bx + 3.0, y + 35.0, 82.0, 70.0, 0.0, th.glass);
        sprite(
            pn,
            &PICTURES[k],
            bx + 14.0,
            y + 40.0,
            5.0,
            [th.ink, rgb(0xd04848), rgb(0x90a060), rgb(0xa08868), rgb(0x4878e8), rgb(0x9c6438)][k],
        );
        pn.say(
            bx + 44.0,
            y + 114.0,
            11.0,
            Al::Mid,
            if on { rgb(0x08081c) } else { th.dim },
            ["Straight", "Console", "Pocket", "Home", "Arcade", "Television"][k],
        );
    }
    pn.list_named(P::TICK as usize, LEFT + 16.0, y + 148.0, 90.0);
    pn.list_named(P::KEYS as usize, LEFT + 16.0, y + 190.0, 168.0);
    pn.onoff(P::STEPPED as usize, LEFT + 16.0, y + 226.0, "16 steps of loudness");
    LINKS.knobs(pn, &[P::BITS as usize, P::RATE as usize, P::SQUASH as usize, P::LEVEL as usize], LEFT + 240.0, y + 170.0, 20.0, 96.0);
    pn.say(LEFT + 200.0, y + 226.0, 11.0, Al::Left, th.dim, "The clock moves lists, commands and chords.");

    let x = LEFT + 598.0;
    let w = LEFT + WIDE - x;
    card(pn, x, y, w, 238.0, "Filter of the tracks", th.second);
    pn.options(P::KIND as usize, x + 270.0, y + 9.0, w - 282.0, 22.0);
    field(pn, x + 17.0, y + 40.0, w - 34.0, 88.0);
    pn.graph(x + 17.0, y + 40.0, w - 34.0, 87.0, 128, clear(th.dim, 0.6), true, |k| pn.probe(show::SPECTRUM + k));
    let (hz, res, kind) = (pn.v(P::HZ), pn.v(P::RES), pn.pick_of(P::KIND));
    let k = 1.9 * (1.0 - res) + 0.12;
    pn.graph(x + 17.0, y + 40.0, w - 34.0, 87.0, 200, th.second, false, |j| {
        let q = 20.0 * 1000f32.powf(j as f32 / 199.0) / hz;
        let under = ((1.0 - q * q).powi(2) + (k * q).powi(2)).max(1e-9);
        let top = match kind {
            0 => 1.0,
            1 => q * q,
            2 => q.powi(4),
            _ => (1.0 - q * q).powi(2) + 1e-4,
        };
        (0.62 + 10.0 * (top / under).log10() / 60.0).clamp(0.0, 1.0)
    });
    let r = pn.touch("curve", pn.rect(x + 17.0, y + 40.0, w - 34.0, 88.0), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(P::HZ) + d.x / (w - 34.0), pn.norm(P::RES) - d.y / 88.0);
        pn.set_norm(P::HZ as usize, a.clamp(0.0, 1.0));
        pn.set_norm(P::RES as usize, b.clamp(0.0, 1.0));
    }
    LINKS.knobs(
        pn,
        &[P::HZ as usize, P::RES as usize, P::BY_ENV as usize, P::BY_KEY as usize, P::PUSH as usize],
        x + 60.0,
        y + 166.0,
        20.0,
        104.0,
    );
    pn.say(x + 14.0, y + 222.0, 11.0, Al::Left, th.dim, "Only tracks with their filter switch on go through it.");

    let y = 294.0;
    card(pn, LEFT, y, 290.0, 344.0, "Voices", th.accent);
    pn.list_named(P::MODE as usize, LEFT + 16.0, y + 46.0, 200.0);
    LINKS.knobs(pn, &[P::COUNT as usize, P::GLIDE as usize, P::TOUCH as usize], LEFT + 52.0, y + 110.0, 20.0, 92.0);
    LINKS.knobs(pn, &[P::TUNE as usize], LEFT + 52.0, y + 190.0, 20.0, 92.0);
    pn.onoff(P::GLIDE_ALL as usize, LEFT + 106.0, y + 190.0, "Always glide");
    pn.say(LEFT + 16.0, y + 246.0, 11.0, Al::Left, th.ink, "Chord in one voice");
    for (j, t) in [
        "runs through all keys that are",
        "down, one for each tick, as the",
        "old machines did when they had",
        "too few voices for a chord.",
    ]
    .into_iter()
    .enumerate()
    {
        pn.say(LEFT + 16.0, y + 262.0 + j as f32 * 13.0, 11.0, Al::Left, th.dim, t);
    }

    let x = LEFT + 298.0;
    card(pn, x, y, 370.0, 344.0, "Envelope 1", th.accent);
    LINKS.chip(pn, ENV1, "Move", x + 298.0, y + 8.0, 60.0, 20.0);
    ui::envelope(pn, ENV, x + 14.0, y + 36.0, 342.0, 146.0, pn.probe(show::ENV), th.accent);
    let all: Vec<usize> = (0..8).map(|j| ENV + j).collect();
    for (j, p) in all.iter().enumerate() {
        LINKS.knob(pn, *p, x + 50.0 + (j % 4) as f32 * 90.0, y + 214.0 + (j / 4) as f32 * 66.0, 15.0);
    }

    let x = x + 378.0;
    let w = LEFT + WIDE - x;
    card(pn, x, y, w, 344.0, "Slow waves", th.second);
    let k = ui::tabs(pn, "lfo", &["1", "2"], x + 190.0, y + 8.0, 90.0, 22.0);
    LINKS.chip(pn, LFO1 + k, "Move", x + w - 74.0, y + 8.0, 60.0, 20.0);
    let i = |l: L| lfo_at(k) + l as usize;
    ui::wave_editor(pn, WAVE_TABLES[k], lfo_at(k), x + 14.0, y + 36.0, w - 148.0, 146.0, pn.probe(show::TURN + k), th.second);
    ui::wave_starts(pn, WAVE_TABLES[k], x + w - 128.0, y + 36.0, 118.0, 146.0, 3, th.second);
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], x + 46.0, y + 214.0, 15.0, 70.0);
    pn.list_named(i(L::SYNC), x + 300.0, y + 208.0, 100.0);
    pn.list_named(i(L::MODE), x + w - 122.0, y + 208.0, 108.0);
    pn.list_named(i(L::KIND), x + 300.0, y + 252.0, 100.0);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    if pn.key(&format!("Grid {}", ui::GRIDS[grid]), x + w - 122.0, y + 252.0, 108.0, 22.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
    for (j, (s, name)) in [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Press"),
        (src::CHANCE, "Chance"),
        (src::MACRO, "Macro 1"),
        (src::MACRO + 1, "Macro 2"),
        (src::MACRO + 2, "Macro 3"),
        (src::MACRO + 3, "Macro 4"),
    ]
    .into_iter()
    .enumerate()
    {
        LINKS.chip(pn, s, name, x + 14.0 + (j % 5) as f32 * 102.0, y + 290.0 + (j / 5) as f32 * 25.0, 98.0, 21.0);
    }
}

const _: () = assert!(ALL.len() > 150 && WAVE_NAMES.len() == 16);

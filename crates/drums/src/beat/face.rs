//! The face of Beatwright: a grey box with sixteen pads, a black screen that shows the hit as it
//! sounds, and lamps in red, orange, yellow and white. Everything is drawn in whole pixels.

use super::P::*;
use super::beats::{BEATS, tables};
use super::steps::{
    self, ACCENTS, CONDITIONS, LANE_LEN, LANE_SPEED, LETTERS, PADS, PARTS, SHIFTS, SIZE, SONG, SPEEDS, STEPS, STYLES, Step, TABLES,
};
use super::voice::{self, MODELS, Voice};
use super::{ALL_DEFS, K, KNOBS, OTHER, OWN, pad};
use wright_core::face::*;

/// Colours of the four beats of a bar.
const BEAT: [Color32; 4] = [rgb(0xe23d18), rgb(0xf0781c), rgb(0xf5bb2a), rgb(0xf4eedd)];
const LAMP: Color32 = rgb(0xff7a2a);
const DARK: Color32 = rgb(0x15161a);
/// What the bars under the steps can show.
const DETAILS: [&str; 9] = ["Force", "Chance", "Repeat", "Timing", "Pitch", "Decay", "Colour", "Filter", "Side"];

/// Small pictures of the models, nine rows of eleven.
const ICONS: [[&str; 9]; 20] = [
    ["...#####...", "..#.....#..", ".#..###..#.", "#..#...#..#", "#..#...#..#", "#..#...#..#", ".#..###..#.", "..#.....#..", "...#####..."],
    ["...#####...", "..#######..", ".###...###.", "###.....###", "###..#..###", "###.....###", ".###...###.", "..#######..", "...#####..."],
    ["..#######..", "..#.....#..", "###.###.###", "#...#.#...#", "#.###.###.#", "#...#.#...#", "###.###.###", "..#.....#..", "..#######.."],
    ["#.........#", ".#.......#.", "..#.....#..", "###########", "#.........#", "###########", "#.#.#.#.#.#", "#.........#", "###########"],
    ["##.......##", ".##.....##.", "..##...##..", "###########", "###########", "#.........#", "#.#.#.#.#.#", "###########", "###########"],
    ["...#.#.#...", "...#.#.#.#.", "...#.#.#.#.", ".#.#######.", ".#########.", "..########.", "...#######.", "....#####..", "....#####.."],
    ["..........#", ".........#.", "........#..", ".######.#..", "#......#...", "#.....##...", "#....#.#...", ".######....", "..........."],
    ["...........", ".#########.", "#.........#", "###########", "#.#.....#.#", "#.#.....#.#", "#.........#", "#.........#", ".#########."],
    [".....#.....", ".....#.....", "..#######..", "###########", "...........", "###########", "..#######..", ".....#.....", "....###...."],
    [".....#.....", "#.#..#..#.#", ".#.#####.#.", "#.#######.#", "...........", "#.#######.#", ".#.#####.#.", ".....#.....", "....###...."],
    [".....#.....", "....###....", "..#######..", "###########", ".....#.....", ".....#.....", ".....#.....", "....#.#....", "...#...#..."],
    ["....###....", "....#.#....", "...#####...", "...#...#...", "..#.....#..", "..#.....#..", ".#.......#.", ".#########.", "..........."],
    ["..####.....", ".#....#..#.", "#..#...#..#", "#.#..#.#.#.", "#...#..#..#", ".#....#.#..", "..####.#...", "......#.#..", ".......#..."],
    ["..#........", ".#.#.....#.", ".#.#....#.#", "#...#...#.#", "#...#...#..", "....#...#..", ".....#.#...", ".....#.#...", "......#...."],
    ["......##...", ".....##....", "....##.....", "...##......", "..#######..", ".....##....", "....##.....", "...##......", "...#......."],
    [".#...#...#.", ".#...#...#.", "##.#.#.#.##", "##.#.#.#.##", "##.#.#.#.##", "##.#.#.#.##", "##.#.#.#.##", ".#...#...#.", ".#...#...#."],
    ["#...#..#..#", "..#..#...#.", ".#.#...#..#", "#...#.#..#.", "..#..#.#...", "#..#....#.#", ".#...#.#...", "...#..#..#.", "#.#..#...#."],
    ["..#.....#..", "...#...#...", "..#######..", ".##.###.##.", "###########", "#.#######.#", "#.#.....#.#", "...##.##...", "..........."],
    ["##.........", "#.#........", "#..#.......", "#...#......", "#....#.....", "#.....#....", "#......#...", "#.......#..", "#########.."],
    ["...........", "..##...##..", ".####.####.", "###########", "#.........#", "###########", ".#########.", "..#######..", "...#####..."],
];

pub fn draw(pn: &mut Panel) {
    pads(pn, 14.0, 12.0);
    editor(pn, 290.0, 12.0, 896.0, 262.0);
    transport(pn, 14.0, 284.0, 1172.0);
    let (y, h) = (328.0, 360.0);
    match pn.num("tab") as usize {
        0 => grid(pn, 14.0, y, 1172.0, h),
        1 => mixer(pn, 14.0, y, 1172.0, h),
        2 => song(pn, 14.0, y, 1172.0, h),
        3 => make(pn, 14.0, y, 1172.0, h),
        _ => machine(pn, 14.0, y, 1172.0, h),
    }
    taps(pn);
}

fn chosen(pn: &Panel) -> usize {
    (pn.num("pad") as usize).min(PADS - 1)
}

/// Settings of a pad that is on its way to the second kit are shown as they are set.
fn model(pn: &Panel, p: usize) -> usize {
    pn.pick_of(pad(p, K::MODEL)).min(MODELS.len() - 1)
}

/// A panel with a hard shadow.
fn slab(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, pn.th.line);
    pn.fill(x, y, w - 2.0, h - 2.0, 0.0, shade(pn.th.panel, 0.35));
    pn.fill(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 0.0, pn.th.panel);
}

fn screen(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, pn.th.line);
    pn.fill(x + 2.0, y + 2.0, w - 2.0, h - 2.0, 0.0, shade(pn.th.panel, 0.4));
    pn.fill(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 0.0, DARK);
}

fn icon(pn: &Panel, k: usize, x: f32, y: f32, u: f32, color: Color32) {
    for (j, row) in ICONS[k].iter().enumerate() {
        // Neighbours in a row are drawn as one piece.
        let mut from = None;
        for (i, c) in row.bytes().chain(std::iter::once(b'.')).enumerate() {
            match (c == b'#', from) {
                (true, None) => from = Some(i),
                (false, Some(a)) => {
                    pn.fill(x + a as f32 * u, y + j as f32 * u, (i - a) as f32 * u, u, 0.0, color);
                    from = None;
                }
                _ => {}
            }
        }
    }
}

fn pads(pn: &mut Panel, x: f32, y: f32) {
    slab(pn, x, y, 264.0, 262.0);
    let now = chosen(pn);
    for p in 0..PADS {
        let (px, py) = (x + 8.0 + (p % 4) as f32 * 62.5, y + 8.0 + (3 - p / 4) as f32 * 62.0);
        let r = pn.touch(("pad", p), pn.rect(px, py, 60.0, 59.0), Sense::click_and_drag());
        let id = "held";
        if r.is_pointer_button_down_on() && pn.num(id) == 0.0 {
            // Lower on the pad is louder.
            let vel = r.interact_pointer_pos().map_or(0.8, |at| (0.4 + 0.6 * ((at - pn.origin).y - py) / 59.0).clamp(0.3, 1.0));
            pn.shared.click(36 + p as u8, vel);
            pn.set_num(id, p as f32 + 1.0);
            pn.set_num("pad", p as f32);
        } else if !r.is_pointer_button_down_on() && pn.num(id) == p as f32 + 1.0 {
            pn.shared.click(36 + p as u8, 0.0);
            pn.set_num(id, 0.0);
        }
        let flash = pn.probe(p).clamp(0.0, 1.0);
        let muted = pn.on(pad(p, K::MUTE));
        let rubber = if p == now { rgb(0x3d3932) } else { rgb(0x2a2824) };
        let color = between(rubber, BEAT[p / 4], flash);
        pn.fill(px, py, 60.0, 59.0, 0.0, rgb(0x141310));
        pn.fill(px, py, 58.0, 55.0, 0.0, shade(color, 0.12));
        pn.fill(px + 2.0, py + 2.0, 56.0, 53.0, 0.0, color);
        if p == now {
            pn.frame(px - 1.0, py - 1.0, 61.0, 60.0, 0.0, 2.0, pn.th.accent);
        }
        let ink = if muted { rgb(0x5c574c) } else { between(rgb(0xd9d2c0), DARK, if flash > 0.4 { 1.0 } else { 0.0 }) };
        icon(pn, model(pn, p), px + 13.0, py + 7.0, 3.0, ink);
        pn.text(px + 5.0, py + 46.0, 9.5, Al::Left, ink, &format!("{}", p + 1));
        pn.fill(
            px + 24.0,
            py + 45.0,
            30.0 * pn.probe(20 + p).clamp(0.0, 1.0).sqrt(),
            3.0,
            0.0,
            if flash > 0.4 { DARK } else { BEAT[p / 4] },
        );
    }
}

/// A knob whose name depends on the model.
fn named(pn: &mut Panel, i: usize, x: f32, y: f32, r: f32, name: &str) {
    let th = pn.th;
    let (_, near) = pn.bare_knob(th.knob, th.cap, i, x, y, r);
    let text = if near { ALL_DEFS[i].text(pn.v(i), ALL_DEFS) } else { name.to_string() };
    pn.text(x, y + r + 13.0, 10.5, Al::Mid, if near { th.accent } else { th.ink }, &text);
}

fn editor(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let p = chosen(pn);
    let m = model(pn, p);
    slab(pn, x, y, w, h);
    let at = |k: K| pad(p, k);
    // The hit, calculated as it will sound.
    let (sx, sy, sw, sh) = (x + 10.0, y + 10.0, 300.0, 196.0);
    screen(pn, sx, sy, sw, sh);
    let set = voice::Set {
        model: m,
        tune: pn.v(at(K::TUNE)) + pn.v(TUNE_ALL),
        decay: (pn.v(at(K::DECAY)) + 0.5 * pn.v(DECAY_ALL)).clamp(0.0, 1.0),
        punch: pn.v(at(K::PUNCH)),
        colour: pn.v(at(K::COLOR)),
        noise: pn.v(at(K::NOISE)),
        bend: pn.v(at(K::BEND)),
        fade: pn.v(at(K::FADE)),
        vel: 1.0,
    };
    let long = MODELS[m].time.0 * (MODELS[m].time.1 / MODELS[m].time.0).powf(set.decay);
    let rate = 32_000.0;
    let seconds = (long * 0.75).clamp(0.06, 1.2);
    let mut voice = Voice::new(rate, 5);
    voice.start(&set, 0);
    let columns = 96;
    let each = (seconds * rate) as usize / columns;
    let mut block = vec![0f32; each.max(1)];
    let mid = sy + 116.0;
    let since = 1.0 - pn.probe(p).clamp(0.0, 1.0);
    for c in 0..columns {
        block.fill(0.0);
        voice.process(&mut block);
        let (lo, hi) = block.iter().fold((0f32, 0f32), |m, x| (m.0.min(*x), m.1.max(*x)));
        let (up, down) = ((hi * 15.0).round().min(20.0), (-lo * 15.0).round().min(20.0));
        let cx = sx + 6.0 + c as f32 * 3.0;
        // The part that is sounding right now is bright.
        let t = c as f32 / columns as f32;
        let bright = if since < 0.98 && (t - since).abs() < 0.10 { 1.0 } else { 0.0 };
        let color = between(LAMP, Color32::WHITE, bright);
        for k in -(down as i32)..=(up as i32) {
            pn.fill(cx, mid - k as f32 * 3.0, 2.0, 2.0, 0.0, if k.unsigned_abs() % 2 == 0 { color } else { shade(color, -0.25) });
        }
    }
    icon(pn, m, sx + 10.0, sy + 10.0, 3.0, BEAT[p / 4]);
    pn.text(sx + 54.0, sy + 17.0, 14.0, Al::Left, rgb(0xf4eedd), MODELS[m].name);
    let hz = MODELS[m].base * (set.tune / 12.0).exp2();
    let info = if MODELS[m].pitched {
        let note = 69.0 + 12.0 * (hz / 440.0).log2();
        let k = note.round() as i32;
        format!(
            "{} {}  {hz:.0} Hz",
            ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][k.rem_euclid(12) as usize],
            k.div_euclid(12) - 1
        )
    } else {
        "no clear pitch".into()
    };
    pn.text(sx + 54.0, sy + 32.0, 10.5, Al::Left, LAMP, &info);
    pn.text(sx + sw - 10.0, sy + 17.0, 11.0, Al::Right, rgb(0xa39b88), &format!("PAD {}", p + 1));
    pn.text(
        sx + sw - 10.0,
        sy + sh - 11.0,
        10.0,
        Al::Right,
        rgb(0xa39b88),
        &if long < 1.0 { format!("{:.0} ms", long * 1000.0) } else { format!("{long:.1} s") },
    );
    pn.pick_bare(at(K::MODEL), x + 10.0, y + 224.0, 150.0);
    for (k, name) in ["Copy", "Paste"].iter().enumerate() {
        if pn.button(name, x + 166.0 + k as f32 * 73.0, y + 224.0, 70.0, 22.0, false) {
            if k == 0 {
                pn.set_num("copied", p as f32 + 1.0);
            } else if pn.num("copied") > 0.0 {
                // Everything but the note that is sent.
                let from = pn.num("copied") as usize - 1;
                for j in 0..KNOBS - 1 {
                    let value = pn.v(OWN + from * KNOBS + j);
                    pn.set(OWN + p * KNOBS + j, value);
                }
            }
        }
    }
    let (kx, step, r) = (x + 356.0, 76.0, 20.0);
    let names = MODELS[m].knobs;
    let (y1, y2, y3) = (y + 38.0, y + 124.0, y + 210.0);
    pn.line((x + 322.0, y + 81.0), (x + w - 12.0, y + 81.0), 2.0, pn.th.line);
    pn.line((x + 322.0, y + 167.0), (x + w - 12.0, y + 167.0), 2.0, pn.th.line);
    for (k, (i, name)) in [
        (K::TUNE, "Tuning"),
        (K::DECAY, "Decay"),
        (K::PUNCH, names[0]),
        (K::COLOR, names[1]),
        (K::NOISE, names[2]),
        (K::BEND, names[3]),
        (K::FADE, "Fade in"),
    ]
    .into_iter()
    .enumerate()
    {
        named(pn, at(i), kx + k as f32 * step, y1, r, name);
    }
    pn.pick(at(K::FILTER), kx - 24.0, y2 - 4.0, 76.0);
    named(pn, at(K::CUT), kx + 1.25 * step, y2, r, "Cutoff");
    named(pn, at(K::PEAK), kx + 2.25 * step, y2, r, "Resonance");
    pn.pick(at(K::KIND), kx + 3.0 * step - 6.0, y2 - 4.0, 76.0);
    named(pn, at(K::DRIVE), kx + 4.5 * step, y2, r, "Drive");
    pn.pick(at(K::CHOKE), kx + 5.2 * step - 14.0, y2 - 4.0, 66.0);
    named(pn, at(K::NOTE), kx + 6.62 * step - 4.0, y2, r, "Note");
    for (k, (i, name)) in
        [(K::LEVEL, "Level"), (K::PAN, "Side"), (K::ECHO, "Echo"), (K::ROOM, "Room"), (K::FEEL, "Touch")].into_iter().enumerate()
    {
        named(pn, at(i), kx + k as f32 * step, y3, r, name);
    }
    pn.switch(at(K::MUTE), kx + 5.0 * step - 14.0, y3 - 10.0);
    pn.switch(at(K::SOLO), kx + 5.0 * step - 14.0, y3 + 14.0);
}

fn transport(pn: &mut Panel, x: f32, y: f32, w: f32) {
    slab(pn, x, y, w, 38.0);
    let run = pn.pick_of(RUNS);
    for (k, name) in ["Stop", "Host", "Play"].iter().enumerate() {
        if pn.button(name, x + 8.0 + k as f32 * 50.0, y + 7.0, 48.0, 24.0, run == k) {
            pn.set(RUNS, k as f32);
        }
    }
    let now = pn.pick_of(PATTERN);
    let playing = if pn.probe(16) >= 0.0 { pn.probe(17) as usize } else { 99 };
    for k in 0..8 {
        let bx = x + 172.0 + k as f32 * 34.0;
        if pn.button(LETTERS[k], bx, y + 7.0, 32.0, 24.0, now == k) {
            pn.set(PATTERN, k as f32);
        }
        if playing == k {
            pn.fill(bx + 11.0, y + 3.0, 10.0, 3.0, 0.0, pn.th.accent);
        }
    }
    let wide = |name: &str| name.len() as f32 * 7.5 + 18.0;
    let mut bx = x + 456.0;
    for (i, name) in [(FILL, "Fill"), (WRITE, "Write")] {
        let on = pn.on(i);
        if pn.button(name, bx, y + 7.0, wide(name), 24.0, on) {
            pn.set(i, !on as u8 as f32);
        }
        bx += wide(name) + 3.0;
    }
    pn.slider(SWING, bx + 10.0, y + 17.0, 120.0);
    pn.pick_bare(RATE, bx + 146.0, y + 8.0, 74.0);
    for (k, name) in ["Steps", "Mixer", "Song", "Make", "Machine"].iter().enumerate() {
        let on = pn.num("tab") as usize == k;
        if pn.button(name, x + w - 8.0 - 344.0 + k as f32 * 69.0, y + 7.0, 67.0, 24.0, on) {
            pn.set_num("tab", k as f32);
        }
    }
}

fn table(pn: &Panel, which: usize) -> Vec<f32> {
    let mut t = pn.shared.array(TABLES[which]).unwrap_or_default();
    t.resize(SIZE, 0.0);
    t
}

fn edit(pn: &mut Panel, which: usize, i: usize, x: f32) {
    pn.shared.edit(TABLES[which], i, x, || vec![0.0; SIZE]);
    pn.mem.touched = true;
}

fn store(pn: &mut Panel, which: usize, t: Vec<f32>) {
    pn.shared.set_array(TABLES[which], t);
    pn.mem.touched = true;
}

fn grid(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let which = pn.pick_of(PATTERN);
    let t = table(pn, which);
    let len = steps::length(&t);
    let now = chosen(pn);
    slab(pn, x, y, w, h);
    let (gx, gw, row) = (x + 142.0, w - 150.0, 13.5);
    let gy = y + 6.0;
    screen(pn, gx - 4.0, gy - 2.0, gw + 8.0, row * 17.0 + 7.0);
    let step = gw / len as f32;
    let place = if pn.probe(17) as usize == which { pn.probe(16) } else { -1.0 };
    for lane in 0..=ACCENTS {
        let ly = gy + 1.0 + lane as f32 * row + if lane == ACCENTS { 2.0 } else { 0.0 };
        let own = if lane < PADS { t[LANE_LEN + lane] as usize } else { 0 };
        let speed = if lane < PADS { [1.0, 0.5, 2.0, 1.5, 0.75][(t[LANE_SPEED + lane] as usize).min(4)] } else { 1.0 };
        let round = if own == 0 { (len as f32 * speed).round() as usize } else { own };
        let lit = if place >= 0.0 { (place * speed) as usize % round.clamp(1, STEPS) } else { usize::MAX };
        if lane < PADS {
            let r = pn.touch(("lane", lane), pn.rect(x + 6.0, ly, 94.0, row), Sense::click());
            if r.clicked() {
                pn.set_num("pad", lane as f32);
            }
            if lane == now {
                pn.fill(x + 6.0, ly, 94.0, row - 1.0, 0.0, pn.th.accent);
            }
            let ink = if lane == now { Color32::WHITE } else { pn.th.ink };
            pn.text(x + 24.0, ly + 6.5, 9.0, Al::Right, ink, &format!("{}", lane + 1));
            pn.text(x + 29.0, ly + 6.5, 9.0, Al::Left, ink, MODELS[model(pn, lane)].name);
            for (k, (what, name)) in [(K::MUTE, "M"), (K::SOLO, "S")].into_iter().enumerate() {
                let on = pn.on(pad(lane, what));
                let bx = x + 102.0 + k as f32 * 17.0;
                let r = pn.touch(("ms", lane, k), pn.rect(bx, ly, 15.0, row - 1.5), Sense::click());
                if r.clicked() {
                    pn.set(pad(lane, what), !on as u8 as f32);
                }
                pn.fill(bx, ly, 15.0, row - 1.5, 0.0, if on { [pn.th.ink, pn.th.second][k] } else { shade(pn.th.panel, -0.12) });
                pn.text(bx + 7.5, ly + 6.0, 8.5, Al::Mid, if on && k == 0 { Color32::WHITE } else { pn.th.ink }, name);
            }
        } else {
            pn.text(x + 29.0, ly + 6.5, 9.0, Al::Left, pn.th.ink, "Accent");
        }
        for i in 0..len {
            let raw = t[lane * STEPS + i];
            let s = Step::read(raw);
            let color = if lane == ACCENTS { rgb(0xf4eedd) } else { BEAT[(i / 4) % 4] };
            let cx = gx + i as f32 * step;
            let gap = if i % 4 == 0 && step > 12.0 { 2.0 } else { 0.0 };
            let new = pn.cell(("step", lane, i), cx + 1.0 + gap, ly, step - 2.0 - gap, row - 1.5, s.vel as f32 / 127.0, color);
            if let Some(v) = new {
                let to = if v <= 0.0 {
                    0.0
                } else if s.vel > 0 {
                    Step { vel: (v * 127.0) as u8, ..s }.pack()
                } else {
                    Step::plain(if lane == ACCENTS { 100 } else { (v * 127.0) as u8 }).pack()
                };
                edit(pn, which, lane * STEPS + i, to);
                if lane < PADS {
                    pn.set_num("pad", lane as f32);
                }
            }
            if lane < PADS && i >= round {
                pn.fill(cx + 1.0, ly, step - 2.0, row - 1.5, 0.0, clear(DARK, 0.75));
            }
            // Marks for repeats, chance and pitch.
            if s.vel > 0 && step > 11.0 {
                for k in 1..s.repeat {
                    pn.fill(cx + 1.0 + gap + (step - 2.0 - gap) * k as f32 / s.repeat as f32, ly, 1.5, row - 1.5, 0.0, DARK);
                }
                if s.cond > 0 {
                    pn.fill(cx + step - 5.0, ly + 1.0, 3.0, 3.0, 0.0, DARK);
                }
            }
            if i == lit {
                pn.fill(cx + 1.0 + gap, ly, step - 2.0 - gap, row - 1.5, 0.0, clear(Color32::WHITE, if s.vel > 0 { 0.55 } else { 0.20 }));
            }
        }
    }
    details(pn, x, gy + row * 17.0 + 12.0, w, h - row * 17.0 - 24.0, which, &t, len, now, (gx, gw));
}

/// Bars for one setting of all steps of the chosen lane.
#[allow(clippy::too_many_arguments)]
fn details(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32, which: usize, t: &[f32], len: usize, lane: usize, (gx, gw): (f32, f32)) {
    let kind = pn.num("detail") as usize;
    for (k, name) in DETAILS.iter().enumerate() {
        if pn.button(name, x + 6.0 + (k % 3) as f32 * 43.5, y - 2.0 + (k / 3) as f32 * 20.0, 42.0, 18.0, kind == k) {
            pn.set_num("detail", k as f32);
        }
    }
    // Length of the pattern and of the lane.
    let own = t[LANE_LEN + lane] as usize;
    let ly = y + 59.0;
    for (k, (name, value)) in [("All", len), ("Lane", if own == 0 { len } else { own })].into_iter().enumerate() {
        let bx = x + 6.0 + k as f32 * 66.0;
        pn.text(bx, ly + 7.0, 9.5, Al::Left, pn.th.ink, &format!("{name} {value}"));
        for (j, d) in [("-", -1i32), ("+", 1)].into_iter().enumerate() {
            if pn.button(d.0, bx + j as f32 * 30.0, ly + 15.0, 28.0, 16.0, false) {
                // The whole pattern goes in beats, a lane in steps.
                let jump = if k == 0 { 4 } else { 1 };
                let to = (value as i32 + d.1 * jump).clamp(if k == 0 { 4 } else { 1 }, 64);
                let slot = if k == 0 { steps::LEN } else { LANE_LEN + lane };
                edit(pn, which, slot, if k == 1 && to as usize == len { 0.0 } else { to as f32 });
            }
        }
    }
    let speed = (t[LANE_SPEED + lane] as usize).min(4);
    if pn.button(&format!("Speed {}", SPEEDS[speed]), x + 6.0, ly + 33.0, 126.0, 16.0, speed > 0) {
        edit(pn, which, LANE_SPEED + lane, ((speed + 1) % 5) as f32);
    }
    screen(pn, gx - 4.0, y - 2.0, gw + 8.0, h);
    let shifts = pn.shared.array(SHIFTS[which]).unwrap_or_default();
    let step = gw / len as f32;
    let (by, bh) = (y + 14.0, h - 20.0);
    let r = pn.touch("bars", pn.rect(gx, by, gw, bh), Sense::click_and_drag());
    let grab = r.interact_pointer_pos().or(r.hover_pos()).map(|at| at - pn.origin);
    let under = grab.map(|q| (((q.x - gx) / step).max(0.0) as usize).min(len - 1));
    let mut text = String::new();
    for i in 0..len {
        let s = Step::read(t[lane * STEPS + i]);
        let sh = steps::read_shift(shifts.get(lane * STEPS + i).copied().unwrap_or(0.0));
        // Place of the value from 0 to 1, and of the line it grows from.
        let (v, zero) = match kind {
            0 => (s.vel as f32 / 127.0, 0.0),
            1 => (1.0 - s.cond as f32 / 15.0, 0.0),
            2 => (s.repeat as f32 / 8.0, 0.0),
            3 => ((s.micro as f32 + 8.0) / 16.0, 0.5),
            4 => ((s.pitch as f32 + 24.0) / 48.0, 0.5),
            k => ((sh[k - 5] as f32 + 16.0) / 32.0, 0.5),
        };
        let cx = gx + i as f32 * step;
        let color = BEAT[(i / 4) % 4];
        if s.vel == 0 {
            pn.fill(cx + 1.0, by + bh * (1.0 - zero) - 1.0, step - 2.0, 2.0, 0.0, rgb(0x34332f));
            continue;
        }
        let (top, bottom) = (by + bh * (1.0 - v.max(zero)), by + bh * (1.0 - v.min(zero)));
        pn.fill(cx + 1.0, top, step - 2.0, (bottom - top).max(3.0), 0.0, if under == Some(i) { shade(color, 0.3) } else { color });
        if under == Some(i) {
            text = match kind {
                0 => format!("{:.0} %", v * 100.0),
                1 => CONDITIONS[s.cond as usize & 15].into(),
                2 => format!("{} hits", s.repeat),
                3 => format!("{:+} / 16 of a step", s.micro),
                4 => format!("{:+} st", s.pitch),
                k => format!("{:+}", sh[k - 5]),
            };
        }
    }
    if let (Some(i), Some(q)) = (under, grab)
        && r.is_pointer_button_down_on()
    {
        let slot = lane * STEPS + i;
        let s = Step::read(t[slot]);
        if s.vel > 0 {
            let v = (1.0 - (q.y - by) / bh).clamp(0.0, 1.0);
            let back = pn.ui.input(|i| i.pointer.secondary_down());
            let new = match kind {
                0 => Step { vel: ((v * 127.0) as u8).max(1), ..s },
                1 => Step { cond: if back { 0 } else { ((1.0 - v) * 15.0).round() as u8 }, ..s },
                2 => Step { repeat: if back { 1 } else { (v * 8.0).ceil().clamp(1.0, 8.0) as u8 }, ..s },
                3 => Step { micro: if back { 0 } else { (v * 16.0 - 8.0).round().clamp(-8.0, 7.0) as i8 }, ..s },
                4 => Step { pitch: if back { 0 } else { (v * 48.0 - 24.0).round() as i8 }, ..s },
                _ => s,
            };
            if kind >= 5 {
                let mut sh = steps::read_shift(shifts.get(slot).copied().unwrap_or(0.0));
                sh[kind - 5] = if back { 0 } else { (v * 32.0 - 16.0).round().clamp(-16.0, 15.0) as i8 };
                pn.shared.edit(SHIFTS[which], slot, steps::pack_shift(sh), || vec![0.0; PADS * STEPS]);
                pn.mem.touched = true;
            } else if new != s {
                edit(pn, which, slot, new.pack());
            }
        }
    }
    pn.text(gx + 4.0, y + 7.0, 9.5, Al::Left, rgb(0xa39b88), &format!("{} of pad {}", DETAILS[kind.min(8)], lane + 1));
    pn.text(gx + gw - 4.0, y + 7.0, 10.0, Al::Right, LAMP, &text);
    let _ = w;
}

fn mixer(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let each = w / 16.0;
    for p in 0..PADS {
        let sx = x + p as f32 * each;
        slab(pn, sx, y, each - 2.0, h);
        let mid = sx + each / 2.0 - 1.0;
        let on = p == chosen(pn);
        let r = pn.touch(("strip", p), pn.rect(sx + 3.0, y + 3.0, each - 8.0, 46.0), Sense::click());
        if r.clicked() {
            pn.set_num("pad", p as f32);
        }
        pn.fill(sx + 4.0, y + 4.0, each - 10.0, 44.0, 0.0, if on { pn.th.accent } else { rgb(0x2a2824) });
        icon(pn, model(pn, p), mid - 11.0, y + 8.0, 2.0, if on { Color32::WHITE } else { BEAT[p / 4] });
        pn.text(mid, y + 38.0, 9.5, Al::Mid, rgb(0xf4eedd), &format!("{}", p + 1));
        for (k, (i, name)) in [(K::ECHO, "Echo"), (K::ROOM, "Room"), (K::PAN, "Side")].into_iter().enumerate() {
            named(pn, pad(p, i), mid, y + 69.0 + k as f32 * 50.0, 12.0, name);
        }
        let (fy, fh) = (y + 208.0, 96.0);
        pn.fader(pad(p, K::LEVEL), mid - 6.0, fy, fh);
        let level = pn.probe(20 + p).clamp(0.0, 1.0).sqrt();
        for k in 0..16 {
            let lit = level * 16.0 > k as f32 + 0.2;
            let c = if k > 13 {
                BEAT[0]
            } else if k > 9 {
                BEAT[1]
            } else {
                BEAT[2]
            };
            pn.fill(mid + 21.0, fy + fh - 5.0 - k as f32 * 6.0, 7.0, 4.0, 0.0, if lit { c } else { shade(pn.th.panel, -0.25) });
        }
        for (k, (what, name)) in [(K::MUTE, "M"), (K::SOLO, "S")].into_iter().enumerate() {
            let i = pad(p, what);
            let on = pn.on(i);
            if pn.button(name, sx + 8.0 + k as f32 * (each / 2.0 - 8.0), y + h - 28.0, each / 2.0 - 10.0, 18.0, on) {
                pn.set(i, !on as u8 as f32);
            }
        }
    }
}

fn song(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    slab(pn, x, y, w, h);
    pn.text(x + 16.0, y + 16.0, 10.5, Al::Left, pn.th.dim, "Order");
    pn.choice(ORDER, x + 14.0, y + 26.0, 330.0, 24.0);
    pn.slider(CHAIN, x + 370.0, y + 33.0, 170.0);
    pn.text(x + 566.0, y + 16.0, 10.5, Al::Left, pn.th.dim, "Change pattern");
    pn.choice(WHEN, x + 564.0, y + 26.0, 400.0, 24.0);
    let mut t = pn.shared.array(SONG).unwrap_or_default();
    t.resize(PARTS * 2, 0.0);
    let order = pn.pick_of(ORDER);
    let (cols, bw, bh) = (16, (w - 28.0) / 16.0, 118.0);
    let mut bars = 0;
    let mut changed = false;
    let used = (0..PARTS).take_while(|i| t[i * 2] >= 1.0).count();
    for i in 0..PARTS {
        let (bx, by) = (x + 14.0 + (i % cols) as f32 * bw, y + 66.0 + (i / cols) as f32 * (bh + 8.0));
        let p = t[i * 2] as usize;
        let repeats = (t[i * 2 + 1] as usize).max(1);
        if i > used {
            pn.fill(bx, by, bw - 4.0, bh, 0.0, shade(pn.th.panel, -0.06));
            continue;
        }
        let color = if p == 0 { rgb(0x2a2824) } else { BEAT[(p - 1) % 4] };
        pn.fill(bx, by, bw - 4.0, bh, 0.0, DARK);
        pn.fill(bx + 2.0, by + 2.0, bw - 8.0, 58.0, 0.0, if order == 2 || p == 0 { color } else { between(color, DARK, 0.45) });
        let r = pn.touch(("part", i), pn.rect(bx, by, bw - 4.0, 60.0), Sense::click());
        if r.clicked() {
            t[i * 2] = ((p + 1) % 9) as f32;
            t[i * 2 + 1] = repeats as f32;
            changed = true;
        } else if r.secondary_clicked() {
            t[i * 2] = ((p + 8) % 9) as f32;
            t[i * 2 + 1] = repeats as f32;
            changed = true;
        }
        let ink = if p == 0 || p % 4 == 1 { rgb(0xf4eedd) } else { DARK };
        pn.text(bx + bw / 2.0 - 2.0, by + 31.0, if p == 0 { 16.0 } else { 26.0 }, Al::Mid, ink, if p == 0 { "+" } else { LETTERS[p - 1] });
        if p > 0 {
            pn.text(bx + bw / 2.0 - 2.0, by + 74.0, 11.0, Al::Mid, LAMP, &format!("x {repeats}"));
            for (k, d) in [("-", -1i32), ("+", 1)].into_iter().enumerate() {
                if pn.button(d.0, bx + 5.0 + k as f32 * (bw / 2.0 - 6.0), by + 90.0, bw / 2.0 - 9.0, 20.0, false) {
                    t[i * 2 + 1] = (repeats as i32 + d.1).clamp(1, 64) as f32;
                    changed = true;
                }
            }
            bars += repeats * steps::length(&table(pn, p - 1));
        }
    }
    if changed {
        pn.shared.set_array(SONG, t);
        pn.mem.touched = true;
    }
    let text = if used == 0 {
        "Click a box to choose a pattern. The first empty box ends the song.".to_string()
    } else {
        format!("{used} parts, {bars} steps")
    };
    pn.text(x + 16.0, y + h - 24.0, 10.5, Al::Left, pn.th.dim, &text);
}

fn make(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let which = pn.pick_of(PATTERN);
    let lane = chosen(pn);
    let left = 640.0;
    slab(pn, x, y, left, h);
    pn.title(x + 14.0, y + 18.0, 13.0, Al::Left, pn.th.ink, &format!("Beats for pattern {}", LETTERS[which]));
    let (cols, bw) = (4, (left - 24.0) / 4.0);
    for (k, b) in BEATS.iter().enumerate() {
        let (bx, by) = (x + 12.0 + (k % cols) as f32 * bw, y + 34.0 + (k / cols) as f32 * 29.0);
        let mut name = b.name.to_string();
        name[..1].make_ascii_uppercase();
        if pn.button(&name, bx, by, bw - 30.0, 25.0, false) {
            store(pn, which, tables(b.name).0);
        }
        if pn.button("B", bx + bw - 28.0, by, 22.0, 25.0, false) {
            store(pn, which, tables(b.name).1);
        }
    }
    let rx = x + left + 8.0;
    let rw = w - left - 8.0;
    slab(pn, rx, y, rw, 186.0);
    pn.title(rx + 14.0, y + 18.0, 13.0, Al::Left, pn.th.ink, "Invent one");
    let style = pn.num("style") as usize;
    let sw = (rw - 24.0) / 4.0;
    for (k, s) in STYLES.iter().enumerate() {
        if pn.button(s.0, rx + 12.0 + (k % 4) as f32 * sw, y + 34.0 + (k / 4) as f32 * 27.0, sw - 4.0, 24.0, style == k) {
            pn.set_num("style", k as f32);
        }
    }
    let busy = pn.num("busy");
    pn.text(rx + 14.0, y + 128.0, 10.5, Al::Left, pn.th.dim, "Busy");
    for k in 0..8 {
        let bx = rx + 56.0 + k as f32 * 20.0;
        let r = pn.touch(("busy", k), pn.rect(bx, y + 119.0, 18.0, 18.0), Sense::click());
        if r.clicked() {
            pn.set_num("busy", k as f32 - 3.0);
        }
        pn.fill(bx, y + 119.0, 18.0, 18.0, 0.0, if (k as f32) <= busy + 3.0 { BEAT[k / 2] } else { DARK });
    }
    let seed = pn.num("seed");
    let mut t = table(pn, which);
    let len = steps::length(&t);
    let amount = (busy + 4.0) / 8.0;
    let bw = (rw - 24.0) / 3.0;
    for (k, name) in ["Whole pattern", "Only this pad", "Change a little"].iter().enumerate() {
        if pn.button(name, rx + 12.0 + k as f32 * bw, y + 148.0, bw - 4.0, 28.0, false) {
            pn.set_num("seed", (seed + 1.0) % 65_536.0);
            let s = (seed as u32).wrapping_mul(97).wrapping_add((pn.time * 1000.0) as u32);
            match k {
                0 => (0..PADS).for_each(|p| t[p * STEPS..p * STEPS + len].copy_from_slice(&steps::invent(style, p, amount, s, len))),
                1 => t[lane * STEPS..lane * STEPS + len].copy_from_slice(&steps::invent(style, lane, amount.max(0.5) + 0.3, s | 1, len)),
                _ => steps::vary(&mut t, 0.4 + amount, s),
            }
            store(pn, which, t.clone());
        }
    }
    let y2 = y + 194.0;
    slab(pn, rx, y2, rw, h - 194.0);
    pn.title(rx + 14.0, y2 + 18.0, 13.0, Al::Left, pn.th.ink, &format!("Pad {}: {}", lane + 1, MODELS[model(pn, lane)].name));
    let own = t[LANE_LEN + lane] as usize;
    let round = if own == 0 { len } else { own };
    let used = (0..round).filter(|i| t[lane * STEPS + i] > 0.0).count();
    let turn = pn.num("turn") as i32;
    let mut hits = None;
    pn.text(rx + 14.0, y2 + 46.0, 10.5, Al::Left, pn.th.dim, &format!("{used} hits spread over {round}"));
    for (k, name) in ["Fewer", "More", "Turn left", "Turn right"].iter().enumerate() {
        if pn.button(name, rx + 12.0 + k as f32 * (rw - 24.0) / 4.0, y2 + 58.0, (rw - 24.0) / 4.0 - 4.0, 24.0, false) {
            match k {
                0 => hits = Some((used.saturating_sub(1), turn)),
                1 => hits = Some((used + 1, turn)),
                2 => hits = Some((used, turn - 1)),
                _ => hits = Some((used, turn + 1)),
            }
        }
    }
    if let Some((n, turn)) = hits {
        pn.set_num("turn", turn as f32);
        for (i, on) in steps::euclid(n, round, turn).into_iter().enumerate() {
            t[lane * STEPS + i] = if on { Step::plain(if i % 4 == 0 { 108 } else { 88 }).pack() } else { 0.0 };
        }
        store(pn, which, t.clone());
    }
    let y3 = y2 + 92.0;
    for (k, name) in
        ["Clear pad", "Clear all", "Twice as long", "Copy", "Paste", "Move left", "Move right", "Swap A and B"].iter().enumerate()
    {
        let bx = rx + 12.0 + (k % 4) as f32 * (rw - 24.0) / 4.0;
        if !pn.button(name, bx, y3 + (k / 4) as f32 * 30.0, (rw - 24.0) / 4.0 - 4.0, 26.0, false) {
            continue;
        }
        match k {
            0 => t[lane * STEPS..(lane + 1) * STEPS].fill(0.0),
            1 => t[..steps::LEN].fill(0.0),
            2 if len <= STEPS / 2 => {
                for l in 0..=ACCENTS {
                    for i in 0..len {
                        t[l * STEPS + len + i] = t[l * STEPS + i];
                    }
                }
                t[steps::LEN] = (len * 2) as f32;
            }
            3 => {
                pn.set_num("from", which as f32 + 1.0);
                continue;
            }
            4 => {
                let from = pn.num("from") as usize;
                if from == 0 {
                    continue;
                }
                t = table(pn, from - 1);
                let shifts = pn.shared.array(SHIFTS[from - 1]).unwrap_or_else(|| vec![0.0; PADS * STEPS]);
                pn.shared.set_array(SHIFTS[which], shifts);
            }
            5 => t[lane * STEPS..lane * STEPS + round].rotate_left(1),
            6 => t[lane * STEPS..lane * STEPS + round].rotate_right(1),
            7 => {
                let other = table(pn, 1);
                let first = table(pn, 0);
                store(pn, 0, other);
                store(pn, 1, first);
                continue;
            }
            _ => continue,
        }
        store(pn, which, t.clone());
    }
}

fn machine(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let boxes = [(0.0, 356.0, "Kit"), (364.0, 232.0, "Echo"), (604.0, 232.0, "Room"), (844.0, w - 844.0, "Whole machine")];
    for (bx, bw, name) in boxes {
        slab(pn, x + bx, y, bw, h);
        pn.title(x + bx + 14.0, y + 18.0, 13.0, Al::Left, pn.th.ink, name);
    }
    let r = 22.0;
    for (k, i) in [TUNE_ALL, DECAY_ALL, DRIFT, ACCENT].into_iter().enumerate() {
        named(pn, i as usize, x + 48.0 + k as f32 * 87.0, y + 62.0, r, ["Tuning", "Length", "Drift", "Accent"][k]);
    }
    pn.knob(HUMAN, x + 48.0, y + 142.0, r);
    pn.pick(FILL_EVERY, x + 96.0, y + 136.0, 96.0);
    pn.switch(SAME, x + 96.0, y + 176.0);
    pn.switch(SENDS, x + 200.0, y + 147.0);
    pn.pick(KEYS, x + 14.0, y + 218.0, 164.0);
    pn.pick(PLAYED, x + 190.0, y + 218.0, 104.0);
    let has = pn.shared.array(OTHER).is_some_and(|t| t.iter().any(|v| *v != 0.0));
    pn.slider(MORPH, x + 14.0, y + 274.0, 164.0);
    if pn.button("Keep this kit", x + 190.0, y + 264.0, 156.0, 24.0, has) {
        let all: Vec<f32> = (OWN..ALL_DEFS.len()).map(|i| pn.v(i)).collect();
        pn.shared.set_array(OTHER, all);
        pn.mem.touched = true;
    }
    pn.text(
        x + 14.0,
        y + 308.0,
        10.0,
        Al::Left,
        pn.th.dim,
        if has { "The slider goes to the kit you kept." } else { "Keep a kit, change the pads," },
    );
    if !has {
        pn.text(x + 14.0, y + 322.0, 10.0, Al::Left, pn.th.dim, "and slide between the two.");
    }
    pn.text(x + 14.0, y + 340.0, 10.0, Al::Left, pn.th.dim, "C1 to G1: patterns. G#1: fill.");

    pn.pick(ECHO_TIME, x + 380.0, y + 52.0, 200.0);
    for (k, i) in [ECHO_BACK, ECHO_TONE, ECHO_WIDE, ECHO_LEVEL].into_iter().enumerate() {
        pn.knob(i, x + 430.0 + (k % 2) as f32 * 100.0, y + 126.0 + (k / 2) as f32 * 92.0, r);
    }
    for (k, i) in [ROOM_SIZE, ROOM_DECAY, ROOM_TONE, ROOM_LEVEL].into_iter().enumerate() {
        pn.knob(i, x + 670.0 + (k % 2) as f32 * 100.0, y + 126.0 + (k / 2) as f32 * 92.0, r);
    }
    // Rings of the room, as large as it is.
    let size = pn.v(ROOM_SIZE);
    for k in 0..5 {
        let s = (20.0 + 26.0 * k as f32) * (0.5 + size);
        pn.frame(
            x + 720.0 - s.min(100.0),
            y + 56.0 - (s * 0.16).min(20.0),
            2.0 * s.min(100.0),
            2.0 * (s * 0.16).min(20.0),
            0.0,
            2.0,
            clear(pn.th.accent, 0.8 - 0.14 * k as f32),
        );
    }
    let bx = x + 844.0;
    pn.knob(DUCK, bx + 50.0, y + 62.0, r);
    pn.knob(DUCK_TIME, bx + 132.0, y + 62.0, r);
    pn.pick(DUCK_BY, bx + 186.0, y + 52.0, 128.0);
    // How far everything is held down, as a row of lamps.
    let down = pn.probe(40);
    screen(pn, bx + 14.0, y + 114.0, w - 844.0 - 28.0, 60.0);
    for k in 0..36 {
        let t = k as f32 / 36.0;
        let level = 1.0 - pn.v(DUCK) * (-t * 0.6 * 3.0 / pn.v(DUCK_TIME) * 0.5).exp().min(1.0);
        let n = (level * 13.0).round() as i32;
        for j in 0..n {
            pn.fill(
                bx + 20.0 + k as f32 * 8.0,
                y + 166.0 - j as f32 * 4.0,
                6.0,
                3.0,
                0.0,
                if down > 0.05 && ((1.0 - down) * 36.0) as i32 == k { Color32::WHITE } else { BEAT[(j / 4) as usize % 4] },
            );
        }
    }
    for (k, i) in [PRESS, HEAT, KIT_LEVEL].into_iter().enumerate() {
        pn.knob(i, bx + 66.0 + k as f32 * 102.0, y + 222.0, r + 4.0);
    }
    pn.text(bx + 14.0, y + 290.0, 10.0, Al::Left, pn.th.dim, "This pad pushes all the others");
    pn.text(bx + 14.0, y + 306.0, 10.0, Al::Left, pn.th.dim, "down, the echo and the room too.");
}

/// Writes down what was played while the machine was running.
fn taps(pn: &mut Panel) {
    let count = pn.probe(60) as i32;
    let seen = pn.num("taps") as i32 - 1;
    if seen == count {
        return;
    }
    if seen >= 0 && pn.on(WRITE) {
        let new = (count - seen).rem_euclid(4096).min(8);
        for k in 0..new {
            let bits = pn.probe(61 + (count - new + k).rem_euclid(8) as usize) as u32;
            let (p, step, micro, vel, which) = (
                (bits & 15) as usize,
                (bits >> 4 & 63) as usize,
                (bits >> 10 & 15) as i32 - 8,
                (bits >> 14 & 127) as u8,
                (bits >> 21 & 7) as usize,
            );
            let t = table(pn, which);
            let own = t[LANE_LEN + p] as usize;
            let round = if own == 0 { steps::length(&t) } else { own };
            edit(pn, which, p * STEPS + step % round, Step { micro: micro as i8, ..Step::plain(vel) }.pack());
        }
    }
    pn.set_num("taps", count as f32 + 1.0);
}

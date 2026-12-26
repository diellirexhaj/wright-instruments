//! The window of Harmonywright: a sheet of paper with the notes as wires. Every voice is a folded
//! paper bird. While it sings it flies at the height of its note and pulls a ribbon of silk behind
//! it; in silence the birds sit on the notes that the chord would give them.

use super::P::*;
use super::{PATH, STEPS, VOICES, seen, start_steps};
use crate::kit::called;
use crate::scales::{belongs, climb};
use wright_core::face::light::{Camera, P3, Scene, p3};
use wright_core::face::*;

const INKS: [Color32; VOICES] =
    [rgb(0xc8553d), rgb(0xd9962b), rgb(0x7d8f35), rgb(0x2f8f7f), rgb(0x3079a8), rgb(0x4f519c), rgb(0x8d4b90), rgb(0xcf5f80)];
const INK: Color32 = rgb(0x2b2a33);
/// Small words, dark enough for every paper here.
const DIM: Color32 = rgb(0x655f53);
/// The same for a voice that is off.
const FAINT: Color32 = rgb(0x6e685b);
const SHEET: Color32 = rgb(0xfffcf4);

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
        DIM,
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
    pn.text(x, y + r + 11.0, 11.0, Al::Mid, if near { pn.th.accent } else { DIM }, &text);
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

/// A bird folded from one sheet of paper, looking to the right. `open` spreads the wings, `beat`
/// moves them, in radians.
fn bird(s: &mut Scene, at: P3, size: f32, open: f32, beat: f32, color: Color32) {
    // Sitting it stands upright and shows its chest.
    let (up, along) = (0.10 + 0.62 * (1.0 - open)).sin_cos();
    let turn =
        |x: f32, y: f32, z: f32| at + p3(x * along - y * up, x * up + y * along, z).yaw(-0.55).pitch(0.42 - 0.17 * (1.0 - open)) * size;
    let mut tri = |a: P3, b: P3, c: P3, shade_by: f32| s.quad([a, b, c, c], shade(color, shade_by));
    let (head, chest, back) = (turn(0.86, 0.46, 0.0), turn(0.58, -0.10, 0.0), turn(0.12, 0.30, 0.0));
    let (belly, rump) = (turn(-0.10, -0.32, 0.0), turn(-0.78, 0.10, 0.0));
    for side in [-1.0, 1.0] {
        let flank = turn(0.08, 0.02, 0.24 * side);
        tri(head, chest, flank, 0.0);
        tri(head, flank, back, 0.10);
        tri(chest, belly, flank, -0.08);
        tri(flank, belly, rump, -0.04);
        tri(back, flank, rump, 0.06);
        tri(rump, turn(-1.55, 0.06 + 0.28 * open, (0.14 + 0.20 * open) * side), turn(-1.30, 0.20 * open, 0.0), 0.08 * side);
        // The wing: an arm that is as wide as the body, and a tip that follows a little later.
        let (reach, far) = (0.30 + 0.55 * open, 0.10 + 1.0 * open);
        let (a, b) = (0.30 * open - 0.5 * (1.0 - open) + beat, 0.10 * open - 0.7 * (1.0 - open) + 0.55 * beat);
        let (ey, ez) = (0.22 + reach * a.sin(), 0.14 + reach * a.cos());
        let (front, rear) = (turn(0.52, 0.20, 0.13 * side), turn(-0.50, 0.18, 0.13 * side));
        let (elbow, hollow) = (turn(0.50 - 0.35 * (1.0 - open), ey, ez * side), turn(-0.62, ey - 0.03, ez * side));
        let tip = turn(-0.30 - 0.85 * (1.0 - open), ey + far * b.sin(), (ez + far * b.cos()) * side);
        tri(front, rear, hollow, 0.02);
        tri(front, hollow, elbow, 0.12);
        tri(elbow, hollow, tip, -0.02);
    }
    // The beak looks straight ahead again.
    tri(turn(1.22, 0.26 - 0.45 * (1.0 - open), 0.0), turn(0.82, 0.20, 0.05), head, -0.25);
    if open < 0.5 {
        for x in [-0.10, 0.12] {
            let from = turn(x, -0.24, 0.05);
            s.path(&[from, p3(from.x, at.y - 0.62 * size, from.z)], 1.3, shade(color, -0.45));
        }
    }
}

/// Where a voice waits in silence: on the note it would sing if the lead sang the key.
fn waits(pn: &Panel, k: usize, base: i32) -> f32 {
    let scene = (pn.probe(seen::SCENE) as usize).min(5);
    let steps = pn.shared.array(STEPS).unwrap_or_else(start_steps).get(scene * VOICES + k).copied().unwrap_or(0.0);
    match pn.pick_of(SOURCE) {
        0 => climb(pn.pick_of(SCALE), pn.pick_of(KEY), base, steps.round() as i32) as f32,
        1 => base as f32 + steps,
        // The keys decide, and none is known yet.
        _ => base as f32,
    }
}

fn paper(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let field = pn.rect(x, y, w, h);
    light::shadow(&pn.p, field, 3.0, 9.0, 0.30);
    light::field(&pn.p, field, 3.0, 5, 5, |u, v| between(rgb(0xfffdf7), rgb(0xf1e6cf), (0.35 * u + 0.75 * v).powi(2) * 0.9));
    light::texture(&pn.p, field, 3.0, Surface::Paper, 0.35);
    light::rim(&pn.p, field, 3.0, 1.2, 0.35);

    let head = pn.probe(seen::HEAD) as usize;
    let all: Vec<f32> = (0..9 * seen::COLUMNS).map(|i| pn.probe(seen::STREAM + i)).collect();
    let at = |ago: usize, k: usize| all[9 * ((head + seen::COLUMNS * 2 - 1 - ago) % seen::COLUMNS) + k];
    let on: Vec<usize> = (0..VOICES).filter(|k| pn.on(ON_1 as usize + 7 * k)).collect();
    let key = pn.pick_of(KEY) as i32;
    let base = if key < 6 { 60 + key } else { 48 + key };
    let sit: Vec<f32> = (0..VOICES).map(|k| waits(pn, k, base)).collect();

    // The view follows what is sung, and in silence where the birds sit.
    let (mut low, mut high) = (127f32, 0f32);
    for k in 0..9 {
        for ago in 0..seen::COLUMNS - 4 {
            // What lasts only for a moment is a breath and no note.
            let (n, m) = (at(ago, k), at(ago + 3, k));
            if n > 0.0 && (n - m).abs() < 1.5 {
                (low, high) = (low.min(n), high.max(n));
            }
        }
    }
    let empty = high == 0.0;
    if empty {
        (low, high) = on.iter().fold((base as f32, base as f32), |(a, b), k| (a.min(sit[*k]), b.max(sit[*k])));
    }
    let (goal_low, goal_high) = ((low - 3.0).min((low + high) / 2.0 - 9.0), (high + 3.5).max((low + high) / 2.0 + 9.5));
    let (a, b) = (pn.smooth("low", goal_low, 0.9), pn.smooth("high", goal_high, 0.9));
    let place = |n: f32| y + h - (n - a) / (b - a) * h;
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(field.intersect(whole.clip_rect()));
    let row = h / (b - a);
    // The wires hang a little in front of the paper.
    let mut named = f32::MAX;
    for n in a.floor() as i32..=b.ceil() as i32 {
        if !belongs(pn.pick_of(SCALE), pn.pick_of(KEY), n) {
            continue;
        }
        let (home, py) = ((n - key).rem_euclid(12) == 0, place(n as f32));
        pn.line((x + 38.0, py + 3.5), (x + w, py + 3.5), 1.6, clear(rgb(0x8a6b3a), 0.10));
        pn.line((x + 38.0, py), (x + w, py), if home { 1.6 } else { 0.9 }, if home { rgb(0xc8553d) } else { rgb(0xb9ab90) });
        let next = (1..12).find(|d| (n + d - key).rem_euclid(12) == 0).unwrap_or(12) as f32;
        if py > y + 8.0 && py < y + h - 8.0 && (home || named - py > 13.0 && next * row > 13.0) {
            named = py;
            pn.text(x + 31.0, py, 11.0, Al::Right, if home { rgb(0xa53d27) } else { DIM }, &called(n as f32));
        }
    }

    let sway = pn.sway(field);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    // One unit is one point; the ribbons stay at the height of their note from every side.
    let cam = Camera::new(pn.at(cx, cy), 1.0).turn(0.10 * sway.x, 0.05 * sway.y).away(1500.0);
    let mut s = Scene::new(cam);
    (s.gloss, s.ambient) = (0.16, 0.60);
    let step = (w - 40.0) / seen::COLUMNS as f32;
    // In silence they leave room for the words on the left.
    let stagger = (if empty { 226.0 } else { 300.0 } / on.len().max(1) as f32).min(62.0);
    let front = x + w - 66.0;
    let time = pn.time as f32;
    let mut rank = 0;
    for k in 0..9 {
        let color = if k == 0 { INK } else { INKS[k - 1] };
        let flies = k == 0 || on.contains(&(k - 1));
        if !flies {
            continue;
        }
        // They follow the lead like wild geese, every other one farther away.
        let depth = if k == 0 { 60.0 } else { 40.0 - 22.0 * rank as f32 };
        let bx = pn.smooth(("bird x", k), front - stagger * rank as f32, 0.6);
        rank += 1;
        let loud = if k == 0 { 0.5 } else { pn.norm(LEVEL_1 as usize + 7 * (k - 1)) };
        let wide = if k == 0 { 7.0 } else { 9.0 + 13.0 * loud };
        let mut part: Vec<(f32, f32, f32)> = Vec::new();
        for ago in (0..seen::COLUMNS).step_by(2) {
            let n = if ago < seen::COLUMNS - 2 { at(ago, k) } else { 0.0 };
            let (px, py) = (bx - 14.0 - ago as f32 * step, place(n));
            let torn = part.last().is_some_and(|l| (l.1 - py).abs() > row * 1.8);
            if n <= 0.0 || torn || px < x + 40.0 {
                silk(pn, &mut s, &part, wide, depth, color, (cx, cy), k);
                part.clear();
            }
            if n > 0.0 && px >= x + 40.0 {
                // It turns slowly, and the turns travel with the sound.
                let turns = (head + seen::COLUMNS - ago) as f32 / seen::COLUMNS as f32 * std::f32::consts::TAU;
                part.push((px, py, (turns * 3.0 + k as f32 * 1.9).sin()));
            }
        }
        silk(pn, &mut s, &part, wide, depth, color, (cx, cy), k);

        let now = at(0, k);
        let level = if k == 0 { 0.7 } else { pn.probe(seen::LEVEL + k - 1).clamp(0.0, 1.0) };
        let sings = now > 0.0;
        let open = pn.smooth(("wings", k), sings as u8 as f32, 0.5);
        let size = if k == 0 { 33.0 } else { 27.0 + 8.0 * loud };
        // Between two words it sits down where it sang last.
        let last = (0..seen::COLUMNS - 1).map(|ago| at(ago, k)).find(|n| *n > 0.0).map(f32::round);
        let rest = last.unwrap_or(if k == 0 { base as f32 } else { sit[k - 1] });
        let note = pn.spring(("height", k), if sings { now } else { rest }, if sings { 0.16 } else { 0.7 }, 0.12);
        let by = (place(note) - (1.0 - open) * size * 0.62).clamp(y + size * 0.7, y + h - size * 0.62);
        let beat = open * (0.25 + 0.45 * level) * (time * (8.0 + 0.7 * k as f32) + k as f32 * 1.7).sin();
        light::halo(&pn.p, pn.at(bx + 9.0, by + 15.0), size * 0.42, size * 0.75, clear(rgb(0x6a4f28), 0.20));
        bird(&mut s, p3(bx - cx, cy - by, depth + 14.0), size, open, beat, if k == 0 { rgb(0x4a4957) } else { shade(color, 0.12) });
    }
    // The others sit at the edge of the sheet, still unfolded paper.
    let off = (0..VOICES).filter(|k| !on.contains(k));
    for (j, k) in off.enumerate() {
        let (bx, by) = (x + 66.0 + 42.0 * j as f32, y + h - 17.0);
        light::halo(&pn.p, pn.at(bx + 5.0, by + 5.0), 6.0, 11.0, clear(rgb(0x6a4f28), 0.20));
        bird(&mut s, p3(bx - cx, cy - by, 20.0), 17.0, 0.0, 0.0, between(rgb(0xf3ead6), INKS[k], 0.20));
    }
    s.show(&pn.p);
    if empty {
        let left = x + 56.0;
        light::haze(&pn.p, pn.rect(left, y + 20.0, 250.0, 62.0), 10.0, 14.0, clear(rgb(0xfdf9ef), 0.93));
        pn.title(left, y + 31.0, 21.0, Al::Left, INK, "Sing, and the others join in");
        let words = if pn.pick_of(SOURCE) >= 2 {
            ["Hold a chord on the keyboard:", "every key becomes a voice."]
        } else {
            ["The dark bird is you. The others", "sit on the notes of the chord."]
        };
        for (k, line) in words.into_iter().enumerate() {
            pn.text(left, y + 55.0 + 17.0 * k as f32, 13.0, Al::Left, DIM, line);
        }
    }
    pn.p = whole;
}

/// A ribbon of silk through these places, the newest first, with its shadow on the paper. The
/// third number says how it is turned at this place, -1 to 1.
#[allow(clippy::too_many_arguments)]
fn silk(pn: &Panel, s: &mut Scene, part: &[(f32, f32, f32)], wide: f32, depth: f32, color: Color32, middle: (f32, f32), k: usize) {
    let n = part.len();
    if n < 3 {
        return;
    }
    // The shadow is dark in its middle and has no edge.
    let mut shadow = egui::epaint::Mesh::default();
    for (i, p) in part.iter().enumerate() {
        let py = (part[i.saturating_sub(1)].1 + 2.0 * p.1 + part[(i + 1).min(n - 1)].1) * 0.25;
        let end = ((i.min(n - 1 - i)) as f32 / 5.0).min(1.0);
        let dark = clear(rgb(0x6a4f28), 0.26 * end);
        for (side, c) in [(-1.0, Color32::TRANSPARENT), (0.0, dark), (1.0, Color32::TRANSPARENT)] {
            shadow.colored_vertex(pn.at(p.0 + 6.0, py + 12.0 + side * wide * 1.05), c);
        }
        if i > 0 {
            let k = 3 * i as u32;
            for (a, b, c) in [(k - 3, k - 2, k), (k, k - 2, k + 1), (k - 2, k - 1, k + 1), (k + 1, k - 1, k + 2)] {
                shadow.add_triangle(a, b, c);
            }
        }
    }
    pn.p.add(egui::Shape::mesh(shadow));
    let last = part[n - 1].0;
    let reach = (part[0].0 - last).max(1.0);
    s.sheet(
        n,
        3,
        |i, j| {
            let (px, _, t) = part[i];
            // Rounded off over three places, so that it bends like cloth.
            let py = (part[i.saturating_sub(1)].1 + 2.0 * part[i].1 + part[(i + 1).min(n - 1)].1) * 0.25;
            let side = j as f32 - 1.0;
            let thin = 0.12 + 0.88 * ((i.min(n - 1 - i)) as f32 / 4.0).min(1.0);
            let half = wide * 0.5 * thin;
            let lean = 0.95 * t;
            let belly = if j == 1 { 0.30 * half } else { 0.0 };
            p3(px - middle.0, middle.1 - py + side * half * (1.0 - 0.45 * t * t), depth + side * half * lean + belly - k as f32 * 0.1)
        },
        |i, j| {
            let age = (part[0].0 - part[i].0) / reach * (reach / 560.0).min(1.0);
            clear(shade(color, [-0.10, 0.10, 0.22][j]), 0.97 - 0.62 * age * age)
        },
    );
}

/// A card that lies on the table and catches the light.
fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32, height: f32) {
    let r = pn.rect(x, y, w, h);
    light::shadow(&pn.p, r, round, height, 0.20);
    light::lit_box(&pn.p, r, round, color, 0.035);
}

/// What is set for everybody.
fn side(pn: &mut Panel) {
    let (x, w) = (696.0, 404.0);
    let group = |pn: &Panel, y: f32, h: f32, name: &str| {
        card(pn, x, y, w, h, 8.0, rgb(0xfaf4e6), 4.0);
        pn.title(x + 12.0, y + 15.0, 15.0, Al::Left, INK, name);
    };
    let paper = rgb(0xfbf7ee);
    group(pn, 50.0, 90.0, "Lead");
    dial(pn, LEAD, 806.0, 88.0, 26.0, paper, "Level");
    for (k, (p, name)) in [(LEAD_PAN, "Side"), (LEAD_TUNE, "Tuned"), (DOUBLE, "Double"), (DOUBLE_WIDE, "Its width")].into_iter().enumerate()
    {
        dial(pn, p, 876.0 + k as f32 * 62.0, 92.0, 17.0, paper, name);
    }
    group(pn, 146.0, 98.0, "People");
    pn.text(790.0, 162.0, 11.0, Al::Left, DIM, "in every voice");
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
    dial(pn, CROWD, 806.0, 288.0, 26.0, paper, "Level");
    for (k, (p, name)) in
        [(THROATS, "Throat"), (DARK, "Softer"), (HISS, "Breath"), (IN_TUNE, "In tune"), (FOLLOW, "Follow"), (GLIDE, "Glide")]
            .into_iter()
            .enumerate()
    {
        dial(pn, p, 863.0 + k as f32 * 42.5, 301.0, 14.0, paper, name);
    }
    pn.switch_named(EVEN, 966.0, 265.0, "Keep the loudness");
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
        pn.text(476.0, y + 14.0, 11.0, Al::Left, DIM, "Drag the numbers below");
    } else {
        pn.keys(20.0, y, 500.0, 30.0, 36, 96);
        pn.switch(LATCH, 536.0, y + 14.0);
        pn.slider(BEND, 618.0, y + 14.0, 64.0);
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
    pn.text(x + 19.0, y, 11.0, Al::Left, if near { pn.th.accent } else { DIM }, &text);
}

/// Everything about one voice.
fn strip(pn: &mut Panel, k: usize, x: f32, y: f32) {
    let (w, h) = (131.0, 276.0);
    let color = INKS[k];
    let at = ON_1 as usize + 7 * k;
    let on = pn.on(at);
    card(pn, x, y, w, h, 5.0, if on { SHEET } else { rgb(0xefe7d6) }, if on { 7.0 } else { 2.0 });
    if on {
        pn.fill(x + 5.0, y, w - 10.0, 3.0, 1.5, color);
    }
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
    pn.title(x + 25.0, y + 25.0, 15.0, Al::Mid, if on { Color32::WHITE } else { FAINT }, &format!("{}", k + 1));
    let note = pn.probe(seen::NOTE + k);
    let sings = on && note > 0.0 && level > 0.02;
    if pn.pick_of(SOURCE) < 2 {
        distance(pn, k, x + 48.0, y + 6.0, w - 54.0, on);
    } else {
        pn.title(x + 86.0, y + 25.0, 19.0, Al::Mid, if sings { color } else { FAINT }, &if sings { called(note) } else { "-".into() });
    }
    let base = if on { rgb(0xfbf7ee) } else { rgb(0xf0e9da) };
    let cells = [(1, "Level"), (2, "Side"), (3, "Throat"), (4, "Late"), (5, "Detune"), (6, "Vibrato")];
    for (j, (p, name)) in cells.into_iter().enumerate() {
        let (cx, cy) = (x + 34.0 + (j % 2) as f32 * 63.0, y + 78.0 + (j / 2) as f32 * 68.0);
        let (_, near) = pn.bare_knob(Knob::Sketch, base, at + p, cx, cy, if p == 1 { 23.0 } else { 17.0 });
        let text = if near { pn.defs[at + p].text(pn.v(at + p), pn.defs) } else { name.to_owned() };
        pn.text(
            cx,
            cy + if p == 1 { 35.0 } else { 29.0 },
            11.0,
            Al::Mid,
            if near {
                shade(color, -0.42)
            } else if on {
                DIM
            } else {
                FAINT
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
    pn.title(x + w / 2.0, y + 15.0, 20.0, Al::Mid, if on { INK } else { FAINT }, &text);
    let under = if fixed { "semitones".to_owned() } else { name_of(new as i32) };
    pn.text(x + w / 2.0, y + 32.0, 11.0, Al::Mid, if on { DIM } else { FAINT }, &under);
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

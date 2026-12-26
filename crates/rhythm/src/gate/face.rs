//! The face of Gatewright: a poster in the Swiss manner. White paper, black lines, one red.
//! Everything stands on a grid of twelve columns, and there is no decoration.

use super::P::*;
use super::*;
use crate::curve::LIBRARY;
use crate::editor::{self, Look};
use wright_core::face::light::{Camera, Scene, Shape, Stroke, p3};

const BLACK: Color32 = rgb(0x111111);
const RED: Color32 = rgb(0xe30613);
const GREY: Color32 = rgb(0x6b6b6b);
const PALE: Color32 = rgb(0xf0f0ee);
const MID: Color32 = rgb(0xc9c9c6);

/// Left edge of the second and third column of four.
const B: f32 = 418.0;
const C: f32 = 812.0;
const W: f32 = 364.0;

pub fn draw(pn: &mut Panel) {
    pn.fill(0.0, 0.0, 1200.0, 720.0, 0.0, Color32::WHITE);
    gate(pn, 24.0, 18.0, 758.0);
    drums(pn, C, 18.0, W);
    noise_box(pn, 24.0, 398.0, W);
    steps(pn, B, 398.0, W);
    tremolo(pn, C, 398.0, W);
}

/// A word that can be chosen.
fn word(pn: &mut Panel, name: &str, x: f32, y: f32, w: f32, lit: bool) -> bool {
    let r = pn.touch(("word", name, x as i32, y as i32), pn.rect(x, y - 10.0, w, 20.0), Sense::click());
    pn.text(
        x,
        y,
        12.5,
        Al::Left,
        if lit {
            BLACK
        } else if r.hovered() {
            RED
        } else {
            GREY
        },
        name,
    );
    if lit {
        pn.fill(x, y + 9.0, w - 14.0, 2.0, 0.0, RED);
    }
    r.clicked()
}

/// The black line, the name and the square that switches a part on.
fn head(pn: &mut Panel, p: P, name: &str, x: f32, y: f32, w: f32) -> bool {
    pn.fill(x, y, w, 4.0, 0.0, BLACK);
    let on = pn.on(p);
    let r = pn.touch(("head", name), pn.rect(x, y + 8.0, 170.0, 28.0), Sense::click());
    if r.clicked() {
        pn.set_norm(p as usize, !on as u8 as f32);
    }
    let c = if on {
        RED
    } else if r.hovered() {
        GREY
    } else {
        MID
    };
    if on {
        pn.fill(x, y + 12.0, 20.0, 20.0, 0.0, c);
    } else {
        pn.frame(x + 1.0, y + 13.0, 18.0, 18.0, 0.0, 2.0, c);
    }
    pn.title(x + 29.0, y + 22.0, 25.0, Al::Left, if on { BLACK } else { GREY }, name);
    on
}

fn small(pn: &Panel, x: f32, y: f32, al: Al, text: &str) {
    pn.text(x, y, 10.5, al, GREY, text);
}

fn knobs(pn: &mut Panel, all: &[P], x: f32, y: f32, r: f32, step: f32, on: bool) {
    for (k, p) in all.iter().enumerate() {
        pn.knob_as(Knob::Dot, if on { BLACK } else { rgb(0x8d8d8a) }, *p, x + step * k as f32, y, r);
    }
}

const LOW: f32 = -80.0;

/// Height of the skyline at 0 dB, and the depth of its rows, in units of the scene.
const TALL: f32 = 2.75;
const HALF: f32 = 4.05;
/// So many columns of the display are one block. It divides their number.
const BLOCK: usize = 6;

/// The last seconds as a row of blocks on white paper: black is what got through, grey behind it
/// what came in. The threshold is a sheet of red glass that lies in them, and it can be pulled.
fn skyline(pn: &mut Panel, px: f32, py: f32, pw: f32, ph: f32, on: bool, mode: usize) {
    let field = pn.rect(px, py, pw, ph);
    let up = |db: f32| TALL * ((db - LOW) / -LOW).clamp(0.0, 1.06);
    let sway = pn.sway(field);
    let middle = pn.at(px + pw / 2.0, py + ph - 27.0);
    let scale = field.width() / (2.0 * HALF + 0.35);
    let cam = Camera::new(middle, scale).turn(0.035 * sway.x, 0.21 - 0.05 * sway.y).away(24.0);
    let (front, back) = (1.0, -1.0);

    let r = pn.touch("gate level", field, Sense::click_and_drag());
    if (r.dragged() || r.clicked())
        && let Some(at) = r.interact_pointer_pos()
    {
        // The level whose front edge lies under the mouse.
        let (mut low, mut high) = (LOW, 0.0);
        for _ in 0..12 {
            let mid = 0.5 * (low + high);
            if cam.see(p3(0.0, up(mid), front)).0.y > at.y { low = mid } else { high = mid }
        }
        pn.set(THR, (0.5 * (low + high)).round());
    }
    let thr = pn.v(THR);
    let paint = pn.p.with_clip_rect(field.intersect(pn.p.clip_rect()));
    light::field(&paint, field, 0.0, 1, 6, |_, v| between(rgb(0xe4e4e1), rgb(0xfafaf8), (v * 1.5).min(1.0)));

    // Lines of the levels on the wall behind.
    let mut wall = Scene::new(cam);
    for db in [-60.0f32, -40.0, -20.0, 0.0] {
        wall.path(&[p3(-HALF, up(db), back), p3(HALF, up(db), back)], 1.0, Color32::WHITE);
    }
    wall.show(&paint);

    let newest = pn.probe(SHOW_COLUMN) as usize % COLUMNS;
    let step = 2.0 * HALF / COLUMNS as f32;
    let scene = || {
        let mut s = Scene::new(cam);
        (s.gloss, s.ambient) = (0.12, 0.46);
        s
    };
    let (mut came, mut went) = (scene(), scene());
    came.shadow(p3(0.0, 0.0, 0.0), 2.0 * HALF + 0.8, 2.6, 0.30);
    let mut k = 0;
    while k < COLUMNS {
        let first = (newest + 1 + k) % COLUMNS;
        let many = (BLOCK - first % BLOCK).min(COLUMNS - k);
        let (mut level, mut after) = (LOW, LOW);
        for at in (first..first + many).map(|at| at % COLUMNS) {
            let (l, gain) = (pn.probe(SHOW_IN + at), pn.probe(SHOW_CUT + at));
            // Zero is a place that nothing was written to yet.
            if l > LOW && l < 6.0 && l != 0.0 {
                level = level.max(l);
                after = after.max(l + if on { gain } else { 0.0 });
            }
        }
        let (x0, x1) = (-HALF + step * k as f32 + 0.02, -HALF + step * (k + many) as f32 - 0.02);
        // Without sound there are flat stones.
        let stone = 0.09;
        came.block(p3(x0, 0.0, -0.85), p3(x1, up(level).max(stone), -0.12), if level > LOW { rgb(0xb4b4b0) } else { rgb(0xf4f4f2) });
        went.block(p3(x0, 0.0, 0.12), p3(x1, up(after).max(stone), 0.85), if after > LOW { rgb(0x262626) } else { Color32::WHITE });
        k += many;
    }
    came.show(&paint);
    let sheet = |z0: f32, z1: f32, db: f32, strength: f32| {
        let (y, c) = (up(db), clear(RED, strength));
        let mut s = Scene::new(cam);
        s.plain([p3(-HALF - 0.05, y, z0), p3(HALF + 0.05, y, z0), p3(HALF + 0.05, y, z1), p3(-HALF - 0.05, y, z1)], [c; 4]);
        s.show(&paint);
    };
    sheet(back, 0.12, thr, 0.42);
    went.show(&paint);
    sheet(0.85, front, thr, 0.62);
    let edge = |z: f32, db: f32| [cam.see(p3(-HALF - 0.05, up(db), z)).0, cam.see(p3(HALF + 0.05, up(db), z)).0];
    paint.line_segment(edge(front, thr), Stroke::new(2.0, RED));
    if mode == 0 || pn.v(HYST) > 0.0 {
        paint.extend(Shape::dashed_line(&edge(front, thr - pn.v(HYST)), Stroke::new(1.0, RED), 4.0, 4.0));
    }
    let open = pn.probe(SHOW_OPEN) > 0.5;
    let grip = edge(front, thr)[1] - pn.origin;
    let (gx, gy) = (grip.x.min(px + pw) - 14.0, grip.y - 7.0);
    pn.fill(gx, gy, 14.0, 14.0, 0.0, if open { RED } else { Color32::WHITE });
    pn.frame(gx, gy, 14.0, 14.0, 0.0, 2.0, RED);
    for db in [-60.0f32, -40.0, -20.0] {
        // They belong to the front edge, where the threshold is read.
        let at = cam.see(p3(-HALF, up(db), front)).0 - pn.origin;
        pn.fill(px, at.y, 4.0, 1.0, 0.0, GREY);
        small(pn, px + 7.0, at.y, Al::Left, &format!("{db:.0}"));
    }
}

fn gate(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let on = head(pn, G_ON, "Gate", x, y, w);
    let mode = pn.pick_of(MODE);
    for (k, name) in MODES.iter().enumerate() {
        if word(pn, name, x + 150.0 + 84.0 * k as f32, y + 22.0, [44.0, 60.0, 70.0][k], k == mode) {
            pn.set(MODE, k as f32);
        }
    }
    let live = is_live(&pn.shared.array(LIVE).unwrap_or_default());
    small(pn, x + 412.0, y + 22.0, Al::Left, "Delay");
    for (k, (name, wx, ww)) in [("10 ms", 448.0, 50.0), ("None", 500.0, 44.0)].into_iter().enumerate() {
        if word(pn, name, x + wx, y + 22.0, ww, (k == 1) == live) {
            pn.shared.set_array(LIVE, vec![k as f32]);
        }
    }
    // The threshold as a number that can be read from the other side of the room.
    let thr = pn.v(THR);
    pn.title(x + w, y + 26.0, 30.0, Al::Right, RED, &format!("{thr:.1}"));
    small(pn, x + w - 96.0, y + 30.0, Al::Right, "threshold, dB");

    let (px, py, pw, ph) = (x, y + 48.0, 480.0, 196.0);
    skyline(pn, px, py, pw, ph, on, mode);
    let close = thr - pn.v(HYST);

    // What comes out for what goes in.
    let (qx, qs) = (px + pw + 16.0, ph);
    pn.fill(qx, py, qs, qs, 0.0, PALE);
    let to =
        |i: f32, o: f32| (qx + qs * ((i - LOW) / (6.0 - LOW)).clamp(0.0, 1.0), py + qs * (1.0 - ((o - LOW) / (6.0 - LOW)).clamp(0.0, 1.0)));
    pn.line(to(LOW, LOW), to(6.0, 6.0), 1.0, MID);
    let (ratio, range, knee) = (pn.v(RATIO), pn.v(RANGE), pn.v(KNEE));
    let draw_way = |t: f32, c: Color32, width: f32| {
        let way: Vec<_> = (0..=172).map(|k| LOW + 0.5 * k as f32).map(|i| to(i, i + curve_of(mode, i, t, ratio, range, knee))).collect();
        pn.path(&way, width, c);
    };
    draw_way(close, clear(RED, 0.45), 1.2);
    draw_way(thr, if on { BLACK } else { GREY }, 2.6);
    let level = pn.probe(SHOW_LEVEL);
    if level > LOW {
        let at = to(level, level + pn.probe(SHOW_GAIN));
        pn.fill(at.0 - 5.0, at.1 - 5.0, 10.0, 10.0, 0.0, RED);
    }
    small(pn, qx + qs - 5.0, py + qs - 9.0, Al::Right, "in");
    small(pn, qx + 5.0, py + 10.0, Al::Left, "out");

    // How much is taken away right now.
    let mx = qx + qs + 16.0;
    let mw = x + w - mx;
    pn.fill(mx, py, mw, ph, 0.0, PALE);
    let g = pn.probe(SHOW_GAIN);
    let much = (g.abs() / 60.0).clamp(0.0, 1.0) * ph;
    if g < 0.0 {
        pn.fill(mx, py, mw, much, 0.0, RED);
    } else {
        pn.fill(mx, py + ph - much, mw, much, 0.0, BLACK);
    }
    // White on the bar, grey beside it.
    let under = g != 0.0 && (g > 0.0 || much > ph - 16.0);
    pn.text(mx + mw / 2.0, py + ph - 9.0, 10.5, Al::Mid, if under { Color32::WHITE } else { GREY }, "gain");

    knobs(pn, &[THR, HYST, RATIO, RANGE, KNEE, ATTACK, HOLD, RELEASE], x + 36.0, y + 277.0, 19.0, 85.5, on);
    let lx = x + 36.0 + 85.5 * 8.0;
    if live {
        // Nothing can be looked at before it is there.
        pn.ring(lx, y + 277.0, 18.0, 2.0, MID);
        pn.text(lx, y + 277.0, 15.0, Al::Mid, GREY, "0");
        pn.text(lx, y + 308.0, 11.0, Al::Mid, MID, "Look ahead");
    } else {
        knobs(pn, &[AHEAD], lx, y + 277.0, 19.0, 85.5, on);
    }
    pn.pick(BY, x, y + 340.0, 114.0);
    pn.pick(KEY_FROM, x + 124.0, y + 340.0, 96.0);
    pn.pick(PART, x + 230.0, y + 340.0, 80.0);
    for (k, p) in [KEY_LOW, KEY_HIGH, LEVEL, MIX].into_iter().enumerate() {
        pn.slider(p, x + 326.0 + 110.0 * k as f32, y + 338.0, 102.0);
    }
}

/// Every stroke is a dot: dark ones on the left, bright ones on the right, loud ones on top.
fn drums(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let on = head(pn, D_ON, "Drums", x, y, w);
    // Six milliseconds have to be heard before a stroke is known.
    let live = on && is_live(&pn.shared.array(LIVE).unwrap_or_default());
    let hint = if live { "without delay it opens 6 ms after the stroke" } else { "only strokes in the frame open the gate" };
    small(pn, x + w, y + 25.0, Al::Right, hint);
    let (py, ph) = (y + 48.0, 196.0);
    pn.fill(x, py, w, ph, 0.0, PALE);
    for k in 1..3 {
        pn.fill(x + w * k as f32 / 3.0, py, 1.0, ph, 0.0, Color32::WHITE);
    }
    let edges = [D_LEFT, D_RIGHT, D_LOW, D_HIGH];
    let v = edges.map(|p| pn.v(p));
    let (l, r) = (x + w * v[0].min(v[1]), x + w * v[1].max(v[0]));
    let (t, b) = (py + ph * (1.0 - v[3].max(v[2])), py + ph * (1.0 - v[2].min(v[3])));
    pn.fill(l, t, r - l, b - t, 0.0, clear(RED, if on { 0.1 } else { 0.03 }));
    pn.frame(l, t, r - l, b - t, 0.0, 2.0, if on { RED } else { MID });
    small(pn, x + 5.0, py + ph - 9.0, Al::Left, "dark, kick");
    small(pn, x + w / 2.0, py + ph - 9.0, Al::Mid, "snare");
    small(pn, x + w - 5.0, py + ph - 9.0, Al::Right, "bright, hats");
    small(pn, x + 5.0, py + 10.0, Al::Left, "loud");

    let count = pn.probe(SHOW_HITS) as usize;
    for k in 0..HITS.min(count) {
        let at = SHOW_HIT + 2 * ((count - 1 - k) % HITS);
        let (hx, hy) = (pn.probe(at), pn.probe(at + 1));
        let good = hx >= v[0] && hx <= v[1] && hy >= v[2] && hy <= v[3];
        let s = if k == 0 { 11.0 } else { 7.0 };
        let c = if good && on { RED } else { BLACK };
        pn.circle(x + w * hx, py + ph * (1.0 - hy), s / 2.0, clear(c, 1.0 - 0.75 * k as f32 / HITS as f32));
    }

    // The frame can be moved as a whole or by its edges.
    let ground = pn.touch("drum map", pn.rect(x, py, w, ph), Sense::click_and_drag());
    if ground.drag_started()
        && let Some(at) = pn.ui.input(|i| i.pointer.press_origin())
    {
        let q = at - pn.origin;
        let near = |a: f32, b: f32| (a - b).abs() < 8.0;
        let side = if near(q.x, l) {
            1.0
        } else if near(q.x, r) {
            2.0
        } else {
            0.0
        };
        let high = if near(q.y, b) {
            1.0
        } else if near(q.y, t) {
            2.0
        } else {
            0.0
        };
        pn.set_num("drum edge x", side);
        pn.set_num("drum edge y", high);
    }
    if ground.dragged() {
        let d = ground.drag_delta();
        let (dx, dy) = (d.x / w, -d.y / ph);
        let (ex, ey) = (pn.num("drum edge x"), pn.num("drum edge y"));
        let all = ex == 0.0 && ey == 0.0;
        let move_by = |pn: &mut Panel, p: P, by: f32| {
            let n = (pn.v(p) + by).clamp(0.0, 1.0);
            pn.set(p, n);
        };
        if all {
            let dx = dx.clamp(-v[0], 1.0 - v[1]);
            let dy = dy.clamp(-v[2], 1.0 - v[3]);
            for (p, by) in edges.into_iter().zip([dx, dx, dy, dy]) {
                move_by(pn, p, by);
            }
        } else {
            if ex > 0.0 {
                move_by(pn, if ex == 1.0 { D_LEFT } else { D_RIGHT }, dx);
            }
            if ey > 0.0 {
                move_by(pn, if ey == 1.0 { D_LOW } else { D_HIGH }, dy);
            }
        }
    }
    let by = y + 268.0;
    for (k, (name, w, area)) in [
        ("Kick", 44.0, [0.0, 0.32, 0.3, 1.0]),
        ("Snare", 50.0, [0.32, 0.72, 0.3, 1.0]),
        ("Hats", 46.0, [0.72, 1.0, 0.1, 1.0]),
        ("Loud ones", 78.0, [0.0, 1.0, 0.72, 1.0]),
        ("Soft ones", 78.0, [0.0, 1.0, 0.0, 0.72]),
    ]
    .into_iter()
    .enumerate()
    {
        let lit = v.iter().zip(area).all(|(a, b)| (a - b).abs() < 0.01);
        if word(pn, name, x + [0.0, 58.0, 122.0, 182.0, 272.0][k], by, w, lit) {
            for (p, a) in edges.into_iter().zip(area) {
                pn.set(p, a);
            }
        }
    }
    pn.fill(x, y + 292.0, w, 1.0, 0.0, BLACK);
    small(pn, x, y + 308.0, Al::Left, "Listen to");
    let now = pn.pick_of(LISTEN);
    for (k, name) in LISTENS.iter().enumerate() {
        if word(pn, name, x + [0.0, 74.0, 226.0][k], y + 328.0, [58.0, 138.0, 98.0][k], k == now) {
            pn.set(LISTEN, k as f32);
        }
    }
}

fn noise_box(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let on = head(pn, N_ON, "Noise", x, y, w);
    let learning = pn.on(LEARN);
    let spacing = pn.probe(SHOW_SPACING);
    // What was heard is kept as long as the button is lit, then it is the profile.
    if learning && spacing > 0.0 && pn.probe(SHOW_FRAMES) > 3.0 {
        let mut table = vec![spacing];
        table.extend((0..BINS).map(|k| pn.probe(SHOW_LEARNED + k)));
        pn.set_num("noise heard", 1.0);
        if pn.time as f32 - pn.num("noise saved") > 0.25 {
            pn.shared.set_array(NOISE, table);
            pn.mem.touched = true;
            let now = pn.time as f32;
            pn.set_num("noise saved", now);
        }
    }
    let known = pn.shared.array(NOISE).is_some_and(|t| t[0] > 0.0);
    let r = pn.touch("learn", pn.rect(x + w - 104.0, y + 11.0, 104.0, 23.0), Sense::click());
    pn.fill(
        x + w - 104.0,
        y + 11.0,
        104.0,
        23.0,
        0.0,
        if learning {
            RED
        } else if r.hovered() {
            GREY
        } else {
            BLACK
        },
    );
    pn.text(x + w - 52.0, y + 22.5, 12.0, Al::Mid, Color32::WHITE, if learning { "Listening. Stop" } else { "Learn noise" });
    if r.clicked() {
        pn.set_norm(LEARN as usize, !learning as u8 as f32);
        if !learning {
            // From now on the learned noise is used.
            pn.set_norm(N_FOLLOW as usize, 0.0);
            pn.set_norm(N_ON as usize, 1.0);
        }
    }
    r.on_hover_text("Play a part with nothing but noise, press here, and press again after a second or two");

    let (py, ph) = (y + 48.0, 118.0);
    pn.fill(x, py, w, ph, 0.0, PALE);
    let place = |db: f32| py + ph * (1.0 - ((db + 110.0) / 110.0).clamp(0.0, 1.0));
    let at = |k: usize| x + w * k as f32 / (POINTS as f32 - 1.0);
    for f in [100.0f32, 1000.0, 10_000.0] {
        let fx = x + w * Panel::freq_place(f);
        pn.fill(fx, py, 1.0, ph, 0.0, Color32::WHITE);
        small(
            pn,
            fx + 4.0,
            py + ph - 8.0,
            Al::Left,
            if f < 1000.0 {
                "100"
            } else if f < 5000.0 {
                "1k"
            } else {
                "10k"
            },
        );
    }
    if spacing > 0.0 && (on || learning) {
        for k in 0..POINTS - 1 {
            let (level, less) = (pn.probe(SHOW_SPECTRUM + k), pn.probe(SHOW_LESS + k));
            let cw = at(k + 1) - at(k);
            pn.fill(at(k), place(level), cw, py + ph - place(level), 0.0, MID);
            if on {
                let left = place(level + less);
                pn.fill(at(k), left, cw, py + ph - left, 0.0, BLACK);
            }
        }
        let way: Vec<_> = (0..POINTS).map(|k| (at(k), place(pn.probe(SHOW_NOISE + k)))).collect();
        if learning || known || pn.on(N_FOLLOW) {
            pn.path(&way, 2.0, RED);
        }
    }
    let own = pn.on(N_FOLLOW);
    if word(pn, "Finds it by itself", x, y + 184.0, 124.0, own) {
        pn.set_norm(N_FOLLOW as usize, 1.0);
    }
    if word(pn, "Uses the learned one", x + 136.0, y + 184.0, 146.0, !own) {
        pn.set_norm(N_FOLLOW as usize, 0.0);
    }
    if !own && !known {
        pn.text(x + w, y + 184.0, 10.5, Al::Right, RED, "none yet");
    }
    knobs(pn, &[N_AMOUNT, N_OVER, N_SOFT], x + 36.0, y + 232.0, 19.0, 78.0, on);
    pn.pick(HUM, x + 262.0, y + 222.0, 102.0);
    pn.slider(HUM_N, x + 262.0, y + 268.0, 102.0);
}

/// Ready rhythms: level of each step, `-` holds the step before.
pub const RHYTHMS: [&str; 10] = [
    "9999999999999999",
    ".9.9.9.9.9.9.9.9",
    "9.99.99.9.99.99.",
    "9--9--9-9--9--9-",
    "9-.99-.99-.999.9",
    "9.5.9.5.9.5.9.59",
    "9---..9-9---..99",
    "9.9.99.9.9.99.99",
    "9531953195319531",
    "1359135913591359",
];

/// Levels and lengths of a rhythm.
pub fn rhythm(row: &str, len: f32) -> (Vec<f32>, Vec<f32>) {
    let (mut levels, mut lengths) = (vec![0.0; STEPS], vec![len; STEPS]);
    let row = row.as_bytes();
    for k in 0..STEPS {
        match row[k % row.len()] {
            b'-' if k > 0 => {
                levels[k] = levels[k - 1];
                lengths[k - 1] = 1.0;
            }
            c @ b'0'..=b'9' => levels[k] = (c - b'0') as f32 / 9.0,
            _ => {}
        }
    }
    (levels, lengths)
}

fn steps(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let on = head(pn, S_ON, "Steps", x, y, w);
    let n = (pn.v(S_COUNT) as usize).clamp(2, STEPS);
    let now = pn.probe(SHOW_STEP) as usize;
    let sw = w / n as f32;
    let ink = if on { BLACK } else { GREY };
    for (name, table, top, h, range, start) in [
        ("level", LEVELS, 48.0, 58.0, (0.0f32, 1.0f32), 1.0f32),
        ("length", LENGTH, 109.0, 18.0, (0.0, 1.0), 0.5),
        ("chord", CHORDS, 130.0, 24.0, (-12.0, 12.0), 0.0),
    ] {
        for k in 0..n {
            let c = if k % 4 == 0 { rgb(0xe4e4e1) } else { PALE };
            pn.fill(x + sw * k as f32, y + top, sw - 1.0, h, 0.0, c);
        }
        if on && now < n {
            pn.fill(x + sw * now as f32, y + top, sw - 1.0, h, 0.0, clear(RED, 0.3));
        }
        // All 32 steps are kept, also when fewer are heard.
        if pn.shared.array(table).is_none_or(|t| t.len() < STEPS) {
            let mut all = pn.shared.array(table).unwrap_or_default();
            all.resize(STEPS, start);
            pn.shared.set_array(table, all);
        }
        let under = pn.bars(table, x, y + top, w, h, n, range, start, if name == "chord" { RED } else { ink });
        if let Some(k) = under {
            let v = pn.shared.array(table).map_or(start, |t| t[k]);
            let text = if name == "chord" { format!("{:+.0} semitones", v.round()) } else { format!("{:.0} %", v * 100.0) };
            small(pn, x + w, y + 25.0, Al::Right, &format!("{name} of step {}: {text}", k + 1));
        }
    }
    // Ready rhythms, drawn as they are.
    let tw = w / RHYTHMS.len() as f32;
    for (k, row) in RHYTHMS.iter().enumerate() {
        let tx = x + tw * k as f32;
        let r = pn.touch(("rhythm", k), pn.rect(tx, y + 160.0, tw - 4.0, 22.0), Sense::click());
        pn.fill(tx, y + 160.0, tw - 4.0, 22.0, 0.0, if r.hovered() { MID } else { PALE });
        let (levels, lengths) = rhythm(row, 0.5);
        let bw = (tw - 8.0) / 16.0;
        for i in 0..16 {
            let h = 16.0 * levels[i];
            pn.fill(tx + 2.0 + bw * i as f32, y + 179.0 - h, bw * lengths[i].max(0.6), h, 0.0, BLACK);
        }
        if r.clicked() {
            pn.shared.set_array(LEVELS, levels);
            pn.shared.set_array(LENGTH, lengths);
            pn.mem.touched = true;
        }
    }
    pn.pick(S_UNIT, x, y + 208.0, 78.0);
    pn.slider(S_COUNT, x + 92.0, y + 206.0, 66.0);
    knobs(pn, &[S_DEPTH, S_SOFT, S_SWING, S_SIDES], x + 192.0, y + 208.0, 12.0, 51.0, on);
    pn.fill(x, y + 242.0, w, 1.0, 0.0, BLACK);
    let ch = pn.on(C_ON);
    let r = pn.touch("chord on", pn.rect(x, y + 250.0, 80.0, 18.0), Sense::click());
    if r.clicked() {
        pn.set_norm(C_ON as usize, !ch as u8 as f32);
    }
    if ch {
        pn.fill(x, y + 252.0, 13.0, 13.0, 0.0, RED);
    } else {
        pn.frame(x + 1.0, y + 253.0, 11.0, 11.0, 0.0, 1.5, if r.hovered() { GREY } else { MID });
    }
    pn.title(x + 19.0, y + 259.0, 15.0, Al::Left, if ch { BLACK } else { GREY }, "Chord");
    pn.pick_bare(C_KIND, x, y + 274.0, 104.0);
    knobs(pn, &[C_ROOT, C_RING, C_TONE, C_MIX], x + 150.0, y + 268.0, 13.0, 63.0, ch);
}

fn tremolo(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let on = head(pn, T_ON, "Tremolo", x, y, w);
    let kind = pn.pick_of(T_KIND);
    for (k, name) in TREMS.iter().enumerate() {
        if word(pn, name, x + [0.0, 86.0, 186.0][k], y + 56.0, [74.0, 86.0, 132.0][k], k == kind) {
            pn.set(T_KIND, k as f32);
        }
    }
    let (py, ph) = (y + 74.0, 92.0);
    pn.fill(x, py, w, ph, 0.0, PALE);
    for k in 1..4 {
        pn.fill(x + 8.0 + (w - 16.0) * k as f32 / 4.0, py, 1.0, ph, 0.0, Color32::WHITE);
    }
    let look = Look {
        line: if on { BLACK } else { GREY },
        fill: clear(BLACK, 0.07),
        point: RED,
        ink: Color32::WHITE,
        width: 2.6,
        square: true,
        grid: 16,
        pencil: false,
    };
    editor::edit(pn, SHAPE, &shape_first, x + 8.0, py + 8.0, w - 16.0, ph - 16.0, &look);
    if on {
        let t = pn.probe(SHOW_PHASE);
        let late = (t + 0.5 * pn.v(T_APART)).fract();
        for (t, k, c) in [(late, 1, clear(RED, 0.4)), (t, 0, RED)] {
            let (cx, cy) = (x + 8.0 + (w - 16.0) * t, py + 8.0 + (ph - 16.0) * (1.0 - pn.probe(SHOW_SIDES + k)));
            pn.fill(cx - 0.75, py, 1.5, ph, 0.0, c);
            pn.circle(cx, cy, 4.5, c);
        }
    }
    let ready = ["Sine", "Triangle", "Half", "Saw down", "Saw up", "Tilted", "Four", "Two plucks", "Rise", "Fall"];
    let found: Vec<_> = LIBRARY
        .iter()
        .filter(|r| r.bank == "Waves")
        .chain(LIBRARY.iter().filter(|r| ready.contains(&r.name) && r.bank != "Waves"))
        .take(12)
        .collect();
    let tw = w / found.len() as f32;
    for (k, r) in found.iter().enumerate() {
        let tx = x + tw * k as f32;
        let touch = pn.touch(("shape", k), pn.rect(tx, y + 172.0, tw - 4.0, 20.0), Sense::click());
        pn.fill(tx, y + 172.0, tw - 4.0, 20.0, 0.0, if touch.hovered() { MID } else { PALE });
        let points = (r.make)();
        editor::show(pn, &points, tx + 3.0, y + 175.0, tw - 10.0, 14.0, 1.3, BLACK, Color32::TRANSPARENT);
        if touch.clicked() {
            editor::save(pn, SHAPE, &points);
        }
        touch.on_hover_text(r.name);
    }
    pn.pick(T_LEN, x, y + 222.0, 92.0);
    if pn.pick_of(T_LEN) == 0 {
        pn.slider(T_HZ, x + 108.0, y + 220.0, 118.0);
    } else {
        small(pn, x + 108.0, y + 224.0, Al::Left, "in time with the song");
    }
    if kind == 2 {
        pn.slider(T_SPLIT, x + 246.0, y + 220.0, 118.0);
    }
    knobs(pn, &[T_DEPTH, T_APART, T_ROUND, T_LEVEL, T_SPEED], x + 30.0, y + 268.0, 15.0, 73.0, on);
}

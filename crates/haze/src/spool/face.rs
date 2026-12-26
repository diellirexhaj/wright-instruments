//! The face of Spoolwright: the white cabinet with its lid open. In the warm light of a lamp hang
//! thirty-five strips of tape, each above its key. Whoever plays sees them run over the axle and
//! disappear into their boxes, sees the end coming, and sees the spring pull them back.

use super::P::*;
use super::*;
use egui::{Shape, Stroke};
use wright_core::face::draw::{across, corners, down, glow};

const W: f32 = 1200.0;
/// The inside of the cabinet.
const X: f32 = 26.0;
const TOP: f32 = 22.0;
const WIDE: f32 = W - 2.0 * X;
/// Where tapes begin, heads touch, the axle turns, and boxes begin and end.
const HANG: f32 = 84.0;
const HEADS: f32 = 178.0;
const AXIS: f32 = 224.0;
const BOXES: f32 = 252.0;
const FLOOR: f32 = 300.0;
const KEYS_Y: f32 = 308.0;
const KEYS_H: f32 = 92.0;
const TAPES: usize = (HIGH_KEY - LOW_KEY) as usize + 1;
const TAPE: Color32 = rgb(0x5a3320);
const BRASS: Color32 = rgb(0xd8b063);
const CREAM: Color32 = rgb(0xf3e9d2);
const RED: Color32 = rgb(0xc2452d);

pub fn draw(pn: &mut Panel) {
    cabinet(pn);
    inside(pn);
    labels(pn);
    keyboard(pn);
    motor(pn, X, 414.0, 640.0, 158.0);
    keys(pn, 678.0, 414.0, 496.0, 158.0);
    tape(pn, X, 584.0, 332.0, 158.0);
    age(pn, 370.0, 584.0, 452.0, 158.0);
    out(pn, 834.0, 584.0, 340.0, 158.0);
}

fn cabinet(pn: &Panel) {
    // Lacquer: light from above, softly mirrored.
    down(&pn.p, pn.rect(0.0, 0.0, W, 404.0), rgb(0xfbf8f1), rgb(0xe6dfd0));
    down(&pn.p, pn.rect(0.0, 404.0, W, 356.0), rgb(0xf2ede1), rgb(0xd9d1bf));
    corners(&pn.p, pn.rect(0.0, 0.0, 500.0, 760.0), [clear(Color32::WHITE, 0.55), clear(Color32::WHITE, 0.0), clear(Color32::WHITE, 0.0), clear(Color32::WHITE, 0.0)]);
    pn.line((0.0, 405.0), (W, 405.0), 1.0, clear(rgb(0x9a8f7a), 0.55));
    pn.line((0.0, 406.2), (W, 406.2), 1.0, clear(Color32::WHITE, 0.9));
}

fn lane(k: usize) -> f32 {
    X + 14.0 + (WIDE - 28.0) * (k as f32 + 0.5) / TAPES as f32
}

fn inside(pn: &mut Panel) {
    // The cut in the cabinet.
    pn.fill(X - 5.0, TOP - 5.0, WIDE + 10.0, FLOOR - TOP + 10.0, 9.0, rgb(0xb9ae98));
    pn.fill(X - 3.0, TOP - 2.0, WIDE + 6.0, FLOOR - TOP + 7.0, 8.0, rgb(0xfffdf6));
    let area = pn.rect(X, TOP, WIDE, FLOOR - TOP);
    down(&pn.p, area, rgb(0x2c1c12), rgb(0x0e0805));
    let p = pn.p.with_clip_rect(area);
    // The lamp, somewhere left of the middle.
    let lamp = pn.at(430.0, TOP - 6.0);
    for (r, a) in [(520.0, 0.30), (300.0, 0.28), (140.0, 0.25)] {
        glow(&p, lamp, r, clear(rgb(0xffb45e), a));
    }
    // A wooden beam from which they hang.
    let beam = pn.rect(X, HANG - 16.0, WIDE, 14.0);
    down(&p, beam, rgb(0x9c6b3c), rgb(0x5b3a1e));
    p.line_segment([beam.left_top(), beam.right_top()], (1.0, clear(rgb(0xffd9a0), 0.6)));
    corners(&p, pn.rect(X, HANG - 2.0, WIDE, 9.0), {
        let c = Color32::from_black_alpha(150);
        [c, c, Color32::TRANSPARENT, Color32::TRANSPARENT]
    });

    let step = (WIDE - 28.0) / TAPES as f32;
    let axle = pn.probe(show::AXLE);
    let head = pn.v(HEAD);
    let tracks = [pn.pick_of(A), pn.pick_of(B), pn.pick_of(C)].map(label);
    let back = pn.on(BACK);
    let length = pn.v(LENGTH);
    let mut hit = None;
    for k in 0..TAPES {
        let key = LOW_KEY + k as u8;
        let x = lane(k);
        // Keys outside show themselves on the outermost tapes.
        let (mut run, mut loud) = (0f32, 0f32);
        let mut held = false;
        for other in 0..128u8 {
            if tape_of(other, 0) == key {
                run = run.max(pn.probe(show::RUN + other as usize));
                loud = loud.max(pn.probe(show::LOUD + other as usize));
                held |= pn.shared.is_held(other);
            }
        }
        let w = step * 0.60;
        // Light falls off to the sides.
        let light = 1.0 - ((x - 430.0) / 1000.0).powi(2) * 0.75;
        let c = shade(TAPE, -0.30 * (1.0 - light));
        let area = pn.rect(x - w / 2.0, HANG, w, BOXES - HANG + 6.0);
        across(&p, area, shade(c, 0.10), shade(c, -0.10));
        // The shine of the tape: a narrow light, higher where it bends over the head.
        corners(&p, pn.rect(x - w * 0.32, HANG, w * 0.24, HEADS - HANG), {
            let s = clear(rgb(0xffe2b8), 0.30 * light);
            [s, s, clear(s, 0.08), clear(s, 0.08)]
        });
        // Three tracks; the ones under the head are lit.
        for (j, t) in tracks.iter().enumerate() {
            let near = (1.0 - (head - j as f32).abs() / (1.0 + 1.4 * pn.v(GAP))).clamp(0.0, 1.0);
            let tx = x + (j as f32 - 1.0) * w * 0.30;
            let a = 0.14 + 0.55 * near + if loud > 0.0 { 0.31 * near } else { 0.0 };
            p.line_segment([pn.at(tx, HANG), pn.at(tx, BOXES + 6.0)], (w * 0.13, clear(*t, a * light)));
        }
        // Marks that show how it runs, and the red piece at its end.
        let way = run * length * 46.0;
        let long = length * 46.0;
        let y_of = |m: f32| if back { HEADS - m + way } else { HEADS + way - m };
        for m in 0..60 {
            let y = y_of(m as f32 * 23.0 + 11.0 * play::fate(k as u32, m));
            if (HANG..BOXES).contains(&y) {
                p.line_segment([pn.at(x - w / 2.0, y), pn.at(x + w / 2.0, y)], (1.0, clear(rgb(0x1e0f07), 0.42)));
            }
        }
        for m in 0..4 {
            // Splices.
            if play::fate(tape_of(key, 0) as u32 * 37 + 5, 30 + m) < 0.3 + 0.7 * pn.v(SPLICE) && pn.v(SPLICE) > 0.0 {
                let at = 0.5 + 7.5 * play::fate(tape_of(key, 0) as u32 * 37 + 5, 10 + m);
                let y = y_of(at * 46.0);
                if (HANG..BOXES - 4.0).contains(&y) {
                    p.add(Shape::convex_polygon(
                        vec![pn.at(x - w / 2.0, y - 1.0), pn.at(x + w / 2.0, y - 5.0), pn.at(x + w / 2.0, y + 1.0), pn.at(x - w / 2.0, y + 5.0)],
                        clear(CREAM, 0.80 * light),
                        Stroke::NONE,
                    ));
                }
            }
        }
        let end = y_of(long);
        if end > HANG {
            p.rect_filled(pn.rect(x - w / 2.0, HANG, w, (end - HANG).min(BOXES - HANG)), 0.0, clear(RED, 0.92));
        }

        // Head and felt pad.
        let push = if held { 2.0 } else { 0.0 };
        let block = pn.rect(x - step * 0.42, HEADS - 9.0, step * 0.84, 18.0);
        p.rect_filled(block.translate(egui::vec2(0.0, 3.0)), 3.0, Color32::from_black_alpha(130));
        p.rect_filled(block, 3.0, shade(rgb(0x8d8b86), -0.25 * (1.0 - light)));
        down(&p, block.shrink2(egui::vec2(2.0, 1.0)), shade(rgb(0xdad7d0), -0.25 * (1.0 - light)), rgb(0x6f6c67));
        let hx = x + (head - 1.0) * w * 0.30;
        let half = w * (0.09 + 0.14 * pn.v(GAP));
        p.rect_filled(pn.rect(hx - half, HEADS - 9.0, 2.0 * half, 18.0), 1.0, if held { RED } else { rgb(0x2a2622) });
        if loud > 0.001 {
            let a = (to_part(loud)).clamp(0.0, 1.0);
            glow(&p, pn.at(x, HEADS), 26.0, clear(rgb(0xffa04a), 0.75 * a));
        }

        // The roller behind the axle, and the box that takes the tape.
        let roll = pn.at(x, AXIS + 11.0 - push * 2.0);
        p.circle_filled(roll, 6.5, rgb(0x231c18));
        p.circle_stroke(roll, 6.5, (1.0, clear(CREAM, 0.25)));
        let bx = pn.rect(x - step * 0.44, BOXES, step * 0.88, FLOOR - BOXES);
        p.rect_filled(bx, 0.0, rgb(0x1a110b));
        // The tape lies in it in folds.
        let full = ((FLOOR - BOXES - 5.0) * run.min(1.0)).max(0.0);
        let mut points = Vec::with_capacity(26);
        for j in 0..24 {
            let t = j as f32 / 23.0;
            let y = FLOOR - 3.0 - full * t;
            let s = if j % 2 == 0 { -1.0 } else { 1.0 };
            points.push(pn.at(x + s * step * 0.33 * (0.8 + 0.2 * play::fate(k as u32, 60 + j)), y));
        }
        if full > 1.0 {
            p.add(Shape::line(points, Stroke::new(1.4, shade(c, 0.16))));
        }
        p.line_segment([bx.left_top(), bx.left_bottom()], (1.0, clear(rgb(0xffd9a0), 0.10)));

        let r = pn.touch(("tape", k), pn.rect(x - step / 2.0, HANG, step, FLOOR - HANG), Sense::click_and_drag());
        if r.is_pointer_button_down_on() {
            hit = Some((key, r.interact_pointer_pos().map_or(0.5, |q| ((q.y - pn.origin.y - HANG) / (FLOOR - HANG)).clamp(0.0, 1.0))));
        }
    }
    // A tape that is touched plays, harder further down.
    if let Some((key, low)) = hit {
        pn.shared.click(key, 0.35 + 0.65 * low);
        pn.mem.touched = true;
    }

    // The long axle: brass, turning.
    let rod = pn.rect(X, AXIS - 7.0, WIDE, 14.0);
    down(&p, pn.rect(X, AXIS + 6.0, WIDE, 8.0), Color32::from_black_alpha(140), Color32::TRANSPARENT);
    down(&p, pn.rect(X, AXIS - 7.0, WIDE, 5.0), rgb(0x7c5a24), rgb(0xffe6ab));
    down(&p, pn.rect(X, AXIS - 2.0, WIDE, 9.0), rgb(0xf5d48e), rgb(0x4f3510));
    // A spiral groove, so that one sees it turn.
    let on = p.with_clip_rect(rod);
    for k in 0..((WIDE / 24.0) as i32 + 2) {
        let x = X + (k as f32 + axle) * 24.0 - 24.0;
        on.line_segment([pn.at(x, AXIS + 7.0), pn.at(x + 9.0, AXIS - 7.0)], (1.4, clear(rgb(0x2f1e08), 0.50)));
    }
    corners(&p, area, {
        // Dark corners.
        let c = Color32::from_black_alpha(70);
        [Color32::TRANSPARENT, c, Color32::TRANSPARENT, c]
    });
    pn.frame(X, TOP, WIDE, FLOOR - TOP, 2.0, 1.0, clear(Color32::BLACK, 0.55));
}

fn to_part(loud: f32) -> f32 {
    (wright_dsp::to_db(loud) + 40.0) / 40.0
}

/// Three paper labels, and the lever that moves the head across the tracks.
fn labels(pn: &mut Panel) {
    let head = pn.v(HEAD);
    for (k, p) in [A, B, C].into_iter().enumerate() {
        let x = X + 16.0 + 268.0 * k as f32;
        let near = (1.0 - (head - k as f32).abs() / (1.0 + 1.4 * pn.v(GAP))).clamp(0.0, 1.0);
        pn.fill(x + 1.0, 31.0, 254.0, 32.0, 3.0, Color32::from_black_alpha(120));
        pn.fill(x, 28.0, 254.0, 32.0, 3.0, between(rgb(0xb9a98a), rgb(0xfbf2dd), 0.30 + 0.70 * near));
        pn.fill(x, 28.0, 9.0, 32.0, 2.0, label(pn.pick_of(p)));
        pn.write(Face::Serif, x + 24.0, 44.5, 19.0, Al::Mid, RED, ["A", "B", "C"][k]);
        pn.pick_bare(p, x + 38.0, 33.0, 210.0);
    }
    // The lever.
    let (x, y, w) = (X + 836.0, 45.0, 276.0);
    pn.fill(x - 8.0, 28.0, w + 16.0, 32.0, 16.0, rgb(0x0d0806));
    pn.frame(x - 8.0, 28.0, w + 16.0, 32.0, 16.0, 1.0, clear(BRASS, 0.55));
    let at = |v: f32| x + 26.0 + (w - 52.0) * v / 2.0;
    pn.line((at(0.0), y), (at(2.0), y), 2.0, clear(BRASS, 0.45));
    for (k, name) in ["A", "B", "C"].into_iter().enumerate() {
        pn.line((at(k as f32), y - 6.0), (at(k as f32), y + 6.0), 1.5, clear(BRASS, 0.8));
        if (head - k as f32).abs() > 0.16 {
            pn.write(Face::Serif, at(k as f32) + 9.0, y - 7.0, 11.0, Al::Mid, clear(CREAM, 0.7), name);
        }
    }
    let hx = at(head);
    pn.glow(hx, y, 24.0, clear(rgb(0xffb45e), 0.5));
    pn.circle(hx, y + 1.5, 11.0, Color32::from_black_alpha(140));
    draw::disc(&pn.p, pn.at(hx, y), 10.5, |a, t| shade(BRASS, 0.35 * (a * std::f32::consts::TAU + 2.3).cos() * t));
    pn.circle(hx, y, 3.0, rgb(0x5f4518));
    let r = pn.touch("lever", pn.rect(x - 8.0, 28.0, w + 16.0, 32.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    if (r.dragged() || r.clicked())
        && let Some(q) = r.interact_pointer_pos()
    {
        let mut v = ((q.x - pn.origin.x - at(0.0)) / (at(2.0) - at(0.0)) * 2.0).clamp(0.0, 2.0);
        if (v - v.round()).abs() < 0.05 {
            v = v.round();
        }
        pn.set(HEAD, v);
    }
    if r.double_clicked() {
        pn.set(HEAD, 0.0);
    }
}

fn keyboard(pn: &mut Panel) {
    pn.fill(X - 5.0, KEYS_Y - 1.0, WIDE + 10.0, KEYS_H + 5.0, 4.0, rgb(0x3a2a20));
    pn.keys(X, KEYS_Y + 2.0, WIDE, KEYS_H, LOW_KEY, HIGH_KEY);
}

/// A field on the lacquer, with its name engraved.
fn field(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str) {
    pn.fill(x, y + 1.5, w, h, 8.0, clear(Color32::WHITE, 0.85));
    pn.grad(x, y, w, h, 8.0, rgb(0xebe5d7), rgb(0xf6f2e8));
    pn.frame(x, y, w, h, 8.0, 1.0, clear(rgb(0x9a8f7a), 0.45));
    pn.title(x + 14.0, y + 17.0, 16.0, Al::Left, RED, name);
}

fn row(pn: &mut Panel, all: &[P], x: f32, y: f32, step: f32, r: f32) {
    for (k, p) in all.iter().enumerate() {
        pn.knob(*p, x + step * k as f32, y, r);
    }
}

fn motor(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    field(pn, x, y, w, h, "Motor");
    let now = pn.probe(show::NOW);
    let base = [0.25, 0.5, 1.0, 2.0][pn.pick_of(SPEED).min(3)] * (pn.v(PITCH) / 12.0).exp2();
    let off = if now > 0.0 { 1200.0 * (now / base).log2() } else { 0.0 };
    // How far the pitch is off just now.
    let (nx, ny) = (x + 104.0, y + 9.0);
    pn.fill(nx, ny, 180.0, 16.0, 8.0, rgb(0x2a1d14));
    pn.line((nx + 90.0, ny + 3.0), (nx + 90.0, ny + 13.0), 1.0, clear(CREAM, 0.5));
    let at = nx + 90.0 + (off / 100.0).clamp(-1.0, 1.0) * 82.0;
    pn.glow(at, ny + 8.0, 10.0, clear(rgb(0xffa04a), 0.8));
    pn.circle(at, ny + 8.0, 3.2, rgb(0xffd49a));
    pn.text(nx + 190.0, ny + 8.5, 11.0, Al::Left, pn.th.dim, &format!("{off:+.0} cents just now"));
    pn.choice(SPEED, x + w - 254.0, y + 7.0, 240.0, 22.0);
    row(pn, &[PITCH, START, WOW, WOW_RATE, FLUT, FLUT_RATE, SAG, SLIP], x + 47.0, y + 86.0, 78.0, 21.0);
}

fn keys(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    field(pn, x, y, w, h, "Keys");
    pn.pick_bare(BED, x + 70.0, y + 7.0, 190.0);
    row(pn, &[TOUCH, PRESS, FADE, RELEASE, STOP, SPREAD], x + 46.0, y + 86.0, 80.5, 21.0);
}

fn tape(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    field(pn, x, y, w, h, "Tape");
    pn.switch_named(ENDLESS, x + 126.0, y + 18.0, "Endless");
    pn.switch_named(BACK, x + 222.0, y + 18.0, "Backwards");
    row(pn, &[LENGTH, REWIND, FROM, GAP], x + 46.0, y + 86.0, 80.0, 21.0);
    let _ = w;
}

fn age(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    field(pn, x, y, w, h, "Age and dirt");
    row(pn, &[CROSS, DULL, HOLES, SPLICE, UNEVEN, HISS, HUM], x + 38.0, y + 86.0, 62.5, 18.0);
}

fn out(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    field(pn, x, y, w, h, "Out");
    row(pn, &[MECH, TWIN, TONE, AMP, LEVEL], x + 38.0, y + 86.0, 66.0, 19.0);
    let _ = w;
}

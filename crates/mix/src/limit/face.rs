//! The window of the limiter: black glass, one amber bar, and numbers that can be read from
//! across the room. The last seconds glow on a wet black floor and get white where they are pressed
//! against the ceiling.

use super::{P, STYLES, TARGETS, cell};
use crate::kit::hand::weave;
use wright_core::face::light;
use wright_core::face::*;

const W: f32 = 1080.0;
const AMBER: u32 = 0xffa51f;
/// Light where something is pressed down.
const HOT: u32 = 0xfff1d6;

pub fn draw(pn: &mut Panel) {
    pn.th.dim = rgb(0x8f887d);
    pn.grad(0.0, 0.0, W, 580.0, 0.0, rgb(0x0b0b0d), rgb(0x020203));
    // The shine of the glass.
    pn.shape(&[(0.0, 0.0), (520.0, 0.0), (300.0, 580.0), (0.0, 580.0)], Color32::from_white_alpha(3));
    bar(pn);
    numbers(pn);
    trace(pn);
    controls(pn);
}

/// Zero of the scale in dB below full scale, and the lowest level that is shown.
fn scale(pn: &Panel) -> (f32, f32) {
    match pn.pick_of(P::SCALE) {
        1 => (-12.0, -42.0),
        2 => (-14.0, -46.0),
        3 => (-20.0, -52.0),
        4 => (TARGETS[pn.pick_of(P::TARGET).min(8)].1, -48.0),
        _ => (0.0, -48.0),
    }
}

fn bar(pn: &mut Panel) {
    let (x, y, w, h) = (36.0, 30.0, 1008.0, 64.0);
    let amber = rgb(AMBER);
    let (zero, low) = scale(pn);
    let at = |db: f32| x + w * ((db - low) / (3.0 - low)).clamp(0.0, 1.0);
    let glass = pn.rect(x - 4.0, y - 4.0, w + 8.0, h + 8.0);
    let ceiling = pn.v(P::CEILING);
    let end = at(pn.probe(cell::PEAK_L).max(pn.probe(cell::PEAK_R)));
    let taken = pn.probe(cell::NOW_L).max(pn.probe(cell::NOW_R));
    if end > x + 4.0 {
        // The light of the lamps on the plate around them.
        light::haze(&pn.p, pn.rect(x, y + 6.0, end - x, h - 12.0), 8.0, 34.0, clear(amber, 0.15));
    }
    pn.p.rect_filled(glass, 4.0, rgb(0x020202));
    light::rim(&pn.p, glass, 4.0, 1.2, 0.20);
    const LAMPS: usize = 252;
    for (c, (level, less)) in [(cell::PEAK_L, cell::NOW_L), (cell::PEAK_R, cell::NOW_R)].into_iter().enumerate() {
        let (ly, lh) = (y + c as f32 * (h / 2.0 + 1.0), h / 2.0 - 1.0);
        // The bar is made of thin lamps, and what was taken away eats into it from the right.
        let count = ((at(pn.probe(level)) - x) / 4.0) as usize;
        let less = pn.probe(less);
        let (from, to) = if less > 0.05 { (at(ceiling - less), at(ceiling)) } else { (W, W) };
        let lamp = |k: usize| {
            let lx = x + 4.0 * k as f32;
            if lx >= from && lx < to {
                rgb(HOT)
            } else if k < count {
                between(rgb(0x6e3f05), amber, 0.25 + 0.75 * k as f32 / LAMPS as f32)
            } else {
                rgb(0x17140e)
            }
        };
        weave(&pn.p, LAMPS * 4, 4, |i, j| {
            let (k, side) = (i / 4, i % 4);
            let lx = x + 4.0 * k as f32 + [0.0, 3.0, 3.0, 4.0][side];
            // Round like a tube: brightest above its middle.
            let c = if side < 2 { shade(lamp(k), [-0.45, 0.16, 0.0, -0.62][j]) } else { rgb(0x020202) };
            (pn.at(lx, ly + lh * [0.0, 0.30, 0.58, 1.0][j]), c)
        });
    }
    light::gloss(&pn.p, glass, 4.0, 0.09);
    pn.glow(end, y + h / 2.0, 90.0, clear(amber, 0.20));
    // The ceiling can be taken by hand.
    let cx = at(ceiling);
    let r = pn.touch("ceiling", pn.rect(cx - 8.0, y - 10.0, 16.0, h + 20.0), Sense::click_and_drag());
    let i = P::CEILING as usize;
    if r.drag_started() {
        crate::kit::hand::begin(pn, &[i]);
    }
    if r.dragged() {
        let to = (pn.v(P::CEILING) + r.drag_delta().x * (3.0 - low) / w).clamp(-24.0, 0.0);
        crate::kit::hand::slide(pn, i, to);
    }
    if r.drag_stopped() {
        crate::kit::hand::end(pn, &[i]);
    }
    let near = r.hovered() || r.dragged();
    let pressed = pn.smooth("pressed", (taken / 6.0).min(1.0), 0.06);
    light::haze(&pn.p, pn.rect(cx - 1.5, y - 6.0, 3.0, h + 12.0), 1.5, 10.0 + 26.0 * pressed, clear(rgb(HOT), 0.12 + 0.45 * pressed));
    pn.fill(cx - 1.5, y - 9.0, 3.0, h + 18.0, 1.5, rgb(HOT));
    let grip = pn.rect(cx - 6.0, y - 14.0, 12.0, 9.0);
    light::lit_box(&pn.p, grip, 3.0, if near { Color32::WHITE } else { rgb(HOT) }, 0.12);
    let mean = at(pn.probe(cell::RMS));
    pn.fill(mean - 1.0, y, 2.0, h, 0.0, clear(rgb(0xffffff), 0.6));
    for k in -9..=8 {
        let v = k as f32 * 6.0;
        let db = v + zero;
        if db >= low - 0.1 && db <= 3.0 {
            pn.line((at(db), y + h + 8.0), (at(db), y + h + 13.0), 1.0, rgb(0x5a5347));
            pn.text(
                at(db),
                y + h + 21.0,
                11.0,
                Al::Mid,
                if k == 0 { amber } else { pn.th.dim },
                &if k > 0 { format!("+{v:.0}") } else { format!("{v:.0}") },
            );
        }
    }
}

fn number(v: f32, low: f32) -> String {
    if v <= low + 0.05 { "–".into() } else { format!("{v:.1}") }
}

fn numbers(pn: &mut Panel) {
    let th = pn.th;
    let amber = rgb(AMBER);
    let target = TARGETS[pn.pick_of(P::TARGET).min(8)];
    let whole = pn.probe(cell::WHOLE);
    let y = 138.0;
    // Loudness of everything so far. The figures give light.
    if whole > -69.0 {
        light::haze(&pn.p, pn.rect(62.0, y + 48.0, 112.0, 24.0), 12.0, 44.0, clear(amber, 0.13));
    }
    pn.text(36.0, y + 14.0, 11.5, Al::Left, th.dim, "Loudness so far");
    pn.title(33.0, y + 60.0, 62.0, Al::Left, if whole > target.1 + 0.5 { rgb(0xfff1d6) } else { amber }, &number(whole, -70.0));
    pn.text(240.0, y + 76.0, 12.0, Al::Left, th.dim, "LUFS");
    let away = whole - target.1;
    if whole > -69.0 {
        let text = if away.abs() < 0.5 {
            "on the target".into()
        } else {
            format!("{:.1} LU {}", away.abs(), if away > 0.0 { "above" } else { "below" })
        };
        pn.text(240.0, y + 56.0, 12.0, Al::Left, th.ink, &text);
    }
    pn.pick_bare(P::TARGET, 36.0, y + 110.0, 150.0);
    pn.text(196.0, y + 121.0, 11.0, Al::Left, th.dim, &format!("{:.0} LUFS, {:.1} dBTP", target.1, target.2));
    let ready = whole > -60.0 && away.abs() > 0.05;
    if pn.button("Go there", 36.0, y + 139.0, 72.0, 24.0, false) && ready {
        let gain = pn.v(P::GAIN) - away;
        pn.set(P::GAIN, gain.clamp(0.0, 36.0));
        pn.set(P::CEILING, target.2);
        again(pn);
    }
    if pn.button("Again", 114.0, y + 139.0, 72.0, 24.0, false) {
        again(pn);
    }
    let t = pn.probe(cell::TIME) as i32;
    pn.text(196.0, y + 151.0, 11.0, Al::Left, th.dim, &format!("heard for {}:{:02}", t / 60, t % 60));
    // The others, smaller.
    let top = pn.probe(cell::TOP);
    let rows = [
        ("Momentary", number(pn.probe(cell::MOMENT), -70.0), false),
        ("Short", number(pn.probe(cell::SHORT), -70.0), false),
        ("Loudest short", number(pn.probe(cell::MOST_SHORT), -70.0), false),
        ("Range", format!("{:.1} LU", pn.probe(cell::RANGE)), false),
        ("True peak", number(top, -90.0), top > target.2 + 0.05),
        ("Peak to loudness", if whole > -69.0 { format!("{:.1}", top - whole) } else { "–".into() }, false),
        ("Most taken", format!("{:.1} dB", pn.probe(cell::MOST_LESS).abs()), false),
    ];
    for (k, (name, value, hot)) in rows.into_iter().enumerate() {
        let ry = y + 16.0 + k as f32 * 23.0;
        pn.text(338.0, ry, 11.5, Al::Left, th.dim, name);
        pn.text(496.0, ry, 14.0, Al::Right, if hot { rgb(0xff5a3c) } else { th.ink }, &value);
        pn.line((338.0, ry + 11.5), (496.0, ry + 11.5), 1.0, rgb(0x17150f));
    }
}

fn again(pn: &Panel) {
    let c = &pn.shared.probe[cell::AGAIN];
    c.set((c.get() + 1.0) % 1000.0);
}

fn trace(pn: &mut Panel) {
    let (x, y, w, h) = (524.0, 142.0, 520.0, 172.0);
    let amber = rgb(AMBER);
    let field = pn.rect(x, y, w, h);
    light::rim(&pn.p, field.expand(1.5), 4.0, 1.4, 0.22);
    // A dark room with a wet floor.
    let base = y + h - 30.0;
    let horizon = 1.0 - 30.0 / h;
    light::field(&pn.p, field, 3.0, 3, 12, |_, v| {
        if v < horizon {
            between(rgb(0x020203), rgb(0x17120a), (v / horizon).powi(3))
        } else {
            between(rgb(0x0f0b06), rgb(0x030302), (v - horizon) * h / 30.0)
        }
    });
    let head = pn.probe(cell::HEAD) as usize;
    const N: usize = cell::COLUMNS;
    let px = |k: usize| x + w * k as f32 / (N - 1) as f32;
    let old = |from: usize, k: usize| pn.probe(from + (head + k) % N);
    let tall = base - y - 6.0;
    let level = |l: f32| tall * ((l + 48.0) / 48.0).clamp(0.0, 1.0);
    let deep = |g: f32| y + tall * (g / 24.0).clamp(0.0, 1.0);
    for d in [6.0, 12.0, 18.0] {
        pn.line((x, deep(d)), (x + w, deep(d)), 1.0, rgb(0x221e16));
    }
    // What comes out: white where the limiter held it.
    let out: Vec<(f32, f32)> = (0..N).map(|k| (level(old(cell::OUT, k)), (old(cell::LESS, k) / 5.0).clamp(0.0, 1.0))).collect();
    weave(&pn.p, N, 5, |k, j| {
        let (t, held) = out[k];
        let c = between(amber, rgb(HOT), held);
        let there = (t / 8.0).min(1.0);
        let up = [t + 7.0, t, t - 2.5, t * 0.70, 0.0][j];
        (pn.at(px(k), base - up), clear(c, there * [0.0, 0.95, 0.72 + 0.2 * held, 0.36, 0.14][j]))
    });
    // The floor throws it back.
    weave(&pn.p, N, 3, |k, j| {
        let (t, held) = out[k];
        let down = (t * 0.42).min(30.0) * [0.0, 0.5, 1.0][j];
        (pn.at(px(k), base + 1.0 + down), clear(between(amber, rgb(HOT), held), [0.50, 0.17, 0.0][j]))
    });
    pn.line((x, base), (x + w, base), 1.0, clear(amber, 0.45));
    // What is taken away comes down from above like a shutter.
    let less: Vec<(f32, f32)> = (0..N).map(|k| (px(k), deep(old(cell::LESS, k)))).collect();
    weave(&pn.p, N, 4, |k, j| {
        let long = less[k].1 - y;
        let there = (long / 4.0).min(1.0);
        (pn.at(px(k), y + [0.0, long * 0.7, long, long + 9.0][j]), clear(rgb(HOT), there * [0.10, 0.20, 0.46, 0.0][j]))
    });
    pn.path(&less, 1.6, rgb(HOT));
    let loud: Vec<_> = (0..N).map(|k| (px(k), base - level(old(cell::LOUD, k)))).collect();
    pn.path(&loud, 6.0, Color32::from_black_alpha(130));
    pn.path(&loud, 2.4, rgb(0xffc661));
    let ty = base - level(TARGETS[pn.pick_of(P::TARGET).min(8)].1);
    for k in 0..52 {
        pn.line((x + k as f32 * 10.0, ty), (x + k as f32 * 10.0 + 4.0, ty), 1.2, Color32::from_white_alpha(170));
    }
    light::gloss(&pn.p, field, 3.0, 0.07);
    // On small dark plates, so that they can be read over the light.
    let plate = |bx: f32, by: f32, w: f32| pn.fill(bx, by - 8.0, w, 16.0, 3.0, Color32::from_black_alpha(190));
    for d in [6.0, 12.0, 18.0] {
        plate(x + 4.0, deep(d), 28.0);
        pn.text(x + 8.0, deep(d), 11.0, Al::Left, rgb(0xb5ab98), &format!("-{d:.0}"));
    }
    plate(x + 4.0, y + 13.0, 172.0);
    pn.text(x + 10.0, y + 13.0, 11.0, Al::Left, rgb(HOT), "taken away");
    pn.text(x + 80.0, y + 13.0, 11.0, Al::Left, rgb(0xffc661), "loudness");
    pn.text(x + 138.0, y + 13.0, 11.0, Al::Left, rgb(0xb5ab98), "target");
    pn.pick_bare(P::SPEED, x + w - 66.0, y + 6.0, 60.0);
}

/// Text that is lit when its choice is made.
fn word(pn: &mut Panel, id: (&str, usize), x: f32, y: f32, w: f32, name: &str, on: bool) -> bool {
    let r = pn.touch(id, pn.rect(x, y, w, 26.0), Sense::click());
    let c = if on {
        rgb(AMBER)
    } else if r.hovered() {
        pn.th.ink
    } else {
        pn.th.dim
    };
    pn.text(x + w / 2.0, y + 12.0, 13.5, Al::Mid, c, name);
    if on {
        pn.fill(x + 8.0, y + 24.0, w - 16.0, 2.0, 0.0, rgb(AMBER));
        pn.glow(x + w / 2.0, y + 24.0, w * 0.4, clear(rgb(AMBER), 0.14));
    }
    r.clicked()
}

fn dial(pn: &mut Panel, p: P, x: f32, y: f32, r: f32, name: &str) {
    pn.bare_knob(Knob::Glass, rgb(0x1a1a1d), p as usize, x, y, r);
    // Names stand in one line, however large the knob is.
    let y = if r > 21.5 && r < 30.0 { y + 36.0 } else { 446.0 };
    pn.text(x, y, 11.5, Al::Mid, if r > 30.0 { pn.th.ink } else { pn.th.dim }, name);
    let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
    pn.text(x, y + 16.0, if r > 30.0 { 14.0 } else { 12.5 }, Al::Mid, if r > 30.0 { rgb(AMBER) } else { pn.th.ink }, &text);
}

fn controls(pn: &mut Panel) {
    let th = pn.th;
    pn.line((36.0, 326.0), (1044.0, 326.0), 1.0, rgb(0x25221c));
    let now = pn.pick_of(P::STYLE);
    for (k, name) in STYLES.iter().enumerate() {
        if word(pn, ("style", k), 262.0 + k as f32 * 97.7, 334.0, 97.7, name, now == k) {
            pn.set(P::STYLE, k as f32);
        }
    }
    // The one that everybody turns first.
    pn.bare_knob(Knob::Glass, rgb(0x1a1a1d), P::GAIN as usize, 134.0, 430.0, 62.0);
    pn.text(134.0, 430.0, 26.0, Al::Mid, th.ink, &format!("{:.1}", pn.v(P::GAIN)));
    pn.text(134.0, 512.0, 14.0, Al::Mid, th.ink, "Gain");
    crate::kit::hand::switch(pn, P::UNITY, 36.0, 540.0, "As loud as before");
    crate::kit::hand::switch(pn, P::DELTA, 180.0, 540.0, "Only what is taken");
    for (k, (p, name)) in [
        (P::CEILING, "Ceiling"),
        (P::LOOK, "Look ahead"),
        (P::ATTACK, "Attack"),
        (P::RELEASE, "Release"),
        (P::LINK_FAST, "Link, peaks"),
        (P::LINK_SLOW, "Link, slow"),
    ]
    .into_iter()
    .enumerate()
    {
        // The ceiling is what one sets after the gain.
        let (x, y, r) = if k == 0 { (310.0, 402.0, 32.0) } else { (316.0 + k as f32 * 80.0, 407.0, 21.0) };
        dial(pn, p, x, y, r, name);
    }
    crate::kit::hand::switch(pn, P::BETWEEN, 276.0, 488.0, "True peaks");
    crate::kit::hand::switch(pn, P::CENTRE, 384.0, 488.0, "Centre the wave");
    pn.pick_bare(P::KEY, 516.0, 477.0, 116.0);
    pn.pick_bare(P::SCALE, 640.0, 477.0, 100.0);
    pn.line((772.0, 376.0), (772.0, 556.0), 1.0, rgb(0x25221c));

    // Clipper, with its curve.
    crate::kit::hand::switch(pn, P::CLIP, 792.0, 388.0, "Clipper");
    let on = pn.on(P::CLIP);
    let (gx, gy, s) = (792.0, 404.0, 74.0);
    let pit = pn.rect(gx, gy, s, s);
    light::hollow(&pn.p, pit, 3.0, rgb(0x050505), 8.0);
    light::rim(&pn.p, pit, 3.0, 1.0, 0.16);
    let (top, soft) = (0.45 * 10f32.powf(pn.v(P::CLIP_AT) / 24.0), pn.v(P::CLIP_SOFT));
    let curve: Vec<_> = (0..=40)
        .map(|k| k as f32 / 40.0)
        .map(|t| (gx + 3.0 + (s - 6.0) * t, gy + s - 3.0 - (s - 6.0) * super::clip(t, top, soft).min(1.0)))
        .collect();
    if on {
        let line: Vec<_> = curve.iter().map(|q| pn.at(q.0, q.1)).collect();
        light::neon(&pn.p, &line, 2.0, 8.0, rgb(AMBER));
    } else {
        pn.path(&curve, 1.8, rgb(0x5a5347));
    }
    let hit = (pn.probe(cell::CLIPPED) * 6.0).min(1.0);
    pn.led(gx + s - 10.0, gy + 10.0, 4.0, rgb(AMBER), if on { hit } else { 0.0 });
    dial(pn, P::CLIP_AT, 906.0, 424.0, 22.0, "Clips above");
    dial(pn, P::CLIP_SOFT, 994.0, 424.0, 22.0, "Soft corner");
    pn.pick(P::OVER, 792.0, 510.0, 74.0);
    pn.pick(P::BITS, 876.0, 510.0, 70.0);
    pn.pick(P::SHAPE, 956.0, 510.0, 88.0);
    let need = pn.probe(cell::NEED);
    let late = need > pn.probe(cell::TOLD) + 0.5;
    pn.text(
        1044.0,
        552.0,
        11.0,
        Al::Right,
        if late { rgb(0xff5a3c) } else { th.dim },
        &if late {
            format!("{need:.0} samples: stop and start the host to line up")
        } else {
            format!("{need:.0} samples late, {:.1} ms", need / pn.probe(cell::RATE).max(1.0) * 1000.0)
        },
    );
}

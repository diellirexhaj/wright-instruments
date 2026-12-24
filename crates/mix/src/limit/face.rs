//! The window of the limiter: black glass, one amber bar, and numbers that can be read from
//! across the room.

use super::{P, STYLES, TARGETS, cell};
use wright_core::face::*;

const W: f32 = 1080.0;
const AMBER: u32 = 0xffa51f;

pub fn draw(pn: &mut Panel) {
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
    pn.fill(x - 4.0, y - 4.0, w + 8.0, h + 8.0, 3.0, rgb(0x000000));
    pn.frame(x - 4.0, y - 4.0, w + 8.0, h + 8.0, 3.0, 1.0, rgb(0x25221c));
    let ceiling = pn.v(P::CEILING);
    for (c, (level, less)) in [(cell::PEAK_L, cell::NOW_L), (cell::PEAK_R, cell::NOW_R)].into_iter().enumerate() {
        let (ly, lh) = (y + c as f32 * (h / 2.0 + 1.0), h / 2.0 - 1.0);
        let end = at(pn.probe(level));
        // The bar is made of thin lamps.
        let count = ((end - x) / 4.0) as usize;
        for k in 0..252 {
            let lx = x + k as f32 * 4.0;
            if k < count {
                let t = (lx - x) / w;
                pn.fill(lx, ly, 3.0, lh, 0.0, between(rgb(0x6e3f05), amber, 0.25 + 0.75 * t));
            } else {
                pn.fill(lx, ly, 3.0, lh, 0.0, rgb(0x0f0d09));
            }
        }
        // What was taken away eats into the bar from the right.
        let less = pn.probe(less);
        if less > 0.05 {
            let (a, b) = (at(ceiling - less), at(ceiling));
            pn.fill(a, ly, b - a, lh, 0.0, rgb(0x000000));
            for k in 0..((b - a) / 4.0) as usize {
                pn.fill(b - 4.0 * (k + 1) as f32, ly, 3.0, lh, 0.0, rgb(0xfff1d6));
            }
        }
    }
    let end = at(pn.probe(cell::PEAK_L).max(pn.probe(cell::PEAK_R)));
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
    pn.fill(cx - 1.0, y - 8.0, 2.0, h + 16.0, 0.0, rgb(0xfff1d6));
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
                10.5,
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
    // Loudness of everything so far.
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
    if pn.button("Go there", 36.0, y + 140.0, 72.0, 22.0, false) && ready {
        let gain = pn.v(P::GAIN) - away;
        pn.set(P::GAIN, gain.clamp(0.0, 36.0));
        pn.set(P::CEILING, target.2);
        again(pn);
    }
    if pn.button("Again", 114.0, y + 140.0, 72.0, 22.0, false) {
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
    let (x, y, w, h) = (524.0, 148.0, 520.0, 156.0);
    let th = pn.th;
    let amber = rgb(AMBER);
    pn.frame(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 2.0, 1.0, rgb(0x25221c));
    let head = pn.probe(cell::HEAD) as usize;
    let row = |from: usize, f: &dyn Fn(f32) -> f32| -> Vec<(f32, f32)> {
        (0..cell::COLUMNS)
            .map(|k| (x + w * k as f32 / (cell::COLUMNS - 1) as f32, f(pn.probe(from + (head + k) % cell::COLUMNS))))
            .collect()
    };
    for d in [6.0, 12.0, 18.0] {
        let gy = y + h * d / 24.0;
        pn.line((x, gy), (x + w, gy), 1.0, rgb(0x1a1813));
        pn.text(x + 6.0, gy - 7.0, 9.5, Al::Left, rgb(0x7a705f), &format!("-{d:.0}"));
    }
    let base = y + h;
    let out = row(cell::OUT, &|l| base - h * ((l + 48.0) / 48.0).clamp(0.0, 1.0));
    let points: Vec<_> = out.iter().map(|(x, y)| pn.at(*x, *y)).collect();
    draw::under(&pn.p, &points, pn.at(0.0, base).y, clear(amber, 0.30), clear(amber, 0.04));
    let less = row(cell::LESS, &|g| y + h * (g / 24.0).clamp(0.0, 1.0));
    for p in less.windows(2) {
        pn.fill(p[0].0, y, p[1].0 - p[0].0 + 0.2, p[0].1 - y, 0.0, clear(rgb(0xfff1d6), 0.16));
    }
    pn.path(&less, 1.4, rgb(0xfff1d6));
    let loud = row(cell::LOUD, &|l| base - h * ((l + 48.0) / 48.0).clamp(0.0, 1.0));
    pn.path(&loud, 1.6, amber);
    let target = TARGETS[pn.pick_of(P::TARGET).min(8)].1;
    let ty = base - h * ((target + 48.0) / 48.0).clamp(0.0, 1.0);
    for k in 0..52 {
        pn.line((x + k as f32 * 10.0, ty), (x + k as f32 * 10.0 + 4.0, ty), 1.0, clear(amber, 0.7));
    }
    pn.text(x + 8.0, y + 12.0, 10.5, Al::Left, rgb(0xfff1d6), "taken away");
    pn.text(x + 78.0, y + 12.0, 10.5, Al::Left, amber, "loudness");
    pn.text(x + 136.0, y + 12.0, 10.5, Al::Left, th.dim, "target");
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
    pn.text(x, y + r + 14.0, 11.5, Al::Mid, pn.th.dim, name);
    let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
    pn.text(x, y + r + 30.0, 12.5, Al::Mid, pn.th.ink, &text);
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
    pn.text(134.0, 430.0, 21.0, Al::Mid, th.ink, &format!("{:.1}", pn.v(P::GAIN)));
    pn.text(134.0, 512.0, 13.0, Al::Mid, th.dim, "Gain");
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
        dial(pn, p, 306.0 + k as f32 * 82.0, 406.0, 25.0, name);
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
    pn.frame(gx, gy, s, s, 2.0, 1.0, rgb(0x25221c));
    let (top, soft) = (0.45 * 10f32.powf(pn.v(P::CLIP_AT) / 24.0), pn.v(P::CLIP_SOFT));
    let curve: Vec<_> = (0..=40)
        .map(|k| k as f32 / 40.0)
        .map(|t| (gx + 3.0 + (s - 6.0) * t, gy + s - 3.0 - (s - 6.0) * super::clip(t, top, soft).min(1.0)))
        .collect();
    pn.path(&curve, 1.8, if on { rgb(AMBER) } else { rgb(0x5a5347) });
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
        10.5,
        Al::Right,
        if late { rgb(0xff5a3c) } else { th.dim },
        &if late {
            format!("{need:.0} samples: stop and start the host to line up")
        } else {
            format!("{need:.0} samples late, {:.1} ms", need / pn.probe(cell::RATE).max(1.0) * 1000.0)
        },
    );
}

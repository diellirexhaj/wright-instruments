//! The face of Punchwright: black on yellow, like the signs around heavy machines.

use super::P::*;
use super::*;
use crate::parts;

const YELLOW: Color32 = rgb(0xffd400);
const BLACK: Color32 = rgb(0x141414);
const CREAM: Color32 = rgb(0xf7f3e6);
const ASH: Color32 = rgb(0x5d594b);
const RED: Color32 = rgb(0xff4b2b);

const TABS: [&str; 4] = ["Clicks", "Gate", "Trigger", "Clipper"];

pub fn draw(pn: &mut Panel) {
    pn.fill(0.0, 0.0, 1060.0, 620.0, 0.0, YELLOW);
    stripes(pn, 0.0, 0.0, 1060.0, 9.0);
    waves(pn, 16.0, 20.0, 1028.0, 186.0);
    bands(pn, 16.0, 216.0, 560.0, 258.0);

    plate(pn, 586.0, 216.0, 250.0, 258.0);
    heavy(pn, ATTACK, 650.0, 286.0, 46.0);
    heavy(pn, SUSTAIN, 772.0, 286.0, 46.0);
    for (k, (p, name)) in
        [(LENGTH, "Hit lasts"), (TAIL, "Tail lasts"), (FIND, "Finds"), (AHEAD, "Ahead"), (LINK, "Link")].into_iter().enumerate()
    {
        parts::short(pn, p, name, 611.0 + k as f32 * [0.0, 53.0, 52.0, 50.0, 49.5][k], 420.0, 17.0);
    }
    pn.text(711.0, 390.0, 10.0, Al::Mid, pn.th.dim, "The same for all bands, on top of their own");

    plate(pn, 846.0, 216.0, 198.0, 258.0);
    pn.text(858.0, 231.0, 10.5, Al::Left, pn.th.dim, "Listen to");
    pn.pick_bare(LISTEN, 858.0, 240.0, 174.0);
    pn.pick_bare(PLACE, 858.0, 270.0, 174.0);
    pn.slider(MIX, 860.0, 315.0, 170.0);
    pn.slider(TRIM, 860.0, 350.0, 170.0);
    parts::way_buttons(pn, 0, 857.0, 380.0, 176.0, 24.0);
    pn.switch_named(SIDE, 860.0, 455.0, "Side input is the key");
    pn.led(1026.0, 455.0, 4.0, YELLOW, pn.probe(AT_NOW + 7));

    // Four machines, one of them open.
    let top = 484.0;
    plate(pn, 16.0, top, 1028.0, 122.0);
    let tab = pn.num("machine") as usize % 4;
    let lit = [pn.v(CLICK).abs() > 0.05, pn.on(GATE), pn.pick_of(HIT) + pn.pick_of(LAYER) > 0 || pn.on(NOTES), pn.on(CLIP)];
    for (k, name) in TABS.iter().enumerate() {
        let y = top + 7.0 + k as f32 * 27.5;
        let here = k == tab;
        let hit = pn.touch(("machine", k), pn.rect(24.0, y, 128.0, 25.0), Sense::click());
        if hit.clicked() {
            pn.set_num("machine", k as f32);
        }
        pn.fill(
            24.0,
            y,
            128.0,
            25.0,
            0.0,
            if here {
                YELLOW
            } else if hit.hovered() {
                rgb(0x343229)
            } else {
                rgb(0x232219)
            },
        );
        if here {
            pn.shape(&[(152.0, y), (165.0, y + 12.5), (152.0, y + 25.0)], YELLOW);
        }
        pn.title(34.0, y + 13.0, 16.0, Al::Left, if here { BLACK } else { CREAM }, name);
        pn.circle(140.0, y + 12.5, 4.0, if lit[k] { if here { RED } else { YELLOW } } else { ASH });
    }
    match tab {
        0 => {
            row(
                pn,
                &[
                    (CLICK, "Up or down"),
                    (CLICK_FIND, "Finds"),
                    (CLICK_FINE, "Fine"),
                    (CLICK_DECAY, "Decay"),
                    (CLICK_LOW, "From"),
                    (CLICK_HIGH, "To"),
                ],
                214.0,
                78.0,
            );
            about(
                pn,
                690.0,
                [
                    "Finds what jumps up at single",
                    "frequencies and moves only that:",
                    "the beater inside a drum, a pick",
                    "on a string, a crackle.",
                ],
            );
            gauge(pn, 930.0, pn.probe(AT_NOW + 4), 24.0, "dB moved");
        }
        1 => {
            power(pn, GATE);
            row(
                pn,
                &[
                    (GATE_LEVEL, "Opens at"),
                    (GATE_RANGE, "Closes by"),
                    (GATE_ATTACK, "Attack"),
                    (GATE_HOLD, "Hold"),
                    (GATE_RELEASE, "Release"),
                ],
                288.0,
                78.0,
            );
            row(pn, &[(KEY_LOW, "Hears from"), (KEY_HIGH, "Hears up to")], 712.0, 84.0);
            gauge(pn, 930.0, pn.probe(AT_NOW + 5), 48.0, "dB closed");
        }
        2 => {
            row(pn, &[(TRIG_LEVEL, "Hits above"), (TRIG_REST, "Waits"), (TRIG_SPREAD, "Feels level")], 208.0, 68.0);
            pn.line((392.0, top + 14.0), (392.0, top + 108.0), 1.0, ASH);
            pn.text(406.0, top + 15.0, 10.5, Al::Left, pn.th.dim, "Own drums");
            pn.pick_bare(HIT, 406.0, top + 24.0, 104.0);
            pn.pick_bare(LAYER, 406.0, top + 51.0, 104.0);
            pn.switch_named(NOTES, 406.0, top + 95.0, "Sends notes");
            row(
                pn,
                &[
                    (NOTE, "Note"),
                    (HIT_LEVEL, "Level 1"),
                    (LAYER_LEVEL, "Level 2"),
                    (HIT_PITCH, "Pitch"),
                    (HIT_DECAY, "Length"),
                    (HIT_TONE, "Bright"),
                    (HIT_VARY, "Alive"),
                    (KEEP, "Original"),
                ],
                550.0,
                55.5,
            );
            let count = pn.probe(AT_NOW + 8);
            pn.text(1000.0, top + 28.0, 10.0, Al::Mid, pn.th.dim, "Hits");
            pn.title(1000.0, top + 60.0, 32.0, Al::Mid, YELLOW, &format!("{count:.0}"));
        }
        _ => {
            power(pn, CLIP);
            row(pn, &[(DRIVE, "Drive"), (CEILING, "Ceiling"), (SOFT, "Soft")], 288.0, 78.0);
            about(
                pn,
                530.0,
                [
                    "Cuts the tips that a stronger attack",
                    "has made, at eight times the rate,",
                    "so that nothing new is heard but",
                    "loudness.",
                ],
            );
            gauge(pn, 930.0, pn.probe(AT_NOW + 6), 12.0, "dB cut off");
        }
    }
}

fn row(pn: &mut Panel, all: &[(P, &str)], x: f32, step: f32) {
    for (k, (p, name)) in all.iter().enumerate() {
        parts::short(pn, *p, name, x + k as f32 * step, 536.0, 24.0);
    }
}

fn about(pn: &Panel, x: f32, lines: [&str; 4]) {
    for (k, line) in lines.iter().enumerate() {
        pn.text(x, 518.0 + k as f32 * 17.0, 11.5, Al::Left, pn.th.dim, line);
    }
}

/// A big switch, like the ones that stop a machine.
fn power(pn: &mut Panel, p: P) {
    let on = pn.on(p);
    let (x, y) = (182.0, 502.0);
    let hit = pn.touch(("power", p as usize), pn.rect(x, y, 62.0, 84.0), Sense::click());
    if hit.clicked() {
        pn.set(p, !on as u8 as f32);
    }
    pn.fill(x, y, 62.0, 84.0, 3.0, rgb(0x050505));
    let (a, b) = if on { (YELLOW, rgb(0xd9b100)) } else { (rgb(0x3b392f), rgb(0x27261f)) };
    pn.grad(x + 4.0, y + 4.0, 54.0, 76.0, 2.0, if on { b } else { a }, if on { a } else { b });
    pn.title(x + 31.0, y + 42.0, 22.0, Al::Mid, if on { BLACK } else { pn.th.dim }, if on { "ON" } else { "OFF" });
}

fn gauge(pn: &mut Panel, x: f32, now: f32, all: f32, name: &'static str) {
    let now = pn.falling(name, now);
    pn.title(x + 44.0, 528.0, 30.0, Al::Mid, if now > 0.05 { YELLOW } else { ASH }, &format!("{now:.1}"));
    pn.text(x + 44.0, 553.0, 10.5, Al::Mid, pn.th.dim, name);
    for k in 0..12 {
        let on = now / all * 12.0 > k as f32 + 0.1;
        pn.fill(x + k as f32 * 7.4, 568.0, 5.4, 14.0, 0.0, if on { YELLOW } else { rgb(0x2c2a22) });
    }
}

fn stripes(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y, w, h, 0.0, BLACK);
    let n = (w / 22.0) as usize;
    for k in 0..n {
        let a = x + k as f32 * 22.0;
        pn.shape(&[(a + h, y), (a + h + 11.0, y), (a + 11.0, y + h), (a, y + h)], rgb(0xffe04a));
    }
}

fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x + 3.0, y + 4.0, w, h, 2.0, clear(rgb(0x6b5200), 0.45));
    pn.fill(x, y, w, h, 2.0, BLACK);
}

/// A dial that is one thick bar: up is more, down is less.
fn heavy(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    draw::arc(&pn.p, pn.at(x, y), r - 6.0, 0.375, 1.125, 12.0, rgb(0x2c2a22));
    let to = 0.375 + 0.75 * n;
    draw::arc(&pn.p, pn.at(x, y), r - 6.0, to.min(0.75), to.max(0.7501), 12.0, YELLOW);
    let c = parts::clock(to);
    pn.line((x + c.0 * (r - 15.0), y + c.1 * (r - 15.0)), (x + c.0 * (r + 4.0), y + c.1 * (r + 4.0)), 4.0, CREAM);
    parts::turn(pn, i, x, y, r);
    pn.title(x, y + 1.0, 25.0, Al::Mid, CREAM, &format!("{:+.0}", pn.v(i)).replace("+0", "0").replace("-0", "0"));
    pn.text(x, y + 20.0, 9.5, Al::Mid, pn.th.dim, "dB");
    pn.title(x, y + r + 14.0, 19.0, Al::Mid, YELLOW, pn.defs[i].name);
}

fn bands(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h);
    let used = pn.pick_of(BANDS_USED) + 1;
    let (sx, sw, sy) = (x + 12.0, w - 136.0, y + 12.0);
    let fx = |f: f32| sx + sw * ((f / 20.0).ln() / 1000f32.ln()).clamp(0.0, 1.0);
    let edges = [X1, X2, X3];
    let mut from = sx;
    for b in 0..used {
        let to = if b + 1 < used { fx(pn.v(edges[b])).max(from + 4.0) } else { sx + sw };
        let gain = pn.probe(AT_NOW + b);
        pn.fill(from, sy, to - from - 2.0, 24.0, 0.0, if b % 2 == 0 { YELLOW } else { rgb(0xc7a500) });
        // The band jumps with its gain.
        let hop = (gain / 24.0).clamp(-1.0, 1.0) * 12.0;
        pn.fill(
            from,
            sy + 12.0 - hop.max(0.0),
            to - from - 2.0,
            hop.abs(),
            0.0,
            if hop > 0.0 { clear(Color32::WHITE, 0.55) } else { clear(BLACK, 0.28) },
        );
        if to - from > 16.0 {
            pn.title((from + to) * 0.5 - 1.0, sy + 13.0, 15.0, Al::Mid, BLACK, &format!("{}", b + 1));
        }
        from = to;
    }
    for b in 0..used - 1 {
        let at = fx(pn.v(edges[b]));
        let hit = pn.touch(("edge", b), pn.rect(at - 8.0, sy - 4.0, 14.0, 36.0), Sense::click_and_drag());
        if hit.dragged() {
            let i = edges[b] as usize;
            let to = pn.v(i) * 1000f32.powf(hit.drag_delta().x / sw);
            pn.set(i, to);
        }
        let near = hit.hovered() || hit.dragged();
        pn.fill(at - 3.0, sy - 3.0, 4.0, 30.0, 0.0, if near { RED } else { CREAM });
        pn.shape(&[(at - 7.0, sy + 34.0), (at - 1.0, sy + 26.0), (at + 5.0, sy + 34.0)], if near { RED } else { CREAM });
        pn.text(
            at - 1.0,
            sy + 41.0,
            9.5,
            Al::Mid,
            if near { RED } else { pn.th.dim },
            &pn.defs[edges[b] as usize].text(pn.v(edges[b]), pn.defs),
        );
    }
    pn.text(x + w - 114.0, sy + 33.0, 10.0, Al::Left, pn.th.dim, "Bands");
    pn.choice(BANDS_USED, x + w - 115.0, sy, 104.0, 24.0);
    let step = w / 4.0;
    for b in 0..BANDS {
        let bx = x + b as f32 * step;
        let on = b < used;
        if b > 0 {
            pn.line((bx, y + 66.0), (bx, y + h - 12.0), 1.0, rgb(0x34322a));
        }
        if !on {
            pn.title(bx + step / 2.0, y + 150.0, 52.0, Al::Mid, rgb(0x25241d), &format!("{}", b + 1));
            continue;
        }
        let [a, s, g] = of_band(b);
        pn.title(bx + 14.0, y + 80.0, 26.0, Al::Left, YELLOW, &format!("{}", b + 1));
        let gain = pn.probe(AT_NOW + b);
        let (mx, my, mw) = (bx + 36.0, y + 76.0, step - 50.0);
        pn.fill(mx, my, mw, 8.0, 0.0, rgb(0x2c2a22));
        let t = (gain / 24.0).clamp(-1.0, 1.0) * mw * 0.5;
        pn.fill(mx + mw * 0.5 + t.min(0.0), my, t.abs(), 8.0, 0.0, if t > 0.0 { YELLOW } else { CREAM });
        pn.fill(mx + mw * 0.5 - 0.5, my - 2.0, 1.0, 12.0, 0.0, pn.th.dim);
        parts::short(pn, a, "Attack", bx + 38.0, y + 130.0, 23.0);
        parts::short(pn, s, "Sustain", bx + 102.0, y + 130.0, 23.0);
        // The level, as a bar from the middle.
        let n = pn.norm(g);
        let (lx, ly, lw) = (bx + 14.0, y + 206.0, step - 28.0);
        let zero = pn.defs[g].norm(0.0, pn.defs.len());
        let hit = pn.touch(("level", b), pn.rect(lx, ly - 10.0, lw, 30.0), Sense::click_and_drag());
        if hit.dragged() {
            pn.set_norm(g, (n + hit.drag_delta().x / lw).clamp(0.0, 1.0));
        }
        if hit.double_clicked() {
            pn.set(g, 0.0);
        }
        pn.fill(lx, ly, lw, 10.0, 0.0, rgb(0x2c2a22));
        pn.fill(lx + lw * n.min(zero), ly, lw * (n - zero).abs(), 10.0, 0.0, YELLOW);
        pn.fill(lx + lw * n - 2.0, ly - 3.0, 4.0, 16.0, 0.0, CREAM);
        pn.text(lx, ly + 25.0, 10.5, Al::Left, pn.th.dim, "Level");
        pn.text(lx + lw, ly + 25.0, 10.5, Al::Right, CREAM, &pn.defs[g].text(pn.v(g), pn.defs));
    }
}

fn waves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h);
    let frozen = pn.pick_of(VIEW) == 1;
    let next = pn.probe(AT_NEXT) as usize % COLUMNS;
    let step = (w - 16.0) / COLUMNS as f32;
    let mid = y + h * 0.56;
    let tall = |x: f32| x.min(1.25).powf(0.7) * h * 0.355;
    for db in [0.0, -12.0] {
        let t = tall(wright_dsp::db(db));
        for s in [-1.0, 1.0] {
            pn.line((x + 8.0, mid + s * t), (x + w - 8.0, mid + s * t), 1.0, rgb(0x2c2a22));
        }
        pn.text(x + w - 12.0, mid - t - 6.0, 9.0, Al::Right, ASH, &format!("{db:.0}"));
    }
    for k in 0..COLUMNS {
        let i = if frozen { k } else { (next + k) % COLUMNS };
        let (a, b, hit) = (pn.probe(AT_BEFORE + i), pn.probe(AT_AFTER + i), pn.probe(AT_HIT + i));
        let (ta, tb) = (tall(a).max(0.6), tall(b).max(0.6));
        let cx = x + 8.0 + k as f32 * step;
        // What is new is bright, what is gone stays as ash.
        pn.fill(cx, mid - ta, step, 2.0 * ta, 0.0, ASH);
        pn.fill(cx, mid - tb.min(ta), step, 2.0 * tb.min(ta), 0.0, rgb(0xd9b400));
        if tb > ta + 0.5 {
            pn.fill(cx, mid - tb, step, tb - ta, 0.0, rgb(0xffec80));
            pn.fill(cx, mid + ta, step, tb - ta, 0.0, rgb(0xffec80));
        }
        if hit > 0.0 {
            pn.fill(cx, y + 28.0, 1.0, h - 36.0, 0.0, clear(RED, 0.55));
            let s = 3.5 + 4.0 * hit;
            pn.shape(&[(cx - s, y + 24.0), (cx + s, y + 24.0), (cx, y + 24.0 + 1.5 * s)], RED);
        }
    }
    let line = pn.v(TRIG_LEVEL);
    if pn.num("machine") as usize % 4 == 2 {
        let t = tall(wright_dsp::db(line));
        for s in [-1.0, 1.0] {
            pn.line((x + 8.0, mid + s * t), (x + w - 8.0, mid + s * t), 1.0, clear(RED, 0.8));
        }
    }
    let mut lx = x + 14.0;
    for (name, color) in [("Before", ASH), ("After", rgb(0xd9b400)), ("Louder than before", rgb(0xffec80)), ("Hit", RED)] {
        pn.fill(lx, y + 9.0, 9.0, 9.0, 0.0, color);
        pn.text(lx + 14.0, y + 14.0, 10.5, Al::Left, pn.th.dim, name);
        lx += 30.0 + name.len() as f32 * 6.3;
    }
    pn.choice(VIEW, x + w - 176.0, y + 5.0, 168.0, 18.0);
}

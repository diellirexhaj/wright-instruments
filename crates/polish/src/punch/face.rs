//! The face of Punchwright: black on yellow, like the signs around heavy machines. Every hit is a
//! turned part: grey steel is what came in, yellow what goes out, and what was put on top shines.

use super::P::*;
use super::*;
use crate::parts;
use wright_core::face::light;

const YELLOW: Color32 = rgb(0xffd400);
const BLACK: Color32 = rgb(0x141414);
const CREAM: Color32 = rgb(0xf7f3e6);
const ASH: Color32 = rgb(0x5d594b);
const RED: Color32 = rgb(0xff4b2b);

const TABS: [&str; 4] = ["Clicks", "Gate", "Trigger", "Clipper"];

pub fn draw(pn: &mut Panel) {
    light::field(&pn.p, pn.rect(0.0, 0.0, 1060.0, 620.0), 0.0, 5, 5, |u, v| shade(YELLOW, 0.12 - 0.10 * u - 0.14 * v));
    stripes(pn, 0.0, 0.0, 1060.0, 9.0);
    waves(pn, 16.0, 20.0, 1028.0, 186.0);
    bands(pn, 16.0, 216.0, 560.0, 258.0);

    plate(pn, 586.0, 216.0, 250.0, 258.0);
    heavy(pn, ATTACK, 649.0, 284.0, 54.0);
    heavy(pn, SUSTAIN, 773.0, 284.0, 54.0);
    for (k, (p, name)) in
        [(LENGTH, "Hit lasts"), (TAIL, "Tail lasts"), (FIND, "Finds"), (AHEAD, "Ahead"), (LINK, "Link")].into_iter().enumerate()
    {
        parts::short(pn, p, name, 611.0 + k as f32 * [0.0, 53.0, 52.0, 50.0, 49.5][k], 420.0, 17.0);
    }
    pn.text(711.0, 388.0, 11.0, Al::Mid, pn.th.dim, "The same for all bands, on top of their own");

    plate(pn, 846.0, 216.0, 198.0, 258.0);
    pn.text(858.0, 231.0, 11.0, Al::Left, pn.th.dim, "Listen to");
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
            pn.text(406.0, top + 15.0, 11.0, Al::Left, pn.th.dim, "Own drums");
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
            pn.text(1000.0, top + 28.0, 11.0, Al::Mid, pn.th.dim, "Hits");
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
    pn.title(x + 44.0, 528.0, 30.0, Al::Mid, if now > 0.05 { YELLOW } else { rgb(0x8d8872) }, &format!("{now:.1}"));
    pn.text(x + 44.0, 553.0, 11.0, Al::Mid, pn.th.dim, name);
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

/// Black enamel on the yellow ground.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let r = pn.rect(x, y, w, h);
    light::haze(&pn.p, r.translate(vec2(4.0, 6.0)), 3.0, 9.0, clear(rgb(0x4a3800), 0.55));
    light::lit_box(&pn.p, r, 3.0, rgb(0x191814), 0.045);
}

/// A dial that is one thick bar: up is more, down is less.
fn heavy(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    let (c, to) = (pn.at(x, y), 0.375 + 0.75 * n);
    // A groove, the bar in it, and a black cap in the middle that throws a shadow on both.
    draw::arc(&pn.p, c, r - 7.0, 0.375, 1.125, 16.0, rgb(0x060605));
    draw::arc(&pn.p, c, r - 6.4, 0.378, 1.122, 13.0, rgb(0x2a281f));
    if (n - 0.5).abs() > 0.002 {
        let (a, b) = (to.min(0.75), to.max(0.75));
        draw::arc(&pn.p, c, r - 7.0, a, b, 21.0, clear(YELLOW, 0.16));
        draw::arc(&pn.p, c, r - 7.0, a, b, 13.0, rgb(0xe0b600));
        draw::arc(&pn.p, c, r - 4.0, a, b, 5.0, rgb(0xffe250));
    }
    light::shadow_round(&pn.p, c, r - 15.0, 10.0, 0.65);
    light::ball(&pn.p, c, r - 15.0, rgb(0x26251f), 0.0);
    light::rim_round(&pn.p, c, r - 15.0, 1.4, 0.30);
    let t = parts::clock(to);
    pn.line((x + t.0 * (r - 21.0), y + t.1 * (r - 21.0)), (x + t.0 * (r + 3.0), y + t.1 * (r + 3.0)), 7.0, rgb(0x100f0c));
    pn.line((x + t.0 * (r - 20.0), y + t.1 * (r - 20.0)), (x + t.0 * (r + 2.0), y + t.1 * (r + 2.0)), 4.0, CREAM);
    parts::turn(pn, i, x, y, r);
    pn.title(x, y - 3.0, 28.0, Al::Mid, CREAM, &format!("{:+.0}", pn.v(i)).replace("+0", "0").replace("-0", "0"));
    pn.text(x, y + 18.0, 11.0, Al::Mid, rgb(0xb5b09a), "dB");
    pn.title(x, y + r + 10.0, 20.0, Al::Mid, YELLOW, pn.defs[i].name);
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
        let c = if b % 2 == 0 { YELLOW } else { rgb(0xc7a500) };
        pn.grad(from, sy, to - from - 2.0, 24.0, 0.0, shade(c, 0.22), shade(c, -0.14));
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
            sy + 42.0,
            11.0,
            Al::Mid,
            if near { RED } else { pn.th.dim },
            &pn.defs[edges[b] as usize].text(pn.v(edges[b]), pn.defs),
        );
    }
    pn.text(x + w - 114.0, sy + 34.0, 11.0, Al::Left, pn.th.dim, "Bands");
    pn.choice(BANDS_USED, x + w - 115.0, sy, 104.0, 24.0);
    let step = w / 4.0;
    for b in 0..BANDS {
        let bx = x + b as f32 * step;
        let on = b < used;
        // Every band is a drawer of its own.
        let drawer = pn.rect(bx + 6.0, y + 62.0, step - 12.0, h - 70.0);
        if on {
            light::shadow(&pn.p, drawer, 3.0, 6.0, 0.6);
            light::lit_box(&pn.p, drawer, 3.0, rgb(0x2a2821), 0.05);
        } else {
            pn.p.rect_filled(drawer, 3.0, rgb(0x100f0c));
            light::inner_shadow(&pn.p, drawer, 3.0, 8.0, 0.6);
        }
        if !on {
            pn.title(bx + step / 2.0, y + 150.0, 52.0, Al::Mid, rgb(0x2b2920), &format!("{}", b + 1));
            continue;
        }
        let [a, s, g] = of_band(b);
        pn.title(bx + 14.0, y + 80.0, 26.0, Al::Left, YELLOW, &format!("{}", b + 1));
        let gain = pn.probe(AT_NOW + b);
        let (mx, my, mw) = (bx + 36.0, y + 76.0, step - 50.0);
        pn.fill(mx, my, mw, 8.0, 0.0, rgb(0x0c0b09));
        let t = (gain / 24.0).clamp(-1.0, 1.0) * mw * 0.5;
        if t.abs() > 1.0 {
            let r = pn.rect(mx + mw * 0.5 + t.min(0.0), my, t.abs(), 8.0);
            light::haze(&pn.p, r, 1.0, 9.0, clear(if t > 0.0 { YELLOW } else { CREAM }, 0.35));
        }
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
        pn.fill(lx, ly, lw, 10.0, 0.0, rgb(0x0c0b09));
        pn.fill(lx + lw * n.min(zero), ly, lw * (n - zero).abs(), 10.0, 0.0, YELLOW);
        let grip = pn.rect(lx + lw * n - 4.0, ly - 5.0, 8.0, 20.0);
        light::shadow(&pn.p, grip, 2.0, 5.0, 0.7);
        light::lit_box(&pn.p, grip, 2.0, CREAM, 0.10);
        pn.fill(lx + lw * n - 0.75, ly - 3.0, 1.5, 16.0, 0.0, BLACK);
        pn.text(lx, ly + 25.0, 11.0, Al::Left, pn.th.dim, "Level");
        pn.text(lx + lw, ly + 25.0, 11.0, Al::Right, CREAM, &pn.defs[g].text(pn.v(g), pn.defs));
    }
}

/// What a drum would look like after this plugin, for as long as nothing has been heard: gives before
/// and after at a time in seconds, with a hit every half second.
fn example(pn: &Panel) -> impl Fn(f32) -> (f32, f32) + use<> {
    let long = |p: P, least: f32| least * 12f32.powf(pn.defs[p as usize].norm(pn.v(p), pn.defs.len()));
    let (hit_long, tail_long) = (long(LENGTH, 0.012), long(TAIL, 0.08));
    let used = pn.pick_of(BANDS_USED) + 1;
    let mean = |k: usize| (0..used).map(|b| pn.v(of_band(b)[k])).sum::<f32>() / used as f32;
    let (attack, sustain) = (pn.v(ATTACK) + mean(0), pn.v(SUSTAIN) + mean(1));
    move |t| {
        let t = t % 0.5;
        let body = if t < 0.012 { 1.0 } else { 0.62 * (-(t - 0.012) / 0.13).exp() + 0.30 * (-(t - 0.012) / 0.02).exp() };
        let hit = (-t / hit_long).exp();
        let tail = (1.0 - hit) * (-(t - 0.1).max(0.0) / tail_long).exp();
        (0.62 * body, 0.62 * body * wright_dsp::db(attack * hit + sustain * tail))
    }
}

/// The light on a turned part. `v` goes from -1 at its upper edge to 1 at the lower one, `slope`
/// is how quickly it gets thicker towards the right.
fn turned(color: Color32, v: f32, slope: f32) -> Color32 {
    let n = light::p3(-slope, -v, (1.0 - v * v).max(0.0).sqrt()).unit();
    let k = n.dot(light::p3(-0.42, 0.62, 0.66)).max(0.0);
    let near = n.dot(light::p3(-0.25, 0.37, 0.90)).max(0.0);
    let shine = if near > 0.8 { near.powi(22) } else { 0.0 };
    // From below comes a little light that the ground throws back.
    let back = (v - 0.72).max(0.0) * 0.9;
    let c = light::lit(color, 0.36 + 0.84 * k + back);
    between(c, Color32::WHITE, 0.55 * shine)
}

fn waves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plate(pn, x, y, w, h);
    let frozen = pn.pick_of(VIEW) == 1;
    let next = pn.probe(AT_NEXT) as usize % COLUMNS;
    let (left, wide) = (x + 8.0, w - 46.0);
    let step = wide / (COLUMNS - 1) as f32;
    let pit = pn.rect(left, y + 30.0, wide, h - 38.0);
    light::field(&pn.p, pit, 0.0, 2, 5, |_, v| between(rgb(0x100f0c), rgb(0x2b291f), v));
    let mid = y + 30.0 + (h - 38.0) * 0.5;
    let tall = |x: f32| x.min(1.25).powf(0.7) * h * 0.335;
    for db in [0.0, -12.0] {
        let t = tall(wright_dsp::db(db));
        for s in [-1.0, 1.0] {
            pn.line((left, mid + s * t), (left + wide, mid + s * t), 1.0, rgb(0x3a372c));
        }
    }
    let at = |k: usize| if frozen { k } else { (next + k) % COLUMNS };
    let heard = (0..2 * COLUMNS).any(|i| pn.probe(i) > 2e-4);
    let grown = pn.smooth("example", if heard { 0.0 } else { 1.0 }, 0.25);
    let drum = example(pn);
    // How thick the part is at every place: what came, what goes. A thin rod is left in silence.
    let all: Vec<(f32, f32)> = (0..COLUMNS)
        .map(|k| {
            let (a, b) = if heard {
                (pn.probe(AT_BEFORE + at(k)), pn.probe(AT_AFTER + at(k)))
            } else {
                let (a, b) = drum(k as f32 / COLUMNS as f32 * 2.5);
                (a * grown, b * grown)
            };
            (tall(a).max(2.0), tall(b).max(2.0))
        })
        .collect();
    // How steep the part is at a place, as a step of the table below.
    const STEEP: usize = 25;
    let slope = |k: usize, of: fn(&(f32, f32)) -> f32| -> usize {
        let (a, b) = (k.saturating_sub(2), (k + 2).min(COLUMNS - 1));
        let s = (of(&all[b]) - of(&all[a])) / (step * (b - a) as f32);
        ((s / 1.6).clamp(-1.0, 1.0) * 12.0 + 12.5) as usize
    };
    // The light on both metals, worked out once for every row and steepness.
    const RINGS: [f32; 8] = [-1.0, -0.86, -0.62, -0.32, 0.0, 0.4, 0.78, 1.0];
    let table = |c: Color32| -> [[Color32; STEEP]; RINGS.len()] {
        std::array::from_fn(|j| std::array::from_fn(|s| turned(c, RINGS[j], (s as f32 - 12.0) / 12.0 * 1.12)))
    };
    let (grey, yellow) = (table(rgb(0x8d8a80)), table(rgb(0xf0c400)));
    let steel: Vec<usize> = (0..COLUMNS).map(|k| slope(k, |q| q.0)).collect();
    let gold: Vec<usize> = (0..COLUMNS).map(|k| slope(k, |q| q.1)).collect();
    let px = |k: usize| left + k as f32 * step;
    let clip = pn.p.clone();
    pn.p = pn.p.with_clip_rect(pit.intersect(pn.p.clip_rect()));
    // Every hit throws light on the wall behind it, the more of it the harder it has become.
    let hits: Vec<(f32, f32)> = (0..COLUMNS)
        .filter(|k| if heard { pn.probe(AT_HIT + at(*k)) > 0.0 } else { k % (COLUMNS / 5) == 0 })
        .map(|k| {
            let more = all[k..(k + 14).min(COLUMNS)].iter().map(|q| q.1 - q.0).fold(0.0, f32::max);
            let loud = all[k..(k + 14).min(COLUMNS)].iter().map(|q| q.1).fold(0.0, f32::max);
            (px(k) + 10.0, (0.16 * loud / tall(1.0) + 0.85 * (more / 22.0).min(1.0)) * if heard { 1.0 } else { grown })
        })
        .collect();
    const FLASH: [(f32, f32); 7] = [(-1.0, 0.10), (-0.72, 0.42), (-0.38, 0.85), (0.0, 1.0), (0.38, 0.85), (0.72, 0.42), (1.0, 0.10)];
    let wall = |k: usize| left + wide * k as f32 / 79.0;
    let bright: Vec<f32> = (0..80).map(|k| hits.iter().map(|(hx, s)| s * (-((wall(k) - hx) / 52.0).powi(2)).exp()).sum()).collect();
    parts::weave(&pn.p, 80, FLASH.len(), |k, j| {
        let (v, high) = FLASH[j];
        (pn.at(wall(k), mid + v * (h - 38.0) * 0.5), clear(rgb(0xffb700), (0.62 * high * bright[k]).min(0.62)))
    });
    // Its shadow on the wall behind, soft at the lower edge.
    parts::weave(&pn.p, COLUMNS, 3, |k, j| {
        let t = all[k].0.max(all[k].1);
        let down = [0.0, t * 0.9, t + 11.0][j];
        (pn.at(px(k) + 7.0, mid + 9.0 + down), light::tone([-0.55, -0.55, 0.0][j]))
    });
    // What came in, as grey steel.
    parts::weave(&pn.p, COLUMNS, RINGS.len(), |k, j| {
        let (v, t) = (RINGS[j], all[k].0);
        if t < all[k].1 {
            // The yellow one hides it.
            return (pn.at(px(k), mid + v * t), Color32::BLACK);
        }
        (pn.at(px(k), mid + v * t), grey[j][steel[k]])
    });
    // What goes out. Where it is thicker than before, the new part shines.
    parts::weave(&pn.p, COLUMNS, RINGS.len() + 4, |k, j| {
        let (before, after) = all[k];
        let core = before.min(after);
        let (v, c) = match j {
            0 => (-after, None),
            1 => (-core, None),
            10 => (core, None),
            11 => (after, None),
            _ => (RINGS[j - 2] * core, Some(yellow[j - 2][gold[k]])),
        };
        let c = c.unwrap_or_else(|| shade(rgb(0xfff3a6), 0.10 - 0.32 * (v / after + 0.3).max(0.0)));
        (pn.at(px(k), mid + v), c)
    });
    if heard {
        for k in 0..COLUMNS {
            let hit = pn.probe(AT_HIT + at(k));
            if hit > 0.0 {
                // A punch that came down on it.
                let (cx, s) = (px(k), 5.0 + 4.0 * hit);
                pn.fill(cx - 0.5, y + 34.0, 1.0, h - 42.0, 0.0, clear(RED, 0.60));
                pn.shape(&[(cx - s, y + 30.0), (cx, y + 30.0), (cx, y + 31.0 + 1.6 * s)], shade(RED, 0.25));
                pn.shape(&[(cx, y + 30.0), (cx + s, y + 30.0), (cx, y + 31.0 + 1.6 * s)], shade(RED, -0.25));
            }
        }
    }
    if pn.num("machine") as usize % 4 == 2 {
        let t = tall(wright_dsp::db(pn.v(TRIG_LEVEL)));
        for s in [-1.0, 1.0] {
            pn.line((left, mid + s * t), (left + wide, mid + s * t), 1.5, RED);
        }
    }
    pn.p = clip;
    light::inner_shadow(&pn.p, pit, 0.0, 14.0, 0.5);
    for db in [0.0, -12.0] {
        pn.text(x + w - 10.0, mid - tall(wright_dsp::db(db)), 11.0, Al::Right, pn.th.dim, &format!("{db:.0}"));
    }
    if !heard {
        pn.text(
            left + 10.0,
            y + h - 19.0,
            11.5,
            Al::Left,
            CREAM,
            "An example: this is what these settings do to a drum. Play something to see your own hits.",
        );
    }
    let mut lx = x + 14.0;
    for (name, color) in [("Before", rgb(0x8d8a80)), ("After", rgb(0xf0c400)), ("Louder than before", rgb(0xfff3a6)), ("Hit", RED)] {
        pn.fill(lx, y + 11.0, 9.0, 9.0, 0.0, color);
        pn.text(lx + 14.0, y + 16.0, 11.0, Al::Left, pn.th.dim, name);
        lx += 32.0 + name.len() as f32 * 6.6;
    }
    pn.choice(VIEW, x + w - 184.0, y + 3.0, 176.0, 24.0);
}

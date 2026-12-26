//! The face of Esswright: soft pink plastic, puffy like a pillow. The dark window shows the last
//! seconds of the voice as a ribbon of satin; every s that was heard is pink there, and what is
//! taken off it flies away as dust. Breaths are mint, pops are orange.

use super::P::*;
use super::*;
use crate::parts;
use wright_core::face::light;

const PINK: Color32 = rgb(0xff6fb5);
const LILAC: Color32 = rgb(0xb79be8);
const MINT: Color32 = rgb(0x7fe3c4);
const ORANGE: Color32 = rgb(0xffb36b);
const MILK: Color32 = rgb(0xf4e6fa);

pub fn draw(pn: &mut Panel) {
    pn.th.dim = rgb(0x745487);
    history(pn, 20.0, 16.0, 604.0, 226.0);
    pillow(pn, 694.0, 82.0, 56.0);
    spectrum(pn, 764.0, 16.0, 216.0, 226.0);

    let top = 258.0;
    card(pn, 20.0, top, 372.0, 314.0);
    pn.choice(MODE, 35.0, top + 14.0, 342.0, 27.0);
    big(pn, THRESHOLD, 98.0, top + 110.0, 45.0);
    big(pn, RANGE, 222.0, top + 110.0, 45.0);
    parts::short(pn, SURE, "Must be noise", 332.0, top + 87.0, 24.0);
    pn.pick_bare(VOICE, 268.0, top + 146.0, 114.0);
    let split = pn.pick_of(MODE) == 1;
    for (k, p) in [LOW, HIGH, SPLIT].into_iter().enumerate() {
        pn.knob(p, 66.0 + k as f32 * 76.0, top + 224.0, 23.0);
    }
    if !split {
        pn.text(218.0, top + 274.0, 11.0, Al::Mid, pn.th.dim, "only for the highs");
    }
    pn.switch_named(FOLLOW, 278.0, top + 206.0, "Follows the");
    pn.text(310.0, top + 220.0, 11.0, Al::Left, pn.th.dim, "level of the");
    pn.text(310.0, top + 234.0, 11.0, Al::Left, pn.th.dim, "voice");
    pn.text(
        36.0,
        top + 296.0,
        11.0,
        Al::Left,
        pn.th.dim,
        [
            "Everything gets quieter for a moment",
            "Only what is above the split gets quieter",
            "Only the loudest places of the s itself are cut",
        ][pn.pick_of(MODE).min(2)],
    );

    section(
        pn,
        404.0,
        top,
        HARSH,
        PINK,
        "Harsh notes between the words and the s",
        &[(HARSH_LEVEL, "Above"), (HARSH_RANGE, "Range"), (HARSH_LOW, "From"), (HARSH_HIGH, "To")],
        AT_NOW + 4,
    );
    section(
        pn,
        404.0,
        top + 107.0,
        BREATH,
        MINT,
        "Air between the words",
        &[(BREATH_FIND, "Finds"), (BREATH_RANGE, "Range"), (BREATH_FADE, "Fade")],
        AT_NOW + 5,
    );
    section(
        pn,
        404.0,
        top + 214.0,
        POP,
        ORANGE,
        "Bursts of p and b",
        &[(POP_FIND, "Finds"), (POP_RANGE, "Range"), (POP_FREQ, "Below")],
        AT_NOW + 6,
    );

    card(pn, 748.0, top, 232.0, 314.0);
    for (k, (p, name)) in [(ATTACK, "Attack"), (HOLD, "Hold"), (RELEASE, "Release"), (AHEAD, "Ahead")].into_iter().enumerate() {
        parts::short(pn, p, name, 782.0 + k as f32 * 55.0, top + 38.0, 19.0);
    }
    parts::way_buttons(pn, 0, 762.0, top + 80.0, 204.0, 24.0);
    pn.pick_bare(LISTEN, 764.0, top + 148.0, 200.0);
    pn.pick_bare(PLACE, 764.0, top + 177.0, 200.0);
    pn.slider(LINK, 766.0, top + 220.0, 92.0);
    pn.slider(TRIM, 872.0, top + 220.0, 92.0);
    pn.slider(MIX, 766.0, top + 254.0, 198.0);
    pn.switch(SIDE, 766.0, top + 293.0);
    pn.led(957.0, top + 293.0, 4.0, MINT, pn.probe(AT_NOW + 7));
}

/// A puffy piece of plastic.
fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    light::haze(&pn.p, pn.rect(x + 3.0, y + 8.0, w, h), 20.0, 15.0, clear(rgb(0x6b3f8a), 0.34));
    // The soft box alone may leave a pixel open where its triangles meet.
    pn.fill(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 18.0, rgb(0xf4e5f6));
    pn.grad(x, y, w, h, 20.0, rgb(0xfdf3fd), rgb(0xecd8f0));
    pn.fill(x + 16.0, y + 3.0, w - 32.0, 3.0, 1.5, clear(Color32::WHITE, 0.85));
    light::rim(&pn.p, pn.rect(x, y, w, h), 20.0, 2.0, 0.12);
}

fn section(pn: &mut Panel, x: f32, y: f32, on: P, color: Color32, about: &str, knobs: &[(P, &str)], now: usize) {
    let w = 332.0;
    card(pn, x, y, w, 100.0);
    let lit = pn.on(on);
    // A button like a sweet that lights up while it works.
    let r = 15.0;
    let hit = pn.touch(("sweet", on as usize), pn.rect(x + 12.0, y + 12.0, 96.0, 60.0), Sense::click());
    if hit.clicked() {
        pn.set(on, !lit as u8 as f32);
    }
    let work = if lit { (pn.probe(now) / 6.0).clamp(0.0, 1.0) } else { 0.0 };
    let body = if lit { color } else { rgb(0xd9c5e0) };
    pn.glow(x + 32.0, y + 33.0, r * (1.4 + 1.2 * work), clear(if lit { color } else { rgb(0x7a4f96) }, 0.35 + 0.4 * work));
    draw::disc(&pn.p, pn.at(x + 32.0, y + 30.0), r, |a, t| shade(body, 0.12 - 0.30 * t * (a * std::f32::consts::TAU).sin().max(0.0)));
    pn.fill(x + 25.0, y + 19.0, 14.0, 6.0, 3.0, clear(Color32::WHITE, 0.6));
    pn.title(x + 54.0, y + 30.0, 13.5, Al::Left, if lit { pn.th.ink } else { pn.th.dim }, pn.defs[on as usize].name);
    // Two short lines about what it is for.
    let cut = about[..about.len().min(20)].rfind(' ').filter(|_| about.len() > 20).unwrap_or(about.len());
    pn.text(x + 17.0, y + 62.0, 11.0, Al::Left, pn.th.dim, &about[..cut]);
    pn.text(x + 17.0, y + 75.0, 11.0, Al::Left, pn.th.dim, about[cut..].trim());
    let step = 50.0;
    let first = x + w - 32.0 - step * (knobs.len() as f32 - 1.0);
    for (k, (p, name)) in knobs.iter().enumerate() {
        parts::short(pn, *p, name, first + k as f32 * step, y + 40.0, 19.0);
    }
}

/// A large knob made of soft plastic with its value inside.
fn big(pn: &mut Panel, p: P, x: f32, y: f32, r: f32) {
    let i = p as usize;
    let n = pn.norm(i);
    pn.glow(x, y + 9.0, r * 1.35, clear(rgb(0x7a4f96), 0.45));
    draw::disc(&pn.p, pn.at(x, y), r, |a, t| shade(rgb(0xf08cc0), 0.22 - 0.16 * t - 0.16 * t * (a * std::f32::consts::TAU).sin()));
    draw::disc(&pn.p, pn.at(x, y + 1.0), r * 0.72, |a, t| shade(rgb(0xf7a3cf), 0.10 + 0.14 * t * (a * std::f32::consts::TAU).sin()));
    // A row of beads around it, lit up to where it stands.
    for k in 0..=20 {
        let t = k as f32 / 20.0;
        let c = parts::clock(0.375 + 0.75 * t);
        let lit = t <= n + 0.001;
        pn.circle(x + c.0 * (r + 9.0), y + c.1 * (r + 9.0), if lit { 2.8 } else { 2.0 }, if lit { pn.th.accent } else { rgb(0xd3b9dc) });
    }
    let c = parts::clock(0.375 + 0.75 * n);
    pn.circle(x + c.0 * r * 0.86, y + c.1 * r * 0.86, 4.5, Color32::WHITE);
    parts::turn(pn, i, x, y, r);
    pn.title(x, y + 1.0, 17.0, Al::Mid, rgb(0x5a1f47), pn.defs[i].text(pn.v(i), pn.defs).trim_end_matches(" dB"));
    pn.text(x, y + 16.0, 11.0, Al::Mid, rgb(0x8a3a6c), "dB");
    pn.text(x, y + r + 21.0, 12.0, Al::Mid, pn.th.ink, pn.defs[i].name);
}

/// The letter that swells when it hears an s.
fn pillow(pn: &mut Panel, x: f32, y: f32, r: f32) {
    let sure = pn.falling("sure", pn.probe(AT_NOW + 2));
    let cut = pn.falling("cut", pn.probe(AT_NOW + 3));
    let r = r * (0.90 + 0.10 * sure);
    let body = between(rgb(0xd6c3e6), PINK, sure);
    light::halo(&pn.p, pn.at(x + 3.0, y + 8.0), r, r * 0.34, clear(rgb(0x6b3f8a), 0.42));
    light::corona(&pn.p, pn.at(x, y), r, r * 0.5, clear(PINK, 0.55 * sure));
    // Soft plastic: it never gets grey, the side away from the light is only a deeper pink.
    let deep = between(rgb(0x9a78b8), rgb(0xc23a86), sure);
    draw::disc(&pn.p, pn.at(x, y), r, |a, t| {
        let toward = -((a - 0.67) * std::f32::consts::TAU).cos() * t;
        let c = between(body, deep, (0.18 + 0.62 * toward).clamp(0.0, 1.0));
        shade(c, (0.10 - 0.55 * toward).clamp(0.0, 0.6))
    });
    light::halo(&pn.p, pn.at(x - r * 0.34, y - r * 0.50), 2.0, r * 0.40, Color32::from_white_alpha(150));
    pn.title(x + 2.0, y + 4.0, r * 1.15, Al::Mid, shade(body, -0.45), "S");
    pn.title(x, y, r * 1.15, Al::Mid, Color32::WHITE, "S");
    pn.title(x, y + 76.0, 20.0, Al::Mid, pn.th.ink, &format!("{:.1} dB", -cut).replace("-0.0", "0.0"));
    for (k, name) in ["Highs", "Noise"].into_iter().enumerate() {
        let t = pn.falling(name, pn.probe(AT_NOW + k));
        let by = y + 103.0 + k as f32 * 24.0;
        pn.text(x - 48.0, by, 11.0, Al::Left, pn.th.dim, name);
        pn.fill(x - 10.0, by - 4.0, 58.0, 8.0, 4.0, rgb(0xd3bcdc));
        pn.fill(x - 10.0, by - 4.0, 58.0 * t.clamp(0.14, 1.0), 8.0, 4.0, pn.th.accent);
    }
}

fn screen(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    // Let into the plastic: a light edge below, a shadow above.
    let r = pn.rect(x, y, w, h);
    light::rim(&pn.p, r.expand(2.0), 22.0, 2.0, -0.20);
    light::field(&pn.p, r, 20.0, 5, 6, |u, v| {
        let near = (-((u - 0.5) * 2.0).powi(2) - ((v - 0.54) * 2.4).powi(2)).exp();
        between(rgb(0x211233), rgb(0x46295f), near)
    });
}

fn glass(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    let r = pn.rect(x, y, w, h);
    light::inner_shadow(&pn.p, r, 20.0, 18.0, 0.55);
    light::gloss(&pn.p, r, 20.0, 0.10);
}

fn history(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let next = pn.probe(AT_NEXT) as usize % COLUMNS;
    let (left, wide) = (x + 14.0, w - 28.0);
    let mid = y + h * 0.54;
    let tall = |db: f32| ((db + 62.0) / 62.0).clamp(0.0, 1.0) * h * 0.40;
    let place = |k: usize| left + wide * k as f32 / (COLUMNS - 1) as f32;
    let at = |k: usize, row: usize| pn.probe((next + k) % COLUMNS + row * COLUMNS);
    // The level, a little smoothed, so that single waves of a deep voice do not show.
    let level: Vec<f32> = (0..COLUMNS)
        .map(|k| {
            let near = |d: usize| at((k + d).saturating_sub(1).min(COLUMNS - 1), 0);
            wright_dsp::to_db((0.25 * near(0) + 0.5 * near(1) + 0.25 * near(2)).max(1e-6))
        })
        .collect();
    let before: Vec<f32> = level.iter().map(|l| tall(*l).max(0.8)).collect();
    let after: Vec<f32> = level.iter().enumerate().map(|(k, l)| tall(l - at(k, 2) - at(k, 3)).max(0.8)).collect();
    // What was heard at each moment: voice, s, breath or pop.
    let kind = |k: usize| {
        if at(k, 4) > 1.0 {
            3
        } else if at(k, 3) > 1.0 {
            2
        } else if at(k, 1) > 0.35 {
            1
        } else {
            0
        }
    };
    const SATIN: [Color32; 4] = [LILAC, rgb(0xff9fce), MINT, ORANGE];
    let look: Vec<Color32> = (0..COLUMNS).map(|k| SATIN[kind(k)]).collect();
    // Its shadow on the wall behind.
    let wall = pn.p.with_clip_rect(pn.rect(left, y, wide, h).intersect(pn.p.clip_rect()));
    parts::weave(&wall, COLUMNS, 3, |k, j| {
        let t = before[k];
        (pn.at(place(k) + 6.0, mid + 10.0 + [0.0, t * 0.92, t + 12.0][j]), light::tone([-0.42, -0.42, 0.0][j] * (t / 12.0).min(1.0)))
    });
    // What was there and is taken off.
    parts::weave(&pn.p, COLUMNS, 5, |k, j| {
        let lost = if kind(k) == 2 { MINT } else { PINK };
        let a = ((before[k] - after[k]) / 3.0).clamp(0.0, 1.0);
        (pn.at(place(k), mid + before[k] * [-1.0, -0.8, 0.0, 0.8, 1.0][j]), clear(lost, a * [0.16, 0.42, 0.5, 0.42, 0.16][j]))
    });
    // The ribbon: light from above lies on its upper half, and its edges shine a little.
    const FOLD: [(f32, f32); 9] = [
        (-1.0, 0.42),
        (-0.93, 0.10),
        (-0.72, 0.34),
        (-0.45, 0.12),
        (-0.1, -0.22),
        (0.25, -0.44),
        (0.66, -0.60),
        (0.93, -0.46),
        (1.0, 0.02),
    ];
    parts::weave(&pn.p, COLUMNS, FOLD.len(), |k, j| {
        let (v, lamp) = FOLD[j];
        let near = ((after[(k + 1).min(COLUMNS - 1)] - after[k.saturating_sub(1)]) * 0.02).clamp(-0.2, 0.2);
        let lamp = lamp - near * v;
        let c = if lamp > 0.0 { shade(look[k], lamp) } else { between(look[k], rgb(0x35145c), -1.15 * lamp) };
        (pn.at(place(k), mid + v * after[k]), c)
    });
    for s in [-1.0, 1.0] {
        let edge: Vec<_> = (0..COLUMNS).map(|k| (place(k), mid + s * after[k])).collect();
        pn.path(&edge, 1.3, if s < 0.0 { rgb(0xefe2ff) } else { rgb(0xb596e6) });
    }
    // Dust: it rises from the s it belonged to, higher the older it is.
    let dust = |id: usize, n: usize| (((id * 7 + n * 131 + 17) as f32) * 0.618_034).fract();
    for k in (0..COLUMNS).filter(|k| before[*k] - after[*k] > 1.2) {
        let id = (next + k) % COLUMNS;
        let age = 1.0 - k as f32 / (COLUMNS - 1) as f32;
        for n in 0..2 {
            let (a, b) = (dust(id, n), dust(id, n + 2));
            let up = after[k] + (before[k] - after[k]) * a + age * (14.0 + 46.0 * b) + 3.0 * b;
            let left = (1.0 - age * 1.15).max(0.0);
            if left > 0.02 && up < h * 0.54 - 32.0 {
                let s = if n == 0 { -1.0 } else { 1.0 };
                let c = if kind(k) == 2 { MINT } else { rgb(0xff9fce) };
                pn.circle(place(k) + 14.0 * (b - 0.5) * age, mid + s * up, 0.8 + 1.1 * a, clear(c, 0.85 * left));
            }
        }
    }
    // The threshold, which can be dragged.
    let offset = if pn.on(FOLLOW) {
        let u = pn.probe(AT_NOW + 8);
        if u == 0.0 { 0.0 } else { (u - hear::NORMAL).clamp(-40.0, 20.0) }
    } else {
        0.0
    };
    let line = tall(pn.v(THRESHOLD) + offset);
    let hit = pn.touch("line", pn.rect(left, mid - line - 7.0, wide, 14.0), Sense::click_and_drag());
    if hit.dragged() {
        let to = pn.v(THRESHOLD) - hit.drag_delta().y / (h * 0.40) * 62.0;
        pn.set(THRESHOLD, to.clamp(-60.0, 0.0));
    }
    let near = hit.hovered() || hit.dragged();
    for s in [-1.0, 1.0] {
        for k in 0..48 {
            pn.fill(
                left + k as f32 * wide / 48.0,
                mid + s * line - 0.75,
                wide / 48.0 * 0.55,
                1.5,
                0.7,
                clear(MILK, if near { 0.9 } else { 0.45 }),
            );
        }
    }
    if near {
        pn.text(left + 6.0, mid - line - 11.0, 11.0, Al::Left, MILK, &pn.defs[THRESHOLD as usize].text(pn.v(THRESHOLD), pn.defs));
    }
    glass(pn, x, y, w, h);
    let mut lx = x + 20.0;
    for (name, color) in [("Voice", LILAC), ("S, taken away", PINK), ("Breath", MINT), ("Pop", ORANGE)] {
        pn.circle(lx, y + 17.0, 4.0, color);
        pn.text(lx + 9.0, y + 17.0, 11.0, Al::Left, clear(MILK, 0.8), name);
        lx += 32.0 + name.len() as f32 * 6.2;
    }
    pn.text(x + w - 18.0, y + 17.0, 11.0, Al::Right, clear(MILK, 0.72), "the last 2.7 seconds");
}

fn spectrum(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let (left, wide) = (x + 10.0, w - 20.0);
    let (bottom, top) = (y + h - 22.0, y + 32.0);
    // From 500 Hz up, where everything here happens.
    let (lo, octaves) = (500.0f32, 5.35f32);
    let fx = |f: f32| left + wide * ((f / lo).log2() / octaves).clamp(0.0, 1.0);
    let shift = hear::shift(pn.pick_of(VOICE));
    for f in [1000.0, 2000.0, 5000.0, 10_000.0] {
        pn.text(fx(f), y + h - 12.0, 11.0, Al::Mid, clear(MILK, 0.75), &format!("{:.0}k", f / 1000.0));
        pn.line((fx(f), top), (fx(f), bottom), 1.0, clear(MILK, 0.08));
    }
    if pn.on(HARSH) {
        let (a, b) = (fx(pn.v(HARSH_LOW)), fx(pn.v(HARSH_HIGH)));
        pn.fill(a, top, (b - a).max(1.0), bottom - top, 4.0, clear(ORANGE, 0.14));
    }
    let (a, b) = (fx(pn.v(LOW) * shift), fx(pn.v(HIGH) * shift));
    pn.fill(a, top, (b - a).max(1.0), bottom - top, 4.0, clear(PINK, 0.20));
    let mut mist = Vec::new();
    let mut cut = Vec::new();
    for k in 0..SHOWN {
        let f = crate::spectral::place_hz(k, SHOWN);
        if f < lo {
            continue;
        }
        let db = pn.probe(AT_SOUND + k);
        let t = ((db + 3.0 * (f / 1000.0).log2() + 84.0) / 74.0).clamp(0.0, 1.0) * wright_dsp::span(db, -100.0, -84.0, 0.0, 1.0);
        mist.push(pn.at(fx(f), bottom - t * (bottom - top)));
        cut.push((fx(f), top + (pn.probe(AT_CUT + k) / 24.0).clamp(0.0, 1.0) * (bottom - top)));
    }
    // Everything between the two lines is looked at, so it is pink there.
    let ground = pn.at(0.0, bottom).y;
    let (low, high) = (pn.at(a, 0.0).x, pn.at(b, 0.0).x);
    parts::weave(&pn.p, mist.len(), 4, |k, j| {
        let q = mist[k];
        let c = if q.x > low && q.x < high { rgb(0xff8fc6) } else { LILAC };
        let tall = ground - q.y;
        (
            pos2(q.x, q.y + [0.0, 5.0f32.min(tall), tall * 0.5 + 2.0f32.min(tall * 0.5), tall][j]),
            clear(shade(c, [0.45, 0.05, -0.1, -0.3][j]), [0.95, 0.85, 0.55, 0.18][j]),
        )
    });
    if pn.pick_of(MODE) == 2 || pn.on(HARSH) {
        pn.path(&cut, 1.8, PINK);
    }
    glass(pn, x, y, w, h);
    for (p, at, name) in [(LOW, a, "from"), (HIGH, b, "to")] {
        let hit = pn.touch(("edge", p as usize), pn.rect(at - 8.0, top, 16.0, bottom - top), Sense::click_and_drag());
        if hit.dragged() {
            let to = pn.v(p) * 2f32.powf(hit.drag_delta().x / wide * octaves);
            pn.set(p, to.clamp(if p == LOW { 1500.0 } else { 3000.0 }, if p == LOW { 16_000.0 } else { 20_000.0 }));
        }
        let near = hit.hovered() || hit.dragged();
        pn.line((at, top), (at, bottom), if near { 2.5 } else { 1.5 }, PINK);
        let grip = pn.at(at, (top + bottom) * 0.5);
        light::shadow_round(&pn.p, grip, 6.5, 6.0, 0.5);
        light::ball(&pn.p, grip, if near { 8.0 } else { 6.5 }, PINK, 0.7);
        if near {
            pn.text(x + w / 2.0, y + 17.0, 11.0, Al::Mid, MILK, &format!("{name} {}", pn.defs[p as usize].text(pn.v(p) * shift, pn.defs)));
        }
    }
    if pn.pick_of(MODE) == 1 {
        let s = fx(pn.v(SPLIT));
        pn.line((s, top), (s, bottom), 1.2, clear(MINT, 0.8));
        pn.text(s, top - 7.0, 11.0, Al::Mid, MINT, "split");
    }
}

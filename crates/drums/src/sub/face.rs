//! The face of Subwright: the wave bent into a ring that breathes with the sound,
//! and around it an arc for each layer.

use super::P::*;
use super::{DEFS, in_key};
use wright_core::face::*;

const VIOLET: Color32 = rgb(0x8b5cff);
const PINK: Color32 = rgb(0xff5c8a);
const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/// The arcs leave a gap at the bottom.
const FROM: f32 = 0.375;
const ROUND: f32 = 0.75;

pub fn draw(pn: &mut Panel) {
    ring(pn, 560.0, 226.0);
    sub(pn, 16.0, 12.0);
    middle(pn, 16.0, 232.0);
    top(pn, 786.0, 12.0);
    dirt(pn, 786.0, 232.0);
    let y = 462.0;
    playing(pn, 16.0, y);
    envelope(pn, 384.0, y);
    filter(pn, 644.0, y);
    duck(pn, 862.0, y);
}

fn card(pn: &Panel, x: f32, y: f32, w: f32, h: f32, name: &str, color: Color32) {
    pn.grad(x, y, w, h, 14.0, rgb(0x18181f), rgb(0x101014));
    pn.frame(x, y, w, h, 14.0, 1.0, pn.th.line);
    pn.circle(x + 18.0, y + 19.0, 4.0, color);
    pn.title(x + 30.0, y + 19.0, 14.0, Al::Left, pn.th.ink, name);
}

fn spot(cx: f32, cy: f32, r: f32, turn: f32) -> (f32, f32) {
    let a = turn * std::f32::consts::TAU;
    (cx + r * a.cos(), cy + r * a.sin())
}

fn bow(pn: &Panel, cx: f32, cy: f32, r: f32, from: f32, to: f32, width: f32, color: Color32) {
    let n = ((to - from).abs() * 120.0) as usize + 2;
    let points: Vec<(f32, f32)> = (0..=n).map(|k| spot(cx, cy, r, from + (to - from) * k as f32 / n as f32)).collect();
    pn.path(&points, width, color);
}

fn ring(pn: &mut Panel, cx: f32, cy: f32) {
    let th = pn.th;
    let env = pn.probe(0).clamp(0.0, 1.0);
    let env = pn.falling("env", env);
    let down = pn.probe(4).clamp(0.0, 1.0);
    let beat = env * (1.0 - down);
    // The core: brighter and larger the louder the low part is.
    for (r, a) in [(210.0, 0.10), (150.0, 0.18), (100.0, 0.30)] {
        pn.glow(cx, cy, r * (0.75 + 0.35 * beat), clear(VIOLET, a * (0.25 + beat)));
    }
    for k in 0..5 {
        let t = (pn.time as f32 * 0.35 + k as f32 / 5.0).fract();
        pn.ring(cx, cy, 70.0 + 62.0 * t, 1.0, clear(th.accent, 0.35 * beat * (1.0 - t)));
    }
    draw::disc(&pn.p, pn.at(cx, cy), 58.0 + 12.0 * beat, |_, t| between(rgb(0x2a1f4d), rgb(0x0d0b16), t));
    // Five rounds of the wave, so that a pure sub is a flower and dirt gives it teeth.
    let points: Vec<(f32, f32)> = (0..=640)
        .map(|k| {
            let x = pn.probe(100 + (k * 2) % 256);
            let far = 34.0 * x.signum() * (x.abs() / 0.35).min(1.4).powf(0.6);
            spot(cx, cy, 104.0 + far, k as f32 / 640.0 - 0.25)
        })
        .collect();
    pn.ring(cx, cy, 104.0, 1.0, clear(th.ink, 0.10));
    pn.path(&points, 6.0, clear(th.accent, 0.16));
    pn.path(&points, 2.0, between(th.dim, th.accent, 0.3 + 0.7 * env.sqrt()));
    let f = pn.probe(1);
    if f > 5.0 && env > 0.002 {
        let note = 69.0 + 12.0 * (f / 440.0).log2();
        let k = note.round();
        pn.title(
            cx,
            cy - 8.0,
            32.0,
            Al::Mid,
            th.ink,
            &format!("{}{}", NOTES[(k as i32).rem_euclid(12) as usize], (k as i32).div_euclid(12) - 1),
        );
        pn.text(cx, cy + 18.0, 12.0, Al::Mid, th.accent, &format!("{f:.1} Hz"));
        pn.text(cx, cy + 34.0, 10.0, Al::Mid, th.dim, &format!("{:+.0} ct", (note - k) * 100.0));
    } else {
        pn.title(cx, cy - 2.0, 20.0, Al::Mid, th.dim, "Play");
        pn.text(cx, cy + 18.0, 10.5, Al::Mid, th.dim, "any key");
    }
    // The arcs.
    let mut near_one = None;
    let r = pn.touch("arcs", pn.rect(cx - 212.0, cy - 212.0, 424.0, 424.0), Sense::click_and_drag());
    let at = r.interact_pointer_pos().or(r.hover_pos()).map(|q| q - pn.origin);
    let arcs = [(SUB, 156.0, th.accent, "SUB"), (MID, 178.0, VIOLET, "MIDDLE"), (TOP, 200.0, PINK, "TOP")];
    if r.drag_started() || r.is_pointer_button_down_on() && pn.num("arc") == 0.0 {
        if let Some(q) = at {
            let d = (q.x - cx).hypot(q.y - cy);
            let k = arcs.iter().position(|a| (a.1 - d).abs() < 11.0).map_or(9.0, |k| k as f32 + 1.0);
            pn.set_num("arc", k);
        }
    } else if !r.is_pointer_button_down_on() && !r.dragged() {
        pn.set_num("arc", 0.0);
    }
    for (k, (p, radius, color, name)) in arcs.into_iter().enumerate() {
        let held = pn.num("arc") as usize == k + 1;
        if held && let Some(q) = at {
            let turn = ((q.y - cy).atan2(q.x - cx) / std::f32::consts::TAU - FROM).rem_euclid(1.0);
            // In the gap the nearer end counts.
            let n = if turn > ROUND + 0.5 * (1.0 - ROUND) { 0.0 } else { (turn / ROUND).min(1.0) };
            pn.set_norm(p as usize, n);
        }
        let near = held || at.is_some_and(|q| pn.num("arc") == 0.0 && ((q.x - cx).hypot(q.y - cy) - radius).abs() < 11.0);
        if near {
            near_one = Some(p);
        }
        let n = pn.norm(p);
        bow(pn, cx, cy, radius, FROM, FROM + ROUND, if near { 11.0 } else { 9.0 }, rgb(0x1b1b22));
        if n > 0.003 {
            bow(pn, cx, cy, radius, FROM, FROM + ROUND * n, 6.0, clear(color, 0.35));
            bow(pn, cx, cy, radius, FROM, FROM + ROUND * n, 3.0, color);
        }
        let e = spot(cx, cy, radius, FROM + ROUND * n);
        pn.circle(e.0, e.1, if near { 7.5 } else { 6.0 }, rgb(0x0a0a0d));
        pn.circle(e.0, e.1, if near { 5.5 } else { 4.0 }, if n > 0.003 { color } else { th.dim });
        let s = spot(cx, cy, radius, FROM + 0.004);
        pn.text(s.0 + 9.0, s.1 + 9.0, 9.5, Al::Left, if near { th.ink } else { color }, name);
    }
    if let Some(p) = near_one {
        pn.text(cx, cy + 74.0, 11.0, Al::Mid, th.ink, &DEFS[p as usize].text(pn.v(p), DEFS));
    }
    pn.knob(PRESS, cx - 178.0, cy + 186.0, 17.0);
    pn.knob(LEVEL, cx + 178.0, cy + 186.0, 17.0);
}

fn sub(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 318.0, 212.0, "Sub", pn.th.accent);
    pn.knobs(&[SHAPE as usize, LEAN as usize, START as usize, FINE as usize], x + 44.0, y + 62.0, 19.0, 77.0);
    pn.knobs(&[DROP as usize, DROP_TIME as usize, DROP_BOW as usize], x + 44.0, y + 152.0, 19.0, 77.0);
    // The fall of the pitch.
    let (gx, gy, gw, gh) = (x + 240.0, y + 126.0, 66.0, 56.0);
    pn.fill(gx, gy, gw, gh, 6.0, pn.th.glass);
    let (d, t0, b) = (pn.v(DROP) / 60.0, pn.v(DROP_TIME), 1.0 + 3.0 * pn.v(DROP_BOW));
    let curve = |t: f32| {
        let f = (-t * 3.0 / t0).exp();
        f.powf(1.0 / b) * f
    };
    let points: Vec<(f32, f32)> =
        (0..=33).map(|k| (gx + 2.0 * k as f32, gy + gh - 6.0 - (gh - 12.0) * d.sqrt() * curve(k as f32 / 33.0 * 0.3))).collect();
    pn.path(&points, 1.8, pn.th.accent);
    let now = pn.probe(3).clamp(0.0, 1.0);
    if now > 0.01 {
        let k = (0..34).find(|k| curve(*k as f32 / 33.0 * 0.3) <= now).unwrap_or(33);
        pn.circle(points[k].0, points[k].1, 3.5, pn.th.ink);
    }
}

fn middle(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 318.0, 222.0, "Middle", VIOLET);
    pn.pick_bare(MID_KIND, x + 176.0, y + 9.0, 130.0);
    pn.knobs(&[MID_TUNE as usize, MID_COLOR as usize, MID_WIDE as usize, MID_DECAY as usize], x + 44.0, y + 70.0, 19.0, 77.0);
    pn.knobs(&[MID_CUT as usize, MID_PEAK as usize, MID_ENV as usize], x + 44.0, y + 160.0, 19.0, 77.0);
    let level = pn.probe(5).clamp(0.0, 1.0);
    for k in 0..12 {
        let lit = level * 12.0 > k as f32;
        pn.fill(x + 256.0, y + 188.0 - k as f32 * 5.0, 36.0, 3.0, 1.5, if lit { VIOLET } else { rgb(0x24242d) });
    }
}

fn top(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 318.0, 212.0, "Top", PINK);
    pn.pick_bare(TOP_KIND, x + 176.0, y + 9.0, 130.0);
    let names = crate::beat::voice::MODELS[pn.pick_of(TOP_KIND).min(19)].knobs;
    let all = [
        (TOP_TUNE, "Tuning"),
        (TOP_DECAY, "Decay"),
        (TOP_PUNCH, names[0]),
        (TOP_COLOR, names[1]),
        (TOP_NOISE, names[2]),
        (TOP_BEND, names[3]),
    ];
    for (k, (p, name)) in all.into_iter().enumerate() {
        let (kx, ky) = (x + 44.0 + (k % 4) as f32 * 77.0, y + 64.0 + (k / 4) as f32 * 88.0);
        let th = pn.th;
        let (_, near) = pn.bare_knob(th.knob, th.cap, p as usize, kx, ky, 19.0);
        let text = if near { DEFS[p as usize].text(pn.v(p), DEFS) } else { name.into() };
        pn.text(kx, ky + 32.0, 11.0, Al::Mid, if near { th.accent } else { th.dim }, &text);
    }
    pn.switch(TOP_KEY, x + 178.0, y + 152.0);
}

fn dirt(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 318.0, 222.0, "Dirt", rgb(0xff9a3c));
    pn.pick_bare(DIRT_KIND, x + 176.0, y + 9.0, 130.0);
    pn.knobs(&[DIRT as usize, DIRT_TONE as usize, CLEAN as usize, DIRT_MIX as usize], x + 44.0, y + 70.0, 19.0, 77.0);
    pn.line((x + 14.0, y + 124.0), (x + 304.0, y + 124.0), 1.0, pn.th.line);
    pn.text(x + 18.0, y + 138.0, 10.5, Al::Left, pn.th.ink, "For small speakers");
    pn.knobs(&[HARM as usize, HARM_COLOR as usize, HARM_HIGH as usize], x + 44.0, y + 174.0, 17.0, 84.0);
    // The overtones that are added, as lines over the low note.
    let (odd, high, h) = (pn.v(HARM_COLOR), pn.v(HARM_HIGH), pn.v(HARM));
    let up = 0.25 + 0.75 * high;
    for (k, level) in [1.0, (1.0 - odd) * h, odd * h, (1.0 - odd) * up * h, odd * up * h].into_iter().enumerate() {
        let lx = x + 262.0 + k as f32 * 10.0;
        let tall = 44.0 * level.sqrt();
        pn.fill(lx, y + 200.0 - tall, 5.0, tall.max(2.0), 2.0, if k == 0 { pn.th.accent } else { rgb(0xff9a3c) });
    }
}

fn playing(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 360.0, 186.0, "Playing", pn.th.ink);
    pn.pick(MODE, x + 14.0, y + 50.0, 104.0);
    pn.pick(SLIDE, x + 126.0, y + 50.0, 104.0);
    pn.pick(LENGTH, x + 238.0, y + 50.0, 108.0);
    pn.pick(ROOT, x + 14.0, y + 94.0, 64.0);
    pn.pick(SCALE, x + 84.0, y + 94.0, 146.0);
    pn.switch(LOW, x + 240.0, y + 105.0);
    pn.knobs(&[GLIDE as usize, BOW as usize, TOUCH as usize], x + 38.0, y + 146.0, 14.0, 72.0);
    pn.slider(OCTAVE, x + 238.0, y + 148.0, 106.0);
    // The keys of the scale.
    let root = pn.pick_of(ROOT);
    if root > 0 {
        let scale = pn.pick_of(SCALE);
        for k in 0..12 {
            let on = in_key(48 + k, root, scale) == 48 + k;
            pn.circle(x + 168.0 + k as f32 * 15.0, y + 20.0, if on { 4.5 } else { 2.0 }, if on { pn.th.accent } else { pn.th.dim });
        }
    }
}

fn envelope(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 252.0, 186.0, "Length", pn.th.accent);
    let (gx, gy, gw, gh) = (x + 14.0, y + 36.0, 224.0, 58.0);
    pn.fill(gx, gy, gw, gh, 8.0, pn.th.glass);
    // Drawn with a time that is squeezed, so that a click and ten seconds both fit.
    let (a, h, d, s) = (pn.v(ATTACK), pn.v(HOLD), pn.v(DECAY), pn.v(SUSTAIN).powi(2));
    let level = |t: f32| {
        if t < a {
            t / a
        } else if t < a + h {
            1.0
        } else {
            s + (1.0 - s) * (-6.9 * (t - a - h) / d).exp()
        }
    };
    let points: Vec<(f32, f32)> = (0..=75)
        .map(|k| (k, (k as f32 / 75.0).powi(3) * 8.0))
        .map(|(k, t)| (gx + k as f32 / 75.0 * gw, gy + gh - 5.0 - (gh - 12.0) * level(t).max(0.0).sqrt()))
        .collect();
    let screen: Vec<_> = points.iter().map(|q| pn.at(q.0, q.1)).collect();
    draw::under(&pn.p, &screen, pn.at(0.0, gy + gh).y, clear(pn.th.accent, 0.28), clear(pn.th.accent, 0.02));
    pn.path(&points, 1.8, pn.th.accent);
    pn.knobs(&[ATTACK as usize, HOLD as usize, DECAY as usize, SUSTAIN as usize, RELEASE as usize], x + 30.0, y + 132.0, 16.0, 48.0);
}

fn filter(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 210.0, 186.0, "Filter", rgb(0x4cc9ff));
    pn.pick_bare(FILTER, x + 104.0, y + 9.0, 94.0);
    pn.knob(CUT, x + 56.0, y + 64.0, 18.0);
    pn.knob(PEAK, x + 152.0, y + 64.0, 18.0);
    pn.knob(SWEEP, x + 56.0, y + 140.0, 18.0);
    pn.knob(SWEEP_TIME, x + 152.0, y + 140.0, 18.0);
}

fn duck(pn: &mut Panel, x: f32, y: f32) {
    card(pn, x, y, 242.0, 186.0, "Duck", PINK);
    pn.pick(DUCK_FROM, x + 14.0, y + 50.0, 124.0);
    if pn.pick_of(DUCK_FROM) == 0 {
        pn.pick(DUCK_RATE, x + 146.0, y + 50.0, 82.0);
    } else {
        pn.text(x + 146.0, y + 61.0, 10.0, Al::Left, pn.th.dim, "silent keys");
    }
    pn.knobs(&[DUCK as usize, DUCK_LEN as usize, DUCK_BOW as usize], x + 40.0, y + 104.0, 17.0, 60.0);
    let (gx, gy, gw, gh) = (x + 14.0, y + 146.0, 214.0, 30.0);
    pn.fill(gx, gy, gw, gh, 6.0, pn.th.glass);
    let (amount, long, b) = (pn.v(DUCK), pn.v(DUCK_LEN), 0.4 + 2.6 * pn.v(DUCK_BOW));
    let points: Vec<(f32, f32)> = (0..=70)
        .map(|k| (gx + k as f32 / 70.0 * gw, gy + 4.0 + (gh - 8.0) * amount * (1.0 - k as f32 / 70.0 * 1.05 / long).max(0.0).powf(b)))
        .collect();
    pn.path(&points, 1.8, PINK);
    let down = pn.probe(4);
    pn.fill(x + 212.0, y + 90.0 + 34.0 * down, 8.0, 34.0 * (1.0 - down), 3.0, PINK);
}

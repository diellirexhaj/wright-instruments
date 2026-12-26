//! The window of Vocodewright: a tin robot. Every band is a pair of teeth in front of a lamp: the
//! voice pulls them apart, and the light of the synth gets out. The eyes are gauges, the ears turn
//! its throat, and the songs it knows hang on its chest as cards.

use super::P::*;
use super::{BEAT, CHORDS, KINDS, LEARNED, OWN, ROOTS, TONE, seen, start_beat, start_kinds, start_own, start_roots};
use crate::kit::called;
use egui::epaint::Mesh;
use wright_core::NOTES as TWELVE;
use wright_core::face::light::{Camera, Scene, p3};
use wright_core::face::*;

const TIN: Color32 = rgb(0x9cc7b8);
const DARK: Color32 = rgb(0x15282a);
const CREAM: Color32 = rgb(0xf2e6c9);
const RED: Color32 = rgb(0xd8432f);
const AMBER: Color32 = rgb(0xf0b429);

pub fn draw(pn: &mut Panel) {
    wall(pn);
    voice(pn);
    synth(pn);
    head(pn);
    machine(pn);
    chest(pn);
    behind(pn);
}

/// The wallpaper of a kitchen in which such a robot would have stood: stars and boomerangs.
fn wall(pn: &Panel) {
    for k in 0..46 {
        let (col, row) = (k % 12, k / 12);
        let x = 36.0 + col as f32 * 96.0 + if row % 2 == 0 { 0.0 } else { 48.0 };
        let y = 6.0 + row as f32 * 216.0 + (col * 37 % 23) as f32 * 4.0;
        let color = clear([rgb(0x5fa79b), rgb(0xd9785f), rgb(0xd8a93a)][k % 3], 0.38);
        if k % 2 == 0 {
            for j in 0..4 {
                let a = j as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
                let long = if j % 2 == 0 { 17.0 } else { 10.0 };
                pn.line((x - a.cos() * long, y - a.sin() * long), (x + a.cos() * long, y + a.sin() * long), 1.6, color);
            }
            pn.circle(x, y, 3.4, color);
        } else {
            let turn = k as f32 * 0.9;
            let on = |a: f32, r: f32| (x + (turn + a).cos() * r, y + (turn + a).sin() * r);
            pn.shape(&[on(-1.0, 20.0), on(-0.2, 9.0), on(0.0, 7.0), on(0.0, 1.0), on(-1.3, 5.0)], color);
            pn.shape(&[on(1.0, 20.0), on(1.3, 5.0), on(0.0, 1.0), on(0.0, 7.0), on(0.2, 9.0)], color);
        }
    }
}

/// A sheet of tin with a rounded edge that catches the light, held by rivets.
fn plate(pn: &Panel, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32) {
    let r = pn.rect(x, y, w, h);
    light::shadow(&pn.p, r, round, 9.0, 0.45);
    light::lit_box(&pn.p, r, round, color, 0.11);
    light::rim(&pn.p, r.shrink(2.0), round - 1.0, 2.2, 0.30);
    pn.frame(x, y, w, h, round, 1.0, clear(DARK, 0.55));
    for (a, b) in [(x + 11.0, y + 11.0), (x + w - 11.0, y + 11.0), (x + 11.0, y + h - 11.0), (x + w - 11.0, y + h - 11.0)] {
        pn.circle(a, b + 1.2, 3.8, clear(Color32::BLACK, 0.4));
        pn.circle(a, b, 3.6, shade(color, -0.1));
        pn.circle(a - 0.8, b - 1.0, 1.9, clear(Color32::WHITE, 0.5));
    }
}

/// A stamped name on a strip of tape.
fn tape(pn: &Panel, x: f32, y: f32, text: &str) {
    let w = 14.0 + text.len() as f32 * 7.4;
    pn.fill(x, y, w, 17.0, 1.5, DARK);
    pn.write(Face::Typewriter, x + w / 2.0, y + 8.5, 11.0, Al::Mid, CREAM, text);
}

fn dial(pn: &mut Panel, p: super::P, x: f32, y: f32, r: f32, name: &str) {
    let (_, near) = pn.bare_knob(Knob::Plastic, CREAM, p as usize, x, y, r);
    let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
    pn.text(x, y + r + 11.0, 11.0, Al::Mid, if near { rgb(0x9c1f10) } else { DARK }, &text);
}

fn voice(pn: &mut Panel) {
    plate(pn, 16.0, 12.0, 206.0, 310.0, 10.0, rgb(0x86b5a6));
    tape(pn, 32.0, 22.0, "VOICE");
    for (k, (p, name)) in
        [(GATE, "Gate"), (EVEN, "Evenly loud"), (HISS, "S and T"), (HISS_FROM, "S from"), (VOICE, "Own voice"), (LEAK, "Synth alone")]
            .into_iter()
            .enumerate()
    {
        dial(pn, p, 70.0 + (k % 2) as f32 * 98.0, 72.0 + (k / 2) as f32 * 72.0, 19.0, name);
    }
    pn.text(119.0, 268.0, 11.0, Al::Mid, DARK, "S and T come from");
    pn.choice(HISS_KIND, 32.0, 278.0, 174.0, 24.0);
}

fn synth(pn: &mut Panel) {
    plate(pn, 898.0, 12.0, 206.0, 310.0, 10.0, rgb(0x86b5a6));
    tape(pn, 914.0, 22.0, "SYNTH");
    pn.pick_bare(SOURCE, 976.0, 20.0, 114.0);
    let side = pn.probe(seen::SIDE);
    if pn.pick_of(SOURCE) != 0 {
        let (color, text) = if side > 1.5 {
            (rgb(0x1c6b3c), "second input: sound")
        } else if side > 0.5 {
            (DARK, "second input: silent")
        } else {
            (rgb(0x9c1f10), "no second input, own synth")
        };
        pn.text(1001.0, 52.0, 11.0, Al::Mid, color, text);
    }
    let all = [
        (SAW, "Saw"),
        (PULSE, "Pulse"),
        (WIDTH, "Width"),
        (SUB, "Below"),
        (NOISE, "Noise"),
        (UNISON, "Unison"),
        (DETUNE, "Detune"),
        (SPREAD, "Spread"),
        (SYN_ATTACK, "In"),
        (SYN_RELEASE, "Out"),
        (GLIDE, "Glide"),
        (BEND, "Bend"),
        (VIBRATO, "Vibrato"),
        (VIB_RATE, "Speed"),
    ];
    for (k, (p, name)) in all.into_iter().enumerate() {
        let row = k / 4;
        let shift = if row == 3 { 48.0 } else { 0.0 };
        dial(pn, p, 929.0 + shift + (k % 4) as f32 * 48.0, 82.0 + row as f32 * 62.0, 14.0, name);
    }
}

fn head(pn: &mut Panel) {
    // Neck and antenna first, they are behind.
    pn.grad(500.0, 316.0, 120.0, 24.0, 2.0, shade(TIN, -0.45), shade(TIN, -0.6));
    // The ears: throat and stretch.
    for (x, p, name) in [(262.0, SHIFT, "Throat"), (858.0, STRETCH, "Stretch")] {
        // A coil leads to the ear, and the ear is a round box of red tin.
        let ear = pn.rect(x - 31.0, 90.0, 62.0, 132.0);
        light::shadow(&pn.p, ear, 22.0, 9.0, 0.5);
        light::lit_box(&pn.p, ear, 22.0, rgb(0xb93422), 0.16);
        light::rim(&pn.p, ear.shrink(3.0), 19.0, 2.0, 0.35);
        light::halo(&pn.p, pn.at(x, 143.0), 27.0, 7.0, clear(Color32::BLACK, 0.45));
        let (_, near) = pn.bare_knob(Knob::Plastic, CREAM, p as usize, x, 143.0, 26.0);
        let text = if near { pn.defs[p as usize].text(pn.v(p), pn.defs) } else { name.to_owned() };
        pn.text(x, 195.0, 11.5, Al::Mid, rgb(0xfff6e2), &text);
    }
    plate(pn, 290.0, 12.0, 540.0, 310.0, 34.0, TIN);
    pn.fill(306.0, 126.0, 508.0, 1.5, 0.0, clear(DARK, 0.25));
    pn.fill(306.0, 127.5, 508.0, 1.0, 0.0, clear(Color32::WHITE, 0.35));
    let hear = pn.probe(seen::HEAR);
    let sung = pn.falling("out", pn.probe(seen::OUT).min(1.0));
    let frozen = pn.on(FREEZE);
    eye(pn, 402.0, 72.0, hear, "VOICE", frozen);
    eye(pn, 718.0, 72.0, sung.sqrt(), "SPEECH", frozen);
    // The nose lights up with every s.
    let s = pn.probe(seen::HISS);
    pn.led(560.0, 44.0, 9.0, RED, s);
    pn.text(560.0, 64.0, 11.0, Al::Mid, DARK, "S, T, K");
    let r = pn.touch("freeze", pn.rect(505.0, 80.0, 110.0, 30.0), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let down = if frozen { 2.0 } else { 0.0 };
    let ice = rgb(0x8fd8ec);
    pn.fill(505.0, 83.0, 110.0, 28.0, 6.0, clear(DARK, 0.7));
    pn.grad(
        505.0,
        79.0 + down,
        110.0,
        28.0,
        6.0,
        if frozen { ice } else { CREAM },
        shade(if frozen { ice } else { CREAM }, if r.hovered() { -0.08 } else { -0.2 }),
    );
    pn.title(560.0, 93.0 + down, 14.0, Al::Mid, DARK, if frozen { "FROZEN" } else { "FREEZE" });
    if r.clicked() {
        pn.set(FREEZE, !frozen as u8 as f32);
    }
    mouth(pn, 320.0, 138.0, 480.0, 156.0);
}

fn eye(pn: &Panel, x: f32, y: f32, value: f32, name: &str, frozen: bool) {
    let c = pn.at(x, y);
    light::shadow_round(&pn.p, c, 50.0, 9.0, 0.45);
    light::ball(&pn.p, c, 51.0, rgb(0xc9d6d0), 0.5);
    light::rim_round(&pn.p, c, 45.5, 4.0, -0.55);
    // A lamp behind the paper gets brighter with the needle.
    let lamp = if frozen { rgb(0xe2f8ff) } else { rgb(0xfff3c9) };
    let paper = if frozen { rgb(0x9fcfdd) } else { rgb(0xe6cf95) };
    let bright = 0.45 + 0.55 * value.clamp(0.0, 1.0);
    draw::disc(&pn.p, c, 43.0, |_, t| between(lamp, paper, (t * t * (1.6 - bright)).clamp(0.0, 1.0)));
    light::corona(&pn.p, c, 43.0, -9.0, clear(Color32::BLACK, 0.20));
    let on = |a: f32, r: f32| (x + a.sin() * r, y + 14.0 - a.cos() * r);
    let angle = |t: f32| (t - 0.5) * 1.9;
    for k in 0..=10 {
        let t = k as f32 / 10.0;
        let hot = t > 0.75;
        pn.line(
            on(angle(t), 40.0),
            on(angle(t), if k % 5 == 0 { 32.0 } else { 36.0 }),
            if hot { 2.2 } else { 1.3 },
            if hot { RED } else { DARK },
        );
    }
    pn.text(x, y + 30.0, 11.0, Al::Mid, DARK, name);
    pn.line(on(angle(value.clamp(0.0, 1.0)), 38.0), (x, y + 14.0), 2.0, DARK);
    pn.circle(x, y + 14.0, 5.0, RED);
    pn.circle(x - 1.2, y + 12.6, 1.8, clear(Color32::WHITE, 0.6));
    // Glass.
    light::halo(&pn.p, c + vec2(-15.0, -21.0), 7.0, 17.0, clear(Color32::WHITE, 0.42));
}

fn mouth(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let lips = pn.rect(x - 7.0, y - 7.0, w + 14.0, h + 14.0);
    light::lit_box(&pn.p, lips, 24.0, rgb(0x6f9a8d), -0.16);
    light::rim(&pn.p, lips, 24.0, 2.0, -0.45);
    let field = pn.rect(x, y, w, h);
    pn.fill(x, y, w, h, 18.0, rgb(0x0a1213));
    let n = (pn.probe(seen::BANDS) as usize).clamp(8, 64);
    let middle = y + h / 2.0;
    let inner = w - 24.0;
    let step = inner / n as f32;
    let bands = pn.pick_of(MODE) == 0;
    let sway = pn.sway(field);
    let whole = pn.p.clone();
    pn.p = whole.with_clip_rect(field.shrink(1.0).intersect(whole.clip_rect()));
    // One unit is one point, so a band stays above its place in the tone line.
    let cam = Camera::new(pn.at(x + w / 2.0, middle), 1.0).turn(0.10 * sway.x, 0.10 * sway.y).away(1100.0);
    let mut lamps = Scene::new(cam);
    let mut teeth = Scene::new(cam);
    (teeth.gloss, teeth.ambient) = (0.55, 0.34);
    let mut glows = Mesh::default();
    let half = h / 2.0;
    for k in 0..n {
        let level = pn.probe(seen::LEVEL + k).clamp(0.0, 1.0);
        // A mouth is widest in its middle, and the row of teeth is an arch.
        let t = (k as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let room = (half - 14.0) * (1.0 - 0.30 * t * t * t * t);
        let gap = 1.2 + level * room;
        let mid = -inner / 2.0 + (k as f32 + 0.5) * step;
        let bow = -34.0 * t * t;
        let hot = between(rgb(0xd8432f), rgb(0xffd05a), level);
        let (core, rim) = (between(rgb(0xff8a2a), rgb(0xfff6d6), 1.4 * level), between(rgb(0x8f1d0c), rgb(0xff9a2a), 1.2 * level));
        for side in [-1.0f32, 1.0] {
            let (a, b) = (mid - step * 0.5, mid + step * 0.5);
            lamps.plain(
                [p3(a, 0.0, -30.0), p3(b, 0.0, -30.0), p3(b, side * (gap + 7.0), -30.0), p3(a, side * (gap + 7.0), -30.0)],
                [core, core, rim, rim],
            );
            // The tooth: a rounded front in three strips, and its cut end in the light of the lamp.
            let tin = between(rgb(0xe4ebe6), hot, 0.10 * level);
            let (from, to) = (side * gap, side * (half + 4.0));
            let cut = (step * 0.16).min(4.0);
            let wide = step * 0.5 - (step * 0.05).min(0.8);
            let (l, r) = (mid - wide, mid + wide);
            // Its end is rounded off, more so where it is wide.
            let tip = from + side * cut * 1.5;
            let quad = |s: &mut Scene, x: [f32; 2], z: [f32; 2], c: Color32| {
                s.quad([p3(x[0], tip, bow + z[0]), p3(x[1], tip, bow + z[1]), p3(x[1], to, bow + z[1]), p3(x[0], to, bow + z[0])], c);
            };
            quad(&mut teeth, [l, l + cut], [-cut * 1.4, 0.0], tin);
            quad(&mut teeth, [l + cut, r - cut], [0.0, 0.0], shade(tin, -0.10 * t - 0.16 * t.abs()));
            quad(&mut teeth, [r - cut, r], [0.0, -cut * 1.4], shade(tin, -0.25));
            // The end shines in the light of the lamp, and some of it creeps up the tooth.
            let (bright, none) = (between(rgb(0xe8651c), rgb(0xffe6a0), level), Color32::TRANSPARENT);
            let mid_tone = between(shade(tin, -0.30), bright, 0.25 + 0.6 * level);
            let far = tip + side * (5.0 + 28.0 * level);
            let warm = clear(rgb(0xff8a30), 0.25 + 0.50 * level);
            teeth.bias = -3.0;
            teeth.plain(
                [p3(l + cut, from, bow), p3(r - cut, from, bow), p3(r, tip, bow), p3(l, tip, bow)],
                [bright, bright, mid_tone, mid_tone],
            );
            teeth.plain([p3(l, tip, bow), p3(r, tip, bow), p3(r, far, bow), p3(l, far, bow)], [warm, warm, none, none]);
            teeth.bias = 0.0;
        }
        if level > 0.12 {
            let c = pn.at(x + w / 2.0 + mid, middle);
            // Light that is only added, so that it stays clean over the tin.
            let reach = (gap * 1.7).max(16.0);
            let much = 0.95 * level / (2.0 * reach / step).max(3.0);
            let warm = Color32::from_rgba_premultiplied(255, 150, 50, 0);
            light::glow_into(&mut glows, c, reach, clear(warm, much));
        }
    }
    lamps.show(&pn.p);
    teeth.show(&pn.p);
    pn.p.add(egui::Shape::mesh(glows));
    pn.p = whole;
    light::inner_shadow(&pn.p, field, 18.0, 26.0, 0.85);
    // The tone over all bands is drawn into the mouth.
    let r = pn.touch("mouth", pn.rect(x, y, w, h), Sense::click_and_drag());
    let mut tone = pn.shared.array(TONE).unwrap_or_else(|| vec![0.0; 16]);
    tone.resize(16, 0.0);
    let place = |k: usize, v: f32| (x + 12.0 + inner * k as f32 / 15.0, y + 10.0 + (h - 20.0) * (12.0 - v) / 48.0);
    if bands {
        if let Some(p) = r.interact_pointer_pos()
            && (r.dragged() || r.drag_started() || r.clicked())
        {
            let k = (((p.x - pn.origin.x - x - 12.0) / inner * 15.0).round().max(0.0) as usize).min(15);
            let v = 12.0 - ((p.y - pn.origin.y - y - 10.0) / (h - 20.0)).clamp(0.0, 1.0) * 48.0;
            pn.shared.edit(TONE, k, if v.abs() < 1.0 { 0.0 } else { v }, || vec![0.0; 16]);
            tone[k] = v;
            pn.mem.touched = true;
        }
        if r.double_clicked() {
            pn.shared.set_array(TONE, vec![0.0; 16]);
            pn.mem.touched = true;
        }
        let near = r.hovered() || r.dragged();
        let line: Vec<_> = (0..16).map(|k| place(k, tone[k])).collect();
        let below: Vec<_> = line.iter().map(|p| (p.0, p.1 + 2.0)).collect();
        pn.path(&below, 3.0, clear(Color32::BLACK, 0.35));
        pn.path(&line, if near { 2.6 } else { 2.0 }, rgb(0xb3281a));
        if near {
            for p in &line {
                pn.circle(p.0, p.1, 4.5, rgb(0xb3281a));
                pn.circle(p.0, p.1, 2.6, CREAM);
            }
        }
        pn.text(x + 14.0, y + h + 17.0, 11.0, Al::Left, DARK, &format!("{:.0} Hz", pn.v(LOW)));
        pn.text(x + w - 14.0, y + h + 17.0, 11.0, Al::Right, DARK, &format!("{:.1} kHz", pn.v(HIGH) / 1000.0));
        pn.text(x + w / 2.0, y + h + 17.0, 11.0, Al::Mid, DARK, "draw into the mouth to change its tone");
    } else {
        pn.text(x + 14.0, y + h + 17.0, 11.0, Al::Left, DARK, "100 Hz");
        pn.text(x + w - 14.0, y + h + 17.0, 11.0, Al::Right, DARK, "9.0 kHz");
        pn.text(x + w / 2.0, y + h + 17.0, 11.0, Al::Mid, DARK, "the shape of your throat");
    }
}

fn machine(pn: &mut Panel) {
    plate(pn, 16.0, 334.0, 1088.0, 92.0, 10.0, rgb(0xb9d3b0));
    pn.choice(MODE, 34.0, 348.0, 300.0, 30.0);
    let mode = pn.pick_of(MODE);
    let row: &[(super::P, &str)] = match mode {
        0 => {
            pn.text(34.0, 401.0, 11.0, Al::Left, DARK, "Bands");
            pn.pick_bare(BANDS, 76.0, 390.0, 60.0);
            pn.text(148.0, 401.0, 11.0, Al::Left, DARK, "drive");
            pn.pick_bare(SWAP, 184.0, 390.0, 150.0);
            &[
                (LOW, "Lowest"),
                (HIGH, "Highest"),
                (SHARP, "Sharp"),
                (ATTACK, "Attack"),
                (RELEASE, "Release"),
                (CLEAR, "Clear"),
                (WIDE, "Wide"),
            ]
        }
        1 => {
            pn.text(34.0, 401.0, 11.0, Al::Left, DARK, "A model of the throat, 200 times a second");
            &[(TUBES, "Detail"), (SHARP, "Sharp"), (ATTACK, "Attack"), (RELEASE, "Release"), (CLEAR, "Clear")]
        }
        _ => {
            pn.text(34.0, 401.0, 11.0, Al::Left, DARK, "A loudspeaker, a tube, and your mouth");
            &[
                (DRIVE, "Drive"),
                (HORN, "Horn"),
                (TUBE, "Tube"),
                (TUBES, "Detail"),
                (SHARP, "Sharp"),
                (ATTACK, "Attack"),
                (RELEASE, "Release"),
                (CLEAR, "Clear"),
            ]
        }
    };
    let step = 700.0 / row.len() as f32;
    for (k, (p, name)) in row.iter().enumerate() {
        dial(pn, *p, 362.0 + step * (k as f32 + 0.5), 372.0, 21.0, name);
    }
}

fn chest(pn: &mut Panel) {
    plate(pn, 16.0, 438.0, 780.0, 212.0, 10.0, rgb(0x86b5a6));
    pn.choice(NOTES, 34.0, 450.0, 350.0, 24.0);
    pn.choice(LINE, 398.0, 450.0, 130.0, 24.0);
    pn.switch_named(ONE_KEY, 546.0, 462.0, "Key plays chord");
    pn.switch_named(LATCH, 708.0, 462.0, "Keep");
    cards(pn);
    pn.keys(34.0, 562.0, 356.0, 42.0, 36, 84);
    // What sounds now, in words.
    let now: Vec<String> = (0..10).map(|k| pn.probe(seen::KEYS + k)).filter(|k| *k > 0.0).map(called).collect();
    pn.fill(34.0, 611.0, 256.0, 24.0, 3.0, rgb(0x0c1a1a));
    pn.write(Face::Mono, 42.0, 623.0, 11.0, Al::Left, AMBER, &if now.is_empty() { "no notes".to_owned() } else { now.join(" ") });
    if pn.button("Learn", 298.0, 611.0, 92.0, 24.0, false) {
        learn(pn);
    }
    let how = pn.pick_of(NOTES);
    if how == 2 {
        pn.pick(KEY, 404.0, 576.0, 58.0);
        pn.pick(SCALE, 404.0, 614.0, 122.0);
        dial(pn, OCTAVE, 496.0, 582.0, 13.0, "Octave");
    } else {
        pn.text(404.0, 568.0, 11.0, Al::Left, DARK, "Next after");
        pn.pick_bare(WALK, 404.0, 576.0, 80.0);
        dial(pn, COUNT, 510.0, 582.0, 13.0, "Chords");
        dial(pn, OCTAVE, 424.0, 616.0, 11.0, "Octave");
        pn.switch_named(TOGETHER, 458.0, 624.0, "Close");
    }
    // Rhythm.
    let step = pn.probe(seen::STEP) as usize;
    let lit = pn.v(RHYTHM) > 0.0;
    pn.fill(540.0, 562.0, 240.0, 42.0, 3.0, rgb(0x0c1a1a));
    if lit {
        pn.fill(540.0 + step as f32 * 15.0, 562.0, 15.0, 42.0, 2.0, clear(AMBER, 0.25));
    }
    if pn.shared.array(BEAT).is_none() {
        pn.shared.set_array(BEAT, start_beat());
    }
    pn.bars(BEAT, 540.0, 562.0, 240.0, 42.0, 16, (0.0, 1.0), 1.0, if lit { AMBER } else { rgb(0x6d6a4a) });
    pn.slider(RHYTHM, 542.0, 622.0, 134.0);
    pn.pick_bare(PACE, 692.0, 612.0, 88.0);
}

/// The chord that is held on the keyboard becomes the learned one, on the card that is chosen.
fn learn(pn: &mut Panel) {
    let keys: Vec<i32> = (0..128).filter(|k| pn.shared.is_held(*k as u8)).collect();
    let Some(low) = keys.first().copied() else {
        pn.shared.say("Hold a chord on the keyboard, then press Learn");
        return;
    };
    let mut own = start_own();
    own.fill(0.0);
    own[0] = keys.len().min(8) as f32;
    for (k, key) in keys.iter().take(8).enumerate() {
        own[k + 1] = (key - low) as f32;
    }
    let slot = pn.pick_of(SLOT);
    pn.shared.set_array(OWN, own);
    pn.shared.edit(KINDS, slot, LEARNED as f32, start_kinds);
    pn.shared.edit(ROOTS, slot, (low % 12) as f32, start_roots);
    pn.mem.touched = true;
    pn.shared.say("Learned");
}

/// Eight punched cards with a chord on each.
fn cards(pn: &mut Panel) {
    let roots = pn.shared.array(ROOTS).unwrap_or_else(start_roots);
    let kinds = pn.shared.array(KINDS).unwrap_or_else(start_kinds);
    let song = pn.pick_of(NOTES) == 1;
    let walks = song && pn.pick_of(WALK) > 0;
    let count = pn.v(COUNT) as usize;
    let now = pn.probe(seen::SLOT) as usize;
    let chosen = pn.pick_of(SLOT);
    for k in 0..8 {
        let (x, y, w, h) = (34.0 + k as f32 * 94.0, 484.0, 88.0, 68.0);
        let used = if walks { k < count } else { true };
        let lit = if walks { now == k } else { chosen == k };
        let paper = if lit {
            rgb(0xffe08a)
        } else if used {
            CREAM
        } else {
            rgb(0xb8c4ae)
        };
        pn.fill(x + 1.0, y + 2.5, w, h, 3.0, clear(Color32::BLACK, 0.3));
        // One corner is cut, as on every punched card.
        pn.shape(&[(x + 10.0, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y + 10.0)], paper);
        for j in 0..9 {
            let hole = (j * 5 + k * 3) % 7 < 3;
            pn.fill(x + 13.0 + j as f32 * 8.0, y + h - 9.0, 4.0, 5.0, 0.5, if hole { DARK } else { clear(DARK, 0.12) });
        }
        if chosen == k {
            pn.frame(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 3.0, 1.6, RED);
        }
        let ink = if used { DARK } else { clear(DARK, 0.5) };
        let root = roots.get(k).copied().unwrap_or(0.0);
        let kind = (kinds.get(k).copied().unwrap_or(0.0) as usize).min(LEARNED);
        pn.write(Face::Poster, x + 40.0, y + 21.0, 24.0, Al::Mid, ink, TWELVE[(root as usize).min(11)]);
        pn.text(x + w / 2.0, y + 46.0, 11.0, Al::Mid, ink, CHORDS[kind].0);
        for (part, top, tall, value, most) in [(0, 0.0, 34.0, root, 12.0), (1, 34.0, 24.0, kind as f32, CHORDS.len() as f32)] {
            let r = pn
                .touch(("card", k, part), pn.rect(x, y + top, w, tall), Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::ResizeVertical);
            if r.clicked() || r.drag_started() {
                pn.set(SLOT, k as f32);
            }
            let id = egui::Id::unique(("card from", k, part));
            if r.drag_started() {
                pn.ui.data_mut(|d| d.insert_temp(id, value));
            }
            let mut new = value;
            if r.dragged()
                && let (Some(a), Some(b)) = (pn.ui.input(|i| i.pointer.press_origin()), r.interact_pointer_pos())
            {
                let from: f32 = pn.ui.data(|d| d.get_temp(id)).unwrap_or(value);
                new = (from + (a.y - b.y) / 10.0).round().rem_euclid(most);
            }
            if r.hovered() {
                // Two small arrows say that this can be pulled.
                let (cx, cy) = (x + w - 9.0, y + top + tall / 2.0 + if part == 0 { 4.0 } else { 0.0 });
                pn.shape(&[(cx - 4.0, cy - 2.0), (cx + 4.0, cy - 2.0), (cx, cy - 7.0)], RED);
                pn.shape(&[(cx - 4.0, cy + 2.0), (cx + 4.0, cy + 2.0), (cx, cy + 7.0)], RED);
                let turn = pn.ui.input(|i| i.smooth_scroll_delta.y);
                if turn.abs() > 6.0 {
                    new = (value + turn.signum()).rem_euclid(most);
                }
            }
            if new != value {
                pn.shared.edit(if part == 0 { ROOTS } else { KINDS }, k, new, if part == 0 { start_roots } else { start_kinds });
                pn.mem.touched = true;
            }
        }
    }
}

fn behind(pn: &mut Panel) {
    plate(pn, 808.0, 438.0, 296.0, 212.0, 10.0, rgb(0xd9785f));
    tape(pn, 826.0, 448.0, "BEHIND IT");
    pn.pick_bare(ECHO_TIME, 990.0, 447.0, 98.0);
    for (k, (p, name)) in [
        (RUST, "Rust"),
        (CRUSH, "Old chip"),
        (ENSEMBLE, "Ensemble"),
        (ECHO, "Echo"),
        (ECHO_BACK, "Repeats"),
        (ROOM, "Room"),
        (ROOM_SIZE, "Size"),
    ]
    .into_iter()
    .enumerate()
    {
        let (row, col) = if k < 4 { (0, k as f32) } else { (1, k as f32 - 3.5) };
        dial(pn, p, 849.0 + col * 71.0, 508.0 + row as f32 * 78.0, 20.0, name);
    }
}

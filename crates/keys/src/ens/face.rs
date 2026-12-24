//! The face of Ensemblewright: cream plastic and warm stripes of the seventies, coloured tabs
//! for the sections, and a window in which the three bucket brigades can be seen at work.

use super::P::*;
use super::{ARP_NOW, FIRST_STEPS, INPUT, LINES, SECTION, STEP_COUNT, STEP_NOW, STEPS, VOWELS};
use wright_core::face::*;
use wright_dsp::osc::sine;

const RED: Color32 = rgb(0xc8371b);
const ORANGE: Color32 = rgb(0xe8762a);
const SUN: Color32 = rgb(0xf0b53c);
const TEAL: Color32 = rgb(0x1f7f7c);
const BROWN: Color32 = rgb(0x5a3a28);
const CREAM: Color32 = rgb(0xf7efdc);
const INK: Color32 = rgb(0x33261d);
const STRIPES: [Color32; 5] = [RED, ORANGE, SUN, TEAL, BROWN];

pub fn draw(pn: &mut Panel) {
    top(pn, 16.0, 10.0, 1148.0, 156.0);
    sections(pn, 16.0, 176.0);
    pn.keys(24.0, 292.0, 1132.0, 56.0, 24, 96);
    let note = pn.probe(ARP_NOW);
    let tab = pn.num("tab") as usize;
    for (k, name) in ["Strings", "Ensemble and resonator", "Synthesizer and steps"].iter().enumerate() {
        if pn.button(name, 16.0 + k as f32 * 194.0, 358.0, 190.0, 26.0, tab == k) {
            pn.set_num("tab", k as f32);
        }
    }
    let hint = if note >= 0.0 {
        "The arpeggio is running"
    } else {
        [
            "Twelve oscillators make every note of the keyboard",
            "Three chains of small capacitors, a third of a turn apart",
            "The synthesizer goes through the ensemble too, if you like",
        ][tab.min(2)]
    };
    pn.text(1164.0, 371.0, 12.0, Al::Right, pn.th.dim, hint);
    match tab {
        0 => strings(pn, 394.0),
        1 => ensemble(pn, 394.0),
        _ => synth(pn, 394.0),
    }
}

/// The stripes, the name, and the window with the buckets.
fn top(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x, y, w, h, 14.0, shade(CREAM, 0.05), shade(CREAM, -0.06));
    // Stripes that come from the left, turn upwards and run away over the edge.
    let bx = x + 268.0;
    for (k, c) in STRIPES.iter().enumerate() {
        let off = k as f32 * 15.0;
        let mut line = vec![(x + 2.0, y + h - 20.0 - off)];
        let r = 24.0 + off;
        let cx = bx - 90.0;
        for i in 0..=14 {
            let a = i as f32 / 14.0 * std::f32::consts::FRAC_PI_2;
            line.push((cx + (110.0 - r) * a.sin(), y + h - 20.0 - off - (110.0 - r) * (1.0 - a.cos()).min(1.0)));
        }
        line.push((cx + 110.0 - r, y + 7.0));
        pn.path(&line, 15.5, *c);
    }
    pn.write(Face::Round, x + 20.0, y + 30.0, 21.5, Al::Left, INK, "ensemblewright");

    // The window.
    let (wx, ww) = (x + 300.0, w - 316.0);
    pn.fill(wx - 5.0, y + 9.0, ww + 10.0, h - 18.0, 13.0, shade(BROWN, -0.2));
    pn.glass(wx, y + 14.0, ww, h - 28.0);
    let kind = pn.pick_of(ENS);
    let loud = pn.falling("in", (pn.probe(INPUT) * 7.0).min(1.0));
    let rows = match kind {
        0 => 0,
        3 => 2,
        _ => 3,
    };
    for row in 0..3 {
        let ry = y + 40.0 + row as f32 * 38.0;
        let on = row < rows;
        let delay = pn.probe(LINES + row).clamp(0.0, 1.0);
        // Each line moves its buckets as quickly as its clock runs.
        let speed = 2.6 / (0.45 + delay);
        let key = ["run0", "run1", "run2"][row];
        let run = pn.num(key);
        if on {
            pn.set_num(key, (run + speed * 0.016).fract());
        }
        let c = [RED, SUN, TEAL][row];
        pn.line((wx + 34.0, ry + 15.0), (wx + ww - 74.0, ry + 15.0), 1.5, clear(CREAM, if on { 0.35 } else { 0.12 }));
        let n = 22;
        let step = (ww - 120.0) / n as f32;
        for k in 0..n {
            let t = (k as f32 + run) / n as f32;
            let bx = wx + 40.0 + t * (ww - 120.0);
            // What a bucket carries is what the sound was when it was filled.
            let level = if on { loud * (0.55 + 0.45 * sine(t * 2.4 - pn.time as f32 * 1.3 % 1.0 + row as f32 * 0.33)) } else { 0.0 };
            let (a, b) = (step * 0.36, step * 0.27);
            let edge = clear(CREAM, if on { 0.75 } else { 0.18 });
            pn.path(&[(bx - a, ry - 9.0), (bx - b, ry + 10.0), (bx + b, ry + 10.0), (bx + a, ry - 9.0)], 1.6, edge);
            let top = ry + 9.0 - 16.0 * level;
            let wide = b + (a - b) * level;
            pn.shape(
                &[(bx - wide, top), (bx + wide, top), (bx + b - 1.0, ry + 9.0), (bx - b + 1.0, ry + 9.0)],
                clear(c, if on { 0.95 } else { 0.1 }),
            );
        }
        pn.text(wx + 18.0, ry, 13.0, Al::Mid, clear(CREAM, if on { 0.8 } else { 0.25 }), &(row + 1).to_string());
        let ms = 6.2 + (delay - 0.5) * 7.2;
        pn.text(
            wx + ww - 12.0,
            ry,
            11.5,
            Al::Right,
            clear(CREAM, if on { 0.85 } else { 0.25 }),
            &if on { format!("{ms:.1} ms") } else { "off".into() },
        );
    }
}

fn sections(pn: &mut Panel, x: f32, y: f32) {
    let names = ["Contrabass", "Cello", "Viola", "Violin", "Trumpet", "Horn", "Choir", "Organ", "Clavichord"];
    let colors = [BROWN, BROWN, SUN, SUN, RED, RED, TEAL, rgb(0x6f7f3a), rgb(0x3a5a86)];
    let feet = ["16'", "8'", "8'", "4'", "8'", "8'", "8'", "8' 4'", "8' 4'"];
    let step = 1148.0 / 9.0;
    for k in 0..9 {
        let bx = x + k as f32 * step;
        let bw = step - 6.0;
        let on = pn.on(ON_BASS as usize + k);
        let r = pn.touch(("section", k), pn.rect(bx, y, bw, 62.0), Sense::click());
        if r.clicked() {
            pn.set(ON_BASS as usize + k, !on as u8 as f32);
        }
        let c = if on { colors[k] } else { between(colors[k], CREAM, if r.hovered() { 0.45 } else { 0.62 }) };
        // A rocker tab: pressed ones lean the other way.
        pn.fill(bx, y + 3.0, bw, 61.0, 9.0, shade(BROWN, -0.45));
        if on {
            pn.grad(bx, y + 3.0, bw, 59.0, 9.0, shade(c, -0.16), shade(c, 0.12));
        } else {
            pn.grad(bx, y, bw, 58.0, 9.0, shade(c, 0.18), shade(c, -0.10));
        }
        let ink = if light(c) > 0.55 { INK } else { CREAM };
        pn.write(Face::Round, bx + 12.0, y + 20.0, 15.0, Al::Left, ink, names[k]);
        pn.text(bx + 12.0, y + 42.0, 12.0, Al::Left, clear(ink, 0.75), feet[k]);
        let level = pn.falling(["s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8"][k], (pn.probe(SECTION + k) * 0.45).min(1.0));
        let (lx, ly) = (bx + bw - 17.0, y + 43.0);
        pn.circle(lx, ly, 6.0, shade(BROWN, -0.5));
        pn.circle(lx, ly, 4.6, if on { between(rgb(0x8a2a12), rgb(0xffd98a), level.sqrt()) } else { rgb(0x4a3a30) });
        if on && level > 0.02 {
            pn.glow(lx, ly, 18.0, clear(rgb(0xffc46a), 0.7 * level.sqrt()));
        }
        pn.slider(V_BASS as usize + k, bx + 4.0, y + 84.0, bw - 8.0);
    }
}

fn strings(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 566.0, 140.0, "Keys");
    pn.choice(KEYING, 330.0, y + 9.0, 240.0, 24.0);
    pn.knob_grid(
        &[ATTACK as usize, RELEASE as usize, TOUCH as usize, STAIRS as usize, DRIFT as usize],
        22.0,
        y + 78.0,
        554.0,
        5,
        24.0,
        70.0,
    );
    pn.group(16.0, y + 148.0, 566.0, 148.0, "Vibrato and low strings");
    pn.knob_grid(
        &[VIB_DEEP as usize, VIB_SPEED as usize, VIB_WAIT as usize, LOW_BELOW as usize, CLAV_TIME as usize],
        22.0,
        y + 212.0,
        554.0,
        5,
        22.0,
        70.0,
    );
    pn.switch(MASTER, 34.0, y + 278.0);
    pn.switch(ONE_LOW, 334.0, y + 278.0);
    pn.group(590.0, y, 574.0, 140.0, "Tone");
    pn.knob_grid(
        &[BRIGHT as usize, THIN as usize, CUT as usize, RES as usize, CUT_ENV as usize, BRASS as usize],
        596.0,
        y + 72.0,
        562.0,
        6,
        24.0,
        70.0,
    );

    // The mouth of the choir.
    pn.group(590.0, y + 148.0, 574.0, 148.0, "Mouth of the choir");
    let vowel = pn.v(VOWEL).clamp(0.0, 4.0);
    let (k, f) = ((vowel as usize).min(3), vowel - (vowel as usize).min(3) as f32);
    let shapes = [(18.0f32, 16.0f32), (26.0, 24.0), (34.0, 40.0), (44.0, 24.0), (52.0, 12.0)];
    let (mw, mh) = (shapes[k].0 + (shapes[k + 1].0 - shapes[k].0) * f, shapes[k].1 + (shapes[k + 1].1 - shapes[k].1) * f);
    let (cx, cy) = (670.0, y + 230.0);
    let oval = |a: f32, b: f32, dy: f32| {
        (0..28)
            .map(|i| {
                let t = i as f32 / 28.0 * std::f32::consts::TAU;
                (cx + a * t.cos(), cy + dy + b * t.sin())
            })
            .collect::<Vec<_>>()
    };
    pn.shape(&oval(mw + 13.0, mh * 0.8 + 11.0, 0.0), RED);
    pn.shape(&oval(mw + 9.0, mh * 0.8 + 7.0, -1.5), shade(RED, 0.25));
    pn.shape(&oval(mw, mh * 0.8, 0.0), rgb(0x3a0c0c));
    pn.shape(&oval(mw * 0.62, mh * 0.26, mh * 0.45), rgb(0xd9685a));
    pn.fill(cx - mw * 0.55, cy - mh * 0.78 + 1.0, mw * 1.1, (mh * 0.24).max(3.0), 2.0, CREAM);
    let (sx, sw) = (770.0, 372.0);
    let r = pn.touch("vowel", pn.rect(sx - 12.0, y + 196.0, sw + 24.0, 70.0), Sense::click_and_drag());
    if (r.dragged() || r.is_pointer_button_down_on())
        && let Some(at) = r.interact_pointer_pos()
    {
        pn.set(VOWEL, ((at.x - pn.at(sx, 0.0).x) / sw * 4.0).clamp(0.0, 4.0));
    }
    pn.fill(sx, y + 226.0, sw, 8.0, 4.0, shade(CREAM, -0.35));
    pn.fill(sx, y + 226.0, sw * vowel / 4.0, 8.0, 4.0, TEAL);
    for (i, name) in VOWELS.iter().enumerate() {
        let vx = sx + sw * i as f32 / 4.0;
        pn.write(Face::Round, vx, y + 208.0, 17.0, Al::Mid, if (vowel - i as f32).abs() < 0.5 { th.accent } else { th.dim }, name);
    }
    let px = sx + sw * vowel / 4.0;
    pn.circle(px, y + 230.0, 11.0, INK);
    pn.circle(px, y + 230.0, 8.0, SUN);
    pn.text(sx + sw / 2.0, y + 262.0, 11.5, Al::Mid, th.dim, "Drag from one vowel to the next, or let an LFO sing");
}

fn ensemble(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 640.0, 164.0, "Ensemble");
    pn.choice(ENS, 28.0, y + 32.0, 616.0, 25.0);
    pn.knob_grid(
        &[ENS_SLOW as usize, SLOW_HZ as usize, ENS_FAST as usize, FAST_HZ as usize, ENS_MIX as usize, ENS_AGE as usize],
        22.0,
        y + 93.0,
        628.0,
        6,
        20.0,
        70.0,
    );
    pn.switch(E_BRASS, 34.0, y + 148.0);
    pn.switch(E_SYNTH, 334.0, y + 148.0);
    // The three delays over two seconds.
    pn.group(664.0, y, 500.0, 164.0, "The three delays");
    pn.glass(676.0, y + 32.0, 476.0, 120.0);
    let (slow, fast, a, b) = (pn.v(SLOW_HZ), pn.v(FAST_HZ), pn.v(ENS_SLOW), if pn.pick_of(ENS) == 4 { 0.0 } else { pn.v(ENS_FAST) });
    let rows = match pn.pick_of(ENS) {
        0 => 0,
        3 => 2,
        _ => 3,
    };
    for k in 0..rows {
        let third = k as f32 / 3.0;
        pn.plot(676.0, y + 36.0, 476.0, 112.0, 240, [RED, SUN, rgb(0x46c0bb)][k], false, |i| {
            let t = i as f32 / 240.0 * 2.0;
            0.5 + 0.40 * a * sine(slow * t + third) + 0.083 * b * sine(fast * t + third)
        });
    }
    pn.text(1144.0, y + 142.0, 10.0, Al::Right, rgb(0xb8aca0), "two seconds");

    // Three bands that can be dragged.
    pn.group(16.0, y + 172.0, 640.0, 124.0, "Resonator");
    pn.switch_named(R_ON, 112.0, y + 186.0, "On");
    let (gx, gy, gw, gh) = (28.0, y + 200.0, 420.0, 86.0);
    pn.glass(gx, gy, gw, gh);
    let place = |hz: f32| ((hz / 60.0).log2() / (12_000.0f32 / 60.0).log2()).clamp(0.0, 1.0);
    let on = pn.on(R_ON);
    let bands: [(f32, f32, f32); 3] = std::array::from_fn(|k| {
        (pn.v(R1_HZ as usize + 3 * k), 0.7 * 16f32.powf(pn.v(R1_HZ as usize + 3 * k + 1)), wright_dsp::db(pn.v(R1_HZ as usize + 3 * k + 2)))
    });
    let dry = pn.v(R_DRY);
    pn.plot(gx, gy, gw, gh, 140, if on { SUN } else { rgb(0x7a7068) }, on, |i| {
        let hz = 60.0 * (12_000.0f32 / 60.0).powf(i as f32 / 139.0);
        // Three band-passes and the straight sound, added with their phases.
        let (mut re, mut im) = (dry, 0.0);
        for (f, q, g) in bands {
            let x = q * (hz / f - f / hz);
            re += g / (1.0 + x * x);
            im -= g * x / (1.0 + x * x);
        }
        0.45 + wright_dsp::to_db((re * re + im * im).sqrt()) / 52.0
    });
    for k in 0..3 {
        let i = R1_HZ as usize + 3 * k;
        let (px, py) = (gx + gw * place(pn.v(i)), gy + gh * (1.0 - (0.45 + pn.v(i + 2) / 52.0)));
        let r = pn.touch(("band", k), pn.rect(px - 11.0, py - 11.0, 22.0, 22.0), Sense::click_and_drag());
        if r.dragged()
            && let Some(at) = r.interact_pointer_pos()
        {
            let zero = pn.at(gx, gy);
            pn.set(i, 60.0 * (12_000.0f32 / 60.0).powf(((at.x - zero.x) / gw).clamp(0.0, 1.0)));
            pn.set(i + 2, ((1.0 - (at.y - zero.y) / gh - 0.45) * 52.0).clamp(-18.0, 18.0));
        }
        pn.circle(px, py, 7.0, INK);
        pn.circle(px, py, 5.0, if r.hovered() { CREAM } else { [RED, ORANGE, TEAL][k] });
    }
    pn.knobs(&[R1_Q as usize, R2_Q as usize, R3_Q as usize], 484.0, y + 222.0, 14.0, 56.0);
    pn.slider(R_DRY, 462.0, y + 272.0, 182.0);
    pn.group(664.0, y + 172.0, 500.0, 124.0, "Phaser");
    pn.switch_named(PHASE, 744.0, y + 186.0, "On");
    pn.choice(PHASE_KIND, 860.0, y + 178.0, 292.0, 21.0);
    pn.knob_grid(&[PHASE_SPEED as usize, PHASE_DEPTH as usize, PHASE_BACK as usize], 760.0, y + 240.0, 320.0, 3, 21.0, 70.0);
    let _ = th;
}

fn synth(pn: &mut Panel, y: f32) {
    let th = pn.th;
    pn.group(16.0, y, 724.0, 164.0, "Synthesizer");
    pn.choice(S_WAVE, 300.0, y + 8.0, 428.0, 23.0);
    pn.knob_grid(
        &[
            S_LEVEL as usize,
            S_OCTAVE as usize,
            S_WIDTH as usize,
            S_DETUNE as usize,
            S_SPREAD as usize,
            S_CUT as usize,
            S_RES as usize,
            S_ENV as usize,
            S_KEY as usize,
            S_TOUCH as usize,
        ],
        20.0,
        y + 60.0,
        480.0,
        5,
        17.0,
        60.0,
    );
    pn.envelope([SA as usize, SD as usize, SS as usize, SR as usize], 508.0, y + 42.0, 220.0, 108.0);
    pn.group(748.0, y, 416.0, 164.0, "Synthesizer plays");
    pn.choice(PLAY, 758.0, y + 34.0, 396.0, 25.0);
    pn.choice(RATE, 758.0, y + 66.0, 396.0, 23.0);
    pn.knob_grid(&[SPAN as usize, GATE as usize, LEVEL as usize], 754.0, y + 122.0, 270.0, 3, 17.0, 70.0);
    pn.switch(HOLD, 1050.0, y + 124.0);

    pn.group(16.0, y + 172.0, 1148.0, 124.0, "Pulse of the strings");
    pn.glass(28.0, y + 200.0, 700.0, 86.0);
    let now = pn.probe(STEP_NOW);
    let step = 696.0 / STEP_COUNT as f32;
    if pn.shared.array(STEPS).is_none() {
        // The steps start as they sound.
        for (k, x) in FIRST_STEPS.iter().enumerate() {
            pn.fill(30.0 + k as f32 * step + 1.0, y + 202.0 + 82.0 * (1.0 - x), step - 2.0, 82.0 * x, 1.0, clear(ORANGE, 0.9));
        }
        if pn.touch("first steps", pn.rect(30.0, y + 202.0, 696.0, 82.0), Sense::click_and_drag()).is_pointer_button_down_on() {
            pn.shared.set_array(STEPS, FIRST_STEPS.to_vec());
            pn.mem.touched = true;
        }
    } else {
        pn.bars(STEPS, 30.0, y + 202.0, 696.0, 82.0, STEP_COUNT, (0.0, 1.0), 0.0, ORANGE);
    }
    if now >= 0.0 {
        pn.fill(30.0 + now * step, y + 202.0, step, 82.0, 0.0, clear(SUN, 0.20));
    }
    for k in 1..4 {
        pn.fill(30.0 + k as f32 * step * 4.0 - 0.5, y + 202.0, 1.0, 82.0, 0.0, clear(CREAM, 0.25));
    }
    pn.knobs(&[PULSE as usize, PULSE_SOFT as usize], 776.0, y + 232.0, 21.0, 82.0);
    pn.choice(PULSE_RATE, 906.0, y + 214.0, 248.0, 23.0);
    pn.text(1030.0, y + 258.0, 11.5, Al::Mid, th.dim, "Draw the steps with the mouse");
}

//! The face of Wavewright: tables that stand in the dark like mountains of light.

use super::formula::{EXAMPLES, Formula};
use super::osc::{bent, shaped};
use super::table::{self, FRAMES, NAMES, OWN, OWN_SIZE, SIZE, Table};
use super::{ALL, ARP, CHAIN, ENV, ENVS, F, FILTER, LFO, LFOS, MATRIX, O, OSC, P, PLACES, SLOTS, SOURCES, WAVES, show, src};
use crate::kit::env::E;
use crate::kit::filter;
use crate::kit::lfo::L;
use crate::kit::ui::{self, Links};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::common::C;
use wright_core::face::*;

const LINKS: Links = Links { sources: SOURCES, at: MATRIX, slots: SLOTS };
/// Each oscillator has its colour, in all pictures.
const LIGHT: [Color32; 3] = [rgb(0x35e0d0), rgb(0x8f7dff), rgb(0xffa24a)];

pub fn draw(pn: &mut Panel) {
    let th = pn.th;
    let tab = ui::tabs(pn, "tab", &["Sound", "Matrix", "Effects", "Arpeggiator", "Tables"], 16.0, 12.0, 480.0, 26.0);
    let source = (pn.num("assign") as usize).min(SOURCES.len() - 1);
    if source > 0 {
        let c = LINKS.color(pn, source);
        pn.led(520.0, 25.0, 4.0, c, 1.0);
        pn.text(
            534.0,
            25.0,
            11.5,
            Al::Left,
            c,
            &format!("Turn any knob to say how far {} moves it. Click the source again when you are done.", SOURCES[source]),
        );
    } else {
        pn.text(516.0, 25.0, 11.5, Al::Left, th.dim, "Click a source, then turn the knobs it should move.");
    }
    scope(pn, 1064.0, 11.0, 160.0, 28.0);
    match tab {
        0 => sound(pn),
        1 => {
            chips(pn, 16.0, 48.0, 1208.0);
            LINKS.page_names(pn, 16.0, 112.0, 1208.0);
            LINKS.page(pn, 16.0, 122.0, 1208.0, 526.0);
        }
        2 => {
            ui::chain_page(pn, &LINKS, CHAIN, PLACES, 16.0, 48.0, 1216.0, 600.0);
        }
        3 => ui::arpeggiator(pn, &LINKS, ARP, 16.0, 48.0, 1208.0, 600.0, pn.probe(show::STEP)),
        _ => editor(pn),
    }
    pn.keys(16.0, 660.0, 1208.0, 62.0, 21, 108);
}

fn scope(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.glass(x, y, w, h);
    pn.plot(x + 4.0, y + 3.0, w - 8.0, h - 6.0, 160, pn.th.accent, false, |k| 0.5 + 0.8 * pn.probe(show::SCOPE + 2 * k));
}

/// All sources in two rows, for the page of the matrix.
fn chips(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let n = 18;
    let step = w / n as f32;
    for s in 1..src::N {
        let k = s - 1;
        LINKS.chip(pn, s, &brief(s), x + (k % n) as f32 * step, y + (k / n) as f32 * 26.0, step - 5.0, 21.0);
    }
}

fn brief(source: usize) -> String {
    match source {
        src::OTHER => "Every other".into(),
        _ => SOURCES[source].replace("Envelope", "Env").replace("Oscillator", "Osc"),
    }
}

fn sound(pn: &mut Panel) {
    for k in 0..3 {
        oscillator(pn, k, 16.0 + 322.0 * k as f32, 48.0, 314.0, 304.0);
    }
    sub_and_noise(pn, 982.0, 48.0, 242.0, 304.0);
    for k in 0..2 {
        filter_box(pn, k, 16.0 + 246.0 * k as f32, 360.0, 238.0, 196.0);
    }
    envelopes(pn, 508.0, 360.0, 354.0, 196.0);
    waves(pn, 870.0, 360.0, 354.0, 196.0);
    voices(pn, 16.0, 564.0, 560.0, 86.0);
    macros(pn, 584.0, 564.0, 360.0, 86.0);
    pn.group(952.0, 564.0, 272.0, 86.0, "");
    let all = [
        (src::VEL, "Velocity"),
        (src::KEY, "Key"),
        (src::WHEEL, "Wheel"),
        (src::PRESS, "Press"),
        (src::SLIDE, "Slide"),
        (src::BEND, "Bend"),
        (src::PEDAL, "Pedal"),
        (src::CHANCE, "Chance"),
        (src::OTHER, "Other"),
        (src::LANE, "Steps"),
        (src::VOICE, "Voice"),
        (src::LOUD, "Loud"),
        (src::OSC, "Osc A"),
        (src::OSC + 1, "Osc B"),
        (src::OSC + 2, "Osc C"),
    ];
    for (k, (s, name)) in all.into_iter().enumerate() {
        LINKS.chip(pn, s, name, 962.0 + (k % 5) as f32 * 51.0, 573.0 + (k / 5) as f32 * 24.0, 48.0, 20.0);
    }
}

fn at(k: usize, o: O) -> usize {
    OSC + k * O::N + o as usize
}

/// The table of an oscillator, kept between two frames.
fn table_of(pn: &mut Panel, k: usize) -> Arc<Table> {
    let which = pn.pick_of(at(k, O::TABLE));
    let mark = (which, if which == 0 { pn.shared.changed.load(Relaxed) } else { 0 });
    let id = pn.ui.scope_id().with(("table", k));
    let old: Option<((usize, u32), Arc<Table>)> = pn.ui.data(|d| d.get_temp(id));
    if let Some((m, t)) = old
        && m == mark
    {
        return t;
    }
    let t = table::get(which as f32, k, pn.shared);
    pn.ui.data_mut(|d| d.insert_temp(id, (mark, t.clone())));
    t
}

fn oscillator(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let color = LIGHT[k];
    let on = pn.on(at(k, O::ON));
    pn.group(x, y, w, h, "");
    pn.fill(x, y, w, 2.5, 1.0, clear(color, if on { 0.9 } else { 0.2 }));
    pn.switch_named(at(k, O::ON), x + 10.0, y + 19.0, "");
    pn.title(x + 46.0, y + 19.0, 16.0, Al::Left, if on { color } else { th.dim }, ["A", "B", "C"][k]);
    let which = pn.pick_of(at(k, O::TABLE));
    for (d, name, px) in [(-1i32, "‹", w - 52.0), (1, "›", w - 30.0)] {
        if pn.button(name, x + px, y + 8.0, 20.0, 22.0, false) {
            pn.set(at(k, O::TABLE), (which as i32 + d).rem_euclid(NAMES.len() as i32) as f32);
        }
    }
    pn.pick_bare(at(k, O::TABLE), x + 64.0, y + 8.0, w - 122.0);
    let t = table_of(pn, k);
    let area = pn.rect(x + 10.0, y + 36.0, w - 20.0, 98.0);
    let r = pn.touch(("mountains", k), area, Sense::click_and_drag());
    if r.dragged() {
        let v = pn.norm(at(k, O::PLACE)) - r.drag_delta().y / 90.0 + r.drag_delta().x / 400.0;
        pn.set_norm(at(k, O::PLACE), v.clamp(0.0, 1.0));
    }
    let live = pn.probe(show::PLACE + k);
    let place = if live.is_finite() && on { live } else { pn.v(at(k, O::PLACE)) };
    let bends = [(pn.pick_of(at(k, O::BEND1)), pn.v(at(k, O::BY1))), (pn.pick_of(at(k, O::BEND2)), pn.v(at(k, O::BY2)))];
    mountains(pn, &t, place, bends, x + 10.0, y + 36.0, w - 20.0, 98.0, if on { color } else { th.dim });
    pn.text(x + w - 18.0, y + 47.0, 10.0, Al::Right, th.dim, &format!("{:.0}", 1.0 + place * (t.frames - 1) as f32));

    pn.pick_bare(at(k, O::BEND1), x + 10.0, y + 141.0, 104.0);
    LINKS.bare(pn, at(k, O::BY1), x + 134.0, y + 152.0, 11.5);
    pn.pick_bare(at(k, O::BEND2), x + 160.0, y + 141.0, 104.0);
    LINKS.bare(pn, at(k, O::BY2), x + 284.0, y + 152.0, 11.5);

    let row = |o: &[O]| o.iter().map(|o| at(k, *o)).collect::<Vec<_>>();
    LINKS.knobs(pn, &row(&[O::PLACE, O::OCTAVE, O::SEMI, O::FINE, O::PAN, O::LEVEL]), x + 32.0, y + 189.0, 13.5, 50.0);
    LINKS.knobs(pn, &row(&[O::COPIES, O::DETUNE, O::BLEND, O::WIDTH, O::SCATTER, O::PHASE, O::CHANCE]), x + 28.0, y + 238.0, 12.0, 43.0);
    pn.pick_bare(at(k, O::STACK), x + 10.0, y + h - 30.0, 106.0);
    pn.pick_bare(at(k, O::TO), x + 122.0, y + h - 30.0, 100.0);
    pn.switch_named(at(k, O::KEYS), x + 236.0, y + h - 19.0, "Keys");
}

/// The waves of a table behind each other; the one that sounds is lit.
#[allow(clippy::too_many_arguments)]
fn mountains(pn: &Panel, t: &Table, place: f32, bends: [(usize, f32); 2], x: f32, y: f32, w: f32, h: f32, color: Color32) {
    pn.glass(x, y, w, h);
    let rows = if h > 160.0 { 34 } else { 18 };
    let points = if w > 350.0 { 180 } else { 96 };
    let (lean, rise) = (w * 0.16, h * 0.46);
    let (wide, high) = (w - lean - 16.0, h * 0.20);
    let spot = |z: f32| (x + 8.0 + lean * z, y + h - high - 9.0 - rise * z);
    let read = |z: f32, p: f32| {
        let f = z * (t.frames - 1) as f32;
        let i = (f as usize).min(t.frames - 1);
        let j = ((p * SIZE as f32) as usize).min(SIZE);
        let (a, b) = (t.at(i, 2, j), t.at((i + 1).min(t.frames - 1), 2, j));
        a + (b - a) * f.fract()
    };
    let glass = shade(pn.th.glass, -0.1);
    let row = |z: f32, bright: bool| {
        let (ox, oy) = spot(z);
        (0..=points)
            .map(|i| {
                let p = i as f32 / points as f32;
                let mut q = p.min(0.9999);
                if bright {
                    for (kind, a) in bends {
                        q = bent(kind, a, q);
                    }
                }
                let mut v = read(z, q);
                if bright {
                    for (kind, a) in bends {
                        v = shaped(kind, a, p, v);
                    }
                }
                (ox + wide * p, (oy - v.clamp(-1.6, 1.6) * high).min(y + h - 3.0))
            })
            .collect::<Vec<_>>()
    };
    let mut lit = false;
    let light = |pn: &Panel| {
        let line = row(place, true);
        let on_screen: Vec<_> = line.iter().map(|q| pn.at(q.0, q.1)).collect();
        draw::under(&pn.p, &on_screen, pn.at(0.0, spot(place).1 + high * 1.3).y, clear(color, 0.42), clear(color, 0.0));
        pn.path(&line, 6.0, clear(color, 0.16));
        pn.path(&line, 1.9, shade(color, 0.35));
    };
    if t.frames > 1 {
        for k in (0..rows).rev() {
            let z = k as f32 / (rows - 1) as f32;
            if !lit && z < place {
                light(pn);
                lit = true;
            }
            let line = row(z, false);
            let on_screen: Vec<_> = line.iter().map(|q| pn.at(q.0, q.1)).collect();
            // Nearer waves hide what is behind them.
            draw::under(&pn.p, &on_screen, pn.at(0.0, spot(z).1 + high * 1.1).y, clear(glass, 0.75), clear(glass, 0.0));
            pn.path(&line, 1.0, clear(color, 0.20 + 0.34 * (1.0 - z)));
        }
    }
    if !lit {
        light(pn);
    }
}

fn sub_and_noise(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let half = (h - 8.0) / 2.0;
    pn.group(x, y, w, half, "");
    pn.switch_named(P::SUB, x + 10.0, y + 19.0, "");
    let ink = |on: bool| if on { th.accent } else { th.dim };
    pn.title(x + 46.0, y + 19.0, 14.0, Al::Left, ink(pn.on(P::SUB)), "Sub");
    pn.pick_bare(P::SUB_SHAPE, x + 104.0, y + 8.0, w - 114.0);
    LINKS.knobs(pn, &[P::SUB_OCT as usize, P::SUB_LEVEL as usize], x + 40.0, y + 66.0, 17.0, 62.0);
    small_wave(pn, x + 140.0, y + 42.0, w - 150.0, 54.0, |t| match pn.pick_of(P::SUB_SHAPE) {
        0 => (t * std::f32::consts::TAU).sin(),
        1 => 1.0 - 4.0 * ((t + 0.25).fract() - 0.5).abs(),
        2 => 1.0 - 2.0 * t,
        3 => {
            if t < 0.5 {
                0.9
            } else {
                -0.9
            }
        }
        _ => {
            if t < 0.2 {
                0.9
            } else {
                -0.4
            }
        }
    });
    pn.text(x + 12.0, y + half - 21.0, 11.0, Al::Left, th.dim, "Goes to");
    pn.pick_bare(P::SUB_TO, x + 104.0, y + half - 32.0, w - 114.0);

    let y = y + half + 8.0;
    pn.group(x, y, w, half, "");
    pn.switch_named(P::NOISE, x + 10.0, y + 19.0, "");
    pn.title(x + 46.0, y + 19.0, 14.0, Al::Left, ink(pn.on(P::NOISE)), "Noise");
    pn.pick_bare(P::NOISE_KIND, x + 104.0, y + 8.0, w - 114.0);
    LINKS.knobs(pn, &[P::NOISE_COLOUR as usize, P::NOISE_WIDTH as usize, P::NOISE_LEVEL as usize], x + 40.0, y + 66.0, 17.0, 70.0);
    pn.text(x + 12.0, y + half - 21.0, 11.0, Al::Left, th.dim, "Goes to");
    pn.pick_bare(P::NOISE_TO, x + 104.0, y + half - 32.0, w - 114.0);
}

fn small_wave(pn: &Panel, x: f32, y: f32, w: f32, h: f32, f: impl Fn(f32) -> f32) {
    pn.glass(x, y, w, h);
    pn.plot(x + 5.0, y + 5.0, w - 10.0, h - 10.0, 100, pn.th.accent, false, |k| 0.5 + 0.44 * f((k as f32 / 99.0 * 2.0).fract()));
}

fn filter_box(pn: &mut Panel, k: usize, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    let i = |f: F| FILTER + k * F::N + f as usize;
    let on = pn.on(i(F::ON));
    pn.group(x, y, w, h, "");
    pn.switch_named(i(F::ON), x + 10.0, y + 19.0, "");
    pn.title(x + 46.0, y + 19.0, 14.0, Al::Left, if on { th.accent } else { th.dim }, ["Filter 1", "Filter 2"][k]);
    pn.pick_bare(i(F::KIND), x + 110.0, y + 8.0, w - 120.0);
    let (gx, gy, gw, gh) = (x + 10.0, y + 36.0, w - 20.0, 54.0);
    pn.glass(gx, gy, gw, gh);
    let live = pn.probe(show::CORNER + k);
    let hz = if live > 0.0 && on { live } else { pn.v(i(F::HZ)) };
    let set = filter::Set {
        kind: pn.pick_of(i(F::KIND)),
        hz: hz.clamp(16.0, 20_000.0),
        res: pn.v(i(F::RES)),
        drive: 0.0,
        more: pn.v(i(F::MORE)),
    };
    const N: usize = 72;
    let list: Vec<f32> = (0..N).map(|k| 20.0 * 1000f32.powf(k as f32 / (N - 1) as f32)).collect();
    let gain = filter::response(&set, &list);
    if on {
        pn.spectrum(show::SPECTRUM, gx + 3.0, gy + 3.0, gw - 6.0, gh - 6.0, clear(th.ink, 0.10), true);
    }
    pn.plot(gx + 3.0, gy + 3.0, gw - 6.0, gh - 6.0, N, if on { th.accent } else { th.dim }, true, |k| 0.62 + gain[k] / 60.0);
    // The picture is a handle as well: corner and resonance.
    let r = pn.touch(("filter", k), pn.rect(gx, gy, gw, gh), Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        let (a, b) = (pn.norm(i(F::HZ)) + d.x / gw, pn.norm(i(F::RES)) - d.y / gh);
        pn.set_norm(i(F::HZ), a.clamp(0.0, 1.0));
        pn.set_norm(i(F::RES), b.clamp(0.0, 1.0));
    }
    let (r, step) = (13.5, 56.0);
    LINKS.knobs(pn, &[i(F::HZ), i(F::RES), i(F::DRIVE)], x + 35.0, y + 110.0, r, step);
    // The third knob has another name for every kind.
    let mx = x + 35.0 + 3.0 * step;
    LINKS.bare(pn, i(F::MORE), mx, y + 110.0, r);
    pn.text(mx, y + 110.0 + r + 13.0, 11.0, Al::Mid, th.dim, filter::third(set.kind));
    LINKS.knobs(pn, &[i(F::BY_ENV), i(F::KEYS), i(F::MIX), i(F::LEVEL)], x + 35.0, y + 157.0, r, step);
}

fn envelopes(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.group(x, y, w, h, "");
    let k = ui::tabs(pn, "env", &["Loudness", "Env 2", "Env 3", "Env 4"], x + 8.0, y + 8.0, 224.0, 21.0).min(ENVS - 1);
    LINKS.chip(pn, src::ENV + k, &format!("Move with env {}", k + 1), x + w - 112.0, y + 8.0, 104.0, 21.0);
    let i = ENV + k * E::N;
    ui::envelope(pn, i, x + 8.0, y + 36.0, w - 16.0, 96.0, pn.probe(show::ENV + k), pn.th.accent);
    // The longer names get more room.
    for (j, at) in [27.0, 69.0, 109.0, 148.0, 192.0, 241.0, 286.0, 325.0].into_iter().enumerate() {
        LINKS.knob(pn, i + j, x + at, y + 157.0, 12.5);
    }
}

fn waves(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let th = pn.th;
    pn.group(x, y, w, h, "");
    let k = ui::tabs(pn, "lfo", &["1", "2", "3", "4", "5", "6", "7", "8"], x + 8.0, y + 8.0, 208.0, 21.0).min(LFOS - 1);
    LINKS.chip(pn, src::LFO + k, &format!("Move with LFO {}", k + 1), x + w - 112.0, y + 8.0, 104.0, 21.0);
    let i = |l: L| LFO + k * L::N + l as usize;
    ui::wave_editor(pn, WAVES[k], LFO + k * L::N, x + 8.0, y + 36.0, w - 100.0, 96.0, pn.probe(show::TURN + k), th.second);
    ui::wave_starts(pn, WAVES[k], x + w - 86.0, y + 36.0, 81.0, 76.0, 3, th.second);
    let grid = (pn.num("grid") as usize).min(ui::GRIDS.len() - 1);
    if pn.button(&format!("Grid {}", ui::GRIDS[grid]), x + w - 86.0, y + 113.0, 78.0, 19.0, false) {
        pn.set_num("grid", ((grid + 1) % ui::GRIDS.len()) as f32);
    }
    LINKS.knobs(pn, &[i(L::RATE), i(L::PHASE), i(L::FADE), i(L::SMOOTH)], x + 22.0, y + 157.0, 12.5, 37.0);
    for (j, l) in [L::SYNC, L::MODE, L::KIND].into_iter().enumerate() {
        let px = x + 154.0 + [0.0, 73.0, 128.0][j];
        pn.pick(i(l), px, y + 158.0, [70.0, 52.0, 65.0][j]);
    }
}

fn voices(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.group(x, y, w, h, "");
    pn.pick(P::VOICE_MODE, x + 12.0, y + 26.0, 102.0);
    pn.switch_named(P::GLIDE_ALL, x + 12.0, y + 66.0, "Always glide");
    let all = [P::VOICES, P::GLIDE, P::TOUCH, P::DRIFT, P::APART, P::ROW, P::TUNE, P::LEVEL].map(|p| p as usize);
    LINKS.knobs(pn, &all, x + 146.0, y + 36.0, 17.0, 54.0);
}

fn macros(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.group(x, y, w, h, "");
    for k in 0..8 {
        let p = if k < 4 { pn.common(C::MACRO1) + k } else { P::MACRO5 as usize + k - 4 };
        let cx = x + 25.0 + k as f32 * 44.3;
        let gold = rgb(0xffc857);
        pn.bare_knob(Knob::Neon, between(pn.th.cap, gold, 0.12), p, cx, y + 32.0, 15.0);
        LINKS.chip(pn, src::MACRO + k, &format!("M{}", k + 1), cx - 17.0, y + 57.0, 34.0, 19.0);
    }
}

// ---- the page on which tables are made ----

/// The player's own table of oscillator `k`; without one it starts from what is chosen.
fn own_table(pn: &mut Panel, k: usize) -> Vec<f32> {
    let which = pn.pick_of(at(k, O::TABLE));
    if which == 0
        && let Some(t) = pn.shared.array(OWN[k])
        && t.len() >= 2 + OWN_SIZE
        && t[0] as usize == OWN_SIZE
    {
        return t;
    }
    table::to_own(&table_of(pn, k), if which == 0 { 1 } else { 16 })
}

fn editor(pn: &mut Panel) {
    let th = pn.th;
    let k = (pn.num("edit") as usize).min(2);
    for (j, name) in ["Oscillator A", "Oscillator B", "Oscillator C"].iter().enumerate() {
        if pn.button(name, 16.0 + 104.0 * j as f32, 48.0, 100.0, 24.0, j == k) {
            pn.set_num("edit", j as f32);
        }
    }
    pn.pick_bare(at(k, O::TABLE), 336.0, 49.0, 170.0);
    let mut own = own_table(pn, k);
    let mut frames = ((own.len() - 2) / OWN_SIZE).min(FRAMES);
    let mut now = (pn.num("frame") as usize).min(frames - 1);
    let mut changed = false;
    let color = LIGHT[k];

    // Left: the whole table, and its waves as small pictures.
    pn.group(16.0, 80.0, 490.0, 568.0, "");
    let t = table_of(pn, k);
    let place = if frames > 1 { now as f32 / (frames - 1) as f32 } else { 0.0 };
    mountains(pn, &t, place, [(0, 0.0); 2], 26.0, 90.0, 470.0, 270.0, color);
    let (cols, cw, ch) = (16, 470.0 / 16.0, 40.0);
    for j in 0..FRAMES {
        let (cx, cy) = (26.0 + (j % cols) as f32 * cw, 372.0 + (j / cols) as f32 * ch);
        let there = j < frames;
        let r = pn.touch(("frame", j), pn.rect(cx, cy, cw - 3.0, ch - 3.0), Sense::click());
        pn.fill(
            cx,
            cy,
            cw - 3.0,
            ch - 3.0,
            3.0,
            if j == now { between(th.panel, color, 0.30) } else { clear(th.glass, if there { 1.0 } else { 0.35 }) },
        );
        if there {
            let w = &own[2 + j * OWN_SIZE..2 + (j + 1) * OWN_SIZE];
            pn.plot(cx + 2.0, cy + 4.0, cw - 7.0, ch - 11.0, 26, if j == now { th.ink } else { clear(color, 0.8) }, false, |i| {
                0.5 + 0.48 * w[(i * OWN_SIZE / 26).min(OWN_SIZE - 1)]
            });
            if r.clicked() {
                pn.set_num("frame", j as f32);
            }
        }
    }
    pn.text(26.0, 552.0, 11.0, Al::Left, th.dim, &format!("Wave {} of {frames}", now + 1));
    let span = |j: usize| 2 + j * OWN_SIZE..2 + (j + 1) * OWN_SIZE;
    let mut by = 566.0;
    for (j, name) in
        ["Add", "Take away", "Copy to all", "Morph between", "Turn around", "Smoother", "Louder", "Start again"].into_iter().enumerate()
    {
        if j == 4 {
            by += 30.0;
        }
        if !pn.button(name, 26.0 + (j % 4) as f32 * 118.0, by, 114.0, 25.0, false) {
            continue;
        }
        changed = true;
        match j {
            0 if frames < FRAMES => {
                let copy = own[span(now)].to_vec();
                let end = span(now).end;
                own.splice(end..end, copy);
                now += 1;
            }
            1 if frames > 1 => {
                own.drain(span(now));
                now = now.min(frames - 2);
            }
            2 => {
                let copy = own[span(now)].to_vec();
                for f in 0..frames {
                    own[span(f)].copy_from_slice(&copy);
                }
            }
            3 => {
                // From the first over the chosen one to the last; the chosen one goes to its
                // place in a full table.
                let part = |f: usize| own[span(f)].to_vec();
                let (a, b, c) = (part(0), part(now), part(frames - 1));
                let mid = if frames > 1 { now * (FRAMES - 1) / (frames - 1) } else { 0 };
                let mut new = vec![OWN_SIZE as f32, FRAMES as f32];
                for f in 0..FRAMES {
                    let (p, q, t) = if f <= mid {
                        (&a, &b, if mid > 0 { f as f32 / mid as f32 } else { 1.0 })
                    } else {
                        (&b, &c, (f - mid) as f32 / (FRAMES - 1 - mid) as f32)
                    };
                    new.extend(p.iter().zip(q.iter()).map(|(p, q)| ((p + (q - p) * t) * 1e4).round() / 1e4));
                }
                own = new;
                now = mid;
            }
            4 => own[span(now)].reverse(),
            5 => {
                let w = &mut own[span(now)];
                let old = w.to_vec();
                for i in 0..OWN_SIZE {
                    w[i] = (0..9).map(|j| old[(i + OWN_SIZE + j - 4) % OWN_SIZE]).sum::<f32>() / 9.0;
                }
            }
            6 => table::tidy(&mut own[span(now)]),
            7 => {
                own = table::to_own(&Table::saw(), 1);
                now = 0;
            }
            _ => changed = false,
        }
        frames = (own.len() - 2) / OWN_SIZE;
        own[1] = frames as f32;
        pn.set_num("frame", now as f32);
    }

    // Right: one wave, drawn by hand, by its overtones or by a formula.
    pn.group(514.0, 80.0, 710.0, 568.0, "");
    pn.title(528.0, 97.0, 13.0, Al::Left, color, "Draw the wave");
    pn.text(1212.0, 97.0, 10.5, Al::Right, th.dim, "hold Shift for a straight line");
    let (x, y, w, h) = (526.0, 110.0, 686.0, 206.0);
    pn.glass(x, y, w, h);
    for j in 1..8 {
        pn.line((x + w * j as f32 / 8.0, y), (x + w * j as f32 / 8.0, y + h), 1.0, clear(th.ink, if j == 4 { 0.12 } else { 0.05 }));
    }
    pn.line((x, y + h / 2.0), (x + w, y + h / 2.0), 1.0, clear(th.ink, 0.14));
    let r = pn.touch("draw", pn.rect(x, y, w, h), Sense::click_and_drag());
    if (r.dragged() || r.is_pointer_button_down_on())
        && let Some(q) = r.interact_pointer_pos()
    {
        let origin = pn.origin;
        let spot =
            |q: Vec2| ((((q.x - x) / w).clamp(0.0, 0.9999) * OWN_SIZE as f32), (1.0 - 2.0 * (q.y - y - 6.0) / (h - 12.0)).clamp(-1.0, 1.0));
        let to = spot(q - origin);
        let id = r.id.with("from");
        let straight = pn.ui.input(|i| i.modifiers.shift);
        let from: (f32, f32) = if r.drag_started() { to } else { pn.ui.data(|d| d.get_temp(id)).unwrap_or(to) };
        if !straight || r.drag_started() {
            pn.ui.data_mut(|d| d.insert_temp(id, to));
        }
        let (a, b) = if from.0 <= to.0 { (from, to) } else { (to, from) };
        for i in a.0 as usize..=(b.0 as usize).min(OWN_SIZE - 1) {
            let t = if b.0 - a.0 > 1.0 { (i as f32 - a.0) / (b.0 - a.0) } else { 1.0 };
            own[2 + now * OWN_SIZE + i] = ((a.1 + (b.1 - a.1) * t.clamp(0.0, 1.0)) * 1e3).round() / 1e3;
        }
        changed = true;
    }
    {
        let wave = &own[span(now)];
        pn.plot(x, y + 6.0, w, h - 12.0, 343, color, false, |i| 0.5 + 0.5 * wave[(i * 3).min(OWN_SIZE - 1)]);
    }

    const BARS: usize = 48;
    pn.title(528.0, 334.0, 13.0, Al::Left, color, "Overtones");
    let (y, h) = (346.0, 118.0);
    pn.glass(x, y, w, h);
    let tones = table::overtones(&own[span(now)], BARS);
    let step = (w - 12.0) / BARS as f32;
    let r = pn.touch("overtones", pn.rect(x, y, w, h), Sense::click_and_drag());
    let mut under = None;
    if let Some(q) = r.interact_pointer_pos().or(r.hover_pos()) {
        let q = q - pn.origin;
        let j = ((q.x - x - 6.0) / step).clamp(0.0, BARS as f32 - 1.0) as usize;
        under = Some(j);
        if r.dragged() || r.is_pointer_button_down_on() {
            // The scale is bent, so that weak overtones can be seen and set.
            let v = (1.0 - (q.y - y - 6.0) / (h - 22.0)).clamp(0.0, 1.0).powi(2);
            let w = &mut own[span(now)];
            table::set_overtone(w, j + 1, if pn.ui.input(|i| i.pointer.secondary_down()) { 0.0 } else { v });
            w.iter_mut().for_each(|x| *x = (*x * 1e4).round() / 1e4);
            changed = true;
        }
    }
    for (j, (a, _)) in tones.iter().enumerate() {
        let bh = (a.min(1.0).sqrt() * (h - 22.0)).max(1.0);
        let c = if under == Some(j) { th.ink } else { color };
        pn.grad(x + 6.0 + j as f32 * step + 1.0, y + h - 16.0 - bh, step - 2.0, bh, 2.0, c, clear(c, 0.4));
        if j == 0 || (j + 1) % 8 == 0 {
            pn.text(x + 6.0 + (j as f32 + 0.5) * step, y + h - 7.0, 9.0, Al::Mid, th.dim, &format!("{}", j + 1));
        }
    }

    pn.title(528.0, 482.0, 13.0, Al::Left, color, "Formula");
    pn.text(
        596.0,
        482.0,
        10.5,
        Al::Left,
        th.dim,
        "x is the place in the wave, t the place in the table, y what is there: 0 to 1, and sin(x) is one turn",
    );
    let id = pn.ui.scope_id().with("formula");
    if ui::line_of_text(pn, "formula", x, 496.0, 440.0, EXAMPLES[1].1).is_some() {
        pn.shared.say("Now press one of the buttons beside the formula");
    }
    let one = pn.button("This wave", 974.0, 496.0, 76.0, 22.0, false);
    let full = pn.button("All waves", 1054.0, 496.0, 76.0, 22.0, false);
    let new = pn.button("New table", 1134.0, 496.0, 78.0, 22.0, false);
    if one || full || new {
        let text: String = pn.ui.data(|d| d.get_temp(id)).unwrap_or_else(|| EXAMPLES[1].1.into());
        match Formula::read(&text) {
            Ok(f) => {
                if new {
                    let old = own[span(now)].to_vec();
                    own.truncate(2);
                    (0..FRAMES).for_each(|_| own.extend(&old));
                    frames = FRAMES;
                    own[1] = frames as f32;
                }
                for j in if one { now..now + 1 } else { 0..frames } {
                    let t = if frames > 1 { j as f32 / (frames - 1) as f32 } else { 0.0 };
                    let w = &mut own[span(j)];
                    for (i, y) in w.iter_mut().enumerate() {
                        *y = f.at(i as f32 / OWN_SIZE as f32, t, *y);
                    }
                    table::tidy(w);
                }
                changed = true;
            }
            Err(e) => pn.shared.say(format!("The formula cannot be read: {e}")),
        }
    }
    for (j, (name, f)) in EXAMPLES.iter().enumerate() {
        let (cols, bw) = (5, w / 5.0);
        if pn.button(name, x + (j % cols) as f32 * bw, 526.0 + (j / cols) as f32 * 25.0, bw - 4.0, 21.0, false) {
            pn.ui.data_mut(|d| d.insert_temp(id, (*f).to_owned()));
        }
    }

    pn.title(528.0, 621.0, 13.0, Al::Left, color, "From a WAV file");
    let sizes = [0usize, 256, 512, 1024, 2048];
    let size = (pn.num("cut") as usize).min(4);
    for (j, name) in ["Find the waves", "256", "512", "1024", "2048"].iter().enumerate() {
        let (bx, bw) = if j == 0 { (740.0, 100.0) } else { (796.0 + 48.0 * j as f32, 44.0) };
        if pn.button(name, bx, 610.0, bw, 22.0, j == size) {
            pn.set_num("cut", j as f32);
        }
    }
    if pn.button("Open…", 1134.0, 609.0, 78.0, 24.0, false) && pn.open_audio("import", 8.0) {
        let raw = pn.shared.array("import").unwrap_or_default();
        pn.shared.set_array("import", Vec::new());
        match table::from_audio(&raw, sizes[size]) {
            Some(new) => {
                own = new;
                pn.set_num("frame", 0.0);
                changed = true;
            }
            None => pn.shared.say("There is too little sound in this file"),
        }
    }
    if changed {
        pn.shared.set_array(OWN[k], own);
        if pn.pick_of(at(k, O::TABLE)) != 0 {
            pn.set(at(k, O::TABLE), 0.0);
        }
        pn.mem.touched = true;
    }
    debug_assert!(ALL.len() > MATRIX);
}

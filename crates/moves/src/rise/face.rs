//! The face of Risewright: a wooden roller coaster at dusk. Its track is the move: it climbs as
//! the pitch, the filter or the loudness does, has a hole where there is silence, a station where
//! it lands, and falls behind it. The train is where the sound is.

use super::P::*;
use super::{COUNT, FIRST_SET, GAP, Move, P, cell, library, sounds};
use crate::kit::paint::{beam, hill, ribbon};
use crate::kit::time::{EVERY, beats, rush};
use crate::kit::{bow, dice};
use wright_core::face::*;

const DUSK: [Color32; 4] = [rgb(0x140d2e), rgb(0x47245f), rgb(0xb8486a), rgb(0xffa564)];
const GOLD: Color32 = rgb(0xffc857);
const CORAL: Color32 = rgb(0xff6d4a);
const TEAL: Color32 = rgb(0x4fd6c4);
const CREAM: Color32 = rgb(0xfff0d9);
const PLUM: Color32 = rgb(0x1a1031);
const SCENE: f32 = 340.0;
const GROUND: f32 = 296.0;
const TOP: f32 = 84.0;
const LEFT: f32 = 58.0;
const RIGHT: f32 = 1142.0;

/// The six layers: level, colour, tab.
const LAYERS: [(P, &str, Color32); 6] = [
    (TONE, "Tones", CORAL),
    (AIR, "Air", rgb(0x9fd8ff)),
    (ROLL, "Roll", GOLD),
    (BACK, "Backwards", rgb(0xd79bff)),
    (HIT, "Hit", rgb(0xff5d7d)),
    (SUB, "Low end", TEAL),
];
const TABS: [&str; 9] = ["Tones", "Air", "Roll", "Backwards", "Landing", "Low end", "Filter", "The way", "Twelve keys"];

pub fn draw(pn: &mut Panel) {
    let mv = shown(pn);
    let way = Way::new(pn, &mv);
    sky(pn);
    track(pn, &mv, &way);
    front(pn, &mv, &way);
    handles(pn, &mv, &way);
    board(pn);
    picks(pn);
    layers(pn, 16.0, 398.0, 372.0, 206.0);
    details(pn, 398.0, 398.0, 786.0, 206.0);
    keyboard(pn);
}

/// The move on the picture: the one of the panel, or the one a key took out of the library.
fn shown(pn: &Panel) -> Move {
    let k = pn.probe(cell::LIB);
    if pn.pick_of(KEY_MODE) == 2 {
        let set = pn.shared.array("set").unwrap_or_else(|| FIRST_SET.to_vec());
        let at = if k >= 0.0 && pn.probe(cell::STAGE) > 0.0 { k as usize } else { set.first().map_or(0, |x| *x as usize) };
        return library()[at.min(library().len() - 1)].clone();
    }
    let mut m = [0.0; COUNT];
    for (i, x) in m.iter_mut().enumerate() {
        *x = pn.v(i);
    }
    Move(m)
}

/// What the height of the track means.
#[derive(Clone, Copy, PartialEq)]
enum Height {
    Pitch,
    Filter,
    Loud,
}

struct Way {
    kind: Height,
    climb: f64,
    fall: f64,
    bar: f64,
    /// Where it lands on the picture, and where the track ends.
    land: f32,
    end: f32,
    points: Vec<(f32, f32)>,
    /// Number of points up to the landing.
    before: usize,
}

impl Way {
    fn new(pn: &Panel, mv: &Move) -> Self {
        let bar = pn.v(BAR) as f64;
        let (mut climb, fall) = (beats(mv.pick(CLIMB), bar), beats(mv.pick(FALL), bar));
        if pn.pick_of(KEY_MODE) == 1 && pn.probe(cell::STAGE) > 0.0 {
            // The key has chosen how long it is.
            climb = pn.probe(cell::LONG).max(0.5) as f64;
        }
        let kind = match pn.num("height") as usize {
            1 => Height::Pitch,
            2 => Height::Filter,
            3 => Height::Loud,
            _ if mv.gain(TONE) > 0.0 && (mv[FROM] != mv[TO] || mv[TO] != mv[SINK]) => Height::Pitch,
            _ if (mv.gain(AIR) > 0.0 || mv.gain(TONE) > 0.0) && mv.pick(FILTER) > 0 => Height::Filter,
            _ => Height::Loud,
        };
        let land = match (climb > 0.0, fall > 0.0) {
            (true, true) => LEFT + (RIGHT - LEFT) * (climb / (climb + fall)).clamp(0.16, 0.84) as f32,
            (true, false) => LEFT + (RIGHT - LEFT) * 0.80,
            _ => LEFT + (RIGHT - LEFT) * 0.225,
        };
        let mut w = Self { kind, climb, fall, bar, land, end: RIGHT, points: vec![], before: 0 };
        let from = if climb > 0.0 { LEFT } else { land - 118.0 };
        let steps = ((land - from) / 7.0) as usize;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let y = if climb > 0.0 { w.height(mv, false, t) } else { w.height(mv, false, 1.0) - 26.0 * (1.0 - t).powi(2) };
            w.points.push((from + (land - from) * t, y));
        }
        w.before = w.points.len();
        let steps = ((RIGHT - land) / 7.0) as usize;
        // What is left after a hit: hills that become smaller, as long as it rings.
        let long = (if mv.gain(HIT) > 0.0 { mv[HIT_LEN] } else { 0.0 }).max(if mv.gain(SUB) > 0.0 { mv[SUB_LEN] } else { 0.0 });
        let top = GROUND - w.points[w.before - 1].1;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let y = if fall > 0.0 {
                w.height(mv, true, t)
            } else {
                let q = t * (RIGHT - land) / 965.0;
                let calm = (-q * 5.2 / (0.25 + 0.42 * long.sqrt())).exp();
                let wave = 0.5 + 0.5 * (q * 38.0).cos();
                GROUND - 16.0 - (top - 16.0) * calm * (0.30 + 0.70 * wave) * if long > 0.0 { 1.0 } else { (1.0 - 5.0 * q).max(0.0) }
            };
            w.points.push((land + (RIGHT - land) * t, y));
        }
        w
    }

    /// Height on the picture at a place of the climb or the fall.
    fn height(&self, mv: &Move, falls: bool, t: f32) -> f32 {
        let q = bow(t, mv[if falls { FALL_BOW } else { BOW }]);
        let x = self.scale(mv, falls, q);
        GROUND - 14.0 - (GROUND - 14.0 - TOP) * x
    }

    fn scale(&self, mv: &Move, falls: bool, q: f32) -> f32 {
        let along = |a: P, b: P, c: P, f: &dyn Fn(f32) -> f32| {
            let (a, b) = if falls { (f(mv[b]), f(mv[c])) } else { (f(mv[a]), f(mv[b])) };
            a + (b - a) * q
        };
        match self.kind {
            Height::Pitch => {
                let (lo, hi) = self.span(mv);
                (along(FROM, TO, SINK, &|x| x) - lo) / (hi - lo)
            }
            Height::Filter => along(CUT_FROM, CUT_TO, CUT_END, &|x| (x / 40.0).ln() / (450f32).ln()),
            Height::Loud => {
                let low = if falls { mv[GROW].max(16.0) * q } else { mv[GROW] * (1.0 - q) };
                (1.0 - low / 52.0).clamp(0.0, 1.0) * 0.94
            }
        }
    }

    /// Lowest and highest pitch of the picture.
    fn span(&self, mv: &Move) -> (f32, f32) {
        let mut lo = mv[TO];
        let mut hi = mv[TO];
        for (p, used) in [(FROM, self.climb > 0.0), (SINK, self.fall > 0.0)] {
            if used {
                lo = lo.min(mv[p]);
                hi = hi.max(mv[p]);
            }
        }
        let more = (14.0 - (hi - lo)).max(0.0) / 2.0;
        (lo - 2.0 - more, hi + 1.0 + more)
    }

    /// Point and slope at an x of the picture.
    fn at(&self, x: f32) -> (f32, f32) {
        let k = self.points.partition_point(|p| p.0 < x).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[k - 1], self.points[k]);
        let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        (a.1 + (b.1 - a.1) * t, (b.1 - a.1).atan2(b.0 - a.0))
    }

    fn start(&self) -> f32 {
        self.points[0].0
    }

    /// Pixels of a beat.
    fn beat(&self) -> f32 {
        if self.climb > 0.0 {
            (self.land - LEFT) / self.climb as f32
        } else if self.fall > 0.0 {
            (RIGHT - self.land) / self.fall as f32
        } else {
            (RIGHT - self.land) / 16.0
        }
    }

    /// The hole in the track.
    fn hole(&self, mv: &Move) -> f32 {
        if self.climb == 0.0 { 0.0 } else { (GAP[mv.pick(GAP_LEN).min(5)] as f32 * self.beat()).min(self.land - LEFT - 20.0) }
    }

    /// Where the train is, if it is anywhere.
    fn train(&self, pn: &Panel) -> f32 {
        match pn.probe(cell::STAGE) as usize {
            0 | 1 => self.start() + 78.0,
            2 | 3 if self.climb > 0.0 => LEFT + (self.land - LEFT) * pn.probe(cell::CLIMB),
            4 => self.land + (RIGHT - self.land) * pn.probe(cell::FALL),
            5 if self.fall > 0.0 => RIGHT,
            // It rolls out over the small hills while the hit rings.
            5 => {
                let ringing = pn.probe(cell::LOUD).max(pn.probe(cell::HIT)).max(pn.probe(cell::LOW)).clamp(0.0, 1.0);
                self.land + (RIGHT - self.land - 40.0) * (1.0 - ringing.sqrt()) * 0.9
            }
            _ => self.land,
        }
    }
}

// ---- the evening ----

fn sky(pn: &Panel) {
    let bands = [(0.0, 96.0, 0), (96.0, 190.0, 1), (190.0, GROUND + 4.0, 2)];
    for (a, b, k) in bands {
        draw::down(&pn.p, pn.rect(0.0, a, 1200.0, b - a), DUSK[k], DUSK[k + 1]);
    }
    for k in 0..90u32 {
        let (x, y) = (1200.0 * dice(k, 1), 150.0 * dice(k, 2).powf(1.6));
        let shine = 0.35 + 0.35 * (pn.time as f32 * (0.4 + dice(k, 4)) + 9.0 * dice(k, 5)).sin();
        pn.circle(x, y, 0.5 + 0.8 * dice(k, 3), clear(CREAM, shine * (1.0 - y / 170.0)));
    }
    // The sun is almost gone.
    pn.glow(236.0, 268.0, 330.0, clear(rgb(0xffb36b), 0.55));
    pn.glow(236.0, 268.0, 120.0, clear(rgb(0xffe3a8), 0.75));
    draw::disc(&pn.p, pn.at(236.0, 268.0), 42.0, |_, t| between(rgb(0xfff4cf), rgb(0xffc36f), t * t));
    for (k, (x, y, w)) in
        [(420.0, 206.0, 210.0), (820.0, 168.0, 260.0), (90.0, 182.0, 170.0), (1040.0, 226.0, 180.0)].into_iter().enumerate()
    {
        // Thin clouds, lit from below.
        let drift = ((pn.time * (1.2 + 0.5 * k as f64)) % 1500.0) as f32;
        let x = (x + drift + 150.0) % 1500.0 - 150.0;
        for j in 0..5 {
            let t = j as f32 / 4.0;
            let half = w * (0.5 - 0.10 * (j as f32 - 1.4).abs());
            pn.fill(
                x - half + 22.0 * (dice(k as u32, j) - 0.5),
                y + 3.4 * t * 3.0,
                2.0 * half,
                3.4,
                1.7,
                clear(rgb(0xff9f7d), 0.10 + 0.10 * t),
            );
        }
    }
    let far: Vec<(f32, f32)> =
        (0..=60).map(|k| k as f32 * 20.0).map(|x| (x, 262.0 - 16.0 * (x * 0.0061).sin() - 9.0 * (x * 0.0173 + 1.0).sin())).collect();
    hill(pn, &far, GROUND + 6.0, rgb(0x7d3a68), rgb(0x9a4a6c));
    wheel(pn, 1010.0, 196.0, 74.0);
    let near: Vec<(f32, f32)> =
        (0..=60).map(|k| k as f32 * 20.0).map(|x| (x, 281.0 - 8.0 * (x * 0.0102 + 2.0).sin() - 5.0 * (x * 0.027).sin())).collect();
    hill(pn, &near, GROUND + 6.0, rgb(0x4b2456), rgb(0x3a1c4a));
    // Tents and trees at the foot of the hills.
    for (x, w, h, c) in
        [(150.0, 46.0, 26.0, 0x8c3f63u32), (352.0, 60.0, 34.0, 0x7a3560), (700.0, 50.0, 28.0, 0x8c3f63), (905.0, 42.0, 24.0, 0x7a3560)]
    {
        let y = GROUND + 2.0;
        pn.shape(&[(x - w / 2.0, y), (x - w * 0.42, y - h * 0.5), (x + w * 0.42, y - h * 0.5), (x + w / 2.0, y)], shade(rgb(c), -0.10));
        pn.shape(&[(x - w * 0.52, y - h * 0.5), (x, y - h), (x + w * 0.52, y - h * 0.5)], rgb(c));
        pn.shape(&[(x - w * 0.16, y - h * 0.5), (x, y - h), (x + w * 0.16, y - h * 0.5)], shade(rgb(c), 0.22));
        pn.line((x, y - h), (x, y - h - 7.0), 1.0, rgb(0x3a1c4a));
        pn.shape(&[(x, y - h - 7.0), (x + 8.0, y - h - 5.0), (x, y - h - 3.0)], CORAL);
    }
    draw::down(&pn.p, pn.rect(0.0, GROUND, 1200.0, SCENE - GROUND), rgb(0x2c163d), PLUM);
    draw::down(&pn.p, pn.rect(0.0, GROUND, 1200.0, 5.0), clear(rgb(0xff9a66), 0.35), Color32::TRANSPARENT);
}

fn wheel(pn: &Panel, x: f32, y: f32, r: f32) {
    let dark = rgb(0x4a2458);
    let turn = pn.time as f32 * 0.05;
    for side in [-1.0, 1.0] {
        pn.line((x, y), (x + side * 38.0, GROUND), 3.0, dark);
    }
    pn.ring(x, y, r, 2.4, dark);
    pn.ring(x, y, r * 0.84, 1.2, dark);
    let loud = (pn.probe(cell::LOUD) * 2.0).clamp(0.0, 1.0);
    for k in 0..16 {
        let a = turn + k as f32 / 16.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        pn.line((x, y), (x + c * r, y + s * r), 1.0, clear(dark, 0.9));
        let on = 0.45 + 0.55 * loud;
        pn.glow(x + c * r, y + s * r, 7.0, clear(if k % 2 == 0 { GOLD } else { CORAL }, 0.5 * on));
        pn.circle(x + c * r, y + s * r, 1.6, between(dark, if k % 2 == 0 { GOLD } else { CORAL }, on));
        if k % 2 == 0 {
            let (gx, gy) = (x + c * r, y + s * r + 5.0);
            pn.shape(&[(gx - 4.5, gy), (gx + 4.5, gy), (gx + 3.0, gy + 6.0), (gx - 3.0, gy + 6.0)], shade(dark, 0.10));
        }
    }
    pn.circle(x, y, 5.0, shade(dark, 0.15));
}

// ---- the track ----

fn track(pn: &Panel, mv: &Move, w: &Way) {
    let hole = w.hole(mv);
    let gap = |x: f32| hole > 0.0 && x > w.land - hole && x < w.land;
    let wood = rgb(0x6d3a4d);
    let lit = rgb(0xc56f58);
    // What it is held by: posts, beams between them and crosses.
    let step = 21.0;
    let count = ((w.end - w.start()) / step) as usize;
    let mut last: Option<(f32, f32)> = None;
    for k in 0..=count {
        let x = w.start() + k as f32 * step;
        if gap(x) {
            last = None;
            continue;
        }
        let y = w.at(x).0;
        let sun = (1.0 - (x - 236.0).abs() / 900.0).clamp(0.0, 1.0);
        let c = between(wood, lit, 0.55 * sun);
        pn.line((x + 1.5, y), (x + 1.5, GROUND + 3.0), 2.6, shade(wood, -0.35));
        pn.line((x, y), (x, GROUND + 3.0), 2.2, c);
        if let Some((px, py)) = last {
            let top = y.max(py);
            let mut row = GROUND - 24.0;
            let mut n = k;
            while row > top + 6.0 {
                pn.line((px, row), (x, row), 1.3, shade(c, -0.12));
                let up = (row - 24.0).max(top + 2.0);
                let (a, b) = if n % 2 == 0 { (row, up) } else { (up, row) };
                pn.line((px, a), (x, b), 0.9, clear(shade(c, -0.22), 0.9));
                row -= 24.0;
                n += 1;
            }
        }
        last = Some((x, y));
    }
    // Rails on sleepers.
    let parts: Vec<Vec<(f32, f32)>> = if hole > 0.0 {
        let (a, b) = (w.land - hole, w.land);
        let mut first: Vec<_> = w.points.iter().copied().filter(|p| p.0 < a).collect();
        first.push((a, w.at(a).0));
        let mut second = vec![(b, w.at(b).0)];
        second.extend(w.points.iter().copied().filter(|p| p.0 > b));
        vec![first, second]
    } else {
        vec![w.points.clone()]
    };
    for part in &parts {
        let shifted = |by: f32| -> Vec<(f32, f32)> { part.iter().map(|p| (p.0, p.1 + by)).collect() };
        ribbon(pn, &shifted(5.0), |_| 5.0, |_| rgb(0x3b1d38));
        ribbon(pn, &shifted(3.2), |_| 3.6, |_| rgb(0xa9525a));
        for p in part {
            pn.line((p.0, p.1 - 2.0), (p.0, p.1 + 5.0), 1.6, rgb(0xe08a6a));
        }
        ribbon(pn, &shifted(-1.6), |_| 2.4, |_| rgb(0xffe2bd));
    }
    if hole > 0.0 {
        // The torn ends.
        for x in [w.land - hole, w.land] {
            let y = w.at(x).0;
            pn.line((x, y - 8.0), (x, GROUND), 3.0, CORAL);
            pn.circle(x, y - 10.0, 3.2, GOLD);
        }
        if hole > 96.0 {
            pn.text(w.land - hole / 2.0, w.at(w.land).0 - 18.0, 10.5, Al::Mid, clear(CREAM, 0.85), "silence");
        }
    }
    bulbs(pn, mv, w, &gap);
}

/// A lamp every few steps. Those behind the train are on.
fn bulbs(pn: &Panel, mv: &Move, w: &Way, gap: &dyn Fn(f32) -> bool) {
    let stage = pn.probe(cell::STAGE) as usize;
    let train = w.train(pn);
    let loud = (pn.probe(cell::LOUD) * 1.8).clamp(0.0, 1.0).sqrt();
    let mut x = w.start() + 8.0;
    let mut k = 0;
    while x < w.end {
        if !gap(x) {
            let y = w.at(x).0 + 11.0;
            let passed = stage >= 2 && x < train;
            let near = (1.0 - (x - train).abs() / 110.0).clamp(0.0, 1.0);
            // Without a move there is only the show of the fair.
            let show = 0.30 + 0.25 * (pn.time as f32 * 2.2 - k as f32 * 0.55).sin().max(0.0);
            let on = if passed {
                0.45 + 0.55 * loud * (0.5 + 0.5 * near)
            } else if stage >= 2 {
                0.16
            } else {
                show
            };
            let c = if x < w.land { mix_layers(pn, mv, k) } else { TEAL };
            pn.glow(x, y, 4.0 + 8.0 * on, clear(c, 0.60 * on));
            pn.circle(x, y, 2.1, between(rgb(0x3b1d38), between(c, Color32::WHITE, 0.45 * on), 0.25 + 0.75 * on));
        }
        x += 15.0;
        k += 1;
    }
}

/// The colours of the layers that are on, one after the other.
fn mix_layers(_: &Panel, mv: &Move, k: usize) -> Color32 {
    let on: Vec<Color32> = LAYERS.iter().take(4).filter(|l| mv.gain(l.0) > 0.0).map(|l| l.2).collect();
    if on.is_empty() { GOLD } else { on[k % on.len()] }
}

/// Everything before the track: the drums on the ground, the arch, the train, the fire.
fn front(pn: &mut Panel, mv: &Move, w: &Way) {
    let beat = w.beat();
    // Beats and bars on the ground, counted from the landing.
    let y = GROUND + 27.0;
    let every = [1.0, 2.0, w.bar, 2.0 * w.bar, 4.0 * w.bar].into_iter().find(|b| *b as f32 * beat > 13.0).unwrap_or(w.bar);
    let ahead = ((RIGHT - w.land) / beat) as i32;
    for b in -(w.climb as i32)..=ahead {
        if (b as f64).rem_euclid(every) > 0.01 {
            continue;
        }
        let x = w.land + b as f32 * beat;
        let bar = (b as f64).rem_euclid(w.bar) < 0.01;
        pn.line((x, GROUND + 9.0), (x, GROUND + if bar { 19.0 } else { 14.0 }), 1.0, clear(CREAM, if bar { 0.55 } else { 0.25 }));
        let n = (b as f64 / w.bar).round() as i32;
        let wide = beat * w.bar as f32;
        let skip = if wide > 26.0 {
            1
        } else if wide > 13.0 {
            2
        } else {
            4
        };
        if bar && n != 0 && n % skip == 0 {
            pn.text(x, y, 10.0, Al::Mid, clear(CREAM, 0.62), &if n < 0 { format!("{n}") } else { format!("+{n}") });
        }
    }
    if mv.gain(ROLL) > 0.0 && w.climb > 0.0 {
        rolls(pn, mv, w);
    }
    if mv.gain(BACK) > 0.0 && w.climb > 0.0 {
        // It swells towards the landing.
        let long = [0.5, 1.0, 2.0, 4.0, 8.0, w.climb][mv.pick(BACK_LEN).min(5)].min(w.climb) as f32 * beat;
        let to = w.land - w.hole(mv);
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|k| k as f32 / 24.0)
            .map(|t| (to - long * (1.0 - t), GROUND - 40.0 * t.powf(1.8 * mv[BACK_SLOW].powf(0.5))))
            .collect();
        hill(pn, &points, GROUND + 2.0, clear(LAYERS[3].2, 0.50), clear(LAYERS[3].2, 0.10));
        ribbon(pn, &points, |t| 0.6 + 1.6 * t, |t| clear(LAYERS[3].2, 0.25 + 0.75 * t));
    }
    arch(pn, w);
    if mv.gain(AIR) > 0.0 {
        wind(pn, mv, w);
    }
    train(pn, w);
    fire(pn, mv, w);
    light_on_ground(pn, mv, w);
}

/// Small drums where the roll strikes.
fn rolls(pn: &Panel, mv: &Move, w: &Way) {
    let (first, last) = (mv.pick(ROLL_FROM), mv.pick(ROLL_TO));
    let gap = GAP[mv.pick(GAP_LEN).min(5)];
    let train = if pn.probe(cell::STAGE) as usize == 2 { w.climb * (1.0 - pn.probe(cell::CLIMB) as f64) } else { -1.0 };
    let tap = pn.probe(cell::TAP);
    let mut left = w.climb;
    let mut guard = 0;
    let mut drawn = f32::MIN;
    while left > gap + 1e-6 && guard < 600 {
        guard += 1;
        let p = 1.0 - left / w.climb;
        let every = if mv.on(ROLL_EVEN) {
            EVERY[first.min(8)] * (EVERY[last.min(8)] / EVERY[first.min(8)]).powf(p)
        } else {
            rush(first, last, p + 1e-6)
        };
        let x = w.land - left as f32 * w.beat();
        if x - drawn > 2.6 {
            let hot = if train >= 0.0 && (left - train).abs() < every.max(0.2) { tap } else { 0.0 };
            let high = 4.0 + 9.0 * p as f32 + 8.0 * hot;
            pn.line((x, GROUND + 7.0), (x, GROUND + 7.0 - high), 1.7, between(clear(GOLD, 0.75), Color32::WHITE, hot));
            drawn = x;
        }
        left -= every;
    }
}

/// Where it lands: a gate of lamps.
fn arch(pn: &Panel, w: &Way) {
    let x = w.land;
    let y = w.at(x).0;
    let hit = pn.probe(cell::HIT);
    let (half, top) = (25.0, (y - 50.0).max(24.0));
    for side in [-1.0f32, 1.0] {
        pn.line((x + side * half + 1.5, top + 14.0), (x + side * half + 1.5, GROUND + 4.0), 4.0, rgb(0x2c163d));
        pn.line((x + side * half, top + 14.0), (x + side * half, GROUND + 4.0), 3.2, between(rgb(0x8d4a5a), GOLD, 0.25 + 0.6 * hit));
    }
    let bow: Vec<(f32, f32)> = (0..=18)
        .map(|k| std::f32::consts::PI * (1.0 + k as f32 / 18.0))
        .map(|a| (x + half * a.cos(), top + 14.0 + 17.0 * a.sin()))
        .collect();
    ribbon(pn, &bow, |_| 6.0, |_| CORAL);
    ribbon(pn, &bow, |_| 1.6, |_| clear(CREAM, 0.8));
    for k in 0..7 {
        let a = std::f32::consts::PI * (1.0 + (k as f32 + 0.5) / 7.0);
        let (bx, by) = (x + (half + 5.5) * a.cos(), top + 14.0 + 22.0 * a.sin());
        let on = 0.35 + 0.35 * (pn.time as f32 * 5.0 + k as f32 * 2.1).sin().max(0.0) + hit;
        pn.glow(bx, by, 7.0 + 8.0 * hit, clear(GOLD, (0.5 * on).min(0.9)));
        pn.circle(bx, by, 2.1, between(GOLD, Color32::WHITE, on.min(1.0)));
    }
    pn.line((x, top - 3.0), (x, top - 20.0), 1.4, CREAM);
    let f = (pn.time as f32 * 4.0).sin() * 2.0;
    pn.shape(&[(x, top - 20.0), (x + 17.0, top - 16.0 + f), (x, top - 11.0)], CORAL);
}

/// Air that moves with the train.
fn wind(pn: &Panel, mv: &Move, w: &Way) {
    let loud = (pn.probe(cell::LOUD) * 1.6).clamp(0.0, 1.0);
    let stage = pn.probe(cell::STAGE) as usize;
    let much = (mv.gain(AIR).min(1.2) * if stage >= 2 { 0.25 + 0.75 * loud } else { 0.22 }).min(1.0);
    let train = w.train(pn);
    for k in 0..20u32 {
        let speed = 90.0 + 190.0 * dice(k, 3);
        let x = LEFT + (dice(k, 1) * (RIGHT - LEFT) + pn.time as f32 * speed) % (RIGHT - LEFT);
        let near = if stage >= 2 { (1.0 - (x - train).abs() / 330.0).clamp(0.0, 1.0) } else { 0.6 };
        let long = 40.0 + 80.0 * dice(k, 2);
        let off = -16.0 - 46.0 * dice(k, 4);
        let points: Vec<(f32, f32)> =
            (0..=8).map(|j| x - long * (1.0 - j as f32 / 8.0)).filter(|x| *x > LEFT && *x < RIGHT).map(|x| (x, w.at(x).0 + off)).collect();
        ribbon(pn, &points, |t| 0.5 + 1.7 * t, |t| clear(rgb(0xd9efff), 0.42 * much * near * t));
    }
}

fn train(pn: &Panel, w: &Way) {
    let x = w.train(pn);
    let stage = pn.probe(cell::STAGE) as usize;
    let falls = stage == 4 || stage == 5;
    let glow = pn.probe(cell::LOUD).clamp(0.0, 1.0);
    let (y, slope) = w.at(x);
    if stage >= 2 {
        beam(
            pn,
            x + 12.0 * slope.cos(),
            y - 10.0 + 12.0 * slope.sin(),
            slope / std::f32::consts::TAU,
            0.07,
            120.0,
            clear(rgb(0xfff2c0), 0.28 + 0.3 * glow),
        );
    }
    for car in (0..3).rev() {
        let cx = (x - car as f32 * 25.0).max(w.start());
        if x - car as f32 * 25.0 < w.start() - 2.0 {
            continue;
        }
        let (cy, a) = w.at(cx);
        let (s, c) = a.sin_cos();
        let put = |u: f32, v: f32| (cx + u * c - v * s, cy + u * s + v * c);
        // People, with their arms up when it goes down.
        for u in [-4.5, 4.0] {
            let head = put(u, -18.5);
            let lean = if falls { -3.5 } else { 0.0 };
            if falls {
                for side in [-2.2, 2.2] {
                    let hand = put(u + side + lean, -27.0);
                    pn.line(put(u + side * 0.6, -15.0), hand, 1.5, rgb(0xf0b48e));
                }
            }
            pn.line(put(u, -11.0), put(u, -16.0), 4.4, if u < 0.0 { TEAL } else { rgb(0xffd9a0) });
            pn.circle(head.0, head.1, 2.9, rgb(0xf6c19a));
            let hair = put(u - 0.7, -19.8);
            pn.circle(hair.0, hair.1, 2.3, if car % 2 == 0 { rgb(0x3a1c2c) } else { rgb(0x8a4a2a) });
        }
        let nose = if car == 0 { 15.0 } else { 11.0 };
        pn.shape(&[put(-11.0, -12.5), put(9.0, -12.5), put(nose, -6.0), put(nose - 1.5, -2.5), put(-11.0, -2.5)], shade(CORAL, -0.28));
        pn.shape(&[put(-11.0, -13.0), put(9.0, -13.0), put(nose - 0.6, -7.5), put(-11.0, -7.5)], CORAL);
        pn.line(put(-11.0, -7.0), put(nose - 0.4, -7.0), 1.5, GOLD);
        pn.line(put(-10.5, -13.0), put(8.5, -13.0), 1.3, rgb(0xffb49a));
        for u in [-6.5, 7.0] {
            let q = put(u, -1.6);
            pn.circle(q.0, q.1, 2.9, rgb(0x2a1530));
            pn.circle(q.0, q.1, 1.1, GOLD);
        }
        if car == 0 {
            let q = put(nose - 1.0, -6.0);
            pn.glow(q.0, q.1, 12.0, clear(rgb(0xfff2c0), 0.8));
            pn.circle(q.0, q.1, 2.2, rgb(0xfffbe6));
        }
    }
}

/// Fireworks of a hit, and waves in the ground for the low end.
fn fire(pn: &mut Panel, mv: &Move, w: &Way) {
    let hit = pn.probe(cell::HIT);
    let x = w.land;
    let y = w.at(x).0 - 22.0;
    if hit > 0.01 {
        let t = 1.0 - hit;
        let kind = mv.pick(HIT_KIND) as u32;
        pn.glow(x, y, 60.0 + 190.0 * t.sqrt(), clear(rgb(0xffe0a8), 0.75 * hit));
        for k in 0..46u32 {
            let a = (k as f32 + dice(k, 7)) / 46.0 * std::f32::consts::TAU;
            let far = (50.0 + 150.0 * dice(k, 8 + kind)) * t.powf(0.45);
            let fall = 46.0 * t * t;
            let near = far * 0.72;
            let c = [GOLD, CORAL, rgb(0xff5d7d), CREAM, TEAL][k as usize % 5];
            let q = (x + far * a.cos(), y + far * a.sin() * 0.85 + fall);
            pn.line((x + near * a.cos(), y + near * a.sin() * 0.85 + fall * 0.6), q, 2.4 * hit + 0.4, clear(c, hit.sqrt()));
            pn.circle(q.0, q.1, 2.4 * hit + 0.5, clear(Color32::WHITE, hit));
        }
    }
    let low = pn.probe(cell::LOW);
    if low > 0.01 {
        for k in 0..4 {
            let t = ((pn.time as f32 * 1.4 + k as f32 / 4.0) % 1.0).max(0.02);
            let (rx, ry) = (240.0 * t, 20.0 * t);
            let ring: Vec<(f32, f32)> = (0..=40)
                .map(|j| j as f32 / 40.0 * std::f32::consts::TAU)
                .map(|a| (x + rx * a.cos(), (GROUND + 12.0 + ry * a.sin()).min(SCENE - 2.0)))
                .collect();
            pn.path(&ring, 2.2, clear(TEAL, low.sqrt() * (1.0 - t)));
        }
    }
}

/// The lamps of the track shine on the grass.
fn light_on_ground(pn: &Panel, _: &Move, w: &Way) {
    let loud = (pn.probe(cell::LOUD) * 1.6).clamp(0.0, 1.0);
    if loud > 0.02 {
        let x = w.train(pn);
        let r = pn.rect((x - 150.0).max(0.0), GROUND + 1.0, 300.0f32.min(1200.0 - (x - 150.0).max(0.0)), 14.0);
        draw::down(&pn.p, r, clear(GOLD, 0.10 * loud), Color32::TRANSPARENT);
    }
}

// ---- what can be taken with the mouse ----

fn handles(pn: &mut Panel, mv: &Move, w: &Way) {
    let mine = pn.pick_of(KEY_MODE) != 2;
    let r = pn.touch("scene", pn.rect(0.0, 0.0, 1200.0, SCENE), Sense::click_and_drag());
    let down = r.is_pointer_button_down_on();
    if down && pn.num("ride") == 0.0 {
        pn.shared.click(60, 0.9);
        pn.set_num("ride", 1.0);
    } else if !down && pn.num("ride") > 0.0 {
        pn.shared.click(60, 0.0);
        pn.set_num("ride", 0.0);
    }
    let three = match w.kind {
        Height::Pitch => [FROM, TO, SINK],
        Height::Filter => [CUT_FROM, CUT_TO, CUT_END],
        Height::Loud => [GROW, LEVEL, GROW],
    };
    let ends = [
        (w.climb > 0.0, w.start() + 1.0, w.points[0].1),
        (w.kind != Height::Loud, w.land, w.points[w.before - 1].1),
        (w.fall > 0.0 && w.kind != Height::Loud, RIGHT, w.points[w.points.len() - 1].1),
    ];
    if mine {
        for (k, (used, x, y)) in ends.into_iter().enumerate() {
            if used {
                grip(pn, three[k], x, y, mv, w, k == 0 && w.kind == Height::Loud);
            }
        }
        for (p, used, a, b, falls) in [(BOW, w.climb > 0.0, w.start(), w.land, false), (FALL_BOW, w.fall > 0.0, w.land, RIGHT, true)] {
            if used {
                bend(pn, p, (a + b) / 2.0, w.height(mv, falls, 0.5), b - a);
            }
        }
    }
    // What the height means.
    let names = ["By itself", "Pitch", "Filter", "Loudness"];
    let now = pn.num("height") as usize;
    let mut x = 16.0;
    for (k, name) in names.into_iter().enumerate() {
        let wide = [62.0, 46.0, 46.0, 66.0][k];
        let is = now == k;
        let r = pn.touch(("height", k), pn.rect(x, 12.0, wide, 20.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set_num("height", k as f32);
        }
        pn.fill(x, 12.0, wide, 20.0, 10.0, if is { clear(CREAM, 0.92) } else { clear(PLUM, 0.55) });
        pn.text(x + wide / 2.0, 22.0, 10.5, Al::Mid, if is { PLUM } else { clear(CREAM, if r.hovered() { 1.0 } else { 0.8 }) }, name);
        x += wide + 5.0;
    }
}

/// A brass ball at an end of the track.
fn grip(pn: &mut Panel, p: P, x: f32, y: f32, mv: &Move, w: &Way, loud: bool) {
    let i = p as usize;
    let r = pn.touch(("grip", i, x as i32 / 400), pn.rect(x - 13.0, y - 13.0, 26.0, 26.0), Sense::click_and_drag());
    let r = r.on_hover_cursor(CursorIcon::ResizeVertical);
    let near = r.hovered() || r.dragged();
    if r.dragged() {
        let up = -r.drag_delta().y / (GROUND - 14.0 - TOP);
        let new = match w.kind {
            Height::Pitch => {
                let (lo, hi) = w.span(mv);
                mv[p] + up * (hi - lo).max(18.0)
            }
            Height::Filter => mv[p] * (up * 450f32.ln()).exp(),
            Height::Loud => mv[p] - up * 52.0,
        };
        let norm = pn.defs[i].norm(new, pn.defs.len());
        pn.set_norm(i, norm.clamp(0.0, 1.0));
    }
    if r.double_clicked() {
        let d = pn.defs[i].default();
        pn.set(i, d);
    }
    let size = if near { 9.0 } else { 7.0 };
    pn.glow(x, y + 3.0, size * 2.0, Color32::from_black_alpha(130));
    draw::disc(&pn.p, pn.at(x, y), size, |a, t| shade(GOLD, -0.30 * (a * std::f32::consts::TAU).sin() * t + 0.05));
    pn.circle(x - 2.0, y - 2.6, size * 0.28, clear(Color32::WHITE, 0.85));
    if near {
        let text = if loud { format!("{} quieter", pn.defs[i].text(mv[p], pn.defs)) } else { pn.defs[i].text(mv[p], pn.defs) };
        let wide = 16.0 + 6.4 * text.len() as f32;
        let (tx, ty) = (x.clamp(wide / 2.0 + 6.0, 1194.0 - wide / 2.0), if y > 100.0 { y - 34.0 } else { y + 34.0 });
        pn.fill(tx - wide / 2.0, ty - 11.0, wide, 22.0, 6.0, clear(PLUM, 0.92));
        pn.text(tx, ty, 11.5, Al::Mid, CREAM, &text);
    }
}

/// A diamond in the middle of a way that bends it.
fn bend(pn: &mut Panel, p: P, x: f32, y: f32, wide: f32) {
    if wide < 90.0 {
        return;
    }
    let i = p as usize;
    let r =
        pn.touch(("bend", i), pn.rect(x - 13.0, y - 13.0, 26.0, 26.0), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    let near = r.hovered() || r.dragged();
    if r.dragged() {
        // Up means that the height comes early, whether it climbs or falls.
        let up = r.drag_delta().y / 90.0 * if p == FALL_BOW { -1.0 } else { 1.0 };
        let new = pn.v(i) + up;
        pn.set(i, new.clamp(-1.0, 1.0));
    }
    if r.double_clicked() {
        pn.set(i, 0.0);
    }
    let s = if near { 8.0 } else { 6.0 };
    pn.shape(&[(x, y - s - 1.5), (x + s + 1.5, y), (x, y + s + 1.5), (x - s - 1.5, y)], PLUM);
    pn.shape(&[(x, y - s), (x + s, y), (x, y + s), (x - s, y)], if near { CREAM } else { TEAL });
    if near {
        pn.fill(x - 46.0, y - 40.0, 92.0, 22.0, 6.0, clear(PLUM, 0.92));
        pn.text(x, y - 29.0, 11.5, Al::Mid, CREAM, &format!("bend {:+.0} %", 100.0 * pn.v(i)));
    }
}

/// The sign that says what happens.
fn board(pn: &Panel) {
    let stage = pn.probe(cell::STAGE) as usize;
    let left = pn.probe(cell::LEFT);
    let (word, more) = match stage {
        1 => ("Boarding", format!("lands in {left:.1} beats")),
        2 => ("Climbing", format!("lands in {:.1} beats", left.max(0.0))),
        3 => ("At the top", "let go".into()),
        4 => ("Falling", format!("{:.0} %", 100.0 * pn.probe(cell::FALL))),
        5 => ("Landed", "it rings".into()),
        _ => ("Ready", "click, or play a key".into()),
    };
    let (x, y, w, h) = (972.0, 12.0, 212.0, 50.0);
    pn.fill(x + 2.0, y + 3.0, w, h, 8.0, Color32::from_black_alpha(110));
    pn.grad(x, y, w, h, 8.0, rgb(0x7c2740), rgb(0x57182f));
    pn.frame(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 6.0, 1.2, clear(GOLD, 0.8));
    pn.title(x + w / 2.0, y + 18.0, 17.0, Al::Mid, CREAM, word);
    pn.text(x + w / 2.0, y + 36.0, 11.0, Al::Mid, GOLD, &more);
    for k in 0..11 {
        for by in [y, y + h] {
            let bx = x + 11.0 + k as f32 * (w - 22.0) / 10.0;
            let on = if stage >= 2 { (pn.time as f32 * 9.0 - k as f32 * 1.1).sin().max(0.0) } else { 0.35 };
            pn.glow(bx, by, 6.0, clear(GOLD, 0.25 + 0.5 * on));
            pn.circle(bx, by, 1.9, between(rgb(0xb07a30), Color32::WHITE, 0.4 + 0.6 * on));
        }
    }
}

// ---- the controls ----

/// Painted boards with a golden line.
fn plank(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.fill(x, y + 2.0, w, h, 9.0, Color32::from_black_alpha(90));
    pn.grad(x, y, w, h, 9.0, rgb(0x3b2a63), rgb(0x271a45));
    pn.frame(x, y, w, h, 9.0, 1.0, rgb(0x5b4585));
}

fn picks(pn: &mut Panel) {
    draw::down(&pn.p, pn.rect(0.0, SCENE, 1200.0, 360.0), rgb(0x20153a), rgb(0x150d28));
    draw::across(&pn.p, pn.rect(0.0, SCENE, 1200.0, 2.0), clear(CORAL, 0.9), clear(GOLD, 0.9));
    let all: [(P, f32); 7] =
        [(CLIMB, 128.0), (LANDS, 150.0), (GAP_LEN, 104.0), (FALL, 128.0), (KEY_MODE, 140.0), (ENDS_LIKE, 168.0), (CHOP, 126.0)];
    let mut x = 16.0;
    for (p, w) in all {
        pn.pick(p, x, 364.0, w);
        x += w + 12.0;
    }
    // The beats of a bar belong to the song.
    pn.text(x + 4.0, 356.0, 10.5, Al::Left, pn.th.dim, "Beats in a bar");
    let now = pn.v(BAR) as i32;
    for k in 2..=7 {
        let bx = x + 4.0 + (k - 2) as f32 * 22.0;
        let r = pn.touch(("bar", k), pn.rect(bx, 364.0, 20.0, 22.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set(BAR, k as f32);
        }
        pn.fill(bx, 364.0, 20.0, 22.0, 5.0, if now == k { CORAL } else { rgb(if r.hovered() { 0x3b2a63 } else { 0x2a1d49 }) });
        pn.text(bx + 10.0, 375.0, 11.5, Al::Mid, if now == k { PLUM } else { CREAM }, &k.to_string());
    }
}

fn layers(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plank(pn, x, y, w, h);
    let step = w / 6.0;
    let loud = [
        pn.probe(cell::LOUD) * (pn.probe(cell::STAGE) >= 2.0) as u8 as f32,
        pn.probe(cell::LOUD),
        pn.probe(cell::TAP),
        pn.probe(cell::CLIMB).powi(3) * (pn.probe(cell::STAGE) as usize == 2) as u8 as f32,
        pn.probe(cell::HIT),
        pn.probe(cell::LOW),
    ];
    for (k, (p, name, color)) in LAYERS.into_iter().enumerate() {
        let cx = x + step * (k as f32 + 0.5);
        let on = pn.v(p) > -59.5;
        let tab = pn.num("tab") as usize == k && pn.pick_of(KEY_MODE) != 2;
        if tab {
            pn.fill(cx - step / 2.0 + 3.0, y + 4.0, step - 6.0, h - 8.0, 7.0, clear(color, 0.10));
        }
        let r = pn.touch(("layer", k), pn.rect(cx - step / 2.0 + 3.0, y + 4.0, step - 6.0, 34.0), Sense::click());
        if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            pn.set_num("tab", k as f32);
        }
        pn.led(cx, y + 17.0, 4.5, color, if on { 0.35 + 0.65 * loud[k].clamp(0.0, 1.0) } else { 0.0 });
        pn.text(cx, y + 33.0, 10.5, Al::Mid, if on { CREAM } else { pn.th.dim }, name);
        slide(pn, p, cx, y + 50.0, 122.0, color, on);
        let text = pn.defs[p as usize].text(pn.v(p), pn.defs);
        pn.text(cx, y + h - 14.0, 10.5, Al::Mid, if on { color } else { clear(pn.th.dim, 0.7) }, &text);
    }
}

/// A fader as the lift of a tower: a car between two rails.
fn slide(pn: &mut Panel, p: P, x: f32, y: f32, h: f32, color: Color32, on: bool) {
    let i = p as usize;
    let r = pn.touch(("slide", i), pn.rect(x - 22.0, y - 8.0, 44.0, h + 16.0), Sense::click_and_drag());
    let r = r.on_hover_cursor(CursorIcon::ResizeVertical);
    let n = pn.norm(i);
    if r.dragged() || r.is_pointer_button_down_on() && r.drag_started() {
        let fine = if pn.ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        pn.set_norm(i, (n - r.drag_delta().y / h * fine).clamp(0.0, 1.0));
    }
    if r.double_clicked() {
        // Off, and back to a useful level.
        pn.set(i, if on { -60.0 } else { -3.0 });
    }
    for side in [-9.0, 9.0] {
        pn.line((x + side, y), (x + side, y + h), 1.6, rgb(0x150d28));
        pn.line((x + side + 1.0, y), (x + side + 1.0, y + h), 0.6, clear(CREAM, 0.12));
    }
    for k in 0..=6 {
        let ty = y + h * k as f32 / 6.0;
        pn.line((x - 8.0, ty), (x + 8.0, ty), 1.0, rgb(0x1c1235));
    }
    let ky = y + h * (1.0 - n);
    if on {
        pn.grad(x - 5.0, ky, 10.0, y + h - ky, 2.0, clear(color, 0.75), clear(color, 0.10));
    }
    pn.fill(x - 14.0, ky - 5.0, 28.0, 15.0, 4.0, Color32::from_black_alpha(120));
    let cap = if on { color } else { rgb(0x6a5a86) };
    let up = if r.hovered() || r.dragged() { 0.14 } else { 0.0 };
    pn.grad(x - 14.0, ky - 7.5, 28.0, 15.0, 4.0, shade(cap, 0.26 + up), shade(cap, -0.24 + up));
    pn.fill(x - 14.0, ky - 0.8, 28.0, 1.6, 0.0, clear(PLUM, 0.8));
}

fn details(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    plank(pn, x, y, w, h);
    let twelve = pn.pick_of(KEY_MODE) == 2;
    if twelve && pn.num("was") == 0.0 {
        pn.set_num("tab", 8.0);
    } else if !twelve && pn.num("tab") as usize == 8 {
        pn.set_num("tab", 0.0);
    }
    pn.set_num("was", twelve as u8 as f32);
    let tab = (pn.num("tab") as usize).min(8);
    let mut tx = x + 12.0;
    for (k, name) in TABS.into_iter().enumerate() {
        if k == 8 && !twelve {
            continue;
        }
        let wide = 18.0 + 6.6 * name.len() as f32;
        let is = k == tab;
        let r = pn.touch(("tab", k), pn.rect(tx, y + 8.0, wide, 24.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if r.clicked() {
            pn.set_num("tab", k as f32);
        }
        let color = LAYERS.get(k).map_or(CREAM, |l| l.2);
        if is {
            pn.fill(tx, y + 8.0, wide, 24.0, 12.0, color);
        }
        pn.text(
            tx + wide / 2.0,
            y + 20.0,
            11.5,
            Al::Mid,
            if is {
                PLUM
            } else if r.hovered() {
                CREAM
            } else {
                pn.th.dim
            },
            name,
        );
        tx += wide + 4.0;
    }
    pn.line((x + 12.0, y + 38.0), (x + w - 12.0, y + 38.0), 1.0, rgb(0x4b3873));
    let (a, b) = (y + 84.0, y + 158.0);
    let big = 23.0;
    let c = x + 58.0;
    match tab {
        0 => {
            pn.pick(WAVE, x + 16.0, y + 62.0, 132.0);
            pn.pick(CHORD, x + 16.0, y + 108.0, 132.0);
            pn.pick(STEP, x + 16.0, y + 154.0, 132.0);
            pn.knobs(&[FROM.into(), TO.into(), SINK.into(), SPREAD.into(), COPIES.into()], x + 210.0, a, big, 116.0);
            pn.pick(WOB_KIND, x + 160.0, y + 154.0, 104.0);
            pn.knobs(&[WOBBLE.into(), WOB_FROM.into(), WOB_TO.into()], x + 326.0, b, big, 116.0);
            // The siren as a picture.
            wave_picture(pn, x + 616.0, y + 128.0, 154.0, 60.0);
        }
        1 => {
            pn.pick(AIR_KIND, x + 16.0, y + 62.0, 140.0);
            pn.knobs(&[JET.into(), JET_BACK.into()], x + 226.0, a, big, 110.0);
            note(
                pn,
                x + 16.0,
                y + 142.0,
                &[
                    "The whistle is in tune with the key, and so are the blades of the turbine.",
                    "The jet is a comb that travels: to the right it climbs, to the left it falls.",
                ],
            );
            comb_picture(pn, x + 420.0, y + 54.0, 348.0, 134.0);
        }
        2 => {
            pn.pick(DRUM, x + 16.0, y + 62.0, 132.0);
            pn.pick(ROLL_FROM, x + 160.0, y + 62.0, 104.0);
            pn.pick(ROLL_TO, x + 276.0, y + 62.0, 104.0);
            pn.switch(ROLL_EVEN, x + 400.0, y + 73.0);
            pn.knobs(&[ROLL_TUNE.into(), ROLL_BEND.into(), ROLL_RING.into()], x + 70.0, y + 140.0, big, 112.0);
            roll_picture(pn, x + 400.0, y + 100.0, 368.0, 88.0);
        }
        3 => {
            pn.pick(BACK_KIND, x + 16.0, y + 62.0, 132.0);
            pn.pick(BACK_LEN, x + 160.0, y + 62.0, 132.0);
            pn.knobs(&[BACK_TUNE.into(), BACK_SLOW.into()], c + 20.0, y + 140.0, big, 124.0);
            swell_picture(pn, x + 330.0, y + 54.0, 438.0, 134.0);
        }
        4 => {
            pn.pick(HIT_KIND, x + 16.0, y + 62.0, 150.0);
            pn.switch(HIT_KEY, x + 184.0, y + 73.0);
            pn.knobs(&[HIT_TUNE.into(), HIT_LEN.into(), HIT_COLOR.into()], c + 4.0, y + 140.0, big, 108.0);
            ring_picture(pn, x + 370.0, y + 54.0, 398.0, 134.0);
        }
        5 => {
            pn.knobs(&[SUB_FROM.into(), SUB_TIME.into(), SUB_LEN.into(), SUB_HEAT.into()], c, a, big, 104.0);
            pn.switch(SUB_KEY, x + 20.0, y + 160.0);
            pn.slider(SUB_HZ, x + 210.0, y + 154.0, 200.0);
            dive_picture(pn, x + 440.0, y + 54.0, 328.0, 134.0);
        }
        6 => {
            pn.choice(FILTER, x + 16.0, y + 50.0, 380.0, 24.0);
            pn.knobs(&[CUT_FROM.into(), CUT_TO.into(), CUT_END.into(), PEAK.into()], c, y + 122.0, big, 104.0);
            filter_picture(pn, x + 440.0, y + 54.0, 328.0, 134.0);
        }
        7 => {
            pn.knobs(&[GROW.into(), BOW.into(), FALL_BOW.into(), DIRT.into(), TOUCH.into(), LEVEL.into()], c, a, big, 124.0);
            pn.knobs(&[CHOP_DEPTH.into(), WIDE.into(), PAN_FROM.into(), PAN_TO.into()], c, b, big, 124.0);
        }
        _ => twelve_keys(pn, x, y, w),
    }
}

fn note(pn: &Panel, x: f32, y: f32, lines: &[&str]) {
    for (k, line) in lines.iter().enumerate() {
        pn.text(x, y + 16.0 * k as f32, 11.0, Al::Left, pn.th.dim, line);
    }
}

fn screen(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    pn.grad(x, y, w, h, 7.0, rgb(0x0e0820), rgb(0x190f30));
    pn.frame(x, y, w, h, 7.0, 1.0, rgb(0x4b3873));
}

fn wave_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let (from, to, deep) = (pn.v(WOB_FROM), pn.v(WOB_TO), pn.v(WOBBLE) / 12.0);
    let kind = pn.pick_of(WOB_KIND);
    let mut turn = 0.0;
    let points: Vec<(f32, f32)> = (0..=150)
        .map(|k| {
            let t = k as f32 / 150.0;
            turn += from * (to / from).powf(t) / 150.0 * 1.2;
            (x + 5.0 + (w - 10.0) * t, y + h / 2.0 - (h / 2.0 - 7.0) * deep.max(0.03).sqrt() * wright_dsp::osc::slow(kind, turn.fract()))
        })
        .collect();
    ribbon(pn, &points, |_| 1.6, |t| between(GOLD, CORAL, t));
}

fn comb_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let p = if pn.probe(cell::STAGE) >= 2.0 { bow(pn.probe(cell::CLIMB), pn.v(BOW)) } else { (pn.time as f32 * 0.15) % 1.0 };
    let jet = pn.v(JET);
    let t = if jet < 0.0 { 1.0 - p } else { p };
    let delay = 0.0095 * (0.00022f32 / 0.0095).powf(t);
    let back = pn.v(JET_BACK) * 0.88;
    let points: Vec<(f32, f32)> = (0..=170)
        .map(|k| {
            let u = k as f32 / 170.0;
            let f = 60.0 * 260f32.powf(u);
            let (s, c) = (std::f32::consts::TAU * f * delay).sin_cos();
            // 1 + wet * z / (1 - back * z), measured.
            let (dr, di) = (1.0 - back * c, back * s);
            let d = dr * dr + di * di;
            let (zr, zi) = ((c * dr - s * di) / d, (-s * dr - c * di) / d);
            let wet = jet.abs();
            let size = (1.0 + wet * zr).hypot(wet * zi) / (1.0 + 0.6 * wet);
            (x + 6.0 + (w - 12.0) * u, y + h - 12.0 - (h - 24.0) * (size / 3.2).clamp(0.0, 1.0))
        })
        .collect();
    hill(pn, &points, y + h - 6.0, clear(LAYERS[1].2, 0.45), clear(LAYERS[1].2, 0.03));
    ribbon(pn, &points, |_| 1.8, |_| LAYERS[1].2);
}

fn roll_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let long = beats(pn.pick_of(CLIMB), pn.v(BAR) as f64).max(0.5);
    let (first, last) = (pn.pick_of(ROLL_FROM), pn.pick_of(ROLL_TO));
    let mut left = long;
    let mut drawn = f32::MIN;
    let mut n = 0;
    while left > 1e-6 && n < 700 {
        n += 1;
        let p = 1.0 - left / long;
        let every = if pn.on(ROLL_EVEN) { EVERY[first] * (EVERY[last] / EVERY[first]).powf(p) } else { rush(first, last, p + 1e-6) };
        let px = x + 8.0 + (w - 16.0) * p as f32;
        if px - drawn > 2.0 {
            let loud = (-pn.v(GROW) * 0.75 * (1.0 - p as f32) / 40.0).exp();
            let up = 6.0 + (h - 26.0) * loud;
            pn.grad(px - 1.2, y + h - 7.0 - up, 2.4, up, 1.0, GOLD, clear(GOLD, 0.25));
            drawn = px;
        }
        left -= every;
    }
    if pn.probe(cell::STAGE) as usize == 2 {
        let px = x + 8.0 + (w - 16.0) * pn.probe(cell::CLIMB);
        pn.line((px, y + 4.0), (px, y + h - 4.0), 1.4, CREAM);
    }
}

fn swell_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let kind = pn.pick_of(BACK_KIND) as u32;
    let slow = pn.v(BACK_SLOW);
    let color = LAYERS[3].2;
    for k in 0..16u32 {
        // Each partial grows by itself, the high ones last.
        let speed = (1.5 + 0.55 * k as f32) / slow;
        let loud = 0.35 + 0.65 * dice(kind, k);
        let base = y + h - 10.0 - k as f32 * (h - 34.0) / 16.0;
        let points: Vec<(f32, f32)> = (0..=40)
            .map(|j| j as f32 / 40.0)
            .map(|t| (x + 8.0 + (w - 16.0) * t, base - 20.0 * loud * (-speed * 1.4 * (1.0 - t)).exp()))
            .collect();
        ribbon(pn, &points, |t| 0.5 + 1.3 * t, |t| clear(color, 0.12 + 0.75 * t * loud));
    }
    let at = if pn.probe(cell::STAGE) as usize == 2 { pn.probe(cell::CLIMB) } else { 1.0 };
    pn.line((x + 8.0 + (w - 16.0) * at, y + 5.0), (x + 8.0 + (w - 16.0) * at, y + h - 5.0), 1.2, clear(CREAM, 0.6));
}

fn ring_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let hit = pn.probe(cell::HIT);
    let kind = pn.pick_of(HIT_KIND) as u32;
    let long = pn.v(HIT_LEN);
    let color = LAYERS[4].2;
    let shown = 8.0f32;
    let points: Vec<(f32, f32)> = (0..=200)
        .map(|k| k as f32 / 200.0)
        .map(|t| {
            let s = t * shown;
            let e = (-s * 3.0 / long).exp();
            let rough = 0.55 + 0.45 * dice(kind * 7 + 3, (t * 200.0) as u32);
            (x + 8.0 + (w - 16.0) * t, y + h / 2.0 - (h / 2.0 - 10.0) * e * rough)
        })
        .collect();
    let below: Vec<(f32, f32)> = points.iter().map(|p| (p.0, 2.0 * (y + h / 2.0) - p.1)).collect();
    hill(pn, &points, y + h / 2.0, clear(color, 0.75), clear(color, 0.35));
    hill(pn, &below, y + h / 2.0, clear(color, 0.75), clear(color, 0.35));
    if hit > 0.01 {
        pn.glow(x + 14.0, y + h / 2.0, 60.0, clear(CREAM, 0.6 * hit));
    }
    for s in [2.0, 4.0, 6.0] {
        let tx = x + 8.0 + (w - 16.0) * s / shown;
        pn.line((tx, y + h - 14.0), (tx, y + h - 8.0), 1.0, clear(CREAM, 0.4));
        pn.text(tx + 4.0, y + h - 11.0, 9.5, Al::Left, clear(CREAM, 0.5), &format!("{s:.0} s"));
    }
}

fn dive_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let (up, time, long) = (pn.v(SUB_FROM), pn.v(SUB_TIME), pn.v(SUB_LEN));
    let shown = (long * 0.75).max(time);
    let points: Vec<(f32, f32)> = (0..=100)
        .map(|k| k as f32 / 100.0)
        .map(|t| (x + 8.0 + (w - 16.0) * t, y + h - 16.0 - (h - 30.0) * up / 60.0 * (-3.2 * t * shown / time).exp()))
        .collect();
    hill(pn, &points, y + h - 7.0, clear(TEAL, 0.40), clear(TEAL, 0.05));
    ribbon(pn, &points, |t| 1.2 + 4.5 * (-3.0 * t).exp() * (0.4 + pn.v(SUB_HEAT)), |t| clear(TEAL, 1.0 - 0.8 * t));
    let low = pn.probe(cell::LOW);
    pn.glow(x + w - 26.0, y + 24.0, 26.0, clear(TEAL, 0.8 * low));
    pn.circle(x + w - 26.0, y + 24.0, 5.0 + 6.0 * low, clear(TEAL, 0.35 + 0.65 * low));
}

fn filter_picture(pn: &Panel, x: f32, y: f32, w: f32, h: f32) {
    screen(pn, x, y, w, h);
    let kind = pn.pick_of(FILTER);
    let peak = pn.v(PEAK);
    let shape = |cut: f32, f: f32| -> f32 {
        let r = f / cut;
        let q = 0.7 + 5.0 * peak * peak;
        let d = ((1.0 - r * r).powi(2) + (r / q).powi(2)).sqrt();
        match kind {
            0 => 1.0,
            1 => 1.0 / d,
            2 => r * r / d,
            3 => r / q / d * (1.0 + peak),
            _ => {
                let r2 = r / 2.6;
                ((1.0 - r * r).abs() / d) * ((1.0 - r2 * r2).abs() / ((1.0 - r2 * r2).powi(2) + (r2 / 0.9).powi(2)).sqrt())
            }
        }
    };
    let curve = |cut: f32| -> Vec<(f32, f32)> {
        (0..=90)
            .map(|k| k as f32 / 90.0)
            .map(|t| {
                let db = 20.0 * shape(cut, 30.0 * 600f32.powf(t)).max(1e-3).log10();
                (x + 6.0 + (w - 12.0) * t, y + (0.36 * h - db * h / 58.0).clamp(6.0, h - 5.0))
            })
            .collect()
    };
    for (p, c) in [(CUT_END, TEAL), (CUT_FROM, GOLD), (CUT_TO, CORAL)] {
        let points = curve(pn.v(p));
        hill(pn, &points, y + h - 5.0, clear(c, 0.20), clear(c, 0.02));
        ribbon(pn, &points, |_| 1.6, |_| c);
    }
    for (k, (name, c)) in [("start", GOLD), ("top", CORAL), ("end", TEAL)].into_iter().enumerate() {
        pn.circle(x + 16.0 + 48.0 * k as f32, y + h - 13.0, 3.0, c);
        pn.text(x + 23.0 + 48.0 * k as f32, y + h - 13.0, 10.0, Al::Left, clear(CREAM, 0.8), name);
    }
}

/// Which move each of the twelve keys has.
fn twelve_keys(pn: &mut Panel, x: f32, y: f32, w: f32) {
    let names = sounds::names();
    let set = pn.shared.array("set").unwrap_or_else(|| FIRST_SET.to_vec());
    let wide = (w - 40.0) / 3.0;
    for k in 0..12 {
        let (col, row) = (k / 4, k % 4);
        let (fx, fy) = (x + 14.0 + col as f32 * (wide + 6.0), y + 48.0 + row as f32 * 38.0);
        let now = set.get(k).map_or(0, |v| *v as usize).min(names.len() - 1);
        let r = pn.touch(("twelve", k), pn.rect(fx, fy, wide, 32.0), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let held = pn.probe(cell::STAGE) > 0.0 && pn.probe(cell::KEY) as usize % 12 == k;
        pn.fill(fx, fy, wide, 32.0, 6.0, if held { rgb(0x5a3b2e) } else { rgb(0x1a1031) });
        pn.frame(fx, fy, wide, 32.0, 6.0, 1.0, if r.hovered() { GOLD } else { rgb(0x4b3873) });
        let black = matches!(k, 1 | 3 | 6 | 8 | 10);
        pn.fill(fx + 5.0, fy + 5.0, 30.0, 22.0, 4.0, if black { rgb(0x0c0718) } else { CREAM });
        pn.title(fx + 20.0, fy + 16.0, 12.0, Al::Mid, if black { CREAM } else { PLUM }, KEYS[k]);
        pn.text(fx + 44.0, fy + 16.0, 11.5, Al::Left, CREAM, &names[now].1);
        let mut chosen = None;
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(wide);
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (j, (bank, name)) in names.iter().enumerate() {
                    if bank != "Twelve keys" && ui.selectable_label(j == now, name).clicked() {
                        chosen = Some(j);
                        ui.close();
                    }
                }
            });
        });
        if let Some(j) = chosen {
            pn.shared.edit("set", k, j as f32, || FIRST_SET.to_vec());
            pn.mem.touched = true;
        }
    }
}

const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

fn keyboard(pn: &mut Panel) {
    let (x, y, w) = (16.0, 634.0, 1168.0);
    let whites = 35.0;
    let step = w / whites;
    let mode = pn.pick_of(KEY_MODE);
    let line = match mode {
        0 => "The key is the pitch of the tones. A second key for the same landing joins in.",
        1 => "The key is the length of the climb. Black keys are half as long again as the white key on their left.",
        _ => "Every key has a move of its own, in every octave.",
    };
    pn.text(x, y - 15.0, 11.0, Al::Left, pn.th.dim, line);
    if mode == 1 {
        let names = ["1/4", "1/2", "1 bar", "2 bars", "4 bars", "8 bars", "16"];
        for (k, name) in names.into_iter().enumerate() {
            pn.text(x + step * (21.5 + k as f32), y - 15.0, 10.0, Al::Mid, GOLD, name);
        }
    }
    pn.keys(x, y, w, 58.0, 36, 95);
}

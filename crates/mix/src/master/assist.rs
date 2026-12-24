//! The assistant: compares what it has heard with the kind of music that is wanted, and sets the
//! chain. Everything it does can be seen and changed afterwards.

use super::reference::facts;
use super::{BANDS, D, P, PARTS, T, borders, cell, part, tone};
use crate::eq::fit::{bands_for, difference};
use crate::kit::bs1770::weight;
use crate::kit::design::Shape;
use crate::kit::scope::{DOTS, dot_hz, place};
use crate::kit::targets::{Target, smooth};
use wright_core::Shared;

/// What was heard before the chain.
pub struct Heard {
    pub spectrum: Vec<f32>,
    pub seconds: f32,
    pub loudness: f32,
    pub top: f32,
    /// For each part: sides against the middle, the usual level and that of the loud moments.
    pub side: [f32; PARTS],
    pub half: [f32; PARTS],
    pub loudest: [f32; PARTS],
}

impl Heard {
    pub fn read(shared: &Shared) -> Heard {
        let g = |i: usize| shared.probe[i].get();
        Heard {
            spectrum: (0..DOTS).map(|k| g(cell::HEARD + k)).collect(),
            seconds: g(cell::ASKED),
            loudness: g(cell::H_LOUD),
            top: g(cell::H_TOP),
            side: std::array::from_fn(|k| g(cell::H_SIDE + k)),
            half: std::array::from_fn(|k| g(cell::H_HALF + k)),
            loudest: std::array::from_fn(|k| g(cell::H_LOUDEST + k)),
        }
    }
}

/// How much louder a sound with this mean spectrum becomes through a curve in dB, between two
/// frequencies, with or without the ear in between.
fn louder(spectrum: &[f32], curve: &[f32], from: f32, to: f32, ear: bool) -> f32 {
    let (mut before, mut after) = (1e-12f64, 1e-12f64);
    for k in 0..DOTS {
        let f = dot_hz(k as f32);
        if (from..to).contains(&f) {
            // The points are evenly spaced in octaves, so each stands for a band as wide as `f`.
            let p = 10f64.powf(spectrum[k] as f64 / 10.0) * f as f64 * if ear { weight(f as f64) } else { 1.0 };
            before += p;
            after += p * 10f64.powf(curve[k] as f64 / 10.0);
        }
    }
    (10.0 * (after / before).log10()) as f32
}

/// How the result shall be.
pub struct Wish {
    pub curve: Vec<f32>,
    pub loudness: f32,
    pub crest: f32,
    pub width: [f32; PARTS],
}

impl Wish {
    pub fn kind(t: &Target) -> Wish {
        let [a, b, c] = t.width;
        Wish { curve: t.curve(), loudness: t.loudness, crest: t.crest, width: [a, b, 0.5 * (b + c), c] }
    }

    /// As a loaded recording is.
    pub fn like(table: &[f32]) -> Option<Wish> {
        let (f, spectrum) = facts(table)?;
        Some(Wish { curve: smooth(spectrum, 5), loudness: f.loudness, crest: f.top - f.loudness, width: f.side })
    }

    fn at(&self, f: f32) -> f32 {
        self.curve[((place(f) * (DOTS - 1) as f32) as usize).min(DOTS - 1)]
    }
}

/// Settings for the whole chain. `goal` is the loudness and the highest true peak, `v` gives the
/// settings as they are.
pub fn plan(h: &Heard, target: &Wish, goal: (f32, f32), strength: f32, v: impl Fn(usize) -> f32) -> Vec<(usize, f32)> {
    let mut out: Vec<(usize, f32)> = vec![(P::TONE_ON as usize, 1.0), (P::PARTS_ON as usize, 1.0), (P::LIMIT_ON as usize, 1.0)];

    // ---- balance of the frequencies ----
    let want: Vec<f32> = difference(&h.spectrum, &target.curve, strength).iter().map(|d| d.clamp(-9.0, 9.0)).collect();
    let plans = bands_for(&want, BANDS - 1);
    let mut curve = vec![0f32; DOTS];
    for k in 0..BANDS {
        let Some(p) = plans.get(k) else {
            out.push((tone(k, T::ON), 0.0));
            continue;
        };
        let shape = match p.shape {
            Shape::LowShelf => 1.0,
            Shape::HighShelf => 3.0,
            _ => 0.0,
        };
        let gain = (p.gain * 10.0).round() / 10.0;
        out.extend([
            (tone(k, T::ON), 1.0),
            (tone(k, T::SHAPE), shape),
            (tone(k, T::FREQ), p.freq),
            (tone(k, T::GAIN), gain),
            (tone(k, T::Q), p.q),
        ]);
        let c = p.chain(0.0);
        curve.iter_mut().enumerate().for_each(|(k, s)| *s += 10.0 * c.power(dot_hz(k as f32) as f64).max(1e-12).log10() as f32);
    }
    // The last band keeps rumble away where this kind of music has nothing.
    if target.at(20.0) < target.at(100.0) - 12.0 {
        let k = BANDS - 1;
        out.retain(|(i, _)| *i != tone(k, T::ON));
        out.extend([
            (tone(k, T::ON), 1.0),
            (tone(k, T::SHAPE), 2.0),
            (tone(k, T::FREQ), 24.0),
            (tone(k, T::GAIN), 0.0),
            (tone(k, T::Q), 0.707),
        ]);
    }

    // ---- loud moments ----
    let crest = h.top - h.loudness;
    let much = ((crest - target.crest) / 16.0).clamp(0.0, 0.5) * strength;
    let cuts = borders(&v);
    let edges = [20.0, cuts[0], cuts[1], cuts[2], 20_000.0];
    for k in 0..PARTS {
        let shift = louder(&h.spectrum, &curve, edges[k], edges[k + 1], false);
        let high = (h.loudest[k] + shift - 5.0).clamp(-60.0, 0.0);
        let low = (h.half[k] + shift - 10.0).clamp(-80.0, high);
        // Dense kinds of music also bring up what is quiet.
        let lift = if target.loudness > -10.0 { 0.15 * strength } else { 0.0 };
        out.extend([
            (part(k, D::HIGH), high.round()),
            (part(k, D::ABOVE), much),
            (part(k, D::LOW), low.round()),
            (part(k, D::BELOW), lift),
            (part(k, D::GAIN), 0.0),
        ]);
        // ---- width ----
        let want = target.width[k];
        // What is mono stays mono: there is nothing that could be widened.
        let wide = if h.side[k] < -45.0 { 1.0 } else { 10f32.powf(((want - h.side[k]) / 20.0).clamp(-0.5, 0.25) * strength) };
        out.push((part(k, D::WIDE), if k == 0 { wide.min(1.0) } else { wide.clamp(0.5, 1.6) }));
    }

    // ---- colour ----
    let (kind, heat, mix) = match target.loudness {
        l if l > -9.5 => (4.0, 9.0, 0.6 * strength),
        l if l > -13.5 => (1.0, 6.0, 0.4 * strength),
        _ => (0.0, 6.0, 0.5),
    };
    out.extend([(P::KIND as usize, kind), (P::HEAT as usize, heat), (P::COLOR_MIX as usize, mix)]);

    // ---- loudness ----
    let now = h.loudness + louder(&h.spectrum, &curve, 20.0, 20_000.0, true) - 4.0 * much;
    let gain = (goal.0 - now).clamp(-12.0, 20.0);
    let style = match goal.0 - now - (goal.1 - h.top) {
        // How far the peaks go over the ceiling decides who can hold them.
        d if d > 9.0 => 4.0,
        d if d > 5.0 => 1.0,
        d if d > 2.0 => 0.0,
        _ => 7.0,
    };
    out.extend([
        (P::GAIN as usize, (gain * 10.0).round() / 10.0),
        (P::CEILING as usize, goal.1),
        (P::STYLE as usize, style),
        (P::LET_GO as usize, if target.loudness > -10.0 { 0.15 } else { 0.4 }),
    ]);
    out
}

/// After it has heard its own work, it corrects the gain once: how much a limiter takes away from
/// the loudness cannot be known before.
pub fn correct(gain: f32, whole: f32, goal: f32) -> f32 {
    if whole < -60.0 { gain } else { (gain + (goal - whole).clamp(-6.0, 6.0)).clamp(-12.0, 24.0) }
}

/// The settings as text, for the window.
pub fn words(all: &[(usize, f32)]) -> Vec<String> {
    let get = |i: usize| all.iter().find(|(k, _)| *k == i).map_or(0.0, |x| x.1);
    let bands = (0..BANDS).filter(|k| get(tone(*k, T::ON)) > 0.5).count();
    let much = get(part(1, D::ABOVE));
    vec![
        format!("{bands} bands of the equaliser"),
        if much > 0.01 { format!("loud moments {:.1} : 1", 1.0 / (1.0 - much)) } else { "loud moments stay".into() },
        format!(
            "width {:.0} / {:.0} / {:.0} / {:.0} %",
            100.0 * get(part(0, D::WIDE)),
            100.0 * get(part(1, D::WIDE)),
            100.0 * get(part(2, D::WIDE)),
            100.0 * get(part(3, D::WIDE))
        ),
        format!("limiter {:+.1} dB, ceiling {:.1}", get(P::GAIN as usize), get(P::CEILING as usize)),
    ]
}

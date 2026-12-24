//! Other people's masters to compare with. Of a loaded recording the whole is measured and the
//! loudest part is kept, small enough to be saved with the project.

use super::PARTS;
use crate::kit::bs1770::{Meter, TruePeak};
use crate::kit::scope::{DOTS, FLOOR, Scope};
use crate::kit::split::{MOST, Tree};
use wright_core::SLICE;

/// Borders of the four parts, as they are at the start.
const USUAL: [f32; PARTS - 1] = [120.0, 1000.0, 5500.0];

pub const SLOTS: usize = 4;
/// Length of the kept part, and most that is read of a file.
pub const KEPT: f32 = 16.0;
pub const READ: f32 = 420.0;

/// Tables. What begins with "my" stays when another preset is loaded.
pub const LOAD: [&str; SLOTS] = ["my load 1", "my load 2", "my load 3", "my load 4"];
pub const SOUND: [&str; SLOTS] = ["my record 1", "my record 2", "my record 3", "my record 4"];
pub const FACTS: [&str; SLOTS] = ["my facts 1", "my facts 2", "my facts 3", "my facts 4"];

/// Names of the files. Tables hold numbers, so each letter is one.
pub const NAME: [&str; SLOTS] = ["my name 1", "my name 2", "my name 3", "my name 4"];

pub fn letters(name: &str) -> Vec<f32> {
    name.chars().take(60).map(|c| c as u32 as f32).collect()
}

/// The name again, cut to a length that fits its place.
pub fn name(table: &[f32], most: usize) -> String {
    let all: Vec<char> = table.iter().filter_map(|x| char::from_u32(*x as u32)).collect();
    if all.len() <= most { all.into_iter().collect() } else { all[..most.max(1) - 1].iter().chain(&['…']).collect() }
}

/// What is known about a recording: the first numbers of its table of facts, then its spectrum.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    pub loudness: f32,
    pub range: f32,
    pub top: f32,
    pub seconds: f32,
    /// Sides against the middle in dB, for the usual four parts.
    pub side: [f32; PARTS],
    /// Loudness of the kept part.
    pub kept: f32,
}

const HEAD: usize = 5 + PARTS;

pub fn facts(table: &[f32]) -> Option<(Facts, &[f32])> {
    if table.len() != HEAD + DOTS {
        return None;
    }
    Some((
        Facts {
            loudness: table[0],
            range: table[1],
            top: table[2],
            seconds: table[3],
            kept: table[4],
            side: std::array::from_fn(|k| table[5 + k]),
        },
        &table[HEAD..],
    ))
}

/// Frames that share one loudness step in the kept sound.
const BLOCK: usize = 64;

/// Measures a table as [`wright_core::audio::read`] makes it, and packs its loudest part: for
/// each block a scale, then both channels with twelve bits each in one number.
pub fn pack(table: &[f32]) -> Option<(Vec<f32>, Vec<f32>)> {
    let (rate, data) = table.split_first().filter(|(r, d)| **r > 4000.0 && d.len() > 16_384)?;
    let frames = data.len() / 2;
    let (mut meter, mut scope) = (Meter::new(*rate), Scope::new(*rate, 0));
    scope.adding = true;
    let mut peaks = [TruePeak::default(); 2];
    let mut top = 0f32;
    let mut tree = Tree::new(*rate);
    tree.set(&USUAL, 1);
    let mut ways = [[1e-9f64; 2]; PARTS];
    let mut parts = [[[0f64; 2]; SLICE]; MOST];
    for piece in data.chunks(2 * SLICE) {
        let mut x = [[0f64; 2]; SLICE];
        let n = piece.len() / 2;
        x.iter_mut().zip(piece.chunks_exact(2)).for_each(|(x, f)| *x = [f[0] as f64, f[1] as f64]);
        tree.run(&x[..n], &mut parts);
        for (w, p) in ways.iter_mut().zip(&parts) {
            for x in &p[..n] {
                w[0] += (0.5 * (x[0] + x[1])).powi(2);
                w[1] += (0.5 * (x[0] - x[1])).powi(2);
            }
        }
    }
    let hop = *rate as usize / 2;
    let mut power = vec![0f64; frames / hop + 1];
    for (k, f) in data.chunks_exact(2).enumerate() {
        let (l, r) = (f[0], f[1]);
        meter.push(l as f64, r as f64);
        scope.push(l, r);
        top = top.max(peaks[0].push(l)).max(peaks[1].push(r));
        power[k / hop] += (l * l + r * r) as f64;
    }
    if top < 1e-4 {
        return None;
    }
    let keep = ((KEPT * rate) as usize).min(frames) / BLOCK * BLOCK;
    let wide = (keep / hop).max(1);
    let last = power.len().saturating_sub(wide + 1);
    let loud = |i: usize| power[i..(i + wide).min(power.len())].iter().sum::<f64>();
    let start = ((0..=last).max_by(|a, b| loud(*a).total_cmp(&loud(*b))).unwrap_or(0) * hop).min(frames - keep);
    let part = &data[2 * start..2 * (start + keep)];
    let mut own = Meter::new(*rate);
    part.chunks_exact(2).for_each(|f| {
        own.push(f[0] as f64, f[1] as f64);
    });
    let mut sound = vec![*rate];
    for b in part.chunks_exact(2 * BLOCK) {
        let most = b.iter().fold(1e-6f32, |m, x| m.max(x.abs()));
        sound.push(most);
        sound.extend(b.chunks_exact(2).map(|f| {
            let q = |x: f32| (x / most * 2047.0).round() + 2048.0;
            q(f[0]) * 4096.0 + q(f[1])
        }));
    }
    let mut about = vec![meter.integrated(), meter.range(), 20.0 * top.log10(), frames as f32 / rate, own.integrated()];
    about.extend(ways.map(|w| 10.0 * (w[1] / w[0]).log10().max(-9.0) as f32));
    about.extend((0..DOTS).map(|k| scope.mean(k).max(FLOOR)));
    Some((sound, about))
}

/// A kept part, ready to be played at the rate of the engine.
pub struct Track {
    pub slot: usize,
    pub sound: [Vec<f32>; 2],
    pub loudness: f32,
}

pub fn unpack(sound: &[f32], rate: f32) -> Option<[Vec<f32>; 2]> {
    let (from, data) = sound.split_first().filter(|(r, d)| **r > 4000.0 && d.len() > BLOCK)?;
    let mut out = [Vec::new(), Vec::new()];
    for b in data.chunks_exact(BLOCK + 1) {
        for x in &b[1..] {
            let x = x.max(0.0) as u32;
            for (o, q) in out.iter_mut().zip([x >> 12, x & 4095]) {
                o.push((q as f32 - 2048.0) / 2047.0 * b[0]);
            }
        }
    }
    Some(if (from - rate).abs() < 1.0 { out } else { out.map(|x| resample(&x, *from as f64, rate as f64)) })
}

/// Another sample rate, with a filter of 48 taps that keeps everything below 20 kHz.
pub fn resample(x: &[f32], from: f64, to: f64) -> Vec<f32> {
    const REACH: isize = 24;
    let n = (x.len() as f64 * to / from) as usize;
    let cut = (to / from).min(1.0);
    let wide = REACH as f64 / cut;
    (0..n)
        .map(|k| {
            let at = k as f64 * from / to;
            let (a, b) = ((at - wide).ceil() as isize, (at + wide).floor() as isize);
            (a..=b)
                .map(|i| {
                    let d = at - i as f64;
                    let p = std::f64::consts::PI * d * cut;
                    let sinc = if p.abs() < 1e-9 { 1.0 } else { p.sin() / p };
                    let t = d / wide;
                    let w = 0.42 + 0.5 * (std::f64::consts::PI * t).cos() + 0.08 * (2.0 * std::f64::consts::PI * t).cos();
                    x.get(i.max(0) as usize).copied().unwrap_or(0.0) as f64 * if i < 0 { 0.0 } else { sinc * w * cut }
                })
                .sum::<f64>() as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn names_come_back() {
        assert_eq!(name(&letters("Größe – 12"), 20), "Größe – 12");
        assert_eq!(name(&letters("a very long name of a file"), 10), "a very lo…");
    }

    #[test]
    fn the_loudest_part_is_kept_and_sounds_the_same() {
        let rate = 44_100.0;
        // Quiet, then loud from 20 to 40 s, then quiet again.
        let mut table = vec![rate];
        for k in 0..(60.0 * rate) as usize {
            let t = k as f32 / rate;
            let a = if (20.0..40.0).contains(&t) { 0.5 } else { 0.02 };
            table.extend([a * (TAU * 1000.0 * t).sin(), a * (TAU * 1000.0 * t).sin()]);
        }
        let (sound, about) = pack(&table).expect("a table");
        let (f, spectrum) = facts(&about).expect("facts");
        assert!((f.kept + 6.0).abs() < 0.1 && (f.top + 6.0).abs() < 0.1 && (f.seconds - 60.0).abs() < 0.01, "{f:?}");
        assert!(f.side.iter().all(|s| *s < -60.0), "{f:?}");
        assert!(spectrum.iter().all(|x| x.is_finite()));
        let [l, r] = unpack(&sound, 48_000.0).expect("sound");
        assert!((l.len() as f32 / 48_000.0 - KEPT).abs() < 0.01 && l.len() == r.len());
        let x: Vec<f64> = l[4800..4800 + 96_000].iter().map(|x| *x as f64).collect();
        let level = wright_dsp::spectrum::tone_level(&x, 1000.0, 48_000.0);
        assert!((level + 6.02).abs() < 0.02, "{level}");
        // What is left without the tone.
        let power = x.iter().map(|x| x * x).sum::<f64>() / x.len() as f64;
        let left = (power - 0.125).abs() / 0.125;
        assert!(left < 1e-3, "{left}");
        // Everything is saved as text and has to be a plain number.
        assert!(sound.iter().all(|x| x.is_finite() && *x < 16_777_216.0));
    }
}

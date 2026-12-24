//! How the mean spectrum of finished music looks, for matching and for the assistant. The
//! curves are drawn after published averages of released records: about 5 dB less for every
//! octave in the middle, a hump in the bass, and a steeper fall above 4 kHz.

use super::scope::{DOTS, dot_hz};

pub struct Target {
    pub name: &'static str,
    /// Mean power in dB at the frequencies of [`AT`]; only the shape counts.
    shape: [f32; 13],
    /// How loud and how dense such music usually is: LUFS, and peak to loudness in dB.
    pub loudness: f32,
    pub crest: f32,
    /// Share of the side signal in the lows, middle and highs, in dB against the middle.
    pub width: [f32; 3],
}

const AT: [f32; 13] = [20.0, 40.0, 60.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0, 10_000.0, 14_000.0, 20_000.0];

const fn t(name: &'static str, shape: [f32; 13], loudness: f32, crest: f32, width: [f32; 3]) -> Target {
    Target { name, shape, loudness, crest, width }
}

pub const TARGETS: &[Target] = &[
    t("Pop", [-16.0, -1.0, 0.0, -1.5, -7.0, -11.5, -16.0, -20.5, -25.5, -32.0, -37.0, -42.0, -54.0], -9.0, 9.0, [-24.0, -11.0, -8.0]),
    t("Hip-hop", [-9.0, 1.5, 1.0, -3.0, -10.0, -15.0, -19.5, -24.0, -28.0, -34.0, -39.0, -44.5, -57.0], -9.0, 9.0, [-26.0, -13.0, -9.0]),
    t("Dance", [-14.0, 0.5, 1.5, -3.0, -9.5, -14.0, -18.0, -22.0, -26.5, -32.0, -36.0, -40.5, -52.0], -7.5, 7.5, [-28.0, -10.0, -7.0]),
    t(
        "Drum and bass",
        [-13.0, 0.0, 1.5, -2.5, -9.0, -14.5, -18.0, -21.5, -25.5, -31.0, -35.0, -40.0, -52.0],
        -6.5,
        7.0,
        [-28.0, -11.0, -7.0],
    ),
    t("Rock", [-24.0, -6.0, -1.0, -0.5, -5.0, -9.5, -13.5, -17.5, -22.5, -30.0, -36.5, -43.0, -56.0], -9.0, 9.5, [-22.0, -9.0, -8.0]),
    t("Metal", [-26.0, -7.0, -1.0, -0.5, -6.0, -12.0, -16.0, -18.5, -22.0, -29.0, -36.0, -43.0, -57.0], -8.0, 8.0, [-22.0, -7.0, -7.0]),
    t(
        "Rhythm and blues",
        [-12.0, 0.0, 0.5, -2.0, -8.0, -13.0, -18.0, -22.5, -27.5, -33.5, -38.0, -43.0, -55.0],
        -9.5,
        10.0,
        [-25.0, -11.0, -8.0],
    ),
    t(
        "Singer and guitar",
        [-28.0, -12.0, -6.0, -1.0, -2.0, -7.0, -12.5, -18.0, -24.0, -31.5, -37.5, -43.5, -57.0],
        -13.0,
        12.0,
        [-24.0, -12.0, -9.0],
    ),
    t("Jazz", [-25.0, -9.0, -3.0, 0.0, -4.0, -9.0, -14.5, -20.5, -27.0, -35.0, -41.0, -47.0, -60.0], -15.0, 14.0, [-20.0, -9.0, -8.0]),
    t(
        "Orchestra",
        [-30.0, -14.0, -8.0, -4.0, -1.5, -5.5, -12.0, -19.5, -28.0, -38.0, -45.0, -51.0, -64.0],
        -18.0,
        17.0,
        [-12.0, -7.0, -7.0],
    ),
    t("Film", [-10.0, -2.0, -1.0, -2.0, -6.0, -11.0, -16.5, -22.0, -28.0, -36.0, -42.0, -48.0, -60.0], -16.0, 16.0, [-18.0, -9.0, -7.0]),
    t("Lo-fi", [-22.0, -4.0, 0.0, -0.5, -4.5, -9.0, -15.0, -21.5, -30.0, -42.0, -51.0, -60.0, -74.0], -13.0, 11.0, [-22.0, -13.0, -12.0]),
    t("Speech", [-50.0, -34.0, -20.0, -4.0, 0.0, -2.0, -9.0, -16.0, -21.0, -28.0, -34.0, -40.0, -54.0], -16.0, 13.0, [-60.0, -60.0, -60.0]),
    t(
        "Even in every octave",
        [0.0, -3.0, -4.8, -7.0, -10.0, -13.0, -16.0, -19.0, -22.0, -25.1, -27.0, -28.5, -30.0],
        -14.0,
        12.0,
        [-15.0, -10.0, -10.0],
    ),
];

impl Target {
    pub fn at(&self, f: f32) -> f32 {
        let i = AT.iter().rposition(|a| *a <= f).unwrap_or(0).min(AT.len() - 2);
        let t = (f / AT[i]).ln() / (AT[i + 1] / AT[i]).ln();
        // Beyond the ends the last piece goes on, but not for ever.
        let t = t.clamp(-1.0, 1.6);
        self.shape[i] + (self.shape[i + 1] - self.shape[i]) * t
    }

    pub fn curve(&self) -> Vec<f32> {
        smooth(&(0..DOTS).map(|k| self.at(dot_hz(k as f32))).collect::<Vec<_>>(), 5)
    }
}

/// Mean over `reach` neighbours on both sides.
pub fn smooth(x: &[f32], reach: usize) -> Vec<f32> {
    (0..x.len())
        .map(|k| {
            let part = &x[k.saturating_sub(reach)..(k + reach + 1).min(x.len())];
            part.iter().sum::<f32>() / part.len() as f32
        })
        .collect()
}

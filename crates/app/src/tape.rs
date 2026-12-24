//! A sound file that plays into the chain.

use crate::audio::resample;
use std::path::Path;

/// Longest file, in seconds.
const LONGEST: f32 = 1200.0;
/// Columns of the picture of the wave.
pub const COLUMNS: usize = 800;

#[derive(Default)]
pub struct Tape {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

/// A file as it is, before it gets the rate of the output.
#[derive(Debug)]
pub struct Recording {
    pub name: String,
    pub rate: f32,
    left: Vec<f32>,
    right: Vec<f32>,
    /// Highest and lowest point of every column.
    pub picture: Vec<(f32, f32)>,
}

impl Recording {
    pub fn read(path: &Path) -> Result<Self, String> {
        let table = wright_core::audio::read(path, LONGEST)?;
        let (rate, data) = table.split_first().ok_or("the file is empty")?;
        let left: Vec<f32> = data.iter().step_by(2).copied().collect();
        let right: Vec<f32> = data.iter().skip(1).step_by(2).copied().collect();
        let n = left.len();
        let picture = (0..COLUMNS)
            .map(|k| {
                let part = k * n / COLUMNS..((k + 1) * n / COLUMNS).max(k * n / COLUMNS + 1).min(n);
                left[part.clone()].iter().chain(&right[part]).fold((0f32, 0f32), |(low, high), x| (low.min(*x), high.max(*x)))
            })
            .collect();
        let name = path.file_stem().map_or_else(|| "Sound".into(), |n| n.to_string_lossy().into_owned());
        Ok(Self { name, rate: *rate, left, right, picture })
    }

    pub fn seconds(&self) -> f32 {
        self.left.len() as f32 / self.rate
    }

    pub fn at_rate(&self, rate: f32) -> Tape {
        if rate == self.rate {
            return Tape { left: self.left.clone(), right: self.right.clone() };
        }
        let [left, right] = resample(&self.left, &self.right, self.rate as f64, rate as f64);
        Tape { left, right }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_rate_keeps_pitch_and_length() {
        let sine = |rate: f32| -> Vec<f32> {
            (0..rate as usize).map(|i| 0.5 * (std::f32::consts::TAU * 3000.0 * i as f32 / rate).sin()).collect()
        };
        let file = Recording { name: String::new(), rate: 44_100.0, left: sine(44_100.0), right: vec![0.0; 44_100], picture: Vec::new() };
        let tape = file.at_rate(48_000.0);
        assert!((tape.left.len() as i32 - 48_000).abs() < 3, "{}", tape.left.len());
        let wanted = sine(48_000.0);
        // Leaves out both ends, where the filter meets the silence around the file.
        let error = (200..47_000).map(|i| (tape.left[i] - wanted[i]).abs()).fold(0.0, f32::max);
        assert!(error < 0.003, "{error}");
        assert!(tape.right.iter().all(|x| *x == 0.0));
    }
}

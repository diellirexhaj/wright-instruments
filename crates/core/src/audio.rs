//! Reads audio files that the player drops in.

use std::path::Path;

/// `[rate, left, right, …]`, at most `seconds` long.
pub fn read(path: &Path, seconds: f32) -> Result<Vec<f32>, String> {
    let mut file = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = file.spec();
    let channels = spec.channels.max(1) as usize;
    let most = (seconds * spec.sample_rate as f32) as usize * channels;
    let all: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => file.samples::<f32>().take(most).map_while(Result::ok).collect(),
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1i64 << (spec.bits_per_sample.max(1) - 1)) as f32;
            file.samples::<i32>().take(most).map_while(Result::ok).map(|x| x as f32 * scale).collect()
        }
    };
    if all.len() < channels * 16 {
        return Err("the file is empty".into());
    }
    let mut out = vec![spec.sample_rate as f32];
    for frame in all.chunks_exact(channels) {
        out.push(frame[0]);
        out.push(frame[1.min(channels - 1)]);
    }
    Ok(out)
}

/// What [`read`] has stored, at another rate: left and right.
pub fn at_rate(table: &[f32], rate: f32) -> [Vec<f32>; 2] {
    let Some((from, data)) = table.split_first().filter(|(r, d)| **r > 1000.0 && d.len() >= 8) else {
        return Default::default();
    };
    let frames = data.len() / 2;
    let step = (from / rate) as f64;
    let n = (frames as f64 / step) as usize;
    // Averaging over the step keeps the worst of the aliasing away when it goes down.
    let reach = (step.ceil() as usize).max(1);
    [0, 1].map(|c| {
        (0..n)
            .map(|k| {
                (0..reach)
                    .map(|j| {
                        let at = k as f64 * step + j as f64 * step / reach as f64;
                        let (i, f) = (at as usize, at.fract() as f32);
                        let g = |i: usize| data.get(2 * i + c).copied().unwrap_or(0.0);
                        g(i) * (1.0 - f) + g(i + 1) * f
                    })
                    .sum::<f32>()
                    / reach as f32
            })
            .collect()
    })
}

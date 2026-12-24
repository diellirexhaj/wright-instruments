//! Which frequency a key has: concert pitch, historical temperaments, and Scala files.

/// Cents above C for the twelve keys, relative to equal temperament's hundreds.
pub const TEMPERAMENTS: [(&str, [f32; 12]); 12] = [
    ("Equal", [0.0; 12]),
    ("Just major", [0.0, 11.73, 3.91, 15.64, -13.69, -1.96, -9.78, 1.96, 13.69, -15.64, 17.60, -11.73]),
    ("Pythagorean", [0.0, -9.78, 3.91, -5.87, 7.82, -1.96, 11.73, 1.96, -7.82, 5.87, -3.91, 9.78]),
    ("Meantone 1/4", [0.0, -23.95, -6.84, 10.26, -13.69, 3.42, -20.53, -3.42, -27.37, -10.26, 6.84, -17.11]),
    ("Werckmeister III", [0.0, -9.78, -7.82, -5.87, -9.78, -1.96, -11.73, -3.91, -7.82, -11.73, -3.91, -7.82]),
    ("Kirnberger III", [0.0, -9.78, -6.84, -5.87, -13.69, -1.96, -9.78, -3.42, -7.82, -10.26, -3.91, -11.73]),
    ("Vallotti", [0.0, -5.87, -3.91, -1.96, -7.82, 1.96, -7.82, -1.96, -3.91, -5.87, 0.0, -9.78]),
    ("Young II", [0.0, -9.78, -3.91, -5.87, -7.82, -1.96, -11.73, -1.96, -7.82, -5.87, -3.91, -9.78]),
    ("Arabic (E, B half flat)", [0.0, 0.0, 0.0, 0.0, -50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -50.0]),
    ("Gamelan slendro", [0.0, 0.0, 40.0, -60.0, 80.0, -20.0, -120.0, 20.0, -80.0, 60.0, -40.0, -140.0]),
    ("19 tones", [0.0, -36.84, -10.53, 15.79, -21.05, 5.26, -31.58, -5.26, -42.11, -15.79, 10.53, -26.32]),
    ("Scala file", [0.0; 12]),
];

pub const TEMPERAMENT_NAMES: &[&str] = &[
    "Equal",
    "Just major",
    "Pythagorean",
    "Meantone 1/4",
    "Werckmeister III",
    "Kirnberger III",
    "Vallotti",
    "Young II",
    "Arabic half flats",
    "Slendro",
    "19 tones",
    "Scala file",
];

pub const NOTES: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// Frequencies of all keys.
#[derive(Clone, Debug)]
pub struct Tuning {
    pub hz: [f32; 128],
}

impl Default for Tuning {
    fn default() -> Self {
        Self::new(440.0, 0, 0, &[])
    }
}

impl Tuning {
    /// `scale` is the result of [`scala`], used for the last temperament.
    pub fn new(a4: f32, temperament: usize, root: usize, scale: &[f32]) -> Self {
        let last = TEMPERAMENTS.len() - 1;
        let mut hz = [0.0; 128];
        for (key, f) in hz.iter_mut().enumerate() {
            let cents = if temperament >= last && !scale.is_empty() {
                let from = key as i32 - 60 - root as i32;
                let n = scale.len() as i32;
                let (turn, step) = (from.div_euclid(n), from.rem_euclid(n) as usize);
                let above = if step == 0 { 0.0 } else { scale[step - 1] };
                turn as f32 * scale[scale.len() - 1] + above - 900.0 + root as f32 * 100.0
            } else {
                let t = TEMPERAMENTS[temperament.min(last)].1;
                // The root keeps its place, and so does the A the others tune to.
                let of = |k: usize| t[(k + 12 - root) % 12];
                (key as f32 - 69.0) * 100.0 + of(key % 12) - of(9)
            };
            *f = a4 * (cents / 1200.0).exp2();
        }
        Self { hz }
    }

    /// Between two keys too.
    #[inline]
    pub fn at(&self, note: f32) -> f32 {
        let n = note.clamp(0.0, 126.999);
        let k = n as usize;
        self.hz[k] * (self.hz[k + 1] / self.hz[k]).powf(n - k as f32)
    }
}

/// Reads a Scala `.scl` file and returns the steps in cents; the last one is the octave.
pub fn scala(text: &str) -> Result<Vec<f32>, String> {
    let mut lines = text.lines().filter(|l| !l.trim_start().starts_with('!'));
    lines.next().ok_or("the file is empty")?;
    let count: usize = lines.next().and_then(|l| l.split_whitespace().next()?.parse().ok()).ok_or("the number of notes is missing")?;
    let mut steps = Vec::new();
    for line in lines.take(count) {
        let word = line.split_whitespace().next().ok_or("a line is empty")?;
        let cents = if word.contains('.') {
            word.parse::<f32>().map_err(|_| format!("cannot read {word:?}"))?
        } else {
            let (a, b) = word.split_once('/').unwrap_or((word, "1"));
            let ratio = a
                .parse::<f64>()
                .ok()
                .zip(b.parse::<f64>().ok())
                .filter(|(a, b)| *a > 0.0 && *b > 0.0)
                .ok_or(format!("cannot read {word:?}"))?;
            1200.0 * (ratio.0 / ratio.1).log2() as f32
        };
        steps.push(cents);
    }
    if steps.is_empty() || steps.len() != count || steps[count - 1] <= 0.0 {
        return Err("notes are missing".into());
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_is_a_and_octaves_are_clean() {
        for t in 0..TEMPERAMENTS.len() - 1 {
            for root in 0..12 {
                let tuning = Tuning::new(442.0, t, root, &[]);
                assert!((tuning.hz[69] - 442.0).abs() < 0.01, "{t} {root}");
                assert!((tuning.hz[72] / tuning.hz[60] - 2.0).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn scala_files_are_understood() {
        let s = scala("! x.scl\n!\nJust\n 7\n!\n 9/8\n 5/4\n 4/3\n 3/2\n 5/3\n 15/8\n 2/1\n").unwrap();
        assert!((s[3] - 701.955).abs() < 0.01 && s[6] == 1200.0);
        let twelve: String = (1..=12).map(|k| format!("{}.0\n", k * 100)).collect();
        let t = Tuning::new(440.0, 11, 0, &scala(&format!("Equal\n12\n{twelve}")).unwrap());
        for k in 0..128 {
            assert!((t.hz[k] / wright_dsp::hz(k as f32) - 1.0).abs() < 1e-4, "{k}");
        }
        assert!(scala("nothing").is_err());
    }
}

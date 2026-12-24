//! The pipes: what kinds of stops there are, how each of them sounds from its lowest to its
//! highest pipe, and the waves calculated from that.

use std::sync::OnceLock;
use wright_dsp::osc::sine;

/// How a pipe speaks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Principal,
    Flute,
    String,
    Reed,
}

/// The spectrum of a family of pipes, in decibels against the first partial.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub kind: Kind,
    /// Decibels lost from one partial to the next near the bottom.
    pub fall: f32,
    /// Bends the fall: below 1 the high partials live longer.
    pub bow: f32,
    /// Extra decibels for the second, the third, and all other even partials.
    pub second: f32,
    pub third: f32,
    pub even: f32,
    /// A hump that stays at one pitch, as resonators make: frequency, width in octaves, decibels.
    pub hump: (f32, f32, f32),
    /// How much noise the mouth makes when it starts and while it speaks.
    pub chiff: f32,
    pub breath: f32,
    /// Milliseconds until the pipe of middle C has spoken.
    pub speak: f32,
}

const T: Tone = Tone {
    kind: Kind::Principal,
    fall: 7.0,
    bow: 0.9,
    second: 0.0,
    third: 0.0,
    even: 0.0,
    hump: (1000.0, 1.0, 0.0),
    chiff: 0.5,
    breath: 0.3,
    speak: 45.0,
};
const FLUTE: Tone = Tone { kind: Kind::Flute, fall: 15.0, bow: 0.8, chiff: 0.6, breath: 0.6, speak: 55.0, ..T };
const STRING: Tone = Tone { kind: Kind::String, fall: 3.6, bow: 0.95, chiff: 0.25, breath: 0.35, speak: 90.0, ..T };
const REED: Tone = Tone { kind: Kind::Reed, fall: 2.4, bow: 1.0, chiff: 0.05, breath: 0.08, speak: 28.0, ..T };

pub const TONES: [Tone; 26] = [
    // 0-4: principals
    T,
    Tone { fall: 8.5, chiff: 0.35, speak: 60.0, ..T },
    Tone { fall: 5.6, chiff: 0.6, speak: 35.0, ..T },
    Tone { fall: 6.2, bow: 0.85, chiff: 0.45, speak: 30.0, ..T },
    Tone { fall: 10.0, second: 2.0, chiff: 0.8, breath: 0.45, speak: 80.0, ..T },
    // 5-12: flutes
    Tone { even: -24.0, second: -16.0, third: 6.0, fall: 14.0, chiff: 0.9, ..FLUTE },
    Tone { even: -20.0, second: -14.0, third: 12.0, fall: 12.0, hump: (2400.0, 0.7, 6.0), chiff: 0.8, ..FLUTE },
    Tone { fall: 13.0, second: 2.0, chiff: 0.45, speak: 60.0, ..FLUTE },
    Tone { fall: 11.0, second: 3.0, chiff: 0.35, speak: 45.0, breath: 0.5, ..FLUTE },
    Tone { fall: 17.0, chiff: 0.7, ..FLUTE },
    Tone { even: -26.0, second: -20.0, third: 15.0, fall: 9.0, chiff: 1.0, ..FLUTE },
    Tone { fall: 19.0, second: -4.0, chiff: 0.35, speak: 110.0, breath: 0.4, ..FLUTE },
    Tone { fall: 9.5, second: 4.0, third: 2.0, chiff: 0.55, ..FLUTE },
    // 13-17: strings
    STRING,
    Tone { fall: 4.6, speak: 100.0, ..STRING },
    Tone { fall: 2.8, second: 3.0, third: 2.0, speak: 80.0, ..STRING },
    Tone { fall: 6.0, chiff: 0.15, speak: 120.0, ..STRING },
    Tone { fall: 5.0, second: 2.0, chiff: 0.4, speak: 70.0, ..STRING },
    // 18-25: reeds
    Tone { hump: (1500.0, 1.4, 4.0), ..REED },
    Tone { fall: 1.9, hump: (2300.0, 1.2, 6.0), speak: 22.0, ..REED },
    Tone { fall: 3.4, second: 2.0, hump: (1100.0, 0.8, 8.0), speak: 40.0, ..REED },
    Tone { even: -16.0, second: -12.0, fall: 3.0, hump: (1600.0, 0.9, 4.0), ..REED },
    Tone { fall: 3.2, hump: (700.0, 0.5, 10.0), speak: 35.0, second: -3.0, ..REED },
    Tone { fall: 2.6, hump: (450.0, 1.2, 5.0), speak: 45.0, ..REED },
    Tone { even: -9.0, fall: 4.2, hump: (900.0, 0.8, 5.0), speak: 40.0, ..REED },
    Tone { fall: 2.0, hump: (3000.0, 0.9, 9.0), second: -4.0, speak: 20.0, ..REED },
];

/// A stop that can be put into any place of the organ.
#[derive(Clone, Copy, Debug)]
pub struct Rank {
    pub name: &'static str,
    /// As it stands on the knob.
    pub feet: &'static str,
    /// Semitones above the key for each row of pipes at the lowest C. Mixtures have several and
    /// go back by a fourth or a fifth on the way up.
    pub rows: &'static [f32],
    pub tone: u8,
    pub level: f32,
    /// Cents above the others, for beating stops.
    pub cents: f32,
}

const fn r(name: &'static str, feet: &'static str, rows: &'static [f32], tone: u8, level: f32) -> Rank {
    Rank { name, feet, rows, tone, level, cents: 0.0 }
}
const fn beat(name: &'static str, feet: &'static str, rows: &'static [f32], tone: u8, level: f32, cents: f32) -> Rank {
    Rank { name, feet, rows, tone, level, cents }
}

const F32: &[f32] = &[-24.0];
const F16: &[f32] = &[-12.0];
const F10: &[f32] = &[-5.0];
const F8: &[f32] = &[0.0];
const F5: &[f32] = &[7.02];
const F4: &[f32] = &[12.0];
const F2B: &[f32] = &[19.02];
const F2: &[f32] = &[24.0];
const F1C: &[f32] = &[27.86];
const F1B: &[f32] = &[31.02];
const F1A: &[f32] = &[33.69];
const F1: &[f32] = &[36.0];

pub const RANKS: [Rank; 82] = [
    // 0-15: principals
    r("Principal", "32", F32, 1, -1.0),
    r("Principal", "16", F16, 1, -1.0),
    r("Open wood", "16", F16, 4, 1.0),
    r("Principal", "8", F8, 0, 0.0),
    r("Open diapason", "8", F8, 1, 1.0),
    r("Montre", "8", F8, 2, 0.0),
    r("Octave", "8", F8, 0, 0.0),
    r("Octave", "4", F4, 3, -3.0),
    r("Prestant", "4", F4, 2, -3.0),
    r("Choral bass", "4", F4, 3, -1.0),
    r("Quint", "10 2/3", F10, 1, -4.0),
    r("Quint", "5 1/3", F5, 1, -6.0),
    r("Twelfth", "2 2/3", F2B, 0, -7.0),
    r("Fifteenth", "2", F2, 3, -6.0),
    r("Super octave", "1", F1, 3, -9.0),
    r("Violin principal", "8", F8, 2, -2.0),
    // 16-36: flutes
    r("Sub bass", "32", F32, 9, 1.0),
    r("Sub bass", "16", F16, 5, 1.0),
    r("Bourdon", "16", F16, 5, -1.0),
    r("Bourdon", "8", F8, 5, -2.0),
    r("Stopped flute", "8", F8, 5, -1.0),
    r("Chimney flute", "8", F8, 6, -2.0),
    r("Harmonic flute", "8", F8, 8, 0.0),
    r("Hollow flute", "8", F8, 7, -1.0),
    r("Bass flute", "8", F8, 9, 0.0),
    r("Quintadena", "8", F8, 10, -4.0),
    r("Dulcet flute", "8", F8, 11, -4.0),
    r("Open flute", "4", F4, 12, -4.0),
    r("Chimney flute", "4", F4, 6, -5.0),
    r("Octave flute", "4", F4, 8, -3.0),
    r("Nazard", "2 2/3", F2B, 7, -6.0),
    r("Forest flute", "2", F2, 9, -5.0),
    r("Piccolo", "2", F2, 8, -5.0),
    r("Tierce", "1 3/5", F1C, 7, -8.0),
    r("Larigot", "1 1/3", F1B, 9, -8.0),
    r("Seventh", "1 1/7", F1A, 9, -11.0),
    r("Whistle", "1", F1, 9, -8.0),
    // 37-48: strings
    r("Violone", "16", F16, 13, -3.0),
    r("Gamba", "8", F8, 13, -3.0),
    r("Salicional", "8", F8, 14, -5.0),
    r("Viola", "8", F8, 15, -4.0),
    r("Dulciana", "8", F8, 16, -7.0),
    r("Aeoline", "8", F8, 16, -9.0),
    beat("Heavenly voice", "8", F8, 14, -5.0, 11.0),
    beat("Unda maris", "8", F8, 11, -5.0, -9.0),
    beat("Vox angelica", "8", F8, 16, -8.0, 8.0),
    r("Cello", "8", F8, 15, -3.0),
    r("Fugara", "4", F4, 17, -7.0),
    r("Violina", "4", F4, 14, -8.0),
    // 49-60: mixtures
    r("Mixture IV", "2", &[24.0, 31.02, 36.0, 43.02], 3, -10.0),
    r("Mixture V", "2 2/3", &[19.02, 24.0, 31.02, 36.0, 43.02], 3, -10.0),
    r("Sharp IV", "1", &[36.0, 43.02, 48.0, 55.02], 2, -12.0),
    r("Cymbal III", "1/2", &[48.0, 55.02, 60.0], 2, -13.0),
    r("Furniture IV", "1 1/3", &[31.02, 36.0, 43.02, 48.0], 2, -11.0),
    r("Cornet V", "8", &[0.0, 12.0, 19.02, 24.0, 27.86], 7, -6.0),
    r("Cornet III", "2 2/3", &[19.02, 24.0, 27.86], 7, -7.0),
    r("Sesquialtera II", "2 2/3", &[19.02, 27.86], 0, -7.0),
    r("Tertian II", "1 3/5", &[27.86, 31.02], 0, -9.0),
    r("Pedal mixture IV", "5 1/3", &[7.02, 12.0, 19.02, 24.0], 1, -7.0),
    r("Progressive III", "2 2/3", &[19.02, 24.0, 31.02], 3, -9.0),
    r("Bells III", "1 1/3", &[31.02, 39.9, 46.0], 9, -10.0),
    // 61-81: reeds
    r("Contra bombarde", "32", F32, 23, 0.0),
    r("Bombarde", "16", F16, 18, 1.0),
    r("Trombone", "16", F16, 23, 1.0),
    r("Fagott", "16", F16, 20, -3.0),
    r("Dulcian", "16", F16, 24, -3.0),
    r("Trumpet", "8", F8, 18, 0.0),
    r("French trumpet", "8", F8, 19, 0.0),
    r("Horn", "8", F8, 23, 0.0),
    r("Tuba", "8", F8, 18, 3.0),
    r("Oboe", "8", F8, 20, -4.0),
    r("Cor anglais", "8", F8, 20, -4.0),
    r("Cromorne", "8", F8, 21, -3.0),
    r("Clarinet", "8", F8, 21, -4.0),
    r("Human voice", "8", F8, 22, -5.0),
    r("Regal", "8", F8, 25, -6.0),
    r("Shawm", "4", F4, 25, -6.0),
    r("Clarion", "4", F4, 19, -3.0),
    r("Trumpet", "4", F4, 18, -3.0),
    r("Rankett", "16", F16, 24, -5.0),
    r("State trumpets", "8", F8, 19, 4.0),
    r("Cornett", "2", F2, 24, -7.0),
];

/// Waves for every half octave, from the lowest pipe up.
pub const REGIONS: usize = 18;
pub const SIZE: usize = 1024;
/// Lowest pitch with waves of its own, as a key: 16 Hz.
pub const LOWEST: f32 = 12.0;

/// The deep part of the spectrum and the rest of it side by side, so that one look into memory
/// brings both, and one more point so that reading between two points needs no care at the end.
pub struct Waves(Vec<[f32; 2]>);

static NOTHING: [[f32; 2]; SIZE + 1] = [[0.0; 2]; SIZE + 1];

impl Waves {
    #[inline]
    pub fn get(&self, tone: usize, region: usize) -> &[[f32; 2]; SIZE + 1] {
        let at = (tone * REGIONS + region) * (SIZE + 1);
        self.0.get(at..).and_then(|x| x.first_chunk()).unwrap_or(&NOTHING)
    }
}

/// Level of a partial in decibels for a pipe that sounds at `hz`.
pub fn partial(t: &Tone, n: usize, hz: f32) -> f32 {
    let nf = n as f32;
    let octaves = (hz / 261.6).log2();
    // Small pipes are wide for their length and sound rounder.
    let fall = t.fall * (1.0 + 0.10 * octaves).clamp(0.6, 1.6);
    let mut level = -fall * (nf - 1.0).powf(t.bow);
    level += match n {
        1 => 0.0,
        2 => t.second,
        3 => t.third,
        n if n % 2 == 0 => t.even,
        _ => 0.0,
    };
    let (f, width, up) = t.hump;
    let away = (nf * hz / f).log2() / width;
    level += up * (-away * away).exp();
    // Metal and air take the very top.
    level - 6.0 * (nf * hz / 7500.0).powi(2).min(9.0) + 1.2 * ((nf * 2.4 + t.fall).sin())
}

pub fn waves() -> &'static Waves {
    static WAVES: OnceLock<Waves> = OnceLock::new();
    WAVES.get_or_init(|| {
        let all = TONES.len() * REGIONS * (SIZE + 1);
        let mut out = vec![[0f32; 2]; all];
        let circle: Vec<f32> = (0..SIZE).map(|k| sine(k as f32 / SIZE as f32)).collect();
        for (k, t) in TONES.iter().enumerate() {
            for region in 0..REGIONS {
                // Made for the highest pipe that uses it, so that nothing folds back.
                let hz = wright_dsp::hz(LOWEST + 6.0 * region as f32 + 3.0);
                let most = ((17_000.0 / (hz * 1.19)) as usize).clamp(1, SIZE / 3);
                let at = (k * REGIONS + region) * (SIZE + 1);
                let mut power = 0f32;
                for n in 1..=most {
                    let a = wright_dsp::db(partial(t, n, hz));
                    if a < 3e-5 {
                        continue;
                    }
                    power += a * a;
                    // The first partials belong to the body, then it goes over into the edge.
                    let deep =
                        if t.kind == Kind::Reed { 1.0 / (1.0 + (n as f32 / 4.0).powi(2)) } else { 1.0 / (1.0 + (n as f32 / 1.8).powi(3)) };
                    // Reeds beat once in each turn: their partials start together.
                    let turn = if t.kind == Kind::Reed { 0.25 } else { ((n * n * 7) % 16) as f32 / 16.0 };
                    let shift = (turn * SIZE as f32) as usize;
                    for (i, x) in out[at..at + SIZE].iter_mut().enumerate() {
                        let y = a * circle[(i * n + shift) % SIZE];
                        x[0] += y * deep;
                        x[1] += y * (1.0 - deep);
                    }
                }
                let scale = 0.7 / (0.5 * power).sqrt().max(1e-6);
                out[at..at + SIZE].iter_mut().flatten().for_each(|x| *x *= scale);
                out[at + SIZE] = out[at];
            }
        }
        Waves(out)
    })
}

/// How far a row of a mixture has gone back at this key, in semitones. `key` counts from the
/// lowest C of a manual.
pub fn row(rank: &Rank, k: usize, key: i32) -> f32 {
    let base = rank.rows[k];
    if rank.rows.len() < 3 || base < 13.0 {
        return base;
    }
    // Highest pitch that is worth building: a pipe a centimetre long.
    let mut up = base;
    while key as f32 + 36.0 + up > 113.0 {
        up -= if (up - 7.02).rem_euclid(12.0) < 0.1 { 7.02 } else { 4.98 };
    }
    up
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_are_even_and_finite() {
        let w = waves();
        for tone in 0..TONES.len() {
            for region in 0..REGIONS {
                let a = w.get(tone, region);
                let rms = (a.iter().map(|x| (x[0] + x[1]).powi(2)).sum::<f32>() / SIZE as f32).sqrt();
                assert!((0.6..0.8).contains(&rms), "{tone} {region}: {rms}");
                assert_eq!(a[0], a[SIZE]);
            }
        }
    }

    #[test]
    fn mixtures_go_back_instead_of_ending() {
        let mixture = RANKS.iter().find(|r| r.name == "Mixture IV").expect("in the list");
        assert_eq!(row(mixture, 0, 0), 24.0);
        for key in 0..61 {
            for k in 0..4 {
                assert!(key as f32 + 36.0 + row(mixture, k, key) <= 113.0);
            }
        }
        assert!(row(mixture, 3, 60) < 30.0);
    }
}

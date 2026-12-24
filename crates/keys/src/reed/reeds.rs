//! Free reeds: a tongue of steel swings through a slot that fits it closely and lets the air pass
//! in puffs. The waves are calculated from that, for five strengths of the wind.

use std::sync::OnceLock;
use wright_dsp::osc::sine;

/// How a set of tongues is built.
#[derive(Clone, Copy)]
pub struct Steel {
    /// Thickness of the plate against the widest swing, and how far the tongue stands above it.
    pub plate: f32,
    pub lift: f32,
    /// Air that passes at the sides of the tongue all the time.
    pub gap: f32,
    /// How much the tongue bends out of its simple swing.
    pub curl: f32,
    /// How strongly the high partials come out, and the partial where they end.
    pub sharp: f32,
    pub end: f32,
    /// Turns until the tongue swings fully.
    pub turns: f32,
    /// Cents it falls when the wind is strong.
    pub drop: f32,
}

pub const STEELS: [Steel; 8] = [
    // 0 hand made, 1 bright and thin, 2 long and dark (bass), 3 brass
    Steel { plate: 0.30, lift: 0.16, gap: 0.05, curl: 0.10, sharp: 0.55, end: 34.0, turns: 13.0, drop: 6.0 },
    Steel { plate: 0.22, lift: 0.10, gap: 0.03, curl: 0.16, sharp: 0.72, end: 52.0, turns: 10.0, drop: 8.0 },
    Steel { plate: 0.34, lift: 0.24, gap: 0.07, curl: 0.08, sharp: 0.45, end: 60.0, turns: 9.0, drop: 9.0 },
    Steel { plate: 0.42, lift: 0.22, gap: 0.09, curl: 0.06, sharp: 0.40, end: 24.0, turns: 18.0, drop: 7.0 },
    // 4 mouth organ, 5 long scale zinc, 6 suction organ, 7 bamboo pipe
    Steel { plate: 0.26, lift: 0.30, gap: 0.06, curl: 0.22, sharp: 0.62, end: 28.0, turns: 8.0, drop: 12.0 },
    Steel { plate: 0.20, lift: 0.08, gap: 0.03, curl: 0.12, sharp: 0.80, end: 44.0, turns: 11.0, drop: 5.0 },
    Steel { plate: 0.50, lift: 0.30, gap: 0.12, curl: 0.04, sharp: 0.30, end: 18.0, turns: 24.0, drop: 4.0 },
    Steel { plate: 0.40, lift: 0.02, gap: 0.05, curl: 0.05, sharp: 0.60, end: 22.0, turns: 10.0, drop: 3.0 },
];

/// Where the sound comes out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Bellows between two wooden sides.
    Box,
    /// Two small ends with buttons and the bellows between them.
    Hand,
    /// Blown with the mouth, held in the hands.
    Mouth,
    /// Stands on a table or on the floor.
    Table,
}

pub struct Build {
    pub name: &'static str,
    pub shape: Shape,
    /// Tongues of the right and of the left side.
    pub steel: usize,
    pub low_steel: usize,
    /// Resonances of the body: Hz, width in octaves and decibels.
    pub body: [(f32, f32, f32); 3],
    /// Below and above these it lets little through.
    pub floor: f32,
    pub top: f32,
    /// Lowest and highest key it was built with.
    pub keys: (u8, u8),
}

const fn b(
    name: &'static str,
    shape: Shape,
    steel: usize,
    low_steel: usize,
    body: [(f32, f32, f32); 3],
    floor: f32,
    top: f32,
    keys: (u8, u8),
) -> Build {
    Build { name, shape, steel, low_steel, body, floor, top, keys }
}

pub const BUILDS: [Build; 16] = [
    b("Piano accordion", Shape::Box, 0, 2, [(480.0, 1.2, 4.0), (1250.0, 0.9, 5.0), (3100.0, 1.0, 3.0)], 60.0, 9500.0, (53, 93)),
    b("Concert accordion", Shape::Box, 0, 2, [(420.0, 1.0, 5.0), (900.0, 0.8, 6.0), (2600.0, 1.2, 1.0)], 50.0, 8200.0, (41, 96)),
    b("Button accordion", Shape::Box, 1, 2, [(620.0, 1.1, 3.0), (1600.0, 0.9, 6.0), (3600.0, 0.9, 4.0)], 70.0, 11000.0, (46, 96)),
    b("Village box", Shape::Box, 1, 2, [(750.0, 0.9, 6.0), (1900.0, 0.7, 7.0), (4200.0, 0.8, 3.0)], 110.0, 9000.0, (55, 91)),
    b("Bandoneon", Shape::Hand, 5, 5, [(360.0, 0.8, 4.0), (1450.0, 0.7, 7.0), (2700.0, 0.6, 5.0)], 60.0, 8800.0, (36, 95)),
    b("English concertina", Shape::Hand, 3, 3, [(900.0, 0.9, 5.0), (1750.0, 0.6, 6.0), (3300.0, 0.8, 3.0)], 160.0, 8500.0, (55, 103)),
    b("German concertina", Shape::Hand, 1, 1, [(700.0, 0.8, 5.0), (1500.0, 0.6, 7.0), (3900.0, 0.9, 4.0)], 140.0, 9500.0, (48, 98)),
    b("Ten holes", Shape::Mouth, 4, 4, [(820.0, 1.0, 4.0), (2100.0, 0.8, 7.0), (3900.0, 0.8, 5.0)], 180.0, 10500.0, (55, 98)),
    b("Chromatic mouth organ", Shape::Mouth, 3, 3, [(700.0, 1.1, 4.0), (1700.0, 0.9, 5.0), (3200.0, 0.9, 3.0)], 170.0, 9500.0, (55, 103)),
    b("Tremolo mouth organ", Shape::Mouth, 4, 4, [(950.0, 0.9, 4.0), (2400.0, 0.7, 6.0), (4500.0, 0.8, 4.0)], 200.0, 11000.0, (55, 96)),
    b("Bass mouth organ", Shape::Mouth, 2, 2, [(260.0, 0.9, 5.0), (750.0, 0.8, 6.0), (1700.0, 0.8, 4.0)], 40.0, 5200.0, (28, 60)),
    b("Melodica", Shape::Mouth, 1, 1, [(1050.0, 0.8, 6.0), (2300.0, 0.6, 6.0), (4100.0, 0.7, 2.0)], 200.0, 7800.0, (53, 89)),
    b("Hand harmonium", Shape::Table, 3, 3, [(310.0, 0.8, 5.0), (780.0, 0.7, 6.0), (1900.0, 0.9, 4.0)], 70.0, 7000.0, (36, 84)),
    b("Parlour organ", Shape::Table, 6, 6, [(240.0, 0.9, 4.0), (620.0, 0.8, 4.0), (1500.0, 1.0, 1.0)], 45.0, 5200.0, (29, 89)),
    b("Bamboo mouth organ", Shape::Mouth, 7, 7, [(1300.0, 0.6, 7.0), (2900.0, 0.5, 8.0), (5200.0, 0.7, 5.0)], 260.0, 12000.0, (57, 98)),
    b("Toy squeezebox", Shape::Box, 1, 1, [(1150.0, 0.5, 9.0), (2700.0, 0.5, 8.0), (4300.0, 0.6, 2.0)], 300.0, 6000.0, (60, 84)),
];

pub const SIZE: usize = 1024;
/// Strengths of the wind with their own wave, from nothing to all.
pub const STRENGTHS: usize = 6;
pub const REGIONS: usize = 18;
/// Lowest pitch with waves of its own, as a key.
pub const LOWEST: f32 = 12.0;

pub struct Waves(Vec<f32>);

static NOTHING: [f32; SIZE + 1] = [0.0; SIZE + 1];

impl Waves {
    #[inline]
    pub fn get(&self, steel: usize, region: usize, strength: usize) -> &[f32; SIZE + 1] {
        let at = ((steel * REGIONS + region) * STRENGTHS + strength) * (SIZE + 1);
        self.0.get(at..).and_then(|x| x.first_chunk()).unwrap_or(&NOTHING)
    }
}

/// Air that passes a tongue at a moment of its turn, when it swings with this strength.
fn puff(s: &Steel, strength: f32, turn: f32) -> f32 {
    let wide = 0.25 + 0.75 * strength;
    let x = s.lift + wide * (sine(turn) + s.curl * strength * sine(2.0 * turn + 0.1));
    // It is open above the plate and below it, and nearly shut inside the slot.
    let soft = |x: f32| 0.5 * (x + (x * x + 0.0012).sqrt());
    let open = s.gap + soft(x) + 0.8 * soft(-x - s.plate);
    // A wide opening lets the wind before it break down.
    let open = open / (1.0 + 0.55 * open * open).sqrt();
    open * (0.15 + 0.85 * strength).sqrt()
}

pub fn waves() -> &'static Waves {
    static WAVES: OnceLock<Waves> = OnceLock::new();
    WAVES.get_or_init(|| {
        const POINTS: usize = SIZE;
        const MOST: usize = 240;
        let mut out = vec![0f32; STEELS.len() * REGIONS * STRENGTHS * (SIZE + 1)];
        let circle: Vec<f32> = (0..SIZE).map(|k| sine(k as f32 / SIZE as f32)).collect();
        for (k, s) in STEELS.iter().enumerate() {
            let mut full = 1.0;
            for strength in (1..STRENGTHS).rev() {
                let a = strength as f32 / (STRENGTHS - 1) as f32;
                let flow: Vec<f32> = (0..POINTS).map(|i| puff(s, a, i as f32 / POINTS as f32)).collect();
                // Partials of the puffs. What we hear is how quickly the air changes.
                let parts: Vec<(f32, f32)> = (1..=MOST)
                    .map(|n| {
                        let (mut re, mut im) = (0f32, 0f32);
                        for (i, y) in flow.iter().enumerate() {
                            re += y * circle[(i * n + SIZE / 4) % SIZE];
                            im += y * circle[(i * n) % SIZE];
                        }
                        let nf = n as f32;
                        let loud = nf.powf(s.sharp) / (1.0 + (nf / (s.end * (0.45 + 0.75 * a))).powi(2)) * 2.0 / POINTS as f32;
                        (re * loud, im * loud)
                    })
                    .collect();
                let power: f32 = parts.iter().map(|(a, b)| 0.5 * (a * a + b * b)).sum();
                if strength == STRENGTHS - 1 {
                    full = 0.5 / power.sqrt().max(1e-6);
                }
                for region in 0..REGIONS {
                    let hz = wright_dsp::hz(LOWEST + 6.0 * (region + 1) as f32);
                    let most = ((17_500.0 / hz) as usize).clamp(1, MOST);
                    let at = ((k * REGIONS + region) * STRENGTHS + strength) * (SIZE + 1);
                    let wave = &mut out[at..at + SIZE + 1];
                    for (n, (re, im)) in parts[..most].iter().enumerate().map(|(n, p)| (n + 1, p)) {
                        for (i, y) in wave[..SIZE].iter_mut().enumerate() {
                            *y += full * (re * circle[(i * n + SIZE / 4) % SIZE] + im * circle[(i * n) % SIZE]);
                        }
                    }
                    wave[SIZE] = wave[0];
                }
            }
        }
        Waves(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stronger_wind_is_louder_and_brighter() {
        let w = waves();
        for steel in 0..STEELS.len() {
            let mut last = (0.0, 0.0);
            for strength in 1..STRENGTHS {
                let wave = w.get(steel, 6, strength);
                let rms = (wave.iter().map(|x| x * x).sum::<f32>() / SIZE as f32).sqrt();
                let steep = (wave.windows(2).map(|p| (p[1] - p[0]).powi(2)).sum::<f32>() / SIZE as f32).sqrt() / rms;
                assert!(rms > last.0 && steep > last.1 * 0.98, "steel {steel}, strength {strength}: {rms} {steep} after {last:?}");
                last = (rms, steep);
            }
            assert!((0.3..0.6).contains(&last.0), "steel {steel}: {}", last.0);
        }
    }
}

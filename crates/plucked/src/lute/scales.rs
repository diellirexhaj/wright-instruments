//! Scales of many countries in cents above the root, quarter tones included.

/// Name, steps within the octave.
pub type Scale = (&'static str, &'static [f32]);

pub const SCALES: &[Scale] = &[
    ("Twelve equal steps", &[0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0]),
    ("Major", &[0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1100.0]),
    ("Minor", &[0.0, 200.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Harmonic minor", &[0.0, 200.0, 300.0, 500.0, 700.0, 800.0, 1100.0]),
    ("Dorian", &[0.0, 200.0, 300.0, 500.0, 700.0, 900.0, 1000.0]),
    ("Phrygian", &[0.0, 100.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Lydian", &[0.0, 200.0, 400.0, 600.0, 700.0, 900.0, 1100.0]),
    ("Mixolydian", &[0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1000.0]),
    ("Five notes, major", &[0.0, 200.0, 400.0, 700.0, 900.0]),
    ("Five notes, minor", &[0.0, 300.0, 500.0, 700.0, 1000.0]),
    ("Blues", &[0.0, 300.0, 500.0, 600.0, 700.0, 1000.0]),
    ("Pure major", &[0.0, 203.9, 386.3, 498.0, 702.0, 884.4, 1088.3]),
    // Arabic
    ("Rast", &[0.0, 200.0, 350.0, 500.0, 700.0, 900.0, 1050.0]),
    ("Bayati", &[0.0, 150.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Hijaz", &[0.0, 100.0, 400.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Hijazkar", &[0.0, 100.0, 400.0, 500.0, 700.0, 800.0, 1100.0]),
    ("Saba", &[0.0, 150.0, 300.0, 400.0, 700.0, 800.0, 1000.0]),
    ("Sikah", &[0.0, 150.0, 350.0, 550.0, 700.0, 850.0, 1050.0]),
    ("Huzam", &[0.0, 150.0, 350.0, 450.0, 750.0, 850.0, 1050.0]),
    ("Nahawand", &[0.0, 200.0, 300.0, 500.0, 700.0, 800.0, 1100.0]),
    ("Kurd", &[0.0, 100.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Nikriz", &[0.0, 200.0, 300.0, 600.0, 700.0, 900.0, 1000.0]),
    // Turkish and Persian
    ("Ushak", &[0.0, 135.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Huseyni", &[0.0, 158.0, 294.0, 498.0, 702.0, 860.0, 996.0]),
    ("Karcigar", &[0.0, 158.0, 294.0, 498.0, 611.0, 883.0, 996.0]),
    ("Segah", &[0.0, 113.0, 316.0, 520.0, 702.0, 815.0, 1088.0]),
    ("Shur", &[0.0, 140.0, 300.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Homayun", &[0.0, 140.0, 390.0, 500.0, 700.0, 800.0, 1000.0]),
    ("Chahargah", &[0.0, 140.0, 390.0, 500.0, 700.0, 840.0, 1090.0]),
    ("Dashti", &[0.0, 140.0, 300.0, 500.0, 660.0, 800.0, 1000.0]),
    // Balkan
    ("Raised fourth, minor", &[0.0, 200.0, 300.0, 600.0, 700.0, 900.0, 1000.0]),
    ("Two leaps", &[0.0, 200.0, 300.0, 600.0, 700.0, 800.0, 1100.0]),
    ("Piraeus", &[0.0, 100.0, 400.0, 600.0, 700.0, 800.0, 1100.0]),
    ("Highland, no half steps", &[0.0, 200.0, 500.0, 700.0, 900.0]),
    // Indian
    ("Yaman", &[0.0, 204.0, 386.0, 590.0, 702.0, 906.0, 1088.0]),
    ("Bhairav", &[0.0, 112.0, 386.0, 498.0, 702.0, 814.0, 1088.0]),
    ("Bhairavi", &[0.0, 112.0, 316.0, 498.0, 702.0, 814.0, 1018.0]),
    ("Kafi", &[0.0, 204.0, 316.0, 498.0, 702.0, 906.0, 1018.0]),
    ("Todi", &[0.0, 90.0, 294.0, 590.0, 702.0, 792.0, 1088.0]),
    ("Marwa", &[0.0, 112.0, 386.0, 590.0, 884.0, 1088.0]),
    ("Malkauns", &[0.0, 316.0, 498.0, 814.0, 1018.0]),
    ("Bhupali", &[0.0, 204.0, 386.0, 702.0, 884.0]),
    ("Darbari", &[0.0, 204.0, 290.0, 498.0, 702.0, 790.0, 996.0]),
    // East Asia
    ("Hirajoshi", &[0.0, 200.0, 300.0, 700.0, 800.0]),
    ("In", &[0.0, 100.0, 500.0, 700.0, 800.0]),
    ("Yo", &[0.0, 200.0, 500.0, 700.0, 900.0]),
    ("Kumoi", &[0.0, 200.0, 300.0, 700.0, 900.0]),
    ("Southern islands", &[0.0, 400.0, 500.0, 700.0, 1100.0]),
    ("Gong", &[0.0, 204.0, 408.0, 702.0, 906.0]),
    ("Yu", &[0.0, 294.0, 498.0, 702.0, 996.0]),
    // Africa and Indonesia
    ("Silaba", &[0.0, 190.0, 380.0, 500.0, 700.0, 880.0, 1075.0]),
    ("Sauta", &[0.0, 190.0, 380.0, 600.0, 700.0, 880.0, 1075.0]),
    ("Tomora", &[0.0, 185.0, 345.0, 495.0, 700.0, 870.0, 1035.0]),
    ("Seven equal steps", &[0.0, 171.4, 342.9, 514.3, 685.7, 857.1, 1028.6]),
    ("Tezeta", &[0.0, 200.0, 400.0, 700.0, 900.0]),
    ("Anchihoye", &[0.0, 100.0, 500.0, 600.0, 900.0]),
    ("Slendro", &[0.0, 240.0, 480.0, 720.0, 960.0]),
    ("Pelog", &[0.0, 120.0, 270.0, 540.0, 675.0, 785.0, 950.0]),
];

pub const NAMES: &[&str] = &{
    let mut out = [""; SCALES.len()];
    let mut i = 0;
    while i < SCALES.len() {
        out[i] = SCALES[i].0;
        i += 1;
    }
    out
};

/// What a key sounds, in cents above the root of its octave: the step of the scale that lies
/// next to it, and whether the key belongs to the scale at all.
pub fn step_near(scale: usize, class: usize) -> (f32, bool) {
    let at = class as f32 * 100.0;
    let mut best = (at, false);
    let mut far = 61.0;
    for s in SCALES[scale.min(SCALES.len() - 1)].1 {
        if (s - at).abs() < far {
            far = (s - at).abs();
            best = (*s, true);
        }
    }
    best
}

/// Cents above the root for the `n`th step of the scale, which may lie octaves away.
pub fn climb(scale: usize, n: i32) -> f32 {
    let s = SCALES[scale.min(SCALES.len() - 1)].1;
    let long = s.len() as i32;
    s[n.rem_euclid(long) as usize] + 1200.0 * n.div_euclid(long) as f32
}

/// The next note of the scale above or below a pitch in cents.
pub fn neighbour(scale: usize, cents: f32, up: bool) -> f32 {
    let octave = (cents / 1200.0).floor() * 1200.0;
    let s = SCALES[scale.min(SCALES.len() - 1)].1;
    let all = (-1..=1).flat_map(|o| s.iter().map(move |c| octave + c + 1200.0 * o as f32));
    if up { all.filter(|c| *c > cents + 25.0).fold(f32::MAX, f32::min) } else { all.filter(|c| *c < cents - 25.0).fold(f32::MIN, f32::max) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_climb_and_have_neighbours() {
        for (k, s) in SCALES.iter().enumerate() {
            assert!(s.1.windows(2).all(|w| w[0] < w[1]) && s.1[0] == 0.0 && *s.1.last().unwrap() < 1200.0, "{}", s.0);
            assert!(SCALES[..k].iter().all(|t| t.0 != s.0), "{} is there twice", s.0);
        }
        let rast = SCALES.iter().position(|s| s.0 == "Rast").unwrap();
        assert_eq!(step_near(rast, 4), (350.0, true));
        assert_eq!(step_near(rast, 1), (100.0, false));
        assert_eq!(climb(rast, 9), 1550.0);
        assert_eq!(climb(rast, -1), -150.0);
        assert_eq!(neighbour(rast, 0.0, false), -150.0);
        assert_eq!(neighbour(rast, 1050.0, true), 1200.0);
    }
}

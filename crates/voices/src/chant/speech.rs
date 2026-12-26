//! Speech sounds, and words that are typed the way they sound: `hey yeah woo brr skrrt`.
//!
//! A syllable is eight numbers: three consonants before the vowel, the vowel, the vowel it turns to
//! at the end, and three consonants after it. 0 means nothing, or the vowel of the window.

/// How the mouth stands during a part of a consonant. Frequencies belong to a tenor.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Loudness of the voice, of breath in the throat, and of hiss at the lips or teeth.
    pub voice: f32,
    pub air: f32,
    pub hiss: f32,
    pub hiss_hz: f32,
    pub hiss_q: f32,
    /// 0 leaves a formant where the vowel has it.
    pub f: [f32; 3],
    /// The nose is open, and which frequency the closed mouth swallows.
    pub nose: f32,
    pub zero: f32,
    pub secs: f32,
    /// Changes at once, like a burst.
    pub quick: bool,
}

const POSE: Pose =
    Pose { voice: 0.0, air: 0.0, hiss: 0.0, hiss_hz: 5000.0, hiss_q: 0.8, f: [0.0; 3], nose: 0.0, zero: 1000.0, secs: 0.06, quick: false };

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// Tongue from back to front, jaw from closed to open, rounded lips.
    Vowel(f32, f32, f32),
    Consonant(&'static [Pose]),
}

pub struct Phone {
    pub name: &'static str,
    pub example: &'static str,
    pub kind: Kind,
}

const fn vowel(name: &'static str, example: &'static str, x: f32, y: f32, round: f32) -> Phone {
    Phone { name, example, kind: Kind::Vowel(x, y, round) }
}

const fn cons(name: &'static str, example: &'static str, poses: &'static [Pose]) -> Phone {
    Phone { name, example, kind: Kind::Consonant(poses) }
}

const fn stop(voiced: f32, f: [f32; 3], secs: f32) -> Pose {
    Pose { voice: voiced, f, secs, quick: true, ..POSE }
}

const fn burst(hiss: f32, hz: f32, q: f32, air: f32, f: [f32; 3], secs: f32) -> Pose {
    Pose { hiss, hiss_hz: hz, hiss_q: q, air, f, secs, quick: true, ..POSE }
}

/// Entry 0 is nothing. Formants of the consonants after Klatt (1980) and Stevens.
pub const PHONES: &[Phone] = &[
    vowel("", "nothing", 0.3, 1.0, 0.0),
    vowel("a", "father", 0.30, 1.0, 0.0),
    vowel("ah", "calm, dark", 0.0, 0.92, 0.1),
    vowel("ae", "cat", 0.85, 0.92, 0.0),
    vowel("e", "they", 0.95, 0.36, 0.0),
    vowel("eh", "bed", 0.85, 0.65, 0.0),
    vowel("i", "see", 1.0, 0.0, 0.0),
    vowel("ih", "sit", 0.85, 0.25, 0.0),
    vowel("o", "go", 0.08, 0.38, 0.3),
    vowel("aw", "law", 0.02, 0.66, 0.2),
    vowel("u", "moon", 0.0, 0.10, 0.4),
    vowel("uh", "the", 0.45, 0.50, 0.0),
    vowel("oe", "French deux", 0.62, 0.36, 0.7),
    vowel("ue", "French tu", 0.86, 0.02, 0.8),
    vowel("er", "bird", 0.52, 0.42, 0.15),
    cons("h", "house", &[Pose { air: 0.55, secs: 0.065, ..POSE }]),
    cons("m", "moon", &[Pose { voice: 0.62, f: [250.0, 1050.0, 2250.0], nose: 1.0, zero: 950.0, secs: 0.070, ..POSE }]),
    cons("n", "noon", &[Pose { voice: 0.60, f: [255.0, 1450.0, 2450.0], nose: 1.0, zero: 1650.0, secs: 0.062, ..POSE }]),
    cons("ng", "song", &[Pose { voice: 0.58, f: [260.0, 2050.0, 2550.0], nose: 1.0, zero: 3000.0, secs: 0.075, ..POSE }]),
    cons("l", "low", &[Pose { voice: 0.70, f: [340.0, 1100.0, 2700.0], secs: 0.062, ..POSE }]),
    cons("r", "red", &[Pose { voice: 0.68, f: [330.0, 1150.0, 1650.0], secs: 0.066, ..POSE }]),
    cons(
        "rr",
        "rolled",
        &[
            Pose { voice: 0.70, f: [380.0, 1300.0, 2300.0], secs: 0.026, quick: true, ..POSE },
            Pose { voice: 0.12, f: [330.0, 1400.0, 2300.0], secs: 0.016, quick: true, ..POSE },
            Pose { voice: 0.74, f: [390.0, 1300.0, 2300.0], secs: 0.026, quick: true, ..POSE },
            Pose { voice: 0.12, f: [330.0, 1400.0, 2300.0], secs: 0.016, quick: true, ..POSE },
            Pose { voice: 0.80, f: [400.0, 1300.0, 2300.0], secs: 0.020, quick: true, ..POSE },
        ],
    ),
    cons("w", "we", &[Pose { voice: 0.72, f: [290.0, 640.0, 2200.0], secs: 0.060, ..POSE }]),
    cons("y", "yes", &[Pose { voice: 0.72, f: [275.0, 2100.0, 2900.0], secs: 0.055, ..POSE }]),
    cons("v", "vow", &[Pose { voice: 0.42, hiss: 0.045, hiss_hz: 5200.0, hiss_q: 0.6, f: [250.0, 1100.0, 2350.0], secs: 0.066, ..POSE }]),
    cons("z", "zoo", &[Pose { voice: 0.34, hiss: 0.22, hiss_hz: 6900.0, hiss_q: 1.6, f: [260.0, 1500.0, 2550.0], secs: 0.080, ..POSE }]),
    cons(
        "zh",
        "measure",
        &[Pose { voice: 0.34, hiss: 0.20, hiss_hz: 3000.0, hiss_q: 1.4, f: [270.0, 1700.0, 2400.0], secs: 0.085, ..POSE }],
    ),
    cons("dh", "this", &[Pose { voice: 0.45, hiss: 0.035, hiss_hz: 6000.0, hiss_q: 0.6, f: [270.0, 1300.0, 2550.0], secs: 0.050, ..POSE }]),
    cons("b", "bay", &[stop(0.16, [200.0, 800.0, 2200.0], 0.045), burst(0.20, 900.0, 0.8, 0.0, [300.0, 900.0, 2250.0], 0.008)]),
    cons("d", "day", &[stop(0.15, [200.0, 1650.0, 2650.0], 0.042), burst(0.30, 4200.0, 1.0, 0.0, [300.0, 1650.0, 2650.0], 0.010)]),
    cons("g", "go", &[stop(0.14, [200.0, 1900.0, 2250.0], 0.046), burst(0.28, 1900.0, 1.8, 0.0, [300.0, 1850.0, 2250.0], 0.016)]),
    cons("f", "far", &[Pose { hiss: 0.10, hiss_hz: 5600.0, hiss_q: 0.5, f: [340.0, 1100.0, 2300.0], secs: 0.090, ..POSE }]),
    cons("s", "sun", &[Pose { hiss: 0.42, hiss_hz: 7000.0, hiss_q: 1.8, f: [320.0, 1500.0, 2550.0], secs: 0.105, ..POSE }]),
    cons("sh", "shine", &[Pose { hiss: 0.42, hiss_hz: 3000.0, hiss_q: 1.5, f: [300.0, 1800.0, 2500.0], secs: 0.105, ..POSE }]),
    cons("th", "thin", &[Pose { hiss: 0.07, hiss_hz: 6400.0, hiss_q: 0.6, f: [320.0, 1300.0, 2550.0], secs: 0.080, ..POSE }]),
    cons(
        "p",
        "pay",
        &[
            stop(0.0, [300.0, 850.0, 2200.0], 0.055),
            burst(0.26, 900.0, 0.8, 0.10, [330.0, 900.0, 2250.0], 0.010),
            burst(0.0, 900.0, 0.8, 0.35, [0.0; 3], 0.022),
        ],
    ),
    cons(
        "t",
        "tea",
        &[
            stop(0.0, [300.0, 1650.0, 2650.0], 0.052),
            burst(0.48, 4600.0, 1.1, 0.10, [320.0, 1650.0, 2650.0], 0.013),
            burst(0.06, 4600.0, 0.8, 0.32, [0.0; 3], 0.024),
        ],
    ),
    cons(
        "k",
        "key",
        &[
            stop(0.0, [300.0, 1850.0, 2250.0], 0.054),
            burst(0.40, 1900.0, 1.8, 0.10, [320.0, 1850.0, 2250.0], 0.017),
            burst(0.04, 2100.0, 1.0, 0.34, [0.0; 3], 0.028),
        ],
    ),
    cons("ch", "chant", &[stop(0.0, [300.0, 1750.0, 2550.0], 0.046), burst(0.46, 3200.0, 1.3, 0.05, [300.0, 1800.0, 2500.0], 0.060)]),
    cons("ts", "nuts", &[stop(0.0, [300.0, 1600.0, 2600.0], 0.044), burst(0.42, 6800.0, 1.6, 0.05, [320.0, 1500.0, 2550.0], 0.062)]),
];

/// First consonant in [`PHONES`].
pub const CONSONANTS: usize = 15;

pub const SYLLABLES: usize = 32;
pub const PARTS: usize = 8;
/// How many syllables, then the syllables.
pub const TABLE: usize = 1 + SYLLABLES * PARTS;
/// Longest text that is kept.
pub const LETTERS: usize = 200;

pub type Syllable = [u8; PARTS];

pub fn phone(id: u8) -> &'static Phone {
    &PHONES[(id as usize).min(PHONES.len() - 1)]
}

pub fn is_vowel(id: u8) -> bool {
    (id as usize) < CONSONANTS
}

/// Longest name that the text begins with.
fn first(text: &str) -> Option<(u8, usize)> {
    let same = |a: &str| text.len() >= a.len() && text.is_char_boundary(a.len()) && text[..a.len()].eq_ignore_ascii_case(a);
    let spelled = [("ee", 6u8), ("oo", 10), ("ck", 37), ("qu", 37), ("ph", 31), ("wh", 22)];
    if let Some((s, id)) = spelled.iter().find(|(s, _)| same(s)) {
        return Some((*id, s.len()));
    }
    let known = PHONES.iter().enumerate().skip(1).filter(|(_, p)| same(p.name)).max_by_key(|(_, p)| p.name.len());
    if let Some((k, p)) = known {
        return Some((k as u8, p.name.len()));
    }
    // Letters that other languages write.
    let c = text.chars().next()?;
    let id = match c.to_ascii_lowercase() {
        'c' | 'q' => 37,
        'j' => 23,
        'x' => 32,
        'ä' => 5,
        'ö' => 12,
        'ü' => 13,
        'é' | 'è' | 'ê' => 4,
        'í' => 6,
        'ó' => 8,
        'ñ' => 17,
        _ => return None,
    };
    Some((id, c.len_utf8()))
}

/// How well a consonant can be held in place of a vowel.
fn sings(id: u8) -> u8 {
    match phone(id).name {
        "rr" => 9,
        "r" => 8,
        "m" | "n" | "ng" => 7,
        "l" => 6,
        "z" | "zh" | "v" => 5,
        "sh" | "s" => 4,
        "f" | "th" => 3,
        _ => 0,
    }
}

/// Reads one syllable. A dot stands for the vowel of the window.
pub fn syllable(text: &str) -> Syllable {
    // 255 is the vowel of the window.
    let mut seq = [0u8; 12];
    let mut n = 0;
    let mut rest = text;
    while !rest.is_empty() && n < seq.len() {
        let (id, len) = if rest.starts_with('.') {
            (255, 1)
        } else if let Some((id, len)) = first(rest) {
            (id, len)
        } else {
            rest = &rest[rest.chars().next().map_or(1, char::len_utf8)..];
            continue;
        };
        let doubled = [("ee", 'e'), ("oo", 'o')]
            .into_iter()
            .find(|(two, _)| rest.len() > 1 && rest.is_char_boundary(2) && rest[..2].eq_ignore_ascii_case(two));
        rest = &rest[len..];
        if let Some((_, letter)) = doubled {
            rest = rest.trim_start_matches([letter, letter.to_ascii_uppercase()]);
        }
        // A sound that is written longer is still one sound.
        if n == 0 || seq[n - 1] != id {
            seq[n] = id;
            n += 1;
        }
    }
    let seq = &seq[..n];
    let mut out = [0u8; PARTS];
    if n == 0 {
        return out;
    }
    let vowel = |id: u8| id == 255 || is_vowel(id);
    let at = seq.iter().position(|id| vowel(*id)).unwrap_or_else(|| (0..n).max_by_key(|k| (sings(seq[*k]), n - k)).unwrap_or(0));
    for (k, id) in seq[..at].iter().rev().take(3).rev().enumerate() {
        out[k] = *id;
    }
    out[3] = if seq[at] == 255 { 0 } else { seq[at] };
    let mut after = 0;
    for id in &seq[at + 1..] {
        if vowel(*id) {
            if out[4] == 0 && after == 0 && *id != 255 {
                out[4] = *id;
            }
        } else if after < 3 {
            out[5 + after] = *id;
            after += 1;
        }
    }
    out
}

/// Turns a text into the table the sound reads.
pub fn read(text: &str) -> Vec<f32> {
    let mut table = vec![0.0; TABLE];
    let mut n = 0;
    for s in text
        .split(|c: char| c.is_whitespace() || matches!(c, '-' | ',' | ';' | '_' | '/'))
        .filter(|s| s.chars().any(|c| c.is_alphabetic() || c == '.'))
    {
        if n == SYLLABLES {
            break;
        }
        for (k, id) in syllable(s).into_iter().enumerate() {
            table[1 + n * PARTS + k] = id as f32;
        }
        n += 1;
    }
    table[0] = n as f32;
    table
}

/// How a syllable is written.
pub fn write(s: &Syllable) -> String {
    let mut out = String::new();
    for (k, id) in s.iter().enumerate() {
        if k == 3 && *id == 0 {
            out.push('.');
        } else if *id > 0 {
            out.push_str(phone(*id).name);
        }
    }
    out
}

pub fn take(table: &[f32], n: usize) -> Syllable {
    std::array::from_fn(|k| table.get(1 + n * PARTS + k).map_or(0, |x| *x as u8))
}

/// Letters as numbers, because presets keep tables of numbers.
pub fn letters(text: &str) -> Vec<f32> {
    let mut out: Vec<f32> = text.chars().take(LETTERS).map(|c| c as u32 as f32).collect();
    out.resize(LETTERS, 0.0);
    out
}

pub fn text(letters: &[f32]) -> String {
    letters.iter().take_while(|x| **x > 0.0).filter_map(|x| char::from_u32(*x as u32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(s: Syllable) -> Vec<&'static str> {
        s.iter().map(|id| phone(*id).name).collect()
    }

    #[test]
    fn words_are_read_as_they_sound() {
        assert_eq!(name(syllable("hey")), ["h", "", "", "e", "", "y", "", ""]);
        assert_eq!(name(syllable("yeah")), ["y", "", "", "e", "ah", "", "", ""]);
        assert_eq!(name(syllable("wooo")), ["w", "", "", "u", "", "", "", ""]);
        assert_eq!(name(syllable("brr")), ["b", "", "", "rr", "", "", "", ""]);
        assert_eq!(name(syllable("skrrt")), ["s", "k", "", "rr", "", "t", "", ""]);
        assert_eq!(name(syllable("mm")), ["", "", "", "m", "", "", "", ""]);
        assert_eq!(name(syllable("shh")), ["", "", "", "sh", "", "h", "", ""]);
        assert_eq!(name(syllable("l.")), ["l", "", "", "", "", "", "", ""]);
        assert_eq!(name(syllable("bird")), ["b", "", "", "i", "", "r", "d", ""]);
        assert_eq!(name(syllable("cherp")), ["ch", "", "", "er", "", "p", "", ""]);
        let t = read("One, two, three!");
        assert_eq!(t[0], 3.0);
        assert_eq!(name(take(&t, 2)), ["th", "r", "", "i", "", "", "", ""]);
    }

    #[test]
    fn what_is_written_reads_the_same_again() {
        for s in ["glo", "son", "strengths", "mai", "l.m", "u", "rra", "ngo", "hey", "wuhn", "skrrt", "brr"] {
            let a = syllable(s);
            assert_eq!(syllable(&write(&a)), a, "{s}");
        }
    }

    #[test]
    fn every_name_is_read_as_itself() {
        for (k, p) in PHONES.iter().enumerate().skip(1) {
            assert_eq!(first(p.name).map(|f| f.0), Some(k as u8), "{}", p.name);
        }
    }
}

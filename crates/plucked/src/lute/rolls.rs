//! What the right hand does with the notes that are held: rolls, strums and the rhythms of dances.
//!
//! One sign is one step. `1` to `9` is a note of the chord from below, going on an octave higher
//! when the chord has fewer. `d` and `u` strum all of it down or up, `t` lets the drone strings
//! sound, `x` strikes the muted strings, `-` lets everything ring, `.` stops it. A capital letter,
//! or `!` behind a digit, is loud.

/// Name, quarter notes from beginning to end, steps in a quarter, signs.
pub type Roll = (&'static str, f32, f32, &'static str);

pub const STEPS: usize = 32;

pub const ROLLS: &[Roll] = &[
    ("Banjo: forward", 2.0, 4.0, "2!3423425"),
    ("Banjo: backward", 2.0, 4.0, "4!3243243"),
    ("Banjo: alternating thumb", 2.0, 4.0, "1!4253415"),
    ("Banjo: there and back", 2.0, 4.0, "2!3454323"),
    ("Banjo: long forward", 4.0, 4.0, "2!345234523452345"),
    ("Banjo: clawhammer", 2.0, 4.0, "1!-D-t-D-"),
    ("Banjo: bum ditty", 2.0, 4.0, "3!---D-t-"),
    ("Banjo: tenor strum", 2.0, 4.0, "D-duD-du"),
    ("Mandolin: chop", 2.0, 4.0, "1!---X---"),
    ("Mandolin: tremolo", 1.0, 8.0, "Dudududu"),
    ("Mandolin: cross picking", 2.0, 4.0, "1!2341234"),
    ("Ukulele: island", 2.0, 4.0, "D-du-udu"),
    ("Ukulele: soft shuffle", 2.0, 3.0, "D-ud-u"),
    ("Ukulele: picked", 2.0, 4.0, "1!-3-2-4-"),
    ("Charango: huayno", 2.0, 4.0, "D-dudud-"),
    ("Charango: roll", 1.0, 8.0, "Ddududud"),
    ("Samba: small guitar", 4.0, 4.0, "D-du-udu-uD-udu-"),
    ("Choro", 2.0, 4.0, "D-uud-uu"),
    ("Kora: walking", 4.0, 4.0, "1!-5-3-6-2-5-3-7-"),
    ("Kora: answers", 4.0, 4.0, "1!-65-43-2-54-31-"),
    ("Kora: three in the bar", 3.0, 4.0, "1!-5364253645"),
    ("Kora: waterfall", 2.0, 8.0, "9!8765432-----4-3"),
    ("Hunter's harp", 3.0, 4.0, "1!-3-1-4-13-2"),
    ("Desert", 3.0, 4.0, "1!-t1-t3-t2-t"),
    ("Harp: up", 2.0, 4.0, "1!2345678"),
    ("Harp: up and down", 4.0, 4.0, "1!234567898765432"),
    ("Harp: triplets", 4.0, 3.0, "1!23234345456"),
    ("Harp: broken", 2.0, 4.0, "1!5385383"),
    ("Harp: slow chords", 4.0, 1.0, "D--1"),
    ("Harp: jig", 3.0, 4.0, "1!-3-5-6-5-3-"),
    ("Zither: ripples", 4.0, 4.0, "1!-3-5-4-6-5-7-5-"),
    ("Zither: snow", 4.0, 4.0, "9!--7--5--4--2-1-"),
    ("Zither: gallop", 2.0, 4.0, "1!-331-55"),
    ("Zither: long sweep", 4.0, 4.0, "1!23456789-------"),
    ("Drone: four strokes", 4.0, 1.0, "1!234"),
    ("Drone: slow breath", 8.0, 0.5, "1!234"),
    ("Sitar: jhala", 4.0, 4.0, "1!ttt2ttt3ttt2ttt"),
    ("Sitar: masitkhani", 4.0, 4.0, "1!--12-1-3--21-1-"),
    ("Sitar: razakhani", 4.0, 4.0, "1!-22-11-3-22-1-1"),
    ("Oud: maqsum", 4.0, 2.0, "1!3-31-3-"),
    ("Oud: malfuf", 2.0, 4.0, "1!--3--3-"),
    ("Oud: samai, ten", 5.0, 2.0, "1!--3-113--"),
    ("Oud: masmudi", 4.0, 2.0, "1!1-31-33"),
    ("Oud: ayub", 2.0, 4.0, "1!--31-3-"),
    ("Saz: two four", 2.0, 4.0, "D-duD-du"),
    ("Saz: nine, heavy", 4.5, 2.0, "D-d-d-duu"),
    ("Saz: nine, quick", 4.5, 4.0, "D-u-D-u-D-u-D-udu-"),
    ("Saz: five", 2.5, 4.0, "D-u-D-udu-"),
    ("Saz: seven", 3.5, 4.0, "D-udu-D-u-D-u-"),
    ("Two strings: valle", 3.5, 4.0, "D-uuD-uD-uDudu"),
    ("Two strings: wedding", 2.0, 4.0, "D-duDudu"),
    ("Two strings: highland", 3.0, 4.0, "D--uduD-udu-"),
    ("Two strings: pogon", 4.0, 4.0, "D---d-u-D-u-d-u-"),
    ("Two strings: ride", 2.0, 4.0, "DuuDuuDu"),
    ("Bouzouki: hasapiko", 4.0, 4.0, "1!---D---1---D-u-"),
    ("Bouzouki: zeibekiko, nine", 9.0, 2.0, "1!-D-1-D-Du1-D-1-D-"),
    ("Bouzouki: tsifteteli", 4.0, 2.0, "D-uD-uD-"),
    ("Bouzouki: kalamatianos, seven", 3.5, 4.0, "1!-----D---D---"),
    ("Bouzouki: syrtos", 2.0, 4.0, "1!--D--D-"),
    ("Celtic: reel", 4.0, 4.0, "D-duduD-dududu-u"),
    ("Celtic: jig", 3.0, 4.0, "D-ud-uD-ud-u"),
    ("Celtic: polka", 2.0, 4.0, "D-u-D-du"),
    ("Celtic: slip jig", 4.5, 4.0, "D-ud-uD-ud-uD-ud-u"),
    ("Balalaika: march", 2.0, 4.0, "D-u-D-u-"),
    ("Balalaika: roll", 1.0, 8.0, "Dudududu"),
    ("Balalaika: getting faster", 4.0, 4.0, "D---D---D-u-D-uu"),
    ("Plectrum: big strike", 4.0, 4.0, "1!--X1-3-1-X-3-1-"),
    ("Plectrum: rain", 4.0, 4.0, "3!-3-3-3-33333333"),
    ("Lute: arpeggio", 2.0, 4.0, "1!3243432"),
    ("Lute: pavane", 4.0, 2.0, "D--1D-32"),
    ("Lute: galliard", 3.0, 2.0, "D-D-D3"),
    ("Dulcimer: strum", 2.0, 4.0, "D-duD-ud"),
];

/// Step `i` as a small letter or a digit, and whether it is loud.
pub fn sign(signs: &str, i: usize) -> (u8, bool) {
    let mut at = 0;
    let bytes = signs.as_bytes();
    for (k, b) in bytes.iter().enumerate() {
        if *b == b'!' {
            continue;
        }
        if at == i {
            return (b.to_ascii_lowercase(), b.is_ascii_uppercase() || bytes.get(k + 1) == Some(&b'!'));
        }
        at += 1;
    }
    (b'-', false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roll_fills_its_bar() {
        for (k, r) in ROLLS.iter().enumerate() {
            let n = r.3.bytes().filter(|b| *b != b'!').count();
            assert!(n <= STEPS && (n as f32 - r.1 * r.2).abs() < 0.01, "{}: {n} steps", r.0);
            assert!(r.3.bytes().all(|b| b"123456789!dDuUxXtT-.".contains(&b)), "{}", r.0);
            assert!(ROLLS[..k].iter().all(|q| q.0 != r.0), "{} is there twice", r.0);
        }
        assert_eq!(sign("1!-D", 0), (b'1', true));
        assert_eq!(sign("1!-D", 2), (b'd', true));
        println!("{} rolls", ROLLS.len());
    }
}

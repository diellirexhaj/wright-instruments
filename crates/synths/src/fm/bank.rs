//! The ways operators can be connected, and the old files with 32 sounds.

use super::{M, O, OPS, P, WAVE_TABLES, op_at};
use crate::kit::lfo::{L, STARTS, pack};

/// Connections as pairs "from, to", and the operators one hears. The first 32 are those of the
/// old machine with six operators.
pub const ALGORITHMS: [(&str, &str); 40] = [
    ("21 65 54 43 66", "13"),
    ("21 22 65 54 43", "13"),
    ("32 21 65 54 66", "14"),
    ("32 21 65 54 46", "14"),
    ("21 43 65 66", "135"),
    ("21 43 65 56", "135"),
    ("21 43 65 53 66", "13"),
    ("21 43 44 65 53", "13"),
    ("21 22 43 65 53", "13"),
    ("32 21 33 54 64", "14"),
    ("32 21 54 64 66", "14"),
    ("21 22 43 53 63", "13"),
    ("21 43 53 63 66", "13"),
    ("21 43 54 64 66", "13"),
    ("21 22 43 54 64", "13"),
    ("21 31 51 43 65 66", "1"),
    ("21 22 31 51 43 65", "1"),
    ("21 31 33 41 54 65", "1"),
    ("32 21 64 65 66", "145"),
    ("31 32 33 54 64", "124"),
    ("31 32 33 64 65", "1245"),
    ("21 63 64 65 66", "1345"),
    ("32 64 65 66", "1245"),
    ("63 64 65 66", "12345"),
    ("64 65 66", "12345"),
    ("32 54 64 66", "124"),
    ("32 33 54 64", "124"),
    ("21 54 43 55", "136"),
    ("43 65 66", "1235"),
    ("54 43 55", "1236"),
    ("65 66", "12345"),
    ("66", "123456"),
    ("87 76 65 54 43 32 21 88", "1"),
    ("43 32 21 87 76 65 88 44", "15"),
    ("21 43 65 87 88", "1357"),
    ("81 82 83 84 85 86 87 88", "1234567"),
    ("88", "12345678"),
    ("21 31 41 51 61 71 81 88", "1"),
    ("21 32 43 14 65 76 87 58", "15"),
    ("32 42 21 76 86 65 44 88", "15"),
];

/// Pairs of operators, counted from 0.
pub fn links(k: usize) -> impl Iterator<Item = (usize, usize)> {
    ALGORITHMS[k].0.split(' ').filter_map(|s| {
        let b = s.as_bytes();
        Some(((*b.first()? - b'1') as usize, (*b.get(1)? - b'1') as usize))
    })
}

pub fn heard(k: usize, op: usize) -> bool {
    ALGORITHMS[k].1.as_bytes().contains(&(b'1' + op as u8))
}

/// Amount that makes the feedback of a number from 0 to 7.
pub fn feedback(x: f32) -> f32 {
    if x < 0.5 { 0.0 } else { ((x - 7.0) / 2.0).exp2() }
}

/// The settings for an algorithm: connections, what is heard and how loud.
pub fn wire(k: usize, back: f32) -> Vec<(usize, f32)> {
    let mut m = [[0f32; OPS]; OPS];
    for (a, b) in links(k) {
        m[a][b] = if a == b {
            back
        } else if a < b && k < 32 {
            back * std::f32::consts::FRAC_1_SQRT_2
        } else {
            1.0
        };
    }
    let mut v: Vec<(usize, f32)> = (0..OPS * OPS).map(|i| (M + i, m[i / OPS][i % OPS])).collect();
    let n = (0..OPS).filter(|o| heard(k, *o)).count().max(1);
    let loud = (n as f32).powf(-0.6);
    v.extend((0..OPS).map(|o| (op_at(o) + O::OUT as usize, if heard(k, o) { (loud * 100.0).round() / 100.0 } else { 0.0 })));
    v
}

/// Which algorithm the connections are, if any.
pub fn which(on: impl Fn(usize, usize) -> bool) -> Option<usize> {
    (0..ALGORITHMS.len()).find(|k| {
        let mut m = [[false; OPS]; OPS];
        links(*k).for_each(|(a, b)| m[a][b] = true);
        // The feedback may be off.
        (0..OPS).all(|a| (0..OPS).all(|b| m[a][b] == on(a, b) || (m[a][b] && a <= b)))
    })
}

pub const SOUNDS: usize = 32;
const PACKED: usize = 128;

/// Reads a file with 32 sounds, or with a single one, into 32 times 128 numbers.
pub fn read(file: &[u8]) -> Result<Vec<f32>, String> {
    let find = |head: &[u8]| file.windows(head.len()).position(|w| w.iter().zip(head).all(|(a, b)| *b == 0xff || a == b));
    let numbers = |b: &[u8]| b.iter().map(|x| (x & 0x7f) as f32).collect::<Vec<_>>();
    // 0xff in the pattern stands for the channel, which may be anything.
    if let Some(at) = find(&[0xf0, 0x43, 0xff, 0x09, 0x20, 0x00]) {
        return match file.get(at + 6..at + 6 + SOUNDS * PACKED) {
            Some(b) => Ok(numbers(b)),
            None => Err("the file ends too early".into()),
        };
    }
    if let Some(at) = find(&[0xf0, 0x43, 0xff, 0x00, 0x01, 0x1b]) {
        let one = file.get(at + 6..at + 6 + 155).ok_or("the file ends too early")?;
        let mut all = vec![0.0; SOUNDS * PACKED];
        all[..PACKED].copy_from_slice(&numbers(&squeeze(one)));
        return Ok(all);
    }
    if file.len() == SOUNDS * PACKED && file.iter().all(|b| *b < 0x80) {
        return Ok(numbers(file));
    }
    Err("this is no bank with 32 sounds".into())
}

/// A single sound in the long form, made as short as in a bank.
fn squeeze(b: &[u8]) -> [u8; PACKED] {
    let mut out = [0u8; PACKED];
    for k in 0..6 {
        let (s, d) = (&b[k * 21..k * 21 + 21], &mut out[k * 17..k * 17 + 17]);
        d[..11].copy_from_slice(&s[..11]);
        d[11] = s[11] & 3 | (s[12] & 3) << 2;
        d[12] = s[13] & 7 | (s[20] & 15) << 3;
        d[13] = s[14] & 3 | (s[15] & 7) << 2;
        d[14] = s[16];
        d[15] = s[17] & 1 | (s[18] & 31) << 1;
        d[16] = s[19];
    }
    let (s, d) = (&b[126..], &mut out[102..]);
    d[..9].copy_from_slice(&s[..9]);
    d[9] = s[9] & 7 | (s[10] & 1) << 3;
    d[10..14].copy_from_slice(&s[11..15]);
    d[14] = s[15] & 1 | (s[16] & 7) << 1 | (s[17] & 7) << 4;
    d[15] = s[18];
    d[16..26].copy_from_slice(&s[19..29]);
    out
}

pub fn name(bank: &[f32], k: usize) -> String {
    let at = k * PACKED + 118;
    let text: String = bank
        .get(at..at + 10)
        .unwrap_or(&[])
        .iter()
        .map(|c| char::from(*c as u8))
        .map(|c| if (' '..='~').contains(&c) { c } else { ' ' })
        .collect();
    text.trim().to_owned()
}

/// Turns of the slow wave in a second for its speed from 0 to 99.
fn slow(x: f32) -> f32 {
    if x < 64.0 { 0.06 + 0.1585 * x } else { 10.1 + 1.088 * (x - 63.0) }
}

pub struct Loaded {
    pub values: Vec<(usize, f32)>,
    pub wave: Vec<f32>,
}

/// The settings for a sound of a bank.
pub fn sound(bank: &[f32], k: usize, lfo: usize) -> Option<Loaded> {
    let b: Vec<u8> = bank.get(k * PACKED..(k + 1) * PACKED)?.iter().map(|x| *x as u8).collect();
    let mut v = Vec::new();
    let how = (b[110] & 31) as usize;
    v.extend(wire(how, feedback((b[111] & 7) as f32)));
    for o in 0..OPS {
        let at = |x: O| op_at(o) + x as usize;
        v.extend((0..O::N).filter(|j| *j != O::OUT as usize).map(|j| (op_at(o) + j, super::ALL[op_at(o) + j].default())));
        v.push((at(O::ON), (o < 6) as u8 as f32));
        if o >= 6 {
            continue;
        }
        // The last operator comes first.
        let s = &b[(5 - o) * 17..];
        for j in 0..4 {
            v.push((at(O::R1) + j, s[j].min(99) as f32));
            v.push((at(O::L1) + j, s[4 + j].min(99) as f32));
        }
        let fixed = s[15] & 1 == 1;
        v.extend([
            (at(O::BREAK), s[8] as f32 + 21.0),
            (at(O::LEFT), s[9].min(99) as f32),
            (at(O::RIGHT), s[10].min(99) as f32),
            (at(O::LEFT_CURVE), (s[11] & 3) as f32),
            (at(O::RIGHT_CURVE), (s[11] >> 2 & 3) as f32),
            (at(O::QUICK), (s[12] & 7) as f32),
            (at(O::DETUNE), ((s[12] >> 3 & 15) as f32 - 7.0) * 1.2),
            (at(O::TREMOLO), [0.0, 0.26, 0.43, 1.0][(s[13] & 3) as usize]),
            (at(O::TOUCH), (s[13] >> 2 & 7) as f32),
            (at(O::LEVEL), s[14].min(99) as f32),
            (at(O::FIXED), fixed as u8 as f32),
            (at(O::COARSE), if fixed { s[15] >> 1 & 3 } else { s[15] >> 1 & 31 } as f32),
            (at(O::FINE), s[16].min(99) as f32),
            (at(O::WAVE), 0.0),
        ]);
    }
    let p = |p: P| p as usize;
    for j in 0..4 {
        v.push((p(P::PITCH_R1) + j, b[102 + j].min(99) as f32));
        v.push((p(P::PITCH_L1) + j, b[106 + j].min(99) as f32));
    }
    let depth = [0.0, 10.0, 20.0, 33.0, 55.0, 92.0, 153.0, 255.0][(b[116] >> 4 & 7) as usize] / 255.0;
    v.extend([
        (p(P::RESTART), (b[111] >> 3 & 1) as f32),
        (p(P::VIBRATO), (depth * b[114].min(99) as f32 / 99.0).sqrt()),
        (p(P::TREMOLO), b[115].min(99) as f32 / 99.0),
        (p(P::TUNE), b[117].min(48) as f32 - 24.0),
        (p(P::BRIGHT), 0.0),
        (p(P::FASTER), 0.0),
        (p(P::LONGER), 0.0),
        (p(P::FADING), 0.0),
        (p(P::SPREAD), 0.0),
        (p(P::FEEL), 0.5),
        (p(P::FILTER), 0.0),
    ]);
    let wave = (b[116] >> 1 & 7) as usize;
    let l = |x: L| lfo + x as usize;
    v.extend([
        (l(L::RATE), slow(b[112].min(99) as f32)),
        (l(L::SYNC), 0.0),
        (l(L::MODE), (b[116] & 1) as f32),
        (l(L::KIND), (wave == 5) as u8 as f32),
        (l(L::PHASE), 0.0),
        (l(L::FADE), 3.0 * (b[113].min(99) as f32 / 99.0).powi(2)),
        (l(L::SMOOTH), 0.0),
    ]);
    let shape = ["Triangle", "Fall", "Rise", "Square", "Sine", "Sine"][wave.min(5)];
    let points = STARTS.iter().find(|s| s.0 == shape).map_or(&STARTS[0], |s| s).1;
    debug_assert_eq!(WAVE_TABLES[0], "lfo 1");
    Some(Loaded { values: v, wave: pack(points) })
}

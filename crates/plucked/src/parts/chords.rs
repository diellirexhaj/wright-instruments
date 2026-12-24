//! Which chord the left hand on the keyboard means, and how a guitarist would grip it.

/// Name behind the root, and the notes above it as bits.
pub const TYPES: &[(&str, u16)] = &[
    ("", bits(&[0, 4, 7])),
    ("m", bits(&[0, 3, 7])),
    ("7", bits(&[0, 4, 7, 10])),
    ("m7", bits(&[0, 3, 7, 10])),
    ("maj7", bits(&[0, 4, 7, 11])),
    ("m(maj7)", bits(&[0, 3, 7, 11])),
    ("6", bits(&[0, 4, 7, 9])),
    ("m6", bits(&[0, 3, 7, 9])),
    ("sus2", bits(&[0, 2, 7])),
    ("sus4", bits(&[0, 5, 7])),
    ("7sus4", bits(&[0, 5, 7, 10])),
    ("add9", bits(&[0, 2, 4, 7])),
    ("m add9", bits(&[0, 2, 3, 7])),
    ("9", bits(&[0, 2, 4, 7, 10])),
    ("m9", bits(&[0, 2, 3, 7, 10])),
    ("maj9", bits(&[0, 2, 4, 7, 11])),
    ("6/9", bits(&[0, 2, 4, 7, 9])),
    ("dim", bits(&[0, 3, 6])),
    ("dim7", bits(&[0, 3, 6, 9])),
    ("m7b5", bits(&[0, 3, 6, 10])),
    ("aug", bits(&[0, 4, 8])),
    ("aug7", bits(&[0, 4, 8, 10])),
    ("5", bits(&[0, 7])),
    ("7#9", bits(&[0, 3, 4, 7, 10])),
    ("7b9", bits(&[0, 1, 4, 7, 10])),
    ("11", bits(&[0, 2, 5, 7, 10])),
    ("13", bits(&[0, 4, 7, 9, 10])),
    ("7b5", bits(&[0, 4, 6, 10])),
    ("maj7#11", bits(&[0, 4, 6, 7, 11])),
    ("m11", bits(&[0, 3, 5, 7, 10])),
];

const fn bits(notes: &[u8]) -> u16 {
    let mut out = 0;
    let mut i = 0;
    while i < notes.len() {
        out |= 1 << notes[i];
        i += 1;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Chord {
    pub root: u8,
    /// The lowest note the player holds.
    pub bass: u8,
    /// Notes above the root.
    pub notes: u16,
    /// Place in [`TYPES`], or its length if there is no name for it.
    pub kind: usize,
}

impl Chord {
    pub fn has(&self, pitch: i32) -> bool {
        self.notes >> (pitch - self.root as i32).rem_euclid(12) & 1 == 1
    }

    pub fn name(&self) -> String {
        let n = wright_core::NOTES;
        let kind = TYPES.get(self.kind).map_or("?", |t| t.0);
        let root = n[self.root as usize % 12];
        if self.bass == self.root { format!("{root}{kind}") } else { format!("{root}{kind}/{}", n[self.bass as usize % 12]) }
    }
}

/// Reads a chord from the keys that are held, lowest first. One key is a major chord; a second
/// key right below makes it minor (black key) or a seventh (white key), both make a minor seventh.
pub fn read(keys: &[u8]) -> Option<Chord> {
    let (&low, &high) = (keys.first()?, keys.last()?);
    let mut set = 0u16;
    for k in keys {
        set |= 1 << (k % 12);
    }
    let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let easy = |root: u8, kind: usize| Some(Chord { root: root % 12, bass: root % 12, notes: TYPES[kind].1, kind });
    let gap = high - low;
    match keys.len() {
        1 => return easy(low, 0),
        2 if gap <= 2 => return easy(high, if black(low) { 1 } else { 2 }),
        3 if gap <= 3 => return easy(high, 3),
        2 => {
            let kind = match gap % 12 {
                0 | 4 => 0,
                3 => 1,
                5 => 9,
                6 => 17,
                8 => 20,
                9 => 6,
                10 => 2,
                11 => 4,
                2 => 8,
                1 => 24,
                _ => 22,
            };
            return easy(low, kind);
        }
        _ => {}
    }
    let mut best: Option<(u32, Chord)> = None;
    for step in 0..12 {
        let root = (low + step) % 12;
        if set >> root & 1 == 0 {
            continue;
        }
        let above = (0..12).filter(|k| set >> ((root + k) % 12) & 1 == 1).fold(0u16, |a, k| a | 1 << k);
        for (kind, (_, notes)) in TYPES.iter().enumerate() {
            let fits = if above == *notes {
                0
            } else if above == notes & !(1 << 7) && notes.count_ones() > 3 {
                2
            } else {
                continue;
            };
            let cost = fits + (root != low % 12) as u32;
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, Chord { root, bass: low % 12, notes: *notes, kind }));
            }
        }
    }
    Some(best.map_or_else(
        || Chord {
            root: low % 12,
            bass: low % 12,
            notes: (0..12).filter(|k| set >> ((low + k) % 12) & 1 == 1).fold(0, |a, k| a | 1 << k),
            kind: TYPES.len(),
        },
        |b| b.1,
    ))
}

pub const STYLES: &[&str] = &["Open", "Barre", "Drop", "Power", "Top strings", "As played"];

/// Fret of every string from the lowest to the highest, -1 is not played.
pub type Grip = [i8; 6];

/// Looks for the best grip. `open` are the notes of the open strings, `from` is the lowest fret
/// that may be used.
pub fn grip(c: &Chord, open: &[i32; 6], from: i32, style: usize, root_bass: bool) -> Grip {
    let bass = if root_bass { c.root } else { c.bass } as i32;
    let mut best = ([-1i8; 6], f32::MAX);
    let from = from.clamp(0, 14);
    let loose = style == 0;
    let last = if loose { from + 5 } else { from + 12 };
    for base in from.max(1)..=last.max(1) {
        let far = base + 3;
        let mut now = [-1i8; 6];
        search(c, open, bass, style, (base, far, style != 1 && (loose || from == 0)), 0, &mut now, &mut best);
    }
    best.0
}

fn search(
    c: &Chord,
    open: &[i32; 6],
    bass: i32,
    style: usize,
    room: (i32, i32, bool),
    string: usize,
    now: &mut Grip,
    best: &mut (Grip, f32),
) {
    if string == 6 {
        let cost = cost(c, open, bass, style, room.0, now);
        if cost < best.1 {
            *best = (*now, cost);
        }
        return;
    }
    let started = now[..string].iter().any(|f| *f >= 0);
    // Not playing a string is easy below the bass and above the last one, hard in between.
    now[string] = -1;
    if !started || string >= 4 || style == 2 || style == 3 {
        search(c, open, bass, style, room, string + 1, now, best);
    }
    let allowed = |f: i32| {
        let note = open[string] + f;
        if style == 3 && note.rem_euclid(12) != c.root as i32 && !(c.notes >> 7 & 1 == 1 && (note - c.root as i32).rem_euclid(12) == 7) {
            return false;
        }
        c.has(note) || (!started && note.rem_euclid(12) == bass)
    };
    if room.2 && allowed(0) {
        now[string] = 0;
        search(c, open, bass, style, room, string + 1, now, best);
    }
    for f in room.0..=room.1 {
        if allowed(f) {
            now[string] = f as i8;
            search(c, open, bass, style, room, string + 1, now, best);
        }
    }
    now[string] = -1;
}

fn cost(c: &Chord, open: &[i32; 6], bass: i32, style: usize, base: i32, g: &Grip) -> f32 {
    let Some(first) = g.iter().position(|f| *f >= 0) else {
        return 1e6;
    };
    let end = g.iter().rposition(|f| *f >= 0).unwrap_or(first);
    let count = g.iter().filter(|f| **f >= 0).count();
    let (mut have, mut thirds, mut seventh) = (0u16, 0, 0);
    let mut before = -100;
    let mut cost = 0.0;
    for (s, f) in g.iter().enumerate().filter(|x| *x.1 >= 0) {
        let note = open[s] + *f as i32;
        let step = (note - c.root as i32).rem_euclid(12);
        have |= 1 << step;
        thirds += matches!(step, 3 | 4) as i32;
        seventh += matches!(step, 10 | 11) as i32;
        // Two strings on the same note waste a finger.
        if note == before {
            cost += 1.5;
        }
        before = note;
    }
    let missing = c.notes & !have;
    cost += (missing & !(1 << 7)).count_ones() as f32 * if style == 3 { 0.0 } else { 90.0 }
        + (missing >> 7 & 1) as f32 * if style == 3 { 90.0 } else { 5.0 };
    if (open[first] + g[first] as i32).rem_euclid(12) != bass {
        cost += if style == 4 { 1.0 } else { 40.0 };
    }
    let inner = (first..end).filter(|s| g[*s] < 0).count() as f32;
    // Fingers: one can lie across several strings, if no open string is in its way.
    let pressed = g.iter().filter(|f| **f > 0);
    let (low, high) = pressed.clone().fold((99, 0), |a, f| (a.0.min(*f), a.1.max(*f)));
    let fingers = pressed.clone().count() as i32;
    if fingers > 0 {
        let start = g.iter().position(|f| *f == low).unwrap_or(0);
        let lies = g[start..].iter().all(|f| *f != 0) && !g[start..end].contains(&-1);
        let on = g.iter().filter(|f| **f == low).count() as i32;
        let with = if lies { fingers - on + 1 } else { fingers };
        if fingers > 4 && with > 4 {
            cost += 60.0;
        } else if fingers > 4 || (lies && on >= 3 && style != 0) {
            cost += if style == 0 { 1.9 } else { 0.5 };
        } else {
            cost += fingers as f32 * 0.35;
        }
        let stretch = (high - low) as f32;
        cost += if stretch > 2.0 && low < 5 { 0.9 * stretch } else { 0.3 * stretch };
        cost += (low as f32 - 1.0).max(0.0) * 0.55 + (base as f32) * 0.02;
        // The first finger cannot lie down on both sides of an open string.
        let across = g.iter().enumerate().filter(|x| *x.1 == low).map(|x| x.0).fold((9, 0), |a, s| (a.0.min(s), a.1.max(s)));
        if on_both(g, across) {
            cost += 2.0;
        }
        // A hole between the hand and an open string high up the neck sounds torn apart.
        if low > 4 && g.contains(&0) {
            cost += 4.0;
        }
    }
    cost += (thirds - 1).max(0) as f32 * 0.6 + (seventh - 1).max(0) as f32 * 0.5;
    match style {
        2 => {
            cost += (count as f32 - 4.0).abs() * 25.0 + inner * inner * 1.2 + (5 - end) as f32 * 0.4;
            if g.contains(&0) {
                cost += 3.0;
            }
            // The fifth or the root may go, the colour may not.
        }
        3 => cost += (count as f32 - 3.0).abs() * 12.0 + inner * 30.0 + first as f32 * 1.0,
        4 => cost += (count as f32 - c.notes.count_ones().clamp(3, 4) as f32).abs() * 10.0 + inner * 30.0 + (5 - end) as f32 * 30.0,
        _ => {
            cost += first as f32 * 1.1 + (5 - end) as f32 * 3.0 + inner * 14.0;
            if style == 0 {
                cost -= g.iter().filter(|f| **f == 0).count() as f32 * 0.4;
            } else if first == 0 || first == 1 {
                cost -= 0.5;
            }
        }
    }
    cost
}

fn on_both(g: &Grip, across: (usize, usize)) -> bool {
    across.1 > across.0 + 1 && g[across.0..across.1].contains(&0)
}

/// Puts the held keys on strings as they are, as far as six strings can.
pub fn as_played(keys: &[u8], open: &[i32; 6]) -> Grip {
    let mut out = [-1i8; 6];
    let mut free = 6usize;
    // From the top down, each note on the highest free string that reaches it low enough.
    for (n, k) in keys.iter().enumerate().rev() {
        let need = n;
        let best = (0..free)
            .filter(|s| *s >= need.min(free.saturating_sub(1)) || need == 0)
            .map(|s| (s, *k as i32 - open[s]))
            .filter(|(_, f)| (0..=22).contains(f))
            .min_by_key(|(_, f)| *f);
        if let Some((s, f)) = best {
            out[s] = f as i8;
            free = s;
        }
        if free == 0 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const STANDARD: [i32; 6] = [40, 45, 50, 55, 59, 64];

    fn show(g: &Grip) -> String {
        g.iter()
            .map(|f| {
                if *f < 0 {
                    "x".into()
                } else if *f > 9 {
                    format!("({f})")
                } else {
                    f.to_string()
                }
            })
            .collect()
    }

    #[test]
    fn easy_keys_and_full_chords_are_understood() {
        let name = |k: &[u8]| read(k).unwrap().name();
        assert_eq!(name(&[48]), "C");
        assert_eq!(name(&[56, 57]), "Am");
        assert_eq!(name(&[54, 55]), "Gm");
        assert_eq!(name(&[53, 55]), "G7");
        assert_eq!(name(&[53, 54, 55]), "Gm7");
        assert_eq!(name(&[48, 52, 55]), "C");
        assert_eq!(name(&[48, 52, 57]), "Am/C");
        assert_eq!(name(&[48, 52, 55, 57]), "C6");
        assert_eq!(name(&[45, 48, 52, 55]), "Am7");
        assert_eq!(name(&[50, 54, 57, 60, 64]), "D9");
        assert_eq!(name(&[47, 50, 53, 57]), "Bm7b5");
        assert_eq!(name(&[43, 50]), "G5");
        assert_eq!(name(&[52, 55, 60]), "C/E");
    }

    /// The grips that everybody learns first.
    #[test]
    fn chords_fall_into_the_shapes_every_guitarist_knows() {
        let mut wrong = Vec::new();
        for (keys, want) in [
            (&[48u8, 52, 55][..], "x32010"),
            (&[43, 47, 50], "320003"),
            (&[50, 54, 57], "xx0232"),
            (&[45, 49, 52], "x02220"),
            (&[40, 44, 47], "022100"),
            (&[45, 48, 52], "x02210"),
            (&[40, 43, 47], "022000"),
            (&[50, 53, 57], "xx0231"),
            (&[41, 45, 48], "133211"),
            (&[45, 48, 52, 55], "x02010"),
            (&[43, 47, 50, 53], "320001"),
            (&[40, 44, 47, 50], "020100"),
            (&[47, 50, 54], "x24432"),
        ] {
            let g = show(&grip(&read(keys).unwrap(), &STANDARD, 0, 0, false));
            if g != want {
                wrong.push(format!("{} is {g}, not {want}", read(keys).unwrap().name()));
            }
        }
        for (keys, from, want) in
            [(&[43u8, 47, 50][..], 3, "355433"), (&[45, 48, 52], 5, "577555"), (&[48, 52, 55], 3, "x35553"), (&[48, 51, 55], 3, "x35543")]
        {
            let g = show(&grip(&read(keys).unwrap(), &STANDARD, from, 1, false));
            if g != want {
                wrong.push(format!("barre {} is {g}, not {want}", read(keys).unwrap().name()));
            }
        }
        let p = show(&grip(&read(&[43]).unwrap(), &STANDARD, 1, 3, false));
        if p != "355xxx" {
            wrong.push(format!("power G is {p}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn every_chord_has_a_grip_with_all_its_colours() {
        for style in [0, 1, 2] {
            for root in 0..12u8 {
                for (kind, (name, notes)) in TYPES.iter().enumerate() {
                    if style == 2 && notes.count_ones() > 4 {
                        continue;
                    }
                    let c = Chord { root, bass: root, notes: *notes, kind };
                    let g = grip(&c, &STANDARD, 0, style, false);
                    let have = g
                        .iter()
                        .zip(STANDARD)
                        .filter(|(f, _)| **f >= 0)
                        .fold(0u16, |a, (f, o)| a | 1 << (o + *f as i32 - root as i32).rem_euclid(12));
                    let missing = notes & !have & !(1 << 7);
                    assert!(missing == 0, "{style} {root} {name}: {} lacks {missing:b}", show(&g));
                    let (low, high) = g.iter().filter(|f| **f > 0).fold((99, 0), |a, f| (a.0.min(*f), a.1.max(*f)));
                    assert!(high - low <= 3, "{}", show(&g));
                }
            }
        }
    }
}

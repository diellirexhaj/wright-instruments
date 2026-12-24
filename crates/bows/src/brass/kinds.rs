//! Twelve brass instruments, their mutes, and how they stand together.

pub struct Kind {
    pub name: &'static str,
    /// Sounding keys.
    pub low: u8,
    pub top: u8,
    /// Above this the bell lets the sound out, in Hz.
    pub bell: f32,
    /// How easily the wave in the tube grows steep: narrow and cylindrical tubes blare, wide and
    /// conical ones stay round.
    pub brassy: f32,
    /// Resonances of mouthpiece, bell and hand: Hz, dB, width.
    pub formants: [(f32, f32, f32); 3],
    pub gleam: f32,
    pub start: f32,
    /// Speed of the vibrato and cents to each side.
    pub vibrato: (f32, f32),
    /// Lowest partial of the open tube, as a key: slurs and rips run over its partials.
    pub tube: f32,
    /// Slides rather than valves.
    pub slide: bool,
    pub gain: f32,
}

const fn kind(name: &'static str, low: u8, top: u8, tube: f32) -> Kind {
    Kind {
        name,
        low,
        top,
        bell: 1200.0,
        brassy: 1.0,
        formants: [(1200.0, 3.0, 1.0), (2400.0, 2.0, 1.2), (4000.0, 0.0, 1.0)],
        gleam: 9000.0,
        start: 0.030,
        vibrato: (5.3, 16.0),
        tube,
        slide: false,
        gain: 1.0,
    }
}

pub const KINDS: [Kind; 12] = [
    kind("Trumpet", 52, 86, 46.0),
    Kind {
        bell: 1500.0,
        formants: [(1700.0, 3.0, 1.0), (3100.0, 2.0, 1.2), (5000.0, 0.0, 1.0)],
        brassy: 0.85,
        gleam: 11_000.0,
        start: 0.022,
        vibrato: (5.5, 12.0),
        ..kind("Piccolo trumpet", 62, 93, 58.0)
    },
    Kind {
        bell: 1050.0,
        formants: [(1000.0, 3.0, 1.0), (2100.0, 1.0, 1.2), (3600.0, -1.0, 1.0)],
        brassy: 0.72,
        gleam: 7500.0,
        vibrato: (5.6, 20.0),
        ..kind("Cornet", 52, 84, 46.0)
    },
    Kind {
        bell: 800.0,
        formants: [(650.0, 4.0, 0.9), (1500.0, 0.0, 1.0), (3000.0, -3.0, 1.0)],
        brassy: 0.48,
        gleam: 5200.0,
        start: 0.034,
        vibrato: (5.0, 15.0),
        ..kind("Flugelhorn", 52, 82, 46.0)
    },
    Kind {
        bell: 650.0,
        formants: [(560.0, 3.0, 1.0), (1250.0, 3.0, 1.1), (2600.0, 1.0, 1.0)],
        brassy: 1.12,
        gleam: 8000.0,
        start: 0.036,
        vibrato: (5.2, 14.0),
        slide: true,
        ..kind("Trombone", 40, 77, 34.0)
    },
    Kind {
        bell: 560.0,
        formants: [(460.0, 3.0, 1.0), (1050.0, 3.0, 1.1), (2200.0, 1.0, 1.0)],
        brassy: 1.10,
        gleam: 7200.0,
        start: 0.040,
        vibrato: (5.0, 10.0),
        slide: true,
        ..kind("Bass trombone", 34, 70, 34.0)
    },
    Kind {
        bell: 460.0,
        formants: [(380.0, 3.0, 1.0), (900.0, 3.0, 1.1), (1900.0, 1.0, 1.0)],
        brassy: 1.05,
        gleam: 6200.0,
        start: 0.044,
        vibrato: (4.8, 8.0),
        ..kind("Cimbasso", 29, 65, 29.0)
    },
    Kind {
        bell: 620.0,
        formants: [(360.0, 4.0, 1.1), (780.0, 3.0, 1.2), (2300.0, -3.0, 1.0)],
        brassy: 0.92,
        gleam: 5200.0,
        start: 0.044,
        vibrato: (4.9, 7.0),
        ..kind("French horn", 34, 77, 29.0)
    },
    Kind {
        bell: 520.0,
        formants: [(330.0, 4.0, 1.1), (700.0, 2.0, 1.2), (1900.0, -3.0, 1.0)],
        brassy: 0.75,
        gleam: 4400.0,
        start: 0.048,
        vibrato: (4.8, 7.0),
        ..kind("Wagner tuba", 34, 74, 34.0)
    },
    Kind {
        bell: 470.0,
        formants: [(330.0, 4.0, 1.0), (750.0, 1.0, 1.1), (1700.0, -3.0, 1.0)],
        brassy: 0.46,
        gleam: 4200.0,
        start: 0.042,
        vibrato: (5.4, 18.0),
        ..kind("Euphonium", 40, 74, 34.0)
    },
    Kind {
        bell: 330.0,
        formants: [(230.0, 4.0, 1.0), (430.0, 2.0, 1.1), (1200.0, -2.0, 1.0)],
        brassy: 0.50,
        gleam: 3400.0,
        start: 0.052,
        vibrato: (4.6, 8.0),
        ..kind("Tuba", 26, 62, 22.0)
    },
    Kind {
        bell: 560.0,
        formants: [(300.0, 5.0, 1.0), (620.0, 1.0, 1.0), (1500.0, -4.0, 1.0)],
        brassy: 0.30,
        gleam: 3200.0,
        start: 0.070,
        vibrato: (4.6, 6.0),
        ..kind("Alphorn", 41, 77, 29.0)
    },
];

pub const NAMES: &[&str] = &[
    KINDS[0].name,
    KINDS[1].name,
    KINDS[2].name,
    KINDS[3].name,
    KINDS[4].name,
    KINDS[5].name,
    KINDS[6].name,
    KINDS[7].name,
    KINDS[8].name,
    KINDS[9].name,
    KINDS[10].name,
    KINDS[11].name,
];

pub const MUTES: &[&str] = &["Open", "Straight", "Cup", "Harmon", "Harmon with stem", "Plunger", "Bucket", "Hand in the bell"];

/// What a mute does: low cut, three resonances, end of the treble, level in dB, buzz.
#[derive(Clone, Copy, Debug)]
pub struct Mute {
    pub cut: f32,
    pub bells: [(f32, f32, f32); 3],
    pub top: f32,
    pub level: f32,
    pub buzz: f32,
}

/// Frequencies belong to a trumpet; larger instruments have larger mutes.
pub const MUTE: [Mute; 8] = [
    Mute { cut: 20.0, bells: [(1000.0, 0.0, 1.0), (2000.0, 0.0, 1.0), (4000.0, 0.0, 1.0)], top: 20_000.0, level: 0.0, buzz: 0.0 },
    Mute { cut: 1900.0, bells: [(1950.0, 8.0, 1.4), (3300.0, 6.0, 1.6), (6500.0, 3.0, 1.2)], top: 18_000.0, level: 4.5, buzz: 0.0 },
    Mute { cut: 500.0, bells: [(850.0, 7.0, 1.5), (1300.0, 3.0, 1.5), (3000.0, -12.0, 0.8)], top: 2600.0, level: 1.0, buzz: 0.0 },
    Mute { cut: 1700.0, bells: [(1650.0, 14.0, 3.0), (2900.0, 8.0, 3.0), (5200.0, 10.0, 2.4)], top: 14_000.0, level: 2.0, buzz: 0.25 },
    Mute { cut: 900.0, bells: [(1150.0, 13.0, 3.0), (2300.0, 9.0, 2.6), (4700.0, 6.0, 2.0)], top: 9000.0, level: 0.0, buzz: 0.18 },
    Mute { cut: 250.0, bells: [(650.0, 12.0, 2.4), (1500.0, -4.0, 1.0), (2600.0, -6.0, 1.0)], top: 2200.0, level: 0.0, buzz: 0.0 },
    Mute { cut: 60.0, bells: [(500.0, 3.0, 1.0), (1500.0, -4.0, 1.0), (3000.0, -9.0, 0.8)], top: 1800.0, level: 2.0, buzz: 0.0 },
    Mute { cut: 1020.0, bells: [(1500.0, 6.0, 1.6), (2700.0, 9.0, 2.0), (4400.0, 6.0, 1.6)], top: 9000.0, level: 1.0, buzz: 0.45 },
];

pub const GROUPS: &[&str] = &["One player", "Section", "Quintet", "Big band brass", "Orchestra brass"];

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: usize,
    pub seat: (f32, f32),
    pub keys: (u8, u8),
    /// Players, for eight in the setting.
    pub share: f32,
}

pub const MOST_PARTS: usize = 5;

pub fn parts(group: usize, kind: usize) -> ([Part; MOST_PARTS], usize) {
    let k = &KINDS[kind.min(KINDS.len() - 1)];
    let one = Part { kind, seat: (0.0, 2.0), keys: (k.low, k.top), share: 1.0 };
    let p = |kind: usize, x: f32, y: f32, keys: (u8, u8), share: f32| Part { kind, seat: (x, y), keys, share };
    match group {
        0 | 1 => ([one; MOST_PARTS], 1),
        2 => (
            [
                p(0, -1.6, 1.8, (69, 90), 1.0),
                p(0, 1.6, 1.8, (60, 82), 1.0),
                p(7, 0.8, 2.6, (50, 70), 1.0),
                p(4, -0.8, 2.6, (41, 62), 1.0),
                p(10, 0.0, 3.0, (24, 48), 1.0),
            ],
            5,
        ),
        3 => ([p(0, -1.2, 3.4, (60, 96), 0.5), p(4, 1.4, 2.4, (41, 69), 0.4), p(5, 3.0, 2.4, (24, 50), 0.12), one, one], 3),
        _ => (
            [
                p(7, -3.0, 3.4, (45, 77), 0.5),
                p(0, 0.2, 4.2, (60, 96), 0.38),
                p(4, 2.4, 4.2, (41, 65), 0.25),
                p(5, 3.6, 4.2, (31, 50), 0.12),
                p(10, 4.6, 4.4, (20, 45), 0.12),
            ],
            5,
        ),
    }
}

/// Nearest partial of the open tube below or above a key: where a slur that is only made with the
/// lips can rest.
pub fn partial_near(tube: f32, key: f32) -> f32 {
    let n = ((key - tube) / 12.0).exp2().round().max(1.0);
    tube + 12.0 * n.log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partials_get_closer_going_up() {
        assert!((partial_near(46.0, 58.3) - 58.0).abs() < 0.01);
        assert!((partial_near(46.0, 65.4) - 65.02).abs() < 0.01);
        assert!((partial_near(46.0, 82.0) - 82.0).abs() < 0.05);
    }

    #[test]
    fn every_group_covers_the_keyboard_in_the_middle() {
        for group in 2..5 {
            let (p, n) = parts(group, 0);
            for key in 36..=84u8 {
                assert!(p[..n].iter().any(|p| (p.keys.0..=p.keys.1).contains(&key)), "{group} {key}");
            }
        }
    }
}

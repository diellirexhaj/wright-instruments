//! The instruments whose wood Woodwright can put behind a pickup.

use crate::parts::wood::{self, Body};

/// Outline for the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Square,
    Round,
    Waisted,
    Small,
    Cutaway,
    Arched,
    Violin,
    Drop,
    Drum,
}

pub struct Kind {
    pub name: &'static str,
    pub body: Body,
    pub size: f32,
    pub bright: f32,
    pub ring: f32,
    pub shape: Shape,
}

const fn k(name: &'static str, body: Body, size: f32, bright: f32, ring: f32, shape: Shape) -> Kind {
    Kind { name, body, size, bright, ring, shape }
}

const VIOLA: Body = Body {
    main: &[
        (222.0, 17.0, 3.0, 0.1),
        (346.0, 22.0, -1.0, 0.3),
        (392.0, 28.0, 5.0, -0.2),
        (468.0, 30.0, 4.0, 0.2),
        (610.0, 32.0, 1.0, -0.4),
        (770.0, 34.0, 1.0, 0.4),
    ],
    crowd: 820.0,
    gap: 42.0,
    hill: (2000.0, 0.8, 4.0),
    ..wood::VIOLIN
};
const CELLO: Body = Body {
    main: &[
        (96.0, 15.0, 3.0, 0.1),
        (148.0, 20.0, 0.0, 0.3),
        (176.0, 25.0, 5.0, -0.2),
        (203.0, 27.0, 4.0, 0.2),
        (278.0, 28.0, 1.0, -0.4),
        (352.0, 30.0, 1.0, 0.4),
    ],
    crowd: 420.0,
    gap: 26.0,
    q: 34.0,
    hill: (1500.0, 0.9, 5.0),
    down: -2.4,
    ..wood::VIOLIN
};

/// Straight braces across the top: one strong mode, little between, and it dies early.
const LADDER: Body = Body {
    main: &[(116.0, 10.0, 0.0, 0.2), (212.0, 11.0, 8.0, 0.0), (296.0, 15.0, 1.0, -0.4), (388.0, 17.0, 4.0, 0.6), (520.0, 18.0, 4.0, -0.5)],
    crowd: 640.0,
    gap: 52.0,
    q: 22.0,
    level: -3.0,
    down: -3.0,
    hill: (1300.0, 0.8, 4.0),
    ..wood::PARLOUR
};
/// A shell of plastic instead of back and sides: hardly any modes of a back.
const SHELL: Body = Body {
    main: &[(112.0, 15.0, 0.0, 0.1), (204.0, 19.0, 5.0, 0.0), (352.0, 27.0, 1.0, 0.5), (505.0, 30.0, 2.0, -0.4)],
    crowd: 620.0,
    gap: 46.0,
    q: 38.0,
    level: -3.0,
    down: -1.0,
    hill: (3000.0, 1.0, 3.0),
    ..wood::AUDITORIUM
};
/// Six centimetres deep: the air in it is high and weak.
const THIN: Body = Body {
    main: &[(138.0, 11.0, -3.0, 0.1), (222.0, 17.0, 4.0, 0.0), (318.0, 23.0, 1.0, 0.5), (440.0, 26.0, 2.0, -0.4)],
    crowd: 560.0,
    gap: 40.0,
    level: -4.0,
    down: -1.6,
    ..wood::AUDITORIUM
};
/// Carbon loses almost nothing: narrow modes that ring for long.
const CARBON: Body = Body {
    main: &[(101.0, 21.0, 2.0, 0.2), (207.0, 34.0, 5.0, 0.0), (292.0, 42.0, 0.0, -0.4), (418.0, 48.0, 2.0, 0.5), (560.0, 52.0, 1.0, -0.4)],
    crowd: 660.0,
    gap: 44.0,
    q: 62.0,
    level: -3.0,
    down: -0.8,
    hill: (4200.0, 1.0, 3.0),
    ..wood::AUDITORIUM
};
/// A second neck that is hollow as well, for strings nobody stops.
const WITH_BASSES: Body = Body {
    main: &[
        (68.0, 11.0, 4.0, 0.4),
        (92.0, 13.0, 3.0, -0.3),
        (158.0, 16.0, 5.5, 0.0),
        (196.0, 20.0, 3.0, 0.4),
        (246.0, 23.0, 1.0, -0.6),
        (322.0, 25.0, 0.0, 0.5),
        (398.0, 27.0, 0.0, -0.4),
    ],
    crowd: 440.0,
    gap: 27.0,
    level: -3.5,
    down: -1.9,
    ..wood::JUMBO
};
/// Shallow, of koa, with a square hollow neck, played on the knees with a steel bar.
const ON_THE_LAP: Body = Body {
    main: &[(127.0, 13.0, 1.0, 0.3), (188.0, 16.0, 4.0, -0.2), (262.0, 18.0, 5.0, 0.2), (374.0, 22.0, 3.0, 0.5), (492.0, 24.0, 3.0, -0.5)],
    crowd: 600.0,
    gap: 44.0,
    q: 30.0,
    level: -1.5,
    down: -2.6,
    hill: (1700.0, 0.9, 3.0),
    ..wood::PARLOUR
};

pub const KINDS: &[Kind] = &[
    k("Dreadnought, spruce", wood::DREADNOUGHT, 1.0, 0.0, 1.0, Shape::Square),
    k("Dreadnought, mahogany", wood::DREADNOUGHT, 1.0, -0.4, 0.8, Shape::Square),
    k("Slope shoulders", wood::DREADNOUGHT, 1.05, -0.2, 0.75, Shape::Square),
    k("Grand auditorium", wood::AUDITORIUM, 0.97, 0.2, 1.0, Shape::Cutaway),
    k("Orchestra size", wood::AUDITORIUM, 1.03, 0.0, 0.9, Shape::Waisted),
    k("Twelve frets, small", wood::AUDITORIUM, 0.92, -0.15, 0.9, Shape::Waisted),
    k("Parlour", wood::PARLOUR, 1.0, 0.0, 0.9, Shape::Small),
    k("Jumbo, maple", wood::JUMBO, 1.0, 0.3, 0.85, Shape::Round),
    k("Jumbo, rosewood", wood::JUMBO, 1.03, 0.0, 1.2, Shape::Round),
    k("Baritone", wood::JUMBO, 1.18, -0.15, 1.1, Shape::Round),
    k("Travel guitar", wood::PARLOUR, 0.82, 0.1, 0.7, Shape::Small),
    k("Concert guitar, cedar", wood::CLASSICAL, 1.0, -0.2, 1.0, Shape::Waisted),
    k("Concert guitar, spruce", wood::CLASSICAL, 0.98, 0.25, 1.1, Shape::Waisted),
    k("Flamenco", wood::FLAMENCO, 1.0, 0.0, 1.0, Shape::Waisted),
    k("Oval hole, swing", wood::GYPSY, 1.0, 0.0, 1.0, Shape::Cutaway),
    k("Archtop", wood::ARCHTOP, 1.0, 0.0, 1.0, Shape::Arched),
    k("Resonator", wood::RESONATOR, 1.0, 0.0, 1.0, Shape::Square),
    k("Ukulele", wood::UKULELE, 1.0, 0.0, 1.0, Shape::Small),
    k("Tenor ukulele", wood::UKULELE, 1.18, 0.0, 1.0, Shape::Small),
    k("Mandolin", wood::MANDOLIN, 1.0, 0.0, 1.0, Shape::Drop),
    k("Bouzouki", wood::BOWL, 1.0, 0.0, 1.0, Shape::Drop),
    k("Oud", wood::OUD, 1.0, 0.0, 1.0, Shape::Drop),
    k("Banjo", wood::BANJO, 1.0, 0.0, 1.0, Shape::Drum),
    k("Violin", wood::VIOLIN, 1.0, 0.0, 1.0, Shape::Violin),
    k("Viola", VIOLA, 1.0, 0.0, 1.0, Shape::Violin),
    k("Cello", CELLO, 1.0, 0.0, 1.0, Shape::Violin),
    k("Double bass", wood::DOUBLE_BASS, 1.0, 0.0, 1.0, Shape::Violin),
    k("Acoustic bass guitar", wood::JUMBO, 1.32, -0.3, 1.0, Shape::Cutaway),
    k("Ladder braced, 1930", LADDER, 1.0, -0.1, 0.8, Shape::Small),
    k("Round shell back", SHELL, 1.0, 0.2, 1.0, Shape::Cutaway),
    k("Thin, for the stage", THIN, 1.0, 0.0, 0.8, Shape::Cutaway),
    k("Carbon", CARBON, 1.0, 0.1, 1.2, Shape::Cutaway),
    k("Harp guitar", WITH_BASSES, 1.0, 0.0, 1.1, Shape::Round),
    k("On the lap, koa", ON_THE_LAP, 1.0, 0.0, 1.1, Shape::Waisted),
    k("Baritone ukulele", wood::UKULELE, 1.42, -0.1, 1.0, Shape::Small),
    k("Octave mandolin", wood::MANDOLIN, 1.5, -0.1, 1.1, Shape::Drop),
    k("Lute", wood::OUD, 0.9, 0.35, 1.1, Shape::Drop),
    k("Sitar", wood::SITAR, 1.0, 0.0, 1.0, Shape::Drop),
    k("Harp", wood::HARP, 1.0, 0.0, 1.1, Shape::Drop),
];

pub const NAMES: &[&str] = &{
    let mut out = [""; KINDS.len()];
    let mut i = 0;
    while i < KINDS.len() {
        out[i] = KINDS[i].name;
        i += 1;
    }
    out
};

/// What each pickup adds that a microphone would not hear: shelf below, two bumps, shelf above, as
/// frequency, dB and width. These are the corrections, so already turned round.
pub const PICKUPS: &[(&str, [(f32, f32, f32); 4])] = &[
    ("Under the saddle", [(110.0, 1.5, 0.7), (1650.0, -5.5, 0.7), (3300.0, -3.0, 0.9), (7000.0, -4.0, 0.7)]),
    ("Glued under the top", [(100.0, -2.0, 0.7), (230.0, -4.0, 1.1), (560.0, -3.0, 0.9), (5000.0, 2.5, 0.7)]),
    ("Magnet in the hole", [(90.0, -2.0, 0.7), (420.0, -2.5, 0.8), (3800.0, -3.5, 1.0), (6500.0, 7.0, 0.7)]),
    ("Microphone inside", [(120.0, -5.0, 0.7), (205.0, -5.0, 1.6), (780.0, -4.0, 1.0), (5500.0, 4.0, 0.7)]),
    ("In the bridge, bowed", [(150.0, 2.0, 0.7), (1100.0, -2.5, 0.8), (3100.0, -6.0, 0.9), (8000.0, -4.0, 0.7)]),
    ("Leave it as it is", [(100.0, 0.0, 0.7), (1000.0, 0.0, 0.7), (3000.0, 0.0, 0.7), (6000.0, 0.0, 0.7)]),
];
pub const PICKUP_NAMES: &[&str] = &{
    let mut out = [""; PICKUPS.len()];
    let mut i = 0;
    while i < PICKUPS.len() {
        out[i] = PICKUPS[i].0;
        i += 1;
    }
    out
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::wood::Place;

    /// The curve of a body in dB at 48 places, without its loudness.
    fn curve(k: &Kind) -> Vec<f32> {
        let place = Place { size: k.size, bright: k.bright, ring: k.ring, mic: 0, distance: 0.4, width: 0.5, seed: 1 };
        let [l, _] = wood::responses(&k.body, &place, 48_000.0);
        let all: Vec<f32> = (0..48)
            .map(|i| wright_dsp::to_db(wright_dsp::spectrum::response_at(&l, 60.0 * 100f64.powf(i as f64 / 47.0), 48_000.0) as f32))
            .collect();
        let mean = all.iter().sum::<f32>() / 48.0;
        all.iter().map(|x| x - mean).collect()
    }

    #[test]
    fn every_instrument_has_its_own_wood() {
        let all: Vec<_> = KINDS.iter().map(curve).collect();
        let mut nearest = (f32::MAX, "", "");
        for i in 0..all.len() {
            for j in 0..i {
                let far = all[i].iter().zip(&all[j]).map(|(a, b)| (a - b).abs()).sum::<f32>() / 48.0;
                if far < nearest.0 {
                    nearest = (far, KINDS[i].name, KINDS[j].name);
                }
            }
        }
        println!("{} bodies, the nearest two are {} and {}: {:.1} dB on average", KINDS.len(), nearest.1, nearest.2, nearest.0);
        assert!(nearest.0 > 1.0, "{nearest:?}");
    }
}

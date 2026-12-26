//! Bodies of string instruments: the air in the hole, the first bending modes of top and back,
//! and above them a few hundred that nobody can tell apart.

use wright_dsp::Rng;
use wright_dsp::convolver::Convolvers;
use wright_dsp::spectrum::fade_tail;

/// What a body does to the force at its bridge.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// The modes one can name: frequency, sharpness, level in dB, and how much more the left
    /// microphone gets than the right one, -1 to 1.
    pub main: &'static [(f32, f32, f32, f32)],
    /// Where the crowd of modes begins, and the distance between two of them in Hz.
    pub crowd: f32,
    pub gap: f32,
    /// Level of the crowd against the named modes, in dB.
    pub level: f32,
    /// Sharpness of the crowd.
    pub q: f32,
    /// Slope of the crowd above and below 1 kHz in dB per octave.
    pub up: f32,
    pub down: f32,
    /// The bridge hill of violins, sitars and archtops: frequency, width in octaves, dB.
    pub hill: (f32, f32, f32),
    /// Skin or metal instead of wood: how long the first modes ring, 1 is wood.
    pub ring: f32,
}

/// How it is set up by the player.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// 1 is the size it was built in; larger is deeper.
    pub size: f32,
    /// -1 to 1.
    pub bright: f32,
    pub ring: f32,
    /// Microphone: 0 in front of the 12th fret, 1 at the bridge, 2 above the shoulder, 3 behind,
    /// 4 far away, 5 two far apart.
    pub mic: usize,
    pub distance: f32,
    pub width: f32,
    pub seed: u32,
}

pub const MICS: &[&str] = &["12th fret", "Bridge", "Shoulder", "Player's ear", "Room", "Wide pair"];

const HOP: usize = 16;

/// The answers of the body to a tap on its bridge, for both microphones. The mean gain between
/// 80 Hz and 5 kHz is one.
pub fn responses(b: &Body, p: &Place, rate: f32) -> [Vec<f32>; 2] {
    let len = (0.30 * rate) as usize;
    let mut out = [vec![0f32; len], vec![0f32; len]];
    let mut rng = Rng::new(p.seed * 131 + 17);
    let scale = 1.0 / p.size.max(0.2);
    let mic = p.mic.min(5);
    // What the places prefer: bass from the hole, treble from the bridge.
    let bass = [0.0, 1.5, -1.5, 1.0, -2.0, 0.0][mic] - 3.0 * (p.distance - 0.4);
    let treble = [0.0, 1.0, 2.0, -3.0, -2.0, 0.0][mic] - 1.5 * (p.distance - 0.4);
    let mut add = |freq: f32, q: f32, left: f32, right: f32, cos: bool| {
        if freq > rate * 0.45 {
            return;
        }
        let t60 = (2.2 * q / freq * p.ring).clamp(0.002, 1.2);
        let w = std::f64::consts::TAU * (freq / rate) as f64;
        let loss = (-6.907_755 / (t60 * rate) as f64).exp();
        let (c, s) = (w.cos() * loss, w.sin() * loss);
        let (mut x, mut y) = if cos { (1f64, 0f64) } else { (0f64, 1f64) };
        // A mode that rings longer builds up more; its height in the spectrum should stay.
        let g = freq / q / p.ring * std::f32::consts::TAU / rate;
        let n = ((t60 * 1.3 * rate) as usize).min(len);
        let [a, b] = &mut out;
        for (l, r) in a[..n].iter_mut().zip(&mut b[..n]) {
            *l += x as f32 * left * g;
            *r += x as f32 * right * g;
            (x, y) = (c * x - s * y, s * x + c * y);
        }
    };
    for (freq, q, level, side) in b.main {
        let g = wright_dsp::db(level + bass);
        let s = side * p.width;
        add(freq * scale, q * b.ring, g * (1.0 + 0.5 * s), g * (1.0 - 0.5 * s), true);
    }
    let same = (1.0 - [0.45, 0.4, 0.55, 0.6, 0.5, 1.1][mic] * p.width).clamp(-0.2, 1.0);
    let apart = (1.0 - same * same).max(0.0).sqrt();
    let mut f = b.crowd * scale;
    while f < 15_000f32.min(rate * 0.44) {
        let gap = b.gap * scale * (1.0 + (f / 4000.0).powi(2)).sqrt();
        let here = f;
        f += gap * (0.4 + 1.2 * rng.unit());
        let octave = (here / 1000.0).log2();
        let slope = if octave < 0.0 { b.up } else { b.down };
        let hill = b.hill.2 * (-((here / b.hill.0).log2() / b.hill.1).powi(2)).exp();
        let g = wright_dsp::db(b.level + slope * octave + hill + (treble + 7.0 * p.bright) * (octave * 0.5).clamp(-1.0, 1.5))
            * (gap / (here / b.q)).min(1.0).sqrt();
        // Near the bridge most modes move with the string, some against it. That gives the sharp
        // beginning of the sound and the peaks and valleys behind it.
        let sign = |r: &mut Rng| if r.unit() < 0.68 { 1.0 } else { -1.0 } * (0.45 + 0.9 * r.unit());
        let (x, y) = (sign(&mut rng), sign(&mut rng));
        add(here, b.q * (0.7 + 0.6 * rng.unit()), g * x, g * (same * x + apart * y), rng.unit() < 0.7);
    }
    // First reflections from the floor and the player.
    let metres = [0.3, 0.35, 0.3, 0.45, 2.2, 0.8][mic] * (0.5 + 1.25 * p.distance);
    for (side, ir) in out.iter_mut().enumerate() {
        let dry = ir.clone();
        let skew = 1.0 + (side as f32 - 0.5) * 0.16 * p.width;
        for (after, gain) in [(2.6 + 1.1 * metres, 0.10 * metres), (4.9 + 1.7 * metres, 0.08 * metres), (8.3 + 2.0 * metres, 0.06 * metres)]
        {
            let at = (after * skew * rate / 1000.0) as usize;
            let mut low = 0.0;
            for i in at..len {
                low += (dry[i - at] - low) * 0.45;
                ir[i] += low * gain;
            }
        }
        fade_tail(ir, len / 5);
    }
    // Mean gain one.
    let mut power = 0.0;
    let points = 40;
    for k in 0..points {
        let f = 80.0 * (5000f64 / 80.0).powf(k as f64 / (points - 1) as f64);
        for ir in &out {
            power += wright_dsp::spectrum::response_at(&ir[..len.next_multiple_of(HOP) - HOP], f, rate as f64).powi(2);
        }
    }
    let g = 1.0 / (power / (2 * points) as f64).sqrt().max(1e-9) as f32;
    out.iter_mut().flatten().for_each(|x| *x *= g);
    out
}

/// What the helper thread builds.
pub struct Wood(Convolvers<2>);

impl Wood {
    pub fn new(b: &Body, p: &Place, rate: f32) -> Self {
        let [l, r] = responses(b, p, rate);
        Self::of(&l, &r)
    }

    pub fn of(l: &[f32], r: &[f32]) -> Self {
        Self(Convolvers::of([l, r]))
    }

    /// Lets everything through.
    pub fn none() -> Self {
        Self::of(&[1.0], &[1.0])
    }

    /// Takes the sound of the strings from `l`.
    pub fn process(&mut self, l: &mut [f64], r: &mut [f64]) {
        self.0.spread(l, r);
    }
}

const PLAIN: Body =
    Body { main: &[], crowd: 480.0, gap: 34.0, level: -3.0, q: 34.0, up: 1.0, down: -2.2, hill: (2500.0, 1.0, 0.0), ring: 1.0 };

/// Flat-top guitars, from the frequencies that luthiers find when they tap on them.
pub const DREADNOUGHT: Body = Body {
    main: &[
        (98.0, 13.0, 3.5, 0.2),
        (183.0, 17.0, 6.0, 0.0),
        (222.0, 22.0, 2.0, -0.3),
        (278.0, 24.0, -2.0, 0.7),
        (341.0, 25.0, 0.0, -0.6),
        (386.0, 28.0, 1.0, 0.3),
        (436.0, 30.0, -1.0, -0.4),
    ],
    ..PLAIN
};
pub const AUDITORIUM: Body = Body {
    main: &[
        (104.0, 14.0, 2.0, 0.2),
        (198.0, 18.0, 5.0, 0.0),
        (238.0, 24.0, 1.0, -0.3),
        (298.0, 24.0, -1.0, 0.7),
        (365.0, 26.0, 1.0, -0.6),
        (415.0, 28.0, 1.0, 0.3),
        (470.0, 30.0, 0.0, -0.4),
    ],
    crowd: 520.0,
    down: -1.8,
    ..PLAIN
};
pub const PARLOUR: Body = Body {
    main: &[
        (122.0, 13.0, 1.0, 0.2),
        (231.0, 16.0, 6.0, 0.0),
        (285.0, 22.0, 1.0, -0.4),
        (352.0, 23.0, 2.0, 0.6),
        (430.0, 25.0, 2.0, -0.5),
        (505.0, 27.0, 1.0, 0.3),
    ],
    crowd: 570.0,
    gap: 42.0,
    level: -2.5,
    up: 0.0,
    down: -2.6,
    ..PLAIN
};
pub const JUMBO: Body = Body {
    main: &[
        (88.0, 12.0, 4.0, 0.2),
        (166.0, 16.0, 5.5, 0.0),
        (205.0, 21.0, 2.0, -0.3),
        (252.0, 23.0, 0.0, 0.7),
        (310.0, 25.0, -1.0, -0.6),
        (362.0, 27.0, 0.0, 0.3),
        (410.0, 29.0, -1.0, -0.4),
    ],
    crowd: 450.0,
    gap: 29.0,
    level: -3.5,
    down: -1.7,
    ..PLAIN
};
pub const CLASSICAL: Body = Body {
    main: &[
        (97.0, 11.0, 3.0, 0.2),
        (189.0, 13.0, 6.5, 0.0),
        (228.0, 18.0, 2.0, -0.3),
        (265.0, 19.0, 0.0, 0.7),
        (322.0, 20.0, 0.5, -0.6),
        (402.0, 22.0, 1.0, 0.3),
        (455.0, 24.0, 0.0, -0.4),
    ],
    crowd: 500.0,
    q: 26.0,
    level: -3.0,
    down: -3.4,
    ..PLAIN
};
pub const FLAMENCO: Body = Body {
    main: &[(103.0, 9.0, 1.0, 0.2), (204.0, 10.0, 5.0, 0.0), (248.0, 14.0, 2.0, -0.3), (330.0, 15.0, 2.0, 0.7), (425.0, 17.0, 3.0, -0.6)],
    crowd: 480.0,
    q: 18.0,
    level: -1.0,
    down: -2.4,
    hill: (2200.0, 0.9, 3.0),
    ..PLAIN
};
pub const GYPSY: Body = Body {
    main: &[(108.0, 16.0, -2.0, 0.2), (215.0, 15.0, 4.0, 0.0), (330.0, 18.0, 3.0, 0.5), (420.0, 20.0, 4.0, -0.5), (540.0, 22.0, 4.0, 0.3)],
    crowd: 600.0,
    q: 24.0,
    level: 0.0,
    up: 0.0,
    down: -2.6,
    hill: (1500.0, 0.8, 5.0),
    ..PLAIN
};
pub const ARCHTOP: Body = Body {
    main: &[(118.0, 10.0, 0.0, 0.2), (236.0, 13.0, 5.0, 0.0), (310.0, 15.0, 2.0, -0.4), (405.0, 16.0, 3.0, 0.6), (520.0, 18.0, 2.0, -0.5)],
    crowd: 590.0,
    q: 20.0,
    level: -1.0,
    down: -3.8,
    hill: (1100.0, 0.9, 3.0),
    ..PLAIN
};
/// A spun cone of aluminium in a metal or wooden box.
pub const RESONATOR: Body = Body {
    main: &[
        (136.0, 9.0, -3.0, 0.2),
        (246.0, 12.0, 1.0, 0.0),
        (415.0, 22.0, 4.0, 0.4),
        (612.0, 26.0, 6.0, -0.4),
        (890.0, 30.0, 6.0, 0.3),
        (1240.0, 34.0, 5.0, -0.3),
    ],
    crowd: 700.0,
    gap: 60.0,
    q: 62.0,
    level: 0.0,
    up: 0.0,
    down: -1.9,
    hill: (1500.0, 0.8, 5.0),
    ring: 1.3,
};
pub const DOUBLE_BASS: Body = Body {
    main: &[
        (61.0, 13.0, 3.0, 0.1),
        (98.0, 14.0, 6.0, 0.0),
        (116.0, 17.0, 3.0, -0.3),
        (147.0, 18.0, 1.0, 0.5),
        (196.0, 19.0, 0.0, -0.5),
        (245.0, 20.0, -1.0, 0.4),
        (310.0, 22.0, -2.0, -0.3),
    ],
    crowd: 360.0,
    gap: 24.0,
    q: 22.0,
    level: -7.0,
    up: 1.0,
    down: -5.0,
    hill: (620.0, 0.8, 4.0),
    ..PLAIN
};
/// Skin over a wooden ring: many strong modes that die at once.
pub const BANJO: Body = Body {
    main: &[
        (236.0, 7.0, -2.0, 0.2),
        (298.0, 9.0, 4.0, 0.0),
        (468.0, 11.0, 4.0, 0.5),
        (640.0, 13.0, 5.0, -0.5),
        (812.0, 14.0, 4.0, 0.3),
        (1010.0, 15.0, 4.0, -0.3),
    ],
    crowd: 900.0,
    gap: 90.0,
    q: 15.0,
    level: 3.0,
    up: 0.0,
    down: -2.0,
    hill: (2700.0, 1.0, 5.0),
    ring: 0.9,
};
pub const MANDOLIN: Body = Body {
    main: &[(218.0, 12.0, 1.0, 0.2), (402.0, 15.0, 5.0, 0.0), (530.0, 18.0, 3.0, -0.4), (690.0, 20.0, 3.0, 0.5), (870.0, 22.0, 2.0, -0.3)],
    crowd: 960.0,
    gap: 70.0,
    q: 26.0,
    level: 0.0,
    up: 0.0,
    down: -2.4,
    hill: (2300.0, 0.9, 3.0),
    ..PLAIN
};
pub const UKULELE: Body = Body {
    main: &[(212.0, 11.0, 1.0, 0.2), (388.0, 12.0, 6.0, 0.0), (505.0, 15.0, 2.0, -0.4), (650.0, 17.0, 2.0, 0.5), (810.0, 18.0, 1.0, -0.3)],
    crowd: 900.0,
    gap: 72.0,
    q: 20.0,
    level: -2.0,
    up: 0.0,
    down: -4.0,
    ..PLAIN
};
/// A gourd and a long hollow neck.
pub const SITAR: Body = Body {
    main: &[
        (128.0, 13.0, 0.0, 0.2),
        (212.0, 15.0, 2.0, 0.0),
        (345.0, 18.0, 2.0, -0.4),
        (480.0, 20.0, 3.0, 0.5),
        (640.0, 22.0, 3.0, -0.3),
        (835.0, 24.0, 3.0, 0.3),
    ],
    crowd: 900.0,
    gap: 48.0,
    q: 30.0,
    level: 2.0,
    up: 0.0,
    down: -0.6,
    hill: (3300.0, 1.1, 5.0),
    ..PLAIN
};
/// A long board of paulownia, open below.
pub const KOTO: Body = Body {
    main: &[
        (92.0, 12.0, 0.0, -0.3),
        (146.0, 14.0, 3.0, 0.3),
        (230.0, 15.0, 3.0, 0.5),
        (318.0, 17.0, 3.0, -0.6),
        (430.0, 18.0, 2.0, 0.4),
        (560.0, 20.0, 2.0, -0.4),
    ],
    crowd: 640.0,
    gap: 40.0,
    q: 19.0,
    level: -1.0,
    up: 0.0,
    down: -2.8,
    hill: (1900.0, 0.8, 3.0),
    ..PLAIN
};
/// A bowl of thin ribs with a soft top.
pub const OUD: Body = Body {
    main: &[(104.0, 10.0, 3.0, 0.1), (178.0, 11.0, 6.0, 0.0), (262.0, 13.0, 3.0, -0.4), (352.0, 15.0, 2.0, 0.5), (470.0, 16.0, 1.0, -0.3)],
    crowd: 540.0,
    gap: 40.0,
    q: 18.0,
    level: -3.0,
    up: 0.0,
    down: -4.4,
    ..PLAIN
};
/// A deep narrow bowl with a hard top, as bouzouki, saz and çifteli have it.
pub const BOWL: Body = Body {
    main: &[(152.0, 13.0, 0.0, 0.1), (286.0, 15.0, 5.0, 0.0), (388.0, 18.0, 3.0, -0.4), (520.0, 20.0, 4.0, 0.5), (702.0, 22.0, 3.0, -0.3)],
    crowd: 780.0,
    gap: 55.0,
    q: 26.0,
    level: 0.0,
    up: 0.0,
    down: -2.0,
    hill: (2400.0, 1.0, 4.0),
    ..PLAIN
};
pub const DULCIMER: Body = Body {
    main: &[(168.0, 12.0, 0.0, 0.3), (262.0, 14.0, 4.0, 0.0), (372.0, 17.0, 3.0, -0.5), (508.0, 19.0, 3.0, 0.5), (690.0, 21.0, 2.0, -0.3)],
    crowd: 760.0,
    gap: 50.0,
    q: 26.0,
    level: 0.0,
    up: 0.0,
    down: -2.2,
    hill: (3000.0, 1.0, 3.0),
    ..PLAIN
};
/// Half a calabash with cow skin over it.
pub const KORA: Body = Body {
    main: &[(83.0, 8.0, 3.0, 0.2), (142.0, 9.0, 6.0, 0.0), (218.0, 10.0, 4.0, -0.5), (318.0, 11.0, 3.0, 0.5), (446.0, 12.0, 1.0, -0.3)],
    crowd: 520.0,
    gap: 50.0,
    q: 13.0,
    level: -3.0,
    up: 0.0,
    down: -3.6,
    ..PLAIN
};
/// A square drum with skin on both sides, hit by the plectrum as well.
pub const SHAMISEN: Body = Body {
    main: &[(196.0, 7.0, 2.0, 0.2), (331.0, 8.0, 5.0, 0.0), (512.0, 9.0, 5.0, 0.4), (735.0, 10.0, 4.0, -0.4), (960.0, 11.0, 4.0, 0.3)],
    crowd: 900.0,
    gap: 85.0,
    q: 11.0,
    level: 2.0,
    up: 0.0,
    down: -3.0,
    hill: (2100.0, 0.9, 4.0),
    ring: 0.8,
};
pub const HARP: Body = Body {
    main: &[(76.0, 11.0, -1.0, -0.3), (152.0, 13.0, 4.0, 0.0), (208.0, 15.0, 4.0, 0.4), (286.0, 17.0, 2.0, -0.5), (390.0, 18.0, 2.0, 0.4)],
    crowd: 470.0,
    gap: 32.0,
    q: 22.0,
    level: -2.0,
    up: 0.0,
    down: -4.0,
    ..PLAIN
};
pub const VIOLIN: Body = Body {
    main: &[
        (275.0, 18.0, 2.0, 0.1),
        (405.0, 22.0, -2.0, 0.3),
        (460.0, 30.0, 5.0, -0.2),
        (540.0, 32.0, 5.0, 0.2),
        (700.0, 34.0, 1.0, -0.4),
        (860.0, 36.0, 2.0, 0.4),
    ],
    crowd: 950.0,
    gap: 48.0,
    q: 42.0,
    level: 0.0,
    up: 0.0,
    down: -1.5,
    hill: (2500.0, 0.8, 6.0),
    ..PLAIN
};

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::gain_to_db;
    use wright_dsp::spectrum::response_at;

    #[test]
    fn bodies_ring_where_luthiers_find_their_modes() {
        let rate = 48_000.0;
        let p = Place { size: 1.0, bright: 0.0, ring: 1.0, mic: 0, distance: 0.4, width: 0.7, seed: 1 };
        for (name, b) in
            [("dreadnought", DREADNOUGHT), ("classical", CLASSICAL), ("double bass", DOUBLE_BASS), ("violin", VIOLIN), ("banjo", BANJO)]
        {
            let [l, _] = responses(&b, &p, rate);
            let at = |f: f32| gain_to_db(response_at(&l, f as f64, rate as f64));
            let (f, ..) = b.main[1];
            // The second named mode stands well above a place far below the first one.
            let deep = at(b.main[0].0 * 0.45);
            println!("{name}: {:.1} dB at {f} Hz, {deep:.1} dB below, {:.1} dB at 1 kHz, {:.1} dB at 6 kHz", at(f), at(1000.0), at(6000.0));
            assert!(at(f) > deep + 8.0, "{name}");
        }
    }
}

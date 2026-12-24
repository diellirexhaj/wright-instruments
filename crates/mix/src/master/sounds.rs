//! The presets of the mastering chain.

use super::{BANDS, D, P, PARTS, T, part, tone};
use wright_core::Preset;

/// Shapes of the equaliser, as they are listed.
const BELL: f32 = 0.0;
const LOW: f32 = 1.0;
const CUT: f32 = 2.0;
const HIGH: f32 = 3.0;

type Tone = (f32, f32, f32, f32);
/// Upper line, above it, lower line, below it, gain, width.
type Part = [f32; 6];

const STILL: Part = [-20.0, 0.0, -45.0, 0.0, 0.0, 1.0];

fn sound(bank: &str, name: &str, tones: &[Tone], parts: &[Part], more: &[(P, f32)]) -> Preset {
    let mut all = Vec::new();
    for (k, (shape, freq, gain, q)) in tones.iter().enumerate().take(BANDS) {
        all.extend([
            (tone(k, T::ON), 1.0),
            (tone(k, T::SHAPE), *shape),
            (tone(k, T::FREQ), *freq),
            (tone(k, T::GAIN), *gain),
            (tone(k, T::Q), *q),
        ]);
    }
    for (k, p) in parts.iter().enumerate().take(PARTS) {
        all.extend([D::HIGH, D::ABOVE, D::LOW, D::BELOW, D::GAIN, D::WIDE].iter().zip(p).map(|(d, x)| (part(k, *d), *x)));
    }
    all.extend(more.iter().map(|(p, x)| (*p as usize, *x)));
    Preset::new(bank, name).with(&all)
}

pub fn all() -> Vec<Preset> {
    use P::*;
    // Gentle, usual and firm work of the four parts. The lines follow the fall of the spectrum.
    let calm: [Part; 4] = [
        [-24.0, 0.25, -50.0, 0.0, 0.0, 1.0],
        [-26.0, 0.2, -50.0, 0.0, 0.0, 1.0],
        [-32.0, 0.2, -55.0, 0.0, 0.0, 1.0],
        [-38.0, 0.2, -60.0, 0.0, 0.0, 1.0],
    ];
    let usual: [Part; 4] = [
        [-26.0, 0.4, -50.0, 0.0, 0.0, 0.7],
        [-28.0, 0.33, -48.0, 0.1, 0.0, 1.0],
        [-34.0, 0.33, -52.0, 0.1, 0.0, 1.1],
        [-40.0, 0.33, -58.0, 0.1, 0.3, 1.2],
    ];
    let firm: [Part; 4] = [
        [-28.0, 0.5, -44.0, 0.2, 0.5, 0.4],
        [-30.0, 0.45, -44.0, 0.25, 0.0, 1.0],
        [-36.0, 0.45, -48.0, 0.25, 0.3, 1.15],
        [-42.0, 0.45, -54.0, 0.25, 0.8, 1.3],
    ];
    let wide = |all: [Part; 4], w: [f32; 4]| -> [Part; 4] {
        std::array::from_fn(|k| {
            let mut p = all[k];
            p[5] = w[k];
            p
        })
    };
    vec![
        sound("Start here", "Only the meters", &[], &[], &[(TONE_ON, 0.0), (PARTS_ON, 0.0), (LIMIT_ON, 0.0)]),
        sound(
            "Start here",
            "Careful finish",
            &[(CUT, 24.0, 0.0, 0.707), (LOW, 90.0, 0.5, 0.707), (HIGH, 9000.0, 1.0, 0.707)],
            &calm,
            &[(GAIN, 2.0)],
        ),
        sound(
            "Start here",
            "Streaming, balanced",
            &[(CUT, 26.0, 0.0, 0.707), (BELL, 280.0, -1.2, 0.9), (HIGH, 8000.0, 1.2, 0.707)],
            &usual,
            &[(GAIN, 3.0)],
        ),
        sound(
            "Start here",
            "Loud and still open",
            &[(CUT, 28.0, 0.0, 0.707), (LOW, 80.0, 1.0, 0.707), (BELL, 320.0, -1.5, 0.9), (HIGH, 9000.0, 1.5, 0.707)],
            &firm,
            &[(KIND, 1.0), (HEAT, 6.0), (COLOR_MIX, 0.35), (GAIN, 6.0), (STYLE, 1.0)],
        ),
        // ---- by kind of music ----
        sound(
            "Kinds of music",
            "Pop, bright and near",
            &[
                (CUT, 28.0, 0.0, 0.707),
                (LOW, 75.0, 1.0, 0.707),
                (BELL, 300.0, -1.8, 1.0),
                (BELL, 3200.0, 0.8, 0.8),
                (HIGH, 10_000.0, 2.0, 0.707),
            ],
            &firm,
            &[(KIND, 3.0), (HEAT, 5.0), (COLOR_MIX, 0.25), (GAIN, 5.0), (STYLE, 1.0)],
        ),
        sound(
            "Kinds of music",
            "Hip-hop, deep and dry",
            &[(CUT, 22.0, 0.0, 0.707), (LOW, 65.0, 2.0, 0.707), (BELL, 240.0, -1.5, 1.1), (HIGH, 9000.0, 1.0, 0.707)],
            &wide(firm, [0.0, 0.9, 1.0, 1.15]),
            &[(KIND, 4.0), (HEAT, 8.0), (COLOR_MIX, 0.4), (GAIN, 5.0), (STYLE, 4.0), (LET_GO, 0.12)],
        ),
        sound(
            "Kinds of music",
            "Dance, one solid block",
            &[(CUT, 27.0, 0.0, 0.707), (LOW, 60.0, 1.5, 0.707), (BELL, 220.0, -2.0, 1.0), (HIGH, 8000.0, 1.8, 0.707)],
            &wide(firm, [0.0, 1.0, 1.25, 1.4]),
            &[(KIND, 4.0), (HEAT, 9.0), (COLOR_MIX, 0.45), (GAIN, 7.0), (CEILING, -0.5), (STYLE, 5.0), (LET_GO, 0.10)],
        ),
        sound(
            "Kinds of music",
            "Drum and bass, fast hands",
            &[(CUT, 28.0, 0.0, 0.707), (LOW, 55.0, 1.5, 0.707), (BELL, 350.0, -1.5, 1.2), (HIGH, 7000.0, 1.5, 0.707)],
            &wide(firm, [0.0, 1.0, 1.2, 1.3]),
            &[
                (ATTACK, 0.6),
                (RELEASE, 0.6),
                (KIND, 2.0),
                (HEAT, 8.0),
                (COLOR_MIX, 0.3),
                (GAIN, 7.0),
                (CEILING, -0.5),
                (STYLE, 4.0),
                (LET_GO, 0.08),
            ],
        ),
        sound(
            "Kinds of music",
            "Rock, wall of guitars",
            &[
                (CUT, 32.0, 0.0, 0.707),
                (BELL, 100.0, 1.0, 0.9),
                (BELL, 400.0, -1.5, 0.9),
                (BELL, 2500.0, 1.0, 0.8),
                (HIGH, 9000.0, 1.0, 0.707),
            ],
            &usual,
            &[(KIND, 1.0), (HEAT, 9.0), (COLOR_MIX, 0.45), (GAIN, 5.0), (STYLE, 1.0)],
        ),
        sound(
            "Kinds of music",
            "Metal, tight and hard",
            &[
                (CUT, 38.0, 0.0, 0.707),
                (BELL, 90.0, 1.2, 1.2),
                (BELL, 450.0, -2.5, 0.9),
                (BELL, 4500.0, 1.0, 1.0),
                (HIGH, 10_000.0, 1.0, 0.707),
            ],
            &firm,
            &[(ATTACK, 0.7), (RELEASE, 0.7), (KIND, 2.0), (HEAT, 7.0), (COLOR_MIX, 0.3), (GAIN, 6.0), (STYLE, 1.0), (LET_GO, 0.12)],
        ),
        sound(
            "Kinds of music",
            "Rhythm and blues, silk",
            &[(CUT, 24.0, 0.0, 0.707), (LOW, 70.0, 1.5, 0.707), (BELL, 300.0, -1.0, 0.9), (HIGH, 12_000.0, 2.5, 0.707)],
            &wide(usual, [0.3, 1.0, 1.1, 1.3]),
            &[(KIND, 1.0), (HEAT, 5.0), (COLOR_MIX, 0.4), (GAIN, 4.0)],
        ),
        sound(
            "Kinds of music",
            "Singer and guitar, close",
            &[(CUT, 35.0, 0.0, 0.707), (BELL, 220.0, -1.2, 1.0), (BELL, 3000.0, 0.8, 0.8), (HIGH, 11_000.0, 1.5, 0.707)],
            &calm,
            &[(KIND, 1.0), (HEAT, 3.0), (COLOR_MIX, 0.3), (GAIN, 3.0), (STYLE, 2.0)],
        ),
        sound(
            "Kinds of music",
            "Jazz, a room and a band",
            &[(CUT, 28.0, 0.0, 0.707), (LOW, 100.0, 0.5, 0.707), (HIGH, 12_000.0, 1.0, 0.707)],
            &[STILL, STILL, STILL, STILL],
            &[(KIND, 1.0), (HEAT, 2.0), (COLOR_MIX, 0.3), (GAIN, 1.5), (STYLE, 7.0), (LET_GO, 0.6)],
        ),
        sound(
            "Kinds of music",
            "Orchestra, hands off",
            &[(CUT, 20.0, 0.0, 0.707)],
            &[],
            &[(PARTS_ON, 0.0), (GAIN, 1.0), (STYLE, 7.0), (LET_GO, 0.8)],
        ),
        sound(
            "Kinds of music",
            "Lo-fi, warm and dull",
            &[(CUT, 45.0, 0.0, 0.707), (LOW, 110.0, 2.0, 0.707), (HIGH, 5000.0, -5.0, 0.707)],
            &wide(usual, [0.0, 0.8, 0.8, 0.7]),
            &[(KIND, 4.0), (HEAT, 14.0), (COLOR_MIX, 0.7), (GAIN, 3.0), (STYLE, 6.0)],
        ),
        sound(
            "Kinds of music",
            "Speech, even and clear",
            &[(CUT, 75.0, 0.0, 0.707), (BELL, 250.0, -2.0, 0.9), (BELL, 3500.0, 2.0, 0.8)],
            &[
                [-30.0, 0.6, -60.0, 0.0, -1.0, 0.0],
                [-28.0, 0.6, -42.0, 0.3, 0.0, 0.0],
                [-34.0, 0.6, -48.0, 0.3, 0.0, 0.0],
                [-42.0, 0.6, -60.0, 0.0, 0.0, 0.0],
            ],
            &[(GAIN, 4.0), (CEILING, -1.5)],
        ),
        // ---- repairs ----
        sound(
            "Repairs",
            "Mud goes away",
            &[(BELL, 260.0, -3.0, 0.8), (BELL, 520.0, -1.5, 1.0)],
            &[STILL, [-30.0, 0.4, -50.0, 0.0, 0.0, 1.0], STILL, STILL],
            &[(GAIN, 1.0)],
        ),
        sound(
            "Repairs",
            "Sharp edge taken off",
            &[(BELL, 3200.0, -2.0, 1.2), (HIGH, 9000.0, -1.0, 0.707)],
            &[STILL, STILL, [-38.0, 0.6, -60.0, 0.0, 0.0, 1.0], [-44.0, 0.5, -65.0, 0.0, 0.0, 1.0]],
            &[(GAIN, 1.0)],
        ),
        sound(
            "Repairs",
            "Bass that wanders",
            &[(CUT, 30.0, 0.0, 0.707)],
            &[[-30.0, 0.7, -42.0, 0.4, 1.0, 0.0], STILL, STILL, STILL],
            &[(GAIN, 1.0), (X1, 160.0)],
        ),
        sound(
            "Repairs",
            "Dull mix opens",
            &[(BELL, 350.0, -1.5, 0.8), (HIGH, 6000.0, 3.0, 0.707)],
            &[STILL, STILL, [-30.0, 0.0, -48.0, 0.3, 0.0, 1.1], [-36.0, 0.0, -56.0, 0.35, 1.0, 1.25]],
            &[(KIND, 3.0), (HEAT, 8.0), (COLOR_MIX, 0.35), (GAIN, 1.0)],
        ),
        sound(
            "Repairs",
            "Narrow mix gets a stage",
            &[],
            &[
                [-20.0, 0.0, -45.0, 0.0, 0.0, 0.6],
                [-20.0, 0.0, -45.0, 0.0, 0.0, 1.25],
                [-20.0, 0.0, -45.0, 0.0, 0.0, 1.5],
                [-20.0, 0.0, -45.0, 0.0, 0.0, 1.7],
            ],
            &[],
        ),
        sound(
            "Repairs",
            "Safe in mono",
            &[],
            &[[-20.0, 0.0, -45.0, 0.0, 0.0, 0.0], [-20.0, 0.0, -45.0, 0.0, 0.0, 0.7], [-20.0, 0.0, -45.0, 0.0, 0.0, 0.85], STILL],
            &[(X1, 180.0)],
        ),
        // ---- colours ----
        sound(
            "Colour",
            "Valves glow",
            &[(LOW, 90.0, 1.0, 0.707), (HIGH, 11_000.0, 1.0, 0.707)],
            &calm,
            &[(KIND, 1.0), (HEAT, 12.0), (COLOR_MIX, 0.6), (GAIN, 1.5)],
        ),
        sound(
            "Colour",
            "Iron and tape",
            &[(LOW, 60.0, 1.5, 0.707), (HIGH, 13_000.0, -1.5, 0.707)],
            &usual,
            &[(KIND, 4.0), (HEAT, 14.0), (COLOR_MIX, 0.7), (GAIN, 2.0), (STYLE, 6.0)],
        ),
        sound("Colour", "Bright dust", &[(HIGH, 10_000.0, 1.0, 0.707)], &calm, &[(KIND, 3.0), (HEAT, 14.0), (COLOR_MIX, 0.6), (GAIN, 1.5)]),
        sound(
            "Colour",
            "Radio wall",
            &[(CUT, 45.0, 0.0, 0.707), (BELL, 120.0, 2.0, 0.8), (BELL, 2800.0, 2.0, 0.7)],
            &[
                [-32.0, 0.8, -40.0, 0.6, 1.0, 0.0],
                [-32.0, 0.8, -40.0, 0.6, 0.0, 1.0],
                [-38.0, 0.8, -46.0, 0.6, 1.0, 1.2],
                [-44.0, 0.8, -52.0, 0.6, 2.0, 1.3],
            ],
            &[(KIND, 2.0), (HEAT, 10.0), (COLOR_MIX, 0.4), (GAIN, 6.0), (STYLE, 5.0), (LET_GO, 0.08)],
        ),
        // ---- limiter only ----
        sound("Limiter only", "One decibel louder", &[], &[], &[(PARTS_ON, 0.0), (TONE_ON, 0.0), (GAIN, 1.0)]),
        sound("Limiter only", "Three decibels, clean", &[], &[], &[(PARTS_ON, 0.0), (TONE_ON, 0.0), (GAIN, 3.0)]),
        sound("Limiter only", "Six decibels with punch", &[], &[], &[(PARTS_ON, 0.0), (TONE_ON, 0.0), (GAIN, 6.0), (STYLE, 1.0)]),
        sound("Limiter only", "Peaks for lossy files", &[], &[], &[(PARTS_ON, 0.0), (TONE_ON, 0.0), (CEILING, -2.0)]),
    ]
}

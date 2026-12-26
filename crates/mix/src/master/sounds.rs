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
    let first = vec![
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
    ];
    [first, goals(), styles(), groups(), repairs()].concat()
}

// ---- more goals, more styles, and groups before the master ----

/// A tone band; bells have their own width.
const fn bell(freq: f32, gain: f32, q: f32) -> Tone {
    (BELL, freq, gain, q)
}

const fn low(freq: f32, gain: f32) -> Tone {
    (LOW, freq, gain, 0.707)
}

const fn high(freq: f32, gain: f32) -> Tone {
    (HIGH, freq, gain, 0.707)
}

/// Nothing below, or nothing above.
const fn from(freq: f32) -> Tone {
    (CUT, freq, 0.0, 0.707)
}

const fn upto(freq: f32) -> Tone {
    (4.0, freq, 0.0, 0.707)
}

/// Four parts from low to high: the upper lines follow the fall of the spectrum.
fn parts(line: f32, how: [f32; 4], gain: [f32; 4], width: [f32; 4]) -> [Part; 4] {
    std::array::from_fn(|k| [line - [0.0, 2.0, 8.0, 14.0][k], how[k], -70.0, 0.0, gain[k], width[k]])
}

/// The same, and what is quiet comes up.
fn lifted(line: f32, how: [f32; 4], lift: [f32; 4], gain: [f32; 4], width: [f32; 4]) -> [Part; 4] {
    let mut all = parts(line, how, gain, width);
    for (k, p) in all.iter_mut().enumerate() {
        p[2] = p[0] - 14.0;
        p[3] = lift[k];
    }
    all
}

fn color(kind: f32, heat: f32, mix: f32) -> [(P, f32); 3] {
    [(P::KIND, kind), (P::HEAT, heat), (P::COLOR_MIX, mix)]
}

fn ends(gain: f32, ceiling: f32, style: f32, let_go: f32) -> [(P, f32); 4] {
    [(P::GAIN, gain), (P::CEILING, ceiling), (P::STYLE, style), (P::LET_GO, let_go)]
}

const TUBE: f32 = 1.0;
const DIODE: f32 = 2.0;
const SHINE: f32 = 3.0;
const IRON: f32 = 4.0;

/// The gain fits a mix of -18 LUFS. A quieter one needs as much more as it is quieter.
fn goals() -> Vec<Preset> {
    let s = |name: &str, tones: &[Tone], p: &[Part], more: &[&[(P, f32)]]| sound("From -18 LUFS to a goal", name, tones, p, &more.concat());
    vec![
        s(
            "Streaming, -14 LUFS",
            &[from(24.0), bell(260.0, -0.8, 0.8), high(10_000.0, 0.8)],
            &parts(-24.0, [0.3, 0.2, 0.2, 0.2], [0.0; 4], [0.8, 1.0, 1.05, 1.1]),
            &[&ends(5.9, -1.0, 0.0, 0.40)],
        ),
        s(
            "Streaming, -11 LUFS",
            &[from(26.0), low(70.0, 0.8), bell(300.0, -1.2, 0.9), high(9000.0, 1.2)],
            &parts(-26.0, [0.4, 0.3, 0.3, 0.3], [0.3, 0.0, 0.0, 0.3], [0.5, 1.0, 1.1, 1.2]),
            &[&color(TUBE, 6.0, 0.3), &ends(10.4, -1.0, 1.0, 0.18)],
        ),
        s(
            "Club, -8 LUFS",
            &[from(28.0), low(58.0, 1.2), bell(230.0, -1.8, 1.0), high(8500.0, 1.4)],
            &lifted(-28.0, [0.5, 0.4, 0.4, 0.4], [0.2; 4], [0.5, 0.0, 0.0, 0.4], [0.0, 1.0, 1.2, 1.3]),
            &[&color(IRON, 9.0, 0.5), &ends(15.8, -0.3, 5.0, 0.07)],
        ),
        s("Quiet, -16 LUFS", &[from(20.0)], &parts(-20.0, [0.15; 4], [0.0; 4], [1.0; 4]), &[&ends(2.5, -1.0, 7.0, 0.80)]),
        s(
            "Voice alone, -16 LUFS",
            &[from(75.0), bell(260.0, -1.5, 0.9), bell(3300.0, 1.5, 0.8)],
            &parts(-26.0, [0.5, 0.45, 0.45, 0.5], [0.0; 4], [0.0, 1.0, 1.0, 1.0]),
            &[&[(P::X1, 160.0), (P::X2, 1200.0), (P::X3, 5000.0)], &ends(6.6, -1.5, 3.0, 0.30)],
        ),
    ]
}

fn styles() -> Vec<Preset> {
    let s = |name: &str, tones: &[Tone], p: &[Part], more: &[&[(P, f32)]]| sound("Kinds of music", name, tones, p, &more.concat());
    vec![
        s(
            "Trap, 808 and air",
            &[from(20.0), low(48.0, 1.8), bell(230.0, -2.2, 0.9), high(10_000.0, 2.4)],
            &parts(-22.0, [0.35, 0.45, 0.25, 0.3], [0.5, -0.5, 0.0, 0.5], [0.0, 0.8, 1.1, 1.35]),
            &[&color(DIODE, 6.0, 0.3), &ends(10.5, -0.5, 2.0, 0.22)],
        ),
        s(
            "Drill, dark and heavy",
            &[from(24.0), low(75.0, 2.2), bell(2900.0, -1.6, 0.8), high(9000.0, -1.2)],
            &parts(-26.0, [0.6, 0.35, 0.4, 0.3], [0.8, 0.0, 0.0, 0.0], [0.0, 0.9, 1.0, 1.0]),
            &[&color(IRON, 11.0, 0.45), &ends(12.5, -0.5, 4.0, 0.14)],
        ),
        s(
            "House, warm and rolling",
            &[from(29.0), bell(110.0, 1.6, 0.9), bell(420.0, -1.6, 0.9), high(12_000.0, 1.2)],
            &parts(-26.0, [0.45, 0.45, 0.3, 0.25], [0.0, 0.3, 0.0, 0.0], [0.2, 1.0, 1.2, 1.25]),
            &[&[(P::RELEASE, 1.8)], &color(TUBE, 9.0, 0.45), &ends(13.3, -0.5, 6.0, 0.20)],
        ),
        s(
            "Garage, dry and skipping",
            &[from(32.0), bell(62.0, 1.8, 1.1), bell(330.0, -2.2, 1.0), bell(6500.0, 1.8, 0.8)],
            &parts(-24.0, [0.55, 0.25, 0.2, 0.35], [0.4, 0.0, 0.0, 0.0], [0.0, 0.9, 1.1, 1.2]),
            &[&[(P::ATTACK, 1.8), (P::RELEASE, 0.5)], &ends(9.5, -0.5, 1.0, 0.09)],
        ),
        s(
            "Afrobeats, sun and drums",
            &[from(28.0), bell(90.0, 1.4, 0.8), bell(700.0, -1.4, 0.7), bell(4800.0, 1.4, 0.7), high(12_000.0, 1.0)],
            &parts(-26.0, [0.4, 0.3, 0.35, 0.3], [0.0; 4], [0.3, 1.0, 1.15, 1.2]),
            &[&color(TUBE, 7.0, 0.5), &ends(10.5, -0.8, 3.0, 0.16)],
        ),
        s(
            "Ambient, slow and endless",
            &[low(60.0, 1.0), bell(2500.0, -1.5, 0.6), high(11_000.0, 1.6)],
            &lifted(-30.0, [0.2; 4], [0.25, 0.3, 0.3, 0.35], [0.0; 4], [1.0, 1.2, 1.35, 1.5]),
            &[&[(P::ATTACK, 4.0), (P::RELEASE, 6.0)], &ends(5.0, -1.0, 7.0, 1.50)],
        ),
        s(
            "Film score, big and gentle",
            &[low(45.0, 1.6), bell(3000.0, -1.2, 0.7), high(9500.0, 1.0)],
            &parts(-20.0, [0.3, 0.15, 0.15, 0.1], [0.4, 0.0, 0.0, 0.3], [0.9, 1.05, 1.15, 1.25]),
            &[&[(P::ATTACK, 2.5), (P::RELEASE, 3.0)], &ends(3.0, -2.0, 7.0, 0.90)],
        ),
        s(
            "Lo-fi, small and cosy",
            &[from(60.0), bell(280.0, 1.6, 0.6), upto(9000.0)],
            &parts(-30.0, [0.5, 0.5, 0.5, 0.6], [0.0, 0.5, -0.5, -2.0], [0.0, 0.7, 0.8, 0.8]),
            &[&color(IRON, 15.0, 0.8), &ends(11.2, -2.0, 6.0, 0.35)],
        ),
        s(
            "Rock, live in a hall",
            &[from(32.0), bell(95.0, 1.2, 0.9), bell(400.0, -1.6, 0.9), bell(2300.0, 1.4, 0.7)],
            &lifted(-26.0, [0.3, 0.3, 0.3, 0.2], [0.1, 0.2, 0.3, 0.3], [0.0; 4], [0.6, 1.1, 1.25, 1.3]),
            &[&color(TUBE, 9.0, 0.35), &ends(10.2, -0.8, 2.0, 0.20)],
        ),
        s(
            "Funk and soul, seventies",
            &[from(35.0), bell(85.0, 1.5, 0.8), bell(1500.0, 1.0, 0.6), high(9000.0, -1.8)],
            &parts(-26.0, [0.4, 0.35, 0.35, 0.4], [0.0; 4], [0.5, 0.85, 0.9, 0.9]),
            &[&color(IRON, 12.0, 0.6), &ends(10.2, -1.0, 6.0, 0.28)],
        ),
        s(
            "Techno, black and endless",
            &[from(30.0), bell(52.0, 2.0, 1.2), bell(280.0, -2.4, 0.8), high(7000.0, 1.0)],
            &lifted(-28.0, [0.6, 0.5, 0.4, 0.4], [0.1, 0.3, 0.3, 0.2], [0.3, 0.0, 0.0, 0.0], [0.0, 0.8, 1.2, 1.35]),
            &[&color(DIODE, 10.0, 0.4), &ends(14.0, -0.3, 5.0, 0.12)],
        ),
    ]
}

/// Whole groups of tracks, before they reach the master.
fn groups() -> Vec<Preset> {
    let s = |name: &str, tones: &[Tone], p: &[Part], more: &[&[(P, f32)]]| sound("Groups", name, tones, p, &more.concat());
    vec![
        s(
            "Drums, finished",
            &[from(35.0), bell(75.0, 2.0, 1.0), bell(380.0, -3.0, 0.9), high(7500.0, 2.2)],
            &parts(-22.0, [0.4, 0.35, 0.35, 0.3], [0.0; 4], [0.0, 1.0, 1.15, 1.2]),
            &[&[(P::ATTACK, 2.0), (P::RELEASE, 0.6)], &color(IRON, 8.0, 0.4), &ends(4.0, -1.0, 1.0, 0.08)],
        ),
        s(
            "Breakbeat, from the crate",
            &[from(55.0), bell(160.0, 2.0, 0.8), bell(2200.0, 1.8, 0.7), upto(11_000.0)],
            &lifted(-28.0, [0.6, 0.6, 0.6, 0.5], [0.3; 4], [0.0; 4], [0.0, 0.7, 0.8, 0.8]),
            &[&[(P::ATTACK, 0.4), (P::RELEASE, 0.4)], &color(DIODE, 14.0, 0.7), &ends(7.5, -1.0, 4.0, 0.06)],
        ),
        s(
            "Basses, one firm floor",
            &[from(24.0), bell(210.0, -2.0, 0.9), bell(900.0, 2.5, 0.8), upto(9000.0)],
            &parts(-28.0, [0.75, 0.6, 0.5, 0.3], [0.0, 0.0, 0.5, 0.0], [0.0, 0.5, 1.0, 1.0]),
            &[&[(P::X1, 100.0), (P::X2, 600.0), (P::ATTACK, 1.5)], &color(DIODE, 9.0, 0.5), &ends(7.5, -1.0, 6.0, 0.30)],
        ),
        s(
            "Rap and ad-libs, finished",
            &[from(85.0), bell(320.0, -3.0, 0.9), bell(3800.0, 2.4, 0.8), high(11_000.0, 1.8)],
            &parts(-28.0, [0.6, 0.5, 0.55, 0.6], [0.0, 0.0, 0.5, 0.0], [0.0, 0.9, 1.1, 1.2]),
            &[&[(P::X1, 180.0), (P::X2, 1400.0), (P::ATTACK, 0.5), (P::RELEASE, 0.6)], &color(TUBE, 9.0, 0.4), &ends(6.5, -1.5, 3.0, 0.10)],
        ),
        s(
            "Choir and strings, finished",
            &[from(90.0), bell(480.0, -1.6, 0.8), bell(2700.0, -1.4, 0.8), high(8500.0, 3.0)],
            &parts(-30.0, [0.2, 0.3, 0.35, 0.2], [0.0, 0.0, 0.0, 0.5], [0.8, 1.1, 1.3, 1.45]),
            &[&[(P::ATTACK, 4.0), (P::RELEASE, 4.0)], &ends(5.0, -2.0, 7.0, 0.90)],
        ),
        s(
            "Saxophone and brass, finished",
            &[from(110.0), bell(330.0, 1.2, 0.8), bell(1250.0, -2.0, 1.1), high(8000.0, 1.8)],
            &parts(-28.0, [0.3, 0.4, 0.55, 0.3], [0.0; 4], [0.5, 1.0, 1.05, 1.1]),
            &[&color(TUBE, 11.0, 0.55), &ends(6.5, -1.5, 3.0, 0.22)],
        ),
        s(
            "Guitars, finished",
            &[from(105.0), bell(450.0, -2.2, 0.9), bell(1700.0, 1.6, 0.7), upto(10_500.0)],
            &parts(-28.0, [0.65, 0.35, 0.4, 0.45], [-0.5, 0.0, 0.0, 0.0], [0.6, 1.1, 1.3, 1.3]),
            &[&[(P::X1, 160.0)], &color(TUBE, 8.0, 0.4), &ends(7.0, -1.5, 5.0, 0.12)],
        ),
        s(
            "Keys and pads, behind the voice",
            &[from(150.0), bell(330.0, -2.0, 0.8), bell(2600.0, -3.0, 0.6), high(9000.0, 1.4)],
            &parts(-30.0, [0.3, 0.35, 0.45, 0.2], [0.0; 4], [0.5, 1.15, 1.4, 1.5]),
            &[&[(P::ATTACK, 2.0), (P::RELEASE, 2.0)], &ends(4.0, -2.0, 7.0, 0.60)],
        ),
    ]
}

fn repairs() -> Vec<Preset> {
    let s = |name: &str, tones: &[Tone], p: &[Part], more: &[&[(P, f32)]]| sound("Repairs", name, tones, p, &more.concat());
    let still = |k: usize, how: f32, gain: f32| -> [Part; 4] {
        let mut all = [STILL; 4];
        all[k] = [-24.0 - [0.0, 3.0, 9.0, 16.0][k], how, -70.0, 0.0, gain, 1.0];
        all
    };
    vec![
        s(
            "Boom of the 808 goes in",
            &[bell(105.0, -1.5, 1.0)],
            &still(0, 0.75, 0.0),
            &[&[(P::X1, 130.0), (P::ATTACK, 1.5), (P::RELEASE, 1.5)]],
        ),
        s("Harsh hats, only when loud", &[], &still(3, 0.8, -1.0), &[&[(P::X3, 6500.0), (P::ATTACK, 0.2), (P::RELEASE, 0.4)]]),
        s(
            "Voices poke out less",
            &[bell(2800.0, -1.0, 0.8)],
            &still(2, 0.7, 0.0),
            &[&[(P::X2, 1500.0), (P::X3, 5000.0), (P::ATTACK, 0.5)]],
        ),
        s("Box in the middle", &[bell(480.0, -2.8, 1.1), bell(1000.0, -0.8, 1.0)], &[STILL; 4], &[]),
        s(
            "Cold recording gets warm",
            &[low(180.0, 2.2), bell(3600.0, -1.6, 0.7), high(10_000.0, -0.8)],
            &[STILL; 4],
            &[&color(TUBE, 14.0, 0.7)],
        ),
        s("Shiny again", &[bell(6000.0, 1.0, 0.7), high(12_000.0, 3.0)], &[STILL; 4], &[&color(SHINE, 10.0, 0.45)]),
    ]
}

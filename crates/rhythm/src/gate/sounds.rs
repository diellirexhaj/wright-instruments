//! The built-in sounds of Gatewright.

use super::P::{self, *};
use super::chord::KINDS;
use super::face::rhythm;
use super::{CHORDS, LENGTH, LEVELS, SHAPE, STEPS};
use crate::curve;
use crate::time::length;
use wright_core::Preset;

const fn l(name: &str) -> f32 {
    length(name) as f32
}

fn kind(name: &str) -> f32 {
    KINDS.iter().position(|k| *k == name).unwrap_or(0) as f32
}

/// A gate: threshold, closes below, ratio, range, knee, attack, hold, release.
fn gate(bank: &str, name: &str, v: [f32; 8], set: &[(P, f32)]) -> Preset {
    let all: Vec<_> = [THR, HYST, RATIO, RANGE, KNEE, ATTACK, HOLD, RELEASE].into_iter().zip(v).chain(set.iter().copied()).collect();
    Preset::new(bank, name).with(&all)
}

/// Strokes with brightness and loudness from and to.
fn drum(name: &str, area: [f32; 4], v: [f32; 8], set: &[(P, f32)]) -> Preset {
    let mut all = vec![(D_ON, 1.0), (D_LEFT, area[0]), (D_RIGHT, area[1]), (D_LOW, area[2]), (D_HIGH, area[3])];
    all.extend_from_slice(set);
    gate("Drums", name, v, &all)
}

fn steps(bank: &str, name: &str, row: &str, len: f32, set: &[(P, f32)]) -> Preset {
    let (levels, lengths) = rhythm(row, len);
    let mut all = vec![(G_ON, 0.0), (S_ON, 1.0), (S_COUNT, row.len().min(STEPS) as f32)];
    all.extend_from_slice(set);
    Preset::new(bank, name).with(&all).array(LEVELS, levels).array(LENGTH, lengths)
}

/// Semitones of the chord for each quarter of the steps.
fn moves(p: Preset, n: usize, up: &[f32]) -> Preset {
    p.array(CHORDS, (0..STEPS).map(|k| up[(k % n) * up.len() / n]).collect())
}

fn trem(name: &str, shape: &str, set: &[(P, f32)]) -> Preset {
    let mut all = vec![(G_ON, 0.0), (T_ON, 1.0)];
    all.extend_from_slice(set);
    Preset::new("Tremolo", name).with(&all).array(SHAPE, curve::table(shape))
}

pub fn all() -> Vec<Preset> {
    let c = "Clean up";
    let k = "Make room";
    let s = "Steps";
    let h = "Chords";
    let n = "Noise";
    let side = (KEY_FROM, 1.0);
    vec![
        gate(c, "Closed between the notes", [-40.0, 5.0, 100.0, 60.0, 0.0, 0.001, 0.05, 0.15], &[]),
        gate(
            c,
            "Voice, hardly noticed",
            [-38.0, 6.0, 2.0, 14.0, 10.0, 0.003, 0.12, 0.35],
            &[(AHEAD, 0.005), (KEY_LOW, 120.0), (KEY_HIGH, 7000.0)],
        ),
        gate(c, "Voice, no breaths", [-32.0, 5.0, 3.5, 22.0, 6.0, 0.002, 0.08, 0.18], &[(AHEAD, 0.008), (KEY_HIGH, 3500.0)]),
        gate(c, "Loud guitar, silent stops", [-36.0, 8.0, 100.0, 80.0, 0.0, 0.0005, 0.03, 0.07], &[(AHEAD, 0.004), (KEY_LOW, 90.0)]),
        gate(c, "Clean guitar, long tail", [-46.0, 6.0, 2.5, 30.0, 12.0, 0.002, 0.2, 1.2], &[]),
        gate(c, "Less room around it", [-26.0, 3.0, 1.6, 12.0, 14.0, 0.002, 0.02, 0.22], &[]),
        gate(c, "Room only behind the voice", [-34.0, 5.0, 3.0, 18.0, 8.0, 0.004, 0.08, 0.3], &[(PART, 2.0), (AHEAD, 0.004)]),
        gate(c, "Cut the tail of the room", [-24.0, 6.0, 100.0, 40.0, 0.0, 0.0005, 0.06, 0.04], &[(AHEAD, 0.003)]),
        drum("Only the kick", [0.0, 0.32, 0.3, 1.0], [-40.0, 10.0, 100.0, 70.0, 0.0, 0.0005, 0.09, 0.1], &[]),
        drum("Only the snare", [0.32, 0.66, 0.3, 1.0], [-40.0, 10.0, 100.0, 70.0, 0.0, 0.0005, 0.1, 0.14], &[]),
        drum("Only the hats", [0.66, 1.0, 0.1, 1.0], [-50.0, 10.0, 100.0, 70.0, 0.0, 0.0003, 0.04, 0.06], &[]),
        drum("Everything but the kick", [0.32, 1.0, 0.1, 1.0], [-46.0, 10.0, 100.0, 60.0, 0.0, 0.0005, 0.08, 0.1], &[]),
        drum("Strong strokes only", [0.0, 1.0, 0.78, 1.0], [-34.0, 10.0, 100.0, 60.0, 0.0, 0.0005, 0.1, 0.16], &[]),
        drum("Soft strokes further back", [0.0, 1.0, 0.72, 1.0], [-40.0, 10.0, 100.0, 9.0, 0.0, 0.001, 0.12, 0.2], &[]),
        gate("Drums", "Short and dry", [-28.0, 4.0, 100.0, 50.0, 0.0, 0.0002, 0.07, 0.03], &[(AHEAD, 0.002)]),
        gate(
            "Drums",
            "More stroke, less body",
            [-16.0, 0.0, 1.7, 7.0, 6.0, 0.0008, 0.0, 0.07],
            &[(MODE, 2.0), (AHEAD, 0.002), (LEVEL, -5.0)],
        ),
        gate(
            k,
            "Under the kick",
            [-30.0, 6.0, 100.0, 9.0, 0.0, 0.001, 0.03, 0.18],
            &[(MODE, 1.0), side, (AHEAD, 0.004), (KEY_HIGH, 160.0)],
        ),
        gate(
            k,
            "Under the voice",
            [-34.0, 6.0, 2.0, 6.0, 12.0, 0.03, 0.25, 0.6],
            &[(MODE, 1.0), side, (KEY_LOW, 200.0), (KEY_HIGH, 5000.0)],
        ),
        gate(k, "Somebody speaks", [-38.0, 8.0, 100.0, 16.0, 0.0, 0.08, 0.7, 1.4], &[(MODE, 1.0), side, (AHEAD, 0.01)]),
        gate(k, "Soft hands on loud notes", [-20.0, 2.0, 1.6, 8.0, 10.0, 0.012, 0.0, 0.2], &[(MODE, 1.0), (LEVEL, 4.0)]),
        gate(k, "Opens with the other track", [-34.0, 6.0, 100.0, 60.0, 0.0, 0.002, 0.05, 0.12], &[side]),
        gate(k, "Played by keys", [-60.0, 0.0, 100.0, 70.0, 0.0, 0.004, 0.0, 0.16], &[(BY, 1.0)]),
        steps(s, "Sixteenths", "9999999999999999", 0.5, &[]),
        steps(s, "Off the beat", ".9.9.9.9.9.9.9.9", 0.7, &[(S_UNIT, l("1/8"))]),
        steps(s, "Hall at four in the morning", "9.99.99.9.99.99.", 0.6, &[(S_SOFT, 0.006)]),
        steps(s, "Long and short", "9--9--9-9--9--9-", 0.6, &[]),
        steps(s, "Left, right, left", "9797979797979797", 0.62, &[(S_SIDES, 0.85), (S_SOFT, 0.01), (LEVEL, 2.0)]),
        steps(s, "Falling stairs", "9531953195319531", 0.8, &[]),
        steps(s, "Rising stairs", "1359135913591359", 0.8, &[(S_SOFT, 0.012)]),
        steps(s, "Gallop", "9.7.99.7.99.7.99", 0.55, &[(S_SWING, 0.35)]),
        steps(s, "Triplet hands", "957957957957", 0.6, &[(S_UNIT, l("1/8 T"))]),
        steps(s, "Breathing, two bars", "9-------1-------", 1.0, &[(S_UNIT, l("1/8")), (S_SOFT, 0.06), (S_DEPTH, 0.8)]),
        steps(s, "Morse", "9.9.9.9--.9--.9--.9.9.9.........", 0.8, &[(S_SOFT, 0.002)]),
        steps(s, "Thirty-seconds", "95759575957595739575957595759999", 0.5, &[(S_UNIT, l("1/32")), (S_SOFT, 0.003), (LEVEL, 1.0)]),
        moves(
            steps(
                h,
                "Strings behind the bars",
                "9.99.99.9.99.99.",
                0.4,
                &[(C_ON, 1.0), (C_ROOT, 45.0), (C_RING, 1.4), (C_MIX, 0.7), (LEVEL, -5.0)],
            ),
            16,
            &[0.0],
        ),
        moves(
            steps(
                h,
                "Four chords, one drum loop",
                "9..9..9.9..9..9.",
                0.4,
                &[(C_ON, 1.0), (C_ROOT, 45.0), (C_KIND, kind("Fifths")), (C_RING, 1.0), (C_MIX, 0.8), (S_UNIT, l("1/8")), (LEVEL, -8.0)],
            ),
            16,
            &[0.0, -4.0, 3.0, -2.0],
        ),
        moves(
            steps(
                h,
                "Major bells",
                "9...7.9...7.9.7.",
                0.3,
                &[(C_ON, 1.0), (C_KIND, kind("Major 7")), (C_ROOT, 60.0), (C_RING, 3.0), (C_TONE, 0.85), (C_MIX, 0.65), (LEVEL, 6.0)],
            ),
            16,
            &[0.0, 5.0],
        ),
        moves(
            steps(
                h,
                "Dusty octaves",
                "9999999999999999",
                0.3,
                &[(C_ON, 1.0), (C_KIND, kind("Octaves")), (C_ROOT, 36.0), (C_RING, 0.35), (C_TONE, 0.3), (C_MIX, 0.75), (LEVEL, -5.0)],
            ),
            16,
            &[0.0, 0.0, 3.0, -2.0],
        ),
        Preset::new(h, "Held keys sing").with(&[
            (G_ON, 0.0),
            (C_ON, 1.0),
            (C_KIND, kind("Held keys")),
            (C_ROOT, 48.0),
            (C_RING, 2.0),
            (C_MIX, 0.7),
            (LEVEL, -8.0),
        ]),
        Preset::new(h, "Harp in the next room").with(&[
            (THR, -26.0),
            (RELEASE, 0.05),
            (C_ON, 1.0),
            (C_KIND, kind("Minor 9")),
            (C_ROOT, 57.0),
            (C_RING, 5.0),
            (C_TONE, 0.5),
            (C_MIX, 0.55),
            (LEVEL, -5.0),
        ]),
        trem("Old amplifier", "Sine", &[(T_HZ, 5.2), (T_DEPTH, 0.55)]),
        trem("Brown amplifier, two bands", "Sine", &[(T_KIND, 2.0), (T_HZ, 4.4), (T_DEPTH, 0.85), (T_SPLIT, 640.0), (LEVEL, 1.5)]),
        trem("From side to side", "Sine", &[(T_KIND, 1.0), (T_HZ, 1.6), (T_DEPTH, 0.85)]),
        trem("Electric piano, wide", "Triangle", &[(T_KIND, 1.0), (T_HZ, 5.6), (T_DEPTH, 0.6), (T_ROUND, 0.012)]),
        trem("Eighths, on and off", "Half", &[(T_LEN, l("1/8")), (T_DEPTH, 1.0), (T_ROUND, 0.004)]),
        trem("Dotted, three against four", "Tilted", &[(T_LEN, l("1/8 dot")), (T_DEPTH, 0.8)]),
        trem("Harder is faster", "Sine", &[(T_HZ, 3.0), (T_DEPTH, 0.6), (T_SPEED, 0.8)]),
        trem("Harder is deeper", "Sine", &[(T_HZ, 6.0), (T_DEPTH, 0.1), (T_LEVEL, 0.8)]),
        trem("Shiver", "Triangle", &[(T_HZ, 17.0), (T_DEPTH, 0.6), (T_APART, 1.0)]),
        trem("One slow wave a bar", "Sine", &[(T_LEN, l("1 bar")), (T_DEPTH, 0.75), (T_APART, 0.35)]),
        Preset::new(n, "Fan in the corner").with(&[(G_ON, 0.0), (N_ON, 1.0), (N_AMOUNT, 14.0)]),
        Preset::new(n, "Old tape").with(&[(G_ON, 0.0), (N_ON, 1.0), (N_AMOUNT, 10.0), (N_OVER, 3.0), (N_SOFT, 0.8)]),
        Preset::new(n, "Bad cable, 50 Hz").with(&[(G_ON, 0.0), (N_ON, 1.0), (N_AMOUNT, 6.0), (HUM, 1.0), (HUM_N, 12.0)]),
        Preset::new(n, "Bad cable, 60 Hz").with(&[(G_ON, 0.0), (N_ON, 1.0), (N_AMOUNT, 6.0), (HUM, 2.0), (HUM_N, 12.0)]),
        Preset::new(n, "Interview in a kitchen").with(&[
            (N_ON, 1.0),
            (N_AMOUNT, 18.0),
            (N_OVER, 3.0),
            (THR, -40.0),
            (RATIO, 2.0),
            (RANGE, 12.0),
            (KNEE, 10.0),
            (ATTACK, 0.004),
            (HOLD, 0.15),
            (RELEASE, 0.4),
            (AHEAD, 0.006),
            (KEY_LOW, 120.0),
        ]),
        Preset::new(n, "As quiet as it gets").with(&[
            (N_ON, 1.0),
            (N_AMOUNT, 32.0),
            (N_OVER, 5.0),
            (N_SOFT, 0.7),
            (THR, -48.0),
            (RANGE, 80.0),
            (HOLD, 0.1),
            (RELEASE, 0.3),
            (AHEAD, 0.006),
        ]),
        // Clean up.
        gate(
            c,
            "Two people in one room",
            [-36.0, 8.0, 4.0, 26.0, 8.0, 0.004, 0.25, 0.5],
            &[(AHEAD, 0.008), (KEY_LOW, 180.0), (KEY_HIGH, 5000.0)],
        ),
        gate(
            c,
            "Rap, dead quiet between the lines",
            [-30.0, 6.0, 100.0, 70.0, 0.0, 0.0008, 0.1, 0.09],
            &[(AHEAD, 0.006), (KEY_LOW, 150.0)],
        ),
        gate(c, "Bass without string noise", [-28.0, 7.0, 6.0, 34.0, 4.0, 0.003, 0.05, 0.1], &[(KEY_HIGH, 400.0), (AHEAD, 0.004)]),
        gate(c, "Sample without its room", [-20.0, 4.0, 3.0, 28.0, 6.0, 0.0005, 0.03, 0.09], &[(PART, 2.0), (AHEAD, 0.003), (LEVEL, 1.0)]),
        gate(c, "Piano pedal, let go", [-30.0, 3.0, 2.2, 24.0, 16.0, 0.001, 0.0, 0.05], &[(LEVEL, 1.5)]),
        // Drums.
        drum("Kick, cut short", [0.0, 0.35, 0.3, 1.0], [-30.0, 6.0, 100.0, 80.0, 0.0, 0.0002, 0.03, 0.02], &[(LEVEL, 2.0)]),
        drum("Snare slams a door", [0.3, 0.75, 0.4, 1.0], [-36.0, 10.0, 100.0, 24.0, 0.0, 0.0002, 0.16, 0.012], &[(LEVEL, 1.0)]),
        drum("Loud strokes further back", [0.0, 1.0, 0.0, 0.6], [-60.0, 10.0, 100.0, 12.0, 0.0, 0.001, 0.08, 0.15], &[(LEVEL, 5.0)]),
        gate("Drums", "Break, tight as a machine", [-22.0, 3.0, 100.0, 34.0, 0.0, 0.0001, 0.045, 0.06], &[(AHEAD, 0.001), (LEVEL, 1.5)]),
        gate("Drums", "Room swells after the stroke", [-22.0, 4.0, 100.0, 12.0, 6.0, 0.0005, 0.02, 0.25], &[(MODE, 1.0), (LEVEL, 5.0)]),
        // Make room.
        gate(
            k,
            "House bass, kick in the second input",
            [-34.0, 4.0, 100.0, 18.0, 0.0, 0.0005, 0.06, 0.14],
            &[(MODE, 1.0), side, (AHEAD, 0.005), (KEY_HIGH, 120.0)],
        ),
        gate(k, "Beat under the rap", [-38.0, 8.0, 3.0, 4.5, 14.0, 0.05, 0.4, 0.9], &[(MODE, 1.0), side, (KEY_LOW, 250.0)]),
        gate(k, "Pad breathes out on loud chords", [-26.0, 4.0, 2.0, 14.0, 8.0, 0.09, 0.05, 0.6], &[(MODE, 1.0), (LEVEL, 4.0)]),
        // Steps.
        steps(s, "Three three two", "9--9--9-", 0.75, &[(S_SOFT, 0.003)]),
        steps(s, "Shaker hand, soft", "9468946894689468", 0.85, &[(S_SOFT, 0.014), (S_SWING, 0.25)]),
        steps(s, "Garage, second step late", "9.9..9.9.9..9.99", 0.55, &[(S_SWING, 0.65)]),
        steps(s, "Drill roll in triplets", "9.....9.....9..9..959595", 0.6, &[(S_UNIT, l("1/16 T")), (S_SOFT, 0.002), (LEVEL, 2.0)]),
        steps(s, "Stutter before the one", "9-----------9999", 0.5, &[(S_SOFT, 0.0015)]),
        steps(s, "Tide in four bars", "3-------9-------5-------7-------", 1.0, &[(S_UNIT, l("1/8")), (S_SOFT, 0.06), (S_SIDES, 0.4)]),
        steps(s, "Pad fades into every half", "1357999913579999", 1.0, &[(S_SOFT, 0.03)]),
        steps(
            s,
            "Ears take turns in eighths",
            "9999999999999999",
            0.9,
            &[(S_UNIT, l("1/8")), (S_SIDES, 1.0), (S_SOFT, 0.008), (LEVEL, 2.0)],
        ),
        steps(s, "Bass line full of holes", "9.9-..9..99-.9..", 0.7, &[(S_SOFT, 0.004)]),
        // Chords.
        moves(
            steps(
                h,
                "Stabs on the offbeat",
                "..9...9...9...9.",
                0.7,
                &[(C_ON, 1.0), (C_KIND, kind("Minor 7")), (C_ROOT, 52.0), (C_RING, 0.5), (C_TONE, 0.75), (C_MIX, 0.75), (LEVEL, 2.0)],
            ),
            16,
            &[0.0, 0.0, -2.0, 3.0],
        ),
        moves(
            steps(
                h,
                "Low octave on every stroke",
                "9...9..9..9.9...",
                0.6,
                &[(C_ON, 1.0), (C_KIND, kind("Octaves")), (C_ROOT, 33.0), (C_RING, 0.25), (C_TONE, 0.15), (C_MIX, 0.6), (LEVEL, -6.0)],
            ),
            16,
            &[0.0, -4.0],
        ),
        moves(
            steps(
                h,
                "Hanging fourths over a break",
                "9-----9-----9---",
                0.9,
                &[(C_ON, 1.0), (C_KIND, kind("Suspended")), (C_ROOT, 57.0), (C_RING, 4.0), (C_TONE, 0.4), (C_MIX, 0.6), (LEVEL, -2.0)],
            ),
            16,
            &[0.0, 0.0, 5.0, -2.0],
        ),
        moves(
            steps(
                h,
                "Glass bells in sixteenths",
                "95.7.9.59.7.5.97",
                0.3,
                &[(C_ON, 1.0), (C_KIND, kind("Major 7")), (C_ROOT, 72.0), (C_RING, 0.7), (C_TONE, 1.0), (C_MIX, 0.7), (LEVEL, 5.0)],
            ),
            16,
            &[0.0, -3.0],
        ),
        // Tremolo.
        trem("Eighths, round", "Sine", &[(T_LEN, l("1/8")), (T_DEPTH, 0.75), (T_ROUND, 0.008)]),
        trem("Side to side in quarters", "Triangle", &[(T_KIND, 1.0), (T_LEN, l("1/2")), (T_DEPTH, 0.95)]),
        trem(
            "Lows and highs change places",
            "Half",
            &[(T_KIND, 2.0), (T_LEN, l("1/4")), (T_DEPTH, 0.9), (T_SPLIT, 500.0), (T_ROUND, 0.006)],
        ),
        trem("Triplets, one ear behind", "Humps", &[(T_LEN, l("1/8 T")), (T_DEPTH, 0.9), (T_APART, 0.5)]),
        trem("Louder means faster", "Sine", &[(T_HZ, 2.2), (T_DEPTH, 0.8), (T_SPEED, 0.9)]),
        // Noise.
        Preset::new(n, "Phone recording, cleaned").with(&[
            (N_ON, 1.0),
            (N_AMOUNT, 20.0),
            (N_OVER, 4.0),
            (N_SOFT, 0.35),
            (HUM, 1.0),
            (HUM_N, 12.0),
            (THR, -50.0),
            (RATIO, 2.0),
            (RANGE, 20.0),
            (HOLD, 0.2),
            (RELEASE, 0.5),
        ]),
        Preset::new(n, "Hum out, the rest stays").with(&[(G_ON, 0.0), (N_ON, 0.0), (HUM, 1.0), (HUM_N, 16.0)]),
    ]
}

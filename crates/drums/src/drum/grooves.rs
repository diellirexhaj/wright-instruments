//! Drum parts, written by hand, and the drummer who plays them: with more or fewer notes, on
//! other cymbals, with fills, and never twice exactly the same.

use crate::parts::dice;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::Shared;

const K: u8 = 36;
const S: u8 = 38;
const R: u8 = 40;
const X: u8 = 37;
const H: u8 = 42;
const O: u8 = 46;
const F: u8 = 44;
const D: u8 = 51;
const B: u8 = 53;
const C: u8 = 49;
const N: u8 = 57;
const T1: u8 = 48;
const T2: u8 = 47;
const T3: u8 = 43;
const T4: u8 = 41;
const W: u8 = 56;
const J: u8 = 54;
const L: u8 = 55;
const Z: u8 = 52;
const A: u8 = 39;
const E: u8 = 58;

/// The rows of the player's own groove.
pub const ROWS: [(u8, &str); 16] = [
    (K, "Kick"),
    (S, "Snare"),
    (R, "Rim shot"),
    (X, "Side stick"),
    (H, "Hi-hat"),
    (O, "Open hat"),
    (F, "Pedal"),
    (D, "Ride"),
    (B, "Bell"),
    (C, "Crash 1"),
    (N, "Crash 2"),
    (T1, "Tom 1"),
    (T2, "Tom 2"),
    (T3, "Tom 3"),
    (T4, "Tom 4"),
    (J, "Tambourine"),
];
pub const STEPS: usize = 32;

pub struct Groove {
    pub name: &'static str,
    pub style: &'static str,
    /// Steps in a quarter note, quarters in a bar, bars.
    pub div: usize,
    pub beats: usize,
    pub bars: usize,
    /// How late every second step is, as a share of a step.
    pub swing: f32,
    pub tempo: u32,
    pub rows: &'static [(u8, &'static str)],
}

const fn g(
    style: &'static str,
    name: &'static str,
    div: usize,
    beats: usize,
    bars: usize,
    swing: f32,
    tempo: u32,
    rows: &'static [(u8, &'static str)],
) -> Groove {
    Groove { name, style, div, beats, bars, swing, tempo, rows }
}

/// Digits are how hard a note is played, 9 is hardest; 1 to 3 are ghost notes.
pub const GROOVES: [Groove; 73] = [
    g("Rock", "Straight rock", 4, 4, 1, 0.0, 118, &[(K, "9.......9......."), (S, "....9.......9..."), (H, "8.5.8.5.8.5.8.5.")]),
    g(
        "Rock",
        "Driving eighths",
        4,
        4,
        2,
        0.0,
        132,
        &[
            (K, "9.....7.9.......9.....7.9.7....."),
            (S, "....9.......9.......9.......9..."),
            (H, "9.6.9.6.9.6.9.6.9.6.9.6.9.6.9..."),
            (O, "..............................8."),
        ],
    ),
    g(
        "Rock",
        "Stadium",
        4,
        4,
        2,
        0.0,
        84,
        &[(K, "9.......9.9.....9......79.9....."), (R, "....9.......9.......9.......9..."), (H, "8...7...8...7...8...7...8...7...")],
    ),
    g("Rock", "Garage", 4, 4, 1, 0.0, 144, &[(K, "9...7...9.7....."), (R, "....9.......9..7"), (O, "8.6.8.6.8.6.8.6.")]),
    g(
        "Rock",
        "Slow and heavy",
        4,
        4,
        2,
        0.0,
        72,
        &[(K, "9..7....7.9.....9..7..7.7.9....."), (R, "....9.......9.......9.......9..2"), (H, "8.5.8.5.8.5.8.5.8.5.8.5.8.5.8.5.")],
    ),
    g(
        "Rock",
        "Off-beat cowbell",
        4,
        4,
        1,
        0.0,
        112,
        &[(K, "9.......9.7....."), (S, "....9.......9..."), (W, "8...8...8...8..."), (F, "..5...5...5...5.")],
    ),
    g(
        "Rock",
        "Linear drive",
        4,
        4,
        2,
        0.0,
        104,
        &[(K, "9..7..7...7.....9..7..7...77...."), (S, "....9..2.2..9..2....9..2.2..9..."), (H, "7.5.7.5.7.5.7.5.7.5.7.5.7.5.7...")],
    ),
    g(
        "Rock",
        "Toms all the way",
        4,
        4,
        1,
        0.0,
        126,
        &[(K, "9...9...9...9..."), (S, "....9.......9..."), (T4, "8.5.6.5.8.5.6.5."), (T3, "...4.......4..5.")],
    ),
    g(
        "Rock",
        "Surf",
        4,
        4,
        1,
        0.0,
        160,
        &[(K, "9.......9.7....."), (S, "....9.8.....9..."), (D, "8.6.8.6.8.6.8.6."), (F, "....6.......6...")],
    ),
    g("Rock", "Sixteenth hats", 4, 4, 1, 0.0, 96, &[(K, "9......79......."), (S, "....9.......9..."), (H, "8354835483548354")]),
    g("Pop", "Clean pop", 4, 4, 1, 0.0, 106, &[(K, "9......79......."), (S, "....8.......8..."), (H, "7.4.7.4.7.4.7.4.")]),
    g(
        "Pop",
        "Radio",
        4,
        4,
        2,
        0.0,
        120,
        &[
            (K, "9.....7...9.....9.....7...9..7.."),
            (S, "....8.......8.......8.......8..."),
            (A, "....6.......6.......6.......6..."),
            (H, "7.5.7.5.7.5.7.5.7.5.7.5.7.5.7.5."),
        ],
    ),
    g(
        "Pop",
        "Four on the floor",
        4,
        4,
        1,
        0.0,
        122,
        &[(K, "9...9...9...9..."), (S, "....8.......8..."), (O, "..7...7...7...7."), (H, "6...6...6...6...")],
    ),
    g(
        "Pop",
        "Side stick ballad",
        4,
        4,
        2,
        0.0,
        74,
        &[(K, "9.......7.8.....9......57.8....."), (X, "....8.......8.......8.......8..."), (H, "6.4.6.4.6.4.6.4.6.4.6.4.6.4.6.4.")],
    ),
    g("Pop", "Tambourine sway", 4, 4, 1, 0.0, 100, &[(K, "9.....5.8......."), (S, "....8.......8..."), (J, "7353735373537353")]),
    g(
        "Pop",
        "New wave",
        4,
        4,
        2,
        0.0,
        148,
        &[(K, "9...9...9...9...9...9...9...9..."), (S, "....9.......9.......9.......9.9."), (H, "8686868686868686868686868686868.")],
    ),
    g(
        "Pop",
        "Halftime pop",
        4,
        4,
        2,
        0.0,
        140,
        &[(K, "9.......7..7....9.....7....7...."), (S, "........9...............9......."), (H, "7.4.6.4.7.4.6.4.7.4.6.4.7.4.6.44")],
    ),
    g(
        "Funk",
        "Sixteenth funk",
        4,
        4,
        2,
        0.0,
        100,
        &[(K, "9..7...7..7.....9..7......7..7.."), (S, "....9..3.3..9..3....9..3.3..9..."), (H, "8.6.8.6.8.6.8.6.8.6.8.6.8.6.8.6.")],
    ),
    g(
        "Funk",
        "Broken ghost",
        4,
        4,
        2,
        0.12,
        97,
        &[
            (K, "9.9.......99....9.9.......9..9.."),
            (S, "....9..3.3.39..9....9..3.3..9..3"),
            (H, "8.6.8.6.8.6.8...8.6.8.6.8.6.8.6."),
            (O, "..............7................."),
        ],
    ),
    g("Funk", "On the one", 4, 4, 1, 0.0, 108, &[(K, "9..5..8...5....."), (S, "....9..2.2..9.2."), (H, "9464846484648464")]),
    g("Funk", "Linear funk", 4, 4, 1, 0.0, 94, &[(K, "9..7......7..7.."), (S, "....9..3.3..9..3"), (H, ".77..77.7..7..7.")]),
    g(
        "Funk",
        "Second line",
        4,
        4,
        2,
        0.20,
        96,
        &[(K, "9.....8.....8...9.....8.....8.8."), (S, "7..7..7.7.7..7.77..7..7..77.7777"), (F, "....6.......6.......6.......6...")],
    ),
    g(
        "Funk",
        "Slap and pop",
        4,
        4,
        2,
        0.0,
        112,
        &[
            (K, "9.....7..7......9..7..7..7......"),
            (R, "....9.......9.......9.......9..."),
            (S, ".3......3.3....3.3......3.3...33"),
            (H, "8.8.8.8.8.8.8...8.8.8.8.8.8.8..."),
            (O, "..............8...............8."),
        ],
    ),
    g(
        "Funk",
        "Half-time shuffle",
        3,
        4,
        2,
        0.0,
        88,
        &[(K, "9....7......9.....7.7..."), (S, ".2..2.9..2.2.2..2.9..2.2"), (H, "8.68.68.68.68.68.68.68.6")],
    ),
    g("Soul", "Memphis", 4, 4, 1, 0.0, 104, &[(K, "9.....7.9.7....."), (S, "....9.......9..."), (H, "7...7...7...7...")]),
    g(
        "Soul",
        "Four snares",
        4,
        4,
        1,
        0.0,
        128,
        &[(K, "9.....7.9.....7."), (S, "8...8...8...8..."), (H, "6.4.6.4.6.4.6.4."), (J, "....8.......8...")],
    ),
    g(
        "Soul",
        "Late night",
        4,
        4,
        2,
        0.34,
        86,
        &[(K, "9......7..7.....9.....77..7....."), (S, "....8..2.2..8..2....8..2.2..8..."), (H, "6.4.6.4.6.4.6.4.6.4.6.4.6.4.6.4.")],
    ),
    g(
        "Soul",
        "Behind the beat",
        4,
        4,
        2,
        0.28,
        90,
        &[(K, "9.......7..7....9..7....7..7..7."), (X, "....8.......8.......8.......8..."), (H, "6446644664466446644664466446644.")],
    ),
    g(
        "Dance",
        "Disco",
        4,
        4,
        1,
        0.0,
        120,
        &[(K, "9...9...9...9..."), (S, "....9.......9..."), (H, "85..85..85..85.."), (O, "..8...8...8...8.")],
    ),
    g(
        "Dance",
        "House",
        4,
        4,
        1,
        0.10,
        124,
        &[(K, "9...9...9...9..."), (A, "....8.......8..."), (O, "..8...8...8...8."), (H, "5.355.355.355.35")],
    ),
    g(
        "Dance",
        "Breakbeat",
        4,
        4,
        2,
        0.05,
        136,
        &[(K, "9.9.......9.....9.9.......9....."), (S, "....9..4.4..9..4.4..9..4.4....9."), (D, "8.6.8.6.8.6.8.6.8.6.8.6.8.6.8.6.")],
    ),
    g(
        "Dance",
        "Drum and bass",
        4,
        4,
        2,
        0.0,
        174,
        &[(K, "9.........9.....9.........9....."), (S, "....9..3.3..9..3....9..3.3..9..."), (H, "8.5.8.5.8.5.8.5.8.5.8.5.8.5.8.5.")],
    ),
    g(
        "Dance",
        "Two-step",
        4,
        4,
        2,
        0.25,
        132,
        &[(K, "9.........7.....9......7..7....."), (S, "....9.......9.......9.......9..2"), (H, "..85..85..85..85..85..85..85.585")],
    ),
    g(
        "Hip hop",
        "Boom bap",
        4,
        4,
        2,
        0.30,
        90,
        &[(K, "9.....7.7.9.....9......7.79....."), (S, "....9.......9.......9.......9..3"), (H, "8.6.8.6.8.6.8.6.8.6.8.6.8.6.8.6.")],
    ),
    g(
        "Hip hop",
        "Dusty",
        4,
        4,
        2,
        0.38,
        84,
        &[
            (K, "9..7....9.......9..7....7.7....."),
            (R, "....9.......9.......9.......9..."),
            (H, "7.5.7.5.7.5.7.5.7.5.7.5.7.5.7..."),
            (O, "..............................6."),
        ],
    ),
    g(
        "Hip hop",
        "West side",
        4,
        4,
        1,
        0.12,
        94,
        &[(K, "9..9....7.9....."), (S, "....9.......9..."), (A, "....7.......7..."), (H, "7576757675767576")],
    ),
    g(
        "Hip hop",
        "Rolling hats",
        4,
        4,
        2,
        0.0,
        140,
        &[(K, "9......7..7.....9..7......7....."), (S, "........9...............9......."), (H, "7.5.7.5.7.557.5.7.5.7555.5557575")],
    ),
    g(
        "Hip hop",
        "Off the grid",
        4,
        4,
        2,
        0.44,
        80,
        &[(K, "9......7..7.....9......7.77....."), (S, "....8.......8.......8.......8..3"), (H, "7.6.7.6.7.6.7.6.7.6.7.6.7.6.7.6.")],
    ),
    g("Blues", "Slow twelve-eight", 3, 4, 1, 0.0, 60, &[(K, "9....79....."), (S, "...8.....8.."), (H, "745745745745")]),
    g("Blues", "Shuffle", 3, 4, 1, 0.0, 124, &[(K, "9..7..9..7.."), (S, "...9.....9.."), (H, "8.58.58.58.5")]),
    g("Blues", "Texas shuffle", 3, 4, 1, 0.0, 132, &[(K, "9..7..9..7.."), (S, "4.48.44.48.4"), (D, "8.58.58.58.5"), (F, "...6.....6..")]),
    g(
        "Blues",
        "Rhumba blues",
        4,
        4,
        1,
        0.0,
        110,
        &[(K, "9.....7.9.....7."), (X, "...7..7....7...."), (T1, "............7.7."), (D, "8.6.8.6.8.6.8.6.")],
    ),
    g("Blues", "Train", 4, 4, 1, 0.08, 104, &[(K, "9.......9......."), (S, "3363336333633363"), (F, "..6...6...6...6.")]),
    g("Jazz", "Swing", 3, 4, 1, 0.0, 150, &[(D, "7..8.57..8.5"), (F, "...7.....7.."), (K, "2..2..2..2..")]),
    g(
        "Jazz",
        "Swing with comping",
        3,
        4,
        2,
        0.0,
        168,
        &[
            (D, "7..8.57..8.57..8.57..8.5"),
            (F, "...7.....7.....7.....7.."),
            (K, "3..2..2..2.63..2.52..2.."),
            (S, ".....4.....3.4......4..."),
        ],
    ),
    g("Jazz", "Brushes, slow", 3, 4, 1, 0.0, 72, &[(S, "5.27.25.27.2"), (F, "...6.....6.."), (K, "4.....3.....")]),
    g(
        "Jazz",
        "Waltz",
        3,
        3,
        2,
        0.0,
        144,
        &[(D, "7..6.56..7..6.56.."), (F, "...6..6.....6..6.."), (K, "6........6.....3.."), (S, "........3....4....")],
    ),
    g(
        "Jazz",
        "Bebop",
        3,
        4,
        2,
        0.0,
        230,
        &[
            (D, "7..8.57..8.57..8.57..8.5"),
            (F, "...7.....7.....7.....7.."),
            (S, "..4........5.....4.4...."),
            (K, "........4...........4..."),
        ],
    ),
    g(
        "Latin",
        "Bossa nova",
        4,
        4,
        2,
        0.0,
        128,
        &[(K, "8..58..58..58..58..58..58..58..5"), (X, "7.....7.....7.......7.....7....."), (H, "5.5.5.5.5.5.5.5.5.5.5.5.5.5.5.5.")],
    ),
    g(
        "Latin",
        "Samba",
        4,
        4,
        1,
        0.10,
        104,
        &[(K, "6..58..66..58..6"), (S, "5.35.5.35.5.35.5"), (H, "7466746674667466"), (F, "....6.......6...")],
    ),
    g(
        "Latin",
        "Songo",
        4,
        4,
        1,
        0.0,
        100,
        &[(K, "...8..7....8..7."), (S, "....3.8..3..3..."), (W, "8...8...8...8..."), (T1, ".........6.6....")],
    ),
    g(
        "Latin",
        "Mambo bell",
        4,
        4,
        2,
        0.0,
        104,
        &[
            (K, "......7.......7.......7.......7."),
            (W, "8.7.6.8.7.8.6.8.7.8.6.8.7.8.6.8."),
            (X, "7.....7.....7.......7...7......."),
            (T1, "............6.6.............6.6."),
        ],
    ),
    g(
        "Latin",
        "Cha-cha",
        4,
        4,
        1,
        0.0,
        122,
        &[(K, "7.......7......."), (W, "8...8...8...8..."), (X, "....7.......7..."), (T1, "............6.6.")],
    ),
    g("Latin", "Baion", 4, 4, 1, 0.0, 112, &[(K, "9..8....9..8...."), (S, "..4.7.4...4.7.4."), (H, "7.5.7.5.7.5.7.5.")]),
    g("Latin", "Reggaeton", 4, 4, 1, 0.0, 94, &[(K, "9...9...9...9..."), (S, "...8..8....8..8."), (H, "5.5.5.5.5.5.5.5.")]),
    g("Reggae", "One drop", 4, 4, 1, 0.16, 76, &[(K, "........9......."), (X, "........9......."), (H, "7.5.7.557.5.7.5.")]),
    g("Reggae", "Rockers", 4, 4, 1, 0.12, 78, &[(K, "9...9...9...9..."), (X, "........9......."), (H, "7.5.7.5.7.5.7.55")]),
    g(
        "Reggae",
        "Steppers",
        4,
        4,
        2,
        0.0,
        132,
        &[(K, "9...9...9...9...9...9...9...9..."), (X, "...7..7....7..7....7..7....7..77"), (O, "..7...7...7...7...7...7...7...7.")],
    ),
    g("Reggae", "Ska", 4, 4, 1, 0.0, 150, &[(K, "9.......9......."), (S, "....8.......8..."), (H, "4.8.4.8.4.8.4.8.")]),
    g("Metal", "Double bass", 4, 4, 1, 0.0, 180, &[(K, "9898989898989898"), (R, "....9.......9..."), (D, "9...8...9...8...")]),
    g("Metal", "Gallop", 4, 4, 1, 0.0, 160, &[(K, "9.889.889.889.88"), (R, "....9.......9..."), (C, "9...8...9...8...")]),
    g("Metal", "Blast", 4, 4, 1, 0.0, 200, &[(K, "9.9.9.9.9.9.9.9."), (S, ".8.8.8.8.8.8.8.8"), (D, "9.9.9.9.9.9.9.9.")]),
    g(
        "Metal",
        "Breakdown",
        4,
        4,
        2,
        0.0,
        140,
        &[(K, "9..9..9...9..9..9..9..9...9.9.9."), (R, "........9...............9......."), (Z, "9...9...9...9...9...9...9...9...")],
    ),
    g("Metal", "Thrash", 4, 4, 1, 0.0, 190, &[(K, "9...9...9...9..."), (R, "..9...9...9...9."), (H, "8.8.8.8.8.8.8.8.")]),
    g("Punk", "Fast punk", 4, 4, 1, 0.0, 190, &[(K, "9.....9.9......."), (R, "....9.......9..."), (H, "9.9.9.9.9.9.9.9.")]),
    g("Punk", "Pogo", 4, 4, 1, 0.0, 170, &[(K, "9...9...9...9..."), (S, "..9...9...9...9."), (O, "8...8...8...8...")]),
    g("Country", "Two-beat", 4, 4, 1, 0.0, 112, &[(K, "9.......9......."), (X, "....8.......8..."), (H, "6.4.6.4.6.4.6.4.")]),
    g("Country", "Train beat", 4, 4, 1, 0.0, 108, &[(K, "9.......9......."), (S, "4473447344734473"), (F, "....6.......6...")]),
    g(
        "African",
        "Afrobeat",
        4,
        4,
        2,
        0.08,
        108,
        &[
            (K, "9.....7...8.....9..7..7...8....."),
            (S, "....3..8.3....8.....3..8.3..3.8."),
            (H, "7.557.557.557.557.557.557.557.55"),
            (O, "......6...............6........."),
        ],
    ),
    g("African", "Highlife", 4, 4, 1, 0.0, 116, &[(K, "9...9...9...9..."), (X, "7..7..7...7.7..."), (H, "..7...7...7...7.")]),
    g("Six-eight", "Slow six", 3, 4, 1, 0.0, 66, &[(K, "9.......9..."), (S, "...9.....9.."), (H, "846846846846")]),
    g("Odd", "Five", 4, 5, 1, 0.0, 120, &[(K, "9.....7.....9......."), (S, "....8...8.......8..."), (D, "8.5.8.5.8.5.8.5.8.5.")]),
    g(
        "Odd",
        "Seven",
        4,
        7,
        1,
        0.0,
        138,
        &[(K, "9.......9.......9..7........"), (S, "....9.......9.......9...9..."), (H, "8.5.8.5.8.5.8.5.8.5.8.5.8.5.")],
    ),
];

const LAST: usize = GROOVES.len();

/// All names, with the player's own groove at the end.
pub const NAMES: &[&str] = &{
    let mut out = [""; LAST + 1];
    let mut i = 0;
    while i < LAST {
        out[i] = GROOVES[i].name;
        i += 1;
    }
    out[LAST] = "My own";
    out
};
pub const OWN: usize = LAST;

pub const PARTS: &[&str] =
    &["As written", "Open hats", "Ride", "Ride bell", "Crashes", "Floor tom", "Side stick", "Half time", "Break down", "Build up"];

/// Fills of one bar in sixteenths, or in triplets if they have 12 steps. The groove goes on as
/// long as a fill has only dots.
type Row = (u8, &'static str);
const FILL: [(&str, &[Row]); 20] = [
    ("Varied", &[]),
    ("Down the toms", &[(S, "........9898...."), (T1, "............98.."), (T3, "..............98"), (K, "9.......7...7...")]),
    (
        "All sixteen",
        &[(S, "9798............"), (T1, "....9798........"), (T2, "........9798...."), (T4, "............9799"), (K, "9...9...9...9...")],
    ),
    ("Last beat", &[(S, "............9899")]),
    ("Snare and kick", &[(S, "........9..9..99"), (K, ".........77.77..")]),
    ("Flams", &[(R, "........9...9..."), (T4, "..........9...9."), (K, "........7...7...")]),
    ("Triplets", &[(S, "......9....."), (T1, ".......99..."), (T3, ".........9.."), (T4, "..........99"), (K, "......8..8..")]),
    ("Crescendo", &[(S, "2333444556677899")]),
    ("Herta", &[(S, "........989.989."), (K, "...........8...8")]),
    ("Two toms", &[(T1, "........9.9....."), (T4, "............9.9."), (K, "........9...9...")]),
    ("Six strokes", &[(S, "......955..9"), (T1, ".........9.."), (T3, "..........9."), (K, "......8..8..")]),
    ("Late answer", &[(S, "..........9.9.99"), (T4, "...........9.9.."), (K, "........9.......")]),
    ("Cymbal catches", &[(C, "............9..."), (N, "..............9."), (K, "............9.9."), (S, "........9999....")]),
    ("Soft one", &[(X, "............7.77"), (T4, "..............5.")]),
    (
        "Around twice",
        &[
            (S, "9.......9......."),
            (T1, ".98......98....."),
            (T2, "...9.......9...."),
            (T3, "....98......98.."),
            (T4, "......99......99"),
            (K, "9.......9......."),
        ],
    ),
    ("Kick runs", &[(S, "........9..9..9."), (K, ".........99.99.9")]),
    ("Open hat bark", &[(O, "..............9."), (K, "............7.9."), (S, "............9...")]),
    ("Paradiddle", &[(S, "........9.77.9.."), (T1, ".........9..9..."), (T4, "..............99")]),
    ("One hit", &[(R, "............9..."), (K, "............9...")]),
    ("Breath", &[(K, "............1...")]),
];
pub const FILLS: &[&str] = &{
    let mut out = [""; FILL.len()];
    let mut i = 0;
    while i < FILL.len() {
        out[i] = FILL[i].0;
        i += 1;
    }
    out
};

fn digit(row: &str, step: usize) -> f32 {
    match row.as_bytes().get(step) {
        Some(c @ b'1'..=b'9') => (c - b'0') as f32 / 9.0,
        _ => 0.0,
    }
}

/// How the player wants it.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub groove: usize,
    pub part: usize,
    pub busy: f32,
    pub force: f32,
    pub swing: f32,
    pub loose: f32,
    /// In quarter notes.
    pub lean: f32,
    pub speed: f64,
    pub fill_every: usize,
    pub fill: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Note {
    pub beat: f64,
    pub key: u8,
    pub vel: f32,
}

pub struct Player {
    pub active: bool,
    pub seen: u32,
    own: [f32; ROWS.len() * STEPS],
}

/// The groove as a table with one row for each line of [`ROWS`], for the editor.
pub fn table(groove: usize) -> Vec<f32> {
    let mut out = vec![0.0; ROWS.len() * STEPS];
    if let Some(g) = GROOVES.get(groove) {
        let long = g.div * g.beats * g.bars;
        for (key, row) in g.rows {
            let Some(line) = ROWS.iter().position(|r| r.0 == *key) else { continue };
            for s in 0..STEPS {
                // Triplets land on the nearest sixteenth.
                let from = if g.div == 4 {
                    s % long
                } else {
                    let t = s % (long * 4 / 3);
                    if t % 4 == 1 { usize::MAX } else { (t * 3 + 2) / 4 }
                };
                if from < long {
                    out[line * STEPS + s] = digit(row, from);
                }
            }
        }
    }
    out
}

impl Player {
    pub fn new() -> Self {
        Self { active: false, seen: 0, own: [0.0; ROWS.len() * STEPS] }
    }

    pub fn learn(&mut self, shared: &Shared) {
        let now = shared.changed.load(Relaxed);
        if shared.copy("groove", &mut self.own) {
            self.seen = now;
        }
    }

    fn shape(set: &Set) -> (usize, usize, usize) {
        GROOVES.get(set.groove).map_or((4, 4, 2), |g| (g.div, g.beats, g.bars))
    }

    /// Where in the pattern this beat is, 0 to 1.
    pub fn place(&self, set: &Set, beat: f64) -> f32 {
        let (_, beats, bars) = Self::shape(set);
        ((beat * set.speed) / (beats * bars) as f64).fract() as f32
    }

    /// Puts the notes between two moments into `out` and returns how many there are.
    pub fn play(&self, set: &Set, from: f64, to: f64, jump: bool, tempo: f32, out: &mut [Note]) -> usize {
        let (div, beats, bars) = Self::shape(set);
        let g = GROOVES.get(set.groove);
        let swing = (g.map_or(0.0, |g| g.swing) + set.swing * 0.66).clamp(-0.3, 0.75);
        let per_bar = div * beats;
        let ms = tempo as f64 / 60_000.0;
        let margin = 0.16;
        let first = ((from - margin) * set.speed * div as f64).floor().max(0.0) as u64;
        let last = ((to + margin) * set.speed * div as f64).ceil().max(0.0) as u64;
        let mut count = 0;
        for step in first..=last {
            let bar = step / per_bar as u64;
            let in_bar = (step % per_bar as u64) as usize;
            let late = if div == 4 && in_bar % 2 == 1 { swing as f64 } else { 0.0 };
            let nominal = (step as f64 + late) / div as f64 / set.speed;
            // Is this bar a fill?
            let every = set.fill_every as u64;
            let fills = every > 0 && bar % every == every - 1;
            let after = every > 0 && bar > 0 && bar % every == 0 && in_bar == 0;
            let kind =
                if set.fill == 0 { 1 + (dice(bar as u32, 5, 9) * (FILL.len() - 1) as f32) as usize } else { set.fill }.min(FILL.len() - 1);
            let mut in_fill = false;
            if fills {
                let rows = FILL[kind].1;
                let triplet = rows.iter().any(|r| r.1.len() == 12);
                let spread = if triplet { 12 } else { 16 };
                // A fill is written for four beats; the last beats of the bar get it.
                let start = beats as i64 - 4;
                let place = (in_bar as i64 * spread as i64) as f64 / (div * 4) as f64 - (start * spread as i64) as f64 / 4.0;
                let begins = rows.iter().filter_map(|r| r.1.bytes().position(|b| b != b'.')).min().unwrap_or(spread);
                in_fill = place >= begins as f64;
                // Its own grid can be finer or coarser than the one of the groove.
                let here = place.floor();
                let next = ((in_bar + 1) as i64 * spread as i64) as f64 / (div * 4) as f64 - (start * spread as i64) as f64 / 4.0;
                let mut q = here;
                while q < next {
                    if q >= place - 1e-9 && q >= 0.0 && q < spread as f64 {
                        let shift = (q - place) * (div * 4) as f64 / spread as f64;
                        let at = nominal + shift / div as f64 / set.speed;
                        for (line, (key, row)) in rows.iter().enumerate() {
                            let vel = digit(row, q as usize);
                            if vel > 0.0 && count < out.len() {
                                let d = dice(step as u32, line as u32 + 40, 3) * 2.0 - 1.0;
                                let beat = at + (d * set.loose * 12.0) as f64 * ms + set.lean as f64;
                                if beat >= from && beat < to {
                                    out[count] = Note { beat, key: *key, vel: (vel.powf(1.25) * (0.4 + set.force)).clamp(0.05, 1.0) };
                                    count += 1;
                                }
                            }
                        }
                    }
                    q += 1.0;
                }
            }
            if in_fill {
                continue;
            }
            let mut emit = |key: u8, vel: f32, line: u32| {
                if vel <= 0.0 || count >= out.len() {
                    return;
                }
                let d = |k: u32| dice(step as u32, line, k) + dice(step as u32, line, k + 50) - 1.0;
                let wide = if key == H || key == D { 0.6 } else { 1.0 };
                let mut beat = nominal + (d(1) * set.loose * 16.0 * wide) as f64 * ms + set.lean as f64;
                if jump && beat < from && nominal >= from - 1e-6 {
                    beat = from;
                }
                if beat >= from && beat < to {
                    let hard = (0.35 + set.force) * (1.0 + 0.22 * set.loose * d(2));
                    out[count] = Note { beat, key, vel: (vel.powf(1.25) * hard).clamp(0.03, 1.0) };
                    count += 1;
                }
            };
            if after {
                emit(if bar / every % 2 == 0 { C } else { N }, 0.9, 90);
            }
            let in_pattern = (bar % bars as u64) as usize * per_bar + in_bar;
            let on_beat = in_bar % div == 0;
            let eighth = div == 4 && in_bar % 2 == 0;
            let part = set.part;
            if part == 9 {
                // Four bars that grow towards the next part.
                let t = ((bar % 4) as f32 + in_bar as f32 / per_bar as f32) / 4.0;
                if on_beat {
                    emit(K, 0.8, 0);
                }
                let dense = if t < 0.5 { eighth || div == 3 } else { true };
                if dense {
                    emit(if t > 0.92 { R } else { S }, 0.15 + 0.85 * t * t, 1);
                }
                continue;
            }
            let halved = part == 7;
            for line in 0..ROWS.len().max(g.map_or(0, |g| g.rows.len())) {
                let (key, mut vel) = match g {
                    Some(g) => {
                        let Some((key, row)) = g.rows.get(line) else { break };
                        let drum = matches!(*key, K | S | R | X | A);
                        let at = if halved && drum {
                            if in_pattern % 2 == 1 { usize::MAX } else { (bar as usize % (2 * bars) * per_bar + in_bar) / 2 }
                        } else {
                            in_pattern
                        };
                        (*key, digit(row, at))
                    }
                    None => (ROWS[line].0, self.own[line * STEPS + in_pattern % STEPS]),
                };
                if vel <= 0.0 {
                    continue;
                }
                let time = matches!(key, H | O | D | B);
                // With less to do, quiet notes and those between the eighths go first.
                if set.busy < 0.5 && !on_beat {
                    let light = (1.0 - vel) + if eighth { 0.0 } else { 0.25 };
                    if light * (1.0 - 2.0 * set.busy) > 0.25 + 0.35 * dice(in_pattern as u32, line as u32, 6) {
                        continue;
                    }
                }
                let mut key = key;
                match part {
                    1 if key == H && (eighth || on_beat) => key = O,
                    2 if key == H || key == O => key = D,
                    3 if key == H || key == O || key == D => key = if on_beat { B } else { D },
                    4 if time => {
                        if !on_beat {
                            continue;
                        }
                        key = if in_bar / div % 2 == 0 { C } else { N };
                        vel *= 0.8;
                    }
                    5 if key == H || key == O || key == D => {
                        key = if in_bar % (2 * div) == 0 { T4 } else { T3 };
                        vel *= 0.85;
                    }
                    6 if key == S || key == R => {
                        if vel < 0.45 {
                            continue;
                        }
                        key = X;
                    }
                    8 => {
                        if time {
                            key = F;
                            if !on_beat {
                                continue;
                            }
                        } else if key != K {
                            continue;
                        }
                    }
                    _ => {}
                }
                emit(key, vel, line as u32);
            }
            // More notes than written.
            if set.busy > 0.5 && part != 8 {
                let more = (set.busy - 0.5) * 2.0;
                let d = |k: u32| dice(in_pattern as u32 + 64 * (bar % 4) as u32, k, 13);
                let has = |keys: &[u8]| match g {
                    Some(g) => g.rows.iter().any(|(k, row)| keys.contains(k) && digit(row, in_pattern) > 0.0),
                    None => ROWS.iter().enumerate().any(|(l, r)| keys.contains(&r.0) && self.own[l * STEPS + in_pattern % STEPS] > 0.0),
                };
                if !on_beat && !has(&[S, R, X]) && d(1) < 0.42 * more {
                    emit(S, 0.20 + 0.14 * d(2), 60);
                }
                if !on_beat && !has(&[K, S, R]) && d(3) < 0.20 * more {
                    emit(K, 0.62, 61);
                }
                if !on_beat && !eighth && div == 4 && !has(&[H, O]) && has_time(g) && d(4) < 0.55 * more {
                    emit(
                        match part {
                            2 | 3 => D,
                            _ => H,
                        },
                        0.35,
                        62,
                    );
                }
                if part == 1 && in_bar == per_bar - 1 && d(5) < more * 0.4 {
                    emit(E, 0.6, 63);
                }
            }
            if !on_beat && part == 4 && set.busy > 0.8 && dice(step as u32, 3, 3) > 0.96 {
                emit(L, 0.6, 64);
            }
        }
        count
    }
}

fn has_time(g: Option<&Groove>) -> bool {
    g.is_none_or(|g| g.rows.iter().any(|r| matches!(r.0, H | O)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_groove_is_as_long_as_it_says() {
        for g in &GROOVES {
            for (key, row) in g.rows {
                assert_eq!(row.len(), g.div * g.beats * g.bars, "{} {key}", g.name);
            }
        }
        for (name, rows) in FILL {
            for (_, row) in rows {
                assert!(matches!(row.len(), 12 | 16), "{name}");
            }
        }
        for (i, n) in NAMES.iter().enumerate() {
            assert!(!NAMES[..i].contains(n), "{n} is there twice");
        }
    }
}

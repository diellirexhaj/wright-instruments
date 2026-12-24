//! The patterns that come with the kits. Every beat has a part A and changes that make part B.

use super::steps::{ACCENTS, LANE_LEN, LANE_SPEED, LEN, SIZE, STEPS, melody, write};

/// Pads by what they usually hold.
pub const KICK: usize = 0;
pub const RIM: usize = 1;
pub const SNARE: usize = 2;
pub const CLAP: usize = 3;
pub const SNARE2: usize = 4;
pub const LOW: usize = 5;
pub const HAT: usize = 6;
pub const BLIP: usize = 7;
pub const SHAKE: usize = 8;
pub const MID: usize = 9;
pub const OPEN: usize = 10;
pub const BASS: usize = 11;
pub const HIGH: usize = 12;
pub const CRASH: usize = 13;
pub const BELL: usize = 14;
pub const RIDE: usize = 15;

type Lanes = &'static [(usize, &'static str)];

pub struct Beat {
    pub name: &'static str,
    pub steps: usize,
    a: Lanes,
    /// Lanes that are different in part B.
    b: Lanes,
    /// Pitches of the bass and of the blip, one for each of their steps.
    bass: &'static [i8],
    blip: &'static [i8],
    /// Lanes with a length of their own, and their speed.
    own: &'static [(usize, usize, usize)],
}

const fn beat(
    name: &'static str,
    steps: usize,
    a: Lanes,
    b: Lanes,
    bass: &'static [i8],
    blip: &'static [i8],
    own: &'static [(usize, usize, usize)],
) -> Beat {
    Beat { name, steps, a, b, bass, blip, own }
}

pub const BEATS: &[Beat] = &[
    beat(
        "first",
        16,
        &[
            (KICK, "X...x...X...x..."),
            (CLAP, "....x.......x..."),
            (HAT, "o-o-o-o-o-o-o-oo"),
            (OPEN, "..o...o...o...o."),
            (BASS, "..x..x....x..x.."),
        ],
        &[(KICK, "X...x...X...x.x."), (HIGH, "..........o..o.."), (MID, "..............oo")],
        &[0, 0, 3, -2],
        &[],
        &[],
    ),
    beat(
        "deep house",
        32,
        &[
            (KICK, "x...x...x...x...x...x...x...x..."),
            (CLAP, "....x.......x.......x.......x..-"),
            (HAT, "-.o--.o--.o--.o--.o--.o--.o--.oo"),
            (SHAKE, "o-o-o-o-o-o-o-o-o-o-o-o-o-o-o-o-"),
            (RIM, "...o..o....o..........o....o..o."),
            (BASS, "x..x..x...x..x..x..x..x.....x.x."),
            (BLIP, "......x........................."),
        ],
        &[(OPEN, "..o...o...o...o...o...o...o...o."), (RIDE, "o...o...o...o...o...o...o...o...")],
        &[0, 0, 7, 0, 5, 0, 0, 3, 5, 7],
        &[7],
        &[],
    ),
    beat(
        "jacking",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (SNARE, "....x..o.o..x..."),
            (CLAP, "....X.......X..."),
            (HAT, "x-x-x-x-x-x-x-x-"),
            (OPEN, "..x...x...x...x."),
            (BELL, "x..x..x...x.x..."),
        ],
        &[(LOW, "..........x.x.x."), (HIGH, "x..x..x.........")],
        &[],
        &[],
        &[],
    ),
    beat(
        "piano hour",
        16,
        &[
            (KICK, "X...x...X...x..."),
            (CLAP, "....x.......x..o"),
            (OPEN, "..X...X...X...X."),
            (HAT, "x-.-x-.-x-.-x-.-"),
            (BLIP, "x..x..x...x..x.."),
            (SHAKE, "o-o-o-o-o-o-o-o-"),
        ],
        &[(RIDE, "x.x.x.x.x.x.x.x."), (CRASH, "x...............")],
        &[],
        &[0, 0, 5, 3, 7],
        &[],
    ),
    beat(
        "straight four",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (HAT, "--o---o---o---o-"),
            (OPEN, "..x...x...x...x."),
            (RIM, "...o......o....."),
            (LOW, "......o.......o."),
        ],
        &[(CLAP, "....x.......x..."), (RIDE, "o.o.o.o.o.o.o.o.")],
        &[],
        &[],
        &[(RIM, 11, 0), (LOW, 14, 0)],
    ),
    beat(
        "warehouse",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (BASS, "..xx..xx..xx..xx"),
            (HAT, "..x...x...x...x."),
            (RIDE, "x.x.x.x.x.x.x.x."),
            (CLAP, "............x..."),
        ],
        &[(SNARE, "....o..o....o.oo"), (CRASH, "X...............")],
        &[0, 0, 0, 0, 0, 0, 1, 0],
        &[],
        &[],
    ),
    beat(
        "dub pressure",
        32,
        &[
            (KICK, "x...x...x...x...x...x...x...x..."),
            (BLIP, "...x..x....x.......x..x........."),
            (HAT, "..o...o...o...o...o...o...o...o."),
            (SHAKE, "-.--.---.--.-.--"),
            (RIM, "............x...............x.x."),
        ],
        &[(OPEN, "..x...x...x...x...x...x...x...x."), (CLAP, "....o.......o.......o.......o...")],
        &[],
        &[0, 0, 0, 3, 3],
        &[],
    ),
    beat(
        "ticking",
        16,
        &[
            (KICK, "x...x...x...x..."),
            (RIM, "..o..o....o..o.."),
            (HAT, "-o-o-o-o-o-o-o-o"),
            (SHAKE, "..x...x...x...x."),
            (BLIP, "o.......o.....o."),
            (HIGH, "?..?.?.?..?.?..?"),
        ],
        &[(CLAP, "....o.......o..."), (LOW, "...o......o.....")],
        &[],
        &[12, 0, 7],
        &[(BLIP, 15, 0), (RIM, 13, 0)],
    ),
    beat(
        "peak time",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (CLAP, "....X.......X..."),
            (HAT, "xoxoxoxoxoxoxoxo"),
            (OPEN, "..X...X...X...X."),
            (SNARE, "..............22"),
        ],
        &[(SNARE, "x.xx.xx.xx.xx222"), (CRASH, "X...............")],
        &[],
        &[],
        &[],
    ),
    beat(
        "bunker",
        16,
        &[
            (KICK, "X..xX..xX..xX.x."),
            (SNARE, "....X.......X..."),
            (NOISY, "..x...x...x...x."),
            (HAT, "xxxxxxxxxxxxxxxx"),
            (LOW, "......x..x......"),
        ],
        &[(LOW, "x.x..x..x.x..x.x"), (CRASH, "X.......X.......")],
        &[],
        &[],
        &[],
    ),
    beat(
        "robots",
        16,
        &[
            (KICK, "X..x..x...x....."),
            (SNARE, "....X.......X..."),
            (HAT, "x.xxx.x.x.xxx.x."),
            (OPEN, "......o.......o."),
            (BELL, "..x..x.x...x..x."),
            (BASS, "x..x..x...x.x..."),
        ],
        &[(HIGH, "............x.xx"), (MID, "..........xx....")],
        &[0, 0, 12, 10, 0],
        &[],
        &[],
    ),
    beat(
        "far planet",
        32,
        &[
            (KICK, "X.....x...x.....X.....x...x..x.."),
            (SNARE, "....X.......X.......X.......X..."),
            (HAT, "x.x.x.xxx.x.x.x.x.x.x.xxx.x.xx33"),
            (BELL, "x.xx.x..x.xx.x..x.xx.x..x.xx.x.."),
            (CLAP, "....x.......x.......x.......x..."),
        ],
        &[(LOW, "..............................xx"), (OPEN, "..x...x...x...x...x...x...x...x.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "breakdance",
        16,
        &[
            (KICK, "X...x..x..x....."),
            (CLAP, "....X.......X..."),
            (HAT, "x-xxx-xxx-xxx-xx"),
            (LOW, "..........x..x.."),
            (HIGH, "..x..x.........."),
            (OPEN, "..............x."),
        ],
        &[(BELL, "x.x.xx.xx.x.xx.x")],
        &[],
        &[],
        &[],
    ),
    beat(
        "night drive",
        32,
        &[
            (KICK, "X.......x.......X.......x.x....."),
            (SNARE, "....X.......X.......X.......X..."),
            (HAT, "o.o.o.o.o.o.o.o.o.o.o.o.o.o.o.oo"),
            (BASS, "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."),
            (HIGH, "............................xx.."),
            (MID, "..............................xx"),
        ],
        &[(OPEN, "..x...x...x...x...x...x...x...x."), (CRASH, "X...............................")],
        &[0, 0, 12, 0, 0, 0, 12, 0, -4, -4, 8, -4, -2, -2, 10, -2],
        &[],
        &[],
    ),
    beat(
        "head nod",
        32,
        &[
            (KICK, "X.....x...x.....x..x......x....."),
            (SNARE, "....X.......X.......X.......X..-"),
            (HAT, "x.o.x.o.x.o.x.oox.o.x.o.x.o.x.o."),
            (OPEN, "..............................o."),
            (RIM, ".......o...............o........"),
        ],
        &[(KICK, "X.....x...x..x..x..x......xx...."), (SHAKE, "o-o-o-o-o-o-o-o-")],
        &[],
        &[],
        &[],
    ),
    beat(
        "dusty",
        32,
        &[
            (KICK, "x..x......x.....x..x...x..x....."),
            (SNARE, "....x..-.-..x.......x..-.-..x..-"),
            (HAT, "o.o.o.o.o.o.o.o.o.o.o.o.o.o.o.o."),
            (BASS, "x..x......x.....x..x............"),
        ],
        &[(RIDE, "o...o.o.o...o.o.o...o.o.o...o.o."), (HAT, "")],
        &[0, 3, 5, 0, 7, -2],
        &[],
        &[],
    ),
    beat(
        "lazy sunday",
        32,
        &[
            (KICK, "x.....o.x.......x..o....x......."),
            (RIM, "....x.......x.......x.......x..."),
            (HAT, "o-o-o-o-o-o-o-o-"),
            (SHAKE, "..o...o...o...o."),
            (BLIP, "..........x.......x............."),
        ],
        &[(SNARE, "....o.......o.......o.......o.oo"), (RIM, "")],
        &[],
        &[7, 3],
        &[],
    ),
    beat(
        "long eights",
        32,
        &[
            (KICK, "X.........x...x.X......x..x....."),
            (SNARE, "........X...............X......."),
            (HAT, "o.o.o.o.o.o33.o.o.o.o.o.oooo4.6."),
            (OPEN, "......................o........."),
        ],
        &[(HAT, "o.o.33o.o.o.o.o.o.6.o.o.33o.oo8."), (BLIP, "x...............x.....x.........")],
        &[],
        &[0, 0, 3],
        &[],
    ),
    beat(
        "rolling hats",
        32,
        &[
            (KICK, "X.....x.....x...X..x......x....."),
            (CLAP, "........X...............X......."),
            (HAT, "oooooo33oooooooo3.3.oooooo66oooo"),
            (RIM, "...o......o........o..o........."),
            (BELL, "x.....................x........."),
        ],
        &[(SNARE, "............................2244"), (OPEN, "....x...........x...............")],
        &[],
        &[],
        &[],
    ),
    beat(
        "cold slide",
        32,
        &[
            (KICK, "X..x..x.....x...X..x....x..x...."),
            (SNARE, "........X.......-.......X....-.-"),
            (HAT, "x..x..x.x..x..x.x..x..x.x..x3.3."),
            (HIGH, "....................o..o........"),
            (SHAKE, "..o...o...o...o."),
        ],
        &[(BLIP, "..x...x.....x...")],
        &[],
        &[0, -1, 3],
        &[],
    ),
    beat(
        "back seat",
        16,
        &[
            (KICK, "X..x..x...x....."),
            (CLAP, "....X.......X..."),
            (SNARE, "....x..o....x.2."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (BELL, "x...x...x...x..."),
            (LOW, "..............xx"),
        ],
        &[(HAT, "x.xxx.xxx.xxx.xx")],
        &[],
        &[],
        &[],
    ),
    beat(
        "two step",
        16,
        &[
            (KICK, "X.........x....."),
            (SNARE, "....X.......X..."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (RIDE, "o.o.o.o.o.o.o.o."),
            (SNARE2, ".......-.-.....-"),
        ],
        &[(KICK, "X.x.......x....."), (OPEN, "..............x.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "long break",
        32,
        &[
            (KICK, "X.X.......XX....X.X.......X....."),
            (SNARE, "....X..-.-..X..-....X..-.-....X."),
            (RIDE, "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."),
            (CRASH, "..........................x....."),
        ],
        &[(SNARE, "....X..o.o..X.......X..o.o22..X."), (KICK, "X.X.......X...X...X.......X.....")],
        &[],
        &[],
        &[],
    ),
    beat(
        "jungle floor",
        32,
        &[
            (KICK, "X...x.....x...x.X.....x...x....."),
            (SNARE, "....X..-.X..X..-....X..-22..X.o."),
            (HAT, "oxoxoxoxoxoxoxox"),
            (BASS, "x.....x.....x...x.........x....."),
            (HIGH, "...o......o..........o......o..."),
        ],
        &[(SNARE, "....X..-.X..X..-..X.X..-3344X.o.")],
        &[0, 0, -5, 3, -2],
        &[],
        &[],
    ),
    beat(
        "half time",
        32,
        &[
            (KICK, "X.....x.........x..x............"),
            (SNARE, "........X...............X......."),
            (HAT, "x.o.x.o.x.o.x.o.x.o.x.o.x.o.x.33"),
            (BASS, "x.3.x.4.....x...x.3.6...4...8..."),
            (SHAKE, "-.-.-.-.-.-.-.-."),
        ],
        &[(RIDE, "o...o...o...o...o...o...o...o...")],
        &[0, 0, 0, 0, 0, 0, -2, 1],
        &[],
        &[],
    ),
    beat(
        "skippy",
        32,
        &[
            (KICK, "X.........x..x..X......x..x....."),
            (SNARE, "....X.......X.......X.......X..."),
            (HAT, "..x..xx...x..xx...x..xx..xx...x."),
            (RIM, ".......o.o.....o.......o.o....oo"),
            (SHAKE, "o-o-o-o-o-o-o-o-"),
            (BASS, "x..x......x.....x..x...x........"),
        ],
        &[(OPEN, "......x...............x.......x."), (CLAP, "....x.......x.......x.......x...")],
        &[0, 0, 3, 7, 5, 3],
        &[],
        &[],
    ),
    beat(
        "sunset riddim",
        16,
        &[
            (KICK, "x...x...x...x..."),
            (SNARE, "...x..x....x..x."),
            (HAT, "o.o.o.o.o.o.o.o."),
            (LOW, "...x..x........."),
            (SHAKE, "o-o-o-o-o-o-o-o-"),
        ],
        &[(HIGH, "...........x..x."), (BELL, "x..x..x.x..x..x.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "log drum",
        32,
        &[
            (KICK, "x...x...x...x...x...x...x...x..."),
            (SHAKE, "o-x-o-x-o-x-o-x-"),
            (RIM, "...x..x...x.x......x..x...x.x..."),
            (BASS, "......x..x.x..x......xx..x.x..x."),
            (OPEN, "..o...o...o...o."),
            (SNARE, "............o...............o.oo"),
        ],
        &[(HIGH, "x..x..x...x.x...x..x..x...x.x..."), (CLAP, "....o.......o.......o.......o...")],
        &[0, 0, 3, 0, -2, -2, 0, 5, 3],
        &[],
        &[],
    ),
    beat(
        "carnival",
        16,
        &[
            (KICK, "x..xx..xx..xx..x"),
            (LOW, "....X.......X..."),
            (SNARE, "x-xx-xx-x-x-xx-x"),
            (SHAKE, "xooxxooxxooxxoox"),
            (BELL, "x.x.xx.x.x.x.xx."),
            (HIGH, "..x..x....x..x.."),
        ],
        &[(MID, "x..x..x...x..x.."), (HAT, "x.x.x.x.x.x.x.x.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "three over two",
        24,
        &[
            (KICK, "x.....x.....x.....x....."),
            (BELL, "x.x.xx.x.x.xx.x.xx.x.x.x"),
            (LOW, "...x..x..x.....x..x..x.."),
            (HIGH, "x..x....x..x..x....x...."),
            (SHAKE, "xo-xo-xo-xo-xo-xo-xo-xo-"),
        ],
        &[(MID, "..x..x..x..x..x..x..x..x"), (CLAP, "x.....x...x.....x...x...")],
        &[],
        &[],
        &[],
    ),
    beat(
        "runner",
        16,
        &[
            (KICK, "X..X..X..X..X..."),
            (CLAP, "............X..."),
            (HAT, "..x...x...x...x."),
            (LOW, "x..x..x..x..x.xx"),
            (SNARE, "....22......2222"),
        ],
        &[(KICK, "X.XX..X.XX..X.X.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "limping",
        32,
        &[
            (KICK, "X......x..x.....X...x......x...."),
            (SNARE, "....x........x.......x......x..."),
            (HAT, "o.o.oo.o.o.oo.o."),
            (RIM, "..?..?....?..?.?"),
            (BLIP, "x..........x......x............."),
        ],
        &[(SHAKE, "o-o-o-o-o-o-o-o-")],
        &[],
        &[0, 5, 3],
        &[(HAT, 15, 0), (RIM, 13, 0)],
    ),
    beat(
        "sevens",
        28,
        &[
            (KICK, "X.....x...x...X.....x......."),
            (SNARE, "....x.......x.....x.......x."),
            (HAT, "x.x.x.x.x.x.x.x.x.x.x.x.x.x."),
            (BELL, "o...o...o.o...o...o...o.o..."),
        ],
        &[(OPEN, "............x.............x.")],
        &[],
        &[],
        &[],
    ),
    beat(
        "orbits",
        16,
        &[(KICK, "x......."), (RIM, "x...x.x..x"), (BLIP, "x..x.x."), (HAT, "x.x"), (BELL, "x....x...."), (LOW, "x....x.....")],
        &[(SNARE, "....x.......x..."), (SHAKE, "o-o--")],
        &[],
        &[0, 7, 3, 10, 12],
        &[(KICK, 8, 0), (RIM, 10, 0), (BLIP, 7, 0), (HAT, 3, 0), (BELL, 10, 1), (LOW, 11, 0), (SHAKE, 5, 0)],
    ),
    beat(
        "arcade",
        16,
        &[
            (KICK, "X...x...X...x..."),
            (SNARE, "....x.......x.x."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (BASS, "x.x.x.x.x.x.x.x."),
            (BLIP, "x..x..x.x..x..x."),
        ],
        &[(HIGH, "............xxxx"), (OPEN, "..x...x...x...x.")],
        &[0, 12, 0, 12, 3, 15, -2, 10],
        &[0, 7, 12, 3, 7, 15],
        &[],
    ),
    beat(
        "boss level",
        32,
        &[
            (KICK, "X.x...X.x...X.x.X.x...X.x...XXXX"),
            (SNARE, "....X.......X.......X.......X.22"),
            (HAT, "xoxoxoxoxoxoxoxo"),
            (BASS, "x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx."),
            (BLIP, "x...x...x...x...x...x...x.x.x.x."),
        ],
        &[(CRASH, "X...............X...............")],
        &[0, 0, 0, 1, 0, 0, 3, 1, 0, -2],
        &[12, 13, 12, 8, 12, 13, 15, 16, 18, 19],
        &[],
    ),
    beat(
        "machines",
        16,
        &[
            (KICK, "X.X...X...X..X.."),
            (SNARE, "....X.......X..."),
            (CRASH, "......x.......x."),
            (LOW, "x..x..x..x..x..x"),
            (BELL, "..x.....x..x...."),
            (HAT, "xxxx.xxxx.xxxx.x"),
        ],
        &[(MID, "x.xx.x.xx.x.xx.x"), (SNARE2, "..............33")],
        &[],
        &[],
        &[(LOW, 15, 0), (BELL, 13, 0)],
    ),
    beat(
        "sparse",
        32,
        &[
            (KICK, "X.........x.....x..............."),
            (RIM, "............x..............x...."),
            (BLIP, "......x...........x....x........"),
            (SHAKE, "o.......o.......o.......o......."),
            (LOW, "......................o........."),
        ],
        &[(HAT, "..-...-...-...-."), (SNARE, "............x...............x...")],
        &[],
        &[0, 7, 10, 3],
        &[],
    ),
    beat(
        "waltz",
        12,
        &[(KICK, "X.........x."), (RIM, "....x...x..."), (HAT, "o.o.o.o.o.o."), (SHAKE, "..-...-...-."), (BASS, "x...x...x...")],
        &[(OPEN, "..........x."), (SNARE, "....o...o.oo")],
        &[0, 7, 7],
        &[],
        &[],
    ),
    beat(
        "talk back",
        16,
        &[
            (KICK, "X..x..x...x..x.."),
            (SNARE, "....X.......X..."),
            (BLIP, "x..x..x..x..x..."),
            (HAT, "x.x.x.x.x.x.x.x."),
            (HIGH, "......x......x.."),
        ],
        &[(LOW, "..x.....x.....xx")],
        &[],
        &[0, 3, 0, 5, 7],
        &[(BLIP, 12, 0)],
    ),
    beat(
        "disco street",
        16,
        &[
            (KICK, "X...X...X...X..."),
            (SNARE, "....X.......X..."),
            (HAT, "x-.-x-.-x-.-x-.-"),
            (OPEN, "..X...X...X...X."),
            (BASS, "x.x.x.x.x.x.x.x."),
            (HIGH, "..............x."),
            (SHAKE, "o-o-o-o-o-o-o-o-"),
        ],
        &[(CLAP, "....x.......x..."), (BELL, "x.x.xx.xx.x.xx.x")],
        &[0, 12, 0, 12, 5, 17, 7, 19],
        &[],
        &[],
    ),
    beat(
        "motorway",
        16,
        &[(KICK, "X.x...x.X.x...x."), (SNARE, "....X.......X..."), (HAT, "x.x.x.x.x.x.x.x."), (BASS, "xoxoxoxoxoxoxoxo")],
        &[(OPEN, "......x.......x."), (CRASH, "X...............")],
        &[0, 0, 0, 0, 0, 0, 3, 5],
        &[],
        &[],
    ),
];
/// The pad of the industrial kits that hisses.
const NOISY: usize = SHAKE;

/// Both parts of a beat as tables, the longer way of writing them.
pub fn tables(name: &str) -> (Vec<f32>, Vec<f32>) {
    let b = BEATS.iter().find(|b| b.name == name).unwrap_or(&BEATS[0]);
    let mut a = vec![0.0; SIZE];
    a[LEN] = b.steps as f32;
    fn lay(b: &Beat, t: &mut [f32], lanes: Lanes) {
        for (pad, text) in lanes {
            t[pad * STEPS..(pad + 1) * STEPS].fill(0.0);
            // A short line goes on until the pattern ends, unless the lane has its own length.
            let clean = text.replace(' ', "");
            let own = b.own.iter().any(|o| o.0 == *pad);
            let full = if own || clean.is_empty() { clean } else { clean.chars().cycle().take(b.steps).collect() };
            write(t, *pad, &full);
        }
    }
    lay(b, &mut a, b.a);
    for (pad, len, speed) in b.own {
        a[LANE_LEN + pad] = *len as f32;
        a[LANE_SPEED + pad] = *speed as f32;
    }
    let mut c = a.clone();
    lay(b, &mut c, b.b);
    for t in [&mut a, &mut c] {
        melody(t, BASS, b.bass);
        melody(t, BLIP, b.blip);
        // Accents of steps that part B has taken away.
        for i in 0..STEPS {
            if (0..16).all(|p| super::steps::Step::read(t[p * STEPS + i]).vel != 127) {
                t[ACCENTS * STEPS + i] = 0.0;
            }
        }
    }
    (a, c)
}

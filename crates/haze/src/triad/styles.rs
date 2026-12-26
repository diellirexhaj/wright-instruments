//! Rhythms and progressions of many styles, written as one would jot them down.

/// Length of a step in quarter notes.
const S16: f32 = 0.25;
const S8: f32 = 0.5;
const T8: f32 = 1.0 / 3.0;

/// A rhythm of three hands: bass, chord, and the highest note alone. `X` is loud, `x` soft, `-`
/// holds the note before, `.` is silence.
pub struct Style {
    pub name: &'static str,
    pub step: f32,
    /// How much later every other step comes.
    pub swing: f32,
    pub hands: [&'static str; 3],
}

const fn s(name: &'static str, step: f32, swing: f32, bass: &'static str, chord: &'static str, top: &'static str) -> Style {
    Style { name, step, swing, hands: [bass, chord, top] }
}

pub const STYLES: [Style; 40] = [
    s("My own", S16, 0.0, "", "", ""),
    s("Whole bars", S8, 0.0, "X-------", "X-------", ""),
    s("Half notes", S8, 0.0, "X---X---", "X---x---", ""),
    s("Quarters", S8, 0.0, "X---X---", "X.x.X.x.", ""),
    s("Piano ballad", S8, 0.0, "X-----X-", "..x-x-x-", "X---X---"),
    s("Pop strumming", S16, 0.0, "X-------X-------", "X---x-x---x-x-x-", ""),
    s("Campfire", S8, 0.0, "X---X---", "..x-..xx", ""),
    s("Rock eighths", S8, 0.0, "XxXxXxXx", "Xx.xXx.x", ""),
    s("Power, muted", S16, 0.0, "X-x-x-X-x-x-X-x-", "X-......X-....X-", ""),
    s("Offbeat house", S16, 0.0, "", "..X-..X-..X-..X-", ""),
    s("House organ", S16, 0.0, "X..x..X...x.X...", "...X..X...X..X..", ""),
    s("Deep house", S16, 0.0, "X-....x-..X-....", "...X-.....X-..x.", ""),
    s("Garage, two step", S16, 0.2, "X-....x...X-..x.", "...X..x....X..x.", ""),
    s("Trance gate", S16, 0.0, "..X-..X-..X-..X-", "X.xXx.XxX.xXx.Xx", ""),
    s("Anthem", S16, 0.0, "X-----X-----X---", "X--X--X--X--X-X-", "X-----X-----X---"),
    s("Synth eighths", S16, 0.0, "X-x-X-x-X-x-X-x-", "X-------X-------", "..x-..x-..x-..x-"),
    s("Disco", S16, 0.0, "X-X-X-X-X-X-X-X-", "..X-..X...X-..Xx", ""),
    s("Funk sixteenths", S16, 0.12, "X..x....X.x...x.", "..xX..x..xX..x.X", ""),
    s("Trap, wide", S16, 0.0, "X-------------x-", "X---------------", "......x-....x-x-"),
    s("Drill", S16, 0.0, "X--...X--...x-X-", "X-----X-----X---", ""),
    s("Lo-fi, lazy", S16, 0.32, "X-----x---X-----", "X-----..x-......", "............x-x-"),
    s("Neo soul", S16, 0.28, "X-----.x--X---x-", "..x-....X-...x-.", ""),
    s("Slow jam", T8, 0.0, "X-----X--X--", "X--..xX--..x", ""),
    s("Fifties", T8, 0.0, "X-----X-----", "XxxXxxXxxXxx", ""),
    s("Shuffle", T8, 0.0, "X-xX-xX-xX-x", "...X-....X-.", ""),
    s("Swing", T8, 0.0, "X--X--X--X--", "X-....", ""),
    s("Swing, answer", T8, 0.0, "X--X--X--X--", "X-...X-.........X-...X--", ""),
    s("Jazz waltz", T8, 0.0, "X--------", "...X-.X-.", ""),
    s("Bossa", S16, 0.0, "X-----X-X-----X-X-----X-X-----X-", "X-..X-....X-..X-..X-..X-....X-..", ""),
    s("Samba", S16, 0.0, "X-..x-X-X-..x-X-", "X.x.X.xx.X.x.X.x", ""),
    s("Montuno", S16, 0.0, "......X-....X-........X-....X-..", "X.X..X.X..X.X.X.", "X.X..X.X..X.X.X."),
    s("Reggaeton", S16, 0.0, "X---X---X---X---", "...X..X....X..X.", ""),
    s("Afro", S16, 0.08, "X-....X-..X-....", "..X..X..X..X..X.", ""),
    s("Reggae", S16, 0.10, "X-----x---X---x-", "....X.......X...", ""),
    s("Ska", S16, 0.0, "X---x---X---x---", "..X...X...X...X.", ""),
    s("Tango", S16, 0.0, "X-----X-X---X---", "X-..X-..X-..X.X-", ""),
    s("Waltz", S8, 0.0, "X-....", "..x-x-", ""),
    s("Flamenco twelve", S8, 0.0, "X-----X-----", "..X..X.X.X.X", ""),
    s("Balkan seven", S16, 0.0, "X-----X---X---", "..X.X...X...X.", ""),
    s("Heartbeat", S16, 0.0, "X.x.............", "X-------X-------", ""),
];

pub const STYLE_NAMES: &[&str] = &{
    let mut out = [""; STYLES.len()];
    let mut k = 0;
    while k < out.len() {
        out[k] = STYLES[k].name;
        k += 1;
    }
    out
};

/// Most steps of a rhythm.
pub const BEAT: usize = 32;
/// The value of a step that holds the one before.
pub const HOLD: f32 = -1.0;

impl Style {
    pub fn steps(&self) -> usize {
        self.hands.iter().map(|h| h.len()).max().unwrap_or(0).clamp(1, BEAT)
    }

    /// 0 is silence, above it loudness, [`HOLD`] goes on.
    pub fn at(&self, hand: usize, step: usize) -> f32 {
        let h = self.hands[hand].as_bytes();
        if h.is_empty() {
            return 0.0;
        }
        match h[step % h.len()] {
            b'X' => 1.0,
            b'x' => 0.62,
            b'-' => HOLD,
            _ => 0.0,
        }
    }
}

/// A progression: which chord on which step, `+` gives it a kind of its own.
pub struct Song {
    pub name: &'static str,
    /// The scale it was thought in; the window offers it, but any other works.
    pub scale: usize,
    pub chords: &'static str,
}

const fn p(name: &'static str, scale: usize, chords: &'static str) -> Song {
    Song { name, scale, chords }
}

/// Steps are 1 to 7, borrowed ones a b c d e: flat two, flat three, dominant of the dominant, flat
/// six, flat seven. A letter behind a dot is the kind: d dominant, m minor, M major, h half
/// diminished, o diminished, s fourth.
pub const SONGS: [Song; 44] = [
    p("My own", 0, "1"),
    p("Four chords of pop", 0, "1 5 6 4"),
    p("Sad four", 0, "6 4 1 5"),
    p("Sunny four", 0, "1 4 6 5"),
    p("Fifties", 0, "1 6 4 5"),
    p("Three chords", 0, "1 4 5 4"),
    p("Climbing home", 0, "4 5 6 6"),
    p("Royal road", 0, "4 5 3 6"),
    p("Canon", 0, "1 5 6 3 4 1 4 5"),
    p("Falling bass", 0, "1 5 4 4.m"),
    p("Borrowed sun", 0, "1 e 4 1"),
    p("Two, five, one", 0, "2 5 1 1"),
    p("Two, five, one in minor", 7, "2.h 5.d 1 1"),
    p("Around the circle", 0, "3 6 2 5"),
    p("Turnaround", 0, "1 6.d 2 5"),
    p("Rhythm changes", 0, "1 6 2 5 1 6 2 5"),
    p("Neo soul walk", 0, "4 3 2 1"),
    p("Lo-fi evening", 0, "2 5 3 6"),
    p("Slow jam", 0, "1 3 4 4.m"),
    p("Gospel climb", 0, "1 1.d 4 4.m 1 6 2 5"),
    p("Blues in twelve", 5, "1.d 1.d 1.d 1.d 4.d 4.d 1.d 1.d 5.d 4.d 1.d 5.d"),
    p("Blues in eight", 5, "1.d 5.d 4.d 4.d 1.d 5.d 1.d 5.d"),
    p("Minor blues", 1, "1 1 1 1 4 4 1 1 6 5.d 1 5.d"),
    p("Rock and roll", 5, "1 7 4 1"),
    p("Grunge", 1, "1 3 7 4"),
    p("Epic four", 1, "1 6 3 7"),
    p("Dark epic", 1, "1 6 4 5.M"),
    p("Trance anthem", 1, "6 7 1 1"),
    p("Synth sunset", 1, "1 7 6 7"),
    p("House in minor", 1, "1 1 6 7"),
    p("Deep house", 2, "1 4 1 7"),
    p("Trap minor", 1, "1 1 6 5"),
    p("Drill, two chords", 3, "1 1 2 1"),
    p("Phonk", 3, "1 2 1 7"),
    p("Afro evening", 1, "6 7 1 5"),
    p("Reggae two", 0, "1 1 4 4"),
    p("Bossa", 0, "1 c 2 5"),
    p("Tango", 7, "1 4 5.d 1"),
    p("Flamenco fall", 1, "4 3 2 5.M"),
    p("Hijaz road", 10, "1 2 1 7"),
    p("Balkan minor", 7, "1 4 1 5.d"),
    p("Drone and move", 4, "1 2 1 2"),
    p("Film, wonder", 0, "1 d 1 b"),
    p("Film, danger", 1, "1 a 1 5.M"),
];

pub const SONG_NAMES: &[&str] = &{
    let mut out = [""; SONGS.len()];
    let mut k = 0;
    while k < out.len() {
        out[k] = SONGS[k].name;
        k += 1;
    }
    out
};

/// Most chords of a progression.
pub const LONG: usize = 16;
/// The place of a rest.
pub const REST: usize = 12;

/// One chord of a song: its step, and a kind of its own or [`usize::MAX`].
pub type Part = (usize, usize);

fn part(text: &str) -> Part {
    let mut c = text.chars();
    let step = match c.next() {
        Some(x @ '1'..='7') => x as usize - '1' as usize,
        Some(x @ 'a'..='e') => 7 + x as usize - 'a' as usize,
        _ => REST,
    };
    let kind = match text.split('.').nth(1) {
        Some("d") => 17,
        Some("m") => 16,
        Some("M") => 15,
        Some("h") => 22,
        Some("o") => 23,
        Some("s") => 9,
        _ => usize::MAX,
    };
    (step, kind)
}

impl Song {
    /// Reads the notation; costs nothing worth mentioning and needs no memory.
    pub fn read(&self, out: &mut [Part; LONG]) -> usize {
        let mut n = 0;
        for (slot, text) in out.iter_mut().zip(self.chords.split(' ')) {
            *slot = part(text);
            n += 1;
        }
        n.max(1)
    }
}

pub const ORDERS: &[&str] = &[
    "Up",
    "Down",
    "Up and down",
    "Down and up",
    "Inwards",
    "Outwards",
    "By chance",
    "Random walk",
    "As it was played",
    "Low note between",
    "High note between",
    "Pairs",
    "Broken triads",
    "Picking, thumb first",
    "Picking, folk",
    "Alberti",
    "Two steps up, one back",
    "Whole chord",
];

/// Which note of a chord with `n` notes comes at place `k`, and how many come at once. `luck` is a
/// number between 0 and 1, `last` the place before.
pub fn order(kind: usize, n: usize, k: usize, luck: f32, last: usize) -> usize {
    if n < 2 {
        return 0;
    }
    let there_and_back = |k: usize| {
        let m = k % (2 * n - 2);
        if m < n { m } else { 2 * n - 2 - m }
    };
    // Fingers on strings: 0 is the lowest, 9 the highest, others lie in between.
    let pick = |text: &[u8]| {
        let x = text[k % text.len()] - b'0';
        match x {
            0 => 0,
            1 => 1.min(n - 1),
            8 => n.saturating_sub(2),
            9 => n - 1,
            x => (x as usize).min(n - 1),
        }
    };
    match kind {
        0 | 17 => k % n,
        1 => n - 1 - k % n,
        2 => there_and_back(k),
        3 => n - 1 - there_and_back(k),
        4 => {
            let m = k % n;
            if m % 2 == 0 { m / 2 } else { n - 1 - m / 2 }
        }
        5 => {
            let m = n - 1 - k % n;
            if m % 2 == 0 { m / 2 } else { n - 1 - m / 2 }
        }
        6 => ((luck * n as f32) as usize).min(n - 1),
        7 => {
            let up = luck > 0.5;
            if up && last + 1 < n || last == 0 { (last + 1).min(n - 1) } else { last.min(n) - 1 }
        }
        8 => k % n,
        9 => {
            if k % 2 == 0 {
                0
            } else {
                1 + (k / 2) % (n - 1)
            }
        }
        10 => {
            if k % 2 == 0 {
                (k / 2) % (n - 1)
            } else {
                n - 1
            }
        }
        11 => k % n,
        12 => {
            let m = k % 3;
            (k / 3 + m) % n
        }
        13 => pick(b"08189819"),
        14 => pick(b"09182918"),
        15 => pick(b"0929"),
        16 => {
            // 0 1 2 1 2 3 2 3 4 …
            (k / 3 + k % 3) % n
        }
        _ => k % n,
    }
}

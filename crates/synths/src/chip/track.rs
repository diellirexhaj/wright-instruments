//! The pattern: four tracks with notes, loudness and a command in each row, as on the old
//! machines.

pub const TRACKS: usize = 4;
pub const ROWS: usize = 32;
pub const PATTERNS: usize = 8;
pub const ORDER: usize = 16;
/// Numbers in a field: note, loudness, command and its value.
pub const FIELD: usize = 4;
pub const LEN: usize = ROWS * TRACKS * FIELD;
pub const TABLES: [&str; PATTERNS] =
    ["pattern 1", "pattern 2", "pattern 3", "pattern 4", "pattern 5", "pattern 6", "pattern 7", "pattern 8"];
pub const ORDER_TABLE: &str = "order";
/// A note that ends the one before.
pub const OFF: f32 = -1.0;

/// Letters of the commands and what they do.
pub const COMMANDS: [(&str, &str); 9] = [
    ("-", "Nothing"),
    ("A", "Arpeggio: two notes above"),
    ("U", "Slide up"),
    ("D", "Slide down"),
    ("V", "Vibrato: speed and depth"),
    ("F", "Fade out"),
    ("C", "Cut after so many ticks"),
    ("R", "Repeat every so many ticks"),
    ("W", "Width of the pulse"),
];

pub mod command {
    pub const ARP: u8 = 1;
    pub const UP: u8 = 2;
    pub const DOWN: u8 = 3;
    pub const VIBRATO: u8 = 4;
    pub const FADE: u8 = 5;
    pub const CUT: u8 = 6;
    pub const REPEAT: u8 = 7;
    pub const WIDTH: u8 = 8;
}

const NAMES: [&str; 12] = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];

/// Three letters for a note, as in every old tracker.
pub fn name(note: f32) -> String {
    if note < 0.0 {
        "===".into()
    } else if note < 1.0 {
        "...".into()
    } else {
        format!("{}{}", NAMES[note as usize % 12], note as i32 / 12 - 1)
    }
}

/// An empty pattern: no note, and a loudness that is not said.
pub fn empty() -> Vec<f32> {
    (0..LEN).map(|i| if i % FIELD == 1 { -1.0 } else { 0.0 }).collect()
}

/// Writes a line of text into a track: `C3` or `F#2` is a note, `.` nothing, `=` an end; behind a
/// colon stands the loudness from 0 to f, behind a slash a command, as in `E4:c/A47`.
pub fn write(pattern: &mut [f32], track: usize, text: &str) {
    for (row, word) in text.split_whitespace().enumerate().take(ROWS) {
        let at = (row * TRACKS + track) * FIELD;
        let (front, command) = word.split_once('/').unwrap_or((word, ""));
        let (note, loud) = front.split_once(':').unwrap_or((front, ""));
        pattern[at] = match note {
            "." => 0.0,
            "=" => OFF,
            _ => {
                let b = note.as_bytes();
                let step = [9, 11, 0, 2, 4, 5, 7][(b[0] - b'A') as usize];
                let sharp = note.contains('#') as i32;
                let octave = note.bytes().last().map_or(4, |c| (c - b'0') as i32);
                (12 * (octave + 1) + step + sharp) as f32
            }
        };
        let hex = |s: &str| i32::from_str_radix(s, 16).unwrap_or(0) as f32;
        pattern[at + 1] = if loud.is_empty() { -1.0 } else { hex(loud) };
        if !command.is_empty() {
            pattern[at + 2] = COMMANDS.iter().position(|c| c.0 == &command[..1]).unwrap_or(0) as f32;
            pattern[at + 3] = hex(&command[1..]);
        }
    }
}

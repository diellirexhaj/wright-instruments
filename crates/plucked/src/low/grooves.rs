//! Bass lines that follow the chord on the keyboard.
//!
//! One word is a sixteenth, or a third of a beat in the lines with three. `1` to `9` are steps
//! above the root; third and seventh become what the chord wants, `b3 #4 b6 n7` are what they
//! say. `_5` lies below the root. `.` is silence, `-` goes on, `x` is a ghost note. Behind a
//! note: `!` loud, `*` popped, `~` tied to the one before, `/` slid into, `'` short.

/// Name, quarter notes from beginning to end, steps.
pub type Groove = (&'static str, f32, &'static str);

pub const STEPS: usize = 32;

pub const GROOVES: &[Groove] = &[
    ("Rock: eighths", 4.0, "1! - 1 - 1 - 1 - 1! - 1 - 1 - 1 -"),
    ("Rock: with the kick", 4.0, "1! - - - . . 1 - 1! - - - . . . ."),
    ("Rock: to the fifth", 4.0, "1! - 1 - 1 - 1 - 5! - 5 - 4 - 3 -"),
    ("Rock: pushed", 4.0, "1! - - 1 - - 1 - 1! - - 1 - - 8 -"),
    ("Rock: stadium", 4.0, "1! - - - 1 - - - 1! - - - 1 - 5 -"),
    ("Rock: octaves", 4.0, "1! - 8 - 1 - 8 - 1! - 8 - 1 - 8 -"),
    ("Rock: gallop", 4.0, "1! - 1 1 1! - 1 1 1! - 1 1 1! - 1 1"),
    ("Rock: riff", 4.0, "1! - - 1 b3 - 1 - 4! - b3 - 1 - _7 -"),
    ("Rock: punk", 4.0, "1! 1 1 1 1! 1 1 1 1! 1 1 1 1! 1 1 1"),
    ("Rock: half time", 8.0, "1! - - - - - - - . . 1 - - - 1 - 5! - - - - - - - . . 7 - 8 - 5 -"),
    ("Rock: slow blues rock", 4.0, "1! - 1 - 1 3~ 5 - 6 - 5 -"),
    ("Rock: descending", 4.0, "8! - 8 - 7 - 7 - 6! - 6 - 5 - 5 -"),
    ("Rock: arena", 8.0, "1! - 1 - 1 - 1 - 1 - 1 - 5 - 7 - 8! - 8 - 7 - 5 - 4 - 4 - 3 - 2 -"),
    ("Rock: fuzz riff", 4.0, "1! - 1 b3/ - 1 4 - b5 4 b3 - 1 - _b7 -"),
    ("Rock: grunge", 4.0, "1! - - 1 . x 1 - 4! - - 4 b3 - 4 -"),
    ("Rock: in five", 5.0, "1! - 1 - 5 - 1 - 8 - 7 - 5 - 1! - 5 - 7 -"),
    ("Rock: surf", 4.0, "1! - 1 1 5 - 5 5 6! - 6 6 5 - 5 5"),
    ("Pop: roots", 4.0, "1! - - - - - - - 1! - - - - - 1 -"),
    ("Pop: radio", 4.0, "1! - - 1 - - 5 - 1! - - 1 - - _7 -"),
    ("Pop: dotted", 4.0, "1! - - 1 - - 1 - - 1 - - 1 - 1 -"),
    ("Pop: bright", 4.0, "1! - 8' . 5 - 8' . 1! - 8' . 5 - 3 -"),
    ("Pop: soft shoes", 4.0, "1! - - - 5 - - - 8 - - - 5 - 3 -"),
    ("Pop: synth line", 4.0, "1! . 1 1 . 1 1 . 1! . 1 1 . 1 8 ."),
    ("Pop: melody", 8.0, "1! - - - 3 - 5 - 8 - - 7 5 - - - 6! - - - 5 - 3 - 2 - - 3 1 - - -"),
    ("Pop: verse", 4.0, "1! - . . . . 1 - . . 1 - . . . ."),
    ("Pop: held back", 4.0, ". . 1! - - - 1 - . . 5 - - - 3 -"),
    ("Pop: eighties", 4.0, "1! 1 . 1 8 . 1 1 . 1 8 . 1 1 8 ."),
    ("Pop: seaside", 4.0, "1! - . . 5 - 6 - 8! - . . 6 - 5 -"),
    ("Pop: six eight", 3.0, "1! - . . 1 - 5! - . . 3 -"),
    ("Ballad: whole notes", 4.0, "1! - - - - - - - - - - - - - - -"),
    ("Ballad: root and fifth", 4.0, "1! - - - - - 5 - 8 - - - 5 - - -"),
    ("Ballad: walking down", 4.0, "1! - - - - - - - 7/ - - - 6 - 5 -"),
    ("Ballad: six eight", 3.0, "1! - - 5 - 8 9 - 8 5 - 3"),
    ("Ballad: climbing", 8.0, "1! - - - - - - - 2 - - - - - - - 3! - - - - - - - 5 - - - 6 - 7 -"),
    ("Ballad: tenths", 4.0, "1! - - - 5 - - - 9/ - - - 8 - 5 -"),
    ("Soul: on the avenue", 4.0, "1! - . 1 3 - 5 6~ 8! - 6 - 5 x 3 -"),
    ("Soul: Friday", 4.0, "1! - - 5 6 - 8 - x 8 - 6 5 - 3 -"),
    ("Soul: chromatic", 4.0, "1! - . x 5 - b6~ 6 8! - x 6 5 - #4 4"),
    ("Soul: two bars", 8.0, "1! - . 1 . 3 4 #4~ 5! - . 5 6 - 8 - 7! - . 5 . 3 5 - 1! x 1 - 2 - 3 -"),
    ("Soul: sparse", 4.0, "1! - . . . . x 1 . . 5 - 6 - . ."),
    ("Soul: river", 4.0, "1! - . 1 _5 - _6 - 1! - . 3 2 - _6 -"),
    ("Soul: stomp", 4.0, "1! - 1 - 3 - #3 - 5! - 5 - 6 - 5 -"),
    ("Soul: high and low", 4.0, "1! - . x 8 - . 5 6! - . x 5 - 3 -"),
    ("Neo soul: behind", 4.0, "1! - - - . x . 7/ - - 5 - . x 3 -"),
    ("Neo soul: high answer", 8.0, "1! - - - - - . . . x 1 - . . 9/ - 8 - 7 - 5 - . . 1 - - - . x _7 -"),
    ("Neo soul: triplets", 4.0, "1! - - . x 5 7/ - 5 3 - x"),
    ("Gospel", 4.0, "1! - 1 3 4 #4 5 - 8! - 6 5 3 - 2 -"),
    ("Funk: on the one", 4.0, "1! - . x . x 1 . 8' . x 7 8 . x x"),
    ("Funk: sixteen", 4.0, "1! x 1 x x 7 8 x 1! x x 5 7 x 8 x"),
    ("Funk: tight", 4.0, "1!' . . 1' . x 8' . . 7' . 8' x 5' . ."),
    ("Funk: cold", 4.0, "1! . 1' . . . _7' 1' . . . x 8' . 7' ."),
    ("Funk: clouds", 8.0, "1! - . x 8 . 7 5 . x 4 #4~ 5 . 3 . 1! - . x 8 . 9 8 . x 7 5 4 . 3 ."),
    ("Funk: ghosts", 4.0, "1! x x 1 x x 8 x x 5 x x 7 x 8 x"),
    ("Funk: tower", 4.0, "1! 1 1 1 1 x 3 4 #4~ 5 5 5 5 x 7 8"),
    ("Funk: lazy", 4.0, "1! - - - . . x x 8 - 7~ - 5 . x ."),
    ("Funk: question", 8.0, "1! . x 1 . x 3~ 4 . x 5 . 7 . 8 . . . . . x x 8 7 . 5 . 4 3 . 1 ."),
    ("Funk: head on", 4.0, "1! 1 x 8 x 8 7 x 5 x 4 #4~ 5 x 3 x"),
    ("Funk: machine room", 4.0, "1!' x 1' x 1!' x 1' 8 1!' x 1' x 7' 8' x 5'"),
    ("Funk: green", 4.0, "1! - . 1' x 3~ 4 . 5! - . 3' x 1~ _7 ."),
    ("Slap: first steps", 4.0, "1! - 8* . 1 x 8* . 1! - 8* . 1 x 7* 8*"),
    ("Slap: gallop", 4.0, "1! x 8* 1 x 8* 1 x 1! x 8* 1 x 7* 5 x"),
    ("Slap: party", 4.0, "1! . x 8* . 1 x 7* 8~ . x 1 3~ 4 x 8*"),
    ("Slap: machine", 4.0, "1! x 8* x 1 x 8* x 1! x 7* 8~ x 5 7* x"),
    ("Slap: answer", 8.0, "1! . . x 8* . 1 . x 1 . 7* 8~ . . . 1! . . x 8* . 1 . 3 4~ x 5 7* 8~ x ."),
    ("Slap: triplets", 4.0, "1! x 8* 1 x 8* 1 x 7* 1 3~ 4"),
    ("Slap: swamp", 4.0, "1! . x 1 7* . 8* . x 1 x 3 4* . 5* ."),
    ("Slap: thumb up and down", 4.0, "1! x x 8* x x 1 x 8* x x 1 x x 8* 7*"),
    ("Slap: slow", 4.0, "1! - - x 8* - . 1 . x 5 - 7* 8~ - ."),
    ("Disco: octaves", 4.0, "1! . 8 . 1 . 8 . 1! . 8 . 1 . 8 ."),
    ("Disco: sixteenth", 4.0, "1! 1 8 1 1 1 8 1 1! 1 8 1 5 5 7 8"),
    ("Disco: good night", 8.0, "1! . . . 1 . . . 1 . . 5 7 . 8 . 8! . . 7 . 5 . x 3 . 4 . #4~ 5 . ."),
    ("Disco: strings above", 4.0, "1! . 8 8 _7 . 7 . 1! . 8 . 5 . 6 7"),
    ("Disco: walking octaves", 8.0, "1! . 8 . 1 . 8 . 2 . 9 . 2 . 9 . 3 . 8 . 3 . 8 . 5 . 5 . 6 . 7 ."),
    ("Disco: busy", 4.0, "1! x 8 1 x 1 8 x 5! x 5 8 x 7 8 x"),
    ("Blues: shuffle", 4.0, "1! - 1 3 - 3 5 - 5 6 - 5"),
    ("Blues: boogie", 4.0, "1! - 3 5 - 6 8 - 6 5 - 3"),
    ("Blues: slow", 4.0, "1! - - 1 - 3 5 - - 6 - 5"),
    ("Blues: Texas", 4.0, "1! - 1 8 - 8 7 - 7 5 - 5"),
    ("Blues: box", 4.0, "1! - - 8 - - 7 - - 5 - -"),
    ("Blues: twelve eight", 4.0, "1! - 1 1 - 3 4 - #4 5 - 3"),
    ("Blues: rumba", 4.0, "1! - - 3 - - 5 - 1 - - 3 5 - 6 -"),
    ("Blues: stop time", 4.0, "1! - . . . . . . . 5 7 8"),
    ("Country: two beat", 4.0, "1! - - - . . . . 5 - - - . . . ."),
    ("Country: walk up", 4.0, "1! - - - 5 - - - 1! - - - 2 - 3 -"),
    ("Country: train", 4.0, "1! - 1 - 5 - 5 - 1! - 1 - _5 - _5 -"),
    ("Country: waltz", 3.0, "1! - - - . . . . 5 - . ."),
    ("Country: ballad", 4.0, "1! - - - - - 3 - 5 - - - - - 6 -"),
    ("Jazz: walking", 4.0, "1! - - - 3 - - - 5 - - - 6 - - -"),
    ("Jazz: walking further", 8.0, "1! - - - 2 - - - 3 - - - 5 - - - 8! - - - 7 - - - 6 - - - b6 - - -"),
    ("Jazz: walking with skips", 4.0, "1! - - 3 - x 5 - - 6 - b6"),
    ("Jazz: in two", 4.0, "1! - - - - - - - 5 - - - - - #4 -"),
    ("Jazz: waltz", 3.0, "1! - - - 3 - - - 5 - - -"),
    ("Jazz: pedal", 4.0, "1! - - 1 - - - - 1 - - - 1 - - -"),
    ("Jazz: modal", 8.0, "1! - - 5 - - 8 - - - - - . . . . 1! - - 5 - - 9 - 8 - - - . . . ."),
    ("Jazz: walking down", 8.0, "8! - - - 7 - - - 6 - - - 5 - - - 4! - - - 3 - - - 2 - - - b2 - - -"),
    ("Jazz: chromatic", 4.0, "1! - - - 3 - - - 4 - - - #4 - - -"),
    ("Jazz: five", 5.0, "1! - - - 5 - 1 - - - 5 - - - - - 8 - - -"),
    ("Jazz: fast", 4.0, "1! - 2 - 3 - 5 - 6 - 5 - 3 - 2 -"),
    ("Swing: manouche", 4.0, "1! - . . 5 - . . 3 - . . 5 - . ."),
    ("Reggae: one drop", 4.0, ". . . . 1 - 1 - 3! - - - 5 - - -"),
    ("Reggae: roots", 8.0, "1! - - - . . 1 - 3 - 5 - . . . . . . 1 - 1 - _7 - _5 - - - . . . ."),
    ("Reggae: stepper", 4.0, "1! - 1 - 3 - 5 - 8! - 5 - 3 - . ."),
    ("Reggae: heavy", 4.0, "1! - - - . . 5 5 1 - - - . . . ."),
    ("Reggae: lovers", 4.0, "1! - . 1 3 - 5 - . . 6 - 5 - 3 -"),
    ("Dub", 8.0, "1! - - - - - . . . . . . 1 - 1 - _7 - - - _5 - - - . . . . . . . ."),
    ("Ska: walking", 4.0, "1! - 1 - 3 - 3 - 5 - 5 - 6 - 5 -"),
    ("Bossa nova", 4.0, "1! - - - - - 5 - 5 - - - - - 1 -"),
    ("Samba", 4.0, "1! - - 5 5 - - 1 1! - - 5 5 - - 1"),
    ("Son montuno", 4.0, ". . . . . . 5 - - - . . 8 - - -"),
    ("Cha cha", 4.0, "1! - - - . . 5 - 8 - 5 - . . . ."),
    ("Bolero", 4.0, "1! - - - - - - - 5 - - - 8 - - -"),
    ("Reggaeton", 4.0, "1! - - 1 - - 5 - 1! - - 1 - - 8 -"),
    ("Afro: two against three", 4.0, "1! - 8 5 - 8 1 - 8 5 - 8"),
    ("Afro: highlife", 4.0, "1! - 3 5 - 3 6 - 5 - 3 5 - 3 2 -"),
    ("Metal: chug", 4.0, "1! 1 1 . 1! 1 1 . 1! 1 1 1 b2 1 b2 1"),
    ("Metal: doom", 8.0, "1! - - - - - - - - - - - b2/ - - - 1! - - - - - - - b5 - - - 4 - b3 -"),
    ("Metal: triplets", 4.0, "1! 1 1 1! 1 1 1! 1 1 b3! b3 b2"),
    ("Metal: progressive", 3.5, "1! . 1 8 . 1 5 1! . 1 b7 . b6 5"),
    ("Metal: gallop", 4.0, "1! - 1 1 1 - 1 1 b3! - b3 b3 b2 - b2 b2"),
    ("Metal: breakdown", 8.0, "1! . . 1 . . 1 . . . . . 1 1 . . 1! . . 1 . . 1 . b2 - - - . . . ."),
    ("Electro: off the beat", 4.0, ". . 1! - . . 1! - . . 1! - . . 1! -"),
    ("Electro: rolling", 4.0, ". 1 1 1 . 1 1 1 . 1 1 1 . 1 1 8"),
    ("Electro: acid", 4.0, "1! 1 8/ 1 b3 1 1 b7 1! 8/ 1 1 5 1 b2 1"),
    ("House: deep", 4.0, "1! - . . . 1 . 8 . . 7 - . 5 . ."),
    ("House: organ", 4.0, ". . 1 . . 1 . . 8 . . 7 . . 5 ."),
    ("Hip hop: dusty", 4.0, "1! - - . . . . 1 . . 1 - _7 - . ."),
    ("Hip hop: low", 8.0, "1! - - - - - - - . . . 1 . . 1 - 5/ - - - - - . . . . . . _7 - _7 -"),
    ("Hip hop: jazzy", 8.0, "1! - - - . . 3 - 5 - - - . . . . 6! - - - . . 5 - 3 - - - 2~ - . ."),
    ("Balkan: seven", 3.5, "1! - 5 - 8 - 5 1! - 5 - 8 - 5"),
    ("Balkan: nine", 4.5, "1! - 5 - 1 - 5 - 1 - 5 - 8 - 7 - 5 -"),
    ("Balkan: valle", 3.0, "1! - 5 1 - 5 1! - 5 - 7 -"),
    ("Balkan: eleven", 5.5, "1! - 5 - 1 - 5 - 8! - 5 - 3 - 1 - 5 - 1 - 7 -"),
    ("Bluegrass", 4.0, "1! - . . 5 - . . 1 - . . _5 - _6 _7"),
    ("Dancehall", 4.0, "1! - - 1 - - 1 - . . 5 - 7 - 8 -"),
    ("Salsa: tumbao", 4.0, ". . . 1 - - 5 - . . . 8 - - 8 -"),
    ("Tango", 4.0, "1! - - - 5 - - - 1! - - - 5 - 5 5"),
    ("Milonga", 4.0, "1! - - 5 - - 8 - 1! - - 5 - - 5 -"),
    ("Cumbia", 4.0, "1! - - - 5 - 8 - 1! - - - 5 - 3 -"),
    ("Baiao", 4.0, "1! - - 1 - - 5 - 1 - - 1 - - 5 -"),
    ("Songo", 4.0, "1! . . 5 . . 8 . . . 7 . 5 . . 1"),
    ("Drum and bass: rolling", 4.0, "1! - - . . . 1 . . 1 - . b3~ - 1 ."),
    ("Dubstep: half", 4.0, "1! - - - - - - - b2/ - - - 1 1 1 ."),
    ("Trance: triplets", 4.0, ". 1 1 . 1 1 . 1 1 . 1 8"),
    ("Techno: one note", 4.0, "1! 1' 1' 1 1' 1' 1 1' 1! 1' 1 1' 1' 1 1' 8'"),
    ("Greek: seven", 3.5, "1! - - 5 - - 8 - - - 5 - - -"),
    ("Klezmer", 4.0, "1! - - - 5 - - - 1 - 1 - b2 - 3 -"),
    ("Musette", 3.0, "1! - - - . . . . . . . ."),
    ("Drawn melody: slides", 8.0, "1! - - - 5/ - - - - - 6~ 5~ 3 - - - 1! - - - 9/ - - - 8~ - 7 - 5 - - -"),
];

pub const NAMES: &[&str] = &{
    let mut out = [""; GROOVES.len() + 1];
    out[0] = "Drawn by hand";
    let mut i = 0;
    while i < GROOVES.len() {
        out[i + 1] = GROOVES[i].0;
        i += 1;
    }
    out
};

pub const VARIATIONS: &[&str] = &["As it is", "Sparse", "Busy", "Roots only", "Octave jumps", "Ghosts between", "Fill at the end"];

/// How a step is played.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum How {
    #[default]
    Rest,
    Hold,
    Note,
    Short,
    Ghost,
    Pop,
    Tie,
    Slide,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Step {
    pub how: How,
    /// Semitones above the root in a scale with neither a third nor a seventh of its own.
    pub semis: i8,
    /// 3 or 7 if the chord decides.
    pub open: u8,
    pub loud: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub steps: [Step; STEPS],
    pub n: usize,
    pub beats: f32,
}

pub fn read(g: &Groove) -> Line {
    let mut line = Line { steps: [Step::default(); STEPS], n: 0, beats: g.1 };
    for word in g.2.split_whitespace().take(STEPS) {
        line.steps[line.n] = step(word);
        line.n += 1;
    }
    line
}

fn step(word: &str) -> Step {
    let mut s = Step { how: How::Note, ..Step::default() };
    match word {
        "." => return Step::default(),
        "-" => return Step { how: How::Hold, ..s },
        "x" => return Step { how: How::Ghost, ..s },
        _ => {}
    }
    let (mut below, mut shift, mut own) = (false, 0, false);
    for c in word.chars() {
        match c {
            '_' => below = true,
            'b' => {
                shift = -1;
                own = true
            }
            '#' => {
                shift = 1;
                own = true
            }
            'n' => own = true,
            '1'..='9' => {
                let d = c as usize - '1' as usize;
                s.semis = [0, 2, 4, 5, 7, 9, 11, 12, 14][d] + shift;
                if !own && (d == 2 || d == 6) {
                    s.open = d as u8 + 1;
                }
            }
            '!' => s.loud = true,
            '*' => s.how = How::Pop,
            '~' => s.how = How::Tie,
            '/' => s.how = How::Slide,
            '\'' => s.how = How::Short,
            _ => {}
        }
    }
    if below {
        s.semis -= 12;
    }
    s
}

impl Line {
    /// Step `i` in one of the variations.
    pub fn vary(&self, i: usize, how: usize) -> Step {
        let s = self.steps[i];
        let per = (self.n as f32 / self.beats).round().max(1.0) as usize;
        let on_beat = i.is_multiple_of(per);
        let note = |semis: i8, how: How| Step { how, semis, open: 0, loud: false };
        match how {
            1 => {
                if on_beat || s.loud || s.how == How::Hold {
                    s
                } else if s.how == How::Rest {
                    s
                } else {
                    Step { how: How::Rest, ..s }
                }
            }
            2 => match s.how {
                How::Hold | How::Rest if per == 4 && i % 4 == 2 => note(0, How::Note),
                How::Hold | How::Rest if per == 4 && i % 4 == 3 && i + 4 > self.n => note(12, How::Note),
                How::Rest if i % 2 == 1 => Step { how: How::Ghost, ..s },
                _ => s,
            },
            3 => match s.how {
                How::Rest | How::Hold | How::Ghost => s,
                h => {
                    Step { how: if matches!(h, How::Tie | How::Slide | How::Pop) { How::Note } else { h }, semis: 0, open: 0, loud: s.loud }
                }
            },
            4 => {
                if !on_beat && matches!(s.how, How::Note | How::Short) && s.semis == 0 {
                    Step { semis: 12, ..s }
                } else {
                    s
                }
            }
            5 => {
                if matches!(s.how, How::Rest | How::Hold) && i % 2 == 1 {
                    Step { how: How::Ghost, ..s }
                } else {
                    s
                }
            }
            6 if i + per >= self.n => {
                let run = [0i8, 4, 5, 7, 9, 10, 12, 14];
                let k = i + per - self.n;
                Step {
                    how: if k % 2 == 1 { How::Tie } else { How::Note },
                    semis: run[(k * 2) % 8],
                    open: if k == 2 { 3 } else { 0 },
                    loud: k == 0,
                }
            }
            _ => s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_can_be_read() {
        for g in GROOVES {
            let words = g.2.split_whitespace().count();
            assert!(words <= STEPS, "{}", g.0);
            let per = words as f32 / g.1;
            assert!((per - 3.0).abs() < 0.01 || (per - 4.0).abs() < 0.01, "{}: {words} steps in {} beats", g.0, g.1);
            for w in g.2.split_whitespace() {
                assert!(w.chars().all(|c| "123456789.-x_b#n!*~/'".contains(c)), "{}: {w}", g.0);
            }
        }
        for (k, g) in GROOVES.iter().enumerate() {
            assert!(GROOVES[..k].iter().all(|h| h.0 != g.0), "{} is there twice", g.0);
        }
        println!("{} lines, {} with their variations", GROOVES.len(), GROOVES.len() * VARIATIONS.len());
    }
}

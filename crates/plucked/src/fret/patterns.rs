//! What the right hand can play by itself. One sign is a sixteenth, or an eighth in the grooves
//! with three.
//!
//! `D d U u` strong and soft strokes down and up, `M m n` with the palm on the strings, `X x` dead
//! strokes down and up, `B A` the bass and the other bass, `1 2 3 4` single strings from the top,
//! `q w e` the bass with string 1, 2 or 3, `c C` the top three without and with the bass, `S` stop.

/// Name, quarter notes from beginning to end, and the strokes.
pub type Groove = (&'static str, f32, &'static str);

pub const STEPS: usize = 32;
/// Signs in the order in which the drawn pattern stores them.
pub const SIGNS: &[u8] = b".DdUuMmnXxBA1234qwecCS";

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

pub const GROOVES: &[Groove] = &[
    // Songs around the fire
    ("Folk: campfire", 4.0, "D...D.u...u.D.u."),
    ("Folk: quarters", 4.0, "D...d...D...d..."),
    ("Folk: eighths", 4.0, "D.d.D.d.D.d.D.d."),
    ("Folk: down and up", 4.0, "D.u.D.u.D.u.D.u."),
    ("Folk: island", 4.0, "D...D.u...u.D.uu"),
    ("Folk: train", 4.0, "B.uuD.uuA.uuD.uu"),
    ("Folk: boom chick", 4.0, "B...D...A...D..."),
    ("Folk: boom chicka", 4.0, "B...D.u.A...D.u."),
    ("Folk: waltz", 3.0, "B...D...D..."),
    ("Folk: waltz with ups", 3.0, "B...D.u.D.u."),
    ("Folk: jig", 2.0, "D.uD.u"),
    ("Folk: reel", 4.0, "DudUDuduDudUDudu"),
    ("Folk: old reliable", 4.0, "D...D.u.D.u.D.u."),
    ("Folk: ballad in three", 3.0, "D.....D.D.u."),
    ("Folk: slip jig", 3.0, "D.uD.uD.u"),
    ("Folk: polka", 2.0, "B.D.A.Du"),
    ("Folk: march", 4.0, "B...D.D.A...D.D."),
    ("Folk: air", 3.0, "C.....c...c."),
    ("Folk: rowing", 3.0, "D...d.D.d.u."),
    // Pop
    ("Pop: radio", 4.0, "D...D..uD.u.D.u."),
    ("Pop: big chorus", 4.0, "D.d.D.duD.d.D.du"),
    ("Pop: pushed", 4.0, "D..D..D.D..D..u."),
    ("Pop: ballad", 4.0, "D.......d...D.u."),
    ("Pop: sixteenths", 4.0, "D.duD.duD.duD.du"),
    ("Pop: Scandinavian", 4.0, "M.m.M.m.M.m.D.u."),
    ("Pop: holding back", 4.0, "D.....u...u.D..."),
    ("Pop: summer", 4.0, "D..uX.u..uD.X.u."),
    ("Pop: two bars", 8.0, "D...D.u...u.D.u.D...D.u.D.uuD.u."),
    ("Pop: off the beat", 4.0, "..D...D...D...Du"),
    ("Pop: threes", 4.0, "D..D..D..D..D.D."),
    ("Pop: hits on the wood", 4.0, "D...X.u.D.u.X.u."),
    ("Pop: acoustic duo", 4.0, "D.duX.duD.duX.du"),
    ("Pop: six eight", 3.0, "D.d.d.D.d.du"),
    ("Pop: lots of air", 8.0, "D...........u.D.D.....D........."),
    ("Pop: tapping foot", 4.0, "D.xuX.xu.uxuX.xu"),
    // Rock
    ("Rock: eighths", 4.0, "D.D.D.D.D.D.D.D."),
    ("Rock: palm eighths", 4.0, "M.m.m.m.M.m.m.m."),
    ("Rock: chug and hit", 4.0, "M.m.D...M.m.D..."),
    ("Rock: open and shut", 4.0, "D.m.m.D.m.m.D.m."),
    ("Rock: stadium", 4.0, "D...X.D...D.X..."),
    ("Rock: stop and go", 4.0, "D.S.D.S.D.D.S..."),
    ("Rock: driving", 4.0, "D.duDuduD.duDudu"),
    ("Rock: punk", 4.0, "DDDDDDDDDDDDDDDD"),
    ("Rock: gallop", 4.0, "M.mmM.mmM.mmM.mm"),
    ("Rock: reversed gallop", 4.0, "Mmm.Mmm.Mmm.Mmm."),
    ("Rock: slow and heavy", 4.0, "D.......D..D...."),
    ("Rock: syncopated", 4.0, "D..D..D...D.D..."),
    ("Rock: riff with rests", 4.0, "M.mmS.D.M.mmS.D."),
    ("Rock: shuffle", 4.0, "D.uD.uD.uD.u"),
    ("Rock: half time", 4.0, "D.......X.....D."),
    ("Rock: triplets", 4.0, "MmmMmmMmmMmm"),
    ("Rock: breakdown", 8.0, "M..M..M.....M.M...M..M..M.S....."),
    ("Rock: tremolo", 4.0, "DuDuDuDuDuDuDuDu"),
    ("Rock: hardcore", 4.0, "D.DuD.DuD.DuD.Du"),
    ("Rock: garage", 4.0, "D...D.xxu.uDD.xx"),
    ("Rock: power pop", 4.0, "D.D.d.D.D.D.d.D."),
    ("Rock: riff over two bars", 8.0, "M.m.D..M.m.D..m.M.m.D..D..D.S..."),
    ("Rock: in seven", 3.5, "M.m.D.M.m.D.D."),
    ("Rock: chug between the beats", 4.0, "m.M.m.MMm.M.m.MM"),
    // Blues and country
    ("Blues: shuffle", 4.0, "B.uD.uA.uD.u"),
    ("Blues: palm shuffle", 4.0, "M.mM.mM.mM.m"),
    ("Blues: slow", 4.0, "D..d.uD..d.u"),
    ("Blues: Texas", 4.0, "X.uD.uX.uD.u"),
    ("Blues: twelve eight", 4.0, "DddDddDddDdu"),
    ("Blues: Chicago", 4.0, "B.uX.uA.uX.u"),
    ("Blues: boogie", 4.0, "B.BD.uA.AD.u"),
    ("Blues: rumba", 4.0, "B..D..A.D..D..D."),
    ("Country: two step", 4.0, "B...D.uuA...D.uu"),
    ("Country: road", 4.0, "B.d.D.duA.d.D.du"),
    ("Country: outlaw", 4.0, "B...X.u.A...X.u."),
    ("Country: fast bluegrass", 4.0, "B.D.A.D.B.D.A.Du"),
    ("Country: train", 4.0, "BxXuAxXuBxXuAxXu"),
    ("Country: waltz", 3.0, "B...D.u.A.D."),
    ("Country: honky tonk", 4.0, "B..D.uA..D.u"),
    ("Country: ballad", 4.0, "B.....D.A...D.u."),
    // Funk, soul
    ("Funk: on the one", 4.0, "D.xxXxu.XxXuXxxx"),
    ("Funk: scratch", 4.0, "XxDuXxXuXxDuXxXu"),
    ("Funk: chicken", 4.0, "XxXuXxDxXuXxXuXx"),
    ("Funk: sixteen", 4.0, "DxXuXxDuXuXxDuXx"),
    ("Funk: disco", 4.0, "XxDuXxDuXxDuXxDu"),
    ("Funk: thin", 4.0, "....D......uD..."),
    ("Funk: clav", 4.0, "D.xuxxDxxuxxDxuX"),
    ("Funk: on two and four", 4.0, "XxXxDxXuXxXxDuXx"),
    ("Funk: two bars", 8.0, "DxXuXxXxXxDuXxXxDxXuXxDxXuXxXuDu"),
    ("Funk: slinky", 4.0, "..xuX.xu..xuX.Du"),
    ("Funk: late night", 4.0, "D.....xuX...xuX."),
    ("Soul: two and four", 4.0, "....D.......D..."),
    ("Soul: sweet", 4.0, "D.....u.X.u...u."),
    ("Neo soul", 4.0, "D..u..x.X..uD.x."),
    ("Motor town", 4.0, "d.d.D.d.d.d.D.d."),
    ("Soul: ballad", 4.0, "C..c.cC..c.c"),
    ("Soul: Memphis", 4.0, "D...X...D.D.X..."),
    ("Soul: up strokes", 4.0, "..u...u...u...uu"),
    ("Hip hop: lazy", 4.0, "D......uX..u.D.."),
    ("Hip hop: chopped", 4.0, "D..S..D.S.D.S..."),
    // Caribbean, Latin
    ("Reggae: skank", 4.0, "....DS......DS.."),
    ("Reggae: double skank", 4.0, "....Du......Du.."),
    ("Reggae: off beat", 4.0, "..D...D...D...D."),
    ("Ska", 4.0, "..U...U...U...U."),
    ("Calypso", 4.0, "D..D..u.D..D..u."),
    ("Reggaeton", 4.0, "D..D..D.D..D..D."),
    ("Bossa nova", 8.0, "C..c..c.B..c.c..C..c..c.B.c...c."),
    ("Samba", 4.0, "C.cc.c.cB.c.cc.c"),
    ("Rumba", 4.0, "D..uX.duD..uX.du"),
    ("Bolero", 4.0, "D.uuD.u.D.u.D.u."),
    ("Cha cha", 4.0, "D...D.u.D...DuD."),
    ("Son", 4.0, "B..c..c.A.c...c."),
    ("Tango", 4.0, "D...D...D...D.uu"),
    ("Habanera", 2.0, "D..uD.d."),
    ("Reggae: bubble", 4.0, "..uu..uu..uu..uu"),
    ("Dancehall", 4.0, "D..D..D...D..D.."),
    ("Cumbia", 4.0, "D...x.uuD...x.uu"),
    ("Merengue", 4.0, "D.duD.uuD.duDuDu"),
    ("Montuno", 4.0, "B.c..c.cA.c..c.c"),
    ("Bachata", 4.0, "B.2.1.2.B.2.X.2."),
    ("Mambo", 4.0, "D.D..D.D..D.D.D."),
    ("Choro", 4.0, "B.c.cc.cA.c.cc.c"),
    ("Baiao", 4.0, "B..B..c.B..B..cc"),
    ("Milonga", 4.0, "B..c..c.A..c..c."),
    ("Huapango", 3.0, "D.uuD.X.D.u."),
    ("Rumba: fan", 4.0, "D..uX.duX.duX.du"),
    // Spain, France, Balkan
    ("Flamenco: tangos", 4.0, "X...D.u.D.uuD.u."),
    ("Flamenco: buleria", 6.0, "D.D.X.D.D.X.D.X.D.X.D.X."),
    ("Flamenco: solea", 6.0, "d.d.Dud.d.D.d.D.d.D.d.D."),
    ("Flamenco: seguiriya", 6.0, "D...D...D.....D.....D..."),
    ("Flamenco: fandango", 3.0, "DuDuD.D.D.D."),
    ("Greek: nine slow beats", 4.5, "B.D.B.D.B.D.B.D.D."),
    ("Greek: seven", 3.5, "B.D.D.B.D.B.D."),
    ("Greek: two four", 2.0, "B.D.A.D."),
    ("Swing: pump", 4.0, "D...X...D...X..."),
    ("Swing: rapid", 4.0, "DuD.X.u.DuD.X.u."),
    ("Balkan: seven", 3.5, "D.uuD.u.D.u.D."),
    ("Balkan: nine", 4.5, "D.u.D.u.D.u.D.uuD."),
    ("Balkan: five", 2.5, "D.u.D.uuD."),
    ("Balkan: valle", 3.0, "D.uD.uD.u.D."),
    ("Balkan: eleven", 5.5, "D.u.D.u.D.uuu.D.u.D.u."),
    ("Balkan: shota", 4.0, "D.uuD.u.D.uuD.u."),
    // Jazz
    ("Jazz: four in the bar", 4.0, "d...D...d...D..."),
    ("Jazz: Charleston", 4.0, "D.....D........."),
    ("Jazz: comping", 8.0, "..D.....D.....D.......D...D....."),
    ("Jazz: walking", 4.0, "B..cA..cB..cA..c"),
    ("Jazz: ballad", 4.0, "C.......c.....c."),
    ("Jazz: waltz", 3.0, "d.....D...d."),
    ("Jazz: five", 5.0, "D.....D.....D...D..."),
    ("Jazz: up tempo", 4.0, "..D....D..D....D"),
    // Picked with the fingers
    ("Fingers: up and down", 4.0, "B.3.2.1.2.3.2.3."),
    ("Fingers: sixteenths", 4.0, "B321A321B321A321"),
    ("Fingers: ballad", 4.0, "q.3.2.3.w.3.2.3."),
    ("Fingers: alternating thumb", 4.0, "B.2.A.1.B.3.A.2."),
    ("Fingers: thumb and pinch", 4.0, "q.2.A.1.B.3.A.2."),
    ("Fingers: folk triplets", 4.0, "B32123A32123"),
    ("Fingers: six eight", 3.0, "B.3.2.1.2.3."),
    ("Fingers: harp", 4.0, "B4321234A4321234"),
    ("Fingers: lullaby", 3.0, "B...3.2.1.2."),
    ("Fingers: pluck and wait", 4.0, "C.......c...c..."),
    ("Fingers: bell", 4.0, "q...3.1.w...3.1."),
    ("Fingers: study", 4.0, "B.1.2.1.3.1.2.1."),
    ("Fingers: tremolo", 4.0, "B111A111B111A111"),
    ("Fingers: hybrid", 4.0, "B..c.3c.A..c.3c."),
    ("Fingers: rolling", 4.0, "B32A32B321B321A3"),
    ("Fingers: open sky", 8.0, "B...3...2...1...2.......3...2..."),
    ("Fingers: waltz", 3.0, "B...c...c..."),
    ("Fingers: ragtime", 4.0, "q.2.A13.B2.1A.3."),
    ("Fingers: cascades", 4.0, "B432143212341234"),
    ("Fingers: triplets both ways", 4.0, "B32A23B21A12"),
    ("Fingers: in five", 2.5, "B.3.2.1.2."),
    ("Fingers: in seven", 3.5, "B.3.2.A.3.2.1."),
    ("Fingers: baroque", 4.0, "B132B132A132A132"),
    ("Fingers: cradle", 3.0, "B.3.1.2.1.3."),
    ("Fingers: drone", 4.0, "B.B.1.B.2.B.3.B."),
    ("Fingers: old time", 4.0, "B...1.3.B.2.1.3."),
    ("Fingers: pinch in three", 3.0, "q...2.3.1.2."),
];

pub const VARIATIONS: &[&str] = &["As it is", "Sparse", "Busy", "Palm muted", "Hits on 2 and 4", "Fill at the end", "Stops"];

/// The sign at step `i` of `n` in one of seven variations.
pub fn vary(sign: u8, i: usize, n: usize, beats: f32, how: usize) -> u8 {
    let per_beat = (n as f32 / beats).round().max(1.0) as usize;
    let picked = matches!(sign, b'1'..=b'4' | b'q' | b'w' | b'e');
    match how {
        1 => {
            if i.is_multiple_of(per_beat) || sign.is_ascii_uppercase() {
                sign
            } else {
                b'.'
            }
        }
        2 if sign == b'.' => {
            if per_beat == 4 && i % 2 == 0 {
                b'd'
            } else if per_beat == 4 && i % 4 == 3 {
                b'u'
            } else if per_beat == 3 {
                b'u'
            } else {
                b'.'
            }
        }
        3 => match sign {
            b'D' => b'M',
            b'd' => b'm',
            b'U' | b'u' => b'n',
            s => s,
        },
        4 if i.is_multiple_of(per_beat) && (i / per_beat) % 2 == 1 => b'X',
        5 if i + per_beat >= n => {
            if picked {
                [b'3', b'2', b'1', b'2'][i % 4]
            } else if i % 2 == 0 {
                b'D'
            } else {
                b'U'
            }
        }
        6 => {
            if i == 0 {
                b'D'
            } else if i == per_beat {
                b'S'
            } else if i > per_beat {
                b'.'
            } else {
                sign
            }
        }
        _ => sign,
    }
}

/// Signs of a groove; bars are not marked.
pub fn steps(which: usize) -> (&'static [u8], f32) {
    let (_, beats, s) = GROOVES[which.min(GROOVES.len() - 1)];
    (s.as_bytes(), beats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_groove_can_be_read() {
        for (name, beats, s) in GROOVES {
            assert!(s.bytes().all(|c| SIGNS.contains(&c)), "{name}");
            assert!(s.len() <= STEPS, "{name}");
            let same = GROOVES.iter().filter(|g| g.1 == *beats && g.2 == *s).count();
            assert!(same == 1, "{name} is there twice");
            let per_beat = s.len() as f32 / beats;
            assert!([3.0, 4.0].contains(&per_beat), "{name}: {per_beat}");
        }
        println!("{} grooves, {} with their variations", GROOVES.len(), GROOVES.len() * VARIATIONS.len());
    }
}

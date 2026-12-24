//! Grooves from many places, written as the hands play them. Eight lanes, one for each
//! instrument. O open, S slap, B bass, M mute, T tip; small letters are soft, `.` is a rest.
//! What the five strokes are called on each instrument is in [`super::hands`].

pub const LANES: usize = 8;
pub const STEPS: usize = 64;
/// Behind the steps: how many there are, and how many of them make a beat.
pub const LEN: usize = LANES * STEPS;
pub const UNIT: usize = LEN + 1;
pub const SIZE: usize = LEN + 2;
/// The main part, and the one for the change at the end.
pub const TABLES: [&str; 2] = ["ga", "gb"];

/// The lanes and what usually lies there.
pub const LEAD: usize = 0;
pub const SECOND: usize = 1;
pub const HIGH: usize = 2;
pub const DEEP: usize = 3;
pub const WOOD: usize = 4;
pub const SEEDS: usize = 5;
pub const CLAP: usize = 6;
pub const MORE: usize = 7;

/// A step as it is kept in a table: 0 is a rest, then 1 + stroke + 5 × strength (0 to 2).
pub fn step(stroke: usize, strength: usize) -> f32 {
    (1 + stroke.min(4) + 5 * strength.min(2)) as f32
}

/// Stroke and strength, if it is not a rest.
pub fn read(x: f32) -> Option<(usize, usize)> {
    let k = x as i32 - 1;
    (0..15).contains(&k).then(|| (k as usize % 5, k as usize / 5))
}

pub struct Groove {
    pub name: &'static str,
    pub place: &'static str,
    /// Steps in a beat.
    pub unit: usize,
    /// Swing that belongs to it, and the tempo it is usually played at.
    pub tempo: f32,
    pub main: &'static [(usize, &'static str)],
    /// The change at the end. Lanes that are missing go on as before.
    pub turn: &'static [(usize, &'static str)],
}

const fn g(
    name: &'static str,
    place: &'static str,
    unit: usize,
    tempo: f32,
    main: &'static [(usize, &'static str)],
    turn: &'static [(usize, &'static str)],
) -> Groove {
    Groove { name, place, unit, tempo, main, turn }
}

pub static GROOVES: &[Groove] = &[
    // Two bars in eighths, with the clave.
    g(
        "Tumbao",
        "Cuba",
        2,
        186.0,
        &[
            (LEAD, "mtStmtOOmtStmtOO"),
            (SECOND, "...........OO..."),
            (HIGH, "SttmOttmSttmOttm"),
            (WOOD, "O..O..O...O.O..."),
            (SEEDS, "OtOtOtOtOtOtOtOt"),
            (MORE, "O.mmO.mmO.mmO.mm"),
        ],
        &[(LEAD, "mtStmtOOmSSSOOOO"), (SECOND, "...........O.O.O")],
    ),
    g(
        "Son montuno",
        "Cuba",
        2,
        168.0,
        &[
            (LEAD, "mtStmtOOmtStmtOO"),
            (SECOND, ".......O.......O"),
            (HIGH, "SttmSttmSttmSttm"),
            (DEEP, "...B..B....B..B."),
            (WOOD, "..O.O...O..O..O."),
            (SEEDS, "OtOtOtOtOtOtOtOt"),
        ],
        &[(HIGH, "SOSOtOSOSOSOOOSS")],
    ),
    g(
        "Guaguanco",
        "Cuba",
        4,
        104.0,
        &[
            (LEAD, "t.St.OtO"),
            (SECOND, "B...O...B..O...."),
            (DEEP, "....B.......B..."),
            (WOOD, "O..O...O..O.O..."),
            (SEEDS, "O...O...O...O..."),
            (CLAP, "O.OO.O.OO.OO.O.O"),
        ],
        &[(LEAD, "S.SOtOSSO.SOSOOO")],
    ),
    g(
        "Columbia",
        "Cuba",
        3,
        116.0,
        &[
            (LEAD, "S.OSt.S.OOt."),
            (SECOND, "B..O..B..O.O"),
            (DEEP, "......B....."),
            (WOOD, "O.O.OO.O.O.O"),
            (SEEDS, "O..O..O..O.."),
            (CLAP, "O.OO.OO.O.O."),
        ],
        &[(LEAD, "SSOOSSOOSSOO")],
    ),
    g(
        "Bembe",
        "Cuba",
        3,
        120.0,
        &[(LEAD, "S.tO.OS.tOO."), (SECOND, "..OO....OO.."), (DEEP, "B.....B.O..."), (WOOD, "O.O.OO.O.O.O"), (SEEDS, "O.tO.tO.tO.t")],
        &[(LEAD, "SOOSOOSOSOSO"), (DEEP, "B.O.B.O.B.O.")],
    ),
    g(
        "Cha-cha",
        "Cuba",
        4,
        120.0,
        &[
            (LEAD, "m.t.S.t.m.t.O.O."),
            (HIGH, "S.t.m.t.S.t.O.t."),
            (WOOD, "O...O...O...O..."),
            (SEEDS, "O.t.O.t.O.t.O.t."),
            (MORE, "O...m.m.O...m.m."),
        ],
        &[(LEAD, "m.t.S.t.O.OOO.O."), (HIGH, "S.t.m.t.SOSOSOSO")],
    ),
    g(
        "Bolero",
        "Cuba",
        4,
        84.0,
        &[(LEAD, "m.t.S.t.m.O.O.O."), (HIGH, "S.ttm.t.S.t.m.t."), (SEEDS, "O.tmO.t.O.t.O.t.")],
        &[(HIGH, "S.ttm.t.SttSttSO")],
    ),
    g(
        "Mozambique",
        "Cuba",
        4,
        112.0,
        &[
            (LEAD, "S.S.O.OSS.S.OO.O"),
            (SECOND, "..O...OO..O...OO"),
            (DEEP, "B.....B...B....."),
            (WOOD, "O.O.O.OO.O.O.OO."),
            (SEEDS, "OtOtOtOtOtOtOtOt"),
        ],
        &[(LEAD, "SOSOSOOSSSOOSSOO")],
    ),
    g(
        "Bomba",
        "Puerto Rico",
        4,
        96.0,
        &[(LEAD, "B..OS.O.B..OS.O."), (SECOND, "B...S.OOB...S.OO"), (WOOD, "O.OO.OO.O.OO.OO."), (SEEDS, "O...O...O...O...")],
        &[(LEAD, "S.SOSOSSO.SOOOSS")],
    ),
    g(
        "Merengue",
        "Dominican Republic",
        4,
        132.0,
        &[(LEAD, "S.OOS.OOS.OOSOOO"), (DEEP, "B...B...B...B.B."), (MORE, "O.mmO.mmO.mmO.mm"), (WOOD, "O...O...O...O...")],
        &[(LEAD, "SOOOSOOOSSSSOOOO")],
    ),
    g(
        "Reggae hands",
        "Jamaica",
        4,
        76.0,
        &[
            (LEAD, "o.t.S.t.o.tOS.t."),
            (SECOND, "O..O....O..O...."),
            (DEEP, "........B......."),
            (WOOD, "............O..."),
            (SEEDS, "t.OtS.Ott.OtS.Ot"),
            (CLAP, "........O......."),
        ],
        &[(LEAD, "o.t.S.tOO.OOSOOO")],
    ),
    g(
        "Nyabinghi",
        "Jamaica",
        4,
        72.0,
        &[(LEAD, "..tS.OtS..tS.OSS"), (SECOND, "O..O....O..O...."), (DEEP, "O.......M......."), (SEEDS, "O.t.O.t.O.t.O.t.")],
        &[(LEAD, "S.SS.OSSO.OO.SOS")],
    ),
    // Brazil.
    g(
        "Samba",
        "Brazil",
        4,
        104.0,
        &[
            (LEAD, "TtmTTtmTTtmTTtmT"),
            (DEEP, "M...O...M...O..."),
            (SECOND, "O..OO..OO..OO..O"),
            (WOOD, "O.O.OO.O.O.OO.O."),
            (SEEDS, "SttSSttSSttSSttS"),
            (CLAP, "OttOOttOOttOOttO"),
        ],
        &[(LEAD, "S.SS.SS.S.SSSSSS"), (DEEP, "M...O...M.O.O.O.")],
    ),
    g(
        "Partido alto",
        "Brazil",
        4,
        96.0,
        &[
            (LEAD, "S.tB.tS.BtS.tBt."),
            (DEEP, "M...O...M...O.O."),
            (HIGH, ".O.OO.O.O.O.OO.O"),
            (CLAP, "OttOOttOOttOOttO"),
            (WOOD, ".O.BO.B.O.O.BO.B"),
        ],
        &[(LEAD, "SSOBSSOBSSOBSOSO")],
    ),
    g(
        "Bossa nova",
        "Brazil",
        4,
        68.0,
        &[(LEAD, "t.ot..ot.tot..ot"), (DEEP, "B..bB..bB..bB..b"), (WOOD, "O..O..O...O..O.."), (SEEDS, "OttOOttOOttOOttO")],
        &[(LEAD, "t.ot..otS.oOO.oO")],
    ),
    g(
        "Baiao",
        "Brazil",
        4,
        108.0,
        &[
            (DEEP, "O..OM...O..OM..."),
            (LEAD, "B..bS...B..bS.tt"),
            (MORE, "MsOMMsOMMsOMMsOM"),
            (WOOD, "O.TOO.TOO.TOO.TO"),
            (SEEDS, "OttOOttOOttOOttO"),
        ],
        &[(DEEP, "O..OM.OOO..OMOOO")],
    ),
    g(
        "Maculele",
        "Brazil",
        4,
        100.0,
        &[(LEAD, "S..S..SOS..S..OO"), (SECOND, "B..O.OO.B..O.OO."), (DEEP, "B.....B.B....B.."), (WOOD, "O..O..O.O..O..O.")],
        &[(LEAD, "SOOSOOSOSOOSSSSS")],
    ),
    g(
        "Ijexa",
        "Brazil",
        4,
        92.0,
        &[
            (LEAD, "o.ooS.o.o.ooS.OO"),
            (SECOND, "O.O...O.O.O...OO"),
            (DEEP, "O.....M.O...M..."),
            (WOOD, "O.O.BB.B.O.O.BB."),
            (SEEDS, "O.O.O.O.O.O.O.O."),
        ],
        &[(LEAD, "S.oOS.oOSOSOSOSO")],
    ),
    g(
        "Samba reggae",
        "Brazil",
        4,
        88.0,
        &[
            (DEEP, "O...O...O...O.O."),
            (SECOND, "..O...O...O..OO."),
            (LEAD, "S..S..S...S..S.."),
            (HIGH, "SttSttSttSttSttt"),
            (SEEDS, "O.O.O.O.O.O.O.O."),
        ],
        &[(LEAD, "S.SS.SS.S.S.SSSS"), (SECOND, "O.O.O.O.OOOOO...")],
    ),
    // South America.
    g(
        "Festejo",
        "Peru",
        3,
        126.0,
        &[(LEAD, "B.tS.tBBtS.t"), (SECOND, "O..S..O.OS.."), (CLAP, "...O.....O.."), (WOOD, "O.OO..O.OO..")],
        &[(LEAD, "SSSBBBSSSBSB")],
    ),
    g(
        "Lando",
        "Peru",
        3,
        90.0,
        &[(LEAD, "B.t..S.tB.S."), (SECOND, "O.....O..O.."), (CLAP, "..O..O..O..O"), (WOOD, "O..O.O..O.O.")],
        &[(LEAD, "B.tSSS.tBBSS")],
    ),
    g(
        "Cumbia",
        "Colombia",
        4,
        92.0,
        &[
            (LEAD, "..S...S...S...SS"),
            (SECOND, "O..OO..OO..OO..O"),
            (DEEP, "B...M.B.B...M.B."),
            (SEEDS, "O.ttO.ttO.ttO.tt"),
            (MORE, "O.mmO.mmO.mmO.mm"),
        ],
        &[(LEAD, "..S...S.SSSSO.O.")],
    ),
    g(
        "Currulao",
        "Colombia",
        3,
        116.0,
        &[(LEAD, "S.OO.OS.OO.O"), (SECOND, "B..O..B.OO.."), (DEEP, "..M..O..M..O"), (SEEDS, "O.tO.tO.tO.t"), (WOOD, "O..OO.O..OO.")],
        &[(LEAD, "SOOSOOSSSOOO")],
    ),
    g(
        "Candombe",
        "Uruguay",
        4,
        112.0,
        &[(LEAD, "S.OOS.OOS.OOS.OO"), (HIGH, ".OSO.OSO.OSO.OSO"), (DEEP, "O..O..M.O..O..M."), (WOOD, "O..O..O...O.O...")],
        &[(LEAD, "SOSOSSOOSOSOSSSS")],
    ),
    g(
        "Chacarera",
        "Argentina",
        3,
        104.0,
        &[(DEEP, "O.T..TO..T.T"), (LEAD, "B.t.StB.tS.t"), (CLAP, "...O.....O..")],
        &[(DEEP, "O.OO.OO.OT.T")],
    ),
    // West and Central Africa.
    g(
        "Kuku",
        "Guinea",
        4,
        112.0,
        &[
            (LEAD, "S..S..OOS..S..OO"),
            (SECOND, "B.OOB.S.B.OOB.S."),
            (DEEP, "O.OO....O.OO...."),
            (WOOD, "O.O.OO.OO.O.OO.O"),
            (SEEDS, "O...O...O...O..."),
        ],
        &[(LEAD, "SSOOSSOOSSOOS...")],
    ),
    g(
        "Djole",
        "Guinea",
        4,
        104.0,
        &[(LEAD, "B.OOB..SB.OOB..S"), (SECOND, "B..SB.OOB..SB.OO"), (DEEP, "O..O..OOO..O..OO"), (WOOD, "O.OO.O.OO.OO.O.O")],
        &[(LEAD, "SOOSOOSOSSSSSSS.")],
    ),
    g(
        "Soli",
        "Guinea",
        3,
        126.0,
        &[(LEAD, "S.OS.OS.OSOO"), (SECOND, "B.SB.OB.SB.O"), (DEEP, "O..O.OO..O.O"), (WOOD, "O.OO.OO.OO.O")],
        &[(LEAD, "SSSSSSOOOOOO")],
    ),
    g(
        "Dununba",
        "Guinea",
        3,
        112.0,
        &[(LEAD, "S..SOOB..SOO"), (SECOND, "B.SO..B.SO.."), (DEEP, "O.O.O..O.O.."), (WOOD, "O.O.OO.O.OO.")],
        &[(LEAD, "S.S.S.SOOSOO")],
    ),
    g(
        "Kpanlogo",
        "Ghana",
        4,
        108.0,
        &[
            (LEAD, "B..OO.S.B..OO.S."),
            (SECOND, "..OO..S...OO..S."),
            (DEEP, "O.....O.O..O...."),
            (WOOD, "O..O...O..O.O..."),
            (SEEDS, "O.tOO.tOO.tOO.tO"),
        ],
        &[(LEAD, "S.SOO.SOS.SOOOSS")],
    ),
    g(
        "Gahu",
        "Ghana",
        4,
        112.0,
        &[
            (LEAD, "..OO..OO..OO..OO"),
            (SECOND, "S..B..S..B..S.B."),
            (WOOD, "B..O...O...O..O."),
            (SEEDS, "O.tOO.tOO.tOO.tO"),
            (DEEP, "O.......O.O....."),
        ],
        &[(LEAD, "SSOOSSOOSOSOS.O.")],
    ),
    g(
        "Agbekor",
        "Ghana",
        3,
        108.0,
        &[(LEAD, "S.OO..S.OO.."), (SECOND, "..B.OO..B.OO"), (DEEP, "O.....O..O.."), (WOOD, "B.O.OO.O.O.O"), (SEEDS, "O.tO.tO.tO.t")],
        &[(LEAD, "SOSOSOSOSOSO")],
    ),
    // North Africa and the Middle East.
    g(
        "Maqsum",
        "Egypt",
        4,
        112.0,
        &[(LEAD, "B.S.t.S.B.t.S.tt"), (SECOND, "B.S...S.B...S..."), (CLAP, "OtttOtttOtttOttt"), (SEEDS, "O...O...O...O...")],
        &[(LEAD, "B.SSttS.B.ttSSSS")],
    ),
    g(
        "Saidi",
        "Egypt",
        4,
        104.0,
        &[(LEAD, "B.S.t.B.B.t.S.tt"), (SECOND, "B.S...B.B...S..."), (DEEP, "O.....O.O......."), (CLAP, "OtttOtttOtttOttt")],
        &[(LEAD, "B.SSttB.BBttSSSt")],
    ),
    g(
        "Malfuf",
        "Lebanon",
        4,
        126.0,
        &[(LEAD, "B.tS.tS.B.tS.tS."), (SECOND, "B..S..S.B..S..S."), (CLAP, "OttOttOtOttOttOt")],
        &[(LEAD, "BttSttSSBSSSttSS")],
    ),
    g(
        "Masmoudi",
        "Egypt",
        2,
        100.0,
        &[(LEAD, "BB.ttS.tB.ttStSt"), (SECOND, "BB..S...B...S..."), (CLAP, "O.t.O.t.O.t.O.t.")],
        &[(LEAD, "BBttSSttBttSSSSS")],
    ),
    g(
        "Samai",
        "Turkey",
        2,
        128.0,
        &[(LEAD, "B.ttS.tB.tB.S.t."), (SECOND, "B....S..B.B.S..."), (CLAP, "O.t.O.t.O.t.O.t.")],
        &[(LEAD, "B.ttS.tBttBBSSSS")],
    ),
    g(
        "Karsilama",
        "Turkey",
        2,
        168.0,
        &[(LEAD, "BtStBtStt"), (SECOND, "B.S.B.S.."), (DEEP, "O...O...."), (CLAP, "OtOtOtOtt")],
        &[(LEAD, "BtStBtSSS")],
    ),
    g(
        "Lesnoto",
        "Balkans",
        2,
        200.0,
        &[(LEAD, "BttStSt"), (SECOND, "B..S.S."), (DEEP, "O..T.T."), (CLAP, "OttOtOt")],
        &[(LEAD, "BttSSSS")],
    ),
    g(
        "Kopanitsa",
        "Balkans",
        2,
        232.0,
        &[(LEAD, "BtStBttStSt"), (DEEP, "O...O......"), (CLAP, "OtOtOttOtOt"), (SECOND, "B.S.B..S.S.")],
        &[(LEAD, "BtStBttSSSS")],
    ),
    g(
        "Gnawa",
        "Morocco",
        3,
        104.0,
        &[(WOOD, "O.TO.TO.TO.T"), (DEEP, "O....OO..O.."), (LEAD, "B.t.StB.tS.t"), (CLAP, "..O..O..O..O")],
        &[(DEEP, "O.OO.OO.OO.O")],
    ),
    // India. The cycles begin with their first beat, and the bass is silent in the empty part.
    g(
        "Teental",
        "India",
        2,
        168.0,
        &[
            (LEAD, "S.O.O.S.S.O.O.S.S.T.T.S.S.O.O.S."),
            (SECOND, "..O.O.....O.O...............O.O."),
            (MORE, "O..............................."),
        ],
        &[(LEAD, "S.O.O.S.S.O.O.S.S.TtT.S.mtmtOSmt")],
    ),
    g(
        "Keherwa",
        "India",
        4,
        92.0,
        &[(LEAD, "S.S.m.S.m.m.S.S."), (SECOND, "O...M...M...S..."), (CLAP, "O.t.O.t.O.t.O.t.")],
        &[(LEAD, "S.SSm.SSmmmtS.S.")],
    ),
    g("Dadra", "India", 2, 150.0, &[(LEAD, "S.S.O.S.T.O."), (SECOND, "O.O.....O.O."), (CLAP, "O.t.t.O.t.t.")], &[(LEAD, "S.SSO.S.TtOO")]),
    g(
        "Rupak",
        "India",
        2,
        150.0,
        &[(LEAD, "T.T.S.O.S.O.S."), (SECOND, "......O.....O."), (MORE, "O.............")],
        &[(LEAD, "T.TtS.OOS.OOSS")],
    ),
    g(
        "Jhaptal",
        "India",
        2,
        156.0,
        &[(LEAD, "O.S.O.O.S.T.S.O.O.S."), (SECOND, "O...O.O.........O.O."), (MORE, "O...................")],
        &[(LEAD, "O.SSO.OOS.TtS.OtOtSS")],
    ),
    g(
        "Bhangra",
        "India",
        4,
        104.0,
        &[(DEEP, "O..TT.O.O..TT.O."), (LEAD, "SttSSttSSttSSttS"), (CLAP, "O...O...O...O..."), (SECOND, "O.....M.O.....M.")],
        &[(DEEP, "O..TT.OOO.OOTTTT")],
    ),
    // Europe, and hands at home.
    g(
        "Tangos",
        "Spain",
        4,
        92.0,
        &[(LEAD, "..ttS.ttS.ttS.tt"), (DEEP, "B.......B......."), (CLAP, "..O.O.O...O.O.O."), (HIGH, "....O.......O...")],
        &[(LEAD, "BttSSttSSttSBBSS")],
    ),
    g(
        "Buleria",
        "Spain",
        2,
        210.0,
        &[(LEAD, "S.tSttS.S.S.S.tSttS.S.S."), (DEEP, "B.....B................."), (CLAP, "O..O..O.OOO.O..O..O.OOO.")],
        &[(LEAD, "SttSttSBSBSBSttSttSBSBSB")],
    ),
    g(
        "Box and brushes",
        "Everywhere",
        4,
        88.0,
        &[(LEAD, "B.ttS.tbB.B.S.tt"), (SEEDS, "O.t.O.t.O.t.O.t."), (CLAP, "............O...")],
        &[(LEAD, "B.ttS.BBS.BSSSSS")],
    ),
    g(
        "Campfire",
        "Everywhere",
        4,
        96.0,
        &[(LEAD, "B..OS.O.B.OOS.O."), (SECOND, "O.......O......."), (SEEDS, "OttOOttOOttOOttO"), (CLAP, "....O.......O...")],
        &[(LEAD, "B.SOS.SOB.SOSSOO")],
    ),
];

/// Writes the lanes of a groove into a table, repeated until the longest of them is full.
fn write(all: &[(usize, &str)], len: usize, table: &mut [f32]) {
    for (lane, text) in all {
        let t: Vec<u8> = text.bytes().collect();
        for k in 0..len {
            let c = t[k % t.len()];
            let stroke = match c.to_ascii_uppercase() {
                b'O' => 0,
                b'S' => 1,
                b'B' => 2,
                b'M' => 3,
                b'T' => 4,
                _ => 9,
            };
            // The first of a bar and big letters are strong, small ones soft.
            table[lane * STEPS + k] = if stroke > 4 { 0.0 } else { step(stroke, if c.is_ascii_lowercase() { 0 } else { 1 }) };
        }
    }
}

/// Main part and change of a groove.
pub fn tables(g: &Groove) -> [Vec<f32>; 2] {
    let len = g.main.iter().chain(g.turn).map(|x| x.1.len()).max().unwrap_or(16).min(STEPS);
    let mut a = vec![0.0; SIZE];
    a[LEN] = len as f32;
    a[UNIT] = g.unit as f32;
    write(g.main, len, &mut a);
    let mut b = a.clone();
    write(g.turn, len, &mut b);
    [a, b]
}

pub fn find(name: &str) -> &'static Groove {
    GROOVES.iter().find(|g| g.name == name).unwrap_or(&GROOVES[0])
}

/// A groove without its table: enough for the first start.
pub fn first() -> Vec<f32> {
    let [a, _] = tables(&GROOVES[0]);
    a
}

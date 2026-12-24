//! The built-in sounds of Lutewright.

use super::P::{self, *};
use super::instruments::LUTES;
use super::rolls::ROLLS;
use super::scales::SCALES;
use wright_core::Preset;
use wright_core::common::C;

/// Corrections in dB that bring every sound to the same loudness, measured with the bench.
const LEVELS: &[(&str, f32)] = &[
    ("Sitar at dusk", 9.5),
    ("Oud in the courtyard", 9.5),
    ("Kora", 2.0),
    ("Çifteli", 3.5),
    ("Çifteli, wedding", 1.5),
    ("Sharki in seven", -2.5),
    ("Bouzouki by the sea", 2.0),
    ("Heavy nine", 0.5),
    ("Baglamas in the pocket", 7.0),
    ("Long-necked saz", 5.0),
    ("Cura, quick fingers", 6.5),
    ("Electric saz", 6.5),
    ("Oud, dark and close", 8.5),
    ("Qanun", 7.0),
    ("Qanun, trembling", 1.5),
    ("Setar in the garden", -1.0),
    ("Tar", 7.0),
    ("Sitar with chikari", 9.0),
    ("Deep sitar", 20.5),
    ("Tanpura", 9.5),
    ("Sarod", 12.0),
    ("Koto", 9.0),
    ("Koto and rain", 10.5),
    ("Guzheng", 2.5),
    ("Pipa", 0.0),
    ("Shamisen", 11.5),
    ("Shamisen, fierce", 12.5),
    ("Sanshin on the beach", 11.5),
    ("Kora, walking", 7.0),
    ("Ngoni", 18.0),
    ("Hunter's harp", 4.5),
    ("Buzzing bass lyre", 2.5),
    ("Lyre", 8.5),
    ("Concert harp", 1.5),
    ("Celtic harp", 2.0),
    ("Wire strings", -2.0),
    ("Kantele", -1.0),
    ("Zither with chords", 16.0),
    ("Banjo, five strings", 12.0),
    ("Banjo rolls", 10.0),
    ("Old-time banjo", 3.5),
    ("Tenor banjo, strummed", 1.0),
    ("Mandolin", -3.0),
    ("Mandolin, chopping", 9.0),
    ("Octave mandolin", 9.0),
    ("Bouzouki for jigs", 0.5),
    ("Ukulele", -3.0),
    ("Ukulele on the island", -1.5),
    ("Cavaquinho", -1.0),
    ("Charango", -4.5),
    ("Balalaika", 4.0),
    ("Contrabass balalaika", 7.0),
    ("Domra", 1.5),
    ("Dulcimer in the hills", 9.0),
    ("Lute for a queen", 6.5),
    ("Masmudi at night", 11.5),
    ("Ten beats", 11.0),
    ("Jhala", 10.0),
    ("Reel", -2.0),
    ("Highland dance", 0.5),
    ("Saz in nine", 1.5),
    ("Harp, up and down", 3.5),
    ("Pavane", 15.5),
    ("Faster and faster", 0.0),
    ("Desert wind", 21.0),
    ("Temple", 1.5),
    ("Strings of ice", 2.5),
    ("Giant banjo", 7.0),
    ("Swarm", 9.0),
];

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

fn on(name: &str) -> (P, f32) {
    (LUTE, LUTES.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("there is no {name}")) as f32)
}

fn roll(name: &str) -> (P, f32) {
    (ROLL, ROLLS.iter().position(|l| l.0 == name).unwrap_or_else(|| panic!("there is no {name}")) as f32)
}

fn scale(name: &str) -> (P, f32) {
    (SCALE, SCALES.iter().position(|l| l.0 == name).unwrap_or_else(|| panic!("there is no {name}")) as f32 + 1.0)
}

const PLAYS: (P, f32) = (MODE, 1.0);

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let own = super::DEFS.len();
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(own, set);
    let hall = [(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, 2.8), (C::REVERB_MIX, 0.24)];
    // Hard picks and chopped chords are all attack; tape rounds it, so that the note can be as loud as the others.
    let tape = [(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.4)];
    let court = [(C::REVERB, 1.0), (C::REVERB_KIND, 1.0), (C::REVERB_DECAY, 1.4), (C::REVERB_MIX, 0.22)];
    let (skin, balkan, east, india, asia, africa, harp, small, rolls, film) = (
        "Skins",
        "Balkans and Anatolia",
        "Arabia and Persia",
        "India",
        "East Asia",
        "Africa",
        "Harps and zithers",
        "Small and northern",
        "Plays rolls",
        "Film and dreams",
    );
    vec![
        // The first sounds of the list show how far it goes.
        fx(
            s(
                india,
                "Sitar at dusk",
                &[on("Sitar"), (DRONE, 1.0), (DRONE_LEVEL, -14.0), (ORNAMENT, 6.0), (ORN_OFTEN, 0.25), (VIB_SELF, 0.25)],
            ),
            &court,
        ),
        fx(s(east, "Oud in the courtyard", &[on("Oud"), (ORNAMENT, 2.0), (ORN_OFTEN, 0.2), (HAND, 6.0)]), &court),
        fx(s(africa, "Kora", &[on("Kora"), (MIC, 5.0)]), &court),
        s(balkan, "Çifteli", &[on("Çifteli"), (DRONE, 1.0), (DRONE_LEVEL, -5.0), (ORNAMENT, 2.0), (ORN_OFTEN, 0.35)]),
        s(balkan, "Çifteli, wedding", &[on("Çifteli"), PLAYS, roll("Two strings: wedding"), (HUMAN, 0.4), (SPREAD, 0.006)]),
        s(balkan, "Sharki in seven", &[on("Sharki"), PLAYS, roll("Two strings: valle"), (SPREAD, 0.008), (ACCENT, 0.6)]),
        s(balkan, "Bouzouki by the sea", &[on("Bouzouki, Greek"), (TREMOLO, 1.0), (TREM_RATE, 13.0), (PAIRS, 6.0)]),
        s(balkan, "Heavy nine", &[on("Bouzouki, Greek"), PLAYS, roll("Bouzouki: zeibekiko, nine"), (SPREAD, 0.018)]),
        s(balkan, "Baglamas in the pocket", &[on("Baglamas"), (ORNAMENT, 3.0), (ORN_OFTEN, 0.3)]),
        s(
            balkan,
            "Long-necked saz",
            &[on("Saz, long neck"), (DRONE, 1.0), (DRONE_LEVEL, -8.0), (ORNAMENT, 5.0), (ORN_OFTEN, 0.12), (HAND, 3.0)],
        ),
        s(balkan, "Cura, quick fingers", &[on("Cura"), (REACH, 7.0), (ORNAMENT, 3.0), (ORN_OFTEN, 0.4), (HAND, 3.0)]),
        fx(
            s(balkan, "Electric saz", &[on("Saz, long neck"), (BUZZ, 0.25), (ROOM, 0.0), (DRONE, 1.0)]),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 0.0),
                (C::DRIVE_AMOUNT, 0.45),
                (C::PHASER, 1.0),
                (C::PHASER_RATE, 0.3),
                (C::PHASER_MIX, 0.4),
                (C::DELAY, 1.0),
                (C::DELAY_MIX, 0.18),
            ],
        ),
        s(east, "Oud, dark and close", &[on("Oud"), (HAND, 7.0), (PLACE, 0.4), (DISTANCE, 0.1), (ROOM, 0.05), scale("Hijaz")]),
        s(east, "Qanun", &[on("Qanun"), (PAIRS, 4.0), (HAND, 5.0)]),
        s(east, "Qanun, trembling", &[on("Qanun"), (TREMOLO, 2.0), (TREM_RATE, 14.0), scale("Nahawand"), (HAND, 5.0)]),
        s(
            east,
            "Setar in the garden",
            &[on("Setar"), (HAND, 2.0), (TREMOLO, 1.0), (TREM_RATE, 15.0), (DRONE, 1.0), (DRONE_LEVEL, -14.0), (ROOM, 0.3)],
        ),
        s(east, "Tar", &[on("Tar"), (ORNAMENT, 3.0), (ORN_OFTEN, 0.25), scale("Chahargah")]),
        s(
            india,
            "Sitar with chikari",
            &[on("Sitar"), (DRONE, 2.0), (DRONE_PACE, 2.0), (DRONE_LEVEL, -10.0), (LEGATO, 2.0), (REACH, 5.0), (GLIDE, 0.16)],
        ),
        s(india, "Deep sitar", &[on("Surbahar"), (LEGATO, 2.0), (REACH, 7.0), (GLIDE, 0.35), (TARAF, 0.8), (ROOM, 0.3)]),
        fx(s(india, "Tanpura", &[on("Tanpura"), (DRONE, 3.0), (DRONE_PACE, 1.0), (DRONE_LEVEL, 0.0)]), &hall),
        s(india, "Sarod", &[on("Sarod"), (LEGATO, 2.0), (REACH, 5.0), (GLIDE, 0.12), (HAND, 4.0)]),
        fx(s(asia, "Koto", &[on("Koto"), (ORNAMENT, 8.0), (ORN_OFTEN, 0.25), (GLIDE, 0.18), (LAYOUT, 1.0)]), &tape),
        fx(s(asia, "Koto and rain", &[on("Koto"), (EDGE, -0.4), (LAYOUT, 1.0), (ROOM, 0.35), (ROOM_SIZE, 0.7)]), &hall).fx(own, &tape),
        s(asia, "Guzheng", &[on("Guzheng"), (ORNAMENT, 7.0), (ORN_OFTEN, 0.35), (LAYOUT, 1.0)]),
        s(asia, "Pipa", &[on("Pipa"), (TREMOLO, 1.0), (TREM_RATE, 16.0), (ORNAMENT, 6.0), (ORN_OFTEN, 0.2)]),
        s(asia, "Shamisen", &[on("Shamisen"), (STRIKE, 0.9), (ORNAMENT, 2.0), (ORN_OFTEN, 0.25)]),
        s(
            asia,
            "Shamisen, fierce",
            &[on("Shamisen"), (STRIKE, 1.0), (EDGE, 0.5), (REACH, 7.0), (DYNAMICS, 32.0), scale("Yo"), PLAYS, roll("Plectrum: big strike")],
        ),
        s(asia, "Sanshin on the beach", &[on("Sanshin"), (ORN_OFTEN, 0.2), (ORNAMENT, 1.0)]),
        s(africa, "Kora, walking", &[on("Kora"), PLAYS, roll("Kora: walking"), (HOLD, 1.0)]),
        s(africa, "Ngoni", &[on("Ngoni"), (STRIKE, 0.7), (REACH, 5.0)]),
        s(africa, "Hunter's harp", &[on("Hunter's harp"), PLAYS, roll("Hunter's harp"), (STRIKE, 0.8), (HOLD, 1.0)]),
        s(africa, "Buzzing bass lyre", &[on("Bass lyre, buzzing"), (LAYOUT, 1.0), (ROOM, 0.3)]),
        s(africa, "Lyre", &[on("Lyre"), (LAYOUT, 1.0)]),
        fx(s(harp, "Concert harp", &[on("Harp, concert"), (MIC, 5.0), (RELEASE, 6.0), (ROOM, 0.3), (ROOM_SIZE, 0.6)]), &hall),
        s(harp, "Celtic harp", &[on("Harp, Celtic"), (RELEASE, 2.5), (ORNAMENT, 3.0), (ORN_OFTEN, 0.12)]),
        fx(s(harp, "Wire strings", &[on("Harp with wire strings"), (RELEASE, 7.0), (RING, 1.3)]), &hall),
        s(harp, "Kantele", &[on("Kantele"), (RELEASE, 5.0), (ROOM, 0.3)]),
        s(harp, "Zither with chords", &[on("Zither with chords"), PLAYS, roll("Harp: slow chords"), (SPREAD, 0.13), (RELEASE, 3.0)]),
        s(skin, "Banjo, five strings", &[on("Banjo, five strings"), (HAND, 5.0)]),
        s(skin, "Banjo rolls", &[on("Banjo, five strings"), PLAYS, roll("Banjo: forward"), (HAND, 5.0), (DRONE_LEVEL, -4.0)]),
        s(
            skin,
            "Old-time banjo",
            &[on("Banjo, five strings"), PLAYS, roll("Banjo: bum ditty"), (HAND, 2.0), (AGE, 0.5), (EDGE, -0.2), (SPREAD, 0.012)],
        ),
        s(skin, "Tenor banjo, strummed", &[on("Tenor banjo"), PLAYS, roll("Banjo: tenor strum"), (SPREAD, 0.012)]),
        s(small, "Mandolin", &[on("Mandolin"), (TREMOLO, 1.0), (TREM_RATE, 13.0)]),
        fx(s(small, "Mandolin, chopping", &[on("Mandolin"), PLAYS, roll("Mandolin: chop"), (SPREAD, 0.007), (ACCENT, 0.6)]), &tape),
        s(small, "Octave mandolin", &[on("Octave mandolin"), (ORNAMENT, 3.0), (ORN_OFTEN, 0.15), (ROOM, 0.25)]),
        s(small, "Bouzouki for jigs", &[on("Bouzouki, Irish"), PLAYS, roll("Celtic: jig"), (SPREAD, 0.014)]),
        s(small, "Ukulele", &[on("Ukulele"), (HAND, 1.0), (EDGE, 0.3)]),
        s(small, "Ukulele on the island", &[on("Ukulele"), PLAYS, roll("Ukulele: island"), (HAND, 2.0), (SPREAD, 0.022)]),
        s(small, "Cavaquinho", &[on("Cavaquinho"), PLAYS, roll("Samba: small guitar"), (SPREAD, 0.008)]),
        s(small, "Charango", &[on("Charango"), PLAYS, roll("Charango: huayno"), (SPREAD, 0.012)]),
        s(small, "Balalaika", &[on("Balalaika"), (TREMOLO, 2.0), (TREM_RATE, 12.0)]),
        s(small, "Contrabass balalaika", &[on("Contrabass balalaika"), (HAND, 4.0), (STRIKE, 0.6)]),
        s(small, "Domra", &[on("Domra"), (TREMOLO, 1.0), (TREM_RATE, 14.0)]),
        s(small, "Dulcimer in the hills", &[on("Dulcimer"), (DRONE, 1.0), (DRONE_LEVEL, -5.0), (HAND, 6.0), (LEGATO, 2.0), (REACH, 4.0)]),
        s(small, "Lute for a queen", &[on("Lute, renaissance"), (ORNAMENT, 3.0), (ORN_OFTEN, 0.15), (ROOM, 0.35), (ROOM_SIZE, 0.6)]),
        s(rolls, "Masmudi at night", &[on("Oud"), PLAYS, roll("Oud: masmudi"), (HAND, 6.0), (ROOM, 0.25)]),
        s(rolls, "Ten beats", &[on("Oud"), PLAYS, roll("Oud: samai, ten"), (HAND, 6.0), scale("Rast"), (PAIRS, 7.0)]),
        s(rolls, "Jhala", &[on("Sitar"), PLAYS, roll("Sitar: jhala"), (DRONE_LEVEL, -9.0), (PACE, 1.0), (ACCENT, 0.7)]),
        s(rolls, "Reel", &[on("Mandolin"), PLAYS, roll("Celtic: reel"), (SPREAD, 0.006), (ROOM, 0.25)]),
        s(rolls, "Highland dance", &[on("Çifteli"), PLAYS, roll("Two strings: highland"), (SPREAD, 0.006), (ACCENT, 0.6)]),
        s(rolls, "Saz in nine", &[on("Saz, long neck"), PLAYS, roll("Saz: nine, quick"), (SPREAD, 0.01)]),
        s(
            rolls,
            "Harp, up and down",
            &[on("Harp, concert"), PLAYS, roll("Harp: up and down"), (RELEASE, 5.0), (HOLD, 1.0), (ROOM, 0.35), (ROOM_SIZE, 0.6)],
        ),
        s(rolls, "Pavane", &[on("Lute, renaissance"), PLAYS, roll("Lute: pavane"), (SPREAD, 0.05), (ROOM, 0.35), (ROOM_SIZE, 0.6)]),
        s(rolls, "Faster and faster", &[on("Balalaika"), PLAYS, roll("Balalaika: getting faster"), (SPREAD, 0.008)]),
        fx(
            s(
                film,
                "Desert wind",
                &[on("Oud"), (HAND, 1.0), scale("Saba"), (LEGATO, 2.0), (REACH, 7.0), (GLIDE, 0.3), (VIB_SELF, 0.5), (VIB_DEPTH, 60.0)],
            ),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 1.0),
                (C::DELAY_TIME, 0.5),
                (C::DELAY_BACK, 0.45),
                (C::DELAY_MIX, 0.28),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 6.0),
                (C::REVERB_MIX, 0.38),
            ],
        ),
        fx(
            s(film, "Temple", &[on("Guzheng"), (EDGE, -0.6), (LAYOUT, 1.0), (RING, 1.8), (ORNAMENT, 8.0), (ORN_OFTEN, 0.5), (GLIDE, 0.35)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_DECAY, 7.0), (C::REVERB_MIX, 0.42)],
        ),
        fx(
            s(film, "Strings of ice", &[on("Kantele"), (RING, 2.4), (RELEASE, 8.0), (SIZE, 0.7), (LAYOUT, 1.0), scale("Pelog")]),
            &[
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.35),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 8.0),
                (C::REVERB_MIX, 0.42),
            ],
        ),
        fx(s(film, "Giant banjo", &[on("Banjo, five strings"), (SIZE, 1.7), (RING, 2.5), (BUZZ, 0.3), (EDGE, -0.5)]), &hall),
        fx(
            s(
                film,
                "Swarm",
                &[on("Tanpura"), (BUZZ, 0.5), (TREMOLO, 2.0), (TREM_RATE, 9.0), (PAIRS, 20.0), (HUMAN, 1.0), scale("Slendro")],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_DECAY, 5.0),
                (C::REVERB_MIX, 0.35),
                (C::PHASER, 1.0),
                (C::PHASER_RATE, 0.12),
                (C::PHASER_MIX, 0.4),
            ],
        ),
    ]
}

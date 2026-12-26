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
    ("Çifteli, dry and close", 1.0),
    ("Çifteli in the highlands", 2.0),
    ("Sharki, five strings and a hall", 15.0),
    ("Bouzouki, fast and electric", 6.0),
    ("Saz, wide and slow", 3.0),
    ("Çifteli for a drill beat", 6.0),
    ("Dark oud loop", 10.5),
    ("Koto, short and cold", 12.5),
    ("Bent strings, half speed", 6.5),
    ("Harp in a cold room", -0.5),
    ("Sitar, pitched down", 8.5),
    ("Dusty kora sample", 7.5),
    ("Ukulele on cassette", 3.0),
    ("Zither, chopped", 12.5),
    ("Harp plucks, dotted echo", 9.5),
    ("Desert house", 9.5),
    ("Kora under the kick", 16.5),
    ("Ukulele for an advert", 7.5),
    ("Charango and dub", 1.5),
    ("Oud with long echoes", 0.5),
    ("Qanun, plucked with one hand", 9.5),
    ("Tar, trembling", 6.0),
    ("Sitar, long pulls", 10.5),
    ("Sitar of the sixties, amp and phaser", 6.5),
    ("Sarod, night raga", 15.5),
    ("Pipa rain", 5.0),
    ("Shamisen and thunder", 14.5),
    ("Guzheng, sweeping", 4.5),
    ("Ngoni in the evening", 12.5),
    ("Desert blues", 12.0),
    ("Lyre with a buzzing belly", 7.0),
    ("Harp, close, dry, short", 5.0),
    ("Harp, waltzing", 3.5),
    ("Mandolin and slap echo", 1.5),
    ("Balalaika, village band", 1.0),
    ("Bouzouki for a slow air", 3.5),
    ("Banjo with mandolin strings", 0.5),
    ("Banjo, muted with a sock", 20.5),
    ("Swamp banjo through an amp", 23.0),
    ("Seven steps, saz and drone", 2.0),
    ("Slow lute, broken chords", 2.0),
    ("Strings backwards", -13.5),
    ("Drones for a sandstorm", 7.5),
    ("Little music for a clock", 11.0),
    ("Beneath the temple", 8.5),
];

pub fn all() -> Vec<Preset> {
    let mut all = list();
    all.extend(more());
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

/// Pieces of the effect rack, written short.
type Fx = Vec<(C, f32)>;

fn drive(kind: f32, amount: f32, tone: f32) -> Fx {
    vec![(C::DRIVE, 1.0), (C::DRIVE_KIND, kind), (C::DRIVE_AMOUNT, amount), (C::DRIVE_TONE, tone)]
}

fn tape(amount: f32, tone: f32) -> Fx {
    drive(1.0, amount, tone)
}

fn crush(amount: f32, tone: f32) -> Fx {
    drive(4.0, amount, tone)
}

/// Low, middle and high in dB, where the middle is and where everything below ends.
fn eq(low: f32, mid: f32, at: f32, high: f32, cut: f32) -> Fx {
    vec![(C::EQ, 1.0), (C::EQ_LOW, low), (C::EQ_MID, mid), (C::EQ_FREQ, at), (C::EQ_HIGH, high), (C::EQ_CUT, cut)]
}

fn comp(amount: f32, speed: f32) -> Fx {
    vec![(C::COMP, 1.0), (C::COMP_AMOUNT, amount), (C::COMP_SPEED, speed)]
}

/// 0 room, 1 chamber, 2 hall, 3 plate, 4 church, 5 cave.
fn space(kind: f32, mix: f32, decay: f32, tone: f32) -> Fx {
    vec![(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay), (C::REVERB_TONE, tone)]
}

/// Kind 0 clean, 1 tape, 2 ping-pong, 3 dub. Time 5 quarter, 7 eighth, 8 dotted eighth, 9 eighth triplet, 10 sixteenth.
fn echo(kind: f32, time: f32, back: f32, mix: f32, tone: f32) -> Fx {
    vec![(C::DELAY, 1.0), (C::DELAY_KIND, kind), (C::DELAY_SYNC, time), (C::DELAY_BACK, back), (C::DELAY_MIX, mix), (C::DELAY_TONE, tone)]
}

/// 0 chorus, 1 ensemble, 2 flanger, 3 detune.
fn chorus(kind: f32, rate: f32, depth: f32, mix: f32) -> Fx {
    vec![(C::CHORUS, 1.0), (C::CHORUS_KIND, kind), (C::CHORUS_RATE, rate), (C::CHORUS_DEPTH, depth), (C::CHORUS_MIX, mix)]
}

fn phaser(rate: f32, depth: f32, back: f32, mix: f32) -> Fx {
    vec![(C::PHASER, 1.0), (C::PHASER_RATE, rate), (C::PHASER_DEPTH, depth), (C::PHASER_BACK, back), (C::PHASER_MIX, mix)]
}

/// In time with the song. 0 left and right, 1 loudness, 2 filter.
fn pulse(kind: f32, time: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_SYNC, time), (C::TREM_DEPTH, depth)]
}

/// The same at a speed of its own.
fn sway(kind: f32, rate: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_RATE, rate), (C::TREM_DEPTH, depth)]
}

/// A slow oscillator that follows the song. Shape 0 sine, 1 triangle, 2 rise, 3 fall, 4 square, 5 random, 6 drift.
fn lfo(time: f32, shape: f32) -> Fx {
    vec![(C::LFO1_SYNC, time), (C::LFO1_SHAPE, shape)]
}

/// Sounds for beats, songs and films of today.
fn more() -> Vec<Preset> {
    let own = super::DEFS.len();
    let s = |bank: &str, name: &str, set: &[(P, f32)], rack: &[Fx]| {
        // On all of these macro 1 opens the sound, macro 2 lets it ring and macro 3 brings the drone.
        Preset::new(bank, name).with(set).fx(own, &rack.concat()).moved(own, 3, 10, BRIGHT, 0.4).moved(own, 4, 11, RING, 0.4).moved(
            own,
            5,
            12,
            DRONE_LEVEL,
            0.4,
        )
    };
    let (trap, dust, club) = ("Trap and drill", "Lo-fi and dust", "House and pop");
    let (balkan, east, india, asia) = ("Balkans and Anatolia", "Arabia and Persia", "India", "East Asia");
    let (africa, harp, small, skin) = ("Africa", "Harps and zithers", "Small and northern", "Skins");
    let (rolls, film) = ("Plays rolls", "Film and dreams");
    let drone = |kind: f32, level: f32| [(DRONE, kind), (DRONE_LEVEL, level)];
    let grace = |kind: f32, often: f32| [(ORNAMENT, kind), (ORN_OFTEN, often)];
    let with = |parts: &[&[(P, f32)]]| -> Vec<(P, f32)> { parts.concat() };
    vec![
        // ---- balkans ----
        s(
            balkan,
            "Çifteli, dry and close",
            &with(&[&[on("Çifteli"), (HAND, 3.0), (DISTANCE, 0.05), (ROOM, 0.0), (PLACE, 0.5), (BRIGHT, 0.2)], &drone(1.0, 0.0)]),
            &[tape(0.35, 0.7)],
        ),
        s(
            balkan,
            "Çifteli in the highlands",
            &with(&[
                &[on("Çifteli"), PLAYS, roll("Two strings: highland"), scale("Highland, no half steps"), (ROOM, 0.4), (ROOM_SIZE, 0.8)],
                &drone(1.0, -3.0),
            ]),
            &[space(2.0, 0.24, 3.0, 0.5)],
        ),
        s(
            balkan,
            "Sharki, five strings and a hall",
            &with(&[&[on("Sharki"), (HAND, 4.0), (PAIRS, 9.0), (LEGATO, 1.0), (REACH, 7.0)], &drone(1.0, -6.0), &grace(5.0, 0.3)]),
            &[space(1.0, 0.24, 1.8, 0.6)],
        ),
        s(
            balkan,
            "Bouzouki, fast and electric",
            &with(&[&[on("Bouzouki, Greek"), (HAND, 4.0), (ROOM, 0.0), (LEGATO, 1.0), (REACH, 5.0), scale("Piraeus")], &grace(3.0, 0.3)]),
            &[drive(0.0, 0.5, 0.65), comp(0.6, 0.8), echo(1.0, 10.0, 0.15, 0.2, 0.5)],
        ),
        s(
            balkan,
            "Saz, wide and slow",
            &with(&[
                &[on("Saz, long neck"), (SIZE, 1.3), (RING, 1.8), (PAIRS, 12.0), (HAND, 6.0), scale("Huseyni"), (VIB_SELF, 0.3)],
                &drone(3.0, -9.0),
            ]),
            &[space(4.0, 0.34, 4.0, 0.35)],
        ),
        // ---- beats ----
        s(
            trap,
            "Çifteli for a drill beat",
            &with(&[&[on("Çifteli"), (HAND, 4.0), (RING, 0.5), (ROOM, 0.0)], &grace(2.0, 0.2)]),
            &[tape(0.45, 0.45), echo(2.0, 8.0, 0.4, 0.3, 0.35), space(2.0, 0.3, 3.0, 0.3)],
        ),
        s(
            trap,
            "Dark oud loop",
            &with(&[&[on("Oud"), (HAND, 6.0), (BRIGHT, -0.5), (ROOM, 0.0), scale("Hijaz")], &grace(6.0, 0.3)]),
            &[tape(0.55, 0.35), eq(2.0, 2.0, 450.0, -6.0, 70.0), space(4.0, 0.34, 4.0, 0.25)],
        ),
        s(
            trap,
            "Koto, short and cold",
            &[on("Koto"), (RING, 0.35), (HAND, 5.0), (ROOM, 0.0), (PLACE, 0.6)],
            &[tape(0.5, 0.6), echo(2.0, 9.0, 0.45, 0.32, 0.4), space(2.0, 0.26, 2.6, 0.4)],
        ),
        s(
            trap,
            "Bent strings, half speed",
            &[on("Guzheng"), (SIZE, 1.6), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.2), (BRIGHT, -0.4), (ROOM, 0.0)],
            &[tape(0.45, 0.3), chorus(0.0, 0.25, 0.9, 0.7), space(5.0, 0.3, 4.5, 0.25)],
        ),
        s(
            trap,
            "Harp in a cold room",
            &[on("Harp, concert"), (HAND, 2.0), (RING, 0.6), (ROOM, 0.0), (DYNAMICS, 14.0)],
            &[tape(0.4, 0.4), chorus(3.0, 0.5, 0.6, 0.6), space(2.0, 0.34, 3.4, 0.3)],
        ),
        s(
            trap,
            "Sitar, pitched down",
            &with(&[&[on("Surbahar"), (SIZE, 1.5), (TARAF, 1.0), (ROOM, 0.0), (HAND, 5.0)], &grace(6.0, 0.4)]),
            &[tape(0.6, 0.35), pulse(2.0, 3.0, 0.7), space(2.0, 0.26, 3.0, 0.25)],
        ),
        // ---- lo-fi ----
        s(
            dust,
            "Dusty kora sample",
            &[on("Kora"), (AGE, 0.6), (ROOM, 0.1), (MIC, 4.0)],
            &[crush(0.42, 0.42), eq(0.0, 3.0, 800.0, -12.0, 120.0), comp(0.6, 0.6)],
        ),
        s(
            dust,
            "Ukulele on cassette",
            &[on("Baritone ukulele"), (HAND, 7.0), (AGE, 0.5), (ROOM, 0.2), (ROOM_SIZE, 0.1)],
            &[tape(0.6, 0.35), chorus(0.0, 0.5, 0.9, 0.9), eq(2.0, 2.0, 500.0, -8.0, 80.0)],
        ),
        s(
            dust,
            "Zither, chopped",
            &[on("Zither with chords"), (HAND, 5.0), (RING, 0.7), (ROOM, 0.1)],
            &[tape(0.6, 0.5), eq(-10.0, 5.0, 1100.0, -14.0, 220.0), pulse(1.0, 7.0, 0.85)],
        ),
        s(
            dust,
            "Mandolin from an old record",
            &[on("Mandolin"), (TREMOLO, 1.0), (TREM_RATE, 11.0), (AGE, 0.8), (ROOM, 0.3), (ROOM_SIZE, 0.2)],
            &[eq(-14.0, 6.0, 1500.0, -18.0, 320.0), drive(0.0, 0.5, 0.5), chorus(0.0, 1.4, 0.4, 0.8)],
        ),
        // ---- house and pop ----
        s(
            club,
            "Harp plucks, dotted echo",
            &[on("Harp, Celtic"), (HAND, 2.0), (RING, 0.4), (ROOM, 0.0), (BRIGHT, 0.3)],
            &[comp(0.8, 0.8), eq(-8.0, 0.0, 900.0, 5.0, 180.0), echo(2.0, 8.0, 0.45, 0.35, 0.6), space(3.0, 0.2, 1.8, 0.7)],
        ),
        s(
            club,
            "Desert house",
            &with(&[&[on("Oud"), (HAND, 4.0), (RING, 0.5), (ROOM, 0.0), scale("Bayati")], &grace(1.0, 0.3)]),
            &[tape(0.45, 0.6), comp(0.7, 0.8), echo(3.0, 8.0, 0.6, 0.4, 0.4), space(3.0, 0.2, 2.0, 0.5)],
        ),
        s(
            club,
            "Kora under the kick",
            &[on("Kora"), PLAYS, roll("Kora: waterfall"), (ROOM, 0.0), (HUMAN, 0.1)],
            &[comp(0.8, 0.8), pulse(1.0, 5.0, 0.95), space(2.0, 0.28, 2.6, 0.6)],
        ),
        s(
            club,
            "Ukulele for an advert",
            &[on("Ukulele"), PLAYS, roll("Ukulele: soft shuffle"), (HAND, 1.0), (ROOM, 0.05), (BRIGHT, 0.2)],
            &[comp(0.7, 0.7), eq(-6.0, 0.0, 900.0, 4.0, 150.0), space(0.0, 0.12, 0.5, 0.6)],
        ),
        s(
            club,
            "Charango and dub",
            &[on("Charango"), (HAND, 3.0), (RING, 0.6), (ROOM, 0.0)],
            &[eq(-10.0, 0.0, 900.0, 3.0, 240.0), echo(3.0, 9.0, 0.7, 0.45, 0.35), space(3.0, 0.24, 2.4, 0.5)],
        ),
        // ---- arabia ----
        s(
            east,
            "Oud with long echoes",
            &with(&[&[on("Oud"), (HAND, 6.0), (TREMOLO, 1.0), (TREM_RATE, 13.0), scale("Rast")], &drone(1.0, -10.0)]),
            &[tape(0.35, 0.5), echo(1.0, 5.0, 0.5, 0.3, 0.35), space(2.0, 0.34, 4.0, 0.45)],
        ),
        s(
            east,
            "Qanun, plucked with one hand",
            &with(&[&[on("Qanun"), (HAND, 2.0), (RING, 0.5), scale("Saba"), (PAIRS, 1.0), (ROOM, 0.1)], &grace(4.0, 0.3)]),
            &[tape(0.35, 0.6)],
        ),
        s(east, "Tar, trembling", &[on("Tar"), (TREMOLO, 2.0), (TREM_RATE, 16.0), (HAND, 4.0), scale("Homayun"), (ROOM, 0.25)], &[]),
        // ---- india ----
        s(
            india,
            "Sitar, long pulls",
            &with(&[
                &[on("Sitar"), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.45), (TARAF, 1.0), (TARAF_RING, 9.0), scale("Yaman")],
                &drone(3.0, -8.0),
            ]),
            &[tape(0.4, 0.6), space(2.0, 0.3, 4.0, 0.5)],
        ),
        s(
            india,
            "Sitar of the sixties, amp and phaser",
            &with(&[&[on("Sitar"), (HAND, 5.0), (BUZZ, 0.6), (ROOM, 0.0)], &grace(6.0, 0.3)]),
            &[drive(0.0, 0.5, 0.6), phaser(0.4, 0.8, 0.5, 0.7), comp(0.6, 0.7)],
        ),
        s(
            india,
            "Sarod, night raga",
            &with(&[
                &[on("Sarod"), (LEGATO, 2.0), (REACH, 7.0), (GLIDE, 0.3), scale("Darbari"), (HAND, 4.0), (VIB_SELF, 0.4)],
                &drone(1.0, -12.0),
            ]),
            &[tape(0.5, 0.45), space(4.0, 0.3, 3.6, 0.35)],
        ),
        // ---- east asia ----
        s(asia, "Pipa rain", &[on("Pipa"), PLAYS, roll("Plectrum: rain"), (HAND, 2.0), (ROOM, 0.3)], &[]),
        s(
            asia,
            "Shamisen and thunder",
            &with(&[&[on("Shamisen"), (HAND, 4.0), (STRIKE, 1.0), (SIZE, 1.4), (ROOM, 0.1)], &grace(2.0, 0.3)]),
            &[drive(0.0, 0.55, 0.5), comp(0.7, 0.8), space(5.0, 0.35, 4.0, 0.3)],
        ),
        s(
            asia,
            "Guzheng, sweeping",
            &[on("Guzheng"), PLAYS, roll("Zither: long sweep"), scale("Gong"), (RING, 1.6), (HAND, 2.0)],
            &[space(2.0, 0.26, 3.0, 0.6)],
        ),
        // ---- africa ----
        s(
            africa,
            "Ngoni in the evening",
            &[on("Ngoni"), PLAYS, roll("Hunter's harp"), (HAND, 7.0), scale("Five notes, minor"), (BUZZ, 0.3)],
            &[tape(0.55, 0.5), space(0.0, 0.2, 0.8, 0.5)],
        ),
        s(
            africa,
            "Desert blues",
            &with(&[
                &[on("Ngoni"), (SIZE, 1.3), (LEGATO, 1.0), (REACH, 5.0), scale("Blues"), (ROOM, 0.05)],
                &drone(1.0, -6.0),
                &grace(1.0, 0.3),
            ]),
            &[drive(0.0, 0.6, 0.55), comp(0.7, 0.7), echo(1.0, 10.0, 0.2, 0.2, 0.4)],
        ),
        s(
            africa,
            "Lyre with a buzzing belly",
            &[on("Bass lyre, buzzing"), (BUZZ, 1.0), (SIZE, 1.5), (RING, 1.5), (HAND, 7.0), scale("Tezeta"), (ROOM, 0.3)],
            &[],
        ),
        // ---- harps ----
        s(
            harp,
            "Harp, close, dry, short",
            &[on("Harp, concert"), (DISTANCE, 0.0), (ROOM, 0.0), (RING, 0.3), (HAND, 1.0), (PLACE, 0.6), (RELEASE, 0.05)],
            &[comp(0.5, 0.7)],
        ),
        s(
            harp,
            "Harp, waltzing",
            &[on("Harp, Celtic"), PLAYS, roll("Harp: triplets"), (RING, 1.3), (ROOM, 0.35)],
            &[space(1.0, 0.18, 1.6, 0.6)],
        ),
        s(
            harp,
            "Kantele, frozen strings",
            &[on("Kantele"), (RING, 3.0), (HAND, 2.0), (EDGE, 0.6), (RELEASE, 6.0), scale("Raised fourth, minor")],
            &[space(5.0, 0.42, 7.0, 0.8)],
        ),
        // ---- small ----
        s(
            small,
            "Mandolin and slap echo",
            &with(&[&[on("Mandolin"), (HAND, 4.0), (PAIRS, 10.0), (ROOM, 0.0)], &grace(3.0, 0.25)]),
            &[echo(1.0, 10.0, 0.1, 0.4, 0.6), comp(0.5, 0.7)],
        ),
        s(
            small,
            "Balalaika, village band",
            &[on("Balalaika"), PLAYS, roll("Balalaika: march"), (HAND, 1.0), (ROOM, 0.3), (ROOM_SIZE, 0.2)],
            &[],
        ),
        s(
            small,
            "Bouzouki for a slow air",
            &with(&[&[on("Bouzouki, Irish"), (HAND, 7.0), (RING, 1.8), (SPREAD, 0.05), scale("Dorian")], &drone(1.0, -9.0)]),
            &[space(2.0, 0.24, 3.0, 0.5)],
        ),
        // ---- skins ----
        s(
            skin,
            "Banjo with mandolin strings",
            &with(&[&[on("Banjo with mandolin strings"), (HAND, 4.0), (TREMOLO, 1.0), (TREM_RATE, 14.0)], &grace(5.0, 0.15)]),
            &[tape(0.35, 0.7)],
        ),
        s(
            skin,
            "Banjo, muted with a sock",
            &[on("Banjo, five strings"), (RING, 0.2), (BRIGHT, -0.7), (HAND, 7.0), (PLACE, -0.6), (STRIKE, 0.2), (ROOM, 0.1)],
            &[tape(0.6, 0.45), comp(0.8, 0.8)],
        ),
        s(
            skin,
            "Swamp banjo through an amp",
            &[on("Banjo, five strings"), PLAYS, roll("Banjo: clawhammer"), (HAND, 7.0), (SIZE, 1.3), (ROOM, 0.0)],
            &[drive(0.0, 0.7, 0.45), comp(0.6, 0.7), sway(1.0, 4.6, 0.5)],
        ),
        // ---- rolls ----
        s(
            rolls,
            "Seven steps, saz and drone",
            &with(&[&[on("Saz, long neck"), PLAYS, roll("Saz: seven"), (HAND, 3.0), (ACCENT, 0.8)], &drone(1.0, -4.0)]),
            &[],
        ),
        s(
            rolls,
            "Slow lute, broken chords",
            &[on("Lute, renaissance"), PLAYS, roll("Lute: arpeggio"), (HAND, 1.0), (RING, 1.4), (ROOM, 0.5), (ROOM_SIZE, 0.7)],
            &[tape(0.3, 0.6)],
        ),
        // ---- film ----
        s(
            film,
            "Strings backwards",
            &[on("Harp with wire strings"), (RING, 3.0), (RELEASE, 4.0), (HAND, 2.0), (ROOM, 0.1)],
            &[lfo(4.0, 2.0), space(2.0, 0.42, 5.0, 0.6), chorus(1.0, 0.3, 0.6, 0.5)],
        )
        .moved(own, 0, 1, LEVEL, 0.28),
        s(
            film,
            "Drones for a sandstorm",
            &with(&[&[on("Tanpura"), (SIZE, 1.7), (BUZZ, 0.8), (RING, 3.0), (TARAF, 1.0)], &drone(3.0, 3.0)]),
            &[drive(0.0, 0.5, 0.4), phaser(0.06, 0.9, 0.6, 0.6), space(5.0, 0.45, 9.0, 0.25)],
        ),
        s(
            film,
            "Little music for a clock",
            &[on("Cura"), (SIZE, 0.6), (HAND, 5.0), (PLACE, 0.8), (RING, 0.6), (ROOM, 0.2)],
            &[tape(0.4, 0.6), pulse(0.0, 10.0, 0.9), echo(2.0, 11.0, 0.5, 0.35, 0.6), space(1.0, 0.24, 1.6, 0.6)],
        ),
        s(
            film,
            "Beneath the temple",
            &[on("Contrabass balalaika"), (SIZE, 1.7), (HAND, 7.0), (RING, 2.4), (BRIGHT, -0.6), (SPREAD, 0.1), scale("Kumoi")],
            &[tape(0.5, 0.35), space(5.0, 0.5, 9.0, 0.2)],
        ),
    ]
}

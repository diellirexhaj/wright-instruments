//! The built-in sounds of Hammerwright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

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

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let grand = "Concert grand";
    let studio = "Studio and baby grands";
    let up = "Uprights";
    let old = "Old pianos";
    let far = "Strings and plucks";
    let bars = "Bars and bells";
    let film = "Film and pop";
    let two = "Two at once";
    vec![
        s(grand, "Concert grand", &[]),
        s(grand, "From the tenth row", &[(VIEW, 1.0), (DISTANCE, 0.75), (ROOM, 0.45), (ROOM_SIZE, 0.75)]),
        s(grand, "Recital, spaced pair", &[(VIEW, 5.0), (DISTANCE, 0.5), (ROOM, 0.38), (ROOM_SIZE, 0.6), (LID, 1.0)]),
        s(grand, "Soft light", &[(SOFT, -0.4), (MEDIUM, -0.35), (LOUD, -0.2), (LID, 0.4), (KNOCK, 0.2), (AFTER, 1.3)]),
        s(grand, "Bright solo", &[(MEDIUM, 0.35), (LOUD, 0.45), (BRIGHT, 0.25), (LID, 1.0)]),
        s(grand, "Thunder", &[(SIZE, 1.35), (LOUD, 0.3), (CLANG, 0.7), (BODY, 1.4), (SYMPATHY, 1.5), (DYNAMICS, 48.0)]),
        s(grand, "Jazz trio", &[(VIEW, 2.0), (ROOM, 0.1), (MEDIUM, 0.15), (DECAY, 0.85), (LID, 0.6), (SPREAD, 0.6)]),
        s(grand, "Lid closed", &[(LID, 0.1), (BRIGHT, -0.3), (VIEW, 3.0), (BODY, 1.35)]),
        s(grand, "Four metres long", &[(SIZE, 1.6), (STIFF, 0.4), (DECAY, 1.8), (AFTER, 1.5), (CLANG, 0.5)]),
        s(studio, "Studio grand", &[(MODEL, 1.0), (VIEW, 2.0), (ROOM, 0.12)]),
        s(studio, "Singer and piano", &[(MODEL, 1.0), (SOFT, -0.2), (MEDIUM, -0.1), (ROOM, 0.25), (SPREAD, 0.7)]),
        s(studio, "Mix cutter", &[(MODEL, 1.0), (VIEW, 2.0), (BODY, 0.6), (BRIGHT, 0.35), (MEDIUM, 0.4), (LOUD, 0.5), (ROOM, 0.05)]),
        s(studio, "Mono, 1958", &[(MODEL, 1.0), (VIEW, 4.0), (BRIGHT, -0.2), (ROOM, 0.3), (ROOM_SIZE, 0.35), (UNISON, 1.6)]),
        s(studio, "Baby grand", &[(MODEL, 2.0)]),
        s(studio, "Living room", &[(MODEL, 2.0), (VIEW, 0.0), (ROOM, 0.3), (ROOM_SIZE, 0.2), (UNISON, 1.8), (CHARACTER, 0.5)]),
        s(up, "Upright", &[(MODEL, 3.0)]),
        s(up, "Practice room", &[(MODEL, 3.0), (ROOM, 0.35), (ROOM_SIZE, 0.15), (UNISON, 2.2), (KNOCK, 0.6)]),
        s(up, "Saloon", &[(MODEL, 4.0)]),
        s(up, "Ragtime roll", &[(MODEL, 4.0), (UNISON, 1.5), (DECAY, 0.7), (LOUD, 0.4), (VIEW, 2.0)]),
        s(up, "Felt", &[(MODEL, 5.0), (KNOCK, 0.55), (LIFT, 0.6), (PEDAL, 0.5), (VIEW, 2.0)]),
        s(up, "Felt at night", &[(MODEL, 5.0), (KNOCK, 0.7), (LIFT, 0.7), (ROOM, 0.35), (ROOM_SIZE, 0.5), (SOFT, -0.3), (AFTER, 1.6)]),
        s(up, "Left in the barn", &[(MODEL, 4.0), (UNISON, 3.4), (CHARACTER, 1.0), (DAMPER, 3.0), (STRETCH, 0.0), (BODY, 1.5)])
            .array("key tune", (0..88).map(|k| 9.0 * ((k * 37 % 19) as f32 / 9.0 - 1.0)).collect()),
        s(old, "Fortepiano 1795", &[(MODEL, 6.0)]),
        s(old, "Drawing room 1840", &[(MODEL, 7.0), (ROOM, 0.3), (ROOM_SIZE, 0.35)]),
        s(old, "Clavichord", &[(MODEL, 10.0), (VIEW, 2.0), (ROOM, 0.1)]),
        s(old, "Harpsichord", &[(MODEL, 9.0), (DYNAMICS, 6.0)]),
        s(old, "Harpsichord in church", &[(MODEL, 9.0), (DYNAMICS, 6.0), (ROOM, 0.6), (ROOM_SIZE, 0.9), (VIEW, 1.0)]),
        s(far, "Concert harp", &[(MODEL, 11.0), (VIEW, 5.0)]),
        s(far, "Harp in the mist", &[(MODEL, 11.0), (DECAY, 1.8), (ROOM, 0.7), (ROOM_SIZE, 0.95), (SYMPATHY, 1.6)]),
        s(far, "Cimbalom", &[(MODEL, 12.0)]),
        s(far, "Bowed by a machine", &[(MODEL, 12.0), (SOFT, 0.8), (MEDIUM, 0.8), (STRIKE, 0.35), (DECAY, 2.5), (SYMPATHY, 2.0)]),
        fx(
            s(film, "Electric grand", &[(MODEL, 8.0), (ROOM, 0.0)]),
            &[(C::CHORUS, 1.0), (C::CHORUS_RATE, 0.5), (C::CHORUS_MIX, 0.45), (C::EQ, 1.0), (C::EQ_HIGH, 4.0)],
        ),
        fx(
            s(film, "Eighties ballad", &[(MODEL, 8.0), (LOUD, 0.4), (MEDIUM, 0.3), (ROOM, 0.0)]),
            &[
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_DECAY, 2.6),
                (C::REVERB_MIX, 0.3),
            ],
        ),
        fx(
            s(film, "Pop stack", &[(MODEL, 1.0), (VIEW, 2.0), (MEDIUM, 0.4), (LOUD, 0.4), (ROOM, 0.05)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.6), (C::EQ, 1.0), (C::EQ_HIGH, 5.0), (C::EQ_CUT, 90.0)],
        ),
        fx(
            s(film, "Endless", &[(SOFT, -0.5), (MEDIUM, -0.5), (LOUD, -0.4), (DECAY, 2.4), (AFTER, 2.0), (KNOCK, 0.05)]),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 9.0),
                (C::REVERB_MIX, 0.55),
                (C::DELAY, 1.0),
                (C::DELAY_MIX, 0.25),
            ],
        ),
        fx(
            s(film, "Tape found in the attic", &[(MODEL, 3.0), (UNISON, 2.5), (VIEW, 4.0), (BRIGHT, -0.4)]),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.45),
                (C::DRIVE_TONE, 0.4),
                (C::CHORUS, 1.0),
                (C::CHORUS_RATE, 0.35),
                (C::CHORUS_DEPTH, 0.3),
                (C::CHORUS_MIX, 0.6),
            ],
        ),
        fx(
            s(film, "Under water", &[(SOFT, -0.6), (MEDIUM, -0.7), (LOUD, -0.7), (BRIGHT, -0.7)]),
            &[(C::PHASER, 1.0), (C::PHASER_RATE, 0.12), (C::REVERB, 1.0), (C::REVERB_MIX, 0.5), (C::REVERB_DECAY, 6.0)],
        ),
        fx(
            s(film, "Prepared with screws", &[(STIFF, 5.0), (UNISON, 4.0), (DECAY, 0.35), (STRIKE, 0.5), (KNOCK, 0.9), (CHARACTER, 1.0)]),
            &[],
        ),
        s(two, "Grand and celesta", &[(SECOND, 1.0), (MODEL2, 14.0), (BALANCE, 0.42)]),
        s(two, "Grand over bells", &[(SECOND, 1.0), (MODEL2, 15.0), (BALANCE, 0.35), (OCTAVE2, -1.0), (ROOM, 0.45), (ROOM_SIZE, 0.7)]),
        s(two, "Felt and harp", &[(MODEL, 5.0), (SECOND, 1.0), (MODEL2, 11.0), (BALANCE, 0.55), (ROOM, 0.4), (ROOM_SIZE, 0.6)]),
        s(
            two,
            "Two harpsichords, an octave apart",
            &[(MODEL, 9.0), (SECOND, 1.0), (MODEL2, 9.0), (OCTAVE2, 1.0), (BALANCE, 0.4), (DYNAMICS, 6.0)],
        ),
        s(two, "Marimba left, vibraphone right", &[(MODEL, 17.0), (SECOND, 2.0), (MODEL2, 16.0), (POINT, 60.0)]),
        s(two, "Cimbalom when it gets loud", &[(SECOND, 3.0), (MODEL2, 12.0), (FROM, 0.7)]),
        s(two, "Between grand and harpsichord", &[(SECOND, 4.0), (MODEL2, 9.0), (BALANCE, 0.45), (DYNAMICS, 24.0)]),
        s(two, "A clavichord two metres long", &[(MODEL, 1.0), (SECOND, 4.0), (MODEL2, 10.0), (BALANCE, 0.4)]),
        s(two, "Glass upright", &[(MODEL, 3.0), (SECOND, 1.0), (MODEL2, 19.0), (OCTAVE2, 1.0), (BALANCE, 0.3), (DECAY, 1.4)]),
        s(bars, "Toy piano", &[(MODEL, 13.0), (VIEW, 2.0)]),
        s(bars, "Celesta", &[(MODEL, 14.0)]),
        s(bars, "Tubular bells", &[(MODEL, 15.0), (ROOM, 0.5), (ROOM_SIZE, 0.8)]),
        s(bars, "Marimba", &[(MODEL, 16.0)]),
        fx(s(bars, "Vibraphone", &[(MODEL, 17.0)]), &[(C::TREM, 1.0), (C::TREM_KIND, 1.0), (C::TREM_RATE, 5.6), (C::TREM_DEPTH, 0.35)]),
        s(bars, "Vibraphone, motor off", &[(MODEL, 17.0), (DAMPER, 2.0), (ROOM, 0.3)]),
        s(bars, "Thumb piano", &[(MODEL, 18.0), (VIEW, 2.0)]),
        s(bars, "Glockenspiel", &[(MODEL, 19.0), (SOFT, -0.4), (MEDIUM, -0.3)]),
        s(bars, "Music box", &[(MODEL, 18.0), (STRIKE, 0.4), (DECAY, 2.6), (KNOCK, 0.6), (LIFT, 0.0), (ROOM, 0.3)]),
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
        // On all of these macro 1 opens the sound, macro 2 lets it ring and macro 3 adds the room.
        Preset::new(bank, name)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, BRIGHT, 0.4)
            .moved(own, 4, 11, DECAY, 0.35)
            .moved(own, 5, 12, ROOM, 0.6)
    };
    let dark = "Trap and drill";
    let dust = "Lo-fi and dust";
    let house = "House and breaks";
    let soul = "Soul and ballads";
    let toys = "Prepared and toys";
    let layers = "Layers";
    let swells = "Swells and tides";
    vec![
        // ---- trap and drill ----
        s(
            dark,
            "Dark piano",
            &[(MODEL, 1.0), (SOFT, -0.5), (MEDIUM, -0.45), (LOUD, -0.35), (BRIGHT, -0.45), (BODY, 1.4), (ROOM, 0.05)],
            &[tape(0.3, 0.35), space(2.0, 0.3, 3.2, 0.25)],
        ),
        s(
            dark,
            "Cold keys, dotted echo",
            &[(MODEL, 3.0), (VIEW, 4.0), (MEDIUM, 0.35), (LOUD, 0.35), (DECAY, 0.4), (ROOM, 0.0), (KNOCK, 0.15)],
            &[eq(-7.0, 4.0, 1900.0, 2.0, 160.0), echo(2.0, 8.0, 0.4, 0.32, 0.4), space(2.0, 0.22, 2.4, 0.4)],
        ),
        s(
            dark,
            "Haunted music box",
            &[(MODEL, 19.0), (SOFT, -0.7), (MEDIUM, -0.6), (LOUD, -0.5), (STRIKE, 0.5), (KNOCK, 0.4), (ROOM, 0.0)],
            &[tape(0.35, 0.4), chorus(0.0, 0.9, 0.9, 0.8), space(5.0, 0.42, 6.0, 0.3)],
        )
        .array("key tune", (0..88).map(|k| 14.0 * ((k * 29 % 17) as f32 / 8.0 - 1.0)).collect()),
        s(
            dark,
            "Low octaves, heavy",
            &[
                (SIZE, 1.5),
                (SECOND, 1.0),
                (MODEL2, 1.0),
                (OCTAVE2, -1.0),
                (BALANCE, 0.6),
                (LOUD, 0.3),
                (CLANG, 0.8),
                (UNISON, 1.6),
                (ROOM, 0.05),
            ],
            &[drive(0.0, 0.5, 0.45), comp(0.7, 0.6), eq(3.0, -3.0, 420.0, -2.0, 35.0)],
        ),
        s(
            dark,
            "Short and muffled",
            &[(MODEL, 5.0), (DECAY, 0.16), (AFTER, 0.2), (DAMPER, 0.3), (KNOCK, 0.7), (BRIGHT, -0.3), (SYMPATHY, 0.0), (ROOM, 0.0)],
            &[drive(0.0, 0.45, 0.4), comp(0.8, 0.9)],
        ),
        s(
            dark,
            "Through a phone",
            &[(MODEL, 1.0), (VIEW, 4.0), (MEDIUM, 0.3), (ROOM, 0.0)],
            &[eq(-18.0, 9.0, 1500.0, -16.0, 480.0), drive(0.0, 0.55, 0.45), comp(0.8, 0.8)],
        ),
        s(
            dark,
            "Ice on top",
            &[(MODEL, 1.0), (SOFT, -0.3), (MEDIUM, -0.2), (SECOND, 1.0), (MODEL2, 14.0), (OCTAVE2, 2.0), (BALANCE, 0.6), (ROOM, 0.0)],
            &[eq(-4.0, 0.0, 900.0, 6.0, 90.0), space(3.0, 0.4, 3.8, 0.8)],
        ),
        s(
            dark,
            "Last row of an empty hall",
            &[(MODEL, 3.0), (VIEW, 1.0), (DISTANCE, 1.0), (BRIGHT, -0.5), (LOUD, 0.3), (ROOM, 0.7), (ROOM_SIZE, 1.0)],
            &[eq(-3.0, 3.0, 700.0, -8.0, 110.0), space(4.0, 0.6, 7.0, 0.25)],
        ),
        s(
            dark,
            "Fuzzed keys",
            &[(MODEL, 2.0), (VIEW, 4.0), (DECAY, 1.6), (ROOM, 0.0), (MEDIUM, 0.2)],
            &[drive(2.0, 0.55, 0.42), eq(0.0, -4.0, 500.0, -3.0, 70.0), space(0.0, 0.2, 0.8, 0.4)],
        ),
        s(
            dark,
            "Slowed down",
            &[(MODEL, 4.0), (SIZE, 1.6), (STIFF, 2.2), (UNISON, 2.6), (DECAY, 2.0), (BRIGHT, -0.6), (ROOM, 0.1), (STRETCH, 0.2)],
            &[tape(0.5, 0.25), chorus(0.0, 0.28, 1.0, 0.7), space(2.0, 0.28, 4.0, 0.2)],
        ),
        s(
            dark,
            "Filter that opens in four bars",
            &[(MODEL, 1.0), (LOUD, 0.5), (MEDIUM, 0.5), (ROOM, 0.0), (SPREAD, 0.4)],
            &[pulse(2.0, 1.0, 1.0), drive(0.0, 0.4, 0.7), echo(1.0, 7.0, 0.4, 0.25, 0.3)],
        ),
        s(
            dark,
            "Siren street",
            &[(MODEL, 8.0), (DECAY, 0.7), (BRIGHT, -0.35), (ROOM, 0.0), (MEDIUM, 0.2)],
            &[chorus(2.0, 0.22, 0.9, 0.7), echo(1.0, 9.0, 0.5, 0.35, 0.3), space(5.0, 0.25, 4.5, 0.3)],
        ),
        // ---- lo-fi ----
        s(
            dust,
            "Dusty sample",
            &[(MODEL, 2.0), (VIEW, 4.0), (ROOM, 0.12), (ROOM_SIZE, 0.2), (UNISON, 1.6)],
            &[eq(-2.0, 3.0, 750.0, -12.0, 120.0), crush(0.42, 0.42), comp(0.6, 0.7)],
        ),
        s(
            dust,
            "Worn cassette",
            &[(MODEL, 5.0), (KNOCK, 0.6), (LIFT, 0.5), (ROOM, 0.1)],
            &[tape(0.6, 0.3), chorus(0.0, 0.55, 1.0, 0.95), eq(2.0, 2.0, 500.0, -9.0, 80.0)],
        ),
        s(
            dust,
            "Rain on the window",
            &[(MODEL, 5.0), (SOFT, -0.4), (MEDIUM, -0.4), (LIFT, 1.0), (PEDAL, 0.8), (VIEW, 2.0), (AFTER, 1.8), (ROOM, 0.2)],
            &[sway(2.0, 0.15, 0.7), echo(1.0, 5.0, 0.3, 0.18, 0.2), space(1.0, 0.3, 1.6, 0.35)],
        ),
        s(
            dust,
            "Study hour",
            &[
                (MODEL, 3.0),
                (SOFT, -0.3),
                (MEDIUM, -0.25),
                (LOUD, -0.4),
                (DECAY, 0.6),
                (KNOCK, 0.5),
                (VIEW, 2.0),
                (SPREAD, 0.35),
                (ROOM, 0.08),
            ],
            &[tape(0.4, 0.38), comp(0.7, 0.4), eq(3.0, -2.0, 1200.0, -5.0, 55.0)],
        ),
        s(
            dust,
            "Jazz record, chopped",
            &[(VIEW, 4.0), (DECAY, 0.6), (DAMPER, 0.4), (MEDIUM, 0.2), (ROOM, 0.35), (ROOM_SIZE, 0.3)],
            &[eq(-9.0, 6.0, 1000.0, -14.0, 220.0), drive(0.0, 0.5, 0.35), pulse(1.0, 7.0, 0.55)],
        ),
        s(
            dust,
            "Broken sampler",
            &[(MODEL, 1.0), (VIEW, 4.0), (ROOM, 0.0), (DECAY, 0.8), (LOUD, 0.4)],
            &[crush(0.72, 0.6), eq(0.0, 0.0, 900.0, -4.0, 90.0), echo(0.0, 11.0, 0.45, 0.2, 0.3)],
        ),
        s(
            dust,
            "Seasick upright",
            &[(MODEL, 3.0), (UNISON, 3.0), (CHARACTER, 0.8), (ROOM, 0.15)],
            &[chorus(0.0, 3.6, 1.0, 1.0), tape(0.35, 0.45)],
        ),
        s(
            dust,
            "Bedroom, windows closed",
            &[(MODEL, 2.0), (VIEW, 3.0), (LID, 0.0), (BRIGHT, -0.6), (BODY, 1.8), (KNOCK, 0.6), (ROOM, 0.3), (ROOM_SIZE, 0.05)],
            &[comp(0.5, 0.5), sway(0.0, 0.4, 0.5)],
        ),
        s(
            dust,
            "Old film, second reel",
            &[(MODEL, 7.0), (UNISON, 2.4), (VIEW, 4.0), (ROOM, 0.3)],
            &[eq(-10.0, 5.0, 1300.0, -15.0, 260.0), chorus(0.0, 1.6, 0.7, 0.9), tape(0.55, 0.4)],
        ),
        // ---- house and breaks ----
        s(
            house,
            "House piano",
            &[(MODEL, 1.0), (VIEW, 2.0), (SOFT, 0.3), (MEDIUM, 0.55), (LOUD, 0.7), (BODY, 0.5), (KNOCK, 0.15), (DAMPER, 0.5), (ROOM, 0.0)],
            &[comp(0.85, 0.8), eq(-6.0, 3.0, 2200.0, 6.0, 140.0), space(3.0, 0.14, 1.1, 0.7)],
        ),
        s(
            house,
            "Rave stabs",
            &[
                (MODEL, 8.0),
                (LOUD, 0.8),
                (MEDIUM, 0.8),
                (DECAY, 0.35),
                (DAMPER, 0.3),
                (SECOND, 1.0),
                (MODEL2, 1.0),
                (OCTAVE2, 1.0),
                (BALANCE, 0.5),
                (ROOM, 0.0),
            ],
            &[crush(0.25, 0.85), comp(0.9, 0.9), space(3.0, 0.34, 1.6, 0.7)],
        ),
        s(
            house,
            "Garage chords",
            &[(MODEL, 8.0), (DECAY, 0.3), (DAMPER, 0.25), (AFTER, 0.3), (BRIGHT, -0.15), (ROOM, 0.0)],
            &[chorus(1.0, 0.6, 0.6, 0.6), echo(2.0, 8.0, 0.3, 0.25, 0.5), comp(0.6, 0.8)],
        ),
        s(
            house,
            "Deep chord in dub",
            &[(MODEL, 1.0), (SOFT, -0.4), (MEDIUM, -0.4), (LOUD, -0.4), (DECAY, 0.22), (BRIGHT, -0.5), (ROOM, 0.0)],
            &[phaser(0.18, 0.8, 0.6, 0.6), echo(3.0, 8.0, 0.68, 0.5, 0.3), space(3.0, 0.3, 3.0, 0.3)],
        ),
        s(
            house,
            "Ducks under the kick",
            &[(MODEL, 1.0), (SOFT, 0.2), (MEDIUM, 0.4), (LOUD, 0.4), (DECAY, 1.8), (ROOM, 0.0)],
            &[comp(0.8, 0.7), pulse(1.0, 5.0, 0.92), space(2.0, 0.2, 2.2, 0.5)],
        ),
        s(
            house,
            "Broken beat, wide",
            &[(MODEL, 1.0), (VIEW, 5.0), (LOUD, 0.6), (MEDIUM, 0.5), (SPREAD, 1.0), (DAMPER, 0.6), (ROOM, 0.0)],
            &[eq(-10.0, 0.0, 900.0, 5.0, 250.0), echo(2.0, 9.0, 0.5, 0.3, 0.7), space(2.0, 0.4, 4.0, 0.7), vec![(C::WIDTH, 1.6)]],
        ),
        s(
            house,
            "Festival octaves",
            &[
                (MODEL, 1.0),
                (MEDIUM, 0.6),
                (LOUD, 0.8),
                (SECOND, 1.0),
                (MODEL2, 8.0),
                (OCTAVE2, -1.0),
                (BALANCE, 0.5),
                (UNISON, 1.8),
                (ROOM, 0.05),
            ],
            &[comp(0.9, 0.5), eq(-3.0, -2.0, 500.0, 7.0, 90.0), chorus(3.0, 0.5, 0.4, 0.5), space(2.0, 0.25, 2.6, 0.7)],
        ),
        s(
            house,
            "Beach in the afternoon",
            &[(MODEL, 1.0), (MEDIUM, 0.2), (DECAY, 0.5), (SECOND, 1.0), (MODEL2, 16.0), (OCTAVE2, 1.0), (BALANCE, 0.65), (ROOM, 0.1)],
            &[eq(-4.0, 0.0, 900.0, 3.0, 120.0), echo(1.0, 8.0, 0.35, 0.22, 0.5)],
        ),
        s(
            house,
            "Log drum and keys",
            &[
                (MODEL, 16.0),
                (SIZE, 1.4),
                (DECAY, 0.5),
                (LOUD, 0.5),
                (SECOND, 1.0),
                (MODEL2, 8.0),
                (OCTAVE2, 1.0),
                (BALANCE, 0.35),
                (ROOM, 0.0),
            ],
            &[drive(0.0, 0.55, 0.5), eq(6.0, 0.0, 900.0, 0.0, 30.0), comp(0.6, 0.9)],
        ),
        // ---- soul ----
        s(
            soul,
            "Slow jam",
            &[(MODEL, 1.0), (SOFT, -0.35), (MEDIUM, -0.25), (AFTER, 1.6), (VIEW, 2.0), (ROOM, 0.05)],
            &[chorus(3.0, 0.5, 0.7, 0.6), space(3.0, 0.32, 2.8, 0.45), eq(3.0, -3.0, 600.0, 2.0, 40.0)],
        ),
        s(
            soul,
            "Choir rehearsal",
            &[(SIZE, 1.2), (MEDIUM, 0.2), (LOUD, 0.35), (BODY, 1.5), (UNISON, 1.4), (VIEW, 1.0), (ROOM, 0.4), (ROOM_SIZE, 0.55)],
            &[comp(0.6, 0.5), eq(2.0, 2.0, 1600.0, 1.0, 40.0)],
        ),
        s(
            soul,
            "After midnight",
            &[(MODEL, 2.0), (SOFT, -0.3), (MEDIUM, -0.3), (BRIGHT, -0.2), (ROOM, 0.1)],
            &[sway(0.0, 3.2, 0.7), space(3.0, 0.22, 2.0, 0.4)],
        ),
        s(
            soul,
            "Piano over vibraphone",
            &[(MODEL, 8.0), (MEDIUM, -0.2), (SECOND, 1.0), (MODEL2, 17.0), (OCTAVE2, 1.0), (BALANCE, 0.6), (ROOM, 0.05)],
            &[sway(1.0, 5.2, 0.35), space(3.0, 0.24, 2.4, 0.6)],
        ),
        s(
            soul,
            "Memphis, small room",
            &[(MODEL, 3.0), (MEDIUM, 0.3), (LOUD, 0.5), (DECAY, 0.7), (KNOCK, 0.5), (VIEW, 4.0), (ROOM, 0.35), (ROOM_SIZE, 0.25)],
            &[drive(0.0, 0.35, 0.6), comp(0.7, 0.75), eq(2.0, 4.0, 1100.0, -3.0, 70.0)],
        ),
        s(
            soul,
            "Radio ballad",
            &[(MODEL, 1.0), (MEDIUM, 0.15), (LOUD, 0.3), (SYMPATHY, 1.6), (AFTER, 1.4), (LID, 1.0), (ROOM, 0.1)],
            &[eq(0.0, -4.0, 450.0, 4.0, 60.0), comp(0.45, 0.3), space(2.0, 0.3, 3.4, 0.6)],
        ),
        // ---- prepared and toys ----
        s(
            toys,
            "Rubber between the strings",
            &[(DECAY, 0.15), (AFTER, 0.1), (STIFF, 0.3), (STRIKE, 2.4), (MEDIUM, -0.3), (KNOCK, 0.8), (SYMPATHY, 0.5), (BODY, 1.6)],
            &[],
        ),
        s(
            toys,
            "Coins on the strings",
            &[(MODEL, 2.0), (STIFF, 6.0), (UNISON, 6.0), (DECAY, 0.6), (CHARACTER, 1.0), (LOUD, 0.6), (MEDIUM, 0.5), (DUPLEX, 1.0)],
            &[drive(3.0, 0.3, 0.8)],
        ),
        s(toys, "Every second note muted", &[(MODEL, 1.0), (ROOM, 0.3), (KNOCK, 0.7), (VIEW, 2.0), (LOUD, 0.3)], &[pulse(0.0, 5.0, 0.5)])
            .array("key decay", (0..88).map(|k| if k % 2 == 0 { -1.0 } else { 0.4 }).collect())
            .array("key strike", (0..88).map(|k| if k % 2 == 0 { 0.8 } else { 0.0 }).collect())
            .array("key volume", (0..88).map(|k| if k % 2 == 0 { 3.0 } else { 0.0 }).collect()),
        s(
            toys,
            "Toy piano on the stairs",
            &[(MODEL, 13.0), (VIEW, 1.0), (ROOM, 0.5), (ROOM_SIZE, 0.35), (KNOCK, 0.8)],
            &[echo(1.0, 7.0, 0.45, 0.35, 0.5)],
        ),
        s(
            toys,
            "Tin piano, very small",
            &[(MODEL, 13.0), (SIZE, 0.5), (STIFF, 3.0), (DECAY, 0.4), (LOUD, 0.5), (ROOM, 0.1), (UNISON, 4.0)],
            &[eq(-12.0, 5.0, 2600.0, 0.0, 300.0)],
        ),
        s(
            toys,
            "Clockwork",
            &[(MODEL, 18.0), (DECAY, 0.3), (KNOCK, 1.0), (SECOND, 1.0), (MODEL2, 19.0), (OCTAVE2, 1.0), (BALANCE, 0.5), (ROOM, 0.1)],
            &[pulse(0.0, 10.0, 0.8)],
        ),
        s(
            toys,
            "Honky-tonk, two beers later",
            &[(MODEL, 4.0), (UNISON, 5.0), (DECAY, 0.8), (LOUD, 0.5), (MEDIUM, 0.4), (KNOCK, 0.7), (ROOM, 0.4), (ROOM_SIZE, 0.2)],
            &[chorus(3.0, 0.5, 1.0, 0.8)],
        ),
        s(
            toys,
            "A coin in the machine",
            &[(MODEL, 4.0), (VIEW, 4.0), (DYNAMICS, 10.0), (MEDIUM, 0.5), (DECAY, 0.45), (DAMPER, 0.4), (ROOM, 0.2), (ROOM_SIZE, 0.1)],
            &[eq(-14.0, 7.0, 1700.0, -18.0, 300.0), drive(0.0, 0.3, 0.5)],
        ),
        s(
            toys,
            "Glass and wood",
            &[(MODEL, 16.0), (DECAY, 1.6), (SECOND, 1.0), (MODEL2, 14.0), (OCTAVE2, 1.0), (BALANCE, 0.5), (ROOM, 0.3)],
            &[],
        ),
        // ---- layers ----
        s(
            layers,
            "Harpsichord with a cellar",
            &[(MODEL, 9.0), (DYNAMICS, 10.0), (SECOND, 1.0), (MODEL2, 0.0), (OCTAVE2, -2.0), (BALANCE, 0.6), (SIZE, 1.4), (ROOM, 0.15)],
            &[],
        ),
        s(
            layers,
            "Between clavichord and harp",
            &[(MODEL, 10.0), (SECOND, 4.0), (MODEL2, 11.0), (BALANCE, 0.5), (DECAY, 1.6), (ROOM, 0.35), (ROOM_SIZE, 0.6)],
            &[],
        ),
        s(
            layers,
            "Bells when it gets loud",
            &[(MODEL, 1.0), (SOFT, -0.4), (SECOND, 3.0), (MODEL2, 15.0), (FROM, 0.6), (BALANCE, 0.6), (ROOM, 0.4), (ROOM_SIZE, 0.8)],
            &[],
        ),
        s(
            layers,
            "Upright left, harp right",
            &[(MODEL, 3.0), (SECOND, 2.0), (MODEL2, 11.0), (POINT, 59.0), (BALANCE, 0.55), (ROOM, 0.3)],
            &[],
        ),
        s(
            layers,
            "Vibraphone through a small amp",
            &[(MODEL, 17.0), (VIEW, 4.0), (LOUD, 0.4), (ROOM, 0.0)],
            &[drive(0.0, 0.6, 0.5), sway(1.0, 6.4, 0.7), eq(-6.0, 5.0, 1200.0, -8.0, 150.0), space(0.0, 0.2, 0.9, 0.4)],
        ),
        s(
            layers,
            "Thumb piano over deep strings",
            &[(MODEL, 18.0), (SECOND, 1.0), (MODEL2, 0.0), (OCTAVE2, -1.0), (BALANCE, 0.5), (SIZE, 1.5), (ROOM, 0.2)],
            &[echo(1.0, 7.0, 0.3, 0.2, 0.4)],
        ),
        s(
            layers,
            "Cimbalom and felt",
            &[(MODEL, 12.0), (SOFT, -0.5), (MEDIUM, -0.4), (SECOND, 1.0), (MODEL2, 5.0), (BALANCE, 0.6), (ROOM, 0.45), (ROOM_SIZE, 0.7)],
            &[],
        ),
        // ---- swells ----
        s(
            swells,
            "Backwards into every bar",
            &[(SOFT, -0.2), (MEDIUM, -0.1), (DECAY, 3.0), (AFTER, 2.0), (KNOCK, 0.0), (ROOM, 0.1)],
            &[lfo(4.0, 2.0), space(2.0, 0.5, 5.0, 0.5), comp(0.4, 0.3)],
        )
        .moved(own, 0, 1, LEVEL, 0.5),
        s(
            swells,
            "Harp, turned around",
            &[(MODEL, 11.0), (DECAY, 2.5), (LOUD, 0.5), (MEDIUM, 0.5), (ROOM, 0.1)],
            &[lfo(5.0, 2.0), echo(2.0, 5.0, 0.5, 0.35, 0.6), space(3.0, 0.35, 4.0, 0.7)],
        )
        .moved(own, 0, 1, LEVEL, 0.5),
        s(
            swells,
            "Breathing",
            &[(MODEL, 5.0), (DECAY, 2.6), (AFTER, 2.4), (SYMPATHY, 2.0), (KNOCK, 0.1), (ROOM, 0.4), (ROOM_SIZE, 0.8)],
            &[lfo(3.0, 0.0), sway(2.0, 0.25, 0.8), space(4.0, 0.45, 6.0, 0.35)],
        )
        .moved(own, 0, 1, LEVEL, -0.3),
        s(
            swells,
            "Frost",
            &[(MODEL, 19.0), (SOFT, -0.5), (MEDIUM, -0.5), (SECOND, 1.0), (MODEL2, 0.0), (OCTAVE2, 0.0), (BALANCE, 0.6), (DECAY, 2.0)],
            &[eq(-6.0, 0.0, 900.0, 4.0, 160.0), chorus(1.0, 0.3, 0.8, 0.6), space(5.0, 0.55, 9.0, 0.8)],
        ),
        s(
            swells,
            "Iron harp",
            &[(MODEL, 12.0), (SIZE, 1.6), (STIFF, 5.0), (DECAY, 3.0), (CLANG, 1.0), (UNISON, 4.0), (ROOM, 0.6), (ROOM_SIZE, 1.0)],
            &[drive(3.0, 0.2, 0.5), space(5.0, 0.35, 8.0, 0.3)],
        ),
        s(
            swells,
            "Tension in sixteenths",
            &[(MODEL, 3.0), (SIZE, 1.4), (MEDIUM, 0.3), (LOUD, 0.6), (DECAY, 2.6), (KNOCK, 0.1), (ROOM, 0.1)],
            &[pulse(1.0, 10.0, 1.0), drive(0.0, 0.35, 0.5), echo(1.0, 8.0, 0.4, 0.2, 0.3), space(2.0, 0.2, 3.0, 0.4)],
        ),
        s(
            swells,
            "Slow tide",
            &[(MODEL, 8.0), (DECAY, 3.5), (AFTER, 2.0), (SOFT, -0.5), (MEDIUM, -0.5), (KNOCK, 0.0), (ROOM, 0.0)],
            &[phaser(0.07, 1.0, 0.7, 0.8), chorus(1.0, 0.2, 1.0, 0.8), space(5.0, 0.6, 12.0, 0.5)],
        ),
        s(
            swells,
            "Bells below the ice",
            &[(MODEL, 15.0), (BRIGHT, -0.7), (SOFT, -0.6), (MEDIUM, -0.6), (LOUD, -0.5), (SIZE, 1.5), (KNOCK, 0.0), (ROOM, 0.3)],
            &[phaser(0.1, 0.6, 0.3, 0.5), space(5.0, 0.6, 10.0, 0.15)],
        ),
        s(
            swells,
            "Heartbeat",
            &[(MODEL, 5.0), (SIZE, 1.5), (KNOCK, 1.0), (LIFT, 1.0), (DECAY, 0.5), (BRIGHT, -0.7), (BODY, 2.0), (VIEW, 3.0), (ROOM, 0.2)],
            &[eq(8.0, -3.0, 600.0, -6.0, 25.0), echo(1.0, 10.0, 0.1, 0.4, 0.15), comp(0.6, 0.8)],
        ),
    ]
}

/// Makes all sounds about equally loud, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("Concert grand", -1e+00),
    ("From the tenth row", -0.9),
    ("Recital, spaced pair", -1e+00),
    ("Soft light", -2e+00),
    ("Thunder", -2e+00),
    ("Lid closed", -4e+00),
    ("Four metres long", -5e+00),
    ("Studio grand", 1e+00),
    ("Mix cutter", 3e+00),
    ("Baby grand", -2e+00),
    ("Practice room", 2e+00),
    ("Saloon", 5e+00),
    ("Ragtime roll", 5e+00),
    ("Felt", -0.8),
    ("Felt at night", -2e+00),
    ("Left in the barn", 2e+00),
    ("Drawing room 1840", 3e+00),
    ("Clavichord", 0.8),
    ("Harpsichord", -3e+00),
    ("Harpsichord in church", -6e+00),
    ("Concert harp", -4e+00),
    ("Harp in the mist", -5e+00),
    ("Cimbalom", 2e+00),
    ("Electric grand", 3e+00),
    ("Eighties ballad", 4e+00),
    ("Pop stack", 4e+00),
    ("Endless", -4e+00),
    ("Tape found in the attic", 2e+00),
    ("Under water", -2e+00),
    ("Prepared with screws", 4e+00),
    ("Toy piano", 4e+00),
    ("Celesta", 2e+00),
    ("Tubular bells", 2e+00),
    ("Vibraphone", 6e+00),
    ("Vibraphone, motor off", 4e+00),
    ("Thumb piano", 7e+00),
    ("Glockenspiel", 3e+00),
    ("Music box", 2e+00),
    ("Grand and celesta", -2.9),
    ("Grand over bells", -2.3),
    ("Two harpsichords, an octave apart", -4.8),
    ("Cimbalom when it gets loud", 1.5),
    ("Felt and harp", -3.7),
    ("Marimba left, vibraphone right", 4.5),
    ("Between grand and harpsichord", -2.8),
    ("A clavichord two metres long", 3.0),
    ("Dark piano", 0.5),
    ("Cold keys, dotted echo", 3.0),
    ("Haunted music box", 1.5),
    ("Low octaves, heavy", 3.0),
    ("Short and muffled", 12.0),
    ("Through a phone", 7.5),
    ("Ice on top", 1.5),
    ("Last row of an empty hall", -1.5),
    ("Fuzzed keys", 11.5),
    ("Slowed down", 5.5),
    ("Filter that opens in four bars", 1.0),
    ("Siren street", 3.5),
    ("Dusty sample", 4.0),
    ("Worn cassette", 2.5),
    ("Rain on the window", -2.0),
    ("Study hour", 6.0),
    ("Jazz record, chopped", 7.5),
    ("Broken sampler", 2.5),
    ("Bedroom, windows closed", -0.5),
    ("Old film, second reel", 7.5),
    ("House piano", 12.0),
    ("Rave stabs", 12.0),
    ("Garage chords", 9.5),
    ("Deep chord in dub", 4.5),
    ("Ducks under the kick", 12.0),
    ("Broken beat, wide", 0.5),
    ("Festival octaves", 12.0),
    ("Beach in the afternoon", 5.5),
    ("Log drum and keys", 7.0),
    ("Slow jam", 2.5),
    ("Choir rehearsal", -0.5),
    ("After midnight", -1.0),
    ("Piano over vibraphone", 4.0),
    ("Memphis, small room", 2.5),
    ("Radio ballad", 4.0),
    ("Rubber between the strings", 6.0),
    ("Every second note muted", 1.5),
    ("Toy piano on the stairs", 1.5),
    ("Tin piano, very small", 9.5),
    ("Clockwork", 5.5),
    ("Honky-tonk, two beers later", 5.5),
    ("Glass and wood", -4.5),
    ("Harpsichord with a cellar", -9.5),
    ("Between clavichord and harp", 1.5),
    ("Bells when it gets loud", 2.0),
    ("Upright left, harp right", 1.0),
    ("Vibraphone through a small amp", 12.0),
    ("Thumb piano over deep strings", -6.0),
    ("Cimbalom and felt", -1.5),
    ("Backwards into every bar", -5.5),
    ("Harp, turned around", -9.5),
    ("Breathing", -0.5),
    ("Frost", -1.5),
    ("Iron harp", 0.5),
    ("Tension in sixteenths", 7.0),
    ("Slow tide", -3.5),
    ("Bells below the ice", -1.0),
];

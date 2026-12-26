//! The built-in sounds of Spoolwright.

use super::P::{self, *};
use super::{DEFS, takes::TAKES};
use wright_core::Preset;
use wright_core::common::C;

/// What brings each sound to the loudness of the others, measured with chords.
const TRIMS: &[(&str, f32)] = &[];

/// The place of a set of tapes in the list.
fn t(name: &str) -> f32 {
    TAKES.iter().position(|t| t.name == name).unwrap_or(0) as f32
}

const HALF: f32 = 1.0;
const QUARTER: f32 = 0.0;
const DOUBLE: f32 = 3.0;
const EVERY: f32 = 1.0;
const FIVE: f32 = 2.0;
const ONE: f32 = 3.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| {
        let trim = TRIMS.iter().find(|t| t.0 == name).map_or(0.0, |t| t.1);
        Preset::new(bank, name).with(set).with(&[(LEVEL, trim)])
    };
    // From a living room to a church.
    let room = |p: Preset, reverb: f32, size: f32| {
        let kind = if size < 0.55 {
            0.0
        } else if size < 0.65 {
            1.0
        } else if size < 0.92 {
            2.0
        } else {
            4.0
        };
        p.fx(DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_MIX, reverb), (C::REVERB_DECAY, 0.4 + 4.2 * size * size)])
    };
    let flutes = "Flutes";
    let strings = "Strings";
    let voices = "Voices";
    let others = "Brass and others";
    let blends = "Two and three tapes";
    let broken = "Broken";
    let scenes = "Scenes";
    vec![
        // The first one shows what this is: flutes, a tired motor, a small room.
        room(
            s(flutes, "Three flutes in the park", &[(A, t("Three flutes")), (B, t("Violin section")), (C, t("Mixed choir")), (WOW, 9.0), (FLUT, 4.0), (CROSS, 0.2)]),
            0.18,
            0.5,
        ),
        s(flutes, "Three flutes, plain", &[(A, t("Three flutes")), (WOW, 3.0), (FLUT, 1.5), (CROSS, 0.0), (HISS, 0.0), (SPLICE, 0.0), (UNEVEN, 0.04), (HOLES, 0.0)]),
        room(s(flutes, "One flute, worn", &[(A, t("Flute")), (WOW, 14.0), (WOW_RATE, 0.6), (DULL, 0.4), (HOLES, 0.35), (SPLICE, 0.4), (HISS, 0.3)]), 0.15, 0.5),
        room(s(flutes, "Low flutes", &[(A, t("Low flute")), (B, t("Three flutes")), (HEAD, 0.2), (WOW, 7.0), (DULL, 0.25), (RELEASE, 0.15)]), 0.2, 0.6),
        room(s(flutes, "Flutes, half speed", &[(A, t("Three flutes")), (SPEED, HALF), (WOW, 12.0), (RELEASE, 0.3), (TWIN, 0.6)]), 0.3, 0.8),
        s(flutes, "Recorder class", &[(A, t("Recorder")), (B, t("Three flutes")), (HEAD, 0.35), (UNEVEN, 0.5), (WOW, 5.0), (START, 0.09)]),
        room(s(strings, "Three violins", &[(A, t("Three violins")), (B, t("Violas")), (C, t("Cello")), (WOW, 6.0), (FLUT, 3.5), (CROSS, 0.15)]), 0.14, 0.5),
        room(s(strings, "Violins, worn out", &[(A, t("Three violins")), (WOW, 16.0), (FLUT, 9.0), (DULL, 0.5), (HOLES, 0.45), (SPLICE, 0.5), (UNEVEN, 0.5), (HISS, 0.35), (AMP, 0.25)]), 0.12, 0.4),
        room(s(strings, "Whole section", &[(A, t("Violin section")), (B, t("Cellos and violins")), (GAP, 0.4), (HEAD, 0.4), (TWIN, 0.8), (RELEASE, 0.25), (WOW, 4.0)]), 0.25, 0.7),
        room(s(strings, "Cello, close", &[(A, t("Cello")), (BED, EVERY), (WOW, 4.0), (PRESS, 0.8), (TOUCH, 0.6), (RELEASE, 0.12)]), 0.14, 0.5),
        s(strings, "Cellos and violins", &[(A, t("Cellos and violins")), (WOW, 7.0), (RELEASE, 0.12), (TONE, -0.15), (SPREAD, 0.6)]),
        s(strings, "Strings and a small amp", &[(A, t("Violin section")), (AMP, 0.75), (WOW, 8.0), (TONE, -0.1), (HUM, 0.25), (HISS, 0.3), (TOUCH, 0.5)]),
        room(s(strings, "Strings, half speed", &[(A, t("Violin section")), (SPEED, HALF), (WOW, 13.0), (WOW_RATE, 0.4), (RELEASE, 0.5), (DULL, 0.3), (TWIN, 0.7)]), 0.3, 0.9),
        room(s(strings, "Trembling", &[(A, t("Trembling strings")), (WOW, 5.0), (PRESS, 0.8), (TWIN, 0.5)]), 0.22, 0.7),
        s(strings, "Plucked on tape", &[(A, t("Plucked strings")), (BED, EVERY), (RELEASE, 0.35), (WOW, 5.0), (TOUCH, 0.7), (REWIND, 0.0)]),
        s(strings, "Basses under it", &[(A, t("Double basses")), (BED, EVERY), (WOW, 4.0), (TONE, -0.15), (TOUCH, 0.5), (SPREAD, 0.0)]),
        room(s(voices, "Mixed choir", &[(A, t("Mixed choir")), (B, t("Women")), (C, t("Men")), (WOW, 7.0), (RELEASE, 0.12), (CROSS, 0.15)]), 0.22, 0.7),
        room(s(voices, "Women", &[(A, t("Women")), (WOW, 6.0), (RELEASE, 0.15), (TWIN, 0.5)]), 0.25, 0.7),
        room(s(voices, "Boys in the chapel", &[(A, t("Boys")), (WOW, 5.0), (RELEASE, 0.2), (TONE, 0.1)]), 0.4, 0.95),
        room(s(voices, "Men, low", &[(A, t("Men")), (BED, EVERY), (WOW, 6.0), (RELEASE, 0.15), (TONE, -0.1)]), 0.25, 0.8),
        room(s(voices, "Choir, half speed", &[(A, t("Mixed choir")), (SPEED, HALF), (WOW, 11.0), (RELEASE, 0.6), (TWIN, 0.8)]), 0.35, 0.95),
        room(s(voices, "Choir with a tired motor", &[(A, t("Mixed choir")), (SAG, 1.0), (WOW, 22.0), (WOW_RATE, 0.5), (SLIP, 0.25), (START, 0.2), (DULL, 0.35)]), 0.18, 0.6),
        room(s(voices, "One soprano, long ago", &[(A, t("One soprano")), (AMP, 0.4), (TONE, 0.15), (HISS, 0.5), (HOLES, 0.4), (WOW, 13.0), (DULL, 0.3)]), 0.25, 0.8),
        room(s(voices, "Hum", &[(A, t("Humming")), (FADE, 0.15), (RELEASE, 0.4), (TWIN, 0.7), (WOW, 6.0)]), 0.25, 0.7),
        s(others, "Brass section", &[(A, t("Brass section")), (B, t("Trumpets")), (WOW, 4.0), (TOUCH, 0.6), (PRESS, 0.6), (RELEASE, 0.08)]),
        s(others, "Trumpets, short tapes", &[(A, t("Trumpets")), (LENGTH, 2.0), (WOW, 5.0), (TOUCH, 0.6), (AMP, 0.2)]),
        room(s(others, "French horns", &[(A, t("French horns")), (WOW, 5.0), (RELEASE, 0.2), (PRESS, 0.6)]), 0.3, 0.8),
        s(others, "Trombones, big", &[(A, t("Trombones")), (BED, EVERY), (TWIN, 0.8), (TOUCH, 0.6), (WOW, 4.0), (AMP, 0.2)]),
        s(others, "Saxophones", &[(A, t("Saxophones")), (WOW, 6.0), (TOUCH, 0.5), (PRESS, 0.6), (AMP, 0.15)]),
        s(others, "Clarinet and oboe", &[(A, t("Clarinet")), (B, t("Oboe")), (HEAD, 0.5), (WOW, 6.0), (TOUCH, 0.5)]),
        room(s(others, "Vibraphone", &[(A, t("Vibraphone")), (BED, EVERY), (RELEASE, 0.5), (WOW, 9.0), (TOUCH, 0.6), (REWIND, 0.0), (STOP, 0.0)]), 0.18, 0.5),
        s(others, "Accordion", &[(A, t("Accordion")), (WOW, 4.0), (PRESS, 0.7), (RELEASE, 0.07)]),
        room(s(others, "Church organ", &[(A, t("Church organ")), (BED, EVERY), (WOW, 3.0), (TOUCH, 0.0), (RELEASE, 0.12), (ENDLESS, 1.0)]), 0.4, 1.0),
        s(others, "Guitar, nylon", &[(A, t("Nylon guitar")), (BED, EVERY), (RELEASE, 0.25), (WOW, 7.0), (TOUCH, 0.7), (REWIND, 0.0)]),
        s(others, "Harpsichord", &[(A, t("Harpsichord")), (BED, EVERY), (RELEASE, 0.1), (WOW, 5.0), (TOUCH, 0.1), (REWIND, 0.0)]),
        s(others, "Mandolins", &[(A, t("Mandolins")), (BED, EVERY), (WOW, 6.0), (RELEASE, 0.12), (TWIN, 0.6)]),
        s(others, "Piano next door", &[(A, t("Piano in the next room")), (BED, EVERY), (DULL, 0.4), (WOW, 11.0), (RELEASE, 0.35), (TOUCH, 0.7), (REWIND, 0.0), (HISS, 0.3)]),
        room(s(blends, "Flutes and choir", &[(A, t("Three flutes")), (B, t("Mixed choir")), (HEAD, 0.5), (WOW, 7.0), (RELEASE, 0.15)]), 0.25, 0.7),
        room(s(blends, "Strings and brass", &[(A, t("Violin section")), (B, t("Brass section")), (HEAD, 0.45), (WOW, 5.0), (PRESS, 0.6), (RELEASE, 0.12)]), 0.2, 0.7),
        room(s(blends, "Cello and boys", &[(A, t("Cello")), (B, t("Boys")), (HEAD, 0.55), (WOW, 6.0), (RELEASE, 0.2)]), 0.28, 0.8),
        room(s(blends, "Three tapes at once", &[(A, t("Violin section")), (B, t("Mixed choir")), (C, t("Three flutes")), (HEAD, 1.0), (GAP, 1.0), (WOW, 7.0), (RELEASE, 0.2)]), 0.2, 0.7),
        room(
            s(blends, "From violins to voices", &[(A, t("Three violins")), (B, t("Women")), (C, t("Boys")), (HEAD, 1.0), (WOW, 6.0), (RELEASE, 0.25)]).moved(DEFS.len(), 0, 1, HEAD, 0.5),
            0.25,
            0.8,
        ),
        s(broken, "Every key another day", &[(A, t("Violin section")), (UNEVEN, 1.0), (SPLICE, 0.7), (WOW, 6.0), (HOLES, 0.2)]),
        room(s(broken, "Wet tape", &[(A, t("Mixed choir")), (WOW, 45.0), (WOW_RATE, 1.3), (HOLES, 0.8), (DULL, 0.6), (SLIP, 0.35)]), 0.2, 0.6),
        s(broken, "Slipping belt", &[(A, t("Brass section")), (SLIP, 1.0), (START, 0.35), (WOW, 15.0), (SAG, 0.8), (STOP, 0.8), (RELEASE, 0.25), (TWIN, 0.7)]),
        s(broken, "Dirty head", &[(A, t("Three flutes")), (DULL, 0.95), (HOLES, 0.7), (HISS, 0.6), (HUM, 0.5), (AMP, 0.5), (CROSS, 0.8), (B, t("Whispering"))]),
        s(broken, "Almost empty", &[(A, t("Three violins")), (LENGTH, 1.3), (REWIND, 1.6), (MECH, 0.6), (WOW, 8.0), (RELEASE, 0.05)]),
        room(s(broken, "Backwards tapes", &[(A, t("Plucked strings")), (B, t("Harpsichord")), (HEAD, 0.4), (BED, EVERY), (BACK, 1.0), (LENGTH, 1.5), (REWIND, 0.0), (WOW, 8.0), (RELEASE, 0.2)]), 0.22, 0.7),
        s(broken, "Stops when you let go", &[(A, t("Violin section")), (STOP, 1.0), (RELEASE, 1.6), (START, 0.5), (WOW, 7.0), (TWIN, 0.4)]),
        s(broken, "One tape for all keys", &[(A, t("One soprano")), (BED, ONE), (WOW, 8.0), (AMP, 0.3), (RELEASE, 0.12), (TOUCH, 0.4)]),
        room(s(scenes, "Castle on the hill", &[(A, t("Mixed choir")), (B, t("French horns")), (HEAD, 0.5), (BED, EVERY), (TWIN, 0.6), (RELEASE, 0.6), (WOW, 7.0)]), 0.4, 1.0),
        room(s(scenes, "Trip at midnight", &[(A, t("Low flute")), (B, t("Glasses")), (HEAD, 0.5), (WOW, 28.0), (WOW_RATE, 0.3), (TWIN, 1.0), (RELEASE, 1.2), (FADE, 0.1), (CROSS, 0.4)]), 0.35, 0.9),
        room(s(scenes, "Space, 1973", &[(A, t("Women")), (B, t("Harp in the wind")), (HEAD, 0.45), (SPEED, HALF), (TWIN, 1.0), (RELEASE, 1.8), (WOW, 14.0), (ENDLESS, 1.0), (AMP, 0.15)]), 0.45, 1.0),
        room(s(scenes, "Lullaby", &[(A, t("Music box")), (B, t("Humming")), (HEAD, 0.45), (BED, EVERY), (WOW, 13.0), (DULL, 0.35), (RELEASE, 0.6), (REWIND, 0.0)]), 0.25, 0.6),
        room(s(scenes, "Horror in the attic", &[(A, t("Trembling strings")), (B, t("Singing saw")), (HEAD, 0.55), (SPEED, HALF), (WOW, 35.0), (SLIP, 0.4), (HOLES, 0.4), (RELEASE, 0.8), (CROSS, 0.6)]), 0.35, 0.9),
        room(s(scenes, "Last concert", &[(A, t("Three violins")), (B, t("Piano in the next room")), (HEAD, 0.5), (HISS, 0.6), (HUM, 0.3), (AMP, 0.45), (HOLES, 0.5), (WOW, 12.0), (RELEASE, 0.3)]), 0.3, 0.8),
        room(s(scenes, "Wires at night", &[(A, t("Voice of a wire")), (B, t("Whispering")), (HEAD, 0.25), (START, 0.4), (TWIN, 0.8), (RELEASE, 0.8), (WOW, 10.0)]), 0.35, 0.9),
        room(s(scenes, "Bees in summer", &[(A, t("Swarm of bees")), (B, t("Harp in the wind")), (HEAD, 0.35), (BED, FIVE), (RELEASE, 0.5), (WOW, 9.0), (DULL, 0.4), (TWIN, 0.6)]), 0.2, 0.7),
        room(s(scenes, "Under the ice", &[(A, t("Glasses")), (B, t("One soprano")), (HEAD, 0.4), (SPEED, QUARTER), (BED, FIVE), (RELEASE, 2.0), (TWIN, 1.0), (WOW, 16.0), (ENDLESS, 1.0)]), 0.45, 1.0),
        s(scenes, "Toy fair", &[(A, t("Music box")), (B, t("Accordion")), (HEAD, 0.5), (SPEED, DOUBLE), (WOW, 11.0), (FLUT, 10.0), (REWIND, 0.0), (RELEASE, 0.15), (UNEVEN, 0.4)]),
    ]
}

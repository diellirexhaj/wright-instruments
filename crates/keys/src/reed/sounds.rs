//! The built-in sounds of Squeezewright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

// Instruments, registers, sources, shakes and left hands by their numbers in the lists.
const PIANO: f32 = 0.0;
const CONCERT: f32 = 1.0;
const BUTTON: f32 = 2.0;
const VILLAGE: f32 = 3.0;
const BANDONEON: f32 = 4.0;
const ENGLISH: f32 = 5.0;
const GERMAN: f32 = 6.0;
const TEN: f32 = 7.0;
const CHROMATIC: f32 = 8.0;
const TREMOLO: f32 = 9.0;
const DEEP_MOUTH: f32 = 10.0;
const MELODICA: f32 = 11.0;
const HARMONIUM: f32 = 12.0;
const PARLOUR: f32 = 13.0;
const BAMBOO: f32 = 14.0;
const TOY: f32 = 15.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, model: f32, register: f32, set: &[(P, f32)]| {
        Preset::new(bank, name).with(&[(MODEL, model), (REGISTER, register)]).with(set)
    };
    let own = super::DEFS.len();
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(own, set);
    let room = [(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_MIX, 0.18), (C::REVERB_DECAY, 0.8)];
    let hall = [(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_MIX, 0.22), (C::REVERB_DECAY, 2.2)];
    let far = [(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_MIX, 0.42), (C::REVERB_DECAY, 6.0)];
    let slap = [(C::DELAY, 1.0), (C::DELAY_KIND, 1.0), (C::DELAY_MIX, 0.22), (C::DELAY_TIME, 0.13), (C::DELAY_BACK, 0.2)];
    let (acc, tango, small, blown, pumped, left, wide) =
        ("Accordions", "Bandoneon and tango", "Concertinas and boxes", "Blown", "Harmoniums", "With a left hand", "Pads and strange");
    let mut all = vec![
        // ---- accordions ----
        fx(s(acc, "Musette in Paris", PIANO, 8.0, &[(MUSETTE, 21.0), (EVEN, 0.6), (VIB_DEEP, 0.08)]), &room),
        fx(s(acc, "Swing in the cellar", PIANO, 7.0, &[(MUSETTE, 6.0), (EVEN, 0.8), (CHAMBER, 0.35)]), &room),
        fx(s(acc, "Concert, bassoon", CONCERT, 1.0, &[(CHAMBER, 0.75), (PHRASE, 0.25)]), &hall),
        fx(s(acc, "Concert, clarinet", CONCERT, 2.0, &[(CHAMBER, 0.65), (PHRASE, 0.2)]), &hall),
        fx(s(acc, "Concert, master", CONCERT, 12.0, &[(CHAMBER, 0.45), (MUSETTE, 5.0), (PRESS, 0.85)]), &hall),
        fx(s(acc, "Baroque by hand", CONCERT, 5.0, &[(CHAMBER, 0.3), (TOUCH, 0.35), (MUSETTE, 0.0)]), &hall),
        fx(s(acc, "Button box, dry", BUTTON, 9.0, &[(MUSETTE, 14.0), (CLACK, 0.4)]), &room),
        fx(s(acc, "Alpine festival", BUTTON, 8.0, &[(MUSETTE, 26.0), (EVEN, 0.4), (PRESS, 0.9), (EDGE, 0.2)]), &room),
        fx(s(acc, "Piccolo, very high", PIANO, 3.0, &[(SPEAK, 0.7), (CLACK, 0.35)]), &hall),
        fx(s(acc, "Oboe register", PIANO, 6.0, &[(VIB_DEEP, 0.12), (OCTAVE, 3.0)]), &room),
        fx(
            s(acc, "Bellows shake in sixteenths", PIANO, 12.0, &[(SHAKE, 1.0), (SHAKE_STEP, 2.0), (SHAKE_DEEP, 0.85), (MUSETTE, 10.0)]),
            &room,
        ),
        fx(s(acc, "Three strokes", CONCERT, 9.0, &[(SHAKE, 2.0), (SHAKE_STEP, 1.0), (SHAKE_DEEP, 0.9), (MUSETTE, 6.0)]), &hall),
        fx(
            s(
                acc,
                "Ricochet, five strokes",
                CONCERT,
                12.0,
                &[(SHAKE, 4.0), (SHAKE_STEP, 3.0), (SHAKE_DEEP, 0.8), (MUSETTE, 4.0), (PRESS, 0.9)],
            ),
            &hall,
        ),
        fx(s(acc, "Shake on the mod wheel", BUTTON, 9.0, &[(SHAKE, 1.0), (SHAKE_STEP, 2.0), (SHAKE_DEEP, 0.0), (MUSETTE, 12.0)]), &room)
            .moved(own, 0, 3, SHAKE_DEEP, 0.95),
        fx(s(acc, "Old and out of tune", VILLAGE, 7.0, &[(AGE, 0.95), (MUSETTE, 24.0), (AIR, 0.5), (CREAK, 0.5), (CLACK, 0.5)]), &room),
        fx(s(acc, "Sailor's box", VILLAGE, 9.0, &[(MUSETTE, 18.0), (AGE, 0.5), (TURN, 0.8), (LENGTH, 2.5)]), &room),
        // ---- tango ----
        fx(s(tango, "Bandoneon", BANDONEON, 4.0, &[(MUSETTE, 0.0), (OCTAVE, 0.5), (PHRASE, 0.2)]), &hall),
        fx(s(tango, "Bandoneon, one reed", BANDONEON, 2.0, &[(VIB_DEEP, 0.1), (PHRASE, 0.35)]), &hall),
        fx(s(tango, "Marcato", BANDONEON, 4.0, &[(TOUCH, 1.0), (PHRASE, -0.55), (PHRASE_TIME, 0.35), (PRESS, 1.0), (CREAK, 0.45)]), &room),
        fx(s(tango, "Sighing", BANDONEON, 4.0, &[(PHRASE, 0.85), (PHRASE_TIME, 1.6), (PRESS, 0.7), (AIR, 0.45)]), &hall),
        fx(
            s(tango, "New tango, close", BANDONEON, 11.0, &[(MUSETTE, 3.0), (EDGE, 0.35), (PRESS, 0.95), (AIR, 0.35), (CLACK, 0.45)]),
            &room,
        ),
        fx(s(tango, "Left side of the bandoneon", BANDONEON, 1.0, &[(CHAMBER, 0.5), (PHRASE, 0.3)]), &hall),
        // ---- small ----
        fx(s(small, "English concertina", ENGLISH, 2.0, &[(AIR, 0.3)]), &room),
        fx(s(small, "German concertina", GERMAN, 4.0, &[(OCTAVE, 4.0), (TURN, 0.7), (LENGTH, 2.0)]), &room),
        fx(s(small, "Duet of concertinas", ENGLISH, 7.0, &[(MUSETTE, 5.0), (WIDTH, 1.0)]), &hall),
        fx(s(small, "Morris dance", GERMAN, 7.0, &[(MUSETTE, 9.0), (PRESS, 0.95), (TURN, 0.9), (LENGTH, 1.4), (CLACK, 0.5)]), &room),
        fx(s(small, "Fog at the quay", ENGLISH, 4.0, &[(PHRASE, 0.5), (GRILLE, 0.35), (AGE, 0.4)]), &far),
        s(small, "Toy squeezebox", TOY, 7.0, &[(MUSETTE, 30.0), (AGE, 0.8), (CLACK, 0.7), (LENGTH, 1.2), (TURN, 0.9)]),
        // ---- blown ----
        fx(s(blown, "Ten holes, clean", TEN, 2.0, &[(SOURCE, 0.0), (VIB_DEEP, 0.18), (SCOOP, 60.0), (BESIDE, 0.25)]), &room),
        fx(
            s(
                blown,
                "Blues through an amp",
                TEN,
                2.0,
                &[
                    (AMP, 1.0),
                    (DRIVE, 0.65),
                    (CABINET, 3.0),
                    (SCOOP, 170.0),
                    (SCOOP_TIME, 0.16),
                    (VIB_DEEP, 0.35),
                    (LEGATO, 1.0),
                    (HANDS, 0.45),
                    (BESIDE, 0.4),
                ],
            ),
            &slap,
        ),
        fx(s(blown, "Crying, hands on the mod wheel", TEN, 2.0, &[(HANDS, 0.0), (SCOOP, 120.0), (VIB_DEEP, 0.3), (LEGATO, 1.0)]), &room)
            .moved(own, 0, 3, HANDS, 1.0),
        fx(
            s(
                blown,
                "Train on its way",
                TEN,
                9.0,
                &[
                    (MUSETTE, 3.0),
                    (SHAKE, 5.0),
                    (SHAKE_STEP, 1.0),
                    (SHAKE_DEEP, 0.9),
                    (AIR, 0.6),
                    (HANDS, 0.3),
                    (FLUTTER, 0.4),
                    (FLUTTER_SPEED, 1.5),
                ],
            ),
            &room,
        ),
        fx(s(blown, "Chromatic, jazz", CHROMATIC, 2.0, &[(VIB_DEEP, 0.28), (VIB_SPEED, 5.0), (LEGATO, 1.0), (PHRASE, 0.25)]), &hall),
        fx(
            s(
                blown,
                "Western evening",
                CHROMATIC,
                2.0,
                &[(HANDS, 0.35), (FLUTTER, 0.6), (FLUTTER_SPEED, 5.0), (VIB_DEEP, 0.2), (PHRASE, 0.4)],
            ),
            &far,
        ),
        fx(s(blown, "Tremolo mouth organ", TREMOLO, 7.0, &[(MUSETTE, 17.0), (EVEN, 0.9)]), &room),
        fx(s(blown, "Campfire chords", TREMOLO, 8.0, &[(MUSETTE, 12.0), (FLUTTER, 0.35), (FLUTTER_SPEED, 3.6), (AIR, 0.4)]), &room),
        fx(s(blown, "Bass mouth organ", DEEP_MOUTH, 5.0, &[(OCTAVE, 3.0), (SPEAK, 0.7), (PRESS, 0.9)]), &room),
        fx(s(blown, "Melodica", MELODICA, 2.0, &[(PHRASE, 0.2), (AIR, 0.3), (CLACK, 0.35)]), &room),
        fx(
            s(blown, "Melodica in dub", MELODICA, 2.0, &[(VIB_DEEP, 0.2), (PHRASE, 0.25), (AIR, 0.4)]),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_MIX, 0.4),
                (C::DELAY_TIME, 0.42),
                (C::DELAY_BACK, 0.6),
                (C::REVERB, 1.0),
                (C::REVERB_MIX, 0.2),
            ],
        ),
        fx(s(blown, "Bamboo mouth organ", BAMBOO, 6.0, &[(TOUCH, 0.3), (SPEAK, 1.6), (AIR, 0.35)]), &hall),
        fx(s(blown, "Clusters in the temple", BAMBOO, 7.0, &[(MUSETTE, 5.0), (PHRASE, 1.0), (PHRASE_TIME, 3.5), (SPEAK, 2.5)]), &far),
        // ---- pumped ----
        fx(s(pumped, "Hand harmonium", HARMONIUM, 9.0, &[(MUSETTE, 4.0), (LENGTH, 3.0), (AIR, 0.35)]), &room),
        fx(s(pumped, "Evening song with drones", HARMONIUM, 4.0, &[(DRONE, 2.0), (DRONE_KEY, 48.0), (LENGTH, 3.0), (TURN, 0.55)]), &hall),
        fx(s(pumped, "Drone box", HARMONIUM, 1.0, &[(DRONE, 4.0), (DRONE_KEY, 48.0), (D_LEVEL, 0.0), (SOURCE, 4.0), (LENGTH, 4.0)]), &far),
        fx(s(pumped, "Parlour organ", PARLOUR, 10.0, &[(TOUCH, 0.1), (OCTAVE, 2.0), (SPEAK, 1.3)]), &room),
        fx(
            s(pumped, "Chapel without electricity", PARLOUR, 9.0, &[(TOUCH, 0.0), (MUSETTE, 6.0), (AGE, 0.5), (CREAK, 0.6), (AIR, 0.5)]),
            &hall,
        ),
        fx(s(pumped, "Celestial tremolo", PARLOUR, 7.0, &[(MUSETTE, 9.0), (EVEN, 1.0), (GRILLE, 0.3), (TOUCH, 0.1)]), &far),
        fx(s(pumped, "Pumped by foot (controller 11)", PARLOUR, 12.0, &[(SOURCE, 1.0), (MUSETTE, 5.0), (AIR, 0.4)]), &hall),
        // ---- left hand ----
        fx(s(left, "Parisian waltz", PIANO, 8.0, &[(LEFT, 3.0), (RHYTHM, 2.0), (MUSETTE, 20.0)]), &room),
        fx(s(left, "Polka", BUTTON, 8.0, &[(LEFT, 3.0), (RHYTHM, 3.0), (MUSETTE, 22.0), (L_REG, 4.0)]), &room),
        fx(s(left, "Tango for two hands", BANDONEON, 4.0, &[(LEFT, 3.0), (RHYTHM, 5.0), (C_LEVEL, -1.0), (CREAK, 0.4)]), &hall),
        fx(s(left, "Swing and basses", PIANO, 7.0, &[(LEFT, 3.0), (RHYTHM, 7.0), (SWING, 1.0), (MUSETTE, 5.0), (CHAMBER, 0.3)]), &room),
        fx(s(left, "Cumbia", BUTTON, 9.0, &[(LEFT, 3.0), (RHYTHM, 10.0), (MUSETTE, 15.0)]), &room),
        fx(
            s(left, "Two step from the swamp", VILLAGE, 9.0, &[(LEFT, 3.0), (RHYTHM, 12.0), (MUSETTE, 8.0), (TURN, 0.7), (LENGTH, 1.6)]),
            &room,
        ),
        fx(s(left, "Reel", VILLAGE, 7.0, &[(LEFT, 3.0), (RHYTHM, 9.0), (MUSETTE, 12.0)]), &room),
        fx(s(left, "Slow air", CONCERT, 2.0, &[(LEFT, 3.0), (RHYTHM, 13.0), (CHAMBER, 0.6), (PHRASE, 0.3)]), &hall),
        fx(s(left, "Buttons: bass and chords", PIANO, 9.0, &[(LEFT, 2.0), (SPLIT, 60.0), (MUSETTE, 12.0)]), &room),
        fx(s(left, "Free bass, two manuals", CONCERT, 5.0, &[(LEFT, 1.0), (SPLIT, 60.0), (CHAMBER, 0.4), (MUSETTE, 0.0)]), &hall),
        // ---- wide ----
        fx(
            s(
                wide,
                "Breathing machine",
                PARLOUR,
                12.0,
                &[(SOURCE, 4.0), (LENGTH, 2.0), (MUSETTE, 8.0), (AIR, 0.8), (CREAK, 0.6), (SPEAK, 2.5)],
            ),
            &far,
        ),
        fx(
            s(
                wide,
                "Steel clouds",
                CONCERT,
                8.0,
                &[(MUSETTE, 9.0), (PHRASE, 1.0), (PHRASE_TIME, 3.0), (SPEAK, 4.0), (WIDTH, 1.0), (GRILLE, 0.4), (CLACK, 0.0)],
            ),
            &far,
        ),
        fx(
            s(
                wide,
                "Night train",
                DEEP_MOUTH,
                12.0,
                &[(MUSETTE, 14.0), (SHAKE, 3.0), (SHAKE_STEP, 3.0), (SHAKE_DEEP, 0.6), (AMP, 0.7), (DRIVE, 0.5), (CABINET, 4.0)],
            ),
            &hall,
        ),
        fx(s(wide, "Beating against itself", BUTTON, 8.0, &[(MUSETTE, 40.0), (EVEN, 1.0), (WIDTH, 1.0), (OCTAVE, 10.0)]), &hall),
        fx(s(wide, "Radio from the island", VILLAGE, 7.0, &[(MUSETTE, 20.0), (AMP, 1.0), (CABINET, 7.0), (DRIVE, 0.5), (AGE, 0.7)]), &room),
        fx(
            s(
                wide,
                "Harmonium under water",
                HARMONIUM,
                9.0,
                &[(GRILLE, 0.8), (VIB_DEEP, 0.5), (VIB_SPEED, 2.0), (VIB_WAIT, 0.0), (SPEAK, 2.0), (MUSETTE, 14.0)],
            ),
            &far,
        ),
        fx(s(wide, "Sharp teeth", TEN, 12.0, &[(AMP, 1.0), (DRIVE, 0.95), (CABINET, 5.0), (MUSETTE, 6.0), (EDGE, 0.6)]), &slap),
    ];
    all.extend(crate::parts::trimmed(more(), LEVEL as usize, LEVELS));
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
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

/// A slow oscillator that follows the song. Shape 0 sine, 1 triangle, 2 rise, 3 fall, 4 square, 5 random, 6 drift.
fn lfo(time: f32, shape: f32) -> Fx {
    vec![(C::LFO1_SYNC, time), (C::LFO1_SHAPE, shape)]
}

/// Sounds for beats, dances and films of today.
fn more() -> Vec<Preset> {
    let own = super::DEFS.len();
    let s = |bank: &str, name: &str, model: f32, register: f32, set: &[(P, f32)], rack: &[Fx]| {
        // On all of these macro 1 sharpens the reeds, macro 2 trembles and macro 3 shakes the bellows.
        Preset::new(bank, name)
            .with(&[(MODEL, model), (REGISTER, register)])
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, EDGE, 0.4)
            .moved(own, 4, 11, VIB_DEEP, 0.6)
            .moved(own, 5, 12, SHAKE_DEEP, 0.5)
    };
    let (acc, tango, small, blown) = ("Accordions", "Bandoneon and tango", "Concertinas and boxes", "Blown");
    let (pumped, left, wide) = ("Harmoniums", "With a left hand", "Pads and strange");
    let (balkan, beats) = ("Balkans and swamp", "Beats and loops");
    let room = || space(0.0, 0.18, 0.8, 0.5);
    let hall = || space(2.0, 0.24, 2.4, 0.5);
    vec![
        // ---- accordions ----
        s(
            acc,
            "Café terrace, three reeds",
            PIANO,
            8.0,
            &[(MUSETTE, 16.0), (EVEN, 1.0), (EDGE, -0.3), (PRESS, 0.6), (LEFT, 1.0), (L_REG, 1.0)],
            &[space(1.0, 0.24, 1.2, 0.6), vec![(C::WIDTH, 1.4)]],
        ),
        s(
            acc,
            "High musette, dancing",
            BUTTON,
            11.0,
            &[(MUSETTE, 30.0), (EVEN, 0.7), (TOUCH, 0.9), (CLACK, 0.5), (PHRASE, -0.4), (PHRASE_TIME, 0.25)],
            &[room()],
        ),
        s(
            acc,
            "Jazz, one dark reed",
            PIANO,
            1.0,
            &[(CHAMBER, 0.9), (EDGE, -0.5), (VIB_DEEP, 0.2), (VIB_WAIT, 0.5), (SCOOP, 60.0), (SCOOP_TIME, 0.12)],
            &[space(0.0, 0.2, 0.6, 0.4), eq(3.0, 0.0, 900.0, -5.0, 40.0)],
        ),
        // ---- tango ----
        s(
            tango,
            "Bandoneon, last dance",
            BANDONEON,
            5.0,
            &[(PRESS, 0.55), (PHRASE, 0.6), (PHRASE_TIME, 2.4), (VIB_DEEP, 0.18), (VIB_WAIT, 0.7), (AIR, 0.6), (CREAK, 0.4)],
            &[space(4.0, 0.36, 4.0, 0.35)],
        ),
        s(
            tango,
            "Bandoneon and echo",
            BANDONEON,
            4.0,
            &[(EDGE, 0.2), (PHRASE, 0.3)],
            &[echo(1.0, 8.0, 0.5, 0.35, 0.4), space(3.0, 0.24, 2.4, 0.5)],
        ),
        s(
            tango,
            "Milonga, both hands",
            BANDONEON,
            4.0,
            &[(LEFT, 2.0), (RHYTHM, 6.0), (L_REG, 3.0), (PHRASE, -0.3), (PRESS, 0.9)],
            &[room()],
        ),
        // ---- balkans and swamp ----
        s(
            balkan,
            "Wedding in the Balkans",
            BUTTON,
            9.0,
            &[(MUSETTE, 8.0), (EDGE, 0.5), (PRESS, 1.0), (TOUCH, 0.3), (CLACK, 0.6), (SPEAK, 0.4), (VIB_DEEP, 0.12), (VIB_SPEED, 7.0)],
            &[comp(0.6, 0.8), space(1.0, 0.18, 1.0, 0.7)],
        ),
        s(
            balkan,
            "Quick fingers, clarinet reed",
            BUTTON,
            2.0,
            &[
                (SPEAK, 0.3),
                (EDGE, 0.5),
                (CLACK, 0.8),
                (PRESS, 0.9),
                (SCOOP, 90.0),
                (SCOOP_TIME, 0.05),
                (VIB_DEEP, 0.3),
                (VIB_SPEED, 7.4),
                (VIB_WAIT, 0.1),
                (DRONE, 1.0),
                (DRONE_KEY, 48.0),
            ],
            &[echo(1.0, 10.0, 0.2, 0.22, 0.5), space(0.0, 0.14, 0.5, 0.6)],
        ),
        s(
            balkan,
            "Swamp box, two rows",
            VILLAGE,
            9.0,
            &[(MUSETTE, 22.0), (PRESS, 1.0), (PHRASE, -0.6), (PHRASE_TIME, 0.18), (CLACK, 0.8), (EDGE, 0.4), (LEFT, 2.0), (RHYTHM, 12.0)],
            &[drive(0.0, 0.3, 0.7), room()],
        ),
        s(
            balkan,
            "Swamp blues, through a small amp",
            VILLAGE,
            7.0,
            &[(MUSETTE, 10.0), (AMP, 1.0), (DRIVE, 0.65), (CABINET, 3.0), (SCOOP, 140.0), (SCOOP_TIME, 0.09)],
            &[space(0.0, 0.2, 0.7, 0.4)],
        ),
        s(
            balkan,
            "Shepherd's drone",
            BAMBOO,
            2.0,
            &[(DRONE, 2.0), (DRONE_KEY, 45.0), (D_LEVEL, 0.0), (EDGE, 0.5), (AIR, 0.6), (FLUTTER, 0.4), (FLUTTER_SPEED, 5.0)],
            &[space(4.0, 0.22, 2.6, 0.5)],
        ),
        // ---- small ----
        s(
            small,
            "Concertina at sea",
            ENGLISH,
            7.0,
            &[(MUSETTE, 9.0), (TURN, 1.0), (LENGTH, 1.6), (AIR, 0.6), (CREAK, 0.7), (VIB_DEEP, 0.15), (VIB_SPEED, 3.0)],
            &[space(5.0, 0.24, 3.0, 0.3)],
        ),
        s(
            small,
            "Toy box in the pocket radio",
            TOY,
            9.0,
            &[(MUSETTE, 34.0), (AGE, 1.0), (AMP, 1.0), (CABINET, 7.0), (DRIVE, 0.4)],
            &[crush(0.35, 0.5)],
        ),
        // ---- blown ----
        s(
            blown,
            "Harp in the bathroom",
            TEN,
            2.0,
            &[(SCOOP, 180.0), (SCOOP_TIME, 0.14), (HANDS, 0.5), (FLUTTER, 0.5), (FLUTTER_SPEED, 5.5), (AIR, 0.5)],
            &[space(1.0, 0.4, 1.8, 0.8)],
        ),
        s(
            blown,
            "Slow mouth organ, wide plain",
            CHROMATIC,
            2.0,
            &[(VIB_DEEP, 0.35), (VIB_SPEED, 4.4), (VIB_WAIT, 0.6), (SPEAK, 1.8), (PRESS, 0.55), (AIR, 0.5)],
            &[echo(1.0, 5.0, 0.35, 0.2, 0.35), space(2.0, 0.42, 4.5, 0.5)],
        ),
        s(
            blown,
            "Melodica on a tape loop",
            MELODICA,
            2.0,
            &[(SPEAK, 0.7), (AIR, 0.5), (EDGE, -0.2)],
            &[tape(0.55, 0.35), chorus(0.0, 0.6, 0.9, 0.9), echo(3.0, 8.0, 0.6, 0.35, 0.3)],
        ),
        s(
            blown,
            "Mouth organ, bass line",
            DEEP_MOUTH,
            12.0,
            &[(SPEAK, 0.4), (PRESS, 1.0), (EDGE, 0.3), (AMP, 0.8), (DRIVE, 0.5), (CABINET, 4.0)],
            &[comp(0.7, 0.8)],
        ),
        // ---- pumped ----
        s(
            pumped,
            "Harmonium, all drones open",
            HARMONIUM,
            10.0,
            &[(DRONE, 4.0), (DRONE_KEY, 36.0), (D_LEVEL, 2.0), (GRILLE, 0.3), (AIR, 0.4), (MUSETTE, 4.0)],
            &[space(2.0, 0.2, 2.6, 0.4)],
        ),
        s(
            pumped,
            "Prayer song, soft reeds",
            HARMONIUM,
            1.0,
            &[(EDGE, -0.6), (GRILLE, 0.7), (PHRASE, 0.4), (PHRASE_TIME, 2.0), (AIR, 0.6), (CREAK, 0.6)],
            &[space(4.0, 0.3, 3.6, 0.3)],
        ),
        s(
            pumped,
            "Parlour organ, broken bellows",
            PARLOUR,
            7.0,
            &[(AGE, 1.0), (MUSETTE, 20.0), (CREAK, 1.0), (AIR, 0.9), (DROP, 3.0), (FLUTTER, 0.25), (FLUTTER_SPEED, 0.7)],
            &[tape(0.35, 0.4), room()],
        ),
        // ---- left hand ----
        s(
            left,
            "Slow air by the fire",
            BUTTON,
            7.0,
            &[(LEFT, 3.0), (RHYTHM, 13.0), (L_REG, 0.0), (MUSETTE, 12.0), (PRESS, 0.7), (PHRASE, 0.3)],
            &[hall()],
        ),
        s(
            left,
            "Jig in the kitchen",
            VILLAGE,
            7.0,
            &[(LEFT, 3.0), (RHYTHM, 8.0), (MUSETTE, 12.0), (CLACK, 0.6), (PRESS, 0.9), (L_REG, 2.0)],
            &[room()],
        ),
        // ---- beats ----
        s(
            beats,
            "Accordion for drill",
            PIANO,
            7.0,
            &[(MUSETTE, 8.0), (EDGE, -0.2), (PHRASE, -0.7), (PHRASE_TIME, 0.3), (CLACK, 0.1), (AIR, 0.05)],
            &[eq(-6.0, 3.0, 1200.0, -3.0, 150.0), echo(2.0, 8.0, 0.4, 0.3, 0.4), space(2.0, 0.3, 3.0, 0.3)],
        ),
        s(
            beats,
            "Musette, chopped sample",
            PIANO,
            8.0,
            &[(MUSETTE, 20.0), (AGE, 0.6)],
            &[eq(-10.0, 5.0, 900.0, -16.0, 240.0), crush(0.45, 0.42), pulse(1.0, 7.0, 0.85)],
        ),
        s(
            beats,
            "Reeds under the kick",
            CONCERT,
            12.0,
            &[(MUSETTE, 12.0), (EDGE, 0.3), (CLACK, 0.0), (AIR, 0.0)],
            &[pulse(1.0, 5.0, 1.0), comp(0.7, 0.7), chorus(1.0, 0.5, 0.7, 0.6), space(3.0, 0.2, 1.8, 0.6)],
        ),
        s(
            beats,
            "Harmonium, slow filter",
            HARMONIUM,
            12.0,
            &[(MUSETTE, 16.0), (AMP, 0.6), (DRIVE, 0.6), (CABINET, 5.0)],
            &[pulse(2.0, 2.0, 1.0), echo(1.0, 7.0, 0.4, 0.22, 0.3), space(2.0, 0.22, 2.6, 0.3)],
        ),
        s(
            beats,
            "Off beat, three to a bar",
            MELODICA,
            12.0,
            &[(SPEAK, 0.4), (PHRASE, -0.8), (PHRASE_TIME, 0.15), (EDGE, 0.3)],
            &[pulse(0.0, 8.0, 0.8), echo(2.0, 9.0, 0.5, 0.35, 0.5), eq(-6.0, 2.0, 1500.0, 0.0, 200.0)],
        ),
        // ---- wide ----
        s(
            wide,
            "Bellows backwards",
            CONCERT,
            5.0,
            &[(MUSETTE, 4.0), (SPEAK, 3.0), (AIR, 0.6)],
            &[lfo(4.0, 2.0), space(2.0, 0.45, 5.0, 0.5)],
        )
        .moved(own, 0, 1, LEVEL, 0.3),
        s(
            wide,
            "Northern lights",
            BAMBOO,
            5.0,
            &[(SPEAK, 3.0), (EDGE, -0.5), (VIB_DEEP, 0.2), (VIB_SPEED, 2.4), (WIDTH, 1.0)],
            &[chorus(1.0, 0.2, 1.0, 0.8), phaser(0.07, 0.9, 0.5, 0.6), space(5.0, 0.55, 12.0, 0.7)],
        ),
        s(
            wide,
            "Ship's engine",
            DEEP_MOUTH,
            1.0,
            &[
                (DRONE, 3.0),
                (DRONE_KEY, 29.0),
                (D_LEVEL, 3.0),
                (SHAKE, 2.0),
                (SHAKE_STEP, 1.0),
                (SHAKE_DEEP, 0.9),
                (CREAK, 1.0),
                (AMP, 0.8),
                (DRIVE, 0.7),
                (CABINET, 4.0),
            ],
            &[space(5.0, 0.3, 5.0, 0.2)],
        ),
    ]
}

/// Makes the sounds of [`more`] as loud as their neighbours, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("Café terrace, three reeds", 1.0),
    ("Jazz, one dark reed", 3.5),
    ("Bandoneon, last dance", 4.5),
    ("Bandoneon and echo", 1.0),
    ("Milonga, both hands", 0.5),
    ("Wedding in the Balkans", 3.5),
    ("Quick fingers, clarinet reed", 1.5),
    ("Swamp box, two rows", -1.0),
    ("Swamp blues, through a small amp", 1.0),
    ("Shepherd's drone", 5.5),
    ("Concertina at sea", 4.0),
    ("Toy box in the pocket radio", -3.5),
    ("Harp in the bathroom", 2.5),
    ("Slow mouth organ, wide plain", 10.0),
    ("Melodica on a tape loop", 5.0),
    ("Mouth organ, bass line", 0.5),
    ("Harmonium, all drones open", -1.5),
    ("Prayer song, soft reeds", 6.5),
    ("Slow air by the fire", 2.5),
    ("Jig in the kitchen", -1.0),
    ("Accordion for drill", 4.0),
    ("Musette, chopped sample", 0.5),
    ("Reeds under the kick", 12.5),
    ("Harmonium, slow filter", -0.5),
    ("Off beat, three to a bar", 2.0),
    ("Bellows backwards", -8.5),
    ("Northern lights", 4.0),
    ("Ship's engine", 6.0),
];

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
    let all = vec![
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
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

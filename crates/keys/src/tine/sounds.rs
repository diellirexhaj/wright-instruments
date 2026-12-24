//! The built-in sounds of Tinewright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

/// Numbers of the instruments, as in [`super::voice::NAMES`].
const STAGE: f32 = 1.0;
const LATE: f32 = 2.0;
const FELT: f32 = 3.0;
const REED: f32 = 4.0;
const VALVE: f32 = 5.0;
const PADS: f32 = 6.0;
const FUNKY: f32 = 7.0;
const WORN: f32 = 8.0;
const GRAND: f32 = 9.0;
const UPRIGHT: f32 = 10.0;
const TOY: f32 = 11.0;
const GLASS: f32 = 12.0;
const BELLS: f32 = 13.0;
const RUBBER: f32 = 14.0;
const CHOIR: f32 = 15.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let tines = "Tines";
    let reeds = "Reeds";
    let funky = "Funky strings";
    let grands = "Electric grands";
    let toys = "Toys and glass";
    let floor = "On the pedals";
    let two = "Two at once";
    let hall = [(C::REVERB, 1.0), (C::REVERB_MIX, 0.16), (C::REVERB_DECAY, 1.6)];
    let plate = [(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_MIX, 0.24), (C::REVERB_DECAY, 2.4)];
    let all = vec![
        // ---- tines ----
        fx(s(tines, "Suitcase, vibrato left and right", &[(SHAKE, 1.0), (SHAKE_SPEED, 4.6), (SHAKE_DEPTH, 0.55)]), &hall),
        s(tines, "Suitcase, dry", &[]),
        fx(s(tines, "Stage tines", &[(MODEL, STAGE), (CABINET, 2.0), (GAIN, 0.15), (AMP_MIDDLE, -2.0)]), &hall),
        s(tines, "Straight into the desk", &[(MODEL, STAGE), (BLEND, 0.0), (TREBLE, 3.0), (BASS, 1.0)]),
        fx(s(tines, "Late tines", &[(MODEL, LATE), (CABINET, 6.0)]), &hall),
        s(tines, "Bark", &[(MODEL, STAGE), (GAP, 0.55), (HEIGHT, 0.10), (HARD, 0.25), (GAIN, 0.42), (CABINET, 2.0), (AMP_BASS, -2.0)]),
        fx(
            s(
                tines,
                "Mellow ballad",
                &[(HARD, -0.55), (HARD_TOUCH, 0.3), (HEIGHT, 0.12), (GAP, 1.25), (BELL, 0.6), (TREBLE, -2.0), (BASS, 2.0)],
            ),
            &plate,
        ),
        s(tines, "First tines, felt tips", &[(MODEL, FELT), (CABINET, 3.0), (GAIN, 0.2)]),
        s(tines, "Octave in the pickup", &[(HEIGHT, -0.26), (GAP, 0.8), (BELL, 0.7)]),
        fx(
            s(
                tines,
                "Bell tower",
                &[(MODEL, LATE), (BELL, 2.4), (BELL_DECAY, 2.5), (HARD, 0.5), (HEIGHT, 0.25), (GAP, 1.4), (CABINET, 6.0)],
            ),
            &plate,
        ),
        s(
            tines,
            "Hit hard, no mercy",
            &[(MODEL, STAGE), (HARD, 0.55), (DYNAMICS, 12.0), (GAP, 0.5), (GAIN, 0.5), (CABINET, 5.0), (KNOCK, 0.6), (AMP_BASS, -4.0)],
        ),
        s(tines, "Twenty years on the road", &[(WEAR, 1.0), (KNOCK, 0.7), (LIFT, 0.7), (DAMPER, 1.8), (CABINET, 3.0), (GAIN, 0.3)]),
        fx(
            s(
                tines,
                "Late night, soft hands",
                &[
                    (MODEL, FELT),
                    (HARD, -0.3),
                    (DYNAMICS, 32.0),
                    (SHAKE, 1.0),
                    (SHAKE_SPEED, 3.2),
                    (SHAKE_DEPTH, 0.35),
                    (SHAKE_SHAPE, 0.0),
                    (KNOCK, 0.4),
                    (LIFT, 0.4),
                ],
            ),
            &hall,
        ),
        s(
            tines,
            "Bass end",
            &[(MODEL, FELT), (HEIGHT, 0.2), (GAP, 0.7), (BASS, 4.0), (TREBLE, -5.0), (CABINET, 4.0), (GAIN, 0.3), (DECAY, 0.7)],
        ),
        fx(
            s(tines, "Fusion solo", &[(MODEL, LATE), (HARD, 0.2), (GAP, 0.7), (MIDDLE, 4.0), (GAIN, 0.38), (CABINET, 2.0)]),
            &[(C::DELAY, 1.0), (C::DELAY_MIX, 0.2), (C::DELAY_TIME, 0.32), (C::REVERB, 1.0), (C::REVERB_MIX, 0.12)],
        ),
        // ---- reeds ----
        fx(
            s(
                reeds,
                "Reed piano, vibrato",
                &[
                    (MODEL, REED),
                    (CABINET, 3.0),
                    (GAIN, 0.18),
                    (SHAKE, 1.0),
                    (SHAKE_KIND, 1.0),
                    (SHAKE_SPEED, 5.6),
                    (SHAKE_DEPTH, 0.4),
                    (SHAKE_SHAPE, 0.0),
                ],
            ),
            &hall,
        ),
        s(reeds, "Reed piano, dry", &[(MODEL, REED), (CABINET, 3.0), (GAIN, 0.12)]),
        s(reeds, "Growl", &[(MODEL, REED), (GAP, 0.55), (HARD, 0.3), (CABINET, 3.0), (GAIN, 0.5), (AMP_MIDDLE, 2.0)]),
        s(reeds, "Valve reed piano", &[(MODEL, VALVE), (CABINET, 3.0), (GAIN, 0.32), (SHAKE_KIND, 1.0)]),
        fx(
            s(reeds, "Church basement", &[(MODEL, VALVE), (WEAR, 0.6), (KNOCK, 0.6), (CABINET, 7.0), (GAIN, 0.3), (BLEND, 0.7)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_MIX, 0.3), (C::REVERB_DECAY, 0.9)],
        ),
        s(
            reeds,
            "Soul on tape",
            &[
                (MODEL, REED),
                (HARD, -0.2),
                (CABINET, 2.0),
                (GAIN, 0.35),
                (TREBLE, -3.0),
                (MIDDLE, 2.0),
                (SHAKE, 1.0),
                (SHAKE_KIND, 1.0),
                (SHAKE_SPEED, 6.2),
                (SHAKE_DEPTH, 0.22),
            ],
        ),
        fx(
            s(reeds, "Small room, big reed", &[(MODEL, REED), (BASS, 5.0), (CABINET, 5.0), (GAIN, 0.36), (MIC, 0.7)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_MIX, 0.22), (C::REVERB_DECAY, 0.7)],
        ),
        s(reeds, "Plucked reeds", &[(MODEL, PADS), (CABINET, 3.0), (GAIN, 0.14)]),
        s(
            reeds,
            "Plucked, with fuzz",
            &[(MODEL, PADS), (DIRT, 1.0), (DIRT_KIND, 2.0), (DIRT_AMOUNT, 0.4), (DIRT_TONE, 0.4), (CABINET, 2.0)],
        ),
        fx(
            s(
                reeds,
                "Beat group",
                &[
                    (MODEL, PADS),
                    (TREBLE, 4.0),
                    (CABINET, 2.0),
                    (GAIN, 0.3),
                    (SHAKE, 1.0),
                    (SHAKE_KIND, 1.0),
                    (SHAKE_SPEED, 7.0),
                    (SHAKE_DEPTH, 0.3),
                ],
            ),
            &hall,
        ),
        // ---- strings ----
        s(funky, "Funky strings", &[(MODEL, FUNKY), (COIL, 2.0), (CABINET, 0.0), (GAIN, 0.2), (DYNAMICS, 18.0)]),
        s(funky, "Neck coil, round", &[(MODEL, FUNKY), (COIL, 0.0), (CABINET, 2.0), (TREBLE, -3.0), (BASS, 2.0)]),
        s(funky, "Bridge coil, thin", &[(MODEL, FUNKY), (COIL, 1.0), (CABINET, 2.0), (BASS, -4.0), (TREBLE, 3.0)]),
        s(funky, "Out of phase", &[(MODEL, FUNKY), (COIL, 3.0), (CABINET, 2.0), (GAIN, 0.25)]),
        s(
            funky,
            "Wah with every key",
            &[(MODEL, FUNKY), (COIL, 2.0), (WAH, 1.0), (WAH_DEPTH, 0.62), (WAH_PEAK, 0.6), (CABINET, 2.0), (GAIN, 0.5)],
        ),
        s(
            funky,
            "Felt strip half in",
            &[(MODEL, FUNKY), (COIL, 2.0), (MUTE, 0.28), (CABINET, 2.0), (GAIN, 0.65), (DIRT, 1.0), (DIRT_AMOUNT, 0.6)],
        ),
        s(funky, "Worn hammers", &[(MODEL, WORN), (COIL, 0.0), (CABINET, 3.0), (GAIN, 0.35), (WEAR, 0.7)]),
        s(
            funky,
            "Stack of amps",
            &[(MODEL, FUNKY), (COIL, 1.0), (DIRT, 1.0), (DIRT_KIND, 1.0), (DIRT_AMOUNT, 0.5), (CABINET, 5.0), (GAIN, 0.4)],
        ),
        s(
            funky,
            "Clean chop",
            &[
                (MODEL, FUNKY),
                (COIL, 3.0),
                (MUTE, 0.15),
                (CABINET, 6.0),
                (GAIN, 0.35),
                (DAMPER, 0.5),
                (PHASE, 1.0),
                (PHASE_SPEED, 0.25),
                (PHASE_DEPTH, 0.6),
            ],
        ),
        // ---- grands ----
        fx(s(grands, "Electric grand", &[(MODEL, GRAND), (CABINET, 6.0), (DYNAMICS, 30.0)]), &hall),
        s(grands, "Electric grand, line out", &[(MODEL, GRAND), (BLEND, 0.0), (DYNAMICS, 30.0), (TREBLE, 2.0)]),
        fx(
            s(
                grands,
                "Stadium grand",
                &[(MODEL, GRAND), (HARD, 0.4), (TREBLE, 4.0), (CABINET, 6.0), (WAVE, 1.0), (WAVE_SPEED, 0.5), (WAVE_DEPTH, 0.4)],
            ),
            &plate,
        ),
        s(grands, "Electric upright", &[(MODEL, UPRIGHT), (CABINET, 2.0), (GAIN, 0.18)]),
        s(grands, "Bar at the corner", &[(MODEL, UPRIGHT), (WEAR, 0.9), (CABINET, 3.0), (GAIN, 0.4), (KNOCK, 0.6)]),
        fx(
            s(
                grands,
                "Grand through a chorus",
                &[(MODEL, GRAND), (HARD, 0.15), (WAVE, 1.0), (WAVE_KIND, 3.0), (WAVE_MIX, 0.5), (CABINET, 0.0)],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_MIX, 0.25), (C::REVERB_DECAY, 3.0)],
        ),
        // ---- toys ----
        s(toys, "Toy rods", &[(MODEL, TOY), (CABINET, 6.0)]),
        fx(
            s(toys, "Music room", &[(MODEL, TOY), (HARD, -0.6), (WEAR, 0.8), (KNOCK, 0.6), (CABINET, 3.0)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 0.0), (C::REVERB_MIX, 0.3)],
        ),
        fx(s(toys, "Glass tines", &[(MODEL, GLASS), (CABINET, 6.0)]), &plate),
        fx(
            s(toys, "Ice", &[(MODEL, GLASS), (BELL, 2.0), (BELL_DECAY, 4.0), (HARD, 0.5), (CABINET, 0.0), (DAMPER, 6.0)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 4.0), (C::REVERB_DECAY, 6.0), (C::REVERB_MIX, 0.4)],
        ),
        s(toys, "Bell plates", &[(MODEL, BELLS), (CABINET, 6.0)]),
        fx(
            s(toys, "Carillon in the fog", &[(MODEL, BELLS), (HARD, -0.5), (DECAY, 2.0), (DAMPER, 8.0), (CABINET, 0.0)]),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_DECAY, 8.0), (C::REVERB_MIX, 0.5)],
        ),
        s(toys, "Rubber bars", &[(MODEL, RUBBER), (CABINET, 4.0), (GAIN, 0.25)]),
        fx(
            s(toys, "Bouncing bars", &[(MODEL, RUBBER), (HARD, 0.4), (CABINET, 2.0)]),
            &[(C::DELAY, 1.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.45), (C::DELAY_MIX, 0.35)],
        ),
        // ---- pedals ----
        fx(s(floor, "Slow phaser", &[(MODEL, STAGE), (PHASE, 1.0), (PHASE_SPEED, 0.32), (PHASE_DEPTH, 0.85), (CABINET, 2.0)]), &hall),
        s(
            floor,
            "Lamp and eyes",
            &[(MODEL, STAGE), (PHASE, 1.0), (PHASE_KIND, 3.0), (PHASE_SPEED, 3.4), (PHASE_DEPTH, 0.9), (CABINET, 2.0), (GAIN, 0.3)],
        ),
        s(floor, "Touch wah", &[(MODEL, STAGE), (WAH, 1.0), (WAH_DEPTH, 0.55), (WAH_PEAK, 0.45), (CABINET, 2.0), (GAIN, 0.2)]),
        s(floor, "Crunch", &[(MODEL, REED), (DIRT, 1.0), (DIRT_KIND, 1.0), (DIRT_AMOUNT, 0.45), (CABINET, 5.0), (GAIN, 0.25)]),
        s(floor, "Fuzz tines", &[(MODEL, STAGE), (DIRT, 1.0), (DIRT_KIND, 2.0), (DIRT_AMOUNT, 0.6), (DIRT_TONE, 0.35), (CABINET, 5.0)]),
        fx(
            s(
                floor,
                "Flanged felt",
                &[(MODEL, FELT), (WAVE, 1.0), (WAVE_KIND, 2.0), (WAVE_SPEED, 0.18), (WAVE_DEPTH, 0.8), (CABINET, 6.0)],
            ),
            &plate,
        ),
        s(
            floor,
            "Seasick",
            &[(MODEL, FELT), (WAVE, 1.0), (WAVE_KIND, 1.0), (WAVE_SPEED, 1.1), (WAVE_DEPTH, 0.8), (WEAR, 0.8), (CABINET, 7.0)],
        ),
        s(floor, "Turning speaker", &[(MODEL, STAGE), (TURN, 1.0), (GAIN, 0.3), (CABINET, 1.0)]),
        s(floor, "Turning fast, growling", &[(MODEL, REED), (TURN, 2.0), (GAIN, 0.5), (CABINET, 2.0)]),
        s(
            floor,
            "Octave monster",
            &[(MODEL, STAGE), (DIRT, 1.0), (DIRT_KIND, 3.0), (DIRT_AMOUNT, 0.5), (WAH, 1.0), (WAH_KIND, 1.0), (ORDER, 1.0), (CABINET, 5.0)],
        ),
        s(
            floor,
            "Wah by foot (mod wheel)",
            &[(MODEL, FUNKY), (COIL, 2.0), (WAH, 1.0), (WAH_KIND, 3.0), (WAH_DEPTH, 0.15), (WAH_PEAK, 0.6), (CABINET, 2.0), (GAIN, 0.3)],
        )
        .moved(super::DEFS.len(), 0, 3, WAH_DEPTH, 0.8),
        // ---- layers ----
        fx(
            s(two, "Tines and glass", &[(MODEL, FELT), (LAYER, GLASS + 1.0), (LAYER_LEVEL, 0.4), (LAYER_TUNE, 12.0), (CABINET, 6.0)]),
            &plate,
        ),
        fx(s(two, "Grand and tines", &[(MODEL, GRAND), (LAYER, 1.0), (LAYER_LEVEL, 0.6), (CABINET, 6.0)]), &hall),
        s(
            two,
            "Two reeds, out of tune",
            &[(MODEL, REED), (LAYER, REED + 1.0), (LAYER_LEVEL, 0.7), (LAYER_FINE, 14.0), (CABINET, 3.0), (GAIN, 0.3)],
        ),
        fx(
            s(
                two,
                "Tine choir",
                &[
                    (MODEL, CHOIR),
                    (LAYER, CHOIR + 1.0),
                    (LAYER_LEVEL, 0.6),
                    (LAYER_FINE, -8.0),
                    (HARD, -0.6),
                    (DAMPER, 4.0),
                    (CABINET, 0.0),
                    (WAVE, 1.0),
                    (WAVE_DEPTH, 0.7),
                ],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_DECAY, 4.5), (C::REVERB_MIX, 0.4)],
        ),
        fx(
            s(
                two,
                "Frozen lake",
                &[
                    (MODEL, GLASS),
                    (LAYER, BELLS + 1.0),
                    (LAYER_LEVEL, 0.35),
                    (LAYER_TUNE, -12.0),
                    (HARD, -0.7),
                    (DAMPER, 10.0),
                    (DECAY, 1.8),
                    (CABINET, 0.0),
                ],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 11.0),
                (C::REVERB_MIX, 0.55),
                (C::CHORUS, 1.0),
                (C::CHORUS_RATE, 0.2),
            ],
        ),
        s(
            two,
            "Strings under reeds",
            &[(MODEL, REED), (LAYER, FUNKY + 1.0), (LAYER_LEVEL, 0.45), (COIL, 1.0), (CABINET, 2.0), (GAIN, 0.25)],
        ),
        fx(
            s(two, "Bars an octave down", &[(MODEL, LATE), (LAYER, RUBBER + 1.0), (LAYER_LEVEL, 0.6), (LAYER_TUNE, -12.0), (CABINET, 6.0)]),
            &hall,
        ),
        fx(
            s(
                two,
                "Lullaby",
                &[
                    (MODEL, TOY),
                    (LAYER, FELT + 1.0),
                    (LAYER_LEVEL, 0.6),
                    (LAYER_TUNE, -12.0),
                    (HARD, -0.6),
                    (CABINET, 6.0),
                    (SHAKE, 1.0),
                    (SHAKE_SPEED, 2.6),
                    (SHAKE_DEPTH, 0.3),
                    (SHAKE_SHAPE, 0.0),
                ],
            ),
            &plate,
        ),
    ];
    // Plucked strings are gone quickly: a compressor, as on the old records, keeps them there.
    let all = all
        .into_iter()
        .map(|p| if p.bank == funky { fx(p, &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.75), (C::COMP_SPEED, 0.96)]) } else { p })
        .collect();
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

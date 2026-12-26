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
    let mut all: Vec<Preset> = all
        .into_iter()
        .map(|p| if p.bank == funky { fx(p, &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.75), (C::COMP_SPEED, 0.96)]) } else { p })
        .collect();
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
        // On all of these macro 1 adds treble, macro 2 dirt from the amp and macro 3 length.
        Preset::new(bank, name)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, AMP_TREBLE, 0.35)
            .moved(own, 4, 11, GAIN, 0.5)
            .moved(own, 5, 12, DECAY, 0.35)
    };
    let soul = "Soul and R&B";
    let dust = "Lo-fi and dust";
    let dark = "Trap and drill";
    let house = "House and breaks";
    let funky = "Funky strings";
    let reeds = "Reeds";
    let floor = "On the pedals";
    let two = "Two at once";
    let air = "Film and air";
    let shake = |speed: f32, depth: f32, shape: f32| [(SHAKE, 1.0), (SHAKE_SPEED, speed), (SHAKE_DEPTH, depth), (SHAKE_SHAPE, shape)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    vec![
        // ---- soul ----
        s(
            soul,
            "Slow jam",
            &with(&shake(2.8, 0.7, 0.2), &[(MODEL, STAGE), (HARD, -0.35), (BELL, 1.4), (GAP, 1.3), (BASS, 3.0), (CABINET, 6.0)]),
            &[chorus(3.0, 0.5, 0.6, 0.5), space(3.0, 0.28, 2.6, 0.45)],
        ),
        s(
            soul,
            "Neo soul, square shake",
            &with(&shake(5.6, 0.85, 0.9), &[(MODEL, FELT), (HEIGHT, 0.14), (GAP, 0.75), (GAIN, 0.32), (CABINET, 1.0), (MIDDLE, 2.0)]),
            &[comp(0.5, 0.5)],
        ),
        s(
            soul,
            "Bark on the loud notes",
            &[(MODEL, STAGE), (HARD_TOUCH, 0.9), (HARD, -0.1), (GAP, 0.45), (HEIGHT, 0.08), (DYNAMICS, 34.0), (GAIN, 0.36), (CABINET, 1.0)],
            &[],
        ),
        s(
            soul,
            "Two in the morning, stereo chorus",
            &[(MODEL, LATE), (HARD, -0.3), (WAVE, 1.0), (WAVE_SPEED, 0.9), (WAVE_DEPTH, 0.7), (WAVE_MIX, 0.8), (BLEND, 0.0), (TREBLE, 2.0)],
            &[space(2.0, 0.22, 2.2, 0.5)],
        ),
        s(
            soul,
            "Phaser and warm amp",
            &[
                (MODEL, FELT),
                (PHASE, 1.0),
                (PHASE_KIND, 1.0),
                (PHASE_SPEED, 0.55),
                (PHASE_BACK, 0.55),
                (GAIN, 0.42),
                (CABINET, 3.0),
                (BASS, 2.0),
            ],
            &[space(0.0, 0.14, 0.6, 0.5)],
        ),
        s(
            soul,
            "Octaves, soft and wide",
            &with(&shake(3.6, 0.5, 0.0), &[(LAYER, LATE + 1.0), (LAYER_TUNE, 12.0), (LAYER_LEVEL, 0.45), (HARD, -0.4), (CABINET, 6.0)]),
            &[space(3.0, 0.3, 3.0, 0.6), vec![(C::WIDTH, 1.5)]],
        ),
        s(
            soul,
            "Hands behind the beat",
            &[
                (HARD, -0.5),
                (BELL, 0.3),
                (GAP, 0.7),
                (HEIGHT, 0.18),
                (DECAY, 0.6),
                (DAMPER, 0.6),
                (KNOCK, 0.6),
                (GAIN, 0.4),
                (CABINET, 4.0),
                (TREBLE, -4.0),
            ],
            &[comp(0.7, 0.8), tape(0.2, 0.4)],
        ),
        s(
            soul,
            "Quiet storm",
            &[(MODEL, LATE), (LAYER, CHOIR + 1.0), (LAYER_LEVEL, 0.4), (HARD, -0.5), (DAMPER, 2.5), (CABINET, 0.0), (BASS, 3.0)],
            &[chorus(1.0, 0.4, 0.6, 0.55), space(2.0, 0.34, 3.6, 0.4), sway(0.0, 1.4, 0.5)],
        ),
        s(
            soul,
            "Straight sine, long ring",
            &[(HARD, -1.0), (BELL, 0.0), (HEIGHT, 0.0), (GAP, 3.0), (DECAY, 2.4), (KNOCK, 0.0), (LIFT, 0.0), (BLEND, 0.0), (WEAR, 0.0)],
            &[space(1.0, 0.12, 1.2, 0.5)],
        ),
        // ---- lo-fi ----
        s(
            dust,
            "Dusty tines",
            &[(MODEL, FELT), (WEAR, 0.7), (HARD, -0.2), (CABINET, 3.0), (GAIN, 0.25)],
            &[eq(-1.0, 3.0, 700.0, -14.0, 110.0), crush(0.4, 0.4), comp(0.6, 0.7)],
        ),
        s(
            dust,
            "Cassette, batteries low",
            &[(HARD, -0.4), (BELL, 0.6), (WAVE, 1.0), (WAVE_KIND, 1.0), (WAVE_SPEED, 0.45), (WAVE_DEPTH, 0.9), (CABINET, 6.0)],
            &[tape(0.6, 0.3), eq(2.0, 2.0, 450.0, -10.0, 70.0), space(0.0, 0.15, 0.7, 0.3)],
        ),
        s(
            dust,
            "Coffee and homework",
            &[(MODEL, FELT), (HARD, -0.6), (KNOCK, 0.7), (LIFT, 0.6), (DECAY, 0.7), (BLEND, 0.6), (CABINET, 7.0), (GAIN, 0.2)],
            &[tape(0.35, 0.42), comp(0.8, 0.3), echo(1.0, 5.0, 0.25, 0.14, 0.2)],
        ),
        s(
            dust,
            "Cut from a record",
            &[(MODEL, STAGE), (GAP, 0.6), (GAIN, 0.3), (CABINET, 2.0), (DAMPER, 0.4)],
            &[eq(-14.0, 6.0, 1100.0, -16.0, 280.0), drive(0.0, 0.45, 0.4), pulse(1.0, 7.0, 0.6)],
        ),
        s(
            dust,
            "Reed piano on the kitchen table",
            &[(MODEL, REED), (HARD, -0.7), (KNOCK, 1.0), (LIFT, 1.0), (DECAY, 0.4), (BLEND, 0.0), (WEAR, 0.7), (BASS, -5.0)],
            &[space(0.0, 0.45, 0.5, 0.8), tape(0.35, 0.5)],
        ),
        s(
            dust,
            "Sampler with eight bits",
            &[(MODEL, LATE), (HARD, 0.2), (DECAY, 0.5), (BLEND, 0.0)],
            &[crush(0.68, 0.7), chorus(3.0, 0.5, 0.2, 0.3)],
        ),
        s(
            dust,
            "Slowed and drowned",
            &[(MODEL, STAGE), (LAYER, 1.0), (LAYER_TUNE, -12.0), (LAYER_LEVEL, 0.6), (LAYER_FINE, 12.0), (HARD, -0.5), (CABINET, 4.0)],
            &[tape(0.45, 0.22), chorus(0.0, 0.25, 1.0, 0.8), space(4.0, 0.45, 5.0, 0.2)],
        ),
        // ---- trap and drill ----
        s(
            dark,
            "Cold tines, dotted echo",
            &[(MODEL, LATE), (HARD, 0.1), (DECAY, 0.45), (BELL, 1.5), (BLEND, 0.0), (BASS, -5.0)],
            &[echo(2.0, 8.0, 0.45, 0.35, 0.4), space(2.0, 0.28, 3.0, 0.35)],
        ),
        s(
            dark,
            "Glass bell, minor mood",
            &[(MODEL, GLASS), (HARD, 0.3), (BELL, 1.6), (LAYER, TOY + 1.0), (LAYER_TUNE, 12.0), (LAYER_LEVEL, 0.4), (CABINET, 0.0)],
            &[tape(0.3, 0.45), space(5.0, 0.36, 5.0, 0.3)],
        ),
        s(
            dark,
            "Bell plates, detuned",
            &[(MODEL, BELLS), (LAYER, BELLS + 1.0), (LAYER_FINE, 26.0), (LAYER_LEVEL, 0.8), (DECAY, 0.7), (CABINET, 0.0), (BASS, -4.0)],
            &[eq(-6.0, 0.0, 900.0, -4.0, 180.0), space(2.0, 0.34, 3.4, 0.35)],
        ),
        s(
            dark,
            "Muted keys, big room",
            &[(MODEL, STAGE), (HARD, -0.2), (DECAY, 0.15), (DAMPER, 0.2), (KNOCK, 0.8), (BELL, 0.2), (CABINET, 5.0), (GAIN, 0.3)],
            &[space(4.0, 0.5, 4.0, 0.3)],
        ),
        s(
            dark,
            "Dark reeds, slow filter",
            &[(MODEL, VALVE), (GAP, 0.7), (GAIN, 0.4), (CABINET, 5.0), (TREBLE, -6.0), (DECAY, 1.6)],
            &[pulse(2.0, 3.0, 0.9), space(2.0, 0.3, 3.0, 0.25)],
        ),
        s(
            dark,
            "Distorted lullaby",
            &[(MODEL, TOY), (DIRT, 1.0), (DIRT_KIND, 2.0), (DIRT_AMOUNT, 0.7), (DIRT_TONE, 0.3), (CABINET, 5.0), (HARD, -0.3)],
            &[echo(1.0, 9.0, 0.4, 0.25, 0.25), space(2.0, 0.25, 2.5, 0.3)],
        ),
        s(
            dark,
            "Low tines, sub under them",
            &[
                (MODEL, FELT),
                (LAYER, 1.0),
                (LAYER_TUNE, -12.0),
                (LAYER_LEVEL, 0.9),
                (HARD, -0.6),
                (BELL, 0.2),
                (BASS, 6.0),
                (TREBLE, -8.0),
                (CABINET, 4.0),
                (GAIN, 0.4),
            ],
            &[comp(0.7, 0.5), drive(0.0, 0.35, 0.3)],
        ),
        // ---- house and breaks ----
        s(
            house,
            "Garage organ tines",
            &[(MODEL, LATE), (HARD, 0.4), (DECAY, 0.3), (DAMPER, 0.3), (HEIGHT, -0.2), (GAP, 0.6), (BLEND, 0.0)],
            &[comp(0.8, 0.9), echo(2.0, 7.0, 0.25, 0.18, 0.5), space(3.0, 0.16, 1.2, 0.6)],
        ),
        s(
            house,
            "Deep chord, long echo",
            &[(MODEL, STAGE), (HARD, -0.1), (DECAY, 0.25), (GAP, 0.6), (GAIN, 0.3), (TREBLE, -4.0), (CABINET, 2.0)],
            &[phaser(0.15, 0.8, 0.6, 0.6), echo(3.0, 8.0, 0.7, 0.5, 0.3), space(3.0, 0.24, 3.0, 0.3)],
        ),
        s(
            house,
            "Pumping tines",
            &[(MODEL, LATE), (HARD, 0.1), (DECAY, 2.0), (BELL, 0.8), (CABINET, 6.0)],
            &[comp(0.8, 0.7), pulse(1.0, 5.0, 0.95), chorus(1.0, 0.6, 0.6, 0.5), space(2.0, 0.24, 2.6, 0.6)],
        ),
        s(
            house,
            "Liquid drum and bass",
            &[(MODEL, LATE), (HARD, 0.2), (BELL, 1.8), (WAVE, 1.0), (WAVE_SPEED, 0.4), (BASS, -6.0), (BLEND, 0.0)],
            &[echo(2.0, 9.0, 0.45, 0.28, 0.6), space(2.0, 0.42, 4.5, 0.65), vec![(C::WIDTH, 1.6)]],
        ),
        s(
            house,
            "Sunset, open air",
            &with(&shake(6.0, 0.6, 0.0), &[(MODEL, STAGE), (LAYER, RUBBER + 1.0), (LAYER_TUNE, 12.0), (LAYER_LEVEL, 0.5), (DECAY, 0.8)]),
            &[echo(1.0, 8.0, 0.4, 0.24, 0.5), eq(-3.0, 0.0, 900.0, 3.0, 90.0)],
        ),
        s(
            house,
            "Disco strings",
            &[(MODEL, WORN), (COIL, 2.0), (DAMPER, 0.4), (PHASE, 1.0), (PHASE_SPEED, 0.8), (PHASE_DEPTH, 0.7), (CABINET, 0.0), (GAIN, 0.3)],
            &[comp(0.85, 0.95), eq(-5.0, 0.0, 900.0, 4.0, 130.0)],
        ),
        // ---- clav funk ----
        s(
            funky,
            "Auto wah, an octave under it",
            &[
                (MODEL, FUNKY),
                (COIL, 2.0),
                (LAYER, FUNKY + 1.0),
                (LAYER_TUNE, -12.0),
                (LAYER_LEVEL, 0.9),
                (WAH, 1.0),
                (WAH_DEPTH, 0.95),
                (WAH_PEAK, 0.85),
                (HARD, 0.3),
                (CABINET, 0.0),
                (GAIN, 0.4),
            ],
            &[comp(0.85, 0.96), drive(0.0, 0.4, 0.8), pulse(0.0, 8.0, 0.5)],
        ),
        s(
            funky,
            "Wah turned over",
            &[(MODEL, FUNKY), (COIL, 1.0), (WAH, 1.0), (WAH_KIND, 1.0), (WAH_DEPTH, 0.8), (WAH_PEAK, 0.65), (CABINET, 2.0), (GAIN, 0.45)],
            &[comp(0.8, 0.96)],
        ),
        s(
            funky,
            "Muted to the last",
            &[(MODEL, FUNKY), (COIL, 1.0), (MUTE, 0.7), (HARD, 0.5), (KNOCK, 0.8), (CABINET, 3.0), (GAIN, 0.6)],
            &[drive(0.0, 0.5, 0.6), comp(1.0, 0.98)],
        ),
        s(
            funky,
            "Sixteenths, left and right",
            &[(MODEL, FUNKY), (COIL, 3.0), (DAMPER, 0.3), (CABINET, 6.0), (GAIN, 0.3), (TREBLE, 3.0)],
            &[comp(0.85, 0.95), pulse(0.0, 7.0, 0.95), echo(2.0, 10.0, 0.2, 0.2, 0.5)],
        ),
        s(
            funky,
            "Harpsichord of the seventies",
            &[
                (MODEL, FUNKY),
                (COIL, 1.0),
                (LAYER, FUNKY + 1.0),
                (LAYER_TUNE, 12.0),
                (LAYER_LEVEL, 0.8),
                (BLEND, 0.0),
                (TREBLE, 6.0),
                (BASS, -6.0),
            ],
            &[comp(0.8, 0.95), chorus(3.0, 0.5, 0.4, 0.5), space(1.0, 0.2, 1.2, 0.7)],
        ),
        s(
            funky,
            "Clav bass",
            &[
                (MODEL, FUNKY),
                (COIL, 0.0),
                (LAYER, FUNKY + 1.0),
                (LAYER_TUNE, -12.0),
                (LAYER_LEVEL, 1.0),
                (BASS, 8.0),
                (CABINET, 4.0),
                (GAIN, 0.5),
            ],
            &[comp(0.8, 0.9), eq(4.0, 3.0, 800.0, -3.0, 30.0)],
        ),
        // ---- dirty reeds ----
        s(
            reeds,
            "Reeds, amp about to give up",
            &[(MODEL, REED), (GAP, 0.4), (HARD, 0.5), (GAIN, 0.8), (CABINET, 3.0), (AMP_MIDDLE, 4.0), (MIC, 0.4)],
            &[],
        ),
        s(
            reeds,
            "Reeds and slow phaser",
            &[(MODEL, REED), (PHASE, 1.0), (PHASE_KIND, 2.0), (PHASE_SPEED, 0.14), (PHASE_BACK, 0.6), (GAIN, 0.3), (CABINET, 2.0)],
            &[echo(1.0, 5.0, 0.35, 0.2, 0.4)],
        ),
        s(
            reeds,
            "Valve reeds, trembling hard",
            &with(&shake(7.4, 0.95, 0.5), &[(MODEL, VALVE), (SHAKE_KIND, 1.0), (GAIN, 0.42), (CABINET, 2.0), (BASS, 2.0)]),
            &[space(0.0, 0.2, 0.8, 0.5)],
        ),
        s(
            reeds,
            "Plucked reeds, spy film",
            &[(MODEL, PADS), (HARD, 0.4), (GAIN, 0.36), (CABINET, 2.0), (BASS, 2.0), (TREBLE, 3.0)],
            &[sway(1.0, 6.0, 0.6), echo(1.0, 8.0, 0.35, 0.3, 0.35), space(3.0, 0.3, 2.4, 0.5)],
        ),
        // ---- pedals ----
        s(
            floor,
            "Notch that wanders",
            &[
                (MODEL, PADS),
                (WAH, 1.0),
                (WAH_KIND, 4.0),
                (WAH_SPEED, 1.6),
                (WAH_DEPTH, 1.0),
                (WAH_PEAK, 0.9),
                (DIRT, 1.0),
                (DIRT_KIND, 1.0),
                (DIRT_AMOUNT, 0.7),
                (GAIN, 0.5),
                (CABINET, 2.0),
            ],
            &[chorus(2.0, 0.3, 0.6, 0.5)],
        ),
        s(
            floor,
            "Slow wah, two bars of it",
            &[
                (MODEL, FELT),
                (WAH, 1.0),
                (WAH_KIND, 2.0),
                (WAH_SPEED, 0.25),
                (WAH_DEPTH, 0.8),
                (WAH_PEAK, 0.7),
                (GAIN, 0.5),
                (CABINET, 5.0),
            ],
            &[],
        ),
        s(
            floor,
            "Jet through the tines",
            &[
                (MODEL, LATE),
                (HARD, 0.3),
                (WAVE, 1.0),
                (WAVE_KIND, 2.0),
                (WAVE_SPEED, 0.12),
                (WAVE_DEPTH, 1.0),
                (WAVE_MIX, 1.0),
                (GAIN, 0.4),
            ],
            &[space(3.0, 0.2, 2.0, 0.7)],
        ),
        s(
            floor,
            "Organ impostor",
            &[
                (MODEL, FELT),
                (HARD, -0.6),
                (DECAY, 4.0),
                (BELL, 0.0),
                (KNOCK, 0.0),
                (TURN, 2.0),
                (GAIN, 0.6),
                (CABINET, 2.0),
                (HEIGHT, -0.3),
            ],
            &[comp(1.0, 0.8)],
        ),
        s(
            floor,
            "Everything on the floor",
            &with(
                &shake(4.2, 0.6, 0.6),
                &[
                    (MODEL, STAGE),
                    (DIRT, 1.0),
                    (DIRT_KIND, 1.0),
                    (DIRT_AMOUNT, 0.6),
                    (PHASE, 1.0),
                    (PHASE_SPEED, 0.6),
                    (WAVE, 1.0),
                    (WAVE_DEPTH, 0.6),
                    (CABINET, 5.0),
                ],
            ),
            &[echo(1.0, 8.0, 0.5, 0.3, 0.4)],
        ),
        // ---- layers ----
        s(
            two,
            "Tines and funky strings",
            &[(MODEL, STAGE), (LAYER, FUNKY + 1.0), (LAYER_LEVEL, 0.6), (COIL, 3.0), (GAIN, 0.3), (CABINET, 2.0)],
            &[comp(0.6, 0.8)],
        ),
        s(
            two,
            "Grand with a glass top",
            &[(MODEL, GRAND), (LAYER, GLASS + 1.0), (LAYER_TUNE, 12.0), (LAYER_LEVEL, 0.5), (CABINET, 6.0), (HARD, 0.2)],
            &[chorus(1.0, 0.5, 0.6, 0.5), space(3.0, 0.3, 3.0, 0.7)],
        ),
        s(
            two,
            "Fifths in the reeds",
            &[(MODEL, REED), (LAYER, STAGE + 1.0), (LAYER_TUNE, 7.0), (LAYER_LEVEL, 0.5), (HARD, -0.2), (CABINET, 3.0), (GAIN, 0.3)],
            &[phaser(0.3, 0.6, 0.3, 0.4)],
        ),
        s(
            two,
            "Rubber bars and toy rods",
            &[(MODEL, RUBBER), (LAYER, TOY + 1.0), (LAYER_TUNE, 12.0), (LAYER_LEVEL, 0.45), (HARD, 0.2), (CABINET, 6.0), (DECAY, 0.7)],
            &[pulse(0.0, 8.0, 0.8), space(1.0, 0.2, 1.4, 0.6)],
        ),
        // ---- film ----
        s(
            air,
            "Tines backwards",
            &[(HARD, -0.3), (DECAY, 3.0), (KNOCK, 0.0), (BELL, 1.4), (CABINET, 6.0)],
            &[lfo(4.0, 2.0), space(2.0, 0.45, 4.5, 0.5), chorus(1.0, 0.3, 0.7, 0.5)],
        )
        .moved(own, 0, 1, LEVEL, 0.28),
        s(
            air,
            "Snow without wind",
            &[(MODEL, GLASS), (HARD, -0.8), (BELL, 0.5), (DECAY, 2.6), (DAMPER, 6.0), (KNOCK, 0.0), (BLEND, 0.0)],
            &[sway(0.0, 0.3, 0.9), space(5.0, 0.55, 9.0, 0.7)],
        ),
        s(
            air,
            "Machine that remembers",
            &[(MODEL, UPRIGHT), (HARD, -0.5), (WEAR, 1.0), (DECAY, 1.6), (LIFT, 0.8), (CABINET, 7.0)],
            &[crush(0.35, 0.5), echo(1.0, 5.0, 0.7, 0.45, 0.25), space(5.0, 0.3, 5.0, 0.3)],
        ),
        s(
            air,
            "Bells across the water",
            &[
                (MODEL, BELLS),
                (HARD, -0.4),
                (DECAY, 0.7),
                (LAYER, GLASS + 1.0),
                (LAYER_TUNE, 7.0),
                (LAYER_LEVEL, 0.7),
                (BLEND, 0.0),
                (BASS, -8.0),
            ],
            &[phaser(0.2, 0.9, 0.6, 0.7), echo(2.0, 5.0, 0.7, 0.6, 0.6), space(4.0, 0.3, 5.0, 0.4)],
        ),
        s(
            air,
            "Choir of forks, breathing",
            &[
                (MODEL, CHOIR),
                (HARD, -0.7),
                (DECAY, 4.0),
                (DAMPER, 5.0),
                (KNOCK, 0.0),
                (CABINET, 0.0),
                (LAYER, CHOIR + 1.0),
                (LAYER_TUNE, 7.0),
            ],
            &[lfo(3.0, 1.0), sway(2.0, 0.2, 0.9), space(5.0, 0.4, 8.0, 0.4)],
        )
        .moved(own, 0, 1, LEVEL, -0.12),
    ]
}

/// Makes the sounds of [`more`] as loud as their neighbours, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("Slow jam", 4.5),
    ("Neo soul, square shake", 1.5),
    ("Bark on the loud notes", 0.5),
    ("Two in the morning, stereo chorus", -0.5),
    ("Phaser and warm amp", -1.0),
    ("Octaves, soft and wide", 2.5),
    ("Quiet storm", -1.0),
    ("Straight sine, long ring", -0.5),
    ("Dusty tines", 2.5),
    ("Cassette, batteries low", 6.0),
    ("Coffee and homework", 4.5),
    ("Cut from a record", 9.5),
    ("Reed piano on the kitchen table", 5.5),
    ("Sampler with eight bits", 2.0),
    ("Cold tines, dotted echo", 0.5),
    ("Glass bell, minor mood", 6.0),
    ("Bell plates, detuned", 2.0),
    ("Muted keys, big room", 8.5),
    ("Dark reeds, slow filter", 1.0),
    ("Distorted lullaby", 8.0),
    ("Low tines, sub under them", -3.5),
    ("Garage organ tines", 11.0),
    ("Deep chord, long echo", 8.0),
    ("Pumping tines", 14.5),
    ("Liquid drum and bass", -4.0),
    ("Sunset, open air", 1.5),
    ("Disco strings", 10.0),
    ("Wah turned over", 7.5),
    ("Muted to the last", 24.0),
    ("Sixteenths, left and right", 13.5),
    ("Harpsichord of the seventies", 11.0),
    ("Clav bass", 4.0),
    ("Reeds, amp about to give up", 7.0),
    ("Reeds and slow phaser", 7.0),
    ("Valve reeds, trembling hard", 5.0),
    ("Plucked reeds, spy film", 5.5),
    ("Notch that wanders", 4.0),
    ("Slow wah, two bars of it", 7.0),
    ("Jet through the tines", -1.0),
    ("Organ impostor", 13.5),
    ("Everything on the floor", 6.0),
    ("Tines and funky strings", 5.0),
    ("Grand with a glass top", 2.5),
    ("Fifths in the reeds", -2.5),
    ("Rubber bars and toy rods", 5.0),
    ("Tines backwards", -5.5),
    ("Snow without wind", 0.5),
    ("Machine that remembers", 2.5),
    ("Bells across the water", 1.0),
    ("Choir of forks, breathing", 4.0),
    ("Auto wah, an octave under it", 2.5),
];

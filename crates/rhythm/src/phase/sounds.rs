//! The built-in sounds of Phasewright.

use super::P::{self, *};
use super::{KINDS, TABLES};
use crate::curve;
use crate::time::length;
use wright_core::Preset;

const fn l(name: &str) -> f32 {
    length(name) as f32
}

/// One unit: machine, stages, place, depth, feedback, spread, mix.
struct U(&'static str, f32, f32, f32, f32, f32, f32);

fn unit(u: &U, at: usize) -> Vec<(P, f32)> {
    let all = [
        [A_ON, A_KIND, A_STAGES, A_PLACE, A_DEPTH, A_FEED, A_SPREAD, A_MIX],
        [B_ON, B_KIND, B_STAGES, B_PLACE, B_DEPTH, B_FEED, B_SPREAD, B_MIX],
    ][at];
    let kind = KINDS.iter().position(|k| *k == u.0).unwrap_or(0) as f32;
    all.into_iter().zip([1.0, kind, u.1, u.2, u.3, u.4, u.5, u.6]).collect()
}

fn s(bank: &str, name: &str, a: U, b: Option<U>, set: &[(P, f32)]) -> Preset {
    let mut all = unit(&a, 0);
    if let Some(b) = b {
        all.extend(unit(&b, 1));
    }
    all.extend_from_slice(set);
    Preset::new(bank, name).with(&all)
}

fn r(p: Preset, k: usize, name: &str) -> Preset {
    p.array(TABLES[k], curve::table(name))
}

pub fn all() -> Vec<Preset> {
    let ph = "Phasers";
    let fl = "Flangers";
    let ch = "Choruses";
    let end = "Endless";
    let two = "Two at once";
    let play = "Follows the playing";
    let beat = "In time";
    vec![
        s(ph, "Sunday afternoon", U("Warm phaser", 6.0, 0.5, 0.55, 0.35, 0.35, 0.5), None, &[(S1_HZ, 0.28), (A_HEAT, 0.3)]),
        s(ph, "Four stages, slow", U("Smooth phaser", 4.0, 0.48, 0.6, 0.0, 0.0, 0.5), None, &[(S1_HZ, 0.16)]),
        s(ph, "Four stages, fast", U("Warm phaser", 4.0, 0.52, 0.42, 0.3, 0.2, 0.5), None, &[(S1_HZ, 3.4), (A_HEAT, 0.4)]),
        s(ph, "Electric piano, late", U("Warm phaser", 10.0, 0.46, 0.38, 0.55, 0.6, 0.45), None, &[(S1_HZ, 0.42), (KEEP, 140.0)]),
        s(ph, "Rubber strings", U("Dirty phaser", 6.0, 0.55, 0.5, 0.7, 0.3, 0.5), None, &[(S1_HZ, 0.6), (A_HEAT, 0.7)]),
        s(ph, "Lamps in a box", U("Lamp phaser", 4.0, 0.56, 0.7, 0.1, 0.25, 0.5), None, &[(S1_HZ, 1.4), (PUSH, 0.25)]),
        s(ph, "Lamps, only the throb", U("Lamp phaser", 4.0, 0.58, 0.85, 0.0, 0.3, 1.0), None, &[(S1_HZ, 4.6), (PUSH, 0.2)]),
        s(ph, "Twelve notches for guitars", U("Wide phaser", 24.0, 0.5, 0.45, 0.25, 0.4, 0.5), None, &[(S1_HZ, 0.12)]),
        s(
            ph,
            "Resonant whistle",
            U("Smooth phaser", 8.0, 0.6, 0.6, 0.86, 0.2, 0.55),
            None,
            &[(S1_HZ, 0.09), (A_DARK, 0.45), (A_HEAT, 0.5)],
        ),
        s(ph, "Hollow", U("Smooth phaser", 12.0, 0.42, 0.25, -0.65, 0.5, 0.5), None, &[(S1_HZ, 0.2), (A_TURN, 1.0)]),
        s(ph, "Standing still", U("Warm phaser", 8.0, 0.57, 0.0, 0.6, 0.0, 0.5), None, &[(A_HEAT, 0.4)]),
        s(ph, "It says something", U("Vowel phaser", 4.0, 0.5, 1.0, 0.5, 0.0, 0.55), None, &[(S1_HZ, 0.35)]),
        s(ph, "Octaves breathe", U("Octave phaser", 10.0, 0.5, 0.3, 0.35, 0.25, 0.5), None, &[(S1_HZ, 0.13)]),
        s(ph, "A gap goes by", U("Crowded phaser", 20.0, 0.55, 0.55, 0.0, 0.3, 0.5), None, &[(S1_HZ, 0.1)]),
        s(ph, "Pushed around", U("Bending phaser", 8.0, 0.5, 0.45, 0.35, 0.25, 0.5), None, &[(S1_HZ, 0.3), (A_HEAT, 0.7)]),
        s(ph, "Four tired cells", U("Light cell phaser", 8.0, 0.52, 0.8, 0.35, 0.25, 0.5), None, &[(S1_HZ, 1.9)]),
        s(ph, "Layers without the dry", U("Layered phaser", 10.0, 0.52, 0.55, 0.2, 0.4, 1.0), None, &[(S1_HZ, 0.19)]),
        s(fl, "Two tape machines", U("Tape flanger", 4.0, 0.42, 0.95, 0.0, 0.0, 0.5), None, &[(S1_HZ, 0.11), (A_TURN, 1.0)]),
        r(
            s(fl, "Thumb on the reel", U("Tape flanger", 4.0, 0.3, 0.9, 0.0, 0.12, 0.5), None, &[(S1_HZ, 0.07), (S1_WANDER, 0.6)]),
            0,
            "Tilted",
        ),
        s(fl, "Jet over the roof", U("Clean flanger", 4.0, 0.52, 0.85, 0.72, 0.3, 0.5), None, &[(S1_HZ, 0.08), (A_DARK, 0.25)]),
        s(fl, "Bucket flanger, strong", U("Bucket flanger", 4.0, 0.5, 0.75, 0.62, 0.45, 0.5), None, &[(S1_HZ, 0.24), (A_HEAT, 0.5)]),
        s(fl, "Metal tube", U("Clean flanger", 4.0, 0.62, 0.12, 0.88, 0.2, 0.5), None, &[(S1_HZ, 0.3), (A_HEAT, 0.3)]),
        s(fl, "Tube, turned round", U("Clean flanger", 4.0, 0.55, 0.35, -0.8, 0.5, 0.5), None, &[(S1_HZ, 0.17), (A_TURN, 1.0)]),
        s(fl, "Soft shimmer", U("Bucket flanger", 4.0, 0.45, 0.4, 0.15, 0.8, 0.35), None, &[(S1_HZ, 0.5), (KEEP, 200.0)]),
        s(
            fl,
            "Drum room in a can",
            U("Bucket flanger", 4.0, 0.34, 0.5, 0.5, 0.6, 0.4),
            None,
            &[(S1_HZ, 0.33), (KEEP, 180.0), (A_DARK, 0.5)],
        ),
        s(fl, "Trains pass each other", U("Crossing flanger", 4.0, 0.46, 0.55, 0.3, 0.8, 0.55), None, &[(S1_HZ, 0.14)]),
        s(fl, "Gong under the roof", U("Metal flanger", 16.0, 0.36, 0.25, 0.8, 0.3, 0.45), None, &[(S1_HZ, 0.09), (A_DARK, 0.25)]),
        s(ch, "Synth with one switch", U("Bucket chorus", 4.0, 0.62, 0.42, 0.0, 1.0, 0.5), None, &[(S1_HZ, 0.5)]),
        s(ch, "Synth with both switches", U("Bucket chorus", 4.0, 0.72, 0.22, 0.0, 1.0, 0.5), None, &[(S1_HZ, 8.2)]),
        r(s(ch, "Wider, nothing moves", U("Two-sided chorus", 4.0, 0.48, 0.24, 0.0, 1.0, 0.42), None, &[(S1_HZ, 0.35)]), 0, "Triangle"),
        s(ch, "Clean guitar, three voices", U("Three voices", 4.0, 0.5, 0.34, 0.0, 0.8, 0.5), None, &[(S1_HZ, 0.62), (KEEP, 120.0)]),
        s(ch, "Strings from a box", U("Ensemble", 4.0, 0.64, 0.5, 0.0, 1.0, 0.5), None, &[(S1_HZ, 0.6), (A_DARK, 0.1)]),
        s(ch, "Six players", U("Cloud", 4.0, 0.3, 0.5, 0.0, 1.0, 0.55), None, &[(S1_HZ, 0.7)]),
        s(ch, "Six players, tired", U("Cloud", 4.0, 0.15, 0.95, 0.15, 1.0, 0.65), None, &[(S1_HZ, 1.3)]),
        s(ch, "Bass, only the top moves", U("Bucket chorus", 4.0, 0.55, 0.4, 0.0, 0.9, 0.45), None, &[(S1_HZ, 0.7), (KEEP, 320.0)]),
        s(ch, "Slow vibrato", U("Vibrato", 4.0, 0.55, 0.18, 0.0, 0.0, 1.0), None, &[(S1_HZ, 4.8)]),
        r(
            s(ch, "Worn cassette", U("Vibrato", 4.0, 0.5, 0.35, 0.0, 0.1, 1.0), None, &[(S1_HZ, 0.9), (S1_WANDER, 0.8), (PUSH, 0.45)]),
            0,
            "Tilted",
        ),
        s(ch, "Always a little apart", U("Endless chorus", 4.0, 0.6, 0.4, 0.0, 0.9, 0.5), None, &[(S1_HZ, 0.4)]),
        s(ch, "Speaker turns slowly", U("Turning speaker", 4.0, 0.48, 0.65, 0.0, 0.6, 0.6), None, &[(S1_HZ, 0.8), (PUSH, 0.2)]),
        s(ch, "Speaker turns fast", U("Turning speaker", 4.0, 0.48, 0.75, 0.0, 0.6, 0.7), None, &[(S1_HZ, 6.7), (PUSH, 0.3)]),
        r(s(ch, "Organ, third tap", U("Scanner vibrato", 4.0, 0.55, 0.9, 0.0, 0.0, 0.35), None, &[(S1_HZ, 6.9)]), 0, "Triangle"),
        s(ch, "Sung twice", U("Double", 4.0, 0.5, 0.35, 0.0, 0.9, 0.45), None, &[(S1_HZ, 0.4)]),
        s(end, "Stairs without a top", U("Stairs phaser", 12.0, 0.5, 0.5, 0.3, 0.25, 0.5), None, &[(S1_HZ, 0.16)]),
        s(end, "Climbs for ever", U("Endless phaser", 8.0, 0.5, 0.0, 0.3, 0.3, 0.5), None, &[(S1_HZ, 0.18)]),
        s(end, "Falls for ever", U("Endless phaser", 8.0, 0.52, 0.0, 0.45, 0.5, 0.5), None, &[(S1_HZ, 0.14), (A_TURN, 1.0)]),
        s(end, "Barber on the corner", U("Endless flanger", 4.0, 0.45, 0.0, 0.5, 0.5, 0.5), None, &[(S1_HZ, 0.24)]),
        s(end, "Sinking ship", U("Endless flanger", 4.0, 0.3, 0.0, 0.7, 0.8, 0.5), None, &[(S1_HZ, 0.1), (A_TURN, 1.0), (A_DARK, 0.4)]),
        s(
            end,
            "Up here, down there",
            U("Endless phaser", 6.0, 0.55, 0.0, 0.3, 0.0, 0.5),
            Some(U("Endless phaser", 6.0, 0.45, 0.0, 0.3, 0.0, 0.5)),
            &[(S1_HZ, 0.2), (S2_HZ, 0.2), (B_TURN, 1.0), (ROUTE, 2.0)],
        ),
        s(
            two,
            "Two six-stage phasers",
            U("Warm phaser", 6.0, 0.5, 0.6, 0.45, 0.0, 0.5),
            Some(U("Warm phaser", 6.0, 0.5, 0.6, 0.45, 0.0, 0.5)),
            &[(S1_HZ, 0.22), (B_FROM, 3.0), (ROUTE, 2.0)],
        ),
        s(
            two,
            "Two phasers in a row",
            U("Smooth phaser", 6.0, 0.45, 0.5, 0.4, 0.2, 0.5),
            Some(U("Warm phaser", 6.0, 0.58, 0.5, 0.4, 0.2, 0.5)),
            &[(S1_HZ, 0.18), (S2_HZ, 0.27)],
        ),
        s(
            two,
            "Phaser into chorus",
            U("Warm phaser", 4.0, 0.52, 0.5, 0.2, 0.3, 0.45),
            Some(U("Bucket chorus", 4.0, 0.6, 0.35, 0.0, 1.0, 0.45)),
            &[(S1_HZ, 0.2), (S2_HZ, 0.6)],
        ),
        s(
            two,
            "Lamps and strings",
            U("Lamp phaser", 4.0, 0.55, 0.6, 0.0, 0.0, 0.5),
            Some(U("Ensemble", 4.0, 0.6, 0.45, 0.0, 1.0, 0.4)),
            &[(S1_HZ, 1.1), (S2_HZ, 0.55)],
        ),
        s(
            two,
            "Middle firm, sides swim",
            U("Smooth phaser", 4.0, 0.5, 0.0, 0.0, 0.0, 0.0),
            Some(U("Cloud", 4.0, 0.35, 0.6, 0.0, 1.0, 0.7)),
            &[(ROUTE, 3.0), (S2_HZ, 0.5)],
        ),
        r(
            s(
                two,
                "Flanger under water",
                U("Bucket flanger", 4.0, 0.3, 0.6, 0.4, 0.4, 0.55),
                Some(U("Vibrato", 4.0, 0.4, 0.3, 0.0, 0.3, 1.0)),
                &[(S1_HZ, 0.13), (S2_HZ, 0.8), (S2_WANDER, 0.6), (A_DARK, 0.7)],
            ),
            1,
            "Sine",
        ),
        s(
            play,
            "Strokes open it",
            U("Warm phaser", 6.0, 0.3, 0.0, 0.6, 0.0, 0.5),
            None,
            &[(A_ENV, 0.6), (F_SENSE, -40.0), (F_DOWN, 0.2), (A_HEAT, 0.4)],
        ),
        s(
            play,
            "Funk, upside down",
            U("Dirty phaser", 6.0, 0.8, 0.0, 0.75, 0.0, 0.5),
            None,
            &[(A_ENV, -0.6), (F_SENSE, -42.0), (F_DOWN, 0.14), (A_HEAT, 0.5)],
        ),
        s(
            play,
            "Louder is faster",
            U("Lamp phaser", 4.0, 0.55, 0.6, 0.0, 0.3, 0.5),
            None,
            &[(S1_HZ, 0.8), (F_SPEED, 0.85), (F_UP, 0.2), (F_DOWN, 1.2)],
        ),
        r(
            s(
                play,
                "Each stroke, one jet",
                U("Clean flanger", 4.0, 0.45, 0.8, 0.6, 0.2, 0.5),
                None,
                &[(S1_BY, 2.0), (S1_LEN, l("1/2")), (SENSE, -30.0)],
            ),
            0,
            "Fall",
        ),
        r(
            s(play, "Keys start the sweep", U("Smooth phaser", 8.0, 0.5, 0.8, 0.6, 0.1, 0.5), None, &[(S1_BY, 1.0), (S1_LEN, l("1 bar"))]),
            0,
            "Rise",
        ),
        s(
            play,
            "Strokes make it speak",
            U("Vowel phaser", 4.0, 0.5, 1.0, 0.6, 0.0, 0.55),
            None,
            &[(S1_BY, 2.0), (S1_LEN, l("1/4")), (SENSE, -30.0)],
        ),
        s(beat, "One round in two bars", U("Warm phaser", 8.0, 0.5, 0.65, 0.5, 0.3, 0.5), None, &[(S1_LEN, l("2 bars"))]),
        r(
            s(beat, "Steps in sixteenths", U("Smooth phaser", 8.0, 0.52, 0.7, 0.65, 0.0, 0.5), None, &[(S1_LEN, l("1/2"))]),
            0,
            "Eight stairs up",
        ),
        r(
            s(beat, "Dice for robots", U("Smooth phaser", 6.0, 0.5, 0.8, 0.8, 0.0, 0.55), None, &[(S1_LEN, l("1/8")), (S1_WANDER, 1.0)]),
            0,
            "Second half",
        ),
        r(s(beat, "Pluck, pluck", U("Clean flanger", 4.0, 0.5, 0.7, 0.75, 0.0, 0.5), None, &[(S1_LEN, l("1/4"))]), 0, "One pluck"),
        s(beat, "Climbs once a bar", U("Endless phaser", 10.0, 0.5, 0.0, 0.55, 0.25, 0.5), None, &[(S1_LEN, l("1 bar"))]),
        r(
            s(beat, "Eight bars up", U("Tape flanger", 4.0, 0.25, 0.92, 0.0, 0.0, 0.5), None, &[(S1_LEN, l("8 bars")), (A_TURN, 1.0)]),
            0,
            "Rise",
        ),
        r(
            s(
                beat,
                "Two rhythms at once",
                U("Warm phaser", 6.0, 0.55, 0.5, 0.5, 0.0, 0.5),
                Some(U("Bucket flanger", 4.0, 0.5, 0.5, 0.5, 0.0, 0.45)),
                &[(S1_LEN, l("1/4 dot")), (S2_LEN, l("1 bar")), (ROUTE, 1.0)],
            ),
            0,
            "Fall",
        ),
        // Phasers.
        s(ph, "Neo-soul keys", U("Lamp phaser", 6.0, 0.5, 0.6, 0.25, 0.7, 0.42), None, &[(S1_HZ, 0.7), (KEEP, 180.0), (A_DARK, 0.25)]),
        s(ph, "Trap flute, slow smoke", U("Smooth phaser", 8.0, 0.62, 0.45, 0.45, 0.8, 0.5), None, &[(S1_HZ, 0.06), (A_DARK, 0.3)]),
        s(
            ph,
            "Funk guitar, up on toes",
            U("Dirty phaser", 4.0, 0.64, 0.5, 0.45, 0.1, 0.5),
            None,
            &[(S1_HZ, 2.2), (A_HEAT, 0.5), (KEEP, 200.0)],
        ),
        s(
            ph,
            "Detuned bass, deep holes",
            U("Smooth phaser", 14.0, 0.34, 0.5, 0.55, 0.6, 0.5),
            None,
            &[(S1_HZ, 0.22), (KEEP, 90.0), (A_HEAT, 0.4)],
        ),
        s(ph, "Glass overtones", U("Overtone phaser", 16.0, 0.66, 0.35, 0.6, 0.5, 0.5), None, &[(S1_HZ, 0.15)]),
        s(ph, "The treble flickers", U("Odd phaser", 5.0, 0.7, 0.6, 0.3, 0.4, 0.5), None, &[(S1_HZ, 5.5)]),
        s(ph, "Ring inside the loop", U("Inner loop phaser", 12.0, 0.5, 0.5, 0.88, 0.2, 0.42), None, &[(S1_HZ, 0.11), (A_DARK, 0.35)]),
        // Flangers.
        s(fl, "Drum fill through a tube", U("Clean flanger", 4.0, 0.45, 0.8, 0.8, 0.2, 0.5), None, &[(S1_HZ, 0.35), (KEEP, 120.0)]),
        s(fl, "Pad in a wind tunnel", U("Crossing flanger", 4.0, 0.4, 0.8, 0.55, 0.9, 0.5), None, &[(S1_HZ, 0.08), (A_DARK, 0.3)]),
        s(fl, "Bucket on a rope", U("Bucket flanger", 4.0, 0.6, 0.9, 0.7, 0.3, 0.5), None, &[(S1_HZ, 0.9), (A_HEAT, 0.6), (A_DARK, 0.3)]),
        s(fl, "Snare off a tin roof", U("Metal flanger", 4.0, 0.72, 0.2, 0.75, 0.4, 0.38), None, &[(S1_HZ, 0.5), (KEEP, 250.0)]),
        s(fl, "Hollow pipe, one length", U("Clean flanger", 4.0, 0.3, 0.0, -0.85, 0.15, 0.45), None, &[(A_DARK, 0.2)]),
        // Choruses.
        s(ch, "R&B guitar, silky", U("Two-sided chorus", 4.0, 0.5, 0.4, 0.0, 1.0, 0.45), None, &[(S1_HZ, 0.45), (KEEP, 150.0)]),
        s(ch, "Voice stands twice", U("Double", 4.0, 0.45, 0.35, 0.0, 1.0, 0.4), None, &[(KEEP, 160.0), (S1_HZ, 0.3)]),
        s(ch, "Bass, wide only on top", U("Ensemble", 4.0, 0.35, 0.45, 0.0, 1.0, 0.6), None, &[(S1_HZ, 0.4), (KEEP, 300.0), (PUSH, 0.3)]),
        s(
            ch,
            "Synths from the eighties",
            U("Ensemble", 4.0, 0.55, 0.65, 0.0, 1.0, 0.55),
            None,
            &[(S1_HZ, 0.55), (A_HEAT, 0.25), (A_DARK, 0.15)],
        ),
        s(
            ch,
            "Tape seasick, no dry",
            U("Vibrato", 4.0, 0.6, 0.85, 0.0, 0.15, 1.0),
            None,
            &[(S1_HZ, 0.55), (S1_WANDER, 0.7), (A_DARK, 0.4)],
        ),
        s(
            ch,
            "Twelve strings out of six",
            U("Three voices", 4.0, 0.3, 0.3, 0.2, 0.8, 0.5),
            None,
            &[(S1_HZ, 1.1), (KEEP, 250.0), (A_DARK, 0.0)],
        ),
        s(ch, "Swarm above the pad", U("Cloud", 4.0, 0.7, 0.9, 0.25, 1.0, 0.7), None, &[(S1_HZ, 0.9), (KEEP, 200.0)]),
        // Endless.
        s(end, "Falls through every floor", U("Endless phaser", 12.0, 0.5, 0.8, 0.5, 0.3, 0.55), None, &[(F_SPEED, -0.35)]),
        s(end, "Riser without a top", U("Endless flanger", 4.0, 0.5, 0.9, 0.7, 0.5, 0.5), None, &[(F_SPEED, 0.45)]),
        s(end, "Stairs, wide and slow", U("Stairs phaser", 14.0, 0.45, 0.8, 0.4, 0.9, 0.5), None, &[(F_SPEED, 0.12), (KEEP, 100.0)]),
        // Two at once.
        s(
            two,
            "Chorus into a dark phaser",
            U("Two-sided chorus", 4.0, 0.5, 0.5, 0.0, 1.0, 0.5),
            Some(U("Warm phaser", 6.0, 0.4, 0.4, 0.5, 0.2, 0.5)),
            &[(S1_HZ, 0.5), (S2_HZ, 0.13), (B_DARK, 0.5), (B_FROM, 1.0)],
        ),
        s(
            two,
            "Phaser left, flanger right",
            U("Smooth phaser", 8.0, 0.52, 0.5, 0.5, 0.0, 0.5),
            Some(U("Tape flanger", 4.0, 0.45, 0.7, 0.3, 0.0, 0.5)),
            &[(S1_HZ, 0.2), (S2_HZ, 0.31), (ROUTE, 2.0), (B_FROM, 1.0)],
        ),
        // Follows the playing.
        s(
            play,
            "Bass opens its mouth",
            U("Vowel phaser", 6.0, 0.35, 0.1, 0.65, 0.0, 0.55),
            None,
            &[(A_ENV, 0.8), (F_SENSE, -46.0), (S1_HZ, 0.1), (KEEP, 80.0)],
        ),
        s(
            play,
            "Loud ones sink",
            U("Warm phaser", 10.0, 0.7, 0.05, 0.6, 0.4, 0.5),
            None,
            &[(A_ENV, -0.75), (F_SENSE, -46.0), (A_HEAT, 0.5)],
        ),
        r(
            s(
                play,
                "Every stroke starts a sweep",
                U("Clean flanger", 4.0, 0.4, 0.8, 0.65, 0.2, 0.5),
                None,
                &[(S1_BY, 2.0), (S1_LEN, l("1/4")), (KEEP, 100.0)],
            ),
            0,
            "Fall",
        ),
        // In time.
        r(
            s(beat, "Slow sweep, eight bars", U("Wide phaser", 16.0, 0.45, 0.9, 0.5, 0.35, 0.5), None, &[(S1_LEN, l("8 bars"))]),
            0,
            "Triangle",
        ),
        r(
            s(beat, "Phaser in sixteen steps", U("Smooth phaser", 6.0, 0.5, 0.8, 0.75, 0.0, 0.55), None, &[(S1_LEN, l("1 bar"))]),
            0,
            "Sixteen stairs up",
        ),
        r(
            s(
                beat,
                "Flanger pumps in quarters",
                U("Bucket flanger", 4.0, 0.55, 0.8, 0.6, 0.6, 0.5),
                None,
                &[(S1_LEN, l("1/4")), (KEEP, 130.0)],
            ),
            0,
            "One pluck",
        ),
        r(
            s(beat, "Triplet shimmer", U("Octave phaser", 8.0, 0.66, 0.4, 0.5, 0.9, 0.5), None, &[(S1_LEN, l("1/8 T")), (KEEP, 300.0)]),
            0,
            "Sine",
        ),
        r(
            s(
                beat,
                "Chorus nods with the half",
                U("Bucket chorus", 4.0, 0.65, 0.95, 0.35, 0.8, 0.55),
                None,
                &[(S1_LEN, l("1/2")), (KEEP, 120.0)],
            ),
            0,
            "Humps",
        ),
    ]
}

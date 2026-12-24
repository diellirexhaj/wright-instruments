//! The built-in sounds of Satwright.

use super::styles::{NAMES, OWN};
use super::{
    BANDS, CURVES, DEFS,
    P::{self, *},
    POINTS, PULSES, STEPS, bodies, first_curves, of,
};
use wright_core::Preset;
use wright_core::common::C;

fn style(name: &str) -> f32 {
    NAMES.iter().position(|n| *n == name).unwrap_or(0) as f32
}

fn body(name: &str) -> f32 {
    bodies::NAMES.iter().position(|n| *n == name).unwrap_or(0) as f32
}

/// One band for everything.
fn one(bank: &str, name: &str, kind: &str, drive: f32, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(&[(STYLE1, style(kind)), (DRIVE1, drive)]).with(set)
}

type Pot<'a> = (&'a str, f32, &'a [(P, f32)]);

/// Several bands between these borders; the values of each are named after band 1.
fn many(bank: &str, name: &str, cuts: &[f32], pots: &[Pot], set: &[(P, f32)]) -> Preset {
    let mut v: Vec<(usize, f32)> = vec![(COUNT as usize, pots.len() as f32)];
    v.extend(cuts.iter().enumerate().map(|(k, f)| (CUT1 as usize + k, *f)));
    for (k, (kind, drive, more)) in pots.iter().enumerate() {
        v.push((of(STYLE1, k), style(kind)));
        v.push((of(DRIVE1, k), *drive));
        v.extend(more.iter().map(|(p, x)| (of(*p, k), *x)));
    }
    Preset::new(bank, name).with(&v).with(set)
}

/// A rhythm written as one digit for each step, 0 to 9 for 0 to full.
fn beat(p: Preset, steps: &str) -> Preset {
    p.array(PULSES, steps.bytes().chain(std::iter::repeat(b'0')).take(STEPS).map(|c| (c - b'0') as f32 / 9.0).collect())
}

fn own(p: Preset, f: impl Fn(f32) -> f32) -> Preset {
    let mut table = first_curves();
    for k in 0..BANDS {
        for i in 0..POINTS {
            table[k * POINTS + i] = f(i as f32 / (POINTS - 1) as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
        }
    }
    p.with(&[(STYLE1, OWN as f32)]).array(CURVES, table)
}

/// Corrections in dB that bring the sounds to the same loudness, measured with the bench.
const LEVELS: &[(&str, f32)] = &[("Tin can on a string", 5.0), ("Battery toy", 4.5), ("Sheet of steel, struck", 4.5)];

pub fn all() -> Vec<Preset> {
    crate::kit::even_out(plain(), OUT as usize, LEVELS)
}

fn plain() -> Vec<Preset> {
    let n = DEFS.len();
    let warm = "Warmth";
    let drums = "Drums";
    let bass = "Bass";
    let voice = "Voices";
    let keys = "Keys and synths";
    let guitar = "Guitars";
    let bus = "Mix and groups";
    let move_ = "In motion";
    let wreck = "Beyond repair";
    let things = "Through things";
    let mut all = vec![
        one(warm, "First glow", "Warm tube", 7.0, &[]),
        one(warm, "Valves that know you", "Hot tube", 6.0, &[(MIX1, 0.6), (TONE1, -0.05)]),
        one(warm, "Through the iron", "Input iron", 12.0, &[]),
        one(warm, "Fifteen inches a second", "Full tape", 5.0, &[]),
        one(warm, "Round the corners", "Soft corner", 10.0, &[(DYN1, 0.15)]),
        one(warm, "Old radio valves", "Tube in class B", 8.0, &[(TONE1, -0.10), (MIX1, 0.75)]),
        many(
            warm,
            "Honey below, air above",
            &[220.0, 4000.0],
            &[("Output iron", 9.0, &[]), ("Warm tube", 7.0, &[]), ("Clean tube", 3.0, &[(LEVEL1, 1.5)])],
            &[],
        ),
        one(warm, "Cassette in the sun", "Cassette", 3.0, &[]),
        many(
            drums,
            "Room of sweat",
            &[120.0, 2500.0],
            &[("Output iron", 10.0, &[(DYN1, 0.2)]), ("Pushed channel", 15.0, &[(DYN1, 0.55)]), ("Full tape", 6.0, &[])],
            &[(MIX, 0.42)],
        ),
        many(
            drums,
            "Kick out, snare in",
            &[95.0, 700.0, 5000.0],
            &[
                ("Old iron", 11.0, &[(LEVEL1, 1.0)]),
                ("Soft diodes", 8.0, &[(DYN1, -0.2)]),
                ("Hard diodes", 14.0, &[(MIX1, 0.6)]),
                ("Fresh tape", 4.0, &[]),
            ],
            &[],
        ),
        one(drums, "Smashed in parallel", "Pushed channel", 26.0, &[(OUT, -2.5), (DYN1, 0.9), (MIX, 0.30)]),
        one(drums, "Break from a worn record", "Cassette", 9.0, &[(DYN1, 0.35), (F1_KIND, 4.0), (F1_FREQ, 45.0)]),
        many(
            drums,
            "Snap only",
            &[1800.0],
            &[("Clean tube", 0.0, &[(ON1, 0.0)]), ("Distortion", 10.0, &[(DYN1, -0.45), (MIX1, 0.55)])],
            &[],
        ),
        one(drums, "Twelve bits of rhythm", "Slow clock", 6.0, &[(MIX1, 0.8)]),
        one(drums, "Trash lid", "Torn speaker", 14.0, &[(OUT, -3.0), (BACK1, 0.35), (PITCH1, 420.0), (MIX, 0.35)]),
        many(
            bass,
            "Teeth on the low end",
            &[160.0, 1200.0],
            &[("Output iron", 8.0, &[]), ("Bass amplifier", 18.0, &[(DYN1, 0.35)]), ("Overdrive", 12.0, &[(LEVEL1, -3.0), (MIX1, 0.7)])],
            &[],
        ),
        one(bass, "Eight ten inches", "Bass amplifier", 14.0, &[(OUT, -5.0), (BODY, body("Bass cabinet")), (BODY_MIX, 0.8)]),
        many(bass, "Sub stays clean", &[90.0], &[("Clean tube", 0.0, &[(ON1, 0.0)]), ("Round fuzz", 14.0, &[(MIX1, 0.7)])], &[]),
        one(bass, "Growl", "Torn fuzz", 10.0, &[(DYN1, 0.4), (TONE1, -0.25), (MIX1, 0.6)]),
        one(bass, "Heard on a telephone too", "Half wave", 12.0, &[(MIX, 0.36), (F1_KIND, 4.0), (F1_FREQ, 80.0)]),
        one(voice, "Close and warm", "Clean tube", 12.0, &[(DYN1, 0.35), (TONE1, 0.05)]),
        many(
            voice,
            "Air without hiss",
            &[300.0, 5000.0],
            &[("Warm tube", 3.0, &[]), ("Warm tube", 6.0, &[(DYN1, 0.2)]), ("Fresh tape", 14.0, &[(MIX1, 0.5), (LEVEL1, 2.0)])],
            &[],
        ),
        one(voice, "Angry", "Small combo", 9.0, &[(DYN1, 0.6), (MIX1, 0.75)]),
        one(voice, "From the police car", "Hard diodes", 18.0, &[(OUT, -1.5), (DYN1, 0.5), (BODY, body("Megaphone"))]),
        one(voice, "Hotline", "Germanium", 8.0, &[(BODY, body("Telephone"))]),
        many(
            voice,
            "Whisper made of dust",
            &[1500.0],
            &[("Soft corner", 4.0, &[]), ("Coarse steps", 10.0, &[(MIX1, 0.35), (DYN1, 0.4)])],
            &[],
        ),
        one(keys, "Electric piano, turned up", "Hot tube", 11.0, &[(BIAS1, 0.18), (TONE1, -0.08)]),
        one(keys, "Folded brass", "Sine fold", 9.0, &[(MIX1, 0.6)]),
        many(keys, "Wide pad, hot sides", &[400.0], &[("Warm tube", 4.0, &[(SIDE1, 1.0)]), ("Soft diodes", 16.0, &[(SIDE1, 2.0)])], &[]),
        one(keys, "Glass that hums", "Ring of diodes", 8.0, &[(BACK1, 0.45), (PITCH1, 880.0), (MIX1, 0.55)]),
        one(keys, "Eighties chip", "Coarse steps", 4.0, &[(MIX1, 0.7), (TONE1, -0.12)]),
        one(keys, "Ripples on the pond", "Ripples", 7.0, &[(MIX1, 0.6)]),
        one(
            keys,
            "Lead that sings",
            "Lead stack",
            2.0,
            &[(BACK1, 0.35), (PITCH1, 440.0), (BODY, body("Two speakers, open back")), (OUT, -6.0)],
        ),
        one(guitar, "Edge of breaking", "Small combo", 5.0, &[(OUT, -5.0), (BODY, body("One small speaker"))]),
        one(guitar, "Clean with a bite", "Large combo", 6.0, &[(OUT, -2.0), (BODY, body("Two speakers, open back"))]),
        one(guitar, "Wall of eight", "Loud stack", 8.0, &[(OUT, -5.0), (BODY, body("Four speakers, closed box"))]),
        one(
            guitar,
            "Solo over the wall",
            "Lead stack",
            8.0,
            &[(OUT, -5.5), (DYN1, 0.3), (BODY, body("Four speakers, closed box")), (BODY_SIZE, 0.92)],
        ),
        one(
            guitar,
            "Fuzz in a velvet coat",
            "Round fuzz",
            12.0,
            &[(TONE1, -0.2), (BODY, body("Two speakers, open back")), (BODY_SIZE, 1.15)],
        ),
        one(guitar, "Octave above the smoke", "Octave fuzz", 10.0, &[(BODY, body("One small speaker")), (MIX1, 0.85)]),
        many(
            guitar,
            "Tight low, wild high",
            &[250.0, 1600.0],
            &[("Hard diodes", 8.0, &[(DYN1, 0.3)]), ("Loud stack", 10.0, &[]), ("Overdrive", 14.0, &[(LEVEL1, -2.0)])],
            &[(OUT, -2.0), (BODY, body("Four speakers, closed box"))],
        ),
        one(bus, "Desk for a day", "Mixing desk", 9.0, &[]),
        many(
            bus,
            "Glue made of iron",
            &[140.0, 900.0, 6000.0],
            &[
                ("Output iron", 5.0, &[(DYN1, 0.15)]),
                ("Input iron", 6.0, &[(DYN1, 0.15)]),
                ("Mixing desk", 6.0, &[(DYN1, 0.1)]),
                ("Fresh tape", 5.0, &[]),
            ],
            &[(MIX, 0.8)],
        ),
        many(
            bus,
            "Middle warm, sides bright",
            &[250.0],
            &[("Input iron", 6.0, &[(SIDE1, 1.0)]), ("Fresh tape", 9.0, &[(SIDE1, 2.0), (TONE1, 0.12)])],
            &[],
        ),
        many(
            bus,
            "Loud but polite",
            &[100.0, 500.0, 2500.0, 8000.0],
            &[
                ("Soft corner", 7.0, &[(DYN1, 0.25)]),
                ("Soft corner", 6.0, &[(DYN1, 0.25)]),
                ("Clean tube", 8.0, &[(DYN1, 0.2)]),
                ("Clean tube", 6.0, &[(DYN1, 0.2)]),
                ("Fresh tape", 6.0, &[]),
            ],
            &[],
        ),
        one(bus, "Last machine in the chain", "Fresh tape", 8.0, &[(DYN1, 0.1)]),
        many(
            bus,
            "Six ovens",
            &[90.0, 260.0, 800.0, 2600.0, 7500.0],
            &[
                ("Old iron", 5.0, &[]),
                ("Warm tube", 7.0, &[]),
                ("Hot tube", 5.0, &[(MIX1, 0.7)]),
                ("Germanium", 5.0, &[(MIX1, 0.5)]),
                ("Full tape", 6.0, &[]),
                ("Clean tube", 9.0, &[(LEVEL1, 1.0)]),
            ],
            &[],
        ),
        beat(
            one(move_, "Heat on the offbeat", "Distortion", 2.0, &[(OUT, -3.0), (PULSE, 0.8), (PULSE_SYNC, 7.0), (PULSE_GLIDE, 0.3)]),
            "0909090909090909",
        ),
        beat(
            one(move_, "Hammer in three", "Straight fold", 2.0, &[(PULSE, 0.7), (PULSE_SYNC, 10.0), (PULSE_GLIDE, 0.1), (MIX1, 0.75)]),
            "9003009030050070",
        ),
        one(move_, "Breathing coals", "Hot tube", 14.0, &[(OUT, -2.5), (TONE1, -0.1)])
            .fx(n, &[(C::LFO1_RATE, 0.25)])
            .moved(n, 0, 1, DRIVE1, 0.25),
        one(move_, "Pitch of the furnace", "Pushed channel", 12.0, &[(BACK1, 0.7), (PITCH1, 300.0), (MIX1, 0.6)])
            .fx(n, &[(C::LFO1_RATE, 0.13)])
            .moved(n, 0, 1, PITCH1, 0.3),
        one(move_, "Opens when you shout", "Round fuzz", 10.0, &[(OUT, -3.0), (F2_KIND, 5.0), (F2_FREQ, 500.0), (F2_Q, 2.2)])
            .moved(n, 0, 8, F2_FREQ, 0.55),
        beat(
            many(
                move_,
                "Two pots, one clock",
                &[600.0],
                &[("Old iron", 4.0, &[]), ("Runs over", 1.0, &[(MIX1, 0.6)])],
                &[(PULSE, 0.5), (PULSE_SYNC, 10.0), (PULSE_GLIDE, 0.6)],
            ),
            "0123456789753100",
        ),
        one(things, "Tin can on a string", "Hard diodes", 8.0, &[(BODY, body("Tin can"))]),
        one(things, "Car in the parking lot", "Output iron", 16.0, &[(OUT, -5.0), (BODY, body("Car door"))]),
        one(things, "Down the drain", "Warm tube", 12.0, &[(BODY, body("Drain pipe")), (BODY_MIX, 0.75)]),
        one(things, "Battery toy", "Dying battery", 8.0, &[(BODY, body("Toy with a battery"))]),
        one(things, "Sheet of steel, struck", "Ring of diodes", 6.0, &[(BODY, body("Sheet of steel")), (BODY_MIX, 0.6)]),
        one(things, "The neighbours have a party", "Full tape", 6.0, &[(BODY, body("Wardrobe with coats")), (OUT, -8.0)]),
        one(wreck, "Loose jack", "Loose contact", 12.0, &[]),
        one(wreck, "Speaker with a hole", "Torn speaker", 16.0, &[(OUT, -3.0), (BODY, body("Kitchen radio"))]),
        one(wreck, "Rust belt", "Rust", 16.0, &[(MIX1, 0.85)]),
        one(wreck, "The number was too large", "Runs over", 6.0, &[(MIX1, 0.7), (TONE1, -0.15)]),
        one(wreck, "Wrong plug", "Crossed wires", 8.0, &[(TONE1, -0.2), (MIX1, 0.8)]),
        one(wreck, "Howl", "Lead stack", 6.0, &[(BACK1, 0.95), (PITCH1, 160.0), (MIX1, 0.7)]),
    ];
    all.push(own(one(wreck, "Stairs you drew yourself", "Own curve", 5.0, &[(MIX1, 0.85)]), |x| {
        (x * 4.0).round() / 4.0 * (1.0 - 0.3 * (x * 9.0).sin().abs())
    }));
    all.push(own(one(keys, "A wave drawn by hand", "Own curve", 7.0, &[(MIX1, 0.7)]), |x| 0.7 * x + 0.3 * (x * 7.0).sin()));
    all
}

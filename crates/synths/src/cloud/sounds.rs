//! The sounds of Cloudwright. The first macro opens the light, the second one tears the cloud
//! apart, the wheel lets the sky climb.

use super::source::number;
use super::{CHORDS, DRONES, ENV1, INTERVALS, LAYOUT, LFO1, NOTES, P, SCALES, SHAPES, WEATHER, Y, cloud_at};
use crate::kit::chain::fx;
use crate::kit::filter::kind;
use crate::kit::lfo::L;
use crate::kit::sound::Speed::{Beat, Hz};
use crate::kit::sound::{Sound, one, sync};
use crate::kit::synth::src::{CHANCE, KEY, MACRO, PRESS, VEL, WHEEL};
use wright_core::Preset;

const M1: usize = MACRO;
const M2: usize = MACRO + 1;

fn a(y: Y) -> usize {
    cloud_at(0) + y as usize
}
fn b(y: Y) -> usize {
    cloud_at(1) + y as usize
}

fn place(list: &[&str], name: &str) -> f32 {
    list.iter().position(|n| *n == name).unwrap_or_else(|| panic!("there is no {name:?}")) as f32
}

/// Place, travel, spray, size and grains in a second.
type Grains = (f32, f32, f32, f32, f32);

impl Sound {
    fn cloud(self, k: usize, made_of: &str, g: Grains, more: &[(Y, f32)]) -> Self {
        let at = cloud_at(k);
        self.group(
            at,
            &[(Y::SOURCE, number(made_of)), (Y::PLACE, g.0), (Y::SPEED, g.1), (Y::SPRAY, g.2), (Y::SIZE, g.3), (Y::DENSITY, g.4)],
        )
        .group(at, more)
    }
    fn both(self, balance: f32) -> Self {
        self.p(&[(P::BALANCE, balance)])
    }
    fn pitches(self, scale: &str, key: &str) -> Self {
        self.p(&[(P::SCALE, place(SCALES, scale)), (P::KEY, place(NOTES, key))])
    }
    fn weather(self, speed: f32, at: f32, size: f32, light: f32, balance: f32, pitch: f32) -> Self {
        self.p(&[
            (P::W_SPEED, speed),
            (P::W_PLACE, at),
            (P::W_SIZE, size),
            (P::W_COLOUR, light),
            (P::W_BALANCE, balance),
            (P::W_PITCH, pitch),
        ])
    }
    fn sky(self, amount: f32, height: f32, decay: f32, light: f32) -> Self {
        self.p(&[(P::SKY, amount), (P::S_SIZE, height), (P::S_DECAY, decay), (P::S_TONE, light)])
    }
    fn climb(self, amount: f32, by: &str) -> Self {
        self.p(&[(P::SHIMMER, amount), (P::INTERVAL, place(INTERVALS, by))])
    }
    fn blur(self, amount: f32, time: f32, smear: f32) -> Self {
        self.p(&[(P::BLUR, amount), (P::B_TIME, time), (P::B_WIDE, smear)])
    }
    fn filter(self, kind: usize, hz: f32, res: f32, by_env: f32) -> Self {
        self.p(&[(P::KIND, kind as f32), (P::HZ, hz), (P::RES, res), (P::BY_ENV, by_env)])
    }
    fn drone(self, key: f32, chord: &str, wanders: f32) -> Self {
        let c = CHORDS.iter().position(|c| c.0 == chord).unwrap_or_else(|| panic!("there is no chord {chord:?}"));
        self.p(&[(P::DRONE, place(DRONES, "Plays by itself")), (P::D_KEY, key), (P::D_CHORD, c as f32), (P::D_WANDER, wanders)])
    }
    fn hands(self) -> Self {
        self.link(M1, P::HZ, 0.4).link(M2, a(Y::SPRAY), 0.5).link(M2, b(Y::SPRAY), 0.5).link(WHEEL, P::SHIMMER, 0.5).link(
            PRESS,
            P::HZ,
            0.15,
        )
    }
}

fn s(bank: &str, name: &str) -> Sound {
    Sound::new(&LAYOUT, bank, name).hands()
}

fn shaped(name: &str) -> f32 {
    place(SHAPES, name)
}

pub fn all() -> Vec<Preset> {
    [choirs(), strings(), glass(), pulses(), keys(), drones(), dark(), weather()].concat()
}

fn choirs() -> Vec<Preset> {
    let k = "Choirs";
    vec![
        one(|| {
            s(k, "Dome at first light")
                .cloud(0, "Choir, open to closed", (0.05, 0.18, 0.25, 0.55, 22.0), &[(Y::DETUNE, 0.35)])
                .env(1, 0.6, 1.0, 0.9, 1.8)
                .sky(0.38, 0.75, 7.0, 0.62)
                .climb(0.22, "Octave")
                .level(1.0)
        }),
        one(|| {
            s(k, "They sing without words")
                .cloud(0, "Choir, wandering words", (0.0, 0.14, 0.10, 0.5, 24.0), &[(Y::DETUNE, 0.4)])
                .cloud(1, "Choir, humming", (0.2, 0.1, 0.3, 0.7, 16.0), &[(Y::SEMI, -12.0), (Y::LEVEL, 0.75)])
                .both(-0.2)
                .env(1, 0.4, 1.0, 0.95, 1.2)
                .sky(0.3, 0.6, 4.5, 0.55)
                .level(0.2)
        }),
        one(|| {
            s(k, "Boys on the gallery")
                .cloud(0, "Boys in the dome", (0.1, 0.1, 0.2, 0.4, 26.0), &[(Y::DETUNE, 0.3)])
                .cloud(1, "Glass harp", (0.0, 0.1, 0.3, 0.8, 10.0), &[(Y::SEMI, 12.0), (Y::LEVEL, 0.45)])
                .both(-0.25)
                .env(1, 0.25, 0.8, 0.9, 1.4)
                .sky(0.42, 0.85, 8.0, 0.7)
                .level(2.4)
        }),
        one(|| {
            s(k, "Humming in the walls")
                .cloud(0, "Choir, humming", (0.0, 0.08, 0.4, 0.9, 14.0), &[(Y::DETUNE, 0.45)])
                .cloud(1, "Muted strings", (0.0, 0.08, 0.3, 0.8, 12.0), &[(Y::LEVEL, 0.7)])
                .both(-0.1)
                .env(1, 0.8, 1.0, 1.0, 2.0)
                .filter(kind::LOW12, 2200.0, 0.1, 0.0)
                .sky(0.3, 0.5, 4.0, 0.4)
                .level(1.5)
        }),
        one(|| {
            s(k, "Whispered secrets")
                .cloud(0, "Crowd of whispers", (0.0, 0.3, 0.6, 0.14, 40.0), &[(Y::DARK, 0.3)])
                .cloud(1, "Choir, open to closed", (0.1, 0.1, 0.2, 0.6, 18.0), &[(Y::LEVEL, 0.8)])
                .both(0.2)
                .env(1, 0.5, 1.0, 0.9, 1.8)
                .sky(0.35, 0.7, 5.0, 0.7)
                .level(1.4)
        }),
        one(|| {
            s(k, "Choir of one thousand")
                .cloud(0, "Choir, open to closed", (0.3, 0.1, 1.0, 0.35, 60.0), &[(Y::DETUNE, 0.6), (Y::SCATTER, 12.0), (Y::OFTEN, 0.3)])
                .cloud(1, "Choir, wandering words", (0.0, 0.1, 1.0, 0.5, 40.0), &[(Y::DETUNE, 0.6), (Y::SEMI, -12.0)])
                .both(-0.1)
                .pitches("Octaves", "C")
                .env(1, 0.5, 1.0, 1.0, 1.6)
                .sky(0.4, 1.0, 9.0, 0.6)
                .level(0.6)
        }),
        one(|| {
            s(k, "Stained windows")
                .cloud(0, "Choir, open to closed", (0.1, 0.12, 0.3, 0.5, 20.0), &[])
                .cloud(1, "Church organ", (0.0, 0.1, 0.2, 0.6, 14.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .env(1, 0.3, 1.0, 1.0, 1.5)
                .sky(0.36, 0.9, 7.0, 0.55)
                .climb(0.15, "Octave and fifth")
                .level(1.0)
        }),
        one(|| {
            s(k, "Vowels in slow motion")
                .cloud(0, "Choir, wandering words", (0.0, 0.0, 0.03, 0.25, 32.0), &[(Y::JITTER, 0.2), (Y::DETUNE, 0.25)])
                .lfo(1, "Drift", Hz(0.15), &[])
                .link(LFO1, a(Y::PLACE), 0.45)
                .env(1, 0.3, 1.0, 1.0, 1.0)
                .sky(0.25, 0.6, 3.5, 0.6)
                .level(3.9)
        }),
        one(|| {
            s(k, "Two worlds, one breath")
                .cloud(0, "Two worlds", (0.0, 0.16, 0.12, 0.6, 20.0), &[(Y::DETUNE, 0.3)])
                .env(1, 0.7, 1.0, 1.0, 2.2)
                .weather(0.1, 0.3, 0.2, 0.3, 0.0, 0.1)
                .filter(kind::LOW12, 9000.0, 0.1, 0.0)
                .sky(0.34, 0.75, 6.0, 0.65)
                .level(2.2)
        }),
    ]
}

fn strings() -> Vec<Preset> {
    let k = "Strings and brass";
    vec![
        one(|| {
            s(k, "Slow curtain")
                .cloud(0, "Slow strings", (0.0, 0.16, 0.2, 0.6, 22.0), &[(Y::DETUNE, 0.45)])
                .env(1, 0.7, 1.0, 1.0, 1.6)
                .env(2, 1.4, 2.0, 0.7, 1.6)
                .filter(kind::LOW12, 1500.0, 0.08, 0.4)
                .sky(0.28, 0.6, 4.0, 0.55)
                .level(0.5)
        }),
        one(|| {
            s(k, "Frost on the bridge")
                .cloud(0, "Strings near the bridge", (0.0, 0.2, 0.3, 0.22, 36.0), &[(Y::DETUNE, 0.3)])
                .cloud(1, "Flageolets", (0.0, 0.12, 0.3, 0.7, 14.0), &[(Y::LEVEL, 0.7)])
                .both(0.1)
                .env(1, 0.4, 1.0, 0.9, 1.5)
                .sky(0.36, 0.8, 6.5, 0.8)
                .level(1.8)
        }),
        one(|| {
            s(k, "Sordino")
                .cloud(0, "Muted strings", (0.0, 0.1, 0.3, 0.7, 18.0), &[(Y::DETUNE, 0.5)])
                .env(1, 0.35, 1.0, 0.9, 1.0)
                .sky(0.22, 0.45, 2.8, 0.45)
                .level(1.2)
        }),
        one(|| {
            s(k, "Flageolets at noon")
                .cloud(0, "Flageolets", (0.0, 0.18, 0.25, 0.7, 16.0), &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.25)])
                .env(1, 0.8, 1.0, 1.0, 2.0)
                .sky(0.4, 0.85, 8.0, 0.8)
                .climb(0.25, "Octave")
                .level(2.4)
        }),
        one(|| {
            s(k, "Horns beyond the hill")
                .cloud(0, "Warm brass far away", (0.6, 0.12, 0.15, 0.6, 18.0), &[(Y::DETUNE, 0.35)])
                .cloud(1, "Slow strings", (0.0, 0.1, 0.3, 0.7, 14.0), &[(Y::SEMI, 12.0), (Y::LEVEL, 0.55)])
                .both(-0.25)
                .env(1, 0.45, 1.0, 1.0, 1.4)
                .sky(0.36, 0.9, 5.5, 0.45)
                .level(0.3)
        }),
        one(|| {
            s(k, "Orchestra in fog")
                .cloud(0, "Slow strings", (0.0, 0.1, 0.6, 0.5, 28.0), &[(Y::DETUNE, 0.5), (Y::SEMI, -12.0)])
                .cloud(1, "Warm brass far away", (0.3, 0.1, 0.5, 0.6, 18.0), &[])
                .both(0.0)
                .env(1, 0.9, 1.0, 1.0, 2.0)
                .blur(0.6, 2.5, 0.25)
                .sky(0.3, 0.8, 5.0, 0.45)
                .level(3.0)
        }),
        one(|| {
            s(k, "Reeds on the lake")
                .cloud(0, "Low reeds", (0.0, 0.14, 0.15, 0.4, 22.0), &[(Y::DETUNE, 0.3)])
                .cloud(1, "Breath", (0.0, 0.2, 0.5, 0.3, 20.0), &[(Y::LEVEL, 0.5)])
                .both(-0.3)
                .env(1, 0.3, 1.0, 0.9, 1.0)
                .sky(0.24, 0.5, 3.2, 0.5)
                .level(2.3)
        }),
        one(|| {
            s(k, "Tremolo at the edge")
                .cloud(
                    0,
                    "Strings near the bridge",
                    (0.0, 0.3, 0.8, 0.07, 14.0),
                    &[(Y::JITTER, 0.35), (Y::SHAPE, shaped("Wide")), (Y::DETUNE, 0.3)],
                )
                .env(1, 0.2, 1.0, 0.9, 0.8)
                .link(VEL, P::HZ, 0.1)
                .sky(0.3, 0.6, 4.0, 0.65)
                .level(1.5)
        }),
        one(|| {
            s(k, "The harmonium is asleep")
                .cloud(0, "Harmonium", (0.0, 0.12, 0.1, 0.45, 20.0), &[(Y::DETUNE, 0.2)])
                .env(1, 0.25, 1.0, 1.0, 0.7)
                .weather(0.2, 0.2, 0.0, 0.25, 0.0, 0.2)
                .filter(kind::LOW12, 5000.0, 0.1, 0.0)
                .sky(0.2, 0.4, 2.4, 0.5)
                .level(2.1)
        }),
    ]
}

fn glass() -> Vec<Preset> {
    let k = "Glass and bells";
    vec![
        one(|| {
            s(k, "Glass orchard")
                .cloud(0, "Glass taps", (0.0, 0.25, 1.0, 0.35, 14.0), &[(Y::SCATTER, 24.0), (Y::OFTEN, 0.6), (Y::SHAPE, shaped("Pluck"))])
                .cloud(1, "Glass harp", (0.0, 0.1, 0.4, 0.9, 10.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .pitches("Five notes", "C")
                .env(1, 0.05, 1.0, 1.0, 2.0)
                .sky(0.4, 0.8, 6.0, 0.8)
                .level(3.2)
        }),
        one(|| {
            s(k, "Bells under the snow")
                .cloud(0, "Bells in the valley", (0.0, 0.12, 0.8, 1.2, 6.0), &[(Y::SHAPE, shaped("Pluck"))])
                .cloud(1, "Bowed bells", (0.0, 0.1, 0.4, 0.8, 12.0), &[(Y::LEVEL, 0.7)])
                .both(0.05)
                .env(1, 0.02, 1.0, 1.0, 2.5)
                .filter(kind::LOW12, 5200.0, 0.1, 0.0)
                .sky(0.42, 0.9, 8.0, 0.55)
                .level(4.2)
        }),
        one(|| {
            s(k, "Singing bowls")
                .cloud(0, "Singing bowls", (0.0, 0.1, 0.2, 1.0, 9.0), &[(Y::DETUNE, 0.1)])
                .env(1, 0.5, 1.0, 1.0, 3.0)
                .sky(0.36, 0.8, 9.0, 0.6)
                .level(1.0)
        }),
        one(|| {
            s(k, "Music box in the attic")
                .cloud(
                    0,
                    "Music box",
                    (0.0, 0.2, 1.0, 0.5, 8.0),
                    &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.4), (Y::SHAPE, shaped("Pluck")), (Y::REVERSE, 0.15)],
                )
                .pitches("Five notes", "C")
                .env(1, 0.01, 1.0, 1.0, 1.5)
                .sky(0.32, 0.6, 4.0, 0.7)
                .level(5.6)
        }),
        one(|| {
            s(k, "Bowed glass")
                .cloud(0, "Bowed glass", (0.0, 0.14, 0.1, 0.5, 22.0), &[(Y::DETUNE, 0.15)])
                .env(1, 0.6, 1.0, 1.0, 1.8)
                .sky(0.34, 0.75, 6.0, 0.75)
                .climb(0.2, "Fifth")
                .level(-0.1)
        }),
        one(|| {
            s(k, "Icicles")
                .cloud(
                    0,
                    "Glass taps",
                    (0.0, 0.3, 1.0, 0.12, 22.0),
                    &[(Y::SEMI, 12.0), (Y::SCATTER, 24.0), (Y::OFTEN, 0.7), (Y::SHAPE, shaped("Pluck")), (Y::DARK, 0.3)],
                )
                .cloud(1, "Flageolets", (0.0, 0.1, 0.4, 0.9, 9.0), &[(Y::LEVEL, 0.8)])
                .both(0.15)
                .pitches("Five notes", "D")
                .env(1, 0.05, 1.0, 1.0, 1.8)
                .sky(0.4, 0.8, 7.0, 0.85)
                .climb(0.3, "Octave")
                .level(3.3)
        }),
        one(|| {
            s(k, "Gamelan of clouds")
                .cloud(0, "Bowed bells", (0.1, 0.12, 0.2, 0.7, 12.0), &[])
                .cloud(1, "Wooden bars", (0.0, 0.25, 1.0, 0.25, 9.0), &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.7), (Y::SHAPE, shaped("Pluck"))])
                .both(0.1)
                .pitches("Desert", "C")
                .env(1, 0.05, 1.0, 1.0, 1.6)
                .sky(0.3, 0.65, 4.5, 0.6)
                .level(4.8)
        }),
        one(|| {
            s(k, "Glowing wires")
                .cloud(0, "Glowing wires", (0.1, 0.16, 0.08, 0.35, 26.0), &[(Y::DETUNE, 0.15)])
                .env(1, 0.3, 1.0, 1.0, 1.5)
                .sky(0.3, 0.65, 5.0, 0.7)
                .level(3.2)
        }),
    ]
}

fn pulses() -> Vec<Preset> {
    let k = "In time";
    vec![
        one(|| {
            s(k, "Grains in sixteenths")
                .cloud(
                    0,
                    "Warm saws",
                    (0.6, 0.1, 0.1, 0.16, 8.0),
                    &[(Y::SYNC, sync("1/16")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Pluck")), (Y::SCATTER, 12.0), (Y::OFTEN, 0.4)],
                )
                .pitches("Octaves", "C")
                .env(1, 0.005, 1.0, 1.0, 0.6)
                .echo("1/8 dot", 0.4, 0.2)
                .sky(0.2, 0.6, 3.0, 0.6)
                .level(6.7)
        }),
        one(|| {
            s(k, "Choir machine")
                .cloud(
                    0,
                    "Choir, wandering words",
                    (0.0, 0.3, 0.7, 0.2, 8.0),
                    &[(Y::SYNC, sync("1/16")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Wide"))],
                )
                .cloud(1, "Choir, humming", (0.0, 0.1, 0.3, 0.6, 14.0), &[(Y::LEVEL, 0.55), (Y::SEMI, -12.0)])
                .both(-0.25)
                .env(1, 0.01, 1.0, 1.0, 0.5)
                .sky(0.22, 0.6, 2.8, 0.6)
                .level(1.1)
        }),
        one(|| {
            s(k, "Clockwork harp")
                .cloud(
                    0,
                    "Harp strings",
                    (0.0, 0.2, 1.0, 0.45, 8.0),
                    &[(Y::SYNC, sync("1/16")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Pluck")), (Y::SCATTER, 24.0), (Y::OFTEN, 0.8)],
                )
                .pitches("Five notes", "C")
                .env(1, 0.005, 1.0, 1.0, 1.0)
                .echo("1/8", 0.35, 0.16)
                .sky(0.26, 0.6, 3.5, 0.65)
                .level(8.7)
        }),
        one(|| {
            s(k, "Held keys are dealt")
                .cloud(
                    0,
                    "Felt hammers",
                    (0.0, 0.15, 1.0, 0.5, 8.0),
                    &[(Y::SYNC, sync("1/16")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Pluck")), (Y::SCATTER, 12.0), (Y::OFTEN, 1.0)],
                )
                .cloud(1, "Slow strings", (0.0, 0.1, 0.3, 0.7, 14.0), &[(Y::LEVEL, 0.6)])
                .both(-0.1)
                .pitches("Keys you hold", "C")
                .env(1, 0.01, 1.0, 1.0, 1.2)
                .sky(0.25, 0.6, 3.5, 0.55)
                .level(6.6)
        }),
        one(|| {
            s(k, "Triplet rain")
                .cloud(
                    0,
                    "Drops",
                    (0.0, 0.3, 1.0, 0.18, 8.0),
                    &[(Y::SYNC, sync("1/8 T")), (Y::JITTER, 0.1), (Y::SCATTER, 12.0), (Y::OFTEN, 0.6)],
                )
                .cloud(1, "Soft sines", (0.0, 0.1, 0.3, 0.8, 10.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .pitches("Five notes", "C")
                .env(1, 0.02, 1.0, 1.0, 1.0)
                .echo("1/4 T", 0.4, 0.22)
                .sky(0.26, 0.7, 4.0, 0.7)
                .level(3.3)
        }),
        one(|| {
            s(k, "Backwards every beat")
                .cloud(
                    0,
                    "Bells in the valley",
                    (0.0, 0.2, 0.9, 0.5, 8.0),
                    &[(Y::SYNC, sync("1/4")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Swell")), (Y::REVERSE, 1.0)],
                )
                .cloud(1, "Warm saws", (0.4, 0.1, 0.2, 0.4, 20.0), &[(Y::LEVEL, 0.5)])
                .both(-0.15)
                .env(1, 0.02, 1.0, 1.0, 1.0)
                .sky(0.28, 0.7, 4.0, 0.6)
                .level(10.0)
        }),
        one(|| {
            s(k, "Gate of light")
                .cloud(0, "Warm saws", (0.4, 0.12, 0.3, 0.3, 30.0), &[(Y::DETUNE, 0.4)])
                .fx(1, fx::CHOP, 0.2, 0.8, 0.25, 1.0)
                .env(1, 0.02, 1.0, 1.0, 0.8)
                .lfo(1, "Sine", Beat("4 bars"), &[])
                .link(LFO1, P::HZ, 0.25)
                .filter(kind::LOW24, 3000.0, 0.2, 0.0)
                .echo("1/8 dot", 0.35, 0.18)
                .sky(0.22, 0.6, 3.0, 0.6)
                .level(2.3)
        }),
        one(|| {
            s(k, "Stepping stones")
                .cloud(
                    0,
                    "Wooden bars",
                    (0.0, 0.25, 1.0, 0.3, 8.0),
                    &[(Y::SYNC, sync("1/8")), (Y::JITTER, 0.0), (Y::SHAPE, shaped("Pluck"))],
                )
                .arp(0.0, "1/8", 2.0, 0.8, &[1.0, 0.6, 0.8, 0.6], &[0.0])
                .env(1, 0.005, 1.0, 1.0, 0.8)
                .fx(1, fx::CLIP, 0.5, 0.3, 0.7, 1.0)
                .echo("1/8 dot", 0.4, 0.22)
                .sky(0.25, 0.6, 3.0, 0.7)
                .level(11.5)
        }),
    ]
}

fn keys() -> Vec<Preset> {
    let k = "For the hands";
    vec![
        one(|| {
            s(k, "Felt and dust")
                .cloud(0, "Felt hammers", (0.0, 0.0, 0.0, 1.6, 0.8), &[(Y::SHAPE, shaped("Pluck")), (Y::JITTER, 0.0), (Y::LEVEL, 0.9)])
                .cloud(1, "Choir, humming", (0.0, 0.1, 0.3, 0.6, 14.0), &[(Y::LEVEL, 0.55)])
                .both(-0.2)
                .env(1, 0.004, 2.5, 0.35, 0.9)
                .sky(0.25, 0.55, 3.0, 0.55)
                .level(5.8)
        }),
        one(|| {
            s(k, "Harp with a halo")
                .cloud(0, "Harp strings", (0.0, 0.0, 0.02, 1.2, 1.2), &[(Y::SHAPE, shaped("Pluck")), (Y::JITTER, 0.0), (Y::LEVEL, 0.95)])
                .cloud(1, "Flageolets", (0.0, 0.12, 0.3, 0.6, 16.0), &[(Y::LEVEL, 0.5)])
                .both(-0.15)
                .env(1, 0.004, 2.0, 0.5, 1.4)
                .sky(0.36, 0.7, 5.0, 0.75)
                .climb(0.3, "Octave")
                .level(10.7)
        }),
        one(|| {
            s(k, "Soft sines")
                .cloud(0, "Soft sines", (0.0, 0.1, 0.2, 0.4, 24.0), &[(Y::DETUNE, 0.25)])
                .env(1, 0.03, 1.0, 0.8, 0.7)
                .sky(0.22, 0.5, 2.8, 0.6)
                .level(0.2)
        }),
        one(|| {
            s(k, "Hollow reed lead")
                .cloud(0, "Hollow squares", (0.2, 0.1, 0.05, 0.18, 34.0), &[(Y::DETUNE, 0.1), (Y::SPREAD, 0.4)])
                .env(1, 0.02, 1.0, 0.9, 0.3)
                .solo(2.0, 0.09)
                .lfo(1, "Sine", Hz(4.8), &[(L::FADE, 0.6)])
                .link(LFO1, P::TUNE, 0.005)
                .echo("1/8 dot", 0.3, 0.16)
                .sky(0.2, 0.5, 2.6, 0.6)
                .level(9.1)
        }),
        one(|| {
            s(k, "Breath before the word")
                .cloud(0, "Breath", (0.0, 0.2, 0.4, 0.16, 36.0), &[])
                .cloud(1, "Choir, wandering words", (0.1, 0.12, 0.1, 0.4, 22.0), &[])
                .both(0.35)
                .env(1, 0.06, 1.0, 0.9, 0.6)
                .env(3, 0.5, 0.6, 0.0, 0.3)
                .link(ENV1 + 2, P::BALANCE, -0.6)
                .sky(0.24, 0.6, 3.2, 0.65)
                .level(1.4)
        }),
        one(|| {
            s(k, "Organ of light")
                .cloud(0, "Church organ", (0.0, 0.12, 0.3, 0.4, 24.0), &[(Y::DETUNE, 0.12)])
                .env(1, 0.05, 1.0, 1.0, 0.5)
                .sky(0.36, 0.95, 6.0, 0.6)
                .level(0.6)
        }),
        one(|| {
            s(k, "Warm saws, open window")
                .cloud(0, "Warm saws", (0.0, 0.1, 0.1, 0.35, 26.0), &[(Y::DETUNE, 0.5)])
                .env(1, 0.02, 1.5, 0.7, 0.7)
                .env(2, 0.01, 0.9, 0.2, 0.6)
                .filter(kind::LOW24, 700.0, 0.2, 0.5)
                .link(VEL, P::HZ, 0.15)
                .chorus(0.25)
                .sky(0.2, 0.5, 2.6, 0.55)
                .level(3.6)
        }),
        one(|| {
            s(k, "Radio play")
                .cloud(0, "Old radio", (0.0, 0.14, 0.15, 0.3, 26.0), &[(Y::DETUNE, 0.3)])
                .env(1, 0.05, 1.0, 0.9, 0.5)
                .weather(0.4, 0.3, 0.0, 0.0, 0.0, 0.35)
                .sky(0.16, 0.35, 1.8, 0.4)
                .level(0.6)
        }),
        one(|| {
            s(k, "Wood at dusk")
                .cloud(0, "Wooden bars", (0.0, 0.0, 0.0, 0.6, 0.8), &[(Y::SHAPE, shaped("Pluck")), (Y::JITTER, 0.0), (Y::LEVEL, 1.0)])
                .cloud(1, "Low reeds", (0.0, 0.1, 0.2, 0.4, 18.0), &[(Y::LEVEL, 0.45)])
                .both(-0.2)
                .env(1, 0.004, 1.2, 0.35, 0.7)
                .fx(1, fx::CLIP, 0.45, 0.3, 0.7, 1.0)
                .sky(0.24, 0.5, 2.8, 0.6)
                .level(7.4)
        }),
    ]
}

fn drones() -> Vec<Preset> {
    let k = "Drones that go on";
    vec![
        one(|| {
            s(k, "The mountain breathes")
                .cloud(0, "Slow strings", (0.0, 0.1, 0.4, 0.9, 12.0), &[(Y::DETUNE, 0.4)])
                .cloud(1, "Choir, humming", (0.0, 0.1, 0.4, 0.9, 12.0), &[])
                .both(0.0)
                .drone(36.0, "Two fifths", 0.3)
                .weather(0.08, 0.4, 0.3, 0.45, 0.7, 0.15)
                .env(1, 2.0, 1.0, 1.0, 4.0)
                .filter(kind::LOW12, 2600.0, 0.1, 0.0)
                .sky(0.36, 0.9, 9.0, 0.5)
                .level(2.7)
        }),
        one(|| {
            s(k, "Temple without walls")
                .cloud(0, "Singing bowls", (0.0, 0.08, 0.5, 1.2, 8.0), &[])
                .cloud(1, "Choir, open to closed", (0.0, 0.08, 0.4, 0.8, 12.0), &[(Y::LEVEL, 0.7)])
                .both(-0.1)
                .drone(38.0, "Floating", 0.4)
                .weather(0.07, 0.4, 0.2, 0.3, 0.8, 0.0)
                .env(1, 2.5, 1.0, 1.0, 5.0)
                .sky(0.42, 1.0, 12.0, 0.6)
                .climb(0.2, "Octave")
                .level(2.9)
        }),
        one(|| {
            s(k, "Night train, empty")
                .cloud(0, "Engine under the floor", (0.0, 0.14, 0.4, 0.5, 18.0), &[])
                .cloud(1, "Glowing wires", (0.0, 0.1, 0.5, 0.8, 10.0), &[(Y::SEMI, 12.0), (Y::LEVEL, 0.55)])
                .both(-0.1)
                .drone(33.0, "Fifth", 0.2)
                .weather(0.12, 0.4, 0.3, 0.5, 0.6, 0.1)
                .env(1, 1.5, 1.0, 1.0, 3.0)
                .filter(kind::LOW12, 1800.0, 0.15, 0.0)
                .sky(0.28, 0.8, 6.0, 0.45)
                .level(6.5)
        }),
        one(|| {
            s(k, "Aurora")
                .cloud(0, "Flageolets", (0.0, 0.1, 0.5, 1.0, 10.0), &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.3)])
                .cloud(1, "Bowed glass", (0.0, 0.1, 0.4, 0.8, 12.0), &[(Y::LEVEL, 0.6)])
                .both(0.0)
                .drone(48.0, "Lydian", 0.5)
                .weather(0.1, 0.5, 0.4, 0.4, 0.9, 0.1)
                .env(1, 2.0, 1.0, 1.0, 4.0)
                .filter(kind::LOW12, 6000.0, 0.1, 0.0)
                .sky(0.46, 1.0, 14.0, 0.75)
                .climb(0.35, "Octave")
                .level(3.3)
        }),
        one(|| {
            s(k, "Your last chord stays")
                .cloud(0, "Warm saws", (0.0, 0.1, 0.3, 0.7, 16.0), &[(Y::DETUNE, 0.45)])
                .cloud(1, "Slow strings", (0.0, 0.1, 0.3, 0.8, 14.0), &[])
                .both(0.0)
                .p(&[(P::DRONE, 1.0)])
                .weather(0.12, 0.3, 0.2, 0.5, 0.6, 0.1)
                .env(1, 1.0, 1.0, 1.0, 2.5)
                .filter(kind::LOW12, 2200.0, 0.12, 0.0)
                .sky(0.32, 0.8, 7.0, 0.55)
                .level(2.7)
        }),
        one(|| {
            s(k, "Salt lake at noon")
                .cloud(0, "Bowed bells", (0.0, 0.08, 0.6, 1.0, 9.0), &[])
                .cloud(1, "Wind over bottles", (0.0, 0.12, 0.5, 0.5, 14.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .drone(36.0, "Dark", 0.3)
                .weather(0.09, 0.5, 0.2, 0.3, 0.9, 0.2)
                .env(1, 2.0, 1.0, 1.0, 4.0)
                .sky(0.36, 0.9, 9.0, 0.55)
                .level(0.8)
        }),
        one(|| {
            s(k, "Whole tones, half asleep")
                .cloud(0, "Soft sines", (0.0, 0.1, 0.4, 0.9, 12.0), &[(Y::DETUNE, 0.3)])
                .cloud(1, "Glass harp", (0.0, 0.1, 0.4, 1.0, 9.0), &[(Y::LEVEL, 0.6)])
                .both(-0.1)
                .drone(40.0, "Whole tones", 0.7)
                .weather(0.1, 0.3, 0.2, 0.0, 0.8, 0.1)
                .env(1, 1.8, 1.0, 1.0, 3.5)
                .sky(0.38, 0.9, 9.0, 0.6)
                .level(0.6)
        }),
        one(|| {
            s(k, "Organ that forgot to stop")
                .cloud(0, "Church organ", (0.0, 0.08, 0.5, 0.9, 12.0), &[(Y::DETUNE, 0.15)])
                .cloud(1, "Harmonium", (0.0, 0.08, 0.4, 0.7, 12.0), &[(Y::LEVEL, 0.6)])
                .both(-0.1)
                .drone(36.0, "Six and nine", 0.45)
                .weather(0.08, 0.4, 0.2, 0.4, 0.7, 0.05)
                .env(1, 1.5, 1.0, 1.0, 3.0)
                .filter(kind::LOW12, 3500.0, 0.1, 0.0)
                .sky(0.4, 1.0, 11.0, 0.5)
                .level(2.0)
        }),
    ]
}

fn dark() -> Vec<Preset> {
    let k = "Dark and deep";
    vec![
        one(|| {
            s(k, "Below the ice")
                .cloud(0, "Gongs from below", (0.0, 0.1, 0.6, 0.9, 12.0), &[])
                .cloud(1, "Sea", (0.0, 0.12, 0.6, 0.6, 14.0), &[(Y::LEVEL, 0.5), (Y::FOLLOW, 0.0)])
                .both(-0.2)
                .env(1, 0.8, 1.0, 1.0, 2.5)
                .filter(kind::LOW24, 900.0, 0.15, 0.0)
                .weather(0.12, 0.4, 0.2, 0.4, 0.4, 0.0)
                .sky(0.34, 1.0, 8.0, 0.35)
                .level(4.4)
        }),
        one(|| {
            s(k, "Engine room")
                .cloud(0, "Engine under the floor", (0.0, 0.2, 0.2, 0.25, 30.0), &[(Y::DETUNE, 0.3)])
                .env(1, 0.05, 1.0, 1.0, 0.6)
                .filter(kind::DIRTY, 1200.0, 0.3, 0.0)
                .p(&[(P::PUSH, 0.3)])
                .sky(0.18, 0.6, 3.0, 0.4)
                .level(-2.8)
        }),
        one(|| {
            s(k, "Something moved")
                .cloud(0, "Gongs from below", (0.3, -0.3, 0.8, 0.3, 20.0), &[(Y::REVERSE, 0.5), (Y::SCATTER, 7.0), (Y::OFTEN, 0.5)])
                .cloud(1, "Crowd of whispers", (0.0, 0.3, 1.0, 0.1, 30.0), &[(Y::LEVEL, 0.7), (Y::DARK, 0.5)])
                .both(-0.1)
                .pitches("Any pitch", "C")
                .env(1, 0.6, 1.0, 1.0, 2.0)
                .sky(0.36, 0.9, 7.0, 0.4)
                .climb(0.25, "Octave below")
                .level(2.5)
        }),
        one(|| {
            s(k, "Black water")
                .cloud(0, "Muted strings", (0.0, 0.08, 0.4, 1.2, 9.0), &[(Y::SEMI, -12.0), (Y::DETUNE, 0.5)])
                .cloud(1, "Bowed bells", (0.0, 0.08, 0.5, 1.0, 9.0), &[(Y::LEVEL, 0.6)])
                .both(-0.15)
                .env(1, 1.0, 1.0, 1.0, 2.5)
                .filter(kind::LOW12, 1400.0, 0.1, 0.0)
                .blur(0.5, 5.0, 0.3)
                .sky(0.3, 0.9, 7.0, 0.35)
                .level(7.1)
        }),
        one(|| {
            s(k, "Ghosts of a broadcast")
                .cloud(
                    0,
                    "Old radio",
                    (0.0, 0.2, 1.0, 0.12, 24.0),
                    &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.5), (Y::REVERSE, 0.4), (Y::DARK, 0.4)],
                )
                .cloud(1, "Choir, humming", (0.0, 0.1, 0.4, 0.8, 12.0), &[])
                .both(0.1)
                .pitches("Minor", "C")
                .env(1, 0.4, 1.0, 1.0, 1.6)
                .sky(0.34, 0.8, 6.0, 0.5)
                .level(-0.4)
        }),
        one(|| {
            s(k, "Cathedral of rust")
                .cloud(0, "Glowing wires", (0.4, 0.1, 0.4, 0.7, 14.0), &[(Y::SEMI, -12.0), (Y::DETUNE, 0.3)])
                .cloud(1, "Gongs from below", (0.0, 0.1, 0.5, 0.9, 10.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .env(1, 0.7, 1.0, 1.0, 2.5)
                .filter(kind::LOW12, 2400.0, 0.2, 0.0)
                .sky(0.42, 1.0, 10.0, 0.45)
                .level(4.6)
        }),
        one(|| {
            s(k, "Low tide bass")
                .cloud(0, "Warm saws", (0.0, 0.05, 0.05, 0.3, 28.0), &[(Y::SPREAD, 0.35), (Y::DETUNE, 0.25)])
                .solo(2.0, 0.06)
                .env(1, 0.01, 1.0, 0.8, 0.3)
                .env(2, 0.005, 0.5, 0.2, 0.3)
                .filter(kind::LADDER, 220.0, 0.25, 0.5)
                .sky(0.06, 0.4, 1.8, 0.4)
                .level(16.3)
        }),
    ]
}

fn weather() -> Vec<Preset> {
    let k = "Weather and places";
    vec![
        one(|| {
            s(k, "Rain on wires")
                .cloud(0, "Rain and wires", (0.0, 0.25, 0.6, 0.35, 22.0), &[])
                .cloud(1, "Soft sines", (0.0, 0.1, 0.4, 0.9, 10.0), &[(Y::LEVEL, 0.55)])
                .both(-0.15)
                .env(1, 0.4, 1.0, 1.0, 2.0)
                .sky(0.28, 0.6, 4.0, 0.75)
                .level(5.3)
        }),
        one(|| {
            s(k, "Tide and gulls")
                .cloud(0, "Sea", (0.0, 0.2, 0.1, 0.6, 16.0), &[(Y::FOLLOW, 0.0)])
                .cloud(
                    1,
                    "Wind over bottles",
                    (0.0, 0.2, 1.0, 0.3, 6.0),
                    &[(Y::SEMI, 24.0), (Y::SCATTER, 12.0), (Y::OFTEN, 0.8), (Y::LEVEL, 0.5)],
                )
                .both(0.0)
                .pitches("Any pitch", "C")
                .env(1, 0.8, 1.0, 1.0, 2.0)
                .weather(0.15, 0.3, 0.3, 0.3, 0.6, 0.3)
                .sky(0.24, 0.7, 4.0, 0.6)
                .level(10.6)
        }),
        one(|| {
            s(k, "Wind over bottles")
                .cloud(0, "Wind over bottles", (0.0, 0.18, 0.3, 0.45, 20.0), &[(Y::DETUNE, 0.2)])
                .env(1, 0.15, 1.0, 0.95, 0.9)
                .weather(0.3, 0.4, 0.0, 0.3, 0.0, 0.25)
                .filter(kind::LOW12, 6000.0, 0.1, 0.0)
                .sky(0.24, 0.6, 3.0, 0.6)
                .level(1.0)
        }),
        one(|| {
            s(k, "Drops in a cave")
                .cloud(0, "Drops", (0.0, 0.25, 1.0, 0.3, 7.0), &[(Y::SCATTER, 24.0), (Y::OFTEN, 0.8), (Y::JITTER, 1.0)])
                .cloud(1, "Breath", (0.0, 0.1, 0.6, 0.8, 8.0), &[(Y::LEVEL, 0.5)])
                .both(-0.25)
                .pitches("Five notes", "C")
                .env(1, 0.05, 1.0, 1.0, 2.0)
                .sky(0.46, 1.0, 9.0, 0.7)
                .level(3.3)
        }),
        one(|| {
            s(k, "Everything stands still")
                .cloud(0, "Choir, open to closed", (0.2, 0.0, 0.06, 0.8, 14.0), &[(Y::DETUNE, 0.3)])
                .p(&[(P::FREEZE, 1.0)])
                .env(1, 0.3, 1.0, 1.0, 3.0)
                .blur(0.9, 8.0, 0.1)
                .sky(0.3, 0.8, 7.0, 0.6)
                .level(3.0)
        }),
        one(|| {
            s(k, "Smeared painting")
                .cloud(0, "Strings near the bridge", (0.0, 0.2, 0.5, 0.3, 24.0), &[(Y::SCATTER, 12.0), (Y::OFTEN, 0.5)])
                .pitches("Five notes", "C")
                .env(1, 0.3, 1.0, 1.0, 1.5)
                .blur(0.95, 3.0, 0.45)
                .sky(0.3, 0.8, 5.0, 0.65)
                .level(0.5)
        }),
        one(|| {
            s(k, "Swarm")
                .cloud(0, "Hollow squares", (0.0, 0.3, 1.0, 0.04, 90.0), &[(Y::SCATTER, 5.0), (Y::OFTEN, 1.0), (Y::DARK, 0.5)])
                .cloud(1, "Warm saws", (0.0, 0.2, 1.0, 0.08, 60.0), &[(Y::SCATTER, 3.0), (Y::OFTEN, 1.0), (Y::LEVEL, 0.7)])
                .both(-0.1)
                .pitches("Any pitch", "C")
                .env(1, 0.4, 1.0, 1.0, 1.0)
                .link(CHANCE, a(Y::PLACE), 0.3)
                .sky(0.24, 0.6, 3.5, 0.55)
                .level(1.9)
        }),
        one(|| {
            s(k, "Stairs into the clouds")
                .cloud(0, "Glass harp", (0.0, 0.1, 0.3, 0.5, 16.0), &[])
                .cloud(1, "Boys in the dome", (0.0, 0.1, 0.3, 0.6, 16.0), &[(Y::LEVEL, 0.7)])
                .both(0.0)
                .env(1, 0.05, 1.0, 0.8, 2.0)
                .sky(0.5, 0.95, 10.0, 0.75)
                .climb(0.6, "Octave and fifth")
                .link(KEY, P::SHIMMER, -0.1)
                .level(1.3)
        }),
        one(|| {
            s(k, "Crowd before the storm")
                .cloud(0, "Crowd of whispers", (0.0, 0.35, 1.0, 0.2, 36.0), &[(Y::SCATTER, 7.0), (Y::OFTEN, 0.5)])
                .cloud(1, "Gongs from below", (0.0, 0.1, 0.6, 1.0, 8.0), &[(Y::LEVEL, 0.6)])
                .both(-0.2)
                .pitches("Any pitch", "C")
                .env(1, 1.0, 1.0, 1.0, 2.0)
                .link(WEATHER, b(Y::LEVEL), 0.3)
                .weather(0.2, 0.3, 0.4, 0.5, 0.5, 0.2)
                .filter(kind::LOW12, 4500.0, 0.1, 0.0)
                .sky(0.28, 0.8, 5.0, 0.5)
                .level(4.9)
        }),
    ]
}

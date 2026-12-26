//! The sounds and phrases of Acidwright.

use super::line::{self, FIELD, TABLES, Wish, field::*};
use super::{ACC, ENV1, LAYOUT, LFO1, P};
use crate::kit::chain::fx;
use crate::kit::lfo::L;
use crate::kit::sound::{Sound, Speed, one, sync};
use crate::kit::synth::src;
use wright_core::Preset;

/// Phrases to start from. The first letters say in which mood they stand.
pub const PHRASES: &[(&str, &str)] = &[
    ("Basement, 4 a.m.", "0a 0 12s 0 . 3 0a 12s 10 0 . 0s 12a 0 3s 5"),
    ("Two rooms", "0 . 0a 12 . 0 . 7as 5 . 3 0a . 0 12s 10"),
    ("Liquid ladder", "0s 3s 7as 12 0s 3s 7s 10a 0s 3s 7as 12 10s 7s 5a 3"),
    ("Knocking", "0a . . 0 . . 0a . . 0 . . 12a . 0 ."),
    ("Rolling sixteen", "0 0 12a 0 0 12 0 0a 0 0 12 0a 0 12 0s 1"),
    ("Broken escalator", "0a 12 . -5s 0 . 7a . 0s 12a . 3 . 10s 8a 7"),
    ("The question", "0a . 0s 3 . 5a . 7s 6 . 5s 3a . 0 . -2"),
    ("The answer", "7a . 5s 3 . 0a . -2s 0 . 3s 0a . -5 . 0"),
    ("Long rubber", "0as - 12 . 0s - 10a . 0as - 7 . 3s - 5a ."),
    ("Every third", "0a . . 7 . . 3a . . 10 . . 5a . 0 12"),
    ("Tunnel", "0 0 0 0a 0 0 0 0a 0 0 0 0a 0 3s 1s 0a"),
    ("Siren song", "0s 1s 0a 12s 13s 12a . 0 0s 1s 0a 8s 7s 5a . 3"),
    ("Low battery", "0a . . . -5 . . . -2a . . . 0 . 1s 0"),
    ("Climbing the fence", "0 3a 5 7s 12a 7 5 3 0 3 5a 7s 15a 12 10 7"),
    ("Off the grid", ". 0a . 0 . 3a . 0 . 5a . 3 . 0a 12s 0"),
    ("Hypnosis", "0a 7 0 7s 8a 7 0 7 0a 7 0 7s 10a 8 7 5"),
    ("Sand and glass", "0a 1s 4 . 5a 4s 1 . 0 1as 4 7 8s 7a 5s 4"),
    ("Pendulum", "0 . 12 . 0a . 12 . -2 . 10 . -2a . 10 12s"),
    ("Machine shop", "0ax2 . 0 12 . 0a . 0x2 3 . 0a . 12x3 . 0 10a"),
    ("Snake", "0s 1s 3s 5as 7s 8s 7s 5as 3s 1s 0s -2as 0s 3s 5s 3a"),
    ("Two steps back", "0a . 12 0 . 0a 10 . 0 . 8a 0 . 7 0a ."),
    ("Neon corridor", "0a 12 0 12 3a 15 3 15 5a 17 5 17 3a 15 10s 12"),
    ("Hidden waltz", "0a . 7 12 . 7 0a . 7 10 . 7"),
    ("Five on the floor", "0a . 3 . 7s 5a . 0 . -2 0a . 5 . 10s 8a . 7 . 3"),
    ("Slow lift", "0a - - - 0s - 3 - 0a - - - 7s - 5 ."),
    ("Bubbles", "12%70 0 24%40 0a 12%60 0 19%50 0a 12%70 0 15%60 0a 24%30 0 12s 0"),
    ("Stutter", "0ax2 0 . 0x4 . 12a . 0 3x2 . 0a . 0x3 . 10s 12"),
    ("Mirror", "0a 3 7 10s 12a 10 7 3 0 -2 -5 -2s 0a 3 5 7"),
    ("Dry ice", "0 . . 0a . . 12 . 0 . . 1a . . 0 ."),
    ("Warehouse door", "0a 0 0 -12s 0a . 0 . 0a 0 0 -12s 3a . 1 ."),
    ("Late tram", "0a . 0 3s 5 . 3a . 0 . -2s 0a . . 7 5"),
    ("Hot wire", "12as 0 12s 0a 15s 3 12as 0 12s 0 10as -2 12s 0a 7s 5"),
    ("Kneel", "0a . . -1 0 . . -5a -4s 0 . . 3a . 2 1"),
    ("Cold coffee", "0 . 0 . 0a . 0 7s 0 . 0 . 0a 10s 7 ."),
    ("Night swim", "0as - 7s - 10as - 7 . 0as - 5s - 3as - 0 ."),
    ("Spare parts", "0a . 24%60 . 0 . -12a . 0 . 24%60 . 3 5s 7a ."),
    ("Rail joints", "0a 0 . 0a 0 . 0a 0 . 0a 0 . 12s 0a 12s 0"),
    ("Green light", "0 4a 7 12s 9a 7 4 0 0 4a 7 14s 12a 9 7 4"),
    ("Old photograph", "0as - - 3s - 5 . . 7as - - 5s - 3 . ."),
    ("Teeth", "0a 0a 0 0a 12a 0 0a 0 0a 0a 0 0a 13as 12 1a 0"),
    ("Thirty two", "0a . 0 12s 0 . 3a . 0 . 5 3s 0a . -2 . 0a . 0 12s 0 . 7a . 5 . 3 5s 7a 10s 12 0"),
    ("Coming home", "0a . 7 5s 3 . 0a . -2 . 0 3s 5a . 7 . 8a . 7 5s 3 . 0a . -2s 0 . -5a . -2 0s 0"),
    ("Half-time crawl", "0a - . . . . 0 . 0a . -2s 0 . . 3a -"),
    ("Garage skip", "0a . . 12 . 0 . 3s 5a . . 0 . 10 . 12s"),
    ("Deep roller", "0a 0 . 0 0a . 0 1s 0a 0 . 0 -2a . -5s 0"),
    ("Afro pulse", "0a . . 0 . . 7a . 0 . 5a . . 3 . ."),
    ("Phonk run", "0a 0 3 0 5a 0 3 0 0a 0 7 5 3a 0 -2 0"),
    ("Long tension", "0as - - - - - - - 1as - - - - - 3s -"),
    ("Trance roll", ". 0 0 0a . 0 0 0a . 0 0 0a . 3 3 3a"),
    ("Chicken scratch", "0ax3 . . 0 . 12ax2 . . 0a . 10x3 . 7 . 5x2 ."),
    ("Two bar answer", "0a . 7 . 10 12s 10a . 7 . 5 . 3a . . . 0a . 7 . 10 12s 14a . 15 . 14 12s 10a . 7 ."),
];

fn phrase(name: &str) -> Vec<f32> {
    let text = PHRASES.iter().find(|p| p.0 == name).unwrap_or_else(|| panic!("there is no phrase {name:?}")).1;
    line::read(text)
}

/// A box with a phrase in the first pattern and three variations of it behind.
fn s(bank: &str, name: &str, line: &str) -> Sound {
    let p = phrase(line);
    let steps = PHRASES.iter().find(|q| q.0 == line).map_or(16, |q| q.1.split_whitespace().count());
    let mut x = Sound::new(&LAYOUT, bank, name).p(&[(P::LENGTH, steps as f32)]);
    let seed = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let wish = Wish {
        scale: if p.chunks(FIELD).any(|c| c[GATE] == 1.0 && (c[NOTE] as i32).rem_euclid(12) == 4) { 5 } else { 0 },
        ..Wish::default()
    };
    x = x.array(TABLES[0], p.clone());
    for k in 1..4 {
        x = x.array(TABLES[k], line::vary(&p, seed + k as u32, steps, &wish));
    }
    x
}

/// Cutoff, resonance, env mod, decay and accent: the knobs of the box.
fn box_(x: Sound, wave: f32, hz: f32, res: f32, depth: f32, decay: f32, accent: f32) -> Sound {
    x.p(&[(P::WAVE, wave), (P::HZ, hz), (P::RES, res), (P::DEPTH, depth), (P::DECAY, decay), (P::ACCENT, accent)])
        // The hands of the player: macros and wheel turn what one turns on the box.
        .link(src::MACRO, P::HZ, 0.45)
        .link(src::MACRO + 1, P::RES, 0.35)
        .link(src::WHEEL, P::HZ, 0.4)
}

fn dirt(x: Sound, kind: usize, gain: f32, tone: f32, bass: f32) -> Sound {
    x.p(&[(P::DIRT, kind as f32), (P::GAIN, gain), (P::TONE, tone), (P::BASS, bass)])
}

fn second(x: Sound, wave: f32, semi: f32, hz: f32, lag: f32, level: f32, apart: f32) -> Sound {
    x.p(&[(P::TWO, 1.0), (P::T_WAVE, wave), (P::T_SEMI, semi), (P::T_HZ, hz), (P::T_LAG, lag), (P::T_LEVEL, level), (P::APART, apart)])
}

const WARM: usize = 1;
const PEDAL: usize = 2;
const FUZZ: usize = 3;
const FOLD: usize = 4;
const OCTAVE: usize = 5;
const CONVERTER: usize = 6;
const CONE: usize = 7;
const UNDER: usize = 11;
const SLOW: usize = 12;
const OVERTONES: usize = 15;
const RADIO: usize = 16;
const BITS: usize = 17;
const STACK: usize = 19;

pub fn all() -> Vec<Preset> {
    together([classics(), dirty(), two(), deep(), melodic(), moving(), keys(), more()].concat())
}

fn classics() -> Vec<Preset> {
    let b = "Silver classics";
    vec![
        one(|| box_(s(b, "Basement, 4 a.m.", "Basement, 4 a.m."), 0.0, 420.0, 0.78, 0.55, 0.35, 0.75).level(3.8)),
        one(|| box_(s(b, "The first box", "Two rooms"), 0.0, 520.0, 0.62, 0.45, 0.4, 0.6).level(4.2)),
        one(|| box_(s(b, "Square dance", "Rolling sixteen"), 1.0, 380.0, 0.72, 0.5, 0.3, 0.7).level(3.6)),
        one(|| box_(s(b, "Whistling kettle", "Liquid ladder"), 0.0, 760.0, 0.93, 0.42, 0.5, 0.8).level(5.3)),
        one(|| box_(s(b, "Closed and patient", "Tunnel"), 0.0, 180.0, 0.7, 0.35, 0.25, 0.9).level(4.0)),
        one(|| box_(s(b, "Wide open", "Hypnosis"), 0.0, 1900.0, 0.55, 0.3, 0.6, 0.5).echo("1/8 dot", 0.3, 0.16).level(3.4)),
        one(|| box_(s(b, "Rubber duck", "Long rubber"), 1.0, 300.0, 0.85, 0.7, 0.22, 0.65).level(3.4)),
        one(|| box_(s(b, "Accents add up", "Teeth"), 0.0, 330.0, 0.8, 0.4, 0.3, 1.0).p(&[(P::SWEEP, 0.9)]).level(0.6)),
        one(|| box_(s(b, "Slide school", "Snake"), 0.0, 480.0, 0.75, 0.5, 0.45, 0.6).p(&[(P::SLIDE, 0.11)]).level(7.0)),
        one(|| box_(s(b, "Dry and close", "Knocking"), 0.0, 350.0, 0.5, 0.65, 0.12, 0.7).level(3.4)),
        one(|| box_(s(b, "Half past six", "Pendulum"), 0.55, 450.0, 0.74, 0.5, 0.35, 0.6).p(&[(P::SWING, 0.3)]).level(7.6)),
    ]
}

fn dirty() -> Vec<Preset> {
    let b = "Dirty floor";
    vec![
        one(|| {
            dirt(box_(s(b, "Burning warehouse", "Hot wire"), 0.0, 520.0, 0.85, 0.5, 0.35, 0.85), PEDAL, 0.62, 0.68, 0.2)
                .echo("1/8 dot", 0.25, 0.12)
                .level(-12.6)
        }),
        one(|| dirt(box_(s(b, "Fuzz in the walls", "Teeth"), 0.0, 380.0, 0.8, 0.5, 0.3, 0.8), FUZZ, 0.55, 0.6, 0.35).level(-6.8)),
        one(|| dirt(box_(s(b, "Torn speaker", "Warehouse door"), 1.0, 420.0, 0.72, 0.55, 0.28, 0.8), CONE, 0.5, 0.6, 0.3).level(-7.7)),
        one(|| dirt(box_(s(b, "Folding chair", "Machine shop"), 0.0, 600.0, 0.6, 0.45, 0.4, 0.7), FOLD, 0.45, 0.7, 0.4).level(-9.7)),
        one(|| {
            dirt(box_(s(b, "Converter from the attic", "Broken escalator"), 0.0, 800.0, 0.7, 0.45, 0.35, 0.6), CONVERTER, 0.55, 0.75, 0.3)
                .level(5.0)
        }),
        one(|| {
            dirt(box_(s(b, "Octave parasite", "Basement, 4 a.m."), 0.0, 480.0, 0.78, 0.5, 0.35, 0.8), OCTAVE, 0.6, 0.65, 0.5).level(-6.4)
        }),
        one(|| {
            dirt(box_(s(b, "Warm tubes, cold hands", "Cold coffee"), 0.0, 460.0, 0.7, 0.5, 0.45, 0.6), WARM, 0.55, 0.62, 0.0).level(-6.3)
        }),
        one(|| {
            dirt(box_(s(b, "Screaming stairwell", "Siren song"), 0.0, 900.0, 0.95, 0.4, 0.5, 0.9), PEDAL, 0.75, 0.6, 0.3)
                .hall(1.6, 0.14)
                .level(-11.0)
        }),
        one(|| {
            dirt(box_(s(b, "Dirt goes in first", "Rail joints"), 1.0, 360.0, 0.85, 0.55, 0.3, 0.7), PEDAL, 0.7, 0.9, 0.0)
                .p(&[(P::BEFORE, 1.0)])
                .level(2.0)
        }),
        one(|| {
            dirt(box_(s(b, "Concrete mixer", "Stutter"), 0.4, 300.0, 0.82, 0.6, 0.25, 0.9), FUZZ, 0.8, 0.45, 0.5)
                .fx(1, fx::BANDS, 0.4, 0.5, 0.5, 0.6)
                .level(-3.5)
        }),
        one(|| {
            dirt(box_(s(b, "Nine volts left", "Low battery"), 0.0, 520.0, 0.66, 0.5, 0.6, 0.7), FUZZ, 0.35, 0.5, 0.0)
                .p(&[(P::LATE, 0.2), (P::LOOSE, 0.5)])
                .level(-0.6)
        }),
        one(|| {
            dirt(box_(s(b, "Sawmill at night", "Climbing the fence"), 0.0, 700.0, 0.8, 0.45, 0.3, 0.7), CONE, 0.75, 0.7, 0.4)
                .echo("1/16", 0.3, 0.14)
                .level(-9.4)
        }),
        one(|| dirt(box_(s(b, "Lorry below the window", "Tunnel"), 1.0, 340.0, 0.74, 0.55, 0.3, 0.85), UNDER, 0.75, 0.55, 0.2).level(-4.2)),
        one(|| {
            dirt(box_(s(b, "Pirate station", "Late tram"), 0.0, 900.0, 0.7, 0.5, 0.45, 0.7), RADIO, 0.7, 0.8, 0.0)
                .fx(1, fx::ROOM, 0.35, 0.6, 0.4, 0.25)
                .level(-8.8)
        }),
        one(|| {
            dirt(box_(s(b, "Tired rubber", "Hot wire"), 0.3, 760.0, 0.88, 0.45, 0.4, 0.8), SLOW, 0.7, 0.8, 0.0)
                .echo("1/8 dot", 0.3, 0.14)
                .level(0.2)
        }),
        one(|| dirt(box_(s(b, "Bent circuit board", "Machine shop"), 0.0, 620.0, 0.75, 0.5, 0.3, 0.75), BITS, 0.7, 0.72, 0.4).level(1.7)),
        one(|| {
            dirt(box_(s(b, "Glass in the gears", "Neon corridor"), 0.0, 540.0, 0.9, 0.5, 0.35, 0.8), OVERTONES, 0.8, 0.75, 0.3).level(2.6)
        }),
        one(|| {
            dirt(box_(s(b, "Four stacks high", "Teeth"), 0.0, 430.0, 0.86, 0.5, 0.32, 0.9), STACK, 0.8, 0.66, 0.25)
                .hall(1.2, 0.1)
                .level(-9.4)
        }),
    ]
}

fn two() -> Vec<Preset> {
    let b = "Two boxes";
    vec![
        one(|| {
            second(box_(s(b, "Twins on a wire", "Two rooms"), 0.0, 460.0, 0.78, 0.5, 0.35, 0.7), 1.0, 0.0, 0.15, 0.0, 0.75, 0.6).level(2.4)
        }),
        one(|| {
            second(box_(s(b, "Three steps behind", "Off the grid"), 0.0, 500.0, 0.75, 0.5, 0.3, 0.7), 0.0, 12.0, 0.25, 3.0, 0.6, 0.8)
                .level(3.5)
        }),
        one(|| second(box_(s(b, "A fifth above", "Late tram"), 0.0, 420.0, 0.7, 0.5, 0.35, 0.6), 0.0, 7.0, 0.1, 0.0, 0.6, 0.4).level(3.1)),
        one(|| {
            second(box_(s(b, "Canon in a cellar", "Mirror"), 1.0, 520.0, 0.72, 0.45, 0.35, 0.6), 0.0, 0.0, 0.3, 4.0, 0.75, 0.9)
                .echo("1/8 dot", 0.3, 0.15)
                .level(2.7)
        }),
        one(|| {
            dirt(
                second(box_(s(b, "Argument", "The question"), 0.0, 560.0, 0.85, 0.5, 0.35, 0.8), 1.0, -12.0, -0.2, 8.0, 0.9, 0.7),
                PEDAL,
                0.5,
                0.65,
                0.2,
            )
            .level(-8.6)
        }),
        one(|| {
            second(box_(s(b, "Slow phase", "Tunnel"), 0.0, 350.0, 0.8, 0.45, 0.4, 0.6), 0.0, 0.0, 0.05, 0.0, 1.0, 0.8)
                .p(&[(P::T_FINE, 14.0)])
                .fx(1, fx::PHASER, 0.25, 0.6, 0.5, 0.5)
                .level(1.9)
        }),
        one(|| {
            second(box_(s(b, "Floor and ceiling", "Every third"), 0.0, 240.0, 0.6, 0.5, 0.3, 0.7), 1.0, 24.0, 0.5, 2.0, 0.45, 0.6)
                .echo("1/8", 0.35, 0.2)
                .level(2.8)
        }),
    ]
}

fn deep() -> Vec<Preset> {
    let b = "Deep and round";
    vec![
        one(|| {
            box_(s(b, "Below the car park", "Low battery"), 1.0, 160.0, 0.45, 0.45, 0.4, 0.5).p(&[(P::SUB, 0.6), (P::KIND, 1.0)]).level(3.1)
        }),
        one(|| {
            box_(s(b, "Slow heavy water", "Slow lift"), 0.0, 210.0, 0.55, 0.5, 0.9, 0.5)
                .p(&[(P::KIND, 2.0), (P::SUB, 0.4), (P::FADE, 6.0)])
                .hall(1.8, 0.1)
                .level(-12.9)
        }),
        one(|| {
            box_(s(b, "Dub in the stairs", "Dry ice"), 1.0, 230.0, 0.5, 0.55, 0.3, 0.6)
                .p(&[(P::SUB, 0.5)])
                .echo("1/4 T", 0.5, 0.3)
                .hall(2.6, 0.14)
                .level(4.8)
        }),
        one(|| {
            box_(s(b, "Felt hammer", "Pendulum"), 0.3, 260.0, 0.3, 0.4, 0.2, 0.4)
                .p(&[(P::KIND, 2.0), (P::SUB, 0.3), (P::SWING, 0.4)])
                .level(-7.7)
        }),
        one(|| {
            box_(s(b, "Half asleep", "Old photograph"), 0.0, 280.0, 0.6, 0.35, 1.2, 0.4)
                .p(&[(P::ROW, sync("1/8")), (P::FADE, 9.0), (P::SLIDE, 0.2)])
                .chorus(0.25)
                .hall(2.4, 0.2)
                .level(3.6)
        }),
        one(|| {
            box_(s(b, "Two poles under", "Cold coffee"), 1.0, 220.0, 0.55, 0.5, 0.3, 0.5).p(&[(P::KIND, 3.0), (P::SUB, 0.5)]).level(-14.1)
        }),
        one(|| {
            box_(s(b, "Foundation", "Kneel"), 0.0, 140.0, 0.65, 0.6, 0.35, 0.6)
                .p(&[(P::KIND, 1.0), (P::SUB, 0.7), (P::A_DECAY, 0.35)])
                .level(2.0)
        }),
    ]
}

fn melodic() -> Vec<Preset> {
    let b = "Melodic";
    vec![
        one(|| {
            box_(s(b, "Green light", "Green light"), 0.0, 900.0, 0.55, 0.4, 0.5, 0.5).echo("1/8 dot", 0.4, 0.25).hall(1.8, 0.12).level(4.0)
        }),
        one(|| box_(s(b, "Coming home", "Coming home"), 1.0, 700.0, 0.6, 0.42, 0.6, 0.5).chorus(0.25).echo("1/8", 0.3, 0.18).level(4.5)),
        one(|| {
            box_(s(b, "Night swim", "Night swim"), 0.0, 520.0, 0.72, 0.4, 0.9, 0.5)
                .p(&[(P::SLIDE, 0.16), (P::FADE, 6.0)])
                .echo("1/4", 0.35, 0.22)
                .hall(2.6, 0.2)
                .level(2.6)
        }),
        one(|| box_(s(b, "Desert radio", "Sand and glass"), 0.0, 640.0, 0.8, 0.42, 0.4, 0.7).echo("1/8 dot", 0.35, 0.2).level(4.3)),
        one(|| {
            box_(s(b, "Hidden waltz", "Hidden waltz"), 1.0, 560.0, 0.66, 0.45, 0.45, 0.6)
                .p(&[(P::ROW, sync("1/8"))])
                .hall(2.0, 0.18)
                .level(4.3)
        }),
        one(|| {
            box_(s(b, "Five streets away", "Five on the floor"), 0.0, 680.0, 0.7, 0.4, 0.4, 0.55)
                .echo("1/8", 0.35, 0.2)
                .hall(2.2, 0.16)
                .level(5.7)
        }),
        one(|| {
            box_(s(b, "Neon corridor", "Neon corridor"), 0.0, 820.0, 0.62, 0.42, 0.35, 0.6)
                .p(&[(P::GATE, 0.4)])
                .chorus(0.2)
                .echo("1/16 T", 0.4, 0.18)
                .level(5.1)
        }),
        one(|| {
            box_(s(b, "Glass marbles", "Bubbles"), 1.0, 1200.0, 0.88, 0.35, 0.18, 0.5)
                .p(&[(P::ROOT, 48.0), (P::GATE, 0.3)])
                .echo("1/8 dot", 0.5, 0.3)
                .hall(2.4, 0.2)
                .level(9.6)
        }),
        one(|| {
            box_(s(b, "Two part conversation", "Thirty two"), 0.2, 600.0, 0.7, 0.45, 0.4, 0.6)
                .p(&[(P::PARTS, 2.0)])
                .echo("1/8 dot", 0.3, 0.16)
                .level(4.8)
        }),
    ]
}

fn moving() -> Vec<Preset> {
    let b = "On the move";
    vec![
        one(|| {
            box_(s(b, "Eight bars to the top", "Rolling sixteen"), 0.0, 240.0, 0.82, 0.45, 0.35, 0.8)
                .lfo(1, "Rise", Speed::Beat("4 bars"), &[])
                .link(LFO1, P::HZ, 0.35)
                .level(14.4)
        }),
        one(|| {
            box_(s(b, "Turning hands", "Hypnosis"), 0.0, 480.0, 0.75, 0.45, 0.35, 0.7)
                .lfo(1, "Sine", Speed::Hz(0.11), &[])
                .lfo(2, "Sine", Speed::Hz(0.17), &[(L::PHASE, 0.3)])
                .link(LFO1, P::HZ, 0.3)
                .link(LFO1 + 1, P::DECAY, 0.3)
                .link(LFO1 + 1, P::RES, 0.15)
                .level(4.8)
        }),
        one(|| {
            box_(s(b, "Never the same night", "Spare parts"), 0.0, 460.0, 0.78, 0.5, 0.35, 0.7)
                .p(&[(P::CHANGE, 0.45), (P::LOOSE, 0.4), (P::PARTS, 4.0)])
                .level(5.2)
        }),
        one(|| {
            box_(s(b, "Drunken sailor lost", "Snake"), 1.0, 500.0, 0.75, 0.45, 0.35, 0.6)
                .p(&[(P::WAY, 4.0)])
                .echo("1/8", 0.35, 0.18)
                .level(6.6)
        }),
        one(|| {
            box_(s(b, "There and back again", "Climbing the fence"), 0.0, 540.0, 0.72, 0.45, 0.3, 0.7)
                .p(&[(P::WAY, 2.0)])
                .echo("1/8 dot", 0.3, 0.16)
                .level(4.3)
        }),
        one(|| box_(s(b, "Any step you like", "Machine shop"), 0.3, 480.0, 0.8, 0.5, 0.28, 0.8).p(&[(P::WAY, 3.0)]).level(7.1)),
        one(|| box_(s(b, "Accents bend the pitch", "Teeth"), 0.0, 440.0, 0.8, 0.45, 0.3, 0.9).link(ACC, P::TUNE, 0.12).level(1.0)),
        one(|| {
            box_(s(b, "Biting its own tail", "Late tram"), 0.0, 520.0, 0.86, 0.4, 0.35, 0.7)
                .p(&[(P::BITE, 0.6)])
                .lfo(1, "Triangle", Speed::Beat("2 bars"), &[])
                .link(LFO1, P::BITE, 0.4)
                .level(5.1)
        }),
        one(|| {
            dirt(box_(s(b, "Dirt comes and goes", "Basement, 4 a.m."), 0.0, 460.0, 0.8, 0.5, 0.35, 0.8), PEDAL, 0.5, 0.65, 0.3)
                .lfo(1, "Sine", Speed::Beat("2 bars"), &[])
                .link(LFO1, P::MIX, 0.5)
                .link(LFO1, P::GAIN, 0.25)
                .level(-11.2)
        }),
        one(|| {
            box_(s(b, "Singing by itself", "Dry ice"), 0.0, 380.0, 0.97, 0.45, 0.6, 0.7)
                .p(&[(P::SING, 1.0), (P::BY_KEY, 1.0)])
                .echo("1/4 T", 0.45, 0.25)
                .hall(2.2, 0.16)
                .level(7.6)
        }),
        one(|| {
            box_(s(b, "Chopped cable", "Tunnel"), 1.0, 700.0, 0.7, 0.4, 0.4, 0.6)
                .fx(1, fx::CHOP, 0.6, 0.7, 0.2, 1.0)
                .echo("1/8 dot", 0.35, 0.18)
                .level(5.7)
        }),
    ]
}

fn keys() -> Vec<Preset> {
    let b = "For the keys";
    let k = |name: &str| Sound::new(&LAYOUT, b, name).p(&[(P::RUN, 0.0)]);
    vec![
        one(|| box_(k("Silver bass"), 0.0, 400.0, 0.6, 0.55, 0.4, 0.6).level(7.2)),
        one(|| box_(k("Square bass"), 1.0, 320.0, 0.55, 0.5, 0.35, 0.6).p(&[(P::SUB, 0.3)]).level(6.0)),
        one(|| box_(k("Squelch at the fingertips"), 0.0, 460.0, 0.88, 0.7, 0.5, 0.8).link(src::VEL, P::DEPTH, 0.25).level(7.5)),
        one(|| {
            dirt(box_(k("Fuzz lead"), 0.0, 1400.0, 0.7, 0.3, 0.8, 0.6), FUZZ, 0.6, 0.65, 0.0)
                .p(&[(P::FADE, 10.0), (P::SLIDE, 0.08)])
                .echo("1/8 dot", 0.35, 0.2)
                .level(-8.9)
        }),
        one(|| {
            box_(k("Many small boxes"), 0.0, 900.0, 0.5, 0.45, 0.7, 0.4)
                .p(&[(P::MODE, 0.0), (P::COUNT, 5.0), (P::FADE, 6.0), (P::RELEASE, 0.3)])
                .chorus(0.35)
                .hall(2.0, 0.18)
                .level(-2.7)
        }),
        one(|| {
            second(box_(k("Wide pluck"), 0.0, 520.0, 0.62, 0.65, 0.22, 0.5), 0.0, 12.0, 0.2, 0.0, 0.6, 0.7)
                .p(&[(P::MODE, 0.0), (P::COUNT, 4.0), (P::FADE, 0.5), (P::RELEASE, 0.25)])
                .echo("1/8", 0.35, 0.2)
                .level(0.0)
        }),
        one(|| {
            box_(k("Whistle on a wire"), 1.0, 700.0, 1.0, 0.0, 1.0, 0.3)
                .p(&[(P::SING, 1.0), (P::BY_KEY, 1.0), (P::FADE, 10.0), (P::SLIDE, 0.12)])
                .lfo(1, "Sine", Speed::Hz(5.2), &[(L::FADE, 0.5)])
                .link(LFO1, P::TUNE, 0.006)
                .hall(2.4, 0.2)
                .level(6.2)
        }),
        one(|| {
            dirt(box_(k("Broken bass guitar"), 0.35, 520.0, 0.4, 0.45, 0.5, 0.5), WARM, 0.6, 0.55, 0.2)
                .p(&[(P::KIND, 2.0), (P::FADE, 2.6)])
                .env(1, 0.0, 0.06, 0.0, 0.05)
                .link(ENV1, P::TUNE, 0.05)
                .level(-16.5)
        }),
    ]
}

/// A sound of the second round for playing by hand: the pattern stays silent.
fn hand(bank: &str, name: &str) -> Sound {
    Sound::new(&LAYOUT, bank, name).p(&[(P::RUN, 0.0)])
}

const EDGE: usize = 8;
const ZIGZAG: usize = 9;
const WRAPPED: usize = 10;
const GAP: usize = 13;
const HALF: usize = 14;
const SQUARE: usize = 18;

/// The sounds of the second round.
fn more() -> Vec<Preset> {
    let mut out = more_patterns();
    out.extend(plucks());
    out.extend(reeses());
    out
}

fn more_patterns() -> Vec<Preset> {
    let b = "Silver classics";
    let mut out = vec![
        one(|| box_(s(b, "Deep diodes", "Deep roller"), 0.0, 360.0, 0.72, 0.5, 0.3, 0.8).p(&[(P::KIND, 1.0)]).level(3.9)),
        one(|| box_(s(b, "Transistor box", "Phonk run"), 0.0, 620.0, 0.6, 0.55, 0.2, 0.7).p(&[(P::KIND, 2.0)]).level(-10.1)),
        one(|| {
            box_(s(b, "Two poles, wide open", "Garage skip"), 1.0, 1500.0, 0.5, 0.35, 0.15, 0.6)
                .p(&[(P::KIND, 3.0), (P::WIDTH, 0.3)])
                .level(-11.5)
        }),
        one(|| box_(s(b, "Scream box", "Long tension"), 0.0, 300.0, 0.9, 0.8, 1.6, 1.0).p(&[(P::KIND, 4.0), (P::FADE, 8.0)]).level(-17.3)),
        one(|| {
            box_(s(b, "Narrow square", "Trance roll"), 1.0, 700.0, 0.66, 0.4, 0.14, 0.5).p(&[(P::WIDTH, 0.12), (P::GATE, 0.35)]).level(8.9)
        }),
    ];
    let b = "Dirty floor";
    out.extend([
        one(|| dirt(box_(s(b, "Half of every wave", "Afro pulse"), 0.0, 500.0, 0.7, 0.55, 0.3, 0.8), HALF, 0.8, 0.7, 0.3).level(-4.3)),
        one(|| {
            dirt(box_(s(b, "Zigzag", "Chicken scratch"), 0.0, 460.0, 0.84, 0.5, 0.22, 0.8), ZIGZAG, 0.7, 0.8, 0.35)
                .echo("1/16", 0.35, 0.15)
                .level(-5.0)
        }),
        one(|| {
            dirt(box_(s(b, "Wrapped around", "Phonk run"), 0.5, 380.0, 0.8, 0.6, 0.4, 0.9), WRAPPED, 0.85, 0.55, 0.45)
                .fx(1, fx::BANDS, 0.6, 0.4, 0.6, 0.7)
                .level(-2.6)
        }),
        one(|| dirt(box_(s(b, "Cold solder", "Half-time crawl"), 1.0, 640.0, 0.55, 0.45, 0.5, 0.7), GAP, 0.8, 0.75, 0.0).level(2.4)),
        one(|| {
            dirt(box_(s(b, "Edge of the table", "Deep roller"), 0.0, 260.0, 0.9, 0.65, 0.18, 1.0), EDGE, 0.75, 0.5, 0.3)
                .fx(1, fx::ROOM, 0.7, 0.7, 0.3, 0.3)
                .level(-6.7)
        }),
        one(|| {
            dirt(box_(s(b, "Nothing but corners", "Trance roll"), 0.0, 900.0, 0.4, 0.3, 0.3, 0.5), SQUARE, 0.9, 0.6, 0.0)
                .fx(1, fx::LOW, 0.45, 0.6, 0.4, 1.0)
                .lfo(1, "Sine", Speed::Beat("2 bars"), &[])
                .link(LFO1, P::TONE, 0.35)
                .level(-11.6)
        }),
    ]);
    let b = "Two boxes";
    out.extend([
        one(|| {
            second(box_(s(b, "Octaves, one step late", "Afro pulse"), 0.0, 380.0, 0.7, 0.5, 0.3, 0.7), 1.0, 12.0, 0.4, 1.0, 0.7, 1.0)
                .hall(1.4, 0.12)
                .level(4.5)
        }),
        one(|| {
            dirt(
                second(
                    box_(s(b, "Saw above, square below", "Half-time crawl"), 0.0, 800.0, 0.6, 0.5, 0.5, 0.7),
                    1.0,
                    -12.0,
                    -0.5,
                    0.0,
                    1.0,
                    0.0,
                ),
                WARM,
                0.6,
                0.6,
                0.0,
            )
            .level(-11.6)
        }),
        one(|| {
            second(box_(s(b, "Sevenths in the dark", "Two bar answer"), 1.0, 340.0, 0.62, 0.45, 0.35, 0.5), 1.0, 10.0, 0.1, 0.0, 0.55, 0.9)
                .echo("1/8 dot", 0.45, 0.28)
                .hall(2.6, 0.2)
                .level(5.3)
        }),
    ]);
    let b = "Deep and round";
    out.extend([
        one(|| {
            box_(s(b, "Half-time crawl", "Half-time crawl"), 0.0, 120.0, 0.35, 0.45, 0.6, 0.6)
                .p(&[(P::SUB, 1.0), (P::KIND, 3.0), (P::SLIDE, 0.18)])
                .level(-16.3)
        }),
        one(|| {
            dirt(box_(s(b, "Garage skip", "Garage skip"), 1.0, 200.0, 0.4, 0.5, 0.16, 0.6), WARM, 0.35, 0.5, 0.0)
                .p(&[(P::SUB, 0.8), (P::SWING, 0.45), (P::GATE, 0.4)])
                .level(-4.6)
        }),
        one(|| {
            box_(s(b, "Warm log", "Afro pulse"), 0.6, 170.0, 0.6, 0.7, 0.1, 0.5)
                .p(&[(P::KIND, 2.0), (P::SUB, 0.6), (P::FADE, 0.4)])
                .env(1, 0.0, 0.07, 0.0, 0.05)
                .link(ENV1, P::TUNE, 0.16)
                .level(-10.0)
        }),
    ]);
    let b = "Melodic";
    out.extend([
        one(|| {
            box_(s(b, "Two bar answer", "Two bar answer"), 0.0, 1100.0, 0.45, 0.35, 0.7, 0.5)
                .p(&[(P::ROOT, 48.0), (P::FADE, 4.0)])
                .chorus(0.4)
                .echo("1/4", 0.35, 0.25)
                .level(3.9)
        }),
        one(|| {
            box_(s(b, "Rolling to the coast", "Trance roll"), 0.0, 760.0, 0.5, 0.5, 0.16, 0.4)
                .p(&[(P::ROOT, 48.0)])
                .lfo(1, "Triangle", Speed::Beat("4 bars"), &[])
                .link(LFO1, P::HZ, 0.35)
                .echo("1/8 dot", 0.45, 0.3)
                .hall(3.0, 0.22)
                .level(4.7)
        }),
        one(|| {
            box_(s(b, "Music box with a motor", "Hidden waltz"), 1.0, 2400.0, 0.3, 0.25, 0.1, 0.4)
                .p(&[(P::ROOT, 60.0), (P::GATE, 0.2), (P::FADE, 0.4), (P::RELEASE, 0.4)])
                .echo("1/8 T", 0.5, 0.35)
                .hall(3.4, 0.3)
                .level(0.0)
        }),
    ]);
    let b = "On the move";
    out.extend([
        one(|| {
            box_(s(b, "Filter in steps", "Trance roll"), 0.0, 420.0, 0.8, 0.3, 0.3, 0.6)
                .lfo_steps(1, &[0.2, 0.9, 0.4, 0.7, 0.1, 1.0, 0.5, 0.3], "2 bars")
                .link(LFO1, P::HZ, 0.45)
                .level(7.3)
        }),
        one(|| {
            box_(s(b, "Saw turns to square", "Deep roller"), 0.5, 560.0, 0.65, 0.45, 0.3, 0.7)
                .lfo(1, "Sine", Speed::Beat("1 bar"), &[])
                .lfo(2, "Triangle", Speed::Beat("4 bars"), &[])
                .link(LFO1, P::WAVE, 0.5)
                .link(LFO1 + 1, P::WIDTH, 0.4)
                .chorus(0.2)
                .level(4.3)
        }),
        one(|| {
            box_(s(b, "Vowels on a belt", "Phonk run"), 0.0, 1600.0, 0.3, 0.3, 0.3, 0.7)
                .fx(1, fx::BAND, 0.4, 0.75, 0.4, 0.9)
                .lfo(1, "Bounce", Speed::Beat("1/2"), &[])
                .link(LFO1, P::HZ, 0.3)
                .link(LFO1, P::RES, 0.4)
                .level(-0.3)
        }),
        one(|| {
            dirt(box_(s(b, "Slowly falling apart", "Machine shop"), 0.0, 700.0, 0.78, 0.45, 0.3, 0.8), CONVERTER, 0.3, 0.8, 0.0)
                .p(&[(P::CHANGE, 0.3), (P::LATE, 0.35)])
                .lfo(1, "Rise", Speed::Beat("4 bars"), &[])
                .link(LFO1, P::GAIN, 0.4)
                .level(4.7)
        }),
    ]);
    let b = "For the keys";
    out.extend([
        one(|| {
            box_(hand(b, "Sliding low end"), 0.0, 260.0, 0.3, 0.3, 0.8, 0.4)
                .p(&[(P::GLIDE_ALL, 1.0), (P::SLIDE, 0.14), (P::SUB, 0.9), (P::FADE, 5.0)])
                .level(-1.1)
        }),
        one(|| {
            second(box_(hand(b, "Slow choir of boxes"), 0.2, 600.0, 0.3, 0.2, 2.0, 0.2), 0.3, 0.0, 0.2, 0.0, 0.9, 0.9)
                .p(&[(P::MODE, 0.0), (P::COUNT, 5.0), (P::ATTACK, 0.18), (P::FADE, 9.0), (P::RELEASE, 0.9), (P::T_FINE, 11.0)])
                .chorus(0.5)
                .hall(3.6, 0.35)
                .level(-6.0)
        }),
    ]);
    out
}

fn plucks() -> Vec<Preset> {
    let b = "Pluck basses";
    vec![
        one(|| box_(hand(b, "Silver pluck"), 0.0, 260.0, 0.25, 0.75, 0.16, 0.5).p(&[(P::FADE, 0.45), (P::RELEASE, 0.05)]).level(8.4)),
        one(|| {
            box_(hand(b, "Hollow pluck"), 1.0, 340.0, 0.3, 0.6, 0.2, 0.5)
                .p(&[(P::FADE, 0.55), (P::SUB, 0.5), (P::RELEASE, 0.06)])
                .level(4.2)
        }),
        one(|| {
            box_(hand(b, "Wet squelch pluck"), 0.0, 300.0, 0.95, 0.75, 0.24, 0.8)
                .p(&[(P::FADE, 0.7), (P::BY_KEY, 0.5)])
                .link(src::VEL, P::DEPTH, 0.3)
                .level(10.0)
        }),
        one(|| {
            box_(hand(b, "Soft thumb pluck"), 0.8, 210.0, 0.1, 0.4, 0.3, 0.3)
                .p(&[(P::KIND, 3.0), (P::ATTACK, 0.008), (P::FADE, 0.8), (P::RELEASE, 0.12), (P::SUB, 0.7)])
                .level(-10.0)
        }),
        one(|| dirt(box_(hand(b, "Fuzzy pluck"), 0.0, 420.0, 0.5, 0.65, 0.14, 0.6), FUZZ, 0.6, 0.6, 0.4).p(&[(P::FADE, 0.4)]).level(-5.3)),
        one(|| {
            second(box_(hand(b, "Octave pluck"), 0.0, 460.0, 0.4, 0.6, 0.18, 0.5), 1.0, 12.0, 0.3, 0.0, 0.8, 0.5)
                .p(&[(P::FADE, 0.4), (P::RELEASE, 0.06)])
                .level(7.3)
        }),
        one(|| {
            second(box_(hand(b, "Fifths on a string"), 0.0, 700.0, 0.35, 0.55, 0.26, 0.5), 0.0, 7.0, 0.15, 0.0, 0.8, 1.0)
                .p(&[(P::MODE, 0.0), (P::COUNT, 4.0), (P::FADE, 0.6), (P::RELEASE, 0.3)])
                .echo("1/8 dot", 0.45, 0.3)
                .hall(1.6, 0.15)
                .level(-3.1)
        }),
        one(|| {
            box_(hand(b, "Knock pluck"), 0.3, 160.0, 0.55, 0.9, 0.05, 0.7)
                .p(&[(P::SUB, 1.0), (P::NOISE, 0.35), (P::FADE, 0.22)])
                .env(1, 0.0, 0.03, 0.0, 0.03)
                .link(ENV1, P::TUNE, 0.25)
                .level(9.4)
        }),
        one(|| {
            box_(hand(b, "Slow closing pluck"), 0.0, 500.0, 0.45, 0.6, 1.3, 0.4)
                .p(&[(P::KIND, 2.0), (P::FADE, 2.4), (P::RELEASE, 0.35)])
                .chorus(0.2)
                .level(-8.4)
        }),
        one(|| {
            dirt(box_(hand(b, "Struck metal pluck"), 1.0, 900.0, 0.7, 0.5, 0.1, 0.6), OVERTONES, 0.9, 0.85, 0.2)
                .p(&[(P::BITE, 0.8), (P::FADE, 0.6), (P::RELEASE, 0.2)])
                .level(11.8)
        }),
        one(|| {
            box_(hand(b, "Pluck under glass"), 1.0, 1800.0, 0.2, 0.35, 0.09, 0.4)
                .p(&[(P::WIDTH, 0.22), (P::MODE, 0.0), (P::COUNT, 6.0), (P::FADE, 0.35), (P::RELEASE, 0.5)])
                .fx(1, fx::SHIMMER, 0.5, 0.4, 0.5, 0.25)
                .echo("1/8", 0.3, 0.2)
                .level(-2.6)
        }),
        one(|| {
            dirt(box_(hand(b, "Rubber band pluck"), 0.0, 380.0, 0.8, 0.4, 0.12, 0.7), UNDER, 0.6, 0.6, 0.2)
                .p(&[(P::KIND, 1.0), (P::FADE, 0.5)])
                .env(1, 0.0, 0.18, 0.0, 0.05)
                .link(ENV1, P::HZ, -0.3)
                .level(5.0)
        }),
    ]
}

fn reeses() -> Vec<Preset> {
    let b = "Reese basses";
    // Two saws a little apart, held, with the filter almost still.
    let r = |name: &str, hz: f32, res: f32, fine: f32, apart: f32| {
        second(box_(hand(b, name), 0.0, hz, res, 0.0, 2.0, 0.2), 0.0, 0.0, 0.0, 0.0, 1.0, apart).p(&[
            (P::T_FINE, fine),
            (P::FADE, 10.0),
            (P::RELEASE, 0.08),
            (P::SLIDE, 0.07),
        ])
    };
    vec![
        one(|| r("Two saws, close", 1100.0, 0.1, 12.0, 0.3).level(-5.8)),
        one(|| r("Black water", 240.0, 0.2, 22.0, 0.4).p(&[(P::SUB, 0.7), (P::KIND, 2.0)]).level(-12.4)),
        one(|| {
            dirt(r("Teeth of the saw", 900.0, 0.25, 28.0, 0.6), PEDAL, 0.65, 0.65, 0.35)
                .lfo(1, "Sine", Speed::Hz(0.23), &[])
                .link(LFO1, P::TONE, 0.25)
                .level(-17.6)
        }),
        one(|| r("Slow sweep", 420.0, 0.45, 18.0, 0.8).lfo(1, "Triangle", Speed::Beat("2 bars"), &[]).link(LFO1, P::HZ, 0.4).level(-0.2)),
        one(|| r("Octave below, detuned", 700.0, 0.15, 16.0, 0.5).p(&[(P::T_SEMI, -12.0), (P::T_WAVE, 0.8), (P::KIND, 3.0)]).level(-16.0)),
        one(|| r("Phaser on two saws", 2200.0, 0.1, 9.0, 0.7).fx(1, fx::PHASER, 0.2, 0.85, 0.7, 0.8).level(-6.1)),
        one(|| {
            r("Hollow comb", 1600.0, 0.1, 20.0, 0.6)
                .fx(1, fx::COMB, 0.35, 0.7, 0.4, 0.6)
                .lfo(1, "Sine", Speed::Hz(0.31), &[])
                .link(LFO1, P::HZ, 0.2)
                .level(-5.4)
        }),
        one(|| {
            dirt(r("Neuro stack", 1300.0, 0.5, 34.0, 0.7), STACK, 0.6, 0.7, 0.4)
                .fx(1, fx::BANDS, 0.7, 0.5, 0.6, 0.8)
                .lfo(1, "Bounce", Speed::Beat("1/2"), &[])
                .link(LFO1, P::HZ, 0.45)
                .level(-8.5)
        }),
        one(|| r("Aeroplane overhead", 1500.0, 0.2, 14.0, 1.0).fx(1, fx::FLANGER, 0.12, 0.9, 0.8, 0.7).hall(2.0, 0.12).level(-2.8)),
        one(|| {
            r("Breathing with the kick", 800.0, 0.2, 24.0, 0.8)
                .lfo(1, "Pump", Speed::Beat("1/4"), &[])
                .link(LFO1, P::HZ, 0.35)
                .link(LFO1, P::LEVEL, 0.12)
                .level(-6.9)
        }),
        one(|| {
            dirt(r("Folded in half", 520.0, 0.3, 30.0, 0.5), FOLD, 0.6, 0.6, 0.3)
                .p(&[(P::ATTACK, 0.05), (P::GLIDE_ALL, 1.0), (P::SLIDE, 0.2)])
                .level(-18.6)
        }),
        one(|| {
            r("Wide as a motorway", 1900.0, 0.1, 40.0, 1.0)
                .p(&[(P::MODE, 0.0), (P::COUNT, 3.0), (P::RELEASE, 0.4)])
                .fx(1, fx::COPIES, 0.4, 0.6, 0.5, 0.6)
                .hall(2.4, 0.18)
                .level(-10.4)
        }),
    ]
}

/// Sounds of one bank stand together, the newer ones behind the older ones.
fn together(mut all: Vec<Preset>) -> Vec<Preset> {
    let mut banks: Vec<String> = Vec::new();
    for p in &all {
        if !banks.contains(&p.bank) {
            banks.push(p.bank.clone());
        }
    }
    all.sort_by_key(|p| banks.iter().position(|b| *b == p.bank));
    all
}

//! The sounds of Chipwright.

use super::face::pack;
use super::sound::{WAVE_NAMES, chip};
use super::track::{self, TABLES};
use super::{ENV1, LAYOUT, LFO1, LIST_TABLES, P, T, track_at};
use crate::kit::chain::fx;
use crate::kit::lfo::L;
use crate::kit::sound::{Sound, Speed, one};
use crate::kit::synth::src;
use wright_core::Preset;

fn s(bank: &str, name: &str) -> Sound {
    Sound::new(&LAYOUT, bank, name)
}

/// Switches a track on. The numbers are loudness and place.
fn tr(x: Sound, k: usize, chip: usize, level: f32, pan: f32, v: &[(T, f32)]) -> Sound {
    let at = track_at(k - 1);
    x.group(at, &[(T::ON, 1.0), (T::CHIP, chip as f32), (T::LEVEL, level), (T::PAN, pan)]).group(at, v)
}

const LOUD: usize = 0;
const NOTES: usize = 1;
const WIDTH: usize = 2;
const BEND: usize = 3;

/// A list of numbers for a track, with the step it goes back to or -1.
fn li(x: Sound, k: usize, which: usize, steps: &[f32], back: f32) -> Sound {
    x.array(LIST_TABLES[k - 1][which], pack(steps, back))
}

fn wave(name: &str) -> f32 {
    WAVE_NAMES.iter().position(|w| *w == name).unwrap_or_else(|| panic!("there is no wave {name:?}")) as f32
}

/// A pattern: one line of 32 fields for each track.
fn part(x: Sound, n: usize, lines: [&str; 4]) -> Sound {
    let mut p = track::empty();
    for (k, line) in lines.iter().enumerate() {
        track::write(&mut p, k, line);
    }
    x.array(TABLES[n - 1], p)
}

fn runs(x: Sound, order: &[f32], rows: f32) -> Sound {
    x.p(&[(P::RUN, 2.0), (P::PARTS, order.len() as f32), (P::LENGTH, rows)])
        .array(track::ORDER_TABLE, order.iter().map(|k| k - 1.0).collect())
}

/// The usual band: tune, chords, bass and drums.
fn band(name: &str) -> Sound {
    let x = tr(
        s("Songs", name),
        1,
        chip::PULSE,
        0.8,
        -0.15,
        &[(T::DUTY, 0.25), (T::DECAY, 0.35), (T::SUSTAIN, 0.45), (T::RELEASE, 0.08), (T::VIB, 0.3), (T::VIB_WAIT, 0.18)],
    );
    let x = tr(x, 2, chip::PULSE, 0.6, 0.3, &[(T::DUTY, 0.125), (T::DECAY, 0.5), (T::SUSTAIN, 0.4), (T::RELEASE, 0.05)]);
    let x = tr(x, 3, chip::STAIRS, 0.95, 0.0, &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.01)]);
    tr(x, 4, chip::DRUMS, 0.9, 0.0, &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.3)]).p(&[(P::TOUCH, 0.8)])
}

pub fn all() -> Vec<Preset> {
    [leads(), songs(), basses(), chords(), plucks(), drums(), pads(), games()].concat()
}

fn leads() -> Vec<Preset> {
    let b = "Leads";
    vec![
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Hero of the forest"),
                        1,
                        chip::PULSE,
                        0.85,
                        -0.2,
                        &[(T::DUTY, 0.25), (T::DECAY, 0.4), (T::SUSTAIN, 0.65), (T::RELEASE, 0.12), (T::VIB, 0.35), (T::VIB_WAIT, 0.25)],
                    ),
                    2,
                    chip::PULSE,
                    0.45,
                    0.3,
                    &[(T::DUTY, 0.5), (T::FINE, 8.0), (T::SUSTAIN, 0.6), (T::RELEASE, 0.12), (T::VIB, 0.3), (T::VIB_WAIT, 0.25)],
                ),
                1,
                WIDTH,
                &[1.0, 1.0, 2.0, 2.0, 4.0, 2.0],
                -1.0,
            )
            .echo("1/8 dot", 0.3, 0.22)
            .level(0.2)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Quick thumb"),
                        1,
                        chip::PULSE,
                        0.9,
                        0.0,
                        &[(T::DUTY, 0.5), (T::SUSTAIN, 0.7), (T::RELEASE, 0.05), (T::VIB, 0.4), (T::VIB_HZ, 7.0), (T::VIB_WAIT, 0.2)],
                    ),
                    1,
                    NOTES,
                    &[12.0, 0.0],
                    -1.0,
                ),
                1,
                LOUD,
                &[15.0, 15.0, 12.0, 11.0, 10.0],
                -1.0,
            )
            .solo(1.0, 0.0)
            .level(4.7)
        }),
        one(|| {
            tr(
                tr(
                    tr(
                        s(b, "Home champion"),
                        1,
                        chip::WIDE,
                        0.8,
                        0.0,
                        &[(T::FILTER, 1.0), (T::DUTY, 0.4), (T::SUSTAIN, 0.8), (T::RELEASE, 0.15), (T::VIB, 0.3)],
                    ),
                    2,
                    chip::SAW,
                    0.75,
                    -0.2,
                    &[(T::FILTER, 1.0), (T::FINE, 7.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.15), (T::VIB, 0.3)],
                ),
                3,
                chip::SAW,
                0.6,
                0.2,
                &[(T::FILTER, 1.0), (T::FINE, -7.0), (T::OCTAVE, -1.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.15)],
            )
            .p(&[(P::HZ, 900.0), (P::RES, 0.55), (P::BY_ENV, 0.45), (P::BY_KEY, 0.5), (P::PUSH, 0.4), (P::BOX, 3.0), (P::STEPPED, 0.0)])
            .env(1, 0.002, 0.5, 0.35, 0.2)
            .lfo(1, "Triangle", Speed::Hz(0.7), &[])
            .link(LFO1, track_at(0) + T::DUTY as usize, 0.3)
            .solo(2.0, 0.05)
            .echo("1/8", 0.35, 0.2)
            .level(-1.3)
        }),
        one(|| {
            tr(
                tr(s(b, "Torn metal"), 1, chip::TRIANGLE, 0.25, 0.0, &[(T::OCTAVE, 1.0), (T::SEMI, 7.0)]),
                2,
                chip::SAW,
                0.9,
                0.0,
                &[(T::SYNC, 1.0), (T::SLIDE, 0.0), (T::SEMI, 7.0), (T::SUSTAIN, 0.9), (T::RELEASE, 0.1), (T::VIB, 0.3)],
            )
            .env(1, 0.001, 0.7, 0.25, 0.3)
            .link(ENV1, track_at(1) + T::SEMI as usize, 0.5)
            .link(src::WHEEL, track_at(1) + T::SEMI as usize, 0.4)
            .p(&[(P::STEPPED, 0.0), (P::BOX, 3.0)])
            .solo(1.0, 0.0)
            .echo("1/8 dot", 0.3, 0.2)
            .level(6.5)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Pocket whistle"),
                    1,
                    chip::WAVE,
                    0.9,
                    0.0,
                    &[
                        (T::WAVE, wave("Soft lead")),
                        (T::OCTAVE, 1.0),
                        (T::ATTACK, 0.02),
                        (T::SUSTAIN, 0.85),
                        (T::RELEASE, 0.1),
                        (T::VIB, 0.45),
                        (T::VIB_HZ, 5.5),
                        (T::VIB_WAIT, 0.3),
                    ],
                ),
                1,
                BEND,
                &[-60.0, -30.0, -10.0, 0.0],
                -1.0,
            )
            .p(&[(P::BOX, 2.0)])
            .solo(2.0, 0.04)
            .level(3.4)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Glass cannon"),
                    1,
                    chip::FM2,
                    0.85,
                    -0.1,
                    &[
                        (T::RATIO, 3.0),
                        (T::INDEX, 0.55),
                        (T::FADE, 0.5),
                        (T::BACK, 0.3),
                        (T::SUSTAIN, 0.75),
                        (T::RELEASE, 0.2),
                        (T::VIB, 0.3),
                    ],
                ),
                2,
                chip::PULSE,
                0.35,
                0.2,
                &[(T::DUTY, 0.125), (T::FINE, 6.0), (T::SUSTAIN, 0.5), (T::RELEASE, 0.2)],
            )
            .link(src::VEL, track_at(0) + T::INDEX as usize, 0.25)
            .echo("1/8", 0.3, 0.2)
            .level(-0.2)
        }),
        one(|| {
            li(
                tr(
                    tr(s(b, "Racing colours"), 1, chip::ARCADE, 0.8, -0.3, &[(T::DUTY, 0.9), (T::SUSTAIN, 0.8), (T::RELEASE, 0.08)]),
                    2,
                    chip::ARCADE,
                    0.8,
                    0.3,
                    &[(T::FINE, 10.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.08)],
                ),
                2,
                NOTES,
                &[12.0, 7.0, 0.0],
                -1.0,
            )
            .p(&[(P::BOX, 4.0)])
            .chorus(0.3)
            .level(-2.8)
        }),
        one(|| {
            tr(
                s(b, "Growl of the cave"),
                1,
                chip::WAVE,
                0.95,
                0.0,
                &[(T::WAVE, wave("Growl")), (T::OCTAVE, -1.0), (T::FILTER, 1.0), (T::SUSTAIN, 0.9), (T::RELEASE, 0.1), (T::VIB, 0.2)],
            )
            .p(&[(P::KIND, 1.0), (P::HZ, 500.0), (P::RES, 0.6), (P::PUSH, 0.6), (P::STEPPED, 0.0)])
            .lfo(1, "Sine", Speed::Beat("1/8"), &[])
            .link(LFO1, P::HZ, 0.35)
            .solo(2.0, 0.08)
            .level(4.2)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Duet for two pulses"),
                        1,
                        chip::PULSE,
                        0.75,
                        -0.35,
                        &[(T::DUTY, 0.125), (T::SUSTAIN, 0.6), (T::RELEASE, 0.15), (T::VIB, 0.3)],
                    ),
                    2,
                    chip::PULSE,
                    0.65,
                    0.35,
                    &[(T::DUTY, 0.25), (T::SEMI, 4.0), (T::SUSTAIN, 0.6), (T::RELEASE, 0.15), (T::VIB, 0.3)],
                ),
                2,
                NOTES,
                &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
                0.0,
            )
            .echo("1/4", 0.25, 0.18)
            .level(3.2)
        }),
        one(|| {
            li(
                tr(s(b, "One bit singer"), 1, chip::BIT, 0.9, 0.0, &[(T::DUTY, 0.2), (T::SUSTAIN, 0.9), (T::RELEASE, 0.03)]),
                1,
                WIDTH,
                &[1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 2.0],
                0.0,
            )
            .p(&[(P::BOX, 5.0), (P::TOUCH, 0.0)])
            .solo(1.0, 0.0)
            .level(-1.4)
        }),
        one(|| {
            tr(
                tr(s(b, "Ringing sword"), 1, chip::WIDE, 0.05, 0.0, &[(T::SEMI, 5.0), (T::OCTAVE, 1.0), (T::SUSTAIN, 1.0)]),
                2,
                chip::TRIANGLE,
                0.95,
                0.0,
                &[(T::RING, 1.0), (T::DECAY, 1.2), (T::SUSTAIN, 0.3), (T::RELEASE, 0.4), (T::VIB, 0.2)],
            )
            .p(&[(P::STEPPED, 0.0)])
            .hall(2.0, 0.2)
            .level(0.8)
        }),
    ]
}

fn basses() -> Vec<Preset> {
    let b = "Basses";
    vec![
        one(|| {
            tr(s(b, "Stairs down"), 1, chip::STAIRS, 1.0, 0.0, &[(T::OCTAVE, -1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.02)])
                .p(&[(P::BOX, 1.0)])
                .solo(1.0, 0.0)
                .level(-0.7)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Slap of the pocket"),
                    1,
                    chip::WAVE,
                    1.0,
                    0.0,
                    &[(T::WAVE, wave("Bass")), (T::OCTAVE, -1.0), (T::DECAY, 0.35), (T::SUSTAIN, 0.4), (T::RELEASE, 0.05)],
                ),
                1,
                NOTES,
                &[12.0, 0.0],
                -1.0,
            )
            .solo(1.0, 0.0)
            .p(&[(P::SQUASH, 0.4)])
            .level(2.8)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Home sweet bass"),
                    1,
                    chip::WIDE,
                    0.9,
                    0.0,
                    &[(T::OCTAVE, -1.0), (T::FILTER, 1.0), (T::DUTY, 0.35), (T::DECAY, 0.4), (T::SUSTAIN, 0.6), (T::RELEASE, 0.06)],
                ),
                2,
                chip::SAW,
                0.8,
                0.0,
                &[(T::OCTAVE, -2.0), (T::FILTER, 1.0), (T::FINE, 5.0), (T::DECAY, 0.4), (T::SUSTAIN, 0.6), (T::RELEASE, 0.06)],
            )
            .p(&[(P::HZ, 220.0), (P::RES, 0.6), (P::BY_ENV, 0.55), (P::PUSH, 0.5), (P::BOX, 3.0), (P::STEPPED, 0.0)])
            .env(1, 0.001, 0.22, 0.1, 0.1)
            .solo(1.0, 0.0)
            .level(-3.5)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Octave jumper"),
                        1,
                        chip::PULSE,
                        0.9,
                        0.0,
                        &[(T::OCTAVE, -1.0), (T::DUTY, 0.25), (T::SUSTAIN, 0.8), (T::RELEASE, 0.03), (T::SPEED, 4.0)],
                    ),
                    2,
                    chip::STAIRS,
                    0.8,
                    0.0,
                    &[(T::OCTAVE, -2.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.03)],
                ),
                1,
                NOTES,
                &[0.0, 12.0],
                0.0,
            )
            .solo(1.0, 0.0)
            .level(-0.2)
        }),
        one(|| {
            tr(
                s(b, "Rubber operator"),
                1,
                chip::FM2,
                1.0,
                0.0,
                &[
                    (T::OCTAVE, -1.0),
                    (T::RATIO, 1.0),
                    (T::INDEX, 0.75),
                    (T::FADE, 0.16),
                    (T::BACK, 0.35),
                    (T::DECAY, 0.8),
                    (T::SUSTAIN, 0.6),
                    (T::RELEASE, 0.06),
                ],
            )
            .link(src::VEL, track_at(0) + T::INDEX as usize, 0.2)
            .p(&[(P::STEPPED, 0.0)])
            .solo(1.0, 0.0)
            .level(1.9)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Buzzing engine"),
                    1,
                    chip::NOISE,
                    0.9,
                    0.0,
                    &[(T::DUTY, 0.9), (T::OCTAVE, -1.0), (T::SUSTAIN, 0.9), (T::RELEASE, 0.05)],
                ),
                1,
                LOUD,
                &[15.0, 13.0, 11.0, 13.0],
                0.0,
            )
            .solo(1.0, 0.0)
            .p(&[(P::BOX, 4.0)])
            .level(-1.7)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Reactor hum"),
                    1,
                    chip::SAW,
                    0.85,
                    -0.3,
                    &[(T::OCTAVE, -2.0), (T::FINE, 9.0), (T::FILTER, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.2)],
                ),
                2,
                chip::SAW,
                0.85,
                0.3,
                &[(T::OCTAVE, -2.0), (T::FINE, -9.0), (T::FILTER, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.2)],
            )
            .p(&[(P::HZ, 300.0), (P::RES, 0.7), (P::PUSH, 0.6), (P::STEPPED, 0.0)])
            .lfo(1, "Sine", Speed::Beat("1/4"), &[])
            .link(LFO1, P::HZ, 0.4)
            .solo(2.0, 0.06)
            .level(-2.4)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Boss stomps"),
                        1,
                        chip::PULSE,
                        1.0,
                        0.0,
                        &[(T::OCTAVE, -2.0), (T::DUTY, 0.5), (T::DECAY, 0.5), (T::SUSTAIN, 0.5), (T::RELEASE, 0.05)],
                    ),
                    1,
                    NOTES,
                    &[24.0, 12.0, 5.0, 0.0],
                    -1.0,
                ),
                1,
                WIDTH,
                &[4.0, 2.0, 1.0, 1.0, 2.0, 2.0],
                -1.0,
            )
            .solo(1.0, 0.0)
            .p(&[(P::SQUASH, 0.5)])
            .level(3.5)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Reed under water"),
                        1,
                        chip::WAVE,
                        0.9,
                        0.0,
                        &[(T::WAVE, wave("Reed")), (T::OCTAVE, -1.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.05), (T::FILTER, 1.0)],
                    ),
                    2,
                    chip::STAIRS,
                    0.7,
                    0.0,
                    &[(T::OCTAVE, -2.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.05)],
                ),
                1,
                BEND,
                &[0.0, 6.0, 10.0, 6.0, 0.0, -6.0, -10.0, -6.0],
                0.0,
            )
            .p(&[(P::HZ, 700.0), (P::RES, 0.4), (P::BY_ENV, 0.3)])
            .env(1, 0.05, 0.4, 0.3, 0.1)
            .solo(2.0, 0.05)
            .level(-2.0)
        }),
    ]
}

fn chords() -> Vec<Preset> {
    let b = "Chords in one voice";
    vec![
        one(|| {
            tr(s(b, "Chord runner"), 1, chip::PULSE, 0.9, 0.0, &[(T::DUTY, 0.25), (T::DECAY, 0.8), (T::SUSTAIN, 0.6), (T::RELEASE, 0.15)])
                .p(&[(P::MODE, 3.0), (P::TICK, 1.0)])
                .echo("1/8 dot", 0.3, 0.2)
                .level(6.6)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Major sparkle"),
                    1,
                    chip::PULSE,
                    0.85,
                    0.0,
                    &[(T::DUTY, 0.5), (T::DECAY, 0.7), (T::SUSTAIN, 0.4), (T::RELEASE, 0.2)],
                ),
                1,
                NOTES,
                &[0.0, 4.0, 7.0, 12.0],
                0.0,
            )
            .echo("1/8", 0.35, 0.25)
            .level(1.3)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Minor flicker"),
                    1,
                    chip::PULSE,
                    0.85,
                    0.0,
                    &[(T::DUTY, 0.125), (T::DECAY, 0.7), (T::SUSTAIN, 0.4), (T::RELEASE, 0.2)],
                ),
                1,
                NOTES,
                &[0.0, 3.0, 7.0, 12.0],
                0.0,
            )
            .echo("1/8", 0.35, 0.25)
            .level(5.0)
        }),
        one(|| {
            li(
                li(
                    tr(
                        tr(s(b, "Seventh avenue"), 1, chip::WIDE, 0.8, -0.3, &[(T::FILTER, 1.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.2)]),
                        2,
                        chip::WIDE,
                        0.7,
                        0.3,
                        &[(T::DUTY, 0.3), (T::FILTER, 1.0), (T::SUSTAIN, 0.8), (T::RELEASE, 0.2)],
                    ),
                    1,
                    NOTES,
                    &[0.0, 3.0, 7.0, 10.0],
                    0.0,
                ),
                2,
                NOTES,
                &[7.0, 10.0, 0.0, 3.0],
                0.0,
            )
            .p(&[(P::HZ, 1200.0), (P::RES, 0.4), (P::BY_ENV, 0.35), (P::BOX, 3.0)])
            .env(1, 0.002, 0.6, 0.2, 0.2)
            .chorus(0.35)
            .level(-3.5)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Slow stairs of glass"),
                    1,
                    chip::WAVE,
                    0.9,
                    0.0,
                    &[(T::WAVE, wave("Glass")), (T::SPEED, 5.0), (T::DECAY, 2.0), (T::SUSTAIN, 0.5), (T::RELEASE, 0.6)],
                ),
                1,
                NOTES,
                &[0.0, 7.0, 12.0, 16.0, 19.0, 16.0, 12.0, 7.0],
                0.0,
            )
            .echo("1/8 dot", 0.45, 0.35)
            .hall(2.5, 0.2)
            .level(1.0)
        }),
        one(|| {
            li(
                li(
                    tr(
                        tr(
                            s(b, "Two hands, one chip"),
                            1,
                            chip::PULSE,
                            0.7,
                            -0.4,
                            &[(T::DUTY, 0.25), (T::SUSTAIN, 0.6), (T::RELEASE, 0.1)],
                        ),
                        2,
                        chip::PULSE,
                        0.7,
                        0.4,
                        &[(T::DUTY, 0.5), (T::SUSTAIN, 0.6), (T::RELEASE, 0.1), (T::SPEED, 2.0)],
                    ),
                    1,
                    NOTES,
                    &[0.0, 7.0, 16.0],
                    0.0,
                ),
                2,
                NOTES,
                &[12.0, 4.0, 7.0],
                0.0,
            )
            .level(1.2)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Festival of keys"),
                    1,
                    chip::ARCADE,
                    0.8,
                    -0.2,
                    &[(T::DUTY, 0.8), (T::DECAY, 0.5), (T::SUSTAIN, 0.6), (T::RELEASE, 0.1)],
                ),
                2,
                chip::ARCADE,
                0.6,
                0.2,
                &[(T::OCTAVE, 1.0), (T::DECAY, 0.3), (T::SUSTAIN, 0.2), (T::RELEASE, 0.1)],
            )
            .p(&[(P::MODE, 3.0), (P::TICK, 0.0), (P::BOX, 4.0)])
            .echo("1/16", 0.4, 0.25)
            .level(6.1)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Suspended bridge"),
                    1,
                    chip::FM2,
                    0.85,
                    0.0,
                    &[(T::RATIO, 2.0), (T::INDEX, 0.4), (T::FADE, 0.4), (T::SUSTAIN, 0.6), (T::RELEASE, 0.3), (T::SPEED, 2.0)],
                ),
                1,
                NOTES,
                &[0.0, 5.0, 7.0, 12.0, 7.0, 5.0],
                0.0,
            )
            .hall(1.8, 0.25)
            .level(0.2)
        }),
    ]
}

fn plucks() -> Vec<Preset> {
    let b = "Bells and plucks";
    let bell = [15.0, 13.0, 12.0, 11.0, 10.0, 9.0, 8.0, 7.0, 7.0, 6.0, 6.0, 5.0, 5.0, 4.0, 4.0, 3.0, 3.0, 2.0, 2.0, 1.0, 1.0, 0.0];
    vec![
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Coin in the cloud"),
                        1,
                        chip::PULSE,
                        0.85,
                        0.0,
                        &[(T::DUTY, 0.5), (T::SUSTAIN, 1.0), (T::RELEASE, 0.5), (T::OCTAVE, 1.0), (T::SPEED, 2.0)],
                    ),
                    1,
                    LOUD,
                    &bell,
                    -1.0,
                ),
                1,
                NOTES,
                &[0.0, 0.0, 5.0],
                -1.0,
            )
            .echo("1/16 dot".trim_end_matches(" dot"), 0.35, 0.25)
            .level(2.1)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Two operator bell"),
                    1,
                    chip::FM2,
                    0.9,
                    0.0,
                    &[(T::RATIO, 7.0), (T::INDEX, 0.45), (T::FADE, 0.9), (T::DECAY, 2.2), (T::SUSTAIN, 0.0), (T::RELEASE, 1.2)],
                ),
                2,
                chip::FM2,
                0.4,
                0.0,
                &[
                    (T::OCTAVE, 1.0),
                    (T::RATIO, 3.0),
                    (T::INDEX, 0.3),
                    (T::FADE, 0.2),
                    (T::DECAY, 0.8),
                    (T::SUSTAIN, 0.0),
                    (T::RELEASE, 0.6),
                ],
            )
            .p(&[(P::STEPPED, 0.0), (P::COUNT, 12.0)])
            .hall(2.5, 0.25)
            .level(1.7)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Snow harp"),
                        1,
                        chip::WAVE,
                        0.85,
                        -0.2,
                        &[(T::WAVE, wave("Glass")), (T::OCTAVE, 1.0), (T::DECAY, 0.9), (T::SUSTAIN, 0.0), (T::RELEASE, 0.5)],
                    ),
                    2,
                    chip::PULSE,
                    0.4,
                    0.3,
                    &[(T::DUTY, 0.125), (T::DECAY, 0.35), (T::SUSTAIN, 0.0), (T::RELEASE, 0.3)],
                ),
                2,
                LOUD,
                &[0.0, 0.0, 0.0, 0.0, 15.0, 12.0, 9.0, 6.0, 3.0, 0.0],
                -1.0,
            )
            .echo("1/8 dot", 0.4, 0.3)
            .hall(2.0, 0.2)
            .level(8.2)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Clavichord of tin"),
                    1,
                    chip::PULSE,
                    0.85,
                    -0.2,
                    &[(T::DUTY, 0.125), (T::DECAY, 0.6), (T::SUSTAIN, 0.0), (T::RELEASE, 0.12)],
                ),
                2,
                chip::PULSE,
                0.6,
                0.2,
                &[(T::DUTY, 0.25), (T::OCTAVE, 1.0), (T::DECAY, 0.3), (T::SUSTAIN, 0.0), (T::RELEASE, 0.12)],
            )
            .level(7.1)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Four operator piano"),
                    1,
                    chip::FM4,
                    0.9,
                    0.0,
                    &[(T::RATIO, 1.0), (T::INDEX, 0.5), (T::FADE, 0.35), (T::DECAY, 1.6), (T::SUSTAIN, 0.15), (T::RELEASE, 0.25)],
                ),
                2,
                chip::FM2,
                0.3,
                0.0,
                &[(T::RATIO, 14.0), (T::INDEX, 0.3), (T::FADE, 0.08), (T::DECAY, 0.4), (T::SUSTAIN, 0.0), (T::RELEASE, 0.2)],
            )
            .link(src::VEL, track_at(0) + T::INDEX as usize, 0.25)
            .p(&[(P::STEPPED, 0.0), (P::COUNT, 12.0), (P::TOUCH, 0.7)])
            .chorus(0.25)
            .level(3.0)
        }),
        one(|| {
            li(
                tr(s(b, "Kalimba cartridge"), 1, chip::STAIRS, 1.0, 0.0, &[(T::DECAY, 0.5), (T::SUSTAIN, 0.0), (T::RELEASE, 0.3)]),
                1,
                NOTES,
                &[12.0, 0.0],
                -1.0,
            )
            .p(&[(P::STEPPED, 0.0)])
            .echo("1/8", 0.3, 0.2)
            .level(5.0)
        }),
        one(|| {
            tr(
                tr(s(b, "Gong of the temple"), 1, chip::SAW, 0.08, 0.0, &[(T::SEMI, 6.0), (T::SUSTAIN, 1.0), (T::RELEASE, 3.0)]),
                2,
                chip::TRIANGLE,
                1.0,
                0.0,
                &[(T::RING, 1.0), (T::OCTAVE, -1.0), (T::DECAY, 4.0), (T::SUSTAIN, 0.0), (T::RELEASE, 3.0)],
            )
            .p(&[(P::STEPPED, 0.0)])
            .hall(3.5, 0.3)
            .level(-1.9)
        }),
        one(|| {
            li(
                tr(s(b, "Dropping pebble"), 1, chip::TRIANGLE, 1.0, 0.0, &[(T::DECAY, 0.25), (T::SUSTAIN, 0.0), (T::RELEASE, 0.2)]),
                1,
                NOTES,
                &[-12.0, -7.0, -3.0, 0.0],
                -1.0,
            )
            .p(&[(P::STEPPED, 0.0)])
            .echo("1/16", 0.55, 0.35)
            .level(7.9)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Marimba module"),
                    1,
                    chip::FM2,
                    1.0,
                    0.0,
                    &[(T::RATIO, 4.0), (T::INDEX, 0.42), (T::FADE, 0.05), (T::DECAY, 0.5), (T::SUSTAIN, 0.0), (T::RELEASE, 0.3)],
                ),
                2,
                chip::NOISE,
                0.3,
                0.0,
                &[(T::OCTAVE, 2.0), (T::DECAY, 0.02), (T::SUSTAIN, 0.0), (T::RELEASE, 0.02)],
            )
            .p(&[(P::STEPPED, 0.0), (P::COUNT, 12.0)])
            .hall(1.2, 0.15)
            .level(6.1)
        }),
    ]
}

fn drums() -> Vec<Preset> {
    let b = "Drums";
    vec![
        one(|| {
            tr(s(b, "Twelve crude drums"), 1, chip::DRUMS, 1.0, 0.0, &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.4)])
                .p(&[(P::STEPPED, 0.0), (P::COUNT, 12.0), (P::TOUCH, 0.7)])
                .level(1.7)
        }),
        one(|| {
            tr(s(b, "Drums in the pocket"), 1, chip::DRUMS, 1.0, 0.0, &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.4), (T::SEMI, -3.0)])
                .p(&[(P::BITS, 5.0), (P::RATE, 9000.0), (P::BOX, 2.0), (P::COUNT, 12.0), (P::TOUCH, 0.7)])
                .level(5.4)
        }),
        one(|| {
            li(
                li(
                    li(
                        tr(
                            tr(
                                s(b, "Noise and stairs"),
                                1,
                                chip::NOISE,
                                0.9,
                                0.0,
                                &[(T::OCTAVE, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.1)],
                            ),
                            2,
                            chip::STAIRS,
                            1.0,
                            0.0,
                            &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.1)],
                        ),
                        1,
                        LOUD,
                        &[15.0, 12.0, 9.0, 7.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0],
                        -1.0,
                    ),
                    2,
                    NOTES,
                    &[12.0, 5.0, 0.0, -5.0, -9.0, -12.0, -15.0],
                    -1.0,
                ),
                2,
                LOUD,
                &[15.0, 15.0, 15.0, 15.0, 15.0, 15.0, 0.0],
                -1.0,
            )
            .level(0.8)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Kick from a triangle"),
                        1,
                        chip::TRIANGLE,
                        1.0,
                        0.0,
                        &[(T::OCTAVE, -1.0), (T::DECAY, 0.3), (T::SUSTAIN, 0.0), (T::RELEASE, 0.2)],
                    ),
                    1,
                    NOTES,
                    &[24.0, 16.0, 9.0, 4.0, 0.0, -3.0, -5.0, -7.0],
                    -1.0,
                ),
                1,
                LOUD,
                &[15.0, 15.0, 14.0, 12.0, 10.0, 8.0, 6.0, 4.0, 2.0, 0.0],
                -1.0,
            )
            .p(&[(P::TICK, 2.0), (P::SQUASH, 0.6), (P::STEPPED, 0.0)])
            .level(9.1)
        }),
        one(|| {
            li(
                li(
                    tr(
                        tr(
                            s(b, "Home made snare"),
                            1,
                            chip::HOME_NOISE,
                            0.95,
                            0.0,
                            &[(T::OCTAVE, 2.0), (T::FILTER, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.15)],
                        ),
                        2,
                        chip::TRIANGLE,
                        0.9,
                        0.0,
                        &[(T::DECAY, 0.08), (T::SUSTAIN, 0.0)],
                    ),
                    1,
                    LOUD,
                    &[15.0, 13.0, 11.0, 9.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0],
                    -1.0,
                ),
                2,
                NOTES,
                &[12.0, 4.0, 0.0],
                -1.0,
            )
            .p(&[(P::KIND, 1.0), (P::HZ, 2400.0), (P::RES, 0.2), (P::BOX, 3.0)])
            .level(7.9)
        }),
        one(|| {
            li(
                tr(s(b, "Metal tins"), 1, chip::NOISE, 0.9, 0.0, &[(T::DUTY, 0.9), (T::OCTAVE, 2.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.1)]),
                1,
                LOUD,
                &[15.0, 10.0, 7.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0],
                -1.0,
            )
            .p(&[(P::BOX, 1.0)])
            .level(10.4)
        }),
    ]
}

fn pads() -> Vec<Preset> {
    let b = "Pads and air";
    vec![
        one(|| {
            tr(
                tr(
                    s(b, "Clouds in 32 steps"),
                    1,
                    chip::WAVE,
                    0.7,
                    -0.5,
                    &[(T::WAVE, wave("Soft lead")), (T::ATTACK, 0.6), (T::SUSTAIN, 0.9), (T::RELEASE, 1.2), (T::FINE, 7.0)],
                ),
                2,
                chip::WAVE,
                0.7,
                0.5,
                &[(T::WAVE, wave("Two hills")), (T::ATTACK, 0.9), (T::SUSTAIN, 0.9), (T::RELEASE, 1.4), (T::FINE, -7.0)],
            )
            .p(&[(P::STEPPED, 0.0)])
            .chorus(0.4)
            .hall(3.5, 0.35)
            .level(-0.1)
        }),
        one(|| {
            tr(
                tr(
                    tr(
                        s(b, "Loading a dream"),
                        1,
                        chip::WIDE,
                        0.7,
                        -0.5,
                        &[(T::ATTACK, 0.5), (T::FILTER, 1.0), (T::SUSTAIN, 0.9), (T::RELEASE, 1.0), (T::FINE, 8.0)],
                    ),
                    2,
                    chip::WIDE,
                    0.7,
                    0.5,
                    &[(T::ATTACK, 0.7), (T::FILTER, 1.0), (T::SUSTAIN, 0.9), (T::RELEASE, 1.0), (T::FINE, -8.0)],
                ),
                3,
                chip::TRIANGLE,
                0.6,
                0.0,
                &[(T::ATTACK, 0.4), (T::OCTAVE, -1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 1.0)],
            )
            .p(&[(P::HZ, 900.0), (P::RES, 0.35), (P::STEPPED, 0.0), (P::COUNT, 6.0)])
            .lfo(1, "Sine", Speed::Hz(0.13), &[])
            .lfo(2, "Triangle", Speed::Hz(0.37), &[])
            .link(LFO1, P::HZ, 0.3)
            .link(LFO1 + 1, track_at(0) + T::DUTY as usize, 0.5)
            .link(LFO1 + 1, track_at(1) + T::DUTY as usize, -0.4)
            .hall(3.0, 0.3)
            .level(-2.6)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Choir on a chip"),
                        1,
                        chip::WAVE,
                        0.8,
                        -0.4,
                        &[
                            (T::WAVE, wave("Voice")),
                            (T::ATTACK, 0.25),
                            (T::SUSTAIN, 0.9),
                            (T::RELEASE, 0.7),
                            (T::VIB, 0.3),
                            (T::VIB_HZ, 5.0),
                        ],
                    ),
                    2,
                    chip::WAVE,
                    0.7,
                    0.4,
                    &[
                        (T::WAVE, wave("Voice")),
                        (T::OCTAVE, 1.0),
                        (T::ATTACK, 0.35),
                        (T::SUSTAIN, 0.7),
                        (T::RELEASE, 0.7),
                        (T::VIB, 0.35),
                        (T::VIB_HZ, 5.6),
                    ],
                ),
                1,
                BEND,
                &[-20.0, -12.0, -6.0, 0.0],
                -1.0,
            )
            .p(&[(P::STEPPED, 0.0)])
            .chorus(0.45)
            .hall(2.8, 0.35)
            .level(-0.9)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Wind over the title"),
                    1,
                    chip::HOME_NOISE,
                    0.7,
                    0.0,
                    &[(T::OCTAVE, 1.0), (T::FILTER, 1.0), (T::ATTACK, 0.8), (T::SUSTAIN, 1.0), (T::RELEASE, 1.5)],
                ),
                2,
                chip::TRIANGLE,
                0.55,
                0.0,
                &[(T::ATTACK, 0.6), (T::SUSTAIN, 0.9), (T::RELEASE, 1.5), (T::VIB, 0.2)],
            )
            .p(&[(P::KIND, 1.0), (P::HZ, 900.0), (P::RES, 0.75), (P::BY_KEY, 1.0), (P::STEPPED, 0.0)])
            .lfo(1, "Drift", Speed::Hz(0.5), &[(L::FADE, 0.0)])
            .link(LFO1, P::HZ, 0.25)
            .hall(4.0, 0.4)
            .level(0.8)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Organ of the last room"),
                    1,
                    chip::WAVE,
                    0.8,
                    -0.2,
                    &[(T::WAVE, wave("Organ")), (T::SUSTAIN, 1.0), (T::RELEASE, 0.2)],
                ),
                2,
                chip::PULSE,
                0.4,
                0.2,
                &[(T::OCTAVE, 1.0), (T::DUTY, 0.5), (T::SUSTAIN, 1.0), (T::RELEASE, 0.2), (T::FINE, 4.0)],
            )
            .p(&[(P::COUNT, 10.0), (P::TOUCH, 0.0)])
            .hall(3.2, 0.35)
            .level(-0.8)
        }),
        one(|| {
            li(
                li(
                    tr(
                        tr(
                            s(b, "Sparks in the dark"),
                            1,
                            chip::PULSE,
                            0.55,
                            -0.6,
                            &[(T::DUTY, 0.125), (T::OCTAVE, 1.0), (T::ATTACK, 0.4), (T::SUSTAIN, 0.8), (T::RELEASE, 0.8), (T::SPEED, 3.0)],
                        ),
                        2,
                        chip::WAVE,
                        0.7,
                        0.4,
                        &[(T::WAVE, wave("Hollow")), (T::ATTACK, 0.5), (T::SUSTAIN, 0.9), (T::RELEASE, 0.9)],
                    ),
                    1,
                    NOTES,
                    &[0.0, 12.0, 7.0, 19.0, 12.0, 24.0, 7.0, 12.0],
                    0.0,
                ),
                1,
                LOUD,
                &[15.0, 4.0, 9.0, 2.0, 12.0, 3.0, 7.0, 0.0, 10.0, 5.0, 1.0],
                0.0,
            )
            .echo("1/8 dot", 0.5, 0.35)
            .hall(3.0, 0.25)
            .level(6.7)
        }),
        one(|| {
            tr(
                tr(
                    s(b, "Strings of the old arcade"),
                    1,
                    chip::FM4,
                    0.75,
                    -0.4,
                    &[
                        (T::RATIO, 1.0),
                        (T::INDEX, 0.42),
                        (T::FADE, 6.0),
                        (T::BACK, 0.4),
                        (T::ATTACK, 0.35),
                        (T::SUSTAIN, 0.9),
                        (T::RELEASE, 0.7),
                        (T::VIB, 0.25),
                        (T::FINE, 6.0),
                    ],
                ),
                2,
                chip::FM2,
                0.7,
                0.4,
                &[
                    (T::RATIO, 1.0),
                    (T::INDEX, 0.5),
                    (T::FADE, 6.0),
                    (T::BACK, 0.55),
                    (T::ATTACK, 0.45),
                    (T::SUSTAIN, 0.9),
                    (T::RELEASE, 0.7),
                    (T::VIB, 0.25),
                    (T::FINE, -6.0),
                ],
            )
            .p(&[(P::STEPPED, 0.0), (P::BOX, 4.0)])
            .chorus(0.35)
            .hall(2.2, 0.25)
            .level(-0.9)
        }),
    ]
}

fn games() -> Vec<Preset> {
    let b = "Sounds of games";
    vec![
        one(|| {
            li(
                li(
                    tr(s(b, "Jump"), 1, chip::PULSE, 0.9, 0.0, &[(T::DUTY, 0.25), (T::SUSTAIN, 1.0), (T::RELEASE, 0.1), (T::SLIDE, 0.55)]),
                    1,
                    LOUD,
                    &[15.0, 15.0, 14.0, 13.0, 12.0, 11.0, 9.0, 7.0, 5.0, 3.0, 1.0, 0.0],
                    -1.0,
                ),
                1,
                WIDTH,
                &[4.0, 4.0, 2.0],
                -1.0,
            )
            .level(5.0)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Extra life"),
                        1,
                        chip::PULSE,
                        0.9,
                        0.0,
                        &[(T::DUTY, 0.5), (T::SUSTAIN, 1.0), (T::RELEASE, 0.3), (T::SPEED, 4.0)],
                    ),
                    1,
                    NOTES,
                    &[0.0, 4.0, 7.0, 12.0, 9.0, 16.0, 19.0, 24.0],
                    -1.0,
                ),
                1,
                LOUD,
                &[13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 14.0, 15.0, 11.0, 8.0, 5.0, 3.0, 1.0, 0.0],
                -1.0,
            )
            .echo("1/16", 0.3, 0.2)
            .level(-2.3)
        }),
        one(|| {
            li(
                li(
                    tr(
                        tr(
                            s(b, "Everything explodes"),
                            1,
                            chip::NOISE,
                            1.0,
                            0.0,
                            &[(T::SUSTAIN, 1.0), (T::RELEASE, 0.6), (T::SPEED, 3.0), (T::SLIDE, -0.45)],
                        ),
                        2,
                        chip::HOME_NOISE,
                        0.8,
                        0.0,
                        &[(T::OCTAVE, -1.0), (T::DECAY, 1.8), (T::SUSTAIN, 0.0), (T::RELEASE, 0.9), (T::SLIDE, -0.35)],
                    ),
                    1,
                    LOUD,
                    &[15.0, 15.0, 13.0, 14.0, 12.0, 11.0, 12.0, 10.0, 8.0, 9.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0],
                    -1.0,
                ),
                1,
                NOTES,
                &[12.0, 5.0, 9.0, 0.0, 4.0, -3.0],
                -1.0,
            )
            .p(&[(P::SQUASH, 0.8), (P::BOX, 4.0)])
            .level(-4.6)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Laser"),
                        1,
                        chip::PULSE,
                        0.9,
                        0.0,
                        &[(T::DUTY, 0.125), (T::OCTAVE, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.1), (T::SLIDE, -0.85)],
                    ),
                    1,
                    LOUD,
                    &[15.0, 14.0, 13.0, 12.0, 11.0, 10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0],
                    -1.0,
                ),
                1,
                WIDTH,
                &[1.0, 2.0, 4.0, 2.0],
                0.0,
            )
            .echo("1/16", 0.35, 0.2)
            .level(5.6)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Door to another world"),
                        1,
                        chip::WAVE,
                        0.8,
                        -0.4,
                        &[
                            (T::WAVE, wave("Bell")),
                            (T::ATTACK, 0.2),
                            (T::SUSTAIN, 0.9),
                            (T::RELEASE, 1.0),
                            (T::SPEED, 2.0),
                            (T::VIB, 0.8),
                            (T::VIB_HZ, 11.0),
                            (T::VIB_WAIT, 0.0),
                        ],
                    ),
                    2,
                    chip::FM2,
                    0.7,
                    0.4,
                    &[
                        (T::RATIO, 5.0),
                        (T::INDEX, 0.7),
                        (T::FADE, 3.0),
                        (T::ATTACK, 0.4),
                        (T::SUSTAIN, 0.9),
                        (T::RELEASE, 1.0),
                        (T::SLIDE, 0.15),
                    ],
                ),
                1,
                NOTES,
                &[0.0, 1.0, 3.0, 6.0, 7.0, 9.0, 12.0, 13.0, 15.0, 18.0, 19.0, 21.0, 24.0, 21.0, 18.0, 15.0, 12.0, 9.0, 6.0, 3.0],
                0.0,
            )
            .fx(1, fx::FLANGER, 0.3, 0.7, 0.6, 0.5)
            .hall(3.0, 0.3)
            .level(0.4)
        }),
        one(|| {
            li(
                tr(
                    s(b, "Robot says no"),
                    1,
                    chip::MIXED,
                    1.0,
                    0.0,
                    &[(T::DUTY, 0.4), (T::OCTAVE, -1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.05), (T::SPEED, 3.0), (T::FILTER, 1.0)],
                ),
                1,
                NOTES,
                &[0.0, 0.0, 7.0, 7.0, 3.0, 3.0, -5.0, -5.0, 0.0, 0.0, -7.0, -12.0],
                0.0,
            )
            .p(&[(P::KIND, 1.0), (P::HZ, 800.0), (P::RES, 0.8), (P::PUSH, 0.6)])
            .lfo(1, "Chance", Speed::Beat("1/16"), &[])
            .link(LFO1, P::HZ, 0.4)
            .level(-0.3)
        }),
        one(|| {
            li(
                li(
                    tr(
                        s(b, "Low energy"),
                        1,
                        chip::PULSE,
                        0.9,
                        0.0,
                        &[(T::DUTY, 0.5), (T::SUSTAIN, 1.0), (T::RELEASE, 0.03), (T::SPEED, 4.0)],
                    ),
                    1,
                    LOUD,
                    &[15.0, 15.0, 0.0, 0.0],
                    0.0,
                ),
                1,
                NOTES,
                &[12.0, 12.0, 12.0, 12.0, 7.0, 7.0, 7.0, 7.0],
                0.0,
            )
            .p(&[(P::BOX, 1.0)])
            .level(-1.6)
        }),
        one(|| {
            li(
                tr(
                    tr(
                        s(b, "Old line, new caller"),
                        1,
                        chip::BIT,
                        0.7,
                        0.0,
                        &[(T::DUTY, 0.5), (T::OCTAVE, 1.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.05), (T::SPEED, 2.0)],
                    ),
                    2,
                    chip::HOME_NOISE,
                    0.35,
                    0.0,
                    &[(T::OCTAVE, 3.0), (T::SUSTAIN, 1.0), (T::RELEASE, 0.05)],
                ),
                1,
                NOTES,
                &[0.0, 12.0, 5.0, 17.0, 0.0, 24.0, 7.0, 19.0, 3.0, 12.0],
                0.0,
            )
            .p(&[(P::BITS, 4.0), (P::RATE, 8000.0), (P::BOX, 5.0)])
            .level(-2.8)
        }),
    ]
}

fn songs() -> Vec<Preset> {
    vec![
        one(|| {
            let x = band("First level");
            let x = part(
                x,
                1,
                [
                    "C5 . E5 . G5 . E5 C5 D5 . G4 . B4 . D5 . E5 . C5 . A4 . C5 E5 F5 . E5 . D5 . C5 B4",
                    "C4/A47 . . . C4/A47 . . . G3/A47 . . . G3/A47 . . . A3/A37 . . . A3/A37 . . . F3/A47 . . . F3/A47 . . .",
                    "C3 . C4 . C3 . C4 . G2 . G3 . G2 . G3 . A2 . A3 . A2 . A3 . F2 . F3 . F2 . G2 .",
                    "C4 . F#4:8 . D4 . F#4:8 . C4 . F#4:8 C4 D4 . F#4:8 . C4 . F#4:8 . D4 . F#4:8 . C4 . C4 . D4 . A#4:9 .",
                ],
            );
            let x = part(
                x,
                2,
                [
                    "G5 . . G5 A5 . G5 . F5 . . E5 D5 . E5 . C5 . . E5 G5 . E5 . D5 . D5 E5 D5 . = .",
                    "E4/A38 . . . E4/A38 . . . D4/A37 . . . D4/A37 . . . C4/A47 . . . C4/A47 . . . B3/A38 . . . B3/A38 . . .",
                    "C3 . . C3 G2 . C3 . D3 . . D3 A2 . D3 . A2 . . A2 E2 . A2 . G2 . . G2 D3 . G2 .",
                    "C4 . F#4:8 F#4:5 D4 . F#4:8 . C4 . F#4:8 C4 D4 . F#4:8 . C4 . F#4:8 F#4:5 D4 . F#4:8 . C4 . D4 . D4 D4:9 D4 D4",
                ],
            );
            runs(x, &[1.0, 1.0, 2.0, 1.0], 32.0).echo("1/8 dot", 0.25, 0.12).level(-1.8)
        }),
        one(|| {
            let x =
                band("Nobody beats the boss").group(track_at(0), &[(T::CHIP, chip::WIDE as f32), (T::FILTER, 1.0), (T::DUTY, 0.35)]).group(
                    track_at(2),
                    &[(T::CHIP, chip::SAW as f32), (T::FILTER, 1.0), (T::OCTAVE, -1.0), (T::SUSTAIN, 0.7), (T::LEVEL, 0.85)],
                );
            let x = part(
                x,
                1,
                [
                    "A4 . . A4 C5 . B4 . A4 . . E5 . . D5 . F4 . . F4 A4 . C5 . B4 . G#4 . E4 . G#4 B4",
                    "A3/A37 . A3/A37 . A3/A37 . A3/A37 . A3/A37 . A3/A37 . A3/A37 . A3/A37 . F3/A47 . F3/A47 . F3/A47 . F3/A47 . E3/A47 . E3/A47 . E3/A47 . E3/A47 .",
                    "A2 A3 A2 A2 A3 A2 G2 G3 A2 A3 A2 A2 A3 A2 G2 G3 F2 F3 F2 F2 F3 F2 F2 F3 E2 E3 E2 E2 E3 E2 G#2 E3",
                    "C4 F#4:7 C4 F#4:7 D4 F#4:7 C4 F#4:7 C4 C4:9 F#4:7 C4 D4 F#4:7 F#4:7 C4 C4 F#4:7 C4 F#4:7 D4 F#4:7 C4 F#4:7 C4 C4 D4 C4 D4 D4 D4 D4",
                ],
            );
            let x = part(
                x,
                2,
                [
                    "E5 . D#5 . E5 . D5 . C5 . B4 . A4 . . . D5 . C#5 . D5 . C5 . B4 . A4 . G#4 . B4 .",
                    "C4/A47 . . C4/A47 . . C4/A47 . A3/A37 . . A3/A37 . . A3/A37 . D4/A37 . . D4/A37 . . D4/A37 . E4/A47 . . E4/A47 . . E4/A47 .",
                    "C3 C4 C3 G2 C3 C4 C3 G2 A2 A3 A2 E2 A2 A3 A2 E2 D3 D4 D3 A2 D3 D4 D3 A2 E3 E4 E3 B2 E3 E2 E3 E2",
                    "C4 . D4:8 . C4 C4 D4 . C4 . D4:8 . C4 C4 D4 . C4 . D4:8 . C4 C4 D4 . D4 C4 D4 C4 D4 D4 D4 D4",
                ],
            );
            runs(x, &[1.0, 1.0, 2.0, 1.0], 32.0)
                .p(&[(P::HZ, 1400.0), (P::RES, 0.45), (P::BY_ENV, 0.35), (P::PUSH, 0.45), (P::BOX, 3.0)])
                .env(1, 0.001, 0.2, 0.2, 0.1)
                .level(-2.4)
        }),
        one(|| {
            let x = band("Water level")
                .group(
                    track_at(0),
                    &[(T::CHIP, chip::WAVE as f32), (T::WAVE, wave("Soft lead")), (T::VIB, 0.45), (T::DECAY, 0.8), (T::RELEASE, 0.3)],
                )
                .group(track_at(1), &[(T::DUTY, 0.5), (T::SUSTAIN, 0.0), (T::RELEASE, 0.2)]);
            let x = part(
                x,
                1,
                [
                    "G5 . . . E5 . . . D5 . E5 . C5 . . . . . . . A5 . . .",
                    "C4 . E4 . G4 . B3 . D4 . G4 . A3 . C4 . E4 . F3 . A3 . C4 .",
                    "C3 . . . . . G2 . . . . . A2 . . . . . F2 . . . . .",
                    "C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 . G#4:7 .",
                ],
            );
            let x = part(
                x,
                2,
                [
                    "G5 . . . F5 . . . E5 . D5 . E5 . . . C5 . . . D5 . . .",
                    "E4 . G4 . C5 . D4 . F4 . B4 . C4 . E4 . A4 . B3 . D4 . G4 .",
                    "C3 . . . . . D3 . . . . . A2 . . . . . G2 . . . B2 .",
                    "C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 . F#4:5 . C4:a . F#4:5 G#4:5 G#4:7 .",
                ],
            );
            runs(x, &[1.0, 2.0], 24.0).p(&[(P::ROW, crate::kit::sound::sync("1/8"))]).echo("1/8", 0.4, 0.25).hall(2.2, 0.2).level(-1.3)
        }),
        one(|| {
            let x = band("Night race")
                .group(track_at(0), &[(T::CHIP, chip::FM2 as f32), (T::RATIO, 2.0), (T::INDEX, 0.5), (T::BACK, 0.4), (T::FADE, 0.5)])
                .group(
                    track_at(2),
                    &[(T::CHIP, chip::FM2 as f32), (T::RATIO, 1.0), (T::INDEX, 0.72), (T::FADE, 0.14), (T::BACK, 0.3), (T::SUSTAIN, 0.6)],
                )
                .group(track_at(1), &[(T::CHIP, chip::ARCADE as f32), (T::LEVEL, 0.5)]);
            let x = part(
                x,
                1,
                [
                    "D5 . . F5 . . E5 . D5 . A4 . C5 . D5 . . . A#4 . . D5 . . C5 . . A#4 A4 . . .",
                    "D4/A37 . . D4/A37 . . D4/A37 . D4/A37 . . D4/A37 . . D4/A37 . A#3/A47 . . A#3/A47 . . A#3/A47 . C4/A47 . . C4/A47 . . C4/A47 .",
                    "D2 D2 D3 D2 D2 D3 D2 D3 D2 D2 D3 D2 D2 D3 D2 D3 A#2 A#2 A#3 A#2 A#2 A#3 A#2 A#3 C3 C3 C4 C3 C3 C4 C3 C4",
                    "C4 F#4:6 F#4:8 F#4:6 D4 F#4:6 F#4:8 C4 C4 F#4:6 F#4:8 F#4:6 D4 F#4:6 A#4:8 . C4 F#4:6 F#4:8 F#4:6 D4 F#4:6 F#4:8 C4 C4 F#4:6 F#4:8 F#4:6 D4 D#4:a D4 D4",
                ],
            );
            runs(x, &[1.0], 32.0).p(&[(P::BOX, 4.0)]).chorus(0.2).echo("1/8 dot", 0.3, 0.15).level(-1.0)
        }),
        one(|| {
            let x =
                band("The friendly shop").group(track_at(0), &[(T::DUTY, 0.5), (T::SUSTAIN, 0.2), (T::DECAY, 0.25)]).p(&[(P::SWING, 0.55)]);
            let x = part(
                x,
                1,
                [
                    "E5 . G5 . . C5 . . D5 . F5 . . B4 . . C5 . E5 . A5 . G5 . F5 . D5 . C5 . . .",
                    ". . C4/A47 . . . C4/A47 . . . G3/A4a . . . G3/A4a . . . A3/A37 . . . A3/A37 . . . G3/A4a . . . C4/A47 .",
                    "C3 . . . G2 . . . G2 . . . D3 . . . A2 . . . E3 . . . G2 . . . C3 . G2 .",
                    "C4 . G#4:6 . C#4:9 . G#4:6 . C4 . G#4:6 . C#4:9 . G#4:6 . C4 . G#4:6 . C#4:9 . G#4:6 . C4 . G#4:6 . C#4:9 . C#4:7 C#4:9",
                ],
            );
            runs(x, &[1.0], 32.0).p(&[(P::BOX, 1.0)]).level(0.0)
        }),
        one(|| {
            let x = band("Castle of the clockmaker")
                .group(track_at(0), &[(T::DUTY, 0.125), (T::SUSTAIN, 0.3)])
                .group(track_at(1), &[(T::DUTY, 0.25), (T::SUSTAIN, 0.1), (T::DECAY, 0.2)]);
            let x = part(
                x,
                1,
                [
                    "E5 D5 C5 B4 A4 . C5 . B4 . D5 . G#4 . . . C5 B4 A4 G#4 F4 . A4 . E4 . F4 . G#4 . B4 .",
                    "A3 E4 C4 E4 A3 E4 C4 E4 G#3 E4 B3 E4 G#3 E4 B3 E4 F3 C4 A3 C4 F3 C4 A3 C4 E3 B3 G#3 B3 E3 B3 G#3 B3",
                    "A2 . . . E2 . . . E2 . . . B2 . . . F2 . . . C3 . . . E2 . . . E3 . D3 .",
                    "C4 . C#4:7 . F#4:7 . C#4:7 . C4 . C#4:7 . F#4:7 . C#4:7 . C4 . C#4:7 . F#4:7 . C#4:7 . C4 . C#4:7 C#4:9 D4 . C#4:7 .",
                ],
            );
            let x = part(
                x,
                2,
                [
                    "A5 . G#5 . A5 . E5 . F5 . E5 . D5 . . . E5 . D5 . C5 . A4 . B4 . C5 . B4 . . .",
                    "A3 E4 C4 E4 A3 E4 C4 E4 D4 A4 F4 A4 D4 A4 F4 A4 A3 E4 C4 E4 A3 E4 C4 E4 E4 B4 G#4 B4 E4 B4 G#4 B4",
                    "A2 . . . C3 . . . D3 . . . F3 . . . A2 . . . C3 . . . E3 . . . E2 . G#2 .",
                    "C4 . C#4:7 . F#4:7 . C#4:7 . C4 . C#4:7 . F#4:7 . C#4:7 . C4 . C#4:7 . F#4:7 . C#4:7 . C4 . D4 . D4 D4 D4 D4",
                ],
            );
            runs(x, &[1.0, 2.0], 32.0).hall(2.0, 0.18).level(-0.7)
        }),
        one(|| {
            let x = band("Title in the stars")
                .group(
                    track_at(0),
                    &[
                        (T::CHIP, chip::PULSE as f32),
                        (T::DUTY, 0.5),
                        (T::ATTACK, 0.02),
                        (T::SUSTAIN, 0.8),
                        (T::RELEASE, 0.3),
                        (T::VIB, 0.4),
                    ],
                )
                .group(
                    track_at(1),
                    &[
                        (T::CHIP, chip::WAVE as f32),
                        (T::WAVE, wave("Glass")),
                        (T::OCTAVE, 1.0),
                        (T::SUSTAIN, 0.0),
                        (T::DECAY, 0.5),
                        (T::RELEASE, 0.4),
                    ],
                );
            let x = part(
                x,
                1,
                [
                    "E5 . . . . . D5 . C5 . . . G4 . . . A4 . . . . . B4 . C5 . . . . . . .",
                    "C4 E4 G4 C5 G4 E4 C4 E4 E4 G4 C5 E5 C5 G4 E4 G4 A3 C4 E4 A4 E4 C4 A3 C4 F3 A3 C4 F4 G3 B3 D4 G4",
                    "C3 . . . . . . . E3 . . . . . . . A2 . . . . . . . F2 . . . G2 . . .",
                    ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .",
                ],
            );
            let x = part(
                x,
                2,
                [
                    "F5 . . . . . E5 . D5 . . . A4 . . . B4 . . . C5 . D5 . G5 . . . . . . .",
                    "F4 A4 C5 F5 C5 A4 F4 A4 D4 F4 A4 D5 A4 F4 D4 F4 G3 B3 D4 G4 D4 B3 G3 B3 G3 C4 D4 G4 G3 B3 D4 F4",
                    "F2 . . . . . . . D3 . . . . . . . G2 . . . . . . . G2 . . . G3 . . .",
                    ". . . . . . . . C4:9 . . . F#4:5 . . . C4:9 . . . F#4:5 . F#4:5 . C4 . D4:9 . D4 . D4 D4",
                ],
            );
            runs(x, &[1.0, 2.0], 32.0).echo("1/8 dot", 0.45, 0.28).hall(3.0, 0.25).level(-1.1)
        }),
        one(|| {
            let x = band("Pocket dance")
                .group(track_at(1), &[(T::CHIP, chip::PULSE as f32), (T::DUTY, 0.5), (T::SUSTAIN, 0.0), (T::DECAY, 0.14)])
                .group(track_at(2), &[(T::CHIP, chip::WAVE as f32), (T::WAVE, wave("Bass")), (T::SUSTAIN, 0.7), (T::LEVEL, 0.9)]);
            let x = part(
                x,
                1,
                [
                    "G5 . F5 D5 . F5 . . G5 . F5 D5 . C5 . . A#4 . D5 F5 . G5 . . A5 . G5 F5 . D5 . .",
                    ". . G4/A37 . . . G4/A37 . . . G4/A37 . . . G4/A37 . . . D#4/A47 . . . D#4/A47 . . . F4/A47 . . . F4/A47 .",
                    "G2 . . G2 . G3 . G2 G2 . . G2 . G3 . F2 D#2 . . D#2 . D#3 . D#2 F2 . . F2 . F3 . F#2",
                    "C4 . A#4:7 . C4 . A#4:7 . C4 . A#4:7 . C4 D4:9 A#4:7 . C4 . A#4:7 . C4 . A#4:7 . C4 . A#4:7 . C4 D#4 D#4 D#4",
                ],
            );
            runs(x, &[1.0], 32.0).p(&[(P::BOX, 2.0)]).level(3.8)
        }),
        one(|| {
            let x = band("Lost in the cave")
                .group(
                    track_at(0),
                    &[(T::CHIP, chip::TRIANGLE as f32), (T::RING, 0.0), (T::SUSTAIN, 0.2), (T::DECAY, 0.5), (T::RELEASE, 0.5)],
                )
                .group(
                    track_at(1),
                    &[
                        (T::CHIP, chip::WAVE as f32),
                        (T::WAVE, wave("Bell")),
                        (T::SUSTAIN, 0.0),
                        (T::DECAY, 0.6),
                        (T::RELEASE, 0.5),
                        (T::LEVEL, 0.45),
                    ],
                );
            let x = part(
                x,
                1,
                [
                    "E4 . . G4 . . A#4 . . A4 . . . . . . D4 . . F4 . . G#4 . . G4 . . . . . .",
                    ". . B5 . . . . . . . . . E5 . . . . . A5 . . . . . . . . . D#5 . . .",
                    "E2 . . . . . . . E2 . . E2 . . . . D2 . . . . . . . D2 . . D2 . . D#2 .",
                    "C4:9 . . . . . . . . . . . C#4:5 . . . C4:9 . . . . . . . . . . C#4:4 C#4:6 . . .",
                ],
            );
            runs(x, &[1.0], 32.0).echo("1/4", 0.5, 0.35).hall(4.5, 0.35).level(2.4)
        }),
        one(|| {
            let x = band("You have won")
                .group(track_at(0), &[(T::DUTY, 0.5), (T::SUSTAIN, 0.7)])
                .group(track_at(1), &[(T::DUTY, 0.25), (T::SUSTAIN, 0.7), (T::LEVEL, 0.7)]);
            let x = part(
                x,
                1,
                [
                    "C5 C5 C5 C5 . . G#4 . . A#4 . . C5 . A#4 C5 . . . . . . . . . . . . = . . .",
                    "E4 E4 E4 E4 . . C4 . . D4 . . E4 . D4 E4/V44 . . . . . . . . . . . . = . . .",
                    "C3 C3 C3 C3 . . G#2 . . A#2 . . C3 . A#2 C3 . . G2 . . C2 . . . . . . = . . .",
                    "D4 D4 D4 C4 . . C4 . . C4 . . C4 D4 D4 C4 . . D4 . D4 C4 . . . . . . . . . .",
                ],
            );
            runs(x, &[1.0], 32.0).echo("1/8", 0.3, 0.15).hall(1.8, 0.2).level(-1.9)
        }),
    ]
}

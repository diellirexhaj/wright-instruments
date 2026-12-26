//! The ways to bend a wave: tubes, iron, tape, transistors, diodes, amplifiers, pedals, folds,
//! and things that are broken.

use crate::shape::{self, Shape, corner, fold, soft, starved, steps};
use std::sync::Arc;
use wright_dsp::store::{Later, Pool};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Tubes,
    Iron,
    Tape,
    Transistors,
    Diodes,
    Amps,
    Pedals,
    Folds,
    Numbers,
    Broken,
    Own,
}

pub const FAMILIES: [(&str, Family); 11] = [
    ("Tubes", Family::Tubes),
    ("Iron", Family::Iron),
    ("Tape", Family::Tape),
    ("Transistors", Family::Transistors),
    ("Diodes", Family::Diodes),
    ("Amplifiers", Family::Amps),
    ("Pedals", Family::Pedals),
    ("Folds", Family::Folds),
    ("Numbers", Family::Numbers),
    ("Broken", Family::Broken),
    ("Own", Family::Own),
];

#[derive(Clone, Copy)]
pub struct Style {
    pub name: &'static str,
    pub family: Family,
    pub curve: fn(f64) -> f64,
    /// Push that belongs to it, in dB.
    pub push: f32,
    /// Bias that the loudness pushes aside: tubes and tired supplies sag.
    pub sag: f32,
    /// Before the curve: low cut in Hz (0 none), then a bell (Hz, dB, Q).
    pub low: f32,
    pub before: (f32, f32, f32),
    /// After it: a bell and a high cut (0 none).
    pub after: (f32, f32, f32),
    pub high: f32,
    /// Holds each value: clock in Hz, 0 none.
    pub clock: f32,
    /// How much a moment depends on the one before, as in iron and tape, 0 to 1.
    pub memory: f32,
    /// Crackles and drops out by chance, 0 to 1.
    pub loose: f32,
}

const PLAIN: Style = Style {
    name: "",
    family: Family::Folds,
    curve: |x| x,
    push: 0.0,
    sag: 0.0,
    low: 0.0,
    before: (1000.0, 0.0, 1.0),
    after: (1000.0, 0.0, 1.0),
    high: 0.0,
    clock: 0.0,
    memory: 0.0,
    loose: 0.0,
};
const TUBE: Style = Style { family: Family::Tubes, ..PLAIN };
const IRON: Style = Style { family: Family::Iron, ..PLAIN };
const TAPE: Style = Style { family: Family::Tape, ..PLAIN };
const CHIP: Style = Style { family: Family::Transistors, ..PLAIN };
const DIODE: Style = Style { family: Family::Diodes, ..PLAIN };
const AMP: Style = Style { family: Family::Amps, ..PLAIN };
const PEDAL: Style = Style { family: Family::Pedals, ..PLAIN };
const FOLD: Style = Style { family: Family::Folds, ..PLAIN };
const BITS: Style = Style { family: Family::Numbers, ..PLAIN };
const WRECK: Style = Style { family: Family::Broken, ..PLAIN };

/// Exponential corner of a diode with its own voltage for each side.
fn diode(x: f64, up: f64, down: f64) -> f64 {
    if x >= 0.0 { up * (1.0 - (-x / up).exp()) } else { -down * (1.0 - (x / down).exp()) }
}

/// Uneven little waves, always the same.
fn rust(x: f64) -> f64 {
    0.5 * (7.3 * x).sin() + 0.3 * (17.9 * x + 1.0).sin() + 0.2 * (41.3 * x + 2.0).sin()
}

pub const STYLES: &[Style] = &[
    Style { name: "Clean tube", curve: |x| soft(x, 1.3, 1.0), push: 0.0, sag: 0.05, ..TUBE },
    Style { name: "Warm tube", curve: |x| soft(x, 1.1, 0.62), push: 3.0, sag: 0.12, before: (180.0, 1.5, 0.6), high: 16_000.0, ..TUBE },
    Style {
        name: "Hot tube",
        curve: |x| soft(soft(x, 1.0, 0.5) * 1.5, 0.95, 0.75),
        push: 8.0,
        sag: 0.22,
        before: (900.0, 2.0, 0.5),
        high: 12_000.0,
        ..TUBE
    },
    Style { name: "Tube in class B", curve: |x| soft(starved(x, 0.05) * 1.1, 0.9, 0.9), push: 6.0, sag: 0.1, high: 13_000.0, ..TUBE },
    Style {
        name: "Input iron",
        curve: |x| {
            let y = soft(x, 1.0, 0.92);
            y - 0.22 * y * y * y
        },
        push: 3.0,
        before: (45.0, 5.0, 0.5),
        after: (45.0, -3.0, 0.5),
        memory: 0.25,
        ..IRON
    },
    Style {
        name: "Output iron",
        curve: |x| soft(x, 0.85, 0.95),
        push: 5.0,
        before: (70.0, 7.0, 0.5),
        after: (70.0, -4.0, 0.5),
        memory: 0.5,
        high: 15_000.0,
        ..IRON
    },
    Style {
        name: "Old iron",
        curve: |x| corner(x, 0.8, 0.65, 0.8),
        push: 8.0,
        before: (110.0, 9.0, 0.6),
        after: (110.0, -5.0, 0.6),
        memory: 0.85,
        high: 8500.0,
        ..IRON
    },
    Style {
        name: "Fresh tape",
        curve: |x| soft(x, 0.95, 0.95),
        push: 2.0,
        before: (6000.0, 5.0, 0.4),
        after: (6000.0, -5.0, 0.4),
        memory: 0.3,
        high: 17_000.0,
        ..TAPE
    },
    Style {
        name: "Full tape",
        curve: |x| 0.92 * (1.15 * x).tanh(),
        push: 9.0,
        before: (5000.0, 8.0, 0.4),
        after: (5000.0, -8.0, 0.4),
        memory: 0.55,
        high: 13_000.0,
        ..TAPE
    },
    Style {
        name: "Cassette",
        curve: |x| 0.7 * (1.5 * x).tanh(),
        push: 11.0,
        low: 45.0,
        before: (4000.0, 9.0, 0.4),
        after: (4000.0, -8.0, 0.4),
        memory: 0.8,
        high: 8000.0,
        ..TAPE
    },
    Style { name: "Mixing desk", curve: |x| corner(x, 1.0, 1.0, 0.7), push: 3.0, ..CHIP },
    Style {
        name: "Pushed channel",
        curve: |x| {
            let y = corner(x, 1.0, 0.75, 0.4);
            y + 0.07 * (4.0 * y).sin()
        },
        push: 8.0,
        before: (2500.0, 3.0, 0.5),
        low: 30.0,
        ..CHIP
    },
    Style {
        name: "Germanium",
        curve: |x| if x > 0.0 { 0.8 * (1.25 * x).tanh() } else { 0.45 * (2.2 * x).tanh() },
        push: 9.0,
        sag: 0.35,
        high: 9000.0,
        ..CHIP
    },
    Style {
        name: "Field effect",
        curve: |x| {
            let y = (x + 0.25).clamp(-0.9, 1.6);
            soft(0.75 * y * y.abs() + 0.45 * y, 1.0, 0.7) - 0.158
        },
        push: 5.0,
        sag: 0.1,
        high: 15_000.0,
        ..CHIP
    },
    Style { name: "Soft diodes", curve: |x| diode(x, 0.8, 0.8), push: 6.0, high: 14_000.0, ..DIODE },
    Style { name: "Hard diodes", curve: |x| corner(x, 0.6, 0.6, 0.15), push: 8.0, low: 50.0, high: 11_000.0, ..DIODE },
    Style { name: "Two and one", curve: |x| diode(x, 1.0, 0.42), push: 9.0, low: 70.0, before: (800.0, 3.0, 0.6), high: 9000.0, ..DIODE },
    Style {
        name: "Ring of diodes",
        curve: |x| {
            let y = soft(x, 1.2, 1.2);
            0.8 * y * y.abs() + 0.12 * y
        },
        push: 8.0,
        high: 14_000.0,
        ..DIODE
    },
    Style {
        name: "Small combo",
        curve: |x| soft(soft(x, 1.0, 0.6) * 1.8, 0.8, 0.6),
        push: 11.0,
        sag: 0.3,
        low: 120.0,
        before: (1100.0, 5.0, 0.5),
        after: (2600.0, 4.0, 0.8),
        high: 4600.0,
        ..AMP
    },
    Style {
        name: "Large combo",
        curve: |x| corner(soft(x, 1.1, 0.8) * 1.4, 0.9, 0.8, 0.6),
        push: 8.0,
        sag: 0.12,
        low: 70.0,
        before: (2200.0, 4.0, 0.5),
        after: (420.0, -4.0, 0.7),
        high: 6200.0,
        ..AMP
    },
    Style {
        name: "Loud stack",
        curve: |x| 0.8 * (2.0 * soft(x, 1.0, 0.5)).tanh(),
        push: 17.0,
        sag: 0.2,
        low: 140.0,
        before: (900.0, 7.0, 0.4),
        after: (3000.0, 5.0, 0.8),
        high: 5000.0,
        ..AMP
    },
    Style {
        name: "Lead stack",
        curve: |x| 0.75 * (3.0 * corner(x, 0.8, 0.5, 0.5)).tanh(),
        push: 26.0,
        sag: 0.1,
        low: 220.0,
        before: (1400.0, 9.0, 0.5),
        after: (650.0, -6.0, 0.8),
        high: 5600.0,
        ..AMP
    },
    Style {
        name: "Bass amplifier",
        curve: |x| soft(x, 1.0, 0.7),
        push: 9.0,
        sag: 0.2,
        before: (500.0, 4.0, 0.5),
        after: (90.0, 3.0, 0.7),
        high: 3600.0,
        ..AMP
    },
    Style {
        name: "Overdrive",
        curve: |x| diode(1.3 * x, 0.7, 0.62),
        push: 14.0,
        low: 350.0,
        before: (750.0, 4.0, 0.6),
        high: 4200.0,
        ..PEDAL
    },
    Style {
        name: "Distortion",
        curve: |x| corner(1.6 * x, 0.65, 0.65, 0.1),
        push: 21.0,
        low: 110.0,
        before: (1500.0, 3.0, 0.5),
        high: 6500.0,
        ..PEDAL
    },
    Style {
        name: "Round fuzz",
        curve: |x| if x > 0.0 { 0.85 * (3.0 * x).tanh() } else { 0.4 * (6.0 * x).tanh() },
        push: 20.0,
        sag: 0.35,
        low: 40.0,
        high: 5000.0,
        ..PEDAL
    },
    Style {
        name: "Torn fuzz",
        curve: |x| 0.7 * (6.0 * starved(x, 0.18)).tanh(),
        push: 20.0,
        sag: 0.3,
        low: 80.0,
        after: (900.0, -8.0, 0.7),
        high: 7000.0,
        ..PEDAL
    },
    Style {
        name: "Octave fuzz",
        curve: |x| 0.9 * (2.6 * (x.abs() - 0.1 * x)).tanh() - 0.1,
        push: 15.0,
        low: 130.0,
        before: (500.0, 4.0, 0.6),
        high: 7500.0,
        ..PEDAL
    },
    Style { name: "Soft corner", curve: |x| soft(x, 1.0, 1.0), push: 4.0, ..FOLD },
    Style { name: "Hard corner", curve: |x| x.clamp(-1.0, 1.0), push: 4.0, ..FOLD },
    Style { name: "Sine fold", curve: |x| (std::f64::consts::FRAC_PI_2 * x).sin(), push: 6.0, ..FOLD },
    Style { name: "Straight fold", curve: fold, push: 6.0, ..FOLD },
    Style { name: "Half wave", curve: |x| soft(1.2 * x.max(0.0), 1.0, 1.0), push: 5.0, ..FOLD },
    Style { name: "Full wave", curve: |x| soft(1.1 * x.abs(), 1.0, 1.0), push: 5.0, ..FOLD },
    Style {
        name: "Ripples",
        curve: |x| {
            let y = soft(x, 1.0, 1.0);
            y + 0.28 * (9.0 * y).sin()
        },
        push: 5.0,
        ..FOLD
    },
    Style { name: "Coarse steps", curve: |x| steps(x.clamp(-1.0, 1.0), 6.0), push: 4.0, ..BITS },
    Style { name: "Slow clock", curve: |x| steps(x.clamp(-1.0, 1.0), 96.0), push: 3.0, clock: 7000.0, ..BITS },
    Style { name: "Runs over", curve: |x| (x + 1.0).rem_euclid(2.0) - 1.0, push: 3.0, ..BITS },
    Style {
        name: "Crossed wires",
        curve: |x| {
            let y = x.clamp(-1.0, 1.0);
            if y.abs() < 0.33 { 1.8 * y } else { 0.594 * y.signum() - 0.55 * (y - 0.33 * y.signum()) + 0.6 * steps(y, 4.0) }
        },
        push: 5.0,
        clock: 21_000.0,
        ..BITS
    },
    Style {
        name: "Dying battery",
        curve: |x| 0.8 * soft(starved(x, 0.2), 0.6, 0.35),
        push: 11.0,
        sag: 0.8,
        low: 60.0,
        high: 6000.0,
        loose: 0.15,
        ..WRECK
    },
    Style {
        name: "Torn speaker",
        curve: |x| {
            let y = soft(x, 0.9, 0.5);
            if x > 0.2 { y - 0.2 * (1.0 - (-(x - 0.2) * 9.0).exp()) * (1.0 + 0.9 * (13.0 * x).sin()) } else { y }
        },
        push: 8.0,
        low: 80.0,
        after: (1800.0, 4.0, 1.2),
        high: 4200.0,
        ..WRECK
    },
    Style {
        name: "Rust",
        curve: |x| {
            let y = soft(x, 0.9, 0.8);
            y + 0.16 * rust(y) * y.abs().min(0.5) * 2.0
        },
        push: 8.0,
        memory: 0.6,
        high: 9000.0,
        loose: 0.1,
        ..WRECK
    },
    Style { name: "Loose contact", curve: |x| corner(x, 0.9, 0.7, 0.3), push: 8.0, low: 40.0, high: 10_000.0, loose: 1.0, ..WRECK },
    Style { name: "Own curve", family: Family::Own, curve: |x| shape::soft(x, 1.0, 1.0), push: 3.0, ..PLAIN },
];
/// The one that is drawn.
pub const OWN: usize = STYLES.len() - 1;

pub const NAMES: &[&str] = &{
    let mut out = [""; STYLES.len()];
    let mut k = 0;
    while k < STYLES.len() {
        out[k] = STYLES[k].name;
        k += 1;
    }
    out
};

/// The curve of one style, which all who use it read together. The size to ask for is one more than
/// the place of the style.
pub fn shape() -> Later<Arc<Shape>> {
    static SHAPES: Pool<usize, Shape> = Pool::new();
    Later::new(|size| SHAPES.get(size - 1, || Shape::new(STYLES[size - 1].curve)))
}

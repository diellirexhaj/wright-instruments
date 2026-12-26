//! Forty-three instruments that are blown.

use super::pipe::Family;

pub struct Kind {
    pub name: &'static str,
    pub family: Family,
    /// Sounding keys.
    pub low: u8,
    pub top: u8,
    /// Corner of the open end, in Hz: above it the sound leaves the tube instead of coming back.
    pub end: f32,
    /// Jet: how far the air stream is beside the edge, which makes the even partials. Reed: opening
    /// between the lips. Cone: milliseconds in which the reed is closed.
    pub shape: f32,
    /// Resonances outside the tube: Hz, dB, width.
    pub formants: [(f32, f32, f32); 3],
    /// Where the treble ends when played softly and loudly, in Hz.
    pub gleam: (f32, f32),
    /// Breath that is heard beside the tone, and where it lies.
    pub air: f32,
    pub hiss: f32,
    /// Seconds until the tone stands.
    pub start: f32,
    /// Speed of the vibrato, cents to each side, and how much of it is loudness.
    pub vibrato: (f32, f32, f32),
    pub keys: f32,
    pub gain: f32,
    /// Jet: how easily the first moment of a tone jumps up into the next register.
    pub jump: f32,
    /// A skin of reed paper over a hole that buzzes along.
    pub paper: f32,
    /// Two pipes blown at once and this many cents apart, 0 for one.
    pub twin: f32,
    /// Reed: 1 takes away the steady part of the pressure, which does not leave the tube.
    pub moving: f32,
    /// A bag, or cheeks that breathe in a circle, keep the pressure the same.
    pub steady: bool,
    /// Pipes that sound along: key, left or right.
    pub drones: &'static [(f32, f32)],
}

const fn kind(name: &'static str, family: Family, low: u8, top: u8) -> Kind {
    Kind {
        name,
        family,
        low,
        top,
        end: 2500.0,
        shape: 0.3,
        formants: [(1000.0, 0.0, 1.0); 3],
        gleam: (3000.0, 9000.0),
        air: 0.3,
        hiss: 3000.0,
        start: 0.04,
        vibrato: (5.4, 15.0, 0.3),
        keys: 1.0,
        gain: 1.0,
        jump: 1.0,
        paper: 0.0,
        twin: 0.0,
        moving: 0.0,
        steady: false,
        drones: &[],
    }
}

use Family::{Closed, Cone, Jet, Reed};

pub const KINDS: [Kind; 43] = [
    Kind {
        end: 3200.0,
        shape: 0.42,
        formants: [(800.0, 2.0, 1.0), (2400.0, -2.0, 1.0), (5000.0, 0.0, 1.0)],
        gleam: (1500.0, 6500.0),
        air: 0.9,
        hiss: 3400.0,
        start: 0.045,
        vibrato: (5.2, 14.0, 0.8),
        ..kind("Flute", Jet, 59, 98)
    },
    Kind {
        end: 6000.0,
        shape: 0.35,
        formants: [(1800.0, 2.0, 1.0), (3500.0, 1.0, 1.0), (7000.0, 0.0, 1.0)],
        gleam: (3500.0, 11000.0),
        air: 0.8,
        hiss: 5200.0,
        start: 0.028,
        vibrato: (5.6, 14.0, 0.7),
        keys: 0.6,
        ..kind("Piccolo", Jet, 74, 108)
    },
    Kind {
        end: 2300.0,
        shape: 0.46,
        formants: [(500.0, 3.0, 0.9), (1500.0, -2.0, 1.0), (4000.0, -2.0, 1.0)],
        gleam: (1100.0, 4800.0),
        air: 1.2,
        hiss: 2400.0,
        start: 0.065,
        vibrato: (4.9, 15.0, 0.8),
        ..kind("Alto flute", Jet, 55, 91)
    },
    Kind {
        end: 3600.0,
        shape: 0.16,
        formants: [(1200.0, 1.0, 1.0), (3000.0, 1.0, 1.0), (6000.0, 0.0, 1.0)],
        gleam: (3500.0, 6500.0),
        air: 0.45,
        hiss: 4200.0,
        start: 0.022,
        vibrato: (5.0, 8.0, 0.4),
        keys: 0.15,
        ..kind("Recorder", Jet, 60, 98)
    },
    Kind {
        end: 5000.0,
        shape: 0.30,
        formants: [(2000.0, 3.0, 1.0), (4200.0, 2.0, 1.0), (7000.0, 0.0, 1.0)],
        gleam: (5000.0, 9000.0),
        air: 0.8,
        hiss: 5000.0,
        start: 0.016,
        vibrato: (5.4, 12.0, 0.5),
        keys: 0.1,
        ..kind("Tin whistle", Jet, 72, 98)
    },
    Kind {
        end: 2600.0,
        shape: 0.10,
        formants: [(700.0, 2.0, 1.0), (2200.0, 0.0, 1.0), (5000.0, 0.0, 1.0)],
        gleam: (1300.0, 5200.0),
        air: 2.4,
        hiss: 2600.0,
        start: 0.030,
        vibrato: (5.3, 16.0, 1.0),
        keys: 0.0,
        ..kind("Pan flute", Closed, 55, 93)
    },
    Kind {
        end: 2300.0,
        shape: 0.62,
        formants: [(700.0, 3.0, 1.0), (1900.0, 2.0, 1.2), (4000.0, 0.0, 1.0)],
        gleam: (1300.0, 6000.0),
        air: 2.6,
        hiss: 2300.0,
        start: 0.080,
        vibrato: (4.6, 30.0, 1.0),
        keys: 0.0,
        ..kind("Shakuhachi", Jet, 57, 93)
    },
    Kind {
        end: 2100.0,
        shape: 0.50,
        formants: [(600.0, 3.0, 1.0), (1700.0, 0.0, 1.0), (4000.0, -2.0, 1.0)],
        gleam: (1200.0, 5200.0),
        air: 1.7,
        hiss: 2300.0,
        start: 0.060,
        vibrato: (5.0, 22.0, 0.8),
        keys: 0.0,
        ..kind("Bansuri", Jet, 52, 88)
    },
    Kind {
        end: 900.0,
        shape: 0.12,
        formants: [(700.0, 0.0, 1.0), (2000.0, -4.0, 1.0), (4000.0, -4.0, 1.0)],
        gleam: (1100.0, 2600.0),
        air: 0.9,
        hiss: 2600.0,
        start: 0.035,
        vibrato: (5.0, 14.0, 0.7),
        keys: 0.0,
        ..kind("Ocarina", Jet, 57, 89)
    },
    Kind {
        end: 1500.0,
        shape: 0.36,
        formants: [(1500.0, 2.0, 1.1), (3000.0, 2.0, 1.2), (5500.0, -2.0, 1.0)],
        gleam: (1500.0, 9000.0),
        air: 0.35,
        hiss: 3800.0,
        start: 0.030,
        vibrato: (5.2, 7.0, 0.25),
        ..kind("Clarinet", Reed, 50, 94)
    },
    Kind {
        end: 850.0,
        shape: 0.38,
        formants: [(450.0, 2.0, 1.0), (1500.0, 2.0, 1.1), (3000.0, 0.0, 1.0)],
        gleam: (900.0, 6500.0),
        air: 0.45,
        hiss: 2600.0,
        start: 0.045,
        vibrato: (4.8, 6.0, 0.25),
        keys: 1.4,
        ..kind("Bass clarinet", Reed, 34, 82)
    },
    Kind {
        end: 1300.0,
        shape: 0.42,
        formants: [(1150.0, 6.0, 1.6), (2900.0, 6.0, 1.8), (4800.0, 0.0, 1.5)],
        gleam: (3000.0, 9500.0),
        air: 0.16,
        hiss: 4500.0,
        start: 0.026,
        vibrato: (5.5, 13.0, 0.5),
        ..kind("Oboe", Cone, 58, 93)
    },
    Kind {
        end: 1000.0,
        shape: 0.56,
        formants: [(930.0, 6.0, 1.6), (2300.0, 4.0, 1.7), (4000.0, 0.0, 1.5)],
        gleam: (2300.0, 7500.0),
        air: 0.18,
        hiss: 3800.0,
        start: 0.032,
        vibrato: (5.3, 14.0, 0.5),
        ..kind("English horn", Cone, 52, 84)
    },
    Kind {
        end: 500.0,
        shape: 1.02,
        formants: [(470.0, 6.0, 1.5), (1180.0, 3.0, 1.6), (2300.0, 0.0, 1.5)],
        gleam: (1300.0, 5000.0),
        air: 0.22,
        hiss: 2600.0,
        start: 0.034,
        vibrato: (5.2, 14.0, 0.5),
        keys: 1.3,
        ..kind("Bassoon", Cone, 34, 77)
    },
    Kind {
        end: 1300.0,
        shape: 0.46,
        formants: [(1100.0, 3.0, 1.2), (2600.0, 4.0, 1.4), (4500.0, 1.0, 1.3)],
        gleam: (2400.0, 11000.0),
        air: 0.45,
        hiss: 4200.0,
        start: 0.026,
        vibrato: (5.5, 20.0, 0.4),
        ..kind("Soprano saxophone", Cone, 56, 88)
    },
    Kind {
        end: 950.0,
        shape: 0.62,
        formants: [(850.0, 3.0, 1.1), (1900.0, 3.0, 1.3), (3600.0, 2.0, 1.3)],
        gleam: (1900.0, 10000.0),
        air: 0.55,
        hiss: 3600.0,
        start: 0.028,
        vibrato: (5.4, 22.0, 0.4),
        ..kind("Alto saxophone", Cone, 49, 82)
    },
    Kind {
        end: 750.0,
        shape: 0.86,
        formants: [(620.0, 3.0, 1.1), (1500.0, 3.0, 1.3), (3000.0, 2.0, 1.3)],
        gleam: (1500.0, 9000.0),
        air: 0.70,
        hiss: 3000.0,
        start: 0.030,
        vibrato: (5.2, 24.0, 0.4),
        keys: 1.2,
        ..kind("Tenor saxophone", Cone, 44, 77)
    },
    Kind {
        end: 560.0,
        shape: 1.25,
        formants: [(430.0, 3.0, 1.0), (1100.0, 3.0, 1.2), (2500.0, 2.0, 1.3)],
        gleam: (1200.0, 8000.0),
        air: 0.65,
        hiss: 2600.0,
        start: 0.034,
        vibrato: (5.0, 20.0, 0.4),
        keys: 1.5,
        ..kind("Baritone saxophone", Cone, 36, 70)
    },
    Kind {
        end: 1000.0,
        shape: 0.34,
        formants: [(1000.0, 4.0, 1.4), (2400.0, 5.0, 1.5), (4200.0, 2.0, 1.4)],
        gleam: (8000.0, 9000.0),
        air: 0.10,
        hiss: 5000.0,
        start: 0.012,
        vibrato: (5.5, 6.0, 0.1),
        keys: 0.0,
        steady: true,
        drones: &[(57.0, -0.5), (57.0, 0.5), (45.0, 0.1)],
        ..kind("Bagpipe", Cone, 65, 84)
    },
    Kind {
        end: 520.0,
        shape: 1.10,
        formants: [(480.0, 5.0, 1.3), (1250.0, 4.0, 1.5), (2600.0, -3.0, 1.3)],
        gleam: (1100.0, 3600.0),
        air: 0.55,
        hiss: 2000.0,
        start: 0.050,
        vibrato: (5.0, 26.0, 0.5),
        keys: 0.0,
        ..kind("Duduk", Cone, 53, 77)
    },
    Kind {
        end: 1700.0,
        shape: 0.50,
        formants: [(380.0, 3.0, 0.9), (1100.0, -1.0, 1.0), (3000.0, -3.0, 1.0)],
        gleam: (800.0, 3600.0),
        air: 1.4,
        hiss: 1900.0,
        start: 0.060,
        vibrato: (4.7, 14.0, 0.8),
        keys: 1.4,
        ..kind("Bass flute", Jet, 48, 84)
    },
    Kind {
        end: 300.0,
        shape: 2.00,
        formants: [(250.0, 5.0, 1.4), (620.0, 3.0, 1.5), (1300.0, 0.0, 1.4)],
        gleam: (900.0, 3400.0),
        air: 0.30,
        hiss: 1800.0,
        start: 0.060,
        vibrato: (4.8, 8.0, 0.4),
        keys: 1.8,
        ..kind("Contrabassoon", Cone, 22, 58)
    },
    Kind {
        end: 2000.0,
        shape: 0.34,
        formants: [(1900.0, 2.0, 1.1), (3700.0, 2.0, 1.2), (6500.0, -1.0, 1.0)],
        gleam: (2000.0, 11000.0),
        air: 0.35,
        hiss: 4600.0,
        start: 0.024,
        vibrato: (5.4, 7.0, 0.25),
        keys: 0.8,
        ..kind("Small clarinet", Reed, 55, 98)
    },
    Kind {
        // A cane blown over its bare rim: more breath than any other flute, and it jumps between registers.
        end: 2600.0,
        shape: 0.56,
        formants: [(650.0, 2.5, 1.0), (1800.0, 3.0, 1.2), (3600.0, 1.0, 1.0)],
        gleam: (1500.0, 6800.0),
        air: 2.5,
        hiss: 2700.0,
        start: 0.065,
        vibrato: (5.0, 24.0, 0.9),
        keys: 0.0,
        jump: 2.0,
        ..kind("Ney", Jet, 55, 91)
    },
    Kind {
        // The long shepherd flute of the Balkans, rim-blown as well, with a brighter edge.
        end: 3400.0,
        shape: 0.6,
        formants: [(900.0, 2.5, 1.0), (2600.0, 3.0, 1.1), (5000.0, 1.0, 1.0)],
        gleam: (1800.0, 8000.0),
        air: 1.7,
        hiss: 3300.0,
        start: 0.04,
        vibrato: (5.3, 18.0, 0.7),
        keys: 0.0,
        jump: 1.8,
        ..kind("Kaval", Jet, 62, 98)
    },
    Kind {
        // A short cone that ends in a wide bell, and a soft reed that the lips do not touch.
        end: 1900.0,
        shape: 0.3,
        formants: [(1250.0, 7.0, 1.6), (3100.0, 8.0, 1.6), (5000.0, 3.0, 1.4)],
        gleam: (6000.0, 13000.0),
        air: 0.12,
        hiss: 5200.0,
        start: 0.014,
        vibrato: (5.6, 22.0, 0.15),
        keys: 0.0,

        ..kind("Zurna", Cone, 58, 86)
    },
    Kind {
        // The goatskin bagpipe of the Balkans with its one long drone.
        end: 1200.0,
        shape: 0.36,
        formants: [(1150.0, 5.0, 1.5), (2700.0, 5.0, 1.5), (4600.0, 1.0, 1.4)],
        gleam: (7000.0, 8500.0),
        air: 0.1,
        hiss: 4800.0,
        start: 0.01,
        vibrato: (5.8, 18.0, 0.15),
        keys: 0.0,
        steady: true,
        drones: &[(45.0, 0.3)],
        ..kind("Gaida", Cone, 62, 84)
    },
    Kind {
        end: 4200.0,
        shape: 0.36,
        formants: [(1500.0, 3.0, 1.0), (3200.0, 3.0, 1.1), (6000.0, 5.0, 1.2)],
        gleam: (3000.0, 10500.0),
        air: 0.6,
        hiss: 4600.0,
        start: 0.026,
        vibrato: (5.5, 16.0, 0.7),
        keys: 0.0,
        paper: 1.0,
        ..kind("Dizi", Jet, 62, 100)
    },
    Kind {
        end: 3300.0,
        shape: 0.5,
        formants: [(1000.0, 3.0, 1.0), (2600.0, 2.0, 1.1), (5200.0, 1.0, 1.0)],
        gleam: (1900.0, 8200.0),
        air: 1.4,
        hiss: 3500.0,
        start: 0.035,
        vibrato: (5.6, 22.0, 0.9),
        keys: 0.0,
        jump: 1.4,
        ..kind("Quena", Jet, 67, 98)
    },
    Kind {
        end: 2900.0,
        shape: 0.24,
        formants: [(900.0, 3.0, 1.0), (2500.0, 1.0, 1.0), (5000.0, 0.0, 1.0)],
        gleam: (2400.0, 6500.0),
        air: 1.3,
        hiss: 3000.0,
        start: 0.026,
        vibrato: (5.0, 12.0, 0.6),
        keys: 0.05,

        ..kind("Low whistle", Jet, 62, 90)
    },
    Kind {
        end: 1100.0,
        shape: 0.42,
        formants: [(950.0, 5.0, 1.4), (2100.0, 4.0, 1.5), (4000.0, 0.0, 1.4)],
        gleam: (3800.0, 6500.0),
        air: 0.12,
        hiss: 4000.0,
        start: 0.016,
        vibrato: (5.2, 12.0, 0.2),
        keys: 0.1,
        steady: true,
        drones: &[(62.0, -0.35), (50.0, 0.35), (38.0, 0.0)],
        ..kind("Uilleann pipes", Cone, 62, 86)
    },
    Kind {
        // Two canes side by side, never quite in tune with each other, which beat.
        end: 2400.0,
        shape: 0.3,
        formants: [(1300.0, 6.0, 1.5), (2700.0, 6.0, 1.5), (4700.0, 2.0, 1.3)],
        gleam: (6000.0, 9000.0),
        air: 0.15,
        hiss: 4600.0,
        start: 0.014,
        vibrato: (5.8, 14.0, 0.1),
        keys: 0.0,
        twin: 18.0,
        steady: true,
        moving: 1.0,
        ..kind("Mijwiz", Reed, 62, 81)
    },
    Kind {
        end: 1300.0,
        shape: 0.4,
        formants: [(900.0, 5.0, 1.4), (2200.0, 6.0, 1.6), (4200.0, 1.0, 1.4)],
        gleam: (3200.0, 9500.0),
        air: 0.18,
        hiss: 4200.0,
        start: 0.03,
        vibrato: (5.2, 24.0, 0.3),
        keys: 0.0,

        ..kind("Shehnai", Cone, 58, 86)
    },
    Kind {
        end: 2100.0,
        shape: 0.26,
        formants: [(1600.0, 7.0, 1.6), (3400.0, 6.0, 1.6), (6000.0, 2.0, 1.4)],
        gleam: (7000.0, 14000.0),
        air: 0.12,
        hiss: 5600.0,
        start: 0.014,
        vibrato: (5.8, 20.0, 0.2),
        keys: 0.0,

        ..kind("Suona", Cone, 62, 93)
    },
    Kind {
        // The low clarinet of weddings in the Balkans and Turkey.
        end: 1250.0,
        shape: 0.38,
        formants: [(1200.0, 3.0, 1.1), (2600.0, 2.0, 1.2), (5000.0, -2.0, 1.0)],
        gleam: (1300.0, 8200.0),
        air: 0.4,
        hiss: 3400.0,
        start: 0.03,
        vibrato: (5.3, 14.0, 0.3),
        keys: 1.0,

        moving: 1.0,
        ..kind("Clarinet in G", Reed, 47, 90)
    },
    Kind {
        end: 1100.0,
        shape: 0.52,
        formants: [(700.0, 4.0, 1.2), (1900.0, 3.0, 1.4), (3800.0, -1.0, 1.3)],
        gleam: (1700.0, 6800.0),
        air: 0.35,
        hiss: 3600.0,
        start: 0.026,
        vibrato: (5.4, 20.0, 0.4),
        keys: 0.9,

        ..kind("Taragot", Cone, 56, 86)
    },
    Kind {
        end: 2200.0,
        shape: 0.48,
        formants: [(550.0, 3.0, 0.9), (1600.0, 0.0, 1.0), (4000.0, -2.0, 1.0)],
        gleam: (1100.0, 4600.0),
        air: 1.5,
        hiss: 2200.0,
        start: 0.07,
        vibrato: (4.8, 14.0, 0.8),
        keys: 0.0,

        ..kind("Xiao", Jet, 62, 91)
    },
    Kind {
        end: 1900.0,
        shape: 0.3,
        formants: [(500.0, 4.0, 0.9), (1500.0, 0.0, 1.0), (3500.0, -2.0, 1.0)],
        gleam: (1100.0, 4200.0),
        air: 1.3,
        hiss: 2100.0,
        start: 0.045,
        vibrato: (4.9, 26.0, 1.0),
        keys: 0.0,
        jump: 1.6,
        ..kind("Native flute", Jet, 57, 81)
    },
    Kind {
        // The loud band of the middle ages: a wide cone, and lips that rest on a ring.
        end: 1500.0,
        shape: 0.42,
        formants: [(1050.0, 6.0, 1.5), (2600.0, 7.0, 1.6), (4400.0, 2.0, 1.4)],
        gleam: (5000.0, 11500.0),
        air: 0.14,
        hiss: 4800.0,
        start: 0.018,
        vibrato: (5.4, 10.0, 0.2),
        keys: 0.0,

        ..kind("Shawm", Cone, 57, 86)
    },
    Kind {
        // A cap hides the reed, so nothing but the breath can shape the tone, and that is always the same.
        end: 1900.0,
        shape: 0.34,
        formants: [(900.0, 4.0, 1.4), (2100.0, 6.0, 1.6), (3800.0, 3.0, 1.4)],
        gleam: (7000.0, 8500.0),
        air: 0.1,
        hiss: 4200.0,
        start: 0.012,
        vibrato: (5.0, 4.0, 0.1),
        keys: 0.1,
        steady: true,
        moving: 1.0,
        ..kind("Crumhorn", Reed, 48, 74)
    },
    Kind {
        // Three pipes with metal tongues in a gourd; one of them only holds a tone.
        end: 1300.0,
        shape: 0.36,
        formants: [(700.0, 3.0, 1.1), (1900.0, 2.0, 1.2), (4200.0, -2.0, 1.0)],
        gleam: (1600.0, 5200.0),
        air: 0.3,
        hiss: 3200.0,
        start: 0.03,
        vibrato: (5.0, 16.0, 0.5),
        keys: 0.0,
        drones: &[(64.0, 0.35)],
        moving: 1.0,
        ..kind("Hulusi", Reed, 60, 81)
    },
    Kind {
        end: 1500.0,
        shape: 0.42,
        formants: [(800.0, 5.0, 1.3), (1700.0, 6.0, 1.5), (3300.0, 3.0, 1.3)],
        gleam: (3200.0, 9000.0),
        air: 0.3,
        hiss: 3400.0,
        start: 0.03,
        vibrato: (5.0, 38.0, 0.3),
        keys: 0.0,

        moving: 1.0,
        ..kind("Piri", Reed, 56, 79)
    },
    Kind {
        end: 2400.0,
        shape: 0.28,
        formants: [(800.0, 3.0, 1.0), (2100.0, 0.0, 1.0), (4600.0, -1.0, 1.0)],
        gleam: (1500.0, 5600.0),
        air: 1.5,
        hiss: 2900.0,
        start: 0.035,
        vibrato: (5.6, 30.0, 0.9),
        keys: 0.0,
        jump: 1.3,
        ..kind("Suling", Jet, 60, 91)
    },
];

pub const SHAKUHACHI: usize = 6;
pub const BANSURI: usize = 7;
pub const BAGPIPE: usize = 18;
pub const NEY: usize = 23;
pub const KAVAL: usize = 24;
pub const ZURNA: usize = 25;
pub const GAIDA: usize = 26;
pub const DIZI: usize = 27;
pub const QUENA: usize = 28;
pub const LOW_WHISTLE: usize = 29;
pub const UILLEANN: usize = 30;
pub const MIJWIZ: usize = 31;
pub const SHEHNAI: usize = 32;
pub const SUONA: usize = 33;
pub const CLARINET_G: usize = 34;
pub const TARAGOT: usize = 35;
pub const XIAO: usize = 36;
pub const NATIVE: usize = 37;
pub const SHAWM: usize = 38;
pub const CRUMHORN: usize = 39;
pub const HULUSI: usize = 40;
pub const PIRI: usize = 41;
pub const SULING: usize = 42;

pub const NAMES: &[&str] = &NAMED;
const NAMED: [&str; KINDS.len()] = {
    let mut all = [""; KINDS.len()];
    let mut k = 0;
    while k < all.len() {
        all[k] = KINDS[k].name;
        k += 1;
    }
    all
};

//! Parameters that every plugin has: volume, movement, and for instruments the effect rack and
//! the keyboard.

use crate::def::{Curve, Def, Unit};
use crate::tuning::{NOTES, TEMPERAMENT_NAMES};

pub const SOURCES: &[&str] = &[
    "Off",
    "LFO 1",
    "LFO 2",
    "Mod wheel",
    "Pressure",
    "Velocity",
    "Expression",
    "Key",
    "Loudness",
    "Random",
    "Macro 1",
    "Macro 2",
    "Macro 3",
    "Macro 4",
];
pub const SHAPES: &[&str] = &["Sine", "Triangle", "Rise", "Fall", "Square", "Random", "Drift"];
pub const SYNC: &[&str] =
    &["Free", "4 bars", "2 bars", "1 bar", "1/2", "1/4", "1/4 T", "1/8", "1/8 dot", "1/8 T", "1/16", "1/16 T", "1/32"];
/// Length of the steps of [`SYNC`] in quarter notes.
pub const BEATS: [f32; 13] = [0.0, 16.0, 8.0, 4.0, 2.0, 1.0, 2.0 / 3.0, 0.5, 0.75, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

macro_rules! common {
    ($list:ident: $( $page:literal { $( $name:ident = $def:expr ),* $(,)? } )*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum C { $( $( $name ),* ),* }
        pub const $list: &[Def] = &[ $( $( $def.on_page($page) ),* ),* ];
    };
}

const DRIVES: &[&str] = &["Tube", "Tape", "Fuzz", "Fold", "Crush"];

common! { ALL:
    "Main" {
        BYPASS = Def::switch("bypass", "Bypass", false).personal(),
        VOLUME = Def::db("volume", "Volume", -60.0, 12.0, 0.0).personal()
    }
    "LFO 1" {
        LFO1_RATE = Def::hz("lfo1_rate", "Speed", 0.02, 30.0, 1.0),
        LFO1_SYNC = Def::pick("lfo1_sync", "Beat", SYNC, 0),
        LFO1_SHAPE = Def::pick("lfo1_shape", "Shape", SHAPES, 0)
    }
    "LFO 2" {
        LFO2_RATE = Def::hz("lfo2_rate", "Speed", 0.02, 30.0, 5.0),
        LFO2_SYNC = Def::pick("lfo2_sync", "Beat", SYNC, 0),
        LFO2_SHAPE = Def::pick("lfo2_shape", "Shape", SHAPES, 0)
    }
    "Macros" {
        MACRO1 = Def::pct("macro1", "Macro 1", 0.0),
        MACRO2 = Def::pct("macro2", "Macro 2", 0.0),
        MACRO3 = Def::pct("macro3", "Macro 3", 0.0),
        MACRO4 = Def::pct("macro4", "Macro 4", 0.0)
    }
    "Connection 1" { M1_FROM = Def::pick("m1_from", "From", SOURCES, 0), M1_TO = Def::target("m1_to", "To"), M1_AMOUNT = Def::both("m1_amount", "Amount", 0.0) }
    "Connection 2" { M2_FROM = Def::pick("m2_from", "From", SOURCES, 0), M2_TO = Def::target("m2_to", "To"), M2_AMOUNT = Def::both("m2_amount", "Amount", 0.0) }
    "Connection 3" { M3_FROM = Def::pick("m3_from", "From", SOURCES, 0), M3_TO = Def::target("m3_to", "To"), M3_AMOUNT = Def::both("m3_amount", "Amount", 0.0) }
    "Connection 4" { M4_FROM = Def::pick("m4_from", "From", SOURCES, 0), M4_TO = Def::target("m4_to", "To"), M4_AMOUNT = Def::both("m4_amount", "Amount", 0.0) }
    "Connection 5" { M5_FROM = Def::pick("m5_from", "From", SOURCES, 0), M5_TO = Def::target("m5_to", "To"), M5_AMOUNT = Def::both("m5_amount", "Amount", 0.0) }
    "Connection 6" { M6_FROM = Def::pick("m6_from", "From", SOURCES, 0), M6_TO = Def::target("m6_to", "To"), M6_AMOUNT = Def::both("m6_amount", "Amount", 0.0) }
    // Instruments have these on top.
    "Equaliser" {
        EQ = Def::switch("eq", "On", false),
        EQ_LOW = Def::db("eq_low", "Bass", -18.0, 18.0, 0.0),
        EQ_MID = Def::db("eq_mid", "Middle", -18.0, 18.0, 0.0),
        EQ_FREQ = Def::hz("eq_freq", "Middle at", 200.0, 6000.0, 900.0),
        EQ_HIGH = Def::db("eq_high", "Treble", -18.0, 18.0, 0.0),
        EQ_CUT = Def::hz("eq_cut", "Low cut", 10.0, 600.0, 10.0)
    }
    "Compressor" {
        COMP = Def::switch("comp", "On", false),
        COMP_AMOUNT = Def::pct("comp_amount", "Amount", 0.4),
        COMP_SPEED = Def::pct("comp_speed", "Speed", 0.5)
    }
    "Drive" {
        DRIVE = Def::switch("drive", "On", false),
        DRIVE_KIND = Def::pick("drive_kind", "Kind", DRIVES, 0),
        DRIVE_AMOUNT = Def::pct("drive_amount", "Amount", 0.3),
        DRIVE_TONE = Def::pct("drive_tone", "Tone", 0.6),
        DRIVE_MIX = Def::pct("drive_mix", "Mix", 1.0)
    }
    "Phaser" {
        PHASER = Def::switch("phaser", "On", false),
        PHASER_RATE = Def::hz("phaser_rate", "Speed", 0.03, 10.0, 0.4),
        PHASER_DEPTH = Def::pct("phaser_depth", "Depth", 0.7),
        PHASER_BACK = Def::pct("phaser_back", "Feedback", 0.4),
        PHASER_MIX = Def::pct("phaser_mix", "Mix", 0.5)
    }
    "Chorus" {
        CHORUS = Def::switch("chorus", "On", false),
        CHORUS_KIND = Def::pick("chorus_kind", "Kind", &["Chorus", "Ensemble", "Flanger", "Detune"], 0),
        CHORUS_RATE = Def::hz("chorus_rate", "Speed", 0.03, 10.0, 0.7),
        CHORUS_DEPTH = Def::pct("chorus_depth", "Depth", 0.5),
        CHORUS_MIX = Def::pct("chorus_mix", "Mix", 0.5)
    }
    "Tremolo" {
        TREM = Def::switch("trem", "On", false),
        TREM_KIND = Def::pick("trem_kind", "Kind", &["Left and right", "Loudness", "Filter"], 0),
        TREM_RATE = Def::hz("trem_rate", "Speed", 0.05, 20.0, 5.0),
        TREM_SYNC = Def::pick("trem_sync", "Beat", SYNC, 0),
        TREM_DEPTH = Def::pct("trem_depth", "Depth", 0.5)
    }
    "Delay" {
        DELAY = Def::switch("delay", "On", false),
        DELAY_KIND = Def::pick("delay_kind", "Kind", &["Clean", "Tape", "Ping-pong", "Dub"], 1),
        DELAY_TIME = Def::secs("delay_time", "Time", 0.01, 2.0, 0.35),
        DELAY_SYNC = Def::pick("delay_sync", "Beat", SYNC, 0),
        DELAY_BACK = Def::pct("delay_back", "Feedback", 0.35),
        DELAY_TONE = Def::pct("delay_tone", "Tone", 0.5),
        DELAY_MIX = Def::pct("delay_mix", "Mix", 0.25)
    }
    "Reverb" {
        REVERB = Def::switch("reverb", "On", false),
        REVERB_KIND = Def::pick("reverb_kind", "Kind", &["Room", "Chamber", "Hall", "Plate", "Church", "Cave"], 2),
        REVERB_DECAY = Def::secs("reverb_decay", "Decay", 0.2, 20.0, 1.8),
        REVERB_PRE = Def::secs("reverb_pre", "Before it starts", 0.0, 0.25, 0.012),
        REVERB_TONE = Def::pct("reverb_tone", "Tone", 0.5),
        REVERB_MIX = Def::pct("reverb_mix", "Mix", 0.2)
    }
    "End" {
        WIDTH = Def::num("width", "Width", 0.0, 2.0, 1.0, Unit::Percent)
    }
    "Tuning" {
        A4 = Def::num("a4", "Concert A", 392.0, 466.0, 440.0, Unit::Hz).personal(),
        TEMPERAMENT = Def::pick("temperament", "Temperament", TEMPERAMENT_NAMES, 0).personal(),
        ROOT = Def::pick("root", "Root", NOTES, 0).personal(),
        OCTAVE = Def::whole("octave", "Octave", -3.0, 3.0, 0.0).personal(),
        TRANSPOSE = Def::whole("transpose", "Transpose", -12.0, 12.0, 0.0).personal(),
        BEND = Def::whole("bend", "Bend range", 0.0, 48.0, 2.0).personal(),
        MPE = Def::switch("mpe", "MPE", false).personal()
    }
    "Touch" {
        VEL_SOFT = Def::num("vel_soft", "Softest key", 1.0, 100.0, 1.0, Unit::Whole).personal(),
        VEL_HARD = Def::num("vel_hard", "Hardest key", 40.0, 127.0, 127.0, Unit::Whole).personal(),
        VEL_CURVE = Def::both("vel_curve", "Curve", 0.0).personal(),
        VEL_FIXED = Def::num("vel_fixed", "Fixed", 0.0, 127.0, 0.0, Unit::Whole).personal(),
        PEDAL_FLIP = Def::switch("pedal_flip", "Pedal is reversed", false).personal(),
        SWELL = Def::num("swell", "Expression pedal range", 0.0, 60.0, 40.0, Unit::Db).curved(Curve::Line).personal()
    }
}

/// How many of the common parameters an effect has.
pub const FOR_EFFECTS: usize = C::EQ as usize;
pub const CONNECTIONS: usize = 6;

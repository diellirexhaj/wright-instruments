//! What all Wright instruments share. A plugin is a [`Spec`]: a list of parameters, an
//! [`Engine`] that makes the sound, sounds with a name, and a face. Everything else comes from
//! here: presets, undo, MIDI learn, movement, tuning, an effect rack, and the shell for hosts.

pub mod audio;
pub mod common;
mod def;
mod engine;
pub mod harness;
pub mod offscreen;
pub mod preset;
mod rack;
mod runner;
pub mod shared;
mod tuning;
pub mod ui;

pub use def::{Curve, Def, Kind, Unit, Values};
pub use engine::{Ctx, Engine, Event, Family, Heavy, Io, ORDER, SLICE, Slot, Slots, Spec};
pub use preset::Preset;
pub use rack::{Rack, shape};
pub use runner::Runner;
pub use shared::Shared;
pub use tuning::{NOTES, TEMPERAMENT_NAMES, Tuning, scala};

/// What a face needs.
pub mod face {
    pub use crate::ui::{Al, Face, Knob, Panel, Surface, Theme, between, clear, draw, light, rgb, shade};
    pub use egui::{Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Vec2, pos2, vec2};
}

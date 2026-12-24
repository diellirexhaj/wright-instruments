//! Sound devices and MIDI.

use super::pen::{AMBER, BACK, DIM, FAINT, GREEN, INK, LINE, Look, PANEL, Pen, RAISED, faded};
use super::source::{inputs, note, row, unless_said};
use crate::audio::Hint;
use crate::desk::Desk;
use eframe::egui::{Rect, Sense, Ui, vec2};
use std::sync::atomic::Ordering::Relaxed;
use wright_core::ui::Al;

const STEPS: [Option<u32>; 6] = [None, Some(64), Some(128), Some(256), Some(512), Some(1024)];
const NAMES: [&str; 6] = ["Automatic", "64", "128", "256", "512", "1024"];

pub fn show(ui: &mut Ui, area: Rect, desk: &mut Desk) {
    ui.painter().rect_filled(area, 0.0, BACK);
    let mut inner = ui.new_child(eframe::egui::UiBuilder::new().max_rect(area).id_salt("sound page"));
    inner.set_clip_rect(area);
    eframe::egui::ScrollArea::vertical().auto_shrink(false).show(&mut inner, |ui| {
        let top = ui.min_rect().min;
        let mut pen = Pen::new(ui, Rect::from_min_size(top, area.size()));
        let whole = (pen.w - 80.0).min(1060.0);
        let left = (pen.w - whole) / 2.0;
        pen.light(left, 44.0, 28.0, Al::Left, INK, "Sound and MIDI");
        let two = whole > 800.0;
        let w = if two { (whole - 36.0) / 2.0 } else { whole };
        let y = status(&mut pen, desk, left, 78.0, whole);
        let a = devices(&mut pen, desk, left, y, w);
        let b = if two { midi(&mut pen, desk, left + w + 36.0, y, w) } else { midi(&mut pen, desk, left, a, w) };
        ui.allocate_rect(Rect::from_min_size(top, vec2(area.width(), a.max(b) + 40.0)), Sense::hover());
    });
}

fn status(pen: &mut Pen, desk: &mut Desk, x: f32, y: f32, w: f32) -> f32 {
    let view = desk.sound(true);
    let delay = view.delay.map(|d| (format!("{:.0} ms", d.total().max(1.0)), d.verdict(), d.text()));
    let h = 116.0;
    pen.fill(x, y, w, h, 10.0, PANEL);
    pen.circle(x + 25.0, y + 29.0, 4.5, if view.running { GREEN } else { FAINT });
    let words = (w - 250.0).max(200.0);
    let tall = pen.para(x + 40.0, y + 20.0, words - 40.0, 13.0, INK, &view.status, 2);
    if let Some((_, _, text)) = &delay {
        pen.para(x + 40.0, y + 26.0 + tall, words - 40.0, 11.5, DIM, text, 3);
    }
    let rx = x + w - 24.0;
    if view.running {
        if let Some((ms, verdict, _)) = &delay {
            pen.light(rx, y + 32.0, 30.0, Al::Right, INK, ms);
            pen.text(rx, y + 60.0, 11.5, Al::Right, DIM, verdict);
        }
        if view.gaps > 0 {
            let gaps = format!("{} short gap{}", view.gaps, if view.gaps == 1 { "" } else { "s" });
            pen.text(rx - 108.0, y + 91.0, 11.5, Al::Right, AMBER, &gaps);
        }
        if pen.button("Switch off", Look::Plain, rx - 96.0, y + 76.0, 96.0, 30.0).clicked() {
            desk.audio.stop();
        }
    } else if pen.button("Switch on", Look::Strong, rx - 104.0, y + 42.0, 104.0, 34.0).clicked() {
        desk.start_sound();
    }
    let mut y = y + h + 12.0;
    if let Some(hint) = view.hint.filter(|_| view.running) {
        // What the player has chosen is no reason for a warning, only for a tip.
        let color = if matches!(hint, Hint::Share | Hint::Step) { DIM } else { AMBER };
        y += note(pen, x, y, w, color, hint.text()) + 8.0;
    }
    y + 12.0
}

fn devices(pen: &mut Pen, desk: &mut Desk, x: f32, mut y: f32, w: f32) -> f32 {
    let view = desk.sound(true);
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Output");
    y += 30.0;
    let usual = desk.prefs.sound.output.is_none();
    let mut chosen = None;
    if row(pen, "usual output", x, y, w, usual, "What the system uses", if usual { &view.output } else { "" }) && !usual {
        chosen = Some(None);
    }
    y += 40.0;
    for o in &view.devices.outputs {
        let on = desk.prefs.sound.output.as_ref() == Some(&o.name);
        if row(pen, ("output", &o.name), x, y, w, on, &o.name, unless_said("headphones", o.headphones, &o.name)) && !on {
            chosen = Some(Some(o.name.clone()));
        }
        y += 40.0;
    }
    if let Some(output) = chosen {
        desk.prefs.sound.output = output;
        desk.start_sound();
    }

    y += 14.0;
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Who uses the device");
    y += 30.0;
    let share = desk.prefs.sound.share;
    if let Some(k) = pen.choice("share", &["Shared with other programs", "This program alone"], Some(!share as usize), x, y, w, 36.0) {
        desk.prefs.sound.share = k == 0;
        desk.start_sound();
    }
    let about = if share {
        "Videos and music of other programs can be heard as well."
    } else {
        "The shortest delay. Other programs are silent on this output while you play."
    };
    pen.para(x, y + 44.0, w, 12.0, DIM, about, 2);
    y += 78.0;

    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Samples per step");
    y += 30.0;
    let now = STEPS.iter().position(|s| *s == desk.prefs.sound.step);
    if let Some(k) = pen.choice("step", &NAMES, now, x, y, w, 36.0) {
        desk.prefs.sound.step = STEPS[k];
        desk.start_sound();
    }
    pen.para(
        x,
        y + 44.0,
        w,
        12.0,
        DIM,
        "Few samples answer faster, many are safer. Automatic takes the smallest that plays without gaps.",
        2,
    );
    y += 92.0;

    y = inputs(pen, desk, &view, x, y, w);
    let text = if view.listening {
        "The input is open now."
    } else {
        "The input opens only when it is the source, or when you give it to an effect with a second input."
    };
    pen.para(x, y + 6.0, w, 12.0, DIM, text, 2);
    y + 44.0
}

pub const NOTES: [&str; 12] = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];

pub fn note_name(key: u32) -> String {
    format!("{}{}", NOTES[key as usize % 12], key as i32 / 12 - 1)
}

fn midi(pen: &mut Pen, desk: &mut Desk, x: f32, mut y: f32, w: f32) -> f32 {
    let view = desk.midi.view();
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "MIDI inputs");
    y += 30.0;
    if view.inputs.is_empty() {
        pen.fill(x, y, w, 74.0, 7.0, PANEL);
        pen.para(x + 18.0, y + 18.0, w - 36.0, 12.5, DIM, "No keyboard is connected. Plug one in, and it plays at once. Until then, the keys A to ; of the computer keyboard are piano keys, Z and X change the octave.", 3);
        y += 86.0;
    }
    let mut changed = false;
    for i in &view.inputs {
        let h = if i.fault.is_some() { 58.0 } else { 44.0 };
        pen.fill(x, y, w, h, 7.0, PANEL);
        let count = i.lamp.messages.load(Relaxed);
        let lit = lamp(pen, &i.name, count);
        pen.circle(x + 19.0, y + 22.0, 5.0, wright_core::ui::between(RAISED, GREEN, lit));
        let font = pen.font(13.0, false);
        let shown = pen.short(&font, &i.name, w - 190.0);
        pen.text(x + 38.0, y + 22.0, 13.0, Al::Left, if i.on { INK } else { FAINT }, &shown);
        if count > 0 && i.on {
            pen.text(x + w - 62.0, y + 22.0, 12.0, Al::Right, faded(DIM, 0.4 + 0.6 * lit), &note_name(i.lamp.note.load(Relaxed) & 255));
        }
        if let Some(fault) = &i.fault {
            pen.text(x + 38.0, y + 42.0, 11.5, Al::Left, AMBER, fault);
        }
        if pen.toggle(&i.name, x + w - 48.0, y + 12.0, i.on) {
            changed = true;
            if !desk.prefs.midi_off.remove(&i.name) {
                desk.prefs.midi_off.insert(i.name.clone());
            }
        }
        y += h + 4.0;
    }
    if changed {
        desk.midi.switch_off(&desk.prefs.midi_off);
    }

    y += 14.0;
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "MIDI output");
    y += 30.0;
    let mut chosen = None;
    if row(pen, "no midi output", x, y, w, view.output.is_none(), "None", "") {
        chosen = Some(None);
    }
    y += 40.0;
    let missing = view.output.iter().filter(|o| !view.outputs.contains(o));
    for o in view.outputs.iter().chain(missing) {
        let on = view.output.as_ref() == Some(o);
        let fault = view.output_fault.as_deref().filter(|_| on).unwrap_or("");
        if row(pen, ("midi output", o), x, y, w, on, o, fault) && !on {
            chosen = Some(Some(o.clone()));
        }
        y += 40.0;
    }
    if let Some(name) = chosen
        && name != desk.prefs.midi_out
    {
        desk.prefs.midi_out.clone_from(&name);
        desk.midi.choose_output(name);
    }
    pen.para(x, y + 4.0, w, 12.0, DIM, "Gets the notes that plugins send, such as the pattern of a drum machine.", 2);
    y += 44.0;

    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Metronome");
    y += 36.0;
    pen.text(x, y, 13.0, Al::Left, DIM, "Loudness");
    let level = desk.board.metronome_level.get();
    if let Some(t) = pen.slider("metronome level", x + 86.0, y, w - 96.0, level, 0.5) {
        desk.board.metronome_level.set(t);
    }
    y += 32.0;
    if pen.toggle("Count in before a recording", x, y - 10.0, desk.prefs.count_in) {
        desk.prefs.count_in = !desk.prefs.count_in;
    }
    pen.text(x + 46.0, y, 13.0, Al::Left, INK, "One bar to count in before a recording");
    pen.line((x, y + 30.0), (x + w, y + 30.0), 1.0, LINE);
    y += 50.0;
    pen.text(x, y, 11.5, Al::Left, FAINT, &format!("Wright Instruments {}. Free and open source.", env!("CARGO_PKG_VERSION")));
    y + 20.0
}

/// How bright a lamp is that lights up whenever a counter goes on, 0 to 1.
pub fn lamp(pen: &Pen, name: &str, count: u32) -> f32 {
    let id = eframe::egui::Id::unique(("lamp", name));
    let now = pen.ui.input(|i| i.time);
    let (seen, at): (u32, f64) = pen.ui.data(|d| d.get_temp(id)).unwrap_or((count, -10.0));
    let at = if seen != count { now } else { at };
    pen.ui.data_mut(|d| d.insert_temp(id, (count, at)));
    (1.0 - (now - at) as f32 / 0.35).clamp(0.0, 1.0)
}

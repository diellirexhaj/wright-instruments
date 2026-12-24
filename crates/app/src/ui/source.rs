//! The first tab when no instrument plays there: chooses where the sound comes from, and shows
//! the live input or the sound file.

use super::pen::{AMBER, BACK, BLUE, DARK, DIM, FAINT, GREEN, INK, Icon, LINE, Look, PANEL, PAPER, Pen, RAISED, faded};
use crate::audio::View;
use crate::backstage::File;
use crate::desk::{Desk, Page, Source};
use crate::ui::home::Home;
use eframe::egui::{Color32, CornerRadius, Rect, ScrollArea, Sense, Ui, UiBuilder, vec2};
use std::sync::atomic::Ordering::Relaxed;
use wright_core::Family;
use wright_core::ui::{Al, between, rgb};

pub fn show(ui: &mut Ui, area: Rect, desk: &mut Desk, home: &mut Home) {
    let view = desk.sound(true);
    ui.painter().rect_filled(area, 0.0, BACK);
    if matches!(desk.source, Source::Live) {
        // A list of many inputs is longer than a small window.
        let mut inner = ui.new_child(UiBuilder::new().max_rect(area).id_salt("live page"));
        inner.set_clip_rect(area);
        ScrollArea::vertical().auto_shrink(false).show(&mut inner, |ui| {
            let top = ui.min_rect().min;
            let end = live(&mut Pen::new(ui, Rect::from_min_size(top, area.size())), desk, &view);
            ui.allocate_rect(Rect::from_min_size(top, vec2(area.width(), end + 24.0)), Sense::hover());
        });
        return;
    }
    let mut pen = Pen::new(ui, area);
    match desk.source {
        Source::File => file(&mut pen, desk),
        _ => choose(&mut pen, desk, home),
    }
}

fn pick_file(desk: &mut Desk) {
    if let Some(path) = rfd::FileDialog::new().add_filter("Sound", &["wav"]).pick_file() {
        desk.play_file(path);
    }
}

fn choose(pen: &mut Pen, desk: &mut Desk, home: &mut Home) {
    const TALL: f32 = 252.0;
    const PICTURE: f32 = 128.0;
    let (w, h) = (pen.w, pen.h);
    let top = ((h - TALL - 64.0) / 2.0 - 12.0).max(24.0);
    pen.light(w / 2.0, top + 18.0, 28.0, Al::Mid, INK, "Where does the sound come from?");
    let (gap, y) = (18.0, top + 64.0);
    let cw = ((w - 80.0 - 2.0 * gap) / 3.0).min(290.0);
    let left = (w - 3.0 * cw - 2.0 * gap) / 2.0;
    let tiles = [
        ("Instrument", "Play one of the instruments with a MIDI keyboard, the computer keyboard or the mouse.", AMBER),
        ("Live input", "Guitar, voice or anything else that is plugged into this computer.", GREEN),
        ("Sound file", "A WAV file plays through the effects. You can also drop one on this window.", BLUE),
    ];
    for (k, (name, about, color)) in tiles.into_iter().enumerate() {
        let x = left + k as f32 * (cw + gap);
        let r = pen.click(("source", k), x, y, cw, TALL);
        r.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, format!("{name}: {about}")));
        let near = pen.ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), 0.15);
        pen.fill(x, y, cw, TALL, 12.0, between(PANEL, INK, 0.04 * near));
        let area = pen.rect(x, y, cw, PICTURE);
        let round = (12.0 * pen.k).round() as u8;
        pen.p.rect_filled(area, CornerRadius { nw: round, ne: round, sw: 0, se: 0 }, between(BACK, color, 0.05 + 0.04 * near));
        // The pictures move while the pointer is there.
        let time = pen.ui.input(|i| i.time) as f32;
        if near > 0.0 {
            pen.ui.ctx().request_repaint();
        }
        match k {
            0 => keys(pen, x, y, cw, PICTURE, color, near, time),
            1 => strings(pen, x, y, cw, PICTURE, color, near, time),
            _ => wave(pen, x, y, cw, PICTURE, color, near, time),
        }
        pen.line((x + 1.0, y + PICTURE), (x + cw - 1.0, y + PICTURE), 1.0, LINE);
        pen.medium(x + 20.0, y + PICTURE + 28.0, 17.0, Al::Left, INK, name);
        pen.para(x + 20.0, y + PICTURE + 46.0, cw - 40.0, 12.5, DIM, about, 4);
        pen.frame(x, y, cw, TALL, 12.0, between(LINE, color, 0.8 * near));
        if r.clicked() {
            match k {
                0 => {
                    home.only = Some(Family::Instrument);
                    home.search.clear();
                    desk.page = Page::Home;
                }
                1 => desk.play_live(),
                _ => pick_file(desk),
            }
        }
    }
}

/// Keys, and above them the notes that are played.
#[expect(clippy::too_many_arguments, reason = "a place and how the picture looks")]
fn keys(pen: &Pen, x: f32, y: f32, w: f32, h: f32, color: Color32, near: f32, time: f32) {
    let n = 12;
    let (kw, tall) = (w / n as f32, 50.0);
    let ky = y + h - tall;
    // The key, how high the note hangs and how long it is.
    let notes = [(1, 0.16, 0.42), (3, 0.46, 0.34), (5, 0.08, 0.30), (8, 0.36, 0.52), (10, 0.20, 0.26)];
    let place = |low: f32| (low + near * time * 0.22).fract();
    for (k, low, long) in notes {
        let room = ky - y - 8.0;
        let (from, to) = (place(low), (place(low) + long).min(1.0));
        let light = faded(color, 0.35 + 0.3 * near);
        pen.fill(x + k as f32 * kw + 3.0, y + 8.0 + from * room, kw - 6.0, (to - from) * room, 3.0, light);
    }
    for k in 0..n {
        // The white key lights up while its note reaches it.
        let on = notes.iter().any(|q| q.0 == k && place(q.1) + q.2 >= 1.0) || (near == 0.0 && [1, 3, 5].contains(&k));
        let white = rgb(0xd9d6cf);
        pen.fill(
            x + k as f32 * kw + if k == 0 { 1.0 } else { 0.5 },
            ky,
            kw - if k == 0 || k == n - 1 { 1.5 } else { 1.0 },
            tall,
            2.0,
            if on { between(white, color, 0.75) } else { white },
        );
    }
    for k in (0..n - 1).filter(|k| ![2, 6, 9].contains(k)) {
        pen.fill(x + (k as f32 + 0.7) * kw, ky, kw * 0.6, tall * 0.6, 2.0, DARK);
    }
}

/// Strings over the frets of a neck. Two of them swing.
#[expect(clippy::too_many_arguments, reason = "a place and how the picture looks")]
fn strings(pen: &Pen, x: f32, y: f32, w: f32, h: f32, color: Color32, near: f32, time: f32) {
    // Every fret is a little closer to the next one than the one before.
    let mut frets = vec![-20.0f32];
    let mut step = w * 0.27;
    while frets[frets.len() - 1] < w {
        frets.push(frets[frets.len() - 1] + step);
        step *= 0.92;
    }
    for f in frets.iter().filter(|f| **f > 4.0 && **f < w - 4.0) {
        pen.line((x + f, y + 1.0), (x + f, y + h - 1.0), 2.5, between(BACK, INK, 0.16));
    }
    for pair in frets.windows(2).step_by(2) {
        let at = (pair[0] + pair[1]) / 2.0;
        if at > 8.0 && at < w - 8.0 {
            pen.circle(x + at, y + h / 2.0, 4.5, between(BACK, INK, 0.22));
        }
    }
    for k in 0..6 {
        let sy = y + h * (k as f32 + 0.75) / 6.5;
        let thick = 0.9 + 0.35 * k as f32;
        let swing = match k {
            1 => 5.0,
            3 => 7.0,
            _ => 0.0,
        };
        if swing == 0.0 {
            pen.line((x + 1.0, sy), (x + w - 1.0, sy), thick, between(BACK, INK, 0.5));
            continue;
        }
        // Too fast to follow: the eye sees the space that the string needs.
        for turn in [-1.0f32, -0.55, 0.0, 0.55, 1.0] {
            let turn = turn * (1.0 - near * 0.5 * (1.0 + (time * 9.0 + k as f32).sin()) * 0.6);
            let points: Vec<_> = (0..=48)
                .map(|i| (i as f32 / 48.0, (std::f32::consts::PI * i as f32 / 48.0).sin()))
                .map(|(t, bow)| (x + 1.0 + t * (w - 2.0), sy + bow * swing * turn))
                .collect();
            pen.path(&points, thick * 0.8, faded(color, 0.42));
        }
    }
}

/// The shape of a sound, half of it played.
#[expect(clippy::too_many_arguments, reason = "a place and how the picture looks")]
fn wave(pen: &Pen, x: f32, y: f32, w: f32, h: f32, color: Color32, near: f32, time: f32) {
    let (inner, mid) = (w - 40.0, y + h / 2.0);
    let n = (inner / 5.0) as usize;
    let at = (0.42 + near * time * 0.12).fract();
    for k in 0..n {
        let t = k as f32 / n as f32;
        // Four strokes that die away, with a little unrest.
        let stroke = (t * 4.0).fract();
        let size = (stroke * 26.0).min(1.0)
            * (-stroke * 2.6).exp()
            * (0.72 + 0.28 * (k as f32 * 2.4).sin())
            * [0.8, 1.0, 0.7, 0.9][(t * 4.0) as usize % 4];
        let tall = (size * h * 0.72).max(2.0);
        pen.fill(x + 20.0 + k as f32 * 5.0, mid - tall / 2.0, 3.0, tall, 1.5, if t < at { color } else { between(BACK, INK, 0.28) });
    }
    let px = x + 20.0 + at * inner;
    pen.line((px, y + 14.0), (px, y + h - 14.0), 1.5, INK);
}

/// The heading and the way back. Returns the left edge and the width of the content.
fn frame(pen: &mut Pen, desk: &mut Desk, icon: Icon, title: &str, about: &str) -> (f32, f32) {
    let w = (pen.w - 80.0).min(820.0);
    let x = (pen.w - w) / 2.0;
    pen.icon(icon, x + 14.0, 56.0, 14.0, PAPER);
    let font = pen.font(26.0, false);
    let title = pen.short(&font, title, w - 200.0);
    pen.light(x + 46.0, 50.0, 26.0, Al::Left, INK, &title);
    pen.text(x + 46.0, 76.0, 12.5, Al::Left, DIM, about);
    if pen.button("Change source", Look::Plain, x + w - 128.0, 40.0, 128.0, 32.0).clicked() {
        desk.clear_source();
    }
    (x, w)
}

/// A warning (in amber) or a tip in a box. Returns its height.
pub fn note(pen: &Pen, x: f32, y: f32, w: f32, color: Color32, text: &str) -> f32 {
    let font = pen.font(12.5, false);
    let lines = pen.p.layout(text.into(), font, INK, (w - 56.0) * pen.k).rows.len() as f32;
    let h = lines * 12.5 * 1.42 + 22.0;
    pen.fill(x, y, w, h, 8.0, faded(color, 0.10));
    pen.frame(x, y, w, h, 8.0, faded(color, 0.30));
    pen.circle(x + 21.0, y + 20.0, 8.0, color);
    pen.medium(x + 21.0, y + 20.0, 12.0, Al::Mid, BACK, if color == AMBER { "!" } else { "i" });
    pen.para(x + 42.0, y + 11.0, w - 56.0, 12.5, between(INK, color, 0.25), text, 8);
    h
}

/// Returns where it ends.
fn live(pen: &mut Pen, desk: &mut Desk, view: &View) -> f32 {
    let input = desk.prefs.sound.input.clone();
    let about = match &input {
        Some(name) => format!("From {name}"),
        None => "Choose the input first.".into(),
    };
    let (x, w) = frame(pen, desk, Icon::Mic, "Live input", &about);
    let mut y = 112.0;
    let Some(input) = input else {
        return inputs(pen, desk, view, x, y, w);
    };

    let known = view.devices.inputs.iter().find(|i| i.name == input);
    let channels = known.map_or(2, |i| i.channels);
    // Level.
    pen.fill(x, y, w, 132.0, 10.0, PANEL);
    if view.listening {
        for k in 0..2 {
            let level = desk.board.live[k].take();
            let level = pen.falling(("live", k), level);
            pen.meter(x + 24.0, y + 28.0 + 12.0 * k as f32, w - 48.0, 7.0, level);
        }
        for (db, t) in [(-48, 0.2), (-36, 0.4), (-24, 0.6), (-12, 0.8), (0, 1.0)] {
            pen.text(x + 24.0 + (w - 48.0) * t, y + 60.0, 10.0, if db == 0 { Al::Right } else { Al::Mid }, FAINT, &format!("{db}"));
        }
        let open = desk.board.live_open.load(Relaxed);
        if pen.toggle("Listen to the input", x + 24.0, y + 86.0, open) {
            desk.board.live_open.store(!open, Relaxed);
        }
        pen.text(x + 70.0, y + 96.0, 13.0, Al::Left, INK, if open { "You hear the input" } else { "The input is silent" });
        // 0 to 1 is -30 to +24 dB.
        let level = desk.board.live_level.get();
        let db = 20.0 * level.max(1e-3).log10();
        let sx = x + w - 300.0;
        pen.text(sx - 12.0, y + 96.0, 12.5, Al::Right, DIM, "Level");
        if let Some(t) = pen.slider("input level", sx, y + 96.0, 200.0, (db + 30.0) / 54.0, 30.0 / 54.0) {
            desk.board.live_level.set(10f32.powf((t * 54.0 - 30.0) / 20.0));
        }
        pen.text(x + w - 24.0, y + 96.0, 12.5, Al::Right, INK, &format!("{db:+.1} dB"));
    } else {
        let why = view.input_fault.as_deref().unwrap_or("The input is closed. Nothing is heard or recorded from it.");
        pen.para(x + 24.0, y + 26.0, w - 48.0, 13.0, INK, why, 3);
        if pen.button("Open the input", Look::Strong, x + 24.0, y + 78.0, 136.0, 34.0).clicked() {
            desk.play_live_again();
        }
    }
    y += 148.0;
    if desk.may_howl() {
        let text = "The loudspeakers can be heard by this input, and then they start to howl. Use headphones, or turn the volume down before you switch the input on.";
        y += note(pen, x, y, w, AMBER, text) + 16.0;
    }

    if channels < 2 {
        return inputs(pen, desk, view, x, y, w);
    }
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Channel");
    y += 28.0;
    let (now, stereo) = (desk.prefs.sound.channel, desk.prefs.sound.stereo);
    let mut cx = x;
    let mut change = None;
    for c in 0..channels.min(16) {
        for pair in [false, true] {
            // The pair comes after its two channels.
            if pair && c % 2 == 0 {
                continue;
            }
            let c = c - u16::from(pair);
            let name = if pair { format!("{} + {} stereo", c + 1, c + 2) } else { format!("{}", c + 1) };
            let bw = pen.button_width(&name).max(46.0);
            if cx + bw > x + w {
                cx = x;
                y += 40.0;
            }
            let on = now == c && stereo == pair;
            if pen.button(&name, if on { Look::Strong } else { Look::Plain }, cx, y, bw, 32.0).clicked() {
                change = Some((c, pair));
            }
            cx += bw + 8.0;
        }
    }
    if let Some((channel, stereo)) = change {
        desk.prefs.sound.channel = channel;
        desk.prefs.sound.stereo = stereo;
        desk.start_sound();
    }
    y += 52.0;
    inputs(pen, desk, view, x, y, w)
}

/// The list of inputs. Returns where it ends.
pub fn inputs(pen: &mut Pen, desk: &mut Desk, view: &View, x: f32, mut y: f32, w: f32) -> f32 {
    pen.medium(x, y + 12.0, 14.0, Al::Left, INK, "Input");
    y += 30.0;
    if view.devices.inputs.is_empty() {
        pen.text(
            x,
            y + 12.0,
            12.5,
            Al::Left,
            DIM,
            "This computer has no input. Plug in an interface or a microphone, and it appears here.",
        );
        return y + 34.0;
    }
    for i in &view.devices.inputs {
        let on = desk.prefs.sound.input.as_ref() == Some(&i.name);
        let kind = if i.microphone {
            unless_said("microphone", true, &i.name).into()
        } else if i.channels == 1 {
            "1 channel".into()
        } else {
            format!("{} channels", i.channels)
        };
        if row(pen, ("input", &i.name), x, y, w, on, &i.name, &kind) && !on {
            desk.prefs.sound.input = Some(i.name.clone());
            desk.prefs.sound.channel = 0;
            desk.prefs.sound.stereo = false;
            if desk.needs_input() {
                desk.play_live_again();
            }
        }
        y += 40.0;
    }
    y
}

/// What kind of device it is, unless its name says it already.
pub fn unless_said(kind: &'static str, is: bool, name: &str) -> &'static str {
    if is && !name.to_lowercase().contains(kind) { kind } else { "" }
}

/// One of several things to choose from. True if it was clicked.
#[expect(clippy::too_many_arguments, reason = "a place and what is shown there")]
pub fn row(pen: &mut Pen, id: impl std::hash::Hash + std::fmt::Debug, x: f32, y: f32, w: f32, on: bool, name: &str, about: &str) -> bool {
    let r = pen.click(id, x, y, w, 36.0);
    r.widget_info(|| eframe::egui::WidgetInfo::selected(eframe::egui::Role::RadioButton, true, on, name));
    pen.fill(
        x,
        y,
        w,
        36.0,
        7.0,
        if on {
            RAISED
        } else if r.hovered() {
            between(PANEL, INK, 0.05)
        } else {
            PANEL
        },
    );
    pen.ring(x + 19.0, y + 18.0, 6.5, 1.5, if on { GREEN } else { FAINT });
    if on {
        pen.circle(x + 19.0, y + 18.0, 3.5, GREEN);
    }
    let aw = pen.width(pen.font(11.5, false), about);
    let font = pen.font(13.0, false);
    let shown = pen.short(&font, name, w - aw - 66.0);
    pen.text(x + 38.0, y + 18.0, 13.0, Al::Left, if on { INK } else { between(DIM, INK, 0.5) }, &shown);
    pen.text(x + w - 14.0, y + 18.0, 11.5, Al::Right, FAINT, about);
    r.clicked()
}

fn file(pen: &mut Pen, desk: &mut Desk) {
    let file = desk.back.file();
    let about = match &file {
        File::Ready(_, f) => {
            let s = f.seconds();
            format!(
                "{}:{:04.1} at {} kHz. It plays with the time: press play below, or the space bar.",
                (s / 60.0) as u32,
                s % 60.0,
                f.rate / 1000.0
            )
        }
        File::Loading(_) => "Loading".into(),
        File::Failed(_, why) => format!("It could not be read: {why}."),
        File::None => "No file is open.".into(),
    };
    let name = desk.source_name();
    let (x, w) = frame(pen, desk, Icon::Wave, &name, &about);
    let y = 118.0;
    let h = (pen.h - 260.0).clamp(120.0, 300.0);
    pen.fill(x, y, w, h, 10.0, PANEL);
    if let File::Ready(_, f) = &file {
        let at = desk.board.file_at.get();
        let (inner, mid) = (w - 32.0, y + h / 2.0);
        let columns = (inner / 3.0) as usize;
        for k in 0..columns {
            let n = f.picture.len();
            let part = &f.picture[k * n / columns..((k + 1) * n / columns).max(k * n / columns + 1)];
            let (low, high) = part.iter().fold((0f32, 0f32), |a, b| (a.0.min(b.0), a.1.max(b.1)));
            let played = (k as f32 + 0.5) / columns as f32 <= at;
            let size = h / 2.0 - 18.0;
            pen.fill(
                x + 16.0 + k as f32 * 3.0,
                mid - (high * size).max(0.7),
                2.0,
                ((high - low) * size).max(1.4),
                1.0,
                if played { PAPER } else { FAINT },
            );
        }
        let px = x + 16.0 + inner * at;
        pen.line((px, y + 8.0), (px, y + h - 8.0), 1.5, INK);
        let area = pen.rect(x + 16.0, y, inner, h);
        let r = pen.touch("seek", area, Sense::click_and_drag());
        if (r.clicked() || r.dragged())
            && let Some(p) = r.interact_pointer_pos()
        {
            desk.board.file_seek.set(((p.x - area.left()) / area.width()).clamp(0.0, 1.0));
        }
    }
    let y = y + h + 28.0;
    let loops = desk.board.file_loops.load(Relaxed);
    if pen.toggle("Again and again", x, y - 10.0, loops) {
        desk.board.file_loops.store(!loops, Relaxed);
    }
    pen.icon(Icon::Loop, x + 54.0, y, 6.5, if loops { INK } else { DIM });
    pen.text(x + 70.0, y, 13.0, Al::Left, if loops { INK } else { DIM }, "Again and again");
    let level = desk.board.file_level.get();
    let db = 20.0 * level.max(1e-3).log10();
    pen.text(x + 236.0, y, 12.5, Al::Right, DIM, "Level");
    if let Some(t) = pen.slider("file level", x + 248.0, y, 180.0, (db + 30.0) / 42.0, 30.0 / 42.0) {
        desk.board.file_level.set(10f32.powf((t * 42.0 - 30.0) / 20.0));
    }
    pen.text(x + 444.0, y, 12.5, Al::Left, INK, &format!("{db:+.1} dB"));
    if pen.button("Open another file", Look::Plain, x + w - 150.0, y - 17.0, 150.0, 34.0).clicked() {
        pick_file(desk);
    }
}

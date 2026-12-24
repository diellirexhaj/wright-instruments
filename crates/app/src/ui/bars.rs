//! The chain at the top and the time at the bottom. Both are always there.

use super::pen::{AMBER, BAR, DARK, DIM, FAINT, GREEN, INK, Icon, LINE, Look, PAPER, Pen, RAISED, RED, faded};
use super::shelf::open_folder;
use super::sound::{lamp, note_name};
use crate::desk::{Desk, MOST, Offer, Page, Source};
use eframe::egui::{Color32, CursorIcon, FontId, Id, Key, Rect, Sense, TextEdit, Ui};
use std::sync::atomic::Ordering::Relaxed;
use wright_core::Family;
use wright_core::ui::{Al, between, draw};

pub const TOP: f32 = 48.0;
pub const BOTTOM: f32 = 46.0;
/// Tabs that are narrower than this show only three letters.
const TINY: f32 = 66.0;

#[derive(Default)]
pub struct Bars {
    /// The tempo while it is typed.
    tempo: Option<String>,
    drag: f32,
}

struct Tab {
    page: Page,
    name: String,
    color: Color32,
    on: bool,
    broken: bool,
}

enum Do {
    Show(Page),
    Switch(usize),
    Remove(usize),
    Move(usize, usize),
}

impl Bars {
    pub fn top(&mut self, ui: &mut Ui, area: Rect, desk: &mut Desk) {
        let mut pen = Pen::new(ui, area);
        let (w, mid) = (pen.w, TOP / 2.0);
        pen.fill(0.0, 0.0, w, TOP, 0.0, BAR);
        pen.line((0.0, TOP - 0.5), (w, TOP - 0.5), 1.0, LINE);

        // The way home.
        let at_home = desk.page == Page::Home;
        let r = pen.click("home", 8.0, 7.0, 112.0, TOP - 14.0).on_hover_text("All instruments and effects");
        if r.hovered() || at_home {
            pen.fill(8.0, 7.0, 112.0, TOP - 14.0, 8.0, if at_home { RAISED } else { faded(RAISED, 0.6) });
        }
        pen.icon(Icon::Mark, 28.0, mid, 9.0, PAPER);
        pen.medium(46.0, mid, 14.0, Al::Left, INK, "Gallery");
        if r.clicked() {
            desk.page = Page::Home;
        }

        // From the right.
        let mut rx = w - 8.0;
        for (page, icon, name) in [(Page::Sound, Icon::Speaker, "Sound"), (Page::Sets, Icon::Stack, "Sets")] {
            let bw = pen.width(pen.font(13.0, true), name) + 44.0;
            rx -= bw;
            let r = pen.click(name, rx, 7.0, bw, TOP - 14.0);
            let here = desk.page == page;
            if here || r.hovered() {
                pen.fill(rx, 7.0, bw, TOP - 14.0, 8.0, if here { RAISED } else { faded(RAISED, 0.6) });
            }
            let c = if here || r.hovered() { INK } else { DIM };
            pen.icon(icon, rx + 19.0, mid, 7.5, c);
            pen.medium(rx + 34.0, mid, 13.0, Al::Left, c, name);
            if page == Page::Sound && !desk.sound(false).running {
                // Nothing can be heard, and this is where that is mended.
                pen.circle(rx + 27.0, mid - 7.0, 3.5, RED);
            }
            if r.clicked() {
                desk.page = page;
            }
            rx -= 4.0;
        }
        self.chain(&mut pen, desk, 134.0, rx - 8.0);
    }

    fn chain(&mut self, pen: &mut Pen, desk: &mut Desk, x0: f32, x1: f32) {
        let mid = TOP / 2.0;
        let mut tabs = vec![Tab {
            page: Page::Source,
            name: desk.source_name(),
            color: match &desk.source {
                Source::None => FAINT,
                Source::Plugin(s) => s.plugin.spec.theme.accent,
                Source::Live | Source::File => PAPER,
            },
            on: match &desk.source {
                Source::Plugin(s) => s.plugin.is_on(),
                Source::Live => desk.board.live_open.load(Relaxed),
                _ => true,
            },
            broken: matches!(&desk.source, Source::Plugin(s) if s.plugin.broken.load(Relaxed)),
        }];
        tabs.extend(desk.effects.iter().enumerate().map(|(k, s)| Tab {
            page: Page::Effect(k),
            name: s.plugin.spec.name.into(),
            color: s.plugin.spec.theme.accent,
            on: s.plugin.is_on(),
            broken: s.plugin.broken.load(Relaxed),
        }));

        let font = pen.font(13.0, true);
        let plus = if desk.effects.len() < MOST { 40.0 } else { 0.0 };
        let mut widths: Vec<f32> = tabs.iter().map(|t| pen.width(font.clone(), &t.name) + 58.0).collect();
        // If there is not enough room, all others give way to the one that is shown.
        let shown = tabs.iter().position(|t| t.page == desk.page);
        let limit = |k: usize, most: f32| if Some(k) == shown { most.max(150.0) } else { most };
        let total = |most: f32| widths.iter().enumerate().map(|(k, w)| w.min(limit(k, most))).sum::<f32>();
        let between_tabs = (tabs.len() - 1) as f32;
        let gap = if total(260.0) > x1 - x0 - plus - 16.0 * between_tabs { 11.0 } else { 16.0 };
        let mut most = 260.0f32;
        while total(most) > x1 - x0 - plus - gap * between_tabs && most > 38.0 {
            most -= 1.0;
        }
        widths.iter_mut().enumerate().for_each(|(k, w)| *w = w.min(limit(k, most)));
        let mut x = x0;
        let mut places = Vec::new();
        for w in &widths {
            places.push(x);
            x += w + gap;
        }

        let mut todo = None;
        for (k, tab) in tabs.iter().enumerate() {
            let (mut tx, tw) = (places[k], widths[k]);
            let here = desk.page == tab.page;
            // The source always comes first.
            let sense = if k > 0 { Sense::click_and_drag() } else { Sense::click() };
            let area = pen.rect(tx, 7.0, tw, TOP - 14.0);
            let r = pen.touch(("tab", k), area, sense).on_hover_cursor(CursorIcon::PointingHand);
            r.widget_info(|| eframe::egui::WidgetInfo::selected(eframe::egui::Role::Button, true, here, &tab.name));
            if k > 0 {
                pen.icon(Icon::Next, places[k] - gap / 2.0, mid, 4.0, FAINT);
            }
            if r.drag_started() {
                self.drag = 0.0;
            }
            if r.dragged() {
                self.drag += r.drag_delta().x / pen.k;
                tx = (tx + self.drag).clamp(places[1], places[places.len() - 1]);
            }
            if r.drag_stopped() {
                let middle = places[k] + self.drag + tw / 2.0;
                let away = |j: usize| (places[j] + widths[j] / 2.0 - middle).abs();
                if let Some(to) = (1..tabs.len()).min_by(|a, b| away(*a).total_cmp(&away(*b))) {
                    todo = Some(Do::Move(k - 1, to - 1));
                }
            }
            let near = r.hovered() || r.dragged();
            pen.fill(
                tx,
                7.0,
                tw,
                TOP - 14.0,
                8.0,
                if here {
                    RAISED
                } else if near {
                    faded(RAISED, 0.75)
                } else {
                    faded(RAISED, 0.38)
                },
            );
            if here {
                pen.fill(tx + 10.0, TOP - 10.0, tw - 20.0, 2.0, 1.0, tab.color);
            }
            if tw < TINY {
                // No room for a lamp that can be hit. The whole tab opens the plugin.
                let color = if tab.broken {
                    RED
                } else if !tab.on {
                    FAINT
                } else if near {
                    INK
                } else {
                    between(DIM, tab.color, 0.6)
                };
                let icon = match (k, &desk.source) {
                    (0, Source::None) => Some(Icon::Plus),
                    (0, Source::Live) => Some(Icon::Mic),
                    (0, Source::File) => Some(Icon::Wave),
                    _ => None,
                };
                match icon {
                    Some(icon) => pen.icon(icon, tx + tw / 2.0, mid, 7.0, color),
                    None => pen.medium(tx + tw / 2.0, mid, 12.0, Al::Mid, color, &tab.name.chars().take(3).collect::<String>()),
                }
                if r.on_hover_text(&tab.name).clicked() {
                    todo = Some(Do::Show(tab.page));
                }
                continue;
            }
            // The lamp switches it on and off.
            let lx = tx + 17.0;
            if matches!((k, &desk.source), (0, Source::None | Source::File)) {
                pen.icon(if matches!(desk.source, Source::File) { Icon::Wave } else { Icon::Plus }, lx, mid, 5.5, DIM);
            } else {
                let lamp = pen.click(("lamp", k), lx - 11.0, mid - 11.0, 22.0, 22.0);
                if tab.broken {
                    pen.circle(lx, mid, 4.5, RED);
                } else if lamp.hovered() {
                    pen.icon(Icon::Power, lx, mid, 6.5, INK);
                } else if tab.on {
                    pen.circle(lx, mid, 4.5, tab.color);
                    draw::glow(&pen.p, pen.at(lx, mid), 11.0 * pen.k, faded(tab.color, 0.35));
                } else {
                    pen.ring(lx, mid, 4.0, 1.4, FAINT);
                }
                let hint = if tab.broken {
                    "This plugin has crashed and is left out. Take it out and add it again."
                } else if tab.on {
                    "Switch off"
                } else {
                    "Switch on"
                };
                if lamp.on_hover_text(hint).clicked() {
                    todo = Some(Do::Switch(k));
                }
            }
            if r.clicked() && todo.is_none() {
                todo = Some(Do::Show(tab.page));
            }
            let close = k > 0 && (near || here) && tw > 90.0;
            let room = tw - if close { 58.0 } else { 40.0 };
            // Most names end the same way, so the beginning says enough.
            let stem = tab.name.strip_suffix("wright").filter(|s| s.len() > 1).unwrap_or(&tab.name);
            // The width was measured with this very name, and at another zoom it rounds differently.
            let short = if pen.width(font.clone(), &tab.name) <= room + 1.5 { tab.name.clone() } else { pen.short(&font, stem, room) };
            if short != tab.name {
                r.on_hover_text(&tab.name);
            }
            pen.medium(
                tx + 31.0,
                mid,
                13.0,
                Al::Left,
                if !tab.on {
                    FAINT
                } else if here || near {
                    INK
                } else {
                    between(DIM, INK, 0.35)
                },
                &short,
            );
            if close && pen.icon_button(&format!("remove {k}"), Icon::Close, tx + tw - 15.0, mid, 20.0, 5.0, DIM, "Take it out").clicked() {
                todo = Some(Do::Remove(k - 1));
            }
        }
        if plus > 0.0 && pen.icon_button("add", Icon::Plus, x + 4.0, mid, 30.0, 6.5, DIM, "Add an effect").clicked() {
            todo = Some(Do::Show(Page::Home));
        }
        match todo {
            Some(Do::Show(page)) => desk.page = page,
            Some(Do::Switch(0)) => match &desk.source {
                Source::Plugin(s) => s.plugin.switch(!s.plugin.is_on()),
                _ => drop(desk.board.live_open.fetch_xor(true, Relaxed)),
            },
            Some(Do::Switch(k)) => {
                let p = &desk.effects[k - 1].plugin;
                p.switch(!p.is_on());
            }
            Some(Do::Remove(k)) => desk.remove(k),
            Some(Do::Move(from, to)) => desk.move_effect(from, to),
            None => {}
        }
    }

    pub fn bottom(&mut self, ui: &mut Ui, area: Rect, desk: &mut Desk) {
        let mut pen = Pen::new(ui, area);
        let (w, mid) = (pen.w, BOTTOM / 2.0 + 0.5);
        let tall = BOTTOM - 15.0;
        pen.fill(0.0, 0.0, w, BOTTOM, 0.0, BAR);
        pen.line((0.0, 0.5), (w, 0.5), 1.0, LINE);

        // Recording and playing.
        let recorded = desk.recorded();
        let mut x = 10.0;
        // Always as wide, so that nothing jumps away from the pointer when it starts.
        let rw = 84.0;
        let r = pen
            .click("record", x, 8.0, rw, tall)
            .on_hover_text("Record what is heard into a WAV file, and the notes into a MIDI file (Ctrl R)");
        let dark = recorded.is_some() && pen.ui.input(|i| i.time.fract()) > 0.5;
        pen.fill(
            x,
            8.0,
            rw,
            tall,
            8.0,
            if recorded.is_some() {
                faded(RED, 0.22)
            } else if r.hovered() {
                RAISED
            } else {
                faded(RAISED, 0.5)
            },
        );
        pen.icon(Icon::Record, x + 20.0, mid, 7.5, if dark { faded(RED, 0.5) } else { RED });
        let lead = desk.board.lead.get();
        let text = match recorded {
            Some(_) if lead > 0.0 => format!("in {}", lead.ceil()),
            Some(s) => format!("{}:{:02}", s as u32 / 60, s as u32 % 60),
            None => "Rec".into(),
        };
        pen.medium(x + 38.0, mid, 13.0, Al::Left, if recorded.is_some() || r.hovered() { INK } else { DIM }, &text);
        if r.clicked() {
            desk.record_or_stop();
        }
        x += rw + 6.0;
        let rolls = desk.is_rolling();
        let r = pen.click("play", x, 8.0, 40.0, tall).on_hover_text("Start and stop the time (space bar)");
        pen.fill(
            x,
            8.0,
            40.0,
            tall,
            8.0,
            if rolls {
                PAPER
            } else if r.hovered() {
                RAISED
            } else {
                faded(RAISED, 0.5)
            },
        );
        pen.icon(if rolls { Icon::Stop } else { Icon::Play }, x + 20.0, mid, 7.5, if rolls { DARK } else { INK });
        if r.clicked() {
            desk.play_or_stop();
        }
        x += 56.0;

        // Where the time is.
        let bar = desk.board.bar.load(Relaxed).max(1);
        let beat = desk.board.beat();
        let ticking = desk.board.metronome.load(Relaxed);
        let in_bar = if lead > 0.0 { bar as f64 - lead.ceil() as f64 } else { beat.rem_euclid(bar as f64) };
        let place = if rolls && lead <= 0.0 { format!("{}.{}", (beat / bar as f64) as u32 + 1, in_bar as u32 + 1) } else { "1.1".into() };
        pen.medium(x, mid, 15.0, Al::Left, if rolls { INK } else { FAINT }, &place);
        x += 50.0;
        if w > 920.0 {
            for k in 0..bar.min(8) {
                let on = (rolls || ticking) && in_bar as u32 == k;
                let color = if !on {
                    FAINT
                } else if k == 0 {
                    PAPER
                } else {
                    GREEN
                };
                pen.circle(x + 4.0 + k as f32 * 11.0, mid, if on { 3.6 } else { 2.4 }, color);
            }
            x += bar.min(8) as f32 * 11.0 + 14.0;
        }

        x = self.tempo(&mut pen, desk, x, mid);
        if pen.button("Tap", Look::Plain, x, 9.0, 46.0, BOTTOM - 17.0).on_hover_text("Tap the beat").clicked() {
            desk.tap();
        }
        x += 52.0;
        let r = pen.click("bar", x, 8.0, 42.0, tall).on_hover_text("Beats in a bar. Click for more, right click for fewer.");
        pen.medium(x + 21.0, mid, 13.5, Al::Mid, if r.hovered() { INK } else { DIM }, &format!("{bar} / 4"));
        if r.clicked() || r.secondary_clicked() {
            let new = if r.clicked() { bar % 12 + 1 } else { (bar + 10) % 12 + 1 };
            desk.board.bar.store(new, Relaxed);
        }
        x += 44.0;
        let r = pen.click("metronome", x, 8.0, 38.0, tall).on_hover_text("Metronome. It is never recorded.");
        if ticking || r.hovered() {
            pen.fill(x, 8.0, 38.0, tall, 8.0, if ticking { PAPER } else { RAISED });
        }
        pen.icon(
            Icon::Metronome,
            x + 19.0,
            mid,
            8.0,
            if ticking {
                DARK
            } else if r.hovered() {
                INK
            } else {
                DIM
            },
        );
        if r.clicked() {
            desk.board.metronome.store(!ticking, Relaxed);
        }
        x += 50.0;
        right(&mut pen, desk, x, mid);
    }

    fn tempo(&mut self, pen: &mut Pen, desk: &mut Desk, x: f32, mid: f32) -> f32 {
        let now = desk.board.tempo.get();
        if pen.icon_button("slower", Icon::Minus, x + 10.0, mid, 22.0, 5.0, DIM, "Slower").clicked() {
            desk.set_tempo((now - 1.0).ceil());
        }
        let (fx, fw) = (x + 24.0, 66.0);
        let id = Id::unique("tempo");
        if let Some(mut text) = self.tempo.take() {
            pen.fill(fx, 9.0, fw, BOTTOM - 17.0, 6.0, RAISED);
            let edit = TextEdit::singleline(&mut text)
                .id(id)
                .font(FontId::proportional(14.0 * pen.k))
                .frame(eframe::egui::Frame::NONE)
                .text_color(INK);
            let place = pen.rect(fx + 8.0, 14.0, fw - 12.0, 20.0);
            let r = pen.ui.put(place, edit);
            if r.lost_focus() {
                let stopped = pen.ui.input(|i| i.key_pressed(Key::Escape));
                if let Some(tempo) = text.trim().replace(',', ".").parse::<f32>().ok().filter(|t| t.is_finite() && !stopped) {
                    desk.set_tempo(tempo);
                }
            } else {
                self.tempo = Some(text);
            }
        } else {
            let area = pen.rect(fx, 8.0, fw, BOTTOM - 15.0);
            let r = pen
                .touch("tempo", area, Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::ResizeVertical)
                .on_hover_text("Beats per minute. Drag, turn the wheel, or click to type.");
            let text = if now.fract() == 0.0 { format!("{now:.0}") } else { format!("{now:.1}") };
            let tw = pen.width(pen.font(15.0, true), &text);
            let left = fx + (fw - tw - 24.0) / 2.0;
            pen.medium(left, mid, 15.0, Al::Left, INK, &text);
            pen.text(left + tw + 4.0, mid + 1.5, 10.0, Al::Left, FAINT, "bpm");
            if r.drag_started() {
                self.drag = now;
            }
            if r.dragged() {
                self.drag -= r.drag_delta().y / pen.k * 0.25;
                desk.set_tempo(self.drag.round());
            } else if r.clicked() {
                pen.ui.memory_mut(|m| m.request_focus(id));
                self.tempo = Some(text);
            } else if r.hovered() {
                let turned =
                    |e: &eframe::egui::Event| if let eframe::egui::Event::MouseWheel { delta, .. } = e { delta.y.signum() } else { 0.0 };
                let wheel: f32 = pen.ui.input(|i| i.events.iter().map(turned).sum());
                if wheel != 0.0 {
                    desk.set_tempo((now + wheel).round());
                }
            }
        }
        if pen.icon_button("faster", Icon::Plus, x + 104.0, mid, 22.0, 5.0, DIM, "Faster").clicked() {
            desk.set_tempo((now + 1.0).floor());
        }
        x + 124.0
    }
}

/// Loudness, work and the lamp for notes, as far as there is room behind `x`.
fn right(pen: &mut Pen, desk: &mut Desk, x: f32, mid: f32) {
    let mut rx = pen.w - 18.0;
    // Quiet places have as much room as loud ones.
    let volume = desk.board.volume.get().sqrt();
    if let Some(t) = pen.slider("volume", rx - 100.0, mid, 100.0, volume, 1.0) {
        desk.board.volume.set(t * t);
    }
    rx -= 122.0;
    pen.icon(Icon::Speaker, rx, mid, 7.5, DIM);
    rx -= 22.0;
    for k in 0..2 {
        let level = desk.board.out[k].take();
        let level = pen.falling(("master", k), level);
        pen.meter(rx - 90.0, mid - 6.0 + 7.0 * k as f32, 90.0, 5.0, level);
    }
    let limited = pen.falling("limited", desk.board.limited.take());
    if limited > 0.05 {
        pen.circle(rx + 7.0, mid, 3.0, faded(RED, limited));
    }
    rx -= 110.0;
    let view = desk.sound(false);
    if rx - x > 160.0 {
        let load = desk.board.load.get();
        let text = if view.running { format!("{:.0} %", load * 100.0) } else { "off".into() };
        let color = if load > 0.8 {
            RED
        } else if load > 0.55 {
            AMBER
        } else {
            DIM
        };
        pen.text(rx, mid, 12.0, Al::Right, color, &text);
        let area = pen.rect(rx - 34.0, 8.0, 36.0, 30.0);
        pen.touch("load", area, Sense::hover()).on_hover_text("How much of the available time the sound needs");
        rx -= 46.0;
        if let Some(delay) = view.delay {
            pen.text(rx, mid, 12.0, Al::Right, DIM, &format!("{:.0} ms", delay.total().max(1.0)));
            let hint = format!("{}. This is the time from a key to its sound.", delay.verdict());
            if pen.click("delay", rx - 40.0, 8.0, 42.0, 30.0).on_hover_text(hint).clicked() {
                desk.page = Page::Sound;
            }
            rx -= 52.0;
        }
    }
    if rx - x > 56.0 {
        let midi = desk.midi.view();
        let heard = lamp(pen, "all notes", desk.board.notes.load(Relaxed));
        let mut text = "MIDI".to_owned();
        for i in midi.inputs.iter().filter(|i| i.on) {
            if lamp(pen, &i.name, i.lamp.messages.load(Relaxed)) > 0.0 {
                text = note_name(i.lamp.note.load(Relaxed) & 255);
            }
        }
        let count = midi.inputs.iter().filter(|i| i.on && i.fault.is_none()).count();
        pen.text(rx, mid, 12.0, Al::Right, if count > 0 { DIM } else { FAINT }, &text);
        pen.circle(rx - 40.0, mid, 4.0, between(RAISED, GREEN, heard));
        let hint = match count {
            0 => "No MIDI keyboard. The computer keyboard plays, too: A to ; are keys, Z and X change the octave.".into(),
            1 => "One MIDI input is connected".into(),
            n => format!("{n} MIDI inputs are connected"),
        };
        if pen.click("midi", rx - 48.0, 8.0, 50.0, 30.0).on_hover_text(hint).clicked() {
            desk.page = Page::Sound;
        }
    }
}

/// A message above the lower bar, with one thing that can be done about it.
pub fn toast(ui: &mut Ui, area: Rect, desk: &mut Desk) {
    let Some(toast) = &desk.toast else {
        return;
    };
    let word = match &toast.offer {
        Offer::Nothing => "",
        Offer::Undo => "Undo",
        Offer::Folder(_) => "Show",
    };
    let mut pen = Pen::new(ui, area);
    let font = pen.font(13.0, false);
    let text = pen.short(&font, &toast.text, pen.w - 200.0);
    let bw = if word.is_empty() { 0.0 } else { pen.button_width(word) };
    let w = pen.width(font, &text) + 60.0 + if bw > 0.0 { bw + 14.0 } else { 0.0 };
    let (x, y) = ((pen.w - w) / 2.0, pen.h - 58.0);
    pen.fill(x - 1.0, y - 1.0, w + 2.0, 44.0, 10.0, LINE);
    pen.fill(x, y, w, 42.0, 9.0, BAR);
    pen.text(x + 18.0, y + 21.0, 13.0, Al::Left, INK, &text);
    let acts = bw > 0.0 && pen.button(word, Look::Plain, x + w - bw - 38.0, y + 6.0, bw, 30.0).clicked();
    let closes = pen.icon_button("close message", Icon::Close, x + w - 19.0, y + 21.0, 24.0, 5.0, DIM, "Close").clicked();
    if acts {
        match &toast.offer {
            Offer::Undo => desk.take_back(),
            Offer::Folder(path) => {
                open_folder(path);
                desk.toast = None;
            }
            Offer::Nothing => {}
        }
    } else if closes {
        desk.toast = None;
    }
}

/// Switches the second input of an effect, in a corner of its window.
pub fn side(ui: &mut Ui, area: Rect, desk: &mut Desk) {
    let Page::Effect(k) = desk.page else {
        return;
    };
    let wants = desk.effects.get(k).is_some_and(|s| s.plugin.spec.side && s.plugin.spec.family == Family::Effect);
    if !wants || desk.prefs.sound.input.is_none() || matches!(desk.source, Source::Live) {
        return;
    }
    let mut pen = Pen::new(ui, area);
    let text = if desk.side { "Second input: live input" } else { "Second input: off" };
    let w = pen.button_width(text) + 14.0;
    let (x, y) = (pen.w - w - 12.0, pen.h - 40.0);
    if pen
        .button(text, Look::Plain, x, y, w, 28.0)
        .on_hover_text("Some effects listen to a second sound. Here it is the input of this computer.")
        .clicked()
    {
        let on = !desk.side;
        desk.give_side(on);
    }
    pen.circle(x + 11.0, y + 14.0, 3.5, if desk.side { GREEN } else { FAINT });
}

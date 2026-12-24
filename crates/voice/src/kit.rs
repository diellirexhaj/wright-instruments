//! Small things that several windows of this crate paint.

use wright_core::face::*;

/// A line that shines.
pub fn shine(pn: &Panel, points: &[(f32, f32)], width: f32, color: Color32) {
    if points.len() < 2 {
        return;
    }
    pn.path(points, width * 5.0, clear(color, 0.07));
    pn.path(points, width * 2.8, clear(color, 0.16));
    pn.path(points, width, color);
}

/// A slider for a number that is not a parameter. Gives the new value while it is moved.
pub fn slide(pn: &mut Panel, name: &str, value: f32, range: (f32, f32), home: f32, x: f32, y: f32, w: f32, text: &str) -> Option<f32> {
    let th = pn.th;
    let r = pn
        .touch(("slide", name, x as i32, y as i32), pn.rect(x, y - 12.0, w, 30.0), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let near = r.hovered() || r.dragged();
    let n = ((value - range.0) / (range.1 - range.0)).clamp(0.0, 1.0);
    pn.text(x, y - 3.0, 11.0, Al::Left, if near { th.ink } else { th.dim }, name);
    pn.text(x + w, y - 3.0, 11.0, Al::Right, if near { th.accent } else { th.ink }, text);
    pn.fill(x, y + 7.0, w, 4.0, 2.0, between(th.back, Color32::BLACK, 0.4));
    let zero = ((home - range.0) / (range.1 - range.0)).clamp(0.0, 1.0);
    pn.fill(x + w * n.min(zero), y + 7.0, w * (n - zero).abs(), 4.0, 2.0, th.accent);
    pn.fill(x + w * n - 3.0, y + 3.5, 6.0, 11.0, 2.0, if near { shade(th.ink, 0.2) } else { th.ink });
    if r.double_clicked() {
        return Some(home);
    }
    if r.dragged() || r.drag_started() {
        let fine = pn.ui.input(|i| i.modifiers.shift);
        let new = if fine {
            value + r.drag_delta().x / w * (range.1 - range.0) * 0.1
        } else {
            let at = r.interact_pointer_pos()?;
            range.0 + ((at.x - pn.origin.x - x) / w) * (range.1 - range.0)
        };
        return Some(new.clamp(range.0, range.1));
    }
    None
}

/// Whether a key of the piano is black.
pub fn black(key: i32) -> bool {
    matches!(key.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

/// "A#3" for a MIDI note.
pub fn called(note: f32) -> String {
    let k = note.round() as i32;
    format!("{}{}", wright_core::NOTES[k.rem_euclid(12) as usize], k.div_euclid(12) - 1)
}

/// Mouse wheel of this frame: sideways and up, in units, if the mouse is over this area.
pub fn wheel(pn: &Panel, area: Rect) -> Vec2 {
    if pn.ui.rect_contains_pointer(area) { pn.ui.input(|i| i.smooth_scroll_delta) } else { Vec2::ZERO }
}

/// Voices that begin together, like all overtones of a synth, give high, short peaks. They are rounded off
/// above `from` and stay below `to`.
pub fn ceiling(x: f32, from: f32, to: f32) -> f32 {
    let (over, room) = (x.abs() - from, to - from);
    if over > 0.0 { (from + room * (over / room).tanh()).copysign(x) } else { x }
}

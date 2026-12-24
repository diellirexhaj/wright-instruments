//! The shared pages can also be drawn in whole pixels. In a window with the pixel font these
//! ways to draw stay on a grid and leave out every curve; in all others they do what the panel
//! does.

use wright_core::face::*;

/// Size of a dot.
pub const DOT: f32 = 3.0;

fn snap(v: f32) -> f32 {
    (v / DOT).round() * DOT
}

pub trait Dots {
    fn is_pixel(&self) -> bool;
    fn say(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str);
    fn block(&self, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32);
    fn edge(&self, x: f32, y: f32, w: f32, h: f32, round: f32, width: f32, color: Color32);
    fn shine(&self, x: f32, y: f32, w: f32, h: f32, round: f32, top: Color32, bottom: Color32);
    fn spot(&self, x: f32, y: f32, r: f32, color: Color32);
    fn hoop(&self, x: f32, y: f32, r: f32, width: f32, color: Color32);
    fn curve(&self, points: &[(f32, f32)], width: f32, color: Color32);
    #[allow(clippy::too_many_arguments)]
    fn graph(&self, x: f32, y: f32, w: f32, h: f32, n: usize, color: Color32, fill: bool, f: impl Fn(usize) -> f32);
    fn key(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool) -> bool;
    fn dial(&mut self, p: usize, x: f32, y: f32, r: f32);
    fn list(&mut self, p: usize, x: f32, y: f32, w: f32);
    fn list_named(&mut self, p: usize, x: f32, y: f32, w: f32);
    fn onoff(&mut self, p: usize, x: f32, y: f32, name: &str);
    fn options(&mut self, p: usize, x: f32, y: f32, w: f32, h: f32);
}

impl Dots for Panel<'_> {
    fn is_pixel(&self) -> bool {
        self.th.text == Face::Pixel
    }

    fn say(&self, x: f32, y: f32, size: f32, al: Al, color: Color32, text: &str) {
        // One unit for a dot, or two: anything between looks blurred.
        let size = if !self.is_pixel() {
            size
        } else if size < 14.0 {
            8.0
        } else {
            16.3
        };
        self.text(if self.is_pixel() { x.round() } else { x }, if self.is_pixel() { y.round() } else { y }, size, al, color, text);
    }

    fn block(&self, x: f32, y: f32, w: f32, h: f32, round: f32, color: Color32) {
        self.fill(x, y, w, h, if self.is_pixel() { 0.0 } else { round }, color);
    }

    fn edge(&self, x: f32, y: f32, w: f32, h: f32, round: f32, width: f32, color: Color32) {
        if self.is_pixel() {
            self.frame(x, y, w, h, 0.0, 2.0, color);
        } else {
            self.frame(x, y, w, h, round, width, color);
        }
    }

    fn shine(&self, x: f32, y: f32, w: f32, h: f32, round: f32, top: Color32, bottom: Color32) {
        if self.is_pixel() {
            self.fill(x, y, w, h, 0.0, between(top, bottom, 0.4));
        } else {
            self.grad(x, y, w, h, round, top, bottom);
        }
    }

    fn spot(&self, x: f32, y: f32, r: f32, color: Color32) {
        if self.is_pixel() {
            let r = snap(r).max(DOT);
            self.fill(snap(x) - r, snap(y) - r + DOT, 2.0 * r, 2.0 * (r - DOT), 0.0, color);
            self.fill(snap(x) - r + DOT, snap(y) - r, 2.0 * (r - DOT), 2.0 * r, 0.0, color);
        } else {
            self.circle(x, y, r, color);
        }
    }

    fn hoop(&self, x: f32, y: f32, r: f32, width: f32, color: Color32) {
        if self.is_pixel() {
            self.frame(snap(x - r), snap(y - r), snap(2.0 * r), snap(2.0 * r), 0.0, 2.0, color);
        } else {
            self.ring(x, y, r, width, color);
        }
    }

    fn curve(&self, points: &[(f32, f32)], width: f32, color: Color32) {
        if !self.is_pixel() {
            self.path(points, width, color);
            return;
        }
        let mut last = (f32::MIN, f32::MIN);
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let n = (((b.0 - a.0).abs().max((b.1 - a.1).abs()) / DOT).ceil() as usize).max(1);
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let at = (snap(a.0 + (b.0 - a.0) * t), snap(a.1 + (b.1 - a.1) * t));
                if at != last {
                    self.fill(at.0, at.1, DOT, DOT, 0.0, color);
                    last = at;
                }
            }
        }
    }

    fn graph(&self, x: f32, y: f32, w: f32, h: f32, n: usize, color: Color32, fill: bool, f: impl Fn(usize) -> f32) {
        if !self.is_pixel() {
            self.plot(x, y, w, h, n, color, fill, f);
            return;
        }
        let cols = (w / DOT) as usize;
        let rows = (h / DOT) as i32;
        let mut before = None;
        for c in 0..cols {
            let v = f((c * (n - 1) + cols / 2) / cols.max(1)).clamp(0.0, 1.0);
            let row = rows - 1 - (v * (rows - 1) as f32).round() as i32;
            let (a, b) = before.map_or((row, row), |p: i32| {
                if p < row {
                    (p + 1, row)
                } else if p > row {
                    (row, p - 1)
                } else {
                    (row, row)
                }
            });
            before = Some(row);
            let bx = x + c as f32 * DOT;
            if fill {
                self.fill(bx, y + row as f32 * DOT, DOT, (rows - row) as f32 * DOT, 0.0, clear(color, 0.28));
            }
            self.fill(bx, y + a as f32 * DOT, DOT, (b - a + 1) as f32 * DOT, 0.0, color);
        }
    }

    fn key(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, lit: bool) -> bool {
        if !self.is_pixel() {
            return self.button(name, x, y, w, h, lit);
        }
        let hit = self.button("", x, y, w, h, lit);
        let ink = if lit { if light(self.th.accent) > 0.5 { rgb(0x121416) } else { Color32::WHITE } } else { self.th.ink };
        self.say(x + w / 2.0, y + h / 2.0 - 1.0, 11.0, Al::Mid, ink, name);
        hit
    }

    fn dial(&mut self, p: usize, x: f32, y: f32, r: f32) {
        if !self.is_pixel() {
            self.knob(p, x, y, r);
            return;
        }
        let (style, cap) = (self.th.knob, self.th.cap);
        let (_, near) = self.bare_knob(style, cap, p, x, y, r);
        let text = if near { self.defs[p].text(self.v(p), self.defs) } else { self.defs[p].name.to_owned() };
        self.say(x, y + r + 13.0, 11.0, Al::Mid, if near { self.th.accent } else { self.th.dim }, &text);
    }

    fn list(&mut self, p: usize, x: f32, y: f32, w: f32) {
        self.pick_bare(p, x, y, w);
        if self.is_pixel() {
            // The same field again with letters of whole dots.
            self.fill(x + 2.0, y + 2.0, w - 4.0, 18.0, 0.0, between(self.th.back, Color32::BLACK, 0.45));
            let text = self.defs[p].text(self.v(p), self.defs);
            let fits = ((w - 22.0) / 6.0).max(2.0) as usize;
            let text: String = text.chars().take(fits).collect();
            self.say(x + 7.0, y + 11.0, 11.0, Al::Left, self.th.ink, &text);
            for k in 0..3 {
                let k = k as f32;
                self.fill(x + w - 14.0 + 2.0 * k, y + 8.0 + 2.0 * k, 10.0 - 4.0 * k, 2.0, 0.0, self.th.accent);
            }
        }
    }

    fn list_named(&mut self, p: usize, x: f32, y: f32, w: f32) {
        self.say(x, y - 8.0, 10.5, Al::Left, self.th.dim, self.defs[p].name);
        self.list(p, x, y, w);
    }

    fn onoff(&mut self, p: usize, x: f32, y: f32, name: &str) {
        if !self.is_pixel() {
            self.switch_named(p, x, y, name);
            return;
        }
        self.switch_named(p, x, y, "");
        self.say(x + 30.0, y, 11.0, Al::Left, if self.on(p) { self.th.ink } else { self.th.dim }, name);
    }

    fn options(&mut self, p: usize, x: f32, y: f32, w: f32, h: f32) {
        if !self.is_pixel() {
            self.choice(p, x, y, w, h);
            return;
        }
        let n = self.defs[p].steps(self.defs.len()) + 1;
        let step = w / n as f32;
        for k in 0..n {
            let text = self.defs[p].text(k as f32, self.defs);
            if self.key(&text, x + k as f32 * step + 1.0, y, step - 2.0, h, k == self.pick_of(p)) {
                self.set(p, k as f32);
            }
        }
    }
}

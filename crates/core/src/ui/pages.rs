//! The pages that every plugin has beside its own.

use super::draw;
use super::panel::{Al, Panel};
use super::theme::{Face, between, clear};
use crate::common::{C, CONNECTIONS};
use crate::tuning::scala;
use egui::Sense;
use wright_dsp::osc::slow;
use wright_dsp::span;

impl Panel<'_> {
    /// Eight effects, each in a box that lights up when it is on.
    pub(super) fn effects_page(&mut self) {
        let (w, h) = (self.size.x, self.size.y);
        let boxes: [(C, &str, &[C], &[C]); 8] = [
            (C::EQ, "Equaliser", &[], &[C::EQ_LOW, C::EQ_MID, C::EQ_FREQ, C::EQ_HIGH, C::EQ_CUT]),
            (C::COMP, "Compressor", &[], &[C::COMP_AMOUNT, C::COMP_SPEED]),
            (C::DRIVE, "Drive", &[C::DRIVE_KIND], &[C::DRIVE_AMOUNT, C::DRIVE_TONE, C::DRIVE_MIX]),
            (C::PHASER, "Phaser", &[], &[C::PHASER_RATE, C::PHASER_DEPTH, C::PHASER_BACK, C::PHASER_MIX]),
            (C::CHORUS, "Chorus", &[C::CHORUS_KIND], &[C::CHORUS_RATE, C::CHORUS_DEPTH, C::CHORUS_MIX]),
            (C::TREM, "Tremolo", &[C::TREM_KIND, C::TREM_SYNC], &[C::TREM_RATE, C::TREM_DEPTH]),
            (C::DELAY, "Delay", &[C::DELAY_KIND, C::DELAY_SYNC], &[C::DELAY_TIME, C::DELAY_BACK, C::DELAY_TONE, C::DELAY_MIX]),
            (C::REVERB, "Reverb", &[C::REVERB_KIND], &[C::REVERB_DECAY, C::REVERB_PRE, C::REVERB_TONE, C::REVERB_MIX]),
        ];
        let (gap, rows) = (12.0, 2.0);
        let bh = ((h - 24.0 - gap - 44.0) / rows).min(300.0);
        let width = w - 24.0;
        for (k, (on, name, picks, knobs)) in boxes.into_iter().enumerate() {
            let (col, row) = ((k % 4) as f32, (k / 4) as f32);
            let bw = (width - 3.0 * gap) / 4.0;
            let (x, y) = (12.0 + col * (bw + gap), 12.0 + row * (bh + gap));
            self.group(x, y, bw, bh, "");
            let on = self.common(on);
            let lit = self.on(on);
            if lit {
                self.frame(x, y, bw, bh, self.th.round, 1.5, clear(self.th.accent, 0.8));
            }
            let title = if lit { self.th.accent } else { self.th.ink };
            self.title(x + 14.0, y + 20.0, 15.0, Al::Left, title, name);
            self.switch_named(on, x + bw - 40.0, y + 20.0, "");
            let mut top = y + 40.0;
            let pw = (bw - 28.0 - 10.0 * (picks.len().max(1) - 1) as f32) / picks.len().max(1) as f32;
            for (j, p) in picks.iter().enumerate() {
                self.pick(self.common(*p), x + 14.0 + j as f32 * (pw + 10.0), top + 14.0, pw);
            }
            if !picks.is_empty() {
                top += 38.0;
            }
            let space = y + bh - top;
            let two = knobs.len() > 3;
            let per = if two { knobs.len().div_ceil(2) } else { knobs.len() };
            let lines = if two { 2.0 } else { 1.0 };
            let r = ((space / lines - 26.0) / 2.6).min(bw / per as f32 / 2.9).clamp(11.0, 24.0);
            for (j, p) in knobs.iter().enumerate() {
                let (c, l) = (j % per, j / per);
                let in_line = if two && l == 1 { knobs.len() - per } else { per };
                let kx = x + bw * (c as f32 + 0.5) / in_line as f32;
                let ky = top + space * (l as f32 + 0.5) / lines - 6.0;
                self.knob(self.common(*p), kx, ky, r);
            }
        }
        let y = 12.0 + 2.0 * (bh + gap) + 18.0;
        self.slider(self.common(C::WIDTH), 20.0, y, 220.0);
        self.text(w - 20.0, y, 11.0, Al::Right, self.th.dim, "The sound goes through the boxes in this order.");
    }

    pub(super) fn movement_page(&mut self) {
        let (w, h) = (self.size.x, self.size.y);
        let th = self.th;
        let left = (w * 0.40).min(420.0);
        let lh = ((h - 24.0 - 12.0 * 2.0) / 3.0).min(210.0);
        for k in 0..2 {
            let y = 12.0 + k as f32 * (lh + 12.0);
            self.group(12.0, y, left - 12.0, lh, if k == 0 { "LFO 1" } else { "LFO 2" });
            let base = self.common(if k == 0 { C::LFO1_RATE } else { C::LFO2_RATE });
            let shape = self.pick_of(base + 2);
            let gw = left - 12.0 - 28.0 - 170.0;
            self.glass(26.0, y + 34.0, gw, lh - 50.0);
            let steps = [0.3, -0.7, 0.9, -0.2, 0.55, -0.9, 0.1, 0.7, -0.4];
            self.plot(30.0, y + 40.0, gw - 8.0, lh - 62.0, 97, th.accent, false, |i| {
                let t = i as f32 / 48.0;
                let (n, f) = ((t * 4.0) as usize % 8, (t * 4.0).fract());
                0.5 + 0.44
                    * match shape {
                        5 => steps[n],
                        6 => steps[n] + (steps[n + 1] - steps[n]) * f * f * (3.0 - 2.0 * f),
                        s => slow(s, t.fract()),
                    }
            });
            let kx = 26.0 + gw + 14.0;
            self.pick(base + 2, kx, y + 46.0, 78.0);
            self.pick(base + 1, kx, y + 90.0, 78.0);
            self.knob(base, kx + 120.0, y + lh / 2.0, 20.0);
        }
        let y = 12.0 + 2.0 * (lh + 12.0);
        self.group(12.0, y, left - 12.0, lh, "Macros");
        for k in 0..4 {
            self.knob(self.common(C::MACRO1) + k, 12.0 + (left - 12.0) * (k as f32 + 0.5) / 4.0, y + lh / 2.0 + 2.0, 21.0);
        }
        let x = left + 12.0;
        let rw = w - x - 12.0;
        let all = 3.0 * lh + 24.0;
        self.group(x, 12.0, rw, all, "Connections");
        self.text(x + rw - 14.0, 29.0, 10.5, Al::Right, th.dim, "or right-click any knob and choose Move with");
        let step = (all - 50.0) / CONNECTIONS as f32;
        for k in 0..CONNECTIONS {
            let y = 12.0 + 48.0 + step * k as f32 + (step - 30.0) / 2.0 - 6.0;
            let base = self.common(C::M1_FROM) + 3 * k;
            let fw = rw * 0.24;
            let tw = rw * 0.38;
            let sw = rw - 28.0 - fw - tw - 44.0;
            self.pick_bare(base, x + 14.0, y, fw);
            let live = self.pick_of(base) > 0 && self.pick_of(base + 1) > 0;
            self.text(
                x + 14.0 + fw + 11.0,
                y + 11.0,
                13.0,
                Al::Mid,
                if live { th.accent } else { th.dim },
                if th.text == Face::Pixel { ">" } else { "→" },
            );
            self.pick_bare(base + 1, x + 14.0 + fw + 22.0, y, tw);
            self.slider(base + 2, x + 14.0 + fw + 22.0 + tw + 18.0, y + 6.0, sw);
        }
    }

    pub(super) fn keyboard_page(&mut self) {
        let (w, h) = (self.size.x, self.size.y);
        let th = self.th;
        let bh = (h - 24.0 - 96.0).min(440.0);
        let left = w * 0.42;
        self.group(12.0, 12.0, left - 12.0, bh, "Tuning");
        let x = 30.0;
        self.knob(self.common(C::A4), x + 36.0, 78.0, 24.0);
        self.pick(self.common(C::TEMPERAMENT), x + 96.0, 62.0, 170.0);
        self.pick(self.common(C::ROOT), x + 96.0, 104.0, 60.0);
        if self.button("Scala file…", x + 166.0, 104.0, 100.0, 22.0, false)
            && let Some(path) = rfd::FileDialog::new().add_filter("Scala", &["scl"]).pick_file()
        {
            match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| scala(&t)) {
                Ok(steps) => {
                    self.shared.say(format!("{} notes in the scale", steps.len()));
                    let mut steps = steps;
                    steps.push(0.0);
                    self.shared.set_array("scala", steps);
                    let t = self.common(C::TEMPERAMENT);
                    self.set_norm(t, 1.0);
                }
                Err(e) => self.shared.say(format!("Not a scale: {e}")),
            }
        }
        let sw = left - 60.0;
        for (k, c) in [C::OCTAVE, C::TRANSPOSE, C::BEND, C::SWELL].into_iter().enumerate() {
            self.slider(self.common(c), x, 162.0 + k as f32 * 38.0, sw);
        }
        self.switch(self.common(C::MPE), x, 318.0_f32.min(bh - 6.0));
        self.switch(self.common(C::PEDAL_FLIP), x + 110.0, 318.0_f32.min(bh - 6.0));

        // Touch: what the keyboard sends and what the instrument gets.
        let tx = left + 12.0;
        let tw = w - tx - 12.0;
        self.group(tx, 12.0, tw, bh, "Touch");
        let g = (bh - 64.0).min(tw * 0.52);
        let (gx, gy) = (tx + 16.0, 42.0);
        self.glass(gx, gy, g, g);
        let touches = self.shared.touches();
        for (k, v) in touches.iter().enumerate() {
            let a = (k + 1) as f32 / touches.len() as f32;
            self.line(
                (gx + 4.0 + v * (g - 8.0), gy + g - 5.0),
                (gx + 4.0 + v * (g - 8.0), gy + g - 5.0 - 26.0 * a),
                2.0,
                clear(th.second, 0.15 + 0.6 * a),
            );
        }
        let (soft, hard, curve, fixed) = (
            self.v(self.common(C::VEL_SOFT)),
            self.v(self.common(C::VEL_HARD)),
            self.v(self.common(C::VEL_CURVE)),
            self.v(self.common(C::VEL_FIXED)),
        );
        let map = move |v: f32| {
            if fixed >= 1.0 { fixed / 127.0 } else { span(v * 127.0, soft, hard.max(soft + 1.0), 0.008, 1.0).powf(2f32.powf(-curve * 1.6)) }
        };
        self.plot(gx + 4.0, gy + 4.0, g - 8.0, g - 8.0, 80, th.accent, true, |k| map(k as f32 / 79.0));
        self.text(gx + g / 2.0, gy + g + 12.0, 10.5, Al::Mid, th.dim, "how hard you play");
        let r = self.touch("curve", self.rect(gx, gy, g, g), Sense::drag());
        if r.dragged() {
            let c = self.common(C::VEL_CURVE);
            let n = (self.norm(c) - r.drag_delta().y / 260.0).clamp(0.0, 1.0);
            self.set_norm(c, n);
        }
        let sx = gx + g + 22.0;
        let sw = tw - g - 56.0;
        for (k, c) in [C::VEL_SOFT, C::VEL_HARD, C::VEL_CURVE, C::VEL_FIXED].into_iter().enumerate() {
            self.slider(self.common(c), sx, 58.0 + k as f32 * 40.0, sw);
        }
        // Every digital piano sends something else for the same touch. Playing a few soft and
        // loud notes is the quickest way to find out what.
        let measuring = self.num("measuring") > 0.5;
        if self.button(if measuring { "Done" } else { "Fit to my keyboard" }, sx, 222.0, 150.0, 28.0, measuring) {
            if measuring {
                let mut v = touches.clone();
                v.sort_by(f32::total_cmp);
                if v.len() >= 4 {
                    let (a, b) = (v[v.len() / 10], v[v.len() - 1 - v.len() / 10]);
                    if b - a > 0.15 {
                        self.set(self.common(C::VEL_SOFT), (a * 127.0).round());
                        self.set(self.common(C::VEL_HARD), (b * 127.0).round());
                        // The middle of all notes should end up in the middle.
                        let mid = span(v[v.len() / 2], a, b, 0.05, 0.95);
                        let curve = -((0.5f32.ln() / mid.ln()).log2() / 1.6);
                        self.set(self.common(C::VEL_CURVE), curve.clamp(-1.0, 1.0));
                        self.shared.say("The touch fits your keyboard now");
                    } else {
                        self.shared.say("All notes were equally loud, nothing changed");
                    }
                } else {
                    self.shared.say("Too few notes, nothing changed");
                }
                self.set_num("measuring", 0.0);
            } else {
                if let Ok(mut t) = self.shared.touched.lock() {
                    t.clear();
                }
                self.set_num("measuring", 1.0);
            }
        }
        let hint: [&str; 3] = if measuring {
            ["Play about ten notes: some as softly", "as you can, some with full force,", "then press Done."]
        } else {
            ["Measures how your keyboard answers", "from a few soft and loud notes and", "sets the three controls above."]
        };
        for (k, line) in hint.iter().enumerate() {
            self.text(sx, 268.0 + k as f32 * 16.0, 11.0, Al::Left, if measuring { th.second } else { th.dim }, line);
        }
        self.keys(16.0, h - 86.0, w - 32.0, 74.0, 21, 108);
        let _ = (between(th.ink, th.dim, 0.5), draw::around);
    }
}

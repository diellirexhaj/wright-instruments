//! What moves by itself in a window, and when the window may rest.

use super::panel::{Link, Panel};
use crate::shared::Shared;
use egui::epaint::ClippedShape;
use egui::{Context, Id, LayerId, Rect, Shape, Vec2, vec2};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// A value on its way to another one.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    x: f32,
    speed: f32,
}

impl Glide {
    /// One step towards `to`, which takes about `seconds` in all. `bounce` 0 arrives without going
    /// too far, 0.8 swings for long. Returns whether it has arrived.
    fn step(&mut self, to: f32, seconds: f32, bounce: f32, dt: f32) -> bool {
        let pull = 5.0 / seconds.max(0.01);
        let small = 1e-3 * to.abs().max(1.0);
        if bounce <= 0.0 {
            // Exact, however long the step is.
            let d = self.x - to;
            let k = (self.speed + pull * d) * dt;
            let e = (-pull * dt).exp();
            self.x = to + (d + k) * e;
            self.speed = (self.speed - pull * k) * e;
        } else {
            let calm = 2.0 * pull * (1.0 - bounce.min(0.95));
            let pull = pull * 1.6;
            let n = (dt * pull * 8.0).ceil().clamp(1.0, 64.0);
            for _ in 0..n as usize {
                self.speed += ((to - self.x) * pull * pull - self.speed * calm) * dt / n;
                self.x += self.speed * dt / n;
            }
        }
        if (self.x - to).abs() < small && self.speed.abs() < small * pull {
            *self = Self { x: to, speed: 0.0 };
            return true;
        }
        false
    }
}

impl Panel<'_> {
    /// Follows `target` smoothly and arrives after about `seconds`. The window is painted often
    /// until it is there and may rest afterwards. The first call starts at the target. Good for
    /// values around 1; the last thousandth is skipped.
    pub fn smooth(&mut self, name: impl std::hash::Hash + std::fmt::Debug, target: f32, seconds: f32) -> f32 {
        self.spring(name, target, seconds, 0.0)
    }

    /// The same with some swing: `bounce` from 0 to 0.9.
    pub fn spring(&mut self, name: impl std::hash::Hash + std::fmt::Debug, target: f32, seconds: f32, bounce: f32) -> f32 {
        let target = if target.is_finite() { target } else { 0.0 };
        let dt = self.mem.pause;
        let g = self.mem.glides.entry(Id::unique(name)).or_insert(Glide { x: target, speed: 0.0 });
        if g.x == target && g.speed == 0.0 {
            return target;
        }
        let there = g.step(target, seconds, bounce, dt);
        let x = g.x;
        self.mem.moving |= !there;
        x
    }

    /// Where the mouse is over this area, -1 to 1 in both directions, smoothly, and back to 0 when
    /// it leaves. For a scene that turns a little: `yaw + 0.06 * sway.x`.
    pub fn sway(&mut self, area: Rect) -> Vec2 {
        let at = self.ui.input(|i| i.pointer.hover_pos()).filter(|q| area.contains(*q));
        let to = at.map_or(Vec2::ZERO, |q| {
            let d = q - area.center();
            vec2(d.x / area.width().max(1.0) * 2.0, d.y / area.height().max(1.0) * 2.0)
        });
        let key = (area.min.x as i32, area.min.y as i32);
        vec2(self.smooth(("sway x", key), to.x, 0.6), self.smooth(("sway y", key), to.y, 0.6))
    }

    /// How loud the plugin is right now, 0 (-60 dB and less) to 1 (full), quick to rise and slow
    /// to fall. For things that live with the sound.
    pub fn level(&mut self) -> f32 {
        let peak = self.shared.peaks[2].get().max(self.shared.peaks[3].get());
        let now = (wright_dsp::to_db(peak) / 60.0 + 1.0).clamp(0.0, 1.0);
        let dt = self.mem.pause;
        let old = self.mem.level;
        // Two calls in one picture get the same answer.
        if self.mem.level_at != self.time {
            self.mem.level_at = self.time;
            self.mem.level = if now > old { old + (now - old) * (1.0 - (-dt * 30.0).exp()) } else { (old - dt * 0.9).max(now) };
        }
        self.mem.moving |= self.mem.level > 0.0;
        self.mem.level
    }

    /// Seconds since the last picture for motion that a face adds up itself, at most 0.1 and 0
    /// while the window rests. It belongs to the same clock as `time`.
    pub fn dt(&self) -> f32 {
        self.mem.step
    }

    /// Something that a face moves itself has not come to rest: paint again soon. Not needed for
    /// what `smooth`, `spring`, `sway`, `level`, `time` and the probes move.
    pub fn moves(&mut self) {
        self.mem.moving = true;
    }
}

/// Pause between two pictures while something moves.
const LIVELY: Duration = Duration::from_millis(33);
/// The same while nothing does.
const RESTING: Duration = Duration::from_millis(502);
/// Seconds without a sound, the mouse or a control that moves until the clock of the faces slows
/// down, until it stands still, and until the probes do too.
const QUIET: f64 = 3.0;
const STILL: f64 = 4.2;
const FROZEN: f64 = 12.0;
/// Quieter than the meters can show.
const SILENCE: f32 = 1e-3;

/// What the faces get at the start of a picture.
pub(super) struct Beat {
    pub time: f64,
    /// Seconds since the last picture by the real clock and by the one of the faces.
    pub dt: f32,
    pub step: f32,
}

/// Decides how often a window is painted. While there is sound or the mouse moves it is painted
/// about 30 times a second. When nothing has happened for a while, the clock that moves the
/// decorations slows down and stops, and as soon as two pictures are the same the window rests.
/// Some displays go on without a sound, a strip of paper or a reel. They get some seconds more,
/// then the probes stand still for them.
#[derive(Default)]
pub(super) struct Rest {
    /// Real time of the last picture and of the last event.
    last: Option<f64>,
    stirred: f64,
    /// Time for the faces.
    clock: f64,
    controls: Option<u64>,
    picture: u64,
    guard: Option<Guard>,
}

impl Rest {
    /// At the start of a picture. `frozen` are the probes while they stand still.
    pub fn begin(&mut self, ctx: &Context, shared: &Shared, link: &dyn Link, frozen: &mut Option<Vec<f32>>) -> Beat {
        let (now, touched) = ctx.input(|i| (i.time, !i.events.is_empty() || i.pointer.any_down() || i.smooth_scroll_delta() != Vec2::ZERO));
        let last = self.last.replace(now).unwrap_or_else(|| {
            (self.stirred, self.clock) = (now, now);
            now
        });
        if touched || loud(shared) {
            self.stirred = now;
        }
        // The host may move a control, also without a sound.
        let controls = (now - self.stirred > 1.0).then(|| {
            let mut h = Sum::new();
            h.settings(shared);
            (0..shared.over.len()).for_each(|i| h.add(link.norm(i).to_bits() as u64));
            h.0
        });
        if controls.is_some() && self.controls.is_some_and(|c| Some(c) != controls) {
            self.stirred = now;
        }
        self.controls = controls;
        let quiet = now - self.stirred;
        if quiet < FROZEN {
            *frozen = None;
        } else if frozen.is_none() {
            *frozen = Some(shared.probe.iter().map(|p| p.get()).collect());
        }
        let pace = 1.0 - ((quiet - QUIET) / (STILL - QUIET)).clamp(0.0, 1.0);
        // Nobody notices that the clock stood still.
        let step = (now - last).clamp(0.0, 0.1) * pace;
        self.clock += step;
        Beat { time: self.clock, dt: (now - last).clamp(0.0, 0.1) as f32, step: step as f32 }
    }

    /// At its end: asks for the next one.
    pub fn end(&mut self, ctx: &Context, layer: LayerId, shared: &Arc<Shared>, moving: bool) {
        let quiet = self.last.unwrap_or(0.0) - self.stirred;
        let mut rests = quiet >= FROZEN;
        if quiet < STILL || moving && !rests {
            self.picture = 0;
        } else if !rests {
            let picture = ctx.graphics(|g| g.get(layer).map_or(1, |list| fingerprint(list.all_entries())));
            rests = std::mem::replace(&mut self.picture, picture) == picture;
        }
        if !rests {
            ctx.request_repaint_after(LIVELY);
            return;
        }
        ctx.request_repaint_after(RESTING);
        match &self.guard {
            Some(g) if !g.thread.as_ref().is_none_or(JoinHandle::is_finished) => g.fresh.store(true, Relaxed),
            _ => self.guard = Guard::new(ctx.clone(), shared.clone()),
        }
    }
}

fn loud(shared: &Shared) -> bool {
    shared.peaks.iter().any(|p| p.get() > SILENCE)
}

/// Listens while the window rests, and wakes it with the first sound. It ends by itself after
/// that, and when the window is not painted any more.
struct Guard {
    stop: Arc<AtomicBool>,
    fresh: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Guard {
    fn new(ctx: Context, shared: Arc<Shared>) -> Option<Self> {
        let (stop, fresh) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(true)));
        let (ended, seen) = (stop.clone(), fresh.clone());
        let state = |s: &Shared| {
            let mut h = Sum::new();
            h.settings(s);
            h.0
        };
        let listen = move || {
            let before = state(&shared);
            let mut missed = 0;
            while !ended.load(Relaxed) && missed < 60 {
                thread::park_timeout(LIVELY);
                missed = if seen.swap(false, Relaxed) { 0 } else { missed + 1 };
                if !ended.load(Relaxed) && (loud(&shared) || state(&shared) != before) {
                    ctx.request_repaint();
                    return;
                }
            }
        };
        let thread = thread::Builder::new().name("wright rest".into()).stack_size(64 * 1024).spawn(listen).ok()?;
        Some(Self { stop, fresh, thread: Some(thread) })
    }
}

impl Drop for Guard {
    /// Nothing may run any more when the host takes the plugin out of memory.
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}

/// A number for what is painted. The same picture gives the same number; places count in eighths
/// of a point.
fn fingerprint<'a>(shapes: impl Iterator<Item = &'a ClippedShape>) -> u64 {
    let mut h = Sum::new();
    for s in shapes {
        h.shape(&s.shape);
    }
    // 0 means that nothing is known.
    h.0 | 1
}

struct Sum(u64);

impl Sum {
    fn new() -> Self {
        Self(0x9e37_79b9_7f4a_7c15)
    }
    /// What the window shows besides the parameters and the probes.
    fn settings(&mut self, s: &Shared) {
        self.add(s.changed.load(Relaxed) as u64);
        self.add(s.learning.load(Relaxed) as u64);
        s.held.iter().for_each(|h| self.add(h.load(Relaxed) as u64));
        s.over.iter().for_each(|x| self.add(x.get().to_bits() as u64));
    }
    #[inline]
    fn add(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(23) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    #[inline]
    fn at(&mut self, x: f32, y: f32) {
        self.add((((x * 8.0) as i32 as u32 as u64) << 32) | (y * 8.0) as i32 as u32 as u64);
    }
    #[inline]
    fn color(&mut self, c: egui::Color32) {
        self.add(u32::from_le_bytes(c.to_array()) as u64);
    }
    fn shape(&mut self, s: &Shape) {
        match s {
            Shape::Noop => {}
            Shape::Vec(all) => all.iter().for_each(|s| self.shape(s)),
            Shape::Mesh(m) => {
                for v in &m.vertices {
                    self.at(v.pos.x, v.pos.y);
                    self.color(v.color);
                }
            }
            Shape::Circle(c) => {
                self.at(c.center.x, c.center.y);
                self.at(c.radius, c.stroke.width);
                self.color(c.fill);
                self.color(c.stroke.color);
            }
            Shape::LineSegment { points, stroke } => {
                points.iter().for_each(|q| self.at(q.x, q.y));
                self.color(stroke.color);
            }
            Shape::Path(path) => {
                path.points.iter().for_each(|q| self.at(q.x, q.y));
                self.color(path.fill);
                if let egui::epaint::ColorMode::Solid(c) = &path.stroke.color {
                    self.color(*c);
                }
            }
            Shape::Rect(r) => {
                self.at(r.rect.min.x, r.rect.min.y);
                self.at(r.rect.max.x, r.rect.max.y);
                self.color(r.fill);
                self.color(r.stroke.color);
            }
            Shape::Text(t) => {
                self.at(t.pos.x, t.pos.y);
                self.color(t.override_text_color.unwrap_or(t.fallback_color));
                t.galley.text().bytes().for_each(|b| self.add(b as u64));
                if let Some(s) = t.galley.job.sections.first() {
                    self.color(s.format.color);
                }
            }
            other => {
                let r = other.visual_bounding_rect();
                self.at(r.min.x, r.min.y);
                self.at(r.max.x, r.max.y);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::Loose;
    use crate::offscreen::Offscreen;
    use crate::ui::Window;
    use crate::{Def, Spec, Unit};

    const DEFS: &[Def] = &[Def::num("size", "Size", 0.0, 1.0, 0.5, Unit::Percent)];

    /// A knob, a reel that the engine turns, and a lamp that the clock moves.
    static SPEC: Spec = Spec {
        name: "Test",
        id: "resttest",
        size: (400.0, 200.0),
        defs: DEFS,
        face: |pn| {
            pn.knob(0usize, 60.0, 60.0, 20.0);
            let reel = pn.probe(0);
            pn.circle(100.0 + reel, 60.0, 10.0, pn.th.ink);
            let lamp = 4.0 * (pn.time as f32).sin();
            pn.circle(200.0, 60.0 + lamp, 10.0, pn.th.ink);
        },
        ..Spec::BASE
    };

    struct Bench {
        off: Offscreen,
        window: Window,
        link: Loose,
        shared: Arc<Shared>,
        time: f64,
        due: f64,
    }

    impl Bench {
        fn new() -> Self {
            let defs = Arc::new(SPEC.all_defs());
            let shared = Arc::new(Shared::new(defs.len()));
            let off = Offscreen::new(Window::size(&SPEC), 1.0);
            off.ctx.set_fonts(crate::ui::fonts());
            Self { off, link: Loose::new(&defs), window: Window::new(&SPEC, shared.clone(), defs), shared, time: 0.0, due: 0.0 }
        }

        /// Pictures that are painted in so many seconds, while `each` does something before each.
        fn run(&mut self, seconds: f64, mut each: impl FnMut(&mut Self)) -> usize {
            let end = self.time + seconds;
            let mut n = 0;
            while self.due < end {
                let pause = self.due - self.time;
                self.time = self.due;
                each(self);
                let out = self.off.frame(pause, Vec::new(), |ui| self.window.show(ui, &mut self.link));
                self.due += out.viewport_output.values().map(|v| v.repaint_delay.as_secs_f64()).fold(9.0, f64::min).max(0.001);
                n += 1;
            }
            n
        }
    }

    #[test]
    fn a_window_rests_when_nothing_happens() {
        let mut b = Bench::new();
        assert!(b.run(2.0, |_| {}) > 50, "at first it is lively");
        b.run(4.0, |_| {});
        assert!(b.run(10.0, |_| {}) <= 20, "at rest two pictures a second are enough");
        // A sound wakes it with the next picture, and it stays awake.
        let n = b.run(5.0, |b| b.shared.peaks[2].set(0.5));
        assert!(n > 130, "only {n} pictures with sound");
    }

    #[test]
    fn a_control_wakes_it() {
        let mut b = Bench::new();
        b.run(8.0, |_| {});
        b.link.0[0] = 0.9;
        let n = b.run(2.0, |_| {});
        assert!(n > 40, "only {n} pictures");
    }

    #[test]
    fn what_the_engine_moves_stops_after_a_while() {
        let mut b = Bench::new();
        let turn = |b: &mut Bench| b.shared.probe[0].set((b.time * 9.0 % 50.0) as f32);
        assert!(b.run(10.0, turn) > 280, "it goes on without a sound");
        b.run(3.0, turn);
        assert!(b.run(10.0, turn) <= 20, "but not for ever");
    }

    #[test]
    fn the_first_sound_wakes_a_sleeping_window() {
        let mut b = Bench::new();
        b.run(8.0, |_| {});
        let called = Arc::new(AtomicBool::new(false));
        let bell = called.clone();
        b.off.ctx.set_request_repaint_callback(move |i| bell.store(i.delay.is_zero(), Relaxed));
        b.shared.peaks[2].peak(0.3);
        let start = std::time::Instant::now();
        while !called.load(Relaxed) && start.elapsed().as_secs() < 5 {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(called.load(Relaxed), "nobody has woken it");
        // Closing the window ends the listener.
        let shared = b.shared.clone();
        drop(b);
        assert_eq!(Arc::strong_count(&shared), 1);
    }

    #[test]
    fn values_arrive_and_rest() {
        for bounce in [0.0, 0.5] {
            let mut g = Glide { x: 0.0, speed: 0.0 };
            let steps = (1..500).find(|_| g.step(1.0, 0.3, bounce, 1.0 / 30.0)).expect("it arrives");
            assert!((3..90).contains(&steps), "{steps} steps with bounce {bounce}");
            assert_eq!(g.x, 1.0);
        }
        // A long pause does not throw it off.
        let mut g = Glide { x: 0.0, speed: 50.0 };
        (0..50).for_each(|_| _ = g.step(1.0, 0.1, 0.8, 0.1));
        assert!((g.x - 1.0).abs() < 0.1);
    }
}

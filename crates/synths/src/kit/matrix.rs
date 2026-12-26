//! Connections from anything that moves to any control, worked out for each voice by itself.

use super::rows;
use wright_core::{Def, Values};

pub const SHAPES: &[&str] = &["As it is", "Only up", "Only down", "Turned over", "Gentle", "Steep", "On or off"];

/// Declares one connection after another. `$sources` is the list of names of the plugin.
macro_rules! connections {
    ($sources:expr; $($n:literal)*) => {
        [$( [
            wright_core::Def::pick(concat!("x", $n, "_from"), "From", $sources, 0).on_page(concat!("Matrix ", $n)),
            wright_core::Def::target(concat!("x", $n, "_to"), "To").on_page(concat!("Matrix ", $n)),
            wright_core::Def::both(concat!("x", $n, "_amount"), "Amount", 0.0).on_page(concat!("Matrix ", $n)),
            wright_core::Def::pick(concat!("x", $n, "_via"), "Times", $sources, 0).on_page(concat!("Matrix ", $n)),
            wright_core::Def::pick(concat!("x", $n, "_shape"), "Shape", crate::kit::matrix::SHAPES, 0).on_page(concat!("Matrix ", $n)),
        ] ),*]
    };
}
pub(crate) use connections;

rows! { $ X _unused {
    FROM = switch("", "", false),
    TO = switch("", "", false),
    AMOUNT = switch("", "", false),
    VIA = switch("", "", false),
    SHAPE = switch("", "", false),
} }

/// Most connections that any plugin here has.
pub const MOST: usize = 32;

#[derive(Clone, Copy, Default)]
struct Route {
    from: usize,
    via: usize,
    shape: usize,
    amount: f32,
    target: usize,
}

/// The connections that are in use.
pub struct Matrix {
    routes: [Route; MOST],
    n: usize,
    /// Which control, and where it stands without movement, 0 to 1.
    targets: [(usize, f32); MOST],
    m: usize,
}

impl Default for Matrix {
    fn default() -> Self {
        Self { routes: [Route::default(); MOST], n: 0, targets: [(0, 0.0); MOST], m: 0 }
    }
}

#[inline]
fn shape(kind: usize, x: f32) -> f32 {
    match kind {
        0 => x,
        1 => 0.5 + 0.5 * x,
        2 => 0.5 * x - 0.5,
        3 => 1.0 - x,
        4 => x * x * x.signum(),
        5 => x.abs().sqrt() * x.signum(),
        _ => (x > 0.5) as u8 as f32,
    }
}

impl Matrix {
    /// Looks up what is connected. `at` is the first parameter of the connections, `slots` their
    /// number; only controls before `at` can be moved.
    pub fn read(&mut self, v: &Values, defs: &[Def], at: usize, slots: usize) {
        self.n = 0;
        self.m = 0;
        for k in 0..slots.min(MOST) {
            let g = |x: X| v[at + k * X::N + x as usize];
            let (from, to, amount) = (g(X::FROM) as usize, g(X::TO) as usize, g(X::AMOUNT));
            if from == 0 || to == 0 || to > at || amount == 0.0 {
                continue;
            }
            let to = to - 1;
            let target = self.targets[..self.m].iter().position(|t| t.0 == to).unwrap_or_else(|| {
                self.targets[self.m] = (to, defs[to].norm(v[to], defs.len()));
                self.m += 1;
                self.m - 1
            });
            self.routes[self.n] = Route { from, via: g(X::VIA) as usize, shape: g(X::SHAPE) as usize, amount, target };
            self.n += 1;
        }
    }

    /// Moves the controls in `x`, which holds the values as the player has set them.
    pub fn apply(&self, sources: &[f32], defs: &[Def], x: &mut [f32]) {
        if self.n == 0 {
            return;
        }
        let mut sum = [0f32; MOST];
        for r in &self.routes[..self.n] {
            let via = if r.via == 0 { 1.0 } else { sources[r.via] };
            sum[r.target] += shape(r.shape, sources[r.from]) * via * r.amount;
        }
        for ((to, base), add) in self.targets[..self.m].iter().zip(sum) {
            x[*to] = defs[*to].plain((base + add).clamp(0.0, 1.0), defs.len());
        }
    }

    /// Whether anything moves this control.
    pub fn moves(&self, control: usize) -> bool {
        self.targets[..self.m].iter().any(|t| t.0 == control)
    }

    /// Whether a source is used at all.
    pub fn uses(&self, source: usize) -> bool {
        self.routes[..self.n].iter().any(|r| r.from == source || r.via == source)
    }
}

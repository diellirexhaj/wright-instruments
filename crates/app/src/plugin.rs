//! One plugin of the chain, as the window and the sound thread both see it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};
use wright_core::common::C;
use wright_core::preset::Preset;
use wright_core::shared::Atom;
use wright_core::ui::Link;
use wright_core::{Def, Runner, Shared, Spec};

pub struct Plugin {
    /// Tells two of the same kind apart.
    pub key: u32,
    pub spec: &'static Spec,
    pub defs: Arc<Vec<Def>>,
    pub shared: Arc<Shared>,
    /// What the window wants, 0 to 1.
    norms: Vec<Atom>,
    /// A controller that was moved while a parameter waited for one, -1 if none. The window
    /// connects them, because that needs memory.
    pub moved: AtomicI32,
    /// The sound has crashed and is left out.
    pub broken: AtomicBool,
}

impl Plugin {
    pub fn new(spec: &'static Spec) -> Arc<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let defs = Arc::new(spec.all_defs());
        let shared = Arc::new(Shared::new(defs.len()));
        shared.app.store(true, Relaxed);
        // The sound thread writes into this one and must not ask for memory.
        if let Ok(mut touched) = shared.touched.lock() {
            touched.reserve(128);
        }
        let n = defs.len();
        let plugin = Self {
            key: NEXT.fetch_add(1, Relaxed),
            spec,
            norms: defs.iter().map(|d| Atom::new(d.norm(d.default(), n))).collect(),
            defs,
            shared,
            moved: AtomicI32::new(-1),
            broken: AtomicBool::new(false),
        };
        // Nobody wants to hear a sound that has no name, so it starts with the first one.
        if let Some(first) = (spec.presets)().first() {
            plugin.load(first);
        }
        Arc::new(plugin)
    }

    pub fn load(&self, p: &Preset) {
        for (i, d) in self.defs.iter().enumerate() {
            if !d.personal {
                self.set_plain(i, d.default());
            }
        }
        for (i, v) in &p.values {
            self.set_plain(*i, *v);
        }
        self.shared.set_arrays(p.arrays.clone());
        self.shared.set_name(&p.name);
    }

    pub fn norm(&self, i: usize) -> f32 {
        self.norms[i].get()
    }

    pub fn set(&self, i: usize, norm: f32) {
        self.norms[i].set(norm.clamp(0.0, 1.0));
    }

    pub fn plain(&self, i: usize) -> f32 {
        self.defs[i].plain(self.norm(i), self.defs.len())
    }

    pub fn set_plain(&self, i: usize, plain: f32) {
        self.set(i, self.defs[i].norm(plain, self.defs.len()));
    }

    pub fn common(&self, c: C) -> usize {
        self.spec.defs.len() + c as usize
    }

    pub fn is_on(&self) -> bool {
        self.plain(self.common(C::BYPASS)) < 0.5
    }

    pub fn switch(&self, on: bool) {
        self.set_plain(self.common(C::BYPASS), !on as u8 as f32);
    }

    /// The sound of this plugin with everything as it is now. Not for the sound thread.
    pub fn runner(&self, rate: f32, offline: bool) -> Runner {
        let mut run = Runner::new(self.spec, rate, self.shared.clone(), offline);
        for i in 0..self.defs.len() {
            run.set(i, self.norm(i));
        }
        run.jump();
        // The memory that the first notes need is there before the sound starts.
        run.prepare();
        run
    }

    /// Work that the sound leaves to the window, once per frame.
    pub fn tend(&self) {
        // The sound thread writes into this one and must not ask for memory.
        if let Ok(mut touched) = self.shared.touched.try_lock() {
            touched.reserve(64);
        }
        self.learn();
    }

    /// Connects a controller to the parameter that waits for it.
    fn learn(&self) {
        let cc = self.moved.swap(-1, Relaxed);
        let waiting = self.shared.learning.load(Relaxed);
        if cc < 0 || waiting < 0 {
            return;
        }
        let mut map = self.shared.array("cc").filter(|m| m.len() == 128).unwrap_or_else(|| vec![-1.0; 128]);
        for m in &mut map {
            if *m == waiting as f32 {
                *m = -1.0;
            }
        }
        map[cc as usize & 127] = waiting as f32;
        self.shared.set_array("cc", map);
        self.shared.learning.store(-1, Relaxed);
        self.shared.say(format!("Controller {cc} turns {}", self.defs[waiting as usize].name));
    }
}

/// The way from a plugin's window to its parameters.
pub struct Reach<'a> {
    pub plugin: &'a Plugin,
    /// Size that the window of the plugin should get, 1 is the natural one.
    pub wanted: Option<f32>,
}

impl Link for Reach<'_> {
    fn norm(&self, i: usize) -> f32 {
        self.plugin.norm(i)
    }
    fn begin(&mut self, _i: usize) {}
    fn set(&mut self, i: usize, norm: f32) {
        self.plugin.set(i, norm);
    }
    fn end(&mut self, _i: usize) {}
    fn resize(&mut self, scale: f32) {
        self.wanted = Some(scale);
    }
}

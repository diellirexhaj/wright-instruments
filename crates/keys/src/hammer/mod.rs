//! Hammerwright: a piano that is calculated. Every key has its own strings, hammer and damper,
//! all strings hear each other through the bridge, and the sound board is a plate of wood.

mod bank;
mod board;
mod face;
mod sounds;
pub mod string;

use bank::{Bank, HALF, Sum, WIDE};
use board::{Board, VIEWS, Wood};
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use string::{FAST, MODELS, Model, NAMES, PARTIALS, Partial, SLOW, Setting, Start, Waves};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::crew::{Crew, Member};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::is_live;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, mix, pan, span};

params! { P {
    "Hammers" {
        MODEL = Def::pick("model", "Instrument", NAMES, 0),
        SOFT = Def::both("soft", "Soft notes", 0.0),
        MEDIUM = Def::both("medium", "Middle", 0.0),
        LOUD = Def::both("loud", "Loud notes", 0.0),
        STRIKE = Def::num("strike", "Strike", 0.3, 2.5, 1.0, Unit::Percent),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 60.0, 36.0, Unit::Db),
        KNOCK = Def::pct("knock", "Noise", 0.35)
    }
    "Strings" {
        SIZE = Def::num("size", "Length", 0.5, 1.6, 1.0, Unit::Percent),
        UNISON = Def::num("unison", "Unison", 0.0, 6.0, 1.0, Unit::Percent),
        STRETCH = Def::num("stretch", "Stretch", 0.0, 2.5, 1.0, Unit::Percent),
        DECAY = Def::num("decay", "Decay", 0.15, 6.0, 1.0, Unit::Percent).curved(Curve::Log),
        AFTER = Def::num("after", "Singing tail", 0.0, 2.5, 1.0, Unit::Percent),
        STIFF = Def::num("stiff", "Stiffness", 0.1, 6.0, 1.0, Unit::Percent).curved(Curve::Log),
        CHARACTER = Def::pct("character", "Character", 0.25),
        CLANG = Def::pct("clang", "Metal in the bass", 0.35),
        SYMPATHY = Def::num("sympathy", "Sympathy", 0.0, 2.0, 1.0, Unit::Percent),
        DUPLEX = Def::pct("duplex", "Duplex", 0.3)
    }
    "Dampers" {
        DAMPER = Def::num("damper", "Dampers", 0.1, 8.0, 1.0, Unit::Percent).curved(Curve::Log),
        LIFT = Def::pct("lift", "Key noise", 0.25),
        PEDAL = Def::pct("pedal", "Pedal noise", 0.25),
        CORDA = Def::pct("corda", "Soft pedal", 0.6)
    }
    "Sound board" {
        BODY = Def::num("body", "Wood", 0.0, 2.0, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        RING = Def::num("ring", "Ringing", 0.3, 3.0, 1.0, Unit::Percent).curved(Curve::Log),
        LID = Def::pct("lid", "Lid", 0.8),
        LEVEL = Def::db("level", "Level", -12.0, 12.0, 0.0)
    }
    "Microphones" {
        VIEW = Def::pick("view", "Place", VIEWS, 0),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        SPREAD = Def::pct("spread", "Width", 0.8),
        ROOM = Def::pct("room", "Room", 0.22),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.45)
    }
    "Second" {
        SECOND = Def::pick("second", "Use it as", &["Off", "Layer", "Split", "Loud notes", "Blend"], 0),
        MODEL2 = Def::pick("model2", "Second instrument", NAMES, 14),
        BALANCE = Def::pct("balance", "Balance", 0.5),
        POINT = Def::whole("point", "Split at key", 22.0, 107.0, 55.0),
        OCTAVE2 = Def::whole("octave2", "Its octave", -2.0, 2.0, 0.0),
        FROM = Def::pct("from", "From strength", 0.75)
    }
} }

/// Tables with a value for each key from A0 to C8, all in the middle at first.
pub const PER_KEY: [(&str, &str, f32, f32); 8] = [
    ("key volume", "Volume", -18.0, 18.0),
    ("key tune", "Tuning", -50.0, 50.0),
    ("key hard", "Hardness", -1.0, 1.0),
    ("key strike", "Strike", -1.0, 1.0),
    ("key unison", "Unison", -1.0, 1.0),
    ("key decay", "Decay", -1.0, 1.0),
    ("key damper", "Dampers", -1.0, 1.0),
    ("key pan", "Place", -1.0, 1.0),
];

pub const SPEC: Spec = Spec {
    name: "Hammerwright",
    id: "hammerwright",
    tagline: "Physically modelled pianos, harpsichords, harps and struck keyboards",
    size: (1160.0, 640.0),
    theme: Theme::new(0x120f0e, 0x1e1917, 0xf0e6d2, 0xd3a552)
        .second(0xc8553d)
        .glass(0x0b0908)
        .knob(Knob::Cream, 0xece2cb)
        .faces(Face::Sans, Face::Serif)
        .round(5.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Pair::new(rate)),
    heavy: Some(|order, _, rate| Box::new(woods(order, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

const LAYER: usize = 1;
const SPLIT: usize = 2;
const LOUDER: usize = 3;
const BLEND: usize = 4;

/// The instrument that is played, which may lie between two others.
fn model_of(v: &Values) -> Model {
    let m = MODELS[v.pick(P::MODEL)];
    if v.pick(P::SECOND) == BLEND { m.blend(&MODELS[v.pick(P::MODEL2)], v[P::BALANCE]) } else { m }
}

/// The sound boards of the first and, if it is used, of the second instrument.
type Woods = [Option<Wood>; 2];

fn woods(o: &[f32; 12], rate: f32) -> Woods {
    let first = MODELS[(o[8] as usize).min(MODELS.len() - 1)];
    let second = (o[9] >= 0.0).then(|| MODELS[(o[9] as usize).min(MODELS.len() - 1)]);
    let first = if o[10] >= 0.0 { first.blend(&MODELS[(o[11] as usize).min(MODELS.len() - 1)], o[10]) } else { first };
    let make = |m: &Model, seed: f32, turn: f32| {
        board::build(
            &Board {
                size: m.board.0 * o[0],
                bright: m.board.1 + o[1],
                decay: m.board.2 * o[2],
                body: o[3],
                lid: o[4],
                view: o[5] as usize,
                distance: o[6],
                width: o[7],
                seed: seed as u32,
            },
            rate,
            turn,
        )
    };
    [Some(make(&first, o[8], 0.0)), second.map(|m| make(&m, o[9], 0.25))]
}

/// The room around both.
fn hall(v: &Values) -> Room {
    let s = v[P::ROOM_SIZE];
    Room {
        size: 0.18 + 1.1 * s,
        decay: 0.35 + 2.6 * s * s,
        predelay: 0.004 + 0.02 * s,
        damp: 5200.0,
        low: 120.0,
        diffusion: 0.8,
        motion: 0.08,
        early: 0.75,
        width: 1.0,
        freeze: false,
    }
}

/// Two instruments on one keyboard.
struct Pair {
    first: Piano,
    second: Piano,
    /// A room for each. While both began at the same moment, the first room serves both, because
    /// the slow movement of the walls stands at the same place.
    rooms: [Space; 2],
    together: bool,
    /// Whether the second one was in use in the last slice.
    double: bool,
    /// The controls as the second one sees them.
    own: Values,
}

impl Pair {
    fn new(rate: f32) -> Self {
        Self {
            first: Piano::new(rate, 0),
            second: Piano::new(rate, 128),
            double: false,
            rooms: [Space::new(rate), Space::new(rate)],
            together: true,
            own: Values(vec![0.0; 512]),
        }
    }

    /// Who plays a key, the first or the second, and which key that is for the second.
    fn who(key: u8, vel: f32, v: &Values) -> (bool, bool, u8) {
        let (a, b) = match v.pick(P::SECOND) {
            LAYER => (true, true),
            SPLIT => (key as f32 >= v[P::POINT], (key as f32) < v[P::POINT]),
            LOUDER => (vel < v[P::FROM], vel >= v[P::FROM]),
            _ => (true, false),
        };
        (a, b, (key as i32 + v[P::OCTAVE2] as i32 * 12).clamp(0, 127) as u8)
    }

    fn follow(&mut self, v: &Values) {
        self.own.0.resize(v.0.len(), 0.0);
        self.own.0.copy_from_slice(&v.0);
        self.own.0[P::MODEL as usize] = v[P::MODEL2];
        self.own.0[P::SECOND as usize] = 0.0;
    }
}

impl Engine for Pair {
    fn ready(&mut self, e: &Event, v: &Values, _: &Ctx) -> bool {
        let Event::On { key, vel, .. } = *e else { return true };
        let (a, b, up) = Self::who(key, vel, v);
        // Both are asked, so that both get what they need at the same time.
        let (a, b) = (!a || self.first.can_strike(key), !b || self.second.can_strike(up));
        a && b
    }

    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        self.follow(v);
        match e {
            Event::On { key, ch, vel } => {
                let (a, b, up) = Self::who(key, vel, v);
                if a {
                    self.first.event(e, v, ctx);
                }
                if b {
                    self.second.event(Event::On { key: up, ch, vel }, &self.own, ctx);
                }
            }
            Event::Off { key, ch, vel } => {
                self.first.event(e, v, ctx);
                self.second.event(Event::Off { key: Self::who(key, vel, v).2, ch, vel }, &self.own, ctx);
            }
            _ => {
                if e == Event::Panic {
                    self.rooms.iter_mut().for_each(Space::clear);
                }
                self.first.event(e, v, ctx);
                self.second.event(e, &self.own, ctx);
            }
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let mode = v.pick(P::SECOND);
        let (second, blend) = (matches!(mode, LAYER | SPLIT | LOUDER), mode == BLEND);
        ctx.order([
            v[P::SIZE],
            v[P::BRIGHT],
            v[P::RING],
            v[P::BODY],
            v[P::LID],
            v[P::VIEW],
            v[P::DISTANCE],
            v[P::SPREAD],
            v[P::MODEL],
            if second { v[P::MODEL2] } else { -1.0 },
            if blend { v[P::BALANCE] } else { -1.0 },
            if blend { v[P::MODEL2] } else { 0.0 },
        ]);
        self.follow(v);
        if self.double && !second {
            self.second.hush();
        }
        self.double = second;
        self.first.gather(8);
        self.second.gather(if second { 8 } else { 0 });
        let room = v[P::ROOM];
        let alone = self.second.rests();
        let away = self.first.rests();
        if away && alone {
            self.together = true;
            self.first.render(io, v, ctx);
            for (k, space) in self.rooms.iter_mut().enumerate() {
                // The next note finds its room ready.
                if room > 0.0 && (k == 0 || second) { space.keep(&hall(v)) } else { space.rest() }
            }
            return;
        }
        if away && self.together {
            // The first has died away; what the shared room still rings with belongs to the second.
            self.rooms.swap(0, 1);
        }
        self.together &= !away && (!alone || !second);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        self.first.render(&mut Io { l: &mut l[..n], r: &mut r[..n], side: None }, v, ctx);
        if second {
            // In the middle both are as loud as they are alone.
            let g = (2.0 - 2.0 * v[P::BALANCE]).min(1.0);
            l.iter_mut().chain(&mut r).for_each(|x| *x *= g);
        }
        let (mut x, mut y) = ([0f32; SLICE], [0f32; SLICE]);
        if !alone {
            let g = if second { (2.0 * v[P::BALANCE]).min(1.0) } else { 0.0 };
            self.second.render(&mut Io { l: &mut x[..n], r: &mut y[..n], side: None }, &self.own, ctx);
            x.iter_mut().chain(&mut y).for_each(|x| *x *= g);
        }
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        if room <= 0.0 {
            self.rooms.iter_mut().for_each(Space::rest);
        } else {
            let set = hall(v);
            (a, b) = (l, r);
            if self.together {
                for i in 0..n {
                    a[i] += x[i];
                    b[i] += y[i];
                }
            }
            if away {
                self.rooms[0].keep(&set);
            } else {
                self.rooms[0].process(&mut a[..n], &mut b[..n], &set);
            }
            if !alone && !self.together {
                let (mut c, mut d) = (x, y);
                self.rooms[1].process(&mut c[..n], &mut d[..n], &set);
                for i in 0..n {
                    a[i] += c[i];
                    b[i] += d[i];
                }
            } else if second {
                self.rooms[1].keep(&set);
            } else {
                self.rooms[1].rest();
            }
        }
        for i in 0..n {
            l[i] += x[i] + a[i] * room * 1.1;
            r[i] += y[i] + b[i] * room * 1.1;
        }
        let level = db(v[P::LEVEL]);
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        let mut new = new.downcast::<Woods>().ok()?;
        let [first, second] = &mut *new;
        std::mem::swap(&mut self.first.wood, first);
        std::mem::swap(&mut self.second.wood, second);
        Some(new)
    }
}

/// The partials of a key by their place: in the middle, to the right and to the left of it. Every
/// kind has blocks of its own in the bank, so that a place has to be worked out only once.
const KINDS: [std::ops::Range<usize>; 3] = [0..FAST / WIDE, FAST / WIDE..(FAST + SLOW) / WIDE, (FAST + SLOW) / WIDE..PARTIALS / WIDE];

/// What a key needs while it sounds.
struct Strings {
    /// The key they belong to, or [`NOBODY`].
    key: u8,
    bank: Bank,
    partials: Vec<Partial>,
    /// Where in the bank each partial is, and how many octaves it lies above the first.
    modes: [(u8, f32); PARTIALS],
    force: Vec<f32>,
}

impl Member for Strings {}

const NOBODY: u8 = 255;

struct Key {
    /// Its place among the strings that sound, or [`NOBODY`].
    strings: u8,
    /// Blocks in use and the way to both ears, for each kind.
    used: [usize; 3],
    sides: [(f32, f32); 3],
    at: usize,
    down: bool,
    kept: bool,
    damped: bool,
    awake: bool,
    place: (f32, f32),
    clang: [Svf; 2],
    clang_tune: [Tune; 2],
    clang_level: f32,
    quiet: Pole,
    level: f32,
    bend: f32,
}

struct Piano {
    rate: f32,
    /// Where the levels of the keys go for the window.
    probes: usize,
    m: Model,
    keys: Vec<Key>,
    strings: Crew<Strings>,
    waves: Waves,
    scale: [f32; 128],
    scale_for: [f32; 6],
    tables: [[f32; 88]; PER_KEY.len()],
    seen: u32,
    wood: Option<Wood>,
    /// The strings that nobody struck, eight keys and two partials in a block, and the way of
    /// each key to both ears.
    others: Bank,
    others_side: [[[f32; HALF]; 2]; 88 / HALF],
    others_gain: f32,
    others_for: [f32; 6],
    others_open: bool,
    bus: [[f32; SLICE]; 2],
    pedal: f32,
    pedal_was: f32,
    corda: f32,
    sostenuto: bool,
    noise: Rng,
    /// Thumps of keys and pedals: level, colour, and speed at which they fade.
    thumps: [(f32, f32, f32, Pole, Pole); 6],
    next_thump: usize,
    bend: f32,
    silence: u32,
}

/// Lowest key with strings of its own, and the first one without a damper.
const FREE: u8 = 90;
const OTHERS: usize = 6;

impl Piano {
    fn new(rate: f32, probes: usize) -> Self {
        let key = || Key {
            strings: NOBODY,
            used: [0; 3],
            sides: [(0.7, 0.7); 3],
            at: usize::MAX,
            down: false,
            kept: false,
            damped: true,
            awake: false,
            place: (0.7, 0.7),
            clang: Default::default(),
            clang_tune: [Tune::new(1000.0, 0.0, rate); 2],
            clang_level: 0.0,
            quiet: Pole::default(),
            level: 0.0,
            bend: 0.0,
        };
        Self {
            rate,
            probes,
            m: MODELS[0],
            keys: (0..128).map(|_| key()).collect(),
            strings: Crew::new(128, 8, move |_, _| Strings {
                key: NOBODY,
                bank: Bank::new(PARTIALS, rate),
                partials: Vec::with_capacity(PARTIALS),
                modes: [(0, 0.0); PARTIALS],
                force: Vec::with_capacity((rate * 0.016) as usize + 8),
            }),
            waves: Waves::default(),
            scale: [0.0; 128],
            scale_for: [f32::NAN; 6],
            tables: [[0.0; 88]; PER_KEY.len()],
            seen: 0,
            wood: None,
            others: Bank::new(88 * OTHERS, rate),
            others_side: [[[0.0; HALF]; 2]; 88 / HALF],
            others_gain: 0.0,
            others_for: [f32::NAN; 6],
            others_open: false,
            bus: [[0.0; SLICE]; 2],
            pedal: 0.0,
            pedal_was: 0.0,
            corda: 0.0,
            sostenuto: false,
            noise: Rng::new(3),
            thumps: [(0.0, 0.0, 0.0, Pole::default(), Pole::default()); 6],
            next_thump: 0,
            bend: 0.0,
            silence: 1 << 20,
        }
    }

    /// Calls for the strings of the keys that sound and of `more` others. Says whether they are there.
    fn gather(&mut self, more: usize) -> bool {
        let (mut used, mut last) = (0, 0);
        for (k, _) in self.strings.iter().enumerate().filter(|(_, s)| s.key != NOBODY) {
            (used, last) = (used + 1, k + 1);
        }
        self.strings.need(last.max(used + more), 1)
    }

    /// Whether a key can be struck now. If not, what it needs is on its way.
    fn can_strike(&mut self, key: u8) -> bool {
        let new = (self.keys[key as usize].strings == NOBODY) as usize;
        self.gather(new) && (self.wood.is_some() || !is_live())
    }

    /// The strings of a key. If all are taken, the softest key gives its own away.
    fn strings_for(&mut self, key: u8) -> Option<usize> {
        let mine = self.keys[key as usize].strings;
        if mine != NOBODY {
            return Some(mine as usize);
        }
        let free = self.strings.iter().position(|s| s.key == NOBODY);
        let place = free.or_else(|| {
            let level = |k: &usize| self.keys[self.strings[*k].key as usize].level;
            let softest = (0..self.strings.len()).min_by(|a, b| level(a).total_cmp(&level(b)))?;
            self.release(self.strings[softest].key);
            Some(softest)
        })?;
        self.strings[place].key = key;
        self.keys[key as usize].strings = place as u8;
        Some(place)
    }

    /// A key falls silent, and others may have its strings.
    fn release(&mut self, key: u8) {
        let k = &mut self.keys[key as usize];
        k.awake = false;
        k.at = usize::MAX;
        if let Some(s) = self.strings.get_mut(k.strings as usize) {
            s.bank.silence();
            s.key = NOBODY;
        }
        k.strings = NOBODY;
    }

    /// All keys fall silent, but hands and feet stay where they are.
    fn hush(&mut self) {
        (0..128).for_each(|key| self.release(key));
    }

    fn table(&self, which: usize, key: u8) -> f32 {
        self.tables[which][(key as usize).clamp(21, 108) - 21]
    }

    /// Learns what the player has drawn for each key, and tunes the scale.
    fn prepare(&mut self, v: &Values, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut all = true;
            for (table, (name, ..)) in self.tables.iter_mut().zip(PER_KEY) {
                let mut new = [0f32; 88];
                all &= ctx.shared.copy(name, &mut new);
                if all {
                    *table = new;
                }
            }
            if all {
                self.seen = changed;
            }
        }
        let now = [self.which(v)[0], self.which(v)[1], v[P::MODEL2], v[P::SIZE], v[P::STIFF], v[P::STRETCH]];
        if now != self.scale_for {
            self.scale_for = now;
            self.m = model_of(v);
            self.scale = string::stretch(&self.m, now[3], now[4]);
            for c in &mut self.scale {
                *c *= now[5];
            }
        }
    }

    /// Which instrument, and how much of the second is mixed in.
    fn which(&self, v: &Values) -> [f32; 2] {
        [v[P::MODEL], if v.pick(P::SECOND) == BLEND { v[P::BALANCE] } else { -1.0 }]
    }

    fn rests(&self) -> bool {
        self.silence > (self.rate * 1.5) as u32
    }

    fn setting(&self, key: u8, v: &Values) -> Setting {
        Setting {
            size: v[P::SIZE],
            unison: v[P::UNISON] * 4f32.powf(self.table(4, key)),
            decay: v[P::DECAY] * 5f32.powf(self.table(5, key)),
            after: v[P::AFTER],
            stiff: v[P::STIFF],
            strike: v[P::STRIKE] * 2.5f32.powf(self.table(3, key)),
            character: v[P::CHARACTER],
        }
    }

    fn freq(&self, key: u8, ctx: &Ctx) -> f32 {
        ctx.tuning.hz[key as usize] * ((self.scale[key as usize] + self.table(1, key)) / 1200.0).exp2()
    }

    fn strike(&mut self, key: u8, vel: f32, v: &Values, ctx: &Ctx) {
        self.prepare(v, ctx);
        let m = self.m;
        let s = self.setting(key, v);
        let freq = self.freq(key, ctx);
        // Three knobs for the felt: soft, middle and loud, with a smooth way in between.
        let hard = if vel < 0.5 { mix(v[P::SOFT], v[P::MEDIUM], vel * 2.0) } else { mix(v[P::MEDIUM], v[P::LOUD], vel * 2.0 - 1.0) }
            + self.table(2, key)
            - 0.45 * self.corda * v[P::CORDA];
        let speed = 5.2 * db((vel - 1.0) * 30.0);
        let place = (m.strike * s.strike).clamp(0.01, 0.5);
        let Some(place_of) = self.strings_for(key) else { return };
        if self.wood.is_none() && !is_live() {
            // The real one comes in a moment.
            let any = Board { size: 1.0, bright: 0.0, decay: 1.0, body: 1.0, lid: 0.8, view: 0, distance: 0.4, width: 0.8, seed: 0 };
            self.wood = Some(board::build(&any, self.rate, self.probes as f32 / 512.0));
        }
        let set = &mut self.strings[place_of];
        let k = &mut self.keys[key as usize];
        string::partials(key, freq, &m, &s, self.rate, &mut set.partials);
        let volume = db(self.tables[0][(key as usize).clamp(21, 108) - 21])
            * m.level
            * loudness(key)
            * db((vel - 1.0) * v[P::DYNAMICS])
            * (1.0 - 0.32 * self.corda * v[P::CORDA]);
        let where_is = span(key as f32, 21.0, 108.0, -1.0, 1.0);
        let view = [0.75, -0.35, 0.95, -0.55, 0.0, 0.45][v.pick(P::VIEW).min(5)] * v[P::SPREAD];
        let at = (where_is * view + self.tables[7][(key as usize).clamp(21, 108) - 21]).clamp(-1.0, 1.0);
        k.place = pan(at);
        let pluck = m.start == Start::Pluck;
        let rate = self.rate;
        let base = set.partials.first().map_or(200.0, |p| p.freq);
        let mut count = [0; 3];
        for (i, p) in set.partials.iter().enumerate() {
            let kind = if p.side == 0.0 { 0 } else { 1 + (p.side < 0.0) as usize };
            if count[kind] == 0 {
                k.sides[kind] = pan((at + p.side * 0.5 * v[P::SPREAD]).clamp(-1.0, 1.0));
            }
            let slot = KINDS[kind].start * WIDE + count[kind];
            count[kind] += 1;
            set.modes[i] = (slot as u8, ((p.freq / base).log2() / 6.0).clamp(0.0, 1.0));
            set.bank.set(slot, p.freq, p.t60, p.drive);
        }
        for (kind, count) in KINDS.iter().zip(count) {
            set.bank.mute_rest(kind.start * WIDE + count);
        }
        k.used = count.map(|n| n.div_ceil(WIDE));
        k.bend = 0.0;
        if pluck {
            let soft = 1800.0 * 9f32.powf(m.hard.min(4.0).log2() * 0.25 + 0.5 * hard + 0.55 * vel);
            let fundamental = set.partials.first().map_or(freq, |p| p.freq);
            let kick = |p: &Partial| p.drive.abs() * fundamental / p.freq / (1.0 + (p.freq / soft).powi(2));
            let sum: f32 = set.partials.iter().map(|p| kick(p).powi(2) * string::ear(p.freq)).sum();
            let level = 0.9 * volume / sum.sqrt().max(1e-9);
            for i in 0..set.partials.len() {
                set.bank.kick(set.modes[i].0 as usize, kick(&set.partials[i]) * level);
            }
            k.at = usize::MAX;
        } else {
            string::blow(key, freq, &m, speed, 8f32.powf(hard), place, self.rate, &mut self.waves, &mut set.force);
            let scale = volume / string::effect(&set.force, &set.partials, rate).max(1e-9);
            for f in &mut set.force {
                *f *= scale;
            }
            k.at = 0;
        }
        set.bank.undamp();
        k.damped = false;
        k.down = true;
        k.awake = true;
        let long = freq * if key < 40 { 14.6 } else { 11.8 };
        k.clang_tune = [Tune::q(long.min(self.rate * 0.4), 22.0, self.rate), Tune::q((long * 1.52).min(self.rate * 0.4), 18.0, self.rate)];
        k.clang_level = if matches!(m.start, Start::Felt) { v[P::CLANG] * span(key as f32, 34.0, 64.0, 1.0, 0.0) } else { 0.0 };
        let knock = v[P::KNOCK] * m.knock * volume * vel.sqrt() * 0.55;
        self.thump(knock, 110.0 + 2.2 * key as f32, 0.035);
        self.thump(knock * 0.35, 1300.0 + 9.0 * key as f32, 0.012);
        self.silence = 0;
    }

    fn thump(&mut self, level: f32, colour: f32, seconds: f32) {
        if level > 1e-5 {
            let t = &mut self.thumps[self.next_thump];
            *t = (level, corner(colour, self.rate), (-1.0 / (seconds * self.rate)).exp(), t.3, t.4);
            self.next_thump = (self.next_thump + 1) % self.thumps.len();
            self.silence = 0;
        }
    }

    /// Seconds a damper needs for a partial of this key; the bass takes longer.
    fn felt(&self, key: u8, freq: f32, v: &Values) -> f32 {
        let m = &self.m;
        if m.damper == 0.0 {
            return 1e3;
        }
        let own = v[P::DAMPER] * m.damper * 5f32.powf(self.table(6, key));
        let base = 0.16 * 2f32.powf((60.0 - key as f32) / 17.0) * own;
        let full = base / (1.0 + freq / 2600.0);
        // Half way down, the pedal only lets the felt brush the strings.
        let open = span(self.pedal, 0.25, 0.72, 0.0, 1.0);
        if open <= 0.0 { full } else { full * (40.0 / full).powf(open) }
    }

    fn undamped(&self, key: u8) -> bool {
        let k = &self.keys[key as usize];
        k.down || k.kept || self.pedal > 0.72 || (key >= FREE && self.m.damper < 2.0) || self.m.damper == 0.0
    }

    fn settle_dampers(&mut self, v: &Values) {
        for key in 0..128u8 {
            if !self.keys[key as usize].awake {
                continue;
            }
            let place = self.keys[key as usize].strings as usize;
            if self.undamped(key) {
                let k = &mut self.keys[key as usize];
                if k.damped {
                    self.strings[place].bank.undamp();
                    k.damped = false;
                }
            } else {
                let base = self.strings[place].partials.first().map_or(200.0, |p| p.freq);
                let t = [0.0, 0.25, 0.5, 1.0].map(|x: f32| self.felt(key, base * 2f32.powf(x * 6.0), v));
                let k = &mut self.keys[key as usize];
                let s = &mut self.strings[place];
                let mut felt = [t[0]; PARTIALS];
                for (slot, o) in &s.modes[..s.partials.len()] {
                    felt[*slot as usize] = if *o < 0.25 {
                        mix(t[0], t[1], o * 4.0)
                    } else if *o < 0.5 {
                        mix(t[1], t[2], o * 4.0 - 1.0)
                    } else {
                        mix(t[2], t[3], o * 2.0 - 1.0)
                    };
                }
                for (kind, used) in KINDS.iter().zip(k.used) {
                    s.bank.damp(kind.start..kind.start + used, |i| felt[i]);
                }
                k.damped = true;
            }
        }
        self.settle_others();
    }

    /// The other strings ring along if nothing damps them.
    fn settle_others(&mut self) {
        let mut open = false;
        let mut free = [false; 88];
        for (k, f) in free.iter_mut().enumerate() {
            let key = k as u8 + 21;
            *f = self.undamped(key);
            open |= *f;
        }
        self.others_open = open;
        let half = span(self.pedal, 0.25, 0.72, 0.0, 1.0);
        let held = 0.05 * (100f32).powf(half);
        if !self.others_for[0].is_nan() {
            self.others.damp(0..88 * OTHERS / WIDE, |i| if free[other(i).0] { 1e4 } else { held });
        }
    }

    fn tune_others(&mut self, v: &Values, ctx: &Ctx) {
        let now = [
            self.which(v)[0],
            self.which(v)[1],
            v[P::MODEL2],
            v[P::STIFF],
            ctx.tuning.hz[69],
            (v[P::SYMPATHY] * 50.0).round() + 1000.0 * v[P::SPREAD],
        ];
        if now == self.others_for {
            return;
        }
        self.others_for = now;
        let m = self.m;
        // How loud they are lies in the drive, so what already rings has to follow.
        let gain = 0.10 * v[P::SYMPATHY];
        let louder = if self.others_gain > 0.0 { gain / self.others_gain } else { 0.0 };
        self.others_gain = gain;
        for i in 0..88 * OTHERS {
            self.others.scale(i, louder);
        }
        for k in 0..88 {
            let key = k as u8 + 21;
            let f0 = self.freq(key, ctx);
            let b = string::stiffness(key as f32, &m, v[P::SIZE], v[P::STIFF]);
            let side = pan(span(key as f32, 21.0, 108.0, -0.8, 0.8) * v[P::SPREAD]);
            self.others_side[k / HALF][0][k % HALF] = side.0;
            self.others_side[k / HALF][1][k % HALF] = side.1;
            for n in 1..=OTHERS {
                let nf = n as f32;
                let freq = if let Start::Bar(r) = m.start {
                    f0 * r.get(n - 1).copied().unwrap_or(1e6)
                } else {
                    f0 * nf * (1.0 + b * nf * nf).sqrt()
                };
                let t60 = (6.9 / (0.6 * 2f32.powf((key as f32 - 60.0) * 0.087) * m.loss) / nf.sqrt()).min(12.0);
                let drive = 6.9 / (self.rate * t60) * 3.2 * gain / nf.powf(0.35);
                self.others.set(place_of_other(k, n - 1), freq, t60, drive);
            }
        }
    }
}

/// Key and partial of a lane among the strings that nobody struck, both counted from 0.
fn other(i: usize) -> (usize, usize) {
    let (row, i) = (i / (HALF * OTHERS), i % (HALF * OTHERS));
    (row * HALF + i % HALF, i / HALF)
}

/// The other way round.
fn place_of_other(key: usize, partial: usize) -> usize {
    (key / HALF * OTHERS + partial) * HALF + key % HALF
}

/// Level of the strongest blow. High notes need less of it.
fn loudness(key: u8) -> f32 {
    0.20 * db(span(key as f32, 56.0, 108.0, 0.0, -3.0))
}

impl Engine for Piano {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                self.strike(key, vel.clamp(0.005, 1.0), v, ctx);
                self.settle_others();
            }
            Event::Off { key, vel, .. } => {
                let k = &mut self.keys[key as usize];
                if k.down {
                    k.down = false;
                    let ringing = k.awake && k.level > 1e-4;
                    self.thump(v[P::LIFT] * (0.010 + 0.02 * vel), 420.0, 0.022);
                    if ringing {
                        // The felt lands on a moving string.
                        self.thump(v[P::LIFT] * 0.012, 900.0, 0.05);
                    }
                    self.settle_dampers(v);
                }
            }
            Event::Cc { cc: 64, value, .. } => {
                let was = self.pedal;
                self.pedal = value;
                if (was < 0.5) != (value < 0.5) {
                    self.thump(v[P::PEDAL] * if value > 0.5 { 0.05 } else { 0.032 }, 210.0, 0.11);
                    self.thump(v[P::PEDAL] * 0.008, 2500.0, 0.16);
                }
            }
            Event::Cc { cc: 66, value, .. } => {
                let on = value > 0.5;
                if on != self.sostenuto {
                    self.sostenuto = on;
                    for k in &mut self.keys {
                        k.kept = on && k.down;
                    }
                    self.settle_dampers(v);
                }
            }
            Event::Cc { cc: 67, value, .. } => self.corda = value,
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic => {
                self.hush();
                for k in &mut self.keys {
                    k.down = false;
                    k.kept = false;
                }
                self.others.silence();
                self.pedal = 0.0;
                self.sostenuto = false;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        if (self.pedal - self.pedal_was).abs() > 0.004 {
            self.pedal_was = self.pedal;
            self.settle_dampers(v);
        }
        if self.rests() {
            return;
        }
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let mut busy = false;
        for key in 0..128 {
            let k = &mut self.keys[key];
            if !k.awake {
                if k.level != 0.0 {
                    k.level = 0.0;
                    ctx.probe(self.probes + key, 0.0);
                }
                continue;
            }
            busy = true;
            let s = &mut self.strings[k.strings as usize];
            if k.bend != self.bend {
                k.bend = self.bend;
                let ratio = (self.bend / 12.0).exp2();
                for (p, (slot, _)) in s.partials.iter().zip(&s.modes) {
                    s.bank.tune(*slot as usize, p.freq * ratio);
                }
                k.sides = [k.place; 3];
            }
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            let mut force = [0f32; SLICE];
            let mut input = None;
            if k.at < s.force.len() {
                let m = (s.force.len() - k.at).min(n);
                force[..m].copy_from_slice(&s.force[k.at..k.at + m]);
                k.at += n;
                input = Some(&force[..n]);
            }
            for ((kind, used), side) in KINDS.iter().zip(k.used).zip(k.sides) {
                let mut sum = Sum::NOTHING;
                if s.bank.process(kind.start..kind.start + used, input, side.0 + side.1 + 0.01, &mut sum, n) {
                    let sum = sum.total(n);
                    for i in 0..n {
                        a[i] += sum[i] * side.0;
                        b[i] += sum[i] * side.1;
                    }
                }
            }
            let mut level = 0f32;
            if k.clang_level > 0.0 {
                for i in 0..n {
                    // Large swings stretch the string, which rings lengthwise.
                    let x = a[i] + b[i];
                    let y = k.quiet.high(x * x, 0.02) * k.clang_level * 2.4;
                    let z = k.clang[0].tick(y, &k.clang_tune[0]).band + 0.6 * k.clang[1].tick(y, &k.clang_tune[1]).band;
                    a[i] += z * k.place.0;
                    b[i] += z * k.place.1;
                }
                k.clang[0].settle();
                k.clang[1].settle();
            }
            for i in 0..n {
                l[i] += a[i];
                r[i] += b[i];
                level = level.max((a[i] + b[i]).abs());
            }
            k.level = k.level * 0.97 + 0.03 * level;
            ctx.probe(self.probes + key, k.level);
            if s.bank.is_quiet() && input.is_none() {
                k.awake = false;
                k.strings = NOBODY;
                s.key = NOBODY;
            }
        }
        for t in &mut self.thumps {
            if t.0 > 1e-6 {
                busy = true;
                for i in 0..n {
                    let x = t.4.low(t.3.low(self.noise.both() * t.0, t.1), t.1) * 5.0;
                    t.0 *= t.2;
                    l[i] += x * 0.9;
                    r[i] += x * 0.7;
                }
            }
        }
        self.tune_others(v, ctx);
        if v[P::SYMPATHY] > 0.0 && (self.others_open || !self.others.is_quiet()) {
            let mut drive = [0f32; SLICE];
            for i in 0..n {
                drive[i] = l[i] + r[i];
            }
            const ROW: usize = OTHERS * HALF / WIDE;
            for (k, side) in self.others_side.iter().enumerate() {
                let mut sum = Sum::NOTHING;
                self.others.process(k * ROW..(k + 1) * ROW, Some(&drive[..n]), 10.0, &mut sum, n);
                for (i, x) in sum.0[..n].iter().enumerate() {
                    l[i] += x.iter().zip(&side[0]).map(|(x, g)| x * g).sum::<f32>();
                    r[i] += x.iter().zip(&side[1]).map(|(x, g)| x * g).sum::<f32>();
                }
            }
        }
        if v[P::DUPLEX] > 0.0 {
            // The short ends beyond the bridge add a shimmer above the treble.
            let g = v[P::DUPLEX] * 0.10;
            let line = &mut self.bus;
            for i in 0..n {
                let x = l[i];
                let y = r[i];
                let (p, q) = (line[0][i], line[1][i]);
                l[i] += g * (p - x * 0.3);
                r[i] += g * (q - y * 0.3);
                line[0][i] = y - 0.55 * p;
                line[1][i] = x - 0.55 * q;
            }
        }
        let (mut a, mut b) = ([0f64; SLICE], [0f64; SLICE]);
        for i in 0..n {
            a[i] = l[i] as f64;
            b[i] = r[i] as f64;
        }
        if let Some(wood) = &mut self.wood {
            wood.process(&mut a[..n], &mut b[..n]);
        }
        let spread = if v.pick(P::VIEW) == 4 { 0.0 } else { 1.0 };
        for i in 0..n {
            let (x, y) = (a[i] as f32, b[i] as f32);
            let mid = 0.5 * (x + y);
            l[i] = mix(mid, x, spread);
            r[i] = mix(mid, y, spread);
        }
        self.silence = if busy { 0 } else { self.silence.saturating_add(n as u32) };
        io.l.copy_from_slice(&l[..n]);
        io.r.copy_from_slice(&r[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_core::harness::Rig;

    /// The second instrument plays an octave higher here, which shows who has played a note.
    fn is_second(mode: usize, key: u8, vel: f32) -> bool {
        let rig = Rig::new(&SPEC, 48_000.0)
            .with(P::SECOND, mode as f32)
            .with(P::MODEL2, 0.0)
            .with(P::OCTAVE2, 1.0)
            .with(P::POINT, 60.0)
            .with(P::FROM, 0.7)
            .with(P::ROOM, 0.0);
        let mut rig = rig.with(P::STRETCH, 0.0);
        let s = rig.note(key, vel, 1.0, 1.0).cut(0.1, 0.9);
        let f = wright_dsp::hz(key as f32);
        // The octave has nothing at the pitch and at three times the pitch of the key itself.
        s.tone(f).max(s.tone(3.0 * f)) < s.tone(2.0 * f) - 20.0
    }

    #[test]
    fn the_second_instrument_plays_its_notes() {
        assert!(!is_second(0, 50, 0.6), "it is off");
        assert!(is_second(SPLIT, 50, 0.6) && !is_second(SPLIT, 65, 0.6), "split");
        assert!(is_second(LOUDER, 50, 0.9) && !is_second(LOUDER, 50, 0.5), "loud notes");
    }
}

//! The kits of Drumwright.

use super::P::{self, *};
use super::pieces::*;
use super::{ABOVE, BELL, CHANNELS, FAR, OWN, PIECES, S, T, THICK, WASH, channel, grooves, piece};
use wright_core::Preset;

/// Collects the settings of a kit.
struct Kit(Vec<(usize, f32)>);

/// Heads, shells, alloys, sticks and rooms by name, so that the list below can be read.
const CLEAR: f32 = 0.0;
const COATED: f32 = 1.0;
const CLEAR2: f32 = 2.0;
const COATED2: f32 = 3.0;
const DOT: f32 = 4.0;
const OIL: f32 = 5.0;
const CALF: f32 = 6.0;
const MAPLE: f32 = 0.0;
const BIRCH: f32 = 1.0;
const MAHOGANY: f32 = 2.0;
const OAK: f32 = 3.0;
const STEEL: f32 = 4.0;
const BRASS: f32 = 5.0;
const ACRYLIC: f32 = 6.0;
const BRIGHT: f32 = 0.0;
const OLD: f32 = 1.0;
const DARK: f32 = 2.0;
const DRY: f32 = 3.0;
const TRASH: f32 = 4.0;
const HEAVY: f32 = 5.0;
const RODS: f32 = 3.0;
const BRUSH: f32 = 4.0;
const SOFT: f32 = 5.0;
const HARD: f32 = 6.0;

impl Kit {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    fn on(mut self, p: usize, all: &[(T, f32)]) -> Self {
        self.0.extend(all.iter().map(|(t, x)| (piece(p, *t), *x)));
        self
    }
    fn toms(mut self, all: &[(T, f32)]) -> Self {
        for p in TOM..TOM + 4 {
            self = self.on(p, all);
        }
        self
    }
    fn drums(self, all: &[(T, f32)]) -> Self {
        self.on(KICK, all).on(SNARE, all).toms(all)
    }
    fn metal(mut self, all: &[(T, f32)]) -> Self {
        for p in HAT..=SPLASH {
            self = self.on(p, all);
        }
        self
    }
    fn mix(mut self, c: usize, all: &[(S, f32)]) -> Self {
        self.0.extend(all.iter().map(|(s, x)| (channel(c, *s), *x)));
        self
    }
    fn close(mut self, all: &[(S, f32)]) -> Self {
        for c in 0..10 {
            self = self.mix(c, all);
        }
        self
    }
    /// The groove that waits in this kit.
    fn plays(self, name: &str) -> Self {
        let k = grooves::NAMES.iter().position(|n| *n == name).unwrap_or(0);
        self.set(&[(GROOVE, k as f32)])
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let all = self.set(&[(KIT_LEVEL, level)]);
        Preset::new(bank, name).with(&all.0)
    }
}

pub fn all() -> Vec<Preset> {
    use S as M;
    let k = Kit::new;
    let rock = || {
        Kit::new()
            .drums(&[(T::KIND, CLEAR2)])
            .on(SNARE, &[(T::KIND, COATED), (T::HARD, 0.65), (T::DEPTH, 1.2)])
            .on(KICK, &[(T::HARD, 0.7), (T::RING, 0.4)])
            .set(&[(BEATER, 1.0), (ROOM_KIND, 2.0), (PRESS, 0.35), (BLEED, 0.3)])
            .mix(0, &[(M::COMP, 0.35), (M::HIGH, 4.0), (M::MID, -5.0), (M::MID_AT, 380.0)])
            .mix(1, &[(M::COMP, 0.35), (M::HIGH, 3.0), (M::SNAP, 0.25)])
            .mix(FAR, &[(M::LEVEL, -5.0), (M::COMP, 0.5)])
    };
    let jazz = || {
        Kit::new()
            .drums(&[(T::KIND, COATED), (T::RING, 0.68)])
            .on(KICK, &[(T::SIZE, 0.82), (T::TUNE, 3.0), (T::HARD, 0.25), (T::RING, 0.68), (T::BEND, 0.25)])
            .on(SNARE, &[(T::RING, 0.6), (T::TUNE, 2.0)])
            .toms(&[(T::TUNE, 3.0), (T::SIZE, 0.95)])
            .metal(&[(T::KIND, OLD), (THICK, 0.8), (T::RING, 0.55)])
            .set(&[
                (BEATER, 0.0),
                (HEEL, 0.1),
                (ROOM_KIND, 1.0),
                (PRESS, 0.05),
                (HEAT, 0.12),
                (BLEED, 0.6),
                (TENSION, 0.35),
                (DYNAMICS, 36.0),
            ])
            .mix(ABOVE, &[(M::LEVEL, 2.0)])
            .mix(0, &[(M::LEVEL, -4.0)])
            .mix(1, &[(M::LEVEL, -4.0)])
    };
    let dead = || {
        Kit::new()
            .drums(&[(T::RING, 0.18), (T::KIND, OIL)])
            .on(KICK, &[(T::RING, 0.14)])
            .metal(&[(T::RING, 0.4), (T::KIND, DRY)])
            .set(&[(ROOM_KIND, 0.0), (HEAT, 0.45), (PRESS, 0.65), (BLEED, 0.45), (TENSION, 0.6), (HEEL, 0.7)])
            .mix(FAR, &[(M::LEVEL, -18.0)])
            .close(&[(M::HIGH, -2.0), (M::SNAP, -0.35)])
    };
    let studio = "Studio";
    let r = "Rock and metal";
    let j = "Jazz and brushes";
    let v = "Vintage";
    let f = "Funk and soul";
    let p = "Pop and electronic";
    let far = "Rooms";
    let odd = "Strange kits";
    let mut out = vec![
        k().plays("Clean pop").named(studio, "Studio kit", 3.0),
        k().drums(&[(T::SHELL, BIRCH)])
            .toms(&[(T::RING, 0.4)])
            .set(&[(PRESS, 0.3)])
            .mix(0, &[(M::SNAP, 0.3), (M::MID, -4.0), (M::HIGH, 3.0)])
            .mix(1, &[(M::SNAP, 0.3), (M::HIGH, 2.0)])
            .plays("Radio")
            .named(studio, "Tight birch", 4.7),
        k().drums(&[(T::SHELL, MAPLE), (T::RING, 0.62)])
            .on(KICK, &[(T::RING, 0.55), (T::HARD, 0.4)])
            .set(&[(ROOM_KIND, 2.0), (BUZZ, 0.45)])
            .mix(FAR, &[(M::LEVEL, -6.0)])
            .plays("Straight rock")
            .named(studio, "Open maple", 1.2),
        k().drums(&[(T::SHELL, MAHOGANY), (T::KIND, COATED)])
            .on(KICK, &[(T::KIND, COATED2)])
            .metal(&[(T::KIND, OLD)])
            .set(&[(HEAT, 0.25)])
            .plays("Memphis")
            .named(studio, "Warm mahogany", 3.2),
        k().drums(&[(T::SHELL, OAK)])
            .on(KICK, &[(T::SIZE, 1.1), (T::HARD, 0.6)])
            .on(SNARE, &[(T::DEPTH, 1.3)])
            .set(&[(PRESS, 0.3)])
            .plays("Driving eighths")
            .named(studio, "Oak, loud", 3.7),
        k().on(SNARE, &[(T::SHELL, STEEL), (T::DEPTH, 1.2), (T::TUNE, 1.5), (T::HARD, 0.65)]).plays("Linear drive").named(
            studio,
            "Steel snare",
            3.0,
        ),
        k().on(SNARE, &[(T::SHELL, BRASS), (T::DEPTH, 0.8), (T::TUNE, 4.0), (T::RING, 0.6)])
            .set(&[(TENSION, 0.65)])
            .plays("Sixteenth hats")
            .named(studio, "Brass piccolo", 2.4),
        rock().plays("Straight rock").named(r, "Rock", 4.6),
        rock()
            .on(KICK, &[(T::SIZE, 1.18), (T::RING, 0.55)])
            .toms(&[(T::SIZE, 1.12), (T::RING, 0.6)])
            .set(&[(ROOM_KIND, 5.0), (ROOM_SIZE, 1.1), (PRESS, 0.4)])
            .mix(FAR, &[(M::LEVEL, -2.0)])
            .plays("Stadium")
            .named(r, "Stadium", 2.9),
        rock()
            .drums(&[(T::SHELL, ACRYLIC)])
            .toms(&[(T::BEND, 0.4)])
            .set(&[(ROOM_KIND, 7.0), (ROOM_SIZE, 1.3), (HEEL, 0.1)])
            .mix(FAR, &[(M::LEVEL, 0.0), (M::COMP, 0.75)])
            .plays("Slow and heavy")
            .named(r, "Stairwell giant", 3.9),
        rock()
            .on(KICK, &[(T::HARD, 1.0), (T::RING, 0.18), (T::TUNE, -1.0)])
            .on(SNARE, &[(T::SHELL, STEEL), (T::TUNE, 1.0)])
            .toms(&[(T::RING, 0.35), (T::HARD, 0.8)])
            .metal(&[(T::KIND, BRIGHT)])
            .set(&[(BEATER, 2.0), (HEEL, 0.75), (PRESS, 0.5), (ROOM_KIND, 1.0), (DYNAMICS, 18.0)])
            .mix(0, &[(M::HIGH, 9.0), (M::MID, -8.0), (M::SNAP, 0.5)])
            .plays("Double bass")
            .named(r, "Metal", 5.3),
        rock()
            .on(KICK, &[(T::HARD, 0.9), (T::RING, 0.1)])
            .drums(&[(T::TUNE, -3.0)])
            .on(CHINA, &[(T::LEVEL, 3.0), (WASH, 0.8)])
            .set(&[(BEATER, 1.0), (HEEL, 0.6), (PRESS, 0.55), (HEAT, 0.35)])
            .plays("Breakdown")
            .named(r, "Low and brutal", 5.5),
        rock()
            .set(&[(ROOM_KIND, 3.0), (PRESS, 0.55), (HEAT, 0.55), (HUMAN, 0.65)])
            .mix(FAR, &[(M::LEVEL, 0.0), (M::DRIVE, 0.4)])
            .metal(&[(T::KIND, TRASH)])
            .plays("Garage")
            .named(r, "Garage", 4.5),
        rock().on(SNARE, &[(T::TUNE, 4.0), (T::RING, 0.35)]).set(&[(PRESS, 0.45), (ROOM_KIND, 4.0)]).plays("Fast punk").named(
            r,
            "Punk cellar",
            4.8,
        ),
        rock()
            .set(&[(GATE, 0.75), (ROOM_KIND, 7.0), (ROOM_SIZE, 1.4)])
            .mix(FAR, &[(M::LEVEL, 4.0), (M::COMP, 0.8)])
            .on(SNARE, &[(T::DEPTH, 1.6), (T::TUNE, -2.0)])
            .plays("Halftime pop")
            .named(r, "Gated giant", 4.2),
        jazz().plays("Swing").named(j, "Small jazz kit", 0.0),
        jazz().set(&[(RIGHT, BRUSH), (LEFT, BRUSH)]).plays("Brushes, slow").named(j, "Brushes", 4.1),
        jazz()
            .set(&[(RIGHT, BRUSH), (LEFT, BRUSH), (ROOM_KIND, 5.0), (ROOM_FAR, 0.6)])
            .on(SNARE, &[(T::KIND, CALF)])
            .mix(FAR, &[(M::LEVEL, -4.0)])
            .plays("Waltz")
            .named(j, "Brushes in a hall", 4.1),
        jazz().drums(&[(T::KIND, CALF)]).set(&[(ROOM_KIND, 4.0), (HEAT, 0.3)]).plays("Swing with comping").named(j, "Cellar trio", 1.8),
        jazz().set(&[(RIGHT, RODS), (LEFT, RODS)]).plays("Bossa nova").named(j, "Rods", 0.0),
        jazz().drums(&[(T::TUNE, 6.0)]).on(RIDE, &[(T::KIND, DARK), (T::SIZE, 1.1), (T::RING, 0.65)]).plays("Bebop").named(
            j,
            "High and quick",
            0.4,
        ),
        jazz()
            .drums(&[(T::KIND, COATED), (T::SIZE, 1.15), (T::TUNE, -2.0)])
            .on(KICK, &[(T::SIZE, 1.15), (T::TUNE, -1.0)])
            .set(&[(ROOM_KIND, 5.0)])
            .plays("Swing")
            .named(j, "Big band", -2.5),
        dead().plays("Behind the beat").named(v, "Seventies, dead", 12.1),
        dead()
            .set(&[(ROOM_KIND, 1.0), (HEAT, 0.6)])
            .mix(FAR, &[(M::LEVEL, -10.0)])
            .drums(&[(T::KIND, COATED2), (T::RING, 0.25)])
            .plays("Memphis")
            .named(v, "Tea towels", 9.6),
        k().drums(&[(T::KIND, CALF), (T::SHELL, MAHOGANY)])
            .metal(&[(T::KIND, OLD), (THICK, 0.7)])
            .set(&[(HEAT, 0.5), (ROOM_KIND, 1.0), (SPREAD, 0.25), (BLEED, 0.8)])
            .close(&[(M::LEVEL, -8.0)])
            .mix(ABOVE, &[(M::LEVEL, 4.0), (M::HIGH, -4.0)])
            .plays("Surf")
            .named(v, "One microphone, 1961", 4.3),
        k().drums(&[(T::SHELL, MAPLE), (T::KIND, COATED), (T::RING, 0.4)])
            .metal(&[(T::KIND, OLD)])
            .set(&[(HEAT, 0.4), (PRESS, 0.4), (ROOM_KIND, 2.0)])
            .mix(FAR, &[(M::COMP, 0.6), (M::LEVEL, -3.0)])
            .plays("Four snares")
            .named(v, "Beat group", 5.3),
        k().drums(&[(T::SHELL, ACRYLIC), (T::KIND, DOT), (T::RING, 0.6), (T::BEND, 0.5)])
            .set(&[(PRESS, 0.35)])
            .plays("Off-beat cowbell")
            .named(v, "See-through seventies", 3.5),
        dead().on(SNARE, &[(T::TUNE, -5.0), (T::DEPTH, 1.6)]).set(&[(WIRES, 1.4), (TENSION, 0.25)]).plays("Late night").named(
            v,
            "Fat and low",
            12.1,
        ),
        k().on(SNARE, &[(T::TUNE, 4.0), (T::RING, 0.35), (T::HARD, 0.7)])
            .on(KICK, &[(T::RING, 0.22), (T::HARD, 0.55)])
            .metal(&[(T::RING, 0.4)])
            .set(&[(PRESS, 0.4), (HEAT, 0.3), (ROOM_KIND, 1.0)])
            .plays("Sixteenth funk")
            .named(f, "Sixteenth funk", 4.0),
        k().on(SNARE, &[(T::TUNE, 6.0), (T::RING, 0.55)])
            .on(KICK, &[(T::SIZE, 0.85), (T::TUNE, 2.0)])
            .set(&[(TENSION, 0.7), (PRESS, 0.35)])
            .plays("Broken ghost")
            .named(f, "Cracking snare", 4.2),
        dead().on(SNARE, &[(T::KIND, COATED2), (T::RING, 0.25)]).plays("On the one").named(f, "Dry funk", 11.6),
        k().drums(&[(T::KIND, CALF), (T::RING, 0.6)])
            .on(KICK, &[(T::SIZE, 1.1), (T::RING, 0.62), (T::TUNE, 1.0)])
            .set(&[(ROOM_KIND, 2.0), (WIRES, 1.3), (TENSION, 0.3)])
            .plays("Second line")
            .named(f, "Street parade", 4.0),
        k().metal(&[(T::KIND, DARK)])
            .set(&[(HEAT, 0.6), (PRESS, 0.6), (ROOM_KIND, 1.0)])
            .drums(&[(T::RING, 0.3)])
            .close(&[(M::DRIVE, 0.3)])
            .plays("Boom bap")
            .named(f, "Off an old record", 6.5),
        k().on(KICK, &[(T::BEND, 0.75), (T::TUNE, -2.0), (T::RING, 0.45)])
            .on(SNARE, &[(T::RING, 0.25)])
            .set(&[(PRESS, 0.5), (HEAT, 0.25), (ROOM_KIND, 0.0), (DYNAMICS, 18.0)])
            .mix(0, &[(M::LOW, 5.0), (M::COMP, 0.5)])
            .mix(1, &[(M::HIGH, 5.0), (M::COMP, 0.5), (M::SEND, 0.15)])
            .plays("Halftime pop")
            .named(p, "Modern pop", 3.4),
        k().drums(&[(T::RING, 0.2)])
            .on(KICK, &[(T::BEND, 0.6)])
            .set(&[(PRESS, 0.6), (DYNAMICS, 12.0), (HUMAN, 0.1), (ROOM_KIND, 0.0)])
            .close(&[(M::COMP, 0.5)])
            .plays("Four on the floor")
            .named(p, "Dance floor", 5.6),
        k().on(SNARE, &[(T::TUNE, 5.0), (T::RING, 0.2)])
            .on(KICK, &[(T::TUNE, -2.0), (T::BEND, 0.65)])
            .metal(&[(T::RING, 0.25)])
            .set(&[(PRESS, 0.6), (HEAT, 0.4)])
            .plays("Drum and bass")
            .named(p, "Chopped break", 4.2),
        k().set(&[(GATE, 0.6), (ROOM_KIND, 6.0)])
            .mix(FAR, &[(M::LEVEL, 2.0)])
            .close(&[(M::SEND, 0.25)])
            .toms(&[(T::BEND, 0.7), (T::RING, 0.6)])
            .plays("New wave")
            .named(p, "Neon and plates", 1.1),
        k().set(&[(ROOM_KIND, 1.0), (HEAT, 0.7)])
            .drums(&[(T::KIND, COATED2), (T::RING, 0.3), (T::TUNE, -2.0)])
            .close(&[(M::HIGH, -7.0)])
            .mix(ABOVE, &[(M::HIGH, -9.0)])
            .plays("Off the grid")
            .named(p, "Sleepy tape", 8.1),
        k().set(&[(ROOM_KIND, 5.0), (ROOM_FAR, 0.8)])
            .close(&[(M::LEVEL, -9.0)])
            .mix(ABOVE, &[(M::LEVEL, 0.0)])
            .mix(FAR, &[(M::LEVEL, 2.0)])
            .plays("Stadium")
            .named(far, "From the last row", 2.3),
        k().set(&[(ROOM_KIND, 6.0), (ROOM_FAR, 0.6)])
            .toms(&[(T::RING, 0.7)])
            .mix(FAR, &[(M::LEVEL, -2.0)])
            .plays("Toms all the way")
            .named(far, "In the church", 0.5),
        k().set(&[(ROOM_KIND, 0.0)]).mix(FAR, &[(M::LEVEL, -14.0)]).drums(&[(T::RING, 0.4)]).plays("Side stick ballad").named(
            far,
            "Drum booth",
            4.7,
        ),
        k().set(&[(ROOM_KIND, 2.0), (PRESS, 0.3)])
            .close(&[(M::MUTE, 1.0)])
            .mix(FAR, &[(M::COMP, 0.95), (M::LEVEL, 3.0), (M::DRIVE, 0.35)])
            .plays("Garage")
            .named(far, "Only the room, crushed", 4.3),
        k().set(&[(RIGHT, SOFT), (LEFT, SOFT), (ROOM_KIND, 5.0)])
            .toms(&[(T::RING, 0.8), (T::SIZE, 1.2)])
            .metal(&[(WASH, 0.75)])
            .mix(FAR, &[(M::LEVEL, -3.0)])
            .plays("Toms all the way")
            .named(odd, "Mallets and thunder", 1.3),
        k().drums(&[(T::SIZE, 1.6), (T::RING, 0.85)]).set(&[(RIGHT, HARD), (LEFT, HARD), (ROOM_KIND, 6.0)]).plays("Slow and heavy").named(
            odd,
            "Drums for giants",
            -2.3,
        ),
        k().drums(&[(T::SIZE, 0.6), (T::RING, 0.4), (T::TUNE, 3.0)])
            .metal(&[(T::SIZE, 0.6)])
            .set(&[(ROOM_KIND, 0.0)])
            .plays("Cha-cha")
            .named(odd, "Toy kit", 5.7),
        k().drums(&[(T::SHELL, STEEL), (T::KIND, CLEAR), (T::RING, 0.95), (T::HARD, 0.9)])
            .metal(&[(T::KIND, TRASH), (WASH, 0.85)])
            .set(&[(ROOM_KIND, 3.0), (WIRES, 0.0), (BUZZ, 1.0)])
            .plays("Songo")
            .named(odd, "Oil barrels", -1.8),
        k().drums(&[(T::BEND, 1.0), (T::RING, 0.75), (T::KIND, CLEAR)])
            .metal(&[(T::RING, 0.9), (T::TUNE, -9.0)])
            .set(&[(ROOM_KIND, 7.0)])
            .close(&[(M::SEND, 0.5)])
            .plays("Steppers")
            .named(odd, "Rubber skins", 0.4),
        k().metal(&[(THICK, 2.0), (T::KIND, HEAVY), (T::TUNE, 5.0), (T::RING, 0.8)])
            .set(&[(ROOM_KIND, 5.0), (WIRES, 0.4), (TENSION, 1.0)])
            .drums(&[(T::TUNE, 9.0), (T::RING, 0.8)])
            .plays("Afrobeat")
            .named(odd, "Bells and small skins", 1.1),
    ];
    out.extend(more());
    together(out)
}

/// Keeps the list honest: every preset only touches what exists.
const _: () = assert!(channel(CHANNELS - 1, S::SEND) == OWN + PIECES * 10 + CHANNELS * 14 - 1);

/// Writes a groove of two bars into the kit. Rows by their names, digits are how hard a note is played, 9 is
/// hardest. A line of one bar is played twice.
fn written(p: Preset, rows: &[(&str, &str)]) -> Preset {
    let mut table = vec![0.0; grooves::ROWS.len() * grooves::STEPS];
    for (name, text) in rows {
        let line = grooves::ROWS.iter().position(|r| r.1 == *name).expect("a row of the groove");
        for (s, c) in text.bytes().cycle().take(grooves::STEPS).enumerate() {
            table[line * grooves::STEPS + s] = if c.is_ascii_digit() { (c - b'0') as f32 / 9.0 } else { 0.0 };
        }
    }
    p.with(&[(GROOVE as usize, grooves::OWN as f32)]).array("groove", table)
}

/// The kits of the second round.
fn more() -> Vec<Preset> {
    use S as M;
    let k = Kit::new;
    // Close, short and pressed, as drums sound in a beat of today.
    let beat = || {
        Kit::new()
            .drums(&[(T::RING, 0.22), (T::KIND, COATED2)])
            .on(KICK, &[(T::BEND, 0.7), (T::HARD, 0.65), (T::TUNE, -2.0)])
            .on(SNARE, &[(T::HARD, 0.75), (T::TUNE, 3.0)])
            .metal(&[(T::RING, 0.3), (T::SIZE, 0.85)])
            .set(&[(ROOM_KIND, 0.0), (PRESS, 0.6), (HEAT, 0.3), (DYNAMICS, 20.0), (HUMAN, 0.15), (LOOSE, 0.1), (BLEED, 0.15)])
            .mix(0, &[(M::LOW, 6.0), (M::COMP, 0.6), (M::MID, -4.0)])
            .mix(1, &[(M::COMP, 0.55), (M::HIGH, 4.0), (M::SNAP, 0.4)])
            .mix(FAR, &[(M::LEVEL, -14.0)])
    };
    // Skins tuned up and played by a band outdoors.
    let street = || {
        Kit::new()
            .drums(&[(T::KIND, COATED), (T::RING, 0.5)])
            .on(KICK, &[(T::SIZE, 1.05), (T::RING, 0.5), (T::HARD, 0.45)])
            .on(SNARE, &[(T::TUNE, 5.0), (T::HARD, 0.65)])
            .toms(&[(T::TUNE, 4.0)])
            .set(&[(ROOM_KIND, 2.0), (PRESS, 0.3), (HUMAN, 0.5), (LOOSE, 0.35)])
            .mix(FAR, &[(M::LEVEL, -6.0)])
    };
    let mut out = Vec::new();

    let b = "Studio";
    out.extend([
        k().drums(&[(T::KIND, COATED2), (T::RING, 0.24)])
            .metal(&[(T::KIND, DRY), (T::RING, 0.3)])
            .set(&[(ROOM_KIND, 0.0), (BLEED, 0.05), (SPREAD, 0.5)])
            .mix(ABOVE, &[(M::LEVEL, -9.0)])
            .mix(FAR, &[(M::LEVEL, -30.0)])
            .plays("Linear funk")
            .named(b, "Close and dry", 10.2),
        k().drums(&[(T::SHELL, ACRYLIC), (T::TUNE, 2.0), (T::RING, 0.55), (T::HARD, 0.7)])
            .metal(&[(T::KIND, BRIGHT), (THICK, 1.4)])
            .set(&[(RIGHT, 1.0), (LEFT, 1.0), (BEATER, 2.0)])
            .close(&[(M::HIGH, 5.0)])
            .plays("Linear drive")
            .named(b, "Bright acrylic", 0.9),
        k().drums(&[(T::SHELL, MAPLE), (T::SIZE, 1.15), (T::RING, 0.5), (T::KIND, COATED2)])
            .metal(&[(T::KIND, DARK), (T::SIZE, 1.15)])
            .set(&[(KIT_TUNE, -4.0), (BEATER, 3.0), (ROOM_KIND, 2.0)])
            .mix(1, &[(M::LOW, 4.0)])
            .plays("Side stick ballad")
            .named(b, "Fat and low maple", 4.6),
        k().set(&[(SPREAD, 1.0), (SEEN_FROM, 1.0), (HEIGHT, 1.8), (BLEED, 0.9), (ROOM_KIND, 2.0)])
            .close(&[(M::LEVEL, -7.0)])
            .mix(ABOVE, &[(M::LEVEL, 3.0), (M::COMP, 0.4)])
            .plays("Clean pop")
            .named(b, "Seen from the front", 4.9),
    ]);

    let b = "Rock and metal";
    out.extend([
        k().drums(&[(T::KIND, CLEAR2), (T::RING, 0.6)])
            .on(SNARE, &[(T::DEPTH, 1.7), (T::TUNE, -3.0)])
            .set(&[(ROOM_KIND, 5.0), (PLATE, 3.2), (PRESS, 0.3)])
            .mix(1, &[(M::SEND, 0.7)])
            .toms(&[(T::SIZE, 1.15)])
            .mix(FAR, &[(M::LEVEL, -4.0)])
            .plays("Halftime pop")
            .named(b, "Arena ballad", 3.2),
        k().drums(&[(T::KIND, CLEAR), (T::RING, 0.3), (T::HARD, 0.85)])
            .on(KICK, &[(T::TUNE, 1.0)])
            .on(SNARE, &[(T::TUNE, 3.0), (T::SHELL, STEEL), (T::RING, 0.45)])
            .metal(&[(THICK, 1.3), (T::KIND, BRIGHT)])
            .set(&[(BEATER, 1.0), (PRESS, 0.45), (ROOM_KIND, 2.0), (RIGHT, 2.0), (LEFT, 2.0)])
            .mix(0, &[(M::HIGH, 6.0), (M::MID, -6.0)])
            .plays("Thrash")
            .named(b, "Thrash", 2.6),
        k().drums(&[(T::KIND, CLEAR2), (T::RING, 0.12), (T::HARD, 1.0)])
            .on(KICK, &[(T::SIZE, 0.9)])
            .on(SNARE, &[(T::TUNE, 7.0), (T::DEPTH, 0.6)])
            .metal(&[(T::SIZE, 0.75), (T::RING, 0.35), (T::KIND, TRASH)])
            .set(&[(BEATER, 2.0), (HEEL, 0.9), (DYNAMICS, 8.0), (HUMAN, 0.1), (PRESS, 0.7), (ROOM_KIND, 0.0)])
            .mix(0, &[(M::HIGH, 12.0), (M::LOW, -4.0), (M::SNAP, 0.8)])
            .plays("Blast")
            .named(b, "Blast room", 2.6),
        k().drums(&[(T::TUNE, -5.0), (T::RING, 0.55), (T::KIND, COATED)])
            .on(KICK, &[(T::SIZE, 1.3), (T::RING, 0.6)])
            .metal(&[(T::KIND, OLD), (T::SIZE, 1.2), (WASH, 0.8)])
            .set(&[(HEAT, 0.8), (PRESS, 0.5), (ROOM_KIND, 3.0), (LEAN, 14.0), (OPEN, 1.0)])
            .close(&[(M::DRIVE, 0.35)])
            .plays("Slow and heavy")
            .named(b, "Desert and fuzz", 3.3),
        k().drums(&[(T::KIND, COATED), (T::RING, 0.45), (T::HARD, 0.75)])
            .on(SNARE, &[(T::SHELL, BRASS), (T::DEPTH, 1.4)])
            .set(&[(ROOM_KIND, 4.0), (ROOM_SIZE, 1.4), (HEAT, 0.4), (HUMAN, 0.6)])
            .mix(FAR, &[(M::LEVEL, 1.0), (M::COMP, 0.7)])
            .mix(1, &[(M::MID, 5.0), (M::MID_AT, 900.0)])
            .plays("Straight rock")
            .named(b, "Basement with a crowd", 3.3),
        k().drums(&[(T::KIND, CALF), (T::RING, 0.4)])
            .on(KICK, &[(T::SIZE, 1.35), (T::HARD, 0.2), (T::RING, 0.7)])
            .on(TAMBOURINE, &[(T::LEVEL, 5.0)])
            .set(&[(BEATER, 3.0), (RIGHT, RODS), (LEFT, RODS), (ROOM_KIND, 2.0), (HUMAN, 0.7)])
            .plays("Train beat")
            .named(b, "Stomp and tambourine", 3.4),
    ]);

    let b = "Jazz and brushes";
    out.extend([
        k().drums(&[(T::KIND, COATED), (T::RING, 0.45), (T::TUNE, 4.0)])
            .metal(&[(T::KIND, OLD), (T::SIZE, 0.85), (THICK, 0.7)])
            .set(&[(RIGHT, BRUSH), (LEFT, BRUSH), (ROOM_KIND, 0.0), (BEATER, 3.0), (TENSION, 0.6)])
            .mix(1, &[(M::HIGH, 4.0), (M::LEVEL, 3.0)])
            .plays("Train")
            .named(b, "Brushes on the train", 5.5),
        k().drums(&[(T::KIND, COATED), (T::RING, 0.8), (T::SIZE, 1.1)])
            .metal(&[(T::KIND, DARK), (WASH, 0.9), (T::HARD, 0.1), (T::RING, 0.8)])
            .set(&[(RIGHT, SOFT), (LEFT, SOFT), (BEATER, 3.0), (WIRES, 0.3), (ROOM_KIND, 5.0)])
            .mix(ABOVE, &[(M::LEVEL, 3.0)])
            .plays("Slow six")
            .named(b, "Mallets for a ballad", 0.3),
        k().drums(&[(T::KIND, COATED), (T::RING, 0.72), (T::TUNE, 1.0)])
            .on(KICK, &[(T::SIZE, 0.9), (T::RING, 0.8), (T::HARD, 0.15)])
            .metal(&[(T::KIND, DARK), (THICK, 0.6), (T::RING, 0.7), (WASH, 0.7)])
            .set(&[(ROOM_KIND, 1.0), (HEAT, 0.3), (BLEED, 0.8), (BUZZ, 0.7), (DYNAMICS, 42.0)])
            .mix(ABOVE, &[(M::LEVEL, 3.0), (M::HIGH, -4.0)])
            .mix(1, &[(M::LEVEL, -5.0)])
            .plays("Swing with comping")
            .named(b, "Dark quintet", 3.6),
        k().drums(&[(T::KIND, CALF), (T::RING, 0.55), (T::TUNE, -1.0)])
            .on(RIDE, &[(BELL, 0.9), (T::KIND, HEAVY)])
            .set(&[(RIGHT, 1.0), (ROOM_KIND, 4.0), (HEAT, 0.45), (PRESS, 0.3), (BEATER, 0.0)])
            .plays("Slow twelve-eight")
            .named(b, "Blues bar", 4.8),
        k().drums(&[(T::KIND, COATED2), (T::RING, 0.4), (T::SIZE, 0.85), (T::TUNE, 5.0)])
            .metal(&[(T::KIND, DRY), (T::SIZE, 0.8)])
            .set(&[(RIGHT, RODS), (LEFT, BRUSH), (ROOM_KIND, 1.0), (WIRES, 0.6), (SPREAD, 0.4)])
            .mix(1, &[(M::CUT, 220.0)])
            .plays("Baion")
            .named(b, "Suitcase kit", 6.1),
    ]);

    let b = "Vintage";
    out.extend([
        k().drums(&[(T::KIND, CALF), (T::RING, 0.35), (T::TUNE, -1.0)])
            .on(KICK, &[(T::SIZE, 1.25), (T::RING, 0.5), (T::HARD, 0.1)])
            .metal(&[(T::KIND, OLD), (T::SIZE, 0.8), (T::RING, 0.4)])
            .set(&[(SPREAD, 0.0), (HEAT, 0.65), (BLEED, 1.0), (ROOM_KIND, 1.0), (BEATER, 3.0)])
            .close(&[(M::LEVEL, -14.0)])
            .mix(ABOVE, &[(M::LEVEL, 5.0), (M::HIGH, -9.0), (M::CUT, 70.0)])
            .plays("Shuffle")
            .named(b, "Ribbon microphone, 1955", 8.7),
        k().drums(&[(T::KIND, COATED2), (T::RING, 0.3)])
            .on(SNARE, &[(T::TUNE, 2.0), (T::HARD, 0.7)])
            .on(TAMBOURINE, &[(T::LEVEL, 6.0), (T::HARD, 0.8)])
            .set(&[(SPREAD, 0.1), (HEAT, 0.7), (PRESS, 0.7), (ROOM_KIND, 2.0)])
            .mix(FAR, &[(M::COMP, 0.7), (M::LEVEL, -2.0), (M::CUT, 200.0)])
            .plays("Tambourine sway")
            .named(b, "Hit factory", 7.6),
        k().drums(&[(T::KIND, OIL), (T::RING, 0.1)])
            .on(SNARE, &[(T::TUNE, 1.0), (T::DEPTH, 1.4)])
            .metal(&[(T::RING, 0.45), (T::KIND, BRIGHT)])
            .set(&[(HEAT, 0.4), (PRESS, 0.55), (ROOM_KIND, 0.0), (OPEN, 0.6), (HEEL, 0.8)])
            .mix(3, &[(M::LEVEL, 4.0), (M::HIGH, 4.0)])
            .plays("Disco")
            .named(b, "Mirror ball", 8.1),
        k().drums(&[(T::KIND, COATED2), (T::RING, 0.2)])
            .on(KICK, &[(T::TUNE, -3.0), (T::HARD, 0.25)])
            .on(SNARE, &[(T::TUNE, 6.0), (T::RING, 0.5)])
            .toms(&[(T::TUNE, 6.0), (T::RING, 0.35)])
            .set(&[(WIRES, 0.3), (ROOM_KIND, 0.0), (HEAT, 0.5), (PRESS, 0.35)])
            .mix(0, &[(M::LOW, 7.0), (M::HIGH, -10.0)])
            .plays("One drop")
            .named(b, "One drop, dry", 12.6),
        k().drums(&[(T::KIND, OIL), (T::RING, 0.25)])
            .on(SNARE, &[(T::TUNE, 4.0)])
            .set(&[(WIRES, 0.2), (PLATE, 5.0), (HEAT, 0.6), (ROOM_KIND, 0.0)])
            .mix(1, &[(M::SEND, 1.0), (M::CUT, 260.0)])
            .mix(3, &[(M::SEND, 0.4)])
            .mix(0, &[(M::LOW, 8.0), (M::HIGH, -14.0)])
            .plays("Steppers")
            .named(b, "Dub with a plate", 6.8),
        k().drums(&[(T::KIND, COATED), (T::RING, 0.45), (T::TUNE, 7.0)])
            .on(KICK, &[(T::SIZE, 0.8), (T::TUNE, 3.0)])
            .metal(&[(T::SIZE, 0.8), (T::KIND, BRIGHT)])
            .set(&[(TENSION, 0.8), (HEAT, 0.35), (ROOM_KIND, 1.0), (SPREAD, 0.2)])
            .plays("Ska")
            .named(b, "Off-beat, 1964", 5.5),
    ]);

    let b = "Funk and soul";
    out.extend([
        k().on(SNARE, &[(T::DEPTH, 0.6), (T::TUNE, 8.0), (T::RING, 0.4), (T::SHELL, BRASS), (T::HARD, 0.8)])
            .on(KICK, &[(T::RING, 0.15), (T::HARD, 0.8), (T::SIZE, 0.8)])
            .metal(&[(T::SIZE, 0.7), (T::RING, 0.3), (THICK, 1.3)])
            .set(&[(PRESS, 0.4), (ROOM_KIND, 1.0), (TENSION, 0.85), (TIGHT, 0.9)])
            .plays("Slap and pop")
            .named(b, "Small and snappy", 8.3),
        written(
            k().drums(&[(T::RING, 0.42), (T::SHELL, BIRCH)])
                .on(SNARE, &[(T::TUNE, 5.0), (T::DEPTH, 1.1)])
                .metal(&[(T::KIND, BRIGHT), (WASH, 0.6)])
                .set(&[(PRESS, 0.4), (ROOM_KIND, 5.0), (ROOM_SIZE, 0.7), (HUMAN, 0.5)])
                .mix(FAR, &[(M::LEVEL, -5.0)])
                .named(b, "Sunday service", 3.2),
            &[
                ("Kick", "9..7..9...7..8..9..7..9..79..7.."),
                ("Snare", ".2.2.2.29.2.2.2.29.2.2.29.2.4567"),
                ("Hi-hat", "8.6.8.6.8.6.8...8.6.8.6.8......."),
                ("Open hat", "..............8................."),
                ("Crash 1", "9..............................."),
                ("Tom 1", "............................8..."),
                ("Tom 4", "..............................8."),
            ],
        ),
        written(
            k().drums(&[(T::KIND, COATED2), (T::RING, 0.28), (T::TUNE, -2.0)])
                .on(SNARE, &[(T::TUNE, -1.0), (T::DEPTH, 0.8)])
                .metal(&[(T::KIND, DARK), (T::RING, 0.4)])
                .set(&[(HEAT, 0.6), (PRESS, 0.5), (ROOM_KIND, 0.0), (LEAN, 18.0), (SWING, 0.35), (LOOSE, 0.5)])
                .close(&[(M::HIGH, -4.0)])
                .named(b, "Lazy and warm", 8.8),
            &[
                ("Kick", "9......7.6.8....9..7....68......"),
                ("Snare", "....8..2.2..8..1.2..8..2.2..8..."),
                ("Side stick", "..............5...............5."),
                ("Hi-hat", "7.4.7.4.7.4.7.4.7.4.7.4.7.4.7..."),
                ("Open hat", "..............................6."),
            ],
        ),
        written(
            k().on(SNARE, &[(T::TUNE, 2.0), (T::RING, 0.5)])
                .toms(&[(T::TUNE, 8.0), (T::RING, 0.35), (T::LEVEL, 2.0)])
                .on(TAMBOURINE, &[(T::KIND, 2.0), (T::LEVEL, 2.0)])
                .set(&[(SWING, 0.55), (PRESS, 0.5), (ROOM_KIND, 4.0), (HEAT, 0.25)])
                .named(b, "Go and swing", 3.5),
            &[
                ("Kick", "9..7..7...8.7...9..7..7...8....."),
                ("Snare", "....9..3.3..9..3....9..3.3..9.6."),
                ("Hi-hat", "7.7.7.7.7.7.7.7."),
                ("Tom 1", "..7..7....7..7.....7..7...7.7..."),
                ("Tom 3", "7......7........7......7......7."),
                ("Tambourine", "5.3.5.3."),
            ],
        ),
        k().drums(&[(T::KIND, COATED), (T::RING, 0.6), (T::TUNE, 3.0)])
            .on(KICK, &[(T::SIZE, 0.95), (T::RING, 0.5), (T::TUNE, 2.0)])
            .metal(&[(T::KIND, OLD), (T::SIZE, 0.9)])
            .set(&[(HEAT, 0.55), (PRESS, 0.35), (ROOM_KIND, 2.0), (ROOM_SIZE, 0.7), (WIRES, 0.6)])
            .mix(3, &[(M::LEVEL, 3.0)])
            .plays("Afrobeat")
            .named(b, "Twelve minutes in Lagos", 4.1),
    ]);

    let b = "Pop and electronic";
    out.extend([
        beat()
            .on(SNARE, &[(T::TUNE, -1.0), (T::DEPTH, 1.5)])
            .set(&[(GATE, 0.7), (ROOM_KIND, 6.0), (PLATE, 2.0)])
            .mix(1, &[(M::SEND, 0.4)])
            .mix(FAR, &[(M::LEVEL, 0.0), (M::COMP, 0.6)])
            .plays("Radio")
            .named(b, "Wide gates", 5.0),
        beat()
            .on(KICK, &[(T::TUNE, 1.0), (T::BEND, 0.4)])
            .metal(&[(T::RING, 0.5), (T::SIZE, 1.0)])
            .set(&[(ROOM_KIND, 4.0), (HEAT, 0.5)])
            .mix(3, &[(M::LEVEL, 4.0)])
            .plays("House")
            .named(b, "House with a drummer", 6.1),
        beat()
            .on(SNARE, &[(T::TUNE, 9.0), (T::DEPTH, 0.5), (T::RING, 0.3)])
            .on(KICK, &[(T::SIZE, 0.75), (T::TUNE, 2.0)])
            .metal(&[(T::SIZE, 0.65), (THICK, 1.6)])
            .set(&[(SWING, 0.4), (ROOM_KIND, 1.0)])
            .plays("Two-step")
            .named(b, "Two-step on skins", 9.6),
        written(
            beat()
                .on(SNARE, &[(T::TUNE, 7.0), (T::RING, 0.4), (T::HARD, 0.95)])
                .on(KICK, &[(T::TUNE, 3.0), (T::BEND, 0.3), (T::SIZE, 0.8)])
                .metal(&[(T::RING, 0.45), (T::KIND, BRIGHT)])
                .set(&[(HEAT, 0.6), (PRESS, 0.8), (ROOM_KIND, 2.0)])
                .mix(FAR, &[(M::LEVEL, -6.0), (M::COMP, 0.9)])
                .named(b, "Fast and bright break", 7.6),
            &[
                ("Kick", "9.........9.....9..7......9....."),
                ("Snare", "....9..3.3..9..3....9..3.36.9.35"),
                ("Ride", "8.6.8.6.8.6.8.6."),
                ("Hi-hat", "..3...3...3...3."),
                ("Crash 1", "9..............................."),
            ],
        ),
        written(
            k().drums(&[(T::KIND, OIL), (T::RING, 0.25)])
                .metal(&[(T::KIND, OLD), (T::RING, 0.35)])
                .set(&[(KIT_TUNE, 8.0), (HEAT, 0.9), (PRESS, 0.85), (ROOM_KIND, 2.0), (HUMAN, 0.5)])
                .close(&[(M::DRIVE, 0.45), (M::HIGH, -3.0)])
                .mix(FAR, &[(M::LEVEL, -3.0), (M::COMP, 0.8)])
                .named(b, "Break, sped up", 8.1),
            &[
                ("Kick", "9.9.......78....9.9.......7....."),
                ("Snare", "....9..4.3..9..4.4..9..4.4....93"),
                ("Ride", "8.6.8.6.8.6.8.6."),
                ("Crash 1", "..........................8....."),
            ],
        ),
        beat()
            .drums(&[(T::RING, 0.3), (T::KIND, CALF)])
            .set(&[(HEAT, 0.85), (LEAN, 12.0), (SWING, 0.3), (LOOSE, 0.45), (HUMAN, 0.5)])
            .close(&[(M::HIGH, -12.0), (M::DRIVE, 0.25)])
            .mix(ABOVE, &[(M::HIGH, -14.0)])
            .mix(1, &[(M::MID, 3.0), (M::MID_AT, 700.0)])
            .plays("Dusty")
            .named(b, "Under a duvet", 10.2),
    ]);

    let b = "Trap and drill";
    out.extend([
        written(
            beat().set(&[(FILL_EVERY, 3.0)]).named(b, "Trap on real drums", 7.4),
            &[
                ("Kick", "9......7..8.....9..7......8..7.."),
                ("Snare", "........9...............9......."),
                ("Hi-hat", "8.6.8.6678668.6.8.6.8.6688886676"),
                ("Open hat", "..............7................."),
                ("Crash 1", "7..............................."),
            ],
        ),
        written(
            beat()
                .on(KICK, &[(T::BEND, 1.0), (T::RING, 0.6), (T::TUNE, -5.0), (T::SIZE, 1.3)])
                .on(SNARE, &[(T::TUNE, 6.0), (T::RING, 0.5)])
                .metal(&[(T::SIZE, 0.65)])
                .mix(3, &[(M::HIGH, 5.0), (M::CUT, 500.0)])
                .named(b, "Drill on real drums", 4.8),
            &[
                ("Kick", "9..7......8......8.....7..7....."),
                ("Snare", "........9...................9..."),
                ("Side stick", "......6.....6........6....6....."),
                ("Hi-hat", "8..7..8.8..7..8.8..7..8.8..7.687"),
                ("Tom 4", "..............................8."),
            ],
        ),
        written(
            beat()
                .drums(&[(T::HARD, 0.9)])
                .set(&[(HEAT, 1.0), (PRESS, 0.9), (ROOM_KIND, 3.0)])
                .close(&[(M::DRIVE, 0.75)])
                .mix(FAR, &[(M::LEVEL, 0.0), (M::DRIVE, 0.6), (M::COMP, 0.9)])
                .metal(&[(T::KIND, TRASH)])
                .named(b, "Phonk on real drums", 6.8),
            &[
                ("Kick", "9..8..9...8..8..9..8..9...8....."),
                ("Snare", "....9.......9..."),
                ("Hi-hat", "8.8.8.8.8.8.8.88"),
                ("Bell", "8..8..8.8.8..8.88..8..8.8.8.8..."),
            ],
        ),
        written(
            beat()
                .on(KICK, &[(T::TUNE, 3.0), (T::HARD, 1.0), (T::RING, 0.4), (T::SIZE, 0.8)])
                .on(SNARE, &[(T::KIND, COATED), (T::TUNE, -3.0), (T::RING, 0.4), (T::SHELL, STEEL)])
                .toms(&[(T::TUNE, 8.0), (T::BEND, 0.9), (T::RING, 0.5)])
                .metal(&[(T::KIND, DRY), (T::RING, 0.2)])
                .set(&[(ROOM_KIND, 7.0), (ROOM_SIZE, 0.7), (GATE, 0.5)])
                .mix(FAR, &[(M::LEVEL, 3.0)])
                .named(b, "Jersey on real drums", 3.1),
            &[
                ("Kick", "9...9...9..9..9."),
                ("Snare", "....8.......8.......8.......8.66"),
                ("Open hat", "..7...7...7...7."),
                ("Tom 1", "...6..6.....6......6..6........."),
                ("Tambourine", "6464646464646464"),
            ],
        ),
        written(
            beat()
                .on(SNARE, &[(T::TUNE, -3.0), (T::DEPTH, 1.6), (T::RING, 0.5)])
                .on(KICK, &[(T::RING, 0.5)])
                .set(&[(ROOM_KIND, 6.0), (ROOM_FAR, 0.7), (PLATE, 4.0), (PRESS, 0.3)])
                .mix(1, &[(M::SEND, 0.6)])
                .mix(FAR, &[(M::LEVEL, -3.0)])
                .named(b, "Half time in a church", 3.2),
            &[
                ("Kick", "9.........7..8........8........."),
                ("Snare", "........9...............9......."),
                ("Hi-hat", "7...5...7...5...7...5...7.655..."),
                ("Tom 3", "............................7..."),
                ("Tom 4", "..............................8."),
                ("Crash 2", "8..............................."),
            ],
        ),
        written(
            beat()
                .on(SNARE, &[(T::KIND, COATED), (T::TUNE, 1.0), (T::RING, 0.35)])
                .set(&[(SWING, 0.45), (HEAT, 0.7), (LOOSE, 0.35), (HUMAN, 0.35), (ROOM_KIND, 1.0)])
                .close(&[(M::DRIVE, 0.2)])
                .mix(FAR, &[(M::LEVEL, -6.0), (M::COMP, 0.8)])
                .named(b, "Sampled from a basement", 7.8),
            &[
                ("Kick", "9..7....8.8....78.......8.8....."),
                ("Snare", "....9..3....9..3.3..9..3....9..."),
                ("Hi-hat", "8.6.8.6.8.688.6.8.6.8.6.8.6.8..6"),
                ("Open hat", "..............................7."),
            ],
        ),
        written(
            beat()
                .set(&[(RIGHT, BRUSH), (LEFT, 1.0), (BEATER, 3.0), (PRESS, 0.35), (SWING, 0.25), (LEAN, 8.0)])
                .on(SNARE, &[(T::HARD, 0.45), (T::TUNE, 0.0)])
                .named(b, "Slow and soft", 7.8),
            &[
                ("Kick", "9......7..7.....9.....7...7..6.."),
                ("Side stick", "........8...............8......."),
                ("Hi-hat", "6.4.6.446.4.64446.4.6.446.446.4."),
                ("Tambourine", "....3.......3..."),
            ],
        ),
    ]);

    let b = "Around the world";
    out.extend([
        street()
            .on(SNARE, &[(T::TUNE, 8.0), (T::RING, 0.4), (T::HARD, 0.8)])
            .on(KICK, &[(T::HARD, 0.7), (T::RING, 0.25)])
            .set(&[(PRESS, 0.55), (ROOM_KIND, 1.0)])
            .plays("Reggaeton")
            .named(b, "Dembow on skins", 3.7),
        written(
            street().on(KICK, &[(T::RING, 0.3)]).set(&[(WIRES, 0.5), (SWING, 0.2), (ROOM_KIND, 0.0)]).named(b, "Afrobeats, played", 5.5),
            &[
                ("Kick", "9..7..7...8.....9.....7...8....."),
                ("Side stick", "8..8..8...8.8..."),
                ("Snare", "......5.....7.........5.....7..4"),
                ("Hi-hat", "7.57.57.57.57.57"),
                ("Tom 1", "..........6.66............6..6.."),
                ("Tambourine", "..5...5...5...5."),
            ],
        ),
        street()
            .on(KICK, &[(T::SIZE, 1.3), (T::RING, 0.8), (T::HARD, 0.3)])
            .on(TAMBOURINE, &[(T::LEVEL, 4.0)])
            .set(&[(ROOM_KIND, 4.0), (WIRES, 1.5), (TENSION, 0.3)])
            .plays("Samba")
            .named(b, "Samba school", 0.8),
        street()
            .metal(&[(T::SIZE, 0.8), (T::KIND, OLD)])
            .on(SNARE, &[(T::DEPTH, 0.6)])
            .set(&[(WIRES, 0.0), (SPREAD, 0.4), (HEAT, 0.5)])
            .plays("Highlife")
            .named(b, "Highlife band", 1.9),
        street()
            .drums(&[(T::KIND, CALF)])
            .on(KICK, &[(T::SIZE, 1.4), (T::RING, 0.55), (T::TUNE, 2.0), (T::HARD, 0.8)])
            .on(SNARE, &[(T::TUNE, 9.0), (T::DEPTH, 0.7), (T::HARD, 0.85)])
            .set(&[(BEATER, 1.0), (WIRES, 0.3), (ROOM_KIND, 2.0)])
            .plays("Seven")
            .named(b, "Wedding in seven", 2.7),
        written(
            street()
                .drums(&[(T::KIND, CALF), (T::RING, 0.5)])
                .on(KICK, &[(T::SIZE, 1.45), (T::RING, 0.65), (T::TUNE, 1.0), (T::HARD, 0.7)])
                .on(TAMBOURINE, &[(T::KIND, 1.0), (T::LEVEL, 6.0)])
                .set(&[(RIGHT, HARD), (LEFT, 1.0), (WIRES, 0.0), (ROOM_KIND, 1.0)])
                .named(b, "Big drum and switch", -0.5),
            &[
                ("Kick", "9..7..9...9..7..9..7..9...9.9..."),
                ("Rim shot", "..5.55.5.5.55.5...5.55.5.5.5.555"),
                ("Tom 1", "...6...6...6...6"),
                ("Tambourine", "7.777.777.777.77"),
            ],
        ),
        street()
            .on(COWBELL, &[(T::LEVEL, 5.0)])
            .toms(&[(T::TUNE, 8.0), (T::RING, 0.6)])
            .set(&[(WIRES, 0.0), (ROOM_KIND, 4.0)])
            .plays("Mambo bell")
            .named(b, "Timbales and bell", 5.0),
        written(
            street()
                .on(TAMBOURINE, &[(T::KIND, 3.0), (T::LEVEL, 5.0)])
                .on(KICK, &[(T::SIZE, 1.2), (T::HARD, 0.25)])
                .set(&[(HEAT, 0.4), (ROOM_KIND, 1.0), (RIGHT, RODS)])
                .named(b, "Cumbia band", 2.9),
            &[
                ("Kick", "9.......8.......9.......8.....7."),
                ("Tom 3", "....7..7....7.......7..7....7.7."),
                ("Tambourine", "8.558.558.558.55"),
                ("Side stick", "..7...7...7...7."),
                ("Bell", "7...7...7...7..."),
            ],
        ),
    ]);

    let b = "Film";
    out.extend([
        written(
            k().toms(&[(T::SIZE, 1.5), (T::RING, 0.8), (T::KIND, COATED), (T::LEVEL, 4.0)])
                .on(KICK, &[(T::SIZE, 1.6), (T::RING, 0.85), (T::HARD, 0.4)])
                .set(&[(RIGHT, HARD), (LEFT, HARD), (ROOM_KIND, 5.0), (ROOM_SIZE, 1.7), (PRESS, 0.4), (KIT_TUNE, -3.0)])
                .mix(FAR, &[(M::LEVEL, 0.0), (M::COMP, 0.3)])
                .named(b, "Toms over the hills", -3.0),
            &[
                ("Kick", "9.......7.......9.......7...7..."),
                ("Tom 4", "9..7..7.9..7..7.9..7..7.9.7.9898"),
                ("Tom 3", "..6.6..6..6.6..6"),
                ("Tom 2", "............................7.8."),
                ("Crash 1", "9..............................."),
            ],
        ),
        written(
            k().drums(&[(T::KIND, CALF)])
                .on(SNARE, &[(T::DEPTH, 1.9), (T::SIZE, 1.1), (T::RING, 0.55), (T::HARD, 0.7)])
                .on(KICK, &[(T::SIZE, 1.5), (T::RING, 0.7), (T::HARD, 0.25)])
                .set(&[(ROOM_KIND, 5.0), (STRANDS, 0.6), (TENSION, 0.3), (BLEED, 0.0)])
                .mix(FAR, &[(M::LEVEL, 0.0)])
                .named(b, "Field drums", 0.5),
            &[
                ("Kick", "9.......9.......9.......9......."),
                ("Snare", "9.44944494449.4.9.4494449.6.7.89"),
                ("Tom 4", "7.......7.......7.......7......."),
            ],
        ),
        written(
            k().toms(&[(T::RING, 0.7), (T::HARD, 0.1), (T::SIZE, 1.3)])
                .on(KICK, &[(T::HARD, 0.05), (T::SIZE, 1.4), (T::RING, 0.75)])
                .set(&[(RIGHT, SOFT), (LEFT, SOFT), (BEATER, 3.0), (ROOM_KIND, 6.0), (ROOM_FAR, 0.8), (WIRES, 0.0)])
                .close(&[(M::HIGH, -8.0)])
                .named(b, "Soft pulse", 5.0),
            &[("Kick", "7...............7..........5...."), ("Tom 4", "6..4..6.4..6..4."), ("Tom 2", "........5...............5.....4.")],
        ),
        written(
            k().metal(&[(T::RING, 0.95), (WASH, 1.0), (T::SIZE, 1.4), (T::HARD, 0.15), (T::LEVEL, 4.0)])
                .set(&[(RIGHT, SOFT), (LEFT, SOFT), (ROOM_KIND, 5.0), (HEIGHT, 1.6)])
                .mix(ABOVE, &[(M::LEVEL, 4.0)])
                .close(&[(M::LEVEL, -10.0)])
                .named(b, "Cymbals like weather", 6.9),
            &[
                ("Ride", "5.4.5.4.6.5.6.5.7.6.7.6.8.7.8.8."),
                ("Crash 1", "4...............5.5.6.6.7.7.8.8."),
                ("Crash 2", "........5......................."),
                ("Kick", "7..............................."),
            ],
        ),
    ]);

    let b = "Strange kits";
    out.extend([
        k().drums(&[(T::SIZE, 0.6), (T::SHELL, STEEL), (T::TUNE, 12.0), (T::RING, 0.6), (T::HARD, 1.0)])
            .metal(&[(T::SIZE, 0.6), (T::TUNE, 10.0), (T::KIND, TRASH), (THICK, 2.0)])
            .set(&[(ROOM_KIND, 7.0), (ROOM_SIZE, 0.5), (WIRES, 0.0), (RIGHT, HARD), (LEFT, HARD)])
            .plays("Breakbeat")
            .named(b, "Tins on a shelf", 6.9),
        k().drums(&[(T::BEND, 0.9), (T::RING, 0.7)])
            .set(&[(ROOM_KIND, 6.0), (HEAT, 0.4), (PLATE, 6.0)])
            .close(&[(M::HIGH, -18.0), (M::MID, 6.0), (M::MID_AT, 260.0), (M::SEND, 0.4)])
            .mix(ABOVE, &[(M::HIGH, -18.0), (M::LEVEL, -4.0)])
            .mix(FAR, &[(M::HIGH, -18.0), (M::LEVEL, 0.0)])
            .plays("Slow six")
            .named(b, "Under water", 0.1),
        k().drums(&[(T::RING, 0.2)])
            .set(&[(HEAT, 1.0), (PRESS, 1.0), (SPREAD, 0.0), (ROOM_KIND, 0.0)])
            .close(&[(M::DRIVE, 1.0), (M::CUT, 300.0), (M::HIGH, -6.0), (M::MID, 9.0), (M::MID_AT, 1400.0)])
            .mix(ABOVE, &[(M::MUTE, 1.0)])
            .plays("Off the grid")
            .named(b, "Through an old telephone", 10.4),
        k().metal(&[(T::KIND, HEAVY), (T::TUNE, -12.0), (T::RING, 1.0), (BELL, 1.0)])
            .drums(&[(T::TUNE, -9.0), (T::RING, 0.95), (T::SHELL, BRASS)])
            .set(&[(RIGHT, HARD), (LEFT, HARD), (WIRES, 0.0), (ROOM_KIND, 6.0), (ROOM_SIZE, 1.8), (SPEED, 0.0)])
            .mix(FAR, &[(M::LEVEL, 2.0)])
            .plays("Rockers")
            .named(b, "Bells in a cistern", -3.0),
    ]);
    out.extend(breaks());
    out
}

/// Breaks as if from a record, each with a rhythm of its own.
fn breaks() -> Vec<Preset> {
    use S as M;
    use wright_core::common::C;
    let b = "Breaks";
    let own = super::ALL_DEFS.len();
    // Dry skins in a small room, squeezed together and on tape.
    let old = || {
        Kit::new()
            .drums(&[(T::KIND, COATED), (T::RING, 0.30), (T::SHELL, MAHOGANY)])
            .on(KICK, &[(T::SIZE, 0.9), (T::HARD, 0.45), (T::BEND, 0.4)])
            .on(SNARE, &[(T::TUNE, 2.0), (T::DEPTH, 0.9)])
            .metal(&[(T::KIND, OLD), (T::RING, 0.4)])
            .set(&[
                (ROOM_KIND, 1.0),
                (ROOM_SIZE, 0.7),
                (PRESS, 0.6),
                (HEAT, 0.5),
                (BLEED, 0.6),
                (TENSION, 0.55),
                (HUMAN, 0.55),
                (LOOSE, 0.35),
            ])
    };
    vec![
        written(
            old().named(b, "Break, first pressing", 6.2),
            &[
                ("Kick", "9.6...8..7......9..8..7...9....."),
                ("Snare", "....9..2.2..9..2..2.9..2.2.29..3"),
                ("Hi-hat", "8.5.7.5.8.5.7.5.8.5.7.5.8.5.7..."),
                ("Open hat", "..............................7."),
            ],
        ),
        written(
            old().on(SNARE, &[(T::KIND, CALF), (T::TUNE, 4.0)]).metal(&[(T::KIND, DARK)]).set(&[(HEAT, 0.65)]).named(
                b,
                "Break, second bar turned",
                7.2,
            ),
            &[
                ("Kick", "9...7.....8.7.....9...8...7..8.."),
                ("Snare", "....9..3....9.3.9...3.9..3.29.35"),
                ("Hi-hat", "7.7.7.7.7.7.7.7..77.7.7.77.7.7.."),
                ("Tom 3", "............................7.8."),
            ],
        ),
        written(
            old()
                .drums(&[(T::SHELL, OAK), (T::KIND, DOT), (T::TUNE, -4.0), (T::RING, 0.45)])
                .on(SNARE, &[(T::DEPTH, 1.6), (T::TUNE, -4.0)])
                .metal(&[(T::KIND, HEAVY), (T::TUNE, -4.0), (T::RING, 0.3)])
                .set(&[(LEAN, 14.0), (SWING, 0.3), (WIRES, 1.6), (TENSION, 0.25), (ROOM_KIND, 4.0)])
                .named(b, "Break with a late snare", 4.9),
            &[
                ("Kick", "9......8..9.....9.7....8..9..7.."),
                ("Snare", ".....9.......9..2....9..2....9.2"),
                ("Hi-hat", "8.6.8.6.8.6.8.6.8.6.8.6.8.6.8.6."),
            ],
        ),
        written(
            old()
                .on(SNARE, &[(T::KIND, COATED2), (T::TUNE, 3.0), (T::RING, 0.2)])
                .set(&[(RIGHT, RODS), (LEFT, RODS), (PRESS, 0.9), (DYNAMICS, 18.0), (BUSY, 0.8), (ROOM_KIND, 0.0)])
                .mix(1, &[(M::COMP, 0.7), (M::LEVEL, 2.0)])
                .named(b, "Break, all ghosts", 6.1),
            &[
                ("Kick", "9..8......8..7..9..8.....79....."),
                ("Snare", ".33.9.3323.39.323.3.9.3323.39.33"),
                ("Hi-hat", "7...7...7...7...7...7...7...7..."),
            ],
        ),
        written(
            old()
                .drums(&[(T::KIND, CLEAR2), (T::RING, 0.5), (T::SHELL, ACRYLIC), (T::TUNE, -2.0)])
                .on(HAT, &[(T::KIND, TRASH), (T::RING, 0.8), (T::LEVEL, 4.0)])
                .on(CRASH, &[(T::KIND, TRASH), (T::RING, 0.8)])
                .set(&[(OPEN, 1.0), (HEAT, 0.7), (ROOM_KIND, 3.0), (ROOM_SIZE, 1.0)])
                .mix(FAR, &[(M::LEVEL, 2.0)])
                .named(b, "Break with an open hat", 2.9),
            &[
                ("Kick", "9.9.......9..9..9.9....9..9....."),
                ("Snare", "....9.......9.......9..2....9..."),
                ("Hi-hat", "8.8.8.8.....8.8.8.8.8.8...8.8..."),
                ("Open hat", "........9...............9.....9."),
            ],
        ),
        written(
            old()
                .on(RIDE, &[(T::KIND, OLD), (T::RING, 0.8), (T::LEVEL, 3.0), (BELL, 0.7)])
                .set(&[(ROOM_KIND, 2.0), (ROOM_SIZE, 1.1), (PRESS, 0.75)])
                .mix(FAR, &[(M::LEVEL, 3.0), (M::COMP, 0.8)])
                .mix(ABOVE, &[(M::LEVEL, 3.0)])
                .named(b, "Break, ride and room", 5.1),
            &[
                ("Kick", "9.....7.9..7....9.....7...97...."),
                ("Snare", "....9..2....9.......9.2..2..9..2"),
                ("Ride", "8.6.8.668.6.8.668.6.8.668.6.8.66"),
                ("Bell", "....6.......6.......6.......6..."),
            ],
        ),
        written(
            old()
                .set(&[(KIT_TUNE, 5.0), (HEAT, 0.55), (ROOM_SIZE, 0.5), (SPEED, 1.0)])
                .drums(&[(T::RING, 0.18), (T::SIZE, 0.75)])
                .metal(&[(T::TUNE, 5.0), (T::RING, 0.2)])
                .close(&[(M::HIGH, 3.0), (M::CUT, 60.0)])
                .named(b, "Break, pitched up a fourth", 7.2),
            &[
                ("Kick", "9.9.......99....9.9.......9....."),
                ("Snare", "....9..9.9..9..9....9..9.9....9."),
                ("Hi-hat", "7.7.7.7.7.7.7.7.7.7.7.7.7.7.7.7."),
                ("Crash 1", "..........................9....."),
            ],
        ),
        written(
            old()
                .drums(&[(T::TUNE, -5.0), (T::RING, 0.6), (T::SIZE, 1.2)])
                .metal(&[(T::TUNE, -9.0), (T::RING, 0.75), (T::KIND, DARK)])
                .set(&[(SPEED, 0.0), (HEAT, 0.8)])
                .close(&[(M::HIGH, -7.0)])
                .named(b, "Break, half speed", 5.6),
            &[
                ("Kick", "9.7.......8.9...9.7....8..9....."),
                ("Snare", "....9..4.4..9..4..4.9..4.4..9.55"),
                ("Hi-hat", "8.6.8.6.8.6.8.6.8.6.8.6.8.6.8..."),
                ("Open hat", "..............................8."),
            ],
        ),
        written(
            old()
                .set(&[(HEAT, 1.0), (PRESS, 0.5), (SPREAD, 0.2)])
                .close(&[(M::HIGH, -9.0), (M::DRIVE, 0.35), (M::MID, 4.0), (M::MID_AT, 900.0)])
                .mix(ABOVE, &[(M::HIGH, -10.0)])
                .named(b, "Break from a cassette", 21.7)
                .fx(own, &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.5), (C::DRIVE_TONE, 0.15)]),
            &[
                ("Kick", "9..7..8.....7...9..7..8....7..8."),
                ("Snare", "....8.......8..3....8..3....8..."),
                ("Hi-hat", "8.5.7.5.8.5.7.5.8.5.7.5.8.5.7.55"),
                ("Tambourine", "....5.......5.......5.......5..."),
            ],
        ),
        written(
            old()
                .set(&[(SPREAD, 0.0), (HEIGHT, 1.6), (PRESS, 0.85), (HEAT, 0.3), (ROOM_KIND, 3.0)])
                .close(&[(M::LEVEL, -40.0)])
                .mix(ABOVE, &[(M::LEVEL, 6.0), (M::COMP, 0.8)])
                .mix(FAR, &[(M::LEVEL, -2.0)])
                .named(b, "Break, one microphone and a sampler", 8.0)
                .fx(own, &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 4.0), (C::DRIVE_AMOUNT, 0.45), (C::DRIVE_TONE, 0.55)]),
            &[
                ("Kick", "9.....9...7.....9.7...9...7..7.."),
                ("Snare", "....9....2..9..2....9.2.....9.2."),
                ("Hi-hat", "8.8.8.8.8.8.8.8.8.8.8.8.8.8.8.8."),
            ],
        ),
        written(
            old()
                .drums(&[(T::KIND, OIL), (T::RING, 0.08)])
                .on(SNARE, &[(T::KIND, COATED2), (T::TUNE, 6.0), (T::RING, 0.12), (T::SHELL, STEEL)])
                .metal(&[(T::KIND, DRY), (T::RING, 0.12)])
                .set(&[(ROOM_KIND, 0.0), (BLEED, 0.05), (PRESS, 0.3), (HEAT, 0.1), (HUMAN, 0.25), (LOOSE, 0.0)])
                .mix(FAR, &[(M::LEVEL, -40.0)])
                .close(&[(M::SNAP, 0.5)])
                .named(b, "Break for cutting, dry", 10.8),
            &[
                ("Kick", "9.......9.9.....9...9.....9....."),
                ("Snare", "....9.......9.......9.......9.9."),
                ("Hi-hat", "7.7.7.7.7.7.7...7.7.7.7.7.7.7..."),
                ("Open hat", "..............7................."),
                ("Tom 2", ".......8...............8........"),
            ],
        ),
        written(
            old()
                .on(TAMBOURINE, &[(T::LEVEL, 6.0), (T::KIND, 1.0)])
                .on(SNARE, &[(T::DEPTH, 1.1), (T::SHELL, BRASS)])
                .set(&[(SWING, 0.2), (ROOM_KIND, 4.0)])
                .named(b, "Break with tambourine", 5.3),
            &[
                ("Kick", "9...8..8..9.....9...8..8.89....."),
                ("Rim shot", "....9.......9.......9.......9..."),
                ("Snare", ".......2.2.....2..2....2.2...23."),
                ("Hi-hat", "6...6...6...6...6...6...6...6..."),
                ("Tambourine", "7.4.8.4.7.4.8.4.7.4.8.4.7.4.8.44"),
            ],
        ),
    ]
}

/// Sounds of one bank stand together, the newer ones behind the older ones.
fn together(mut all: Vec<Preset>) -> Vec<Preset> {
    let mut banks: Vec<String> = Vec::new();
    for p in &all {
        if !banks.contains(&p.bank) {
            banks.push(p.bank.clone());
        }
    }
    all.sort_by_key(|p| banks.iter().position(|b| *b == p.bank));
    all
}

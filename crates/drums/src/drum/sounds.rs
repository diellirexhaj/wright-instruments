//! The kits of Drumwright.

use super::P::{self, *};
use super::pieces::*;
use super::{ABOVE, CHANNELS, FAR, OWN, PIECES, S, T, THICK, WASH, channel, grooves, piece};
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
    vec![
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
    ]
}

/// Keeps the list honest: every preset only touches what exists.
const _: () = assert!(channel(CHANNELS - 1, S::SEND) == OWN + PIECES * 10 + CHANNELS * 14 - 1);

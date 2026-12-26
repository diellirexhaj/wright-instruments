//! The sounds of Risewright. New ones go to the end: the sets, and songs with sets, know a sound
//! by its place.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

/// Lengths.
const NONE: f32 = 0.0;
const HALF: f32 = 1.0;
const BEAT: f32 = 2.0;
const BEATS2: f32 = 3.0;
const BAR1: f32 = 4.0;
const BARS2: f32 = 5.0;
const BARS4: f32 = 6.0;
const BARS8: f32 = 7.0;
const BARS16: f32 = 8.0;
/// Lines of the song.
const FREE: f32 = 0.0;
const ON_BEAT: f32 = 1.0;
const ON_BAR: f32 = 2.0;
/// Waves.
const SAWS: f32 = 0.0;
const PULSES: f32 = 1.0;
const SINES: f32 = 2.0;
const SWARM: f32 = 3.0;
const STAIRS: f32 = 4.0;
const METAL: f32 = 5.0;
const MOUTHS: f32 = 6.0;
const TORN: f32 = 7.0;
/// Kinds of air.
const WHITE: f32 = 0.0;
const WIND: f32 = 1.0;
const STEAM: f32 = 2.0;
const GRIT: f32 = 3.0;
const WHISTLE: f32 = 4.0;
const TURBINE: f32 = 5.0;
/// Filters.
const LOW: f32 = 1.0;
const HIGH: f32 = 2.0;
const BAND: f32 = 3.0;
const NOTCH: f32 = 4.0;
/// Drums.
const SNARE: f32 = 0.0;
const CLAPS: f32 = 1.0;
const TOM: f32 = 2.0;
const KICK: f32 = 3.0;
const HAT: f32 = 4.0;
const RIM: f32 = 5.0;
const TIMP: f32 = 6.0;
const BLIP: f32 = 7.0;
const ANVIL: f32 = 8.0;
const BIG: f32 = 9.0;
/// Rates.
const R2: f32 = 1.0;
const R4: f32 = 2.0;
const R8: f32 = 3.0;
const R16: f32 = 5.0;
const R16T: f32 = 6.0;
const R32: f32 = 7.0;
const R64: f32 = 8.0;
/// What rings backwards.
const CYMBAL: f32 = 0.0;
const WIRE: f32 = 1.0;
const BELLS: f32 = 2.0;
const GLASSES: f32 = 3.0;
const BREATH: f32 = 4.0;
const GONG: f32 = 5.0;
/// What it is like to land.
const DEEP: f32 = 0.0;
const DOOR: f32 = 1.0;
const IRON: f32 = 2.0;
const CRASH: f32 = 3.0;
const GLASS: f32 = 4.0;
const BLAST: f32 = 5.0;
const BLAST2: f32 = 6.0;
const THUNDER: f32 = 7.0;
const DRUM_: f32 = 8.0;
const SOFT: f32 = 9.0;
const MACHINE: f32 = 10.0;

/// Which sounds the twelve keys play, by place in the list below: C to B.
pub const HOUSE: [f32; 12] = [1.0, 6.0, 7.0, 24.0, 18.0, 41.0, 31.0, 0.0, 34.0, 27.0, 46.0, 30.0];
const FILM: [f32; 12] = [15.0, 11.0, 14.0, 42.0, 37.0, 36.0, 38.0, 33.0, 44.0, 40.0, 48.0, 32.0];
const HARD: [f32; 12] = [3.0, 5.0, 12.0, 25.0, 16.0, 45.0, 35.0, 13.0, 34.0, 23.0, 47.0, 31.0];
const STREET: [f32; 12] = [6.0, 9.0, 10.0, 26.0, 22.0, 43.0, 46.0, 17.0, 47.0, 49.0, 48.0, 39.0];

struct Sound(Vec<(usize, f32)>, Vec<(C, f32)>);

impl Sound {
    /// Silent: every layer has to be asked for.
    fn new() -> Self {
        Self(vec![], vec![]).set(&[(TONE, -60.0), (AIR, -60.0)])
    }
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    fn way(self, climb: f32, lands: f32, fall: f32) -> Self {
        self.set(&[(CLIMB, climb), (LANDS, lands), (FALL, fall)])
    }
    fn tone(self, level: f32, wave: f32, copies: f32, spread: f32) -> Self {
        self.set(&[(TONE, level), (WAVE, wave), (COPIES, copies), (SPREAD, spread)])
    }
    fn pitch(self, from: f32, to: f32, sink: f32) -> Self {
        self.set(&[(FROM, from), (TO, to), (SINK, sink)])
    }
    fn siren(self, depth: f32, kind: f32, from: f32, to: f32) -> Self {
        self.set(&[(WOBBLE, depth), (WOB_KIND, kind), (WOB_FROM, from), (WOB_TO, to)])
    }
    fn air(self, level: f32, kind: f32) -> Self {
        self.set(&[(AIR, level), (AIR_KIND, kind)])
    }
    fn cut(self, kind: f32, [from, to, end]: [f32; 3], peak: f32) -> Self {
        self.set(&[(FILTER, kind), (CUT_FROM, from), (CUT_TO, to), (CUT_END, end), (PEAK, peak)])
    }
    fn roll(self, level: f32, drum: f32, from: f32, to: f32, bend: f32) -> Self {
        self.set(&[(ROLL, level), (DRUM, drum), (ROLL_FROM, from), (ROLL_TO, to), (ROLL_BEND, bend)])
    }
    fn back(self, level: f32, kind: f32, long: f32) -> Self {
        self.set(&[(BACK, level), (BACK_KIND, kind), (BACK_LEN, long)])
    }
    fn hit(self, level: f32, kind: f32, long: f32, color: f32) -> Self {
        self.set(&[(HIT, level), (HIT_KIND, kind), (HIT_LEN, long), (HIT_COLOR, color)])
    }
    fn sub(self, level: f32, from: f32, time: f32, long: f32) -> Self {
        self.set(&[(SUB, level), (SUB_FROM, from), (SUB_TIME, time), (SUB_LEN, long)])
    }
    fn fx(mut self, all: &[(C, f32)]) -> Self {
        self.1.extend(all);
        self
    }
    /// Kind (0 room to 5 cave), seconds, share.
    fn hall(self, kind: f32, long: f32, mix: f32) -> Self {
        self.fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_DECAY, long), (C::REVERB_MIX, mix)])
    }
    fn echo(self, sync: f32, back: f32, mix: f32) -> Self {
        self.fx(&[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, sync), (C::DELAY_BACK, back), (C::DELAY_MIX, mix)])
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let s = self.set(&[(LEVEL, level)]);
        Preset::new(bank, name).with(&s.0).fx(super::DEFS.len(), &s.1)
    }
    fn keys(self, name: &str, set: [f32; 12]) -> Preset {
        self.set(&[(KEY_MODE, 2.0)]).named("Twelve keys", name, 0.0).array("set", set.to_vec())
    }
}

/// Bank and name of every sound, in the order of the list.
pub fn names() -> &'static [(String, String)] {
    static NAMES: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| all().into_iter().map(|p| (p.bank, p.name)).collect())
}

pub fn all() -> Vec<Preset> {
    let s = Sound::new;
    let mut out = Vec::new();

    let b = "Climbs";
    out.extend([
        // 0
        s().way(BARS2, ON_BAR, BARS2)
            .tone(-5.0, SAWS, 7.0, 24.0)
            .pitch(-24.0, 0.0, -24.0)
            .air(-11.0, WHITE)
            .cut(LOW, [320.0, 13_000.0, 180.0], 0.28)
            .set(&[(JET, 0.35), (GROW, 20.0), (FALL_BOW, -0.4), (WIDE, 0.7)])
            .roll(-13.0, SNARE, R8, R32, 5.0)
            .hit(-4.0, CRASH, 2.6, 0.5)
            .sub(-4.0, 24.0, 0.35, 1.8)
            .hall(2.0, 2.4, 0.16)
            .named(b, "The whole ride", -1.7),
        s().way(BARS8, ON_BAR, NONE)
            .tone(-3.0, SAWS, 7.0, 20.0)
            .pitch(-24.0, 0.0, -24.0)
            .air(-10.0, WHITE)
            .cut(LOW, [260.0, 15_000.0, 200.0], 0.22)
            .set(&[(GROW, 24.0), (WIDE, 0.8)])
            .hall(2.0, 2.0, 0.12)
            .named(b, "Plain climb, eight bars", 0.0),
        s().way(BARS4, ON_BAR, NONE)
            .air(-1.0, STEAM)
            .cut(HIGH, [5200.0, 900.0, 5000.0], 0.2)
            .set(&[(JET, 0.55), (JET_BACK, 0.65), (GROW, 26.0), (WIDE, 0.6)])
            .named(b, "Steam, four bars", 0.8),
        s().way(BARS4, ON_BAR, NONE)
            .tone(-1.0, SAWS, 7.0, 46.0)
            .pitch(-12.0, 12.0, 0.0)
            .cut(LOW, [500.0, 16_000.0, 300.0], 0.35)
            .set(&[(CHORD, 1.0), (GROW, 20.0), (DIRT, 0.25)])
            .hall(3.0, 1.8, 0.18)
            .named(b, "Seven saws go up", -0.9),
        s().way(BARS4, ON_BAR, NONE)
            .tone(-2.0, PULSES, 3.0, 14.0)
            .pitch(-12.0, 12.0, 0.0)
            .siren(4.5, 1.0, 1.2, 14.0)
            .cut(LOW, [900.0, 9000.0, 400.0], 0.3)
            .set(&[(GROW, 18.0), (BOW, 0.1)])
            .echo(8.0, 0.4, 0.22)
            .named(b, "Siren through the roof", -1.5),
        s().way(BARS4, ON_BAR, NONE)
            .roll(1.0, SNARE, R4, R32, 7.0)
            .air(-16.0, WHITE)
            .cut(HIGH, [300.0, 2500.0, 300.0], 0.1)
            .set(&[(GROW, 16.0), (ROLL_RING, 0.45)])
            .hall(0.0, 0.9, 0.16)
            .named(b, "Snare rush", 1.5),
        s().way(BARS4, ON_BAR, NONE).roll(1.5, CLAPS, R4, R16, 3.0).set(&[(GROW, 12.0), (ROLL_RING, 0.55)]).hall(3.0, 1.2, 0.2).named(
            b,
            "Claps that double",
            7.3,
        ),
        s().way(BARS2, ON_BAR, NONE).roll(1.0, TOM, R8, R16T, 14.0).set(&[(GROW, 10.0), (WIDE, 1.0)]).hall(0.0, 1.1, 0.18).named(
            b,
            "Toms uphill",
            -1.8,
        ),
        s().way(BARS8, ON_BAR, NONE)
            .tone(1.0, STAIRS, 1.0, 0.0)
            .pitch(-36.0, 0.0, -36.0)
            .cut(LOW, [2600.0, 9000.0, 800.0], 0.1)
            .set(&[(GROW, 12.0)])
            .hall(2.0, 3.0, 0.24)
            .named(b, "Endless stairs", -1.1),
        s().way(BARS4, ON_BAR, NONE).air(0.0, WHITE).cut(BAND, [280.0, 9500.0, 300.0], 0.45).set(&[(GROW, 22.0), (WIDE, 0.9)]).named(
            b,
            "Air, only air",
            -5.0,
        ),
        s().way(BARS2, ON_BAR, NONE)
            .tone(-2.0, PULSES, 4.0, 12.0)
            .pitch(-12.0, 12.0, 0.0)
            .cut(LOW, [900.0, 12_000.0, 500.0], 0.35)
            .set(&[(STEP, 1.0), (GROW, 14.0), (CHOP, 4.0), (CHOP_DEPTH, 0.7)])
            .echo(8.0, 0.35, 0.2)
            .named(b, "Climb in half tones", 0.0),
        s().way(BARS4, ON_BAR, NONE)
            .tone(-3.0, METAL, 5.0, 38.0)
            .pitch(-19.0, 5.0, -12.0)
            .air(-14.0, TURBINE)
            .cut(LOW, [700.0, 14_000.0, 400.0], 0.3)
            .set(&[(GROW, 22.0), (DIRT, 0.35), (JET, 0.3)])
            .hall(2.0, 3.2, 0.2)
            .named(b, "Metal under pressure", 0.7),
        s().way(BARS4, ON_BAR, NONE)
            .tone(0.0, SWARM, 7.0, 60.0)
            .pitch(-12.0, 12.0, 0.0)
            .cut(BAND, [500.0, 3800.0, 400.0], 0.15)
            .set(&[(CHORD, 6.0), (GROW, 20.0)])
            .hall(1.0, 1.4, 0.2)
            .named(b, "Choir of wasps", 0.0),
        s().way(BARS4, ON_BAR, NONE)
            .tone(-1.0, TORN, 3.0, 16.0)
            .pitch(-24.0, -12.0, -24.0)
            .cut(LOW, [1200.0, 16_000.0, 500.0], 0.2)
            .set(&[(GROW, 16.0), (DIRT, 0.45), (CHOP, 7.0), (CHOP_DEPTH, 0.85), (ROLL_FROM, R4), (ROLL_TO, R32)])
            .named(b, "Torn apart", 3.8),
        s().way(BARS4, ON_BAR, NONE)
            .tone(0.0, MOUTHS, 6.0, 24.0)
            .pitch(-12.0, 0.0, -12.0)
            .air(-20.0, WIND)
            .set(&[(CHORD, 4.0), (FILTER, 0.0), (GROW, 24.0), (BOW, 0.2)])
            .back(-8.0, GONG, 4.0)
            .hall(4.0, 4.5, 0.32)
            .named(b, "Choir before the storm", -2.6),
        s().way(BARS8, ON_BAR, NONE)
            .tone(-5.0, SAWS, 5.0, 16.0)
            .pitch(-12.0, 0.0, -12.0)
            .roll(-3.0, BIG, R2, R16, 3.0)
            .air(-18.0, WIND)
            .cut(LOW, [180.0, 6000.0, 150.0], 0.15)
            .set(&[(CHORD, 1.0), (GROW, 18.0), (ROLL_RING, 0.55)])
            .back(-6.0, GONG, 4.0)
            .hall(2.0, 3.4, 0.24)
            .named(b, "Trailer, eight bars", -3.2),
        s().way(BARS16, ON_BAR, NONE)
            .tone(-5.0, SAWS, 7.0, 30.0)
            .pitch(-24.0, 0.0, -24.0)
            .air(-12.0, WHITE)
            .cut(LOW, [160.0, 17_000.0, 160.0], 0.3)
            .roll(-7.0, KICK, R4, R32, 9.0)
            .set(&[(GROW, 18.0), (BOW, 0.2), (GAP_LEN, 3.0)])
            .back(-9.0, CYMBAL, 3.0)
            .named(b, "Main stage, sixteen bars", 0.0),
        s().way(BARS2, ON_BAR, NONE)
            .roll(-1.0, HAT, R16, R64, 0.0)
            .tone(-9.0, SINES, 2.0, 10.0)
            .pitch(-12.0, 12.0, -12.0)
            .set(&[(GROW, 14.0), (ROLL_EVEN, 1.0), (ROLL_RING, 0.3), (FILTER, 0.0)])
            .named(b, "Hats that hurry", 2.8),
    ]);

    let b = "Falls";
    out.extend([
        // 18
        s().way(NONE, FREE, BARS4)
            .tone(-3.0, SAWS, 7.0, 26.0)
            .pitch(0.0, 0.0, -36.0)
            .air(-8.0, WHITE)
            .cut(LOW, [300.0, 12_000.0, 140.0], 0.25)
            .set(&[(FALL_BOW, -0.3), (GROW, 26.0)])
            .hall(2.0, 2.6, 0.18)
            .named(b, "Everything sinks", 2.6),
        s().way(NONE, FREE, BARS2)
            .tone(-1.0, SWARM, 4.0, 14.0)
            .pitch(0.0, 7.0, -29.0)
            .air(-12.0, TURBINE)
            .cut(LOW, [300.0, 5000.0, 300.0], 0.3)
            .set(&[(FALL_BOW, 0.3), (GROW, 18.0), (PAN_FROM, -0.6), (PAN_TO, 0.6)])
            .named(b, "Plane goes down", -2.2),
        s().way(NONE, FREE, BARS2)
            .air(1.0, STEAM)
            .cut(LOW, [300.0, 14_000.0, 700.0], 0.1)
            .set(&[(JET, 0.6), (JET_BACK, 0.7), (GROW, 30.0), (FALL_BOW, -0.5)])
            .named(b, "Steam lets go", 8.4),
        s().way(NONE, FREE, BARS4)
            .air(-1.0, WHITE)
            .cut(LOW, [300.0, 16_000.0, 220.0], 0.12)
            .set(&[(GROW, 30.0), (FALL_BOW, -0.6)])
            .hall(2.0, 3.0, 0.2)
            .named(b, "Four bars of relief", 5.9),
        s().way(NONE, FREE, BAR1)
            .tone(0.0, SAWS, 6.0, 9.0)
            .pitch(0.0, 0.0, -48.0)
            .cut(LOW, [300.0, 7000.0, 120.0], 0.1)
            .set(&[(CHORD, 7.0), (FALL_BOW, 0.35), (GROW, 16.0)])
            .named(b, "Record runs out", 0.0),
        s().way(NONE, FREE, BARS2)
            .tone(0.0, SINES, 3.0, 40.0)
            .pitch(0.0, 36.0, -12.0)
            .siren(12.0, 3.0, 1.5, 9.0)
            .set(&[(FILTER, 0.0), (GROW, 18.0)])
            .echo(8.0, 0.5, 0.3)
            .named(b, "Laser rain", -2.4),
        s().way(NONE, FREE, BARS8)
            .air(-3.0, WIND)
            .tone(-10.0, SINES, 4.0, 18.0)
            .pitch(0.0, 0.0, -12.0)
            .set(&[(CHORD, 1.0), (FILTER, 0.0), (GROW, 24.0), (FALL_BOW, -0.2)])
            .hit(-7.0, SOFT, 4.0, 0.4)
            .hall(4.0, 5.0, 0.35)
            .named(b, "Dust settles, eight bars", 0.0),
    ]);

    let b = "Sweeps";
    out.extend([
        // 25
        s().way(BEAT, ON_BEAT, HALF).air(2.0, WHITE).cut(BAND, [400.0, 5000.0, 700.0], 0.3).set(&[(GROW, 34.0), (BOW, 0.25)]).named(
            b,
            "Short whoosh",
            0.0,
        ),
        s().way(BEATS2, ON_BEAT, BEATS2)
            .air(1.0, WIND)
            .cut(BAND, [300.0, 3600.0, 300.0], 0.35)
            .set(&[(GROW, 32.0), (PAN_FROM, -1.0), (PAN_TO, 1.0), (WIDE, 0.0)])
            .named(b, "Whoosh, left to right", -1.5),
        s().way(BAR1, ON_BAR, BAR1).air(-1.0, WHITE).cut(LOW, [220.0, 14_000.0, 220.0], 0.2).set(&[(GROW, 30.0)]).named(b, "Curtain", 2.9),
        s().way(BARS2, ON_BAR, BARS2)
            .air(-1.0, WHITE)
            .cut(LOW, [6000.0, 12_000.0, 6000.0], 0.0)
            .set(&[(JET, 1.0), (JET_BACK, 0.9), (GROW, 20.0)])
            .named(b, "Jet through the mix", 0.0),
        s().way(HALF, ON_BEAT, BEAT).air(3.0, WIND).set(&[(FILTER, 0.0), (GROW, 30.0)]).named(b, "One beat of wind", 0.0),
        s().way(BEATS2, ON_BEAT, BAR1)
            .tone(-4.0, METAL, 5.0, 60.0)
            .pitch(-10.0, -10.0, -15.0)
            .air(-3.0, TURBINE)
            .cut(LOW, [500.0, 7000.0, 300.0], 0.1)
            .set(&[(PAN_FROM, -1.0), (PAN_TO, 1.0), (GROW, 28.0), (CHORD, 5.0), (FALL_BOW, -0.4), (CHOP, 4.0), (CHOP_DEPTH, 0.35)])
            .named(b, "Passing train", 0.9),
    ]);

    let b = "Hits";
    out.extend([
        // 31
        s().way(NONE, FREE, NONE).hit(1.0, DEEP, 1.6, 0.5).named(b, "Deep hit", -4.0),
        s().way(NONE, FREE, NONE).hit(0.0, DEEP, 1.2, 0.6).hall(4.0, 8.0, 0.45).named(b, "Hit with a long hall", -2.2),
        s().way(NONE, FREE, NONE).hit(2.0, DOOR, 2.2, 0.45).hall(5.0, 3.0, 0.3).named(b, "Door of a bunker", -1.5),
        s().way(NONE, FREE, NONE).hit(-2.0, THUNDER, 5.0, 0.4).sub(-3.0, 18.0, 1.2, 8.0).hall(5.0, 6.0, 0.25).named(
            b,
            "Boom, eight seconds",
            -2.4,
        ),
        s().way(NONE, FREE, NONE).hit(2.0, IRON, 2.4, 0.55).hall(2.0, 2.2, 0.2).named(b, "Metal on metal", -1.5),
        s().way(NONE, FREE, NONE).hit(1.0, GLASS, 1.6, 0.55).sub(-3.0, 12.0, 0.25, 1.8).hall(1.0, 1.6, 0.18).named(
            b,
            "Glass and sub",
            -3.1,
        ),
        s().way(NONE, FREE, NONE).hit(1.0, BLAST, 3.2, 0.55).sub(-6.0, 7.0, 0.4, 3.0).hall(2.0, 4.0, 0.24).named(b, "Trailer blast", -4.5),
        s().way(NONE, FREE, NONE).hit(1.0, BLAST2, 5.0, 0.42).sub(-7.0, 5.0, 0.4, 4.5).hall(4.0, 5.0, 0.28).named(
            b,
            "Blast, two notes",
            -4.0,
        ),
        s().way(NONE, FREE, NONE).hit(1.0, SOFT, 2.6, 0.45).hall(2.0, 3.5, 0.3).named(b, "Soft landing", -3.3),
        s().way(NONE, FREE, NONE).hit(1.0, DRUM_, 2.4, 0.5).hall(5.0, 4.5, 0.34).named(b, "Giant drum in a cave", 1.0),
        s().way(NONE, FREE, NONE).hit(1.0, CRASH, 3.4, 0.5).named(b, "Crash on the one", -3.0),
        s().way(NONE, FREE, NONE).hit(1.0, MACHINE, 2.4, 0.5).hall(3.0, 2.4, 0.22).named(b, "Machine falls down", -3.7),
    ]);

    let b = "Backwards";
    out.extend([
        // 43
        s().way(BAR1, ON_BAR, NONE).back(3.0, CYMBAL, 5.0).named(b, "Backwards cymbal, one bar", -4.3),
        s().way(BARS2, ON_BAR, NONE).back(3.0, WIRE, 5.0).hall(2.0, 2.5, 0.2).named(b, "Backwards piano wire", -2.4),
        s().way(BEATS2, ON_BAR, NONE)
            .back(4.0, CYMBAL, 5.0)
            .roll(-6.0, SNARE, R16, R32, 3.0)
            .set(&[(GAP_LEN, 4.0), (GROW, 20.0), (BACK_SLOW, 0.8)])
            .named(b, "Suck and stop", -5.9),
    ]);

    let b = "Low end";
    out.extend([
        // 46
        s().way(NONE, FREE, NONE).sub(1.0, 24.0, 1.4, 3.5).set(&[(SUB_HEAT, 0.2)]).named(b, "Sub drop, two octaves", -3.6),
        s().way(NONE, FREE, NONE).sub(1.0, 19.0, 0.55, 0.9).set(&[(SUB_HEAT, 0.75)]).named(b, "Sub drop, short and warm", 0.9),
        s().way(NONE, FREE, NONE)
            .sub(1.0, 14.0, 5.0, 9.0)
            .set(&[(SUB_KEY, 0.0), (SUB_HZ, 26.0), (SUB_HEAT, 0.35)])
            .hall(5.0, 4.0, 0.12)
            .named(b, "The floor gives way", -3.9),
        s().way(NONE, FREE, NONE)
            .sub(0.0, 48.0, 0.5, 2.6)
            .set(&[(SUB_HEAT, 0.9)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.35)])
            .named(b, "Dive from four octaves", 0.7),
    ]);

    // From here on the order is no longer by bank: later sounds are added behind.
    out.extend([
        // 50
        s().way(BAR1, ON_BAR, NONE).back(4.0, BREATH, 5.0).set(&[(BACK_SLOW, 1.2)]).named("Backwards", "Breath in", 0.7),
        s().way(BARS2, ON_BAR, NONE).back(3.0, BELLS, 5.0).hall(4.0, 4.0, 0.3).named("Backwards", "Bells return", -5.7),
        s().way(BAR1, ON_BAR, NONE).back(4.0, GLASSES, 5.0).set(&[(BACK_SLOW, 1.6)]).hall(3.0, 2.0, 0.2).named(
            "Backwards",
            "Glass puts itself together",
            -5.6,
        ),
        s().way(BARS4, ON_BAR, NONE).back(3.0, GONG, 5.0).set(&[(BACK_SLOW, 2.2)]).hit(-4.0, DRUM_, 3.0, 0.4).hall(5.0, 5.0, 0.25).named(
            "Backwards",
            "Gong, and then it strikes",
            -3.0,
        ),
        // For styles of music.
        s().way(BARS4, ON_BAR, NONE)
            .tone(-1.0, SAWS, 3.0, 34.0)
            .pitch(-12.0, -12.0, -24.0)
            .roll(-4.0, SNARE, R4, R32, 5.0)
            .cut(NOTCH, [300.0, 5200.0, 300.0], 0.5)
            .set(&[(GROW, 12.0), (DIRT, 0.5), (GAP_LEN, 4.0)])
            .siren(0.6, 0.0, 0.4, 3.0)
            .sub(0.0, 24.0, 0.25, 1.6)
            .hit(-3.0, DEEP, 1.0, 0.6)
            .named("Styles", "Drum and bass, the turn", -4.3),
        s().way(BARS4, ON_BAR, NONE)
            .tone(-2.0, TORN, 5.0, 28.0)
            .pitch(-12.0, 12.0, 0.0)
            .roll(-2.0, SNARE, R4, R32, 9.0)
            .set(&[(GROW, 16.0), (DIRT, 0.4), (GAP_LEN, 5.0), (FILTER, 0.0), (CHOP, 4.0), (CHOP_DEPTH, 0.6)])
            .sub(1.0, 30.0, 0.3, 2.0)
            .hit(-3.0, MACHINE, 1.6, 0.6)
            .named("Styles", "Half time, before the growl", -6.3),
        s().way(BARS2, ON_BAR, NONE)
            .roll(0.0, HAT, R8, R64, 7.0)
            .tone(-7.0, SINES, 1.0, 0.0)
            .pitch(-12.0, 0.0, -24.0)
            .set(&[(GROW, 9.0), (GAP_LEN, 4.0), (ROLL_RING, 0.25), (FILTER, 0.0)])
            .sub(1.0, 24.0, 0.5, 2.8)
            .named("Styles", "Trap, hats and then the floor", -3.2),
        s().way(BARS4, ON_BAR, BARS2)
            .tone(-1.0, SAWS, 7.0, 32.0)
            .pitch(-12.0, 0.0, -5.0)
            .cut(LOW, [300.0, 14_000.0, 250.0], 0.2)
            .roll(-6.0, CLAPS, R4, R16, 2.0)
            .set(&[(CHORD, 3.0), (GROW, 16.0), (STEP, 5.0), (CHOP, 4.0), (CHOP_DEPTH, 0.75), (WIDE, 0.9)])
            .hit(-6.0, CRASH, 2.4, 0.6)
            .sub(-3.0, 12.0, 0.2, 1.4)
            .hall(3.0, 1.8, 0.2)
            .named("Styles", "Chords that open, future", -1.2),
        s().way(BARS8, ON_BAR, NONE)
            .tone(-3.0, TORN, 1.0, 0.0)
            .pitch(-24.0, -24.0, -24.0)
            .cut(LOW, [250.0, 9000.0, 250.0], 0.75)
            .roll(-8.0, RIM, R8, R16T, 0.0)
            .set(&[(GROW, 10.0), (CHOP, 4.0), (CHOP_DEPTH, 1.0)])
            .echo(8.0, 0.45, 0.22)
            .named("Styles", "Techno, the tunnel", 4.3),
        s().way(BARS8, ON_BAR, NONE)
            .tone(-2.0, SAWS, 7.0, 26.0)
            .pitch(-12.0, 0.0, -12.0)
            .cut(LOW, [220.0, 16_000.0, 300.0], 0.25)
            .roll(-6.0, SNARE, R4, R32, 5.0)
            .air(-13.0, WHITE)
            .set(&[(CHORD, 4.0), (GROW, 20.0), (CHOP, 4.0), (CHOP_DEPTH, 0.5)])
            .back(-8.0, CYMBAL, 3.0)
            .echo(8.0, 0.4, 0.18)
            .hall(2.0, 2.4, 0.18)
            .named("Styles", "Trance, hands in the air", 0.0),
        s().way(BARS2, ON_BAR, NONE)
            .tone(-3.0, SINES, 1.0, 0.0)
            .pitch(-24.0, 24.0, 0.0)
            .siren(12.0, 3.0, 4.0, 32.0)
            .roll(-3.0, KICK, R8, R32, 12.0)
            .set(&[(GROW, 14.0), (FILTER, 0.0), (DIRT, 0.4)])
            .named("Styles", "Hard dance, zaps", -3.0),
        s().way(BARS8, ON_BAR, BARS8)
            .tone(-4.0, SINES, 6.0, 12.0)
            .pitch(-12.0, 0.0, -12.0)
            .air(-14.0, WIND)
            .set(&[(CHORD, 1.0), (FILTER, 0.0), (GROW, 26.0), (BOW, 0.1)])
            .hall(4.0, 9.0, 0.45)
            .named("Styles", "Dawn, for quiet music", -1.2),
        s().way(BARS4, ON_BAR, NONE)
            .roll(1.0, TIMP, R8, R32, 0.0)
            .back(-3.0, CYMBAL, 3.0)
            .set(&[(GROW, 22.0), (ROLL_RING, 0.4)])
            .hit(-3.0, DRUM_, 2.6, 0.5)
            .hall(2.0, 3.0, 0.3)
            .named("Styles", "Orchestra, the roll before", -1.1),
        s().way(BAR1, ON_BAR, NONE).roll(-1.0, BLIP, R16, R32, 24.0).set(&[(GROW, 8.0), (ROLL_RING, 0.4)]).echo(10.0, 0.4, 0.25).named(
            "Styles",
            "Level complete",
            5.4,
        ),
        s().way(BARS2, ON_BAR, NONE)
            .roll(0.0, ANVIL, R4, R16, 0.0)
            .tone(-8.0, METAL, 3.0, 50.0)
            .pitch(-24.0, -19.0, -24.0)
            .air(-9.0, GRIT)
            .set(&[(GROW, 12.0), (DIRT, 0.6)])
            .hit(0.0, DOOR, 2.0, 0.6)
            .hall(5.0, 2.6, 0.2)
            .named("Styles", "Foundry", 0.0),
        s().way(BARS4, ON_BAR, NONE)
            .air(-2.0, WHISTLE)
            .tone(-12.0, SINES, 3.0, 20.0)
            .pitch(0.0, 12.0, 0.0)
            .set(&[(FILTER, 0.0), (GROW, 24.0), (CHORD, 6.0), (BOW, 0.3)])
            .hall(5.0, 6.0, 0.4)
            .named("Styles", "Horror, behind the door", 6.0),
        // Played by hand.
        s().way(BARS2, ON_BEAT, BAR1)
            .tone(-4.0, SAWS, 7.0, 24.0)
            .pitch(-24.0, 0.0, -24.0)
            .air(-10.0, WHITE)
            .cut(LOW, [300.0, 13_000.0, 200.0], 0.3)
            .roll(-9.0, SNARE, R8, R32, 5.0)
            .set(&[(ENDS_LIKE, 2.0), (GROW, 18.0)])
            .hit(-3.0, CRASH, 2.6, 0.5)
            .sub(-3.0, 24.0, 0.35, 1.8)
            .named("By hand", "Hold it, then let go", -2.9),
        s().way(BARS4, FREE, NONE)
            .tone(-3.0, SAWS, 7.0, 30.0)
            .pitch(-24.0, 12.0, -24.0)
            .air(-9.0, WHITE)
            .cut(LOW, [250.0, 15_000.0, 200.0], 0.35)
            .set(&[(ENDS_LIKE, 3.0), (GROW, 14.0), (JET, 0.3)])
            .hit(-2.0, DEEP, 1.8, 0.6)
            .sub(-3.0, 24.0, 0.35, 1.8)
            .named("By hand", "The wheel is the lift", -4.7),
        s().tone(-4.0, SAWS, 7.0, 22.0)
            .way(BARS2, ON_BAR, NONE)
            .pitch(-24.0, 0.0, -24.0)
            .air(-10.0, WHITE)
            .cut(LOW, [300.0, 14_000.0, 200.0], 0.25)
            .set(&[(KEY_MODE, 1.0), (GROW, 20.0)])
            .hit(-3.0, CRASH, 2.6, 0.5)
            .named("By hand", "The key is the length", 0.8),
    ]);
    out.extend([
        s().hall(2.0, 2.0, 0.12).keys("House, twelve keys", HOUSE),
        s().hall(4.0, 4.5, 0.26).keys("Film, twelve keys", FILM),
        s().hall(1.0, 1.4, 0.12).keys("Hard dance, twelve keys", HARD),
        s().hall(0.0, 0.9, 0.10).keys("Street, twelve keys", STREET),
    ]);
    out
}

//! The ensembles of Palmwright, each with a groove that suits it.

use super::P::{self, *};
use super::grooves::{self, CLAP, DEEP, Groove, HIGH, LEAD, MORE, SECOND, SEEDS, TABLES, WOOD};
use super::hands::{
    AGOGO, BAYAN, BLOCK, BONGO, CAJON, CLAVES, CONGA, DJEMBE, FRAME, GOBLET, GUIRO, LOW, PALMS, POT, SHAKER, TABLA, TAMBOURINE, TRIANGLE,
};
use super::{K, place};
use wright_core::Preset;
use wright_core::common::C;

#[derive(Clone)]
struct Group(Vec<(usize, f32)>, Vec<(C, f32)>);

impl Group {
    /// Tuning, ring, tone, air or seeds, level, side.
    fn p(mut self, lane: usize, kind: f32, [tune, ring, tone, extra, gain, side]: [f32; 6]) -> Self {
        for (k, x) in
            [(K::KIND, kind), (K::TUNE, tune), (K::RING, ring), (K::TONE, tone), (K::EXTRA, extra), (K::GAIN, gain), (K::SIDE, side)]
        {
            self.0.push((place(lane, k), x));
        }
        self
    }
    fn hand(mut self, lane: usize, hard: f32) -> Self {
        self.0.push((place(lane, K::HAND), hard));
        self
    }
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all.iter().map(|(p, x)| (*p as usize, *x)));
        self
    }
    fn fx(mut self, all: &[(C, f32)]) -> Self {
        self.1.extend(all);
        self
    }
    fn room(self, mix: f32, decay: f32) -> Self {
        self.fx(&[(C::REVERB, 1.0), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay)])
    }
    fn named(self, groove: &str, bank: &str, name: &str, level: f32) -> Preset {
        let g = grooves::find(groove);
        debug_assert_eq!(g.name, groove);
        let [a, b] = grooves::tables(g);
        let all = self.set(&[(LEVEL, level)]);
        Preset::new(bank, name).with(&all.0).fx(super::ALL_DEFS.len(), &all.1).array(TABLES[0], a).array(TABLES[1], b)
    }
}

/// Two congas, bongos, clave, maracas, guiro.
fn cuban() -> Group {
    Group(vec![], vec![])
        .p(LEAD, CONGA, [1.0, 0.50, 0.50, 0.5, 0.0, -0.10])
        .p(SECOND, CONGA, [-5.0, 0.55, 0.45, 0.6, 0.0, 0.25])
        .p(HIGH, BONGO, [0.0, 0.50, 0.55, 0.5, -3.0, -0.45])
        .p(DEEP, CAJON, [-3.0, 0.5, 0.40, 0.2, -3.0, 0.0])
        .p(WOOD, CLAVES, [0.0, 0.5, 0.5, 0.5, -8.0, 0.5])
        .p(SEEDS, SHAKER, [2.0, 0.40, 0.55, 0.5, -10.0, -0.6])
        .p(CLAP, BLOCK, [0.0, 0.5, 0.5, 0.5, -8.0, 0.6])
        .p(MORE, GUIRO, [0.0, 0.5, 0.5, 0.5, -9.0, -0.7])
}
/// Surdo, pandeiro, agogo, ganza, small drums.
fn brazil() -> Group {
    Group(vec![], vec![])
        .p(LEAD, FRAME, [16.0, 0.35, 0.60, 0.75, 0.0, -0.15])
        .p(SECOND, CONGA, [-8.0, 0.40, 0.40, 0.4, -3.0, 0.3])
        .p(HIGH, BONGO, [5.0, 0.35, 0.65, 0.5, -5.0, 0.45])
        .p(DEEP, LOW, [0.0, 0.50, 0.45, 0.5, 0.0, 0.0])
        .p(WOOD, AGOGO, [0.0, 0.45, 0.50, 0.5, -10.0, 0.55])
        .p(SEEDS, SHAKER, [4.0, 0.35, 0.65, 0.6, -10.0, -0.6])
        .p(CLAP, TAMBOURINE, [2.0, 0.40, 0.55, 0.5, -11.0, 0.7])
        .p(MORE, TRIANGLE, [0.0, 0.40, 0.45, 0.5, -14.0, -0.7])
}
/// Djembes, dunun with bell, seeds.
fn mande() -> Group {
    Group(vec![], vec![])
        .p(LEAD, DJEMBE, [3.0, 0.50, 0.60, 0.45, 0.0, -0.10])
        .p(SECOND, DJEMBE, [-2.0, 0.55, 0.50, 0.6, -2.0, 0.35])
        .p(HIGH, DJEMBE, [7.0, 0.40, 0.65, 0.3, -4.0, -0.45])
        .p(DEEP, LOW, [4.0, 0.45, 0.50, 0.5, 0.0, 0.05])
        .p(WOOD, AGOGO, [5.0, 0.35, 0.55, 0.5, -11.0, 0.5])
        .p(SEEDS, SHAKER, [-4.0, 0.60, 0.45, 0.4, -9.0, -0.6])
        .p(CLAP, PALMS, [0.0, 0.5, 0.5, 0.5, -9.0, 0.65])
        .p(MORE, BLOCK, [-5.0, 0.5, 0.45, 0.5, -9.0, -0.7])
}
/// Goblet drum, frame drums, ring tambourine, finger cymbals.
fn levant() -> Group {
    Group(vec![], vec![])
        .p(LEAD, GOBLET, [0.0, 0.50, 0.60, 0.5, 0.0, -0.05])
        .p(SECOND, FRAME, [5.0, 0.45, 0.45, 0.1, -2.0, 0.35])
        .p(HIGH, GOBLET, [5.0, 0.40, 0.70, 0.3, -5.0, -0.45])
        .p(DEEP, FRAME, [-3.0, 0.60, 0.35, 0.0, -1.0, 0.1])
        .p(WOOD, AGOGO, [19.0, 0.55, 0.60, 0.5, -13.0, 0.55])
        .p(SEEDS, SHAKER, [6.0, 0.30, 0.60, 0.5, -12.0, -0.6])
        .p(CLAP, TAMBOURINE, [0.0, 0.45, 0.50, 0.55, -9.0, 0.55])
        .p(MORE, PALMS, [0.0, 0.5, 0.5, 0.5, -9.0, -0.65])
}
/// Tabla, a drone of bells, tambourine.
fn india() -> Group {
    Group(vec![], vec![])
        .p(LEAD, TABLA, [0.0, 0.55, 0.50, 0.4, 0.0, 0.12])
        .p(SECOND, BAYAN, [0.0, 0.55, 0.45, 0.5, 0.0, -0.15])
        .p(HIGH, TABLA, [7.0, 0.50, 0.55, 0.4, -5.0, 0.4])
        .p(DEEP, LOW, [3.0, 0.40, 0.55, 0.5, -1.0, 0.0])
        .p(WOOD, BLOCK, [3.0, 0.5, 0.5, 0.5, -9.0, 0.5])
        .p(SEEDS, SHAKER, [5.0, 0.30, 0.60, 0.5, -12.0, -0.6])
        .p(CLAP, TAMBOURINE, [4.0, 0.55, 0.45, 0.4, -12.0, 0.6])
        .p(MORE, TRIANGLE, [7.0, 0.55, 0.45, 0.5, -12.0, -0.5])
}
/// Cajon, palms, snaps, shaker.
fn spain() -> Group {
    Group(vec![], vec![])
        .p(LEAD, CAJON, [0.0, 0.50, 0.55, 0.55, 0.0, 0.0])
        .p(SECOND, CAJON, [-4.0, 0.50, 0.45, 0.3, -3.0, 0.35])
        .p(HIGH, PALMS, [3.0, 0.5, 0.6, 0.5, -7.0, -0.5])
        .p(DEEP, CAJON, [-7.0, 0.55, 0.40, 0.1, -2.0, 0.0])
        .p(WOOD, BLOCK, [0.0, 0.5, 0.5, 0.5, -9.0, 0.5])
        .p(SEEDS, SHAKER, [0.0, 0.50, 0.50, 0.5, -10.0, -0.6])
        .p(CLAP, PALMS, [0.0, 0.5, 0.5, 0.5, -6.0, 0.45])
        .p(MORE, TAMBOURINE, [0.0, 0.5, 0.5, 0.5, -11.0, -0.65])
}

pub fn all() -> Vec<Preset> {
    let mut out = Vec::new();
    let b = "Caribbean";
    out.extend([
        cuban().set(&[(CLAVE_KIND, 0.0)]).room(0.08, 1.2).named("Tumbao", b, "Saturday on the corner", 10.1),
        cuban().p(DEEP, CAJON, [-3.0, 0.5, 0.4, 0.1, -2.0, 0.0]).p(MORE, AGOGO, [-3.0, 0.3, 0.45, 0.5, -11.0, -0.6]).room(0.1, 1.4).named(
            "Son montuno",
            b,
            "From the hills",
            10.9,
        ),
        cuban()
            .p(LEAD, CAJON, [2.0, 0.45, 0.6, 0.2, 0.0, -0.1])
            .p(SECOND, CAJON, [-3.0, 0.5, 0.5, 0.1, -1.0, 0.3])
            .p(DEEP, CAJON, [-9.0, 0.6, 0.35, 0.0, 0.0, 0.0])
            .p(CLAP, BLOCK, [-3.0, 0.5, 0.5, 0.5, -7.0, 0.6])
            .named("Guaguanco", b, "Boxes in the harbour", 10.9),
        cuban().p(LEAD, CONGA, [4.0, 0.45, 0.6, 0.4, 0.0, -0.1]).p(SEEDS, SHAKER, [-3.0, 0.6, 0.4, 0.4, -9.0, -0.6]).room(0.08, 1.2).named(
            "Columbia",
            b,
            "Six against four",
            8.5,
        ),
        cuban()
            .p(WOOD, AGOGO, [-6.0, 0.35, 0.45, 0.5, -9.0, 0.5])
            .p(DEEP, CONGA, [-12.0, 0.7, 0.35, 0.8, 0.0, 0.0])
            .p(SEEDS, SHAKER, [-5.0, 0.7, 0.4, 0.3, -9.0, -0.6])
            .room(0.14, 2.0)
            .named("Bembe", b, "Gourds and an iron hoe", 7.2),
        cuban().p(WOOD, AGOGO, [2.0, 0.3, 0.5, 0.5, -11.0, 0.5]).set(&[(HUMAN, 0.2)]).named("Cha-cha", b, "Polished floor", 10.5),
        cuban().p(HIGH, BONGO, [-2.0, 0.55, 0.45, 0.5, 0.0, -0.3]).set(&[(FORCE, 0.4), (HUMAN, 0.4)]).room(0.16, 1.8).named(
            "Bolero",
            b,
            "Late and slow",
            10.5,
        ),
        cuban().p(LEAD, CONGA, [3.0, 0.4, 0.65, 0.4, 0.0, -0.2]).p(DEEP, LOW, [3.0, 0.4, 0.5, 0.5, -1.0, 0.0]).set(&[(PRESS, 0.35)]).named(
            "Mozambique",
            b,
            "Carnival truck",
            7.3,
        ),
        cuban()
            .p(LEAD, CONGA, [-3.0, 0.4, 0.45, 0.9, 0.0, -0.1])
            .p(SECOND, CONGA, [-8.0, 0.5, 0.4, 1.0, 0.0, 0.3])
            .p(SEEDS, SHAKER, [-6.0, 0.6, 0.4, 0.2, -8.0, -0.6])
            .room(0.1, 1.5)
            .named("Bomba", b, "Barrels by the sea", 8.1),
        cuban()
            .p(LEAD, FRAME, [19.0, 0.25, 0.65, 0.0, 0.0, 0.0])
            .p(DEEP, LOW, [6.0, 0.3, 0.5, 0.5, -1.0, 0.0])
            .p(MORE, GUIRO, [9.0, 0.6, 0.7, 0.5, -7.0, -0.4])
            .named("Merengue", b, "Metal grater", 7.7),
        cuban()
            .p(DEEP, LOW, [-3.0, 0.4, 0.35, 0.5, 0.0, 0.0])
            .p(CLAP, BLOCK, [4.0, 0.4, 0.5, 0.5, -8.0, 0.5])
            .set(&[(SWING, 0.56)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_KIND, 1.0), (C::DELAY_MIX, 0.18)])
            .named("Reggae hands", b, "Under the breadfruit tree", 8.2),
        cuban()
            .p(LEAD, CONGA, [-2.0, 0.55, 0.4, 0.6, 0.0, 0.0])
            .p(DEEP, LOW, [-5.0, 0.7, 0.3, 0.5, 0.0, 0.0])
            .set(&[(HUMAN, 0.45)])
            .room(0.2, 2.6)
            .named("Nyabinghi", b, "Heart beat", 7.6),
    ]);
    let b = "Brazil";
    out.extend([
        brazil().room(0.08, 1.2).named("Samba", b, "Down the stairs", 8.0),
        brazil().p(LEAD, FRAME, [14.0, 0.3, 0.55, 0.9, 0.0, 0.0]).p(CLAP, PALMS, [0.0, 0.5, 0.5, 0.5, -9.0, 0.5]).named(
            "Partido alto",
            b,
            "Round the kitchen table",
            8.2,
        ),
        brazil()
            .p(LEAD, BLOCK, [-3.0, 0.4, 0.4, 0.5, -8.0, 0.3])
            .p(DEEP, LOW, [2.0, 0.25, 0.3, 0.5, -3.0, 0.0])
            .p(WOOD, CLAVES, [-5.0, 0.4, 0.35, 0.5, -10.0, 0.4])
            .set(&[(FORCE, 0.35), (GHOST, 0.0)])
            .room(0.14, 1.4)
            .named("Bossa nova", b, "Window to the bay", 12.1),
        brazil()
            .p(DEEP, LOW, [5.0, 0.4, 0.55, 0.5, 0.0, 0.0])
            .p(MORE, TRIANGLE, [0.0, 0.35, 0.5, 0.5, -9.0, -0.4])
            .p(LEAD, FRAME, [13.0, 0.3, 0.5, 0.8, -2.0, 0.2])
            .named("Baiao", b, "Dry north-east", 7.5),
        brazil()
            .p(LEAD, CONGA, [2.0, 0.4, 0.6, 0.5, 0.0, -0.2])
            .p(SECOND, CONGA, [-4.0, 0.5, 0.45, 0.6, -1.0, 0.3])
            .p(WOOD, CLAVES, [-9.0, 0.6, 0.4, 0.5, -5.0, 0.5])
            .set(&[(FORCE, 0.8)])
            .named("Maculele", b, "Sticks and cane", 6.1),
        brazil()
            .p(LEAD, CONGA, [3.0, 0.5, 0.5, 0.5, 0.0, -0.15])
            .p(SECOND, CONGA, [-3.0, 0.55, 0.45, 0.6, -1.0, 0.25])
            .p(DEEP, CONGA, [-9.0, 0.6, 0.35, 0.8, 0.0, 0.0])
            .p(WOOD, AGOGO, [0.0, 0.5, 0.55, 0.5, -8.0, 0.4])
            .room(0.12, 1.6)
            .named("Ijexa", b, "White clothes on Friday", 6.3),
        brazil()
            .p(LEAD, LOW, [14.0, 0.25, 0.75, 0.5, -1.0, -0.4])
            .p(HIGH, BONGO, [7.0, 0.25, 0.8, 0.5, -3.0, 0.5])
            .p(SECOND, LOW, [6.0, 0.4, 0.5, 0.5, 0.0, 0.3])
            .set(&[(PRESS, 0.35), (SWING, 0.54)])
            .room(0.12, 1.8)
            .named("Samba reggae", b, "Forty drums uphill", 6.8),
        brazil()
            .p(LEAD, POT, [0.0, 0.5, 0.5, 0.6, 0.0, 0.0])
            .p(DEEP, POT, [-5.0, 0.6, 0.35, 0.9, -1.0, 0.0])
            .p(HIGH, POT, [6.0, 0.4, 0.6, 0.4, -4.0, 0.4])
            .set(&[(FORCE, 0.4)])
            .room(0.18, 2.2)
            .named("Bossa nova", b, "Clay and rain", 2.5),
    ]);
    let b = "The Andes and the south";
    out.extend([
        spain().p(LEAD, CAJON, [0.0, 0.45, 0.55, 0.0, 0.0, 0.0]).p(WOOD, BLOCK, [-7.0, 0.6, 0.35, 0.5, -7.0, 0.4]).named(
            "Festejo",
            b,
            "Box without wires",
            13.4,
        ),
        spain()
            .p(LEAD, CAJON, [-3.0, 0.55, 0.45, 0.0, 0.0, 0.0])
            .p(WOOD, AGOGO, [-5.0, 0.4, 0.35, 0.5, -12.0, 0.4])
            .set(&[(HUMAN, 0.45), (FORCE, 0.5)])
            .room(0.14, 1.8)
            .named("Lando", b, "Slow hips", 15.9),
        cuban()
            .p(LEAD, CONGA, [-1.0, 0.4, 0.55, 0.5, 0.0, 0.1])
            .p(DEEP, LOW, [5.0, 0.45, 0.5, 0.5, -1.0, 0.0])
            .p(SEEDS, SHAKER, [-2.0, 0.7, 0.45, 0.6, -7.0, -0.4])
            .named("Cumbia", b, "River boat", 5.6),
        cuban()
            .p(LEAD, CONGA, [2.0, 0.45, 0.5, 0.9, 0.0, -0.2])
            .p(SECOND, CONGA, [-4.0, 0.5, 0.45, 1.0, -1.0, 0.3])
            .p(DEEP, LOW, [2.0, 0.5, 0.45, 0.5, 0.0, 0.0])
            .p(WOOD, BLOCK, [5.0, 0.6, 0.6, 0.5, -7.0, 0.5])
            .room(0.12, 1.6)
            .named("Currulao", b, "Mangrove coast", 7.3),
        mande()
            .p(LEAD, CONGA, [0.0, 0.4, 0.55, 0.7, 0.0, -0.1])
            .p(HIGH, CONGA, [8.0, 0.35, 0.65, 0.4, -2.0, -0.5])
            .p(DEEP, CONGA, [-10.0, 0.6, 0.4, 1.0, 0.0, 0.3])
            .p(WOOD, CLAVES, [-12.0, 0.4, 0.4, 0.5, -7.0, 0.5])
            .room(0.1, 1.4)
            .named("Candombe", b, "Three drums in a street", 6.6),
        levant().p(DEEP, LOW, [-2.0, 0.55, 0.5, 0.5, 0.0, 0.0]).p(LEAD, FRAME, [8.0, 0.3, 0.5, 0.0, -3.0, 0.2]).named(
            "Chacarera",
            b,
            "Leather and dust",
            9.2,
        ),
    ]);
    let b = "West Africa";
    out.extend([
        mande().room(0.08, 1.2).named("Kuku", b, "Back from fishing", 6.7),
        mande().p(LEAD, DJEMBE, [5.0, 0.45, 0.7, 0.4, 0.0, 0.0]).set(&[(FORCE, 0.8)]).named("Djole", b, "Mask with a smile", 5.0),
        mande()
            .p(DEEP, LOW, [7.0, 0.35, 0.6, 0.5, 0.0, 0.1])
            .p(MORE, AGOGO, [9.0, 0.3, 0.6, 0.5, -11.0, -0.4])
            .set(&[(FORCE, 0.75)])
            .named("Soli", b, "Running ground", 7.5),
        mande().p(DEEP, LOW, [-1.0, 0.55, 0.45, 0.5, 1.0, 0.0]).p(LEAD, DJEMBE, [2.0, 0.55, 0.55, 0.6, 0.0, 0.0]).room(0.12, 1.8).named(
            "Dununba",
            b,
            "Strong men's dance",
            6.2,
        ),
        mande()
            .p(LEAD, CONGA, [-2.0, 0.5, 0.5, 0.8, 0.0, -0.15])
            .p(SECOND, CONGA, [3.0, 0.45, 0.55, 0.6, -1.0, 0.35])
            .p(WOOD, AGOGO, [-3.0, 0.35, 0.4, 0.5, -10.0, 0.5])
            .named("Kpanlogo", b, "Beach at Accra", 6.6),
        mande()
            .p(LEAD, CONGA, [4.0, 0.35, 0.6, 0.5, 0.0, -0.3])
            .p(SECOND, CONGA, [-6.0, 0.55, 0.45, 0.9, 0.0, 0.2])
            .p(WOOD, AGOGO, [-1.0, 0.45, 0.5, 0.5, -8.0, 0.3])
            .p(SEEDS, SHAKER, [-3.0, 0.55, 0.5, 0.7, -8.0, -0.6])
            .named("Gahu", b, "Two towns, one bell", 7.0),
        mande().p(LEAD, LOW, [18.0, 0.35, 0.7, 0.5, -1.0, -0.1]).p(SECOND, CONGA, [-1.0, 0.4, 0.5, 0.7, -1.0, 0.35]).room(0.14, 2.0).named(
            "Agbekor",
            b,
            "Long walk east",
            7.3,
        ),
        mande()
            .p(LEAD, POT, [2.0, 0.55, 0.55, 0.7, 0.0, 0.0])
            .p(SECOND, POT, [-4.0, 0.6, 0.45, 0.8, -1.0, 0.35])
            .p(DEEP, POT, [-9.0, 0.7, 0.3, 1.0, 0.0, 0.0])
            .p(CLAP, PALMS, [-3.0, 0.5, 0.4, 0.5, -8.0, 0.5])
            .room(0.16, 2.0)
            .named("Kpanlogo", b, "Water jars", 4.8),
    ]);
    let b = "Nile to Bosporus";
    out.extend([
        levant().room(0.08, 1.2).named("Maqsum", b, "Evening in the old town", 7.1),
        levant()
            .p(DEEP, LOW, [0.0, 0.5, 0.5, 0.5, 0.0, 0.0])
            .p(LEAD, GOBLET, [-3.0, 0.55, 0.5, 0.7, 0.0, 0.0])
            .set(&[(FORCE, 0.75)])
            .named("Saidi", b, "Dance with a cane", 5.0),
        levant().p(LEAD, GOBLET, [2.0, 0.4, 0.7, 0.4, 0.0, 0.0]).named("Malfuf", b, "Wrapped in leaves", 7.1),
        levant()
            .p(LEAD, FRAME, [2.0, 0.55, 0.45, 0.2, 0.0, 0.0])
            .p(SECOND, FRAME, [-3.0, 0.65, 0.35, 0.0, -1.0, 0.3])
            .set(&[(FORCE, 0.5), (HUMAN, 0.4)])
            .room(0.2, 2.8)
            .named("Masmoudi", b, "Courtyard with a fountain", 8.5),
        levant()
            .p(LEAD, FRAME, [6.0, 0.45, 0.55, 0.9, 0.0, 0.0])
            .p(CLAP, TAMBOURINE, [3.0, 0.4, 0.5, 0.4, -12.0, 0.5])
            .room(0.14, 1.8)
            .named("Samai", b, "Ten steps in silk", 10.9),
        levant().p(DEEP, LOW, [4.0, 0.35, 0.55, 0.5, 0.0, 0.0]).p(CLAP, AGOGO, [21.0, 0.3, 0.6, 0.5, -14.0, 0.5]).named(
            "Karsilama",
            b,
            "Wedding in nine",
            8.3,
        ),
        levant()
            .p(DEEP, LOW, [2.0, 0.4, 0.6, 0.5, 0.0, 0.0])
            .p(LEAD, GOBLET, [-1.0, 0.45, 0.65, 0.4, 0.0, 0.1])
            .set(&[(FORCE, 0.7)])
            .named("Lesnoto", b, "Seven round the square", 8.6),
        levant().p(DEEP, LOW, [3.0, 0.3, 0.65, 0.5, 0.0, 0.0]).p(LEAD, GOBLET, [4.0, 0.4, 0.7, 0.3, 0.0, 0.0]).named(
            "Kopanitsa",
            b,
            "Eleven little steps",
            8.0,
        ),
        levant()
            .p(WOOD, AGOGO, [-4.0, 0.12, 0.7, 0.5, -7.0, 0.4])
            .p(DEEP, LOW, [-4.0, 0.6, 0.35, 0.5, 0.0, 0.0])
            .p(LEAD, FRAME, [0.0, 0.5, 0.4, 0.5, -1.0, -0.2])
            .room(0.16, 2.4)
            .named("Gnawa", b, "Iron and night", 7.9),
    ]);
    let b = "India";
    out.extend([
        india().room(0.1, 1.6).named("Teental", b, "Sixteen before supper", 7.3),
        india().p(LEAD, TABLA, [2.0, 0.5, 0.55, 0.4, 0.0, 0.1]).named("Keherwa", b, "Song from the next roof", 6.0),
        india().p(LEAD, TABLA, [-2.0, 0.6, 0.45, 0.4, 0.0, 0.1]).set(&[(FORCE, 0.45), (HUMAN, 0.4)]).room(0.14, 2.0).named(
            "Dadra",
            b,
            "Swing on a tree",
            6.1,
        ),
        india().p(MORE, TRIANGLE, [12.0, 0.65, 0.35, 0.5, -10.0, -0.4]).room(0.16, 2.4).named("Rupak", b, "Seven lamps", 8.2),
        india().p(LEAD, TABLA, [5.0, 0.6, 0.5, 0.3, 0.0, 0.1]).p(SECOND, BAYAN, [3.0, 0.6, 0.45, 0.4, 0.0, -0.15]).room(0.12, 1.8).named(
            "Jhaptal",
            b,
            "Ten by the river",
            5.8,
        ),
        india()
            .p(DEEP, LOW, [7.0, 0.3, 0.75, 0.5, 1.0, 0.0])
            .p(CLAP, TAMBOURINE, [0.0, 0.5, 0.6, 0.7, -8.0, 0.5])
            .set(&[(PRESS, 0.4), (SWING, 0.58), (FORCE, 0.8)])
            .named("Bhangra", b, "Harvest", 6.3),
    ]);
    let b = "Boxes and palms";
    out.extend([
        spain().room(0.12, 1.4).named("Tangos", b, "Two chairs and a bottle", 15.7),
        spain().p(LEAD, CAJON, [2.0, 0.45, 0.6, 0.7, 0.0, 0.0]).set(&[(FORCE, 0.75)]).room(0.1, 1.2).named(
            "Buleria",
            b,
            "Twelve and a half",
            16.0,
        ),
        spain().p(LEAD, CAJON, [0.0, 0.5, 0.5, 0.8, 0.0, 0.0]).p(CLAP, PALMS, [5.0, 0.4, 0.5, 0.5, -8.0, 0.3]).named(
            "Box and brushes",
            b,
            "Song without a drummer",
            11.4,
        ),
        spain()
            .p(LEAD, DJEMBE, [0.0, 0.5, 0.5, 0.6, 0.0, 0.0])
            .p(SECOND, CAJON, [-5.0, 0.5, 0.4, 0.2, -2.0, 0.2])
            .set(&[(HUMAN, 0.5)])
            .room(0.06, 0.8)
            .named("Campfire", b, "Sparks", 9.3),
        spain()
            .p(LEAD, FRAME, [0.0, 0.7, 0.4, 0.0, 0.0, 0.0])
            .p(DEEP, FRAME, [-7.0, 0.8, 0.3, 0.0, 0.0, 0.0])
            .p(CLAP, PALMS, [-5.0, 0.6, 0.4, 0.5, -9.0, 0.5])
            .set(&[(FORCE, 0.4)])
            .room(0.3, 5.0)
            .named("Campfire", b, "Cave", 6.8),
    ]);
    let b = "Never in one room";
    out.extend([
        india()
            .p(DEEP, LOW, [-2.0, 0.6, 0.3, 0.5, 0.0, 0.0])
            .p(WOOD, POT, [0.0, 0.5, 0.5, 0.5, -4.0, 0.5])
            .p(LEAD, TABLA, [0.0, 0.7, 0.5, 0.4, 0.0, 0.1])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.22), (C::REVERB, 1.0), (C::REVERB_MIX, 0.2)])
            .named("Ijexa", b, "Tabla goes to the beach", 2.7),
        mande()
            .p(LEAD, GOBLET, [0.0, 0.5, 0.6, 0.5, 0.0, -0.1])
            .p(SECOND, TABLA, [-5.0, 0.6, 0.5, 0.4, -1.0, 0.3])
            .p(DEEP, CAJON, [-6.0, 0.6, 0.35, 0.0, 0.0, 0.0])
            .named("Gahu", b, "Lost luggage", 6.3),
        brazil()
            .hand(LEAD, 0.9)
            .p(LEAD, POT, [9.0, 0.3, 0.7, 0.3, 0.0, 0.0])
            .p(DEEP, BAYAN, [-5.0, 0.7, 0.4, 0.6, 0.0, 0.0])
            .p(SECOND, BLOCK, [-12.0, 0.7, 0.4, 0.5, -4.0, 0.3])
            .fx(&[(C::PHASER, 1.0), (C::PHASER_MIX, 0.35)])
            .named("Samba", b, "Aquarium", 3.8),
        cuban()
            .set(&[(TUNE_ALL, -9.0), (RING_ALL, 0.8), (HEAT, 0.5)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_AMOUNT, 0.35), (C::REVERB, 1.0), (C::REVERB_MIX, 0.25), (C::REVERB_DECAY, 5.0)])
            .named("Bembe", b, "Giants", 2.4),
        spain()
            .set(&[(TUNE_ALL, 10.0), (RING_ALL, -0.8), (PRESS, 0.5)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_KIND, 4.0), (C::DRIVE_AMOUNT, 0.4)])
            .named("Baiao", b, "Matchbox orchestra", 14.5),
        levant()
            .p(LEAD, BAYAN, [7.0, 0.5, 0.5, 0.5, 0.0, 0.0])
            .p(CLAP, SHAKER, [9.0, 0.2, 0.7, 0.3, -9.0, 0.5])
            .p(WOOD, TRIANGLE, [-12.0, 0.7, 0.4, 0.5, -9.0, 0.5])
            .set(&[(SPEED, 0.0)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.3), (C::DELAY_BACK, 0.5)])
            .named("Kopanitsa", b, "Eleven under water", 8.8),
    ]);
    out.extend(more());
    let mut out = together(out);
    out.extend(super::world::all());
    out
}

/// Grooves for the sounds of the second round.
const fn beat(name: &'static str, unit: usize, main: &'static [(usize, &'static str)], turn: &'static [(usize, &'static str)]) -> Groove {
    Groove { name, place: "", unit, tempo: 100.0, main, turn }
}

const VALLE: Groove = beat(
    "Valle",
    4,
    &[(DEEP, "O..tO.t.O..tO.tt"), (LEAD, "B.ttS.t.B.ttS.tt"), (SECOND, "B...S...B...S..."), (CLAP, "O.tOO.t.O.tOO.t.")],
    &[(DEEP, "O..tO.t.OtOtOOOO"), (LEAD, "B.ttS.t.BttSSSSS")],
);
const SEVEN: Groove = beat(
    "Seven",
    2,
    &[(DEEP, "O.tOtOtO.tOtOO"), (LEAD, "BttStStBttStSS"), (SECOND, "B..S.S.B..S.S."), (MORE, "...O.O....O.O.")],
    &[(DEEP, "O.tOtOtOOOOOOO")],
);
const NINE: Groove = beat(
    "Nine",
    2,
    &[(DEEP, "O.t.O.t.Ott"), (LEAD, "B.S.B.S.Btt"), (CLAP, "OtOtOtOtOtO"), (SECOND, "..S...S..SS")],
    &[(LEAD, "BtStBtStSSS")],
);
const ELDERS: Groove = beat(
    "Elders",
    4,
    &[(DEEP, "O.....t.O...t.t."), (SECOND, "O.......M...S..."), (LEAD, "....S.....t.S..."), (CLAP, "........O.......")],
    &[(DEEP, "O.....t.O.O.tttt")],
);
const PODIUM: Groove = beat(
    "Podium",
    4,
    &[(DEEP, "O..O..O.O..O..O."), (HIGH, "S.SS.SS.S.SS.SSS"), (LEAD, "B.tBt.S.B.tBt.SS"), (CLAP, "OttOttOtOttOttOt")],
    &[(HIGH, "SSSSSSSSSSSSSSSS"), (DEEP, "O..O..O.OOOOO.O.")],
);
const AFRO: Groove = beat(
    "Afro",
    4,
    &[
        (LEAD, "..tO..O...tO.SO."),
        (SECOND, "O.....O.....O..."),
        (SEEDS, "OttOttOtOttOttOt"),
        (WOOD, "O..O..O...O.O..."),
        (CLAP, "....O.......O..."),
        (DEEP, "O.......O..O...."),
    ],
    &[(LEAD, "..tO..O.SStOSSOO")],
);
const LOGS: Groove = beat(
    "Logs",
    4,
    &[
        (DEEP, "...O..O.O..O..O."),
        (SEEDS, "OtOtOtOtOtOtOtOt"),
        (HIGH, "....S..t....S.t."),
        (WOOD, "O...O..O..O...O."),
        (CLAP, "....O.......O..."),
    ],
    &[(DEEP, "...O..O.O.OOO.OO")],
);
const HALF: Groove = beat(
    "Half time",
    4,
    &[
        (LEAD, "O..t..O.tt..O.tt"),
        (HIGH, "OtOtSttOtOttSttt"),
        (SECOND, "......O.......OO"),
        (CLAP, "........O......."),
        (DEEP, "O......O..O....."),
    ],
    &[(HIGH, "OtOtSttOSSSSOOOO")],
);
const SLIDE: Groove = beat(
    "Slide",
    4,
    &[
        (LEAD, "B..S..B...S..B.S"),
        (HIGH, "t.St.tS.t.St.tSS"),
        (CLAP, "........O......."),
        (SEEDS, "O..O..O.O..O..O."),
        (DEEP, "B.........B..B.."),
    ],
    &[(LEAD, "B..S..B.SSSSBBSS")],
);
const FLOOR: Groove = beat(
    "Floor",
    4,
    &[
        (LEAD, "m.Sm.mO.m.SmO.O."),
        (SECOND, "......O......O.O"),
        (HIGH, "OttOttOtOttOttOt"),
        (SEEDS, "ttOtttOtttOtttOt"),
        (CLAP, "....O.......O..."),
    ],
    &[(LEAD, "m.Sm.mO.SSSmOOOO")],
);
const LOFT: Groove = beat(
    "Loft",
    4,
    &[(LEAD, "S..S..S...S.S..."), (SECOND, "..O...O..O....O."), (WOOD, "O..O..O...O.O..."), (SEEDS, "O.tOO.tOO.tOO.tO")],
    &[(SECOND, "..O...O..O.O.OOO")],
);
const SKIP: Groove = beat(
    "Skip",
    4,
    &[
        (SEEDS, "..Ot..Ot..Ot.tOt"),
        (CLAP, "....O.......O..."),
        (HIGH, "O..t.tO...t..O.t"),
        (DEEP, "O.........O....."),
        (WOOD, "...O..O....O..O."),
    ],
    &[(HIGH, "O..t.tO.SS.S.OOO")],
);
const RUNNING: Groove = beat(
    "Running",
    4,
    &[(HIGH, "OttSOtSttOtSOtSS"), (LEAD, "O.t.S.tOt.O.S.t."), (SECOND, "..O......OO....."), (SEEDS, "OtOtOtOtOtOtOtOt")],
    &[(HIGH, "OSSSOSSSOOOOSSSS"), (LEAD, "O.t.S.tOSSSSOOOO")],
);
const DUSTY: Groove = beat(
    "Dusty",
    4,
    &[(HIGH, "O..tS..t.OtOS..."), (DEEP, "B......B..B....."), (CLAP, "....O.......O..."), (SEEDS, "O.O.O.O.O.O.O.O.")],
    &[(HIGH, "O..tS..t.OtOS.SS")],
);
const SNAPS: Groove = beat(
    "Snaps",
    4,
    &[(CLAP, "....O.......O..."), (MORE, "....O.......O..t"), (DEEP, "B.....B...B....."), (SEEDS, "..O...O...O...O.")],
    &[(CLAP, "....O.......O.OO")],
);
const STOMP: Groove = beat(
    "Stomp",
    4,
    &[(DEEP, "B...B.......B..."), (SECOND, "B...B.......B..."), (CLAP, "........O......."), (HIGH, "........O.......")],
    &[(CLAP, "........O.....OO")],
);
const DEMBOW: Groove = beat(
    "Dembow",
    4,
    &[(DEEP, "B...B...B...B..."), (LEAD, "...S..S....S..S."), (HIGH, "O.tO.tO.O.tO.tO."), (SEEDS, "O.O.O.O.O.O.O.O.")],
    &[(LEAD, "...S..S....SSSSS")],
);
const COWS: Groove = beat(
    "Cows",
    4,
    &[(WOOD, "O..O..O.TO..O.T."), (DEEP, "B..B......B..B.."), (CLAP, "....O.......O..."), (SEEDS, "OtOtOtOtOtOtOtOt")],
    &[(WOOD, "O..O..O.TOTOO.TT")],
);
const BREAK: Groove =
    beat("Break", 4, &[(LEAD, "B.B.S..t.tBBS..t"), (SEEDS, "O.O.O.O.O.O.O.O."), (CLAP, "....O.......O...")], &[(LEAD, "B.B.S..t.tBSSBSS")]);
const CLUB: Groove = beat(
    "Club",
    4,
    &[
        (LEAD, "S.mS..S.m.S.mS.."),
        (SECOND, "O.....O...O....."),
        (CLAP, "....O.......O..."),
        (SEEDS, "..O...O...O...O."),
        (DEEP, "O...O...O...O..."),
    ],
    &[(LEAD, "S.mSmmSmSSmSmSSS")],
);
const LOW_BAYAN: Groove = beat(
    "Low bayan",
    4,
    &[(SECOND, "O.....M...O.O..."), (LEAD, "....S.m.....S.mm"), (DEEP, "O..........O....")],
    &[(SECOND, "O.....M.O.O.O.OO")],
);
const DHOL: Groove = beat(
    "Dhol",
    3,
    &[(DEEP, "O..O.OO..O.O"), (LEAD, "S.tS.tS.tS.t"), (HIGH, "OttOttOttOtt"), (CLAP, "O..O..O..O..")],
    &[(LEAD, "S.tSSSSSSSSS")],
);
const FINGERS: Groove = beat(
    "Fingers",
    4,
    &[(LEAD, "BttSttBtSttSBtSt"), (HIGH, "tttttStttttttStt"), (SECOND, "B.....B.....B...")],
    &[(LEAD, "BSSSBSSSSSSSSSSS"), (HIGH, "SSSSSSSSSSSSSSSS")],
);
const RUN_THREE: Groove = beat(
    "Three",
    3,
    &[(LEAD, "S.OS.OB.tS.O"), (SECOND, "B..S.OB..S.O"), (HIGH, "O.SO.SO.SO.S"), (DEEP, "O.....O.O..."), (WOOD, "O.O.OO.O.O.O")],
    &[(LEAD, "SSSSSSSOOOOO")],
);
const RIDGE: Groove = beat(
    "Ridge",
    4,
    &[(DEEP, "O.......O.O....."), (LEAD, "O..O..O...O.O.O."), (SECOND, "O...O...O...O..."), (HIGH, "tttttttttttttttt")],
    &[(LEAD, "O..O..O.OOOOOOOO"), (HIGH, "SSSSSSSSSSSSSSSS")],
);
const HEART: Groove = beat("Heart", 4, &[(DEEP, "O..o............"), (SECOND, "O..o............")], &[(DEEP, "O..o........O..o")]);
const CLOCKS: Groove = beat(
    "Clocks",
    4,
    &[(WOOD, "O...T...O...T..."), (CLAP, "..O...T...O...T."), (MORE, "O.............t."), (HIGH, ".t.t.t.t.t.t.t.t")],
    &[(WOOD, "O...T...O.T.O.T.")],
);
const DUST: Groove =
    beat("Dust", 4, &[(SEEDS, "OttOttOtOttOtOtt"), (MORE, "O...O...O...O..."), (CLAP, "..t...O...t...O.")], &[(SEEDS, "OttOttOtOOOOOOOO")]);

impl Group {
    /// With a groove of its own.
    fn own(self, g: &Groove, bank: &str, name: &str, level: f32) -> Preset {
        let [a, b] = grooves::tables(g);
        let all = self.set(&[(LEVEL, level)]);
        Preset::new(bank, name).with(&all.0).fx(super::ALL_DEFS.len(), &all.1).array(TABLES[0], a).array(TABLES[1], b)
    }
}

/// The ensembles of the second round.
fn more() -> Vec<Preset> {
    let mut out = Vec::new();
    let b = "The Balkans";
    // The big drum with a thick stick on one side and a rod on the other.
    let village = || {
        levant().p(DEEP, LOW, [3.0, 0.45, 0.60, 0.5, 0.0, 0.0]).p(LEAD, GOBLET, [2.0, 0.45, 0.65, 0.4, -2.0, -0.2]).p(
            SECOND,
            FRAME,
            [3.0, 0.45, 0.50, 0.35, -3.0, 0.35],
        )
    };
    out.extend([
        village().room(0.12, 1.3).own(&VALLE, b, "Wedding in the yard", 7.5),
        village()
            .p(DEEP, LOW, [7.0, 0.3, 0.8, 0.5, 1.0, 0.0])
            .p(LEAD, FRAME, [10.0, 0.35, 0.7, 0.6, -1.0, -0.2])
            .p(HIGH, TAMBOURINE, [4.0, 0.3, 0.6, 0.6, -7.0, 0.4])
            .p(MORE, PALMS, [0.0, 0.5, 0.5, 0.5, -5.0, -0.5])
            .own(&SEVEN, b, "Seven steps downhill", 10.0),
        village()
            .p(LEAD, FRAME, [7.0, 0.5, 0.55, 0.8, 0.0, -0.1])
            .p(DEEP, FRAME, [-4.0, 0.6, 0.4, 0.0, -1.0, 0.1])
            .set(&[(HUMAN, 0.35)])
            .room(0.1, 1.0)
            .own(&NINE, b, "Def in nine", 8.3),
        village()
            .p(DEEP, LOW, [-3.0, 0.7, 0.40, 0.5, 0.0, -0.3])
            .p(SECOND, LOW, [2.0, 0.6, 0.55, 0.5, -1.0, 0.35])
            .p(LEAD, LOW, [12.0, 0.25, 0.85, 0.5, -4.0, 0.0])
            .set(&[(FORCE, 0.75)])
            .room(0.28, 3.0)
            .own(&ELDERS, b, "Two big drums on a mountain", 7.3),
        village()
            .p(HIGH, GOBLET, [7.0, 0.3, 0.8, 0.3, -2.0, -0.4])
            .set(&[(PRESS, 0.5)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_AMOUNT, 0.3)])
            .own(&PODIUM, b, "Goblets on the table at three", 13.2),
    ]);
    let b = "Beats by hand";
    out.extend([
        mande()
            .p(LEAD, CONGA, [3.0, 0.45, 0.55, 0.4, 0.0, -0.2])
            .p(SECOND, CONGA, [-4.0, 0.55, 0.4, 0.6, -1.0, 0.3])
            .set(&[(SWING, 0.54)])
            .own(&AFRO, b, "Lagos on a Sunday", 7.4),
        mande()
            .p(DEEP, POT, [-9.0, 0.45, 0.4, 0.9, 1.0, 0.0])
            .p(HIGH, BONGO, [-1.0, 0.4, 0.55, 0.5, -4.0, -0.4])
            .p(SEEDS, SHAKER, [3.0, 0.5, 0.6, 0.6, -6.0, 0.5])
            .room(0.12, 1.4)
            .own(&LOGS, b, "Log drum and dust", 9.7),
        cuban()
            .p(HIGH, BONGO, [3.0, 0.4, 0.7, 0.4, 0.0, -0.3])
            .p(DEEP, LOW, [-6.0, 0.8, 0.3, 0.5, 0.0, 0.0])
            .p(CLAP, PALMS, [0.0, 0.5, 0.6, 0.5, -3.0, 0.1])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.15), (C::REVERB, 1.0), (C::REVERB_MIX, 0.12)])
            .own(&HALF, b, "Trap with bongos", 5.3),
        levant()
            .p(LEAD, GOBLET, [-3.0, 0.7, 0.55, 0.5, 0.0, 0.0])
            .p(DEEP, BAYAN, [-4.0, 0.8, 0.4, 0.8, 0.0, 0.0])
            .p(CLAP, PALMS, [-3.0, 0.5, 0.6, 0.5, -3.0, 0.1])
            .set(&[(FORCE, 0.7)])
            .room(0.14, 2.0)
            .own(&SLIDE, b, "Drill with a goblet drum", 3.9),
        cuban()
            .p(LEAD, CONGA, [4.0, 0.35, 0.65, 0.3, 0.0, -0.25])
            .p(SECOND, CONGA, [-2.0, 0.7, 0.35, 0.8, 1.0, 0.3])
            .p(HIGH, SHAKER, [6.0, 0.2, 0.8, 0.7, -3.0, 0.4])
            .p(SEEDS, SHAKER, [-4.0, 0.5, 0.5, 0.4, -5.0, -0.5])
            .p(CLAP, PALMS, [2.0, 0.4, 0.6, 0.6, -2.0, 0.0])
            .set(&[(PRESS, 0.4)])
            .room(0.1, 1.0)
            .own(&FLOOR, b, "House congas", 9.1),
        cuban()
            .p(LEAD, CONGA, [5.0, 0.25, 0.7, 0.2, 0.0, -0.15])
            .p(SECOND, CONGA, [-1.0, 0.3, 0.6, 0.3, -1.0, 0.3])
            .p(WOOD, CLAVES, [-3.0, 0.4, 0.55, 0.5, -7.0, 0.5])
            .set(&[(HUMAN, 0.1), (PRESS, 0.8), (HEAT, 0.5)])
            .own(&LOFT, b, "Loft at six in the morning", 10.6),
        spain()
            .p(SEEDS, SHAKER, [5.0, 0.3, 0.7, 0.6, -4.0, 0.4])
            .p(HIGH, BLOCK, [4.0, 0.3, 0.6, 0.5, -6.0, -0.5])
            .p(CLAP, PALMS, [7.0, 0.4, 0.7, 0.5, -3.0, 0.0])
            .set(&[(SWING, 0.6), (PRESS, 0.7)])
            .own(&SKIP, b, "Garage from the kitchen drawer", 12.7),
        cuban()
            .p(HIGH, BONGO, [7.0, 0.3, 0.85, 0.3, 1.0, -0.35])
            .p(LEAD, CONGA, [9.0, 0.25, 0.8, 0.2, -1.0, 0.3])
            .p(SECOND, BONGO, [-5.0, 0.6, 0.4, 0.7, 0.0, 0.15])
            .p(DEEP, LOW, [1.0, 0.3, 0.5, 0.5, -1.0, 0.0])
            .p(WOOD, BLOCK, [6.0, 0.3, 0.6, 0.5, -9.0, 0.5])
            .set(&[(PRESS, 0.45), (GHOST, 0.7)])
            .room(0.1, 1.2)
            .own(&RUNNING, b, "Jungle bongos", 9.0),
        spain()
            .p(HIGH, BONGO, [-4.0, 0.5, 0.35, 0.5, 0.0, -0.2])
            .p(DEEP, CAJON, [-8.0, 0.5, 0.3, 0.0, 0.0, 0.0])
            .set(&[(SWING, 0.6), (HUMAN, 0.5)])
            .fx(&[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.3),
                (C::DRIVE_TONE, 0.25),
                (C::REVERB, 1.0),
                (C::REVERB_MIX, 0.1),
            ])
            .own(&DUSTY, b, "Lo-fi bongos", 24.0),
        spain()
            .p(CLAP, PALMS, [14.0, 0.2, 0.9, 0.2, 0.0, 0.2])
            .p(MORE, PALMS, [17.0, 0.2, 0.85, 0.2, -2.0, -0.35])
            .p(DEEP, CAJON, [-10.0, 0.7, 0.25, 0.0, 2.0, 0.0])
            .set(&[(PRESS, 0.9)])
            .room(0.2, 2.4)
            .own(&SNAPS, b, "Snaps at midnight", 14.0),
        spain()
            .p(DEEP, CAJON, [-12.0, 0.6, 0.45, 0.0, 1.0, 0.0])
            .p(SECOND, LOW, [0.0, 0.4, 0.5, 0.5, 0.0, 0.2])
            .p(CLAP, PALMS, [-4.0, 0.6, 0.55, 0.9, 0.0, 0.5])
            .p(HIGH, PALMS, [0.0, 0.6, 0.6, 0.9, 0.0, -0.5])
            .set(&[(HUMAN, 0.6), (WIDE, 1.0)])
            .room(0.24, 1.8)
            .own(&STOMP, b, "Stomp and clap", 12.1),
        spain()
            .p(LEAD, CAJON, [2.0, 0.35, 0.75, 0.7, 0.0, 0.0])
            .p(HIGH, BONGO, [5.0, 0.3, 0.7, 0.5, -5.0, -0.5])
            .p(SEEDS, GUIRO, [3.0, 0.4, 0.6, 0.5, -8.0, 0.5])
            .set(&[(PRESS, 0.3)])
            .own(&DEMBOW, b, "Dembow on a box", 10.8),
        spain()
            .p(WOOD, AGOGO, [-9.0, 0.5, 0.75, 0.5, 0.0, 0.0])
            .p(DEEP, LOW, [-4.0, 0.6, 0.4, 0.5, 0.0, 0.0])
            .set(&[(HEAT, 0.8)])
            .room(0.15, 1.8)
            .own(&COWS, b, "Night drive with a cowbell", 6.6),
        spain()
            .p(LEAD, CAJON, [-1.0, 0.4, 0.65, 0.95, 0.0, 0.0])
            .p(SEEDS, TAMBOURINE, [5.0, 0.3, 0.55, 0.5, -9.0, 0.5])
            .set(&[(PRESS, 0.55), (SWING, 0.55), (GHOST, 0.8)])
            .own(&BREAK, b, "Breakbeat on a box", 10.7),
        cuban()
            .p(SEEDS, SHAKER, [0.0, 0.5, 0.55, 0.5, 0.0, -0.5])
            .p(MORE, SHAKER, [-9.0, 0.8, 0.4, 0.3, -2.0, 0.5])
            .p(CLAP, TAMBOURINE, [3.0, 0.4, 0.5, 0.5, -5.0, 0.2])
            .set(&[(HUMAN, 0.4)])
            .own(&DUST, b, "Shakers only", 8.1),
    ]);
    out.extend([
        india()
            .p(LEAD, TABLA, [2.0, 0.4, 0.65, 0.4, 0.0, 0.1])
            .p(DEEP, LOW, [-5.0, 0.35, 0.4, 0.5, -1.0, 0.0])
            .p(CLAP, PALMS, [2.0, 0.4, 0.6, 0.5, -4.0, 0.3])
            .set(&[(PRESS, 0.5)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.18), (C::DRIVE, 1.0), (C::DRIVE_AMOUNT, 0.25)])
            .own(&CLUB, "India", "Tabla in a club", 8.3),
        india().p(SECOND, BAYAN, [-5.0, 0.9, 0.35, 0.95, 0.0, 0.0]).p(LEAD, TABLA, [-4.0, 0.8, 0.4, 0.5, -2.0, 0.2]).room(0.24, 3.0).own(
            &LOW_BAYAN,
            "India",
            "Bending bass drum, slow",
            4.7,
        ),
        india()
            .p(DEEP, LOW, [1.0, 0.5, 0.45, 0.5, 0.0, 0.25])
            .p(LEAD, LOW, [13.0, 0.2, 0.9, 0.5, -1.0, -0.25])
            .p(HIGH, TAMBOURINE, [2.0, 0.3, 0.5, 0.5, -8.0, 0.5])
            .set(&[(FORCE, 0.85), (PRESS, 0.4)])
            .own(&DHOL, "India", "Two sticks and a barrel", 8.0),
        levant()
            .p(LEAD, GOBLET, [6.0, 0.25, 0.9, 0.2, 0.0, -0.2])
            .p(SECOND, GOBLET, [-4.0, 0.7, 0.4, 0.8, 0.0, 0.1])
            .p(HIGH, GOBLET, [11.0, 0.2, 0.95, 0.2, -2.0, 0.3])
            .p(DEEP, LOW, [0.0, 0.5, 0.4, 0.5, -1.0, 0.0])
            .p(CLAP, PALMS, [5.0, 0.4, 0.7, 0.4, -7.0, 0.5])
            .set(&[(GHOST, 0.9)])
            .room(0.1, 0.9)
            .own(&FINGERS, "Nile to Bosporus", "Fast fingers", 5.1),
        mande()
            .p(LEAD, DJEMBE, [7.0, 0.3, 0.85, 0.2, 0.0, -0.2])
            .p(SECOND, DJEMBE, [-7.0, 0.8, 0.35, 0.9, 0.0, 0.3])
            .p(HIGH, BONGO, [6.0, 0.3, 0.7, 0.3, -2.0, -0.5])
            .p(DEEP, LOW, [-2.0, 0.6, 0.4, 0.5, 1.0, 0.0])
            .p(WOOD, AGOGO, [-4.0, 0.5, 0.6, 0.5, -7.0, 0.5])
            .set(&[(FORCE, 0.8), (PRESS, 0.3)])
            .room(0.08, 0.8)
            .own(&RUN_THREE, "West Africa", "Running in three", 6.6),
    ]);
    let b = "Never in one room";
    out.extend([
        mande()
            .p(DEEP, LOW, [-9.0, 0.8, 0.45, 0.5, 1.0, 0.0])
            .p(LEAD, LOW, [-1.0, 0.55, 0.6, 0.5, 0.0, -0.5])
            .p(SECOND, LOW, [-4.0, 0.6, 0.5, 0.5, 0.0, 0.5])
            .p(HIGH, FRAME, [2.0, 0.4, 0.5, 0.0, -4.0, 0.0])
            .set(&[(FORCE, 0.9), (WIDE, 1.0), (HEAT, 0.3)])
            .room(0.32, 4.5)
            .own(&RIDGE, b, "Drums along the ridge", 4.1),
        spain()
            .p(DEEP, LOW, [-12.0, 0.7, 0.2, 0.5, 2.0, 0.0])
            .p(SECOND, BAYAN, [-12.0, 0.7, 0.2, 0.2, 0.0, 0.0])
            .set(&[(TOUCH, 0.9)])
            .room(0.3, 5.5)
            .own(&HEART, b, "Heart of a giant", 6.5),
        india()
            .p(WOOD, CLAVES, [5.0, 0.3, 0.6, 0.5, 0.0, -0.6])
            .p(CLAP, BLOCK, [9.0, 0.2, 0.7, 0.5, -1.0, 0.6])
            .p(MORE, TRIANGLE, [0.0, 0.8, 0.6, 0.5, -4.0, 0.0])
            .p(HIGH, CLAVES, [12.0, 0.1, 0.8, 0.5, -8.0, 0.2])
            .set(&[(HUMAN, 0.0)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.25), (C::REVERB, 1.0), (C::REVERB_MIX, 0.2), (C::REVERB_DECAY, 3.0)])
            .own(&CLOCKS, b, "Shop full of clocks", 2.9),
    ]);
    out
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

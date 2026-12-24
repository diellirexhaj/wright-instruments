//! The ensembles of Palmwright, each with a groove that suits it.

use super::P::{self, *};
use super::grooves::{self, CLAP, DEEP, HIGH, LEAD, MORE, SECOND, SEEDS, TABLES, WOOD};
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
        cuban().set(&[(CLAVE_KIND, 0.0)]).room(0.08, 1.2).named("Tumbao", b, "Saturday on the corner", 5.1),
        cuban().p(DEEP, CAJON, [-3.0, 0.5, 0.4, 0.1, -2.0, 0.0]).p(MORE, AGOGO, [-3.0, 0.3, 0.45, 0.5, -11.0, -0.6]).room(0.1, 1.4).named(
            "Son montuno",
            b,
            "From the hills",
            5.3,
        ),
        cuban()
            .p(LEAD, CAJON, [2.0, 0.45, 0.6, 0.2, 0.0, -0.1])
            .p(SECOND, CAJON, [-3.0, 0.5, 0.5, 0.1, -1.0, 0.3])
            .p(DEEP, CAJON, [-9.0, 0.6, 0.35, 0.0, 0.0, 0.0])
            .p(CLAP, BLOCK, [-3.0, 0.5, 0.5, 0.5, -7.0, 0.6])
            .named("Guaguanco", b, "Boxes in the harbour", 5.0),
        cuban().p(LEAD, CONGA, [4.0, 0.45, 0.6, 0.4, 0.0, -0.1]).p(SEEDS, SHAKER, [-3.0, 0.6, 0.4, 0.4, -9.0, -0.6]).room(0.08, 1.2).named(
            "Columbia",
            b,
            "Six against four",
            5.2,
        ),
        cuban()
            .p(WOOD, AGOGO, [-6.0, 0.35, 0.45, 0.5, -9.0, 0.5])
            .p(DEEP, CONGA, [-12.0, 0.7, 0.35, 0.8, 0.0, 0.0])
            .p(SEEDS, SHAKER, [-5.0, 0.7, 0.4, 0.3, -9.0, -0.6])
            .room(0.14, 2.0)
            .named("Bembe", b, "Gourds and an iron hoe", 4.3),
        cuban().p(WOOD, AGOGO, [2.0, 0.3, 0.5, 0.5, -11.0, 0.5]).set(&[(HUMAN, 0.2)]).named("Cha-cha", b, "Polished floor", 4.8),
        cuban().p(HIGH, BONGO, [-2.0, 0.55, 0.45, 0.5, 0.0, -0.3]).set(&[(FORCE, 0.4), (HUMAN, 0.4)]).room(0.16, 1.8).named(
            "Bolero",
            b,
            "Late and slow",
            5.2,
        ),
        cuban().p(LEAD, CONGA, [3.0, 0.4, 0.65, 0.4, 0.0, -0.2]).p(DEEP, LOW, [3.0, 0.4, 0.5, 0.5, -1.0, 0.0]).set(&[(PRESS, 0.35)]).named(
            "Mozambique",
            b,
            "Carnival truck",
            4.4,
        ),
        cuban()
            .p(LEAD, CONGA, [-3.0, 0.4, 0.45, 0.9, 0.0, -0.1])
            .p(SECOND, CONGA, [-8.0, 0.5, 0.4, 1.0, 0.0, 0.3])
            .p(SEEDS, SHAKER, [-6.0, 0.6, 0.4, 0.2, -8.0, -0.6])
            .room(0.1, 1.5)
            .named("Bomba", b, "Barrels by the sea", 5.1),
        cuban()
            .p(LEAD, FRAME, [19.0, 0.25, 0.65, 0.0, 0.0, 0.0])
            .p(DEEP, LOW, [6.0, 0.3, 0.5, 0.5, -1.0, 0.0])
            .p(MORE, GUIRO, [9.0, 0.6, 0.7, 0.5, -7.0, -0.4])
            .named("Merengue", b, "Metal grater", 4.8),
        cuban()
            .p(DEEP, LOW, [-3.0, 0.4, 0.35, 0.5, 0.0, 0.0])
            .p(CLAP, BLOCK, [4.0, 0.4, 0.5, 0.5, -8.0, 0.5])
            .set(&[(SWING, 0.56)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_KIND, 1.0), (C::DELAY_MIX, 0.18)])
            .named("Reggae hands", b, "Under the breadfruit tree", 4.9),
        cuban()
            .p(LEAD, CONGA, [-2.0, 0.55, 0.4, 0.6, 0.0, 0.0])
            .p(DEEP, LOW, [-5.0, 0.7, 0.3, 0.5, 0.0, 0.0])
            .set(&[(HUMAN, 0.45)])
            .room(0.2, 2.6)
            .named("Nyabinghi", b, "Heart beat", 4.7),
    ]);
    let b = "Brazil";
    out.extend([
        brazil().room(0.08, 1.2).named("Samba", b, "Down the stairs", 5.3),
        brazil().p(LEAD, FRAME, [14.0, 0.3, 0.55, 0.9, 0.0, 0.0]).p(CLAP, PALMS, [0.0, 0.5, 0.5, 0.5, -9.0, 0.5]).named(
            "Partido alto",
            b,
            "Round the kitchen table",
            4.3,
        ),
        brazil()
            .p(LEAD, BLOCK, [-3.0, 0.4, 0.4, 0.5, -8.0, 0.3])
            .p(DEEP, LOW, [2.0, 0.25, 0.3, 0.5, -3.0, 0.0])
            .p(WOOD, CLAVES, [-5.0, 0.4, 0.35, 0.5, -10.0, 0.4])
            .set(&[(FORCE, 0.35), (GHOST, 0.0)])
            .room(0.14, 1.4)
            .named("Bossa nova", b, "Window to the bay", 6.5),
        brazil()
            .p(DEEP, LOW, [5.0, 0.4, 0.55, 0.5, 0.0, 0.0])
            .p(MORE, TRIANGLE, [0.0, 0.35, 0.5, 0.5, -9.0, -0.4])
            .p(LEAD, FRAME, [13.0, 0.3, 0.5, 0.8, -2.0, 0.2])
            .named("Baiao", b, "Dry north-east", 4.8),
        brazil()
            .p(LEAD, CONGA, [2.0, 0.4, 0.6, 0.5, 0.0, -0.2])
            .p(SECOND, CONGA, [-4.0, 0.5, 0.45, 0.6, -1.0, 0.3])
            .p(WOOD, CLAVES, [-9.0, 0.6, 0.4, 0.5, -5.0, 0.5])
            .set(&[(FORCE, 0.8)])
            .named("Maculele", b, "Sticks and cane", 3.3),
        brazil()
            .p(LEAD, CONGA, [3.0, 0.5, 0.5, 0.5, 0.0, -0.15])
            .p(SECOND, CONGA, [-3.0, 0.55, 0.45, 0.6, -1.0, 0.25])
            .p(DEEP, CONGA, [-9.0, 0.6, 0.35, 0.8, 0.0, 0.0])
            .p(WOOD, AGOGO, [0.0, 0.5, 0.55, 0.5, -8.0, 0.4])
            .room(0.12, 1.6)
            .named("Ijexa", b, "White clothes on Friday", 3.5),
        brazil()
            .p(LEAD, LOW, [14.0, 0.25, 0.75, 0.5, -1.0, -0.4])
            .p(HIGH, BONGO, [7.0, 0.25, 0.8, 0.5, -3.0, 0.5])
            .p(SECOND, LOW, [6.0, 0.4, 0.5, 0.5, 0.0, 0.3])
            .set(&[(PRESS, 0.35), (SWING, 0.54)])
            .room(0.12, 1.8)
            .named("Samba reggae", b, "Forty drums uphill", 3.7),
        brazil()
            .p(LEAD, POT, [0.0, 0.5, 0.5, 0.6, 0.0, 0.0])
            .p(DEEP, POT, [-5.0, 0.6, 0.35, 0.9, -1.0, 0.0])
            .p(HIGH, POT, [6.0, 0.4, 0.6, 0.4, -4.0, 0.4])
            .set(&[(FORCE, 0.4)])
            .room(0.18, 2.2)
            .named("Bossa nova", b, "Clay and rain", -0.2),
    ]);
    let b = "The Andes and the south";
    out.extend([
        spain().p(LEAD, CAJON, [0.0, 0.45, 0.55, 0.0, 0.0, 0.0]).p(WOOD, BLOCK, [-7.0, 0.6, 0.35, 0.5, -7.0, 0.4]).named(
            "Festejo",
            b,
            "Box without wires",
            5.0,
        ),
        spain()
            .p(LEAD, CAJON, [-3.0, 0.55, 0.45, 0.0, 0.0, 0.0])
            .p(WOOD, AGOGO, [-5.0, 0.4, 0.35, 0.5, -12.0, 0.4])
            .set(&[(HUMAN, 0.45), (FORCE, 0.5)])
            .room(0.14, 1.8)
            .named("Lando", b, "Slow hips", 5.6),
        cuban()
            .p(LEAD, CONGA, [-1.0, 0.4, 0.55, 0.5, 0.0, 0.1])
            .p(DEEP, LOW, [5.0, 0.45, 0.5, 0.5, -1.0, 0.0])
            .p(SEEDS, SHAKER, [-2.0, 0.7, 0.45, 0.6, -7.0, -0.4])
            .named("Cumbia", b, "River boat", 3.0),
        cuban()
            .p(LEAD, CONGA, [2.0, 0.45, 0.5, 0.9, 0.0, -0.2])
            .p(SECOND, CONGA, [-4.0, 0.5, 0.45, 1.0, -1.0, 0.3])
            .p(DEEP, LOW, [2.0, 0.5, 0.45, 0.5, 0.0, 0.0])
            .p(WOOD, BLOCK, [5.0, 0.6, 0.6, 0.5, -7.0, 0.5])
            .room(0.12, 1.6)
            .named("Currulao", b, "Mangrove coast", 4.4),
        mande()
            .p(LEAD, CONGA, [0.0, 0.4, 0.55, 0.7, 0.0, -0.1])
            .p(HIGH, CONGA, [8.0, 0.35, 0.65, 0.4, -2.0, -0.5])
            .p(DEEP, CONGA, [-10.0, 0.6, 0.4, 1.0, 0.0, 0.3])
            .p(WOOD, CLAVES, [-12.0, 0.4, 0.4, 0.5, -7.0, 0.5])
            .room(0.1, 1.4)
            .named("Candombe", b, "Three drums in a street", 3.5),
        levant().p(DEEP, LOW, [-2.0, 0.55, 0.5, 0.5, 0.0, 0.0]).p(LEAD, FRAME, [8.0, 0.3, 0.5, 0.0, -3.0, 0.2]).named(
            "Chacarera",
            b,
            "Leather and dust",
            4.9,
        ),
    ]);
    let b = "West Africa";
    out.extend([
        mande().room(0.08, 1.2).named("Kuku", b, "Back from fishing", 3.7),
        mande().p(LEAD, DJEMBE, [5.0, 0.45, 0.7, 0.4, 0.0, 0.0]).set(&[(FORCE, 0.8)]).named("Djole", b, "Mask with a smile", 2.0),
        mande()
            .p(DEEP, LOW, [7.0, 0.35, 0.6, 0.5, 0.0, 0.1])
            .p(MORE, AGOGO, [9.0, 0.3, 0.6, 0.5, -11.0, -0.4])
            .set(&[(FORCE, 0.75)])
            .named("Soli", b, "Running ground", 4.2),
        mande().p(DEEP, LOW, [-1.0, 0.55, 0.45, 0.5, 1.0, 0.0]).p(LEAD, DJEMBE, [2.0, 0.55, 0.55, 0.6, 0.0, 0.0]).room(0.12, 1.8).named(
            "Dununba",
            b,
            "Strong men's dance",
            3.1,
        ),
        mande()
            .p(LEAD, CONGA, [-2.0, 0.5, 0.5, 0.8, 0.0, -0.15])
            .p(SECOND, CONGA, [3.0, 0.45, 0.55, 0.6, -1.0, 0.35])
            .p(WOOD, AGOGO, [-3.0, 0.35, 0.4, 0.5, -10.0, 0.5])
            .named("Kpanlogo", b, "Beach at Accra", 3.6),
        mande()
            .p(LEAD, CONGA, [4.0, 0.35, 0.6, 0.5, 0.0, -0.3])
            .p(SECOND, CONGA, [-6.0, 0.55, 0.45, 0.9, 0.0, 0.2])
            .p(WOOD, AGOGO, [-1.0, 0.45, 0.5, 0.5, -8.0, 0.3])
            .p(SEEDS, SHAKER, [-3.0, 0.55, 0.5, 0.7, -8.0, -0.6])
            .named("Gahu", b, "Two towns, one bell", 4.3),
        mande().p(LEAD, LOW, [18.0, 0.35, 0.7, 0.5, -1.0, -0.1]).p(SECOND, CONGA, [-1.0, 0.4, 0.5, 0.7, -1.0, 0.35]).room(0.14, 2.0).named(
            "Agbekor",
            b,
            "Long walk east",
            4.1,
        ),
        mande()
            .p(LEAD, POT, [2.0, 0.55, 0.55, 0.7, 0.0, 0.0])
            .p(SECOND, POT, [-4.0, 0.6, 0.45, 0.8, -1.0, 0.35])
            .p(DEEP, POT, [-9.0, 0.7, 0.3, 1.0, 0.0, 0.0])
            .p(CLAP, PALMS, [-3.0, 0.5, 0.4, 0.5, -8.0, 0.5])
            .room(0.16, 2.0)
            .named("Kpanlogo", b, "Water jars", 1.8),
    ]);
    let b = "Nile to Bosporus";
    out.extend([
        levant().room(0.08, 1.2).named("Maqsum", b, "Evening in the old town", 4.2),
        levant()
            .p(DEEP, LOW, [0.0, 0.5, 0.5, 0.5, 0.0, 0.0])
            .p(LEAD, GOBLET, [-3.0, 0.55, 0.5, 0.7, 0.0, 0.0])
            .set(&[(FORCE, 0.75)])
            .named("Saidi", b, "Dance with a cane", 2.1),
        levant().p(LEAD, GOBLET, [2.0, 0.4, 0.7, 0.4, 0.0, 0.0]).named("Malfuf", b, "Wrapped in leaves", 4.4),
        levant()
            .p(LEAD, FRAME, [2.0, 0.55, 0.45, 0.2, 0.0, 0.0])
            .p(SECOND, FRAME, [-3.0, 0.65, 0.35, 0.0, -1.0, 0.3])
            .set(&[(FORCE, 0.5), (HUMAN, 0.4)])
            .room(0.2, 2.8)
            .named("Masmoudi", b, "Courtyard with a fountain", 5.6),
        levant()
            .p(LEAD, FRAME, [6.0, 0.45, 0.55, 0.9, 0.0, 0.0])
            .p(CLAP, TAMBOURINE, [3.0, 0.4, 0.5, 0.4, -12.0, 0.5])
            .room(0.14, 1.8)
            .named("Samai", b, "Ten steps in silk", 5.0),
        levant().p(DEEP, LOW, [4.0, 0.35, 0.55, 0.5, 0.0, 0.0]).p(CLAP, AGOGO, [21.0, 0.3, 0.6, 0.5, -14.0, 0.5]).named(
            "Karsilama",
            b,
            "Wedding in nine",
            4.6,
        ),
        levant()
            .p(DEEP, LOW, [2.0, 0.4, 0.6, 0.5, 0.0, 0.0])
            .p(LEAD, GOBLET, [-1.0, 0.45, 0.65, 0.4, 0.0, 0.1])
            .set(&[(FORCE, 0.7)])
            .named("Lesnoto", b, "Seven round the square", 4.2),
        levant().p(DEEP, LOW, [3.0, 0.3, 0.65, 0.5, 0.0, 0.0]).p(LEAD, GOBLET, [4.0, 0.4, 0.7, 0.3, 0.0, 0.0]).named(
            "Kopanitsa",
            b,
            "Eleven little steps",
            4.5,
        ),
        levant()
            .p(WOOD, AGOGO, [-4.0, 0.12, 0.7, 0.5, -7.0, 0.4])
            .p(DEEP, LOW, [-4.0, 0.6, 0.35, 0.5, 0.0, 0.0])
            .p(LEAD, FRAME, [0.0, 0.5, 0.4, 0.5, -1.0, -0.2])
            .room(0.16, 2.4)
            .named("Gnawa", b, "Iron and night", 5.3),
    ]);
    let b = "India";
    out.extend([
        india().room(0.1, 1.6).named("Teental", b, "Sixteen before supper", 4.8),
        india().p(LEAD, TABLA, [2.0, 0.5, 0.55, 0.4, 0.0, 0.1]).named("Keherwa", b, "Song from the next roof", 3.5),
        india().p(LEAD, TABLA, [-2.0, 0.6, 0.45, 0.4, 0.0, 0.1]).set(&[(FORCE, 0.45), (HUMAN, 0.4)]).room(0.14, 2.0).named(
            "Dadra",
            b,
            "Swing on a tree",
            3.6,
        ),
        india().p(MORE, TRIANGLE, [12.0, 0.65, 0.35, 0.5, -10.0, -0.4]).room(0.16, 2.4).named("Rupak", b, "Seven lamps", 5.7),
        india().p(LEAD, TABLA, [5.0, 0.6, 0.5, 0.3, 0.0, 0.1]).p(SECOND, BAYAN, [3.0, 0.6, 0.45, 0.4, 0.0, -0.15]).room(0.12, 1.8).named(
            "Jhaptal",
            b,
            "Ten by the river",
            3.2,
        ),
        india()
            .p(DEEP, LOW, [7.0, 0.3, 0.75, 0.5, 1.0, 0.0])
            .p(CLAP, TAMBOURINE, [0.0, 0.5, 0.6, 0.7, -8.0, 0.5])
            .set(&[(PRESS, 0.4), (SWING, 0.58), (FORCE, 0.8)])
            .named("Bhangra", b, "Harvest", 3.8),
    ]);
    let b = "Boxes and palms";
    out.extend([
        spain().room(0.12, 1.4).named("Tangos", b, "Two chairs and a bottle", 4.9),
        spain().p(LEAD, CAJON, [2.0, 0.45, 0.6, 0.7, 0.0, 0.0]).set(&[(FORCE, 0.75)]).room(0.1, 1.2).named(
            "Buleria",
            b,
            "Twelve and a half",
            4.5,
        ),
        spain().p(LEAD, CAJON, [0.0, 0.5, 0.5, 0.8, 0.0, 0.0]).p(CLAP, PALMS, [5.0, 0.4, 0.5, 0.5, -8.0, 0.3]).named(
            "Box and brushes",
            b,
            "Song without a drummer",
            4.2,
        ),
        spain()
            .p(LEAD, DJEMBE, [0.0, 0.5, 0.5, 0.6, 0.0, 0.0])
            .p(SECOND, CAJON, [-5.0, 0.5, 0.4, 0.2, -2.0, 0.2])
            .set(&[(HUMAN, 0.5)])
            .room(0.06, 0.8)
            .named("Campfire", b, "Sparks", 5.0),
        spain()
            .p(LEAD, FRAME, [0.0, 0.7, 0.4, 0.0, 0.0, 0.0])
            .p(DEEP, FRAME, [-7.0, 0.8, 0.3, 0.0, 0.0, 0.0])
            .p(CLAP, PALMS, [-5.0, 0.6, 0.4, 0.5, -9.0, 0.5])
            .set(&[(FORCE, 0.4)])
            .room(0.3, 5.0)
            .named("Campfire", b, "Cave", 4.0),
    ]);
    let b = "Never in one room";
    out.extend([
        india()
            .p(DEEP, LOW, [-2.0, 0.6, 0.3, 0.5, 0.0, 0.0])
            .p(WOOD, POT, [0.0, 0.5, 0.5, 0.5, -4.0, 0.5])
            .p(LEAD, TABLA, [0.0, 0.7, 0.5, 0.4, 0.0, 0.1])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.22), (C::REVERB, 1.0), (C::REVERB_MIX, 0.2)])
            .named("Ijexa", b, "Tabla goes to the beach", -0.1),
        mande()
            .p(LEAD, GOBLET, [0.0, 0.5, 0.6, 0.5, 0.0, -0.1])
            .p(SECOND, TABLA, [-5.0, 0.6, 0.5, 0.4, -1.0, 0.3])
            .p(DEEP, CAJON, [-6.0, 0.6, 0.35, 0.0, 0.0, 0.0])
            .named("Gahu", b, "Lost luggage", 3.4),
        brazil()
            .hand(LEAD, 0.9)
            .p(LEAD, POT, [9.0, 0.3, 0.7, 0.3, 0.0, 0.0])
            .p(DEEP, BAYAN, [-5.0, 0.7, 0.4, 0.6, 0.0, 0.0])
            .p(SECOND, BLOCK, [-12.0, 0.7, 0.4, 0.5, -4.0, 0.3])
            .fx(&[(C::PHASER, 1.0), (C::PHASER_MIX, 0.35)])
            .named("Samba", b, "Aquarium", 2.0),
        cuban()
            .set(&[(TUNE_ALL, -9.0), (RING_ALL, 0.8), (HEAT, 0.5)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_AMOUNT, 0.35), (C::REVERB, 1.0), (C::REVERB_MIX, 0.25), (C::REVERB_DECAY, 5.0)])
            .named("Bembe", b, "Giants", -4.0),
        spain()
            .set(&[(TUNE_ALL, 10.0), (RING_ALL, -0.8), (PRESS, 0.5)])
            .fx(&[(C::DRIVE, 1.0), (C::DRIVE_KIND, 4.0), (C::DRIVE_AMOUNT, 0.4)])
            .named("Baiao", b, "Matchbox orchestra", 5.5),
        levant()
            .p(LEAD, BAYAN, [7.0, 0.5, 0.5, 0.5, 0.0, 0.0])
            .p(CLAP, SHAKER, [9.0, 0.2, 0.7, 0.3, -9.0, 0.5])
            .p(WOOD, TRIANGLE, [-12.0, 0.7, 0.4, 0.5, -9.0, 0.5])
            .set(&[(SPEED, 0.0)])
            .fx(&[(C::DELAY, 1.0), (C::DELAY_MIX, 0.3), (C::DELAY_BACK, 0.5)])
            .named("Kopanitsa", b, "Eleven under water", 4.9),
    ]);
    out
}

//! The presets of the bands.

use super::{B, P, at};
use wright_core::Preset;

/// Upper line, what happens above it, lower line, what happens below it, gain.
type Row = [f32; 5];

/// Nothing happens in this band.
const FREE: Row = [-20.0, 0.0, -45.0, 0.0, 0.0];

fn sound(bank: &str, name: &str, cuts: &[f32], rows: &[Row], more: &[(usize, f32)]) -> Preset {
    // What makes room for something else must not be made louder again, so those turn this off.
    let mut all = vec![(P::COUNT as usize, rows.len() as f32 - 1.0), (P::KEEP as usize, 1.0)];
    all.extend(cuts.iter().enumerate().map(|(k, f)| (P::X1 as usize + k, *f)));
    for (k, r) in rows.iter().enumerate() {
        all.extend([
            (at(k, B::HIGH), r[0]),
            (at(k, B::ABOVE), r[1]),
            (at(k, B::LOW), r[2]),
            (at(k, B::BELOW), r[3]),
            (at(k, B::GAIN), r[4]),
        ]);
    }
    all.extend(more);
    Preset::new(bank, name).with(&all)
}

/// The same setting for the first bands.
fn each(n: usize, b: B, x: &[f32]) -> Vec<(usize, f32)> {
    (0..n).map(|k| (at(k, b), x[k.min(x.len() - 1)])).collect()
}

pub fn all() -> Vec<Preset> {
    let g = |p: P, v: f32| (p as usize, v);
    let join = |parts: &[&[(usize, f32)]]| parts.concat();
    let forward = join(&[
        &each(3, B::ATTACK, &[0.014, 0.007, 0.004]),
        &each(3, B::RELEASE, &[0.28, 0.28, 0.13]),
        &each(3, B::KNEE, &[0.0]),
        &each(3, B::RANGE, &[36.0]),
        &[g(P::SOFT_TOP, 1.0)],
    ]);
    let pushed = [[-34.0, 0.985, -41.0, 0.76, 10.0], [-30.0, 0.985, -42.0, 0.76, 6.0], [-35.5, 1.0, -41.0, 0.76, 10.0]];
    let with = |more: &[(usize, f32)]| join(&[&forward, more]);
    let straight = [g(P::PHASE, 1.0), g(P::LOOK, 4.0)];
    vec![
        sound(
            "Start here",
            "Three calm bands",
            &[120.0, 2500.0],
            &[[-26.0, 0.4, -50.0, 0.0, 0.0], [-28.0, 0.33, -50.0, 0.0, 0.0], [-36.0, 0.33, -55.0, 0.0, 0.0]],
            &[],
        ),
        sound("Start here", "Everything forward", &[90.0, 2500.0], &pushed, &with(&[])),
        sound("Start here", "Everything forward, a third", &[90.0, 2500.0], &pushed, &with(&[g(P::AMOUNT, 0.33)])),
        sound(
            "Start here",
            "Quiet parts come up",
            &[150.0, 3000.0],
            &[[-12.0, 0.0, -34.0, 0.4, 0.0], [-12.0, 0.0, -36.0, 0.5, 0.0], [-12.0, 0.0, -44.0, 0.5, 0.0]],
            &join(&[&each(3, B::RANGE, &[10.0]), &[g(P::OUTPUT, -0.5), g(P::SOFT_TOP, 1.0)]]),
        ),
        // ---- whole mixes ----
        sound(
            "Whole mix",
            "Four bands of glue",
            &[110.0, 700.0, 5000.0],
            &[[-24.0, 0.5, -50.0, 0.0, 0.0], [-26.0, 0.33, -50.0, 0.0, 0.0], [-30.0, 0.33, -50.0, 0.0, 0.0], [-38.0, 0.4, -60.0, 0.0, 0.0]],
            &each(4, B::ATTACK, &[0.040, 0.030, 0.020, 0.010]),
        ),
        sound(
            "Whole mix",
            "Bass under control",
            &[130.0],
            &[[-26.0, 0.7, -50.0, 0.2, 0.0], FREE],
            &join(&[&each(1, B::ATTACK, &[0.020]), &each(1, B::RELEASE, &[0.18])]),
        ),
        sound(
            "Whole mix",
            "Hard edge goes soft",
            &[2200.0, 5500.0],
            &[FREE, [-36.0, 0.6, -60.0, 0.0, 0.0], FREE],
            &[(at(1, B::ATTACK), 0.003), (at(1, B::RELEASE), 0.08), (at(1, B::RANGE), 8.0)],
        ),
        sound("Whole mix", "Air comes up", &[6000.0], &[FREE, [-30.0, 0.3, -46.0, 0.5, 1.5]], &[(at(1, B::RANGE), 9.0)]),
        sound(
            "Whole mix",
            "Firm middle below, wide above",
            &[140.0, 4000.0],
            &[[-24.0, 0.4, -50.0, 0.0, 0.0], FREE, [-34.0, 0.25, -50.0, 0.2, 0.0]],
            &each(3, B::WIDTH, &[0.0, 1.0, 1.4]),
        ),
        sound(
            "Whole mix",
            "Sides open up",
            &[300.0, 4000.0],
            &[FREE, [-20.0, 0.0, -36.0, 0.4, 1.0], [-20.0, 0.0, -44.0, 0.5, 1.5]],
            &join(&[&each(3, B::PLACE, &[0.0, 2.0, 2.0]), &each(3, B::RANGE, &[24.0, 8.0, 8.0])]),
        ),
        sound(
            "Whole mix",
            "Dense and loud",
            &[90.0, 350.0, 2000.0, 7000.0],
            &[
                [-28.0, 0.6, -40.0, 0.4, 0.0],
                [-28.0, 0.5, -40.0, 0.4, 0.0],
                [-30.0, 0.5, -42.0, 0.4, 0.0],
                [-36.0, 0.5, -46.0, 0.4, 0.5],
                [-42.0, 0.5, -52.0, 0.4, 1.0],
            ],
            &[g(P::SOFT_TOP, 1.0)],
        ),
        sound(
            "Whole mix",
            "Last polish, straight phase",
            &[100.0, 3500.0],
            &[[-24.0, 0.3, -50.0, 0.0, 0.0], [-26.0, 0.2, -50.0, 0.0, 0.0], [-36.0, 0.25, -55.0, 0.15, 0.0]],
            &straight,
        ),
        sound(
            "Whole mix",
            "Flat mix wakes up",
            &[160.0, 2800.0],
            &[[-24.0, -0.12, -60.0, 0.0, 0.0], [-26.0, -0.10, -60.0, 0.0, 0.0], [-34.0, -0.12, -60.0, 0.0, 0.0]],
            &join(&[&each(3, B::RANGE, &[5.0]), &each(3, B::ATTACK, &[0.004]), &[g(P::OUTPUT, -1.5)]]),
        ),
        // ---- voices ----
        sound(
            "Voices",
            "Softer s sounds",
            &[4800.0, 10_500.0],
            &[FREE, [-38.0, 0.8, -70.0, 0.0, 0.0], [-42.0, 0.5, -70.0, 0.0, 0.0]],
            &join(&[
                &each(3, B::ATTACK, &[0.01, 0.001, 0.001]),
                &each(3, B::RELEASE, &[0.1, 0.05, 0.05]),
                &each(3, B::RANGE, &[24.0, 10.0, 8.0]),
            ]),
        ),
        sound(
            "Voices",
            "Close and even",
            &[180.0, 1200.0, 5500.0],
            &[[-28.0, 0.7, -50.0, 0.0, 0.0], [-28.0, 0.6, -44.0, 0.3, 0.0], [-32.0, 0.5, -46.0, 0.4, 1.0], [-40.0, 0.5, -54.0, 0.3, 1.0]],
            &[],
        ),
        sound(
            "Voices",
            "Podcast",
            &[140.0, 3000.0],
            &[[-30.0, 0.8, -60.0, -0.3, -1.0], [-28.0, 0.65, -40.0, 0.3, 0.0], [-36.0, 0.6, -60.0, -0.1, 0.5]],
            &each(3, B::RELEASE, &[0.25, 0.2, 0.12]),
        ),
        sound("Voices", "Boom of a close microphone", &[230.0], &[[-32.0, 0.8, -60.0, 0.0, 0.0], FREE], &each(1, B::RANGE, &[12.0])),
        sound(
            "Voices",
            "Breath and closeness",
            &[3500.0],
            &[FREE, [-28.0, 0.5, -42.0, 0.6, 1.0]],
            &[(at(1, B::RANGE), 12.0), (at(1, B::KIND), 3.0), (at(1, B::HEAT), 12.0), g(P::OVER, 1.0)],
        ),
        // ---- drums ----
        sound(
            "Drums",
            "Hits jump out",
            &[110.0, 1500.0],
            &[[-24.0, -0.25, -60.0, 0.0, 0.0], [-28.0, -0.25, -60.0, 0.0, 0.0], [-36.0, -0.2, -60.0, 0.0, 0.0]],
            &join(&[
                &each(3, B::RANGE, &[7.0, 7.0, 5.0]),
                &each(3, B::ATTACK, &[0.003, 0.001, 0.001]),
                &each(3, B::RELEASE, &[0.1, 0.06, 0.05]),
                &[g(P::OUTPUT, -3.0), g(P::SOFT_TOP, 1.0)],
            ]),
        ),
        sound(
            "Drums",
            "Room goes away",
            &[120.0, 2500.0],
            &[[-10.0, 0.0, -30.0, -0.5, 0.0], [-10.0, 0.0, -32.0, -0.5, 0.0], [-10.0, 0.0, -40.0, -0.4, 0.0]],
            &join(&[&each(3, B::RANGE, &[18.0]), &each(3, B::ATTACK, &[0.002, 0.001, 0.0005]), &each(3, B::RELEASE, &[0.12, 0.08, 0.06])]),
        ),
        sound(
            "Drums",
            "Room comes closer",
            &[150.0, 3000.0],
            &[[-20.0, 0.5, -30.0, 0.0, 0.0], [-28.0, 0.6, -34.0, 0.7, 0.0], [-36.0, 0.6, -42.0, 0.6, 0.0]],
            &join(&[
                &each(3, B::RANGE, &[16.0]),
                &each(3, B::ATTACK, &[0.010, 0.004, 0.002]),
                &each(3, B::RELEASE, &[0.12, 0.09, 0.07]),
                &[g(P::SOFT_TOP, 1.0)],
            ]),
        ),
        sound(
            "Drums",
            "Kick stays, cymbals behave",
            &[100.0, 6000.0],
            &[[-26.0, 0.5, -44.0, 0.3, 1.0], FREE, [-42.0, 0.7, -70.0, 0.0, -1.0]],
            &each(3, B::ATTACK, &[0.030, 0.010, 0.001]),
        ),
        sound(
            "Drums",
            "Dirt in the middle",
            &[140.0, 900.0, 5000.0],
            &[FREE, [-26.0, 0.5, -40.0, 0.4, 0.0], [-30.0, 0.5, -42.0, 0.4, 0.0], FREE],
            &[
                (at(1, B::KIND), 2.0),
                (at(1, B::HEAT), 22.0),
                (at(2, B::KIND), 2.0),
                (at(2, B::HEAT), 24.0),
                g(P::OVER, 2.0),
                g(P::SOFT_TOP, 1.0),
            ],
        ),
        // ---- instruments ----
        sound(
            "Instruments",
            "Bass: firm below, alive above",
            &[180.0, 1200.0],
            &[[-28.0, 0.85, -40.0, 0.5, 0.0], [-28.0, 0.3, -50.0, 0.0, 0.5], [-38.0, 0.0, -50.0, 0.3, 1.0]],
            &[(at(1, B::KIND), 1.0), (at(1, B::HEAT), 14.0), (at(0, B::WIDTH), 0.0), g(P::OVER, 1.0), g(P::OUTPUT, -1.0)],
        ),
        sound(
            "Instruments",
            "Acoustic guitar, less boom",
            &[90.0, 260.0, 4500.0],
            &[FREE, [-34.0, 0.7, -60.0, 0.0, 0.0], FREE, [-40.0, 0.3, -56.0, 0.3, 1.0]],
            &each(4, B::RANGE, &[24.0, 9.0, 24.0, 8.0]),
        ),
        sound(
            "Instruments",
            "Piano, soft hands",
            &[250.0, 2500.0],
            &[[-28.0, 0.3, -50.0, 0.2, 0.0], [-30.0, 0.4, -46.0, 0.3, 0.0], [-40.0, 0.6, -52.0, 0.3, 0.0]],
            &each(3, B::ATTACK, &[0.015, 0.008, 0.003]),
        ),
        sound(
            "Instruments",
            "Electric guitar, tight palm",
            &[170.0, 3500.0],
            &[[-32.0, 0.85, -60.0, 0.0, 0.0], [-26.0, 0.3, -46.0, 0.2, 0.5], [-40.0, 0.5, -60.0, 0.0, -1.0]],
            &each(3, B::ATTACK, &[0.006, 0.015, 0.004]),
        ),
        sound(
            "Instruments",
            "Synth, thick and shining",
            &[200.0, 1800.0, 6500.0],
            &[[-28.0, 0.7, -38.0, 0.6, 0.0], [-28.0, 0.6, -38.0, 0.5, 0.0], [-34.0, 0.6, -44.0, 0.6, 1.0], [-40.0, 0.6, -50.0, 0.7, 2.0]],
            &[
                (at(0, B::KIND), 4.0),
                (at(0, B::HEAT), 12.0),
                (at(3, B::WIDTH), 1.5),
                (at(2, B::WIDTH), 1.25),
                g(P::OVER, 1.0),
                g(P::SOFT_TOP, 1.0),
            ],
        ),
        // ---- one moves the other, from outside or from another band ----
        sound(
            "One moves the other",
            "Low end makes room for the kick",
            &[140.0],
            &[[-30.0, 0.8, -70.0, 0.0, 0.0], FREE],
            &[(at(0, B::KEY), 1.0), (at(0, B::ATTACK), 0.002), (at(0, B::RELEASE), 0.14), (at(0, B::RANGE), 14.0), g(P::KEEP, 0.0)],
        ),
        sound(
            "One moves the other",
            "Music steps behind the voice",
            &[350.0, 5000.0],
            &[FREE, [-34.0, 0.5, -70.0, 0.0, 0.0], [-44.0, 0.4, -70.0, 0.0, 0.0]],
            &join(&[
                &each(3, B::KEY, &[0.0, 1.0, 1.0]),
                &each(3, B::RANGE, &[24.0, 7.0, 5.0]),
                &each(3, B::RELEASE, &[0.2, 0.35, 0.35]),
                &[g(P::KEEP, 0.0)],
            ]),
        ),
        sound(
            "One moves the other",
            "Opens with the other sound",
            &[200.0, 3000.0],
            &[[-10.0, 0.0, -30.0, -0.5, 0.0], [-10.0, 0.0, -34.0, -0.5, 0.0], [-10.0, 0.0, -44.0, -0.5, 0.0]],
            &join(&[&each(3, B::KEY, &[1.0]), &each(3, B::RANGE, &[16.0]), &each(3, B::RELEASE, &[0.12]), &[g(P::KEEP, 0.0)]]),
        ),
        sound(
            "One moves the other",
            "Kick makes the low mids step back",
            &[90.0, 500.0],
            &[FREE, [-30.0, 0.7, -70.0, 0.0, 0.0], FREE],
            &[(at(1, B::KEY), 2.0), (at(1, B::ATTACK), 0.002), (at(1, B::RELEASE), 0.12), (at(1, B::RANGE), 9.0), g(P::KEEP, 0.0)],
        ),
        // ---- special ----
        sound(
            "Special",
            "Six flat bands",
            &[100.0, 300.0, 900.0, 2700.0, 8000.0],
            &[
                [-34.0, 1.0, -36.0, 0.9, 10.0],
                [-34.0, 1.0, -36.0, 0.9, 10.0],
                [-36.0, 1.0, -38.0, 0.9, 10.0],
                [-40.0, 1.0, -42.0, 0.9, 10.0],
                [-44.0, 1.0, -46.0, 0.9, 10.0],
                [-50.0, 1.0, -52.0, 0.9, 10.0],
            ],
            &join(&[&each(6, B::ATTACK, &[0.012, 0.007, 0.004, 0.003, 0.002, 0.002]), &[g(P::SOFT_TOP, 1.0), g(P::LOOK, 3.0)]]),
        ),
        sound(
            "Special",
            "Everything forward, quick and dirty",
            &[90.0, 2500.0],
            &pushed,
            &with(&[
                g(P::TIME, 0.15),
                (at(1, B::KIND), 2.0),
                (at(1, B::HEAT), 26.0),
                (at(2, B::KIND), 3.0),
                (at(2, B::HEAT), 18.0),
                g(P::OVER, 2.0),
            ]),
        ),
        sound("Special", "Everything forward, slow breath", &[90.0, 2500.0], &pushed, &with(&[g(P::TIME, 6.0), g(P::MIX, 0.8)])),
        sound(
            "Special",
            "Inside out",
            &[200.0, 2500.0],
            &[[-30.0, 1.0, -34.0, 0.9, -3.0], [-26.0, -0.3, -60.0, 0.0, 0.0], [-42.0, 1.0, -46.0, 0.9, 3.0]],
            &join(&[&each(3, B::RANGE, &[24.0, 9.0, 24.0]), &[g(P::SOFT_TOP, 1.0), g(P::OUTPUT, -2.0)]]),
        ),
        sound(
            "Special",
            "Old tape machine",
            &[200.0, 4000.0],
            &[[-26.0, 0.3, -50.0, 0.0, 0.5], [-26.0, 0.25, -50.0, 0.0, 0.0], [-36.0, 0.6, -60.0, 0.0, -1.5]],
            &join(&[&each(3, B::KIND, &[4.0, 1.0, 2.0]), &each(3, B::HEAT, &[14.0, 12.0, 14.0]), &[g(P::OVER, 1.0)]]),
        ),
    ]
}

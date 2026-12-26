//! The built-in sounds of Ensemblewright.

use super::P::{self, *};
use super::STEPS;
use wright_core::Preset;
use wright_core::common::C;

pub fn all() -> Vec<Preset> {
    // The sections that are on, by the first letters of their tabs: contraBass, Cello, Viola,
    // vIolin, Trumpet, Horn, cHoir (O for its open mouth), orGan, cLavichord.
    let s = |bank: &str, name: &str, tabs: &str, set: &[(P, f32)]| {
        let on: Vec<(usize, f32)> =
            "BCVITHOGL".chars().enumerate().map(|(k, c)| (ON_BASS as usize + k, tabs.contains(c) as u8 as f32)).collect();
        Preset::new(bank, name).with(&on).with(set)
    };
    let own = super::DEFS.len();
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(own, set);
    let hall = [(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_MIX, 0.28), (C::REVERB_DECAY, 3.0)];
    let plate = [(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_MIX, 0.25), (C::REVERB_DECAY, 2.0)];
    let space = [(C::REVERB, 1.0), (C::REVERB_KIND, 5.0), (C::REVERB_MIX, 0.48), (C::REVERB_DECAY, 9.0)];
    let echo = [
        (C::DELAY, 1.0),
        (C::DELAY_KIND, 1.0),
        (C::DELAY_MIX, 0.28),
        (C::DELAY_TIME, 0.45),
        (C::DELAY_BACK, 0.5),
        (C::REVERB, 1.0),
        (C::REVERB_MIX, 0.2),
        (C::REVERB_DECAY, 3.5),
    ];
    let steps = |p: Preset, x: [f32; 16]| p.array(STEPS, x.to_vec());
    let (strings, choir, brass, phased, layers, moving, films) =
        ("Strings", "Choirs", "Brass and organ", "Through the phaser", "With the synthesizer", "Pulses and arpeggios", "Films and strange");
    // Synthesizer: level, wave, octave, cutoff, peak, envelope, then attack to release.
    let syn = |level: f32, wave: f32, octave: f32, cut: f32, res: f32, env: f32, adsr: [f32; 4]| {
        [
            (S_LEVEL, level),
            (S_WAVE, wave),
            (S_OCTAVE, octave),
            (S_CUT, cut),
            (S_RES, res),
            (S_ENV, env),
            (SA, adsr[0]),
            (SD, adsr[1]),
            (SS, adsr[2]),
            (SR, adsr[3]),
        ]
    };
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    let mut all = vec![
        // ---- strings ----
        fx(s(strings, "String ensemble", "VI", &[(ATTACK, 0.10), (RELEASE, 0.9)]), &hall),
        fx(s(strings, "Violins only", "I", &[(ATTACK, 0.08), (RELEASE, 0.7)]), &hall),
        fx(s(strings, "Violas, dark", "V", &[(BRIGHT, -0.35), (ATTACK, 0.2), (RELEASE, 1.2)]), &hall),
        fx(s(strings, "Whole orchestra", "BCVI", &[(ATTACK, 0.15), (RELEASE, 1.0)]), &hall),
        fx(s(strings, "Celli and basses", "BC", &[(ATTACK, 0.06), (RELEASE, 0.5), (BRIGHT, 0.2)]), &plate),
        s(strings, "Straight from the box, dry", "VI", &[(ATTACK, 0.05), (RELEASE, 0.4), (ENS, 1.0)]),
        fx(s(strings, "Slow crescendo", "CVI", &[(ATTACK, 2.6), (RELEASE, 3.5)]), &hall),
        fx(s(strings, "Disco stabs", "I", &[(ATTACK, 0.006), (RELEASE, 0.35), (BRIGHT, 0.35), (THIN, 300.0)]), &plate),
        fx(s(strings, "Icy winter strings", "I", &[(ATTACK, 0.7), (RELEASE, 2.4), (THIN, 500.0), (BRIGHT, 0.5), (ENS_AGE, 0.6)]), &space),
        fx(
            s(
                strings,
                "Low strings below middle C",
                "BCVI",
                &[(LOW_BELOW, 60.0), (ONE_LOW, 1.0), (V_BASS, 0.85), (ATTACK, 0.08), (RELEASE, 0.8)],
            ),
            &hall,
        ),
        fx(
            s(
                strings,
                "All keys, one envelope",
                "VI",
                &[(KEYING, 1.0), (ATTACK, 0.5), (RELEASE, 1.8), (CUT, 3500.0), (CUT_ENV, 0.6), (RES, 0.15)],
            ),
            &hall,
        ),
        fx(
            s(strings, "Sepia photograph", "VI", &[(ENS, 5.0), (BRIGHT, -0.2), (DRIFT, 0.8), (STAIRS, 1.0), (THIN, 180.0), (CUT, 4200.0)]),
            &plate,
        ),
        fx(s(strings, "Two lines, sweeter", "VI", &[(ENS, 3.0), (ENS_SLOW, 0.7), (ENS_FAST, 0.25), (ATTACK, 0.2), (RELEASE, 1.2)]), &hall),
        fx(
            s(
                strings,
                "Solo voice with vibrato",
                "I",
                &[
                    (ENS_MIX, 0.45),
                    (VIB_DEEP, 22.0),
                    (VIB_WAIT, 0.35),
                    (ATTACK, 0.06),
                    (RELEASE, 0.25),
                    (R_ON, 1.0),
                    (R1_HZ, 480.0),
                    (R2_HZ, 1300.0),
                    (R3_HZ, 3100.0),
                ],
            ),
            &hall,
        ),
        // ---- choirs ----
        fx(s(choir, "Electric choir, ah", "O", &[(VOWEL, 2.0), (ATTACK, 0.18), (RELEASE, 0.9), (VIB_DEEP, 9.0)]), &hall),
        fx(s(choir, "Humming, oo", "O", &[(VOWEL, 0.0), (ATTACK, 0.35), (RELEASE, 1.4), (VIB_DEEP, 8.0), (V_CHOIR, 0.85)]), &space),
        fx(s(choir, "From oh to ee on the mod wheel", "O", &[(VOWEL, 1.0), (ATTACK, 0.15), (RELEASE, 0.8)]), &hall)
            .moved(own, 0, 3, VOWEL, 0.75),
        fx(s(choir, "Singing slowly to itself", "O", &[(VOWEL, 1.6), (ATTACK, 0.8), (RELEASE, 2.5)]), &space)
            .moved(own, 0, 1, VOWEL, 0.35)
            .fx(own, &[(C::LFO1_RATE, 0.09)]),
        fx(s(choir, "Choir over strings", "OVI", &[(VOWEL, 2.0), (V_VIOLA, 0.5), (V_VIOLIN, 0.5), (ATTACK, 0.4), (RELEASE, 1.8)]), &hall),
        fx(s(choir, "Monks and basses", "OBC", &[(VOWEL, 0.7), (BRIGHT, -0.3), (ATTACK, 0.5), (RELEASE, 2.0), (V_BASS, 0.6)]), &space),
        fx(s(choir, "Voices from a tin", "O", &[(VOWEL, 3.2), (ENS, 1.0), (THIN, 420.0), (ENS_AGE, 1.0), (STAIRS, 1.0)]), &plate),
        // ---- brass and organ ----
        fx(s(brass, "Trumpets of the box", "T", &[(ATTACK, 0.05), (RELEASE, 0.25), (BRASS, 0.7)]), &plate),
        fx(s(brass, "Horns, far", "H", &[(ATTACK, 0.12), (RELEASE, 0.6), (BRASS, 0.5)]), &space),
        fx(s(brass, "Brass section", "TH", &[(ATTACK, 0.07), (RELEASE, 0.3), (BRASS, 0.85), (BRIGHT, 0.3)]), &hall),
        fx(s(brass, "Brass and strings", "THVI", &[(ATTACK, 0.12), (RELEASE, 0.8), (BRASS, 0.6), (V_VIOLA, 0.5), (V_VIOLIN, 0.5)]), &hall),
        fx(s(brass, "Plastic organ", "G", &[(ATTACK, 0.005), (RELEASE, 0.06), (ENS, 4.0)]), &plate),
        fx(s(brass, "Organ in the ensemble", "GI", &[(ATTACK, 0.02), (RELEASE, 0.4), (V_VIOLIN, 0.4), (ENS_FAST, 0.7)]), &hall),
        fx(
            s(brass, "Clavichord", "L", &[(ATTACK, 0.003), (RELEASE, 0.12), (CLAV_TIME, 1.8), (ENS, 0.0), (E_BRASS, 0.0)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.8), (C::COMP_SPEED, 0.93)],
        ),
        fx(
            s(
                brass,
                "Harpsichord of silicon",
                "L",
                &[
                    (ATTACK, 0.003),
                    (RELEASE, 0.09),
                    (CLAV_TIME, 1.5),
                    (BRIGHT, 0.45),
                    (THIN, 180.0),
                    (ENS, 1.0),
                    (ENS_MIX, 0.35),
                    (E_BRASS, 1.0),
                ],
            ),
            &[
                (C::COMP, 1.0),
                (C::COMP_AMOUNT, 0.9),
                (C::COMP_SPEED, 1.0),
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 0.0),
                (C::DRIVE_AMOUNT, 0.35),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 1.0),
                (C::REVERB_MIX, 0.18),
            ],
        ),
        fx(
            s(
                brass,
                "Fanfare with choir",
                "TO",
                &[(ATTACK, 0.05), (RELEASE, 0.7), (BRASS, 0.9), (BRIGHT, 0.2), (VOWEL, 2.5), (V_CHOIR, 0.55)],
            ),
            &hall,
        ),
        fx(
            s(
                brass,
                "Mellow organ and horns",
                "GH",
                &[(ATTACK, 0.03), (RELEASE, 0.35), (ENS, 4.0), (BRIGHT, -0.5), (V_HORN, 0.45), (BRASS, 0.2)],
            ),
            &plate,
        ),
        fx(
            s(
                brass,
                "Clavichord in the choir loft",
                "LO",
                &[(ATTACK, 0.4), (RELEASE, 1.2), (CLAV_TIME, 1.4), (VOWEL, 1.4), (V_CLAV, 0.85), (V_CHOIR, 0.5)],
            ),
            &hall,
        ),
        // ---- phased ----
        fx(
            s(
                phased,
                "Fresh air",
                "VI",
                &[
                    (PHASE, 1.0),
                    (PHASE_KIND, 0.0),
                    (PHASE_SPEED, 0.16),
                    (PHASE_DEPTH, 0.85),
                    (PHASE_BACK, 0.5),
                    (ATTACK, 0.4),
                    (RELEASE, 2.4),
                ],
            ),
            &echo,
        ),
        fx(
            s(
                phased,
                "Slow comet",
                "CVI",
                &[
                    (PHASE, 1.0),
                    (PHASE_KIND, 1.0),
                    (PHASE_SPEED, 0.06),
                    (PHASE_DEPTH, 0.9),
                    (PHASE_BACK, 0.6),
                    (ATTACK, 1.2),
                    (RELEASE, 4.0),
                ],
            ),
            &space,
        ),
        fx(
            s(
                phased,
                "Rubber strings",
                "VI",
                &[(PHASE, 1.0), (PHASE_KIND, 2.0), (PHASE_SPEED, 0.7), (PHASE_DEPTH, 0.6), (PHASE_BACK, 0.3), (RELEASE, 0.6)],
            ),
            &hall,
        ),
        fx(
            s(
                phased,
                "Phased choir",
                "O",
                &[
                    (PHASE, 1.0),
                    (PHASE_KIND, 1.0),
                    (PHASE_SPEED, 0.2),
                    (PHASE_DEPTH, 0.75),
                    (PHASE_BACK, 0.45),
                    (VOWEL, 2.2),
                    (ATTACK, 0.4),
                    (RELEASE, 1.8),
                ],
            ),
            &space,
        ),
        fx(
            s(
                phased,
                "Berlin, second night",
                "VI",
                &[
                    (PHASE, 1.0),
                    (PHASE_KIND, 1.0),
                    (PHASE_SPEED, 0.11),
                    (PHASE_DEPTH, 0.8),
                    (PHASE_BACK, 0.65),
                    (ENS, 5.0),
                    (CUT, 5200.0),
                    (ATTACK, 0.9),
                    (RELEASE, 3.2),
                ],
            ),
            &echo,
        ),
        fx(
            s(
                phased,
                "Lamp and eyes on strings",
                "VIO",
                &[(PHASE, 1.0), (PHASE_KIND, 3.0), (PHASE_SPEED, 1.1), (PHASE_DEPTH, 0.8), (V_CHOIR, 0.4), (ATTACK, 0.2), (RELEASE, 1.0)],
            ),
            &hall,
        ),
        // ---- with the synthesizer ----
        fx(
            s(
                layers,
                "Warm bed",
                "VI",
                &with(&syn(0.7, 0.0, -1.0, 700.0, 0.15, 0.25, [0.6, 2.0, 0.7, 1.8]), &[(ATTACK, 0.6), (RELEASE, 2.0), (BRIGHT, -0.2)]),
            ),
            &hall,
        ),
        fx(
            s(
                layers,
                "Bell inside the cloud",
                "VI",
                &with(
                    &syn(0.65, 2.0, 1.0, 3200.0, 0.1, 0.35, [0.002, 1.6, 0.0, 1.4]),
                    &[(ATTACK, 0.7), (RELEASE, 2.2), (V_VIOLA, 0.55), (V_VIOLIN, 0.55)],
                ),
            ),
            &space,
        ),
        fx(
            s(
                layers,
                "Pulse and choir",
                "O",
                &with(
                    &syn(0.6, 1.0, 0.0, 1100.0, 0.25, 0.4, [0.05, 1.0, 0.5, 0.9]),
                    &[(S_WIDTH, 0.35), (VOWEL, 1.6), (ATTACK, 0.4), (RELEASE, 1.4)],
                ),
            ),
            &hall,
        ),
        fx(
            s(
                layers,
                "Deep saws below the violins",
                "I",
                &with(&syn(0.75, 3.0, -1.0, 420.0, 0.3, 0.35, [0.02, 1.2, 0.6, 0.8]), &[(E_SYNTH, 0.0), (ATTACK, 0.2), (RELEASE, 1.0)]),
            ),
            &hall,
        ),
        fx(s(layers, "Only the synthesizer", "", &syn(0.85, 0.0, 0.0, 900.0, 0.3, 0.55, [0.01, 0.9, 0.45, 0.6])), &plate),
        fx(
            s(
                layers,
                "Bright poly brass",
                "TH",
                &with(
                    &syn(0.7, 0.0, 0.0, 600.0, 0.15, 0.6, [0.05, 0.5, 0.6, 0.3]),
                    &[(ATTACK, 0.05), (RELEASE, 0.3), (V_TRUMPET, 0.5), (V_HORN, 0.5)],
                ),
            ),
            &plate,
        ),
        fx(
            s(
                layers,
                "Plucks over a slow tide",
                "CVI",
                &with(&syn(0.75, 1.0, 1.0, 900.0, 0.35, 0.6, [0.002, 0.4, 0.0, 0.5]), &[(ATTACK, 1.8), (RELEASE, 3.0), (E_SYNTH, 0.0)]),
            ),
            &echo,
        ),
        fx(s(layers, "Pizzicato of the box", "", &syn(0.9, 3.0, 0.0, 1300.0, 0.2, 0.45, [0.001, 0.16, 0.0, 0.18])), &hall),
        fx(
            s(
                layers,
                "Glass bowls",
                "I",
                &with(
                    &syn(0.85, 2.0, 1.0, 6000.0, 0.0, 0.0, [0.25, 1.0, 0.9, 2.2]),
                    &[(V_VIOLIN, 0.25), (ATTACK, 1.0), (RELEASE, 2.8), (THIN, 700.0), (VIB_DEEP, 6.0), (S_DETUNE, 3.0)],
                ),
            ),
            &space,
        ),
        fx(
            s(
                layers,
                "Resonant sunrise",
                "VI",
                &with(&syn(0.6, 0.0, 0.0, 300.0, 0.7, 0.7, [3.0, 4.0, 0.7, 3.0]), &[(ATTACK, 2.0), (RELEASE, 3.5)]),
            ),
            &space,
        ),
        // ---- moving ----
        fx(
            steps(
                s(moving, "Sixteenths at the train window", "VI", &[(PULSE, 1.0), (PULSE_RATE, 4.0), (ATTACK, 0.05), (RELEASE, 1.0)]),
                [1.0, 0.25, 0.6, 0.25, 0.9, 0.25, 0.6, 0.35, 1.0, 0.25, 0.6, 0.25, 0.9, 0.5, 0.7, 0.4],
            ),
            &echo,
        ),
        fx(
            steps(
                s(moving, "Off beat strings", "I", &[(PULSE, 1.0), (PULSE_RATE, 2.0), (PULSE_SOFT, 0.15), (BRIGHT, 0.2), (RELEASE, 0.4)]),
                [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.3, 1.0],
            ),
            &plate,
        ),
        fx(
            s(
                moving,
                "Arpeggio under a choir",
                "O",
                &with(
                    &syn(0.75, 1.0, 0.0, 800.0, 0.4, 0.6, [0.002, 0.3, 0.1, 0.25]),
                    &[(PLAY, 1.0), (RATE, 4.0), (SPAN, 2.0), (VOWEL, 1.0), (ATTACK, 0.9), (RELEASE, 2.0), (E_SYNTH, 0.0)],
                ),
            ),
            &echo,
        ),
        fx(
            s(
                moving,
                "Up and down in space",
                "VI",
                &with(
                    &syn(0.8, 0.0, 0.0, 500.0, 0.5, 0.65, [0.002, 0.35, 0.0, 0.3]),
                    &[
                        (PLAY, 3.0),
                        (RATE, 4.0),
                        (SPAN, 3.0),
                        (GATE, 0.4),
                        (ATTACK, 1.5),
                        (RELEASE, 3.0),
                        (PHASE, 1.0),
                        (PHASE_SPEED, 0.12),
                        (E_SYNTH, 0.0),
                    ],
                ),
            ),
            &echo,
        ),
        fx(
            steps(
                s(
                    moving,
                    "Night road",
                    "VI",
                    &with(
                        &syn(0.85, 3.0, -1.0, 300.0, 0.5, 0.6, [0.002, 0.22, 0.15, 0.12]),
                        &[
                            (PLAY, 1.0),
                            (RATE, 4.0),
                            (SPAN, 1.0),
                            (GATE, 0.55),
                            (E_SYNTH, 0.0),
                            (PULSE, 0.8),
                            (PULSE_RATE, 2.0),
                            (PULSE_SOFT, 0.6),
                            (ATTACK, 0.2),
                            (RELEASE, 1.4),
                        ],
                    ),
                ),
                [0.2, 0.6, 0.9, 1.0, 0.2, 0.6, 0.9, 1.0, 0.2, 0.6, 0.9, 1.0, 0.2, 0.6, 0.9, 1.0],
            ),
            &echo,
        ),
        fx(
            s(
                moving,
                "By chance",
                "V",
                &with(
                    &syn(0.8, 2.0, 1.0, 2500.0, 0.2, 0.3, [0.002, 0.5, 0.0, 0.6]),
                    &[(PLAY, 4.0), (RATE, 5.0), (SPAN, 3.0), (ATTACK, 1.2), (RELEASE, 2.5), (BRIGHT, -0.4)],
                ),
            ),
            &space,
        ),
        fx(
            s(
                moving,
                "Held bass line, strings on top",
                "I",
                &with(
                    &syn(0.9, 3.0, -2.0, 350.0, 0.45, 0.55, [0.002, 0.25, 0.2, 0.15]),
                    &[(PLAY, 5.0), (RATE, 2.0), (SPAN, 1.0), (HOLD, 1.0), (GATE, 0.7), (E_SYNTH, 0.0), (ATTACK, 0.4)],
                ),
            ),
            &plate,
        ),
        fx(
            steps(
                s(
                    moving,
                    "Heartbeat celli",
                    "BC",
                    &[(PULSE, 0.9), (PULSE_RATE, 2.0), (PULSE_SOFT, 0.5), (ATTACK, 0.05), (RELEASE, 0.7), (BRIGHT, -0.2)],
                ),
                [1.0, 0.6, 0.0, 0.0, 1.0, 0.6, 0.0, 0.0, 1.0, 0.6, 0.0, 0.0, 1.0, 0.6, 0.0, 0.3],
            ),
            &hall,
        ),
        fx(
            steps(
                s(moving, "Triplet lights", "IO", &[(PULSE, 1.0), (PULSE_RATE, 3.0), (PULSE_SOFT, 0.25), (VOWEL, 3.4), (RELEASE, 1.2)]),
                [1.0, 0.3, 0.3, 0.8, 0.3, 0.3, 1.0, 0.3, 0.6, 0.8, 0.3, 0.6, 1.0, 0.0, 0.7, 0.4],
            ),
            &echo,
        ),
        // ---- films ----
        fx(
            s(
                films,
                "Empty planet",
                "CVI",
                &[
                    (ATTACK, 3.0),
                    (RELEASE, 6.0),
                    (R_ON, 1.0),
                    (R1_HZ, 180.0),
                    (R2_HZ, 620.0),
                    (R3_HZ, 2100.0),
                    (R1_V, 12.0),
                    (R2_V, 8.0),
                    (R3_V, 4.0),
                    (R_DRY, 0.1),
                    (DRIFT, 0.7),
                ],
            ),
            &space,
        ),
        fx(
            s(
                films,
                "Dream sequence",
                "VI",
                &[(ENS_SLOW, 1.0), (ENS_FAST, 1.0), (FAST_HZ, 7.5), (SLOW_HZ, 1.1), (ATTACK, 0.6), (RELEASE, 2.5)],
            ),
            &space,
        ),
        fx(
            s(
                films,
                "The machine is afraid",
                "VIT",
                &[(VIB_DEEP, 45.0), (VIB_SPEED, 7.5), (VIB_WAIT, 0.0), (DRIFT, 1.0), (ATTACK, 0.02), (RELEASE, 0.6), (THIN, 350.0)],
            ),
            &plate,
        ),
        fx(
            s(
                films,
                "Broken chips",
                "VIG",
                &[(ENS, 5.0), (ENS_AGE, 1.0), (STAIRS, 1.0), (SLOW_HZ, 0.21), (ENS_SLOW, 1.0), (CUT, 2600.0), (RES, 0.45), (DRIFT, 1.0)],
            ),
            &plate,
        ),
        fx(
            s(
                films,
                "Resonator moves",
                "VI",
                &[
                    (R_ON, 1.0),
                    (R1_Q, 0.7),
                    (R2_Q, 0.8),
                    (R3_Q, 0.7),
                    (R1_V, 12.0),
                    (R2_V, 14.0),
                    (R3_V, 9.0),
                    (R_DRY, 0.05),
                    (ATTACK, 0.8),
                    (RELEASE, 2.4),
                ],
            ),
            &hall,
        )
        .moved(own, 0, 1, R2_HZ, 0.4)
        .moved(own, 1, 2, R3_HZ, -0.3)
        .fx(own, &[(C::LFO1_RATE, 0.14), (C::LFO2_RATE, 0.09)]),
        fx(
            s(
                films,
                "Glacier",
                "BVI",
                &with(
                    &syn(0.5, 2.0, 1.0, 5000.0, 0.1, 0.0, [2.0, 1.0, 1.0, 5.0]),
                    &[(ATTACK, 4.0), (RELEASE, 8.0), (BRIGHT, -0.1), (V_VIOLA, 0.5)],
                ),
            ),
            &space,
        ),
        fx(
            s(
                films,
                "Cathedral under water",
                "BCVO",
                &[
                    (ENS, 5.0),
                    (ENS_AGE, 0.8),
                    (CUT, 900.0),
                    (RES, 0.5),
                    (VOWEL, 0.4),
                    (ATTACK, 1.6),
                    (RELEASE, 4.5),
                    (PHASE, 1.0),
                    (PHASE_KIND, 2.0),
                    (PHASE_SPEED, 0.09),
                    (PHASE_DEPTH, 0.5),
                ],
            ),
            &space,
        ),
        fx(s(films, "Filter that breathes", "VI", &[(CUT, 900.0), (RES, 0.6), (ATTACK, 0.3), (RELEASE, 1.5)]), &hall)
            .moved(own, 0, 1, CUT, 0.3)
            .fx(own, &[(C::LFO1_RATE, 0.22)]),
        fx(
            s(
                films,
                "Final credits",
                "CVITHO",
                &[(ATTACK, 0.25), (RELEASE, 1.6), (V_TRUMPET, 0.4), (V_HORN, 0.5), (V_CHOIR, 0.4), (VOWEL, 2.0)],
            ),
            &hall,
        ),
        fx(
            s(
                films,
                "Radio play, 1974",
                "VI",
                &[(ENS, 1.0), (THIN, 420.0), (CUT, 3000.0), (ENS_AGE, 0.9), (STAIRS, 0.8), (ATTACK, 0.1), (RELEASE, 0.5)],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.4)],
        ),
        fx(s(films, "Pressure opens the sky", "CVI", &[(KEYING, 1.0), (CUT, 700.0), (RES, 0.35), (ATTACK, 0.7), (RELEASE, 2.8)]), &space)
            .moved(own, 0, 4, CUT, 0.8)
            .moved(own, 1, 3, CUT, 0.8),
    ];
    all.extend(more());
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

const OWN: usize = super::DEFS.len();

/// What the first three macros do in every sound of [`MORE`]; the fourth one moves the reverb.
const MACROS: [(usize, usize, f32); 3] = [(10, VOWEL as usize, 0.6), (11, BRIGHT as usize, 0.5), (12, ATTACK as usize, 0.5)];

/// The sounds of [`MORE`] as presets.
fn more() -> Vec<Preset> {
    let mut all = Vec::with_capacity(MORE.iter().map(|b| b.1.len()).sum());
    for (bank, sounds) in MORE {
        for (name, level, room, extra, own, fx, moved) in *sounds {
            let on: Vec<(usize, f32)> =
                "BCVITHOGL".chars().enumerate().map(|(k, c)| (ON_BASS as usize + k, extra.0.contains(c) as u8 as f32)).collect();
            let mut p = Preset::new(bank, name).with(&on).with(own).with(&[(LEVEL, *level)]);
            if !extra.1.is_empty() {
                p = p.array(STEPS, extra.1.to_vec());
            }
            if room[1] > 0.0 {
                p = p.fx(OWN, &[(C::REVERB, 1.0), (C::REVERB_KIND, room[0]), (C::REVERB_MIX, room[1]), (C::REVERB_DECAY, room[2])]);
            }
            p = p.fx(OWN, fx);
            let hall = (room[1] > 0.0).then_some((13, OWN + C::REVERB_MIX as usize, 0.5));
            for (slot, (source, to, amount)) in moved.iter().copied().chain(MACROS).chain(hall).take(6).enumerate() {
                p = p.moved(OWN, slot, source, to, amount);
            }
            all.push(p);
        }
    }
    all
}

/// Name, level (measured), reverb (kind, share, seconds), tabs and steps, own controls, effects, movement (source, target, amount).
type Sound =
    (&'static str, f32, [f32; 3], (&'static str, &'static [f32]), &'static [(P, f32)], &'static [(C, f32)], &'static [(usize, usize, f32)]);

/// The later sounds, by bank. A table, so that they cost no code.
const MORE: &[(&str, &[Sound])] = &[
    (
        "More choirs",
        &[
            (
                "Choir, oh, slow doors",
                6.1,
                [2.0, 0.3, 3.4],
                ("O", &[]),
                &[(VOWEL, 1.0), (ATTACK, 0.7), (RELEASE, 1.8), (VIB_DEEP, 7.0)],
                &[],
                &[],
            ),
            (
                "Choir, eh, bright and near",
                7.5,
                [3.0, 0.14, 1.4],
                ("O", &[]),
                &[(VOWEL, 3.0), (ATTACK, 0.08), (RELEASE, 0.5), (BRIGHT, 0.45), (THIN, 160.0)],
                &[],
                &[],
            ),
            (
                "Choir, ee, silver",
                7.0,
                [5.0, 0.4, 7.0],
                ("O", &[]),
                &[(VOWEL, 4.0), (ATTACK, 0.5), (RELEASE, 2.6), (BRIGHT, 0.4), (THIN, 380.0), (VIB_DEEP, 6.0)],
                &[],
                &[],
            ),
            (
                "Boys of the box",
                -1.6,
                [4.0, 0.32, 5.0],
                ("O", &[]),
                &[
                    (VOWEL, 0.9),
                    (ATTACK, 0.2),
                    (RELEASE, 1.2),
                    (THIN, 330.0),
                    (R_ON, 1.0),
                    (R1_HZ, 520.0),
                    (R1_V, 8.0),
                    (R2_HZ, 1650.0),
                    (R2_V, 10.0),
                    (R3_HZ, 4200.0),
                    (R3_V, 8.0),
                    (R_DRY, 0.25),
                    (DRIFT, 0.1),
                ],
                &[],
                &[],
            ),
            (
                "Basses of the box",
                4.5,
                [4.0, 0.22, 4.0],
                ("OB", &[]),
                &[(VOWEL, 0.6), (CUT, 850.0), (RES, 0.3), (BRIGHT, -0.4), (V_BASS, 0.4), (ATTACK, 0.3), (RELEASE, 1.3)],
                &[],
                &[],
            ),
            (
                "Choir with a real vibrato",
                9.9,
                [2.0, 0.24, 2.8],
                ("O", &[]),
                &[(VOWEL, 2.0), (VIB_DEEP, 38.0), (VIB_SPEED, 5.9), (VIB_WAIT, 0.35), (ATTACK, 0.09), (RELEASE, 0.5), (ENS_MIX, 0.6)],
                &[],
                &[],
            ),
            (
                "Bare dividers singing",
                7.9,
                [0.0, 0.12, 0.6],
                ("O", &[]),
                &[(VOWEL, 2.1), (ENS, 0.0), (STAIRS, 1.0), (ATTACK, 0.02), (RELEASE, 0.15)],
                &[],
                &[],
            ),
            (
                "Choir in a small room",
                4.7,
                [0.0, 0.28, 0.8],
                ("O", &[]),
                &[(VOWEL, 1.5), (ENS, 1.0), (ENS_FAST, 0.8), (ENS_SLOW, 0.2), (FAST_HZ, 5.0), (ATTACK, 0.06), (RELEASE, 0.35)],
                &[],
                &[],
            ),
            (
                "Three resonances, one monk",
                4.1,
                [4.0, 0.3, 5.5],
                ("O", &[]),
                &[
                    (VOWEL, 0.4),
                    (R_ON, 1.0),
                    (R1_HZ, 210.0),
                    (R1_Q, 0.75),
                    (R1_V, 14.0),
                    (R2_HZ, 640.0),
                    (R2_Q, 0.8),
                    (R2_V, 15.0),
                    (R3_HZ, 1900.0),
                    (R3_Q, 0.7),
                    (R3_V, 6.0),
                    (R_DRY, 0.05),
                    (ATTACK, 0.35),
                    (RELEASE, 1.6),
                    (ENS_FAST, 0.1),
                ],
                &[],
                &[],
            ),
            (
                "Choir and horns",
                -1.5,
                [2.0, 0.26, 3.0],
                ("OH", &[]),
                &[(VOWEL, 1.2), (V_HORN, 0.55), (BRASS, 0.5), (ATTACK, 0.2), (RELEASE, 0.9)],
                &[],
                &[],
            ),
            (
                "Choir and trumpets at the gate",
                1.9,
                [5.0, 0.4, 6.0],
                ("OT", &[]),
                &[(VOWEL, 2.6), (V_TRUMPET, 0.5), (BRASS, 1.0), (BRIGHT, 0.3), (ATTACK, 0.03), (RELEASE, 0.8)],
                &[],
                &[],
            ),
            (
                "Everybody in the church",
                -0.4,
                [4.0, 0.36, 7.0],
                ("OGVIB", &[]),
                &[(VOWEL, 2.0), (V_ORGAN, 0.5), (V_VIOLA, 0.4), (V_VIOLIN, 0.4), (V_BASS, 0.4), (ATTACK, 0.35), (RELEASE, 2.4)],
                &[],
                &[],
            ),
            (
                "Choir and celli",
                -3.7,
                [2.0, 0.28, 3.2],
                ("OC", &[]),
                &[(VOWEL, 0.9), (V_CELLO, 0.6), (V_CHOIR, 0.85), (ATTACK, 0.25), (RELEASE, 1.4), (BRIGHT, -0.35)],
                &[],
                &[],
            ),
            (
                "Swell from oo to ah",
                11.2,
                [2.0, 0.3, 3.6],
                ("O", &[]),
                &[(VOWEL, 0.1), (KEYING, 1.0), (ATTACK, 2.4), (RELEASE, 1.6), (VIB_DEEP, 8.0)],
                &[],
                &[(8, VOWEL as usize, 0.55)],
            ),
            (
                "Choir pressed open",
                4.3,
                [2.0, 0.28, 3.0],
                ("O", &[]),
                &[(VOWEL, 0.2), (CUT, 1500.0), (RES, 0.25), (ATTACK, 0.12), (RELEASE, 1.0)],
                &[],
                &[(4, VOWEL as usize, 0.6), (3, CUT as usize, 0.4)],
            ),
        ],
    ),
    (
        "Choirs for beats",
        &[
            (
                "Dark choir, half time",
                3.8,
                [2.0, 0.3, 3.8],
                ("OC", &[]),
                &[(VOWEL, 0.8), (V_CELLO, 0.3), (CUT, 1400.0), (RES, 0.2), (ATTACK, 0.05), (RELEASE, 0.8), (DRIFT, 0.6)],
                &[
                    (C::DRIVE, 1.0),
                    (C::DRIVE_KIND, 1.0),
                    (C::DRIVE_AMOUNT, 0.5),
                    (C::DRIVE_MIX, 0.7),
                    (C::EQ, 1.0),
                    (C::EQ_CUT, 60.0),
                    (C::EQ_HIGH, -6.0),
                    (C::EQ_MID, 0.0),
                    (C::EQ_FREQ, 900.0),
                    (C::EQ_LOW, 0.0),
                ],
                &[],
            ),
            (
                "Cold oo with echoes",
                0.7,
                [3.0, 0.24, 2.4],
                ("O", &[]),
                &[(VOWEL, 0.15), (ATTACK, 0.02), (RELEASE, 0.3), (VIB_DEEP, 16.0), (VIB_WAIT, 0.1), (THIN, 200.0)],
                &[
                    (C::DELAY, 1.0),
                    (C::DELAY_KIND, 1.0),
                    (C::DELAY_SYNC, 8.0),
                    (C::DELAY_MIX, 0.3),
                    (C::DELAY_BACK, 0.45),
                    (C::EQ, 1.0),
                    (C::EQ_CUT, 180.0),
                    (C::EQ_HIGH, -5.0),
                    (C::EQ_MID, 0.0),
                    (C::EQ_FREQ, 900.0),
                    (C::EQ_LOW, 0.0),
                ],
                &[],
            ),
            (
                "Short ahs",
                15.3,
                [3.0, 0.2, 1.4],
                ("O", &[]),
                &[
                    (VOWEL, 2.2),
                    (ATTACK, 0.005),
                    (RELEASE, 0.09),
                    (BRIGHT, 0.2),
                    (THIN, 150.0),
                    (KEYING, 1.0),
                    (CUT, 6000.0),
                    (CUT_ENV, 0.5),
                ],
                &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.7), (C::COMP_SPEED, 0.75)],
                &[],
            ),
            (
                "House choir stab",
                6.5,
                [3.0, 0.18, 1.3],
                ("O", &[]),
                &[(VOWEL, 2.8), (ATTACK, 0.003), (RELEASE, 0.16), (BRIGHT, 0.6), (THIN, 280.0), (ENS, 3.0)],
                &[
                    (C::COMP, 1.0),
                    (C::COMP_AMOUNT, 0.6),
                    (C::COMP_SPEED, 0.7),
                    (C::DELAY, 1.0),
                    (C::DELAY_KIND, 2.0),
                    (C::DELAY_SYNC, 8.0),
                    (C::DELAY_MIX, 0.3),
                    (C::DELAY_BACK, 0.4),
                    (C::WIDTH, 1.4),
                ],
                &[],
            ),
            (
                "Pumping voices",
                10.2,
                [2.0, 0.22, 2.4],
                ("O", &[]),
                &[(VOWEL, 1.8), (ATTACK, 0.03), (RELEASE, 0.9)],
                &[
                    (C::TREM, 1.0),
                    (C::TREM_KIND, 1.0),
                    (C::TREM_SYNC, 5.0),
                    (C::TREM_DEPTH, 0.95),
                    (C::CHORUS, 1.0),
                    (C::CHORUS_KIND, 1.0),
                    (C::CHORUS_MIX, 0.3),
                ],
                &[],
            ),
            (
                "Gated choir, sixteen steps",
                10.4,
                [3.0, 0.2, 1.8],
                ("O", &[1.0, 0.0, 0.8, 0.0, 0.0, 1.0, 0.0, 0.8, 1.0, 0.0, 0.0, 0.8, 0.0, 1.0, 0.6, 0.0]),
                &[(VOWEL, 2.4), (PULSE, 1.0), (PULSE_RATE, 4.0), (PULSE_SOFT, 0.1), (ATTACK, 0.02), (RELEASE, 0.5), (BRIGHT, 0.3)],
                &[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.25), (C::DELAY_BACK, 0.35)],
                &[],
            ),
            (
                "Vowels by chance",
                1.4,
                [3.0, 0.2, 1.8],
                ("O", &[]),
                &[(VOWEL, 2.0), (ATTACK, 0.02), (RELEASE, 0.3), (ENS, 1.0)],
                &[
                    (C::LFO1_SYNC, 10.0),
                    (C::LFO1_SHAPE, 5.0),
                    (C::COMP, 1.0),
                    (C::COMP_AMOUNT, 0.4),
                    (C::COMP_SPEED, 0.6),
                    (C::DELAY, 1.0),
                    (C::DELAY_KIND, 2.0),
                    (C::DELAY_SYNC, 8.0),
                    (C::DELAY_MIX, 0.2),
                    (C::DELAY_BACK, 0.35),
                ],
                &[(1, VOWEL as usize, 0.5)],
            ),
            (
                "Yah yah in eighths",
                0.7,
                [0.0, 0.2, 0.9],
                ("O", &[]),
                &[(VOWEL, 2.8), (ATTACK, 0.01), (RELEASE, 0.2), (ENS, 1.0)],
                &[(C::LFO1_SYNC, 7.0), (C::LFO1_SHAPE, 2.0), (C::COMP, 1.0), (C::COMP_AMOUNT, 0.3), (C::COMP_SPEED, 0.6)],
                &[(1, VOWEL as usize, 0.5)],
            ),
            (
                "Lo-fi choir loop",
                17.4,
                [0.0, 0.16, 0.9],
                ("O", &[]),
                &[(VOWEL, 1.3), (ENS, 5.0), (ENS_AGE, 1.0), (DRIFT, 1.0), (CUT, 2600.0), (ATTACK, 0.04), (RELEASE, 0.5)],
                &[
                    (C::DRIVE, 1.0),
                    (C::DRIVE_KIND, 1.0),
                    (C::DRIVE_AMOUNT, 0.65),
                    (C::DRIVE_MIX, 0.9),
                    (C::EQ, 1.0),
                    (C::EQ_CUT, 200.0),
                    (C::EQ_HIGH, -9.0),
                    (C::EQ_MID, 0.0),
                    (C::EQ_FREQ, 900.0),
                    (C::EQ_LOW, 0.0),
                    (C::CHORUS, 1.0),
                    (C::CHORUS_RATE, 0.35),
                    (C::CHORUS_DEPTH, 0.8),
                    (C::CHORUS_MIX, 0.4),
                    (C::WIDTH, 0.3),
                ],
                &[],
            ),
            (
                "Soft bed for a singer",
                4.6,
                [3.0, 0.3, 2.8],
                ("O", &[]),
                &[(VOWEL, 0.7), (CUT, 3600.0), (ATTACK, 0.3), (RELEASE, 1.1), (ENS, 3.0), (THIN, 140.0)],
                &[
                    (C::CHORUS, 1.0),
                    (C::CHORUS_KIND, 3.0),
                    (C::CHORUS_MIX, 0.45),
                    (C::WIDTH, 1.7),
                    (C::EQ, 1.0),
                    (C::EQ_CUT, 150.0),
                    (C::EQ_HIGH, 4.0),
                    (C::EQ_MID, 0.0),
                    (C::EQ_FREQ, 900.0),
                    (C::EQ_LOW, 0.0),
                ],
                &[],
            ),
            (
                "Eight bit choir",
                6.8,
                [0.0, 0.12, 0.5],
                ("O", &[]),
                &[(VOWEL, 2.5), (ENS, 0.0), (STAIRS, 1.0), (ATTACK, 0.004), (RELEASE, 0.08)],
                &[
                    (C::DRIVE, 1.0),
                    (C::DRIVE_KIND, 4.0),
                    (C::DRIVE_AMOUNT, 0.5),
                    (C::DRIVE_MIX, 0.8),
                    (C::DELAY, 1.0),
                    (C::DELAY_KIND, 0.0),
                    (C::DELAY_SYNC, 7.0),
                    (C::DELAY_MIX, 0.2),
                    (C::DELAY_BACK, 0.35),
                ],
                &[],
            ),
            (
                "Choir through a fuzz box",
                11.2,
                [3.0, 0.2, 2.0],
                ("O", &[]),
                &[(VOWEL, 1.6), (CUT, 3200.0), (ATTACK, 0.02), (RELEASE, 0.4), (ENS, 2.0)],
                &[
                    (C::DRIVE, 1.0),
                    (C::DRIVE_KIND, 2.0),
                    (C::DRIVE_AMOUNT, 0.6),
                    (C::DRIVE_MIX, 0.7),
                    (C::EQ, 1.0),
                    (C::EQ_CUT, 110.0),
                    (C::EQ_HIGH, -6.0),
                    (C::EQ_MID, 0.0),
                    (C::EQ_FREQ, 900.0),
                    (C::EQ_LOW, 0.0),
                ],
                &[],
            ),
            (
                "Tape choir backwards",
                16.2,
                [2.0, 0.12, 1.0],
                ("O", &[]),
                &[(VOWEL, 2.2), (KEYING, 1.0), (ATTACK, 1.5), (RELEASE, 0.03), (CUT, 2200.0), (CUT_ENV, 0.6), (RES, 0.2)],
                &[],
                &[],
            ),
            (
                "Choir with a plucked line",
                7.3,
                [3.0, 0.2, 1.8],
                ("O", &[]),
                &[
                    (VOWEL, 1.0),
                    (ATTACK, 0.5),
                    (RELEASE, 1.6),
                    (V_CHOIR, 0.45),
                    (E_SYNTH, 0.0),
                    (S_LEVEL, 0.85),
                    (S_WAVE, 1.0),
                    (S_OCTAVE, 0.0),
                    (S_CUT, 700.0),
                    (S_RES, 0.45),
                    (S_ENV, 0.65),
                    (SA, 0.002),
                    (SD, 0.22),
                    (SS, 0.0),
                    (SR, 0.2),
                    (PLAY, 2.0),
                    (RATE, 4.0),
                    (SPAN, 2.0),
                    (GATE, 0.4),
                ],
                &[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.3), (C::DELAY_BACK, 0.5)],
                &[],
            ),
            (
                "Choir over a deep saw",
                1.5,
                [2.0, 0.18, 2.2],
                ("O", &[]),
                &[
                    (VOWEL, 2.2),
                    (V_CHOIR, 0.55),
                    (ATTACK, 0.1),
                    (RELEASE, 0.6),
                    (E_SYNTH, 0.0),
                    (S_LEVEL, 0.8),
                    (S_WAVE, 3.0),
                    (S_OCTAVE, -2.0),
                    (S_CUT, 380.0),
                    (S_RES, 0.3),
                    (S_ENV, 0.4),
                    (SA, 0.005),
                    (SD, 0.6),
                    (SS, 0.6),
                    (SR, 0.3),
                ],
                &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.4), (C::COMP_SPEED, 0.6)],
                &[],
            ),
        ],
    ),
    (
        "Choirs in motion",
        &[
            (
                "Glass voices",
                2.4,
                [5.0, 0.46, 9.0],
                ("O", &[]),
                &[
                    (VOWEL, 4.0),
                    (V_CHOIR, 0.5),
                    (THIN, 500.0),
                    (ATTACK, 0.9),
                    (RELEASE, 3.5),
                    (S_LEVEL, 0.55),
                    (S_WAVE, 2.0),
                    (S_OCTAVE, 2.0),
                    (S_CUT, 9000.0),
                    (S_RES, 0.0),
                    (S_ENV, 0.0),
                    (SA, 0.6),
                    (SD, 1.0),
                    (SS, 0.8),
                    (SR, 3.0),
                    (S_DETUNE, 5.0),
                ],
                &[],
                &[],
            ),
            (
                "Choir with small bells",
                4.6,
                [2.0, 0.34, 4.5],
                ("O", &[]),
                &[
                    (VOWEL, 1.6),
                    (V_CHOIR, 0.55),
                    (ATTACK, 0.5),
                    (RELEASE, 2.0),
                    (E_SYNTH, 0.0),
                    (S_LEVEL, 0.7),
                    (S_WAVE, 2.0),
                    (S_OCTAVE, 1.0),
                    (S_CUT, 7000.0),
                    (S_RES, 0.0),
                    (S_ENV, 0.3),
                    (SA, 0.001),
                    (SD, 1.1),
                    (SS, 0.0),
                    (SR, 1.3),
                ],
                &[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, 8.0), (C::DELAY_MIX, 0.2), (C::DELAY_BACK, 0.35)],
                &[],
            ),
            (
                "Choir in the ice cave",
                19.2,
                [5.0, 0.55, 14.0],
                ("O", &[]),
                &[(VOWEL, 3.5), (THIN, 650.0), (RES, 0.3), (ATTACK, 1.8), (RELEASE, 6.0), (BRIGHT, 0.2), (ENS, 4.0)],
                &[],
                &[],
            ),
            (
                "Choir under the floor",
                5.2,
                [0.0, 0.2, 1.2],
                ("O", &[]),
                &[(VOWEL, 1.0), (CUT, 420.0), (RES, 0.55), (ATTACK, 0.2), (RELEASE, 1.2), (STAIRS, 0.8)],
                &[],
                &[],
            ),
            (
                "Spinning choir",
                8.1,
                [3.0, 0.22, 2.0],
                ("O", &[]),
                &[
                    (VOWEL, 2.3),
                    (ENS, 1.0),
                    (PHASE, 1.0),
                    (PHASE_KIND, 3.0),
                    (PHASE_SPEED, 5.5),
                    (PHASE_DEPTH, 0.9),
                    (ATTACK, 0.05),
                    (RELEASE, 0.5),
                ],
                &[(C::TREM, 1.0), (C::TREM_KIND, 0.0), (C::TREM_RATE, 5.5), (C::TREM_DEPTH, 0.7)],
                &[],
            ),
            (
                "Sea-sick choir",
                6.6,
                [2.0, 0.3, 4.0],
                ("O", &[]),
                &[
                    (VOWEL, 1.4),
                    (DRIFT, 1.0),
                    (VIB_DEEP, 60.0),
                    (VIB_SPEED, 1.6),
                    (VIB_WAIT, 0.0),
                    (ENS_SLOW, 1.0),
                    (SLOW_HZ, 1.6),
                    (ATTACK, 0.4),
                    (RELEASE, 1.8),
                ],
                &[],
                &[],
            ),
            (
                "Two slow mouths",
                14.5,
                [2.0, 0.36, 5.0],
                ("OV", &[]),
                &[
                    (VOWEL, 2.0),
                    (V_VIOLA, 0.25),
                    (ATTACK, 0.9),
                    (RELEASE, 3.0),
                    (PHASE, 1.0),
                    (PHASE_KIND, 1.0),
                    (PHASE_SPEED, 0.05),
                    (PHASE_DEPTH, 0.9),
                    (PHASE_BACK, 0.6),
                ],
                &[(C::LFO1_RATE, 0.17), (C::LFO2_RATE, 0.07)],
                &[(1, VOWEL as usize, 0.45), (2, CUT as usize, -0.2)],
            ),
            (
                "Ghost ship",
                8.5,
                [5.0, 0.5, 10.0],
                ("OBH", &[]),
                &[
                    (VOWEL, 0.1),
                    (V_BASS, 0.5),
                    (V_HORN, 0.3),
                    (CUT, 1200.0),
                    (RES, 0.35),
                    (ATTACK, 1.4),
                    (RELEASE, 5.0),
                    (DRIFT, 0.9),
                    (VIB_DEEP, 20.0),
                    (VIB_SPEED, 3.2),
                ],
                &[(C::LFO1_RATE, 0.1)],
                &[(1, CUT as usize, 0.15)],
            ),
        ],
    ),
];

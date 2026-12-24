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
    let all = vec![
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
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

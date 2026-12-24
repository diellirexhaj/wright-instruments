use crate::hammer;
use wright_core::harness::{Rig, check};

#[test]
fn hammerwright_passes_the_common_checks() {
    check(&hammer::SPEC);
}

#[test]
fn hammerwright_is_in_tune() {
    for key in [33u8, 45, 57, 69, 81, 93] {
        let s = Rig::new(&hammer::SPEC, 48_000.0).with(hammer::P::STRETCH, 0.0).with(hammer::P::UNISON, 0.0).note(key, 0.7, 1.5, 1.5);
        let f = wright_dsp::hz(key as f32);
        let got = s.cut(0.1, 1.2).pitch_near(f);
        assert!((1200.0 * (got / f).log2()).abs() < 2.0, "{key}: {got} instead of {f}");
    }
}

mod tine {
    use crate::tine::P::*;
    use crate::tine::voice::{MODELS, NAMES};
    use crate::tine::{SPEC, sounds};
    use wright_core::harness::{Rig, check};
    use wright_core::{Event, Preset};

    /// One instrument as it leaves the pickup: nothing worn, no amp, no width.
    fn bare(model: usize) -> Rig {
        Rig::new(&SPEC, 48_000.0)
            .with(MODEL, model as f32)
            .with(WEAR, 0.0)
            .with(STRETCH, 0.0)
            .with(BLEND, 0.0)
            .with(SPREAD, 0.0)
            .with(KNOCK, 0.0)
            .with(LIFT, 0.0)
    }

    #[test]
    fn passes_the_common_checks() {
        check(&SPEC);
        assert!(sounds::all().len() >= 60);
    }

    #[test]
    fn every_instrument_is_in_tune() {
        for (model, name) in NAMES.iter().enumerate() {
            for key in [45u8, 57, 69] {
                let f = wright_dsp::hz(key as f32);
                let got = bare(model).note(key, 0.6, 1.4, 1.4).cut(0.2, 1.2).pitch_near(f);
                let cents = 1200.0 * (got / f).log2();
                assert!(cents.abs() < 5.0, "{name}, key {key}: {cents:.1} cents");
            }
        }
    }

    #[test]
    fn a_hard_blow_barks() {
        let f = wright_dsp::hz(45.0);
        let second = |vel: f32| {
            let s = bare(1).note(45, vel, 1.0, 1.0).cut(0.1, 0.6);
            s.tone(2.0 * f) + s.tone(3.0 * f) - 2.0 * s.tone(f)
        };
        let (soft, hard) = (second(0.3), second(1.0));
        assert!(hard > soft + 12.0, "soft {soft:.1}, hard {hard:.1}");
    }

    #[test]
    fn the_place_of_the_pickup_bends_the_wave() {
        let f = wright_dsp::hz(50.0);
        let run = |gap: f32, height: f32| bare(0).with(GAP, gap).with(HEIGHT, height).note(50, 0.8, 1.0, 1.0).cut(0.1, 0.7);
        // In the middle of the pole the tine passes twice in each swing: an octave higher.
        let middle = run(1.0, -MODELS[0].height / 1.6);
        assert!(middle.tone(2.0 * f) > middle.tone(f) + 12.0, "{} and {}", middle.tone(f), middle.tone(2.0 * f));
        let aside = run(1.0, 0.0);
        assert!(aside.tone(f) > aside.tone(2.0 * f));
        // Close to the magnet there are more overtones than far away.
        let share = |s: &wright_core::harness::Sound| s.tone(3.0 * f) - s.tone(f);
        assert!(share(&run(0.5, 0.0)) > share(&run(2.5, 0.0)) + 15.0);
    }

    #[test]
    fn felts_stop_the_tines_but_not_the_toy() {
        let left = |model: usize, damper: f32| {
            let s = bare(model).with(DAMPER, damper).note(60, 0.8, 0.5, 1.4);
            wright_dsp::to_db(s.cut(1.0, 1.3).rms()) - wright_dsp::to_db(s.cut(0.3, 0.5).rms())
        };
        assert!(left(0, 1.0) < -40.0, "{}", left(0, 1.0));
        assert!(left(0, 10.0) > left(0, 1.0) + 15.0);
        assert!(left(11, 1.0) > -30.0, "{}", left(11, 1.0));
        // The pedal holds the felts up.
        let s = bare(0).play(
            &[
                (0.0, Event::Cc { ch: 0, cc: 64, value: 1.0 }),
                (0.05, Event::On { key: 60, ch: 0, vel: 0.8 }),
                (0.4, Event::Off { key: 60, ch: 0, vel: 0.5 }),
            ],
            1.4,
            None,
        );
        assert!(s.cut(1.0, 1.3).rms() > 0.3 * s.cut(0.2, 0.4).rms());
    }

    #[test]
    fn every_key_has_its_own_setting() {
        let mut table = vec![0f32; 88];
        table[60 - 21] = -18.0;
        let preset = Preset::new("Test", "One quiet key").with(&[(WEAR, 0.0), (BLEND, 0.0)]).array("key volume", table);
        let level = |key: u8| wright_dsp::to_db(Rig::new(&SPEC, 48_000.0).load(&preset).note(key, 0.7, 0.5, 0.5).rms());
        assert!(level(62) - level(60) > 14.0, "{} and {}", level(60), level(62));
    }

    #[test]
    fn the_vibrato_goes_from_side_to_side() {
        let s = bare(0).with(SHAKE, 1.0).with(SHAKE_SPEED, 5.0).with(SHAKE_DEPTH, 1.0).with(SHAKE_SHAPE, 0.0).note(60, 0.8, 1.2, 1.2);
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        // Quarter and three quarters of a turn of 200 ms.
        let at = |t: f32| {
            let a = (t * 48_000.0) as usize;
            (rms(&s.l[a..a + 960]), rms(&s.r[a..a + 960]))
        };
        let (a, b) = (at(0.44), at(0.54));
        assert!((a.0 > 3.0 * a.1 && b.1 > 3.0 * b.0) || (a.1 > 3.0 * a.0 && b.0 > 3.0 * b.1), "{a:?} {b:?}");
    }

    /// Prints the table of `even.rs`: run with `--ignored --nocapture` after clearing it.
    #[test]
    #[ignore]
    fn print_the_evenness() {
        for model in 0..NAMES.len() {
            let row: Vec<String> = (24..=108u8)
                .step_by(6)
                .map(|key| {
                    let level = |vel: f32| {
                        wright_dsp::to_db(bare(model).common(wright_core::common::C::VOLUME, -24.0).note(key, vel, 0.5, 0.5).rms()) + 24.0
                    };
                    // The ends of the keyboard may be a little quieter.
                    let want = -21.0 - 0.04 * (key as f32 - 60.0).max(0.0) - 0.05 * (48.0 - key as f32).max(0.0);
                    format!("{:.0}", (want - 0.5 * (level(0.6) + 4.0) - 0.5 * (level(1.0) - 6.0)).clamp(-30.0, 40.0))
                })
                .collect();
            println!("    [{}],", row.join(", "));
        }
    }

    /// Prints what the parts cost: the best of several runs, as other programs may be busy.
    #[test]
    #[ignore]
    fn print_the_load() {
        let on = [36, 43, 48, 52, 55, 60, 64, 67].map(|key| (0.0, Event::On { key, ch: 0, vel: 0.8 }));
        let cost = |what: &str, set: &[(crate::tine::P, f32)]| {
            let best = (0..5)
                .map(|_| {
                    let mut rig = set.iter().fold(Rig::new(&SPEC, 48_000.0), |r, (p, v)| r.with(*p, *v));
                    rig.play(&on, 0.3, None);
                    let t = std::time::Instant::now();
                    rig.play(&[], 0.5, None);
                    t.elapsed().as_secs_f32() / 0.5
                })
                .fold(9.0, f32::min);
            println!("{what:<20} {:.2} %", best * 100.0);
        };
        cost("Tines, no amp", &[(BLEND, 0.0)]);
        cost("Tines, amp", &[]);
        cost("Strings, amp", &[(MODEL, 7.0)]);
        cost("Grand, amp", &[(MODEL, 9.0)]);
        cost("Two instruments", &[(LAYER, 10.0)]);
        cost("All pedals", &[(WAH, 1.0), (DIRT, 1.0), (PHASE, 1.0), (WAVE, 1.0), (SHAKE, 1.0)]);
        cost("Turning speaker", &[(TURN, 2.0)]);
    }
}

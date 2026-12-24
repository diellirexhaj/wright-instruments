use crate::{beat, mallet, palm, sub};
use wright_core::Spec;
use wright_core::harness::Rig;

/// Not a promise but a tool: how loud every sound is before the last limiter, as it is played by
/// hand (the phrase of `bench levels`) and, where there is one, in its own groove.
/// `cargo test … levels -- --ignored --nocapture`
#[test]
#[ignore]
fn levels() {
    let db = |x: f32| 20.0 * x.max(1e-9).log10();
    let specs: [(&'static Spec, usize, bool); 4] = [
        (&palm::SPEC, palm::P::LEVEL as usize, true),
        (&beat::SPEC, beat::P::KIT_LEVEL as usize, true),
        (&sub::SPEC, sub::P::LEVEL as usize, false),
        (&mallet::SPEC, mallet::P::LEVEL as usize, false),
    ];
    // Every stroke of the hand percussion alone: its peak, and its strongest twentieth of a second.
    for (k, kind) in palm::hands::KINDS.iter().enumerate() {
        for s in 0..palm::hands::STROKES {
            let mut r = Rig::new(&palm::SPEC, 48_000.0)
                .with(palm::P::RUNS, 0.0)
                .with(palm::P::HANDS, 0.0)
                .with(palm::P::PRESS, 0.0)
                .with(palm::P::HEAT, 0.0)
                .with(palm::P::LEVEL, -18.0)
                .with(palm::place(0, palm::K::KIND), k as f32)
                .with(palm::place(0, palm::K::SIDE), 0.0);
            let x = r.note(palm::key_of(0, s), 0.8, 0.1, 1.0);
            let most = (0..40).map(|w| x.cut(w as f32 * 0.02, w as f32 * 0.02 + 0.05).rms()).fold(0f32, f32::max);
            println!("STROKE|{}|{}|{:.1}|{:.1}", kind.name, kind.strokes[s].name, db(x.peak()) + 18.0, db(most) + 18.0);
        }
    }
    let keys = [48u8, 55, 60, 64, 67];
    for (spec, level, groove) in specs {
        for p in (spec.presets)() {
            let set = p.values.iter().rev().find(|x| x.0 == level).map_or(0.0, |x| x.1);
            let rig = || Rig::new(spec, 48_000.0).load(&p).with(level, set - 18.0);
            let mut events = Vec::new();
            for (k, key) in keys.iter().enumerate() {
                events.push((0.02 + k as f32 * 0.12, wright_core::Event::On { key: *key, ch: 0, vel: 0.35 + 0.15 * k as f32 }));
                events.push((1.0, wright_core::Event::Off { key: *key, ch: 0, vel: 0.5 }));
            }
            let s = rig().play(&events, 2.0, None);
            let (a, b) = (db(s.cut(0.0, 1.2).rms()) + 18.0, db(s.peak()) + 18.0);
            let (mut c, mut d) = (a, b);
            if groove {
                let mut r = rig();
                r.run.ctx.playing = true;
                r.run.ctx.beat = 0.0;
                let s = r.play(&[], 6.0, None);
                (c, d) = (db(s.rms()) + 18.0, db(s.peak()) + 18.0);
            }
            println!("LEVEL|{}|{}|{set:.1}|{a:.1}|{b:.1}|{c:.1}|{d:.1}", spec.id, p.name);
        }
    }
}

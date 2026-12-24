use super::*;
use crate::audio::{Devices, Input, Output};
use crate::examples::{BEEP, CUT, HALF};
use crate::midi;
use crate::stage::Stage;

/// A desk without devices, and the sound that it would make.
pub fn quiet(view: Sound) -> (Desk, Stage) {
    let back = Backstage::new();
    let audio = Audio::pretend(view, back.board.clone());
    let stage = back.stage(48_000.0);
    (Desk::with(back, audio, Midi::pretend(midi::View::default()), Prefs::default()), stage)
}

fn devices(microphone: bool, headphones: bool) -> Sound {
    let input = Input { name: "In".into(), channels: 2, microphone };
    let output = Output { name: "Out".into(), headphones };
    Sound { devices: Devices { inputs: vec![input], outputs: vec![output] }, output: "Out".into(), running: true, ..Sound::default() }
}

fn names(desk: &Desk) -> Vec<&'static str> {
    desk.plugins().map(|p| p.spec.name).collect()
}

fn play(desk: &Desk, stage: &mut Stage, blocks: usize) -> f32 {
    desk.back.wait();
    let mut top = 0f32;
    for _ in 0..blocks {
        let (mut l, mut r) = ([0.0; 256], [0.0; 256]);
        stage.process(None, &mut l, &mut r);
        top = l.iter().fold(top, |a, x| a.max(x.abs()));
    }
    top
}

#[test]
fn a_chain_is_put_together_and_taken_apart() {
    let (mut desk, mut stage) = quiet(Sound::default());
    desk.choose(&BEEP);
    assert_eq!(desk.page, Page::Source);
    desk.choose(&HALF);
    desk.choose(&CUT);
    assert_eq!((names(&desk), desk.page), (vec!["Beep", "Half", "Cut"], Page::Effect(1)));
    play(&desk, &mut stage, 10);
    desk.back.keys.play(Event::On { key: 69, ch: 0, vel: 1.0 });
    assert!((play(&desk, &mut stage, 60) - 0.08).abs() < 0.001);

    // The page stays with its plugin.
    desk.move_effect(1, 0);
    assert_eq!((names(&desk), desk.page), (vec!["Beep", "Cut", "Half"], Page::Effect(0)));
    play(&desk, &mut stage, 20);
    assert!((play(&desk, &mut stage, 20) - 0.04).abs() < 0.001);

    // What is taken out can come back, with everything that was set.
    let half = desk.effects[1].plugin.clone();
    half.switch(false);
    desk.remove(1);
    assert_eq!((names(&desk), desk.page), (vec!["Beep", "Cut"], Page::Effect(0)));
    desk.take_back();
    assert_eq!((names(&desk), desk.page), (vec!["Beep", "Cut", "Half"], Page::Effect(1)));
    assert!(!desk.effects[1].plugin.is_on());
    desk.take_back();
    assert_eq!(names(&desk).len(), 3, "only once");

    // Another source replaces the old one, which can come back, too.
    desk.play_live();
    assert_eq!(names(&desk), ["Cut", "Half"]);
    desk.take_back();
    assert_eq!(names(&desk), ["Beep", "Cut", "Half"]);
    desk.remove(1);
    desk.remove(0);
    assert_eq!((names(&desk), desk.page), (vec!["Beep"], Page::Source));
    desk.remove(5);
}

#[test]
fn the_chain_has_an_end() {
    let (mut desk, _stage) = quiet(Sound::default());
    for _ in 0..MOST + 3 {
        desk.choose(&HALF);
    }
    assert_eq!(desk.effects.len(), MOST);
    assert!(desk.toast.is_some());
}

#[test]
fn a_set_brings_everything_back() {
    let (mut desk, _stage) = quiet(Sound::default());
    let Some(first) = crate::catalog::all().next() else {
        return;
    };
    desk.add(first);
    desk.add(first);
    desk.set_tempo(87.5);
    desk.board.bar.store(3, Relaxed);
    desk.side = true;
    let p = desk.effects[1].plugin.clone();
    p.set(0, 0.123);
    p.shared.set_name("Mine");
    p.switch(false);
    let set = desk.as_set("One");
    let (mut other, _stage) = quiet(Sound::default());
    other.use_set(&Set::read(&set.write()).unwrap());
    assert_eq!(other.as_set("One"), set);
    assert_eq!(other.effects[1].plugin.shared.name(), "Mine");
    assert!(!other.effects[1].plugin.is_on() && other.effects[0].plugin.is_on());
    assert_eq!(other.page, Page::Effect(1));
}

#[test]
fn a_microphone_never_opens_by_itself() {
    for (microphone, headphones) in [(true, false), (true, true), (false, false)] {
        let (mut desk, _stage) = quiet(devices(microphone, headphones));
        desk.prefs.sound.input = Some("In".into());
        desk.use_set(&Set { source: Origin::Live, ..Set::default() });
        desk.tend();
        assert_eq!(desk.listens, !microphone, "an interface may");
        // Now the player asks for it. With loudspeakers it stays silent until they say more.
        desk.play_live();
        assert!(desk.listens);
        assert_eq!(desk.board.live_open.load(Relaxed), !microphone || headphones);
        desk.choose(&BEEP);
        assert!(!desk.listens, "nobody needs it any more");
    }
}

#[test]
fn tapping_sets_the_tempo() {
    let (mut desk, _stage) = quiet(Sound::default());
    let now = Instant::now();
    desk.taps = (0..4).map(|k| now - Duration::from_millis(500 * (4 - k))).collect();
    desk.tap();
    assert!((desk.board.tempo.get() - 120.0).abs() <= 1.0, "{}", desk.board.tempo.get());
    desk.set_tempo(9000.0);
    assert_eq!(desk.board.tempo.get(), 400.0);
}

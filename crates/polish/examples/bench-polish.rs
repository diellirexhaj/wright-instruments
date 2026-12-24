//! `cargo run --profile quick -p wright-polish --features pictures --example bench-polish -- look <id> play look.png`
//!
//! With `live <id> <speech|drums|music> <file.png> <sound> [parameter:value | name=number]…` the
//! picture shows a plugin in the middle of a sound that has something for it to do.

use wright_core::harness::{Loose, Rig, Sound, bench, music, noise, save_picture};
use wright_core::offscreen::Offscreen;
use wright_core::ui::{Window, fonts};
use wright_dsp::svf::{Svf, Tune};

const RATE: f32 = 48_000.0;

/// Words with sharp s sounds, a breath and a pop, or a beat.
fn made(kind: &str, seconds: f32) -> Sound {
    let mut s = noise(RATE, 0.5, seconds);
    let (mut high, mut mid) = (Svf::default(), Svf::default());
    let (ht, mt) = (Tune::q(5200.0, 0.8, RATE), Tune::q(1700.0, 1.0, RATE));
    for i in 0..s.l.len() {
        let t = i as f32 / RATE;
        let white = s.l[i];
        let (hiss, air) = (high.tick(white, &ht).high, mid.tick(white, &mt).band);
        let sin = |f: f32| (std::f32::consts::TAU * f * t).sin();
        let part = |from: f32, to: f32, u: f32| if u > from && u < to { ((u - from) / 0.02).min((to - u) / 0.03).min(1.0) } else { 0.0 };
        let y = if kind == "speech" {
            let u = t % 1.3;
            let f = 130.0 + 14.0 * (t * 2.1).sin();
            let voice: f32 = (1..18).map(|h| sin(f * h as f32) / (1.0 + ((f * h as f32 - 550.0) / 380.0).powi(2))).sum();
            0.22 * voice * (part(0.05, 0.33, u) + part(0.47, 0.72, u) + 0.8 * part(1.02, 1.24, u))
                + 0.30 * hiss * part(0.32, 0.46, u)
                + 0.020 * air * part(0.74, 0.98, u)
                + 0.5 * sin(52.0) * part(1.0, 1.05, u)
        } else {
            let u = t % 0.5;
            let step = (t / 0.5) as usize % 4;
            let hat = 0.09 * hiss * (-(t % 0.125) / 0.02).exp();
            let kick = 0.75 * (std::f32::consts::TAU * (52.0 * u - 1.4 * (-u / 0.018).exp())).sin() * (-u / 0.13).exp();
            let snare = (0.30 * sin(188.0) + 0.45 * air + 0.15 * hiss) * (-u / 0.09).exp();
            hat + if step % 2 == 0 { kick } else { snare }
        };
        s.r[i] = if kind == "speech" { y } else { y * 0.9 + 0.1 * s.r[i] * y.abs() };
        s.l[i] = y;
    }
    s
}

fn live(args: &[String]) {
    let spec = *wright_polish::ALL.iter().find(|s| s.id == args[0]).expect("a plugin");
    let seconds = 3.0;
    // The second half of the music is silent.
    let input = if args[1] == "music" { music(RATE, 2.0 * seconds) } else { made(&args[1], seconds) };
    let preset = (spec.presets)().into_iter().find(|p| p.name == args[3]).expect("a sound");
    let mut rig = Rig::new(spec, RATE).load(&preset);
    if spec.side && args.iter().any(|a| a == "side") {
        rig.side = Some(made("speech", seconds));
    }
    let defs = rig.run.defs.clone();
    let mut link = Loose::new(&defs);
    let mut window = Window::new(spec, rig.shared.clone(), defs.clone());
    window.load(&mut link, &preset);
    for a in &args[4..] {
        if let Some((id, v)) = a.split_once(':') {
            let i = defs.iter().position(|d| d.id == id).unwrap_or_else(|| panic!("there is no {id:?}"));
            let v: f32 = v.parse().expect("a number");
            link.0[i] = defs[i].norm(v, defs.len());
            rig.run.set_plain(i, v);
        } else if let Some((name, v)) = a.split_once('=') {
            window.number(Box::leak(name.to_owned().into_boxed_str()), v.parse().expect("a number"));
        }
    }
    rig.run.jump();
    rig.play(&[], seconds, Some(&input));
    let peaks: Vec<f32> = rig.shared.peaks.iter().map(|p| p.get()).collect();
    let mut off = Offscreen::new(Window::size(spec), 1.0);
    off.ctx.set_fonts(fonts());
    let mut last = None;
    for _ in 0..4 {
        rig.shared.peaks.iter().zip(&peaks).for_each(|(a, b)| a.set(*b));
        last = Some(off.frame(0.05, Vec::new(), |ui| window.show(ui, &mut link)));
    }
    save_picture(&off.draw(last.expect("there was a frame")), &args[2]);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "live") { live(&args[1..]) } else { bench(wright_polish::ALL) }
}

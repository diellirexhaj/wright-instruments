//! The presets of the limiter.

use super::P;
use wright_core::Preset;

pub fn all() -> Vec<Preset> {
    use P::*;
    // Style, gain, ceiling, look ahead, attack and release in milliseconds.
    let one = |bank: &str, name: &str, c: [f32; 6], more: &[(P, f32)]| {
        Preset::new(bank, name)
            .with(&[(STYLE, c[0]), (GAIN, c[1]), (CEILING, c[2]), (LOOK, c[3] / 1000.0), (ATTACK, c[4] / 1000.0), (RELEASE, c[5] / 1000.0)])
            .with(more)
    };
    let clip = |at: f32, soft: f32| [(CLIP, 1.0), (CLIP_AT, at), (CLIP_SOFT, soft)];
    let first = vec![
        one("Start here", "Safe ceiling", [0.0, 0.0, -1.0, 1.5, 60.0, 250.0], &[]),
        one("Start here", "A little louder", [0.0, 3.0, -1.0, 1.5, 60.0, 250.0], &[]),
        one("Start here", "Louder, still open", [2.0, 5.0, -1.0, 2.0, 40.0, 200.0], &[]),
        one("Start here", "Loud and sharp", [1.0, 6.0, -1.0, 1.0, 30.0, 150.0], &clip(3.0, 0.3)),
        // ---- masters ----
        one("Masters", "Streaming", [0.0, 4.0, -1.0, 2.0, 60.0, 300.0], &[]),
        one("Masters", "Pop, bright and close", [3.0, 5.5, -1.0, 1.5, 40.0, 180.0], &clip(4.0, 0.4)),
        one("Masters", "Rock with drums in front", [1.0, 5.0, -1.0, 1.0, 30.0, 160.0], &clip(3.0, 0.5)),
        one("Masters", "Hip-hop, heavy low end", [2.0, 5.0, -1.0, 3.0, 80.0, 300.0], &clip(3.0, 0.5)),
        one("Masters", "Metal wall", [4.0, 6.5, -1.0, 0.8, 20.0, 100.0], &clip(2.0, 0.3)),
        one("Masters", "Club", [4.0, 6.0, -0.3, 1.0, 20.0, 120.0], &clip(2.5, 0.3)),
        one("Masters", "Acoustic, hardly there", [6.0, 2.0, -1.0, 4.0, 120.0, 600.0], &[(LINK_FAST, 1.0)]),
        one("Masters", "Orchestra", [7.0, 1.5, -1.0, 5.0, 200.0, 1000.0], &[(LINK_FAST, 1.0)]),
        one("Masters", "Jazz, small room", [6.0, 2.5, -1.0, 4.0, 150.0, 700.0], &[(LINK_FAST, 1.0)]),
        one("Masters", "Disc, 16 bits", [0.0, 4.0, -0.3, 1.5, 60.0, 250.0], &[(BITS, 4.0), (SHAPE, 2.0)]),
        // ---- speech and pictures ----
        one("Speech and film", "Podcast", [6.0, 5.0, -1.5, 3.0, 80.0, 400.0], &[(LINK_FAST, 1.0)]),
        one("Speech and film", "Broadcast Europe", [7.0, 0.0, -1.0, 5.0, 150.0, 800.0], &[(LINK_FAST, 1.0)]),
        one("Speech and film", "Broadcast America", [7.0, 0.0, -2.0, 5.0, 150.0, 800.0], &[(LINK_FAST, 1.0)]),
        one("Speech and film", "Trailer", [3.0, 6.0, -1.0, 2.0, 40.0, 250.0], &clip(4.0, 0.5)),
        // ---- groups ----
        one("Groups", "Drums, peaks only", [1.0, 4.0, -0.5, 0.5, 100.0, 80.0], &[]),
        one("Groups", "Drums, clipped", [1.0, 5.0, -0.5, 0.5, 60.0, 80.0], &clip(1.0, 0.4)),
        one("Groups", "Bass, steady", [6.0, 4.0, -1.0, 5.0, 30.0, 250.0], &[]),
        one("Groups", "Voice, nothing jumps out", [0.0, 4.0, -1.0, 2.0, 40.0, 200.0], &[]),
        one("Groups", "Synths, dense", [5.0, 5.0, -1.0, 1.0, 20.0, 80.0], &[]),
        // ---- more than limiting ----
        one("Special", "Only the clipper", [0.0, 5.0, -1.0, 0.1, 60.0, 100.0], &clip(0.0, 0.15)),
        one("Special", "Warm clipper", [0.0, 5.0, -1.0, 0.5, 60.0, 150.0], &clip(0.0, 1.0)),
        one("Special", "Squashed on purpose", [5.0, 9.0, -3.0, 0.1, 1.0, 20.0], &[]),
        one("Special", "Breathing", [6.0, 7.0, -3.0, 5.0, 5.0, 500.0], &[]),
        one("Special", "Eight bits", [0.0, 3.0, -1.0, 1.5, 60.0, 250.0], &[(BITS, 6.0)]),
        one("Special", "Twelve bits, quiet hiss", [0.0, 3.0, -1.0, 1.5, 60.0, 250.0], &[(BITS, 5.0), (SHAPE, 3.0)]),
    ];
    [first, finished(), styles(), tracks()].concat()
}

/// Style, gain, ceiling, look ahead, attack and release in milliseconds.
fn one(bank: &str, name: &str, c: [f32; 6], more: &[(P, f32)]) -> Preset {
    use P::*;
    Preset::new(bank, name)
        .with(&[(STYLE, c[0]), (GAIN, c[1]), (CEILING, c[2]), (LOOK, c[3] / 1000.0), (ATTACK, c[4] / 1000.0), (RELEASE, c[5] / 1000.0)])
        .with(more)
}

fn clipped(at: f32, soft: f32) -> Vec<(P, f32)> {
    vec![(P::CLIP, 1.0), (P::CLIP_AT, at), (P::CLIP_SOFT, soft)]
}

const CLEAR: f32 = 0.0;
const PUNCH: f32 = 1.0;
const OPEN: f32 = 2.0;
const EVEN: f32 = 3.0;
const LOUD: f32 = 4.0;
const DENSE: f32 = 5.0;
const GLUE: f32 = 6.0;
const SAFE: f32 = 7.0;

/// The gain fits a mix of -18 LUFS. A quieter one needs as much more as it is quieter.
fn finished() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: [f32; 6], more: &[(P, f32)]| one("From -18 LUFS to a goal", name, c, more);
    vec![
        s("Streaming, -14 LUFS, with punch", [PUNCH, 4.0, -1.0, 1.0, 30.0, 120.0], &clipped(5.0, 0.4)),
        s("Streaming, -11 LUFS, loud", [LOUD, 7.5, -1.0, 1.0, 25.0, 130.0], &clipped(3.0, 0.4)),
        s("Club, -8 LUFS", [DENSE, 10.6, -0.3, 0.8, 12.0, 70.0], &clipped(1.5, 0.35)),
        s("Disc, -9 LUFS, 16 bits", [LOUD, 9.5, -0.3, 1.0, 15.0, 90.0], &[&clipped(2.0, 0.4)[..], &[(BITS, 4.0), (SHAPE, 2.0)]].concat()),
        s("Quiet master, -16 LUFS", [SAFE, 2.0, -1.0, 5.0, 150.0, 700.0], &[]),
        s("Voice alone, -16 LUFS", [GLUE, 2.5, -1.5, 4.0, 60.0, 350.0], &[]),
        s("Phone speakers, as loud as it gets", [DENSE, 13.0, -1.0, 0.5, 6.0, 40.0], &clipped(0.5, 0.6)),
    ]
}

fn styles() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: [f32; 6], more: &[(P, f32)]| one("Finished in a style", name, c, more);
    vec![
        s("Trap, 808 stays whole", [OPEN, 8.0, -0.5, 5.0, 120.0, 400.0], &clipped(4.0, 0.7)),
        s("Drill, hard and dark", [LOUD, 9.0, -0.5, 1.5, 30.0, 160.0], &clipped(1.0, 0.2)),
        s("House, breathes with the kick", [GLUE, 10.2, -0.5, 2.0, 15.0, 220.0], &clipped(3.0, 0.4)),
        s("Drum and bass, fast hands", [LOUD, 10.0, -0.3, 0.5, 8.0, 45.0], &clipped(1.5, 0.25)),
        s("Garage, dry and bouncy", [PUNCH, 8.0, -0.5, 0.7, 40.0, 75.0], &clipped(2.5, 0.2)),
        s("R&B, soft shoulders", [OPEN, 6.0, -1.0, 4.0, 100.0, 450.0], &clipped(5.0, 1.0)),
        s("Afrobeats, warm drums", [EVEN, 7.0, -0.8, 2.0, 50.0, 200.0], &clipped(3.0, 0.8)),
        s("Lo-fi, twelve bits", [GLUE, 5.0, -1.5, 3.0, 20.0, 300.0], &[&clipped(0.0, 1.0)[..], &[(BITS, 5.0), (SHAPE, 1.0)]].concat()),
        s("Film, nothing jumps", [SAFE, 4.0, -2.0, 5.0, 250.0, 1500.0], &[(LINK_FAST, 1.0)]),
    ]
}

/// For single tracks and groups that peak at about -6 dB.
fn tracks() -> Vec<Preset> {
    use P::*;
    let s = |name: &str, c: [f32; 6], more: &[(P, f32)]| one("Tracks", name, c, more);
    vec![
        s("808, even and loud", [GLUE, 9.0, -1.0, 5.0, 40.0, 500.0], &[]),
        s("808, driven into the clipper", [CLEAR, 10.0, -1.0, 1.0, 80.0, 200.0], &clipped(0.0, 0.7)),
        s("Reese bass, one thick line", [DENSE, 8.0, -1.0, 4.0, 15.0, 150.0], &[]),
        s("Pluck bass, tips held", [CLEAR, 7.0, -1.0, 2.0, 200.0, 60.0], &[]),
        s("Kick, tip clipped", [PUNCH, 8.0, -0.5, 0.2, 100.0, 50.0], &clipped(0.0, 0.1)),
        s("Snare, tip clipped", [LOUD, 9.0, -0.5, 0.3, 100.0, 60.0], &clipped(0.0, 0.3)),
        s("Clap and percussion, tight", [PUNCH, 9.0, -1.0, 1.0, 20.0, 40.0], &[]),
        s("Hi-hats, no spikes", [EVEN, 10.0, -3.0, 0.5, 30.0, 30.0], &[]),
        s("Breakbeat, squeezed", [DENSE, 9.0, -1.0, 0.3, 4.0, 60.0], &clipped(1.0, 0.5)),
        s("Drum bus, louder and whole", [OPEN, 7.0, -0.8, 1.5, 60.0, 110.0], &clipped(2.0, 0.3)),
        s("Piano, peaks only", [CLEAR, 6.0, -1.0, 5.0, 300.0, 300.0], &[]),
        s("Guitars, dense wall", [DENSE, 8.0, -1.5, 1.5, 10.0, 90.0], &clipped(3.0, 1.0)),
        s("Strings and choir, calm", [SAFE, 7.0, -2.0, 5.0, 100.0, 1200.0], &[]),
        s("Brass, loud stabs", [EVEN, 7.0, -1.0, 1.5, 25.0, 120.0], &[]),
        s("Saxophone, no jumps", [GLUE, 8.0, -1.5, 3.0, 25.0, 260.0], &[]),
        s("Lead synth in front", [LOUD, 9.0, -1.0, 1.0, 20.0, 70.0], &[]),
        s("Rap, always near", [DENSE, 9.0, -1.5, 2.0, 8.0, 100.0], &[]),
        s("Sung voice, invisible hand", [CLEAR, 7.0, -1.5, 4.0, 60.0, 400.0], &[]),
        s("Ad-libs, flattened", [DENSE, 14.0, -3.0, 0.3, 2.0, 35.0], &clipped(1.0, 0.5)),
        s("Vocal bus, one layer", [GLUE, 7.0, -1.5, 3.0, 40.0, 180.0], &[(LINK_FAST, 1.0)]),
        s("Bows to the second input", [EVEN, 0.0, -14.0, 2.0, 5.0, 160.0], &[(KEY, 1.0)]),
    ]
}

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
    vec![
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
    ]
}

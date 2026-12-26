//! `cargo run --profile quick -p wright-voices --features pictures --example bench-voices -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_voices::ALL);
}

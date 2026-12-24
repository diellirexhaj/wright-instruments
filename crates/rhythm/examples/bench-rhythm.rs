//! `cargo run --profile quick -p wright-rhythm --features pictures --example bench-rhythm -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_rhythm::ALL);
}

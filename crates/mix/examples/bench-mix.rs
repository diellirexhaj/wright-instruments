//! `cargo run --profile quick -p wright-mix --features pictures --example bench-mix -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_mix::ALL);
}

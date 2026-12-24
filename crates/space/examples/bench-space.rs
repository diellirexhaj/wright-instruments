//! `cargo run --profile quick -p wright-space --features pictures --example bench-space -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_space::ALL);
}

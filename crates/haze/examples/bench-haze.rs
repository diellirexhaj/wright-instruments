//! `cargo run --profile quick -p wright-haze --features pictures --example bench-haze -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_haze::ALL);
}

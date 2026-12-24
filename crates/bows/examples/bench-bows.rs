//! `cargo run --profile quick -p wright-bows --features pictures --example bench-bows -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_bows::ALL);
}

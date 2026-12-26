//! `cargo run --profile quick -p wright-moves --features pictures --example bench-moves -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_moves::ALL);
}

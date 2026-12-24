//! `cargo run --profile quick -p wright-drums --features pictures --example bench-drums -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_drums::ALL);
}

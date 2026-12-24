//! `cargo run --profile quick -p wright-plucked --features pictures --example bench-plucked -- look <id> play look.png`
fn main() {
    wright_core::harness::bench(wright_plucked::ALL);
}

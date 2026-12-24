//! `cargo run --profile quick -p wright-keys --features pictures --example bench-keys -- look hammerwright play look.png`
fn main() {
    wright_core::harness::bench(wright_keys::ALL);
}

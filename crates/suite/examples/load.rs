//! How much of one processor core the heaviest sound of each plugin needs, with eight held keys or music:
//! `cargo run --profile quick -p wright-suite --example load [id]`. Nothing else should run.

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    for (id, spec) in wright_suite::ALL.iter().filter(|(id, _)| wanted.is_empty() || wanted.iter().any(|w| w == id)) {
        let (load, sound) = wright_core::harness::load(spec);
        println!("{:>6.2} % {id:<16} {sound}", 100.0 * load);
    }
}

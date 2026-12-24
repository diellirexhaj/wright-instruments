//! Prints the list of all plugins for the README:
//! `cargo run --profile quick -p wright-suite --example table`

fn main() {
    let (mut sounds, mut count) = (0, 0);
    println!("| Plugin | What it is | Sounds | Controls |\n| --- | --- | --- | --- |");
    for (id, spec) in wright_suite::ALL {
        let presets = (spec.presets)().len();
        println!("| [{}](docs/checklists/{id}.md) | {} | {presets} | {} |", spec.name, spec.tagline, spec.defs.len());
        sounds += presets;
        count += 1;
    }
    println!("\n{count} plugins, {sounds} sounds");
}

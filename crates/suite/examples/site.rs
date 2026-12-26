//! Writes everything the website says about the plugins, so that it is never out of date:
//! `cargo run --profile quick -p wright-suite --example site > site/plugins.json`

use std::collections::BTreeMap;
use wright_core::{Family, Kind};

fn text(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

fn hex(c: wright_core::face::Color32) -> String {
    format!("\"#{:02x}{:02x}{:02x}\"", c.r(), c.g(), c.b())
}

fn list(all: impl Iterator<Item = String>) -> String {
    format!("[{}]", all.collect::<Vec<_>>().join(","))
}

/// The groups of the app's gallery.
fn group(id: &str) -> &'static str {
    let all = [
        ("keys", wright_keys::ALL),
        ("synths", wright_synths::ALL),
        ("plucked", wright_plucked::ALL),
        ("bows", wright_bows::ALL),
        ("drums", wright_drums::ALL),
        ("rhythm", wright_rhythm::ALL),
        ("moves", wright_moves::ALL),
        ("voices", wright_voices::ALL),
        ("haze", wright_haze::ALL),
        ("mix", wright_mix::ALL),
        ("polish", wright_polish::ALL),
        ("voice", wright_voice::ALL),
        ("space", wright_space::ALL),
    ];
    all.iter().find(|(_, specs)| specs.iter().any(|s| s.id == id)).map_or("", |g| g.0)
}

fn main() {
    let all = wright_suite::ALL.iter().map(|(id, spec)| {
        let (mut banks, mut order) = (BTreeMap::<String, Vec<String>>::new(), Vec::new());
        for p in (spec.presets)() {
            if !banks.contains_key(&p.bank) {
                order.push(p.bank.clone());
            }
            banks.entry(p.bank).or_default().push(p.name);
        }
        let sounds = list(order.iter().map(|b| format!("{{\"bank\":{},\"names\":{}}}", text(b), list(banks[b].iter().map(|n| text(n))))));
        let mut pages: Vec<(&str, Vec<String>)> = Vec::new();
        for d in spec.defs {
            let choices = if let Kind::Pick { names, .. } = d.kind { list(names.iter().map(|n| text(n))) } else { "[]".into() };
            let one = format!("{{\"name\":{},\"choices\":{choices}}}", text(d.name));
            match pages.iter_mut().find(|p| p.0 == d.page) {
                Some(p) => p.1.push(one),
                None => pages.push((d.page, vec![one])),
            }
        }
        let controls = list(pages.iter().map(|(page, all)| format!("{{\"page\":{},\"all\":[{}]}}", text(page), all.join(","))));
        let t = &spec.theme;
        format!(
            "{{\"id\":{},\"name\":{},\"tagline\":{},\"instrument\":{},\"group\":{},\"colors\":{{\"back\":{},\"panel\":{},\"ink\":{},\"dim\":{},\"accent\":{},\"line\":{}}},\"sounds\":{sounds},\"controls\":{controls}}}",
            text(id),
            text(spec.name),
            text(spec.tagline),
            spec.family == Family::Instrument,
            text(group(id)),
            hex(t.back),
            hex(t.panel),
            hex(t.ink),
            hex(t.dim),
            hex(t.accent),
            hex(t.line)
        )
    });
    println!("{}", list(all));
}

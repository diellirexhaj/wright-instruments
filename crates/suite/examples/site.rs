//! Writes everything the website says about the plugins, so that it is never out of date:
//! `cargo run --profile quick -p wright-suite --example site > site/plugins.json`

use std::collections::BTreeMap;
use wright_core::{Family, Kind};

fn text(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

fn list(all: impl Iterator<Item = String>) -> String {
    format!("[{}]", all.collect::<Vec<_>>().join(","))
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
        format!(
            "{{\"id\":{},\"name\":{},\"tagline\":{},\"instrument\":{},\"sounds\":{sounds},\"controls\":{controls}}}",
            text(id),
            text(spec.name),
            text(spec.tagline),
            spec.family == Family::Instrument
        )
    });
    println!("{}", list(all));
}

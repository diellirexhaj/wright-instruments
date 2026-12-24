//! Sounds with a name, built in and saved by the player.

use crate::def::Def;
use crate::shared::{read_array, write_array};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs, io};

#[derive(Clone, Debug, Default)]
pub struct Preset {
    pub bank: String,
    pub name: String,
    /// Everything that is not listed has its default.
    pub values: Vec<(usize, f32)>,
    pub arrays: BTreeMap<String, Vec<f32>>,
    /// Saved by the player.
    pub own: bool,
}

impl Preset {
    pub fn new(bank: &str, name: &str) -> Self {
        Self { bank: bank.into(), name: name.into(), ..Self::default() }
    }

    /// Sets values; later ones win.
    pub fn with<P: Into<usize> + Copy>(mut self, values: &[(P, f32)]) -> Self {
        for (p, x) in values {
            let i = (*p).into();
            self.values.retain(|v| v.0 != i);
            self.values.push((i, *x));
        }
        self
    }

    /// Sets controls of the effect rack and the movement page. `own` is the number of parameters
    /// that the plugin itself has, `DEFS.len()`.
    pub fn fx(self, own: usize, values: &[(crate::common::C, f32)]) -> Self {
        let all: Vec<(usize, f32)> = values.iter().map(|(c, v)| (own + *c as usize, *v)).collect();
        self.with(&all)
    }

    /// Connects a source of [`crate::common::SOURCES`] to one of the plugin's own parameters.
    /// `slot` counts from 0.
    pub fn moved(self, own: usize, slot: usize, source: usize, to: impl Into<usize>, amount: f32) -> Self {
        let at = own + crate::common::C::M1_FROM as usize + 3 * slot;
        self.with(&[(at, source as f32), (at + 1, to.into() as f32 + 1.0), (at + 2, amount)])
    }

    pub fn array(mut self, name: &str, data: Vec<f32>) -> Self {
        self.arrays.insert(name.into(), data);
        self
    }
}

/// Where settings and own sounds are kept. `WRIGHT_HOME` puts them somewhere else.
pub fn home() -> PathBuf {
    if let Some(home) = env::var_os("WRIGHT_HOME") {
        return home.into();
    }
    let base = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.unwrap_or_else(env::temp_dir).join("Wright Instruments")
}

fn folder(plugin: &str) -> PathBuf {
    home().join("presets").join(plugin)
}

/// A file name that every system accepts.
fn clean(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_().,#'&+".contains(c) { c } else { '_' }).collect();
    let s = s.trim_matches(['.', ' ']).to_owned();
    if s.is_empty() { "Sound".into() } else { s }
}

pub fn write(plugin: &str, name: &str, defs: &[Def], values: &[f32], arrays: &BTreeMap<String, Vec<f32>>) -> String {
    let mut map = Map::new();
    for (d, v) in defs.iter().zip(values).filter(|(d, _)| !d.personal) {
        map.insert(d.id.into(), json!((*v as f64 * 1e5).round() / 1e5));
    }
    let tables: Map<String, Value> = arrays.iter().map(|(k, v)| (k.clone(), write_array(v).into())).collect();
    let all = json!({ "plugin": plugin, "name": name, "values": map, "tables": tables });
    serde_json::to_string_pretty(&all).unwrap_or_default()
}

pub fn read(text: &str, plugin: &str, defs: &[Def]) -> Result<Preset, String> {
    let all: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if all["plugin"].as_str() != Some(plugin) {
        return Err(format!("this sound is for {}", all["plugin"].as_str().unwrap_or("something else")));
    }
    let mut p = Preset::new("My sounds", all["name"].as_str().unwrap_or("Sound"));
    p.own = true;
    if let Some(map) = all["values"].as_object() {
        for (id, v) in map {
            if let (Some(i), Some(v)) = (defs.iter().position(|d| d.id == id), v.as_f64()) {
                p.values.push((i, v as f32));
            }
        }
    }
    if let Some(map) = all["tables"].as_object() {
        for (k, v) in map {
            p.arrays.insert(k.clone(), read_array(v.as_str().unwrap_or("")));
        }
    }
    Ok(p)
}

pub fn save(plugin: &str, name: &str, text: &str) -> io::Result<()> {
    let dir = folder(plugin);
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{}.json", clean(name))), text)
}

pub fn delete(plugin: &str, name: &str) -> io::Result<()> {
    fs::remove_file(folder(plugin).join(format!("{}.json", clean(name))))
}

pub fn own(plugin: &str, defs: &[Def]) -> Vec<Preset> {
    let Ok(files) = fs::read_dir(folder(plugin)) else {
        return Vec::new();
    };
    let mut all: Vec<Preset> = files
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|f| read(&fs::read_to_string(f.path()).ok()?, plugin, defs).ok())
        .collect();
    all.sort_by_key(|p| p.name.to_lowercase());
    all
}

/// Settings of the player that hold for all plugins, as `key = value` lines.
pub fn settings() -> BTreeMap<String, String> {
    let text = fs::read_to_string(home().join("settings.txt")).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned())).collect()
}

pub fn set_setting(key: &str, value: &str) {
    let mut all = settings();
    all.insert(key.into(), value.into());
    let text: String = all.iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
    let _ = fs::create_dir_all(home()).and_then(|()| fs::write(home().join("settings.txt"), text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_comes_back_as_it_was() {
        let defs = [Def::pct("a", "A", 0.5), Def::db("b", "B", -20.0, 20.0, 0.0), Def::pct("me", "Me", 0.0).personal()];
        let arrays = BTreeMap::from([("steps".to_owned(), vec![0.0, 1.5, -3.25])]);
        let text = write("test", "Nice", &defs, &[0.25, -6.5, 1.0], &arrays);
        let p = read(&text, "test", &defs).unwrap();
        assert_eq!(p.name, "Nice");
        assert_eq!(p.arrays, arrays);
        assert!(p.values.contains(&(0, 0.25)) && p.values.contains(&(1, -6.5)) && p.values.len() == 2);
        assert!(read(&text, "other", &defs).is_err());
        assert_eq!(clean("a/b:c?"), "a_b_c_");
    }
}

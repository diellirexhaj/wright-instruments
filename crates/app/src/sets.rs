//! A set is the whole chain with all its settings, as a file. The last one comes back when the
//! program starts again.

use crate::audio::Wish;
use crate::catalog;
use crate::plugin::Plugin;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};
use wright_core::preset;
use wright_core::shared::{read_array, write_array};

/// A plugin with everything the player has set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved {
    pub id: String,
    /// Name of the sound.
    pub sound: String,
    pub values: BTreeMap<String, f32>,
    pub tables: BTreeMap<String, Vec<f32>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Source {
    #[default]
    None,
    Plugin(Saved),
    Live,
    File(PathBuf),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub name: String,
    pub tempo: f32,
    pub bar: u32,
    pub source: Source,
    pub live_level: f32,
    pub file_level: f32,
    pub file_loops: bool,
    /// The input also goes to effects that have a second one.
    pub side: bool,
    pub effects: Vec<Saved>,
    /// The tab that is open: 0 is the source, then the effects.
    pub shown: Option<usize>,
}

impl Default for Set {
    fn default() -> Self {
        Self {
            name: String::new(),
            tempo: 120.0,
            bar: 4,
            source: Source::None,
            live_level: 1.0,
            file_level: 1.0,
            file_loops: true,
            side: false,
            effects: Vec::new(),
            shown: None,
        }
    }
}

/// As short as possible, and still exactly the same number when it is read again.
fn number(x: f32) -> Value {
    format!("{x}").parse::<f64>().map_or(Value::Null, Value::from)
}

impl Saved {
    pub fn of(p: &Plugin) -> Self {
        Self {
            id: p.spec.id.into(),
            sound: p.shared.name(),
            values: p.defs.iter().enumerate().map(|(i, d)| (d.id.to_owned(), p.plain(i))).collect(),
            tables: p.shared.arrays(),
        }
    }

    /// None if this version does not have the plugin.
    pub fn make(&self) -> Option<Arc<Plugin>> {
        let plugin = Plugin::new(catalog::find(&self.id)?);
        for (i, d) in plugin.defs.iter().enumerate() {
            // What an older version did not know yet has its default.
            plugin.set_plain(i, self.values.get(d.id).copied().unwrap_or(d.default()));
        }
        plugin.shared.set_arrays(self.tables.clone());
        plugin.shared.set_name(&self.sound);
        Some(plugin)
    }

    fn write(&self) -> Value {
        let values: Map<String, Value> = self.values.iter().map(|(k, v)| (k.clone(), number(*v))).collect();
        let tables: Map<String, Value> = self.tables.iter().map(|(k, v)| (k.clone(), write_array(v).into())).collect();
        json!({ "plugin": self.id, "sound": self.sound, "values": values, "tables": tables })
    }

    fn read(v: &Value) -> Option<Self> {
        let object = |key: &str| v[key].as_object().into_iter().flatten();
        Some(Self {
            id: v["plugin"].as_str()?.into(),
            sound: v["sound"].as_str().unwrap_or_default().into(),
            values: object("values").filter_map(|(k, v)| Some((k.clone(), v.as_f64()? as f32))).collect(),
            tables: object("tables").filter_map(|(k, v)| Some((k.clone(), read_array(v.as_str()?)))).collect(),
        })
    }
}

impl Set {
    pub fn write(&self) -> String {
        let source = match &self.source {
            Source::None => Value::Null,
            Source::Plugin(p) => p.write(),
            Source::Live => json!({ "input": true }),
            Source::File(path) => json!({ "file": path.to_string_lossy() }),
        };
        let all = json!({
            "program": "wright-instruments",
            "version": 1,
            "name": self.name,
            "tempo": number(self.tempo),
            "bar": self.bar,
            "source": source,
            "input level": number(self.live_level),
            "file level": number(self.file_level),
            "file loops": self.file_loops,
            "second input": self.side,
            "effects": self.effects.iter().map(Saved::write).collect::<Vec<_>>(),
            "shown": self.shown,
        });
        serde_json::to_string_pretty(&all).unwrap_or_default()
    }

    pub fn read(text: &str) -> Result<Self, String> {
        let all: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if all["program"].as_str() != Some("wright-instruments") {
            return Err("this is no set of this program".into());
        }
        let or = |key: &str, other: f32| all[key].as_f64().map_or(other, |x| x as f32);
        let source = &all["source"];
        Ok(Self {
            name: all["name"].as_str().unwrap_or_default().into(),
            tempo: or("tempo", 120.0).clamp(20.0, 400.0),
            bar: all["bar"].as_u64().unwrap_or(4).clamp(1, 16) as u32,
            source: if let Some(path) = source["file"].as_str() {
                Source::File(path.into())
            } else if source["input"].as_bool() == Some(true) {
                Source::Live
            } else {
                Saved::read(source).map_or(Source::None, Source::Plugin)
            },
            live_level: or("input level", 1.0).clamp(0.0, 16.0),
            file_level: or("file level", 1.0).clamp(0.0, 16.0),
            file_loops: all["file loops"].as_bool().unwrap_or(true),
            side: all["second input"].as_bool().unwrap_or(false),
            effects: all["effects"].as_array().into_iter().flatten().filter_map(Saved::read).collect(),
            shown: all["shown"].as_u64().map(|x| x as usize),
        })
    }
}

pub fn folder() -> PathBuf {
    preset::home().join("sets")
}

/// Where the chain is kept between two starts.
pub fn last() -> PathBuf {
    preset::home().join("last-set.json")
}

/// Writes all or nothing: whoever pulls the plug keeps the old file.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new");
    fs::write(&new, text)?;
    fs::rename(&new, path)
}

pub fn load(path: &Path) -> Result<Set, String> {
    Set::read(&fs::read_to_string(path).map_err(|e| e.to_string())?)
}

/// The file of a set with this name.
pub fn path_of(name: &str) -> PathBuf {
    let clean: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_().,#'&+".contains(c) { c } else { '_' }).collect();
    let clean = clean.trim_matches(['.', ' ']);
    folder().join(format!("{}.json", if clean.is_empty() { "Set" } else { clean }))
}

/// All sets that were saved: their names and what is in them, newest first.
pub fn list() -> Vec<(PathBuf, Set)> {
    let files = fs::read_dir(folder()).into_iter().flatten().flatten();
    let mut all: Vec<_> = files
        .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|f| Some((f.metadata().and_then(|m| m.modified()).ok()?, f.path(), load(&f.path()).ok()?)))
        .collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    all.into_iter().map(|(_, path, set)| (path, set)).collect()
}

/// What belongs to the program on this computer and not to a set.
#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub sound: Wish,
    pub midi_off: BTreeSet<String>,
    pub midi_out: Option<String>,
    pub volume: f32,
    pub metronome_level: f32,
    pub count_in: bool,
    /// Size of the window.
    pub size: Option<(f32, f32)>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            sound: Wish::default(),
            midi_off: BTreeSet::new(),
            midi_out: None,
            volume: 1.0,
            metronome_level: 0.5,
            count_in: true,
            size: None,
        }
    }
}

impl Prefs {
    fn path() -> PathBuf {
        preset::home().join("program.json")
    }

    pub fn write(&self) -> String {
        let s = &self.sound;
        let all = json!({
            "output": s.output, "input": s.input, "channel": s.channel, "stereo": s.stereo, "step": s.step, "share": s.share,
            "midi off": self.midi_off, "midi output": self.midi_out, "volume": number(self.volume),
            "metronome level": number(self.metronome_level), "count in": self.count_in, "size": self.size.map(|s| [s.0, s.1]),
        });
        serde_json::to_string_pretty(&all).unwrap_or_default()
    }

    /// Whatever cannot be read has its default.
    pub fn read(text: &str) -> Self {
        let all: Value = serde_json::from_str(text).unwrap_or_default();
        let normal = Self::default();
        let text = |key: &str| all[key].as_str().map(str::to_owned);
        let size = |k: usize| all["size"][k].as_f64().map(|x| x as f32).filter(|x| (200.0..10_000.0).contains(x));
        Self {
            sound: Wish {
                output: text("output"),
                input: text("input"),
                channel: all["channel"].as_u64().unwrap_or(0).min(255) as u16,
                stereo: all["stereo"].as_bool().unwrap_or(false),
                step: all["step"].as_u64().filter(|s| (16..=8192).contains(s)).map(|s| s as u32),
                share: all["share"].as_bool().unwrap_or(normal.sound.share),
            },
            midi_off: all["midi off"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).collect(),
            midi_out: text("midi output"),
            volume: all["volume"].as_f64().map_or(1.0, |x| x as f32).clamp(0.0, 1.0),
            metronome_level: all["metronome level"].as_f64().map_or(normal.metronome_level, |x| x as f32).clamp(0.0, 1.0),
            count_in: all["count in"].as_bool().unwrap_or(true),
            size: size(0).zip(size(1)),
        }
    }

    pub fn load() -> Self {
        Self::read(&fs::read_to_string(Self::path()).unwrap_or_default())
    }

    pub fn save(&self) -> io::Result<()> {
        save(&Self::path(), &self.write())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_comes_back_as_it_was() {
        let mut all = Vec::new();
        for (n, spec) in catalog::all().enumerate() {
            let plugin = Plugin::new(spec);
            for i in 0..plugin.defs.len() {
                plugin.set_plain(i, plugin.defs[i].plain(((i * 37 + n) % 101) as f32 / 100.0, plugin.defs.len()));
            }
            plugin.shared.set_array("my table", vec![0.1, -2.5, 1e-7, 3e8]);
            plugin.shared.set_name("Something of \"mine\"");
            let saved = Saved::of(&plugin);
            let again = saved.make().unwrap();
            for i in 0..plugin.defs.len() {
                let (a, b) = (plugin.plain(i), again.plain(i));
                assert!((a - b).abs() <= 2e-5 * a.abs().max(1.0), "{} {}: {a} {b}", spec.name, plugin.defs[i].id);
            }
            assert_eq!(again.shared.arrays(), plugin.shared.arrays());
            all.push(saved);
        }
        let first = all.first().cloned().unwrap();
        for source in [Source::None, Source::Live, Source::File("C:/Music/a \"b\".wav".into()), Source::Plugin(first)] {
            let set = Set {
                name: "Tuesday, 8 o'clock".into(),
                tempo: 93.7,
                bar: 3,
                source,
                live_level: 0.3,
                file_level: 1.7,
                file_loops: false,
                side: true,
                effects: all.clone(),
                shown: Some(2),
            };
            assert_eq!(Set::read(&set.write()).unwrap(), set);
        }
    }

    #[test]
    fn unknown_and_broken_files_do_no_harm() {
        assert!(Set::read("").is_err());
        assert!(Set::read("{}").is_err());
        let set = Set::read(r#"{"program": "wright-instruments", "effects": [{"plugin": "from the future"}, 3], "tempo": 1e9}"#).unwrap();
        assert_eq!((set.effects.len(), set.tempo), (1, 400.0));
        assert!(set.effects[0].make().is_none());
    }

    #[test]
    fn the_choices_of_the_player_come_back() {
        let prefs = Prefs {
            sound: Wish { output: Some("Out".into()), input: Some("In".into()), channel: 3, stereo: true, step: Some(256), share: false },
            midi_off: ["Knobs".to_owned()].into(),
            midi_out: Some("Piano".into()),
            volume: 0.7,
            metronome_level: 0.2,
            count_in: false,
            size: Some((1400.0, 900.0)),
        };
        assert_eq!(Prefs::read(&prefs.write()), prefs);
        assert_eq!(Prefs::read("not json"), Prefs::default());
    }

    #[test]
    fn names_become_files() {
        assert!(path_of("AC/DC: live?").ends_with("AC_DC_ live_.json"));
        assert!(path_of("  ").ends_with("Set.json"));
    }
}

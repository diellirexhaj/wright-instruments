//! Writes what is heard into a WAV file and what is played into a MIDI file.

use crate::smf::{self, Song};
use rtrb::{Consumer, Producer, RingBuffer};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;
use std::{env, fs};
use wright_core::Event;

/// Sound that can wait for a slow disk, in seconds.
const RESERVE: f32 = 8.0;

/// The end in the sound thread.
pub struct Take {
    sound: Producer<[f32; 2]>,
    notes: Producer<(f64, Event)>,
    beats: f64,
    seen: Arc<AtomicU64>,
}

impl Take {
    /// An event at so many beats after the start of the block that comes next.
    pub fn note(&mut self, at: f64, e: Event) {
        // If the disk is so slow that this is full, a note is lost, but the sound goes on.
        let _ = self.notes.push((self.beats + at, e));
    }

    pub fn sound(&mut self, l: &[f32], r: &[f32], beats: f64) {
        for (a, b) in l.iter().zip(r) {
            let _ = self.sound.push([*a, *b]);
        }
        self.beats += beats;
        self.seen.fetch_add(l.len() as u64, Relaxed);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Done {
    Saved(PathBuf),
    Failed(String),
}

/// The end in the window.
pub struct Recording {
    seen: Arc<AtomicU64>,
    rate: f32,
    done: Arc<Mutex<Option<Done>>>,
}

impl Recording {
    pub fn seconds(&self) -> f32 {
        self.seen.load(Relaxed) as f32 / self.rate
    }

    /// Where the file is, as soon as it is complete.
    pub fn done(&self) -> Option<Done> {
        self.done.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Where recordings go.
pub fn folder() -> PathBuf {
    if let Some(folder) = env::var_os("WRIGHT_MUSIC") {
        return folder.into();
    }
    music().join("Wright Instruments")
}

#[cfg(windows)]
fn music() -> PathBuf {
    wright_wasapi::music().unwrap_or_else(|| env::var_os("USERPROFILE").map_or_else(env::temp_dir, |h| PathBuf::from(h).join("Music")))
}

#[cfg(not(windows))]
fn music() -> PathBuf {
    let home = env::var_os("HOME").map_or_else(env::temp_dir, PathBuf::from);
    // Linux keeps the name of this folder, which may be translated, in a file.
    let named = fs::read_to_string(home.join(".config/user-dirs.dirs")).ok().and_then(|text| {
        let line = text.lines().find_map(|l| l.strip_prefix("XDG_MUSIC_DIR="))?.trim_matches('"').to_owned();
        Some(line.strip_prefix("$HOME/").map_or_else(|| PathBuf::from(&line), |rest| home.join(rest)))
    });
    named.unwrap_or_else(|| home.join("Music"))
}

/// A name that is still free in the folder, without its ending.
fn free_name(folder: &Path, name: &str) -> PathBuf {
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || " -_,()'&+#".contains(c) { c } else { '_' }).collect();
    let clean = clean.trim();
    let clean = if clean.is_empty() { "Recording" } else { clean };
    let free = |k: &u32| ["wav", "mid"].iter().all(|end| !folder.join(format!("{clean} {k:02}.{end}")).exists());
    let k = (1..).find(free).unwrap_or(1);
    folder.join(format!("{clean} {k:02}"))
}

/// Prepares files with this name. The recording ends when the [`Take`] is dropped.
pub fn start(folder: &Path, name: &str, rate: f32, tempo: f32, bar: u32) -> Result<(Take, Recording), String> {
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let path = free_name(folder, name);
    let spec = hound::WavSpec { channels: 2, sample_rate: rate as u32, bits_per_sample: 24, sample_format: hound::SampleFormat::Int };
    let wav = path.with_file_name(format!("{}.wav", path.file_name().unwrap_or_default().to_string_lossy()));
    let writer = hound::WavWriter::create(&wav, spec).map_err(|e| e.to_string())?;
    let (sound, get_sound) = RingBuffer::new((RESERVE * rate) as usize);
    let (notes, get_notes) = RingBuffer::new(16_384);
    let seen = Arc::new(AtomicU64::new(0));
    let done = Arc::new(Mutex::new(None));
    let recording = Recording { seen: seen.clone(), rate, done: done.clone() };
    let song = Song { tempo, bar, events: Vec::new() };
    thread::Builder::new()
        .name("wright-recorder".into())
        .spawn(move || {
            let result = keep(writer, get_sound, get_notes, song, &wav);
            *done.lock().unwrap_or_else(PoisonError::into_inner) = Some(match result {
                Ok(()) => Done::Saved(wav),
                Err(e) => Done::Failed(e),
            });
        })
        .map_err(|e| e.to_string())?;
    Ok((Take { sound, notes, beats: 0.0, seen }, recording))
}

type Writer = hound::WavWriter<std::io::BufWriter<fs::File>>;

fn keep(
    mut writer: Writer,
    mut sound: Consumer<[f32; 2]>,
    mut notes: Consumer<(f64, Event)>,
    mut song: Song,
    wav: &Path,
) -> Result<(), String> {
    const FULL: f32 = 8_388_607.0;
    let mut since = 0;
    loop {
        // Asked first, so that nothing that comes at the last moment is left behind.
        let over = sound.is_abandoned();
        while let Ok(frame) = sound.pop() {
            for x in frame {
                writer.write_sample((x.clamp(-1.0, 1.0) * FULL).round() as i32).map_err(|e| e.to_string())?;
            }
            since += 1;
        }
        while let Ok(note) = notes.pop() {
            song.events.push(note);
        }
        if over {
            break;
        }
        // The file can be opened even if the program does not get to its end.
        if since > 48_000 {
            since = 0;
            writer.flush().map_err(|e| e.to_string())?;
        }
        thread::sleep(Duration::from_millis(25));
    }
    writer.finalize().map_err(|e| e.to_string())?;
    if song.events.iter().any(|e| matches!(e.1, Event::On { .. })) {
        fs::write(wav.with_extension("mid"), smf::write(&song)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_files_can_be_read_again() {
        let dir = env::temp_dir().join(format!("wright-recorder-{}", std::process::id()));
        let (mut take, recording) = start(&dir, "Piano: at night?", 48_000.0, 90.0, 4).unwrap();
        let wave: Vec<f32> = (0..48_000).map(|i| 0.6 * (i as f32 * 0.05).sin()).collect();
        let half: Vec<f32> = wave.iter().map(|x| x * 0.5).collect();
        for (k, (l, r)) in wave.chunks(480).zip(half.chunks(480)).enumerate() {
            if k == 10 {
                take.note(0.001, Event::On { key: 60, ch: 0, vel: 1.0 });
            }
            if k == 50 {
                take.note(0.0, Event::Off { key: 60, ch: 0, vel: 0.0 });
            }
            take.sound(l, r, 0.015);
        }
        assert_eq!(recording.seconds(), 1.0);
        drop(take);
        let done = loop {
            if let Some(done) = recording.done() {
                break done;
            }
            thread::sleep(Duration::from_millis(5));
        };
        let Done::Saved(path) = done else { panic!("{done:?}") };
        assert!(path.ends_with("Piano_ at night_ 01.wav"), "{path:?}");
        let table = wright_core::audio::read(&path, 100.0).unwrap();
        assert_eq!((table[0], table.len()), (48_000.0, 1 + 96_000));
        for (i, x) in wave.iter().enumerate() {
            assert!((table[1 + 2 * i] - x).abs() < 1e-6 && (table[2 + 2 * i] - half[i]).abs() < 1e-6, "{i}");
        }
        let song = smf::read(&fs::read(path.with_extension("mid")).unwrap()).unwrap();
        assert!((song.tempo - 90.0).abs() < 0.01);
        assert_eq!(song.events.len(), 2);
        assert!((song.events[0].0 - 0.151).abs() < 0.001 && (song.events[1].0 - 0.75).abs() < 0.001, "{:?}", song.events);
        // The next one gets a name of its own.
        assert!(free_name(&dir, "Piano: at night?").ends_with("Piano_ at night_ 02"));
        fs::remove_dir_all(dir).unwrap();
    }
}

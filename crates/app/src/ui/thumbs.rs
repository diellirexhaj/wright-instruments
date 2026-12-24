//! Small pictures of the plugins for the gallery. They are drawn by the plugins themselves,
//! once, in the background, and kept for the next start.

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::UNIX_EPOCH;
use std::{env, fs, io, panic, thread};
use wright_core::ui::{HEAD, Page};
use wright_core::{Spec, harness, preset};

/// Size of the pictures compared with the window of the plugin.
const SCALE: f32 = 0.5;

struct Small {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

pub struct Thumbs {
    ready: HashMap<&'static str, TextureHandle>,
    come: Receiver<(&'static str, Small)>,
}

/// Changes with every version of the program, so that no old picture stays.
fn version() -> String {
    let file = env::current_exe().and_then(fs::metadata);
    let time =
        file.as_ref().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_secs());
    format!("{}-{time:x}", env!("CARGO_PKG_VERSION"))
}

fn draw(spec: &'static Spec) -> Option<Small> {
    // A plugin that cannot be drawn must not take the others with it.
    let big = panic::catch_unwind(|| harness::picture(spec, Page::Play, false, None, SCALE, |_| {})).ok()?;
    let top = (HEAD * SCALE).ceil() as usize;
    let rgb = big.rgba[top * big.width * 4..].as_chunks::<4>().0.iter().flat_map(|c| [c[0], c[1], c[2]]).collect();
    Some(Small { width: big.width, height: big.height - top, rgb })
}

fn read(path: &Path) -> Option<Small> {
    let mut file = png::Decoder::new(io::BufReader::new(fs::File::open(path).ok()?)).read_info().ok()?;
    let mut rgb = vec![0; file.output_buffer_size()?];
    let info = file.next_frame(&mut rgb).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    (info.color_type == png::ColorType::Rgb && rgb.len() == width * height * 3).then_some(Small { width, height, rgb })
}

fn write(path: &Path, small: &Small) -> Option<()> {
    let new = path.with_extension("new");
    let mut file = png::Encoder::new(io::BufWriter::new(fs::File::create(&new).ok()?), small.width as u32, small.height as u32);
    file.set_color(png::ColorType::Rgb);
    file.set_depth(png::BitDepth::Eight);
    file.set_compression(png::Compression::Fast);
    file.write_header().ok()?.write_image_data(&small.rgb).ok()?;
    fs::rename(new, path).ok()
}

/// The folder for this version. Those of others are thrown away.
fn folder() -> PathBuf {
    let all = preset::home().join("pictures");
    let own = all.join(version());
    for old in fs::read_dir(&all).into_iter().flatten().flatten() {
        if old.path() != own {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    let _ = fs::create_dir_all(&own);
    own
}

impl Thumbs {
    /// Starts to draw all of these, one after the other. `keep` saves them for the next start.
    pub fn new(ctx: &Context, specs: Vec<&'static Spec>, keep: bool) -> Self {
        let (send, come) = channel();
        let ctx = ctx.clone();
        let run = move || {
            let folder = keep.then(folder);
            for spec in specs {
                let path = folder.as_ref().map(|f| f.join(format!("{}.png", spec.id)));
                let small = path.as_deref().and_then(read).or_else(|| {
                    let small = draw(spec)?;
                    if let Some(path) = &path {
                        write(path, &small);
                    }
                    Some(small)
                });
                if let Some(small) = small {
                    if send.send((spec.id, small)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            }
        };
        // Without this thread the cards show their own simple drawing.
        let _ = thread::Builder::new().name("wright-pictures".into()).spawn(run);
        Self { ready: HashMap::new(), come }
    }

    /// Takes a few new ones, not too many for one frame.
    pub fn tend(&mut self, ctx: &Context) {
        for (id, small) in self.come.try_iter().take(4) {
            let image = ColorImage::from_rgb([small.width, small.height], &small.rgb);
            let options = TextureOptions { mipmap_mode: Some(eframe::egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
            self.ready.insert(id, ctx.load_texture(id, image, options));
        }
    }

    pub fn get(&self, id: &str) -> Option<&TextureHandle> {
        self.ready.get(id)
    }

    /// Waits until all are there.
    #[cfg(feature = "pictures")]
    pub fn wait(&mut self, ctx: &Context) {
        while let Ok((id, small)) = self.come.recv() {
            let image = ColorImage::from_rgb([small.width, small.height], &small.rgb);
            self.ready.insert(id, ctx.load_texture(id, image, TextureOptions::LINEAR));
        }
    }
}

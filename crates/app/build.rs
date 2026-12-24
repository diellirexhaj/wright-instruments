//! Puts the icon into the program file on Windows, where the desktop and the taskbar look for it.

use std::path::Path;
use std::{env, fs};

#[path = "src/icon.rs"]
#[allow(dead_code)]
mod icon;

const ICON: u16 = 3;
const GROUP: u16 = 14;

/// One entry of a compiled resource file.
fn entry(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for x in [0xffff, kind, 0xffff, id, 0, 0, 0x1030, 0x0409, 0, 0, 0, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

/// The old way to store small icons: upside down, blue first, with an empty mask behind.
fn bitmap(size: usize) -> Vec<u8> {
    let rgba = icon::draw(size);
    let mut out = Vec::new();
    out.extend(40u32.to_le_bytes());
    out.extend((size as i32).to_le_bytes());
    out.extend((2 * size as i32).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend([0u8; 24]);
    for row in rgba.chunks(4 * size).rev() {
        out.extend(row.chunks(4).flat_map(|c| [c[2], c[1], c[0], c[3]]));
    }
    out.resize(out.len() + size.div_ceil(32) * 4 * size, 0);
    out
}

fn png(size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size as u32, size as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header().expect("a header can be written into memory");
    writer.write_image_data(&icon::draw(size)).expect("a picture can be written into memory");
    drop(writer);
    out
}

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let is = |key: &str, value: &str| env::var(key).is_ok_and(|v| v == value);
    if !is("CARGO_CFG_TARGET_OS", "windows") || !is("CARGO_CFG_TARGET_ENV", "msvc") {
        return;
    }
    let pictures: Vec<(usize, Vec<u8>)> = [16, 24, 32, 48].into_iter().map(|s| (s, bitmap(s))).chain([(256, png(256))]).collect();
    let mut file = Vec::new();
    // Every such file starts with an empty entry.
    file.extend([0, 0, 0, 0, 32, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
    file.extend([0u8; 16]);
    let mut group = Vec::new();
    for x in [0u16, 1, pictures.len() as u16] {
        group.extend(x.to_le_bytes());
    }
    for (k, (size, data)) in pictures.iter().enumerate() {
        let id = k as u16 + 1;
        entry(&mut file, ICON, id, data);
        // 256 does not fit into a byte and is written as 0.
        group.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        group.extend((data.len() as u32).to_le_bytes());
        group.extend(id.to_le_bytes());
    }
    entry(&mut file, GROUP, 1, &group);
    let path = Path::new(&env::var("OUT_DIR").expect("cargo names the folder")).join("icon.res");
    fs::write(&path, file).expect("the icon can be written");
    println!("cargo:rustc-link-arg-bins={}", path.display());
}

//! Standard MIDI files: writes what was played, and reads it again.

use wright_core::Event;

/// Ticks of a quarter note.
const TICKS: u16 = 960;
/// Steps of a pitch bend on each side.
const BEND: f32 = 8192.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub tempo: f32,
    /// Quarter notes in a bar.
    pub bar: u32,
    /// Times in quarter notes. Bends go from -1 to 1.
    pub events: Vec<(f64, Event)>,
}

impl Default for Song {
    fn default() -> Self {
        Self { tempo: 120.0, bar: 4, events: Vec::new() }
    }
}

fn seven(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 127.0).round() as u8
}

/// A channel message as MIDI devices understand it.
pub fn to_bytes(e: &Event) -> Option<([u8; 3], usize)> {
    Some(match *e {
        // A note with no strength at all would end it.
        Event::On { key, ch, vel } => ([0x90 | ch & 15, key & 127, seven(vel).max(1)], 3),
        Event::Off { key, ch, vel } => ([0x80 | ch & 15, key & 127, seven(vel)], 3),
        Event::KeyPressure { key, ch, value } => ([0xa0 | ch & 15, key & 127, seven(value)], 3),
        Event::Cc { ch, cc, value } => ([0xb0 | ch & 15, cc & 127, seven(value)], 3),
        Event::Timbre { ch, value } => ([0xb0 | ch & 15, 74, seven(value)], 3),
        Event::Pressure { ch, value } => ([0xd0 | ch & 15, seven(value), 0], 2),
        Event::Bend { ch, semis } => {
            let x = (semis.clamp(-1.0, 1.0) * BEND + BEND).round().min(16383.0) as u16;
            ([0xe0 | ch & 15, (x & 127) as u8, (x >> 7) as u8], 3)
        }
        Event::Program { ch, number } => ([0xc0 | ch & 15, number & 127, 0], 2),
        Event::Panic => return None,
    })
}

/// The opposite of [`to_bytes`]. Everything that is no channel message is left out.
pub fn from_bytes(bytes: &[u8]) -> Option<Event> {
    let data = |i: usize| bytes.get(i).filter(|b| **b < 0x80).copied();
    let part = |i: usize| data(i).map(|b| b as f32 / 127.0);
    let status = *bytes.first()?;
    let ch = status & 15;
    Some(match status & 0xf0 {
        0x90 if data(2)? > 0 => Event::On { key: data(1)?, ch, vel: part(2)? },
        // Many keyboards let go of a key like this, and then the speed is not known.
        0x90 => Event::Off { key: data(1)?, ch, vel: 0.5 },
        0x80 => Event::Off { key: data(1)?, ch, vel: part(2)? },
        0xa0 => Event::KeyPressure { key: data(1)?, ch, value: part(2)? },
        0xb0 => Event::Cc { ch, cc: data(1)?, value: part(2)? },
        0xc0 => Event::Program { ch, number: data(1)? },
        0xd0 => Event::Pressure { ch, value: part(1)? },
        // Multiplied by the range in the runner.
        0xe0 => Event::Bend { ch, semis: ((data(2)? as u16) << 7 | data(1)? as u16) as f32 / BEND - 1.0 },
        _ => return None,
    })
}

fn put_length(out: &mut Vec<u8>, x: u32) {
    for k in (1..4).rev() {
        if x >> (7 * k) > 0 {
            out.push((x >> (7 * k) & 127) as u8 | 128);
        }
    }
    out.push((x & 127) as u8);
}

pub fn write(song: &Song) -> Vec<u8> {
    let mut events = song.events.clone();
    // Keys that are still down at the end would sound for ever in some programs.
    let end = events.iter().fold(0f64, |a, e| a.max(e.0));
    let mut held: Vec<(u8, u8)> = Vec::new();
    for (_, e) in &events {
        match *e {
            Event::On { key, ch, .. } => held.push((key, ch)),
            Event::Off { key, ch, .. } => held.retain(|h| *h != (key, ch)),
            _ => {}
        }
    }
    held.dedup();
    events.extend(held.into_iter().map(|(key, ch)| (end, Event::Off { key, ch, vel: 0.5 })));
    events.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut track = Vec::new();
    let micros = (60e6 / song.tempo.clamp(4.0, 1000.0) as f64).round() as u32;
    track.extend([0, 0xff, 0x51, 3]);
    track.extend(&micros.to_be_bytes()[1..]);
    track.extend([0, 0xff, 0x58, 4, song.bar.clamp(1, 99) as u8, 2, 24, 8]);
    let mut last = 0u32;
    for (beat, e) in &events {
        let Some((bytes, n)) = to_bytes(e) else {
            continue;
        };
        let at = (beat.max(0.0) * TICKS as f64).round() as u32;
        put_length(&mut track, at - last);
        last = at;
        track.extend(&bytes[..n]);
    }
    track.extend([0, 0xff, 0x2f, 0]);

    let mut out = b"MThd\0\0\0\x06\0\0\0\x01".to_vec();
    out.extend(TICKS.to_be_bytes());
    out.extend(b"MTrk");
    out.extend((track.len() as u32).to_be_bytes());
    out.extend(track);
    out
}

/// Reads files of any other program too, with all tracks together. The tests check with it what
/// the program has written.
#[cfg(test)]
pub fn read(file: &[u8]) -> Result<Song, String> {
    let word = |at: usize| file.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if file.get(..4) != Some(b"MThd") {
        return Err("this is no MIDI file".into());
    }
    let short = "the file is cut off";
    let ticks = file.get(12..14).map(|b| u16::from_be_bytes([b[0], b[1]])).ok_or(short)?;
    if ticks == 0 || ticks & 0x8000 != 0 {
        return Err("times in film frames are not supported".into());
    }
    let mut song = Song::default();
    let mut at = 8 + word(4).ok_or(short)?;
    while at + 8 <= file.len() {
        let length = word(at + 4).ok_or(short)?;
        let body = file.get(at + 8..(at + 8).saturating_add(length)).ok_or(short)?;
        if &file[at..at + 4] == b"MTrk" {
            read_track(body, ticks as f64, &mut song).ok_or(short)?;
        }
        at += 8 + length;
    }
    song.events.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(song)
}

#[cfg(test)]
fn read_track(body: &[u8], ticks: f64, song: &mut Song) -> Option<()> {
    let mut bytes = body.iter().copied().peekable();
    let (mut time, mut status) = (0u64, 0u8);
    fn length(bytes: &mut impl Iterator<Item = u8>) -> Option<u32> {
        let mut x = 0u32;
        for _ in 0..4 {
            let b = bytes.next()?;
            x = x << 7 | (b & 127) as u32;
            if b < 128 {
                return Some(x);
            }
        }
        None
    }
    while bytes.peek().is_some() {
        time += length(&mut bytes)? as u64;
        if *bytes.peek()? >= 0x80 {
            status = bytes.next()?;
        }
        match status {
            0xff => {
                let kind = bytes.next()?;
                let n = length(&mut bytes)?;
                let data: Vec<u8> = bytes.by_ref().take(n as usize).collect();
                match (kind, data.as_slice()) {
                    (0x51, [a, b, c]) if time == 0 => song.tempo = 60e6 / u32::from_be_bytes([0, *a, *b, *c]).max(1) as f32,
                    (0x58, [a, b, ..]) if time == 0 => song.bar = ((*a as u32 * 4) >> (*b).min(6)).max(1),
                    (0x2f, _) => return Some(()),
                    _ => {}
                }
            }
            0xf0 | 0xf7 => {
                let n = length(&mut bytes)?;
                bytes.by_ref().take(n as usize).for_each(drop);
            }
            0x80.. => {
                let n = if matches!(status & 0xf0, 0xc0 | 0xd0) { 1 } else { 2 };
                let mut message = [status, 0, 0];
                for b in &mut message[1..=n] {
                    *b = bytes.next()?;
                }
                if let Some(e) = from_bytes(&message[..=n]) {
                    song.events.push((time as f64 / ticks, e));
                }
            }
            _ => return None,
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboards_are_understood() {
        assert_eq!(from_bytes(&[0x93, 60, 127]), Some(Event::On { key: 60, ch: 3, vel: 1.0 }));
        assert_eq!(from_bytes(&[0x90, 60, 0]), Some(Event::Off { key: 60, ch: 0, vel: 0.5 }));
        assert_eq!(from_bytes(&[0x81, 61, 0]), Some(Event::Off { key: 61, ch: 1, vel: 0.0 }));
        assert_eq!(from_bytes(&[0xb0, 64, 127]), Some(Event::Cc { ch: 0, cc: 64, value: 1.0 }));
        assert_eq!(from_bytes(&[0xc2, 4]), Some(Event::Program { ch: 2, number: 4 }));
        assert_eq!(from_bytes(&[0xd2, 0]), Some(Event::Pressure { ch: 2, value: 0.0 }));
        assert_eq!(from_bytes(&[0xa0, 5, 127]), Some(Event::KeyPressure { key: 5, ch: 0, value: 1.0 }));
        // A wheel at rest must not bend at all, or every note would be out of tune.
        assert_eq!(from_bytes(&[0xe0, 0, 64]), Some(Event::Bend { ch: 0, semis: 0.0 }));
        assert_eq!(from_bytes(&[0xe0, 0, 0]), Some(Event::Bend { ch: 0, semis: -1.0 }));
        let Some(Event::Bend { semis, .. }) = from_bytes(&[0xe0, 127, 127]) else { panic!() };
        assert!(semis > 0.999 && semis <= 1.0);
        for other in [&[][..], &[0x90], &[0x90, 60], &[0xf8], &[0xfe], &[0xc0], &[0x90, 0xff, 1], &[0x40, 1, 1], &[0xf0, 1, 2, 0xf7]] {
            assert_eq!(from_bytes(other), None, "{other:?}");
        }
    }

    #[test]
    fn every_message_survives_the_way_there_and_back() {
        for status in (0x80..0xf0).step_by(7) {
            for a in [0u8, 1, 63, 64, 126, 127] {
                for b in [1u8, 64, 127] {
                    if let Some(e) = from_bytes(&[status, a, b]) {
                        let (bytes, n) = to_bytes(&e).unwrap();
                        assert_eq!(bytes[..n], [status, a, b][..n], "{e:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_file_can_be_read_again() {
        let vel = 100.0 / 127.0;
        let song = Song {
            tempo: 96.0,
            bar: 3,
            events: vec![
                (0.0, Event::Cc { ch: 0, cc: 64, value: 1.0 }),
                (0.5, Event::On { key: 60, ch: 0, vel }),
                (0.75, Event::Bend { ch: 0, semis: 0.5 }),
                (1.25, Event::On { key: 64, ch: 0, vel }),
                (400.5, Event::Off { key: 60, ch: 0, vel: 0.0 }),
                (401.0, Event::Off { key: 64, ch: 0, vel: 0.0 }),
            ],
        };
        let back = read(&write(&song)).unwrap();
        assert_eq!(back.events, song.events);
        assert_eq!(back.bar, 3);
        assert!((back.tempo - 96.0).abs() < 0.001);
    }

    #[test]
    fn keys_that_are_held_at_the_end_are_let_go() {
        let song = Song {
            events: vec![(0.0, Event::On { key: 60, ch: 0, vel: 1.0 }), (2.0, Event::On { key: 62, ch: 0, vel: 1.0 })],
            ..Song::default()
        };
        let back = read(&write(&song)).unwrap();
        let off: Vec<_> = back.events.iter().filter(|e| matches!(e.1, Event::Off { .. })).map(|e| e.0).collect();
        assert_eq!(off, [2.0, 2.0]);
    }

    #[test]
    fn broken_files_are_refused() {
        let good = write(&Song { events: vec![(0.0, Event::On { key: 60, ch: 0, vel: 1.0 })], ..Song::default() });
        assert!(read(b"nothing").is_err());
        for n in 4..good.len() {
            // Whatever comes back, it must not crash.
            let _ = read(&good[..n]);
        }
        assert!(read(&good[..good.len() - 6]).is_err());
    }
}

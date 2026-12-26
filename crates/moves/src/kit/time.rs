//! When something begins and when it lands. The song decides, not the finger.

/// How long a way is.
pub const LENGTHS: &[&str] = &["None", "1/2 beat", "1 beat", "2 beats", "1 bar", "2 bars", "4 bars", "8 bars", "16 bars", "32 bars"];

/// In quarter notes; `bar` is how many of them make a bar.
pub fn beats(choice: usize, bar: f64) -> f64 {
    match choice {
        0 => 0.0,
        1 => 0.5,
        2 => 1.0,
        3 => 2.0,
        k => bar * (1u32 << (k.min(9) - 4)) as f64,
    }
}

/// Lines of the song on which something can land.
pub const LINES: &[&str] = &["After its length", "Next beat", "Next bar", "Every 2 bars", "Every 4 bars", "Every 8 bars"];

pub fn line(choice: usize, bar: f64) -> f64 {
    match choice {
        0 => 0.0,
        1 => 1.0,
        k => bar * (1u32 << (k.min(5) - 2)) as f64,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub start: f64,
    pub land: f64,
}

/// From `now` on, something of the length `long` shall end on a multiple of `line`. A small
/// difference is stretched or squeezed away; if the line is far, it waits first.
pub fn plan(now: f64, long: f64, line: f64) -> Plan {
    if line <= 0.0 {
        return Plan { start: now, land: now + long };
    }
    if long <= 0.0 {
        let before = (now / line).floor() * line;
        // A finger that is a little late means the line that has just passed.
        let land = if now - before <= (0.12f64).min(line * 0.25) { now } else { before + line };
        return Plan { start: land, land };
    }
    let mut land = ((now + long) / line).round() * line;
    while land - now < 0.35 * long {
        land += line;
    }
    let start = if land - now > 1.6 * long { land - long } else { now };
    Plan { start, land }
}

/// Rates of rolls and of the gate, in quarter notes.
pub const RATES: &[&str] = &["1/1", "1/2", "1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32", "1/64"];
pub const EVERY: [f64; 9] = [4.0, 2.0, 1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125, 0.0625];

/// The rate of a roll that doubles on its way: half of the way with the first, half of the rest
/// with the next, and so on. `gone` is the share of the way behind it.
pub fn rush(from: usize, to: usize, gone: f64) -> f64 {
    let (a, b) = (from.min(8), to.min(8));
    if a == b {
        return EVERY[b];
    }
    let mut now = EVERY[a];
    let quicker = EVERY[b] < now;
    let mut edge = 0.5;
    while gone >= edge {
        let next = if quicker { now * 0.5 } else { now * 2.0 };
        if (quicker && next <= EVERY[b] * 1.001) || (!quicker && next >= EVERY[b] * 0.999) {
            return EVERY[b];
        }
        now = next;
        edge = 1.0 - (1.0 - edge) * 0.5;
        if edge > 0.9999 {
            return EVERY[b];
        }
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_lands_on_the_line() {
        for (now, long, line, start, land) in [
            (0.0, 16.0, 4.0, 0.0, 16.0),
            (0.3, 16.0, 4.0, 0.3, 16.0),
            (15.9, 16.0, 4.0, 15.9, 32.0),
            (0.0, 4.0, 16.0, 12.0, 16.0),
            (12.0, 4.0, 16.0, 12.0, 16.0),
            (5.0, 0.0, 4.0, 8.0, 8.0),
            (4.05, 0.0, 4.0, 4.05, 4.05),
            (7.0, 4.0, 0.0, 7.0, 11.0),
        ] {
            let p = plan(now, long, line);
            assert!((p.start - start).abs() < 1e-9 && (p.land - land).abs() < 1e-9, "{now} {long} {line}: {p:?}");
        }
    }

    #[test]
    fn a_rush_doubles() {
        // From quarters to thirty-seconds: half, a quarter, an eighth and the rest.
        for (gone, rate) in [(0.0, 1.0), (0.49, 1.0), (0.51, 0.5), (0.74, 0.5), (0.76, 0.25), (0.87, 0.25), (0.88, 0.125), (1.0, 0.125)] {
            assert_eq!(rush(2, 7, gone), rate, "{gone}");
        }
        assert_eq!(rush(5, 5, 0.3), 0.25);
        assert_eq!(rush(7, 2, 0.99), 1.0);
    }
}

//! The icon of the program: a W like a wave, drawn here so that there is no file to load.

/// Red, green, blue and alpha of a square picture.
pub fn draw(size: usize) -> Vec<u8> {
    // Four points per pixel in each direction give smooth edges.
    const FINE: usize = 4;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0.0f32; 4];
            for i in 0..FINE * FINE {
                let at = |pixel: usize, step: usize| (pixel as f32 + (step as f32 + 0.5) / FINE as f32) / size as f32 * 2.0 - 1.0;
                if let Some(c) = color(at(x, i % FINE), at(y, i / FINE)) {
                    for (sum, c) in sum.iter_mut().zip(c) {
                        *sum += c;
                    }
                    sum[3] += 1.0;
                }
            }
            let n = sum[3].max(1.0);
            rgba.extend([sum[0] / n, sum[1] / n, sum[2] / n, sum[3] / (FINE * FINE) as f32 * 255.0].map(|c| c.round() as u8));
        }
    }
    rgba
}

/// Colour at a point from -1 to 1, or None outside.
fn color(x: f32, y: f32) -> Option<[f32; 3]> {
    // A square with round corners.
    let (edge, round) = (0.94, 0.42);
    let far = ((x.abs() - edge + round).max(0.0)).hypot((y.abs() - edge + round).max(0.0));
    if far > round {
        return None;
    }
    let mid = |x: f32| -0.4 * (x / 0.62 * std::f32::consts::TAU).cos();
    // The distance to the wave, whose ends are round.
    let near = (0..=48)
        .map(|k| {
            let a = -0.62 + 1.24 * k as f32 / 48.0;
            (x - a).hypot(y - mid(a))
        })
        .fold(9.0f32, f32::min);
    if near < 0.13 {
        // From warm to cool, for all the colours of the instruments.
        let t = ((x + 0.62) / 1.24).clamp(0.0, 1.0);
        let (a, b) = ([242.0, 178.0, 92.0], [118.0, 190.0, 214.0]);
        return Some(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t));
    }
    let light = 34.0 - 12.0 * y;
    Some([light * 0.96, light, light * 1.1])
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_corners_are_empty_and_the_middle_is_not() {
        let icon = super::draw(64);
        assert_eq!(icon.len(), 64 * 64 * 4);
        let alpha = |x: usize, y: usize| icon[(y * 64 + x) * 4 + 3];
        assert_eq!((alpha(0, 0), alpha(63, 63), alpha(32, 32)), (0, 0, 255));
    }
}

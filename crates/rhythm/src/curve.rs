//! Curves that are drawn: points with a way between them, and a library of ready ones.

/// Most points a curve can have.
pub const POINTS: usize = 64;
/// Length of the table in which a curve is saved: the number of points, then four numbers each.
pub const TABLE: usize = 1 + 4 * POINTS;

/// How the way from one point to the next looks.
pub const KINDS: &[&str] = &["Bend", "S", "Stairs", "Hold", "Wave"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// 0 to 1, the place in the loop.
    pub x: f32,
    pub y: f32,
    /// -1 to 1. Belongs to the way that starts here.
    pub bend: f32,
    /// Index into [`KINDS`].
    pub kind: f32,
}

pub const fn at(x: f32, y: f32) -> Point {
    Point { x, y, bend: 0.0, kind: 0.0 }
}

pub const fn bent(x: f32, y: f32, bend: f32) -> Point {
    Point { x, y, bend, kind: 0.0 }
}

const fn way(x: f32, y: f32, bend: f32, kind: f32) -> Point {
    Point { x, y, bend, kind }
}

impl Point {
    /// The value between this point and the next one, `t` from 0 to 1.
    #[inline]
    pub fn between(&self, next: &Point, t: f32) -> f32 {
        // One division gives a bend that is the same in both directions.
        let bow = |t: f32| {
            let k = (-self.bend * 4.0).exp();
            t / (t + (1.0 - t) * k).max(1e-9)
        };
        let s = match self.kind as u32 {
            0 => {
                if self.bend == 0.0 {
                    t
                } else {
                    bow(t)
                }
            }
            1 => {
                let u = if self.bend == 0.0 { t } else { bow(t) };
                u * u * (3.0 - 2.0 * u)
            }
            2 => {
                let steps = (2.0 + (self.bend + 1.0) * 7.0).round();
                (t * steps).floor().min(steps - 1.0) / (steps - 1.0)
            }
            3 => 0.0,
            _ => {
                let turns = (1.0 + (self.bend + 1.0) * 4.0).round() - 0.5;
                0.5 - 0.5 * (std::f32::consts::TAU * turns * t).cos()
            }
        };
        self.y + (next.y - self.y) * s
    }
}

/// A curve as the sound uses it.
#[derive(Clone, Debug)]
pub struct Curve {
    n: usize,
    points: [Point; POINTS],
    /// Where the last question was answered, most of the time the next one is there too.
    last: usize,
}

impl Curve {
    pub fn new(points: &[Point]) -> Self {
        let mut c = Self { n: 0, points: [Point::default(); POINTS], last: 0 };
        c.take(points);
        c
    }

    pub fn flat(y: f32) -> Self {
        Self::new(&[at(0.0, y), at(1.0, y)])
    }

    fn take(&mut self, points: &[Point]) {
        self.n = points.len().min(POINTS);
        self.points[..self.n].copy_from_slice(&points[..self.n]);
        self.last = 0;
        if self.n < 2 {
            self.n = 2;
            self.points[0] = at(0.0, 1.0);
            self.points[1] = at(1.0, 1.0);
        }
    }

    /// Reads a table as [`write`] makes it. Nothing happens if it makes no sense.
    pub fn read(&mut self, table: &[f32]) {
        let n = table.first().copied().unwrap_or(0.0) as usize;
        if !(2..=POINTS).contains(&n) || table.len() < 1 + 4 * n {
            return;
        }
        let mut last = 0.0f32;
        for (p, t) in self.points.iter_mut().zip(table[1..1 + 4 * n].chunks_exact(4)) {
            last = t[0].max(last).min(1.0);
            *p = Point { x: last, y: t[1].clamp(0.0, 1.0), bend: t[2].clamp(-1.0, 1.0), kind: t[3].clamp(0.0, 4.0) };
        }
        self.n = n;
        self.last = 0;
    }

    /// The value at a place from 0 to 1.
    #[inline]
    pub fn at(&mut self, x: f32) -> f32 {
        let p = &self.points[..self.n];
        let mut i = self.last;
        if x < p[i].x {
            i = 0;
        }
        while i + 2 < p.len() && x >= p[i + 1].x {
            i += 1;
        }
        self.last = i;
        let (a, b) = (&p[i], &p[i + 1]);
        let w = b.x - a.x;
        if w <= 1e-7 { b.y } else { a.between(b, ((x - a.x) / w).clamp(0.0, 1.0)) }
    }
}

/// The table that stands for these points.
pub fn write(points: &[Point]) -> Vec<f32> {
    let points = &points[..points.len().min(POINTS)];
    let mut out = Vec::with_capacity(1 + 4 * points.len());
    out.push(points.len() as f32);
    for p in points {
        out.extend([p.x, p.y, p.bend, p.kind]);
    }
    out
}

/// The points of a table.
pub fn points(table: &[f32]) -> Vec<Point> {
    let mut c = Curve::flat(1.0);
    c.read(table);
    c.points[..c.n].to_vec()
}

// ---- ready curves ----

/// The same curve several times in a row.
fn times(n: usize, one: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for k in 0..n {
        for p in one {
            let q = Point { x: (k as f32 + p.x) / n as f32, ..*p };
            if out.last().is_some_and(|l: &Point| l.x == q.x && l.y == q.y) {
                out.pop();
            }
            out.push(q);
        }
    }
    out
}

/// Open steps on a grid; every sign stands for one: `x` open, `-` goes on from the step before,
/// `.` closed, `o` half open. `share` is the open part of a step.
fn steps(pattern: &str, share: f32) -> Vec<Point> {
    let signs: Vec<char> = pattern.chars().collect();
    let n = signs.len() as f32;
    let mut out = Vec::new();
    let mut now = 0.0;
    for (k, c) in signs.iter().enumerate() {
        let (x, y) = (
            k as f32 / n,
            match c {
                'x' => 1.0,
                'o' => 0.45,
                '-' => now,
                _ => 0.0,
            },
        );
        if *c != '-' {
            if out.is_empty() {
                out.push(at(0.0, y));
            } else if y != now || y > 0.0 {
                out.extend([at(x, now), at(x, y)]);
            }
            now = y;
        }
        let long = signs.get(k + 1) == Some(&'-');
        if now > 0.0 && !long && share < 1.0 {
            let end = (k as f32 + share) / n;
            out.extend([at(end, now), at(end, 0.0)]);
            now = 0.0;
        }
    }
    out.push(at(1.0, now));
    tidy(out)
}

/// Takes out points that change nothing.
fn tidy(points: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in points {
        if let [.., a, b] = out[..]
            && a.y == b.y
            && b.y == p.y
            && a.kind == 0.0
            && b.kind == 0.0
        {
            out.pop();
        }
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    out
}

/// Struck again and again: each step falls from the top.
fn plucks(pattern: &str, bend: f32) -> Vec<Point> {
    let signs: Vec<char> = pattern.chars().collect();
    let n = signs.len();
    let mut out = Vec::new();
    let mut k = 0;
    while k < n {
        let mut end = k + 1;
        while end < n && signs[end] == '-' {
            end += 1;
        }
        let top = match signs[k] {
            'x' => 1.0,
            'o' => 0.55,
            _ => 0.0,
        };
        out.extend([bent(k as f32 / n as f32, top, bend), at(end as f32 / n as f32, 0.0)]);
        k = end;
    }
    tidy(out)
}

/// Hits that come faster and faster (`grow` below 1) or slower and slower.
fn rush(n: usize, grow: f32, bend: f32) -> Vec<Point> {
    let sum: f32 = (0..n).map(|k| grow.powi(k as i32)).sum();
    let mut out = Vec::new();
    let mut x = 0.0;
    for k in 0..n {
        let w = grow.powi(k as i32) / sum;
        out.push(bent(x, 1.0, bend));
        x = if k + 1 == n { 1.0 } else { x + w };
        out.push(at(x, 0.0));
    }
    out
}

pub struct Ready {
    pub bank: &'static str,
    pub name: &'static str,
    pub make: fn() -> Vec<Point>,
}

const fn r(bank: &'static str, name: &'static str, make: fn() -> Vec<Point>) -> Ready {
    Ready { bank, name, make }
}

const PUMP: &str = "Pumps";
const GATE: &str = "Gates";
const BEAT: &str = "Rhythms";
const WAVE: &str = "Waves";
const LONG: &str = "Slopes";
const HIT: &str = "Strikes";

/// The banks of [`LIBRARY`], in its order.
pub const BANKS: &[&str] = &[PUMP, GATE, BEAT, WAVE, LONG, HIT];

pub const LIBRARY: &[Ready] = &[
    r(PUMP, "Classic", || vec![bent(0.0, 0.0, 0.25), at(0.55, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Tight", || vec![at(0.0, 0.0), bent(0.06, 0.0, 0.1), at(0.30, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Deep", || vec![at(0.0, 0.0), bent(0.12, 0.0, -0.35), at(0.80, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Full bar", || vec![bent(0.0, 0.0, -0.2), at(1.0, 1.0)]),
    r(PUMP, "Straight", || vec![at(0.0, 0.0), at(1.0, 1.0)]),
    r(PUMP, "Rounded", || vec![way(0.0, 0.0, 0.0, 1.0), at(0.7, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Early swell", || vec![bent(0.0, 0.0, 0.7), at(1.0, 1.0)]),
    r(PUMP, "Late swell", || vec![bent(0.0, 0.0, -0.75), at(1.0, 1.0)]),
    r(PUMP, "Snap", || vec![at(0.0, 0.0), at(0.10, 0.0), bent(0.10, 0.35, 0.5), at(0.22, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Only a dip", || vec![at(0.0, 0.45), way(0.05, 0.45, 0.0, 1.0), at(0.45, 1.0), at(1.0, 1.0)]),
    r(PUMP, "Before and after", || vec![way(0.0, 0.0, 0.2, 1.0), at(0.45, 1.0), bent(0.88, 1.0, -0.4), at(1.0, 0.0)]),
    r(PUMP, "Two kicks", || times(2, &[bent(0.0, 0.0, 0.2), at(0.6, 1.0), at(1.0, 1.0)])),
    r(PUMP, "One and three e", || {
        vec![bent(0.0, 0.0, 0.2), at(0.35, 1.0), at(0.6875, 1.0), bent(0.6875, 0.0, 0.2), at(0.95, 1.0), at(1.0, 1.0)]
    }),
    r(PUMP, "Four kicks", || times(4, &[bent(0.0, 0.0, 0.2), at(0.6, 1.0), at(1.0, 1.0)])),
    r(PUMP, "Four kicks, soft", || times(4, &[way(0.0, 0.25, 0.0, 1.0), at(0.75, 1.0), at(1.0, 1.0)])),
    r(PUMP, "Breath", || vec![way(0.0, 0.15, 0.0, 1.0), way(0.6, 1.0, 0.0, 1.0), at(1.0, 0.15)]),
    r(GATE, "Half", || steps("x", 0.5)),
    r(GATE, "Quarter", || steps("x", 0.25)),
    r(GATE, "Three quarters", || steps("x", 0.75)),
    r(GATE, "Second half", || steps(".x", 1.0)),
    r(GATE, "Two", || steps("xx", 0.5)),
    r(GATE, "Four", || steps("xxxx", 0.5)),
    r(GATE, "Eight", || steps("xxxxxxxx", 0.5)),
    r(GATE, "Eight, long", || steps("xxxxxxxx", 0.78)),
    r(GATE, "Sixteen", || steps("xxxxxxxxxxxxxxxx", 0.5)),
    r(GATE, "Sixteen, short", || steps("xxxxxxxxxxxxxxxx", 0.28)),
    r(GATE, "Three", || steps("xxx", 0.5)),
    r(GATE, "Six", || steps("xxxxxx", 0.5)),
    r(GATE, "Loud and soft", || steps("xoxoxoxo", 0.6)),
    r(GATE, "Round corners", || times(4, &[way(0.0, 0.0, 0.0, 1.0), at(0.12, 1.0), way(0.5, 1.0, 0.0, 1.0), at(0.62, 0.0), at(1.0, 0.0)])),
    r(GATE, "Closing doors", || {
        (0..8)
            .flat_map(|k| {
                let (x, w) = (k as f32 / 8.0, (0.95 - k as f32 * 0.11) / 8.0);
                [at(x, 0.0), at(x, 1.0), at(x + w, 1.0), at(x + w, 0.0)]
            })
            .chain([at(1.0, 0.0)])
            .skip(1)
            .collect()
    }),
    r(BEAT, "Three three two", || steps("x--x--x-", 0.8)),
    r(BEAT, "Offbeat", || steps(".x.x.x.x", 0.9)),
    r(BEAT, "Second and fourth", || steps("..x...x.", 1.0)),
    r(BEAT, "Clave", || steps("x..x..x...x.x...", 0.9)),
    r(BEAT, "Clave, turned round", || steps("..x.x...x..x..x.", 0.9)),
    r(BEAT, "Gallop", || steps("x.xxx.xxx.xxx.xx", 0.7)),
    r(BEAT, "Gallop back", || steps("xxx.xxx.xxx.xxx.", 0.7)),
    r(BEAT, "Trance", || steps("x.x.xx.x.xx.xxx.", 0.72)),
    r(BEAT, "Trance, rolling", || steps("x-x.xx.xx-x.x.xx", 0.8)),
    r(BEAT, "Broken", || steps("x--.x.x..xx.x..x", 0.85)),
    r(BEAT, "Dotted", || steps("x--x--x--x--x-x-", 0.75)),
    r(BEAT, "Bossa", || steps("x..x..x..x..x...", 0.9)),
    r(BEAT, "Pushed", || steps("x..xx..xx..xx.x.", 0.75)),
    r(BEAT, "Question, answer", || steps("x.x.x---x.x.xxxx", 0.65)),
    r(BEAT, "Five over", || steps("xxxxx", 0.6)),
    r(BEAT, "Shuffle", || steps("x.xx.xx.xx.x", 0.85)),
    r(BEAT, "Hole on the kick", || steps(".xxx.xxx.xxx.xxx", 1.0)),
    r(WAVE, "Sine", || vec![way(0.0, 1.0, 0.0, 1.0), way(0.5, 0.0, 0.0, 1.0), at(1.0, 1.0)]),
    r(WAVE, "Two sines", || times(2, &[way(0.0, 1.0, 0.0, 1.0), way(0.5, 0.0, 0.0, 1.0), at(1.0, 1.0)])),
    r(WAVE, "Four sines", || times(4, &[way(0.0, 1.0, 0.0, 1.0), way(0.5, 0.0, 0.0, 1.0), at(1.0, 1.0)])),
    r(WAVE, "Eight sines", || times(8, &[way(0.0, 1.0, 0.0, 1.0), way(0.5, 0.0, 0.0, 1.0), at(1.0, 1.0)])),
    r(WAVE, "Triangle", || vec![at(0.0, 0.0), at(0.5, 1.0), at(1.0, 0.0)]),
    r(WAVE, "Four triangles", || times(4, &[at(0.0, 0.0), at(0.5, 1.0), at(1.0, 0.0)])),
    r(WAVE, "Humps", || times(4, &[bent(0.0, 0.0, 0.6), bent(0.5, 1.0, -0.6), at(1.0, 0.0)])),
    r(WAVE, "Needles", || times(4, &[bent(0.0, 0.0, -0.7), bent(0.5, 1.0, 0.7), at(1.0, 0.0)])),
    r(WAVE, "Fins", || times(4, &[bent(0.0, 0.0, 0.5), at(0.8, 1.0), at(1.0, 0.0)])),
    r(WAVE, "Dying shake", || {
        vec![way(0.0, 1.0, 0.0, 4.0), way(0.25, 0.1, 0.0, 4.0), way(0.5, 0.85, 0.0, 4.0), way(0.75, 0.3, 0.0, 4.0), at(1.0, 0.6)]
    }),
    r(WAVE, "Tilted", || vec![way(0.0, 1.0, 0.0, 1.0), way(0.75, 0.0, 0.0, 1.0), at(1.0, 1.0)]),
    r(LONG, "Rise", || vec![at(0.0, 0.0), at(1.0, 1.0)]),
    r(LONG, "Fall", || vec![at(0.0, 1.0), at(1.0, 0.0)]),
    r(LONG, "Slow build", || vec![bent(0.0, 0.0, -0.6), at(1.0, 1.0)]),
    r(LONG, "Quick fade", || vec![bent(0.0, 1.0, 0.6), at(1.0, 0.0)]),
    r(LONG, "Mountain", || vec![way(0.0, 0.0, 0.0, 1.0), way(0.5, 1.0, 0.0, 1.0), at(1.0, 0.0)]),
    r(LONG, "Valley", || vec![way(0.0, 1.0, 0.0, 1.0), way(0.5, 0.0, 0.0, 1.0), at(1.0, 1.0)]),
    r(LONG, "Four stairs up", || vec![way(0.0, 0.0, -0.714, 2.0), at(1.0, 1.0)]),
    r(LONG, "Eight stairs up", || vec![way(0.0, 0.0, -0.143, 2.0), at(1.0, 1.0)]),
    r(LONG, "Eight stairs down", || vec![way(0.0, 1.0, -0.143, 2.0), at(1.0, 0.0)]),
    r(LONG, "Sixteen stairs up", || vec![way(0.0, 0.0, 1.0, 2.0), at(1.0, 1.0)]),
    r(LONG, "Build and drop", || vec![bent(0.0, 0.1, -0.4), at(0.75, 1.0), at(0.75, 0.0), at(1.0, 0.0)]),
    r(LONG, "Open", || vec![at(0.0, 1.0), at(1.0, 1.0)]),
    r(LONG, "Middle", || vec![at(0.0, 0.5), at(1.0, 0.5)]),
    r(LONG, "Closed", || vec![at(0.0, 0.0), at(1.0, 0.0)]),
    r(HIT, "One pluck", || plucks("x", 0.6)),
    r(HIT, "Two plucks", || plucks("xx", 0.6)),
    r(HIT, "Four plucks", || plucks("xxxx", 0.6)),
    r(HIT, "Eight plucks", || plucks("xxxxxxxx", 0.55)),
    r(HIT, "Sixteen plucks", || plucks("xxxxxxxxxxxxxxxx", 0.4)),
    r(HIT, "Plucked three three two", || plucks("x--x--x-", 0.5)),
    r(HIT, "Accents", || plucks("xooxooxo", 0.45)),
    r(HIT, "Backwards", || times(4, &[bent(0.0, 0.0, -0.6), at(0.97, 1.0), at(1.0, 0.0)])),
    r(HIT, "Backwards, once", || vec![bent(0.0, 0.0, -0.7), at(0.98, 1.0), at(1.0, 0.0)]),
    r(HIT, "Faster", || rush(9, 0.78, 0.35)),
    r(HIT, "Slower", || rush(9, 1.28, 0.35)),
    r(HIT, "Roll at the end", || plucks("x---x---x---xxxx", 0.35)),
    r(HIT, "Echoes", || (0..8).flat_map(|k| [bent(k as f32 / 8.0, 0.72f32.powi(k), 0.5), at((k + 1) as f32 / 8.0, 0.0)]).collect()),
    r(HIT, "Hit and hold", || vec![bent(0.0, 1.0, 0.6), at(0.25, 0.45), at(0.85, 0.45), at(1.0, 0.0)]),
];

/// The curve of the library with this name, or a flat one.
pub fn ready(name: &str) -> Vec<Point> {
    LIBRARY.iter().find(|r| r.name == name).map_or_else(|| vec![at(0.0, 1.0), at(1.0, 1.0)], |r| (r.make)())
}

/// The table of a curve of the library, for presets.
pub fn table(name: &str) -> Vec<f32> {
    debug_assert!(LIBRARY.iter().any(|r| r.name == name), "there is no curve {name:?}");
    write(&ready(name))
}

/// The same curve upside down.
pub fn flipped(points: &[Point]) -> Vec<Point> {
    points.iter().map(|p| Point { y: 1.0 - p.y, ..*p }).collect()
}

/// The same curve from its end to its start.
pub fn mirrored(points: &[Point]) -> Vec<Point> {
    let n = points.len();
    (0..n)
        .map(|k| {
            let p = points[n - 1 - k];
            // The way that starts at a point becomes the way that ends there.
            let (bend, kind) = if k + 1 < n { (points[n - 2 - k].bend, points[n - 2 - k].kind) } else { (0.0, 0.0) };
            let bend = if kind < 1.5 { -bend } else { bend };
            Point { x: 1.0 - p.x, y: p.y, bend, kind }
        })
        .collect()
}

/// Moves everything to the side; what falls out comes in again at the other end.
pub fn turned(points: &[Point], by: f32) -> Vec<Point> {
    let by = by.rem_euclid(1.0);
    if by < 1e-5 {
        return points.to_vec();
    }
    let cut = 1.0 - by;
    // The point where the curve is cut gets a place of its own. If the curve jumps there, one
    // side of the jump becomes the end and the other one the start.
    let y = Curve::new(points).at(cut);
    let end = points.iter().find(|p| (p.x - cut).abs() < 1e-5).map_or(y, |p| p.y);
    let start = points.iter().rposition(|p| (p.x - cut).abs() < 1e-5);
    let (mut head, mut tail): (Vec<Point>, Vec<Point>) = (Vec::new(), Vec::new());
    for (k, p) in points.iter().enumerate() {
        if p.x < cut - 1e-5 {
            tail.push(Point { x: p.x + by, ..*p });
        } else if start.is_none_or(|s| k >= s) {
            head.push(Point { x: (p.x - cut).max(0.0), ..*p });
        }
    }
    if head.first().is_none_or(|p| p.x > 1e-5) {
        let before = tail.last().copied().unwrap_or_default();
        head.insert(0, Point { x: 0.0, y, bend: before.bend, kind: before.kind });
    }
    tail.push(at(1.0, end));
    let mut out = head;
    out.extend(tail);
    if out.len() > POINTS {
        return points.to_vec();
    }
    tidy(out)
}

/// Twice as fast, two times in a row.
pub fn doubled(points: &[Point]) -> Vec<Point> {
    let out = tidy(times(2, points));
    if out.len() > POINTS { points.to_vec() } else { out }
}

/// The first half over the whole length.
pub fn halved(points: &[Point]) -> Vec<Point> {
    let y = Curve::new(points).at(0.5);
    let mut out: Vec<Point> = points.iter().filter(|p| p.x < 0.5 - 1e-5).map(|p| Point { x: p.x * 2.0, ..*p }).collect();
    out.push(at(1.0, y));
    out
}

/// A new curve by chance that fits the grid.
pub fn chance(seed: u32, grid: usize) -> Vec<Point> {
    let mut rng = wright_dsp::Rng::new(seed);
    for _ in 0..8 {
        rng.bits();
    }
    let n = grid.clamp(2, 16);
    let style = (rng.unit() * 4.0) as usize;
    let mut out = Vec::new();
    let mut k = 0;
    while k < n {
        let len = (1 + (rng.unit() * 2.6) as usize).min(n - k);
        let (a, b) = (k as f32 / n as f32, (k + len) as f32 / n as f32);
        let top = 0.35 + 0.65 * rng.unit();
        match style {
            0 => out.extend(if rng.unit() < 0.35 { [at(a, 0.0), at(b, 0.0)] } else { [at(a, top), at(b, top)] }),
            1 => out.extend([bent(a, top, 0.2 + 0.5 * rng.unit()), at(b, 0.0)]),
            2 => out.extend([bent(a, 0.0, 0.8 * rng.both()), at(b, top)]),
            _ => out.push(way(a, rng.unit(), 0.0, 1.0)),
        }
        k += len;
    }
    let y = if style == 3 { out[0].y } else { out.last().map_or(1.0, |p| p.y) };
    out.push(at(1.0, y));
    tidy(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ready_curve_is_sound() {
        for r in LIBRARY {
            let p = (r.make)();
            assert!((2..=POINTS).contains(&p.len()), "{}: {} points", r.name, p.len());
            assert!(p[0].x == 0.0 && p[p.len() - 1].x == 1.0, "{}: {:?}", r.name, p);
            assert!(p.windows(2).all(|w| w[0].x <= w[1].x), "{}: {:?}", r.name, p);
            assert!(p.iter().all(|q| (0.0..=1.0).contains(&q.y) && q.bend.abs() <= 1.0), "{}", r.name);
            assert_eq!(points(&write(&p)), p, "{}", r.name);
            assert!(BANKS.contains(&r.bank));
            assert_eq!(LIBRARY.iter().filter(|q| q.name == r.name).count(), 1, "{} is there twice", r.name);
        }
        assert!(LIBRARY.len() >= 80, "{}", LIBRARY.len());
    }

    #[test]
    fn a_curve_goes_through_its_points() {
        let p = vec![bent(0.0, 0.2, 0.7), way(0.3, 0.9, 0.0, 1.0), at(0.6, 0.1), at(0.6, 1.0), at(1.0, 0.5)];
        let mut c = Curve::new(&p);
        assert!((c.at(0.0) - 0.2).abs() < 1e-6);
        assert!((c.at(0.3) - 0.9).abs() < 1e-5);
        assert!((c.at(0.5999) - 0.1).abs() < 1e-2);
        assert_eq!(c.at(0.6), 1.0);
        assert!((c.at(0.8) - 0.75).abs() < 1e-5);
        // Going back works as well.
        assert!((c.at(0.0) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn turning_and_mirroring_keep_the_shape() {
        for r in LIBRARY {
            let p = (r.make)();
            if p.len() > POINTS - 4 {
                continue;
            }
            let (mut a, mut b) = (Curve::new(&p), Curve::new(&turned(&p, 0.25)));
            let (mut wrong, mut other_way) = (0, 0);
            let mut m = Curve::new(&mirrored(&p));
            for k in 0..400 {
                // Never on a jump of the curves, which lie on halves of this grid: there either side is right.
                let x = (k as f32 + 0.37) / 400.0;
                let y = a.at(x);
                // A way that is cut in two bends a little differently.
                wrong += ((y - b.at((x + 0.25).fract())).abs() > 0.02) as usize;
                other_way += ((y - m.at(1.0 - x)).abs() > 2e-3) as usize;
            }
            assert!(r.name.contains("tair") || other_way == 0, "{} mirrored: {other_way}", r.name);
            if steady(&p, 0.75) {
                assert!(wrong < 8, "{} turned: {wrong}", r.name);
            }
        }
    }

    /// Whether the cut goes through a straight part.
    fn steady(p: &[Point], cut: f32) -> bool {
        p.iter().any(|q| (q.x - cut).abs() < 1e-4)
            || p.windows(2).any(|w| w[0].x < cut && w[1].x > cut && w[0].bend == 0.0 && w[0].kind == 0.0)
    }
}

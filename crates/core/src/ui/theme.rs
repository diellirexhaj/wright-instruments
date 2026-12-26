//! How a plugin looks. Every one has its own colours, material, letters and knobs.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;
use std::{env, fs};
use wright_dsp::store::Pool;

pub const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Letters. All but the first two and the pixels come from the system, with a fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Sans,
    Light,
    Serif,
    Mono,
    /// Heavy and narrow, for posters and drum machines.
    Poster,
    Typewriter,
    /// Friendly round letters.
    Round,
    /// Five by seven dots, drawn by this program.
    Pixel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    /// A coloured arc around a flat disc.
    Arc,
    /// Turned aluminium with a line.
    Metal,
    /// Black, ribbed, with a silver cap.
    Studio,
    /// Bakelite with a pointer.
    Chicken,
    /// Ivory with a gold centre.
    Cream,
    /// A ring of light.
    Neon,
    /// Fifteen little lamps around a dark cap.
    Lamps,
    /// Blocks.
    Pixel,
    /// A thin circle with a dot.
    Dot,
    /// Turned wood.
    Wood,
    /// Drawn with a pencil.
    Sketch,
    /// Coloured plastic with a white line.
    Plastic,
    /// Glass, soft highlights.
    Glass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    Flat,
    /// Lighter at the top.
    Sheen,
    Wood,
    Brushed,
    Tolex,
    Paper,
    Hammered,
    Felt,
    Carbon,
    /// Fine lines like on graph paper.
    Grid,
    Checker,
    Stars,
    Marble,
    Tweed,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Window behind everything.
    pub back: Color32,
    /// Boxes on it.
    pub panel: Color32,
    pub ink: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub second: Color32,
    pub line: Color32,
    /// Displays.
    pub glass: Color32,
    /// Colour of the knobs where the style leaves it open.
    pub cap: Color32,
    pub knob: Knob,
    pub surface: Surface,
    pub text: Face,
    pub title: Face,
    pub round: f32,
}

impl Theme {
    pub const fn new(back: u32, panel: u32, ink: u32, accent: u32) -> Self {
        Self {
            back: rgb(back),
            panel: rgb(panel),
            ink: rgb(ink),
            dim: half(ink, panel),
            accent: rgb(accent),
            second: rgb(accent),
            line: third(ink, panel),
            glass: rgb(0x0d1012),
            cap: rgb(0x2a2c30),
            knob: Knob::Arc,
            surface: Surface::Flat,
            text: Face::Sans,
            title: Face::Light,
            round: 6.0,
        }
    }

    pub const fn second(mut self, hex: u32) -> Self {
        self.second = rgb(hex);
        self
    }
    pub const fn glass(mut self, hex: u32) -> Self {
        self.glass = rgb(hex);
        self
    }
    pub const fn dim(mut self, hex: u32) -> Self {
        self.dim = rgb(hex);
        self
    }
    pub const fn line(mut self, hex: u32) -> Self {
        self.line = rgb(hex);
        self
    }
    pub const fn knob(mut self, knob: Knob, cap: u32) -> Self {
        self.knob = knob;
        self.cap = rgb(cap);
        self
    }
    pub const fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }
    pub const fn faces(mut self, text: Face, title: Face) -> Self {
        self.text = text;
        self.title = title;
        self
    }
    pub const fn round(mut self, round: f32) -> Self {
        self.round = round;
        self
    }

    pub fn is_dark(&self) -> bool {
        light(self.back) < 0.45
    }

    /// The same with quiet letters that one can still read: at least 4.5 to 1 on the panels.
    pub(super) fn readable(mut self) -> Self {
        let clear_on_back = contrast(self.ink, self.back) > 4.5;
        for _ in 0..12 {
            if contrast(self.dim, self.panel) >= 4.5 || !clear_on_back || contrast(self.ink, self.panel) < 5.0 {
                break;
            }
            self.dim = between(self.dim, self.ink, 0.12);
        }
        self
    }
}

const fn blend(a: u32, b: u32, part: u32) -> Color32 {
    Color32::from_rgb(channel(a, b, part, 16), channel(a, b, part, 8), channel(a, b, part, 0))
}
const fn channel(a: u32, b: u32, part: u32, shift: u32) -> u8 {
    (((a >> shift & 255) * part + (b >> shift & 255) * (100 - part)) / 100) as u8
}
const fn half(a: u32, b: u32) -> Color32 {
    blend(a, b, 62)
}
const fn third(a: u32, b: u32) -> Color32 {
    blend(a, b, 18)
}

pub fn light(c: Color32) -> f32 {
    (0.3 * c.r() as f32 + 0.59 * c.g() as f32 + 0.11 * c.b() as f32) / 255.0
}

/// How well one can read letters of this colour on the other one: 1 is not at all, 21 is black on
/// white. Small letters need 4.5.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let bright = |c: Color32| {
        let [r, g, b] = [c.r(), c.g(), c.b()].map(|x| (x as f32 / 255.0).powf(2.2));
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (a, b) = (bright(a), bright(b));
    a.max(b) / a.min(b)
}

/// Between two colours.
pub fn between(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Lighter for positive amounts, darker for negative ones.
pub fn shade(c: Color32, amount: f32) -> Color32 {
    between(c, if amount > 0.0 { Color32::WHITE } else { Color32::BLACK }, amount.abs())
}

pub fn clear(c: Color32, alpha: f32) -> Color32 {
    c.gamma_multiply(alpha.clamp(0.0, 1.0))
}

fn family(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

impl Face {
    pub fn font(self, size: f32) -> FontId {
        let (name, scale) = match self {
            Face::Sans | Face::Pixel => return FontId::proportional(size),
            Face::Light => ("light", 1.0),
            Face::Serif => ("serif", 1.0),
            Face::Mono => return FontId::monospace(size * 0.96),
            Face::Poster => ("poster", 1.04),
            Face::Typewriter => ("typewriter", 1.0),
            Face::Round => ("round", 1.0),
        };
        FontId::new(size * scale, family(name))
    }
}

/// The first of these files that the system has, or the letters that are built in. All windows that
/// are open read the same ones.
fn system(files: &'static [&'static str]) -> Arc<FontData> {
    static ALL: Pool<&str, FontData> = Pool::new();
    let inter = || FontData::from_static(include_bytes!("../../assets/fonts/Inter-Medium.ttf"));
    ALL.get(files[0], || read(files).unwrap_or_else(inter))
}

fn read(files: &[&str]) -> Option<FontData> {
    let windows = env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let places = [
        format!("{windows}\\Fonts"),
        "/System/Library/Fonts/Supplemental".into(),
        "/System/Library/Fonts".into(),
        "/Library/Fonts".into(),
        "/usr/share/fonts/truetype/dejavu".into(),
        "/usr/share/fonts/TTF".into(),
        "/usr/share/fonts/dejavu-sans-fonts".into(),
        "/usr/share/fonts/truetype/liberation".into(),
    ];
    let paths = files.iter().flat_map(|f| places.iter().map(move |p| format!("{p}/{f}")));
    paths.into_iter().find_map(|p| fs::read(p).ok()).map(FontData::from_owned)
}

pub fn fonts() -> FontDefinitions {
    let mut all = FontDefinitions::empty();
    let mut add = |name: &str, family: FontFamily, data: Arc<FontData>, more: &[&str]| {
        all.font_data.insert(name.to_owned(), data);
        all.families.insert(family, std::iter::once(name).chain(more.iter().copied()).map(str::to_owned).collect());
    };
    add("Inter", FontFamily::Proportional, FontData::from_static(include_bytes!("../../assets/fonts/Inter-Regular.ttf")).into(), &[]);
    add("Medium", family("medium"), FontData::from_static(include_bytes!("../../assets/fonts/Inter-Medium.ttf")).into(), &["Inter"]);
    add("Light", family("light"), FontData::from_static(include_bytes!("../../assets/fonts/InterDisplay-Light.ttf")).into(), &["Inter"]);
    let mut from = |name: &str, fam: FontFamily, files: &'static [&'static str]| add(name, fam, system(files), &["Inter"]);
    from("Serif", family("serif"), &["georgia.ttf", "Georgia.ttf", "DejaVuSerif.ttf", "LiberationSerif-Regular.ttf"]);
    from("Mono", FontFamily::Monospace, &["consola.ttf", "Courier New.ttf", "DejaVuSansMono.ttf", "LiberationMono-Regular.ttf"]);
    from("Poster", family("poster"), &["impact.ttf", "Impact.ttf", "DejaVuSansCondensed-Bold.ttf", "LiberationSansNarrow-Bold.ttf"]);
    from("Typewriter", family("typewriter"), &["cour.ttf", "Courier New.ttf", "LiberationMono-Regular.ttf", "DejaVuSansMono.ttf"]);
    from("Round", family("round"), &["trebuc.ttf", "Trebuchet MS.ttf", "DejaVuSans.ttf"]);
    all
}

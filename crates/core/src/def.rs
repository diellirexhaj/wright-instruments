//! What a parameter is: its name, its range and how it is written.

use std::ops::Index;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    None,
    Percent,
    Db,
    Hz,
    Seconds,
    Semitones,
    Cents,
    Whole,
    Ratio,
    Degrees,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Line,
    /// Equal turns multiply.
    Log,
    /// Fine at the start, for times and depths that may be zero.
    Square,
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Num {
        min: f32,
        max: f32,
        default: f32,
        curve: Curve,
        unit: Unit,
    },
    Pick {
        names: &'static [&'static str],
        default: usize,
    },
    Switch(bool),
    /// Any other parameter of the plugin, 0 is none.
    Target,
}

#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub page: &'static str,
    pub kind: Kind,
    /// Belongs to the player and not to the sound: presets leave it alone.
    pub personal: bool,
}

impl Def {
    const fn new(id: &'static str, name: &'static str, kind: Kind) -> Self {
        Self { id, name, page: "", kind, personal: false }
    }

    pub const fn num(id: &'static str, name: &'static str, min: f32, max: f32, default: f32, unit: Unit) -> Self {
        Self::new(id, name, Kind::Num { min, max, default, curve: Curve::Line, unit })
    }

    /// 0 to 100 %.
    pub const fn pct(id: &'static str, name: &'static str, default: f32) -> Self {
        Self::num(id, name, 0.0, 1.0, default, Unit::Percent)
    }

    /// -100 to 100 %.
    pub const fn both(id: &'static str, name: &'static str, default: f32) -> Self {
        Self::num(id, name, -1.0, 1.0, default, Unit::Percent)
    }

    pub const fn db(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::num(id, name, min, max, default, Unit::Db)
    }

    pub const fn hz(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::new(id, name, Kind::Num { min, max, default, curve: Curve::Log, unit: Unit::Hz })
    }

    pub const fn secs(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::new(id, name, Kind::Num { min, max, default, curve: if min > 0.0 { Curve::Log } else { Curve::Square }, unit: Unit::Seconds })
    }

    pub const fn semi(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::num(id, name, min, max, default, Unit::Semitones)
    }

    pub const fn cents(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::num(id, name, min, max, default, Unit::Cents)
    }

    pub const fn whole(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::num(id, name, min, max, default, Unit::Whole)
    }

    pub const fn pick(id: &'static str, name: &'static str, names: &'static [&'static str], default: usize) -> Self {
        Self::new(id, name, Kind::Pick { names, default })
    }

    pub const fn switch(id: &'static str, name: &'static str, default: bool) -> Self {
        Self::new(id, name, Kind::Switch(default))
    }

    pub const fn target(id: &'static str, name: &'static str) -> Self {
        Self::new(id, name, Kind::Target)
    }

    pub const fn on_page(mut self, page: &'static str) -> Self {
        self.page = page;
        self
    }

    pub const fn personal(mut self) -> Self {
        self.personal = true;
        self
    }

    pub const fn curved(mut self, to: Curve) -> Self {
        if let Kind::Num { min, max, default, unit, .. } = self.kind {
            self.kind = Kind::Num { min, max, default, curve: to, unit };
        }
        self
    }

    pub fn unit(&self) -> Option<Unit> {
        if let Kind::Num { unit, .. } = self.kind { Some(unit) } else { None }
    }

    pub fn is_num(&self) -> bool {
        matches!(self.kind, Kind::Num { .. })
    }

    pub fn default(&self) -> f32 {
        match self.kind {
            Kind::Num { default, .. } => default,
            Kind::Pick { default, .. } => default as f32,
            Kind::Switch(on) => on as u8 as f32,
            Kind::Target => 0.0,
        }
    }

    /// Number of steps between the ends, 0 for a smooth control.
    pub fn steps(&self, all: usize) -> usize {
        match self.kind {
            Kind::Num { min, max, unit: Unit::Whole, .. } => (max - min) as usize,
            Kind::Num { .. } => 0,
            Kind::Pick { names, .. } => names.len() - 1,
            Kind::Switch(_) => 1,
            Kind::Target => all,
        }
    }

    /// From the 0 to 1 of the host to the value the sound works with.
    pub fn plain(&self, norm: f32, all: usize) -> f32 {
        let t = norm.clamp(0.0, 1.0);
        match self.kind {
            Kind::Num { min, max, curve, unit, .. } => {
                let v = match curve {
                    Curve::Line => min + (max - min) * t,
                    Curve::Log => min * (max / min).powf(t),
                    Curve::Square => min + (max - min) * t * t,
                };
                if unit == Unit::Whole { v.round() } else { v }
            }
            _ => (t * self.steps(all) as f32).round(),
        }
    }

    pub fn norm(&self, plain: f32, all: usize) -> f32 {
        match self.kind {
            Kind::Num { min, max, curve, .. } => match curve {
                Curve::Line => (plain - min) / (max - min),
                Curve::Log => (plain.max(min) / min).ln() / (max / min).ln(),
                Curve::Square => ((plain - min) / (max - min)).max(0.0).sqrt(),
            },
            _ => plain / self.steps(all).max(1) as f32,
        }
        .clamp(0.0, 1.0)
    }

    /// The value as a person writes it.
    pub fn text(&self, v: f32, all: &[Def]) -> String {
        match self.kind {
            Kind::Num { min, unit, .. } => match unit {
                Unit::None => format!("{v:.2}"),
                Unit::Percent if min < 0.0 => format!("{:+.0} %", v * 100.0).replace("+0 ", "0 ").replace("-0 ", "0 "),
                Unit::Percent => format!("{:.0} %", v * 100.0),
                Unit::Db if v <= -59.9 => "off".into(),
                Unit::Db if min >= 0.0 => format!("{v:.1} dB"),
                Unit::Db => format!("{v:+.1} dB").replace("+0.0", "0.0").replace("-0.0", "0.0"),
                Unit::Hz if v >= 1000.0 => format!("{:.2} kHz", v / 1000.0),
                Unit::Hz if v >= 30.0 => format!("{v:.0} Hz"),
                Unit::Hz => format!("{v:.2} Hz"),
                Unit::Seconds if v < 0.0995 => format!("{:.1} ms", v * 1000.0),
                Unit::Seconds if v < 0.9995 => format!("{:.0} ms", v * 1000.0),
                Unit::Seconds => format!("{v:.2} s"),
                Unit::Semitones => format!("{v:+.1} st").replace("+0.0", "0").replace("-0.0", "0").replace(".0 ", " "),
                Unit::Cents => format!("{v:+.1} ct").replace("+0.0", "0.0").replace("-0.0", "0.0"),
                Unit::Whole => format!("{v:.0}"),
                Unit::Ratio if v >= 99.5 => "∞ : 1".into(),
                Unit::Ratio => format!("{v:.1} : 1"),
                Unit::Degrees => format!("{v:.0}°"),
            },
            Kind::Pick { names, .. } => names[(v as usize).min(names.len() - 1)].into(),
            Kind::Switch(_) => if v > 0.5 { "on" } else { "off" }.into(),
            Kind::Target => match (v as usize).checked_sub(1).and_then(|k| all.get(k)) {
                Some(d) if d.page.is_empty() => d.name.into(),
                Some(d) => format!("{}: {}", d.page, d.name),
                None => "nothing".into(),
            },
        }
    }

    /// Understands what somebody types: "2k", "350 ms", "-6 dB", a name.
    pub fn parse(&self, text: &str, all: usize) -> Option<f32> {
        let low = text.trim().to_lowercase().replace(',', ".");
        if let Kind::Pick { names, .. } = self.kind {
            return names.iter().position(|n| n.to_lowercase() == low).map(|k| k as f32);
        }
        if let Kind::Switch(_) = self.kind {
            return Some(matches!(low.as_str(), "on" | "1" | "yes" | "true") as u8 as f32);
        }
        let end = low.find(|c: char| !(c.is_ascii_digit() || "+-.".contains(c))).unwrap_or(low.len());
        let mut v: f32 = low[..end].parse().ok()?;
        let rest = low[end..].trim();
        if let Kind::Num { unit, .. } = self.kind {
            match unit {
                Unit::Percent => v /= 100.0,
                Unit::Hz if rest.starts_with('k') => v *= 1000.0,
                Unit::Seconds if rest.starts_with("ms") => v /= 1000.0,
                _ => {}
            }
        }
        Some(self.plain(self.norm(v, all), all))
    }
}

/// The current value of every parameter, in the order of the definitions.
#[derive(Clone, Debug, Default)]
pub struct Values(pub Vec<f32>);

impl Values {
    pub fn on(&self, p: impl Into<usize>) -> bool {
        self.0[p.into()] > 0.5
    }

    pub fn pick(&self, p: impl Into<usize>) -> usize {
        self.0[p.into()] as usize
    }

    /// The parameter `k` places after `p`, for rows of equal ones.
    pub fn nth(&self, p: impl Into<usize>, k: usize) -> f32 {
        self.0[p.into() + k]
    }
}

impl Index<usize> for Values {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        &self.0[i]
    }
}

/// Declares the parameters of a plugin: an enum to read them with and the list `DEFS`.
#[macro_export]
macro_rules! params {
    ($P:ident { $( $page:literal { $( $name:ident = $def:expr ),* $(,)? } )* }) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum $P { $( $( $name ),* ),* }
        pub const DEFS: &[$crate::Def] = &[ $( $( $def.on_page($page) ),* ),* ];
        impl From<$P> for usize {
            fn from(p: $P) -> usize { p as usize }
        }
        impl std::ops::Index<$P> for $crate::Values {
            type Output = f32;
            #[inline]
            fn index(&self, p: $P) -> &f32 { &self.0[p as usize] }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_survive_the_way_through_the_host() {
        for d in [
            Def::hz("a", "A", 20.0, 20_000.0, 1000.0),
            Def::secs("b", "B", 0.0, 4.0, 0.3),
            Def::db("c", "C", -60.0, 12.0, -3.0),
            Def::whole("d", "D", 1.0, 16.0, 7.0),
            Def::pick("e", "E", &["x", "y", "z"], 1),
        ] {
            let v = d.default();
            assert!((d.plain(d.norm(v, 9), 9) - v).abs() < 1e-3 * v.abs().max(1.0), "{}", d.id);
            let typed = d.parse(&d.text(v, &[]), 9).unwrap();
            assert!((typed - v).abs() < 0.01 * v.abs().max(1.0), "{}: {typed}", d.id);
        }
    }
}

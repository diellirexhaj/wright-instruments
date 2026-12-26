//! All plugins of the suite, in the groups of the gallery.

use wright_core::{Family, Spec};

pub struct Group {
    pub name: &'static str,
    /// One line below the name.
    pub about: &'static str,
    pub all: &'static [&'static Spec],
}

const GROUPS: &[Group] = &[
    #[cfg(feature = "keys")]
    Group { name: "Keys", about: "Pianos, electric pianos and organs", all: wright_keys::ALL },
    #[cfg(feature = "synths")]
    Group { name: "Synthesizers", about: "Sounds that no instrument of wood or wire can make", all: wright_synths::ALL },
    #[cfg(feature = "plucked")]
    Group { name: "Plucked and struck", about: "Guitars, basses, harps and mallets", all: wright_plucked::ALL },
    #[cfg(feature = "bows")]
    Group { name: "Bows, winds and voices", about: "Everything that is played with a bow or with breath", all: wright_bows::ALL },
    #[cfg(feature = "drums")]
    Group { name: "Drums", about: "Kits, machines and percussion", all: wright_drums::ALL },
    #[cfg(feature = "moves")]
    Group { name: "Moments", about: "What happens between the parts of a song", all: wright_moves::ALL },
    #[cfg(feature = "voices")]
    Group { name: "Chants", about: "Chops, shouts and crowds for beats", all: wright_voices::ALL },
    #[cfg(feature = "haze")]
    Group { name: "Haze", about: "Clouds made of what you play", all: wright_haze::ALL },
    #[cfg(feature = "rhythm")]
    Group { name: "Amps and rhythm", about: "Amplifiers, and effects that move with the beat", all: wright_rhythm::ALL },
    #[cfg(feature = "space")]
    Group { name: "Space and colour", about: "Echoes, rooms and tape", all: wright_space::ALL },
    #[cfg(feature = "voice")]
    Group { name: "Voice and pitch", about: "For singers, and for everything that has a melody", all: wright_voice::ALL },
    #[cfg(feature = "mix")]
    Group { name: "Mixing", about: "Balance, loudness and tone", all: wright_mix::ALL },
    #[cfg(feature = "polish")]
    Group { name: "Cleaning and shaping", about: "Takes away what disturbs and brings out what matters", all: wright_polish::ALL },
];

#[cfg(feature = "pictures")]
static MORE: std::sync::OnceLock<Vec<Group>> = std::sync::OnceLock::new();

/// Fills the gallery up for a picture of how it looks when it is full.
#[cfg(feature = "pictures")]
pub fn pretend(groups: Vec<Group>) {
    let _ = MORE.set(groups);
}

pub fn groups() -> &'static [Group] {
    #[cfg(feature = "pictures")]
    if let Some(more) = MORE.get() {
        return more;
    }
    GROUPS
}

pub fn all() -> impl Iterator<Item = &'static Spec> {
    groups().iter().flat_map(|g| g.all.iter().copied())
}

/// Finds a plugin by its id, or by its name as a person writes it.
pub fn find(name: &str) -> Option<&'static Spec> {
    let same = |s: &&Spec| s.id == name || s.name.eq_ignore_ascii_case(name);
    all().find(same)
}

/// The plugins of a family that match all words, in their groups. Empty groups are left out.
pub fn search(family: Family, text: &str) -> Vec<(&'static Group, Vec<&'static Spec>)> {
    let words: Vec<String> = text.to_lowercase().split_whitespace().map(str::to_owned).collect();
    let fits = |g: &Group, s: &Spec| {
        let about = format!("{} {} {}", s.name, s.tagline, g.name).to_lowercase();
        s.family == family && words.iter().all(|w| about.contains(w))
    };
    let groups = groups().iter().map(|g| (g, g.all.iter().copied().filter(|s| fits(g, s)).collect::<Vec<_>>()));
    groups.filter(|g| !g.1.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plugin_is_there_once_and_can_be_found() {
        for s in all() {
            assert_eq!(all().filter(|t| t.id == s.id || t.name == s.name || t.class() == s.class()).count(), 1, "{}", s.name);
            assert_eq!(find(s.id).unwrap().id, s.id);
            assert_eq!(find(&s.name.to_uppercase()).unwrap().id, s.id);
            let found = search(s.family, s.name);
            assert!(found.iter().any(|g| g.1.iter().any(|t| t.id == s.id)), "{}", s.name);
        }
        assert!(find("nothing like that").is_none());
        assert!(search(Family::Instrument, "nothing like that").is_empty());
    }
}

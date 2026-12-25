//! The way of the sound through the lanes. It is kept as a table and not as parameters: movements
//! and controllers remember a parameter by its place in the list, so new ones would move them.

use super::grid::{ALL, ECHO, GATE, ROOM};

pub const LINKS: usize = 8;
/// Name of the table. Without it the chain is the usual one.
pub const CHAIN: &str = "chain";
/// Length of the table: the links, and whether echo and room follow each other.
pub const NUMBERS: usize = LINKS + 1;

/// The six lanes that cut the tape are one link, because only one of them plays at a time. Every
/// lane after them has a link of its own.
pub const CUTS: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chain {
    pub links: [usize; LINKS],
    /// Echo and room that stand next to each other hear the same sound. With this the second one
    /// hears the first one, too.
    pub through: bool,
}

pub const USUAL: Chain = Chain { links: [0, 1, 2, 3, 4, 5, 6, 7], through: false };

/// The link that a lane belongs to.
pub const fn link(lane: usize) -> usize {
    (lane + 1).saturating_sub(GATE)
}

/// The lane of a link behind the cuts.
pub const fn lane(link: usize) -> usize {
    link + GATE - 1
}

pub fn name(link: usize) -> &'static str {
    if link == CUTS { "Cuts" } else { ALL[lane(link)].name }
}

impl Chain {
    /// Reads a table. Whatever does not have every link once counts as the usual chain.
    pub fn read(t: &[f32]) -> Self {
        let mut links = USUAL.links;
        let mut seen = 0u32;
        for (to, x) in links.iter_mut().zip(t) {
            *to = (*x).clamp(0.0, LINKS as f32) as usize;
            seen |= 1 << *to;
        }
        if t.len() >= LINKS && seen == (1 << LINKS) - 1 { Self { links, through: t.get(LINKS).is_some_and(|x| *x > 0.5) } } else { USUAL }
    }

    pub fn write(&self) -> Vec<f32> {
        self.links.iter().map(|k| *k as f32).chain([self.through as u8 as f32]).collect()
    }

    /// Takes the link at one place out and puts it in at another.
    pub fn moved(&self, from: usize, to: usize) -> Self {
        let mut out = *self;
        if from < to {
            out.links[from..=to].rotate_left(1);
        } else {
            out.links[to..=from].rotate_right(1);
        }
        out
    }

    pub fn place(&self, link: usize) -> usize {
        self.links.iter().position(|k| *k == link).unwrap_or(0)
    }

    /// How many of `what` stand before a link.
    pub fn before(&self, link: usize, what: &[usize]) -> usize {
        self.links[..self.place(link)].iter().filter(|k| what.contains(k)).count()
    }

    /// The place of the first one if echo and room are neighbours.
    pub fn joint(&self) -> Option<usize> {
        let (a, b) = (self.place(link(ECHO)), self.place(link(ROOM)));
        (a.abs_diff(b) == 1).then_some(a.min(b))
    }
}

/// For the list of sounds: these links come first, the others follow in the usual way.
pub fn led_by(first: &[&str]) -> Chain {
    let mut c = USUAL;
    for (k, word) in first.iter().enumerate() {
        let at = c.links.iter().position(|l| name(*l) == *word).expect("the name of a link");
        c = c.moved(at, k);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glitch::grid::{LANES, PITCH, STUTTER, TIMES};

    #[test]
    fn a_broken_table_is_the_usual_chain() {
        for t in [vec![], vec![0.0; 9], vec![1.0, 0.0], vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 9.0], vec![f32::NAN; 9]] {
            assert_eq!(Chain::read(&t), USUAL, "{t:?}");
        }
        let c = Chain { links: [7, 2, 0, 1, 3, 6, 5, 4], through: true };
        assert_eq!(Chain::read(&c.write()), c);
        assert!(!Chain::read(&c.write()[..LINKS]).through);
    }

    #[test]
    fn links_are_moved_and_named() {
        assert_eq!(USUAL.moved(7, 0).links, [7, 0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(USUAL.moved(0, 7).links, [1, 2, 3, 4, 5, 6, 7, 0]);
        assert_eq!(USUAL.moved(3, 3), USUAL);
        let c = led_by(&["Room", "Echo"]);
        assert_eq!(c.links, [7, 6, 0, 1, 2, 3, 4, 5]);
        assert_eq!((c.joint(), USUAL.joint(), led_by(&["Room"]).joint()), (Some(0), Some(6), None));
        assert_eq!((link(STUTTER), link(TIMES - 1), link(GATE), link(PITCH), link(ROOM)), (0, 0, 1, 2, 7));
        assert!((GATE..LANES).all(|l| lane(link(l)) == l));
        assert_eq!((USUAL.before(7, &[0, 2]), USUAL.before(0, &[0, 2]), USUAL.before(1, &[0, 2])), (2, 0, 1));
    }
}

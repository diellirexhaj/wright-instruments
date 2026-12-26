//! Players, voices or keys in groups that are only there while they are needed. Most sounds use a
//! few of the many that a full chord with the pedal down would take.

use crate::store::Later;
use std::ops::{Index, IndexMut};
use std::sync::Arc;

/// One of a [`Crew`].
pub trait Member: Send + 'static {
    /// Goes on with what another one of a different size was doing.
    fn follow(&mut self, _old: &Self) {}
}

struct Group<T> {
    size: usize,
    all: Vec<T>,
}

/// Up to a fixed number of members, of which the first ones are there. Who needs one more takes
/// the first that is free, so that the groups at the end can go.
pub struct Crew<T: Member> {
    groups: Vec<Later<Group<T>>>,
    per: usize,
    most: usize,
    there: usize,
}

impl<T: Member> Crew<T> {
    /// `make` gets the number of the member and the size that was asked for. What it makes must
    /// not hold memory on demand itself.
    pub fn new(most: usize, per: usize, make: impl Fn(usize, usize) -> T + Send + Sync + 'static) -> Self {
        let make = Arc::new(make);
        let groups = (0..most.div_ceil(per))
            .map(|g| {
                let make = make.clone();
                Later::new(move |size| Group { size, all: (g * per..((g + 1) * per).min(most)).map(|k| make(k, size)).collect() })
            })
            .collect();
        Self { groups, per, most, there: 0 }
    }

    /// Asks for the first `n`, each of this size, once for every slice. Says whether they are all
    /// there. Those behind them go after a while, so nobody who is busy may be among them.
    pub fn need(&mut self, n: usize, size: usize) -> bool {
        let (wanted, size) = (n.min(self.most).div_ceil(self.per), size.max(1));
        let (mut all, mut row) = (true, true);
        self.there = 0;
        for (k, g) in self.groups.iter_mut().enumerate() {
            let here = if k < wanted {
                g.need_with(size, |old, new| new.all.iter_mut().zip(&old.all).for_each(|(new, old)| new.follow(old)))
            } else {
                g.rest();
                g.get()
            };
            all &= k >= wanted || here.as_ref().is_some_and(|h| h.size == size);
            row &= here.is_some();
            if row {
                self.there += here.map_or(0, |h| h.all.len());
            }
        }
        all
    }

    /// How many are there now.
    #[inline]
    pub fn len(&self) -> usize {
        self.there
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.there == 0
    }

    #[inline]
    pub fn get(&self, k: usize) -> Option<&T> {
        self.groups.get(k / self.per)?.peek()?.all.get(k % self.per)
    }

    #[inline]
    pub fn get_mut(&mut self, k: usize) -> Option<&mut T> {
        self.groups.get_mut(k / self.per)?.get()?.all.get_mut(k % self.per)
    }

    /// Those that are there, from the first one on.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.groups.iter().map_while(|g| g.peek()).flat_map(|g| &g.all)
    }

    #[inline]
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.groups.iter_mut().map_while(|g| g.get()).flat_map(|g| &mut g.all)
    }
}

/// Only for those below [`Crew::len`].
impl<T: Member> Index<usize> for Crew<T> {
    type Output = T;

    #[inline]
    fn index(&self, k: usize) -> &T {
        self.get(k).expect("only the ones that are there get asked")
    }
}

impl<T: Member> IndexMut<usize> for Crew<T> {
    #[inline]
    fn index_mut(&mut self, k: usize) -> &mut T {
        self.get_mut(k).expect("only the ones that are there get asked")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{PATIENCE, live};
    use std::time::{Duration, Instant};

    struct One {
        who: usize,
        size: usize,
        does: u32,
    }

    impl Member for One {
        fn follow(&mut self, old: &Self) {
            self.does = old.does;
        }
    }

    fn wait(mut done: impl FnMut() -> bool) {
        let begin = Instant::now();
        while !done() {
            assert!(begin.elapsed() < Duration::from_secs(20), "the helper does not answer");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn they_come_grow_and_go() {
        live(true, || {
            let mut crew = Crew::new(20, 8, |who, size| One { who, size, does: 0 });
            assert!(!crew.need(9, 100) && crew.is_empty());
            wait(|| crew.need(9, 100));
            assert_eq!(crew.len(), 16);
            crew[11].does = 7;
            // Larger ones go on with what the smaller ones did.
            wait(|| crew.need(20, 200));
            assert_eq!((crew.len(), crew[19].who), (20, 19));
            assert_eq!((crew[11].does, crew[11].size), (7, 200));
            for _ in 0..PATIENCE - 1 {
                crew.need(3, 200);
            }
            assert_eq!(crew.len(), 20);
            // The helper may still hold the place where the old ones go.
            wait(|| crew.need(3, 200) && crew.len() == 8);
            assert_eq!((crew.len(), crew.iter().count(), crew.iter_mut().count()), (8, 8, 8));
            assert!(crew.get(8).is_none());
        });
        // Where nobody waits they are there at once.
        let mut crew = Crew::new(20, 8, |who, size| One { who, size, does: 0 });
        assert!(crew.need(99, 1) && crew.len() == 20);
    }
}

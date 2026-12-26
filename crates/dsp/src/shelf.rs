//! Tables that all instances of a plugin read together, each there only while somebody needs it.

use crate::store::Later;
use std::sync::Arc;

/// A row of tables from which an instance takes the ones that its setting needs.
pub struct Shelf<T: Send + Sync + 'static> {
    tables: Vec<Later<Arc<T>>>,
}

impl<T: Send + Sync + 'static> Shelf<T> {
    /// `get` fetches table number `k` for this instance, best from a [`crate::store::Pool`], so
    /// that it is calculated only once for all of them.
    pub fn new(count: usize, get: fn(usize) -> Arc<T>) -> Self {
        // The size says which one, counted from 1.
        Self { tables: (0..count).map(|_| Later::new(move |k| get(k - 1))).collect() }
    }

    /// Asks for the tables whose bits are set, once for every slice. The others go after a while.
    /// Says whether they are all there.
    pub fn need(&mut self, which: u64) -> bool {
        let mut all = true;
        for (k, t) in self.tables.iter_mut().enumerate() {
            if which >> k & 1 == 1 {
                all &= t.need(k + 1).is_some();
            } else {
                t.rest();
            }
        }
        all
    }

    #[inline]
    pub fn get(&self, k: usize) -> Option<&T> {
        Some(&**self.tables.get(k)?.peek()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{PATIENCE, Pool};

    #[test]
    fn two_readers_share_a_table_and_it_goes_with_the_last() {
        static ALL: Pool<usize, Vec<usize>> = Pool::new();
        let get = |k: usize| ALL.get(k, || vec![k; 3]);
        let (mut a, mut b) = (Shelf::new(5, get), Shelf::new(5, get));
        assert!(a.need(0b101) && b.need(0b100));
        assert!(a.get(1).is_none() && a.get(2).is_some_and(|t| t[0] == 2));
        assert!(std::ptr::eq(a.get(2).expect("it is there"), b.get(2).expect("it is there")));
        let weak = Arc::downgrade(&get(2));
        for _ in 0..=PATIENCE {
            a.need(0);
            b.need(0);
        }
        assert!(a.get(2).is_none() && weak.upgrade().is_none());
    }
}

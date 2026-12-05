use std::collections::BTreeMap;

/// A union of half-open intervals `[l, r)` with ordered endpoints `T` (default: `i64`).
///
/// Intervals are nonempty, disjoint, and nonadjacent, stored in a `BTreeMap`.
/// Insertion merges overlapping or adjacent intervals; removal may split them.
/// Empty intervals are allowed. Methods taking endpoints panic if `l > r`.
/// No sentinel values or endpoint arithmetic are used.
///
/// With n stored intervals and k affected intervals, insertion and removal take
/// O((k + 1) log(n + 1)) time. Queries take O(log(n + 1)) time.
/// These bounds assume constant-time endpoint comparisons and clones. Storage
/// is O(n). Empty construction, length and emptiness take O(1) time.
/// Full iteration and clearing take O(n) time. Updates keep O(1) temporary
/// endpoints regardless of k.
///
/// # Examples
/// ```
/// use cp_data_structure::intervalset::IntervalSet;
///
/// let mut set = IntervalSet::new();
/// set.insert(1, 4);
/// set.insert(4, 8);
/// assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 8)]);
/// set.remove(3, 6);
/// assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 3), (6, 8)]);
/// assert!(set.contains(2));
/// assert!(!set.contains(3));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalSet<T = i64> {
    intervals: BTreeMap<T, T>,
}

impl<T> Default for IntervalSet<T> {
    fn default() -> Self {
        Self {
            intervals: BTreeMap::new(),
        }
    }
}

impl<T> IntervalSet<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of stored intervals in O(1) time.
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    pub fn clear(&mut self) {
        self.intervals.clear();
    }
}

impl<T: Clone + Ord> IntervalSet<T> {
    /// Iterates over intervals in ascending order of their left endpoints.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (T, T)> + ExactSizeIterator + '_ {
        self.intervals.iter().map(|(l, r)| (l.clone(), r.clone()))
    }

    /// Returns the interval containing `point`, or `None` when uncovered.
    pub fn interval_containing(&self, point: T) -> Option<(T, T)> {
        self.predecessor(&point)
            .filter(|&(_, end)| &point < end)
            .map(|(start, end)| (start.clone(), end.clone()))
    }

    fn predecessor(&self, point: &T) -> Option<(&T, &T)> {
        self.intervals.range(..=point).next_back()
    }

    pub fn contains(&self, point: T) -> bool {
        self.predecessor(&point)
            .is_some_and(|(_, end)| &point < end)
    }

    /// Returns whether all of `[l, r)` is covered. Empty intervals return true.
    pub fn contains_range(&self, l: T, r: T) -> bool {
        assert!(l <= r, "interval endpoints must satisfy l <= r");
        l == r || self.predecessor(&l).is_some_and(|(_, end)| &r <= end)
    }

    /// Adds `[l, r)`, merging overlapping and adjacent intervals.
    pub fn insert(&mut self, mut l: T, mut r: T) {
        assert!(l <= r, "interval endpoints must satisfy l <= r");
        if l == r {
            return;
        }
        if let Some((start, end)) = self.predecessor(&l) {
            if end >= &l {
                let (start, end) = self.intervals.remove_entry(&start.clone()).unwrap();
                l = start;
                r = r.max(end);
            }
        }
        while let Some((start, _)) = self.intervals.range(&l..).next() {
            if start > &r {
                break;
            }
            let (_, end) = self.intervals.remove_entry(&start.clone()).unwrap();
            r = r.max(end);
        }
        self.intervals.insert(l, r);
    }

    /// Removes `[l, r)`, retaining any portions outside the removed interval.
    pub fn remove(&mut self, l: T, r: T) {
        assert!(l <= r, "interval endpoints must satisfy l <= r");
        if l == r {
            return;
        }
        if let Some((start, _)) = self.predecessor(&l).filter(|&(_, end)| end > &l) {
            let (start, end) = self.intervals.remove_entry(&start.clone()).unwrap();
            if start < l {
                self.intervals.insert(start, l.clone());
            }
            if end > r {
                self.intervals.insert(r, end);
                return;
            }
        }
        while let Some((start, _)) = self.intervals.range(&l..).next() {
            if start >= &r {
                break;
            }
            let (_, end) = self.intervals.remove_entry(&start.clone()).unwrap();
            if end > r {
                self.intervals.insert(r, end);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IntervalSet;

    #[test]
    fn owned_string_endpoints() {
        let mut set = IntervalSet::<String>::new();
        set.insert("a".into(), "d".into());
        set.insert("d".into(), "z".into());
        set.remove("c".into(), "t".into());
        assert!(set.contains_range("a".into(), "c".into()));
        assert!(!set.contains("c".into()));
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            [("a".into(), "c".into()), ("t".into(), "z".into())]
        );
    }

    #[test]
    fn generic_endpoints_without_numeric_bounds() {
        let mut unsigned = IntervalSet::<usize>::new();
        unsigned.insert(0, 10);
        unsigned.insert(10, usize::MAX);
        unsigned.remove(5, 12);
        assert_eq!(
            unsigned.iter().collect::<Vec<_>>(),
            vec![(0, 5), (12, usize::MAX)]
        );
        assert_eq!(unsigned.interval_containing(12), Some((12, usize::MAX)));
        let mut wide = IntervalSet::<i128>::new();
        wide.insert(i128::MIN, i128::MAX);
        wide.remove(-1, 1);
        assert!(wide.contains(i128::MIN));
        assert!(!wide.contains(0));
        wide.insert(-1, 1);
        assert_eq!(wide.len(), 1);

        // No Default, MIN/MAX, or arithmetic operations are needed.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct Endpoint(u8);
        let mut set = IntervalSet::<Endpoint>::default();
        set.insert(Endpoint(1), Endpoint(9));
        set.remove(Endpoint(3), Endpoint(6));
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            vec![(Endpoint(1), Endpoint(3)), (Endpoint(6), Endpoint(9))]
        );
        assert!(set.contains_range(Endpoint(6), Endpoint(9)));
    }

    #[test]
    fn merges_splits_and_queries() {
        let mut set = IntervalSet::new();
        assert!(set.is_empty());
        assert!(set.contains_range(5, 5));
        for (l, r) in [(1, 3), (7, 9), (3, 7), (2, 4), (1, 9)] {
            set.insert(l, r);
        }
        assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 9)]);
        assert_eq!(set.len(), 1);
        assert_eq!(set.interval_containing(1), Some((1, 9)));
        assert!(!set.contains(9));
        assert!(set.contains_range(1, 9));
        assert!(!set.contains_range(0, 9));
        set.remove(3, 7);
        assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 3), (7, 9)]);
        assert!(!set.contains_range(2, 8));
        set.remove(3, 7);
        set.remove(2, 8);
        assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 2), (8, 9)]);
        set.clear();
        assert!(set.is_empty());
    }

    #[test]
    fn endpoint_extremes_and_empty_intervals() {
        let mut set = IntervalSet::new();
        set.insert(i64::MIN, i64::MAX);
        set.insert(i64::MAX, i64::MAX);
        set.remove(0, 0);
        assert!(set.contains(i64::MIN));
        assert!(!set.contains(i64::MAX));
        set.remove(-1, 1);
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            vec![(i64::MIN, -1), (1, i64::MAX)]
        );
        set.insert(-1, 1);
        assert!(set.contains_range(i64::MIN, i64::MAX));
        set.remove(i64::MIN, i64::MAX);
        assert!(set.is_empty());
    }

    #[test]
    fn mixed_operations_match_integer_set() {
        let mut set = IntervalSet::new();
        let mut covered = std::collections::BTreeSet::new();
        let mut seed = 42u64;
        for step in 0..2000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let a = (seed % 41) as i64 - 20;
            let b = ((seed >> 8) % 41) as i64 - 20;
            let (l, r) = (a.min(b), a.max(b));
            if step % 2 == 0 {
                set.insert(l, r);
                covered.extend(l..r);
            } else {
                set.remove(l, r);
                for x in l..r {
                    covered.remove(&x);
                }
            }
            for x in -21..=21 {
                assert_eq!(set.contains(x), covered.contains(&x));
            }
            assert_eq!(
                set.contains_range(l, r),
                (l..r).all(|x| covered.contains(&x))
            );
            let intervals: Vec<_> = set.iter().collect();
            assert!(intervals.iter().all(|&(l, r)| l < r));
            assert!(intervals.windows(2).all(|pair| pair[0].1 < pair[1].0));
        }
    }

    #[test]
    #[should_panic(expected = "interval endpoints must satisfy l <= r")]
    fn rejects_reversed_insertion() {
        IntervalSet::new().insert(1, 0);
    }

    #[test]
    #[should_panic(expected = "interval endpoints must satisfy l <= r")]
    fn rejects_reversed_removal() {
        IntervalSet::new().remove(1, 0);
    }

    #[test]
    #[should_panic(expected = "interval endpoints must satisfy l <= r")]
    fn rejects_reversed_query() {
        IntervalSet::new().contains_range(1, 0);
    }
}

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::fmt;

/// An ordered sequence of symbols used as a trie key. Iterating it twice
/// must produce the same symbols in the same order. The supplied implementations
/// iterate in O(L) time with O(1) working space for L symbols.
pub trait TrieKey {
    type Symbol: Ord + Clone;

    /// Yields the symbols of this key from first to last.
    fn symbols(&self) -> impl Iterator<Item = impl Borrow<Self::Symbol>>;
}

impl TrieKey for str {
    type Symbol = char;
    fn symbols(&self) -> impl Iterator<Item = impl Borrow<char>> {
        self.chars()
    }
}

impl<T: Ord + Clone> TrieKey for [T] {
    type Symbol = T;
    fn symbols(&self) -> impl Iterator<Item = impl Borrow<T>> {
        self.iter()
    }
}

#[derive(Clone, Debug)]
struct Node<T> {
    children: BTreeMap<T, usize>,
    count: usize,
    terminal_count: usize,
}

impl<T> Default for Node<T> {
    fn default() -> Self {
        Self {
            children: BTreeMap::new(),
            count: 0,
            terminal_count: 0,
        }
    }
}

/// A multiset of UTF-8 strings, indexed by Unicode scalar values without normalization.
/// See [`SequenceTrie`] for operations and complexity.
pub type Trie = SequenceTrie<str>;

/// A multiset of sequences ordered lexicographically by their symbols.
/// With `K = str` (the [`Trie`] alias) each symbol is a Unicode scalar.
/// With `K = [T]` the symbols are elements of a slice. Only insertion of
/// a new edge needs to clone its symbol during an update. Empty keys and
/// duplicates are supported.
///
/// With constant-time symbol access, comparison and cloning, lookup, insertion
/// and removal take O(1 + L log(B + 2)) time. Inclusive rank queries take
/// O(1 + L * (B + 1)) time, where L is the
/// number of symbols and B the maximum branching factor. Deleted nodes
/// remain available for reuse; space is proportional to the distinct prefixes
/// ever inserted. Insertion time is amortized over node allocations. Queries
/// and deletion use O(1) working space excluding results. Empty construction,
/// length and emptiness take O(1) time. Clearing visits all retained nodes and
/// edges in linear time. Traversal and deletion are iterative.
///
/// ```
/// use cp_data_structure::trie::SequenceTrie;
/// let mut trie = SequenceTrie::<[u16]>::new();
/// trie.insert(&[2, 500]);
/// trie.insert(&[2, 700]);
/// assert_eq!(trie.prefix_count(&[2]), 2);
/// assert_eq!(trie.count_less(&[2, 600]), 1);
/// ```
pub struct SequenceTrie<K: TrieKey + ?Sized> {
    nodes: Vec<Node<K::Symbol>>,
}

impl<K: TrieKey + ?Sized> Clone for SequenceTrie<K> {
    fn clone(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
        }
    }
}

impl<K: TrieKey + ?Sized> fmt::Debug for SequenceTrie<K>
where
    K::Symbol: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Trie").field("nodes", &self.nodes).finish()
    }
}

impl<K: TrieKey + ?Sized> Default for SequenceTrie<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: TrieKey + ?Sized> SequenceTrie<K> {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node::default()],
        }
    }

    /// Returns the number of keys, including duplicates, in O(1) time.
    pub fn len(&self) -> usize {
        self.nodes[0].count
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    pub fn insert(&mut self, word: &K) {
        let mut node = 0;
        self.nodes[node].count += 1;
        for symbol in word.symbols() {
            let symbol = symbol.borrow();
            let child = match self.nodes[node].children.get(symbol) {
                Some(&child) => child,
                None => {
                    let child = self.nodes.len();
                    self.nodes.push(Node::default());
                    self.nodes[node].children.insert(symbol.clone(), child);
                    child
                }
            };
            node = child;
            self.nodes[node].count += 1;
        }
        self.nodes[node].terminal_count += 1;
    }

    fn find(&self, text: &K) -> Option<usize> {
        let mut node = 0;
        for symbol in text.symbols() {
            let symbol = symbol.borrow();
            node = *self.nodes[node].children.get(symbol)?;
        }
        Some(node)
    }

    /// Returns the number of exact matches.
    pub fn count(&self, word: &K) -> usize {
        self.find(word)
            .map_or(0, |node| self.nodes[node].terminal_count)
    }

    pub fn contains(&self, word: &K) -> bool {
        self.count(word) > 0
    }

    /// Counts keys lexicographically less than or equal to `word`.
    /// Includes duplicates and uses the symbols' `Ord` implementation.
    /// Takes O(1 + L * (B + 1)) time and O(1) extra space.
    pub fn count_less(&self, word: &K) -> usize {
        let (less, equal) = self.count_before_and_equal(word);
        less + equal
    }

    /// Counts keys lexicographically greater than or equal to `word`.
    /// Includes duplicates and uses the symbols' `Ord` implementation.
    /// Takes O(1 + L * (B + 1)) time and O(1) extra space.
    pub fn count_greater(&self, word: &K) -> usize {
        let (less, _) = self.count_before_and_equal(word);
        self.len() - less
    }

    fn count_before_and_equal(&self, word: &K) -> (usize, usize) {
        let mut node = 0;
        let mut less = 0;
        for symbol in word.symbols() {
            let symbol = symbol.borrow();
            // A proper prefix and all smaller next symbols precede word.
            less += self.nodes[node].terminal_count;
            for (_, &child) in self.nodes[node].children.range(..symbol) {
                less += self.nodes[child].count;
            }
            match self.nodes[node].children.get(symbol) {
                Some(&child) => node = child,
                None => return (less, 0),
            }
        }
        (less, self.nodes[node].terminal_count)
    }

    /// Counts keys beginning with `prefix`, including duplicates.
    /// An empty prefix matches every stored key.
    pub fn prefix_count(&self, prefix: &K) -> usize {
        self.find(prefix).map_or(0, |node| self.nodes[node].count)
    }

    /// Counts keys matching each nonempty prefix of `word`, including duplicates.
    /// Entry `i` counts matches for the first `i + 1` symbols. Missing prefixes
    /// have count zero, and an empty word produces an empty vector.
    ///
    /// Takes O(1 + L log(B + 2)) time for L symbols and maximum branching
    /// factor B, with O(1) extra space besides the L-element result.
    ///
    /// # Examples
    ///
    /// ```
    /// use cp_data_structure::trie::Trie;
    ///
    /// let mut trie = Trie::new();
    /// for word in ["app", "apple", "apt"] {
    ///     trie.insert(word);
    /// }
    /// assert_eq!(trie.prefix_counts("apply"), [3, 3, 2, 1, 0]);
    /// ```
    pub fn prefix_counts(&self, word: &K) -> Vec<usize> {
        let mut node = Some(0usize);
        word.symbols()
            .map(|symbol| {
                node = node.and_then(|i| self.nodes[i].children.get(symbol.borrow()).copied());
                node.map_or(0, |i| self.nodes[i].count)
            })
            .collect()
    }

    /// Returns whether any stored key starts with `prefix`.
    /// Returns false for all prefixes, including empty, when the trie is empty.
    pub fn starts_with(&self, prefix: &K) -> bool {
        self.prefix_count(prefix) > 0
    }

    /// Removes one exact occurrence, returning whether it was present.
    pub fn remove(&mut self, word: &K) -> bool {
        if !self.contains(word) {
            return false;
        }
        let mut node = 0;
        self.nodes[node].count -= 1;
        for symbol in word.symbols() {
            let symbol = symbol.borrow();
            node = self.nodes[node].children[symbol];
            self.nodes[node].count -= 1;
        }
        self.nodes[node].terminal_count -= 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{SequenceTrie, Trie};

    #[test]
    fn slice_keys_follow_slice_order_after_updates() {
        let mut trie = SequenceTrie::<[String]>::new();
        let keys = [
            vec![],
            vec!["a".to_owned()],
            vec!["a".to_owned(), "b".to_owned()],
        ];
        for key in &keys {
            trie.insert(key);
        }
        trie.insert(&keys[1]);
        assert_eq!(trie.prefix_counts(&keys[2]), [3, 1]);
        assert_eq!(trie.count_less(&keys[1]), 3);
        assert_eq!(trie.count_greater(&keys[1]), 3);
        let mut copy = trie.clone();
        assert!(copy.remove(&keys[1]));
        assert_eq!(copy.count(&keys[1]), 1);
        assert_eq!(trie.count(&keys[1]), 2);
        assert!(!copy.remove(&["b".to_owned()]));
        copy.clear();
        copy.insert(&keys[0]);
        assert_eq!(copy.count(&[]), 1);
    }

    #[test]
    fn shared_prefixes_duplicates_and_deletion() {
        let mut trie = Trie::new();
        for word in ["app", "apple", "app", "apt", "bat"] {
            trie.insert(word);
        }
        assert_eq!(trie.len(), 5);
        assert_eq!(trie.count("app"), 2);
        assert_eq!(trie.prefix_count("ap"), 4);
        assert!(!trie.contains("ap"));
        assert!(!trie.remove("ap"));
        assert!(trie.remove("app"));
        assert!(trie.remove("app"));
        assert!(!trie.remove("app"));
        assert!(trie.starts_with("app"));
        assert_eq!(trie.prefix_count("app"), 1);
        assert!(trie.remove("apple"));
        assert!(!trie.starts_with("app"));
        assert!(trie.contains("apt"));
        trie.insert("app");
        assert_eq!(trie.count("app"), 1);
        assert_eq!(trie.len(), 3);
    }

    #[test]
    fn empty_strings_unicode_and_clear() {
        let mut trie = Trie::default();
        assert!(trie.is_empty());
        assert!(!trie.starts_with(""));
        assert!(!trie.remove(""));
        for word in ["", "", "日本", "日本語", "🦀Rust"] {
            trie.insert(word);
        }
        assert_eq!(trie.count(""), 2);
        assert_eq!(trie.prefix_count(""), 5);
        assert_eq!(trie.prefix_count("日"), 2);
        assert!(trie.contains("🦀Rust"));
        assert!(trie.remove(""));
        assert!(trie.remove("日本"));
        assert_eq!(trie.count(""), 1);
        assert_eq!(trie.prefix_count("日本"), 1);
        trie.clear();
        assert!(trie.is_empty());
        assert!(!trie.contains("日本語"));
        trie.insert("new");
        assert_eq!(trie.len(), 1);
    }

    #[test]
    fn long_word_is_iterative() {
        let word = "a".repeat(100_000);
        let mut trie = Trie::new();
        trie.insert(&word);
        assert!(trie.contains(&word));
        assert_eq!(trie.prefix_counts(&word), vec![1; word.len()]);
        assert_eq!(trie.count_less(&word), 1);
        assert_eq!(trie.count_greater(&word), 1);
        assert!(trie.remove(&word));
        assert!(trie.is_empty());
    }

    #[test]
    fn prefix_counts_match_individual_queries() {
        let mut trie = Trie::new();
        assert_eq!(trie.prefix_counts("日本語"), [0, 0, 0]);
        for word in ["", "日本", "日本", "日本語", "日🦀"] {
            trie.insert(word);
        }
        assert!(trie.prefix_counts("").is_empty());
        let query = "日本語学者";
        let individual: Vec<_> = query
            .char_indices()
            .map(|(i, ch)| trie.prefix_count(&query[..i + ch.len_utf8()]))
            .collect();
        assert_eq!(trie.prefix_counts(query), individual);
        assert_eq!(trie.prefix_counts(query), [4, 3, 1, 0, 0]);
        assert!(trie.remove("日本語"));
        assert_eq!(trie.prefix_counts(query), [3, 2, 0, 0, 0]);
    }

    #[test]
    fn inclusive_counts_match_string_order_after_updates() {
        let mut trie = Trie::new();
        let mut words = Vec::new();
        let queries = [
            "",
            "a",
            "ap",
            "app",
            "apple",
            "b",
            "é",
            "e\u{301}",
            "日",
            "日本",
            "🦀",
            "\u{10ffff}",
        ];
        let check = |trie: &Trie, words: &Vec<&str>| {
            for query in queries {
                assert_eq!(
                    trie.count_less(query),
                    words.iter().filter(|&&w| w <= query).count(),
                    "<= {query:?}"
                );
                assert_eq!(
                    trie.count_greater(query),
                    words.iter().filter(|&&w| w >= query).count(),
                    ">= {query:?}"
                );
            }
        };
        check(&trie, &words);
        for word in [
            "",
            "",
            "app",
            "apple",
            "app",
            "bat",
            "日本",
            "日本語",
            "é",
            "e\u{301}",
            "🦀Rust",
        ] {
            trie.insert(word);
            words.push(word);
            check(&trie, &words);
        }
        assert!(!trie.remove("ap"));
        while let Some(word) = words.pop() {
            assert!(trie.remove(word));
            check(&trie, &words);
        }
        trie.insert("app");
        words.push("app");
        check(&trie, &words);
        trie.clear();
        words.clear();
        check(&trie, &words);
    }
}

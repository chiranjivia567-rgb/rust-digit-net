//! Correcting typing mistakes, by looking for the nearest word that is in the
//! collection.

use std::collections::BTreeMap;

use crate::rng::Rng;
use crate::text::{stem, words};

/// How many single changes turn one word into another. A change adds, removes
/// or replaces a letter, or swaps two that are next to each other.
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    // table[i][j] is the distance between the first i letters of a and the
    // first j letters of b. Each entry follows from its smaller neighbours.
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            table[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let replaced = table[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
                let mut best = replaced.min(table[i - 1][j] + 1).min(table[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(table[i - 2][j - 2] + 1);
                }
                best
            };
        }
    }
    table[a.len()][b.len()]
}

/// The words of the collection, with how often each is used.
pub struct Speller {
    known: BTreeMap<String, usize>,
}

impl Speller {
    pub fn new<'a>(texts: impl IntoIterator<Item = &'a str>) -> Self {
        let mut known = BTreeMap::new();
        for word in texts.into_iter().flat_map(words) {
            *known.entry(word).or_insert(0) += 1;
        }
        Self { known }
    }

    /// The nearest known word, or `None` if the word is fine or nothing is near
    /// enough. Short words are left alone: a single change turns most of them
    /// into some other real word.
    fn correct(&self, word: &str) -> Option<&str> {
        let allowed = match word.chars().count() {
            0..=3 => return None,
            4..=7 => 1,
            _ => 2,
        };
        let wanted = stem(word);
        if self.known.keys().any(|known| stem(known) == wanted) {
            return None;
        }
        self.known
            .iter()
            .map(|(known, uses)| (distance(word, known), usize::MAX - uses, known))
            .filter(|(distance, ..)| *distance <= allowed)
            .min() // The nearest, and the most used if several are as near.
            .map(|(_, _, known)| known.as_str())
    }

    /// The query with its mistakes corrected, and a list of the changes.
    pub fn correct_query(&self, query: &str) -> (String, Vec<(String, String)>) {
        let mut changes = Vec::new();
        let corrected: Vec<String> = words(query)
            .map(|word| match self.correct(&word) {
                Some(better) => {
                    changes.push((word, better.to_string()));
                    better.to_string()
                }
                None => word,
            })
            .collect();
        (corrected.join(" "), changes)
    }
}

/// Puts one typing mistake into the longest word of a query, for testing.
pub fn misspell(query: &str, rng: &mut Rng) -> String {
    let mut all: Vec<String> = words(query).collect();
    let Some(longest) = all.iter_mut().max_by_key(|word| word.chars().count()) else {
        return String::new();
    };
    let before: Vec<char> = longest.chars().collect();
    let mut after = before.clone();
    // Swapping two equal letters changes nothing, so try until something does.
    while after == before && before.len() > 1 {
        after.clone_from(&before);
        let place = rng.below(before.len() - 1);
        let letter = char::from(b'a' + rng.below(26) as u8);
        match rng.below(4) {
            0 => after.insert(place, letter),
            1 => drop(after.remove(place)),
            2 => after[place] = letter,
            _ => after.swap(place, place + 1),
        }
    }
    *longest = after.into_iter().collect();
    all.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_matches_known_values() {
        for (a, b, expected) in [
            ("kitten", "sitting", 3),
            ("bread", "bread", 0),
            ("bread", "braed", 1),
            ("", "tea", 3),
            ("coffee", "cofee", 1),
            ("tyre", "tire", 1),
        ] {
            assert_eq!(distance(a, b), expected, "{a} {b}");
            assert_eq!(distance(b, a), expected, "{b} {a}");
        }
    }

    #[test]
    fn corrects_mistakes_and_leaves_good_words_alone() {
        let speller = Speller::new(["The bicycle chain is rusty, so oil the chain. Batteries"]);
        let (query, changes) = speller.correct_query("my bicylce chian has a flat battery");
        assert_eq!(query, "my bicycle chain has a flat battery");
        assert_eq!(changes.len(), 2);
        assert!(speller.correct_query("xylophone").1.is_empty());
    }

    #[test]
    fn misspelling_makes_exactly_one_mistake() {
        let mut rng = Rng::new(5);
        for _ in 0..500 {
            let changed = misspell("oil the bicycle", &mut rng);
            let last = changed.rsplit(' ').next().unwrap();
            assert!(changed.starts_with("oil the "));
            assert_eq!(distance(last, "bicycle"), 1, "{last}");
        }
    }
}

//! An inverted index, like the one at the back of a book: for each word, the
//! documents that contain it. A search only has to look at the lists for its
//! own words, never at the documents themselves.

use std::collections::BTreeMap;

use crate::text::{stem, words};

struct Posting {
    document: usize,
    count: u32,
}

pub struct Index {
    postings: BTreeMap<String, Vec<Posting>>,
    /// The length of each document when it is seen as a list of word weights
    /// (the square root of the sum of their squares).
    lengths: Vec<f64>,
}

/// Ways of deciding which document fits best, from the simplest to the one
/// that is normally used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ranking {
    /// How many of the words in the query are in the document.
    SharedWords,
    /// How often they are in it, all together.
    WordCount,
    /// Rare words count for more.
    TfIdf,
    /// And long documents get no advantage for containing more words.
    TfIdfCosine,
}

pub const RANKINGS: [(&str, Ranking); 4] = [
    ("words in common", Ranking::SharedWords),
    ("word count", Ranking::WordCount),
    ("TF-IDF", Ranking::TfIdf),
    ("TF-IDF, cosine", Ranking::TfIdfCosine),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub document: usize,
    pub score: f64,
}

/// Term frequency. The second mention of a word says less than the first, so
/// the weight grows more and more slowly.
fn frequency_weight(count: u32) -> f64 {
    1.0 + f64::from(count).ln()
}

fn count_stems(text: &str) -> BTreeMap<String, u32> {
    let mut counts = BTreeMap::new();
    for word in words(text) {
        *counts.entry(stem(&word)).or_insert(0) += 1;
    }
    counts
}

impl Index {
    pub fn build<'a>(texts: impl IntoIterator<Item = &'a str>) -> Self {
        let mut index = Self {
            postings: BTreeMap::new(),
            lengths: Vec::new(),
        };
        for (document, text) in texts.into_iter().enumerate() {
            index.lengths.push(0.0);
            for (stem, count) in count_stems(text) {
                let list = index.postings.entry(stem).or_default();
                list.push(Posting { document, count });
            }
        }
        // The weights need the finished lists, so this takes a second pass.
        for (stem, list) in &index.postings {
            let rarity = index.rarity(stem);
            for posting in list {
                let weight = frequency_weight(posting.count) * rarity;
                index.lengths[posting.document] += weight * weight;
            }
        }
        for length in &mut index.lengths {
            *length = length.sqrt();
        }
        index
    }

    pub fn stems(&self) -> usize {
        self.postings.len()
    }

    /// How many documents contain a word, whatever its ending.
    pub fn documents_with(&self, word: &str) -> usize {
        self.postings.get(&stem(word)).map_or(0, Vec::len)
    }

    /// Inverse document frequency. A word that is in every document says
    /// nothing about any of them and gets a 0. Nobody has to write a list of
    /// words like "the" to ignore.
    pub fn rarity(&self, stem: &str) -> f64 {
        self.postings.get(stem).map_or(0.0, |list| {
            (self.lengths.len() as f64 / list.len() as f64).ln()
        })
    }

    /// What one word of the query adds to the score of a document.
    fn contribution(&self, stem: &str, wanted: u32, posting: &Posting, ranking: Ranking) -> f64 {
        let tf_idf = || {
            let rarity = self.rarity(stem);
            frequency_weight(wanted) * rarity * frequency_weight(posting.count) * rarity
        };
        match ranking {
            Ranking::SharedWords => 1.0,
            Ranking::WordCount => f64::from(posting.count),
            Ranking::TfIdf => tf_idf(),
            // Dividing by the length gives the angle between the query and the
            // document. The query has a length too, but that is the same for
            // every document and would not change the order.
            Ranking::TfIdfCosine => tf_idf() / self.lengths[posting.document].max(1e-12),
        }
    }

    /// Every document that shares something with the query, best first. Equal
    /// scores stay in the order of the collection.
    pub fn search(&self, query: &str, ranking: Ranking) -> Vec<Hit> {
        let mut scores = vec![0.0; self.lengths.len()];
        for (stem, wanted) in count_stems(query) {
            for posting in self.postings.get(&stem).into_iter().flatten() {
                scores[posting.document] += self.contribution(&stem, wanted, posting, ranking);
            }
        }
        let mut hits: Vec<Hit> = scores
            .into_iter()
            .enumerate()
            .filter(|(_, score)| *score > 0.0)
            .map(|(document, score)| Hit { document, score })
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits
    }

    /// The share of a document's TF-IDF score that comes from each word of the
    /// query, largest first.
    pub fn explain(&self, query: &str, document: usize) -> Vec<(String, f64)> {
        let mut parts: Vec<(String, f64)> = count_stems(query)
            .into_iter()
            .filter_map(|(stem, wanted)| {
                let list = self.postings.get(&stem)?;
                let posting = list.iter().find(|p| p.document == document)?;
                let part = self.contribution(&stem, wanted, posting, Ranking::TfIdfCosine);
                Some((stem, part))
            })
            .collect();
        let sum: f64 = parts.iter().map(|(_, part)| part).sum();
        for (_, part) in &mut parts {
            *part /= sum.max(1e-12);
        }
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::DOCUMENTS;

    fn order(index: &Index, query: &str, ranking: Ranking) -> Vec<usize> {
        let hits = index.search(query, ranking);
        hits.iter().map(|hit| hit.document).collect()
    }

    #[test]
    fn rarity_matches_known_values() {
        let index = Index::build(["the cat", "the dog", "the cat and dog", "the end"]);
        assert_eq!(index.rarity("the"), 0.0);
        assert!((index.rarity("cat") - 2.0_f64.ln()).abs() < 1e-12);
        assert!((index.rarity("end") - 4.0_f64.ln()).abs() < 1e-12);
        assert_eq!(index.rarity("zebra"), 0.0);
        assert_eq!(index.documents_with("cats"), 2);
    }

    #[test]
    fn rare_words_beat_common_ones() {
        let index = Index::build(["a red car", "a red bus", "a red hat", "a green boat"]);
        let query = "red red boat";
        assert_eq!(order(&index, query, Ranking::TfIdf)[0], 3);
        assert_eq!(order(&index, query, Ranking::SharedWords)[0], 0);
    }

    #[test]
    fn cosine_prefers_the_document_that_is_only_about_the_query() {
        let index = Index::build(["tea pots cups spoons and plates", "tea", "milk"]);
        assert_eq!(order(&index, "tea", Ranking::TfIdf), [0, 1]);
        assert_eq!(order(&index, "tea", Ranking::TfIdfCosine), [1, 0]);
    }

    #[test]
    fn index_agrees_with_comparing_every_document_in_full() {
        // The slow way: give each document a weight for every word there is,
        // and work out the cosine directly.
        let texts: Vec<&str> = DOCUMENTS.iter().map(|d| d.body).collect();
        let index = Index::build(texts.iter().copied());
        let weights = |text: &str| -> Vec<f64> {
            let counts = count_stems(text);
            index
                .postings
                .keys()
                .map(|stem| {
                    counts
                        .get(stem)
                        .map_or(0.0, |c| frequency_weight(*c) * index.rarity(stem))
                })
                .collect()
        };
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let query = "water the plants in the morning, not the leaves";
        let wanted = weights(query);
        let hits = index.search(query, Ranking::TfIdfCosine);
        assert!(hits.len() > 5);
        for hit in hits {
            let document = weights(texts[hit.document]);
            let expected = dot(&wanted, &document) / dot(&document, &document).sqrt();
            assert!((hit.score - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn every_document_finds_itself() {
        let index = Index::build(DOCUMENTS.iter().map(|d| d.body));
        for (position, document) in DOCUMENTS.iter().enumerate() {
            assert_eq!(
                order(&index, document.body, Ranking::TfIdfCosine)[0],
                position
            );
        }
    }

    #[test]
    fn explanation_adds_up_to_the_whole_score() {
        let index = Index::build(DOCUMENTS.iter().map(|d| d.body));
        let query = "oil on a chain";
        let best = index.search(query, Ranking::TfIdfCosine)[0].document;
        let parts = index.explain(query, best);
        assert!((parts.iter().map(|(_, part)| part).sum::<f64>() - 1.0).abs() < 1e-9);
        // This note mentions oil twice and a chain once. The "a" and "on" are
        // in so many notes that they hardly matter.
        assert_eq!(DOCUMENTS[best].title, "Cleaning a bicycle chain");
        assert_eq!([&parts[0].0, &parts[1].0], ["oil", "chain"]);
        assert!(parts[0].1 + parts[1].1 > 0.9);
    }

    #[test]
    fn unknown_words_find_nothing() {
        let index = Index::build(["one", "two"]);
        assert!(index.search("zebra", Ranking::TfIdfCosine).is_empty());
        assert!(index.search("", Ranking::TfIdfCosine).is_empty());
    }
}

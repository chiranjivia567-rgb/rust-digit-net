//! Counting which word follows which, and walking through those counts.

use std::collections::{BTreeMap, HashSet};

use crate::rng::Rng;

/// One step of a sentence: another word, or the full stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step<'a> {
    Word(&'a str),
    End,
}

/// The last few words, which are all that the chain remembers. It is shorter
/// than usual at the start of a sentence, when there is less to remember.
type Memory<'a> = Vec<&'a str>;

pub struct Chain<'a> {
    /// How many words the chain looks back.
    order: usize,
    /// How often each step followed each memory. Kept in alphabetical order so
    /// that results always repeat.
    counts: BTreeMap<Memory<'a>, BTreeMap<Step<'a>, usize>>,
    /// The commonest step of all, for when a memory has never been seen.
    fallback: Step<'a>,
}

/// Splits text into sentences, and sentences into words.
pub fn sentences(text: &str) -> Vec<Vec<&str>> {
    text.split('.')
        .map(|sentence| sentence.split_whitespace().collect::<Vec<_>>())
        .filter(|words| !words.is_empty())
        .collect()
}

/// Every step of a sentence, each with the words that came before it.
fn steps<'s, 'a>(sentence: &'s [&'a str]) -> impl Iterator<Item = (&'s [&'a str], Step<'a>)> {
    (0..=sentence.len()).map(move |i| {
        let step = sentence.get(i).map_or(Step::End, |word| Step::Word(word));
        (&sentence[..i], step)
    })
}

/// The commonest step. Ties go to the first in alphabetical order.
fn commonest<'a>(counts: &BTreeMap<Step<'a>, usize>) -> Option<Step<'a>> {
    let most = counts.values().max()?;
    counts
        .iter()
        .find(|(_, count)| *count == most)
        .map(|(step, _)| *step)
}

impl<'a> Chain<'a> {
    pub fn learn(sentences: &[Vec<&'a str>], order: usize) -> Self {
        assert!(!sentences.is_empty(), "need at least one sentence");
        let mut counts: BTreeMap<Memory, BTreeMap<Step, usize>> = BTreeMap::new();
        let mut overall: BTreeMap<Step, usize> = BTreeMap::new();
        for (before, step) in sentences.iter().flat_map(|s| steps(s)) {
            let memory = before[before.len().saturating_sub(order)..].to_vec();
            *counts.entry(memory).or_default().entry(step).or_default() += 1;
            *overall.entry(step).or_default() += 1;
        }
        Self {
            order,
            counts,
            fallback: commonest(&overall).expect("every sentence has steps"),
        }
    }

    fn choices(&self, before: &[&'a str]) -> Option<&BTreeMap<Step<'a>, usize>> {
        self.counts
            .get(&before[before.len().saturating_sub(self.order)..])
    }

    /// Everything seen after these words, with how often, commonest first.
    pub fn followers(&self, before: &[&'a str]) -> Vec<(Step<'a>, usize)> {
        let mut followers: Vec<_> = self
            .choices(before)
            .into_iter()
            .flatten()
            .map(|(step, count)| (*step, *count))
            .collect();
        followers.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        followers
    }

    /// The average number of different steps that the chain can choose from.
    pub fn average_choices(&self) -> f64 {
        let choices: usize = self.counts.values().map(BTreeMap::len).sum();
        choices as f64 / self.counts.len() as f64
    }

    /// Writes a sentence, choosing each step at random. A step that was seen
    /// twice as often is twice as likely. The result is cut short at `limit`
    /// words, because a chain can go round in circles.
    pub fn write(&self, limit: usize, rng: &mut Rng) -> Vec<&'a str> {
        let mut sentence = Vec::new();
        while sentence.len() < limit {
            // Only steps that were seen in training are ever taken, so there
            // is always at least one way to go on.
            let choices = self.choices(&sentence).expect("memory was seen");
            let mut left = rng.below(choices.values().sum());
            let step = choices.iter().find_map(|(step, count)| {
                if left < *count {
                    return Some(*step);
                }
                left -= count;
                None
            });
            match step.expect("the counts add up to the total") {
                Step::Word(word) => sentence.push(word),
                Step::End => break,
            }
        }
        sentence
    }

    /// The likeliest next step, and whether this memory was seen in training.
    pub fn guess(&self, before: &[&'a str]) -> (Step<'a>, bool) {
        match self.choices(before).and_then(commonest) {
            Some(step) => (step, true),
            None => (self.fallback, false),
        }
    }
}

/// How well a chain guesses the next step of sentences.
pub struct Guesses {
    /// The share of steps that it guessed right.
    pub right: f64,
    /// The share of steps where it had seen the words before.
    pub familiar: f64,
}

pub fn test_guesses<'a>(chain: &Chain<'a>, sentences: &[Vec<&'a str>]) -> Guesses {
    let (mut right, mut familiar, mut total) = (0, 0, 0);
    for (before, step) in sentences.iter().flat_map(|s| steps(s)) {
        let (guess, seen) = chain.guess(before);
        right += usize::from(guess == step);
        familiar += usize::from(seen);
        total += 1;
    }
    Guesses {
        right: right as f64 / total as f64,
        familiar: familiar as f64 / total as f64,
    }
}

/// The share of written sentences that just repeat one from the training text.
pub fn copied_share(written: &[Vec<&str>], original: &[Vec<&str>]) -> f64 {
    let original: HashSet<&Vec<&str>> = original.iter().collect();
    let copies = written.iter().filter(|s| original.contains(s)).count();
    copies as f64 / written.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "a cat sat. a dog sat. a cat ran.";

    #[test]
    fn splits_sentences_and_words() {
        assert_eq!(
            sentences(" One two.\nThree  four. "),
            [["One", "two"], ["Three", "four"]]
        );
    }

    #[test]
    fn counts_word_pairs() {
        let chain = Chain::learn(&sentences(TINY), 1);
        assert_eq!(chain.followers(&[]), [(Step::Word("a"), 3)]);
        assert_eq!(
            chain.followers(&["a"]),
            [(Step::Word("cat"), 2), (Step::Word("dog"), 1)]
        );
        assert_eq!(chain.followers(&["sat"]), [(Step::End, 2)]);
        assert!(chain.followers(&["zebra"]).is_empty());
    }

    #[test]
    fn only_the_last_words_matter() {
        let text = sentences("x a b. y a c.");
        let pairs = Chain::learn(&text, 1);
        assert_eq!(pairs.followers(&["x", "a"]), pairs.followers(&["y", "a"]));
        let longer = Chain::learn(&text, 2);
        assert_eq!(longer.followers(&["x", "a"]), [(Step::Word("b"), 1)]);
    }

    #[test]
    fn writes_words_as_often_as_they_were_seen() {
        let chain = Chain::learn(&sentences(TINY), 1);
        let mut rng = Rng::new(1);
        let runs = 20_000;
        let mut cat_sat = 0;
        for _ in 0..runs {
            cat_sat += usize::from(chain.write(10, &mut rng) == ["a", "cat", "sat"]);
        }
        // "cat" follows "a" 2 times in 3, then "sat" follows "cat" 1 in 2.
        assert!((cat_sat as f64 / runs as f64 - 1.0 / 3.0).abs() < 0.015);
    }

    #[test]
    fn every_written_pair_was_in_the_text() {
        let text = sentences(crate::story::STORY);
        let chain = Chain::learn(&text, 1);
        let pairs: HashSet<&[&str]> = text.iter().flat_map(|s| s.windows(2)).collect();
        let mut rng = Rng::new(2);
        for _ in 0..500 {
            let sentence = chain.write(40, &mut rng);
            assert!(sentence.windows(2).all(|pair| pairs.contains(pair)));
        }
    }

    #[test]
    fn stops_a_chain_that_goes_round_in_circles() {
        let chain = Chain::learn(&sentences("go go go go go go go go go go"), 1);
        assert!(chain.write(5, &mut Rng::new(3)).len() <= 5);
    }

    #[test]
    fn scores_match_a_hand_calculation() {
        let chain = Chain::learn(&sentences(TINY), 1);
        // First sentence: "a", "cat" and the end are right. "ran" and "sat"
        // both followed "cat" once, and the tie goes to "ran", which is wrong.
        // Second: "a" is right, but it then says "cat". It has never seen
        // "fox", so it falls back to the commonest step, "a", and is wrong.
        let guesses = test_guesses(&chain, &sentences("a cat sat. a fox."));
        assert!((guesses.right - 4.0 / 7.0).abs() < 1e-12);
        assert!((guesses.familiar - 6.0 / 7.0).abs() < 1e-12);
    }

    #[test]
    fn spots_copies() {
        let original = sentences(TINY);
        let written = sentences("a cat sat. a dog ran.");
        assert_eq!(copied_share(&written, &original), 0.5);
    }
}

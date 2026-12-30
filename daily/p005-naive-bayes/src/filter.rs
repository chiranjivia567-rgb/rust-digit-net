//! Word counting and Bayes' rule.

use std::collections::BTreeMap;

/// How many times a word was seen in each kind of message.
#[derive(Default)]
struct Counts {
    spam: usize,
    normal: usize,
}

pub struct Filter {
    /// Kept in alphabetical order so that results always repeat.
    counts: BTreeMap<String, Counts>,
    spam_words: usize,
    normal_words: usize,
    /// How much likelier spam is before reading any words, as a logarithm.
    prior: f64,
    /// Added to every count. See `evidence`.
    smoothing: f64,
}

/// Splits a message into lowercase words. Digits are swapped for `0`, so that
/// "$500" and "$900" both count as "$000": the amount matters less than the
/// fact that there is one.
pub fn words(message: &str) -> Vec<String> {
    message
        .split(|c: char| !(c.is_alphanumeric() || c == '$' || c == '\''))
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_digit() { '0' } else { c })
                .collect()
        })
        .collect()
}

impl Filter {
    pub fn train(spam: &[&str], normal: &[&str], smoothing: f64) -> Self {
        assert!(!spam.is_empty() && !normal.is_empty(), "need both kinds");
        assert!(smoothing > 0.0, "smoothing must be above zero");
        let mut counts: BTreeMap<String, Counts> = BTreeMap::new();
        let mut spam_words = 0;
        for word in spam.iter().flat_map(|m| words(m)) {
            counts.entry(word).or_default().spam += 1;
            spam_words += 1;
        }
        let mut normal_words = 0;
        for word in normal.iter().flat_map(|m| words(m)) {
            counts.entry(word).or_default().normal += 1;
            normal_words += 1;
        }
        Self {
            counts,
            spam_words,
            normal_words,
            prior: (spam.len() as f64 / normal.len() as f64).ln(),
            smoothing,
        }
    }

    pub fn vocabulary_size(&self) -> usize {
        self.counts.len()
    }

    /// How strongly one word points to spam (above zero) or to a normal
    /// message (below zero): the logarithm of how much likelier the word is in
    /// spam. Words never seen in training say nothing, so they give `None`.
    ///
    /// Smoothing pretends that every word was seen a little in both kinds.
    /// Without it, one word that had only appeared in normal messages would
    /// make spam impossible, whatever the rest of the message said.
    pub fn evidence(&self, word: &str) -> Option<f64> {
        let counts = self.counts.get(word)?;
        let extra = self.smoothing * self.counts.len() as f64;
        let in_spam = (counts.spam as f64 + self.smoothing) / (self.spam_words as f64 + extra);
        let in_normal =
            (counts.normal as f64 + self.smoothing) / (self.normal_words as f64 + extra);
        Some((in_spam / in_normal).ln())
    }

    pub fn evidence_by_word(&self) -> Vec<(&str, f64)> {
        self.counts
            .keys()
            .filter_map(|word| Some((word.as_str(), self.evidence(word)?)))
            .collect()
    }

    /// The probability that a message is spam.
    ///
    /// Bayes' rule multiplies the prior by the likelihood of every word. The
    /// "naive" part is treating words as if they were independent. Adding
    /// logarithms does the same job as multiplying, without the result
    /// shrinking to zero on long messages.
    pub fn spam_probability(&self, message: &str) -> f64 {
        let score: f64 = self.prior
            + words(message)
                .iter()
                .filter_map(|word| self.evidence(word))
                .sum::<f64>();
        1.0 / (1.0 + (-score).exp())
    }

    pub fn is_spam(&self, message: &str) -> bool {
        self.spam_probability(message) > 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_tidies_words() {
        assert_eq!(
            words("WIN $500 now!! Don't wait, call 24/7"),
            ["win", "$000", "now", "don't", "wait", "call", "00", "0"]
        );
        assert!(words(" ?! ").is_empty());
    }

    #[test]
    fn matches_bayes_rule_worked_out_by_hand() {
        // Vocabulary: win, cash, lunch. Spam has 3 words and normal has 2.
        let filter = Filter::train(&["win cash", "win"], &["lunch cash"], 1.0);
        // "win":  (2+1)/(3+3) = 1/2 in spam, (0+1)/(2+3) = 1/5 in normal.
        // "cash": (1+1)/(3+3) = 1/3 in spam, (1+1)/(2+3) = 2/5 in normal.
        let spam = 2.0 / 3.0 * (1.0 / 2.0) * (1.0 / 3.0);
        let normal = 1.0 / 3.0 * (1.0 / 5.0) * (2.0 / 5.0);
        let expected = spam / (spam + normal);
        assert!((filter.spam_probability("Win cash!") - expected).abs() < 1e-12);
    }

    #[test]
    fn unknown_words_leave_only_the_prior() {
        let filter = Filter::train(&["win", "cash", "prize"], &["lunch"], 1.0);
        assert!((filter.spam_probability("zebra") - 0.75).abs() < 1e-12);
    }

    #[test]
    fn one_unseen_pairing_does_not_decide_everything() {
        let filter = Filter::train(&["win cash prize"], &["lunch at noon"], 1.0);
        let probability = filter.spam_probability("win cash prize lunch");
        assert!(probability > 0.5 && probability < 1.0);
    }

    #[test]
    fn long_messages_do_not_break_the_numbers() {
        let filter = Filter::train(&["win cash"], &["lunch today"], 1.0);
        assert!(filter.spam_probability(&"win ".repeat(10_000)) > 0.999);
        assert!(filter.spam_probability(&"lunch ".repeat(10_000)) < 0.001);
    }
}

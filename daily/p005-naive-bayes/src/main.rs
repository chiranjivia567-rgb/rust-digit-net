//! A naive Bayes spam filter. It counts how often each word appears in spam
//! and in normal messages, then uses those counts to weigh up new messages.

mod filter;
mod messages;

use filter::{Filter, words};
use messages::{NORMAL, NORMAL_TEST, SPAM, SPAM_TEST};

/// How the filter did on messages it was not trained on.
#[derive(Debug, Default, PartialEq)]
struct Results {
    spam_caught: usize,
    spam_missed: usize,
    normal_kept: usize,
    normal_blocked: usize,
}

impl Results {
    fn measure(filter: &Filter, spam: &[&str], normal: &[&str]) -> Self {
        let caught = spam.iter().filter(|m| filter.is_spam(m)).count();
        let blocked = normal.iter().filter(|m| filter.is_spam(m)).count();
        Self {
            spam_caught: caught,
            spam_missed: spam.len() - caught,
            normal_kept: normal.len() - blocked,
            normal_blocked: blocked,
        }
    }

    fn accuracy(&self) -> f64 {
        let right = self.spam_caught + self.normal_kept;
        let wrong = self.spam_missed + self.normal_blocked;
        right as f64 / (right + wrong) as f64
    }

    /// Of the messages called spam, the share that really were.
    fn precision(&self) -> f64 {
        self.spam_caught as f64 / (self.spam_caught + self.normal_blocked) as f64
    }

    /// Of the real spam, the share that was caught.
    fn recall(&self) -> f64 {
        self.spam_caught as f64 / (self.spam_caught + self.spam_missed) as f64
    }
}

fn main() {
    let filter = Filter::train(&SPAM, &NORMAL, 1.0);
    println!(
        "Trained on {} spam and {} normal messages ({} different words)\n",
        SPAM.len(),
        NORMAL.len(),
        filter.vocabulary_size()
    );

    let mut ranked = filter.evidence_by_word();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    println!("Strongest signs of spam:");
    for (word, evidence) in ranked.iter().take(6) {
        println!(
            "  {word:<10} {:>4.1} times likelier in spam",
            evidence.exp()
        );
    }
    println!("Strongest signs of a normal message:");
    for (word, evidence) in ranked.iter().rev().take(6) {
        println!(
            "  {word:<10} {:>4.1} times likelier in normal messages",
            (-evidence).exp()
        );
    }

    let results = Results::measure(&filter, &SPAM_TEST, &NORMAL_TEST);
    println!(
        "\nOn {} new messages (always guessing one answer would score 50%):",
        SPAM_TEST.len() + NORMAL_TEST.len()
    );
    println!("                 called spam   called normal");
    println!(
        "  really spam    {:>11}   {:>13}",
        results.spam_caught, results.spam_missed
    );
    println!(
        "  really normal  {:>11}   {:>13}",
        results.normal_blocked, results.normal_kept
    );
    println!(
        "  accuracy {:.1}%, precision {:.1}%, recall {:.1}%",
        results.accuracy() * 100.0,
        results.precision() * 100.0,
        results.recall() * 100.0
    );

    println!("\nMistakes:");
    let labelled = SPAM_TEST.iter().map(|m| (m, true));
    for (message, spam) in labelled.chain(NORMAL_TEST.iter().map(|m| (m, false))) {
        if filter.is_spam(message) != spam {
            println!(
                "  {:>5.1}% spam, really {}: \"{message}\"",
                filter.spam_probability(message) * 100.0,
                if spam { "spam" } else { "normal" }
            );
        }
    }

    // The score is a sum with one part per word, so a decision can be read.
    let message = SPAM_TEST[0];
    println!(
        "\nWhy \"{message}\" is {:.1}% spam:",
        filter.spam_probability(message) * 100.0
    );
    for word in words(message) {
        match filter.evidence(&word) {
            Some(evidence) => println!("  {word:<10} {evidence:+.2}"),
            None => println!("  {word:<10} never seen, ignored"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn beats_guessing_on_new_messages() {
        let filter = Filter::train(&SPAM, &NORMAL, 1.0);
        let results = Results::measure(&filter, &SPAM_TEST, &NORMAL_TEST);
        assert!(results.accuracy() > 0.75, "{results:?}");
    }

    #[test]
    fn test_messages_were_not_used_for_training() {
        let known: HashSet<&str> = SPAM.into_iter().chain(NORMAL).collect();
        assert_eq!(known.len(), SPAM.len() + NORMAL.len());
        assert!(
            SPAM_TEST
                .iter()
                .chain(&NORMAL_TEST)
                .all(|m| !known.contains(m))
        );
    }

    #[test]
    fn scores_match_a_hand_calculation() {
        let results = Results {
            spam_caught: 6,
            spam_missed: 2,
            normal_kept: 9,
            normal_blocked: 3,
        };
        assert_eq!(results.accuracy(), 0.75);
        assert_eq!(results.recall(), 0.75);
        assert!((results.precision() - 2.0 / 3.0).abs() < 1e-12);
    }
}

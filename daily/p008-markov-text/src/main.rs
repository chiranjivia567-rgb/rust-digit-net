//! A Markov chain that writes sentences. It counts which word follows which in
//! a short text, then writes by hopping from word to word using those counts.

mod chain;
mod rng;
mod story;

use std::collections::HashSet;

use chain::{Chain, Step, copied_share, sentences, test_guesses};
use rng::Rng;
use story::{STORY, UNSEEN};

const LONGEST: usize = 40;

fn show(sentence: &[&str]) -> String {
    let cut = if sentence.len() == LONGEST {
        "..."
    } else {
        "."
    };
    sentence.join(" ") + cut
}

fn main() {
    let story = sentences(STORY);
    let unseen = sentences(UNSEEN);
    let words: usize = story.iter().map(Vec::len).sum();
    let different: HashSet<&str> = story.iter().flatten().copied().collect();
    println!(
        "Learned from {} sentences: {words} words, {} of them different\n",
        story.len(),
        different.len()
    );

    let pairs = Chain::learn(&story, 1);
    println!("What follows each word:");
    for word in ["old", "grey", "looked"] {
        let followers: Vec<String> = pairs
            .followers(&[word])
            .into_iter()
            .take(4)
            .map(|(step, count)| match step {
                Step::Word(next) => format!("{next} x{count}"),
                Step::End => format!("(end) x{count}"),
            })
            .collect();
        println!("  {word:<7} {}", followers.join(", "));
    }

    let mut rng = Rng::new(8);
    for (order, name) in [(1, "one word"), (2, "two words")] {
        let chain = Chain::learn(&story, order);
        println!("\nNew sentences, looking back {name}:");
        let mut shown = 0;
        while shown < 4 {
            let sentence = chain.write(LONGEST, &mut rng);
            if !story.contains(&sentence) {
                println!("  {}", show(&sentence));
                shown += 1;
            }
        }
    }

    // A longer memory writes better English, but leaves so few choices that
    // the chain ends up reciting the text. It also meets more situations that
    // it has never seen.
    println!("\nWhat a longer memory changes:");
    println!("  looks back   choices   copied sentences   next word right   seen before");
    for order in 0..=4 {
        let chain = Chain::learn(&story, order);
        let written: Vec<_> = (0..2000).map(|_| chain.write(LONGEST, &mut rng)).collect();
        let guesses = test_guesses(&chain, &unseen);
        println!(
            "  {order:>10}   {:>7.1}   {:>15.1}%   {:>14.1}%   {:>10.1}%",
            chain.average_choices(),
            copied_share(&written, &story) * 100.0,
            guesses.right * 100.0,
            guesses.familiar * 100.0
        );
    }
    println!(
        "  (The last two columns use {} sentences that were kept back.)",
        unseen.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_back_sentences_are_not_in_the_story() {
        let story = sentences(STORY);
        assert!(sentences(UNSEEN).iter().all(|s| !story.contains(s)));
    }

    #[test]
    fn word_pairs_guess_better_than_the_commonest_word() {
        let story = sentences(STORY);
        let unseen = sentences(UNSEEN);
        let right = |order| test_guesses(&Chain::learn(&story, order), &unseen).right;
        assert!(right(1) > right(0) + 0.1);
    }

    #[test]
    fn longer_memories_copy_more() {
        let story = sentences(STORY);
        let mut rng = Rng::new(9);
        let mut copied = |order| {
            let chain = Chain::learn(&story, order);
            let written: Vec<_> = (0..1000).map(|_| chain.write(LONGEST, &mut rng)).collect();
            copied_share(&written, &story)
        };
        assert!(copied(1) < copied(2) && copied(2) < copied(4));
    }
}

//! A small search engine. It finds the notes that best fit a question by
//! giving more weight to rare words, and forgives typing mistakes.

mod documents;
mod index;
mod judge;
mod rng;
mod spelling;
mod text;

use documents::DOCUMENTS;
use index::{Hit, Index, RANKINGS, Ranking};
use judge::{Case, Score, missing_sentences, questions, score};
use rng::Rng;
use spelling::{Speller, misspell};
use text::{stem, words};

/// How many times a new typing mistake is put into every question.
const TYPO_ROUNDS: usize = 20;

fn full_texts() -> Vec<String> {
    DOCUMENTS
        .iter()
        .map(|d| format!("{}. {}", d.title, d.body))
        .collect()
}

fn build(texts: &[String]) -> Index {
    Index::build(texts.iter().map(String::as_str))
}

fn places(hits: &[Hit]) -> Vec<usize> {
    hits.iter().map(|hit| hit.document).collect()
}

/// The sentence that fits the query best, going by the rarity of the words
/// that they share.
fn best_sentence<'a>(index: &Index, query: &str, body: &'a str) -> &'a str {
    let wanted: Vec<String> = words(query).map(|w| stem(&w)).collect();
    let value = |sentence: &str| -> f64 {
        let mut stems: Vec<String> = words(sentence).map(|w| stem(&w)).collect();
        stems.sort();
        stems.dedup();
        stems
            .iter()
            .filter(|s| wanted.contains(s))
            .map(|s| index.rarity(s))
            .sum()
    };
    let mut best = ("", -1.0);
    for sentence in body.trim_end_matches('.').split(". ") {
        let value = value(sentence);
        if value > best.1 {
            best = (sentence, value);
        }
    }
    best.0
}

fn show_search(index: &Index, speller: &Speller, typed: &str) {
    println!("> {typed}");
    let (query, changes) = speller.correct_query(typed);
    for (from, to) in changes {
        println!("  ({from} is not in any note, so searching for {to})");
    }
    let hits = index.search(&query, Ranking::TfIdfCosine);
    if hits.is_empty() {
        println!("  Nothing found.");
    }
    for (place, hit) in hits.iter().take(3).enumerate() {
        let note = &DOCUMENTS[hit.document];
        println!("  {}. {} ({:.2})", place + 1, note.title, hit.score);
        if place == 0 {
            println!("     \"{}.\"", best_sentence(index, &query, note.body));
            let parts: Vec<String> = index
                .explain(&query, hit.document)
                .iter()
                .filter(|(_, part)| *part >= 0.01)
                .take(4)
                .map(|(stem, part)| format!("{stem} {:.0}%", part * 100.0))
                .collect();
            println!("     because of: {}", parts.join(", "));
        }
    }
    println!();
}

fn print_score(name: &str, score: Score) {
    println!(
        "  {name:<24} {:>6.1}%   {:>10.1}%   {:>8.3}",
        score.first * 100.0,
        score.top_three * 100.0,
        score.reciprocal_rank
    );
}

fn compare_rankings(index: &Index, cases: &[Case]) {
    println!("                            first   first three   1 / place");
    for (name, ranking) in RANKINGS {
        let result = score(cases, |query| places(&index.search(query, ranking)));
        print_score(name, result);
    }
}

/// Every question several times over, each with a different mistake in it.
fn with_typos(cases: &[Case], rng: &mut Rng) -> Vec<Case> {
    let mut all = Vec::new();
    for _ in 0..TYPO_ROUNDS {
        for case in cases {
            all.push(Case {
                query: misspell(&case.query, rng),
                answers: case.answers.clone(),
            });
        }
    }
    all
}

fn main() {
    let texts = full_texts();
    let index = build(&texts);
    let speller = Speller::new(texts.iter().map(String::as_str));

    // Anything typed after the command is a search.
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if !typed.is_empty() {
        show_search(&index, &speller, &typed.join(" "));
        return;
    }

    println!(
        "{} notes, {} words, {} different stems\n",
        texts.len(),
        texts.iter().map(|t| words(t).count()).sum::<usize>(),
        index.stems()
    );
    println!("How much a word counts (notes that contain it):");
    for word in ["the", "water", "battery", "bicycle", "yeast", "router"] {
        println!(
            "  {word:<9} {:.2}  ({})",
            index.rarity(&stem(word)),
            index.documents_with(word)
        );
    }
    println!();

    for query in [
        "how do I stop a loaf from going stale",
        "my phone dies in winter when it is cold",
        "cleaning a bicylce chian",
        "quantum physics",
    ] {
        show_search(&index, &speller, query);
    }

    let cases = questions();
    println!("{} questions with known answers:\n", cases.len());
    compare_rankings(&index, &cases);

    println!("\nQuestions where the best ranking puts a wrong note first:");
    for case in &cases {
        let hits = places(&index.search(&case.query, Ranking::TfIdfCosine));
        if !hits.first().is_some_and(|d| case.answers.contains(d)) {
            println!("  {}", case.query);
            if let Some(first) = hits.first() {
                println!("    found:  {}", DOCUMENTS[*first].title);
            }
            println!("    wanted: {}", DOCUMENTS[case.answers[0]].title);
        }
    }

    let (shorter, missing) = missing_sentences(&DOCUMENTS);
    println!(
        "\nFinding the note that a missing sentence was cut from ({} sentences):\n",
        missing.len()
    );
    compare_rankings(&build(&shorter), &missing);

    let search = |query: &str| places(&index.search(query, Ranking::TfIdfCosine));
    let corrected = |query: &str| search(&speller.correct_query(query).0);
    let typos = with_typos(&cases, &mut Rng::new(15));
    println!(
        "\nThe questions again, with a mistake in the longest word ({} tries):\n",
        typos.len()
    );
    println!("                            first   first three   1 / place");
    print_score("not corrected", score(&typos, search));
    print_score("corrected", score(&typos, corrected));
    print_score("no mistakes", score(&cases, search));
    print_score("no mistakes, corrected", score(&cases, corrected));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(index: &Index, cases: &[Case], ranking: Ranking) -> Score {
        score(cases, |query| places(&index.search(query, ranking)))
    }

    #[test]
    fn tf_idf_beats_counting_words() {
        let index = build(&full_texts());
        let (shorter, missing) = missing_sentences(&DOCUMENTS);
        for (index, cases) in [(index, questions()), (build(&shorter), missing)] {
            let simple = result(&index, &cases, Ranking::WordCount);
            let best = result(&index, &cases, Ranking::TfIdfCosine);
            assert!(best.reciprocal_rank > simple.reciprocal_rank + 0.1);
            assert!(best.first > simple.first);
        }
    }

    #[test]
    fn correcting_typos_helps() {
        let texts = full_texts();
        let index = build(&texts);
        let speller = Speller::new(texts.iter().map(String::as_str));
        let typos = with_typos(&questions(), &mut Rng::new(70));
        let search = |query: &str| places(&index.search(query, Ranking::TfIdfCosine));
        let without = score(&typos, search);
        let with = score(&typos, |q| search(&speller.correct_query(q).0));
        assert!(with.reciprocal_rank > without.reciprocal_rank);
    }

    #[test]
    fn quotes_the_sentence_that_fits() {
        let index = build(&full_texts());
        let body = DOCUMENTS[0].body;
        let sentence = best_sentence(&index, "frozen toaster", body);
        assert_eq!(sentence, "Frozen slices can go straight into the toaster");
    }
}

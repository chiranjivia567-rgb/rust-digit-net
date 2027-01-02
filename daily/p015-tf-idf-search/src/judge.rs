//! Measuring how good a search engine is. That takes questions whose right
//! answers are known.

use crate::documents::{DOCUMENTS, Document};

/// A question, with the titles of the notes that answer it. These were written
/// by hand along with the notes, which makes them easier than questions from
/// a stranger, but the engine was not adjusted to them.
pub const QUESTIONS: [(&str, &[&str]); 30] = [
    (
        "how do I stop a loaf from going stale",
        &["Keeping bread fresh"],
    ),
    (
        "baking with wild yeast",
        &["A simple sourdough starter", "Why dough rises"],
    ),
    ("what does kneading do to the gluten", &["Why dough rises"]),
    (
        "how much water for a cup of rice",
        &["Cooking rice without a cooker"],
    ),
    ("my blade is blunt", &["Sharpening a kitchen knife"]),
    (
        "how do I stop a pan from rusting",
        &["Looking after a cast iron pan"],
    ),
    ("why is my tea so bitter", &["Brewing green tea"]),
    ("should I grind beans every day", &["Storing coffee beans"]),
    (
        "there is a hole in the inner tube",
        &["Fixing a flat bicycle tyre"],
    ),
    (
        "how much oil to put on a chain",
        &["Cleaning a bicycle chain"],
    ),
    (
        "the brake lever is loose and touches the handlebar",
        &["Adjusting bicycle brakes"],
    ),
    (
        "do I need a new helmet after a crash",
        &["Choosing a bicycle helmet"],
    ),
    (
        "is it bad to keep a phone fully charged",
        &["Making a phone battery last"],
    ),
    (
        "my phone dies in winter when it is cold",
        &["Why batteries fail in the cold"],
    ),
    (
        "do panels make power on cloudy days",
        &["How solar panels work"],
    ),
    (
        "how much energy does a heater use in an hour",
        &["Reading an electricity bill"],
    ),
    (
        "a password that is easy to remember",
        &["Choosing a strong password"],
    ),
    (
        "a message asks me for a code from the bank",
        &["Spotting a scam email"],
    ),
    (
        "how many copies of my pictures should I keep",
        &["Backing up photos"],
    ),
    ("where should I put the router", &["Better home wifi"]),
    (
        "the roots of my plant are starting to rot",
        &["Watering house plants"],
    ),
    (
        "how much sun does a tomato plant need",
        &["Growing tomatoes in pots"],
    ),
    ("the heap smells and it is too wet", &["Making compost"]),
    (
        "what can I do about the animals that eat my lettuce at night",
        &["Keeping slugs off lettuce"],
    ),
    (
        "I am afraid of putting my face under water",
        &["Learning to swim as an adult"],
    ),
    ("I cannot fall asleep at night", &["Sleeping better"]),
    (
        "how long should I hold a burn under the water",
        &["Treating a small burn"],
    ),
    (
        "how can I learn and remember more",
        &[
            "Remembering what you study",
            "Learning new words in a language",
        ],
    ),
    (
        "is flying east harder than flying west",
        &["Getting over jet lag"],
    ),
    (
        "how far away is the storm after a flash",
        &["Staying safe in a thunderstorm"],
    ),
];

/// A query with the positions of the documents that answer it.
pub struct Case {
    pub query: String,
    pub answers: Vec<usize>,
}

pub fn questions() -> Vec<Case> {
    QUESTIONS
        .iter()
        .map(|(query, titles)| Case {
            query: (*query).to_string(),
            answers: titles
                .iter()
                .map(|title| {
                    DOCUMENTS
                        .iter()
                        .position(|d| d.title == *title)
                        .expect("every answer is the title of a note")
                })
                .collect(),
        })
        .collect()
}

/// A second test that nobody had to write: cut the last sentence off every
/// note, search the shortened notes for it, and see whether its own note comes
/// first. Returns the shortened texts and the queries.
pub fn missing_sentences(documents: &[Document]) -> (Vec<String>, Vec<Case>) {
    documents
        .iter()
        .enumerate()
        .map(|(position, document)| {
            let body = document.body.trim_end_matches('.');
            let (rest, last) = body
                .rsplit_once(". ")
                .expect("every note has two sentences");
            let case = Case {
                query: last.to_string(),
                answers: vec![position],
            };
            (format!("{}. {rest}.", document.title), case)
        })
        .unzip()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    /// How often the first result is a right one.
    pub first: f64,
    /// How often a right one is among the first three.
    pub top_three: f64,
    /// One divided by the position of the first right result, on average: 1 if
    /// it always comes first, 0.5 if it always comes second, and so on.
    pub reciprocal_rank: f64,
}

/// Runs every query. `search` returns document positions, best first.
pub fn score(cases: &[Case], search: impl Fn(&str) -> Vec<usize>) -> Score {
    let mut score = Score::default();
    let part = 1.0 / cases.len() as f64;
    for case in cases {
        let results = search(&case.query);
        if let Some(place) = results.iter().position(|d| case.answers.contains(d)) {
            score.first += part * f64::from(place == 0);
            score.top_three += part * f64::from(place < 3);
            score.reciprocal_rank += part / (place + 1) as f64;
        }
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_matches_an_answer_by_hand() {
        let case = |answer| Case {
            query: String::new(),
            answers: vec![answer],
        };
        // Found in first place, in fourth place, and not at all.
        let result = score(&[case(7), case(1), case(9)], |_| vec![7, 5, 3, 1]);
        assert!((result.first - 1.0 / 3.0).abs() < 1e-12);
        assert!((result.top_three - 1.0 / 3.0).abs() < 1e-12);
        assert!((result.reciprocal_rank - (1.0 + 0.25) / 3.0).abs() < 1e-12);
    }

    #[test]
    fn missing_sentences_are_really_missing() {
        let (texts, cases) = missing_sentences(&DOCUMENTS);
        assert_eq!(texts.len(), DOCUMENTS.len());
        for (text, case) in texts.iter().zip(&cases) {
            assert!(!text.contains(&case.query));
            assert!(DOCUMENTS[case.answers[0]].body.contains(&case.query));
        }
    }

    #[test]
    fn every_question_has_an_answer() {
        assert!(questions().iter().all(|case| !case.answers.is_empty()));
    }
}

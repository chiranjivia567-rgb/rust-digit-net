//! Growing a tree of yes/no questions, one split at a time.

use crate::data::{Day, FEATURES};

/// A question about one feature: "is it below the threshold?"
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Question {
    pub feature: usize,
    pub threshold: f64,
}

impl Question {
    pub fn ask(&self, features: &[f64; FEATURES]) -> bool {
        features[self.feature] < self.threshold
    }
}

pub enum Tree {
    Leaf {
        hiked: usize,
        total: usize,
    },
    Branch {
        question: Question,
        /// How much the question tidied up the days that reached it. See
        /// `importance`.
        gain: f64,
        yes: Box<Tree>,
        no: Box<Tree>,
    },
}

/// How mixed a group is, from 0 (all the same answer) to 0.5 (half and half).
/// It is the chance that two days picked at random from the group disagree.
pub fn gini(hiked: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let share = hiked as f64 / total as f64;
    2.0 * share * (1.0 - share)
}

fn count_hiked(days: &[&Day]) -> usize {
    days.iter().filter(|d| d.hiked).count()
}

/// Tries every feature and every useful threshold, and returns the question
/// that leaves the two sides least mixed, with its gain. There is no question
/// to ask if all the days have identical features.
///
/// Sorting by the feature first means that moving the threshold up by one day
/// only changes a running count, so there is no need to recount both sides.
pub fn best_question(days: &[&Day]) -> Option<(Question, f64)> {
    let total = days.len();
    let hiked = count_hiked(days);
    let mut best: Option<(Question, f64)> = None;
    let mut sorted = days.to_vec();
    for feature in 0..FEATURES {
        sorted.sort_by(|a, b| a.features[feature].total_cmp(&b.features[feature]));
        let mut hiked_below = 0;
        for below in 1..total {
            hiked_below += usize::from(sorted[below - 1].hiked);
            let low = sorted[below - 1].features[feature];
            let high = sorted[below].features[feature];
            if low == high {
                continue; // No threshold can separate equal values.
            }
            let mixed = below as f64 * gini(hiked_below, below)
                + (total - below) as f64 * gini(hiked - hiked_below, total - below);
            let gain = total as f64 * gini(hiked, total) - mixed;
            if best.is_none_or(|(_, best_gain)| gain > best_gain) {
                let threshold = (low + high) / 2.0;
                best = Some((Question { feature, threshold }, gain));
            }
        }
    }
    best
}

impl Tree {
    /// Splits the days with the best question, then does the same to each
    /// side, until a side agrees or `max_depth` questions have been asked.
    ///
    /// This is greedy: it takes the best question now, without checking
    /// whether a worse one would allow better questions later.
    pub fn grow(days: &[&Day], max_depth: usize) -> Self {
        assert!(!days.is_empty(), "need at least one day");
        let (hiked, total) = (count_hiked(days), days.len());
        let leaf = Tree::Leaf { hiked, total };
        if max_depth == 0 || hiked == 0 || hiked == total {
            return leaf;
        }
        let Some((question, gain)) = best_question(days) else {
            return leaf;
        };
        let (yes, no): (Vec<&Day>, Vec<&Day>) =
            days.iter().partition(|d| question.ask(&d.features));
        Tree::Branch {
            question,
            gain,
            yes: Box::new(Tree::grow(&yes, max_depth - 1)),
            no: Box::new(Tree::grow(&no, max_depth - 1)),
        }
    }

    /// Follows the questions down to a leaf and returns the share of training
    /// days there on which the hiker went out. `visit` sees each question on
    /// the way, with its answer.
    pub fn follow(
        &self,
        features: &[f64; FEATURES],
        mut visit: impl FnMut(&Question, bool),
    ) -> f64 {
        let mut node = self;
        loop {
            match node {
                Tree::Leaf { hiked, total } => return *hiked as f64 / *total as f64,
                Tree::Branch {
                    question, yes, no, ..
                } => {
                    let answer = question.ask(features);
                    visit(question, answer);
                    node = if answer { yes } else { no };
                }
            }
        }
    }

    pub fn predict(&self, features: &[f64; FEATURES]) -> bool {
        self.follow(features, |_, _| {}) > 0.5
    }

    pub fn leaves(&self) -> usize {
        match self {
            Tree::Leaf { .. } => 1,
            Tree::Branch { yes, no, .. } => yes.leaves() + no.leaves(),
        }
    }

    /// The share of all the tidying up that was done by each feature.
    pub fn importance(&self) -> [f64; FEATURES] {
        let mut gains = [0.0; FEATURES];
        self.add_gains(&mut gains);
        let sum: f64 = gains.iter().sum();
        if sum > 0.0 {
            gains = gains.map(|gain| gain / sum);
        }
        gains
    }

    fn add_gains(&self, gains: &mut [f64; FEATURES]) {
        if let Tree::Branch {
            question,
            gain,
            yes,
            no,
        } = self
        {
            gains[question.feature] += gain;
            yes.add_gains(gains);
            no.add_gains(gains);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::make_days;
    use crate::rng::Rng;

    fn day(a: f64, b: f64, hiked: bool) -> Day {
        Day {
            features: [a, b, 0.0, 0.0],
            hiked,
        }
    }

    #[test]
    fn gini_matches_known_values() {
        assert_eq!(gini(0, 8), 0.0);
        assert_eq!(gini(8, 8), 0.0);
        assert_eq!(gini(4, 8), 0.5);
        assert_eq!(gini(2, 8), 0.375);
    }

    #[test]
    fn finds_the_obvious_question() {
        let days = [
            day(1.0, 5.0, true),
            day(2.0, 1.0, true),
            day(6.0, 4.0, false),
            day(8.0, 2.0, false),
        ];
        let (question, gain) = best_question(&days.iter().collect::<Vec<_>>()).unwrap();
        assert_eq!((question.feature, question.threshold), (0, 4.0));
        // Four days at 0.5 become two groups that are not mixed at all.
        assert_eq!(gain, 2.0);
    }

    #[test]
    fn best_question_agrees_with_recounting_every_split() {
        let days = make_days(120, &mut Rng::new(3));
        let days: Vec<&Day> = days.iter().collect();
        let side = |question: Question, answer: bool| {
            let group: Vec<&Day> = days
                .iter()
                .copied()
                .filter(|d| question.ask(&d.features) == answer)
                .collect();
            group.len() as f64 * gini(count_hiked(&group), group.len())
        };
        let before = days.len() as f64 * gini(count_hiked(&days), days.len());
        let mut best = 0.0_f64;
        for feature in 0..FEATURES {
            for day in &days {
                let threshold = day.features[feature] + 0.5;
                let question = Question { feature, threshold };
                best = best.max(before - side(question, true) - side(question, false));
            }
        }
        let (question, gain) = best_question(&days).unwrap();
        assert!((gain - best).abs() < 1e-9);
        assert!((before - side(question, true) - side(question, false) - gain).abs() < 1e-9);
    }

    #[test]
    fn solves_xor_although_the_first_question_gains_nothing() {
        let days = [
            day(0.0, 0.0, false),
            day(0.0, 1.0, true),
            day(1.0, 0.0, true),
            day(1.0, 1.0, false),
        ];
        let tree = Tree::grow(&days.iter().collect::<Vec<_>>(), 2);
        assert!(days.iter().all(|d| tree.predict(&d.features) == d.hiked));
    }

    #[test]
    fn identical_days_that_disagree_become_one_leaf() {
        let days = [
            day(1.0, 1.0, true),
            day(1.0, 1.0, true),
            day(1.0, 1.0, false),
        ];
        let tree = Tree::grow(&days.iter().collect::<Vec<_>>(), 10);
        assert_eq!(tree.leaves(), 1);
        assert!((tree.follow(&[1.0; FEATURES], |_, _| {}) - 2.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn never_asks_more_questions_than_allowed() {
        let days = make_days(300, &mut Rng::new(4));
        let tree = Tree::grow(&days.iter().collect::<Vec<_>>(), 3);
        assert!(tree.leaves() <= 8);
        for day in &days {
            let mut asked = 0;
            tree.follow(&day.features, |_, _| asked += 1);
            assert!(asked <= 3);
        }
    }
}

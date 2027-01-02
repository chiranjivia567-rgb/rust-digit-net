//! A random forest: many decision trees, each a little different, that vote.
//! One deep tree learns the mistakes in its data by heart. A crowd of them
//! learns different mistakes, and those mostly cancel out.

mod data;
mod forest;
mod rng;
mod tree;

use data::{Cup, FEATURES, NAMES, make_cups, true_rule};
use forest::Forest;
use rng::Rng;
use tree::{Limits, Tree};

const TRAIN: usize = 500;
const TEST: usize = 4000;
const TREES: usize = 101;
/// The comparison is repeated on this many new sets of cups.
const REPEATS: usize = 20;
/// How many features each question may choose from.
const CHOICES: [usize; 5] = [1, 2, 3, 5, FEATURES];

fn accuracy(cups: &[Cup], predict: impl Fn(&[f64; FEATURES]) -> bool) -> f64 {
    let right = cups
        .iter()
        .filter(|c| predict(&c.features) == c.liked)
        .count();
    right as f64 / cups.len() as f64
}

fn majority(forest: &Forest, features: &[f64; FEATURES], trees: usize) -> bool {
    2 * forest.votes(features, trees) > trees
}

fn grow_tree(cups: &[Cup], depth: usize, rng: &mut Rng) -> Tree {
    let mut rows: Vec<usize> = (0..cups.len()).collect();
    let features = FEATURES;
    Tree::grow(cups, &mut rows, Limits { depth, features }, rng)
}

/// A single tree given a fair chance: its depth is chosen on a quarter of the
/// training cups, then it is grown again on all of them.
fn careful_tree(cups: &[Cup], rng: &mut Rng) -> Tree {
    let (check, learn) = cups.split_at(cups.len() / 4);
    let mut best = (0, 0.0);
    for depth in 0..=12 {
        let tree = grow_tree(learn, depth, rng);
        let score = accuracy(check, |f| tree.predict(f));
        if score > best.1 {
            best = (depth, score);
        }
    }
    grow_tree(cups, best.0, rng)
}

/// What is measured for one number of features per question.
#[derive(Clone, Copy, Default)]
struct Row {
    /// How often one tree of the forest is right.
    one_tree: f64,
    /// How often two trees of the forest give the same answer.
    agree: f64,
    out_of_bag: f64,
    forest: f64,
}

fn measure(forest: &Forest, train: &[Cup], test: &[Cup]) -> Row {
    let trees = forest.len() as f64;
    let mut row = Row {
        out_of_bag: forest.out_of_bag(train, forest.len()),
        ..Row::default()
    };
    for cup in test {
        let liked = forest.votes(&cup.features, forest.len()) as f64;
        let right = if cup.liked { liked } else { trees - liked };
        let other = trees - liked;
        row.one_tree += right / trees;
        row.agree += (liked * (liked - 1.0) + other * (other - 1.0)) / (trees * (trees - 1.0));
        row.forest += f64::from(2.0 * right > trees);
    }
    let count = test.len() as f64;
    row.one_tree /= count;
    row.agree /= count;
    row.forest /= count;
    row
}

/// Average scores over many sets of cups.
#[derive(Default)]
struct Comparison {
    same_answer: f64,
    deep_tree: f64,
    careful_tree: f64,
    /// The forest whose number of features did best out of bag.
    chosen: f64,
    /// On how many sets the chosen forest beat the careful tree.
    wins: usize,
    rule: f64,
    rows: [Row; CHOICES.len()],
}

fn compare(repeats: usize, trees: usize, rng: &mut Rng) -> Comparison {
    let mut sum = Comparison::default();
    let part = 1.0 / repeats as f64;
    for _ in 0..repeats {
        let train = make_cups(TRAIN, rng);
        let test = make_cups(TEST, rng);
        let single = |tree: Tree| accuracy(&test, |f| tree.predict(f));
        sum.same_answer += part * single(grow_tree(&train, 0, rng));
        sum.deep_tree += part * single(grow_tree(&train, usize::MAX, rng));
        let careful = single(careful_tree(&train, rng));
        sum.careful_tree += part * careful;
        sum.rule += part * accuracy(&test, true_rule);

        let mut chosen = Row::default();
        for (total, features) in sum.rows.iter_mut().zip(CHOICES) {
            let forest = Forest::grow(&train, trees, features, rng);
            let row = measure(&forest, &train, &test);
            total.one_tree += part * row.one_tree;
            total.agree += part * row.agree;
            total.out_of_bag += part * row.out_of_bag;
            total.forest += part * row.forest;
            if row.out_of_bag > chosen.out_of_bag {
                chosen = row;
            }
        }
        sum.chosen += part * chosen.forest;
        sum.wins += usize::from(chosen.forest > careful);
    }
    sum
}

fn main() {
    let mut rng = Rng::new(13);
    let train = make_cups(TRAIN, &mut rng);
    let test = make_cups(TEST, &mut rng);
    println!("{TRAIN} cups of coffee to learn from, {TEST} to test on\n");

    println!("One forest as it grows, with 3 features to choose from per question:");
    println!("  trees   training   out of bag    test");
    let forest = Forest::grow(&train, 301, 3, &mut rng);
    for trees in [1, 3, 11, 31, 101, 301] {
        println!(
            "  {trees:>5}   {:>7.1}%   {:>9.1}%  {:>5.1}%",
            accuracy(&train, |f| majority(&forest, f, trees)) * 100.0,
            forest.out_of_bag(&train, trees) * 100.0,
            accuracy(&test, |f| majority(&forest, f, trees)) * 100.0
        );
    }

    println!("\nAccuracy lost by a tree when one feature is shuffled:");
    for (name, lost) in NAMES.iter().zip(forest.importance(&train, &mut rng)) {
        let bar = "#".repeat((lost * 200.0).round().max(0.0) as usize);
        println!("  {name:<14} {:>5.1}%  {bar}", lost * 100.0);
    }

    println!("\nHow sure the forest is, on the test cups:");
    println!("  trees that agree    cups    right");
    for (low, high) in [(50, 60), (60, 70), (70, 80), (80, 90), (90, 101)] {
        let group: Vec<bool> = test
            .iter()
            .filter_map(|cup| {
                let liked = forest.votes(&cup.features, 301);
                let side = liked.max(301 - liked);
                (low * 301..high * 301)
                    .contains(&(side * 100))
                    .then_some((2 * liked > 301) == cup.liked)
            })
            .collect();
        let right = group.iter().filter(|r| **r).count();
        println!(
            "  {low:>3}% to {:>3}%    {:>7}   {:>5.1}%",
            high.min(100),
            group.len(),
            right as f64 / group.len().max(1) as f64 * 100.0
        );
    }

    let result = compare(REPEATS, TREES, &mut rng);
    println!("\nAverage over {REPEATS} new sets of cups, {TREES} trees in each forest:");
    println!("  features per question   one tree   two agree   out of bag   forest");
    for (row, features) in result.rows.iter().zip(CHOICES) {
        println!(
            "  {features:>21}   {:>7.1}%   {:>8.1}%   {:>9.1}%   {:>5.1}%",
            row.one_tree * 100.0,
            row.agree * 100.0,
            row.out_of_bag * 100.0,
            row.forest * 100.0
        );
    }
    println!("\nOn the test cups, averaged over the same sets:");
    for (name, score) in [
        ("same answer", result.same_answer),
        ("one deep tree", result.deep_tree),
        ("one tree, chosen depth", result.careful_tree),
        ("forest, chosen out of bag", result.chosen),
        ("true rule", result.rule),
    ] {
        println!("  {name:<27} {:>5.1}%", score * 100.0);
    }
    println!(
        "\nThe chosen forest beat the single tree with a chosen depth on {} of {REPEATS} sets.",
        result.wins
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_beats_single_trees_on_new_cups() {
        let result = compare(5, 51, &mut Rng::new(50));
        assert!(result.chosen > result.careful_tree + 0.03);
        assert!(result.chosen > result.deep_tree + 0.03);
        assert!(result.chosen < result.rule);
    }

    #[test]
    fn fewer_features_make_the_trees_more_different() {
        let result = compare(3, 51, &mut Rng::new(51));
        let agree = result.rows.map(|row| row.agree);
        assert!(agree.is_sorted(), "{agree:?}");
    }
}

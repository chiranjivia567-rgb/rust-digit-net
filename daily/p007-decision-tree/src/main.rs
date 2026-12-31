//! A decision tree: a set of if/else questions learned from examples. Here it
//! works out when a hiker goes out, from the weather, and it can be read by a
//! person afterwards.

mod data;
mod rng;
mod tree;

use data::{Day, FEATURES, NAMES, UNITS, make_days, true_rule};
use rng::Rng;
use tree::{Question, Tree};

const DEEPEST: usize = 14;

fn accuracy(days: &[Day], predict: impl Fn(&[f64; FEATURES]) -> bool) -> f64 {
    let right = days
        .iter()
        .filter(|d| predict(&d.features) == d.hiked)
        .count();
    right as f64 / days.len() as f64
}

/// Grows a tree of every depth from 0 to `DEEPEST`.
fn grow_all(train: &[Day]) -> Vec<Tree> {
    let days: Vec<&Day> = train.iter().collect();
    (0..=DEEPEST).map(|d| Tree::grow(&days, d)).collect()
}

/// The depth that does best on the validation days. Ties go to the smaller
/// tree. Training days cannot be used for this: they always prefer the
/// deepest tree, because it has memorised them.
fn choose_depth(trees: &[Tree], validation: &[Day]) -> usize {
    let mut best = (0, 0.0);
    for (depth, tree) in trees.iter().enumerate() {
        let score = accuracy(validation, |f| tree.predict(f));
        if score > best.1 {
            best = (depth, score);
        }
    }
    best.0
}

fn describe(question: &Question) -> String {
    let Question { feature, threshold } = *question;
    format!("{} below {threshold}{}", NAMES[feature], UNITS[feature])
}

fn print_tree(tree: &Tree, indent: usize) {
    let space = "  ".repeat(indent);
    match tree {
        Tree::Leaf { hiked, total } => {
            let answer = if 2 * hiked > *total {
                "HIKE"
            } else {
                "stay in"
            };
            println!("{space}{answer} (hiked on {hiked} of {total} days)");
        }
        Tree::Branch {
            question, yes, no, ..
        } => {
            println!("{space}if {}:", describe(question));
            print_tree(yes, indent + 1);
            println!("{space}else:");
            print_tree(no, indent + 1);
        }
    }
}

fn main() {
    let mut rng = Rng::new(7);
    let train = make_days(600, &mut rng);
    let validation = make_days(600, &mut rng);
    let test = make_days(4000, &mut rng);
    println!(
        "{} days to learn from, {} to choose the depth, {} to test on\n",
        train.len(),
        validation.len(),
        test.len()
    );

    let trees = grow_all(&train);
    println!("  depth   leaves   training   validation");
    for (depth, tree) in trees.iter().enumerate() {
        println!(
            "  {depth:>5}   {:>6}   {:>7.1}%   {:>9.1}%",
            tree.leaves(),
            accuracy(&train, |f| tree.predict(f)) * 100.0,
            accuracy(&validation, |f| tree.predict(f)) * 100.0
        );
    }

    let depth = choose_depth(&trees, &validation);
    let tree = &trees[depth];
    println!("\nThe validation days choose depth {depth}:\n");
    print_tree(tree, 1);

    println!("\nHow much each feature helped:");
    for (name, share) in NAMES.iter().zip(tree.importance()) {
        println!("  {name:<14} {:>5.1}%", share * 100.0);
    }

    println!("\nOn the test days:");
    for (name, score) in [
        // Depth 0 asks nothing, so it always gives the commonest answer.
        ("same answer", accuracy(&test, |f| trees[0].predict(f))),
        (
            "deepest tree",
            accuracy(&test, |f| trees[DEEPEST].predict(f)),
        ),
        ("chosen tree", accuracy(&test, |f| tree.predict(f))),
        ("true rule", accuracy(&test, true_rule)),
    ] {
        println!("  {name:<14} {:>5.1}%", score * 100.0);
    }

    let features = [70.0, 10.0, 27.0, 14.0];
    println!("\nOne decision, for a warm, still day with a 70% chance of rain:");
    let share = tree.follow(&features, |question, answer| {
        let answer = if answer { "yes" } else { "no" };
        println!("  {}? {answer}", describe(question));
    });
    println!("  -> hiked on {:.0}% of days like this", share * 100.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_tree_is_close_to_the_true_rule_on_new_days() {
        let mut rng = Rng::new(30);
        let trees = grow_all(&make_days(600, &mut rng));
        let depth = choose_depth(&trees, &make_days(600, &mut rng));
        let test = make_days(4000, &mut rng);
        let chosen = accuracy(&test, |f| trees[depth].predict(f));
        assert!(chosen > accuracy(&test, true_rule) - 0.04);
        assert!(chosen > accuracy(&test, |f| trees[0].predict(f)) + 0.1);
    }

    #[test]
    fn deep_trees_memorise_the_noise() {
        let mut rng = Rng::new(31);
        let train = make_days(600, &mut rng);
        let test = make_days(4000, &mut rng);
        let trees = grow_all(&train);
        let on_train = accuracy(&train, |f| trees[DEEPEST].predict(f));
        let on_test = accuracy(&test, |f| trees[DEEPEST].predict(f));
        assert!(on_train > 0.95 && on_test < on_train - 0.08);
    }
}

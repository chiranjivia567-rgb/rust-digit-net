//! Many trees that vote. They only help each other if they make different
//! mistakes, so each one gets its own random view of the same data.

use std::thread;

use crate::data::{Cup, FEATURES};
use crate::rng::Rng;
use crate::tree::{Limits, Tree};

struct Member {
    tree: Tree,
    /// Marks the training cups that this tree never saw.
    left_out: Vec<bool>,
}

pub struct Forest {
    members: Vec<Member>,
}

/// Draws as many cups as there are, with replacement (a bootstrap sample).
/// Some come up several times and about 37% do not come up at all.
fn grow_member(cups: &[Cup], features: usize, rng: &mut Rng) -> Member {
    let mut rows: Vec<usize> = cups.iter().map(|_| rng.below(cups.len())).collect();
    let mut left_out = vec![true; cups.len()];
    for row in &rows {
        left_out[*row] = false;
    }
    let limits = Limits {
        depth: usize::MAX,
        features,
    };
    let tree = Tree::grow(cups, &mut rows, limits, rng);
    Member { tree, left_out }
}

impl Forest {
    /// Grows the trees on all processor cores. No tree depends on another, and
    /// each has its own random numbers, so the result is always the same.
    pub fn grow(cups: &[Cup], trees: usize, features: usize, rng: &mut Rng) -> Self {
        let mut seeds: Vec<Rng> = (0..trees).map(|_| rng.split()).collect();
        let workers = thread::available_parallelism().map_or(1, usize::from);
        let share = trees.div_ceil(workers).max(1);
        let members = thread::scope(|scope| {
            let handles: Vec<_> = seeds
                .chunks_mut(share)
                .map(|chunk| {
                    scope.spawn(move || {
                        chunk
                            .iter_mut()
                            .map(|rng| grow_member(cups, features, rng))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().expect("growing a tree does not fail"))
                .collect()
        });
        Self { members }
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// How many of the first `trees` trees say that the cup is liked.
    pub fn votes(&self, features: &[f64; FEATURES], trees: usize) -> usize {
        self.members[..trees]
            .iter()
            .filter(|m| m.tree.predict(features))
            .count()
    }

    /// Accuracy on the training cups, where each cup is judged only by trees
    /// that never saw it (out-of-bag accuracy). It is an honest score without
    /// setting any data aside. Cups that every tree has seen are skipped.
    pub fn out_of_bag(&self, cups: &[Cup], trees: usize) -> f64 {
        let (mut right, mut judged) = (0, 0);
        for (row, cup) in cups.iter().enumerate() {
            let (mut liked, mut voters) = (0, 0);
            for member in self.members[..trees].iter().filter(|m| m.left_out[row]) {
                voters += 1;
                liked += usize::from(member.tree.predict(&cup.features));
            }
            if voters > 0 {
                judged += 1;
                right += usize::from((2 * liked > voters) == cup.liked);
            }
        }
        right as f64 / f64::from(judged.max(1))
    }

    /// How much worse the average tree gets, on cups it never saw, when one
    /// feature is shuffled between those cups. Shuffling keeps the values
    /// realistic but breaks their link with the answer.
    pub fn importance(&self, cups: &[Cup], rng: &mut Rng) -> [f64; FEATURES] {
        std::array::from_fn(|feature| {
            let mut total = 0.0;
            for member in &self.members {
                let rows: Vec<usize> = (0..cups.len()).filter(|r| member.left_out[*r]).collect();
                let mut donors = rows.clone();
                rng.shuffle(&mut donors);
                let mut lost = 0.0;
                for (row, donor) in rows.iter().zip(&donors) {
                    let cup = &cups[*row];
                    let mut shuffled = cup.features;
                    shuffled[feature] = cups[*donor].features[feature];
                    lost += f64::from(member.tree.predict(&cup.features) == cup.liked);
                    lost -= f64::from(member.tree.predict(&shuffled) == cup.liked);
                }
                total += lost / rows.len().max(1) as f64;
            }
            total / self.members.len() as f64
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::make_cups;

    #[test]
    fn each_tree_misses_about_37_percent_of_the_cups() {
        let mut rng = Rng::new(10);
        let cups = make_cups(400, &mut rng);
        let forest = Forest::grow(&cups, 50, 3, &mut rng);
        let missed: usize = forest
            .members
            .iter()
            .map(|m| m.left_out.iter().filter(|l| **l).count())
            .sum();
        let share = missed as f64 / (50 * cups.len()) as f64;
        // The chance of missing one cup 400 times in a row is close to 1/e.
        assert!((share - (-1.0_f64).exp()).abs() < 0.01);
    }

    #[test]
    fn same_seed_gives_the_same_forest() {
        let cups = make_cups(200, &mut Rng::new(11));
        let new = make_cups(200, &mut Rng::new(12));
        let [a, b] = [0, 1].map(|_| Forest::grow(&cups, 20, 3, &mut Rng::new(13)));
        assert_eq!(a.len(), 20);
        assert!(
            new.iter()
                .all(|c| a.votes(&c.features, 20) == b.votes(&c.features, 20))
        );
    }

    #[test]
    fn out_of_bag_score_is_honest() {
        // One score is off by a few points through luck, so this compares
        // averages over several sets of cups.
        let mut rng = Rng::new(14);
        let (mut on_train, mut out_of_bag, mut on_new) = (0.0, 0.0, 0.0);
        for _ in 0..10 {
            let cups = make_cups(500, &mut rng);
            let new = make_cups(2000, &mut rng);
            let forest = Forest::grow(&cups, 301, 3, &mut rng);
            let score = |cups: &[Cup]| {
                let right = |c: &&Cup| (2 * forest.votes(&c.features, 301) > 301) == c.liked;
                cups.iter().filter(right).count() as f64 / cups.len() as f64
            };
            on_train += score(&cups) / 10.0;
            on_new += score(&new) / 10.0;
            out_of_bag += forest.out_of_bag(&cups, 301) / 10.0;
        }
        // The forest has memorised the training cups, but the out-of-bag
        // score is not fooled.
        assert!(on_train > 0.99);
        assert!((out_of_bag - on_new).abs() < 0.02, "{out_of_bag} {on_new}");
    }

    #[test]
    fn importance_separates_real_features_from_useless_ones() {
        let mut rng = Rng::new(15);
        let cups = make_cups(1000, &mut rng);
        let importance = Forest::grow(&cups, 101, 3, &mut rng).importance(&cups, &mut rng);
        let weakest = importance[..5].iter().copied().fold(1.0, f64::min);
        let useless = importance[5..].iter().copied().fold(0.0, f64::max);
        assert!(weakest > 2.0 * useless, "{importance:?}");
    }
}

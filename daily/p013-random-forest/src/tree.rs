//! One decision tree. It differs from the one in 007 in a single way: it can
//! be told to look at only a few randomly chosen features for each question.

use crate::data::{Cup, FEATURES};
use crate::rng::Rng;

enum Node {
    Leaf(bool),
    /// "Is this feature below the threshold?" `yes` and `no` are positions in
    /// the tree's list of nodes.
    Question {
        feature: usize,
        threshold: f64,
        yes: usize,
        no: usize,
    },
}

/// The nodes are kept in one list, with the root first, instead of each in a
/// box of its own. That keeps them together in memory, which is quicker when
/// hundreds of trees are asked about thousands of cups.
pub struct Tree {
    nodes: Vec<Node>,
}

#[derive(Clone, Copy)]
pub struct Limits {
    /// How many questions can be asked before answering.
    pub depth: usize,
    /// How many features are considered for each question.
    pub features: usize,
}

/// How mixed a group is, times its size (the Gini measure).
fn mixed(liked: usize, total: usize) -> f64 {
    2.0 * liked as f64 * (total - liked) as f64 / total as f64
}

/// The feature and threshold that leave the two sides least mixed. `rows` may
/// contain the same row more than once.
fn best_question(
    cups: &[Cup],
    rows: &mut [usize],
    limits: Limits,
    rng: &mut Rng,
) -> Option<(usize, f64)> {
    let total = rows.len();
    let liked = rows.iter().filter(|r| cups[**r].liked).count();
    let mut order: [usize; FEATURES] = std::array::from_fn(|f| f);
    rng.shuffle(&mut order);

    let mut best: Option<(usize, f64)> = None;
    let mut least = f64::INFINITY;
    for (tried, &feature) in order.iter().enumerate() {
        // Go past the limit only if nothing tried so far can split the group.
        if tried >= limits.features && best.is_some() {
            break;
        }
        rows.sort_unstable_by(|a, b| {
            cups[*a].features[feature].total_cmp(&cups[*b].features[feature])
        });
        let mut liked_below = 0;
        for below in 1..total {
            liked_below += usize::from(cups[rows[below - 1]].liked);
            let low = cups[rows[below - 1]].features[feature];
            let high = cups[rows[below]].features[feature];
            if low == high {
                continue; // No threshold can separate equal values.
            }
            let score = mixed(liked_below, below) + mixed(liked - liked_below, total - below);
            if score < least {
                least = score;
                best = Some((feature, (low + high) / 2.0));
            }
        }
    }
    best
}

impl Tree {
    pub fn grow(cups: &[Cup], rows: &mut [usize], limits: Limits, rng: &mut Rng) -> Self {
        assert!(!rows.is_empty(), "need at least one cup");
        let mut tree = Self { nodes: Vec::new() };
        tree.add(cups, rows, limits, rng);
        tree
    }

    /// Adds a node, and everything below it, and returns its position.
    fn add(&mut self, cups: &[Cup], rows: &mut [usize], limits: Limits, rng: &mut Rng) -> usize {
        let position = self.nodes.len();
        let liked = rows.iter().filter(|r| cups[**r].liked).count();
        self.nodes.push(Node::Leaf(2 * liked > rows.len()));
        if limits.depth == 0 || liked == 0 || liked == rows.len() {
            return position;
        }
        let Some((feature, threshold)) = best_question(cups, rows, limits, rng) else {
            return position;
        };
        // Move the rows that answer yes to the front.
        rows.sort_unstable_by(|a, b| {
            cups[*a].features[feature].total_cmp(&cups[*b].features[feature])
        });
        let middle = rows.partition_point(|r| cups[*r].features[feature] < threshold);
        let (below, above) = rows.split_at_mut(middle);
        let limits = Limits {
            depth: limits.depth - 1,
            ..limits
        };
        let yes = self.add(cups, below, limits, rng);
        let no = self.add(cups, above, limits, rng);
        self.nodes[position] = Node::Question {
            feature,
            threshold,
            yes,
            no,
        };
        position
    }

    pub fn predict(&self, features: &[f64; FEATURES]) -> bool {
        let mut position = 0;
        loop {
            match self.nodes[position] {
                Node::Leaf(answer) => return answer,
                Node::Question {
                    feature,
                    threshold,
                    yes,
                    no,
                } => {
                    position = if features[feature] < threshold {
                        yes
                    } else {
                        no
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::make_cups;

    const ALL: Limits = Limits {
        depth: usize::MAX,
        features: FEATURES,
    };

    #[test]
    fn full_tree_remembers_every_cup() {
        let mut rng = Rng::new(2);
        let cups = make_cups(300, &mut rng);
        for features in [1, 3, FEATURES] {
            let mut rows: Vec<usize> = (0..cups.len()).collect();
            let tree = Tree::grow(&cups, &mut rows, Limits { features, ..ALL }, &mut rng);
            assert!(cups.iter().all(|c| tree.predict(&c.features) == c.liked));
        }
    }

    #[test]
    fn best_question_agrees_with_trying_every_split() {
        let mut rng = Rng::new(3);
        let cups = make_cups(80, &mut rng);
        let score = |feature: usize, threshold: f64| {
            [true, false]
                .map(|side| {
                    let group: Vec<&Cup> = cups
                        .iter()
                        .filter(|c| (c.features[feature] < threshold) == side)
                        .collect();
                    let liked = group.iter().filter(|c| c.liked).count();
                    if group.is_empty() {
                        0.0
                    } else {
                        mixed(liked, group.len())
                    }
                })
                .iter()
                .sum::<f64>()
        };
        let mut least = f64::INFINITY;
        for feature in 0..FEATURES {
            for cup in &cups {
                least = least.min(score(feature, cup.features[feature]));
            }
        }
        let mut rows: Vec<usize> = (0..cups.len()).collect();
        let (feature, threshold) = best_question(&cups, &mut rows, ALL, &mut rng).unwrap();
        assert!((score(feature, threshold) - least).abs() < 1e-9);
    }

    #[test]
    fn identical_cups_that_disagree_take_a_vote() {
        let cups = [true, true, false].map(|liked| Cup {
            features: [0.5; FEATURES],
            liked,
        });
        let tree = Tree::grow(&cups, &mut [0, 1, 2], ALL, &mut Rng::new(4));
        assert_eq!(tree.nodes.len(), 1);
        assert!(tree.predict(&[0.5; FEATURES]));
    }

    #[test]
    fn depth_zero_gives_the_commonest_answer() {
        let cups = make_cups(99, &mut Rng::new(5));
        let liked = cups.iter().filter(|c| c.liked).count();
        let mut rows: Vec<usize> = (0..cups.len()).collect();
        let limits = Limits { depth: 0, ..ALL };
        let tree = Tree::grow(&cups, &mut rows, limits, &mut Rng::new(6));
        assert_eq!(tree.predict(&[0.1; FEATURES]), 2 * liked > cups.len());
    }
}

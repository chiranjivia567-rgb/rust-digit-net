//! k-nearest neighbours: to classify a fruit, find the `k` most similar known
//! fruits and take a vote.

const FRUITS: [&str; 3] = ["apple", "lemon", "grape"];

/// Typical (weight in grams, sweetness from 0 to 10) of each fruit, and how
/// far individual fruits vary from it.
const TYPICAL: [([f64; 2], [f64; 2]); 3] = [
    ([170.0, 6.5], [60.0, 2.5]),
    ([110.0, 2.5], [50.0, 2.5]),
    ([6.0, 8.0], [4.0, 2.0]),
];

#[derive(Clone)]
struct Fruit {
    features: [f64; 2],
    kind: usize,
}

/// Rescales features to a similar range. Without this, weight (0 to 230)
/// would drown out sweetness (0 to 10) when measuring distance.
struct Scaler {
    mean: [f64; 2],
    deviation: [f64; 2],
}

impl Scaler {
    fn fit(data: &[Fruit]) -> Self {
        let n = data.len() as f64;
        let mean = [0, 1].map(|i| data.iter().map(|f| f.features[i]).sum::<f64>() / n);
        let deviation = [0, 1].map(|i| {
            let variance = data
                .iter()
                .map(|f| (f.features[i] - mean[i]).powi(2))
                .sum::<f64>()
                / n;
            variance.sqrt().max(1e-9)
        });
        Self { mean, deviation }
    }

    fn apply(&self, features: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| (features[i] - self.mean[i]) / self.deviation[i])
    }
}

struct Classifier {
    k: usize,
    scaler: Scaler,
    known: Vec<Fruit>,
}

impl Classifier {
    fn new(k: usize, data: &[Fruit]) -> Self {
        let scaler = Scaler::fit(data);
        let known = data
            .iter()
            .map(|f| Fruit {
                features: scaler.apply(f.features),
                kind: f.kind,
            })
            .collect();
        Self { k, scaler, known }
    }

    /// Returns the winning kind and how many of the `k` neighbours chose it.
    fn classify(&self, features: [f64; 2]) -> (usize, usize) {
        let target = self.scaler.apply(features);
        let mut neighbours: Vec<(f64, usize)> = self
            .known
            .iter()
            .map(|f| (distance(f.features, target), f.kind))
            .collect();
        neighbours.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut votes = [0; FRUITS.len()];
        for (_, kind) in neighbours.iter().take(self.k) {
            votes[*kind] += 1;
        }
        let winner = (0..votes.len()).max_by_key(|&i| votes[i]).unwrap_or(0);
        (winner, votes[winner])
    }

    fn accuracy(&self, data: &[Fruit]) -> f64 {
        let correct = data
            .iter()
            .filter(|f| self.classify(f.features).0 == f.kind)
            .count();
        correct as f64 / data.len() as f64
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Makes `per_kind` random examples of each fruit.
fn make_fruits(per_kind: usize, seed: u32) -> Vec<Fruit> {
    let mut state = seed;
    let mut random = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state as f64 / u32::MAX as f64 * 2.0 - 1.0
    };
    let mut fruits = Vec::new();
    for (kind, (typical, spread)) in TYPICAL.iter().enumerate() {
        for _ in 0..per_kind {
            let features = [0, 1].map(|i| typical[i] + random() * spread[i]);
            fruits.push(Fruit { features, kind });
        }
    }
    fruits
}

fn main() {
    let known = make_fruits(60, 1);
    let test = make_fruits(100, 2);
    println!("{} known fruits, {} test fruits\n", known.len(), test.len());

    for k in [1, 3, 5, 9, 15] {
        let accuracy = Classifier::new(k, &known).accuracy(&test);
        println!("k = {k:>2}: {:.1}% correct", accuracy * 100.0);
    }

    println!("\nMystery fruits, using k = 5:");
    let classifier = Classifier::new(5, &known);
    for features in [[180.0, 7.0], [95.0, 2.0], [5.0, 8.5], [140.0, 4.5]] {
        let (kind, votes) = classifier.classify(features);
        println!(
            "  {:>5.0} g, sweetness {:.1} -> {} ({votes} of 5 votes)",
            features[0], features[1], FRUITS[kind]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_matches_pythagoras() {
        assert_eq!(distance([0.0, 0.0], [3.0, 4.0]), 5.0);
    }

    #[test]
    fn one_neighbour_remembers_the_known_fruits() {
        let known = make_fruits(20, 1);
        assert_eq!(Classifier::new(1, &known).accuracy(&known), 1.0);
    }

    #[test]
    fn scaled_features_have_zero_mean() {
        let known = make_fruits(20, 1);
        let classifier = Classifier::new(1, &known);
        for i in 0..2 {
            let sum: f64 = classifier.known.iter().map(|f| f.features[i]).sum();
            assert!(sum.abs() < 1e-9);
        }
    }

    #[test]
    fn classifies_new_fruits_well() {
        let classifier = Classifier::new(5, &make_fruits(60, 1));
        assert!(classifier.accuracy(&make_fruits(100, 2)) > 0.85);
    }
}

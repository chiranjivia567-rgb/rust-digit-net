//! Made-up students and their exam results. Whether a student passes is
//! decided by a weighted coin, so the true odds are known exactly and the
//! model can be checked against them.

use crate::rng::Rng;

pub const FEATURES: usize = 4;
pub const NAMES: [&str; FEATURES] = ["hours studied", "hours slept", "days absent", "shoe size"];

/// The lowest and highest value of each feature.
const RANGES: [[f64; 2]; FEATURES] = [[0.0, 10.0], [4.0, 9.0], [0.0, 12.0], [35.0, 46.0]];

/// How much each feature really changes the log-odds of passing. Shoe size
/// does nothing, and the model has to find that out.
pub const TRUE_WEIGHTS: [f64; FEATURES] = [0.7, 0.5, -0.3, 0.0];
pub const TRUE_BIAS: f64 = -4.5;

pub struct Student {
    pub features: [f64; FEATURES],
    pub passed: bool,
}

/// Turns log-odds, which can be any number, into a probability from 0 to 1.
pub fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

/// The real chance of passing, which no model can improve on, except by luck.
pub fn true_probability(features: &[f64; FEATURES]) -> f64 {
    let sum: f64 = features.iter().zip(TRUE_WEIGHTS).map(|(x, w)| x * w).sum();
    sigmoid(sum + TRUE_BIAS)
}

pub fn make_students(count: usize, rng: &mut Rng) -> Vec<Student> {
    (0..count)
        .map(|_| {
            let features = RANGES.map(|[low, high]| low + rng.uniform() * (high - low));
            let passed = rng.uniform() < true_probability(&features);
            Student { features, passed }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sigmoid_has_the_right_shape() {
        assert_eq!(sigmoid(0.0), 0.5);
        assert!((sigmoid(3.0) + sigmoid(-3.0) - 1.0).abs() < 1e-12);
        assert!((sigmoid(9_f64.ln()) - 0.9).abs() < 1e-12);
        assert_eq!(sigmoid(1000.0), 1.0);
        assert_eq!(sigmoid(-1000.0), 0.0);
    }

    #[test]
    fn pass_rate_agrees_with_the_true_odds() {
        let students = make_students(20_000, &mut Rng::new(1));
        let n = students.len() as f64;
        let passed = students.iter().filter(|s| s.passed).count() as f64 / n;
        let expected = students
            .iter()
            .map(|s| true_probability(&s.features))
            .sum::<f64>()
            / n;
        assert!((passed - expected).abs() < 0.02);
    }
}

//! Logistic regression, trained with gradient descent.

use crate::data::{FEATURES, Student, sigmoid};

/// The weights and bias. The gradient has the same shape, so it uses this type
/// too.
#[derive(Clone, Debug, Default)]
pub struct Parameters {
    pub weights: [f64; FEATURES],
    pub bias: f64,
}

impl Parameters {
    /// The log-odds of passing.
    fn score(&self, features: &[f64; FEATURES]) -> f64 {
        let sum: f64 = features.iter().zip(self.weights).map(|(x, w)| x * w).sum();
        sum + self.bias
    }
}

/// Log loss: the average surprise at the right answers. Being confident and
/// wrong costs far more than being unsure.
pub fn loss(parameters: &Parameters, data: &[Student]) -> f64 {
    let total: f64 = data
        .iter()
        .map(|student| {
            // This equals -ln(probability given to what really happened). It
            // is arranged so that extreme scores never lead to ln(0).
            let z = parameters.score(&student.features);
            let wrong_way = if student.passed { -z } else { z };
            wrong_way.max(0.0) + (-wrong_way.abs()).exp().ln_1p()
        })
        .sum();
    total / data.len() as f64
}

/// The direction in which the loss grows fastest. For log loss with a sigmoid
/// the maths becomes very simple: (prediction - answer) x input.
pub fn gradient(parameters: &Parameters, data: &[Student]) -> Parameters {
    let mut result = Parameters::default();
    let n = data.len() as f64;
    for student in data {
        let predicted = sigmoid(parameters.score(&student.features));
        let error = (predicted - f64::from(student.passed)) / n;
        for (g, x) in result.weights.iter_mut().zip(student.features) {
            *g += error * x;
        }
        result.bias += error;
    }
    result
}

/// Rescales features to mean 0 and deviation 1, so that one learning rate
/// suits all of them.
struct Scaler {
    mean: [f64; FEATURES],
    deviation: [f64; FEATURES],
}

impl Scaler {
    fn fit(data: &[Student]) -> Self {
        let n = data.len() as f64;
        let mean = std::array::from_fn(|i| data.iter().map(|s| s.features[i]).sum::<f64>() / n);
        let deviation = std::array::from_fn(|i| {
            let squares = data.iter().map(|s| (s.features[i] - mean[i]).powi(2));
            (squares.sum::<f64>() / n).sqrt().max(1e-9)
        });
        Self { mean, deviation }
    }

    fn apply(&self, data: &[Student]) -> Vec<Student> {
        data.iter()
            .map(|s| Student {
                features: std::array::from_fn(|i| {
                    (s.features[i] - self.mean[i]) / self.deviation[i]
                }),
                passed: s.passed,
            })
            .collect()
    }

    /// Converts parameters learned on scaled features into ones that work on
    /// the original units, such as hours and days.
    fn undo(&self, scaled: &Parameters) -> Parameters {
        let weights: [f64; FEATURES] =
            std::array::from_fn(|i| scaled.weights[i] / self.deviation[i]);
        let shift: f64 = weights.iter().zip(self.mean).map(|(w, m)| w * m).sum();
        Parameters {
            weights,
            bias: scaled.bias - shift,
        }
    }
}

pub struct Model {
    pub parameters: Parameters,
}

impl Model {
    /// Trains on `data`, calling `watch` with the step number and loss before
    /// each step.
    pub fn train(
        data: &[Student],
        steps: usize,
        learning_rate: f64,
        mut watch: impl FnMut(usize, f64),
    ) -> Self {
        let scaler = Scaler::fit(data);
        let scaled = scaler.apply(data);
        let mut parameters = Parameters::default();
        for step in 0..steps {
            watch(step, loss(&parameters, &scaled));
            let slope = gradient(&parameters, &scaled);
            for (w, g) in parameters.weights.iter_mut().zip(slope.weights) {
                *w -= learning_rate * g;
            }
            parameters.bias -= learning_rate * slope.bias;
        }
        Self {
            parameters: scaler.undo(&parameters),
        }
    }

    /// The probability that a student passes.
    pub fn predict(&self, features: &[f64; FEATURES]) -> f64 {
        sigmoid(self.parameters.score(features))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::make_students;
    use crate::rng::Rng;

    /// Nudges each parameter up and down, and checks that the change in loss
    /// agrees with the gradient formula.
    #[test]
    fn gradient_matches_numerical_estimate() {
        let data = make_students(40, &mut Rng::new(1));
        let data = Scaler::fit(&data).apply(&data);
        let parameters = Parameters {
            weights: [0.4, -0.7, 0.2, 1.1],
            bias: -0.3,
        };
        let exact = gradient(&parameters, &data);
        let step = 1e-5;
        for i in 0..=FEATURES {
            let nudged = |amount: f64| {
                let mut p = parameters.clone();
                match p.weights.get_mut(i) {
                    Some(weight) => *weight += amount,
                    None => p.bias += amount,
                }
                loss(&p, &data)
            };
            let estimate = (nudged(step) - nudged(-step)) / (2.0 * step);
            let formula = exact.weights.get(i).copied().unwrap_or(exact.bias);
            assert!((estimate - formula).abs() < 1e-8, "parameter {i}");
        }
    }

    #[test]
    fn loss_matches_its_definition_and_survives_extremes() {
        let student = |passed| Student {
            features: [1.0, 0.0, 0.0, 0.0],
            passed,
        };
        let with_weight = |w| Parameters {
            weights: [w, 0.0, 0.0, 0.0],
            bias: 0.0,
        };
        let expected = -sigmoid(1.5).ln();
        assert!((loss(&with_weight(1.5), &[student(true)]) - expected).abs() < 1e-12);
        let expected = -(1.0 - sigmoid(1.5)).ln();
        assert!((loss(&with_weight(1.5), &[student(false)]) - expected).abs() < 1e-12);
        assert_eq!(loss(&with_weight(5000.0), &[student(false)]), 5000.0);
    }

    #[test]
    fn converting_units_keeps_the_predictions() {
        let data = make_students(50, &mut Rng::new(2));
        let scaler = Scaler::fit(&data);
        let scaled = Parameters {
            weights: [1.0, -2.0, 0.5, 0.3],
            bias: 0.7,
        };
        let original = scaler.undo(&scaled);
        for (raw, rescaled) in data.iter().zip(scaler.apply(&data)) {
            let difference = original.score(&raw.features) - scaled.score(&rescaled.features);
            assert!(difference.abs() < 1e-9);
        }
    }

    #[test]
    fn training_lowers_the_loss_until_the_slope_is_flat() {
        let data = make_students(500, &mut Rng::new(3));
        let mut history = Vec::new();
        let model = Model::train(&data, 2000, 0.5, |_, loss| history.push(loss));
        assert!((history[0] - 2_f64.ln()).abs() < 1e-12); // A coin flip.
        assert!(history.windows(2).all(|w| w[1] <= w[0] + 1e-12));
        let slope = gradient(&model.parameters, &data);
        assert!(slope.weights.iter().all(|g| g.abs() < 1e-4));
    }
}

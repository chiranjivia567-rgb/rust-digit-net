//! A neural network with one hidden layer, trained by backpropagation.
//!
//! input -> dense -> ReLU -> dense -> softmax -> class probabilities

use crate::data::Sample;
use crate::rng::Rng;

/// A fully connected layer: `output = weights * input + biases`.
struct Dense {
    inputs: usize,
    /// Row-major: the weights of output `o` start at `o * inputs`.
    weights: Vec<f64>,
    biases: Vec<f64>,
}

impl Dense {
    /// He initialisation, which suits ReLU activations.
    fn random(inputs: usize, outputs: usize, rng: &mut Rng) -> Self {
        let limit = (6.0 / inputs as f64).sqrt();
        Self {
            inputs,
            weights: (0..inputs * outputs)
                .map(|_| rng.range(-limit, limit))
                .collect(),
            biases: vec![0.0; outputs],
        }
    }

    fn zeros_like(other: &Self) -> Self {
        Self {
            inputs: other.inputs,
            weights: vec![0.0; other.weights.len()],
            biases: vec![0.0; other.biases.len()],
        }
    }

    fn forward(&self, input: &[f64]) -> Vec<f64> {
        self.weights
            .chunks(self.inputs)
            .zip(&self.biases)
            .map(|(row, bias)| row.iter().zip(input).map(|(w, x)| w * x).sum::<f64>() + bias)
            .collect()
    }

    /// Adds this sample's gradient to `grad`. `delta` is the loss gradient
    /// with respect to this layer's output.
    fn accumulate(grad: &mut Self, input: &[f64], delta: &[f64]) {
        for ((row, bias), d) in grad
            .weights
            .chunks_mut(grad.inputs)
            .zip(&mut grad.biases)
            .zip(delta)
        {
            for (w, x) in row.iter_mut().zip(input) {
                *w += d * x;
            }
            *bias += d;
        }
    }

    /// Passes the loss gradient back from this layer's output to its input.
    fn backward(&self, delta: &[f64]) -> Vec<f64> {
        let mut result = vec![0.0; self.inputs];
        for (row, d) in self.weights.chunks(self.inputs).zip(delta) {
            for (r, w) in result.iter_mut().zip(row) {
                *r += w * d;
            }
        }
        result
    }

    /// One gradient descent step.
    fn step(&mut self, grad: &Self, rate: f64) {
        for (w, g) in self.weights.iter_mut().zip(&grad.weights) {
            *w -= rate * g;
        }
        for (b, g) in self.biases.iter_mut().zip(&grad.biases) {
            *b -= rate * g;
        }
    }
}

pub struct Network {
    hidden: Dense,
    output: Dense,
}

impl Network {
    pub fn new(inputs: usize, hidden: usize, classes: usize, rng: &mut Rng) -> Self {
        Self {
            hidden: Dense::random(inputs, hidden, rng),
            output: Dense::random(hidden, classes, rng),
        }
    }

    pub fn parameter_count(&self) -> usize {
        [&self.hidden, &self.output]
            .iter()
            .map(|layer| layer.weights.len() + layer.biases.len())
            .sum()
    }

    /// Returns the probability of each class.
    pub fn predict(&self, input: &[f64]) -> Vec<f64> {
        softmax(&self.output.forward(&relu(&self.hidden.forward(input))))
    }

    /// Trains on one mini-batch and returns its mean loss before the update.
    pub fn train_batch(&mut self, batch: &[&Sample], rate: f64) -> f64 {
        let (loss, hidden_grad, output_grad) = self.gradients(batch);
        let rate = rate / batch.len() as f64;
        self.hidden.step(&hidden_grad, rate);
        self.output.step(&output_grad, rate);
        loss / batch.len() as f64
    }

    /// Returns the loss and gradients, summed over the batch.
    fn gradients(&self, batch: &[&Sample]) -> (f64, Dense, Dense) {
        let mut hidden_grad = Dense::zeros_like(&self.hidden);
        let mut output_grad = Dense::zeros_like(&self.output);
        let mut loss = 0.0;

        for sample in batch {
            let activations = relu(&self.hidden.forward(&sample.pixels));
            let probabilities = softmax(&self.output.forward(&activations));
            loss += cross_entropy(&probabilities, sample.label);

            // For softmax with cross-entropy, the gradient at the output is
            // simply (prediction - target).
            let mut output_delta = probabilities;
            output_delta[sample.label] -= 1.0;

            // ReLU only lets the gradient through where it was active.
            let mut hidden_delta = self.output.backward(&output_delta);
            for (d, a) in hidden_delta.iter_mut().zip(&activations) {
                if *a <= 0.0 {
                    *d = 0.0;
                }
            }

            Dense::accumulate(&mut output_grad, &activations, &output_delta);
            Dense::accumulate(&mut hidden_grad, &sample.pixels, &hidden_delta);
        }

        (loss, hidden_grad, output_grad)
    }

    /// Fraction of samples classified correctly.
    pub fn accuracy(&self, samples: &[Sample]) -> f64 {
        let correct = samples
            .iter()
            .filter(|s| argmax(&self.predict(&s.pixels)) == s.label)
            .count();
        correct as f64 / samples.len() as f64
    }
}

fn relu(values: &[f64]) -> Vec<f64> {
    values.iter().map(|v| v.max(0.0)).collect()
}

fn softmax(values: &[f64]) -> Vec<f64> {
    // Subtracting the maximum avoids overflow in exp().
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = values.iter().map(|v| (v - max).exp()).collect();
    let sum: f64 = exps.iter().sum();
    exps.iter().map(|e| e / sum).collect()
}

fn cross_entropy(probabilities: &[f64], label: usize) -> f64 {
    -probabilities[label].max(1e-12).ln()
}

/// Index of the largest value.
pub fn argmax(values: &[f64]) -> usize {
    values
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{CLASSES, PIXELS, dataset};

    #[test]
    fn softmax_sums_to_one_even_for_large_values() {
        let p = softmax(&[1000.0, 1001.0, 999.0]);
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert_eq!(argmax(&p), 1);
    }

    /// Compares backpropagation with a numerical estimate of the gradient.
    #[test]
    fn gradients_match_finite_differences() {
        let mut rng = Rng::new(11);
        let data = dataset(1, 0.1, &mut rng);
        let batch: Vec<&Sample> = data.iter().collect();
        let mut net = Network::new(PIXELS, 8, CLASSES, &mut rng);
        let (_, hidden_grad, output_grad) = net.gradients(&batch);
        let eps = 1e-6;

        for i in (0..net.hidden.weights.len()).step_by(17) {
            let original = net.hidden.weights[i];
            net.hidden.weights[i] = original + eps;
            let up = net.gradients(&batch).0;
            net.hidden.weights[i] = original - eps;
            let down = net.gradients(&batch).0;
            net.hidden.weights[i] = original;
            let numeric = (up - down) / (2.0 * eps);
            assert!((numeric - hidden_grad.weights[i]).abs() < 1e-4);
        }
        for i in 0..net.output.weights.len() {
            let original = net.output.weights[i];
            net.output.weights[i] = original + eps;
            let up = net.gradients(&batch).0;
            net.output.weights[i] = original - eps;
            let down = net.gradients(&batch).0;
            net.output.weights[i] = original;
            let numeric = (up - down) / (2.0 * eps);
            assert!((numeric - output_grad.weights[i]).abs() < 1e-4);
        }
    }

    #[test]
    fn training_learns_the_digits() {
        let mut rng = Rng::new(2);
        let train = dataset(50, 0.02, &mut rng);
        let test = dataset(20, 0.02, &mut rng);
        let mut net = Network::new(PIXELS, 32, CLASSES, &mut rng);
        let before = net.accuracy(&test);

        let mut order: Vec<&Sample> = train.iter().collect();
        for _ in 0..30 {
            rng.shuffle(&mut order);
            for batch in order.chunks(16) {
                net.train_batch(batch, 0.1);
            }
        }

        let after = net.accuracy(&test);
        assert!(after > 0.9, "accuracy went from {before} to {after}");
    }
}

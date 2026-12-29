//! Fits `y = slope * x + intercept` to noisy points using gradient descent,
//! then compares the result with the exact least-squares answer.

const TRUE_SLOPE: f64 = 3.0;
const TRUE_INTERCEPT: f64 = 7.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    slope: f64,
    intercept: f64,
}

impl Line {
    fn predict(&self, x: f64) -> f64 {
        self.slope * x + self.intercept
    }

    /// Mean squared error over all points.
    fn loss(&self, points: &[(f64, f64)]) -> f64 {
        let total: f64 = points
            .iter()
            .map(|&(x, y)| (self.predict(x) - y).powi(2))
            .sum();
        total / points.len() as f64
    }

    /// Moves the line a small step in the direction that reduces the loss.
    fn step(&mut self, points: &[(f64, f64)], rate: f64) {
        let n = points.len() as f64;
        let (mut slope_grad, mut intercept_grad) = (0.0, 0.0);
        for &(x, y) in points {
            let error = self.predict(x) - y;
            slope_grad += 2.0 * error * x / n;
            intercept_grad += 2.0 * error / n;
        }
        self.slope -= rate * slope_grad;
        self.intercept -= rate * intercept_grad;
    }
}

/// The exact answer, from the least-squares formula.
fn least_squares(points: &[(f64, f64)]) -> Line {
    let n = points.len() as f64;
    let mean_x = points.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_y = points.iter().map(|p| p.1).sum::<f64>() / n;
    let covariance: f64 = points.iter().map(|p| (p.0 - mean_x) * (p.1 - mean_y)).sum();
    let variance: f64 = points.iter().map(|p| (p.0 - mean_x).powi(2)).sum();
    let slope = covariance / variance;
    Line {
        slope,
        intercept: mean_y - slope * mean_x,
    }
}

/// Points on the true line, each moved up or down by up to `noise`.
fn noisy_points(count: usize, noise: f64) -> Vec<(f64, f64)> {
    let mut state: u32 = 42;
    (0..count)
        .map(|i| {
            // A linear congruential generator: simple, repeatable randomness.
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let random = state as f64 / u32::MAX as f64 * 2.0 - 1.0;
            let x = i as f64 / count as f64 * 5.0;
            (x, TRUE_SLOPE * x + TRUE_INTERCEPT + random * noise)
        })
        .collect()
}

fn main() {
    let points = noisy_points(100, 1.0);
    let mut line = Line {
        slope: 0.0,
        intercept: 0.0,
    };

    println!("True line: y = {TRUE_SLOPE:.2}x + {TRUE_INTERCEPT:.2}\n");
    for step in 0..=1000 {
        if step % 200 == 0 {
            println!(
                "Step {step:>4}: y = {:.2}x + {:.2}   loss {:.4}",
                line.slope,
                line.intercept,
                line.loss(&points)
            );
        }
        line.step(&points, 0.05);
    }

    let exact = least_squares(&points);
    println!(
        "\nExact least-squares answer: y = {:.2}x + {:.2}",
        exact.slope, exact.intercept
    );
    println!("Prediction for x = 10: {:.2}", line.predict(10.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn least_squares_is_exact_without_noise() {
        let line = least_squares(&noisy_points(20, 0.0));
        assert!((line.slope - TRUE_SLOPE).abs() < 1e-9);
        assert!((line.intercept - TRUE_INTERCEPT).abs() < 1e-9);
    }

    #[test]
    fn gradient_descent_reaches_the_exact_answer() {
        let points = noisy_points(100, 1.0);
        let mut line = Line {
            slope: 0.0,
            intercept: 0.0,
        };
        for _ in 0..5000 {
            line.step(&points, 0.05);
        }
        let exact = least_squares(&points);
        assert!((line.slope - exact.slope).abs() < 1e-6);
        assert!((line.intercept - exact.intercept).abs() < 1e-6);
    }

    #[test]
    fn a_step_reduces_the_loss() {
        let points = noisy_points(50, 1.0);
        let mut line = Line {
            slope: 0.0,
            intercept: 0.0,
        };
        let before = line.loss(&points);
        line.step(&points, 0.01);
        assert!(line.loss(&points) < before);
    }
}

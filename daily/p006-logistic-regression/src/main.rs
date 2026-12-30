//! Logistic regression: predict yes or no, and say how sure you are. It is
//! linear regression with its output squeezed into a probability. Here it
//! learns how likely a student is to pass an exam.

mod data;
mod metrics;
mod model;
mod rng;

use data::{FEATURES, NAMES, Student, TRUE_BIAS, TRUE_WEIGHTS, make_students, true_probability};
use metrics::{Outcome, accuracy, auc, calibration};
use model::{Model, loss};
use rng::Rng;

const STEPS: usize = 500;
const LEARNING_RATE: f64 = 0.5;

/// Pairs every student's result with the probability given by `predict`.
fn outcomes(students: &[Student], predict: impl Fn(&[f64; FEATURES]) -> f64) -> Vec<Outcome> {
    students
        .iter()
        .map(|s| (predict(&s.features), s.passed))
        .collect()
}

fn main() {
    let mut rng = Rng::new(6);
    let train = make_students(1000, &mut rng);
    let test = make_students(4000, &mut rng);
    println!(
        "{} students to learn from, {} to test on\n",
        train.len(),
        test.len()
    );

    println!("Training:");
    let model = Model::train(&train, STEPS, LEARNING_RATE, |step, loss| {
        if matches!(step, 0 | 1 | 10 | 50 | 100) || step == STEPS - 1 {
            println!("  step {step:>3}: loss {loss:.4}");
        }
    });

    println!("\nWhat it learned (change in log-odds per unit):");
    println!("                  learned    true");
    let learned = &model.parameters;
    for ((name, weight), truth) in NAMES.iter().zip(learned.weights).zip(TRUE_WEIGHTS) {
        println!("  {name:<14} {weight:>8.3} {truth:>7.3}");
    }
    println!("  {:<14} {:>8.3} {TRUE_BIAS:>7.3}", "bias", learned.bias);
    println!("  (Shoe sizes are near 40, so a tiny error there shifts the bias a lot.)");

    // Always giving the training pass rate is the best guess that ignores the
    // features. The true odds are the best that any model could do on average.
    let pass_rate = train.iter().filter(|s| s.passed).count() as f64 / train.len() as f64;
    let predicted = outcomes(&test, |f| model.predict(f));
    println!("\nOn the test students:");
    println!("                  accuracy     AUC");
    for (name, results) in [
        ("same guess", outcomes(&test, |_| pass_rate)),
        ("model", predicted.clone()),
        ("true odds", outcomes(&test, true_probability)),
    ] {
        println!(
            "  {name:<14} {:>8.1}% {:>7.3}",
            accuracy(&results) * 100.0,
            auc(&results)
        );
    }
    println!("  model's test loss: {:.4}", loss(learned, &test));

    println!("\nCan its probabilities be trusted?");
    println!("  it said     students   average said   really passed");
    for bin in calibration(&predicted, 5) {
        println!(
            "  {:>3.0}-{:>3.0}%    {:>8}   {:>11.1}%   {:>12.1}%",
            bin.low * 100.0,
            bin.high * 100.0,
            bin.count,
            bin.predicted * 100.0,
            bin.actual * 100.0
        );
    }

    println!("\nNew students:");
    for features in [
        [9.0, 8.0, 1.0, 40.0],
        [5.0, 7.0, 6.0, 40.0],
        [1.0, 5.0, 10.0, 40.0],
    ] {
        println!(
            "  {:.0} h studied, {:.0} h slept, {:>2.0} days absent -> {:>4.1}% (true odds {:.1}%)",
            features[0],
            features[1],
            features[2],
            model.predict(&features) * 100.0,
            true_probability(&features) * 100.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_the_true_weights() {
        let students = make_students(20_000, &mut Rng::new(20));
        let model = Model::train(&students, STEPS, LEARNING_RATE, |_, _| {});
        for (learned, truth) in model.parameters.weights.iter().zip(TRUE_WEIGHTS) {
            assert!((learned - truth).abs() < 0.06, "{learned} is not {truth}");
        }
    }

    #[test]
    fn nearly_matches_the_true_odds_on_new_students() {
        let mut rng = Rng::new(21);
        let model = Model::train(
            &make_students(1000, &mut rng),
            STEPS,
            LEARNING_RATE,
            |_, _| {},
        );
        let test = make_students(3000, &mut rng);
        let predicted = outcomes(&test, |f| model.predict(f));
        let best = outcomes(&test, true_probability);
        assert!(auc(&predicted) > auc(&best) - 0.01);
        assert!(accuracy(&predicted) > accuracy(&outcomes(&test, |_| 1.0)) + 0.1);
    }
}

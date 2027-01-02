//! Made-up cups of coffee and whether a taster liked them. The taste follows a
//! smooth, hidden rule, and the taster is sometimes wrong, so the best
//! possible score is known.

use crate::rng::Rng;

pub const FEATURES: usize = 10;
/// Only the first five have anything to do with the taste.
pub const NAMES: [&str; FEATURES] = [
    "water heat",
    "grind size",
    "brew time",
    "coffee amount",
    "bean age",
    "room heat",
    "cup size",
    "hour of day",
    "humidity",
    "music volume",
];

/// How often the taster says the opposite of the rule.
pub const NOISE: f64 = 0.1;

pub struct Cup {
    /// Every measurement is scaled to run from 0 to 1.
    pub features: [f64; FEATURES],
    pub liked: bool,
}

/// The rule behind the data. Every fault adds up, and a hot brew can be a
/// short one. That gives the rule slanted, curved edges, which are awkward for
/// a tree: each of its questions looks at one feature only.
pub fn true_rule(features: &[f64; FEATURES]) -> bool {
    let [heat, grind, time, amount, age, ..] = *features;
    let pulled_out = (heat + time) / 2.0;
    let fault = 4.0 * (pulled_out - 0.5).powi(2)
        + (grind - 0.4).powi(2)
        + 0.5 * (amount - 0.6).powi(2)
        + 0.5 * age * age;
    fault < 0.4
}

pub fn make_cups(count: usize, rng: &mut Rng) -> Vec<Cup> {
    (0..count)
        .map(|_| {
            let features = std::array::from_fn(|_| rng.uniform());
            let mistaken = rng.uniform() < NOISE;
            Cup {
                features,
                liked: true_rule(&features) != mistaken,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_gives_the_expected_answers() {
        let mut cup = [0.5; FEATURES];
        assert!(true_rule(&cup));
        // Very hot water spoils a long brew, but not a short one.
        cup[0] = 1.0;
        cup[2] = 0.9;
        assert!(!true_rule(&cup));
        cup[2] = 0.1;
        assert!(true_rule(&cup));
        // Old beans spoil it again.
        cup[4] = 1.0;
        assert!(!true_rule(&cup));
    }

    #[test]
    fn answers_are_fairly_balanced_and_noisy() {
        let cups = make_cups(20_000, &mut Rng::new(1));
        let share = |test: &dyn Fn(&Cup) -> bool| {
            cups.iter().filter(|c| test(c)).count() as f64 / cups.len() as f64
        };
        assert!((0.4..0.6).contains(&share(&|c| c.liked)));
        assert!((share(&|c| c.liked != true_rule(&c.features)) - NOISE).abs() < 0.01);
    }
}

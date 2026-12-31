//! Made-up weather and whether a hiker went out. The hiker follows a fixed
//! rule but sometimes acts out of character, so the best possible score is
//! known and a tree that memorises the odd days can be caught doing it.

use crate::rng::Rng;

pub const FEATURES: usize = 4;
pub const NAMES: [&str; FEATURES] = ["rain chance", "wind", "temperature", "day of month"];
pub const UNITS: [&str; FEATURES] = ["%", " km/h", " C", ""];

/// The lowest and highest value of each feature.
const RANGES: [[f64; 2]; FEATURES] = [[0.0, 100.0], [0.0, 60.0], [-5.0, 35.0], [1.0, 30.0]];

/// How often the hiker does the opposite of the rule.
pub const NOISE: f64 = 0.1;

pub struct Day {
    pub features: [f64; FEATURES],
    pub hiked: bool,
}

/// The rule behind the data. The day of the month plays no part in it, and
/// the tree has to find that out.
pub fn true_rule(features: &[f64; FEATURES]) -> bool {
    let [rain, wind, temperature, _] = *features;
    if rain < 40.0 {
        wind < 35.0 && temperature >= 5.0
    } else {
        // A warm, still day is worth the risk of getting wet.
        temperature >= 22.0 && wind < 20.0
    }
}

pub fn make_days(count: usize, rng: &mut Rng) -> Vec<Day> {
    (0..count)
        .map(|_| {
            let features = RANGES.map(|[low, high]| (low + rng.uniform() * (high - low)).round());
            let out_of_character = rng.uniform() < NOISE;
            Day {
                features,
                hiked: true_rule(&features) != out_of_character,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_gives_the_expected_answers() {
        assert!(true_rule(&[10.0, 10.0, 15.0, 1.0]));
        assert!(!true_rule(&[10.0, 50.0, 15.0, 1.0]));
        assert!(!true_rule(&[10.0, 10.0, 0.0, 1.0]));
        assert!(!true_rule(&[80.0, 10.0, 15.0, 1.0]));
        assert!(true_rule(&[80.0, 10.0, 30.0, 1.0]));
    }

    #[test]
    fn noise_flips_about_the_right_share() {
        let days = make_days(20_000, &mut Rng::new(1));
        let flipped = days
            .iter()
            .filter(|d| d.hiked != true_rule(&d.features))
            .count();
        assert!((flipped as f64 / days.len() as f64 - NOISE).abs() < 0.01);
    }
}

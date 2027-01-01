//! Made-up exam marks. Every student has two hidden abilities, and each mark is
//! a mixture of them plus some luck. Eight marks therefore hold little more
//! than two numbers' worth of information, which is what PCA should discover.

use crate::rng::Rng;

pub const SUBJECTS: usize = 8;
pub const NAMES: [&str; SUBJECTS] = [
    "maths",
    "physics",
    "chemistry",
    "computing",
    "Nepali",
    "English",
    "history",
    "drawing",
];

const AVERAGE: [f64; SUBJECTS] = [52.0, 50.0, 55.0, 58.0, 62.0, 57.0, 60.0, 65.0];

/// How many marks one unit of each ability is worth. Drawing depends on
/// neither, so it is pure luck as far as this data is concerned.
pub const NUMBERS: [f64; SUBJECTS] = [10.0, 9.0, 8.0, 8.0, 0.0, 1.0, 2.0, 0.0];
pub const WORDS: [f64; SUBJECTS] = [0.0, 1.0, 2.0, 0.0, 8.0, 7.0, 6.0, 0.0];

/// The spread of the luck in each mark.
pub const LUCK: f64 = 5.0;

pub struct Student {
    pub marks: [f64; SUBJECTS],
    /// Hidden from PCA, and only used to check what it found.
    pub numbers: f64,
    pub words: f64,
}

pub fn make_students(count: usize, rng: &mut Rng) -> Vec<Student> {
    (0..count)
        .map(|_| {
            let (numbers, words) = (rng.normal(), rng.normal());
            let marks = std::array::from_fn(|s| {
                AVERAGE[s] + NUMBERS[s] * numbers + WORDS[s] * words + LUCK * rng.normal()
            });
            Student {
                marks,
                numbers,
                words,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_have_the_intended_average_and_spread() {
        let students = make_students(20_000, &mut Rng::new(1));
        let count = students.len() as f64;
        for s in 0..SUBJECTS {
            let mean = students.iter().map(|x| x.marks[s]).sum::<f64>() / count;
            let variance = students
                .iter()
                .map(|x| (x.marks[s] - mean).powi(2))
                .sum::<f64>()
                / count;
            let expected = NUMBERS[s].powi(2) + WORDS[s].powi(2) + LUCK.powi(2);
            assert!((mean - AVERAGE[s]).abs() < 0.4);
            assert!((variance / expected - 1.0).abs() < 0.05);
        }
    }
}

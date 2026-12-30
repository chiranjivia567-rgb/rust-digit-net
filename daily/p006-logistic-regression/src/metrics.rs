//! Ways to judge predicted probabilities. Each prediction is paired with what
//! really happened.

pub type Outcome = (f64, bool);

/// The share of right answers when 50% or more counts as a yes.
pub fn accuracy(outcomes: &[Outcome]) -> f64 {
    let right = outcomes.iter().filter(|(p, y)| (*p >= 0.5) == *y).count();
    right as f64 / outcomes.len() as f64
}

/// Area under the ROC curve: the chance that a random yes was given a higher
/// probability than a random no. 0.5 is guessing and 1.0 is perfect. Unlike
/// accuracy, it doesn't depend on where the line between yes and no is drawn.
pub fn auc(outcomes: &[Outcome]) -> f64 {
    let (yes, no): (Vec<Outcome>, Vec<Outcome>) = outcomes.iter().partition(|(_, y)| *y);
    let mut wins = 0.0;
    for (y, _) in &yes {
        for (n, _) in &no {
            if y > n {
                wins += 1.0;
            } else if y == n {
                wins += 0.5;
            }
        }
    }
    wins / (yes.len() * no.len()) as f64
}

/// One row of a calibration table.
pub struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
    /// The average predicted probability.
    pub predicted: f64,
    /// How often the answer really was yes.
    pub actual: f64,
}

/// Groups similar predictions together and compares them with what happened.
/// When a good model says 70%, it should be right about 70% of the time.
pub fn calibration(outcomes: &[Outcome], bins: usize) -> Vec<Bin> {
    let mut totals = vec![(0_usize, 0.0, 0_usize); bins];
    for &(p, y) in outcomes {
        let (count, sum, yes) = &mut totals[((p * bins as f64) as usize).min(bins - 1)];
        *count += 1;
        *sum += p;
        *yes += usize::from(y);
    }
    totals
        .into_iter()
        .enumerate()
        .filter(|(_, (count, _, _))| *count > 0)
        .map(|(i, (count, sum, yes))| Bin {
            low: i as f64 / bins as f64,
            high: (i + 1) as f64 / bins as f64,
            count,
            predicted: sum / count as f64,
            actual: yes as f64 / count as f64,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accuracy_counts_right_answers() {
        let outcomes = [(0.9, true), (0.2, false), (0.6, false), (0.5, true)];
        assert_eq!(accuracy(&outcomes), 0.75);
    }

    #[test]
    fn auc_matches_known_cases() {
        assert_eq!(auc(&[(0.9, true), (0.8, true), (0.1, false)]), 1.0);
        assert_eq!(auc(&[(0.1, true), (0.9, false)]), 0.0);
        assert_eq!(auc(&[(0.5, true), (0.5, false)]), 0.5);
        // Of the four pairs, only 0.4 against 0.6 is the wrong way round.
        let mixed = [(0.8, true), (0.4, true), (0.6, false), (0.2, false)];
        assert_eq!(auc(&mixed), 0.75);
    }

    #[test]
    fn calibration_groups_and_averages() {
        let outcomes = [(0.1, false), (0.3, true), (0.9, true), (1.0, true)];
        let bins = calibration(&outcomes, 2);
        assert_eq!(bins.len(), 2);
        assert_eq!((bins[0].count, bins[1].count), (2, 2));
        assert!((bins[0].predicted - 0.2).abs() < 1e-12);
        assert_eq!((bins[0].actual, bins[1].actual), (0.5, 1.0));
    }
}

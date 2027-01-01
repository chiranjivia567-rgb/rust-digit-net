//! The genetic algorithm, and two simpler searches to compare it with. All of
//! them are allowed to try the same number of packings.

use crate::knapsack::{Packing, Problem};
use crate::rng::Rng;

#[derive(Clone)]
pub struct Individual {
    pub packing: Packing,
    /// The value of the bag, called fitness in genetic algorithms.
    pub value: u32,
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub population: usize,
    pub generations: usize,
    /// How many individuals compete to become a parent. A larger number favours
    /// the best more strongly, but variety is lost sooner.
    pub tournament: usize,
    /// The share of children that have two parents instead of one.
    pub crossover: f64,
    /// How many items are flipped in each child, on average.
    pub flips: f64,
    /// How many of the best survive unchanged into the next generation.
    pub elite: usize,
}

impl Settings {
    /// The number of packings that a run will try.
    pub const fn budget(&self) -> usize {
        self.population + self.generations * (self.population - self.elite)
    }
}

/// What a generation looked like.
pub struct Snapshot {
    pub best: u32,
    pub average: f64,
    /// The chance that two individuals disagree about an item, averaged over
    /// all items. Zero means that everyone is the same.
    pub variety: f64,
}

fn random_individual(problem: &Problem, rng: &mut Rng) -> Individual {
    let mut packing = vec![false; problem.items.len()];
    // Repairing an empty bag fills it in a random order.
    let value = problem.repair(&mut packing, rng);
    Individual { packing, value }
}

/// Changes each item with a small chance, then makes the result legal.
fn mutate(problem: &Problem, mut packing: Packing, flips: f64, rng: &mut Rng) -> Individual {
    let chance = flips / packing.len() as f64;
    for packed in &mut packing {
        if rng.uniform() < chance {
            *packed = !*packed;
        }
    }
    let value = problem.repair(&mut packing, rng);
    Individual { packing, value }
}

/// Picks a few individuals at random and returns the best of them.
fn choose_parent<'a>(population: &'a [Individual], size: usize, rng: &mut Rng) -> &'a Individual {
    (0..size)
        .map(|_| &population[rng.below(population.len())])
        .max_by_key(|individual| individual.value)
        .expect("a tournament has at least one entrant")
}

/// Takes each item's place from one parent or the other, at random. Whatever
/// the parents agree on is passed on unchanged.
fn cross(a: &[bool], b: &[bool], rng: &mut Rng) -> Packing {
    a.iter()
        .zip(b)
        .map(|(x, y)| if rng.uniform() < 0.5 { *x } else { *y })
        .collect()
}

fn snapshot(population: &[Individual]) -> Snapshot {
    let count = population.len() as f64;
    let items = population[0].packing.len();
    let variety = (0..items)
        .map(|i| {
            let share = population.iter().filter(|p| p.packing[i]).count() as f64 / count;
            2.0 * share * (1.0 - share)
        })
        .sum::<f64>()
        / items as f64;
    Snapshot {
        best: population.iter().map(|p| p.value).max().unwrap_or(0),
        average: population.iter().map(|p| f64::from(p.value)).sum::<f64>() / count,
        variety,
    }
}

/// Runs the genetic algorithm. Returns the best packing and a history with one
/// entry for each generation, starting with the random one.
pub fn evolve(
    problem: &Problem,
    settings: &Settings,
    rng: &mut Rng,
) -> (Individual, Vec<Snapshot>) {
    let best_first = |population: &mut Vec<Individual>| {
        population.sort_by_key(|individual| std::cmp::Reverse(individual.value));
    };
    let mut population: Vec<Individual> = (0..settings.population)
        .map(|_| random_individual(problem, rng))
        .collect();
    best_first(&mut population);
    let mut history = vec![snapshot(&population)];

    for _ in 0..settings.generations {
        let mut next = population[..settings.elite].to_vec();
        while next.len() < settings.population {
            let parent = choose_parent(&population, settings.tournament, rng);
            let packing = if rng.uniform() < settings.crossover {
                let other = choose_parent(&population, settings.tournament, rng);
                cross(&parent.packing, &other.packing, rng)
            } else {
                parent.packing.clone()
            };
            next.push(mutate(problem, packing, settings.flips, rng));
        }
        population = next;
        best_first(&mut population);
        history.push(snapshot(&population));
    }
    (population.swap_remove(0), history)
}

/// Fills the bag at random again and again, and keeps the best.
pub fn random_search(problem: &Problem, budget: usize, rng: &mut Rng) -> u32 {
    (0..budget)
        .map(|_| random_individual(problem, rng).value)
        .max()
        .unwrap_or(0)
}

/// Keeps a single packing and changes it a little each time, going back if it
/// gets worse. It uses the same changes as the genetic algorithm.
pub fn hill_climb(problem: &Problem, budget: usize, flips: f64, rng: &mut Rng) -> u32 {
    let mut current = random_individual(problem, rng);
    for _ in 1..budget {
        let changed = mutate(problem, current.packing.clone(), flips, rng);
        if changed.value >= current.value {
            current = changed;
        }
    }
    current.value
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: Settings = Settings {
        population: 60,
        generations: 60,
        tournament: 3,
        crossover: 0.9,
        flips: 1.5,
        elite: 2,
    };

    #[test]
    fn children_only_inherit_from_their_parents() {
        let mut rng = Rng::new(1);
        let a: Packing = (0..200).map(|i| i % 2 == 0).collect();
        let b: Packing = (0..200).map(|i| i % 3 == 0).collect();
        let child = cross(&a, &b, &mut rng);
        for i in 0..200 {
            assert!(child[i] == a[i] || child[i] == b[i]);
        }
        assert!(child != a && child != b);
    }

    #[test]
    fn tournaments_favour_the_best() {
        let population: Vec<Individual> = (0..10)
            .map(|value| Individual {
                packing: Vec::new(),
                value,
            })
            .collect();
        let mut rng = Rng::new(2);
        let total: u32 = (0..5000)
            .map(|_| choose_parent(&population, 3, &mut rng).value)
            .sum();
        // A parent picked at random would average 4.5. The best of three
        // averages 6.975, worked out from the chance of each value.
        assert!((f64::from(total) / 5000.0 - 6.975).abs() < 0.15);
    }

    #[test]
    fn the_best_never_gets_worse_and_is_always_legal() {
        let mut rng = Rng::new(3);
        let problem = Problem::random(50, &mut rng);
        let (best, history) = evolve(&problem, &SETTINGS, &mut rng);
        assert!(history.windows(2).all(|pair| pair[1].best >= pair[0].best));
        let totals = problem.totals(&best.packing);
        assert!(problem.fits(&totals));
        assert_eq!(totals.value, best.value);
        assert_eq!(history.last().unwrap().best, best.value);
        assert!(best.value <= problem.best_possible());
    }

    #[test]
    fn solves_small_problems_exactly() {
        let mut rng = Rng::new(4);
        for _ in 0..10 {
            let problem = Problem::random(14, &mut rng);
            let (best, _) = evolve(&problem, &SETTINGS, &mut rng);
            assert_eq!(best.value, problem.best_possible());
        }
    }

    #[test]
    fn variety_is_zero_when_everyone_is_the_same() {
        let one = Individual {
            packing: vec![true, false],
            value: 1,
        };
        let other = Individual {
            packing: vec![false, false],
            value: 1,
        };
        assert_eq!(snapshot(&[one.clone(), one.clone()]).variety, 0.0);
        // They disagree half the time about one of the two items.
        assert_eq!(snapshot(&[one, other]).variety, 0.25);
    }
}

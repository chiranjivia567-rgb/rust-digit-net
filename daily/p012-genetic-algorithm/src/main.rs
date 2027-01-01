//! A genetic algorithm packs a bag. A population of random packings improves
//! over many generations: the better ones have children, each child mixes two
//! parents, and small random changes keep new ideas coming.

mod evolve;
mod knapsack;
mod rng;

use evolve::{Settings, evolve, hill_climb, random_search};
use knapsack::Problem;
use rng::Rng;

const ITEMS: usize = 100;
const PROBLEMS: usize = 30;

// Each method has the settings that did best for it on a separate set of
// problems, so that none of them is held back by settings chosen for another.

/// Keeping the better half helps a lot here. Most children are worse than
/// their parents, and without it good packings are soon lost again.
const TWO_PARENTS: Settings = Settings {
    population: 200,
    generations: 200,
    tournament: 3,
    crossover: 0.9,
    flips: 1.0,
    elite: 100,
};

/// With no mixing of parents, larger changes are needed to find new ideas.
const ONE_PARENT: Settings = Settings {
    population: 100,
    generations: 402,
    tournament: 5,
    crossover: 0.0,
    flips: 3.0,
    elite: 50,
};

const HILL_CLIMBING_FLIPS: f64 = 1.5;

/// How many packings every search may try.
const BUDGET: usize = TWO_PARENTS.budget();
const _: () = assert!(ONE_PARENT.budget() == BUDGET);

/// How far below the best possible value, in percent.
fn shortfall(value: u32, best: u32) -> f64 {
    (1.0 - f64::from(value) / f64::from(best)) * 100.0
}

/// The methods to compare. Each gives the value of the bag it packs.
type Method = (&'static str, fn(&Problem, &mut Rng) -> u32);

const METHODS: [Method; 5] = [
    ("random search", |problem, rng| {
        random_search(problem, BUDGET, rng)
    }),
    ("best value for space", |problem, _| problem.greedy()),
    ("hill climbing", |problem, rng| {
        hill_climb(problem, BUDGET, HILL_CLIMBING_FLIPS, rng)
    }),
    ("genetic, one parent", |problem, rng| {
        evolve(problem, &ONE_PARENT, rng).0.value
    }),
    ("genetic, two parents", |problem, rng| {
        evolve(problem, &TWO_PARENTS, rng).0.value
    }),
];

/// The shortfall of each method on each problem.
fn compare(problems: usize, rng: &mut Rng) -> Vec<(&'static str, Vec<f64>)> {
    let mut table: Vec<_> = METHODS.iter().map(|(name, _)| (*name, vec![])).collect();
    for _ in 0..problems {
        let problem = Problem::random(ITEMS, rng);
        let best = problem.best_possible();
        for ((_, results), (_, method)) in table.iter_mut().zip(METHODS) {
            results.push(shortfall(method(&problem, rng), best));
        }
    }
    table
}

fn average(list: &[f64]) -> f64 {
    list.iter().sum::<f64>() / list.len() as f64
}

fn main() {
    let mut rng = Rng::new(12);
    let problem = Problem::random(ITEMS, &mut rng);
    let best = problem.best_possible();
    println!(
        "{ITEMS} items, and a bag that holds {} kg and {} litres",
        problem.max_weight, problem.max_volume
    );
    println!("Best possible value, worked out exactly: {best}\n");

    let (winner, history) = evolve(&problem, &TWO_PARENTS, &mut rng);
    println!("  generation    best   average   below best possible   variety");
    for generation in [0, 1, 2, 5, 10, 20, 50, 100, 150, 200] {
        let now = &history[generation];
        println!(
            "  {generation:>10}   {:>5}   {:>7.1}   {:>18.2}%   {:>7.3}",
            now.best,
            now.average,
            shortfall(now.best, best),
            now.variety
        );
    }
    let totals = problem.totals(&winner.packing);
    println!(
        "\nThe winner packs {} items: {} kg, {} litres, value {}",
        winner.packing.iter().filter(|packed| **packed).count(),
        totals.weight,
        totals.volume,
        totals.value
    );

    println!("\n{PROBLEMS} new problems. Apart from \"best value for space\", which packs just");
    println!("one bag, every method tries {} packings:\n", BUDGET);
    println!("  method                 below best possible    worst   solved exactly");
    for (name, results) in compare(PROBLEMS, &mut rng) {
        println!(
            "  {name:<22} {:>18.2}% {:>7.2}% {:>10} of {PROBLEMS}",
            average(&results),
            results.iter().copied().fold(0.0, f64::max),
            results.iter().filter(|r| **r == 0.0).count()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evolution_beats_the_simpler_searches() {
        let table = compare(8, &mut Rng::new(50));
        let get = |name| average(&table.iter().find(|(n, _)| *n == name).unwrap().1);
        let genetic = get("genetic, two parents");
        assert!(genetic < 0.25 * get("random search"));
        assert!(genetic < get("hill climbing"));
        assert!(genetic < get("genetic, one parent"));
        assert!(genetic < 1.5);
    }
}

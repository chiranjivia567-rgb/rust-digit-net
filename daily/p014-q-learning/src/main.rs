//! Q-learning: an agent learns to cross a slippery frozen lake by trying
//! things and remembering how they turned out. The best possible policy is
//! worked out separately, so it is known how well the agent really does.

mod learn;
mod plan;
mod rng;
mod world;

use learn::{Explore, Learner, SHRINK, best_action};
use plan::{Policy, evaluate, evaluate_random, goal_chance, solve};
use rng::Rng;
use world::{ARROWS, Tile, World};

const EPISODES: usize = 10_000;
/// The comparison averages over this many separate learners.
const RUNS: usize = 50;
/// When to look at what has been learned so far.
const CHECKS: [usize; 5] = [100, 300, 1000, 3000, 10_000];

const WAYS: [(&str, Explore); 5] = [
    ("never random", Explore::Always(0.0)),
    ("10% random", Explore::Always(0.1)),
    ("50% random", Explore::Always(0.5)),
    ("always random", Explore::Always(1.0)),
    ("100% falling to 5%", Explore::Falling(1.0, 0.05)),
];

/// Draws the map with an arrow on each tile. Tiles for which `known` is false
/// get a question mark.
fn draw(world: &World, policy: &Policy, known: impl Fn(usize) -> bool) -> Vec<String> {
    let letters: Vec<char> = world
        .tiles
        .iter()
        .enumerate()
        .map(|(position, tile)| match tile {
            Tile::Rock => '#',
            Tile::Hole => 'O',
            Tile::Goal => 'G',
            Tile::Ice if known(position) => ARROWS[policy[position]],
            Tile::Ice => '?',
        })
        .collect();
    letters
        .chunks(world.width)
        .map(|row| row.iter().map(|c| format!("{c} ")).collect())
        .collect()
}

/// How one way of exploring did, averaged over many learners.
struct Summary {
    /// The exact value of the learned policy at each check.
    learned: [f64; CHECKS.len()],
    arrives: f64,
    /// What an episode earned on average, mistakes and random steps included.
    earned: f64,
    /// How many learners ended within 1 point of the best policy.
    close: usize,
}

fn measure(world: &World, explore: Explore, shrink: f64, runs: usize, rng: &mut Rng) -> Summary {
    let best = solve(world).1[world.start];
    let mut summary = Summary {
        learned: [0.0; CHECKS.len()],
        arrives: 0.0,
        earned: 0.0,
        close: 0,
    };
    let part = 1.0 / runs as f64;
    for _ in 0..runs {
        let mut learner = Learner::new(world, shrink);
        let mut last = 0.0;
        let earned = learner.train(world, EPISODES, explore, rng, |done, learner| {
            if let Some(check) = CHECKS.iter().position(|c| *c == done) {
                last = evaluate(world, &learner.policy())[world.start];
                summary.learned[check] += part * last;
            }
        });
        summary.earned += part * earned.iter().sum::<f64>() / EPISODES as f64;
        summary.arrives += part * goal_chance(world, &learner.policy());
        summary.close += usize::from(last > best - 1.0);
    }
    summary
}

fn main() {
    let world = World::lake();
    let (best_policy, best_values) = solve(&world);
    let best = best_values[world.start];

    println!("A frozen lake. The start is at the top left, G is the goal, O is a hole");
    println!("and # is a rock. One step in five slides off to one side.\n");

    let mut rng = Rng::new(14);
    let mut learner = Learner::new(&world, SHRINK);
    let mut stages = Vec::new();
    let falling = WAYS[WAYS.len() - 1].1;
    learner.train(&world, EPISODES, falling, &mut rng, |done, learner| {
        if [10, 1000, EPISODES].contains(&done) {
            let known = |tile: usize| learner.table[tile].iter().any(|v| *v != 0.0);
            let policy = learner.policy();
            stages.push((
                format!("after {done} episodes"),
                draw(&world, &policy, known),
                evaluate(&world, &policy)[world.start],
            ));
        }
    });
    stages.push((
        "best possible".to_string(),
        draw(&world, &best_policy, |_| true),
        best,
    ));
    println!("What one learner would do on each tile (? is a tile it has never left):\n");
    for pair in stages.chunks(2) {
        let titles: Vec<String> = pair.iter().map(|s| format!("{:<32}", s.0)).collect();
        println!("  {}", titles.concat().trim_end());
        for row in 0..pair[0].1.len() {
            let rows: Vec<String> = pair.iter().map(|s| format!("{:<32}", s.1[row])).collect();
            println!("  {}", rows.concat().trim_end());
        }
        let values: Vec<String> = pair
            .iter()
            .map(|s| format!("{:<32}", format!("worth {:.1}", s.2)))
            .collect();
        println!("  {}\n", values.concat().trim_end());
    }

    let start = &learner.table[world.start];
    println!(
        "At the start, the learner expects {:.1}. The best policy is really worth {best:.1}.",
        start[best_action(start)]
    );
    let same = world
        .open_tiles()
        .filter(|t| learner.policy()[*t] == best_policy[*t])
        .count();
    println!(
        "It agrees with the best policy on {same} of {} tiles.\n",
        world.open_tiles().count()
    );

    println!("Ways of exploring, average over {RUNS} learners. The numbers are what the");
    println!("learned policy is worth, worked out exactly, after this many episodes:\n");
    print!("  {:<20}", "");
    for check in CHECKS {
        print!("{check:>7}");
    }
    println!("   reaches goal   near best   earned while learning");
    for (name, explore) in WAYS {
        let summary = measure(&world, explore, SHRINK, RUNS, &mut rng);
        print!("  {name:<20}");
        for value in summary.learned {
            print!("{value:>7.1}");
        }
        println!(
            "   {:>11.1}%   {:>3} of {RUNS}   {:>21.1}",
            summary.arrives * 100.0,
            summary.close,
            summary.earned
        );
    }

    // If the steps shrink too fast, early wrong guesses are hardly corrected:
    // news from the goal has to travel back one tile at a time.
    println!("\nThe same with 50% random steps, if the n-th update moves by 1 / n^p:\n");
    for shrink in [0.5, SHRINK, 0.8, 1.0] {
        let summary = measure(&world, Explore::Always(0.5), shrink, RUNS, &mut rng);
        print!("  {:<20}", format!("p = {shrink}"));
        for value in summary.learned {
            print!("{value:>7.1}");
        }
        println!();
    }
    println!(
        "\n  Best possible: {best:.1}, and it reaches the goal {:.1}% of the time.",
        goal_chance(&world, &best_policy) * 100.0
    );
    println!(
        "  Random steps, without learning: {:.1}.",
        evaluate_random(&world)[world.start]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falling_exploration_learns_well_on_average() {
        let world = World::lake();
        let best = solve(&world).1[world.start];
        let (_, explore) = WAYS[WAYS.len() - 1];
        let summary = measure(&world, explore, SHRINK, 8, &mut Rng::new(60));
        let last = summary.learned[CHECKS.len() - 1];
        assert!(last > best - 4.0 && last < best + 1e-6);
        assert!(last > summary.learned[0]);
        // Random steps cost something while learning.
        assert!(summary.earned < last);
    }

    #[test]
    fn drawing_keeps_the_shape_of_the_map() {
        let world = World::parse(&["S#", "OG"]);
        assert_eq!(draw(&world, &vec![2, 0, 0, 0], |_| true), ["v # ", "O G "]);
        assert_eq!(draw(&world, &vec![2, 0, 0, 0], |_| false)[0], "? # ");
    }
}

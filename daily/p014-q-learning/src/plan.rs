//! Exact answers, worked out from the map and the true chances of slipping.
//! The learner never sees any of this. It is the yardstick.

use crate::world::{ACTIONS, World};

/// How much a reward is worth if it comes one step later.
pub const DISCOUNT: f64 = 0.98;
const TOLERANCE: f64 = 1e-10;

/// One action for every tile. Tiles without a decision hold a 0.
pub type Policy = Vec<usize>;

/// The value of an action: its reward, plus what the next tile is worth.
fn action_value(world: &World, values: &[f64], tile: usize, action: usize) -> f64 {
    world
        .outcomes(tile, action)
        .iter()
        .map(|o| {
            let later = if o.finished { 0.0 } else { values[o.tile] };
            o.chance * (o.reward + DISCOUNT * later)
        })
        .sum()
}

/// Updates every tile again and again until nothing changes any more.
fn settle(world: &World, update: impl Fn(&[f64], usize) -> f64) -> Vec<f64> {
    let mut values = vec![0.0; world.tiles.len()];
    loop {
        let mut change = 0.0_f64;
        for tile in world.open_tiles() {
            let new = update(&values, tile);
            change = change.max((new - values[tile]).abs());
            values[tile] = new;
        }
        if change < TOLERANCE {
            return values;
        }
    }
}

/// The best possible policy and what each tile is worth under it (value
/// iteration). A tile is worth as much as its best action.
pub fn solve(world: &World) -> (Policy, Vec<f64>) {
    let values = settle(world, |values, tile| {
        (0..ACTIONS)
            .map(|action| action_value(world, values, tile, action))
            .fold(f64::NEG_INFINITY, f64::max)
    });
    let mut policy = vec![0; world.tiles.len()];
    for tile in world.open_tiles() {
        policy[tile] = (0..ACTIONS)
            .max_by(|a, b| {
                let value = |action| action_value(world, &values, tile, action);
                value(*a).total_cmp(&value(*b))
            })
            .unwrap_or(0);
    }
    (policy, values)
}

/// What each tile is worth when following a policy. This is the exact
/// average, so luck plays no part in comparing two policies.
pub fn evaluate(world: &World, policy: &Policy) -> Vec<f64> {
    settle(world, |values, tile| {
        action_value(world, values, tile, policy[tile])
    })
}

/// What each tile is worth when every step is random.
pub fn evaluate_random(world: &World) -> Vec<f64> {
    settle(world, |values, tile| {
        let sum: f64 = (0..ACTIONS)
            .map(|action| action_value(world, values, tile, action))
            .sum();
        sum / ACTIONS as f64
    })
}

/// The chance of getting from the start to the goal without falling in.
pub fn goal_chance(world: &World, policy: &Policy) -> f64 {
    let chances = settle(world, |chances, tile| {
        world
            .outcomes(tile, policy[tile])
            .iter()
            .map(|o| {
                let arrives = if o.finished {
                    f64::from(o.reward > 0.0)
                } else {
                    chances[o.tile]
                };
                o.chance * arrives
            })
            .sum()
    });
    chances[world.start]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn corridor_matches_the_answer_by_hand() {
        // Slipping sideways only bumps into the wall, so each step works with
        // a chance of 0.8. With v the value: v = 0.8 * 99 + 0.2 * (0.98 v - 1).
        let world = World::parse(&["SG"]);
        let (policy, values) = solve(&world);
        assert_eq!(policy[0], 1);
        let expected = (0.8 * 99.0 - 0.2) / (1.0 - 0.2 * DISCOUNT);
        assert!((values[0] - expected).abs() < 1e-8);
        assert!((goal_chance(&world, &policy) - 1.0).abs() < 1e-8);
    }

    #[test]
    fn no_single_change_improves_the_best_policy() {
        let world = World::lake();
        let (policy, values) = solve(&world);
        let followed = evaluate(&world, &policy);
        for tile in world.open_tiles() {
            assert!((followed[tile] - values[tile]).abs() < 1e-6);
            for action in 0..ACTIONS {
                assert!(action_value(&world, &values, tile, action) <= values[tile] + 1e-8);
            }
        }
        assert!(evaluate_random(&world)[world.start] < values[world.start]);
    }

    #[test]
    fn exact_value_agrees_with_walking_the_policy() {
        let world = World::lake();
        let (policy, values) = solve(&world);
        let mut rng = Rng::new(2);
        let (mut total, mut arrived) = (0.0, 0.0);
        const WALKS: usize = 20_000;
        for _ in 0..WALKS {
            let (mut tile, mut weight) = (world.start, 1.0);
            loop {
                let outcome = world.step(tile, policy[tile], &mut rng);
                total += weight * outcome.reward;
                weight *= DISCOUNT;
                tile = outcome.tile;
                if outcome.finished {
                    arrived += f64::from(outcome.reward > 0.0);
                    break;
                }
            }
        }
        assert!((total / WALKS as f64 - values[world.start]).abs() < 0.7);
        assert!((arrived / WALKS as f64 - goal_chance(&world, &policy)).abs() < 0.01);
    }
}

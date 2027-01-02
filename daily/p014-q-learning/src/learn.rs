//! Q-learning: finding a good policy by trial and error, with no map and no
//! idea of how slippery the ice is.

use crate::plan::{DISCOUNT, Policy};
use crate::rng::Rng;
use crate::world::{ACTIONS, World};

/// An episode is stopped after this many steps, in case it goes in circles.
const LONGEST: usize = 500;

/// How often the learner tries a random action instead of the one that looks
/// best so far.
#[derive(Clone, Copy)]
pub enum Explore {
    Always(f64),
    /// Falls steadily from the first number to the second over the whole run.
    Falling(f64, f64),
}

impl Explore {
    fn chance(self, progress: f64) -> f64 {
        match self {
            Self::Always(chance) => chance,
            Self::Falling(from, to) => from + (to - from) * progress,
        }
    }
}

/// How quickly the learning steps shrink: the n-th update of an action moves
/// it by n to the power of minus this. Picked by trying a few on this lake.
pub const SHRINK: f64 = 0.6;

pub struct Learner {
    /// The Q table: for each tile, how good each action has turned out.
    pub table: Vec<[f64; ACTIONS]>,
    visits: Vec<[u32; ACTIONS]>,
    shrink: f64,
}

/// The position of the largest number. The first one wins a tie.
pub fn best_action(values: &[f64; ACTIONS]) -> usize {
    let mut best = 0;
    for action in 1..ACTIONS {
        if values[action] > values[best] {
            best = action;
        }
    }
    best
}

impl Learner {
    pub fn new(world: &World, shrink: f64) -> Self {
        Self {
            table: vec![[0.0; ACTIONS]; world.tiles.len()],
            visits: vec![[0; ACTIONS]; world.tiles.len()],
            shrink,
        }
    }

    /// The heart of it. The reward plus the value of the best next action is
    /// a fresh estimate of what this action is worth, so move a little way
    /// towards it. `next` is `None` if the episode is over.
    ///
    /// Using the best next action, and not the one that will really be taken,
    /// is what lets it learn the best policy while behaving randomly.
    fn update(&mut self, tile: usize, action: usize, reward: f64, next: Option<usize>) {
        let later = next.map_or(0.0, |tile| {
            let values = &self.table[tile];
            values[best_action(values)]
        });
        let visits = &mut self.visits[tile][action];
        *visits += 1;
        // Big steps at first, then smaller ones, so that the luck of single
        // slips averages out in the end.
        let rate = f64::from(*visits).powf(-self.shrink);
        let value = &mut self.table[tile][action];
        *value += rate * (reward + DISCOUNT * later - *value);
    }

    /// Crosses the lake once, learning at every step, and returns the
    /// discounted rewards that were earned on the way.
    pub fn episode(&mut self, world: &World, explore: f64, rng: &mut Rng) -> f64 {
        let (mut tile, mut earned, mut weight) = (world.start, 0.0, 1.0);
        for _ in 0..LONGEST {
            let action = if rng.uniform() < explore {
                rng.below(ACTIONS)
            } else {
                best_action(&self.table[tile])
            };
            let outcome = world.step(tile, action, rng);
            let next = (!outcome.finished).then_some(outcome.tile);
            self.update(tile, action, outcome.reward, next);
            earned += weight * outcome.reward;
            weight *= DISCOUNT;
            tile = outcome.tile;
            if outcome.finished {
                break;
            }
        }
        earned
    }

    /// Learns for a number of episodes and returns what each one earned.
    /// `watch` is called after each episode, with the number done so far.
    pub fn train(
        &mut self,
        world: &World,
        episodes: usize,
        explore: Explore,
        rng: &mut Rng,
        mut watch: impl FnMut(usize, &Self),
    ) -> Vec<f64> {
        (0..episodes)
            .map(|done| {
                let chance = explore.chance(done as f64 / episodes as f64);
                let earned = self.episode(world, chance, rng);
                watch(done + 1, self);
                earned
            })
            .collect()
    }

    /// Always takes the action that looks best, with no more exploring.
    pub fn policy(&self) -> Policy {
        self.table.iter().map(best_action).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{evaluate, solve};

    #[test]
    fn update_moves_towards_the_new_estimate() {
        let world = World::parse(&["S.G"]);
        let mut learner = Learner::new(&world, SHRINK);
        learner.table[1] = [0.0, 10.0, 3.0, 0.0];
        // The first visit jumps the whole way.
        learner.update(0, 1, -1.0, Some(1));
        assert!((learner.table[0][1] - (10.0 * DISCOUNT - 1.0)).abs() < 1e-12);
        // The second goes only part of the way, and nothing follows the end.
        let before = learner.table[0][1];
        learner.update(0, 1, 49.0, None);
        let expected = before + 2.0_f64.powf(-SHRINK) * (49.0 - before);
        assert!((learner.table[0][1] - expected).abs() < 1e-12);
    }

    #[test]
    fn exploring_falls_from_one_number_to_the_other() {
        let explore = Explore::Falling(1.0, 0.2);
        assert_eq!(explore.chance(0.0), 1.0);
        assert!((explore.chance(0.5) - 0.6).abs() < 1e-12);
        assert!((explore.chance(1.0) - 0.2).abs() < 1e-12);
    }

    #[test]
    fn learns_the_true_values_of_a_small_world() {
        let world = World::parse(&["S..", ".O.", "..G"]);
        let (_, exact) = solve(&world);
        let mut learner = Learner::new(&world, SHRINK);
        let mut rng = Rng::new(3);
        learner.train(&world, 400_000, Explore::Always(0.5), &mut rng, |_, _| {});
        for tile in world.open_tiles() {
            let learned = learner.table[tile][best_action(&learner.table[tile])];
            assert!((learned - exact[tile]).abs() < 2.5, "{learned}");
        }
    }

    #[test]
    fn learns_a_nearly_perfect_way_across_the_lake() {
        let world = World::lake();
        let (_, exact) = solve(&world);
        let mut learner = Learner::new(&world, SHRINK);
        let explore = Explore::Falling(1.0, 0.05);
        learner.train(&world, 10_000, explore, &mut Rng::new(4), |_, _| {});
        let learned = evaluate(&world, &learner.policy())[world.start];
        assert!(learned > exact[world.start] - 4.0, "{learned}");
    }
}

//! A frozen lake to cross. The ice is slippery, so a step does not always go
//! the way it was meant to.

use crate::rng::Rng;

const MAP: [&str; 7] = [
    "S....#......",
    "..#.....O...",
    "..#..O....#.",
    "...O...#..O.",
    ".#...#...O..",
    "...O....#...",
    ".O....O....G",
];

pub const ACTIONS: usize = 4;
pub const ARROWS: [char; ACTIONS] = ['^', '>', 'v', '<'];

/// How often a step slides off to the left or right of where it was aimed.
const SLIP: f64 = 0.2;
const STEP_COST: f64 = -1.0;
const GOAL_REWARD: f64 = 100.0;
const HOLE_REWARD: f64 = -50.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tile {
    Ice,
    Rock,
    Hole,
    Goal,
}

pub struct World {
    pub width: usize,
    pub tiles: Vec<Tile>,
    pub start: usize,
}

/// What can happen after a step.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub chance: f64,
    pub tile: usize,
    pub reward: f64,
    /// True at the goal or in a hole, where the episode is over.
    pub finished: bool,
}

impl World {
    pub fn lake() -> Self {
        Self::parse(&MAP)
    }

    pub fn parse(map: &[&str]) -> Self {
        let letters: Vec<char> = map.iter().flat_map(|row| row.chars()).collect();
        Self {
            width: map[0].len(),
            start: letters
                .iter()
                .position(|c| *c == 'S')
                .expect("the map has a start"),
            tiles: letters
                .iter()
                .map(|letter| match letter {
                    '#' => Tile::Rock,
                    'O' => Tile::Hole,
                    'G' => Tile::Goal,
                    _ => Tile::Ice,
                })
                .collect(),
        }
    }

    /// Where a move ends up. Rocks and the edge of the map block it.
    fn neighbour(&self, tile: usize, direction: usize) -> usize {
        let (row, column) = (tile / self.width, tile % self.width);
        let height = self.tiles.len() / self.width;
        let next = match direction {
            0 if row > 0 => tile - self.width,
            1 if column + 1 < self.width => tile + 1,
            2 if row + 1 < height => tile + self.width,
            3 if column > 0 => tile - 1,
            _ => tile,
        };
        if self.tiles[next] == Tile::Rock {
            tile
        } else {
            next
        }
    }

    /// Everything that can happen after an action, with its chance. Only the
    /// exact solver in `plan.rs` may look at this. The learner has to find out
    /// by trying.
    pub fn outcomes(&self, tile: usize, action: usize) -> [Outcome; 3] {
        [
            (action, 1.0 - SLIP),
            ((action + 1) % ACTIONS, SLIP / 2.0),
            ((action + 3) % ACTIONS, SLIP / 2.0),
        ]
        .map(|(direction, chance)| {
            let tile = self.neighbour(tile, direction);
            let (bonus, finished) = match self.tiles[tile] {
                Tile::Goal => (GOAL_REWARD, true),
                Tile::Hole => (HOLE_REWARD, true),
                Tile::Ice | Tile::Rock => (0.0, false),
            };
            Outcome {
                chance,
                tile,
                reward: STEP_COST + bonus,
                finished,
            }
        })
    }

    /// Takes one step and returns what happened.
    pub fn step(&self, tile: usize, action: usize, rng: &mut Rng) -> Outcome {
        let outcomes = self.outcomes(tile, action);
        let mut left = rng.uniform();
        for outcome in outcomes {
            if left < outcome.chance {
                return outcome;
            }
            left -= outcome.chance;
        }
        outcomes[0] // Only reached if rounding leaves a tiny remainder.
    }

    /// The tiles where a decision has to be made.
    pub fn open_tiles(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.tiles.len()).filter(|t| self.tiles[*t] == Tile::Ice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chances_add_up_to_one() {
        let world = World::lake();
        for tile in world.open_tiles() {
            for action in 0..ACTIONS {
                let sum: f64 = world.outcomes(tile, action).iter().map(|o| o.chance).sum();
                assert!((sum - 1.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn edges_and_rocks_block_the_way() {
        let world = World::parse(&["S#", ".G"]);
        for direction in [0, 1, 3] {
            assert_eq!(world.neighbour(0, direction), 0);
        }
        assert_eq!(world.neighbour(0, 2), 2);
        assert_eq!(world.neighbour(2, 1), 3);
    }

    #[test]
    fn steps_follow_the_stated_chances() {
        let world = World::parse(&["...", ".S.", "..."]);
        let mut rng = Rng::new(1);
        let mut counts = [0.0_f64; 9];
        for _ in 0..50_000 {
            counts[world.step(4, 1, &mut rng).tile] += 1.0 / 50_000.0;
        }
        for (tile, expected) in [(5, 0.8), (1, 0.1), (7, 0.1), (3, 0.0)] {
            assert!((counts[tile] - expected).abs() < 0.01);
        }
    }

    #[test]
    fn goal_and_holes_end_the_episode() {
        let world = World::parse(&["OSG"]);
        let [goal, ..] = world.outcomes(1, 1);
        let [hole, ..] = world.outcomes(1, 3);
        assert!(goal.finished && hole.finished);
        assert_eq!(goal.reward, STEP_COST + GOAL_REWARD);
        assert_eq!(hole.reward, STEP_COST + HOLE_REWARD);
    }
}

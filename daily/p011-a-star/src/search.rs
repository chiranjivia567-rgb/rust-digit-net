//! One search that becomes breadth-first search, Dijkstra's algorithm, greedy
//! search or A*, depending on how it chooses which tile to look at next.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::map::Map;

/// The next tile to look at is the one with the lowest
/// `past` x (cost so far) + `guess` x (distance still to go).
#[derive(Clone, Copy)]
pub struct Strategy {
    pub name: &'static str,
    pub past: u32,
    pub guess: u32,
    /// Whether it knows that mud is slow. If not, it counts only steps.
    pub sees_mud: bool,
}

const fn strategy(name: &'static str, past: u32, guess: u32, sees_mud: bool) -> Strategy {
    Strategy {
        name,
        past,
        guess,
        sees_mud,
    }
}

/// Counts steps and nothing else.
pub const BREADTH_FIRST: Strategy = strategy("breadth-first", 1, 0, false);
/// Spreads out evenly by cost, with no idea where the goal is.
pub const DIJKSTRA: Strategy = strategy("Dijkstra", 1, 0, true);
/// Adds the distance still to go. That distance is never more than the true
/// cost, and because of this the first path found is always a cheapest one.
pub const A_STAR: Strategy = strategy("A*", 1, 1, true);
/// Trusts the distance twice as much. It can miss the cheapest path, but never
/// pays more than twice as much.
pub const HASTY_A_STAR: Strategy = strategy("A*, doubled guess", 1, 2, true);
/// Rushes towards the goal, whatever it costs.
pub const GREEDY: Strategy = strategy("greedy", 0, 1, true);

pub const ALL: [Strategy; 5] = [BREADTH_FIRST, DIJKSTRA, A_STAR, HASTY_A_STAR, GREEDY];

pub struct Found {
    /// From the start to the goal, including both.
    pub path: Vec<usize>,
    /// The real cost of walking the path, with mud counted.
    pub cost: u32,
    /// The tiles looked at, in order.
    pub explored: Vec<usize>,
}

/// The cost of walking a path. The tile it starts on is free.
pub fn walking_cost(map: &Map, path: &[usize]) -> u32 {
    path[1..]
        .iter()
        .map(|tile| map.tiles[*tile].cost().expect("a path avoids walls"))
        .sum()
}

/// Looks for a path, or returns `None` if the goal cannot be reached.
pub fn search(map: &Map, start: usize, goal: usize, strategy: Strategy) -> Option<Found> {
    // The best known cost of each tile, and the tile it was reached from.
    let mut best = vec![u32::MAX; map.tiles.len()];
    let mut previous = vec![start; map.tiles.len()];
    let mut finished = vec![false; map.tiles.len()];
    let mut explored = Vec::new();

    // `BinaryHeap` gives the largest entry first, and `Reverse` turns it
    // round. When two tiles are equally promising, the one closer to the goal
    // goes first, which avoids exploring many equally good paths at once.
    let mut waiting = BinaryHeap::new();
    let entry = |tile: usize, cost: u32| {
        let distance = map.distance(tile, goal);
        let priority = strategy.past * cost + strategy.guess * distance;
        Reverse((priority, distance, tile))
    };
    best[start] = 0;
    waiting.push(entry(start, 0));

    while let Some(Reverse((_, _, tile))) = waiting.pop() {
        // A tile is added again whenever a cheaper way to it turns up, so old
        // entries for it can still be waiting.
        if finished[tile] {
            continue;
        }
        finished[tile] = true;
        explored.push(tile);
        if tile == goal {
            let mut path = vec![goal];
            let mut here = goal;
            while here != start {
                here = previous[here];
                path.push(here);
            }
            path.reverse();
            return Some(Found {
                cost: walking_cost(map, &path),
                path,
                explored,
            });
        }
        for next in map.neighbours(tile) {
            let Some(step) = map.tiles[next].cost() else {
                continue;
            };
            let cost = best[tile] + if strategy.sees_mud { step } else { 1 };
            if !finished[next] && cost < best[next] {
                best[next] = cost;
                previous[next] = tile;
                waiting.push(entry(next, cost));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Tile;
    use crate::rng::Rng;

    /// The cheapest cost to every tile, found in the slowest and simplest way:
    /// keep improving every tile from its neighbours until nothing changes.
    fn cheapest_costs(map: &Map, start: usize) -> Vec<Option<u32>> {
        let mut costs = vec![None; map.tiles.len()];
        costs[start] = Some(0);
        loop {
            let mut changed = false;
            for tile in 0..map.tiles.len() {
                let Some(step) = map.tiles[tile].cost() else {
                    continue;
                };
                let Some(around) = map.neighbours(tile).filter_map(|n| costs[n]).min() else {
                    continue;
                };
                let cost: u32 = around + step;
                if costs[tile].is_none_or(|old| cost < old) {
                    costs[tile] = Some(cost);
                    changed = true;
                }
            }
            if !changed {
                return costs;
            }
        }
    }

    fn small_maps() -> Vec<(Map, usize, usize)> {
        let mut rng = Rng::new(3);
        (0..60)
            .map(|i| {
                let map = if i % 2 == 0 {
                    Map::maze(17, 13, &mut rng)
                } else {
                    Map::field(16, 12, &mut rng)
                };
                let (start, goal) = map.pick_ends(&mut rng);
                (map, start, goal)
            })
            .collect()
    }

    #[test]
    fn costs_agree_with_a_simple_method() {
        for (map, start, goal) in small_maps() {
            let answer = cheapest_costs(&map, start)[goal];
            for strategy in ALL {
                let found = search(&map, start, goal, strategy).map(|f| f.cost);
                // Every search finds a path whenever there is one.
                assert_eq!(found.is_some(), answer.is_some());
                let (Some(found), Some(answer)) = (found, answer) else {
                    continue;
                };
                assert!(found >= answer);
                if [DIJKSTRA.name, A_STAR.name].contains(&strategy.name) {
                    assert_eq!(found, answer);
                }
                if strategy.name == HASTY_A_STAR.name {
                    assert!(found <= 2 * answer);
                }
            }
        }
    }

    #[test]
    fn paths_are_unbroken() {
        for (map, start, goal) in small_maps() {
            for strategy in ALL {
                let Some(found) = search(&map, start, goal, strategy) else {
                    continue;
                };
                assert_eq!(found.path[0], start);
                assert_eq!(*found.path.last().unwrap(), goal);
                assert!(found.path.iter().all(|t| map.tiles[*t] != Tile::Wall));
                for pair in found.path.windows(2) {
                    assert!(map.neighbours(pair[0]).any(|n| n == pair[1]));
                }
            }
        }
    }

    #[test]
    fn the_guess_is_never_too_high() {
        // This is the promise that A* depends on.
        for (map, start, _) in small_maps() {
            for (tile, cost) in cheapest_costs(&map, start).into_iter().enumerate() {
                if let Some(cost) = cost {
                    assert!(map.distance(start, tile) <= cost);
                }
            }
        }
    }

    #[test]
    fn walks_around_mud_when_that_is_cheaper() {
        let map = Map::parse(".~~. .... ####");
        assert_eq!(search(&map, 0, 3, A_STAR).unwrap().cost, 5);
        // Breadth-first search goes straight through: 5 + 5 + 1.
        assert_eq!(search(&map, 0, 3, BREADTH_FIRST).unwrap().cost, 11);
    }

    #[test]
    fn notices_when_there_is_no_way_through() {
        let map = Map::parse("..#.. ..#.. ..#..");
        assert!(search(&map, 0, 4, A_STAR).is_none());
    }

    #[test]
    fn starting_at_the_goal_costs_nothing() {
        let map = Map::parse("...");
        let found = search(&map, 1, 1, A_STAR).unwrap();
        assert_eq!((found.cost, found.path), (0, vec![1]));
    }
}

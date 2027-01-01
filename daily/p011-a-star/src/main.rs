//! A* finds the cheapest path through a maze. It works like a search that
//! spreads out in all directions, but leans towards the goal, so it usually
//! has to look at less of the map.

mod map;
mod rng;
mod search;

use map::{Map, Tile};
use rng::Rng;
use search::{A_STAR, ALL, DIJKSTRA, Found, Strategy, search};

const MAPS: usize = 200;
const SIZE: usize = 101;

/// Draws the map, the tiles that were looked at and the path.
fn draw(map: &Map, found: &Found) -> Vec<String> {
    let mut picture: Vec<char> = map
        .tiles
        .iter()
        .map(|tile| match tile {
            Tile::Wall => '#',
            Tile::Floor => ' ',
            Tile::Mud => '~',
        })
        .collect();
    for tile in &found.explored {
        picture[*tile] = '.';
    }
    for tile in &found.path {
        picture[*tile] = 'o';
    }
    picture[found.path[0]] = 'S';
    picture[*found.path.last().expect("a path has a start")] = 'G';
    picture
        .chunks(map.width)
        .map(|row| row.iter().collect())
        .collect()
}

fn show_example(title: &str, map: &Map, start: usize, goal: usize) {
    println!("{title}\n");
    print!("{map}");
    for strategy in [DIJKSTRA, A_STAR] {
        let found = search(map, start, goal, strategy).expect("the example has a path");
        println!(
            "\n{} looks at {} tiles and finds a path that costs {}:\n",
            strategy.name,
            found.explored.len(),
            found.cost
        );
        for row in draw(map, &found) {
            println!("{row}");
        }
    }
    println!();
}

/// How one strategy did over many maps.
#[derive(Default)]
struct Summary {
    explored: usize,
    /// How much more than the cheapest path it paid, added over all maps.
    extra: f64,
    worst: f64,
    cheapest: usize,
}

/// A random map with a path between two random places on it.
fn solvable_map(
    make: fn(usize, usize, &mut Rng) -> Map,
    size: usize,
    rng: &mut Rng,
) -> (Map, usize, usize) {
    loop {
        let map = make(size, size, rng);
        let (start, goal) = map.pick_ends(rng);
        if search(&map, start, goal, DIJKSTRA).is_some() {
            return (map, start, goal);
        }
    }
}

fn compare(
    make: fn(usize, usize, &mut Rng) -> Map,
    size: usize,
    maps: usize,
    rng: &mut Rng,
) -> Vec<(Strategy, Summary)> {
    let mut table: Vec<_> = ALL.map(|s| (s, Summary::default())).into_iter().collect();
    for _ in 0..maps {
        let (map, start, goal) = solvable_map(make, size, rng);
        let results = ALL.map(|s| search(&map, start, goal, s).expect("there is a path"));
        let lowest = results.iter().map(|r| r.cost).min().unwrap_or(0);
        for ((_, summary), result) in table.iter_mut().zip(&results) {
            let extra = f64::from(result.cost) / f64::from(lowest) - 1.0;
            summary.explored += result.explored.len();
            summary.extra += extra;
            summary.worst = summary.worst.max(extra);
            summary.cheapest += usize::from(result.cost == lowest);
        }
    }
    table
}

fn main() {
    let mut rng = Rng::new(11);

    let maze = Map::maze(61, 15, &mut rng);
    // From the top left room to the bottom right one.
    let (start, goal) = (maze.width + 1, maze.tiles.len() - maze.width - 2);
    show_example(
        "A maze. ~ is mud, which costs 5 to step on instead of 1.",
        &maze,
        start,
        goal,
    );

    println!("In the pictures, o is the path and . is any other tile looked at.\n");
    println!("{MAPS} maps of each kind, {SIZE} x {SIZE} tiles:");
    for (name, make) in [
        ("mazes", Map::maze as fn(usize, usize, &mut Rng) -> Map),
        ("open fields", Map::field),
    ] {
        println!("\n  {name:<18} tiles looked at   extra cost    worst   cheapest path");
        for (strategy, summary) in compare(make, SIZE, MAPS, &mut rng) {
            println!(
                "  {:<18} {:>15} {:>11.1}% {:>7.1}% {:>8} of {MAPS}",
                strategy.name,
                summary.explored / MAPS,
                summary.extra / MAPS as f64 * 100.0,
                summary.worst * 100.0,
                summary.cheapest
            );
        }
    }
    println!("\nExtra cost is compared with the cheapest path on the same map.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_is_as_good_as_dijkstra_with_less_work() {
        let mut rng = Rng::new(40);
        for make in [Map::maze, Map::field] {
            let table = compare(make, 41, 40, &mut rng);
            let get = |name| &table.iter().find(|(s, _)| s.name == name).unwrap().1;
            let (dijkstra, a_star) = (get(DIJKSTRA.name), get(A_STAR.name));
            assert_eq!(dijkstra.cheapest, 40);
            assert_eq!(a_star.cheapest, 40);
            assert!(a_star.explored < dijkstra.explored);
        }
    }
}

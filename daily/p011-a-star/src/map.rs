//! Maps made of square tiles, and two ways of generating them.

use std::fmt;

use crate::rng::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Floor,
    Mud,
}

impl Tile {
    /// The cost of stepping onto this tile, or `None` if that is impossible.
    pub fn cost(self) -> Option<u32> {
        match self {
            Tile::Wall => None,
            Tile::Floor => Some(1),
            Tile::Mud => Some(5),
        }
    }
}

/// Tiles are numbered row by row, starting from the top left.
#[derive(Clone)]
pub struct Map {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
}

impl Map {
    fn filled(width: usize, height: usize, tile: Tile) -> Self {
        Self {
            width,
            height,
            tiles: vec![tile; width * height],
        }
    }

    /// The tiles above, left, right and below, leaving out any that would be
    /// off the map. Walls are included.
    pub fn neighbours(&self, tile: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y) = (tile % self.width, tile / self.width);
        [
            (y > 0).then(|| tile - self.width),
            (x > 0).then(|| tile - 1),
            (x + 1 < self.width).then(|| tile + 1),
            (y + 1 < self.height).then(|| tile + self.width),
        ]
        .into_iter()
        .flatten()
    }

    /// The number of steps between two tiles if nothing were in the way.
    pub fn distance(&self, a: usize, b: usize) -> u32 {
        let across = (a % self.width).abs_diff(b % self.width);
        let down = (a / self.width).abs_diff(b / self.width);
        (across + down) as u32
    }

    /// A maze with winding corridors one tile wide. Both sides must be odd.
    ///
    /// Rooms sit at odd positions with walls between them. Starting from one
    /// room, keep breaking through to a random unvisited neighbour, and back
    /// up at a dead end. That leaves exactly one route between any two rooms,
    /// so a few more walls are then removed to give a real choice.
    pub fn maze(width: usize, height: usize, rng: &mut Rng) -> Self {
        assert!(width % 2 == 1 && height % 2 == 1, "both sides must be odd");
        let mut map = Self::filled(width, height, Tile::Wall);
        let first = width + 1;
        map.tiles[first] = Tile::Floor;
        let mut trail = vec![first];
        while let Some(&room) = trail.last() {
            let (x, y) = (room % width, room / width);
            let mut ways = Vec::new();
            // Each way is the wall to remove and the room behind it.
            if x > 1 {
                ways.push((room - 1, room - 2));
            }
            if x + 2 < width {
                ways.push((room + 1, room + 2));
            }
            if y > 1 {
                ways.push((room - width, room - 2 * width));
            }
            if y + 2 < height {
                ways.push((room + width, room + 2 * width));
            }
            ways.retain(|(_, next)| map.tiles[*next] == Tile::Wall);
            if ways.is_empty() {
                trail.pop();
                continue;
            }
            let (wall, next) = ways[rng.below(ways.len())];
            map.tiles[wall] = Tile::Floor;
            map.tiles[next] = Tile::Floor;
            trail.push(next);
        }
        for y in 1..height - 1 {
            for x in 1..width - 1 {
                // A wall between two rooms has one odd and one even position.
                if (x + y) % 2 == 1 && rng.uniform() < 0.1 {
                    map.tiles[y * width + x] = Tile::Floor;
                }
            }
        }
        map.add_mud(0.15, rng);
        map
    }

    /// An open field with scattered rocks and mud.
    pub fn field(width: usize, height: usize, rng: &mut Rng) -> Self {
        let mut map = Self::filled(width, height, Tile::Floor);
        for tile in &mut map.tiles {
            if rng.uniform() < 0.2 {
                *tile = Tile::Wall;
            }
        }
        map.add_mud(0.2, rng);
        map
    }

    /// Turns a share of the floor into mud.
    fn add_mud(&mut self, share: f64, rng: &mut Rng) {
        for tile in &mut self.tiles {
            if *tile == Tile::Floor && rng.uniform() < share {
                *tile = Tile::Mud;
            }
        }
    }

    /// Two random places to travel between, at least half a map apart.
    pub fn pick_ends(&self, rng: &mut Rng) -> (usize, usize) {
        loop {
            let (start, goal) = (rng.below(self.tiles.len()), rng.below(self.tiles.len()));
            let open = [start, goal].iter().all(|t| self.tiles[*t] != Tile::Wall);
            if open && self.distance(start, goal) as usize >= (self.width + self.height) / 2 {
                return (start, goal);
            }
        }
    }

    /// Reads a map drawn as rows of `#`, `~` and `.`, separated by spaces.
    #[cfg(test)]
    pub fn parse(text: &str) -> Self {
        let rows: Vec<&str> = text.split_whitespace().collect();
        assert!(rows.iter().all(|row| row.len() == rows[0].len()));
        let tiles = rows
            .concat()
            .chars()
            .map(|c| match c {
                '#' => Tile::Wall,
                '~' => Tile::Mud,
                '.' => Tile::Floor,
                _ => panic!("unknown tile {c}"),
            })
            .collect();
        Self {
            width: rows[0].len(),
            height: rows.len(),
            tiles,
        }
    }
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.tiles.chunks(self.width) {
            let line: String = row
                .iter()
                .map(|tile| match tile {
                    Tile::Wall => '#',
                    Tile::Floor => ' ',
                    Tile::Mud => '~',
                })
                .collect();
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_stop_at_the_edges() {
        let map = Map::parse("... ... ...");
        assert_eq!(map.neighbours(4).collect::<Vec<_>>(), [1, 3, 5, 7]);
        assert_eq!(map.neighbours(0).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(map.neighbours(8).collect::<Vec<_>>(), [5, 7]);
    }

    #[test]
    fn every_room_of_a_maze_can_be_reached() {
        let map = Map::maze(31, 21, &mut Rng::new(1));
        let mut seen = vec![false; map.tiles.len()];
        let mut waiting = vec![map.width + 1];
        while let Some(tile) = waiting.pop() {
            if !seen[tile] && map.tiles[tile] != Tile::Wall {
                seen[tile] = true;
                waiting.extend(map.neighbours(tile));
            }
        }
        for (tile, reached) in seen.iter().enumerate() {
            let (x, y) = (tile % map.width, tile / map.width);
            if x % 2 == 1 && y % 2 == 1 {
                assert!(reached);
            }
            if x == 0 || y == 0 || x == map.width - 1 || y == map.height - 1 {
                assert_eq!(map.tiles[tile], Tile::Wall);
            }
        }
    }
}

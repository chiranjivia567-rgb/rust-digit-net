//! k-means: find groups in points that carry no labels. Put down `k` centres,
//! give every point to its nearest centre, move each centre to the middle of
//! its points, and repeat until nothing changes.

mod kmeans;
mod rng;

use kmeans::{Clustering, Point, Start};
use rng::Rng;

/// The middles of the hidden groups. The algorithm never sees these.
const GROUPS: [Point; 5] = [[2.0, 2.0], [9.0, 1.5], [5.5, 5.0], [1.5, 8.0], [9.0, 8.0]];
const SPREAD: f64 = 0.8;

/// Makes points around each group's middle, along with the group each one
/// really came from. The answers are only used to mark the result.
fn make_points(per_group: usize, rng: &mut Rng) -> (Vec<Point>, Vec<usize>) {
    let mut points = Vec::new();
    let mut groups = Vec::new();
    for (group, middle) in GROUPS.iter().enumerate() {
        for _ in 0..per_group {
            points.push(middle.map(|m| m + rng.normal() * SPREAD));
            groups.push(group);
        }
    }
    (points, groups)
}

/// The share of points that belong to the most common hidden group of their
/// cluster.
fn purity(clustering: &Clustering, groups: &[usize]) -> f64 {
    let mut counts = vec![[0; GROUPS.len()]; clustering.centres.len()];
    for (&cluster, &group) in clustering.assigned.iter().zip(groups) {
        counts[cluster][group] += 1;
    }
    let matching: usize = counts.iter().flat_map(|c| c.iter().max()).sum();
    matching as f64 / groups.len() as f64
}

/// Draws the clusters as letters, with `#` marking each centre.
fn draw(points: &[Point], clustering: &Clustering) {
    const WIDTH: usize = 60;
    const HEIGHT: usize = 22;
    let mut grid = vec![[' '; WIDTH]; HEIGHT];
    let cell = |p: Point| {
        // The picture covers -1 to 12 across and -1 to 11 upwards.
        let x = ((p[0] + 1.0) / 13.0 * WIDTH as f64) as usize;
        let y = ((p[1] + 1.0) / 12.0 * HEIGHT as f64) as usize;
        (x.min(WIDTH - 1), HEIGHT - 1 - y.min(HEIGHT - 1))
    };
    for (&point, &cluster) in points.iter().zip(&clustering.assigned) {
        let (x, y) = cell(point);
        grid[y][x] = char::from(b'a' + cluster as u8);
    }
    for &centre in &clustering.centres {
        let (x, y) = cell(centre);
        grid[y][x] = '#';
    }
    for row in grid {
        println!("  {}", row.iter().collect::<String>().trim_end());
    }
}

fn main() {
    let mut rng = Rng::new(4);
    let (points, groups) = make_points(60, &mut rng);
    println!("{} points with no labels\n", points.len());

    // The spread always shrinks as k grows, so it can't choose k by itself.
    // The silhouette score peaks when clusters are tight and well separated.
    println!("How many groups are there?");
    println!("   k   spread   silhouette");
    let mut best: Option<(f64, Clustering)> = None;
    for k in 2..=8 {
        let clustering = kmeans::best_of(&points, k, 20, &mut rng);
        let score = kmeans::silhouette(&points, &clustering);
        println!("  {k:>2}  {:>7.1}   {score:.3}", clustering.spread);
        if best.as_ref().is_none_or(|(top, _)| score > *top) {
            best = Some((score, clustering));
        }
    }
    let (_, clustering) = best.expect("at least one k was tried");
    println!(
        "\nBest silhouette: k = {} (the data was made with {} groups)",
        clustering.centres.len(),
        GROUPS.len()
    );
    println!(
        "Points that match their hidden group: {:.1}%\n",
        purity(&clustering, &groups) * 100.0
    );
    draw(&points, &clustering);

    // k-means only ever improves the clusters it starts with, so a bad start
    // can leave it stuck.
    println!("\nDoes the starting position matter? 1000 single runs each:");
    for (name, start) in [("random", Start::Random), ("k-means++", Start::PlusPlus)] {
        let good = (0..1000)
            .filter(|_| {
                let run = kmeans::cluster(&points, GROUPS.len(), start, &mut rng);
                run.spread < clustering.spread * 1.01
            })
            .count();
        println!(
            "  {name:<9} start: {:.1}% found the best clusters",
            good as f64 / 10.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_the_hidden_groups() {
        let mut rng = Rng::new(10);
        let (points, groups) = make_points(50, &mut rng);
        let clustering = kmeans::best_of(&points, GROUPS.len(), 20, &mut rng);
        assert!(purity(&clustering, &groups) > 0.95);
        for middle in GROUPS {
            let nearest = clustering
                .centres
                .iter()
                .map(|&c| kmeans::distance_squared(c, middle).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(nearest < 0.5, "no centre near {middle:?}");
        }
    }

    #[test]
    fn silhouette_picks_the_real_number_of_groups() {
        let mut rng = Rng::new(11);
        let (points, _) = make_points(50, &mut rng);
        let mut score = |k| {
            let clustering = kmeans::best_of(&points, k, 20, &mut rng);
            kmeans::silhouette(&points, &clustering)
        };
        let scores: Vec<f64> = (2..=8).map(&mut score).collect();
        let best = (0..scores.len()).max_by(|&a, &b| scores[a].total_cmp(&scores[b]));
        assert_eq!(best.map(|i| i + 2), Some(GROUPS.len()));
    }
}

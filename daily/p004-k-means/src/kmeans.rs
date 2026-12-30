//! The clustering itself, two ways to start it, and a score for the result.

use crate::rng::Rng;

pub type Point = [f64; 2];

pub struct Clustering {
    pub centres: Vec<Point>,
    /// The cluster number of each point.
    pub assigned: Vec<usize>,
    /// Total squared distance from the points to their centres.
    pub spread: f64,
}

/// How to choose the starting centres.
#[derive(Clone, Copy)]
pub enum Start {
    /// Any `k` different points.
    Random,
    /// k-means++: prefer points that are far from the centres chosen so far.
    PlusPlus,
}

pub fn distance_squared(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// Returns the number of the nearest centre and the squared distance to it.
fn nearest(point: Point, centres: &[Point]) -> (usize, f64) {
    let mut best = (0, f64::INFINITY);
    for (i, &centre) in centres.iter().enumerate() {
        let distance = distance_squared(point, centre);
        if distance < best.1 {
            best = (i, distance);
        }
    }
    best
}

fn random_start(points: &[Point], k: usize, rng: &mut Rng) -> Vec<Point> {
    // The first k steps of a shuffle give k different points.
    let mut order: Vec<usize> = (0..points.len()).collect();
    for i in 0..k {
        let other = i + rng.below(points.len() - i);
        order.swap(i, other);
    }
    order[..k].iter().map(|&i| points[i]).collect()
}

fn plus_plus_start(points: &[Point], k: usize, rng: &mut Rng) -> Vec<Point> {
    let mut centres = vec![points[rng.below(points.len())]];
    while centres.len() < k {
        // A point's chance of being chosen grows with its squared distance
        // from the nearest centre, so new centres tend to land in new groups.
        let weights: Vec<f64> = points.iter().map(|&p| nearest(p, &centres).1).collect();
        let mut target = rng.uniform() * weights.iter().sum::<f64>();
        let chosen = weights
            .iter()
            .position(|weight| {
                target -= weight;
                target < 0.0
            })
            .unwrap_or(points.len() - 1);
        centres.push(points[chosen]);
    }
    centres
}

/// Moves each centre to the average of its points. A centre that has lost all
/// its points stays where it is.
fn move_centres(points: &[Point], assigned: &[usize], centres: &mut [Point]) {
    let mut sums = vec![([0.0; 2], 0_usize); centres.len()];
    for (point, &cluster) in points.iter().zip(assigned) {
        let (sum, count) = &mut sums[cluster];
        sum[0] += point[0];
        sum[1] += point[1];
        *count += 1;
    }
    for (centre, (sum, count)) in centres.iter_mut().zip(sums) {
        if count > 0 {
            *centre = sum.map(|s| s / count as f64);
        }
    }
}

/// Runs k-means once, until no point changes cluster.
pub fn cluster(points: &[Point], k: usize, start: Start, rng: &mut Rng) -> Clustering {
    assert!(k > 0 && k <= points.len(), "k must be from 1 to the points");
    let centres = match start {
        Start::Random => random_start(points, k, rng),
        Start::PlusPlus => plus_plus_start(points, k, rng),
    };
    refine(points, centres, |_| {})
}

/// The main loop. `watch` is told the spread after every step.
fn refine(points: &[Point], mut centres: Vec<Point>, mut watch: impl FnMut(f64)) -> Clustering {
    let mut assigned = Vec::new();
    loop {
        let found: Vec<(usize, f64)> = points.iter().map(|&p| nearest(p, &centres)).collect();
        let spread = found.iter().map(|(_, distance)| distance).sum();
        watch(spread);
        let updated: Vec<usize> = found.into_iter().map(|(cluster, _)| cluster).collect();
        if updated == assigned {
            return Clustering {
                centres,
                assigned,
                spread,
            };
        }
        assigned = updated;
        move_centres(points, &assigned, &mut centres);
    }
}

/// Runs k-means several times and keeps the tightest result.
pub fn best_of(points: &[Point], k: usize, runs: usize, rng: &mut Rng) -> Clustering {
    (0..runs)
        .map(|_| cluster(points, k, Start::PlusPlus, rng))
        .min_by(|a, b| a.spread.total_cmp(&b.spread))
        .expect("at least one run")
}

/// The average silhouette, from -1 to 1. For each point it compares `own`, the
/// average distance to the rest of its cluster, with `other`, the average
/// distance to the closest different cluster.
pub fn silhouette(points: &[Point], clustering: &Clustering) -> f64 {
    let k = clustering.centres.len();
    let mut total = 0.0;
    for (i, &point) in points.iter().enumerate() {
        let mut sums = vec![(0.0, 0_usize); k];
        for (j, &neighbour) in points.iter().enumerate() {
            if i != j {
                let (sum, count) = &mut sums[clustering.assigned[j]];
                *sum += distance_squared(point, neighbour).sqrt();
                *count += 1;
            }
        }
        let home = clustering.assigned[i];
        let (sum, count) = sums[home];
        if count == 0 {
            continue; // By convention, a point on its own scores 0.
        }
        let own = sum / count as f64;
        let other = sums
            .iter()
            .enumerate()
            .filter(|&(cluster, &(_, count))| cluster != home && count > 0)
            .map(|(_, &(sum, count))| sum / count as f64)
            .fold(f64::INFINITY, f64::min);
        if other.is_finite() {
            total += (other - own) / own.max(other).max(f64::MIN_POSITIVE);
        }
    }
    total / points.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRS: [Point; 4] = [[0.0, 0.0], [0.0, 2.0], [10.0, 0.0], [10.0, 2.0]];

    fn scattered(count: usize, rng: &mut Rng) -> Vec<Point> {
        (0..count)
            .map(|_| [rng.uniform() * 10.0, rng.uniform() * 10.0])
            .collect()
    }

    #[test]
    fn finds_the_known_answer_for_two_pairs() {
        let result = best_of(&PAIRS, 2, 10, &mut Rng::new(1));
        let mut centres = result.centres.clone();
        centres.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(centres, [[0.0, 1.0], [10.0, 1.0]]);
        assert_eq!(result.spread, 4.0);
    }

    #[test]
    fn silhouette_matches_a_hand_calculation() {
        let result = best_of(&PAIRS, 2, 10, &mut Rng::new(1));
        // Every point is 2 from its partner, and 10 and sqrt(104) from the
        // points of the other pair.
        let other = (10.0 + 104_f64.sqrt()) / 2.0;
        let expected = (other - 2.0) / other;
        assert!((silhouette(&PAIRS, &result) - expected).abs() < 1e-12);
    }

    #[test]
    fn spread_never_grows_between_steps() {
        let mut rng = Rng::new(2);
        let points = scattered(200, &mut rng);
        let start = random_start(&points, 6, &mut rng);
        let mut history = Vec::new();
        refine(&points, start, |spread| history.push(spread));
        assert!(history.len() > 2);
        assert!(history.windows(2).all(|w| w[1] <= w[0] + 1e-9));
    }

    #[test]
    fn finished_centres_are_the_average_of_their_points() {
        let mut rng = Rng::new(3);
        let points = scattered(100, &mut rng);
        let result = cluster(&points, 4, Start::PlusPlus, &mut rng);
        let mut moved = result.centres.clone();
        move_centres(&points, &result.assigned, &mut moved);
        assert_eq!(moved, result.centres);
    }

    #[test]
    fn one_cluster_per_point_leaves_no_spread() {
        for start in [Start::Random, Start::PlusPlus] {
            let result = cluster(&PAIRS, 4, start, &mut Rng::new(5));
            assert_eq!(result.spread, 0.0);
        }
    }
}

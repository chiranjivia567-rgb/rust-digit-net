//! Principal component analysis. It finds the directions in which the data
//! spreads out most, each at right angles to the ones before it.

use crate::rng::Rng;

pub type Matrix<const D: usize> = [[f64; D]; D];

/// Stop once no entry of the direction moves by more than this in one step.
const TOLERANCE: f64 = 1e-10;
const MOST_STEPS: usize = 20_000;

pub struct Component<const D: usize> {
    /// A direction of length 1.
    pub direction: [f64; D],
    /// How much the data varies along that direction.
    pub variance: f64,
    /// How many steps power iteration took to find it.
    pub steps: usize,
}

pub struct Pca<const D: usize> {
    pub mean: [f64; D],
    /// Largest variance first.
    pub components: Vec<Component<D>>,
}

pub fn dot<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn multiply<const D: usize>(matrix: &Matrix<D>, vector: &[f64; D]) -> [f64; D] {
    std::array::from_fn(|row| dot(&matrix[row], vector))
}

/// Takes away the part of `vector` that lies along each of the directions,
/// which must be at right angles to one another.
pub fn remove_directions<'a, const D: usize>(
    vector: &mut [f64; D],
    directions: impl Iterator<Item = &'a [f64; D]>,
) {
    for direction in directions {
        let amount = dot(vector, direction);
        for (v, d) in vector.iter_mut().zip(direction) {
            *v -= amount * d;
        }
    }
}

/// Scales a vector to length 1 and returns the length it had. A vector of
/// zeros has no direction, so it is left alone.
pub fn normalise<const D: usize>(vector: &mut [f64; D]) -> f64 {
    let length = dot(vector, vector).sqrt();
    if length > 0.0 {
        vector.iter_mut().for_each(|v| *v /= length);
    }
    length
}

pub fn mean<const D: usize>(rows: &[[f64; D]]) -> [f64; D] {
    std::array::from_fn(|i| rows.iter().map(|row| row[i]).sum::<f64>() / rows.len() as f64)
}

/// How each pair of features varies together. The diagonal holds the plain
/// variance of each feature.
pub fn covariance<const D: usize>(rows: &[[f64; D]], mean: &[f64; D]) -> Matrix<D> {
    let mut matrix = [[0.0; D]; D];
    for row in rows {
        let centred: [f64; D] = std::array::from_fn(|i| row[i] - mean[i]);
        for (line, x) in matrix.iter_mut().zip(&centred) {
            for (cell, y) in line.iter_mut().zip(&centred) {
                *cell += x * y;
            }
        }
    }
    matrix.map(|line| line.map(|cell| cell / (rows.len() - 1) as f64))
}

/// Finds the strongest direction of `matrix` at right angles to those already
/// `found`. Multiplying by the covariance matrix stretches a vector most along
/// the direction of greatest variance, so doing it again and again turns
/// almost any starting vector to point that way.
fn power_iteration<const D: usize>(
    matrix: &Matrix<D>,
    found: &[Component<D>],
    rng: &mut Rng,
) -> Component<D> {
    // Without this, the vector would turn back towards the first component.
    let keep_apart = |vector: &mut [f64; D]| {
        remove_directions(vector, found.iter().map(|c| &c.direction));
    };
    let mut direction: [f64; D] = std::array::from_fn(|_| rng.normal());
    keep_apart(&mut direction);
    normalise(&mut direction);

    let mut steps = 0;
    while steps < MOST_STEPS {
        steps += 1;
        let mut next = multiply(matrix, &direction);
        keep_apart(&mut next);
        if normalise(&mut next) < 1e-12 {
            break; // Nothing varies in any direction that is left.
        }
        let moved = next
            .iter()
            .zip(&direction)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        direction = next;
        if moved < TOLERANCE {
            break;
        }
    }

    // A direction and its opposite are equally good answers. Choose the one
    // whose largest entry is positive, so that the result is easier to read.
    let largest = direction
        .iter()
        .copied()
        .max_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap_or(0.0);
    if largest < 0.0 {
        direction.iter_mut().for_each(|d| *d = -*d);
    }
    Component {
        variance: dot(&direction, &multiply(matrix, &direction)),
        direction,
        steps,
    }
}

impl<const D: usize> Pca<D> {
    /// Finds all `D` components. Needs at least two rows.
    pub fn fit(rows: &[[f64; D]], rng: &mut Rng) -> Self {
        assert!(rows.len() > 1, "one row does not vary");
        let mean = mean(rows);
        let matrix = covariance(rows, &mean);
        let mut components = Vec::with_capacity(D);
        for _ in 0..D {
            let next = power_iteration(&matrix, &components, rng);
            components.push(next);
        }
        Self { mean, components }
    }

    /// Squeezes a row into one number for each of the first `keep` components.
    pub fn compress(&self, row: &[f64; D], keep: usize) -> Vec<f64> {
        let centred = std::array::from_fn(|i| row[i] - self.mean[i]);
        self.components[..keep]
            .iter()
            .map(|c| dot(&centred, &c.direction))
            .collect()
    }

    /// Rebuilds a whole row from its compressed form.
    pub fn rebuild(&self, code: &[f64]) -> [f64; D] {
        let mut row = self.mean;
        for (amount, component) in code.iter().zip(&self.components) {
            for (value, d) in row.iter_mut().zip(&component.direction) {
                *value += amount * d;
            }
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random_rows(count: usize, rng: &mut Rng) -> Vec<[f64; 5]> {
        // Mix the columns so that they are related to one another.
        (0..count)
            .map(|_| {
                let [a, b, c, d, e]: [f64; 5] = std::array::from_fn(|_| rng.normal());
                [3.0 * a, 2.0 * a + b, b - c, c + 0.5 * d, a + d + 0.3 * e]
            })
            .collect()
    }

    #[test]
    fn solves_a_case_worked_out_by_hand() {
        // [[2, 1], [1, 2]] stretches (1, 1) by 3 and (1, -1) by 1.
        let matrix = [[2.0, 1.0], [1.0, 2.0]];
        let mut rng = Rng::new(1);
        let first = power_iteration(&matrix, &[], &mut rng);
        assert!((first.variance - 3.0).abs() < 1e-9);
        assert!((first.direction[0] - first.direction[1]).abs() < 1e-9);
        let second = power_iteration(&matrix, &[first], &mut rng);
        assert!((second.variance - 1.0).abs() < 1e-9);
        assert!((second.direction[0] + second.direction[1]).abs() < 1e-9);
    }

    #[test]
    fn covariance_matches_a_case_worked_out_by_hand() {
        let rows = [[1.0, 2.0], [2.0, 4.0], [3.0, 6.0]];
        let matrix = covariance(&rows, &mean(&rows));
        assert_eq!(matrix, [[1.0, 2.0], [2.0, 4.0]]);
    }

    #[test]
    fn every_component_satisfies_the_definition() {
        let mut rng = Rng::new(2);
        let rows = random_rows(300, &mut rng);
        let pca = Pca::fit(&rows, &mut rng);
        let matrix = covariance(&rows, &pca.mean);
        for (i, a) in pca.components.iter().enumerate() {
            // The matrix stretches the direction without turning it.
            for (x, d) in multiply(&matrix, &a.direction).iter().zip(&a.direction) {
                assert!((x - a.variance * d).abs() < 1e-6);
            }
            for (j, b) in pca.components.iter().enumerate() {
                let expected = f64::from(u8::from(i == j));
                assert!((dot(&a.direction, &b.direction) - expected).abs() < 1e-9);
            }
        }
        // The components share out the variance without losing any.
        let total: f64 = (0..5).map(|i| matrix[i][i]).sum();
        let shared: f64 = pca.components.iter().map(|c| c.variance).sum();
        assert!((total - shared).abs() < 1e-8);
        assert!(
            pca.components
                .windows(2)
                .all(|pair| pair[0].variance >= pair[1].variance)
        );
    }

    #[test]
    fn keeping_everything_rebuilds_the_row_exactly() {
        let mut rng = Rng::new(3);
        let rows = random_rows(100, &mut rng);
        let pca = Pca::fit(&rows, &mut rng);
        for row in &rows {
            let rebuilt = pca.rebuild(&pca.compress(row, 5));
            assert!(row.iter().zip(rebuilt).all(|(a, b)| (a - b).abs() < 1e-9));
        }
    }

    #[test]
    fn points_on_a_line_need_one_component() {
        let rows: Vec<[f64; 3]> = (0..20)
            .map(|i| [f64::from(i), 2.0 * f64::from(i) + 1.0, 5.0])
            .collect();
        let pca = Pca::fit(&rows, &mut Rng::new(4));
        assert!(pca.components[1].variance.abs() < 1e-9);
        let rebuilt = pca.rebuild(&pca.compress(&[40.0, 81.0, 5.0], 1));
        assert!((rebuilt[0] - 40.0).abs() < 1e-9 && (rebuilt[1] - 81.0).abs() < 1e-9);
    }
}

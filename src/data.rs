//! Generates images of digits: a 5x7 glyph is placed at a random position on
//! a 7x9 canvas, then some pixels are flipped at random.

use crate::rng::Rng;

const GLYPH_WIDTH: usize = 5;
const GLYPH_HEIGHT: usize = 7;
pub const WIDTH: usize = 7;
pub const HEIGHT: usize = 9;
pub const PIXELS: usize = WIDTH * HEIGHT;
pub const CLASSES: usize = 10;

const GLYPHS: [[&str; GLYPH_HEIGHT]; CLASSES] = [
    [
        ".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.",
    ],
    [
        "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
    ],
    [
        ".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####",
    ],
    [
        "#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###.",
    ],
    [
        "...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.",
    ],
    [
        "#####", "#....", "####.", "....#", "....#", "#...#", ".###.",
    ],
    [
        "..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###.",
    ],
    [
        "#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...",
    ],
    [
        ".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.",
    ],
    [
        ".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##..",
    ],
];

/// One labelled image. Pixels are `1.0` (ink) or `0.0` (blank).
pub struct Sample {
    pub pixels: Vec<f64>,
    pub label: usize,
}

impl Sample {
    /// Draws `digit` at a random position, flipping each pixel with
    /// probability `noise`.
    pub fn random(digit: usize, noise: f64, rng: &mut Rng) -> Self {
        let left = rng.below(WIDTH - GLYPH_WIDTH + 1);
        let top = rng.below(HEIGHT - GLYPH_HEIGHT + 1);

        let mut pixels = vec![0.0; PIXELS];
        for (y, row) in GLYPHS[digit].iter().enumerate() {
            for (x, cell) in row.bytes().enumerate() {
                if cell == b'#' {
                    pixels[(top + y) * WIDTH + left + x] = 1.0;
                }
            }
        }
        for pixel in &mut pixels {
            if rng.unit() < noise {
                *pixel = 1.0 - *pixel;
            }
        }

        Self {
            pixels,
            label: digit,
        }
    }

    /// Renders the image as text, one line per row.
    pub fn render(&self) -> String {
        self.pixels
            .chunks(WIDTH)
            .map(|row| {
                row.iter()
                    .map(|&p| if p > 0.5 { "██" } else { "··" })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Builds a dataset with the same number of samples for every digit.
pub fn dataset(per_digit: usize, noise: f64, rng: &mut Rng) -> Vec<Sample> {
    (0..CLASSES)
        .flat_map(|digit| std::iter::repeat_n(digit, per_digit))
        .map(|digit| Sample::random(digit, noise, rng))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_have_the_right_shape() {
        for row in GLYPHS.iter().flatten() {
            assert_eq!(row.len(), GLYPH_WIDTH);
        }
    }

    #[test]
    fn dataset_is_balanced() {
        let data = dataset(4, 0.1, &mut Rng::new(1));
        for digit in 0..CLASSES {
            assert_eq!(data.iter().filter(|s| s.label == digit).count(), 4);
        }
    }

    #[test]
    fn no_noise_keeps_all_the_ink() {
        let ink = GLYPHS[8]
            .iter()
            .flat_map(|r| r.bytes())
            .filter(|&c| c == b'#')
            .count();
        let sample = Sample::random(8, 0.0, &mut Rng::new(5));
        assert_eq!(sample.pixels.iter().sum::<f64>(), ink as f64);
    }
}

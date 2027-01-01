//! Principal component analysis: squeezing many related numbers into a few.
//! Eight exam marks turn out to be mostly two numbers in disguise.

mod data;
mod pca;
mod rng;

use data::{LUCK, NAMES, NUMBERS, SUBJECTS, Student, WORDS, make_students};
use pca::{Pca, dot, normalise, remove_directions};
use rng::Rng;

/// How many numbers to keep for each student.
const KEEP: usize = 2;

type Marks = [f64; SUBJECTS];

/// The typical size of the mistakes, in marks, when `rebuild` has to give back
/// a student's marks.
fn error(students: &[Student], rebuild: impl Fn(&Marks) -> Marks) -> f64 {
    let total: f64 = students
        .iter()
        .flat_map(|s| s.marks.into_iter().zip(rebuild(&s.marks)))
        .map(|(mark, guess)| (mark - guess).powi(2))
        .sum();
    (total / (students.len() * SUBJECTS) as f64).sqrt()
}

/// The simplest way to keep two numbers: remember two of the marks, and guess
/// the average for the rest. Tries every pair and returns the best.
fn best_pair(students: &[Student], mean: &Marks) -> (usize, usize) {
    (0..SUBJECTS)
        .flat_map(|a| (a + 1..SUBJECTS).map(move |b| (a, b)))
        .min_by(|x, y| {
            let score = |pair| error(students, |m| keep_pair(m, mean, pair));
            score(*x).total_cmp(&score(*y))
        })
        .expect("there are at least two subjects")
}

fn keep_pair(marks: &Marks, mean: &Marks, (a, b): (usize, usize)) -> Marks {
    std::array::from_fn(|s| if s == a || s == b { marks[s] } else { mean[s] })
}

/// Two directions at right angles that cover the same plane as the true
/// abilities. No other two directions can be expected to do better than this.
fn true_plane() -> [Marks; 2] {
    let mut first = NUMBERS;
    normalise(&mut first);
    let mut second = WORDS;
    remove_directions(&mut second, std::iter::once(&first));
    normalise(&mut second);
    [first, second]
}

fn project(marks: &Marks, mean: &Marks, plane: &[Marks; 2]) -> Marks {
    let centred = std::array::from_fn(|s| marks[s] - mean[s]);
    let amounts = plane.each_ref().map(|d| dot(&centred, d));
    std::array::from_fn(|s| mean[s] + amounts[0] * plane[0][s] + amounts[1] * plane[1][s])
}

/// How closely two lists rise and fall together, from -1 to 1.
fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let centre = |list: &[f64]| -> Vec<f64> {
        let mean = list.iter().sum::<f64>() / list.len() as f64;
        list.iter().map(|x| x - mean).collect()
    };
    let product = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let (a, b) = (centre(a), centre(b));
    product(&a, &b) / (product(&a, &a) * product(&b, &b)).sqrt()
}

/// Draws students on the plane that PCA found. The letters come from the hidden
/// abilities, which PCA never saw.
fn print_map(students: &[Student], pca: &Pca<SUBJECTS>) {
    const WIDTH: usize = 61;
    const HEIGHT: usize = 17;
    let mut map = [[' '; WIDTH]; HEIGHT];
    map[HEIGHT / 2] = ['-'; WIDTH];
    for row in &mut map {
        row[WIDTH / 2] = '|';
    }
    // The edges are two and a half times the spread along each direction.
    let place = |value: f64, component: usize, size: usize| {
        let edge = 2.5 * pca.components[component].variance.sqrt();
        let share = (value / edge).clamp(-1.0, 1.0) * 0.5 + 0.5;
        (share * (size - 1) as f64).round() as usize
    };
    for student in students {
        let code = pca.compress(&student.marks, KEEP);
        let letter = match (student.numbers > 0.0, student.words > 0.0) {
            (true, true) => 'B',
            (true, false) => 'N',
            (false, true) => 'W',
            (false, false) => '.',
        };
        map[HEIGHT - 1 - place(code[1], 1, HEIGHT)][place(code[0], 0, WIDTH)] = letter;
    }
    for row in map {
        println!("  {}", row.iter().collect::<String>().trim_end());
    }
}

fn main() {
    let mut rng = Rng::new(10);
    let train = make_students(500, &mut rng);
    let test = make_students(2000, &mut rng);
    println!(
        "{} students to learn from, {} to test on, {SUBJECTS} marks each\n",
        train.len(),
        test.len()
    );

    let rows: Vec<Marks> = train.iter().map(|s| s.marks).collect();
    let pca = Pca::fit(&rows, &mut rng);

    println!("  component   steps   variance   share so far   error on new students");
    let total: f64 = pca.components.iter().map(|c| c.variance).sum();
    let mut so_far = 0.0;
    for (i, component) in pca.components.iter().enumerate() {
        so_far += component.variance;
        println!(
            "  {:>9}   {:>5}   {:>8.1}   {:>11.1}%   {:>15.2} marks",
            i + 1,
            component.steps,
            component.variance,
            so_far / total * 100.0,
            error(&test, |m| pca.rebuild(&pca.compress(m, i + 1)))
        );
    }

    println!("\nWhat the first two components are made of:\n");
    println!("  {:<10} {:>7} {:>7}", "", "first", "second");
    for (s, name) in NAMES.iter().enumerate() {
        println!(
            "  {name:<10} {:>7.2} {:>7.2}",
            pca.components[0].direction[s], pca.components[1].direction[s]
        );
    }

    let codes: Vec<Vec<f64>> = test.iter().map(|s| pca.compress(&s.marks, KEEP)).collect();
    let column = |i: usize| codes.iter().map(|c| c[i]).collect::<Vec<_>>();
    let numbers: Vec<f64> = test.iter().map(|s| s.numbers).collect();
    let words: Vec<f64> = test.iter().map(|s| s.words).collect();
    println!("\nHow well they match the hidden abilities of new students (1 is perfect):\n");
    println!("  {:<10} {:>7} {:>7}", "", "numbers", "words");
    for (i, name) in ["first", "second"].iter().enumerate() {
        println!(
            "  {name:<10} {:>7.2} {:>7.2}",
            correlation(&column(i), &numbers),
            correlation(&column(i), &words)
        );
    }

    println!("\nNew students on those two components. Each is marked by what they are");
    println!("better than average at: N numbers, W words, B both, . neither\n");
    print_map(&test[..150], &pca);

    let pair = best_pair(&train, &pca.mean);
    let plane = true_plane();
    println!("\nRebuilding all {SUBJECTS} marks of new students from {KEEP} numbers:");
    for (name, score) in [
        ("average marks only".to_string(), error(&test, |_| pca.mean)),
        (
            format!("keep {} and {}", NAMES[pair.0], NAMES[pair.1]),
            error(&test, |m| keep_pair(m, &pca.mean, pair)),
        ),
        (
            "PCA".to_string(),
            error(&test, |m| pca.rebuild(&pca.compress(m, KEEP))),
        ),
        (
            "knowing the abilities' plane".to_string(),
            error(&test, |m| project(m, &pca.mean, &plane)),
        ),
    ] {
        println!("  {name:<30} wrong by {score:>5.2} marks");
    }
    println!("  (the luck in each mark has a spread of {LUCK})");

    let student = &test[0];
    let code = pca.compress(&student.marks, KEEP);
    println!(
        "\nOne new student, stored as {:.1} and {:.1}:",
        code[0], code[1]
    );
    for ((name, mark), guess) in NAMES.iter().zip(student.marks).zip(pca.rebuild(&code)) {
        println!("  {name:<10} {mark:>5.1}   rebuilt as {guess:>5.1}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fitted(seed: u64) -> (Vec<Student>, Vec<Student>, Pca<SUBJECTS>) {
        let mut rng = Rng::new(seed);
        let train = make_students(500, &mut rng);
        let test = make_students(2000, &mut rng);
        let rows: Vec<Marks> = train.iter().map(|s| s.marks).collect();
        let pca = Pca::fit(&rows, &mut rng);
        (train, test, pca)
    }

    #[test]
    fn two_components_rebuild_new_marks_almost_as_well_as_possible() {
        let (train, test, pca) = fitted(20);
        let ours = error(&test, |m| pca.rebuild(&pca.compress(m, KEEP)));
        let plane = true_plane();
        let limit = error(&test, |m| project(m, &pca.mean, &plane));
        let pair = best_pair(&train, &pca.mean);
        assert!(ours < limit * 1.03);
        assert!(ours < 0.7 * error(&test, |m| keep_pair(m, &pca.mean, pair)));
        // Projecting onto two of eight dimensions keeps a quarter of the luck,
        // so the error left over is known in advance.
        assert!((limit - LUCK * 0.75_f64.sqrt()).abs() < 0.15);
    }

    #[test]
    fn components_find_the_hidden_abilities() {
        let (_, test, pca) = fitted(21);
        let column = |i: usize| -> Vec<f64> {
            test.iter()
                .map(|s| pca.compress(&s.marks, KEEP)[i])
                .collect()
        };
        let numbers: Vec<f64> = test.iter().map(|s| s.numbers).collect();
        let words: Vec<f64> = test.iter().map(|s| s.words).collect();
        assert!(correlation(&column(0), &numbers) > 0.85);
        assert!(correlation(&column(1), &words) > 0.85);
        // Drawing depends on neither ability.
        assert!(
            pca.components[..KEEP]
                .iter()
                .all(|c| c.direction[7].abs() < 0.1)
        );
    }

    #[test]
    fn correlation_handles_simple_cases() {
        let list = [1.0, 2.0, 4.0];
        assert!((correlation(&list, &[3.0, 5.0, 9.0]) - 1.0).abs() < 1e-12);
        assert!((correlation(&list, &[-1.0, -2.0, -4.0]) + 1.0).abs() < 1e-12);
    }
}

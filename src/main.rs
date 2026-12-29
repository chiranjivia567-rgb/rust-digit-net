mod data;
mod network;
mod rng;

use data::{CLASSES, PIXELS, Sample, dataset};
use network::{Network, argmax};
use rng::Rng;

const SEED: u64 = 42;
const NOISE: f64 = 0.05;
const TRAIN_PER_DIGIT: usize = 300;
const TEST_PER_DIGIT: usize = 100;
const HIDDEN: usize = 48;
const EPOCHS: usize = 30;
const BATCH_SIZE: usize = 32;
const LEARNING_RATE: f64 = 0.1;

fn main() {
    // An optional digit chooses what to draw in the demo at the end.
    let digit = match std::env::args().nth(1) {
        None => None,
        Some(arg) => match arg.parse::<usize>() {
            Ok(d) if d < CLASSES => Some(d),
            _ => {
                eprintln!("Usage: rust-digit-net [DIGIT]   (DIGIT is 0 to 9)");
                std::process::exit(2);
            }
        },
    };

    let mut rng = Rng::new(SEED);
    let train = dataset(TRAIN_PER_DIGIT, NOISE, &mut rng);
    let test = dataset(TEST_PER_DIGIT, NOISE, &mut rng);
    let mut net = Network::new(PIXELS, HIDDEN, CLASSES, &mut rng);

    println!(
        "Training on {} images, testing on {} ({} parameters)\n",
        train.len(),
        test.len(),
        net.parameter_count()
    );
    println!(
        "Before training: {:.1}% correct",
        net.accuracy(&test) * 100.0
    );

    let mut order: Vec<&Sample> = train.iter().collect();
    for epoch in 1..=EPOCHS {
        rng.shuffle(&mut order);
        let mut total_loss = 0.0;
        for batch in order.chunks(BATCH_SIZE) {
            total_loss += net.train_batch(batch, LEARNING_RATE) * batch.len() as f64;
        }
        if epoch % 5 == 0 {
            println!(
                "Epoch {epoch:>2}: loss {:.4}, test accuracy {:.1}%",
                total_loss / train.len() as f64,
                net.accuracy(&test) * 100.0
            );
        }
    }

    let digit = digit.unwrap_or_else(|| rng.below(CLASSES));
    let sample = Sample::random(digit, NOISE, &mut rng);
    let probabilities = net.predict(&sample.pixels);
    let guess = argmax(&probabilities);

    println!("\nA new image of {digit}:\n\n{}\n", sample.render());
    println!(
        "The network says {guess} ({:.1}% confident)",
        probabilities[guess] * 100.0
    );
}

# rust-digit-net

A small neural network that recognises digits, written from scratch in Rust with no dependencies.

The program generates noisy images of the digits 0 to 9, trains on them, then classifies a new image it hasn't seen.

## Run it

You need [Rust](https://rustup.rs) 1.85 or later.

```bash
cargo run --release
```

To choose the digit drawn at the end, pass it as an argument:

```bash
cargo run --release -- 7
```

Example output:

```text
Training on 3000 images, testing on 1000 (3562 parameters)

Before training: 10.6% correct
Epoch  5: loss 0.5467, test accuracy 88.2%
...
Epoch 30: loss 0.0479, test accuracy 96.4%

A new image of 7:

··██████████··
··········██··
········██····
······██······
····██········
██··██········
····██········
··············
········██····

The network says 7 (98.2% confident)
```

## How it works

```text
63 pixels -> 48 hidden neurons (ReLU) -> 10 outputs (softmax)
```

1. **Data:** each digit is placed at a random position on a 7x9 grid, and each pixel has a 5% chance of being flipped.
2. **Training:** backpropagation with mini-batch gradient descent and cross-entropy loss, for 30 epochs.
3. **Testing:** accuracy is measured on 1,000 separately generated images.

The random seed is fixed, so results are the same on every run.

| File | Contents |
|---|---|
| `src/main.rs` | Training loop and demo |
| `src/network.rs` | Layers, backpropagation and prediction |
| `src/data.rs` | Digit image generator |
| `src/rng.rs` | Seeded random number generator |

## Tests

```bash
cargo test --release --workspace
```

One test compares the backpropagation gradients with numerical estimates, to check that the maths is right.

## Daily projects

The `daily/` folder holds a growing series of small AI programs, from linear regression up to transformers. See the [roadmap](ROADMAP.md) for the full list and progress.

## Limits

The images are generated from one fixed font, so the network won't recognise real handwriting. Training on a dataset such as MNIST would be the next step.

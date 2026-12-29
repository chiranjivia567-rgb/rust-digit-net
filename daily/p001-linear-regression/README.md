# 001: Linear regression

Fits a straight line to noisy points with gradient descent, then checks the result against the exact least-squares formula.

```bash
cargo run --release -p p001-linear-regression
```

**Idea:** measure how wrong the line is (mean squared error), work out which direction reduces the error, and take a small step that way. Repeat.

**Try next:** change the learning rate from `0.05` to `0.2` and see what happens.

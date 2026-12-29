# 002: k-nearest neighbours

Classifies a fruit as an apple, lemon or grape from its weight and sweetness. The fruit data is made up by the program.

```bash
cargo run --release -p p002-k-nearest-neighbours
```

**Idea:** find the `k` known fruits most similar to the new one and take a vote. Features are rescaled first, so that weight doesn't drown out sweetness.

**Try next:** remove the rescaling and compare the accuracy.

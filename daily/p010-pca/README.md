# 010: PCA with power iteration

Squeezes eight exam marks into two numbers and rebuilds them. Each made-up student has two hidden abilities, one with numbers and one with words, which the program is never shown.

```bash
cargo run --release -p p010-pca
```

**Idea:** find the direction in which the students differ most, then the next one at right angles to it, and so on. Multiplying a vector by the covariance matrix stretches it most along the strongest direction, so repeating that turns almost any starting vector to point the right way. This is called power iteration.

**Result:** two of the eight components hold 77.6% of the variation, and the other six are nearly equal, because they are only luck. Rebuilding all eight marks of 2,000 new students from two numbers is wrong by 4.32 marks. Keeping the two most useful marks instead gives 7.41, and knowing the true abilities' plane gives 4.31. The components match the hidden abilities well but not perfectly (0.93 and 0.88): PCA finds the right plane, but it chooses its own directions within it.

| File | Contents |
| --- | --- |
| `src/main.rs` | Comparisons, a map of the students, and results |
| `src/pca.rs` | Covariance, power iteration, compressing and rebuilding |
| `src/data.rs` | Exam marks made from two hidden abilities |
| `src/rng.rs` | Seeded random number generator |

**Try next:** multiply every drawing mark by 10. PCA will think that drawing matters most, which is why features are often scaled to the same spread first.

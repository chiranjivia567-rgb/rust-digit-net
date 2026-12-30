# 006: Logistic regression

Predicts how likely a student is to pass an exam from hours studied, hours slept, days absent and shoe size. The students are made up from known odds, so the model can be checked against the truth.

```bash
cargo run --release -p p006-logistic-regression
```

**Idea:** add up the weighted inputs, as in linear regression, then squeeze the total into a probability with the sigmoid function. Gradient descent lowers the log loss, which punishes confident wrong answers.

**Result:** on 4,000 new students the model is right 82.5% of the time. Always giving the same answer scores 56.3%, and knowing the true odds scores 82.7%. It also learns that shoe size hardly matters.

| File | Contents |
| --- | --- |
| `src/main.rs` | Training and results |
| `src/model.rs` | Loss, gradient and training |
| `src/metrics.rs` | Accuracy, AUC and calibration |
| `src/data.rs` | Student generator with known odds |
| `src/rng.rs` | Seeded random number generator |

**Try next:** train on 50 students instead of 1,000, and compare the learned weights with the true ones.

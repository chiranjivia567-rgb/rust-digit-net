# 007: Decision tree

Learns a set of if/else questions that predict whether a hiker goes out, from the rain, wind, temperature and day of the month. The hiker follows a hidden rule but does the opposite 10% of the time, so the best possible score is known.

```bash
cargo run --release -p p007-decision-tree
```

**Idea:** try every question of the form "is this feature below this number?" and keep the one that leaves the two sides least mixed (the Gini measure). Do the same to each side, and so on. A tree that asks too many questions memorises the odd days, so a second set of days is used to choose the depth.

**Result:** on 4,000 new days, the chosen tree (4 questions deep) is right 86.6% of the time. Always giving the same answer scores 71.0%, and the hidden rule itself scores 90.1%. The deepest tree gets every training day right but only 78.5% of new ones. The learned questions come close to the real limits, and the day of the month gets just 0.7% of the credit.

| File | Contents |
| --- | --- |
| `src/main.rs` | Choosing the depth, and results |
| `src/tree.rs` | Finding questions and growing the tree |
| `src/data.rs` | Weather generator with a hidden rule |
| `src/rng.rs` | Seeded random number generator |

**Try next:** refuse any question that leaves fewer than 10 days on one side, and see whether a deeper tree becomes useful.

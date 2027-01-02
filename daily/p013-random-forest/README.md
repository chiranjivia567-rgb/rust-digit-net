# 013: Random forest

Predicts whether a taster likes a cup of coffee, from ten measurements of which only five matter. The taster follows a hidden rule but gives the wrong answer 10% of the time, so the best possible score is known.

```bash
cargo run --release -p p013-random-forest
```

**Idea:** one deep decision tree learns the mistakes in its data by heart. Grow many of them, each on a random sample of the cups, and let each question choose from a few random features. The trees then make different mistakes, and a vote cancels many of them. Each tree misses about 37% of the cups, so those cups can test it without setting any aside (the out-of-bag score).

**Result:** average over 20 new sets of 500 cups, each tested on 4,000 others, with 101 trees in a forest.

| Method | Right on new cups |
| --- | ---: |
| Same answer every time | 53.2% |
| One deep tree | 68.5% |
| One tree, with its depth chosen on spare cups | 70.1% |
| Forest, with its settings chosen out of bag | 77.2% |
| The hidden rule | 90.1% |

The forest beat the single tree on all 20 sets, although its own trees are right only about 65% of the time. Here the random samples do nearly all the work. Limiting the features makes the trees more different, but also weaker, and the forest is no better for it: 77.2% with five to choose from and 77.3% with all ten.

| File | Contents |
| --- | --- |
| `src/main.rs` | One forest in detail, and the comparison |
| `src/forest.rs` | Growing trees on all cores, votes, out-of-bag score and feature importance |
| `src/tree.rs` | One tree, with a random choice of features |
| `src/data.rs` | Coffee generator with a hidden rule |
| `src/rng.rs` | Seeded random number generator |

**Try next:** give each tree the sum of two random features to ask about as well. The hidden rule adds water heat to brew time, so see how much closer the forest gets.

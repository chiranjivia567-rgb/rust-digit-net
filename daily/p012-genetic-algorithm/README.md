# 012: Genetic algorithm

Packs the most valuable set of items into a bag with two limits, weight and volume. There are 100 items, so there are far too many packings to try them all, but the limits are small enough to work out the exact best answer another way and check against it.

```bash
cargo run --release -p p012-genetic-algorithm
```

**Idea:** start with random packings. Pick good ones as parents, mix two of them to make each child, change an item or so at random, and keep the better half of the old generation as well. Whatever two good parents agree on is passed on, so useful combinations spread. A child that is too heavy or too big has random items taken out until it fits.

**Result:** average over 30 new problems. Every search tries 20,200 packings, with settings chosen for it on a separate set of problems.

| Method | Below best possible | Solved exactly |
| --- | ---: | ---: |
| Random search | 7.69% | 0 of 30 |
| Best value for space (one packing) | 2.63% | 1 of 30 |
| Hill climbing | 0.48% | 0 of 30 |
| Genetic, one parent | 0.54% | 0 of 30 |
| Genetic, two parents | 0.21% | 3 of 30 |

Mixing two parents is what makes the difference: without it, the genetic algorithm does slightly worse than hill climbing. It gets close to the best answer but seldom reaches it.

| File | Contents |
| --- | --- |
| `src/main.rs` | Settings, one run in detail, and the comparison |
| `src/evolve.rs` | The genetic algorithm, random search and hill climbing |
| `src/knapsack.rs` | The problem, repairs, and the exact answer |
| `src/rng.rs` | Seeded random number generator |

**Try next:** the population becomes almost identical after about 100 generations. Refuse children that are copies of someone already there, and see whether it solves more problems exactly.

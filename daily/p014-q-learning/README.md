# 014: Q-learning

Learns to cross a slippery frozen lake by trial and error. The learner is never told where the goal and the holes are, or that one step in five slides sideways. The best possible policy is worked out separately, so it is known how close the learner gets.

```bash
cargo run --release -p p014-q-learning
```

**Idea:** keep a table with a score for every action on every tile. After each step, move the score a little way towards the reward plus the best score on the next tile. News of the goal spreads backwards one tile at a time, until following the highest scores leads there. Some random steps are needed, or the learner settles for the first way that works.

**Result:** a step costs 1, the goal gives 100 and a hole costs 50. Average over 50 learners and 10,000 crossings each. The value of each learned policy is calculated exactly, with no luck involved.

| Random steps while learning | Value of what was learned | Within 1 of the best | Earned while learning |
| --- | ---: | ---: | ---: |
| None | 10.3 | 0 of 50 | 9.2 |
| 10% | 24.7 | 26 of 50 | 5.9 |
| 50% | 25.6 | 40 of 50 | -41.1 |
| All | -9.6 | 0 of 50 | -50.4 |
| 100% falling to 5% | 24.5 | 27 of 50 | -32.4 |
| Best possible policy | 26.7 | | |

Half random steps learn the best policy but pay for it on the way. Ten percent is nearly as good and much cheaper. Without any, learners get stuck on a way that is safe but worth far less. With only random steps, they hardly ever reach the goal to learn from it.

How fast the learning steps shrink matters just as much. The speed used here was picked by trying a few on this same lake, and the program prints the comparison: shrinking them as 1/n leaves the learner at -30.9.

| File | Contents |
| --- | --- |
| `src/main.rs` | One learner in pictures, and the comparisons |
| `src/learn.rs` | Q-learning and ways of exploring |
| `src/plan.rs` | The exact best policy, and the exact value of any policy |
| `src/world.rs` | The lake and its rules |
| `src/rng.rs` | Seeded random number generator |

**Try next:** use the score of the action that is really taken next, instead of the best one (this is called SARSA). See whether it keeps further away from the holes.

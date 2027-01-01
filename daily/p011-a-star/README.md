# 011: A* search

Finds the cheapest path through mazes and rocky fields, where mud costs five times as much to step on as dry floor. It draws one maze, then compares five ways of searching on 400 larger maps.

```bash
cargo run --release -p p011-a-star
```

**Idea:** always look next at the tile with the lowest cost so far plus distance still to go. The distance ignores walls and mud, so it is never more than the real cost, and that guarantees that the first path found is a cheapest one. Changing how much each part counts turns the same code into Dijkstra's algorithm or a greedy search.

**Result:** average over 200 maps of each kind, 101 x 101 tiles.

| Search | Maze: tiles looked at | Maze: extra cost | Field: tiles looked at | Field: extra cost |
| --- | ---: | ---: | ---: | ---: |
| Breadth-first | 4,431 | 5.0% | 7,018 | 57.0% |
| Dijkstra | 4,416 | 0.0% | 6,870 | 0.0% |
| A* | 3,224 | 0.0% | 1,841 | 0.0% |
| A*, doubled guess | 1,543 | 1.5% | 213 | 18.0% |
| Greedy | 401 | 43.1% | 148 | 77.7% |

A* found a cheapest path on every map. It saves much more work in open fields than in mazes, where heading towards the goal often leads to a dead end.

| File | Contents |
| --- | --- |
| `src/main.rs` | The drawing and the comparison |
| `src/search.rs` | The search and its five strategies |
| `src/map.rs` | Tiles, and generating mazes and fields |
| `src/rng.rs` | Seeded random number generator |

**Try next:** allow diagonal steps. The distance has to change too, or it will be too high and A* will start to miss the cheapest path.

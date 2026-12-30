# 004: k-means

Finds groups in 300 points that have no labels, and works out how many groups there are. The points are made up by the program.

```bash
cargo run --release -p p004-k-means
```

**Idea:** put down `k` centres, give every point to its nearest centre, then move each centre to the middle of its points. Repeat until nothing changes. The silhouette score, which rewards tight and well-separated clusters, is used to choose `k`.

**Result:** the score picks 5 groups, which is how many the data was made with, and 99.7% of points match their hidden group. A single run finds the best clusters 80.7% of the time from a random start, and 92.2% with k-means++, which spreads the starting centres out.

**Try next:** raise `SPREAD` from `0.8` to `1.5`, so that the groups overlap, and see whether it still finds five.

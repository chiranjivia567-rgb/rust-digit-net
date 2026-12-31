# 009: Tic-tac-toe with minimax

A tic-tac-toe player that never loses. It proves this by playing against every possible sequence of moves.

```bash
cargo run --release -p p009-tic-tac-toe-minimax
```

To play against it yourself:

```bash
cargo run --release -p p009-tic-tac-toe-minimax -- play
```

**Idea:** look at every way the game could go. My best move is the one that leaves my opponent worst off, and my opponent thinks the same way, so work backwards from the finished games. Many move orders lead to the same position, so remembering each score saves most of the work.

**Result:** perfect play is a draw. Plain search looks at 549,946 positions, and remembering cuts that to 5,478. Going first, the player wins 71 and draws 2 of the 73 games that an opponent could steer it into. Going second, it wins 386 and draws 183 of 569. It loses none. Against 10,000 random games as O, it wins 7,987, where a random player wins 2,824.

| File | Contents |
| --- | --- |
| `src/main.rs` | Results, and playing from the keyboard |
| `src/minimax.rs` | The search, with and without a memory |
| `src/games.rs` | Whole games, and every possible opponent |
| `src/board.rs` | The rules |
| `src/rng.rs` | Seeded random number generator |

**Try next:** rotating or flipping a board does not change its score. Use that to remember even fewer positions.

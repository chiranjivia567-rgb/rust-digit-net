# 008: Markov text

Writes new sentences by learning which word follows which. The text is a short story about a harbour town, written for this project: 74 sentences to learn from and 16 kept back for testing.

```bash
cargo run --release -p p008-markov-text
```

**Idea:** count every pair of neighbouring words. To write, start a sentence, look at what followed the last word in the text, and pick one at random, so that common pairs come up more often. Looking back over two or more words uses the same counts with a longer memory.

**Result:** it writes lines like "The old fisherman looked at the whole town came home", where every pair of words makes sense but the whole does not. A longer memory reads better but starts to recite: 2.5% of sentences are copies when it looks back two words, and 74.4% with four. On the kept-back sentences, which use the same vocabulary, word pairs guess the next step (a word or the end) 39.3% of the time, against 16.8% for always saying the commonest one.

| File | Contents |
| --- | --- |
| `src/main.rs` | Writing sentences and comparing memories |
| `src/chain.rs` | Counting, writing and guessing |
| `src/story.rs` | The text |
| `src/rng.rs` | Seeded random number generator |

**Try next:** replace the story with a longer text of your own, and see how much longer the memory can get before it starts copying.

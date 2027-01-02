# 015: TF-IDF search

A small search engine for 40 short notes on everyday subjects. It ranks the notes, quotes the sentence that fits best, says which words decided it and forgives typing mistakes.

```bash
cargo run --release -p p015-tf-idf-search
```

To search for something yourself:

```bash
cargo run --release -p p015-tf-idf-search -- cleaning a bicylce chian
```

**Idea:** a word counts for more if a note uses it often (term frequency) and if few other notes use it (inverse document frequency). That makes "router" worth 3.69 and "the" only 0.11, without a list of words to ignore. An index lists the notes that contain each word, so a search never reads the notes themselves. Endings are cut off first, so that "charging" finds "charged".

**Result:** two tests. One has 30 questions written by hand along with the notes, which makes them fairly easy. The other cuts the last sentence off every note and searches for the note it came from, which is much harder.

| Ranking | Questions: right note first | Missing sentences: right note first | Missing sentences: in the first three |
| --- | ---: | ---: | ---: |
| Words in common | 70.0% | 17.5% | 27.5% |
| Word count | 50.0% | 12.5% | 25.0% |
| TF-IDF | 93.3% | 27.5% | 50.0% |
| TF-IDF, adjusted for length (cosine) | 93.3% | 27.5% | 47.5% |

Adjusting for length makes hardly any difference here, because the notes are all about equally long.

With a typing mistake in the longest word of each question, the right note comes first 80.0% of the time, and 85.5% after correction. Correction has a price: it also changes good words that no note contains, such as "stop" into "step". On questions without mistakes, that lowers the score from 93.3% to 90.0%.

| File | Contents |
| --- | --- |
| `src/main.rs` | Searching, showing results, and the comparisons |
| `src/index.rs` | The index and four ways of ranking |
| `src/text.rs` | Splitting text into words and cutting off endings |
| `src/spelling.rs` | Distance between words, and correcting mistakes |
| `src/judge.rs` | Questions with known answers, and scores |
| `src/documents.rs` | The notes |
| `src/rng.rs` | Seeded random number generator |

**Try next:** search for the original word as well as the corrected one, and give corrected words less weight. See whether that helps with mistakes without harming good questions.

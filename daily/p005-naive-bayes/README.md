# 005: Naive Bayes

A spam filter that learns from word counts and can explain its decisions. The messages were written for this project: 64 to learn from and 32 to test on.

```bash
cargo run --release -p p005-naive-bayes
```

**Idea:** count how often each word appears in spam and in normal messages. For a new message, add up the evidence from every word using Bayes' rule. It is "naive" because it treats words as independent, which also makes it too sure of itself.

**Result:** 29 of the 32 test messages are sorted correctly (90.6%, where guessing gives 50%). It misses the "Hi mum, I lost my phone" scam, because it is worded like a normal family message. With so few messages, the score is only a rough guide.

**Try next:** count pairs of words as well as single words, and see which mistakes change.

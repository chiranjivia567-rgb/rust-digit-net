# 003: Perceptron

Teaches a single artificial neuron the logic gates AND, OR and NAND, and shows that it can't learn XOR.

```bash
cargo run --release -p p003-perceptron
```

**Idea:** when the neuron gets an answer wrong, nudge its weights towards the right one. A single neuron can only separate its inputs with a straight line, which isn't enough for XOR. Joining three neurons solves it.

**Try next:** add a three-input gate, such as a majority vote.

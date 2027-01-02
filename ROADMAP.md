# Roadmap

Three small AI programs a day, each a little harder than the last. Every one is written from scratch in Rust with no dependencies.

Run any finished program by its folder name in `daily/`:

```bash
cargo run --release -p p001-linear-regression
```

## Level 1: First ideas

- [x] [`p001-linear-regression`](daily/p001-linear-regression): Fit a line with gradient descent (2026-12-29)
- [x] [`p002-k-nearest-neighbours`](daily/p002-k-nearest-neighbours): Classify by similarity (2026-12-29)
- [x] [`p003-perceptron`](daily/p003-perceptron): One neuron, logic gates and the XOR problem (2026-12-29)
- [x] [`p004-k-means`](daily/p004-k-means): Group points without labels (2026-12-30)
- [x] [`p005-naive-bayes`](daily/p005-naive-bayes): Spam filter using word counts (2026-12-30)
- [x] [`p006-logistic-regression`](daily/p006-logistic-regression): Predict yes or no with a probability (2026-12-30)

## Level 2: Classic algorithms

- [x] [`p007-decision-tree`](daily/p007-decision-tree): Learn a set of if/else questions (2026-12-31)
- [x] [`p008-markov-text`](daily/p008-markov-text): Generate text from word pairs (2026-12-31)
- [x] [`p009-tic-tac-toe-minimax`](daily/p009-tic-tac-toe-minimax): A player that never loses (2026-12-31)
- [x] [`p010-pca`](daily/p010-pca): Reduce dimensions with power iteration (2027-01-01)
- [x] [`p011-a-star`](daily/p011-a-star): Find the shortest path through a maze (2027-01-01)
- [x] [`p012-genetic-algorithm`](daily/p012-genetic-algorithm): Evolve a solution to the knapsack problem (2027-01-01)

## Level 3: Stronger models

- [x] [`p013-random-forest`](daily/p013-random-forest): Many trees voting together (2027-01-02)
- [x] [`p014-q-learning`](daily/p014-q-learning): Learn to cross a grid world by trial and error (2027-01-02)
- [x] [`p015-tf-idf-search`](daily/p015-tf-idf-search): A small search engine (2027-01-02)
- [ ] `p016-ngram-language-model`: Smoothing and perplexity
- [ ] `p017-simulated-annealing`: The travelling salesman problem
- [ ] `p018-linear-svm`: Classify with the widest margin

## Level 4: Neural network foundations

- [ ] `p019-autograd`: Automatic differentiation for single numbers
- [ ] `p020-mlp-autograd`: Train a network on the autograd engine
- [ ] `p021-optimisers`: Compare SGD, momentum and Adam
- [ ] `p022-gradient-boosting`: Trees that correct each other
- [ ] `p023-connect-four`: Alpha-beta search with move ordering
- [ ] `p024-hidden-markov-model`: Decode hidden states with Viterbi

## Level 5: Deep learning

- [ ] `p025-convolution`: A small CNN with pooling
- [ ] `p026-autoencoder`: Compress and rebuild images
- [ ] `p027-monte-carlo-tree-search`: Play a game by simulation
- [ ] `p028-word-embeddings`: Skip-gram with negative sampling
- [ ] `p029-gaussian-mixture`: Soft clustering with EM
- [ ] `p030-policy-gradient`: Balance a pole with REINFORCE

## Level 6: Sequences and generative models

- [ ] `p031-tensor-autograd`: Automatic differentiation for matrices
- [ ] `p032-char-rnn`: Generate text one character at a time
- [ ] `p033-lstm`: Remember over longer sequences
- [ ] `p034-bpe-tokenizer`: Byte-pair encoding, as used by language models
- [ ] `p035-deep-q-network`: Q-learning with a neural network
- [ ] `p036-variational-autoencoder`: Generate new samples

## Level 7: Modern architectures

- [ ] `p037-self-attention`: The core of the transformer
- [ ] `p038-mini-transformer`: A character-level language model
- [ ] `p039-hnsw`: Fast approximate vector search
- [ ] `p040-residual-network`: Skip connections in a deeper CNN
- [ ] `p041-gan`: A generator against a discriminator
- [ ] `p042-diffusion`: Turn noise into 2-D shapes

## Level 8: Putting it together

- [ ] `p043-mini-gpt`: Sampling strategies and a key-value cache
- [ ] `p044-alpha-zero`: Self-play with search and a network
- [ ] `p045-lora`: Fine-tune a model with few parameters
- [ ] `p046-retrieval-qa`: Answer questions using vector search
- [ ] `p047-mixture-of-experts`: Route inputs to specialist networks
- [ ] `p048-quantisation`: Shrink a trained model to 8-bit weights

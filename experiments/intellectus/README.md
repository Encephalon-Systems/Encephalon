# Intellectus weights

`intellectus.bin` is Intellectus v6.3: the English-comprehension model of
Eternity, Encephalon's port to Prolog and Ada (84.2M parameters, 24
layers, d_model 512, 8 heads, a 16,384-piece vocabulary, a 256-token
context; 8-bit, magic `INTELLECTUS2`, groups of 64 with an f16 scale:
87 MB). It is v6.1.1 fine-tuned gently (1,500 steps at 1e-5) with five
weak families repeated to 10% of the rows (`docs/ENGINEERING_NOTES.md`).
It passes the shipping rule (above v6.1.1 on the held-out set) and ships
by the owner's decision, 2026-12-28; nearly all of its lead is one family,
questions. Lexi does not use it: Lexi's language model is Sermo
(`experiments/sermo/`).

Intellectus reads; it never answers. Given a question it says what the
question asks ("The question asks what a koala eats."), and Aeterna's rules
answer it. Given a passage and a question, it answers with the passage's
words and quotes them as evidence.

- Trainer, evaluator and data: `crates/lexi_test` (`train_intellectus`,
  `evaluate_intellectus`, `intellectus_data`); the corpus, its sources and
  licences are in Eternity's `intellectus/` (README.md, DATA.md).
- Reading tests are scored by `crates/lexi_test/tools/score_reading.py`.
- Eternity's Ada port (`chat/tests/intellectus_parity.sh`) reproduces the
  Rust token for token on these weights: 211 readings, all identical.

## Results

Exact readings on the held-out set, the same 3,336 questions for v6.1,
v6.1.1 and v6.3 (verdict in brackets), all as 8-bit:

| | v6.1 | v6.1.1 | v6.3 |
|---|---|---|---|
| all families | 65.3% (72.1%) | 67.8% (74.4%) | 68.7% (75.5%) |
| questions | 42% | 30% | 68% |
| idioms | 73% | 67% | 77% |
| BoolQ | 66% | 68% | 72% |
| technical instructions | 23% | 93% | 94% |
| comparatives | | 85% | 78% |
| relative clauses | 90% | 99% | 94% |
| contradictions | 90% | 97% | 93% |
| pronoun reference | | 51% | 45% |
| control | 38% | 36% | 33% |
| paraphrase (PAWS) | | 57% | 53% |
| passive | 91% | 88% | 88% |
| SQuAD 2.0 | 49% | 51% | 51% |

Against v6.1.1, v6.3 reads 112 questions it missed and misses 82 it read.
Without the questions family the two are level (69.2% against 69.0%
exact on the rest). In one recall check after `:learn`, with the rules off,
v6.3 lost what it was told of Mira ("Mira works in Leeds. She works in
Leeds." for "What is Mira's job?"), which v6.1.1 kept; with the rules on,
Aeterna answers from memory and the model is not asked. Idioms, figurative
language, word senses, control and pronoun reference are to move into
Eternity's rules (the owner's decision, 2026-12-28).

Earlier:
The v2/v3 table below is history.


Exact readings on the held-out set (100 lines per family; reading tests
1,000 per source), v2 against v3:

| | v2 | v3 |
|---|---|---|
| all families | 29.9% | 56.0% |
| question reading | 76% | 81% |
| reading tests, original passages (answers) | 0% | 94.0% |
| reading tests, SQuAD 2.0 (answers) | 0% | 0% |
| BoolQ yes/no (always "yes": 59.5%) | 0% | 61.6% |
| original technical instructions | 100% | 75% |

Limits: on SQuAD it says "The passage does not say" to 99% of questions
(about half are unanswerable, so abstaining was the cheap way to lower the
loss); it does not copy rare words (names in its evidence quotes, "back up"
in instructions); BoolQ is barely above the majority answer. See
`docs/ENGINEERING_NOTES.md`.

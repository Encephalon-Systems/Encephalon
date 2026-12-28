# Intellectus weights

`intellectus.bin` is Intellectus v6.4: the English-comprehension model of
Eternity, Encephalon's port to Prolog and Ada (84.2M parameters, 24
layers, d_model 512, 8 heads, a 16,384-piece vocabulary, a 256-token
context; 8-bit, magic `INTELLECTUS2`, groups of 64 with an f16 scale:
87 MB). It is v6.3 fine-tuned gently (2,000 steps at 1e-5) without five
families that Eternity's rules now read: idioms, figurative language,
word senses, control and pronoun reference, the original ones
(`docs/ENGINEERING_NOTES.md`; Eternity's `prolog/aeterna_readings.pl`).
It passes the shipping rule (above v6.1.1 on the held-out set) and ships
by the owner's decision, 2026-12-28. Lexi does not use it: Lexi's
language model is Sermo (`experiments/sermo/`).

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
v6.1.1, v6.3 and v6.4 (verdict in brackets), all as 8-bit:

| | v6.1 | v6.1.1 | v6.3 | v6.4 |
|---|---|---|---|---|
| all families | 65.3% (72.1%) | 67.8% (74.4%) | 68.7% (75.5%) | 69.3% (75.3%) |
| questions | 42% | 30% | 68% | 76% |
| idioms | 73% | 67% | 77% | 66% |
| BoolQ | 66% | 68% | 72% | 64% |
| technical instructions | 23% | 93% | 94% | 86% |
| comparatives | | 85% | 78% | 89% |
| relative clauses | 90% | 99% | 94% | 98% |
| contradictions | 90% | 97% | 93% | 94% |
| pronoun reference | | 51% | 45% | 59% |
| control | 38% | 36% | 33% | 38% |
| paraphrase (PAWS) | | 57% | 53% | 50% |
| passive | 91% | 88% | 88% | 91% |
| SQuAD 2.0 | 49% | 51% | 51% | 47% |

Against v6.1.1, v6.3 reads 112 questions it missed and misses 82 it read.
Without the questions family the two are level (69.2% against 69.0%
exact on the rest). In one recall check after `:learn`, with the rules off,
v6.3 lost what it was told of Mira ("Mira works in Leeds. She works in
Leeds." for "What is Mira's job?"), which v6.1.1 kept; with the rules on,
Aeterna answers from memory and the model is not asked. Idioms, figurative
language, word senses, control and pronoun reference are to move into
Eternity's rules (the owner's decision, 2026-12-28).

v6.4 leaves those five out of its training. On the 2,872 held-out
questions outside them it reads 69.7% exactly (v6.3 68.9%, v6.1.1
67.9%); it gains questions (+8), comparatives (+11), relative clauses and
contradictions, and loses technical instructions (-8), BoolQ (-8), SQuAD
(-4) and PAWS (-3). With the rules reading the five first, the held-out
set scores 73.9%. The five's held-out rows come from the same templates
as the rules' tables, so that figure flatters the rules; on 85 fresh
sentences written for the purpose, the rules then the model read 85% of
the test half, against 32% for v6.3 alone. Recall after `:learn` with
the rules off kept Mira's job again ("Mira is a nurse. She works in
Leeds.").

Earlier:
The v2/v3 table below is history.


Exact readings on the held-out set (100 lines per family; reading tests
1,000 per source), v2 against v3:

| | v2 | v3 |
|---|---|---|
| all families | 29.9% | 56.0% | 69.3% (75.3%) |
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

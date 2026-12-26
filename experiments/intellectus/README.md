# Intellectus weights

`intellectus.bin` is Intellectus v6.1.1: the English-comprehension model of
Eternity, Encephalon's port to Prolog and Ada (84.2M parameters, 24
layers, d_model 512, 8 heads, a 16,384-piece vocabulary, a 256-token
context; 8-bit, magic `INTELLECTUS2`, groups of 64 with an f16 scale:
87 MB). It was v4.5.2 grown to 24 layers, then trained on the teacher's
families, then on drills of two steps in order and of the passive
(`docs/ENGINEERING_NOTES.md`). It fails the shipping rule (it loses passive,
control and questions, among others, to earlier versions) and ships by the
owner's decision, 2026-12-26, for its higher overall score. Lexi does not
use it: Lexi's language model is Sermo (`experiments/sermo/`).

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

Exact readings on the held-out set, the same 3,336 questions for v6.1 and
v6.1.1 (verdict in brackets); v6.1 and v6.1.1 as 8-bit:

| | v3 | v6.1 | v6.1.1 |
|---|---|---|---|
| all families | 49.9% (56.0%) | 65.3% (72.1%) | 67.8% (74.4%) |
| without the teacher's families | 49.9% (56.0%) | 60.6% (68.5%) | 63.8% (71.4%) |
| technical instructions | 75% | 23% | 93% |
| relative clauses | 34% | 90% | 99% |
| ellipsis | 28% | 88% (91%) | 94% (96%) |
| BoolQ | 55% | 66% | 68% |
| SQuAD 2.0 | 53% | 49% | 51% |
| passive | 100% | 91% | 88% |
| control | 47% | 38% | 36% |

Worse than v6.1: questions 42% to 30% ("I wonder how Hana fixed the bike."),
pp attachment 72% to 64%, idioms 73% to 67%, polarity 91% to 86%. A reading
of such a sentence can be nonsense.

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

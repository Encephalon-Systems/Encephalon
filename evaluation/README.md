# Lexi evaluation

Run from the workspace root. The test reads the checked-in TSV directly. Regenerate it with Python 3 when reviewing the generator.

```sh
python3 evaluation/generate.py
git diff --exit-code -- evaluation/cases.tsv
cargo test --locked -p lexi --test benchmark_2000 -- --ignored --nocapture
```

Each row contains a split, category, pattern, expected answer and one or more turns. The generator computes expectations independently of the engines. It varies names, objects, numbers and other details across 40 patterns with 50 unique cases each. Eight entire patterns were reserved for evaluation. Memory has only development cases.

Grammar cases require the specified validator verdict. Every other case starts with fresh conversation state and memory. Only the final reply counts. A plain word must occur as a token, a phrase as a substring, and all parts joined by `&` must match. A leading `^` checks the first whitespace-delimited word. The `?unknown` marker accepts a small list of uncertainty phrases. The test prints misses and scores. A successful test run means the suite executed, even when individual answers missed.

| Split | Cases | Baseline 14c19d0 | With Dialogos and engine updates |
| --- | ---: | ---: | ---: |
| Development | 1,600 | 1,229 | 1,579 |
| Reserved | 400 | 196 | 346 |
| Total | 2,000 | 1,425 | 1,925 |

See [category scores](results.tsv). Both runs used the same generated inputs and answer criteria. The baseline used the benchmark harness with the engines from 14c19d0.

Most reserved misses involved infinitive grammar. The suite measures narrow patterns and reuses vocabulary across splits. Matching can accept a wrong reply containing the target or reject a valid paraphrase. These scores cannot establish a reading grade or predict performance in open conversation. Future development informed by these results will need fresh unseen cases.

## Grammar retest after 547d8dd

The same cases now score 1,593/1,600 on development and 395/400 on the original reserved split, totaling 1,988/2,000. Grammar improved from 432/500 to 495/500. The original misses informed these changes, so the new scores measure regression coverage on familiar material. The remaining misses comprise five grammar cases, five subtraction stories and two rule questions.

Run the additional grammar checks with `cargo test --locked -p lexicon_grammaticae --test infinitives`. They cover alternative verb readings, modal questions, corrections and cases where a preposition could be mistaken for an infinitive marker.

## Name and modal retest after 367e810

The original suite now scores 2,000/2,000, up from 1,988. The twelve previous misses covered five grammar judgments, two rule applications and five subtraction stories.

The command above also runs [16 additional hand-written cases](transfer.tsv) in a separate test. They exercise names with verb or modal readings, multiple owners, changing quantities, pronouns, conditional reasoning and missing premises. To run just these cases use `cargo test --locked -p lexi --test benchmark_2000 transfer -- --ignored --nocapture`.

| Additional cases | Baseline 367e810 | Retest |
| --- | ---: | ---: |
| Arithmetic | 2/8 | 8/8 |
| Reasoning | 5/8 | 8/8 |

The cases were written and scored before the fixes. Their misses informed development, so both suites now serve as regression checks. The scores describe these prompts and the final-answer checks above. They do not measure general conversation ability.

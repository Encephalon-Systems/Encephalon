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

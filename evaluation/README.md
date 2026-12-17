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

## Long conversations and passage checks

Run `cargo test --locked -p lexi --test long_dialogue` for a single 50-turn session. The [script](long_dialogue.tsv) combines a personal interest, two-step deduction, interrupted storytelling, corrections, topic changes, and return to the original preference. It uses one context and one memory throughout. Each line has an input and a lowercase expectation. Four setup turns marked `*` require only a nonempty reply. Other turns check a substring, multiple substrings joined by `&`, or a first word marked with `^`. The first 39 turns also check that the exercises have created no saved facts or events.

The first run on 6088a3c missed 18 checks. The development run passed all 50 after engine changes and correction of three expectations for the pronoun shift from “helps me relax” to “helps you relax”. This is a scripted regression test.

Run `cargo test --locked -p lexi --test benchmark_2000 passages -- --ignored --nocapture` for the [12 additional passages](passages.tsv). These were written after the dialogue changes. The first run scored 2/4 on reading, 3/4 on arithmetic and 4/4 on reasoning. Lexi missed the moved bowl and the cause of the picnic cancellation. It also returned 28 pencils instead of 26 after two broke. This small, hand-written sample uses the same final-answer scoring as the other TSV benchmarks. It is too small to estimate general reading ability.

## Passage retest with Cosmos and Memoria

After adding explicit object relocation, single-sentence causal lookup and losses from shared counts, the same 12 passages scored 12/12. The three original misses guided development, so this is a regression score. The original 2,000 cases and 16 additional cases also passed. The Cosmos integration test checks the pencil calculation and its explanation, excludes the bowl's previous location from the current answer, and checks the picnic cause.

## External QA pilot

Use Python 3.10+ and locally obtained data under each publisher's terms. Keep the files outside the checkout. The runner expects these exact local names without extensions.

| File | Source and split |
| --- | --- |
| babi | [bAbI tasks 1–20 v1.2](https://dl.fbaipublicfiles.com/babi/tasks_1-20_v1-2.tar.gz), English test tasks 1, 2, 3, 6, 11 and 20 pooled |
| squad | [SQuAD 1.1 dev](https://rajpurkar.github.io/SQuAD-explorer/dataset/dev-v1.1.json) |
| coqa | [CoQA dev](https://downloads.cs.stanford.edu/nlp/data/coqa/coqa-dev-v1.0.json) |
| commonsenseqa | [CommonsenseQA dev](https://s3.amazonaws.com/commensenseqa/dev_rand_split.jsonl) |
| gsm8k | [GSM8K test](https://raw.githubusercontent.com/openai/grade-school-math/master/grade_school_math/data/test.jsonl) |
| openbookqa | [OpenBookQA Main test](https://ai2-public-datasets.s3.amazonaws.com/open-book-qa/OpenBookQA-V1-Sep2018.zip) |

```sh
cargo build --locked -p lexi --example external_qa
python3 evaluation/external.py /path/to/data target/debug/examples/external_qa /tmp/retest.json
```

The [pilot baseline](external_baseline.json) used the engines at 8896e1f before the Lingua changes. Treat bAbI as previously explored. An earlier batch attempt on bAbI and SQuAD led to process isolation and time limits. Keep later runs separate from the baseline. The script refuses to overwrite an existing report.

The pilot samples 12 question indices per dataset with seed 5601. Each process starts with empty memory. The ten-second wall clock limit includes startup and all preceding turns. Two processes can run concurrently. The debug build and competing workloads affect timeout rates. For CoQA, Lexi receives the passage and questions through the selected turn, using its own answers. For multiple choice the prompt includes all choices and scoring expects the correct choice text. GSM8K expects the final number. The engine never receives the reference field or a worked solution.

The report lists zero-based sampled indices, normalized whole-reply matches, reference mentions and timeouts. Normalization folds case, collapses whitespace and removes most punctuation while preserving signs and decimal points. A full sentence can miss an exact match even when correct. Mentions can include guesses or copied choices. These are diagnostic measures on tiny samples, unsuitable for leaderboard comparisons or estimating a reading grade.

| Pilot at 8896e1f | Sampled | Whole reply | Reference mentioned | Timed out |
| --- | ---: | ---: | ---: | ---: |
| bAbI | 12 | 2 | 11 | 1 |
| SQuAD | 12 | 0 | 0 | 9 |
| CoQA | 12 | 0 | 0 | 10 |
| CommonsenseQA | 12 | 0 | 0 | 1 |
| GSM8K | 12 | 0 | 0 | 0 |
| OpenBookQA | 12 | 0 | 1 | 0 |

The bAbI gap between whole replies and mentions warrants manual review of sentence-length answers. SQuAD and CoQA need a separate timing run with a longer limit and no competing builds. For future changes to the dataset readers, run `python3 -m unittest evaluation.test_external`.

### Reading and fraction retest

The [reading retest](external_reading_retest.json) uses the same question indices, data hashes, debug profile and ten-second per-case limit. The pilot informed development, so these are regression results. Run the comparison from the repository root.

```sh
python3 evaluation/compare_external.py evaluation/external_baseline.json evaluation/external_reading_retest.json
```

| Dataset | Cases | Exact | Mentions | Timeouts |
| --- | ---: | ---: | ---: | ---: |
| babi | 12 | 2 → 2 | 11 → 12 | 1 → 0 |
| squad | 12 | 0 → 1 | 0 → 6 | 9 → 0 |
| coqa | 12 | 0 → 0 | 0 → 2 | 10 → 1 |
| commonsenseqa | 12 | 0 → 0 | 0 → 0 | 1 → 0 |
| gsm8k | 12 | 0 → 1 | 0 → 1 | 0 → 0 |
| openbookqa | 12 | 0 → 0 | 1 → 1 | 0 → 0 |

The dense prose reader retrieves sentences and can extract an explicit name or year. A relevant quotation may mention the expected answer without resolving the question. The arithmetic change handles fractional shares of a common measure. The retest ran without competing builds, unlike the baseline. That difference can also affect timeouts.

### Multiple-choice and context retest

The [options retest](external_options_retest.json) uses the same sampled questions and data hashes as the reading retest. Exact matches remained at 4 of 72 with one timeout. Reference mentions dropped from 22 to 21 because one OpenBookQA response no longer contained the expected text. Neither run answered that question exactly. The targeted tests cover option matching, pronoun follow-ups and quantity changes. Those capabilities have yet to yield an exact answer on the sampled CommonsenseQA or OpenBookQA cases.

```sh
python3 evaluation/compare_external.py evaluation/external_reading_retest.json evaluation/external_options_retest.json
cargo test --locked -p lexi --test options --test document
```

## Conversation efficiency

On Linux, build the CLI and run the probe from the repository root.

```sh
cargo build --locked -p lexi
python3 evaluation/efficiency.py target/debug/lexi --runs 3 > /tmp/lexi-run.json
python3 -m unittest evaluation.test_efficiency
```

Each run starts a separate plain-mode process with a temporary memory file. It measures launch to the first prompt, each question to the next prompt, and total wall and CPU time through save and exit. Peak resident memory comes from Linux `wait4`. CPU percentage uses one logical core as 100%. The binary size and the size of the shipped Lingua dialogue archive are separate. The machine's filesystem cache can remain warm between runs. Use the same host and build profile for comparisons. For deployment estimates, use a release build and pass `target/release/lexi`.

If Linux exposes a readable package counter, pass `--energy-uj /sys/class/powercap/intel-rapl:0/energy_uj` with the path for your machine. The measurement includes every workload on that CPU package during the run, including idle energy, and allows one counter wrap. It excludes power outside that package. Without a counter, each run reports `null` for package joules. CPU time alone does not establish energy use.

### First optimization

The baseline used commit `f24ee54`. Both versions scanned the Prolog files and indexed their subjects. Previously Scryer consulted all the projected noun facts on the first hit. It now consults one relation at a time, keeping facts from all packs that define it. A new relation pays its own loading cost, so conversations touching many relations can save less time.

Medians from three fresh processes per version on the same Linux host, using an unoptimized debug build with debug symbols disabled. All six eight-turn reply streams had the same SHA-256 digest. No energy counter was available.

| Metric | Baseline | On demand |
| --- | ---: | ---: |
| Startup (ms) | 1447.2 | 1398.6 |
| Conversation including startup (ms) | 5299.8 | 3953.2 |
| CPU time (ms) | 5287.4 | 3935.9 |
| Peak RSS (MiB) | 118.5 | 117.0 |
| First capital lookup (ms) | 3597.2 | 2185.3 |
| Follow-up asking for the continent (ms) | 10.6 | 74.8 |
| Repeated capital lookup (ms) | 2.8 | 3.2 |
| Material comparison (ms) | 15.8 | 72.5 |

### Release and terminal measurements

Run on Linux with Python 3.11 or later. The terminal probe opens a 110-column, 30-row pseudo-terminal and uses a fresh temporary profile. The test makes that profile path unwritable by substituting a directory after a successful save. It checks the resulting error and reports whether the failure appeared in the footer. It never opens your regular profile.

```sh
CARGO_PROFILE_RELEASE_INCREMENTAL=false cargo build --release --locked -p lexi
python3 evaluation/efficiency.py target/release/lexi --runs 3
python3 evaluation/terminal_efficiency.py target/release/lexi
```

In three release runs, plain mode took a median 351 ms to reach the prompt, 78 ms for the first Prolog fact, and 500 ms for all eight turns including startup, save and exit. Median CPU time was 499 ms and median peak RSS was 100.8 MiB. The executable was 62,851,160 bytes. The separate Lingua dialogue archive was 5,380,198 bytes. The reply digest matched the earlier debug measurements. The environment exposed no package energy counter.

For the full-screen comparison we alternated three runs of each release binary on the same host. The batch sends 30 help commands followed by a save and measures time through the success indicator. Idle output counts bytes during two seconds after the startup status expired. This measures terminal traffic, not power consumption. The short timings are host-dependent.

| Full-screen median | 7368392 | Event-driven UI |
| --- | ---: | ---: |
| Launch to loaded indicator (ms) | 568.2 | 397.5 |
| Idle terminal output (bytes) | 208.0 | 0.0 |
| Help batch (ms) | 592.3 | 257.5 |

In all three new runs the footer reported the forced save failure and no history file was created. The prior version wrote a history file and showed a successful save indicator even on failure.

## Phase 2 evaluation

[Results and reproduction commands](phase2.md) cover 144 new questions, 72 pilot retests and eight conversation checks.

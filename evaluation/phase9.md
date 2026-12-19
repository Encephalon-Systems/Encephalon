# Phase 9 reading retest

The first four steps added sentence references to multiple-choice explanations. Lexi still abstained on every previously tested MCAS question. The 23 questions with candidate sentences measure retrieval coverage only. We have no gold sentence annotations for checking whether the excerpts are useful.

| Grade | Correct | Unselected | At least one inconclusive excerpt |
|---|---:|---:|---:|
| 4 | 0/16 | 16 | 5 |
| 5 | 0/15 | 15 | 9 |
| 6 | 0/14 | 14 | 9 |

The [script](phase9.py) reuses the [Phase 8 sources and exclusions](phase8.md). Each question runs twice in fresh sessions, once for the answer and once with a “Why?” follow-up. The scorer checks for a complete option match and separately counts explanations containing a related-sentence marker. The executable receives no keys. This is a development retest. A fresh assessment is still needed. [Item results](phase9_retest.json) contain no passage text.

## Try a conversation

```text
Read passage: Lena opened the gate. She did not carry the basket.
Which statement is true? (A) Lena carried the basket. (B) Lena opened the gate. (C) Lena saw the basket.
Why?
```

Lexi selects B. The second sentence contradicts A, with “She” linked to Lena in the first sentence. The passage leaves C unknown. Removing B leaves no proven answer.

The implementation uses narrow clause patterns, direct lexical relations and local references. Repeated words can refer to different objects. Thesaurus entries can span multiple senses. The reader cannot reliably infer an author's purpose or a character's motivation. A summary or related quotation alone cannot resolve those questions.

## Reproduce

Use the original PDFs linked in the Phase 8 report and Poppler's pdftotext.

```sh
cargo test --release --locked -p lexi --test hermeneia --test options
cargo build --release --locked -p lexi --example external_qa
python3 -B evaluation/phase9.py gr4-ela.pdf gr5-ela.pdf gr6-ela.pdf target/release/examples/external_qa > /tmp/phase9.json
cmp /tmp/phase9.json evaluation/phase9_retest.json
```

## Steps 5–8 retest

Running the same script after adding goal, theme and vocabulary interpretation
and training the evidence ranker reproduced the item report byte for byte.
The report counts retrieved excerpts and selections. It does not measure
whether the new excerpt ordering is better. The ranker preferred the intended
sentence on 10/10 reserved synthetic comparisons, with the same construction
patterns as training. This result cannot establish general reading ability.

## Steps 9–10

Ask “How sure are you?” after a Hermeneia multiple-choice answer or its
“Why?” explanation. The percentage describes practice performance for
that evidence class. Logos uses (correct + 1) / (answered + 2) with at
least five selections. Missing, conflicting and ambiguous evidence get
no percentage. The existing exact-match solver bypasses this estimate.

[Practice results](phase9_calibration.json) cover eight templates with
eight name/object pairs for fitting and four new pairs for testing.
Lexi selected 16/16 valid holdout answers and declined 16/16 cases
without a unique justified answer. The Brier score on the 16 selections
was 0.00654. All selections were correct on these narrow templates, so
the test tells us little about confidence when Lexi makes mistakes.

### Independent 2022 Massachusetts MCAS ELA releases

| Grade | Single-choice text items | Answered | Correct | Declined |
|---|---:|---:|---:|---:|
| 3 | 15 | 0 | 0 | 15 |
| 7 | 17 | 0 | 0 | 17 |
| 8 | 15 | 0 | 0 | 15 |

[Item results](phase9_unseen.json) show 0% coverage and 0/47 overall.
Accuracy among attempted items and forecast error are undefined. These
questions were excluded from fitting. The runner receives only the
passage, stem and choices in a fresh session per item. Scoring requires
an exact choice text match. Essays, multipart items and two image-dependent
grade 3 questions were excluded. Treat these releases as regression
material after this run. Reserve fresh material for future assessments.

Run from the repository root with Poppler installed. The extraction
script checks PDF hashes and depends on the line layout of pdftotext.

```sh
for g in 3 7 8; do
  curl -fL "https://www.doe.mass.edu/mcas/2022/release/gr${g}-ela.pdf" -o "/tmp/new${g}.pdf"
done
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 -B evaluation/calibrate.py "$runner"
python3 -B evaluation/phase9_unseen.py /tmp/new3.pdf /tmp/new7.pdf /tmp/new8.pdf "$runner"
```

To deliberately update practice counts, append `--fit` to the calibration
command, rebuild the runner and rerun both checks.

## Vocabulary and causal inference retest

The same [47 released questions](reading_vocabulary.json) yielded five
correct answers, zero incorrect answers and 42 abstentions. Four correct
answers came from Grade 3 and one from Grade 7. Grade 8 remained at zero.
The 45 Grade 4–6 questions still had no selections. Use the same commands
above to reproduce both runs. The questions were examined during
development, so these results measure regression performance.

All five gains involve vocabulary. The reader checks a word occurrence
against a synonym, an inflection-normalized dictionary definition or
a comma-marked restatement with lexical support. A numbered rereading
instruction keeps the active passage available. The reader still searches
the whole passage and can mistake a different sense of the same word.
It gives no practice percentage for these lexical decisions.

To check causal reasoning, try these three turns.

```text
Read passage: The road closed because the bridge broke. The road closed, so Nina waited.
Why did Nina wait? (A) The bridge broke. (B) The train arrived.
Why?
```

The intermediate event must match in both sentences including polarity.
The explanation cites both sentences. This rule handles short explicit
chains. It produced no additional exam selections.

## Repetition and author purpose

Try three turns in chat.

```text
Read passage: 1 Maya opened the door and rang the bell. 2 The night fell. 3 Rina opens the door and rings the bell.
Why did the author repeat similar words in paragraphs 1 and 3?
Why?
```

Hermeneia looks for at least two distinct actions with matching words
after the verbs, in the same order in both numbered paragraphs. It can
suggest a comparison in an open answer or check a small set of comparison
phrases in multiple choice. The explanation identifies the paragraph
numbers and matching actions. The inference has no calibrated percentage.

The rule assumes standalone numbers mark paragraphs and 1 starts a new
text. Numbers in prose can interfere. It uses simple participant positions
and a few possessive family relationships. It cannot generally infer
intent, distinguish every verb from a noun, or resolve distant pronouns.
Multiple matching text pairs leave the question unresolved.

The [development retest](reading_parallel.json) added one correct Grade 3
answer about repetition. The 47 questions now have six correct answers,
zero incorrect selections and 41 abstentions. The separate 45 questions
in Grades 4–6 remain unanswered. The implementation was developed while
inspecting the released examples, including the comparison wording and
family relationship on the newly answered item. Generalization to
unseen readings has yet to be measured.

## Open-ended causes

The passage reader and multiple-choice verifier share extraction of
explicit links using “because”, “because of”, “Because …,” and “, so”.
An open question can also use the last ordinary statement in the current
conversation. For example, try these turns.

```text
My train was late, so I missed the game.
Why did I miss the game?
Why?
```

The answer quotes the stated cause in the speaker's own words. The final
turn gives the supporting sentence. For a two-step explanation, try

```text
Read passage: The ferry stopped because fog covered the bay. The ferry stopped, so Lina waited.
Why did Lina wait?
Why?
```

The direct cause is the ferry stopping. An exact intermediate event
links it to the fog. A second link is optional. The reader declines to
choose between competing direct causes and skips conditional statements
with recognized uncertainty markers. It does not infer causality from
sentence order alone. The new tests are hand-written development cases.
They check quoted causes, explanations, negation, unrelated subjects,
ambiguity and cycles. The existing released exam scores are unchanged.

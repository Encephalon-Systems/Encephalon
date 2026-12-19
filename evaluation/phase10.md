# Phase 10 reading checks

## Try these turns

```text
Read passage: 1 Milo is a robin. 2 All robins are birds. 3 All birds are animals.
What can we infer about Milo? (A) Milo is an animal. (B) Milo is a fish.
Why?
How sure are you?
```

The expected choice is A. The proof uses all three statements. Replacing
“All robins” with “Some robins” leaves the conclusion unsupported.

```text
Read passage: Maya bought a large coat. Sam found a coin.
What can we infer about Maya? (A) Maya purchased a big coat. (B) Maya purchased a small coat.
Why?
```

The subject and coat anchor two synonym substitutions. Reversing the
participants or changing the object can break the match.

```text
Read passage: 1 The village was small at first. 2 Years later the village grew. 3 Finally the village became a city.
What is the main idea of the passage? (A) The village changed over time. (B) The village was empty.
Why?
```

## Decision rules

Existing direct answers take priority. The fallback handles inference,
conclusion and best-supported questions and selected main-idea stems.
False-statement questions stay on the original path. The point values are
heuristic and have no calibrated probability interpretation.

| Evidence | Points |
| --- | ---: |
| Same subject and ordered terms | 10 |
| Each permitted lexical substitution | −1 |
| Reachable conclusion through explicit universal rules | 9 |
| Three distinct topic states in separate numbered paragraphs | 6 plus one per time-marked witness, minimum two |

Each choice keeps its strongest applicable proof. Opposing evidence vetoes
a choice. The leader needs at least eight points and a two-point lead over
other eligible options. Ordinary inference questions also require a single
supported conclusion. Eliminating distractors alone cannot supply evidence.
Ask “Why?” for scores, exclusions and citations after a ranked selection.

Limits include one-word class names, simple copular rules and a small set
of temporal summary phrases. A numbered paragraph must begin a sentence.
Numbering restarting at 1 separates documents. The time rule uses surface
patterns and can misread a change of wording as a change of state.
The rules do not establish arbitrary implications or general comprehension.

## Retest

The [47-item report](phase10_reading.json) records seven correct, zero
incorrect and 40 abstentions. The previous run had six correct. Grade 3
item 10 accounts for the gain. The wording and source were inspected
during development. This is a regression measurement, not a fresh test.
The 45 Grade 4–6 selections and evidence markers are unchanged from the
[earlier report](phase9_retest.json). Across both sets Lexi answered
seven of 92 questions. Use the [Phase 9 reproduction instructions](phase9.md)
with the same PDF files and compare against the new report.

## Character evidence, literary interpretation and answer preferences

Try these short passages separately.

```text
Read passage: Mara smiled. Mara laughed.
How did Mara most likely feel? (A) sad (B) joyful
Why?

Read passage: The river was as cold as ice. The sun rose.
Why does the author compare the river to ice?

Read passage: Tara failed. She tried again. She finally succeeded.
What lesson does the author want readers to learn? (A) Teamwork (B) Perseverance
```

The first question needs two distinct matching behaviors from Mara or a
direct statement of feeling. Five supported categories cover happiness,
sadness, fear, anger and worry. A small [answer ranker](../experiments/lingua/README.md#phase-10-answer-preferences)
compares the eligible interpretations. The reader can miss a change of
feeling across a story, so it declines competing explicit labels.

The comparison question looks for a named quality in an “as … as”
construction. Other properties of the comparison object lack support.
The lesson question accepts short paraphrases of persistence or
cooperation when the existing story evidence supports that theme.
Other themes and general figurative language remain open.

## Practice calibration and qualified replies

The interactive client qualifies ranked and interpretive choices. Ask
“How sure are you?” for the evidence class, sample counts and a smoothed
practice rate. The API and external scorer retain the original option
text. An abstention carries no percentage. The display policy uses a
tentative phrase below 0.8 and a possibility phrase without an estimate.
The threshold is a presentation heuristic. It does not change selection.

[Practice results](phase10_calibration.json) cover five additional evidence
classes. Each has eight correct selections in eight practice attempts.
Adding one success and one failure gives 9/10 for each. The identical
rates provide no evidence that one class is more reliable than another.
The 48 held cases reuse construction patterns with different names and
some different predicates. Twenty of 24 answerable cases were correct.
All 24 unsupported questions were declined. The four other abstentions
involved invented class names whose plural forms were not recognized.
The Brier score on 20 attempted answers was 0.01. These are narrow
synthetic checks and exclude all abstentions from probability scoring.

## Independent assessment

The [2022 Grade 10 MCAS report](phase10_independent.json) has one correct
selection (item 4, vocabulary), zero incorrect selections and 20 declines.
This is 1/21 overall. One attempted answer is too little to estimate
precision. The PDF was inspected to extract passages and questions. No
item was used for training, calibration or new reading rules. Treat this
set as a regression test in subsequent development.

The scorer excludes essays and multipart questions. It sends paired
texts together unless they exceed the 16,384-byte input limit. For
items 14–18 it sends the named sports article, and for item 19 the two
paragraphs explicitly referenced. The runner receives no keys or item
numbers. PDF text layout depends on Poppler. Item numbering follows
the order of the released prompts.

Run from the repository root after building the external_qa example.
Use `--fit` on the calibration command only to deliberately replace
the supplemental counts, then rebuild Lexi and the example.

```sh
cargo build --release --locked -p lexi --example external_qa --bin lexi
runner=target/release/examples/external_qa
python3 -B evaluation/phase10_calibrate.py "$runner"
curl -fsSL https://www.doe.mass.edu/mcas/2022/release/gr10-ela.pdf -o /tmp/gr10-ela.pdf
python3 -B evaluation/phase10_independent.py /tmp/gr10-ela.pdf "$runner"
```

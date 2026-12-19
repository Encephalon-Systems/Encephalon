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

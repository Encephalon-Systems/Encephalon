# Phase 8 independent English evaluation

Lexi selected no answers on 30 new questions from the spring 2022 Massachusetts English Language Arts releases. It replied “I couldn't verify any of those choices.” to each one. The Grade 5 retest also produced 15 abstentions. Every abstention counts as a miss.

| Release | Status | Correct | Abstentions |
|---|---|---:|---:|
| [Grade 4](https://www.doe.mass.edu/mcas/2022/release/gr4-ela.pdf) | New | 0/16 | 16 |
| [Grade 5](https://www.doe.mass.edu/mcas/2022/release/gr5-ela.pdf) | Retest | 0/15 | 15 |
| [Grade 6](https://www.doe.mass.edu/mcas/2022/release/gr6-ela.pdf) | New | 0/14 | 14 |

The CLI accepted all six new passage inputs, including the paired Grade 6 texts. The failure occurred at answer selection. Being able to quote related sentences does not establish which option best describes an author's purpose, a character's motivation or a word's meaning. A useful next experiment would track evidence for and against each choice and test it on a different release. These selected items cannot establish a reading grade.

## Method

The [new scorer](adjacent_grades.py) uses the published keys for Grade 4 items 1, 3–10 and 14–20, and Grade 6 items 1–4, 6–10, 13–16 and 18. It excludes multipart items, written responses and questions explicitly requiring an illustration or photograph. Grade 6 items 9 and 10 receive both texts. PDF conversion preserves paragraph numbers but loses illustrations, emphasis and detailed layout. The script verifies each PDF hash and checks the option labels. The executable starts a fresh context and memory for each question, receiving only passage text, the question and its options. A selection requires matching the full text of an option. The [results](phase8_ela.json) omit the source passages. Grade 5 used the [existing protocol](phase7.md) and reproduced the [previous results](phase7_grade5.json) exactly.

## Reproduction

Install Poppler's pdftotext, download the three linked PDFs as gr4-ela.pdf, gr5-ela.pdf and gr6-ela.pdf, then run from the repository root.

```sh
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 -B evaluation/adjacent_grades.py gr4-ela.pdf gr6-ela.pdf "$runner" > /tmp/phase8-ela.json
cmp /tmp/phase8-ela.json evaluation/phase8_ela.json
python3 -B evaluation/grade5.py gr5-ela.pdf "$runner" > /tmp/phase8-grade5.json
cmp /tmp/phase8-grade5.json evaluation/phase7_grade5.json
```

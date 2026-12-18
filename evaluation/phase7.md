# Phase 7 evaluation

## Independent Grade 5 reading

Lexi selected **0 correct answers out of 15** on the [spring 2022 Massachusetts Grade 5 English Language Arts release](https://www.doe.mass.edu/mcas/2022/release/gr5-ela.pdf). It accepted both passages and replied “I couldn't verify any of those choices.” on every question. All 15 abstentions count as misses. The proposed 85% target was not met.

The [runner](grade5.py) uses every released single-answer A–D question, items 1–9, 13–14 and 16–19. It excludes multipart items 10, 11 and 15 and essay 12. It extracts text with Poppler, omitting illustrations and typography such as the italics referenced in item 3. It starts a new conversation for each item and supplies the full passage, question and four choices. Answer metadata stays outside Lexi. The existing multiple-choice solver returns the text of a selected option. The scorer matches that text to its label and compares with the published key. No item-specific rules were added. The [report](phase7_grade5.json) contains no passages.

This sample covers two passages and cannot establish an overall reading grade. The choice solver checks symbolic answers against the option text. It failed to resolve questions about character motivations, passage structure and supporting evidence. The short development stories exercise narrower skills.

## Other independent questions

The [six-dataset probe](phase7_fresh.json) used 24 questions per dataset, seed 72451. The sampler excluded previously tested initial turns using the baseline and Phases 2, 5 and 6. Dataset hashes matched. Each case started with an empty profile and had a ten-second timeout. No cases timed out.

| Dataset | Whole-reply exact | Contains reference |
|---|---:|---:|
| bAbI | 1 | 24 |
| SQuAD | 0 | 13 |
| CoQA | 0 | 3 |
| CommonsenseQA | 0 | 0 |
| GSM8K | 0 | 0 |
| OpenBookQA | 0 | 0 |
| Total | 1/144 | 40/144 |

A correct sentence can fail an exact match to a short phrase. A wrong answer can contain the reference. Neither column measures general comprehension. These datasets have mixed difficulty and are separate from the Grade 5 result.

## Reproduction

Use the original PDF, Python 3.10 or later, Poppler's `pdftotext` and the [external dataset names](README.md#external-qa-pilot). Set DATA to the directory containing those files. Use an unused output path.

```sh
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 evaluation/grade5.py /path/to/gr5-ela.pdf "$runner"
python3 - <<'PY'
import json
from pathlib import Path
prior = json.loads(Path("evaluation/external_baseline.json").read_text())
for phase in (2, 5, 6):
    other = json.loads(Path(f"evaluation/phase{phase}_fresh.json").read_text())
    for name, row in prior.items():
        assert row["sha256"] == other[name]["sha256"]
        row["indices"] = sorted(set(row["indices"] + other[name]["indices"]))
Path("/tmp/phase7_prior.json").write_text(json.dumps(prior))
PY
python3 evaluation/external.py "$DATA" "$runner" /tmp/phase7_run.json --exclude /tmp/phase7_prior.json --seed 72451 --count 24
cargo test --release --locked -p lexicon_disciplina --lib
cargo test --release --locked -p lexi --test phase_seven --test long_dialogue --test memory
```

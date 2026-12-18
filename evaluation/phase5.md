# Phase 5 evaluation

## External sample

The [machine-readable report](phase5_fresh.json) covers 24 questions from each of six datasets, using seed 58129 and the release build with default features. Sampling excluded all first turns from the pilot and Phase 2 sample, including their retests. Input files matched the prior SHA-256 values. Different bAbI stories can share prefixes. Other prior exposure is unknown.

| Dataset | Normalized whole-answer matches | Reference mentions | Timeouts |
|---|---:|---:|---:|
| bAbI | 0 | 24 | 0 |
| SQuAD | 0 | 12 | 0 |
| CoQA | 0 | 4 | 0 |
| CommonsenseQA | 0 | 0 | 0 |
| GSM8K | 0 | 0 | 0 |
| OpenBookQA | 0 | 0 | 0 |
| Total | 0 | 40 | 0 |

The whole-answer test penalizes sentence-length responses. On replay, manual inspection of all 24 bAbI replies found the right answer in each, including “The apple is in the bathroom.” for the reference “bathroom”. Mentions alone can count copied text or wrong answers. For example, a SQuAD reply quoted a long sentence containing “Northern”. No overall semantic accuracy is inferred.

## Additional checks

The [school-style reading set](phase5_reading.tsv) is an authored diagnostic, separate from external scoring. Only 1 of 9 answers was correct, identifying Rosa as the person who moved the folder. Lexi answered “Amounts” instead of “water” once and declined the other seven. The plant experiment, belief tracking and ticket-sale story expose gaps in linking multiple sentences. This is too small to estimate a grade level.

The [25-turn integration script](../crates/lexi/tests/phase_five.rs) passed all 25 expected-fragment checks on the first run. It tests thread changes, explanations, exposure, nested containment, missing information and rescheduling. It is a development check with known phrasing. The selected release suite passed 139 tests including that script. The existing benchmark retest passed 2,028 of 2,028 cases.

## Reproduce

Use the dataset filenames in the [pilot instructions](README.md#external-qa-pilot) and set DATA to their directory. The pilot and Phase 2 retests reused their original indices. No gold answers are supplied to the runner.

```sh
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 - <<'PY'
import json
from pathlib import Path
prior = json.loads(Path("evaluation/external_baseline.json").read_text())
fresh = json.loads(Path("evaluation/phase2_fresh.json").read_text())
for name, row in prior.items():
    assert row["sha256"] == fresh[name]["sha256"]
    row["indices"] = sorted(set(row["indices"] + fresh[name]["indices"]))
Path("/tmp/phase5_prior.json").write_text(json.dumps(prior))
PY
python3 evaluation/external.py "$DATA" "$runner" /tmp/phase5_new.json --exclude /tmp/phase5_prior.json --seed 58129 --count 24
cut -f2,3 evaluation/phase5_reading.tsv | "$runner" | grep '^QA'
cargo test --release --locked -p lexi --test phase_five -- integrated_conversation --nocapture
```

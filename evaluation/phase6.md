# Phase 6 evaluation

## Passage tests

The [Phase 5 set](phase5_reading.tsv) improved from 1/9 at its first run to 5/9 after steps 1–4 and 9/9 after steps 5–12. The passages informed implementation. The sales and experiment readers support limited constructions.

On [nine fresh authored questions](phase6_reading.tsv), Lexi answered **3/9** correctly. It retrieved the card, calculated the donation and counted paintings. It declined the weather questions, two library questions and the revenue comparison. These are short school-style examples. They do not establish a reading grade. Neither the reading target nor broad word-problem generalization has been demonstrated.

## Independent datasets

The [report](phase6_fresh.json) uses 24 fresh questions per dataset, seed 62371, a release build and a ten-second limit per case. The sampler excluded first turns from the baseline, Phase 2 and Phase 5 samples. All prior dataset hashes matched. Partial overlap among distinct stories remains possible. Each question started with a clean profile and the answer key stayed outside the engine.

| Dataset | Whole-reply exact | Reference mentions | Timeouts |
|---|---:|---:|---:|
| bAbI | 0 | 24 | 0 |
| SQuAD | 0 | 13 | 0 |
| CoQA | 0 | 2 | 0 |
| CommonsenseQA | 0 | 0 | 0 |
| GSM8K | 0 | 0 | 0 |
| OpenBookQA | 0 | 0 | 0 |
| Total | 0 | 39 | 0 |

Manual review of the 24 bAbI replies on replay found the expected answer in each full sentence. For example, the answer “Daniel is in the office.” received no exact credit for “office”. A mention can also occur in copied or incorrect text, so 39/144 is not an accuracy estimate. These samples differ from the Phase 5 sample and do not support a direct claim of improvement.

## Reproduction

Use the dataset names in the [pilot instructions](README.md#external-qa-pilot). Set DATA to the local input directory. Use a new output filename for each run.

```sh
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 - <<'PY'
import json
from pathlib import Path
prior = json.loads(Path("evaluation/external_baseline.json").read_text())
for phase in (2, 5):
    other = json.loads(Path(f"evaluation/phase{phase}_fresh.json").read_text())
    for name, row in prior.items():
        assert row["sha256"] == other[name]["sha256"]
        row["indices"] = sorted(set(row["indices"] + other[name]["indices"]))
Path("/tmp/phase6_prior.json").write_text(json.dumps(prior))
PY
python3 evaluation/external.py "$DATA" "$runner" /tmp/phase6_run.json --exclude /tmp/phase6_prior.json --seed 62371 --count 24
for phase in 5 6; do
    cut -f2,3 "evaluation/phase${phase}_reading.tsv" | "$runner" | grep '^QA'
done
cargo test --release --locked -p lexicon_arithmetica --lib
cargo test --release --locked -p lexi --test phase_six
```

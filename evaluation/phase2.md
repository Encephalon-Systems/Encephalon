# Phase 2 independent evaluation

Engine revision `2d255f2` with the default features and release optimizations. The engine was frozen before sampling. No questions, answers or model weights were adjusted in response to these results.

## Method

The [six external datasets](README.md#external-qa-pilot) match the original pilot by SHA-256. The [retest](phase2_retest.json) repeats the pilot's 72 questions. The [new sample](phase2_fresh.json) uses a different seed and 24 distinct first turns per dataset. Sampling groups by whitespace-normalized first turn, excludes every group used in the pilot, then draws one question per selected group. For CoQA this keeps whole stories apart and replays earlier questions without supplying reference answers. For bAbI, different story prefixes can still overlap. This checks separation from the pilot only. Prior exposure elsewhere is unknown.

Each question gets a clean process and ten seconds including startup, with two workers. Exact matches require the entire normalized response to match a reference. Mentions include exact matches and can count an answer embedded in a wrong response. Neither measure establishes a reading grade. The pilot used a debug build, so differences in completion rates cannot be attributed to engine changes alone.

## Reproduction

Use the local dataset filenames in the [pilot instructions](README.md#external-qa-pilot). Set `DATA` to that directory. Use new output paths for subsequent runs.

```sh
cargo build --release --locked -p lexi --example external_qa
runner=target/release/examples/external_qa
python3 evaluation/external.py "$DATA" "$runner" /tmp/repeat.json
python3 evaluation/compare_external.py evaluation/external_baseline.json /tmp/repeat.json
python3 evaluation/external.py "$DATA" "$runner" /tmp/new.json --exclude evaluation/external_baseline.json --count 24 --seed 7319
cut -f2- evaluation/phase2_dialogue.tsv | "$runner" | grep '^QA'
python3 -m unittest evaluation.test_external
```

## Conversation checks

These eight hand-written conversations supplement the external scores. Each line starts a fresh conversation. The runner prints the final reply only. Four met the intended outcome.

| Check | Observed outcome |
| --- | --- |
| Transfer | Located the ticket inside the suitcase at the studio. |
| Revision | Could not answer which city the speaker lives in after a correction. |
| Map | Found the two-step route from the workshop through the courtyard to the lobby. |
| Time | Kept February 28 after “Push it back two days.” The intended date was March 1, 2028. |
| Belief | Distinguished Rosa's last observation from the closed door. |
| Lesson | Retrieved the fictional bird by its revised diet. |
| Ambiguity | Chose the bowl without clarifying which coin the speaker meant. |
| Reason | Did not identify the missing hunger premise when asked “Can we conclude that Jo is busy?” |

## Matched pilot retest

| Dataset | Cases | Exact | Mentions | Timeouts |
| --- | ---: | ---: | ---: | ---: |
| babi | 12 | 2 → 2 | 11 → 12 | 1 → 0 |
| squad | 12 | 0 → 1 | 0 → 6 | 9 → 0 |
| coqa | 12 | 0 → 0 | 0 → 2 | 10 → 0 |
| commonsenseqa | 12 | 0 → 0 | 0 → 0 | 1 → 0 |
| gsm8k | 12 | 0 → 1 | 0 → 1 | 0 → 0 |
| openbookqa | 12 | 0 → 0 | 1 → 0 | 0 → 0 |

## New sample

| Dataset | Cases | Exact | Mentions | Timeouts |
| --- | ---: | ---: | ---: | ---: |
| babi | 24 | 3 | 24 | 0 |
| squad | 24 | 0 | 14 | 0 |
| coqa | 24 | 0 | 4 | 0 |
| commonsenseqa | 24 | 0 | 0 | 0 |
| gsm8k | 24 | 0 | 0 | 0 |
| openbookqa | 24 | 0 | 0 | 0 |
| Total | 144 | 3 | 42 | 0 |

The new sample produced three exact matches, all on bAbI. The gap between mentions and exact matches warrants reviewing full-sentence answers before drawing conclusions about comprehension. None of the 72 new multiple-choice and math questions even contained the expected answer. Prioritize examining choice selection and multi-step arithmetic alongside the four dialogue misses. Treat repeat runs on these cases as regression checks.

## Post-evaluation dialogue retest

After the four missed cases guided changes to the English rules, all eight dialogues reached their intended final outcome on replay. The original scores above remain the baseline. The city answer used the corrected location, the rehearsal moved to March 1, the coin question prompted clarification and the deduction identified hunger as missing evidence. The rehearsal example requires a reference date before February 28, 2028.

[Additional regression checks](../crates/lexi/tests/generalization.rs) vary names, objects, places, inference questions and date changes. These checks exercise known patterns. The 144 external questions have not been rescored for this change.

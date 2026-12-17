# Phase 4 evaluation

The first run of [four scripted conversations](../crates/lexi/tests/phase_four.rs) passed 16 of 16 scored turns. Each script starts with empty memory. Teaching turns supply context and receive no score.

| Area | First run |
|---|---:|
| Elapsed time, partial overlap, adjacent intervals and containment | 4/4 |
| Lesson scope, attribution, majority, exceptions and correction | 7/7 |
| Shared activity follow-ups | 2/2 |
| Reading, subtraction and insufficient information | 3/3 |

The first run checked answer fragments. After reviewing the transcript, I required exact numeric answers for the pencil story and both the name and activity in each follow-up question. All 16 checks passed again. These authored cases exercise supported patterns and cannot establish a school reading level.

The release regression run passed 109 tests including the tightened script. The separate benchmark rerun passed 2,028 of 2,028 cases. The model's packed weight and scale storage remains 5,690,052 bytes.

```sh
cargo test --release --locked -p lexi --lib --test phase_four --test phase_three_eval --test phase_three_learning --test dialogos --test semantica --test lingua_hybrid
cargo test --release --locked -p lexi --test benchmark_2000 -- --ignored --nocapture --test-threads=1
```

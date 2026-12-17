# Phase 3 transfer evaluation

The first run against e6f6484 passed 66 of 66 checks across 42 short scenarios. Each scenario starts with empty memory. The same two exchanges are presented as separate turns or as a passage, using give, send and lend in active and passive forms.

| Check | Passed |
|---|---:|
| Select a quantity by place, day or both | 24/24 |
| Explain it using only the matching location | 24/24 |
| Ask which exchange when both match | 6/6 |
| Avoid giving a quantity for crossed details or a changed preposition | 12/12 |

After inspecting the 12 missing-information replies, I tightened that check to require an explicit statement of insufficient evidence. The rerun passed all 66 checks. Even in conversation mode the fallback says “The passage doesn't say enough to decide.” The wording could better reflect the source.

These are authored variations on one scenario. They measure consistency across supported patterns and cannot estimate general English proficiency. The explanation check looks for the correct location and excludes the other location. It does not grade every word.

Separately, the existing benchmark retest passed 2,028 of 2,028 cases. The Phase 3 reasoning, learning and Semantica integration tests also passed.

Run from the repository root.

```sh
cargo test --release --locked -p lexi --test phase_three_eval --test phase_three --test phase_three_learning --test semantica -- --nocapture
cargo test --release --locked -p lexi --test benchmark_2000 -- --ignored --nocapture --test-threads=1
```

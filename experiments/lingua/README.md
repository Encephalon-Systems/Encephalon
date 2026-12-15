# Lexicon Lingua experiment

Standalone CPU word predictor for testing short replies. Requires Python 3 and NumPy
(tested with NumPy 2.3.5). Lexi's Rust runtime does not load these files.

Run from this directory. Training overwrites both local checkpoints.

```sh
python3 -m unittest
python3 lingua.py --train 300
python3 lingua.py --grounded
python3 lingua.py --grounded --ask "I'm Mira. I like cycling."
```

With existing checkpoints, omit training. Use --ask alone for raw four-bit replies
or add --full for FP32. The four-bit checkpoint ships here. The full checkpoint stays local.

The network embeds the last 12 tokens in 64 dimensions each and runs three
2048-unit ReLU layers followed by a word softmax. Training uses momentum SGD
on reply tokens including the end marker. Seed 42, 300 batches of 256.
The four-bit archive stores a half-precision scale per 64 weights. Inference
expands them to float32 in RAM. This measures storage savings only.

## First run

The synthetic split holds out 29 of 144 name/activity pairs across the same
five prompt patterns. There are 575 training and 145 evaluation examples.
No chat history or external corpus was used.

| Archive | Bytes | Token accuracy | Exact replies | With constraint |
| --- | ---: | ---: | ---: | ---: |
| model.npz | 40,322,466 | 95.43% | 88/145 | 145/145 |
| model4.npz | 5,360,804 | 95.51% | 89/145 | 145/145 |

Token scores use correct preceding words without constraints. Exact matches
compare greedy token sequences including termination, ignoring capitalization.
The optional constraint masks all 12 known names and 12 activities absent
from the prompt. This is especially helpful because each example has only
one of each. These results cannot predict open conversation quality. New
wording can elicit irrelevant answers and unfamiliar words share one token.

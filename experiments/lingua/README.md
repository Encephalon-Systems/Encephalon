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

## Copying names and activities

Run the separate second experiment with the same NumPy dependency.

```sh
python3 dialogue.py --ask "I'm Priya. I like sailing."
python3 dialogue.py
python3 dialogue.py --train
```

The last command retrains for 220 steps and replaces only the dialogue
checkpoints. This model uses 10,115,648 parameters and a 5,380,198-byte
four-bit archive. Each of 16 reply types has three training prompts and
one withheld phrasing. The model sees placeholders. Code copies one
capitalized name and one of 20 recognized activities into the result.
The checker can ask for clarification on unknown words, conflicting
slots, or a mismatch between a dislike and the proposed response.

With Ada and rowing substituted where applicable, the four-bit pipeline
matched 48/48 training prompts and 12/16 withheld prompts. Three withheld
prompts got clarification requests and "See you!" got "You're welcome!".
The original 145-prompt evaluation measures a different task. Neither
experiment measures general conversational ability. This is a single-turn
prototype and has no connection to Lexi's personal memory.

A later input normalization step maps casual farewells to "Goodbye!" and
handles "I also like", "I also love", and "I also enjoy". The unchanged
checkpoint with this step matches 13/16 evaluation prompts. "See you!"
informed the change, so this is a regression result and no longer a blind
test of unseen wording.

## Native Lexi command

From the repository root, with Python and NumPy available for the one-time export, run

```sh
python3 experiments/lingua/export_native.py
cargo run --locked --release -p lexi --bin lexi --features lingua
```

Then type `:lingua I'm Priya. I like sailing.` in Lexi. The command runs
the small dialogue network in Rust. Regular turns use the symbolic route.
Model prompts and replies bypass memory. The command has no conversation
history. It may ask for clarification or give a poor answer outside the
training patterns.

The exporter converts the included dialogue4.npz into dialogue4.q4 in
the same directory, widening scales to float32. This local 5.69 MB file
is ignored by Git. Keep the checkout in place when running the executable.
Re-export and restart after retraining. The model expands to approximately
40.5 MB of float32 weights on first use. Python is unnecessary for inference.

To compare native responses with the Python reference after building,
pass the actual binary path, for example

```sh
python3 experiments/lingua/check_native.py target/release/lexi
```

This checks implementation agreement on 69 prompts, not language quality.

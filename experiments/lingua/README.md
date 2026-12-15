# Lexicon Lingua experiment

Standalone CPU word predictor for testing short replies. Requires Python 3 and NumPy
(tested with NumPy 2.3.5). Lexi reads the packed dialogue checkpoint directly. Python is used for training and reference tests.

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

From the repository root, run

```sh
cargo run --locked --release -p lexi --bin lexi
```

Try “I like skating.” followed by “I enjoy baking.” and “Because it helps me relax.”
Ask “Why do I like baking?” after quitting and reopening the same profile.
Ordinary input and the legacy `:lingua` prefix share Lexi's conversation memory.
Only `:raw-lingua` runs isolated inference for diagnostics.

Rust identifies supported interests, dislikes, shared outings and short
reading questions. It passes the relevant names and activities to Lingua
and checks candidate replies against the expected meaning. The engines
retain control of memory, reasoning, times and facts. Unsupported activities,
missing weights and rejected replies use the symbolic path.

The default build reads dialogue4.npz directly from the checkout on first use.
Keep that archive in place. No export or Python runtime is needed for chat.
The 10,115,648 parameters stay packed at four bits. Weights and float32
scales occupy 5,690,052 bytes, excluding activations and the rest of Lexi.
For a symbolic build add `--no-default-features --features markdown`.

To compare native responses with the Python reference after building,
pass the actual binary path, for example

```sh
python3 experiments/lingua/check_native.py target/release/lexi
```

This checks implementation agreement on 69 prompts, not language quality.

## Paired English probe

After building with the lingua feature, run from the repository root

```sh
python3 experiments/lingua/check_english.py target/release/lexi > /tmp/english.tsv
```

[Cases](english_cases.tsv) specify the intended meaning before testing.
[Reviewed replies](english_results.tsv) show the native CLI at 3c46444.
Each route used a separate temporary profile, with conversation state
cleared between rows. Only the last reply was scored. These prompts
exercise specific abilities and include familiar training patterns.
This is a manual diagnostic, not an independent proficiency exam.

A pass requires the requested meaning with correct roles and polarity.
Generic acknowledgements and requests for rephrasing get no credit.
An appropriate question about a dislike counts. Asking Kofi what
“you and Kofi” like counts as an identity error. The six reasoning
items include a singular/plural contrast. Lexi recognized the conflicting
rules when asked “Does Ella wear hats?” but missed “Does Ella wear a hat?”

In a separate mixed-route check, after “I like skating.” and “Why do
I like skating?”, the command “:lingua I enjoy baking.” asked about
baking. The regular answer “Because it gives me time to think.” was
attributed to skating. This happened on the baseline build. The hybrid regression test checks that the pending baking question survives a restart.

The [hybrid rerun](hybrid_results.tsv) met all 36 goals on manual review.
The original symbolic path met 22 and isolated Lingua met 9. Several Rust
rules were developed against these cases. This comparison measures the
combined changes and cannot isolate the effect of neural phrasing.

## Fresh conversation comparison

The [30 additional cases](conversation_cases.tsv) compare two builds with
identical Rust rules. Each goal was written before reviewing either reply.
Run from the repository root with a temporary directory for the two binaries.

```sh
profiles=$(mktemp -d)
cargo build --locked --release -p lexi --bin lexi --no-default-features --features markdown
cp target/release/lexi "$profiles/symbolic"
cargo build --locked --release -p lexi --bin lexi
python3 experiments/lingua/check_conversations.py target/release/lexi "$profiles/symbolic" > "$profiles/replies.tsv"
```

The runner checks model availability in both builds. Ordinary cases issue
“Clear this conversation.” between rows, which retains taught facts.
Each restart case uses its own temporary profile and two CLI processes.
The transcript separates turns with ` / ` and marks a restart with `@restart`.
Calendar dates depend on the test date. Score the last reply for meaning,
including the correct speaker, activity and polarity. Review intermediate
turns separately for misleading replies.

In the [reviewed transcripts](conversation_results.tsv), each build met
15 of 30 goals. Both scored 2/5 on phrasing, 1/5 on corrections, 1/5 on
context, 3/5 on logic, 2/4 on time and 6/6 on restarts. Ten transcripts
differed in wording. No final answer changed its pass status. These
targeted examples measure specific behaviors and do not estimate overall
English proficiency. They also show why the earlier 36 development cases
alone overstate how well the system handles new wording.

After the changes to corrections, phrasing, event tracking, reasoning and
Chronos, [both builds met 30 of 30 final reply goals](continuity_results.tsv)
on manual review. The 36 earlier English replies also matched the prior
hybrid run. These cases informed the changes, so use them for regression
testing. They cannot establish performance on unseen conversations.
The [continuity tests](../../crates/lexi/tests/continuity.rs) cover additional
examples and controls.

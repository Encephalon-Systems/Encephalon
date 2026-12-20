# Lexicon Lingua experiment

Standalone CPU word predictor for testing short replies. Requires Python 3 and NumPy
(tested with NumPy 2.3.5). Lexi reads the expanded dialogue checkpoint directly. Python is used for training and reference tests.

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

The last command trains the legacy dialogue experiment for 220 steps and writes dialogue.npz and legacy4.npz. This model uses 10,115,648 parameters and a 5,380,198-byte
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
Ordinary input uses conversation memory. The `:lingua` diagnostic can consult its activity graph.
Only `:raw-lingua` runs isolated inference for diagnostics.

Rust identifies supported interests, dislikes, shared outings and short
reading questions. It passes the relevant names and activities to Lingua
and checks candidate replies against the expected meaning. The engines
retain control of memory, reasoning, times and facts. Unsupported activities,
missing weights and rejected replies use the symbolic path.

The default build reads expanded.npz directly from the checkout on first use.
The archive holds 23,479,042 float32 parameters in 94,301,886 bytes including
vocabulary and headers. No Python runtime is needed for chat.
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


## Training the expanded model and reader requests

Run from experiments/lingua with Python and NumPy. Keep dialogue4.npz as
the 73-token starting checkpoint. The hash in expand.py pins the public-domain
US edition of McGuffey's Fifth Eclectic Reader (Project Gutenberg 15040).
The last tenth of its token stream is reserved for evaluation.

```sh
curl -fsSL https://www.gutenberg.org/cache/epub/15040/pg15040.txt -o /tmp/fifth.txt
python3 expand.py /tmp/fifth.txt dialogue4.npz /tmp/lingua
python3 route.py /tmp/lingua/expanded.npz /tmp/lingua/routed.npz
python3 evaluate_expanded.py /tmp/fifth.txt dialogue4.npz /tmp/lingua/routed.npz
python3 -m unittest
```

The first pass updates all layers on 320 mixed batches of prose, original
dialogue and new topic and feeling examples. The second fits a binary
logistic classifier on the frozen 12-token embeddings and a count of
unfamiliar tokens. The 770 learned coefficients include the bias. Its
labels specify when to ask the reader for help, including cases where
the reader may decline. Only the routed archive is ready to install as
expanded.npz. The four-bit trial lost most new dialogue matches.

When the rules have no specific reply, the classifier decides whether
to try the reader or direct generation first. Rust performs synonym and
activity lookup and supplies the revised words or slots to Lingua. If
the first path declines, Lexi tries the other. Grammar and slot checks
still apply. The classifier cannot run arbitrary tools or update weights
during chat. Inspect a request with `:lingua I went kayaking with Ana.`
and compare `:raw-lingua I went kayaking with Ana.` for the isolated model.

| Check | Result |
| --- | --- |
| Original dialogue regression, including normalization | 13/16 |
| New withheld wordings across six families | 15/15 |
| Reader requests on held examples | 18/18 |
| Direct choices on held examples | 28/28 |
| Reader text tokens covered, before and after | 3,988 → 10,378 of 11,697 |
| Correct next token on eligible held windows | 1,453/10,368 |

The routing examples reuse sentence structures with different activities.
These scores measure the choice of path, independently of lookup success.
The 6,400 vocabulary entries include punctuation and control tokens.
Use `:lingua next The sun was` to see unrestricted predictions. Dialogue
decoding uses the first 83 entries for output and copies approved slots.
Vocabulary coverage counts repeated occurrences. It does not measure
comprehension. The independent Phase 7 grade-five check remains 0/15.

## Selecting engines

Run `python3 engines.py` in this directory to regenerate `engines.bin`
from the frozen embeddings in expanded.npz. Rebuild Lexi after changing it.
This four-class linear classifier combines summed embeddings with counts of
words from the training prompts. The 2,849-byte file includes the word list
and weights. Together the two model files occupy 94,304,735 bytes.

In Lexi, try `:lingua route Why couldn't I go swimming?` to inspect
the ranking. The normal pipeline checks applicable handlers in ranked order
for passage reading (Disciplina), plan explanations (Logos) and suspended
questions (Dialogos). The general pipeline remains available when specialized
handlers decline. The classifier cannot save facts or confirm a plan.

The head matched 43/43 training labels and 8/8 reserved prompts. The Rust
test checks the same eight choices. This is a small routing check using
related phrasings. It does not score the quality of the resulting answers.

## Ranking passage evidence

Run `python3 evidence.py` in this directory and rebuild Lexi to regenerate the
276-byte evidence.bin head. The three deployed files total 94,305,011 bytes.
Training uses the fixed embeddings from expanded.npz plus question and option
coverage, order, first-token agreement and negation. A pairwise logistic loss
teaches the head to prefer supporting sentences to altered sentences. The
eight training examples each generate five comparisons. The last two examples
generate ten reserved comparisons. Both groups use the same templates.

The ranker orders related excerpts and shortlists citations when several
sentences support the same interpretation. The symbolic checks still decide
whether an option is supported. A score is neither a probability of truth nor
a reason to reject conflicting evidence. No MCAS question or key is used in
the trainer.

## Continued training after Phase 9

The shipped checkpoint adds 160 updates to all five weight arrays from
commit 814face. Each update uses 160 prose windows and 96 dialogue
examples. Vocabulary and decoding rules stay fixed. The reader classifier
is refitted inside the script. Regenerate both auxiliary heads before
rebuilding Rust because they use the updated embeddings.

Run from experiments/lingua with the Fifth Reader file described above.
Use a fresh output path. The last three commands replace the local model.

```sh
export OPENBLAS_NUM_THREADS=2 OMP_NUM_THREADS=2
git show 814face:experiments/lingua/expanded.npz > /tmp/before.npz
python3 continue_training.py /tmp/fifth.txt /tmp/before.npz /tmp/continued.npz
python3 evaluate_expanded.py /tmp/fifth.txt /tmp/before.npz /tmp/continued.npz
cp /tmp/continued.npz expanded.npz
python3 engines.py
python3 evidence.py
```

On the same reserved 10,368 eligible windows, correct predictions rose
from 1,453 to 1,494 and mean negative log likelihood fell from 5.9018 to
5.7538. Dialogue remained at 13/16 and 15/15. Held reader routing was
46/46, engine selection 8/8 and evidence ranking 10/10. The three
runtime files total 94,305,011 bytes. These narrow tasks measure
prediction and routing separately from reading comprehension.

### Second continuation

Start with the expanded archive from d20223b and use the same Fifth
Reader file and thread settings as above. Use fresh output paths.

```sh
git show d20223b:experiments/lingua/expanded.npz > /tmp/pass1.npz
python3 continue_training.py /tmp/fifth.txt /tmp/pass1.npz /tmp/pass2.npz --seed 915 --steps 240
python3 evaluate_expanded.py /tmp/fifth.txt /tmp/pass1.npz /tmp/pass2.npz
```

The shipped model uses pass2 with engines.py and evidence.py rerun
after installation. On the same 10,368 evaluation windows, hits rose
from 1,494 to 1,526 and mean loss fell from 5.7538 to 5.6983.
Held dialogue stayed at 13/16 and 15/15. Reader routing scored 46/46,
engine selection 8/8 and evidence ranking 10/10. Replies were unchanged
on 36 English cases and 30 conversation cases (including the CLI's
separate Lingua diagnostic line). The 47 Phase 9 exam questions still
produced 47 abstentions. This was a repeat evaluation on known tests.

### Extended practice corpus (opt in)

The original synthetic prompts in practice.py and engines.py generate the
following counts. Each prompt counts once, even for multi-token replies.

| Task | Training | Reserved |
| --- | ---: | ---: |
| Causes and missing reasons | 252 | 96 |
| Two actors and missing facts | 960 | 320 |
| Dialogue paraphrases | 48 | 16 |
| Engine preferences | 16 | 8 |

The question tasks use the unrestricted next-token output after a question
mark. The answer is a name, a reason word or the literal word “unknown”.
The templates vary which actor has the requested object and where the
fact appears. Reserved cases change names, materials or causal phrasing.
Dialogue uses the existing reply marker, slots and 83-token output mask.
The dialogue score checks abstract slots before runtime validation.
These are short synthetic tasks with shared patterns. They do not test
long passage comprehension or enable unrestricted answers in chat.

Run from experiments/lingua. The first three commands leave the installed
checkpoint untouched. The fourth creates a separate candidate using 112
prose windows, 96 prior dialogue examples and 48 new practice rows per
batch. Use the existing Fifth Reader file and a fresh destination.

```sh
python3 -m unittest
python3 practice.py expanded.npz
python3 engines.py --extended --check
python3 continue_training.py /tmp/fifth.txt expanded.npz /tmp/candidate.npz --extended --seed 916
python3 practice.py /tmp/candidate.npz
python3 evaluate_expanded.py /tmp/fifth.txt expanded.npz /tmp/candidate.npz
```

After installing a candidate, use `python3 engines.py --extended` and
`python3 evidence.py`, then rebuild Rust. The selector ranks Disciplina,
Logos, Dialogos and the default path. Rust checks each request against
context and grammar. Selector accuracy measures first preference alone.

Baseline a3d6c85 scored 15/16 on slot dialogue and 0/416 on question
continuations. A temporary selector fitted with extended labels on those
embeddings scored 8/8 original and 8/8 additional reserved routes.

### First extended checkpoint

The installed weights use the following continuation from c10dc28 with
two OpenBLAS threads and the pinned Fifth Reader. After installing the
candidate, the extended selector and evidence head were refitted as above.

```sh
git show c10dc28:experiments/lingua/expanded.npz > /tmp/pre-extended.npz
OPENBLAS_NUM_THREADS=2 OMP_NUM_THREADS=2 python3 continue_training.py /tmp/fifth.txt /tmp/pre-extended.npz /tmp/extended.npz --extended --seed 916 --steps 320
```

Next-token hits rose from 1,526 to 1,623 of 10,368 and mean loss fell
from 5.6983 to 5.6760. Dialogue remained at 13/16, 15/15 and 15/16.
The 30 conversation and 36 English comparisons produced unchanged replies.
Reader routing scored 46/46, engine preferences 16/16 and evidence ranking
10/10. Runtime files total 94,305,294 bytes.

On the reserved synthetic tasks all 88 missing answers were correctly
predicted as unknown. Of 72 answerable cause prompts, 10 were correct and
62 received unknown. On 256 answerable actor prompts the model predicted
Tom 137 times and Jack 119 times. Both names were training actors absent
from the reserved stories. This indicates a failure to copy the actor
from context. Lexi still declined all 47 Phase 9 exam items.

### Copying a supported subject

In chat, enter the following turns.

```text
Read passage: Xavri found gold. Tovin found water.
Who found gold?
Why?
```

The answer is Xavri. The follow-up quotes sentence 1. To inspect the
same operation in one command, use
`:lingua copy Xavri found gold. Tovin found water. Who found gold?`.

Hermeneia checks named subjects against the requested action and object.
When multiple sentences support the same actor, Lingua ranks the quotes.
A unique supported name is copied with its original spelling, even outside
the vocabulary. Missing, ambiguous and conflicting evidence produces an
explanation. The rule targets short active statements with one capitalized
subject word and an explicit passage. Capitalization is a heuristic.
Other constructions can fall through to other readers.

Run from the repository root.

```sh
cargo build --release --locked -p lexi --example external_qa
python3 -B experiments/lingua/check_copy.py target/release/examples/external_qa
```

On the reserved synthetic actor set the hybrid answered 256/256 and
declined 64/64 missing cases. The raw model and its 0/256 actor score
are unchanged. This check uses the same templates as practice.py.
All 47 released Phase 9 exam questions still received abstentions.

### Phase 10 answer preferences

Run `python3 answer_rank.py` here with NumPy, then rebuild Lexi.
The 16-byte little-endian file contains four float32 weights for direct
support, distinct supporting observations, counterevidence and lexical
paraphrase. The script fits a linear pairwise logistic model on 11
handwritten feature comparisons. It orders 5/5 reserved comparisons as
intended. These are synthetic feature vectors, not reading questions.
No passage text, answer key, actor name or option position is used to fit
the weights. The four runtime files total 94,305,310 bytes.

Hermeneia uses the head to order eligible character interpretations.
An explicit denial is a hard veto. A competing interpretation within one
score unit prevents selection. On Phase 10 ranked choices the learned
ordering can veto a symbolic winner but cannot rescue a failing choice.
The scores are uncalibrated. The main language model was unchanged.

## Synonym continuation

The installed weights continue from 33faa91 with thesaurus synonyms mixed
into the prose. The vocabulary (6,400 words) and the 21 trained replies are
unchanged, and the archive is the same 94,301,886 bytes. Keep it under
100,000,000 bytes: grow nothing but the training, not the vocabulary or the
layer widths.

[synonyms.tsv](synonyms.tsv) lists thesaurus pairs where both words are in
the vocabulary, share a part of speech and have a real definition in that
part of speech. Training keeps only pairs listed in both directions (1,361
words, 2,044 links), never swaps the 83 dialogue and control tokens, never
swaps the word to predict and never touches dialogue replay. Regenerate the
list from the repository root after a thesaurus change:

```sh
python3 -c "import numpy as np; print('\n'.join(np.load('experiments/lingua/expanded.npz')['vocab']))" > /tmp/vocab.txt
cargo run --release -p lexicon_grammaticae --no-default-features --example export_lingua_synonyms -- /tmp/vocab.txt > experiments/lingua/synonyms.tsv
```

Then, from this directory with the Fifth Reader file described above:

```sh
git show 33faa91:experiments/lingua/expanded.npz > /tmp/pre-synonym.npz
OPENBLAS_NUM_THREADS=2 OMP_NUM_THREADS=2 python3 continue_training.py /tmp/fifth.txt /tmp/pre-synonym.npz /tmp/synonym.npz --extended --seed 917 --steps 320 --synonyms synonyms.tsv --swap-rate .5
python3 evaluate_synonyms.py /tmp/fifth.txt synonyms.tsv /tmp/pre-synonym.npz /tmp/synonym.npz
```

`evaluate_synonyms.py` swaps one context word for a synonym in each
reserved window that has one (8,370 windows) and counts how often the top
prediction stays the same. Two controls ran the same continuation without
synonyms to measure seed noise.

| Checkpoint | Next-token hits / 10,368 | Mean loss | Same prediction after a swap / 8,370 |
| --- | --- | --- | --- |
| 33faa91 (before) | 1,623 | 5.6760 | 7,291 |
| Control, seed 917 | 1,666 | 5.6330 | 7,407 |
| Control, seed 918 | 1,676 | 5.6386 | 7,261 |
| Synonyms, swap rate .15 | 1,661 | 5.6315 | 7,322 |
| **Synonyms, swap rate .5 (installed)** | 1,667 | 5.6385 | **7,531** |

The installed run is about 200 swaps above the controls' mean, and the two
controls differ from each other by about 150, so the effect is real but
modest. Every checkpoint kept dialogue at 13/16 and 15/15 with 30/30 new
training prompts. practice.py stayed at 11/72 answerable causes, 24/24
missing causes, 0/256 and 64/64 passages and 15/16 dialogue. After
installing, `engines.py --extended` scored 59/59, 8/8 and 8/8 and
`evidence.py` 40/40 and 10/10. The 36 English probes and 30 conversation
cases gave word-for-word the same replies before and after, and
`cargo test --release -p lexi` passed. The runtime files total
94,305,310 bytes.

`check_conversations.py` stops on the restart case whose second turn is a
`:lingua` command, because that reply is printed after `lingua:` rather
than `lexi > `. This happens with the 33faa91 weights too. The comparison
above counted those lines as replies.
